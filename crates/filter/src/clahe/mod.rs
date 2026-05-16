use crate::validation::validate_luma_dst;
use crate::{Clahe, ClaheConfig, EidosResult, LumaInPlaceArgs};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_writable;
use std::time::Instant;

const CLAHE_HISTOGRAM_SCAN_THRESHOLD: usize = 32;
const CLAHE_SMALL_TOTAL_MAX: usize = 64;
const CLAHE_SMALL_EQUALIZE_TABLE: [[u8; CLAHE_SMALL_TOTAL_MAX + 1]; CLAHE_SMALL_TOTAL_MAX + 1] =
    build_small_equalize_table();
const CLAHE_PATHS: &[CvPathDeclaration] = &[clahe_path(FourCc::R8), clahe_path(FourCc::GREY)];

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

impl Clahe {
    pub fn new(config: ClaheConfig) -> Self {
        Self {
            config,
            histogram: [0; 256],
            table: [0; 256],
            touched_bins: Vec::new(),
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
                build_touched_equalize_table(
                    &self.histogram,
                    &mut self.touched_bins,
                    self.config.clip_limit,
                    &mut self.table,
                    &mut stage_timings,
                    collect_stage_timings,
                );
                let stage = collect_stage_timings.then(Instant::now);
                if x1 - x0 == 8 && y1 - y0 == 8 {
                    apply_tile_table_8x8(data, stride, x0, y0, &self.table)?;
                } else {
                    apply_tile_table(data, stride, x0, y0, x1, y1, &self.table)?;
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
    for y in y0..y1 {
        let row_start = y * stride;
        let row =
            data.get(row_start..row_start + stride)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "CLAHE tile source row is outside frame data",
                })?;
        accumulate_histogram_row(&row[x0..x1], histogram, touched_bins);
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
    *count = count.saturating_add(1);
}

fn build_touched_equalize_table(
    histogram: &[u32; 256],
    touched_bins: &mut Vec<u8>,
    clip_limit: u32,
    table: &mut [u8; 256],
    timings: &mut ClaheStageTimings,
    collect_stage_timings: bool,
) {
    if touched_bins.is_empty() {
        return;
    }
    let stage = collect_stage_timings.then(Instant::now);
    let scan_histogram = touched_bins.len() >= CLAHE_HISTOGRAM_SCAN_THRESHOLD;
    if !scan_histogram {
        touched_bins.sort_unstable();
    }
    let total: u32 = touched_bins
        .iter()
        .map(|bin| histogram[*bin as usize])
        .sum();
    if total == 0 {
        if let Some(stage) = stage {
            timings.clip_ns = timings.clip_ns.saturating_add(stage.elapsed().as_nanos());
        }
        return;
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
        clipped_sum = clipped_sum.saturating_add(clipped);
        if clip_limit != 0 && count > clip_limit {
            excess = excess.saturating_add(count - clip_limit);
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
        return;
    }

    let stage = collect_stage_timings.then(Instant::now);
    let denominator = total - cdf_min;
    let mut cdf = 0u32;
    if excess == 0 {
        if scan_histogram {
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
                );
            }
        }
    }
    if let Some(stage) = stage {
        timings.redistribute_ns = timings
            .redistribute_ns
            .saturating_add(stage.elapsed().as_nanos());
    }

    debug_assert_eq!(clipped_sum.saturating_add(excess), total);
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
) {
    *cdf = cdf.saturating_add(redistributed_cdf(
        add_each,
        remainder,
        *previous_bin,
        bin_index,
    ));
    let count = if clip_limit == 0 {
        histogram[bin_index]
    } else {
        histogram[bin_index].min(clip_limit)
    };
    *cdf = cdf
        .saturating_add(count)
        .saturating_add(add_each)
        .saturating_add(u32::from((bin_index as u32) < remainder));
    table[bin_index] = equalized_value(cdf.saturating_sub(cdf_min), denominator);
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
) {
    *cdf = cdf.saturating_add(count);
    table[bin_index] = equalized_value(cdf.saturating_sub(cdf_min), denominator);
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
    let numerator = u64::from(delta).saturating_mul(255);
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
    add_each
        .saturating_mul(len)
        .saturating_add(remainder_before_end.saturating_sub(remainder_before_start))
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
    for y in y0..y1 {
        let row_start = y * stride;
        let row = data.get_mut(row_start..row_start + stride).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE tile destination row is outside frame data",
            },
        )?;
        for value in &mut row[x0..x1] {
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
        apply_table_row_8(&mut data[start..start + 8], table);
    }
    Ok(())
}

#[inline(always)]
fn apply_table_row_8(row: &mut [u8], table: &[u8; 256]) {
    debug_assert_eq!(row.len(), 8);
    row[0] = table[row[0] as usize];
    row[1] = table[row[1] as usize];
    row[2] = table[row[2] as usize];
    row[3] = table[row[3] as usize];
    row[4] = table[row[4] as usize];
    row[5] = table[row[5] as usize];
    row[6] = table[row[6] as usize];
    row[7] = table[row[7] as usize];
}
