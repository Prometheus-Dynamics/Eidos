//! `depth.temporal_filter` on the GPU: [`eidos_depth::DepthFilter`]'s
//! per-pixel seeds, kept on the GPU between keyframes (see
//! `shaders/temporal.wgsl`).
//!
//! The carry scatters each seed to the pixel it projects to; where several
//! land on one pixel the lowest variance wins, and of equal variances the
//! lowest source pixel (the CPU's scan order), by two atomic minimums. The
//! update runs in f32 where the CPU's runs in f64 (with the mixture's spread
//! in its cancellation-free form), so depths agree to f32 rounding and a
//! seed at a convergence or carry limit can fall the other way:
//! `tests/backend_conformance.rs` holds the converged maps to the CPU's.

use eidos_calibration::{CameraCalibration, Se3Transform, se3_compose, se3_inverse};
use eidos_depth::{DepthFilterConfig, DepthMap};

use super::GpuDevice;
use super::consistency::{RayTable, camera_words, pose_rows};
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};

const SOURCE: &str = concat!(
    include_str!("shaders/camera.wgsl"),
    include_str!("shaders/temporal.wgsl")
);

const PARAMS_LEN: usize = 64 + 16 + 48 + 32;

// Entry points, in `ComputeKernel` order.
const CLEAR_SEEDS: usize = 0;
const CARRY_CLEAR: usize = 1;
const CARRY_SCATTER: usize = 2;
const CARRY_PICK: usize = 3;
const CARRY_GATHER: usize = 4;
const UPDATE: usize = 5;
const CONVERGED: usize = 6;

// Slots (see the shader).
const RAYS: usize = 0;
const MEASUREMENT: usize = 1;
const SEEDS: usize = 2;
const COUNTS: usize = 3;
const CANDIDATES: usize = 4;
const META: usize = 5;
const KEYS: usize = 6;
const WINNERS: usize = 7;
const OUT_DEPTH: usize = 8;
const OUT_CONFIDENCE: usize = 9;
const OUT_VIEWS: usize = 10;

/// The temporal depth filter on the GPU (as [`eidos_depth::DepthFilter`]).
pub struct GpuDepthFilter {
    config: DepthFilterConfig,
    kernel: ComputeKernel,
    rays: RayTable,
    /// The pose of the keyframe the seeds are in.
    pose: Option<Se3Transform>,
    /// Whether the GPU holds seeds of `width x height`.
    seeded: bool,
    width: usize,
    height: usize,
    params: Vec<u8>,
}

impl GpuDepthFilter {
    pub fn new(gpu: &GpuDevice, config: DepthFilterConfig) -> Result<Self, String> {
        Ok(Self {
            config,
            kernel: ComputeKernel::new(
                gpu,
                "eidos.depth.temporal",
                SOURCE,
                &[
                    ("clear_seeds", &[SEEDS, COUNTS]),
                    ("carry_clear", &[KEYS, WINNERS]),
                    (
                        "carry_scatter",
                        &[RAYS, SEEDS, COUNTS, CANDIDATES, META, KEYS],
                    ),
                    ("carry_pick", &[CANDIDATES, META, KEYS, WINNERS]),
                    ("carry_gather", &[SEEDS, COUNTS, CANDIDATES, META, WINNERS]),
                    ("update", &[MEASUREMENT, SEEDS, COUNTS]),
                    (
                        "converged",
                        &[SEEDS, COUNTS, OUT_DEPTH, OUT_CONFIDENCE, OUT_VIEWS],
                    ),
                ],
                PARAMS_LEN as u64,
                11,
            )?,
            rays: RayTable::default(),
            pose: None,
            seeded: false,
            width: 0,
            height: 0,
            params: Vec::new(),
        })
    }

    pub fn config(&self) -> &DepthFilterConfig {
        &self.config
    }

    /// Forgets every seed.
    pub fn reset(&mut self) {
        self.pose = None;
        self.seeded = false;
    }

    fn write_params(&mut self, calibration: &CameraCalibration, next_from_previous: &Se3Transform) {
        let c = &self.config;
        let range = (c.max_depth - c.min_depth).max(1e-6) as f32;
        let (step, measurement, init) = if c.inverse_step > 0.0 {
            (
                c.inverse_step as f32,
                c.measurement_scale as f32,
                c.init_scale as f32,
            )
        } else {
            (1.0, c.measurement_rel as f32, c.init_rel as f32)
        };
        self.params.clear();
        self.params
            .extend_from_slice(&f32_bytes(&camera_words(calibration)));
        for v in [
            self.width as u32,
            self.height as u32,
            u32::from(c.reset_after),
            0,
        ] {
            self.params.extend_from_slice(&v.to_le_bytes());
        }
        self.params
            .extend_from_slice(&f32_bytes(&pose_rows(next_from_previous)));
        self.params.extend_from_slice(&f32_bytes(&[
            1.0 / range,
            c.prior_shape,
            c.reset_inlier,
            step,
            measurement,
            init,
            c.converged_rel as f32,
            c.min_inlier,
        ]));
    }

    /// As [`eidos_depth::DepthFilter::update`]: carries the seeds into the
    /// keyframe at `reference_from_camera` and folds in `map`'s depths.
    /// Submits the work without waiting for it.
    pub fn update(
        &mut self,
        gpu: &GpuDevice,
        calibration: &CameraCalibration,
        reference_from_camera: Se3Transform,
        map: &DepthMap,
    ) -> Result<(), String> {
        let (width, height) = (map.width(), map.height());
        if (width, height) != (self.width, self.height) {
            self.reset();
            self.width = width;
            self.height = height;
        }
        let pixels = width * height;
        if pixels == 0 {
            self.pose = Some(reference_from_camera);
            return Ok(());
        }
        if self.rays.update(calibration, width, height) {
            self.kernel.write(gpu, RAYS, &self.rays.bytes)?;
        }
        self.kernel
            .write(gpu, MEASUREMENT, &f32_bytes(&map.depth))?;
        for (slot, bytes) in [
            (SEEDS, 16),
            (COUNTS, 4),
            (CANDIDATES, 16),
            (META, 8),
            (KEYS, 4),
            (WINNERS, 4),
        ] {
            self.kernel.reserve(gpu, slot, (pixels * bytes) as u64)?;
        }
        let groups = pixels.div_ceil(64) as u32;
        let pass = |entry| Dispatch { entry, groups };
        let carried = match (self.pose, self.seeded) {
            (Some(previous), true) => {
                Some(se3_compose(se3_inverse(reference_from_camera), previous))
            }
            _ => None,
        };
        let next_from_previous = carried.unwrap_or(reference_from_camera);
        self.write_params(calibration, &next_from_previous);
        let dispatches: &[Dispatch] = if carried.is_some() {
            &[
                pass(CARRY_CLEAR),
                pass(CARRY_SCATTER),
                pass(CARRY_PICK),
                pass(CARRY_GATHER),
                pass(UPDATE),
            ]
        } else {
            &[pass(CLEAR_SEEDS), pass(UPDATE)]
        };
        self.kernel.run(gpu, &self.params, dispatches, &[])?;
        self.pose = Some(reference_from_camera);
        self.seeded = true;
        Ok(())
    }

    /// As [`eidos_depth::DepthFilter::converged`]: the converged seeds'
    /// depth, inlier ratio and measurement count; other pixels empty.
    /// Blocks on the readback.
    pub fn converged(&mut self, gpu: &GpuDevice, out: &mut DepthMap) -> Result<(), String> {
        out.reset(self.width, self.height);
        let pixels = self.width * self.height;
        if !self.seeded || pixels == 0 {
            return Ok(());
        }
        for slot in [OUT_DEPTH, OUT_CONFIDENCE, OUT_VIEWS] {
            self.kernel.reserve(gpu, slot, (pixels * 4) as u64)?;
        }
        let read = self.kernel.run(
            gpu,
            &self.params,
            &[Dispatch {
                entry: CONVERGED,
                groups: pixels.div_ceil(64) as u32,
            }],
            &[
                (OUT_DEPTH, pixels * 4),
                (OUT_CONFIDENCE, pixels * 4),
                (OUT_VIEWS, pixels * 4),
            ],
        )?;
        for (dst, src) in out.depth.iter_mut().zip(read[0].as_chunks::<4>().0) {
            *dst = f32::from_le_bytes(*src);
        }
        for (dst, src) in out.confidence.iter_mut().zip(read[1].as_chunks::<4>().0) {
            *dst = f32::from_le_bytes(*src);
        }
        for (dst, n) in out.views.iter_mut().zip(bytes_u32(&read[2])) {
            *dst = n as u8;
        }
        Ok(())
    }

    /// As [`eidos_depth::DepthFilter::fused`]: the converged depth at its
    /// confidence, and `raw`'s depth at `low_weight` everywhere else.
    pub fn fused(
        &mut self,
        gpu: &GpuDevice,
        raw: &DepthMap,
        low_weight: f32,
        out: &mut DepthMap,
    ) -> Result<(), String> {
        self.converged(gpu, out)?;
        for (i, &d) in raw.depth.iter().enumerate() {
            if out.depth[i] <= 0.0 && d > 0.0 {
                out.depth[i] = d;
                out.confidence[i] = low_weight;
            }
        }
        Ok(())
    }
}
