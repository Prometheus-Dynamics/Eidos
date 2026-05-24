use crate::validation::validate_luma_dst;
use crate::{Clahe, Clahe64, ClaheConfig, EidosResult, LumaInPlaceArgs};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_writable;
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
                let tile_total = ((x1 - x0) * (y1 - y0)) as u32;
                let stage = collect_stage_timings.then(Instant::now);
                if x1 - x0 == 8 && y1 - y0 == 8 {
                    build_tile_histogram_8x8(
                        &data[..],
                        stride,
                        x0,
                        y0,
                        &mut self.histogram,
                        &mut self.touched_bins,
                    )?;
                } else {
                    build_tile_histogram(
                        &data[..],
                        stride,
                        x0,
                        y0,
                        x1,
                        y1,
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
                    if x1 - x0 == 8 && y1 - y0 == 8 {
                        apply_tile_table_8x8(data, stride, x0, y0, &self.table)?;
                    } else {
                        apply_tile_table(data, stride, x0, y0, x1, y1, &self.table)?;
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
                let tile_total = ((x1 - x0) * (y1 - y0)) as u32;
                if x1 - x0 == 8 && y1 - y0 == 8 {
                    build_tile_histogram_64_8x8(
                        &data[..],
                        stride,
                        x0,
                        y0,
                        &mut self.histogram,
                        &mut self.touched_bins,
                    )?;
                } else {
                    build_tile_histogram_64(
                        &data[..],
                        stride,
                        x0,
                        y0,
                        x1,
                        y1,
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
                if table_changes_touched_values && x1 - x0 == 8 && y1 - y0 == 8 {
                    apply_tile_table_64_8x8(data, stride, x0, y0, &self.table)?;
                } else if table_changes_touched_values {
                    apply_tile_table_64(data, stride, x0, y0, x1, y1, &self.table)?;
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

fn build_tile_histogram_64(
    data: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    histogram: &mut [u32; 64],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    touched_bins.clear();
    let tile_width = x1 - x0;
    for y in y0..y1 {
        let row_start = y * stride + x0;
        let row = data.get(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE 64-bin tile source row is outside frame data",
            },
        )?;
        for value in row {
            touch_histogram_64_bin(*value, histogram, touched_bins);
        }
    }
    Ok(())
}

fn build_tile_histogram_64_8x8(
    data: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    histogram: &mut [u32; 64],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    let end = y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 64-bin 8x8 tile source is outside frame data",
        });
    }
    touched_bins.clear();
    for y in y0..y0 + 8 {
        let start = y * stride + x0;
        accumulate_histogram_64_row_8(&data[start..start + 8], histogram, touched_bins);
    }
    Ok(())
}

#[inline(always)]
fn accumulate_histogram_64_row_8(
    row: &[u8],
    histogram: &mut [u32; 64],
    touched_bins: &mut Vec<u8>,
) {
    debug_assert_eq!(row.len(), 8);
    touch_histogram_64_bin(row[0], histogram, touched_bins);
    touch_histogram_64_bin(row[1], histogram, touched_bins);
    touch_histogram_64_bin(row[2], histogram, touched_bins);
    touch_histogram_64_bin(row[3], histogram, touched_bins);
    touch_histogram_64_bin(row[4], histogram, touched_bins);
    touch_histogram_64_bin(row[5], histogram, touched_bins);
    touch_histogram_64_bin(row[6], histogram, touched_bins);
    touch_histogram_64_bin(row[7], histogram, touched_bins);
}

#[inline(always)]
fn touch_histogram_64_bin(value: u8, histogram: &mut [u32; 64], touched_bins: &mut Vec<u8>) {
    let bin = value >> 2;
    let count = &mut histogram[bin as usize];
    if *count == 0 {
        touched_bins.push(bin);
    }
    *count += 1;
}

fn build_touched_equalize_table_64(
    histogram: &[u32; 64],
    touched_bins: &mut Vec<u8>,
    total: u32,
    clip_limit: u32,
    table: &mut [u8; 64],
) -> bool {
    if touched_bins.is_empty() {
        return false;
    }
    touched_bins.sort_unstable();
    if total == 0 {
        return false;
    }
    let mut excess = 0u32;
    let mut clipped_sum = 0u32;
    for bin in touched_bins.iter() {
        let count = histogram[*bin as usize];
        let clipped = if clip_limit == 0 {
            count
        } else {
            count.min(clip_limit)
        };
        clipped_sum += clipped;
        if clip_limit != 0 && count > clip_limit {
            excess += count - clip_limit;
        }
    }

    let add_each = excess / 64;
    let remainder = excess % 64;
    let cdf_min = if add_each > 0 || remainder > 0 {
        add_each + u32::from(remainder > 0)
    } else {
        histogram[touched_bins[0] as usize]
    };
    if cdf_min == total {
        for bin in touched_bins.iter().copied() {
            write_clahe_64_table_bin_identity(table, bin);
        }
        return false;
    }

    let denominator = total - cdf_min;
    let mut cdf = 0u32;
    let mut previous_bin = 0usize;
    let mut changed = false;
    for bin in touched_bins.iter().copied() {
        let bin_index = bin as usize;
        cdf += redistributed_cdf(add_each, remainder, previous_bin, bin_index);
        let count = if clip_limit == 0 {
            histogram[bin_index]
        } else {
            histogram[bin_index].min(clip_limit)
        };
        cdf += count + add_each + u32::from((bin_index as u32) < remainder);
        debug_assert!(cdf >= cdf_min);
        let value = equalized_value(cdf - cdf_min, denominator);
        changed |= write_clahe_64_table_bin(table, bin, value);
        previous_bin = bin_index + 1;
    }
    debug_assert_eq!(clipped_sum + excess, total);
    changed
}

fn write_clahe_64_table_bin(table: &mut [u8; 64], bin: u8, value: u8) -> bool {
    let bin = usize::from(bin);
    table[bin] = value;
    true
}

fn write_clahe_64_table_bin_identity(table: &mut [u8; 64], bin: u8) {
    let bin = usize::from(bin);
    table[bin] = (bin * 4) as u8;
}

fn clear_touched_histogram_64(histogram: &mut [u32; 64], touched_bins: &[u8]) {
    for bin in touched_bins {
        histogram[*bin as usize] = 0;
    }
}

fn apply_tile_table_64(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    table: &[u8; 64],
) -> EidosResult<()> {
    let tile_width = x1 - x0;
    for y in y0..y1 {
        let row_start = y * stride + x0;
        let row = data.get_mut(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE 64-bin tile destination row is outside frame data",
            },
        )?;
        for value in row {
            *value = table[(*value >> 2) as usize];
        }
    }
    Ok(())
}

fn apply_tile_table_64_8x8(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    y0: usize,
    table: &[u8; 64],
) -> EidosResult<()> {
    let end = y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 64-bin 8x8 tile destination is outside frame data",
        });
    }
    for y in y0..y0 + 8 {
        let start = y * stride + x0;
        apply_table_64_row_8(&mut data[start..start + 8], table);
    }
    Ok(())
}

#[inline(always)]
fn apply_table_64_row_8(row: &mut [u8], table: &[u8; 64]) {
    debug_assert_eq!(row.len(), 8);
    row[0] = table[(row[0] >> 2) as usize];
    row[1] = table[(row[1] >> 2) as usize];
    row[2] = table[(row[2] >> 2) as usize];
    row[3] = table[(row[3] >> 2) as usize];
    row[4] = table[(row[4] >> 2) as usize];
    row[5] = table[(row[5] >> 2) as usize];
    row[6] = table[(row[6] >> 2) as usize];
    row[7] = table[(row[7] >> 2) as usize];
}

fn build_tile_histogram_8x8(
    data: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    histogram: &mut [u32; 256],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    let end = y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 8x8 tile source is outside frame data",
        });
    }
    touched_bins.clear();
    for y in y0..y0 + 8 {
        let start = y * stride + x0;
        accumulate_histogram_row_8(&data[start..start + 8], histogram, touched_bins);
    }
    Ok(())
}

fn build_tile_histogram(
    data: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    histogram: &mut [u32; 256],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    touched_bins.clear();
    let full_scan = (x1 - x0).saturating_mul(y1 - y0) >= CLAHE_FULL_SCAN_TILE_PIXELS;
    let tile_width = x1 - x0;
    for y in y0..y1 {
        let row_start = y * stride + x0;
        let row = data.get(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE tile source row is outside frame data",
            },
        )?;
        if full_scan {
            accumulate_histogram_row_full_scan(row, histogram);
        } else {
            accumulate_histogram_row(row, histogram, touched_bins);
        }
    }
    if full_scan {
        collect_touched_bins_from_histogram(histogram, touched_bins);
    }
    Ok(())
}

#[inline(always)]
fn accumulate_histogram_row(row: &[u8], histogram: &mut [u32; 256], touched_bins: &mut Vec<u8>) {
    for value in row {
        touch_histogram_bin(*value, histogram, touched_bins);
    }
}

#[inline(always)]
fn accumulate_histogram_row_full_scan(row: &[u8], histogram: &mut [u32; 256]) {
    for value in row {
        histogram[*value as usize] += 1;
    }
}

#[inline(always)]
fn accumulate_histogram_row_8(row: &[u8], histogram: &mut [u32; 256], touched_bins: &mut Vec<u8>) {
    debug_assert_eq!(row.len(), 8);
    touch_histogram_bin(row[0], histogram, touched_bins);
    touch_histogram_bin(row[1], histogram, touched_bins);
    touch_histogram_bin(row[2], histogram, touched_bins);
    touch_histogram_bin(row[3], histogram, touched_bins);
    touch_histogram_bin(row[4], histogram, touched_bins);
    touch_histogram_bin(row[5], histogram, touched_bins);
    touch_histogram_bin(row[6], histogram, touched_bins);
    touch_histogram_bin(row[7], histogram, touched_bins);
}

#[inline(always)]
fn touch_histogram_bin(value: u8, histogram: &mut [u32; 256], touched_bins: &mut Vec<u8>) {
    let count = &mut histogram[value as usize];
    if *count == 0 {
        touched_bins.push(value);
    }
    *count += 1;
}

fn collect_touched_bins_from_histogram(histogram: &[u32; 256], touched_bins: &mut Vec<u8>) {
    touched_bins.clear();
    for (bin, count) in histogram.iter().copied().enumerate() {
        if count != 0 {
            touched_bins.push(bin as u8);
        }
    }
}

fn build_touched_equalize_table(
    histogram: &[u32; 256],
    touched_bins: &mut Vec<u8>,
    total: u32,
    clip_limit: u32,
    table: &mut [u8; 256],
    timings: &mut ClaheStageTimings,
    collect_stage_timings: bool,
) -> bool {
    if touched_bins.is_empty() {
        return false;
    }
    let stage = collect_stage_timings.then(Instant::now);
    let scan_histogram = touched_bins.len() >= CLAHE_HISTOGRAM_SCAN_THRESHOLD;
    if !scan_histogram {
        touched_bins.sort_unstable();
    }
    if total == 0 {
        if let Some(stage) = stage {
            timings.clip_ns = timings.clip_ns.saturating_add(stage.elapsed().as_nanos());
        }
        return false;
    }

    let mut excess = 0u32;
    let mut clipped_sum = 0u32;
    for bin in touched_bins.iter() {
        let count = histogram[*bin as usize];
        let clipped = if clip_limit == 0 {
            count
        } else {
            count.min(clip_limit)
        };
        clipped_sum += clipped;
        if clip_limit != 0 && count > clip_limit {
            excess += count - clip_limit;
        }
    }

    let add_each = excess / 256;
    let remainder = excess % 256;
    let cdf_min = if add_each > 0 || remainder > 0 {
        add_each + u32::from(remainder > 0)
    } else if scan_histogram {
        histogram
            .iter()
            .copied()
            .find(|count| *count != 0)
            .unwrap_or(0)
    } else {
        histogram[touched_bins[0] as usize]
    };
    if let Some(stage) = stage {
        timings.clip_ns = timings.clip_ns.saturating_add(stage.elapsed().as_nanos());
    }

    if cdf_min == total {
        let stage = collect_stage_timings.then(Instant::now);
        for bin in touched_bins.iter().copied() {
            table[bin as usize] = bin;
        }
        if let Some(stage) = stage {
            timings.redistribute_ns = timings
                .redistribute_ns
                .saturating_add(stage.elapsed().as_nanos());
        }
        return false;
    }

    let stage = collect_stage_timings.then(Instant::now);
    let denominator = total - cdf_min;
    let mut cdf = 0u32;
    let mut changed = false;
    if excess == 0 {
        if let Some(normalize_row) = small_equalize_row(denominator) {
            if scan_histogram {
                for bin_index in 0..histogram.len() {
                    let count = histogram[bin_index];
                    if count == 0 {
                        continue;
                    }
                    write_equalized_bin_unclipped_small(
                        table,
                        normalize_row,
                        count,
                        cdf_min,
                        &mut cdf,
                        bin_index,
                        &mut changed,
                    );
                }
            } else {
                for bin in touched_bins.iter().copied() {
                    let bin_index = bin as usize;
                    write_equalized_bin_unclipped_small(
                        table,
                        normalize_row,
                        histogram[bin_index],
                        cdf_min,
                        &mut cdf,
                        bin_index,
                        &mut changed,
                    );
                }
            }
        } else if scan_histogram {
            for bin_index in 0..histogram.len() {
                let count = histogram[bin_index];
                if count == 0 {
                    continue;
                }
                write_equalized_bin_unclipped(
                    table,
                    count,
                    cdf_min,
                    denominator,
                    &mut cdf,
                    bin_index,
                    &mut changed,
                );
            }
        } else {
            for bin in touched_bins.iter().copied() {
                let bin_index = bin as usize;
                write_equalized_bin_unclipped(
                    table,
                    histogram[bin_index],
                    cdf_min,
                    denominator,
                    &mut cdf,
                    bin_index,
                    &mut changed,
                );
            }
        }
    } else {
        let mut previous_bin = 0usize;
        if scan_histogram {
            for bin_index in 0..histogram.len() {
                if histogram[bin_index] == 0 {
                    continue;
                }
                write_equalized_bin(
                    histogram,
                    table,
                    clip_limit,
                    add_each,
                    remainder,
                    cdf_min,
                    denominator,
                    &mut cdf,
                    &mut previous_bin,
                    bin_index,
                    &mut changed,
                );
            }
        } else {
            for bin in touched_bins.iter().copied() {
                write_equalized_bin(
                    histogram,
                    table,
                    clip_limit,
                    add_each,
                    remainder,
                    cdf_min,
                    denominator,
                    &mut cdf,
                    &mut previous_bin,
                    bin as usize,
                    &mut changed,
                );
            }
        }
    }
    if let Some(stage) = stage {
        timings.redistribute_ns = timings
            .redistribute_ns
            .saturating_add(stage.elapsed().as_nanos());
    }

    debug_assert_eq!(clipped_sum + excess, total);
    changed
}

#[inline(always)]
fn small_equalize_row(denominator: u32) -> Option<&'static [u8; CLAHE_SMALL_TOTAL_MAX + 1]> {
    if denominator as usize <= CLAHE_SMALL_TOTAL_MAX {
        Some(&CLAHE_SMALL_EQUALIZE_TABLE[denominator as usize])
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn write_equalized_bin(
    histogram: &[u32; 256],
    table: &mut [u8; 256],
    clip_limit: u32,
    add_each: u32,
    remainder: u32,
    cdf_min: u32,
    denominator: u32,
    cdf: &mut u32,
    previous_bin: &mut usize,
    bin_index: usize,
    changed: &mut bool,
) {
    *cdf += redistributed_cdf(add_each, remainder, *previous_bin, bin_index);
    let count = if clip_limit == 0 {
        histogram[bin_index]
    } else {
        histogram[bin_index].min(clip_limit)
    };
    *cdf += count + add_each + u32::from((bin_index as u32) < remainder);
    debug_assert!(*cdf >= cdf_min);
    let value = equalized_value(*cdf - cdf_min, denominator);
    *changed |= value != bin_index as u8;
    table[bin_index] = value;
    *previous_bin = bin_index + 1;
}

#[inline(always)]
fn write_equalized_bin_unclipped(
    table: &mut [u8; 256],
    count: u32,
    cdf_min: u32,
    denominator: u32,
    cdf: &mut u32,
    bin_index: usize,
    changed: &mut bool,
) {
    *cdf += count;
    debug_assert!(*cdf >= cdf_min);
    let value = equalized_value(*cdf - cdf_min, denominator);
    *changed |= value != bin_index as u8;
    table[bin_index] = value;
}

#[inline(always)]
fn write_equalized_bin_unclipped_small(
    table: &mut [u8; 256],
    normalize_row: &[u8; CLAHE_SMALL_TOTAL_MAX + 1],
    count: u32,
    cdf_min: u32,
    cdf: &mut u32,
    bin_index: usize,
    changed: &mut bool,
) {
    *cdf += count;
    debug_assert!(*cdf >= cdf_min);
    let delta = (*cdf - cdf_min) as usize;
    debug_assert!(delta <= CLAHE_SMALL_TOTAL_MAX);
    let value = normalize_row[delta];
    *changed |= value != bin_index as u8;
    table[bin_index] = value;
}

const fn build_small_equalize_table() -> [[u8; CLAHE_SMALL_TOTAL_MAX + 1]; CLAHE_SMALL_TOTAL_MAX + 1]
{
    let mut table = [[0u8; CLAHE_SMALL_TOTAL_MAX + 1]; CLAHE_SMALL_TOTAL_MAX + 1];
    let mut denominator = 1usize;
    while denominator <= CLAHE_SMALL_TOTAL_MAX {
        let mut delta = 0usize;
        while delta <= CLAHE_SMALL_TOTAL_MAX {
            let numerator = delta * 255;
            table[denominator][delta] = ((numerator + denominator / 2) / denominator) as u8;
            delta += 1;
        }
        denominator += 1;
    }
    table
}

#[inline(always)]
fn equalized_value(delta: u32, denominator: u32) -> u8 {
    if denominator as usize <= CLAHE_SMALL_TOTAL_MAX && delta as usize <= CLAHE_SMALL_TOTAL_MAX {
        return CLAHE_SMALL_EQUALIZE_TABLE[denominator as usize][delta as usize];
    }
    let numerator = u64::from(delta) * 255;
    let denominator = u64::from(denominator);
    ((numerator + denominator / 2) / denominator).min(255) as u8
}

#[inline(always)]
fn redistributed_cdf(add_each: u32, remainder: u32, start: usize, end: usize) -> u32 {
    if end <= start {
        return 0;
    }
    let len = (end - start) as u32;
    let remainder_before_end = remainder.min(end as u32);
    let remainder_before_start = remainder.min(start as u32);
    add_each * len + (remainder_before_end - remainder_before_start)
}

fn clear_touched_histogram(histogram: &mut [u32; 256], touched_bins: &[u8]) {
    for bin in touched_bins {
        histogram[*bin as usize] = 0;
    }
}

fn apply_tile_table(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    table: &[u8; 256],
) -> EidosResult<()> {
    let tile_width = x1 - x0;
    for y in y0..y1 {
        let row_start = y * stride + x0;
        let row = data.get_mut(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE tile destination row is outside frame data",
            },
        )?;
        for value in row {
            *value = table[*value as usize];
        }
    }
    Ok(())
}

fn apply_tile_table_8x8(
    data: &mut [u8],
    stride: usize,
    x0: usize,
    y0: usize,
    table: &[u8; 256],
) -> EidosResult<()> {
    let end = y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 8x8 tile destination is outside frame data",
        });
    }
    for y in y0..y0 + 8 {
        let start = y * stride + x0;
        let row = &mut data[start..start + 8];
        row[0] = table[row[0] as usize];
        row[1] = table[row[1] as usize];
        row[2] = table[row[2] as usize];
        row[3] = table[row[3] as usize];
        row[4] = table[row[4] as usize];
        row[5] = table[row[5] as usize];
        row[6] = table[row[6] as usize];
        row[7] = table[row[7] as usize];
    }
    Ok(())
}
