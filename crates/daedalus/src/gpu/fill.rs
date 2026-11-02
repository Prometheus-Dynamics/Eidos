//! `depth.fill_planes` on the GPU: [`eidos_depth::PlaneFill::fill`] (see
//! `shaders/fill.wgsl`).
//!
//! The gradient, the textureless mask and the regions are the CPU's (the
//! 5x5 mean is summed in the CPU's order; the division by 25 may round
//! differently on a GPU, which moves a pixel at the threshold). The fit
//! differs in two documented ways: a region's band points are taken in scan
//! order where the CPU takes them in its flood's order, so the same RANSAC
//! samples pick other triples, and the fit runs in f32 where the CPU's runs
//! in f64. Both fit the same plane within the fit's tolerance, so a filled
//! depth lands within it of the CPU's, and a region at an acceptance limit
//! (inlier share, photometric mean) can go the other way:
//! `tests/backend_conformance.rs` holds the filled maps to the CPU's.

use eidos_calibration::{CameraCalibration, se3_compose, se3_inverse};
use eidos_depth::{DepthMap, FillReport, PlaneFillConfig, SweepView};

use super::GpuDevice;
use super::consistency::{RayTable, camera_words, pose_rows};
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};

const SOURCE: &str = concat!(
    include_str!("shaders/camera.wgsl"),
    include_str!("shaders/fill.wgsl")
);

/// Neighbour views one fill checks against (the shader's `MAX_VIEWS`).
pub const FILL_MAX_VIEWS: usize = 8;

const PARAMS_LEN: usize = 64 + 4 * 16 + FILL_MAX_VIEWS * 48;

const CLEAR_INFO: usize = 0;
const GRADIENTS: usize = 1;
const TEXTURELESS: usize = 2;
const MERGE: usize = 3;
const COMPRESS: usize = 4;
const STATS: usize = 5;
const REGIONS: usize = 6;

const IMAGES: usize = 0;
const RAYS: usize = 1;
const MAP: usize = 2;
const GRADIENT: usize = 3;
const LABELS: usize = 4;
const INFO: usize = 5;
const REPORT: usize = 6;
const POINTS: usize = 7;
const FILL: usize = 8;

/// The plane fill on the GPU, with its buffers kept across calls.
pub struct GpuPlaneFill {
    config: PlaneFillConfig,
    kernel: ComputeKernel,
    rays: RayTable,
    images: Vec<u8>,
    map: Vec<f32>,
}

impl GpuPlaneFill {
    pub fn new(gpu: &GpuDevice, config: PlaneFillConfig) -> Result<Self, String> {
        Ok(Self {
            config,
            kernel: ComputeKernel::new(
                gpu,
                "eidos.depth.fill",
                SOURCE,
                &[
                    ("clear_info", &[INFO, REPORT, FILL]),
                    ("gradients", &[IMAGES, GRADIENT]),
                    ("textureless", &[GRADIENT, LABELS, REPORT]),
                    ("merge", &[LABELS]),
                    ("compress", &[LABELS]),
                    ("stats", &[MAP, LABELS, INFO]),
                    (
                        "regions",
                        &[IMAGES, RAYS, MAP, LABELS, INFO, REPORT, POINTS, FILL],
                    ),
                ],
                PARAMS_LEN as u64,
                9,
            )?,
            rays: RayTable::default(),
            images: Vec::new(),
            map: Vec::new(),
        })
    }

    pub fn config(&self) -> &PlaneFillConfig {
        &self.config
    }

    /// As [`eidos_depth::PlaneFill::fill`]: fills the textureless regions
    /// of `out` (the sweep's depth of `reference`) from at most
    /// [`FILL_MAX_VIEWS`] `neighbours` of the reference's size. Blocks on
    /// the readback.
    pub fn fill(
        &mut self,
        gpu: &GpuDevice,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        depth_range: (f64, f64),
        out: &mut DepthMap,
    ) -> Result<FillReport, String> {
        let config = self.config;
        if !(1..=8).contains(&config.band)
            || config.min_points < 3
            || (config.tolerance.is_nan() || config.tolerance <= 0.0)
            || config.min_region == 0
        {
            return Err(
                "plane fill needs a band of 1 to 8, at least 3 points and a tolerance".into(),
            );
        }
        let image = reference.image;
        let (width, height) = (image.width(), image.height());
        if width < 5 || height < 5 {
            return Err("plane fill image too small".into());
        }
        if out.width() != width || out.height() != height {
            return Err("plane fill depth map differs in size".into());
        }
        if neighbours.len() > FILL_MAX_VIEWS {
            return Err(format!(
                "plane fill: {} neighbours, at most {FILL_MAX_VIEWS} on the GPU",
                neighbours.len()
            ));
        }
        if neighbours
            .iter()
            .any(|v| v.image.width() != width || v.image.height() != height)
        {
            return Err("plane fill neighbours differ in size on the GPU".into());
        }
        let pixels = width * height;
        let words = pixels.div_ceil(4);
        self.images.clear();
        for view in core::iter::once(&reference).chain(neighbours) {
            for y in 0..height {
                self.images.extend_from_slice(&view.image.line(y)[..width]);
            }
            self.images.resize(self.images.len().next_multiple_of(4), 0);
        }
        self.kernel.write(gpu, IMAGES, &self.images)?;
        if self.rays.update(calibration, width, height) {
            self.kernel.write(gpu, RAYS, &self.rays.bytes)?;
        }
        self.map.clear();
        for i in 0..pixels {
            self.map.extend_from_slice(&[
                out.depth[i],
                out.confidence[i],
                f32::from(out.views[i]),
                0.0,
            ]);
        }
        self.kernel.write(gpu, MAP, &f32_bytes(&self.map))?;
        for (slot, bytes) in [
            (GRADIENT, pixels * 4),
            (LABELS, pixels * 4),
            (INFO, pixels * 24),
            (REPORT, 16),
            (POINTS, pixels * 16),
            (FILL, pixels * 4),
        ] {
            self.kernel.reserve(gpu, slot, bytes as u64)?;
        }

        let mut params = Vec::with_capacity(PARAMS_LEN);
        params.extend_from_slice(&f32_bytes(&camera_words(calibration)));
        let required = config.min_views.min(neighbours.len()).max(1);
        for v in [
            width,
            height,
            neighbours.len(),
            words,
            config.band,
            config.min_points,
            required,
            config.min_region,
        ] {
            params.extend_from_slice(&(v.min(u32::MAX as usize) as u32).to_le_bytes());
        }
        params.extend_from_slice(&f32_bytes(&[
            config.max_gradient,
            config.min_confidence,
            config.tolerance as f32,
            config.max_photometric,
            config.confidence,
            depth_range.0 as f32,
            depth_range.1 as f32,
            0.0,
        ]));
        for view in neighbours {
            let relative = se3_compose(
                se3_inverse(view.reference_from_camera),
                reference.reference_from_camera,
            );
            params.extend_from_slice(&f32_bytes(&pose_rows(&relative)));
        }

        let groups = pixels.div_ceil(64) as u32;
        let pass = |entry| Dispatch { entry, groups };
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                pass(CLEAR_INFO),
                pass(GRADIENTS),
                pass(TEXTURELESS),
                pass(MERGE),
                pass(COMPRESS),
                pass(STATS),
                Dispatch {
                    entry: REGIONS,
                    groups: 1,
                },
            ],
            &[(MAP, pixels * 16), (REPORT, 16)],
        )?;
        for (i, px) in read[0].as_chunks::<16>().0.iter().enumerate() {
            let value = |k: usize| f32::from_le_bytes([px[k], px[k + 1], px[k + 2], px[k + 3]]);
            out.depth[i] = value(0);
            out.confidence[i] = value(4);
            out.views[i] = value(8) as u8;
        }
        let counts: Vec<u32> = bytes_u32(&read[1]).collect();
        Ok(FillReport {
            textureless: counts[0] as usize,
            regions: counts[1] as usize,
            planes: counts[2] as usize,
            filled: counts[3] as usize,
        })
    }
}
