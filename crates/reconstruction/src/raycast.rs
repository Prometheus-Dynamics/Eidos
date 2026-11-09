//! Rendering depth, normal and grey images of the volume from a pose.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{CameraCalibration, Se3Transform};

use crate::depth::{ReconstructionError, ReconstructionResult};
use crate::mesh::normalize;
use crate::rays::RayTable;
use crate::volume::{BLOCK_SIDE, Rigid, TsdfVolume, VoxelLookup, floor_i32};

/// How rays march through the volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaycastConfig {
    /// Rays start at this depth (metres along the optical axis).
    pub min_depth: f32,
    /// Rays stop at this depth.
    pub max_depth: f32,
    /// Voxels with a lower weight count as unobserved (a voxel never
    /// observed always does).
    pub min_weight: f32,
}

impl Default for RaycastConfig {
    fn default() -> Self {
        Self {
            min_depth: 0.1,
            max_depth: 10.0,
            min_weight: 0.0,
        }
    }
}

/// Images rendered from the volume, `width * height` pixels row by row.
/// Pixels whose ray hit no surface have depth 0, a zero normal and grey 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderedView {
    pub width: usize,
    pub height: usize,
    /// Depth along the optical axis in metres, as integration takes it.
    pub depth: Vec<f32>,
    /// Unit surface normals in the camera frame, facing the camera.
    pub normals: Vec<[f32; 3]>,
    /// Interpolated grey (0 when the volume keeps none).
    pub grey: Vec<f32>,
}

impl RenderedView {
    /// The number of pixels with a hit.
    pub fn hits(&self) -> usize {
        self.depth.iter().filter(|&&d| d > 0.0).count()
    }
}

/// Casts a ray per pixel into a [`TsdfVolume`], keeping the pixel rays
/// between calls.
#[derive(Clone, Debug, Default)]
pub struct Raycaster {
    rays: RayTable,
}

impl Raycaster {
    pub fn new() -> Self {
        Self::default()
    }

    /// Renders the volume as seen by a camera with `calibration` at
    /// `reference_from_camera` into `view` (`width` by `height` pixels).
    ///
    /// Each ray is clipped to the box the allocated blocks span, walks the
    /// block grid skipping unallocated blocks, steps through observed
    /// space by the stored distance (at least half a voxel; a voxel where
    /// the TSDF is unobserved), and stops at
    /// the first change from positive to negative, located by linear
    /// interpolation between the two samples and one refinement; the
    /// normal is the gradient of the trilinear interpolant there. Rays that start
    /// behind a surface (negative) report nothing.
    pub fn render(
        &mut self,
        volume: &TsdfVolume,
        calibration: &CameraCalibration,
        reference_from_camera: &Se3Transform,
        width: usize,
        height: usize,
        config: &RaycastConfig,
        view: &mut RenderedView,
    ) -> ReconstructionResult<()> {
        if width == 0 || height == 0 {
            return Err(ReconstructionError::InvalidImage("zero size"));
        }
        if !(config.min_depth >= 0.0 && config.max_depth > config.min_depth) {
            return Err(ReconstructionError::InvalidConfig(
                "depth range must satisfy 0 <= min_depth < max_depth",
            ));
        }
        let pose = Rigid::from_se3(reference_from_camera);
        if !pose.is_finite() {
            return Err(ReconstructionError::InvalidConfig("pose is not finite"));
        }
        let rays = self.rays.prepare(calibration, width, height);
        let pixels = width * height;
        view.width = width;
        view.height = height;
        view.depth.clear();
        view.depth.resize(pixels, 0.0);
        view.normals.clear();
        view.normals.resize(pixels, [0.0; 3]);
        view.grey.clear();
        view.grey.resize(pixels, 0.0);

        let voxel = f64::from(volume.voxel_size());
        let block = voxel * BLOCK_SIDE as f64;
        let truncation = f64::from(volume.config().truncation);
        let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
        let min_step = 0.5 * voxel;
        let mut lookup = VoxelLookup::new(volume);
        let origin = pose.t;
        let Some((lo, hi)) = volume.bounds() else {
            return Ok(());
        };

        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::render_lanes(
            rays,
            &pose,
            config,
            (lo, hi),
            &rvv::Walk {
                volume,
                block,
                truncation,
                min_step,
                min_weight,
            },
            &mut lookup,
            view,
        ) {
            return Ok(());
        }
        for (pixel, ray) in rays.iter().enumerate() {
            if !ray.is_valid() {
                continue;
            }
            let per_depth = f64::from(ray.range_per_depth);
            let local = [
                f64::from(ray.x) / per_depth,
                f64::from(ray.y) / per_depth,
                1.0 / per_depth,
            ];
            let direction = pose.rotate(local);
            let at = |s: f64| {
                [
                    origin[0] + direction[0] * s,
                    origin[1] + direction[1] * s,
                    origin[2] + direction[2] * s,
                ]
            };
            let mut s = f64::from(config.min_depth) * per_depth;
            let mut end = f64::from(config.max_depth) * per_depth;
            // Only the stretch of the ray inside the allocated blocks.
            for axis in 0..3 {
                let d = direction[axis];
                if d.abs() < 1e-12 {
                    if origin[axis] < lo[axis] || origin[axis] > hi[axis] {
                        end = f64::NEG_INFINITY;
                    }
                    continue;
                }
                let (t0, t1) = ((lo[axis] - origin[axis]) / d, (hi[axis] - origin[axis]) / d);
                s = s.max(t0.min(t1));
                end = end.min(t0.max(t1));
            }
            if s >= end || s.is_nan() || end.is_nan() {
                continue;
            }
            let hit = march(
                &mut lookup,
                volume,
                origin,
                direction,
                s,
                end,
                block,
                truncation,
                min_step,
                min_weight,
            );
            let Some(root) = hit else { continue };
            let p = at(root);
            let Some(sample) = lookup.sample(p, min_weight) else {
                continue;
            };
            // The gradient in the reference frame, rotated into the camera's.
            let g = sample.gradient;
            let r = pose.r;
            let n = normalize([
                (r[0][0] * f64::from(g[0]) + r[1][0] * f64::from(g[1]) + r[2][0] * f64::from(g[2]))
                    as f32,
                (r[0][1] * f64::from(g[0]) + r[1][1] * f64::from(g[1]) + r[2][1] * f64::from(g[2]))
                    as f32,
                (r[0][2] * f64::from(g[0]) + r[1][2] * f64::from(g[1]) + r[2][2] * f64::from(g[2]))
                    as f32,
            ]);
            view.depth[pixel] = (root / per_depth) as f32;
            view.normals[pixel] = n;
            view.grey[pixel] = sample.grey;
        }
        Ok(())
    }
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

/// The first positive-to-negative crossing along `origin + s direction`
/// (unit direction) for `s` in `[start, end]`, visiting the block grid
/// cell by cell (Amanatides and Woo's traversal) and sampling only inside
/// allocated blocks.
fn march(
    lookup: &mut VoxelLookup<'_>,
    volume: &TsdfVolume,
    origin: [f64; 3],
    direction: [f64; 3],
    start: f64,
    end: f64,
    block: f64,
    truncation: f64,
    min_step: f64,
    min_weight: f32,
) -> Option<f64> {
    let at = |s: f64| {
        [
            origin[0] + direction[0] * s,
            origin[1] + direction[1] * s,
            origin[2] + direction[2] * s,
        ]
    };
    let first = at(start);
    if !first
        .iter()
        .all(|c| c.is_finite() && (c / block).abs() < 1e9)
    {
        return None;
    }
    let mut cell = first.map(|c| floor_i32(c / block));
    let mut step = [0i32; 3];
    let mut next = [f64::INFINITY; 3];
    let mut delta = [f64::INFINITY; 3];
    for axis in 0..3 {
        let d = direction[axis];
        if d > 1e-12 {
            step[axis] = 1;
            delta[axis] = block / d;
            next[axis] = start + ((f64::from(cell[axis]) + 1.0) * block - first[axis]) / d;
        } else if d < -1e-12 {
            step[axis] = -1;
            delta[axis] = -block / d;
            next[axis] = start + (f64::from(cell[axis]) * block - first[axis]) / d;
        }
    }
    let mut s = start;
    let mut previous: Option<(f64, f32)> = None;
    loop {
        let exit = next[0].min(next[1]).min(next[2]).min(end);
        if volume.block_index(cell).is_some() {
            while s < exit {
                let Some(value) = lookup.value(at(s), min_weight) else {
                    // Unobserved: no crossing can be found here.
                    previous = None;
                    s += 2.0 * min_step;
                    continue;
                };
                if value < 0.0 {
                    let (s_prev, f_prev) = previous?;
                    let (f, fp) = (f64::from(value), f64::from(f_prev));
                    let mut root = s_prev + (s - s_prev) * fp / (fp - f);
                    // One secant refinement against the sample at the root.
                    if let Some(mid) = lookup.value(at(root), min_weight) {
                        let fm = f64::from(mid);
                        root = if fm > 0.0 {
                            root + (s - root) * fm / (fm - f)
                        } else if fm < 0.0 {
                            s_prev + (root - s_prev) * fp / (fp - fm)
                        } else {
                            root
                        };
                    }
                    return Some(root);
                }
                previous = Some((s, value));
                s += (f64::from(value) * truncation * 0.8).clamp(min_step, block);
            }
        } else {
            previous = None;
            s = s.max(exit);
        }
        if exit >= end {
            return None;
        }
        // On to the cell holding `s` (a long step may pass several).
        while next[0].min(next[1]).min(next[2]) <= s {
            let axis = if next[0] <= next[1] && next[0] <= next[2] {
                0
            } else if next[1] <= next[2] {
                1
            } else {
                2
            };
            cell[axis] += step[axis];
            next[axis] += delta[axis];
            if next[axis] - delta[axis] >= end {
                return None;
            }
        }
    }
}
