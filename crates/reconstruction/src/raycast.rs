//! Rendering depth, normal and grey images of the volume from a pose.

#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_calibration::{CameraCalibration, Se3Transform};

use crate::depth::{ReconstructionError, ReconstructionResult};
use crate::mesh::normalize;
use crate::paged::Paged;
use crate::rays::RayTable;
use crate::volume::{
    BLOCK_SIDE, BLOCK_VOXELS, CORNER_OFFSETS, INV_TSDF_SCALE, INV_TSDF8_SCALE, NO_BLOCK, Rigid,
    TsdfVolume, VoxelData, VoxelLookup, floor_i32, floor_i32_f32,
};

#[cfg(target_pointer_width = "64")]
const MAX_GRID_CELLS: usize = 262_144;
#[cfg(not(target_pointer_width = "64"))]
const MAX_GRID_CELLS: usize = 8_192;

/// Dense 3D block-index grid over the volume's bounding box for O(1)
/// empty-block skipping without hash lookups during raycasting.
#[derive(Clone, Debug, Default)]
struct RayGrid {
    uid: u32,
    block_count: usize,
    lo: [i32; 3],
    dims: [usize; 3],
    stride_y: usize,
    stride_z: usize,
    cells: Vec<u32>,
    active: bool,
}

impl RayGrid {
    fn prepare(&mut self, volume: &TsdfVolume) {
        let uid = volume.uid();
        let count = volume.block_count();
        if self.active && self.uid == uid && self.block_count == count {
            return;
        }
        let Some((lo, hi)) = volume.block_bounds() else {
            self.active = false;
            return;
        };
        let nx = (i64::from(hi[0]) - i64::from(lo[0]) + 1) as usize;
        let ny = (i64::from(hi[1]) - i64::from(lo[1]) + 1) as usize;
        let nz = (i64::from(hi[2]) - i64::from(lo[2]) + 1) as usize;
        let Some(total) = nx
            .checked_mul(ny)
            .and_then(|v| v.checked_mul(nz))
            .filter(|&n| n <= MAX_GRID_CELLS)
        else {
            self.active = false;
            return;
        };
        self.cells.clear();
        self.cells.resize(total, NO_BLOCK);
        let stride_y = nx;
        let stride_z = nx * ny;
        for (idx, &c) in volume.block_coords().iter().enumerate() {
            let dx = (c[0] - lo[0]) as usize;
            let dy = (c[1] - lo[1]) as usize;
            let dz = (c[2] - lo[2]) as usize;
            self.cells[dx + dy * stride_y + dz * stride_z] = idx as u32;
        }
        self.uid = uid;
        self.block_count = count;
        self.lo = lo;
        self.dims = [nx, ny, nz];
        self.stride_y = stride_y;
        self.stride_z = stride_z;
        self.active = true;
    }

    #[inline(always)]
    fn get(&self, c: [i32; 3]) -> Option<usize> {
        let dx = c[0].wrapping_sub(self.lo[0]) as u32 as usize;
        let dy = c[1].wrapping_sub(self.lo[1]) as u32 as usize;
        let dz = c[2].wrapping_sub(self.lo[2]) as u32 as usize;
        if dx < self.dims[0] && dy < self.dims[1] && dz < self.dims[2] {
            let b = self.cells[dx + dy * self.stride_y + dz * self.stride_z];
            if b != NO_BLOCK {
                return Some(b as usize);
            }
        }
        None
    }
}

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
    grid: RayGrid,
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

        let voxel_f32 = volume.voxel_size();
        let voxel = f64::from(voxel_f32);
        let block = voxel * BLOCK_SIDE as f64;
        let min_weight = config.min_weight.max(f32::MIN_POSITIVE);
        let min_weight_code = volume.min_weight_code(min_weight);
        if min_weight_code == u32::MAX {
            return Ok(());
        }
        let mut lookup = VoxelLookup::new(volume);
        let origin = pose.t;
        let Some((lo, hi)) = volume.bounds() else {
            return Ok(());
        };
        self.grid.prepare(volume);
        let grid = &self.grid;

        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::render_lanes(
            rays,
            &pose,
            config,
            (lo, hi),
            &rvv::Walk {
                volume,
                block,
                truncation: f64::from(volume.config().truncation),
                min_step: 0.5 * voxel,
                min_weight,
            },
            &mut lookup,
            view,
        ) {
            return Ok(());
        }
        // Shift coordinates by the integer block holding the camera origin so
        // the per-ray march runs in local `f32` voxel units with full precision
        // anywhere in the volume.
        let inv_voxel_f64 = 1.0 / voxel;
        let origin_block = origin.map(|c| floor_i32(c / block));
        let origin_voxel = origin_block.map(|b| b * BLOCK_SIDE as i32);
        let local_origin = [
            ((origin[0] - f64::from(origin_block[0]) * block) * inv_voxel_f64) as f32,
            ((origin[1] - f64::from(origin_block[1]) * block) * inv_voxel_f64) as f32,
            ((origin[2] - f64::from(origin_block[2]) * block) * inv_voxel_f64) as f32,
        ];
        let lo_rel = [
            ((lo[0] - origin[0]) * inv_voxel_f64) as f32,
            ((lo[1] - origin[1]) * inv_voxel_f64) as f32,
            ((lo[2] - origin[2]) * inv_voxel_f64) as f32,
        ];
        let hi_rel = [
            ((hi[0] - origin[0]) * inv_voxel_f64) as f32,
            ((hi[1] - origin[1]) * inv_voxel_f64) as f32,
            ((hi[2] - origin[2]) * inv_voxel_f64) as f32,
        ];
        let inv_voxel = 1.0 / voxel_f32;
        let min_depth_vox = config.min_depth * inv_voxel;
        let max_depth_vox = config.max_depth * inv_voxel;
        let step_scale = volume.config().truncation * inv_voxel * 0.8;
        let r = pose.r.map(|row| row.map(|v| v as f32));

        for pixel in 0..rays.x.len() {
            let rx = rays.x[pixel];
            if rx.is_nan() {
                continue;
            }
            let inv_per_depth = rays.inv_range_per_depth[pixel];
            let lx = rx * inv_per_depth;
            let ly = rays.y[pixel] * inv_per_depth;
            let lz = inv_per_depth;
            let direction = [
                r[0][0] * lx + r[0][1] * ly + r[0][2] * lz,
                r[1][0] * lx + r[1][1] * ly + r[1][2] * lz,
                r[2][0] * lx + r[2][1] * ly + r[2][2] * lz,
            ];
            let rpd = rays.range_per_depth[pixel];
            let mut s = min_depth_vox * rpd;
            let mut end = max_depth_vox * rpd;
            let mut inv_dir = [0.0f32; 3];
            // Only the stretch of the ray inside the allocated blocks.
            for axis in 0..3 {
                let d = direction[axis];
                if d.abs() < 1e-12 {
                    if lo_rel[axis] > 0.0 || hi_rel[axis] < 0.0 {
                        end = f32::NEG_INFINITY;
                    }
                    continue;
                }
                let inv_d = 1.0 / d;
                inv_dir[axis] = inv_d;
                let (t0, t1) = (lo_rel[axis] * inv_d, hi_rel[axis] * inv_d);
                s = s.max(t0.min(t1));
                end = end.min(t0.max(t1));
            }
            if s >= end || s.is_nan() || end.is_nan() {
                continue;
            }
            let hit = march_vox(
                &mut lookup,
                volume,
                grid,
                origin_block,
                origin_voxel,
                local_origin,
                direction,
                inv_dir,
                s,
                end,
                step_scale,
                min_weight_code,
            );
            let Some(root) = hit else { continue };
            let p = [
                local_origin[0] + direction[0] * root,
                local_origin[1] + direction[1] * root,
                local_origin[2] + direction[2] * root,
            ];
            let Some(sample) = lookup.sample_voxel(origin_voxel, p, min_weight_code) else {
                continue;
            };
            // The gradient in the reference frame, rotated into the camera's.
            let g = sample.gradient;
            let n = normalize([
                r[0][0] * g[0] + r[1][0] * g[1] + r[2][0] * g[2],
                r[0][1] * g[0] + r[1][1] * g[1] + r[2][1] * g[2],
                r[0][2] * g[0] + r[1][2] * g[1] + r[2][2] * g[2],
            ]);
            view.depth[pixel] = root * voxel_f32 * inv_per_depth;
            view.normals[pixel] = n;
            view.grey[pixel] = sample.grey;
        }
        Ok(())
    }
}

#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

/// Local-`f32` block-skipping ray march in voxel units (`block = 8.0` voxels,
/// `min_step = 0.5` voxels) relative to `origin_block` / `origin_voxel`.
#[allow(clippy::too_many_arguments)]
fn march_vox(
    lookup: &mut VoxelLookup<'_>,
    volume: &TsdfVolume,
    grid: &RayGrid,
    origin_block: [i32; 3],
    origin_voxel: [i32; 3],
    local_origin: [f32; 3],
    direction: [f32; 3],
    inv_dir: [f32; 3],
    start: f32,
    end: f32,
    step_scale: f32,
    min_weight_code: u32,
) -> Option<f32> {
    const BLOCK_F32: f32 = BLOCK_SIDE as f32;
    const INV_BLOCK_F32: f32 = 1.0 / BLOCK_F32;
    let at = |s: f32| {
        [
            local_origin[0] + direction[0] * s,
            local_origin[1] + direction[1] * s,
            local_origin[2] + direction[2] * s,
        ]
    };
    let first = at(start);
    if !first
        .iter()
        .all(|&c| c.is_finite() && (c * INV_BLOCK_F32).abs() < 1e8)
    {
        return None;
    }
    let mut cell = [
        floor_i32_f32(first[0] * INV_BLOCK_F32),
        floor_i32_f32(first[1] * INV_BLOCK_F32),
        floor_i32_f32(first[2] * INV_BLOCK_F32),
    ];
    let mut step = [0i32; 3];
    let mut next = [f32::INFINITY; 3];
    let mut delta = [f32::INFINITY; 3];
    for axis in 0..3 {
        let d = direction[axis];
        if d > 1e-12 {
            let inv_d = inv_dir[axis];
            step[axis] = 1;
            delta[axis] = BLOCK_F32 * inv_d;
            next[axis] = start + ((cell[axis] as f32 + 1.0) * BLOCK_F32 - first[axis]) * inv_d;
        } else if d < -1e-12 {
            let inv_d = inv_dir[axis];
            step[axis] = -1;
            delta[axis] = -BLOCK_F32 * inv_d;
            next[axis] = start + (cell[axis] as f32 * BLOCK_F32 - first[axis]) * inv_d;
        }
    }
    let mut s = start;
    let mut previous: Option<(f32, f32)> = None;
    loop {
        let exit = next[0].min(next[1]).min(next[2]).min(end);
        let world_cell = [
            origin_block[0].wrapping_add(cell[0]),
            origin_block[1].wrapping_add(cell[1]),
            origin_block[2].wrapping_add(cell[2]),
        ];
        let block_idx = if grid.active {
            grid.get(world_cell)
        } else {
            lookup.block_index(world_cell)
        };
        if let Some(b) = block_idx {
            enum BlockView<'a> {
                Standard {
                    tsdf: &'a [i16; BLOCK_VOXELS],
                    weight: &'a [u16; BLOCK_VOXELS],
                    all_tsdf: &'a Paged<i16>,
                    all_weight: &'a Paged<u16>,
                },
                Compact8 {
                    tsdf: &'a [i8; BLOCK_VOXELS],
                    weight: &'a [u8; BLOCK_VOXELS],
                    all_tsdf: &'a Paged<i8>,
                    all_weight: &'a Paged<u8>,
                },
            }
            let view = match &volume.data {
                VoxelData::Standard { tsdf, weight, .. } => BlockView::Standard {
                    tsdf: tsdf.block_slice(b).try_into().unwrap(),
                    weight: weight.block_slice(b).try_into().unwrap(),
                    all_tsdf: tsdf,
                    all_weight: weight,
                },
                VoxelData::Compact8 { tsdf, weight } => BlockView::Compact8 {
                    tsdf: tsdf.block_slice(b).try_into().unwrap(),
                    weight: weight.block_slice(b).try_into().unwrap(),
                    all_tsdf: tsdf,
                    all_weight: weight,
                },
            };
            let neighbours = &volume.neighbours[b];
            let bx0 = cell[0] * BLOCK_SIDE as i32;
            let by0 = cell[1] * BLOCK_SIDE as i32;
            let bz0 = cell[2] * BLOCK_SIDE as i32;
            while s < exit {
                let px = local_origin[0] + direction[0] * s;
                let py = local_origin[1] + direction[1] * s;
                let pz = local_origin[2] + direction[2] * s;
                let gx = px - 0.5;
                let gy = py - 0.5;
                let gz = pz - 0.5;
                let rx = floor_i32_f32(gx);
                let ry = floor_i32_f32(gy);
                let rz = floor_i32_f32(gz);
                let lx = rx - bx0;
                let ly = ry - by0;
                let lz = rz - bz0;
                let sample_val = if (lx as u32) < 7 && (ly as u32) < 7 && (lz as u32) < 7 {
                    let local = (lx as usize) | ((ly as usize) << 3) | ((lz as usize) << 6);
                    match view {
                        BlockView::Standard {
                            tsdf: t_slice,
                            weight: w_slice,
                            ..
                        } => {
                            if u32::from(w_slice[local]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[1]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[2]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[3]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[4]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[5]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[6]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[7]]) >= min_weight_code
                            {
                                let fx = gx - rx as f32;
                                let fy = gy - ry as f32;
                                let fz = gz - rz as f32;
                                let v0 = f32::from(t_slice[local]);
                                let v1 = f32::from(t_slice[local + CORNER_OFFSETS[1]]);
                                let v2 = f32::from(t_slice[local + CORNER_OFFSETS[2]]);
                                let v3 = f32::from(t_slice[local + CORNER_OFFSETS[3]]);
                                let v4 = f32::from(t_slice[local + CORNER_OFFSETS[4]]);
                                let v5 = f32::from(t_slice[local + CORNER_OFFSETS[5]]);
                                let v6 = f32::from(t_slice[local + CORNER_OFFSETS[6]]);
                                let v7 = f32::from(t_slice[local + CORNER_OFFSETS[7]]);
                                let x00 = v0 + (v1 - v0) * fx;
                                let x10 = v2 + (v3 - v2) * fx;
                                let x01 = v4 + (v5 - v4) * fx;
                                let x11 = v6 + (v7 - v6) * fx;
                                let y0 = x00 + (x10 - x00) * fy;
                                let y1 = x01 + (x11 - x01) * fy;
                                Some((y0 + (y1 - y0) * fz) * INV_TSDF_SCALE)
                            } else {
                                None
                            }
                        }
                        BlockView::Compact8 {
                            tsdf: t_slice,
                            weight: w_slice,
                            ..
                        } => {
                            if u32::from(w_slice[local]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[1]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[2]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[3]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[4]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[5]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[6]]) >= min_weight_code
                                && u32::from(w_slice[local + CORNER_OFFSETS[7]]) >= min_weight_code
                            {
                                let fx = gx - rx as f32;
                                let fy = gy - ry as f32;
                                let fz = gz - rz as f32;
                                let v0 = f32::from(t_slice[local]);
                                let v1 = f32::from(t_slice[local + CORNER_OFFSETS[1]]);
                                let v2 = f32::from(t_slice[local + CORNER_OFFSETS[2]]);
                                let v3 = f32::from(t_slice[local + CORNER_OFFSETS[3]]);
                                let v4 = f32::from(t_slice[local + CORNER_OFFSETS[4]]);
                                let v5 = f32::from(t_slice[local + CORNER_OFFSETS[5]]);
                                let v6 = f32::from(t_slice[local + CORNER_OFFSETS[6]]);
                                let v7 = f32::from(t_slice[local + CORNER_OFFSETS[7]]);
                                let x00 = v0 + (v1 - v0) * fx;
                                let x10 = v2 + (v3 - v2) * fx;
                                let x01 = v4 + (v5 - v4) * fx;
                                let x11 = v6 + (v7 - v6) * fx;
                                let y0 = x00 + (x10 - x00) * fy;
                                let y1 = x01 + (x11 - x01) * fy;
                                Some((y0 + (y1 - y0) * fz) * INV_TSDF8_SCALE)
                            } else {
                                None
                            }
                        }
                    }
                } else if ((lx + 1) as u32) <= 8 && ((ly + 1) as u32) <= 8 && ((lz + 1) as u32) <= 8
                {
                    let mut raw = [0.0f32; 8];
                    let mut ok = true;
                    let inv_scale = match view {
                        BlockView::Standard {
                            all_tsdf,
                            all_weight,
                            ..
                        } => {
                            for (corner, out) in raw.iter_mut().enumerate() {
                                let cx = lx + (corner & 1) as i32;
                                let cy = ly + ((corner >> 1) & 1) as i32;
                                let cz = lz + ((corner >> 2) & 1) as i32;
                                let slot =
                                    ((cx >> 3) + 1) + 3 * ((cy >> 3) + 1) + 9 * ((cz >> 3) + 1);
                                let nb = neighbours[slot as usize];
                                if nb == NO_BLOCK {
                                    ok = false;
                                    break;
                                }
                                let idx = (nb as usize) * BLOCK_VOXELS
                                    + ((cx & 7) as usize
                                        | (((cy & 7) as usize) << 3)
                                        | (((cz & 7) as usize) << 6));
                                if u32::from(all_weight[idx]) < min_weight_code {
                                    ok = false;
                                    break;
                                }
                                *out = f32::from(all_tsdf[idx]);
                            }
                            INV_TSDF_SCALE
                        }
                        BlockView::Compact8 {
                            all_tsdf,
                            all_weight,
                            ..
                        } => {
                            for (corner, out) in raw.iter_mut().enumerate() {
                                let cx = lx + (corner & 1) as i32;
                                let cy = ly + ((corner >> 1) & 1) as i32;
                                let cz = lz + ((corner >> 2) & 1) as i32;
                                let slot =
                                    ((cx >> 3) + 1) + 3 * ((cy >> 3) + 1) + 9 * ((cz >> 3) + 1);
                                let nb = neighbours[slot as usize];
                                if nb == NO_BLOCK {
                                    ok = false;
                                    break;
                                }
                                let idx = (nb as usize) * BLOCK_VOXELS
                                    + ((cx & 7) as usize
                                        | (((cy & 7) as usize) << 3)
                                        | (((cz & 7) as usize) << 6));
                                if u32::from(all_weight[idx]) < min_weight_code {
                                    ok = false;
                                    break;
                                }
                                *out = f32::from(all_tsdf[idx]);
                            }
                            INV_TSDF8_SCALE
                        }
                    };
                    if ok {
                        let fx = gx - rx as f32;
                        let fy = gy - ry as f32;
                        let fz = gz - rz as f32;
                        let x00 = raw[0] + (raw[1] - raw[0]) * fx;
                        let x10 = raw[2] + (raw[3] - raw[2]) * fx;
                        let x01 = raw[4] + (raw[5] - raw[4]) * fx;
                        let x11 = raw[6] + (raw[7] - raw[6]) * fx;
                        let y0 = x00 + (x10 - x00) * fy;
                        let y1 = x01 + (x11 - x01) * fy;
                        Some((y0 + (y1 - y0) * fz) * inv_scale)
                    } else {
                        None
                    }
                } else {
                    lookup.value_voxel(origin_voxel, [px, py, pz], min_weight_code)
                };
                let Some(value) = sample_val else {
                    previous = None;
                    s += 1.0;
                    continue;
                };
                if value < 0.0 {
                    let (s_prev, f_prev) = previous?;
                    let mut root = s_prev + (s - s_prev) * f_prev / (f_prev - value);
                    // One secant refinement against the sample at the root.
                    if let Some(mid) = lookup.value_voxel(origin_voxel, at(root), min_weight_code) {
                        root = if mid > 0.0 {
                            root + (s - root) * mid / (mid - value)
                        } else if mid < 0.0 {
                            s_prev + (root - s_prev) * f_prev / (f_prev - mid)
                        } else {
                            root
                        };
                    }
                    return Some(root);
                }
                previous = Some((s, value));
                s += (value * step_scale).clamp(0.5, BLOCK_F32);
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

/// The first positive-to-negative crossing along `origin + s direction`
/// (unit direction) for `s` in `[start, end]`, visiting the block grid
/// cell by cell (Amanatides and Woo's traversal) and sampling only inside
/// allocated blocks.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(clippy::too_many_arguments)]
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
