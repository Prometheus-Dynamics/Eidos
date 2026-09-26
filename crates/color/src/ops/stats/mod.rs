use super::*;
use crate::ops::baseline::{stats_from_weighted_samples, stats_masked, stats_roi, validate_roi};
use eidos_frame::{packed_channel_offsets, row_execution::RowExecutionReport};

const COLOR_STATS_PATHS: [CvPathDeclaration; 6] = packed_reduction_paths(CvOperationId::ColorStats);
const COLOR_PERCENTILE_STATS_PATHS: [CvPathDeclaration; 6] =
    packed_reduction_paths(CvOperationId::ColorPercentileStats);

// `fold_visible_rows` currently permits at most four task-local folds per
// worker. Account for every possible live accumulator instead of reporting
// only the pool size for the histogram-heavy percentile reducer.
const ROW_FOLD_TASKS_PER_WORKER_UPPER_BOUND: usize = 4;

const fn packed_reduction_paths(operation_id: CvOperationId) -> [CvPathDeclaration; 6] {
    let mut paths = [CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::RG24,
        FourCc::RG24,
        3,
        0,
    )
    .with_scratch(true); 6];
    let mut index = 0;
    while index < PACKED_COLOR_FORMATS.len() {
        let (format, bytes_per_pixel) = PACKED_COLOR_FORMATS[index];
        paths[index] = CvPathDeclaration::new(
            operation_id,
            CvPathKind::Native,
            format,
            format,
            bytes_per_pixel,
            0,
        )
        .with_scratch(true);
        index += 1;
    }
    paths
}

#[derive(Clone, Copy)]
struct StatsAccumulator {
    count: u64,
    sum: [u64; 4],
    sum_sq: [u64; 4],
    min: [u8; 4],
    max: [u8; 4],
}

impl StatsAccumulator {
    const fn new() -> Self {
        Self {
            count: 0,
            sum: [0; 4],
            sum_sq: [0; 4],
            min: [u8::MAX; 4],
            max: [u8::MIN; 4],
        }
    }

    #[inline(always)]
    fn add_rgb(&mut self, r: u8, g: u8, b: u8) {
        self.count = self.count.saturating_add(1);
        self.add_channel(0, r);
        self.add_channel(1, g);
        self.add_channel(2, b);
    }

    #[inline(always)]
    fn add_rgba(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.add_rgb(r, g, b);
        self.add_channel(3, a);
    }

    #[inline(always)]
    fn add_channel(&mut self, channel: usize, value: u8) {
        let value_u64 = u64::from(value);
        self.sum[channel] = self.sum[channel].saturating_add(value_u64);
        self.sum_sq[channel] =
            self.sum_sq[channel].saturating_add(value_u64.saturating_mul(value_u64));
        self.min[channel] = self.min[channel].min(value);
        self.max[channel] = self.max[channel].max(value);
    }

    fn merge(&mut self, right: Self, channel_count: usize) {
        self.count = self.count.saturating_add(right.count);
        for channel in 0..channel_count {
            self.sum[channel] = self.sum[channel].saturating_add(right.sum[channel]);
            self.sum_sq[channel] = self.sum_sq[channel].saturating_add(right.sum_sq[channel]);
            self.min[channel] = self.min[channel].min(right.min[channel]);
            self.max[channel] = self.max[channel].max(right.max[channel]);
        }
    }

    fn finish(mut self, channel_count: usize) -> ColorStatsResult {
        if self.count == 0 {
            self.min = [0; 4];
        }
        let mut mean = [0.0; 4];
        let mut stddev = [0.0; 4];
        for channel in 0..channel_count {
            mean[channel] = self.sum[channel] as f64 / self.count.max(1) as f64;
            let mean_sq = self.sum_sq[channel] as f64 / self.count.max(1) as f64;
            stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
        }
        ColorStatsResult {
            channel_count,
            count: self.count,
            mean,
            stddev,
            min: self.min,
            max: self.max,
        }
    }
}

struct PercentileAccumulator {
    histograms: [[u32; 256]; 4],
    count: u64,
}

impl PercentileAccumulator {
    const fn new() -> Self {
        Self {
            histograms: [[0; 256]; 4],
            count: 0,
        }
    }

    #[inline(always)]
    fn add_rgb(&mut self, r: u8, g: u8, b: u8) {
        self.count = self.count.saturating_add(1);
        increment_histogram_bin(&mut self.histograms[0], r);
        increment_histogram_bin(&mut self.histograms[1], g);
        increment_histogram_bin(&mut self.histograms[2], b);
    }

    #[inline(always)]
    fn add_rgba(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.add_rgb(r, g, b);
        increment_histogram_bin(&mut self.histograms[3], a);
    }

    fn merge(&mut self, right: Self, channel_count: usize) {
        self.count = self.count.saturating_add(right.count);
        for channel in 0..channel_count {
            for (left_bin, right_bin) in self.histograms[channel]
                .iter_mut()
                .zip(right.histograms[channel])
            {
                *left_bin = left_bin.saturating_add(right_bin);
            }
        }
    }
}

impl ColorStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calculate(&mut self, args: ColorStatsArgs<'_>) -> EidosResult<ColorStatsResult> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        let result = calculate_full_stats(args);
        if let Ok((stats, execution)) = &result {
            record_full_stats_metrics(&mut self.metrics, stats, *execution);
        }
        self.metrics.finish(timer);
        result.map(|(stats, _)| stats)
    }

    pub fn calculate_roi(&mut self, args: ColorStatsRoiArgs<'_>) -> EidosResult<ColorStatsResult> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            Some(CvDimensions {
                width: args.roi.width,
                height: args.roi.height,
            }),
        );
        let result = (|| {
            let src = validate_readable(args.src)?;
            let channels = packed_channels(src.format_class(), descriptor.fourcc)?;
            validate_roi(args.src, args.roi)?;
            stats_roi(args.src, channels, args.roi)
        })();
        if let Ok(stats) = &result {
            let pixels = u64::from(args.roi.width).saturating_mul(u64::from(args.roi.height));
            record_serial_stats_metrics(
                &mut self.metrics,
                stats,
                pixels,
                pixels.saturating_mul(stats.channel_count as u64),
            );
        }
        self.metrics.finish(timer);
        result
    }

    pub fn calculate_masked(
        &mut self,
        args: ColorStatsMaskedArgs<'_>,
    ) -> EidosResult<ColorStatsResult> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        let result = (|| {
            let src = validate_readable(args.src)?;
            let channels = packed_channels(src.format_class(), descriptor.fourcc)?;
            validate_same_dimensions(args.src, args.mask.as_frame())?;
            validate_mask_dst(args.mask)?;
            stats_masked(args.src, channels, args.mask)
        })();
        if let Ok(stats) = &result {
            let scanned_pixels =
                u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
            let input_bytes = scanned_pixels
                .saturating_add(stats.count.saturating_mul(stats.channel_count as u64));
            record_serial_stats_metrics(&mut self.metrics, stats, scanned_pixels, input_bytes);
        }
        self.metrics.finish(timer);
        result
    }

    pub fn calculate_weighted(
        &mut self,
        samples: &[WeightedColorSample],
    ) -> EidosResult<ColorStatsResult> {
        let sample_count = samples.len().min(u32::MAX as usize) as u32;
        let timer = self.metrics.begin(
            FourCc::RGB3,
            FourCc::RGB3,
            CvDimensions {
                width: sample_count,
                height: 1,
            },
            None,
        );
        let result = stats_from_weighted_samples(samples);
        if let Ok(stats) = &result {
            record_serial_stats_metrics(
                &mut self.metrics,
                stats,
                samples.len() as u64,
                samples
                    .len()
                    .saturating_mul(std::mem::size_of::<WeightedColorSample>())
                    as u64,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

eidos_core::impl_cv_instrumented_op!(
    ColorStats,
    CvOperationId::ColorStats,
    paths = &COLOR_STATS_PATHS
);

impl ColorPercentileStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histograms)
    }

    pub fn calculate(&mut self, args: ColorStatsArgs<'_>) -> EidosResult<ColorPercentiles> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        let result = calculate_full_percentiles(args);
        if let Ok((percentiles, histograms, execution)) = &result {
            self.histograms = *histograms;
            let pixels = u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
            record_percentile_metrics(&mut self.metrics, percentiles, *execution, pixels);
        }
        self.metrics.finish(timer);
        result.map(|(percentiles, _, _)| percentiles)
    }
}

eidos_core::impl_cv_instrumented_op!(
    ColorPercentileStats,
    CvOperationId::ColorPercentileStats,
    paths = &COLOR_PERCENTILE_STATS_PATHS
);

fn calculate_full_stats(
    args: ColorStatsArgs<'_>,
) -> EidosResult<(ColorStatsResult, RowExecutionReport)> {
    let src = validate_readable(args.src)?;
    let channels = packed_channels(src.format_class(), args.src.descriptor().fourcc)?;
    let width = args.src.plane_shape(0)?.width;
    let bytes_per_pixel = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    let (accumulator, execution) = eidos_frame::row_execution::fold_visible_rows(
        src.frame(),
        0,
        StatsAccumulator::new,
        |accumulator, _, row| {
            if let Some(alpha) = offsets.a {
                for pixel in row.chunks_exact(bytes_per_pixel).take(width) {
                    accumulator.add_rgba(
                        pixel[offsets.r],
                        pixel[offsets.g],
                        pixel[offsets.b],
                        pixel[alpha],
                    );
                }
            } else {
                for pixel in row.chunks_exact(bytes_per_pixel).take(width) {
                    accumulator.add_rgb(pixel[offsets.r], pixel[offsets.g], pixel[offsets.b]);
                }
            }
            Ok(())
        },
        |left, right| {
            left.merge(right, offsets.channel_count);
            Ok(())
        },
    )?;
    Ok((accumulator.finish(offsets.channel_count), execution))
}

fn calculate_full_percentiles(
    args: ColorStatsArgs<'_>,
) -> EidosResult<(ColorPercentiles, [[u32; 256]; 4], RowExecutionReport)> {
    let src = validate_readable(args.src)?;
    let channels = packed_channels(src.format_class(), args.src.descriptor().fourcc)?;
    let width = args.src.plane_shape(0)?.width;
    let bytes_per_pixel = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    let (accumulator, execution) = eidos_frame::row_execution::fold_visible_rows(
        src.frame(),
        0,
        PercentileAccumulator::new,
        |accumulator, _, row| {
            if let Some(alpha) = offsets.a {
                for pixel in row.chunks_exact(bytes_per_pixel).take(width) {
                    accumulator.add_rgba(
                        pixel[offsets.r],
                        pixel[offsets.g],
                        pixel[offsets.b],
                        pixel[alpha],
                    );
                }
            } else {
                for pixel in row.chunks_exact(bytes_per_pixel).take(width) {
                    accumulator.add_rgb(pixel[offsets.r], pixel[offsets.g], pixel[offsets.b]);
                }
            }
            Ok(())
        },
        |left, right| {
            left.merge(right, offsets.channel_count);
            Ok(())
        },
    )?;
    let mut p50 = [0; 4];
    let mut p90 = [0; 4];
    for channel in 0..offsets.channel_count {
        p50[channel] =
            percentile_from_histogram(&accumulator.histograms[channel], accumulator.count, 50);
        p90[channel] =
            percentile_from_histogram(&accumulator.histograms[channel], accumulator.count, 90);
    }
    Ok((
        ColorPercentiles {
            channel_count: offsets.channel_count,
            p50,
            p90,
        },
        accumulator.histograms,
        execution,
    ))
}

fn packed_channels(format_class: FrameFormatClass, fourcc: FourCc) -> EidosResult<PackedChannels> {
    match format_class {
        FrameFormatClass::PackedColor(channels) => Ok(channels),
        _ => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

#[inline(always)]
fn increment_histogram_bin(histogram: &mut [u32; 256], value: u8) {
    histogram[value as usize] = histogram[value as usize].saturating_add(1);
}

fn percentile_from_histogram(histogram: &[u32; 256], count: u64, percentile: u64) -> u8 {
    if count == 0 {
        return 0;
    }
    let target = ((count.saturating_sub(1).saturating_mul(percentile)) + 50) / 100;
    let mut seen = 0u64;
    for (value, frequency) in histogram.iter().enumerate() {
        seen = seen.saturating_add(u64::from(*frequency));
        if seen > target {
            return value as u8;
        }
    }
    255
}

fn record_full_stats_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    stats: &ColorStatsResult,
    execution: RowExecutionReport,
) {
    record_reduction_selection(metrics, execution);
    let pixels = stats.count;
    metrics.record_pixels(pixels, 0);
    metrics.record_io_bytes(
        pixels.saturating_mul(stats.channel_count as u64),
        std::mem::size_of::<ColorStatsResult>() as u64,
    );
    metrics.record_output_items(stats_output_items(stats.channel_count));
    metrics.record_scratch_high_water(
        std::mem::size_of::<StatsAccumulator>().saturating_mul(fold_accumulator_slots(execution)),
    );
}

fn record_serial_stats_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    stats: &ColorStatsResult,
    input_pixels: u64,
    input_bytes: u64,
) {
    metrics.select_path(CvPathKind::Native);
    metrics.select_backend(CvBackendKind::ScalarSpecialized);
    metrics.select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
    metrics.record_pixels(input_pixels, 0);
    metrics.record_io_bytes(input_bytes, std::mem::size_of::<ColorStatsResult>() as u64);
    metrics.record_output_items(stats_output_items(stats.channel_count));
    metrics.record_scratch_high_water(std::mem::size_of::<StatsAccumulator>());
}

fn record_percentile_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    percentiles: &ColorPercentiles,
    execution: RowExecutionReport,
    pixels: u64,
) {
    record_reduction_selection(metrics, execution);
    metrics.record_pixels(pixels, 0);
    metrics.record_io_bytes(
        pixels.saturating_mul(percentiles.channel_count as u64),
        std::mem::size_of::<ColorPercentiles>() as u64,
    );
    metrics.record_output_items(percentiles.channel_count.saturating_mul(2) as u64);
    metrics.record_scratch_high_water(
        std::mem::size_of::<PercentileAccumulator>()
            .saturating_mul(fold_accumulator_slots(execution)),
    );
}

fn record_reduction_selection(
    metrics: &mut eidos_core::CvMetricsState,
    execution: RowExecutionReport,
) {
    metrics.select_path(CvPathKind::Native);
    metrics.select_backend(CvBackendKind::ScalarSpecialized);
    record_row_parallelism(metrics, execution);
}

fn stats_output_items(channel_count: usize) -> u64 {
    channel_count.saturating_mul(4).saturating_add(1) as u64
}

fn fold_accumulator_slots(execution: RowExecutionReport) -> usize {
    if execution.used_rayon() {
        execution
            .worker_threads()
            .max(1)
            .saturating_mul(ROW_FOLD_TASKS_PER_WORKER_UPPER_BOUND)
    } else {
        1
    }
}
