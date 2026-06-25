use crate::validation::validate_luma_dst;
use crate::{Clahe, Clahe64, ClaheConfig, EidosResult, LumaInPlaceArgs};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_writable;
mod kernel;

use kernel::*;
use std::time::Instant;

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
        std::mem::size_of_val(&self.histogram)
            + std::mem::size_of_val(&self.table)
            + self.touched_bins.capacity() * std::mem::size_of::<u8>()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CLAHE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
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
        let tiles_x = width.div_ceil(tile_width);
        let tiles_y = height.div_ceil(tile_height);
        let mut planes = args.frame.as_frame_mut().planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "CLAHE frame has no luma plane",
            });
        };
        let stride = plane.stride();
        let data = plane.data();
        let collect_stage_timings = self.metrics.level().records_detailed();
        let mut stage_timings = ClaheStageTimings::default();

        for tile_y in 0..tiles_y {
            for tile_x in 0..tiles_x {
                let x0 = tile_x * tile_width;
                let y0 = tile_y * tile_height;
                let x1 = x0.saturating_add(tile_width).min(width);
                let y1 = y0.saturating_add(tile_height).min(height);
                let tile = ClaheTile::new(x0, y0, x1, y1);
                let tile_total = tile.area_pixels_u32();
                let stage = collect_stage_timings.then(Instant::now);
                if tile.is_8x8() {
                    build_tile_histogram_8x8(
                        &data[..],
                        stride,
                        tile,
                        &mut self.histogram,
                        &mut self.touched_bins,
                    )?;
                } else {
                    build_tile_histogram(
                        &data[..],
                        stride,
                        tile,
                        &mut self.histogram,
                        &mut self.touched_bins,
                    )?;
                }
                if let Some(stage) = stage {
                    stage_timings.histogram_ns = stage_timings
                        .histogram_ns
                        .saturating_add(stage.elapsed().as_nanos());
                }
                let table_changes_touched_values = build_touched_equalize_table(
                    &self.histogram,
                    &mut self.touched_bins,
                    tile_total,
                    self.config.clip_limit,
                    &mut self.table,
                    &mut stage_timings,
                    collect_stage_timings,
                );
                let stage = collect_stage_timings.then(Instant::now);
                if table_changes_touched_values {
                    if tile.is_8x8() {
                        apply_tile_table_8x8(data, stride, tile, &self.table)?;
                    } else {
                        apply_tile_table(data, stride, tile, &self.table)?;
                    }
                }
                if let Some(stage) = stage {
                    stage_timings.output_ns = stage_timings
                        .output_ns
                        .saturating_add(stage.elapsed().as_nanos());
                }
                let stage = collect_stage_timings.then(Instant::now);
                clear_touched_histogram(&mut self.histogram, &self.touched_bins);
                if let Some(stage) = stage {
                    stage_timings.clear_ns = stage_timings
                        .clear_ns
                        .saturating_add(stage.elapsed().as_nanos());
                }
            }
        }
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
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
            metrics: CvMetricsState::new(CvOperationId::FilterClahe64),
        }
    }

    pub fn config(&self) -> ClaheConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histogram)
            + std::mem::size_of_val(&self.table)
            + self.touched_bins.capacity() * std::mem::size_of::<u8>()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CLAHE_64_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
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
        let tiles_x = width.div_ceil(tile_width);
        let tiles_y = height.div_ceil(tile_height);
        let mut planes = args.frame.as_frame_mut().planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "CLAHE 64-bin frame has no luma plane",
            });
        };
        let stride = plane.stride();
        let data = plane.data();

        for tile_y in 0..tiles_y {
            for tile_x in 0..tiles_x {
                let x0 = tile_x * tile_width;
                let y0 = tile_y * tile_height;
                let x1 = x0.saturating_add(tile_width).min(width);
                let y1 = y0.saturating_add(tile_height).min(height);
                let tile = ClaheTile::new(x0, y0, x1, y1);
                let tile_total = tile.area_pixels_u32();
                if tile.is_8x8() {
                    build_tile_histogram_64_8x8(
                        &data[..],
                        stride,
                        tile,
                        &mut self.histogram,
                        &mut self.touched_bins,
                    )?;
                } else {
                    build_tile_histogram_64(
                        &data[..],
                        stride,
                        tile,
                        &mut self.histogram,
                        &mut self.touched_bins,
                    )?;
                }
                let table_changes_touched_values = build_touched_equalize_table_64(
                    &self.histogram,
                    &mut self.touched_bins,
                    tile_total,
                    self.config.clip_limit,
                    &mut self.table,
                );
                if table_changes_touched_values && tile.is_8x8() {
                    apply_tile_table_64_8x8(data, stride, tile, &self.table)?;
                } else if table_changes_touched_values {
                    apply_tile_table_64(data, stride, tile, &self.table)?;
                }
                clear_touched_histogram_64(&mut self.histogram, &self.touched_bins);
            }
        }
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        self.metrics.record_pixels(pixels, pixels);
        self.metrics.record_io_bytes(pixels, pixels);
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
        self.metrics.finish(timer);
        Ok(())
    }
}

impl CvInstrumentedOp for Clahe {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterClahe
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

impl CvInstrumentedOp for Clahe64 {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterClahe64
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}
