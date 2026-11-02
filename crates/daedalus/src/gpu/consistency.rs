//! `depth.consistency` on the GPU: [`eidos_depth::ConsistencyFilter`]'s
//! multi-view check, one invocation per pixel (see
//! `shaders/consistency.wgsl`).
//!
//! The projection runs in f32 where the CPU's runs in f64, so a pixel on
//! the edge of a limit (a reprojection at the distance limit, a rounding at
//! half a pixel) can count one more or one fewer agreeing map:
//! `tests/backend_conformance.rs` holds the counts to the CPU's on at least
//! 99.5% of the pixels.

use eidos_calibration::{
    CameraCalibration, LensModel, PixelCoordinate, Se3Transform, se3_compose, se3_inverse,
    unproject_pixel,
};
use eidos_depth::{ConsistencyConfig, DepthMap, PosedDepth};

use super::GpuDevice;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};

const SOURCE: &str = concat!(
    include_str!("shaders/camera.wgsl"),
    include_str!("shaders/consistency.wgsl")
);

/// Other maps one call checks against (the shader's `MAX_OTHERS`).
pub const CONSISTENCY_MAX_OTHERS: usize = 16;

/// The camera block of the per-op shaders (`shaders/camera.wgsl`'s `Cam`).
pub(crate) fn camera_words(c: &CameraCalibration) -> [f32; 16] {
    [
        c.intrinsics.fx as f32,
        c.intrinsics.fy as f32,
        c.intrinsics.cx as f32,
        c.intrinsics.cy as f32,
        c.intrinsics.skew as f32,
        if c.lens_model == LensModel::Fisheye {
            1.0
        } else {
            0.0
        },
        0.0,
        0.0,
        c.distortion.k1 as f32,
        c.distortion.k2 as f32,
        c.distortion.k3 as f32,
        c.distortion.k4 as f32,
        c.distortion.k5 as f32,
        c.distortion.k6 as f32,
        c.distortion.p1 as f32,
        c.distortion.p2 as f32,
    ]
}

/// The three rows (rotation row, translation) of `pose`.
pub(crate) fn pose_rows(pose: &Se3Transform) -> [f32; 12] {
    let m = &pose.rotation.m;
    let t = [pose.translation.x, pose.translation.y, pose.translation.z];
    let mut rows = [0f32; 12];
    for r in 0..3 {
        rows[4 * r..4 * r + 4].copy_from_slice(&[
            m[r][0] as f32,
            m[r][1] as f32,
            m[r][2] as f32,
            t[r] as f32,
        ]);
    }
    rows
}

/// Per pixel, the normalized ray of `calibration` (x, y; `-1e30` where the
/// lens has no inverse), as the CPU's ray table computes it.
#[derive(Default)]
pub(crate) struct RayTable {
    key: Option<(CameraCalibration, usize, usize)>,
    pub(crate) bytes: Vec<u8>,
}

impl RayTable {
    /// The table of `calibration` at `width x height`; true when it changed.
    pub(crate) fn update(
        &mut self,
        calibration: &CameraCalibration,
        width: usize,
        height: usize,
    ) -> bool {
        let key = (*calibration, width, height);
        if self.key == Some(key) {
            return false;
        }
        self.bytes.clear();
        self.bytes.reserve(width * height * 8);
        for v in 0..height {
            for u in 0..width {
                let ray = unproject_pixel(
                    PixelCoordinate {
                        u: u as f64,
                        v: v as f64,
                    },
                    calibration,
                )
                .filter(|p| p.x.is_finite() && p.y.is_finite());
                let (x, y) = ray.map_or((-1.0e30, -1.0e30), |p| (p.x as f32, p.y as f32));
                self.bytes.extend_from_slice(&x.to_le_bytes());
                self.bytes.extend_from_slice(&y.to_le_bytes());
            }
        }
        self.key = Some(key);
        true
    }
}

/// The multi-view consistency check on the GPU, with its buffers kept
/// across calls.
pub struct GpuConsistency {
    config: ConsistencyConfig,
    kernel: ComputeKernel,
    rays: RayTable,
    scratch: Vec<f32>,
}

impl GpuConsistency {
    pub fn new(gpu: &GpuDevice, config: ConsistencyConfig) -> Result<Self, String> {
        Ok(Self {
            config,
            kernel: ComputeKernel::new(
                gpu,
                "eidos.depth.consistency",
                SOURCE,
                &[("consistency", &[0, 1, 2, 3])],
                64 + 32 + 96 * 16,
                4,
            )?,
            rays: RayTable::default(),
            scratch: Vec::new(),
        })
    }

    pub fn config(&self) -> &ConsistencyConfig {
        &self.config
    }

    /// As [`eidos_depth::ConsistencyFilter::apply`]: writes each pixel's
    /// agreeing maps into `agreeing`, removes the depths with too few and
    /// returns the depths kept. At most [`CONSISTENCY_MAX_OTHERS`] others.
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        calibration: &CameraCalibration,
        map: &mut DepthMap,
        reference_from_camera: Se3Transform,
        others: &[PosedDepth<'_>],
        agreeing: &mut Vec<u8>,
    ) -> Result<usize, String> {
        let (width, height) = (map.width(), map.height());
        if others
            .iter()
            .any(|o| o.map.width() != width || o.map.height() != height)
        {
            return Err("consistency check maps differ in size".into());
        }
        if others.len() > CONSISTENCY_MAX_OTHERS {
            return Err(format!(
                "consistency check: {} other maps, at most {CONSISTENCY_MAX_OTHERS} on the GPU",
                others.len()
            ));
        }
        let pixels = width * height;
        agreeing.clear();
        agreeing.resize(pixels, 0);
        if pixels == 0 {
            return Ok(0);
        }
        if self.rays.update(calibration, width, height) {
            self.kernel.write(gpu, 0, &self.rays.bytes)?;
        }
        self.kernel.write(gpu, 1, &f32_bytes(&map.depth))?;
        self.scratch.clear();
        for other in others {
            self.scratch.extend_from_slice(&other.map.depth);
        }
        self.kernel.write(gpu, 2, &f32_bytes(&self.scratch))?;
        self.kernel.reserve(gpu, 3, (pixels * 4) as u64)?;
        let mut params = Vec::with_capacity(64 + 32 + 96 * 16);
        params.extend_from_slice(&f32_bytes(&camera_words(calibration)));
        for v in [width as u32, height as u32, others.len() as u32, 0] {
            params.extend_from_slice(&v.to_le_bytes());
        }
        let reach = self.config.max_reprojection_px;
        params.extend_from_slice(&f32_bytes(&[
            (reach * reach) as f32,
            self.config.max_relative_depth as f32,
            0.0,
            0.0,
        ]));
        for other in others {
            let other_from_reference = se3_compose(
                se3_inverse(other.reference_from_camera),
                reference_from_camera,
            );
            params.extend_from_slice(&f32_bytes(&pose_rows(&other_from_reference)));
            params.extend_from_slice(&f32_bytes(&pose_rows(&se3_inverse(other_from_reference))));
        }
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: 0,
                groups: pixels.div_ceil(64) as u32,
            }],
            &[(3, pixels * 4)],
        )?;
        let mut kept = 0;
        for (i, count) in bytes_u32(&read[0]).enumerate() {
            if count == u32::MAX {
                continue;
            }
            agreeing[i] = count as u8;
            if count as usize >= self.config.min_views {
                kept += 1;
            } else {
                map.depth[i] = 0.0;
                map.confidence[i] = 0.0;
                map.views[i] = 0;
            }
        }
        Ok(kept)
    }
}
