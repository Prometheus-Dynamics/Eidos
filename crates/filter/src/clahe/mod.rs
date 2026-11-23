use crate::validation::validate_luma_dst;
use crate::{Clahe, Clahe64, ClaheConfig, EidosResult, LumaInPlaceArgs};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::validate_writable;
use eidos_frame::worker_scratch::WorkerScratchPool;
mod kernel;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

use eidos_core::time::Instant;
use kernel::*;

const CLAHE_HISTOGRAM_SCAN_THRESHOLD: usize = 32;
const CLAHE_FULL_SCAN_TILE_PIXELS: usize = 1024;
const CLAHE_SMALL_TOTAL_MAX: usize = 64;
const CLAHE_SMALL_EQUALIZE_TABLE: [[u8; CLAHE_SMALL_TOTAL_MAX + 1]; CLAHE_SMALL_TOTAL_MAX + 1] =
    build_small_equalize_table();
const CLAHE_PATHS: &[CvPathDeclaration] = &[clahe_path(FourCc::R8), clahe_path(FourCc::GREY)];
const CLAHE_64_PATHS: &[CvPathDeclaration] =
    &[clahe_64_path(FourCc::R8), clahe_64_path(FourCc::GREY)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ClaheStageTimings {
    histogram_ns: u128,
    clip_ns: u128,
    redistribute_ns: u128,
    output_ns: u128,
    clear_ns: u128,
}

const fn clahe_path(format: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::FilterClahe,
        CvPathKind::Native,
        format,
        format,
        1,
        1,
    )
    .with_scratch(true)
}

const fn clahe_64_path(format: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::FilterClahe64,
        CvPathKind::Native,
        format,
        format,
        1,
        1,
    )
    .with_scratch(true)
}

impl Clahe {
    pub fn new(config: ClaheConfig) -> Self {
        Self {
            config,
            histogram: [0; 256],
            table: [0; 256],
            touched_bins: Vec::with_capacity(256),
            parallel: WorkerScratchPool::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterClahe),
        }
    }

    pub fn config(&self) -> ClaheConfig {
        self.config
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.histogram)
            + core::mem::size_of_val(&self.table)
            + self.touched_bins.capacity() * core::mem::size_of::<u8>()
            + self.parallel.retained_bytes(|scratch| {
                core::mem::size_of::<ClaheScratch>() + scratch.touched_bins.capacity()
            })
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CLAHE_PATHS
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let shape = args.frame.as_frame().plane_shape(0)?;
        let width = shape.width;
        let height = shape.height;
        if self.path_policy() == CvPathPolicy::RequireNative
            && !matches!(descriptor.fourcc, FourCc::R8 | FourCc::GREY)
        {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, CvPathKind::Unsupported);
            self.metrics.finish(timer);
            return Err(EidosError::UnsupportedFormat {
                fourcc: descriptor.fourcc,
            });
        }
        self.metrics.select_path(CvPathKind::Native);
        let tile_width = self.config.tile_width.max(1) as usize;
        let tile_height = self.config.tile_height.max(1) as usize;
        let tiles_y = height.div_ceil(tile_height);
        let collect_stage_timings = self.metrics.level().records_detailed();
        let mut stage_timings = ClaheStageTimings::default();

        let executor = if row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
            // Tile bands are independent: each task equalizes whole bands.
            let clip_limit = self.config.clip_limit;
            let pool = &self.parallel;
            let report = row_execution::for_each_visible_band_mut_with_state(
                args.frame.as_frame_mut(),
                0,
                tile_height,
                || (pool.take_for_task(Default::default, |_| true), true),
                |(scratch, fresh), _, mut band| {
                    let ClaheScratch {
                        histogram,
                        table,
                        touched_bins,
                    } = &mut **scratch;
                    if core::mem::take(fresh) {
                        histogram.fill(0);
                    }
                    let (stride, rows) = (band.stride(), band.len());
                    clahe_band(
                        clip_limit,
                        band.data_mut(),
                        stride,
                        ClaheBand {
                            width,
                            tile_width,
                            y0: 0,
                            y1: rows,
                        },
                        (histogram, table, touched_bins),
                        &mut ClaheStageTimings::default(),
                        false,
                    )
                },
            )?;
            ExecutionSummary::from(report)
        } else {
            let mutability = args.frame.as_frame().mutability();
            let mut write = args
                .frame
                .as_frame_mut()
                .write()
                .ok_or(EidosError::FrameNotWritable { mutability })?;
            let Some(plane) = write.plane(0) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "CLAHE frame has no luma plane",
                });
            };
            let stride = plane.stride;
            let data = plane.data;
            for tile_y in 0..tiles_y {
                let y0 = tile_y * tile_height;
                clahe_band(
                    self.config.clip_limit,
                    data,
                    stride,
                    ClaheBand {
                        width,
                        tile_width,
                        y0,
                        y1: y0.saturating_add(tile_height).min(height),
                    },
                    (&mut self.histogram, &mut self.table, &mut self.touched_bins),
                    &mut stage_timings,
                    collect_stage_timings,
                )?;
            }
            ExecutionSummary::serial()
        };
        executor.record_into(&mut self.metrics);
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        // Every route maps tiles with scalar code.
        crate::backend::note_route_pixels(eidos_core::CvBackendKind::ScalarSpecialized, pixels);
        self.metrics.record_pixels(pixels, pixels);
        self.metrics.record_io_bytes(pixels, pixels);
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
        self.metrics
            .record_stage_timing(1, stage_timings.histogram_ns);
        self.metrics.record_stage_timing(2, stage_timings.clip_ns);
        self.metrics
            .record_stage_timing(3, stage_timings.redistribute_ns);
        self.metrics.record_stage_timing(4, stage_timings.output_ns);
        self.metrics.record_stage_timing(5, stage_timings.clear_ns);
        self.metrics.finish(timer);
        Ok(())
    }
}

impl Clahe64 {
    pub fn new(config: ClaheConfig) -> Self {
        Self {
            config,
            histogram: [0; 64],
            table: [0; 64],
            touched_bins: Vec::with_capacity(64),
            parallel: WorkerScratchPool::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterClahe64),
        }
    }

    pub fn config(&self) -> ClaheConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.histogram)
            + core::mem::size_of_val(&self.table)
            + self.touched_bins.capacity() * core::mem::size_of::<u8>()
            + self.parallel.retained_bytes(|scratch| {
                core::mem::size_of::<Clahe64Scratch>() + scratch.touched_bins.capacity()
            })
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CLAHE_64_PATHS
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        let shape = args.frame.as_frame().plane_shape(0)?;
        let width = shape.width;
        let height = shape.height;
        if self.path_policy() == CvPathPolicy::RequireNative
            && !matches!(descriptor.fourcc, FourCc::R8 | FourCc::GREY)
        {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, CvPathKind::Unsupported);
            self.metrics.finish(timer);
            return Err(EidosError::UnsupportedFormat {
                fourcc: descriptor.fourcc,
            });
        }
        self.metrics.select_path(CvPathKind::Native);
        let tile_width = self.config.tile_width.max(1) as usize;
        let tile_height = self.config.tile_height.max(1) as usize;
        let tiles_y = height.div_ceil(tile_height);
        let executor = if row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
            // Tile bands are independent: each task equalizes whole bands.
            let clip_limit = self.config.clip_limit;
            let pool = &self.parallel;
            let report = row_execution::for_each_visible_band_mut_with_state(
                args.frame.as_frame_mut(),
                0,
                tile_height,
                || (pool.take_for_task(Default::default, |_| true), true),
                |(scratch, fresh), _, mut band| {
                    let Clahe64Scratch {
                        histogram,
                        table,
                        touched_bins,
                    } = &mut **scratch;
                    if core::mem::take(fresh) {
                        histogram.fill(0);
                    }
                    let (stride, rows) = (band.stride(), band.len());
                    clahe_64_band(
                        clip_limit,
                        band.data_mut(),
                        stride,
                        ClaheBand {
                            width,
                            tile_width,
                            y0: 0,
                            y1: rows,
                        },
                        (histogram, table, touched_bins),
                    )
                },
            )?;
            ExecutionSummary::from(report)
        } else {
            let mutability = args.frame.as_frame().mutability();
            let mut write = args
                .frame
                .as_frame_mut()
                .write()
                .ok_or(EidosError::FrameNotWritable { mutability })?;
            let Some(plane) = write.plane(0) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "CLAHE 64-bin frame has no luma plane",
                });
            };
            let stride = plane.stride;
            let data = plane.data;
            for tile_y in 0..tiles_y {
                let y0 = tile_y * tile_height;
                clahe_64_band(
                    self.config.clip_limit,
                    data,
                    stride,
                    ClaheBand {
                        width,
                        tile_width,
                        y0,
                        y1: y0.saturating_add(tile_height).min(height),
                    },
                    (&mut self.histogram, &mut self.table, &mut self.touched_bins),
                )?;
            }
            ExecutionSummary::serial()
        };
        executor.record_into(&mut self.metrics);
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        // Every route maps tiles with scalar code.
        crate::backend::note_route_pixels(eidos_core::CvBackendKind::ScalarSpecialized, pixels);
        self.metrics.record_pixels(pixels, pixels);
        self.metrics.record_io_bytes(pixels, pixels);
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
        self.metrics.finish(timer);
        Ok(())
    }
}

/// The rows `y0..y1` of one tile band and its tile grid.
#[derive(Clone, Copy)]
struct ClaheBand {
    width: usize,
    tile_width: usize,
    y0: usize,
    y1: usize,
}

/// One worker's 256-bin CLAHE scratch, pooled by the op.
pub(crate) struct ClaheScratch {
    histogram: [u32; 256],
    table: [u8; 256],
    touched_bins: Vec<u8>,
}

impl Default for ClaheScratch {
    fn default() -> Self {
        Self {
            histogram: [0; 256],
            table: [0; 256],
            touched_bins: Vec::with_capacity(256),
        }
    }
}

/// Equalizes every tile of one band of `data` (rows `stride` apart); the
/// histogram is left cleared.
fn clahe_band(
    clip_limit: u32,
    data: &mut [u8],
    stride: usize,
    band: ClaheBand,
    scratch: (&mut [u32; 256], &mut [u8; 256], &mut Vec<u8>),
    stage_timings: &mut ClaheStageTimings,
    collect: bool,
) -> EidosResult<()> {
    let ClaheBand {
        width,
        tile_width,
        y0,
        y1,
    } = band;
    let (histogram, table, touched_bins) = scratch;
    for tile_x in 0..width.div_ceil(tile_width) {
        let x0 = tile_x * tile_width;
        let x1 = x0.saturating_add(tile_width).min(width);
        let tile = ClaheTile::new(x0, y0, x1, y1);
        let tile_total = tile.area_pixels_u32();
        let stage = collect.then(Instant::now);
        if tile.is_8x8() {
            build_tile_histogram_8x8(&data[..], stride, tile, histogram, touched_bins)?;
        } else {
            build_tile_histogram(&data[..], stride, tile, histogram, touched_bins)?;
        }
        if let Some(stage) = stage {
            stage_timings.histogram_ns = stage_timings
                .histogram_ns
                .saturating_add(stage.elapsed().as_nanos());
        }
        let table_changes_touched_values = build_touched_equalize_table(
            histogram,
            touched_bins,
            tile_total,
            clip_limit,
            table,
            stage_timings,
            collect,
        );
        let stage = collect.then(Instant::now);
        if table_changes_touched_values {
            if tile.is_8x8() {
                apply_tile_table_8x8(data, stride, tile, table)?;
            } else {
                apply_tile_table(data, stride, tile, table)?;
            }
        }
        if let Some(stage) = stage {
            stage_timings.output_ns = stage_timings
                .output_ns
                .saturating_add(stage.elapsed().as_nanos());
        }
        let stage = collect.then(Instant::now);
        clear_touched_histogram(histogram, touched_bins);
        if let Some(stage) = stage {
            stage_timings.clear_ns = stage_timings
                .clear_ns
                .saturating_add(stage.elapsed().as_nanos());
        }
    }
    Ok(())
}

/// One worker's 64-bin CLAHE scratch, pooled by the op.
pub(crate) struct Clahe64Scratch {
    histogram: [u32; 64],
    table: [u8; 64],
    touched_bins: Vec<u8>,
}

impl Default for Clahe64Scratch {
    fn default() -> Self {
        Self {
            histogram: [0; 64],
            table: [0; 64],
            touched_bins: Vec::with_capacity(64),
        }
    }
}

/// [`clahe_band`] for the 64-bin variant.
// Out of line, so the metrics code of the op's `apply` does not share
// its register allocation: inlined, a change in eidos-core's metrics spilled
// a loop constant here (op-metrics head-to-head).
#[inline(never)]
fn clahe_64_band(
    clip_limit: u32,
    data: &mut [u8],
    stride: usize,
    band: ClaheBand,
    scratch: (&mut [u32; 64], &mut [u8; 64], &mut Vec<u8>),
) -> EidosResult<()> {
    let ClaheBand {
        width,
        tile_width,
        y0,
        y1,
    } = band;
    let (histogram, table, touched_bins) = scratch;
    for tile_x in 0..width.div_ceil(tile_width) {
        let x0 = tile_x * tile_width;
        let x1 = x0.saturating_add(tile_width).min(width);
        let tile = ClaheTile::new(x0, y0, x1, y1);
        let tile_total = tile.area_pixels_u32();
        if tile.is_8x8() {
            build_tile_histogram_64_8x8(&data[..], stride, tile, histogram, touched_bins)?;
        } else {
            build_tile_histogram_64(&data[..], stride, tile, histogram, touched_bins)?;
        }
        let table_changes_touched_values =
            build_touched_equalize_table_64(histogram, touched_bins, tile_total, clip_limit, table);
        if table_changes_touched_values && tile.is_8x8() {
            apply_tile_table_64_8x8(data, stride, tile, table)?;
        } else if table_changes_touched_values {
            apply_tile_table_64(data, stride, tile, table)?;
        }
        clear_touched_histogram_64(histogram, touched_bins);
    }
    Ok(())
}

eidos_core::impl_cv_instrumented_op!(Clahe, CvOperationId::FilterClahe);

eidos_core::impl_cv_instrumented_op!(Clahe64, CvOperationId::FilterClahe64);
