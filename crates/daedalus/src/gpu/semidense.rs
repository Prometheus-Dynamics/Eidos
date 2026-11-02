//! `depth.semidense` on the GPU: [`eidos_depth::SemiDenseFilter`] with its
//! seeds kept on the GPU (see `shaders/semidense.wgsl`).
//!
//! A reference keyframe picks each cell's highest-gradient pixel, carries
//! the previous reference's seeds (the lowest variance wins a pixel, and a
//! cell, of equal ones the first in raster order, by two atomic minimums),
//! and lists the active pixels in raster order (a block prefix sum), so the
//! round robin refines the CPU's seeds in the CPU's order. A frame refines
//! its budget of seeds, one invocation each. The epipolar search, the NCC
//! and the fold run in f32 where the CPU's run in f64 (the fold's spread in
//! its cancellation-free form), so a seed's estimate agrees to f32 rounding
//! and a search at a limit (a candidate at the frame's edge, a match at the
//! NCC threshold, a carry at half a pixel) can go the other way:
//! `tests/backend_conformance.rs` holds the converged maps to the CPU's.

use eidos_calibration::{CameraCalibration, Se3Transform, se3_compose, se3_inverse};
use eidos_depth::{DepthMap, SemiDenseConfig, UpdateReport};
use eidos_frame::BorrowedLuma;

use super::GpuDevice;
use super::consistency::{RayTable, camera_words, pose_rows};
use super::kernel::{ComputeKernel, Dispatch, bytes_u32, f32_bytes};

const SOURCE: &str = concat!(
    include_str!("shaders/camera.wgsl"),
    include_str!("shaders/semidense.wgsl")
);

const PARAMS_LEN: usize = 64 + 8 * 16 + 48;

// Entry points, in `ComputeKernel` order.
const CLEAR_CELLS: usize = 0;
const PICK: usize = 1;
const CARRY_CLEAR: usize = 2;
const CARRY_SCATTER: usize = 3;
const CARRY_BID: usize = 4;
const CARRY_GATHER: usize = 5;
const CLEAR_SEEDS: usize = 6;
const KEEP_BID: usize = 7;
const KEEP_WIN: usize = 8;
const BUILD: usize = 9;
const COUNT_BLOCKS: usize = 10;
const SCAN_BLOCKS: usize = 11;
const EMIT_ACTIVE: usize = 12;
const BEGIN_UPDATE: usize = 13;
const UPDATE: usize = 14;
const CONVERGED: usize = 15;

// Slots (see the shader).
const REFERENCE: usize = 0;
const FRAME: usize = 1;
const RAYS: usize = 2;
const SEEDS: usize = 3;
const META: usize = 4;
const CANDIDATES: usize = 5;
const CANDIDATE_META: usize = 6;
const KEYS: usize = 7;
const WINNERS: usize = 8;
const CELLS: usize = 9;
const ACTIVE: usize = 10;
const COUNTERS: usize = 11;
const OUT_DEPTH: usize = 12;
const OUT_CONFIDENCE: usize = 13;
const OUT_VIEWS: usize = 14;
const OUT_DEVIATION: usize = 15;

/// Most pixels of a reference (the cell pick's index field, 23 bits).
pub const SEMIDENSE_MAX_PIXELS: usize = 1 << 23;

/// The semi-dense depth filter on the GPU (as
/// [`eidos_depth::SemiDenseFilter`]).
pub struct GpuSemiDense {
    config: SemiDenseConfig,
    kernel: ComputeKernel,
    rays: RayTable,
    width: usize,
    height: usize,
    /// Whether the GPU holds seeds of `width x height`.
    seeded: bool,
    reference_pose: Option<Se3Transform>,
    calibration: Option<CameraCalibration>,
    active: usize,
    cursor: usize,
    frame: u32,
    tight: Vec<u8>,
}

impl GpuSemiDense {
    pub fn new(gpu: &GpuDevice, config: SemiDenseConfig) -> Result<Self, String> {
        let kernel = ComputeKernel::new(
            gpu,
            "eidos.depth.semidense",
            SOURCE,
            &[
                ("clear_cells", &[CELLS]),
                ("pick", &[REFERENCE, CELLS]),
                ("carry_clear", &[KEYS, WINNERS]),
                (
                    "carry_scatter",
                    &[RAYS, SEEDS, META, CANDIDATES, CANDIDATE_META, KEYS],
                ),
                ("carry_bid", &[CANDIDATES, CANDIDATE_META, KEYS, WINNERS]),
                (
                    "carry_gather",
                    &[SEEDS, META, CANDIDATES, CANDIDATE_META, WINNERS],
                ),
                ("clear_seeds", &[SEEDS, META]),
                ("keep_bid", &[SEEDS, CELLS]),
                ("keep_win", &[SEEDS, CELLS]),
                ("build", &[SEEDS, META, CELLS]),
                ("count_blocks", &[SEEDS, COUNTERS]),
                ("scan_blocks", &[COUNTERS]),
                ("emit_active", &[SEEDS, ACTIVE, COUNTERS]),
                ("begin_update", &[COUNTERS]),
                (
                    "update",
                    &[REFERENCE, FRAME, RAYS, SEEDS, META, ACTIVE, COUNTERS],
                ),
                (
                    "converged",
                    &[
                        SEEDS,
                        META,
                        OUT_DEPTH,
                        OUT_CONFIDENCE,
                        OUT_VIEWS,
                        OUT_DEVIATION,
                    ],
                ),
            ],
            PARAMS_LEN as u64,
            16,
        )?;
        Ok(Self {
            config,
            kernel,
            rays: RayTable::default(),
            width: 0,
            height: 0,
            seeded: false,
            reference_pose: None,
            calibration: None,
            active: 0,
            cursor: 0,
            frame: 0,
            tight: Vec::new(),
        })
    }

    pub fn config(&self) -> &SemiDenseConfig {
        &self.config
    }

    /// Forgets every seed and the reference.
    pub fn reset(&mut self) {
        self.reference_pose = None;
        self.seeded = false;
        self.active = 0;
        self.cursor = 0;
    }

    /// The active pixels of the reference.
    pub fn active_count(&self) -> usize {
        self.active
    }

    /// Frames seen so far.
    pub fn frame(&self) -> u32 {
        self.frame
    }

    fn cells(&self) -> (usize, usize) {
        let cell = self.config.cell_px.max(1);
        let across = self.width.div_ceil(cell);
        (across, across * self.height.div_ceil(cell))
    }

    fn blocks(&self) -> usize {
        (self.width * self.height).div_ceil(256)
    }

    fn params(
        &self,
        calibration: &CameraCalibration,
        motion: &Se3Transform,
        budget: usize,
    ) -> Vec<u8> {
        let c = &self.config;
        let (across, cells) = self.cells();
        let (rho_min, rho_max) = (1.0 / c.max_depth, 1.0 / c.min_depth);
        let half = 0.25 * (rho_max - rho_min);
        let mut params = Vec::with_capacity(PARAMS_LEN);
        params.extend_from_slice(&f32_bytes(&camera_words(calibration)));
        let words = [
            self.width,
            self.height,
            across,
            cells,
            c.cell_px.max(1),
            c.samples,
            c.passes,
            usize::from(c.pattern_px.max(1)) | usize::from(c.patch.min(1)) << 8,
            usize::from(c.reset_after),
            self.frame as usize,
            self.active,
            self.cursor,
            budget,
            self.blocks(),
            0,
            0,
        ];
        for v in words {
            params.extend_from_slice(&(v.min(u32::MAX as usize) as u32).to_le_bytes());
        }
        params.extend_from_slice(&f32_bytes(&[
            rho_min as f32,
            rho_max as f32,
            c.search_sigmas,
            c.search_px,
            c.min_ncc,
            c.geometry_px,
            c.photometry_px,
            c.converged_rel,
            c.min_inlier,
            c.prior_shape,
            c.reset_inlier,
            c.carry_inlier,
            c.gradient,
            (0.5 * (rho_min + rho_max)) as f32,
            (half * half) as f32,
            0.0,
        ]));
        params.extend_from_slice(&f32_bytes(&pose_rows(motion)));
        params
    }

    fn upload(
        &mut self,
        gpu: &GpuDevice,
        slot: usize,
        image: BorrowedLuma<'_>,
    ) -> Result<(), String> {
        self.tight.clear();
        for y in 0..image.height() {
            self.tight
                .extend_from_slice(&image.line(y)[..image.width()]);
        }
        self.kernel.write(gpu, slot, &self.tight)
    }

    /// As [`eidos_depth::SemiDenseFilter::set_reference`]: makes `image`,
    /// seen from `reference_from_camera`, the reference keyframe, carrying
    /// the previous reference's seeds into it. Blocks on the active count's
    /// readback.
    pub fn set_reference(
        &mut self,
        gpu: &GpuDevice,
        calibration: &CameraCalibration,
        image: BorrowedLuma<'_>,
        reference_from_camera: Se3Transform,
    ) -> Result<(), String> {
        let (width, height) = (image.width(), image.height());
        if width * height > SEMIDENSE_MAX_PIXELS {
            return Err(format!(
                "semi-dense reference of {width}x{height}: at most {SEMIDENSE_MAX_PIXELS} pixels on the GPU"
            ));
        }
        if (width, height) != (self.width, self.height) {
            self.reset();
            self.width = width;
            self.height = height;
        }
        let pixels = width * height;
        if pixels == 0 {
            self.reference_pose = Some(reference_from_camera);
            self.frame += 1;
            return Ok(());
        }
        if self.rays.update(calibration, width, height) {
            self.kernel.write(gpu, RAYS, &self.rays.bytes)?;
        }
        self.upload(gpu, REFERENCE, image)?;
        let (_, cells) = self.cells();
        for (slot, bytes) in [
            (SEEDS, pixels * 16),
            (META, pixels * 8),
            (CANDIDATES, pixels * 16),
            (CANDIDATE_META, pixels * 16),
            (KEYS, pixels * 4),
            (WINNERS, pixels * 4),
            (CELLS, cells * 12),
            (ACTIVE, pixels * 4),
            (COUNTERS, (4 + self.blocks()) * 4),
        ] {
            self.kernel.reserve(gpu, slot, bytes as u64)?;
        }
        let carried = match (self.reference_pose, self.seeded) {
            (Some(previous), true) => {
                Some(se3_compose(se3_inverse(reference_from_camera), previous))
            }
            _ => None,
        };
        let params = self.params(calibration, &carried.unwrap_or(reference_from_camera), 0);
        let groups = pixels.div_ceil(64) as u32;
        let pass = |entry| Dispatch { entry, groups };
        let mut dispatches = vec![
            Dispatch {
                entry: CLEAR_CELLS,
                groups: cells.div_ceil(64) as u32,
            },
            pass(PICK),
        ];
        if carried.is_some() {
            dispatches.extend([
                pass(CARRY_CLEAR),
                pass(CARRY_SCATTER),
                pass(CARRY_BID),
                pass(CARRY_GATHER),
            ]);
        } else {
            dispatches.push(pass(CLEAR_SEEDS));
        }
        let blocks = self.blocks() as u32;
        dispatches.extend([
            pass(KEEP_BID),
            pass(KEEP_WIN),
            pass(BUILD),
            Dispatch {
                entry: COUNT_BLOCKS,
                groups: blocks,
            },
            Dispatch {
                entry: SCAN_BLOCKS,
                groups: 1,
            },
            Dispatch {
                entry: EMIT_ACTIVE,
                groups: blocks,
            },
        ]);
        let read = self
            .kernel
            .run(gpu, &params, &dispatches, &[(COUNTERS, 4)])?;
        self.active = bytes_u32(&read[0]).next().unwrap_or(0) as usize;
        self.seeded = true;
        self.calibration = Some(*calibration);
        self.reference_pose = Some(reference_from_camera);
        self.cursor %= self.active.max(1);
        self.frame += 1;
        Ok(())
    }

    /// As [`eidos_depth::SemiDenseFilter::update`]: refines up to
    /// `max_pixels` seeds (round robin) against `image`, the frame seen from
    /// `reference_from_camera`. Blocks on the report's readback.
    pub fn update(
        &mut self,
        gpu: &GpuDevice,
        calibration: &CameraCalibration,
        image: BorrowedLuma<'_>,
        reference_from_camera: Se3Transform,
    ) -> Result<UpdateReport, String> {
        self.frame += 1;
        let Some(reference_pose) = self.reference_pose else {
            return Ok(UpdateReport::default());
        };
        if (image.width(), image.height()) != (self.width, self.height) || self.active == 0 {
            return Ok(UpdateReport::default());
        }
        if self.rays.update(calibration, self.width, self.height) {
            self.kernel.write(gpu, RAYS, &self.rays.bytes)?;
        }
        self.upload(gpu, FRAME, image)?;
        let motion = se3_compose(se3_inverse(reference_from_camera), reference_pose);
        let budget = self.config.max_pixels.min(self.active);
        let params = self.params(calibration, &motion, budget);
        let read = self.kernel.run(
            gpu,
            &params,
            &[
                Dispatch {
                    entry: BEGIN_UPDATE,
                    groups: 1,
                },
                Dispatch {
                    entry: UPDATE,
                    groups: budget.div_ceil(64) as u32,
                },
            ],
            &[(COUNTERS, 12)],
        )?;
        self.cursor = (self.cursor + budget) % self.active;
        let counts: Vec<u32> = bytes_u32(&read[0]).collect();
        Ok(UpdateReport {
            refined: counts[1] as usize,
            matched: counts[2] as usize,
        })
    }

    /// As [`eidos_depth::SemiDenseFilter::converged`]: the converged seeds'
    /// depth, inlier ratio, measurement count and relative deviation.
    /// Blocks on the readback.
    pub fn converged(
        &mut self,
        gpu: &GpuDevice,
        out: &mut DepthMap,
        deviation: &mut Vec<f32>,
    ) -> Result<(), String> {
        out.reset(self.width, self.height);
        let pixels = self.width * self.height;
        deviation.clear();
        deviation.resize(pixels, 0.0);
        let Some((calibration, pose)) = self
            .calibration
            .zip(self.reference_pose)
            .filter(|_| self.seeded && pixels > 0)
        else {
            return Ok(());
        };
        for slot in [OUT_DEPTH, OUT_CONFIDENCE, OUT_VIEWS, OUT_DEVIATION] {
            self.kernel.reserve(gpu, slot, (pixels * 4) as u64)?;
        }
        // The motion is not read here.
        let params = self.params(&calibration, &pose, 0);
        let read = self.kernel.run(
            gpu,
            &params,
            &[Dispatch {
                entry: CONVERGED,
                groups: pixels.div_ceil(64) as u32,
            }],
            &[
                (OUT_DEPTH, pixels * 4),
                (OUT_CONFIDENCE, pixels * 4),
                (OUT_VIEWS, pixels * 4),
                (OUT_DEVIATION, pixels * 4),
            ],
        )?;
        let floats = |bytes: &[u8], dst: &mut [f32]| {
            for (d, s) in dst.iter_mut().zip(bytes.as_chunks::<4>().0) {
                *d = f32::from_le_bytes(*s);
            }
        };
        floats(&read[0], &mut out.depth);
        floats(&read[1], &mut out.confidence);
        for (d, n) in out.views.iter_mut().zip(bytes_u32(&read[2])) {
            *d = n as u8;
        }
        floats(&read[3], deviation);
        Ok(())
    }
}
