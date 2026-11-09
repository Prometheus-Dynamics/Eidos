use super::*;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) mod neon;
use crate::ops::baseline::{histogram_roi, validate_roi};
use crate::types::{ColorHistogramView, JointHistogramView};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::{
    packed_channel_offsets,
    row_execution::{ExecutionSummary, RowExecutionPolicy, RowExecutionReport},
};

const COLOR_HISTOGRAM_PATHS: [CvPathDeclaration; 6] =
    packed_native_paths(CvOperationId::ColorHistogram);
const JOINT_HISTOGRAM_PATHS: [CvPathDeclaration; 6] = joint_histogram_paths();

/// The parallel count clears and merges one full bin array per band.
/// Requiring this many samples per bin in every band keeps those
/// O(bin_count) costs from dominating sparse joint histograms. The shared
/// executor's row/byte gates remain the final authority.
const JOINT_HISTOGRAM_MIN_SAMPLES_PER_BAND_BIN: usize = 4;

const fn joint_histogram_paths() -> [CvPathDeclaration; 6] {
    let mut paths = [CvPathDeclaration::new(
        CvOperationId::ColorJointHistogram,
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
            CvOperationId::ColorJointHistogram,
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

type ColorHistogramBins = [[u32; 256]; 4];

impl ColorHistogram {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.channels)
    }

    pub fn calculate(&mut self, args: ColorHistogramArgs<'_>) -> EidosResult<ColorHistogramResult> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        let result = calculate_color_histogram(args, &mut self.channels);
        record_color_histogram_metrics(&mut self.metrics, &result, descriptor, None);
        self.metrics.finish(timer);
        let (channel_count, _) = result?;
        Ok(ColorHistogramResult {
            channel_count,
            channels: self.channels,
        })
    }

    pub fn calculate_into<'a>(
        &mut self,
        args: ColorHistogramArgs<'_>,
        channels_out: &'a mut [[u32; 256]; 4],
    ) -> EidosResult<ColorHistogramView<'a>> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        let result = calculate_color_histogram(args, channels_out);
        record_color_histogram_metrics(&mut self.metrics, &result, descriptor, None);
        self.metrics.finish(timer);
        let (channel_count, _) = result?;
        Ok(ColorHistogramView {
            channel_count,
            channels: channels_out,
        })
    }

    pub fn calculate_roi(
        &mut self,
        args: ColorHistogramRoiArgs<'_>,
    ) -> EidosResult<ColorHistogramResult> {
        let descriptor = args.src.descriptor();
        let roi_dimensions = CvDimensions {
            width: args.roi.width,
            height: args.roi.height,
        };
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            Some(roi_dimensions),
        );
        let result = (|| {
            let src = validate_readable(args.src)?;
            let channels = match src.format_class() {
                FrameFormatClass::PackedColor(channels) => channels,
                _ => {
                    return Err(EidosError::UnsupportedFormat {
                        fourcc: args.src.descriptor().fourcc,
                    });
                }
            };
            validate_roi(args.src, args.roi)?;
            let mut result = ColorHistogramResult {
                channel_count: channels.bytes_per_pixel(),
                channels: [[0; 256]; 4],
            };
            histogram_roi(args.src, channels, args.roi, &mut result.channels)?;
            Ok(result)
        })();
        if let Ok(histogram) = &result {
            self.metrics.select_path(CvPathKind::Native);
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            record_histogram_work(
                &mut self.metrics,
                u64::from(args.roi.width) * u64::from(args.roi.height),
                histogram.channel_count,
                1,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

eidos_core::impl_cv_instrumented_op!(
    ColorHistogram,
    CvOperationId::ColorHistogram,
    paths = &COLOR_HISTOGRAM_PATHS
);

fn calculate_color_histogram(
    args: ColorHistogramArgs<'_>,
    channels_out: &mut ColorHistogramBins,
) -> EidosResult<(usize, RowExecutionReport)> {
    let src = validate_readable(args.src)?;
    let channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let width = args.src.plane_shape(0)?.width;
    let bytes_per_pixel = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    let (histogram, execution) = eidos_frame::row_execution::fold_visible_rows(
        src.frame(),
        0,
        || [[0u32; 256]; 4],
        |histogram, _, row| {
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if crate::ops::rvv_counts::count_channels(
                row,
                bytes_per_pixel,
                width,
                &[offsets.r, offsets.g, offsets.b, offsets.a.unwrap_or(0)][..offsets.channel_count],
                histogram,
            ) {
                return Ok(());
            }
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            {
                let order = [offsets.r, offsets.g, offsets.b, offsets.a.unwrap_or(0)];
                neon::count_packed_row(histogram, row, width, order, bytes_per_pixel);
                return Ok(());
            }
            #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
            if let Some(alpha) = offsets.a {
                for pixel in row.chunks_exact(bytes_per_pixel).take(width) {
                    increment_histogram_bin(&mut histogram[0], pixel[offsets.r]);
                    increment_histogram_bin(&mut histogram[1], pixel[offsets.g]);
                    increment_histogram_bin(&mut histogram[2], pixel[offsets.b]);
                    increment_histogram_bin(&mut histogram[3], pixel[alpha]);
                }
            } else {
                for pixel in row.chunks_exact(bytes_per_pixel).take(width) {
                    increment_histogram_bin(&mut histogram[0], pixel[offsets.r]);
                    increment_histogram_bin(&mut histogram[1], pixel[offsets.g]);
                    increment_histogram_bin(&mut histogram[2], pixel[offsets.b]);
                }
            }
            #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
            Ok(())
        },
        |left, right| {
            for channel in 0..offsets.channel_count {
                for (left_bin, right_bin) in left[channel].iter_mut().zip(right[channel]) {
                    *left_bin = left_bin.saturating_add(right_bin);
                }
            }
            Ok(())
        },
    )?;
    *channels_out = histogram;
    Ok((offsets.channel_count, execution))
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
#[inline(always)]
fn increment_histogram_bin(histogram: &mut [u32; 256], value: u8) {
    histogram[value as usize] = histogram[value as usize].saturating_add(1);
}

fn record_color_histogram_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    result: &EidosResult<(usize, RowExecutionReport)>,
    descriptor: eidos_core::FrameLeaseDescriptor,
    pixel_override: Option<u64>,
) {
    let Ok((channel_count, execution)) = result else {
        return;
    };
    metrics.select_path(CvPathKind::Native);
    metrics.select_backend(CvBackendKind::ScalarSpecialized);
    record_row_parallelism(metrics, *execution);
    let pixels = pixel_override.unwrap_or_else(|| {
        u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height))
    });
    record_histogram_work(metrics, pixels, *channel_count, execution.worker_threads());
}

fn record_histogram_work(
    metrics: &mut eidos_core::CvMetricsState,
    pixels: u64,
    channel_count: usize,
    worker_threads: usize,
) {
    let bins = channel_count.saturating_mul(256);
    metrics.record_pixels(pixels, 0);
    metrics.record_io_bytes(
        pixels.saturating_mul(channel_count as u64),
        bins.saturating_mul(core::mem::size_of::<u32>()) as u64,
    );
    metrics.record_output_items(bins as u64);
    metrics.record_scratch_high_water(
        core::mem::size_of::<ColorHistogramBins>().saturating_mul(worker_threads.max(1)),
    );
}

impl JointHistogram {
    pub const BIN_COUNT: usize = 256 * 256;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn calculate(&mut self, args: JointHistogramArgs<'_>) -> EidosResult<JointHistogramResult> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        let mut bins = vec![0u32; Self::BIN_COUNT];
        let result = calculate_joint_histogram(args, 256, &mut bins, &mut self.partials);
        if let Ok((execution, bytes_per_pixel)) = &result {
            self.metrics
                .record_allocated_output(joint_histogram_bytes(Self::BIN_COUNT));
            record_joint_histogram_metrics(
                &mut self.metrics,
                descriptor,
                Self::BIN_COUNT,
                *execution,
                *bytes_per_pixel,
            );
        }
        self.metrics.finish(timer);
        result?;
        Ok(JointHistogramResult {
            first_channel: 0,
            second_channel: 1,
            bins,
        })
    }

    pub fn calculate_quantized(
        &mut self,
        args: JointHistogramArgs<'_>,
        bins_per_channel: usize,
    ) -> EidosResult<JointHistogramResult> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        let expected_len = match checked_joint_histogram_bin_count(
            bins_per_channel,
            "eidos-color::JointHistogram::calculate_quantized",
        ) {
            Ok(expected_len) => expected_len,
            Err(error) => {
                self.metrics.finish(timer);
                return Err(error);
            }
        };
        let mut bins = vec![0u32; expected_len];
        let result =
            calculate_joint_histogram(args, bins_per_channel, &mut bins, &mut self.partials);
        if let Ok((execution, bytes_per_pixel)) = &result {
            self.metrics
                .record_allocated_output(joint_histogram_bytes(expected_len));
            record_joint_histogram_metrics(
                &mut self.metrics,
                descriptor,
                expected_len,
                *execution,
                *bytes_per_pixel,
            );
        }
        self.metrics.finish(timer);
        result?;
        Ok(JointHistogramResult {
            first_channel: 0,
            second_channel: 1,
            bins,
        })
    }

    pub fn calculate_into<'a>(
        &mut self,
        args: JointHistogramArgs<'_>,
        bins: &'a mut [u32],
    ) -> EidosResult<JointHistogramView<'a>> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        if bins.len() != Self::BIN_COUNT {
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-color::JointHistogram::calculate_into".to_owned(),
                reason: "joint histogram requires 256x256 bins".to_owned(),
            });
        }
        let result = calculate_joint_histogram(args, 256, bins, &mut self.partials);
        if let Ok((execution, bytes_per_pixel)) = &result {
            self.metrics.record_borrowed_output();
            record_joint_histogram_metrics(
                &mut self.metrics,
                descriptor,
                Self::BIN_COUNT,
                *execution,
                *bytes_per_pixel,
            );
        }
        self.metrics.finish(timer);
        result?;
        Ok(JointHistogramView {
            first_channel: 0,
            second_channel: 1,
            bins,
        })
    }

    pub fn calculate_quantized_into<'a>(
        &mut self,
        args: JointHistogramArgs<'_>,
        bins_per_channel: usize,
        bins: &'a mut [u32],
    ) -> EidosResult<JointHistogramView<'a>> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        let expected_len = match checked_joint_histogram_bin_count(
            bins_per_channel,
            "eidos-color::JointHistogram::calculate_quantized_into",
        ) {
            Ok(expected_len) => expected_len,
            Err(error) => {
                self.metrics.finish(timer);
                return Err(error);
            }
        };
        if bins.len() != expected_len {
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-color::JointHistogram::calculate_quantized_into".to_owned(),
                reason: "joint histogram bin storage does not match requested bin count".to_owned(),
            });
        }
        let result = calculate_joint_histogram(args, bins_per_channel, bins, &mut self.partials);
        if let Ok((execution, bytes_per_pixel)) = &result {
            self.metrics.record_borrowed_output();
            record_joint_histogram_metrics(
                &mut self.metrics,
                descriptor,
                expected_len,
                *execution,
                *bytes_per_pixel,
            );
        }
        self.metrics.finish(timer);
        result?;
        Ok(JointHistogramView {
            first_channel: 0,
            second_channel: 1,
            bins,
        })
    }
}

eidos_core::impl_cv_instrumented_op!(
    JointHistogram,
    CvOperationId::ColorJointHistogram,
    paths = &JOINT_HISTOGRAM_PATHS
);

fn checked_joint_histogram_bin_count(
    bins_per_channel: usize,
    context: &'static str,
) -> EidosResult<usize> {
    if !(1..=256).contains(&bins_per_channel) {
        return Err(EidosError::OperationFailed {
            context: context.to_owned(),
            reason: "joint histogram bin count must be in 1..=256".to_owned(),
        });
    }
    bins_per_channel
        .checked_mul(bins_per_channel)
        .ok_or_else(|| EidosError::OperationFailed {
            context: context.to_owned(),
            reason: "joint histogram bin count overflowed".to_owned(),
        })
}

/// Counts into `bins_out`; a parallel count keeps one bin array per worker
/// in `partials`, which the operation retains across calls.
fn calculate_joint_histogram(
    args: JointHistogramArgs<'_>,
    bins_per_channel: usize,
    bins_out: &mut [u32],
    partials: &mut Vec<u32>,
) -> EidosResult<(ExecutionSummary, usize)> {
    let src = validate_readable(args.src)?;
    let channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let shape = args.src.plane_shape(0)?;
    let bytes_per_pixel = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    let bin_count = bins_per_channel.saturating_mul(bins_per_channel);
    let pixels = shape.width.saturating_mul(shape.height);
    let accumulate = |histogram: &mut [u32], _: usize, row: &[u8]| {
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if crate::ops::rvv_counts::count_joint(
            row,
            bytes_per_pixel,
            shape.width,
            offsets.r,
            offsets.g,
            bins_per_channel,
            histogram,
        ) {
            return Ok(());
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            let order = [offsets.r, offsets.g];
            neon::count_joint_row(
                histogram,
                row,
                shape.width,
                order,
                bytes_per_pixel,
                bins_per_channel,
            );
            return Ok(());
        }
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        if bins_per_channel == 256 {
            for pixel in row.chunks_exact(bytes_per_pixel).take(shape.width) {
                let index = usize::from(pixel[offsets.r]) * 256 + usize::from(pixel[offsets.g]);
                histogram[index] = histogram[index].saturating_add(1);
            }
        } else {
            for pixel in row.chunks_exact(bytes_per_pixel).take(shape.width) {
                let first = usize::from(pixel[offsets.r]) * bins_per_channel / 256;
                let second = usize::from(pixel[offsets.g]) * bins_per_channel / 256;
                let index = first * bins_per_channel + second;
                histogram[index] = histogram[index].saturating_add(1);
            }
        }
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        Ok(())
    };
    let visible_bytes = shape.row_bytes.saturating_mul(shape.height);
    let bands = joint_histogram_parallel_bands(pixels, bin_count, shape.height, visible_bytes);
    if bands < 2 {
        // One serial fold counts straight into the caller's bins.
        bins_out.fill(0);
        let bins = eidos_core::sync::Mutex::new(Some(bins_out));
        let (_, execution) = eidos_frame::row_execution::fold_visible_rows_with_policy(
            src.frame(),
            0,
            RowExecutionPolicy::Serial,
            || {
                bins.lock()
                    .ok()
                    .and_then(|mut bins| bins.take())
                    .unwrap_or_default()
            },
            |histogram, y, row| accumulate(histogram, y, row),
            |_, _| Ok(()),
        )?;
        return Ok((execution.into(), bytes_per_pixel));
    }
    // Each band of rows counts into its own bin array, then the arrays
    // merge into the caller's bins.
    partials.resize(bands.saturating_mul(bin_count), 0);
    let src_rows = args.src.visible_rows(0)?;
    let height = shape.height;
    let execution = eidos_frame::row_execution::for_each_tight_band_mut(
        partials,
        bands,
        bin_count,
        RowExecutionPolicy::Rayon,
        eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
        |parts, histograms| {
            for (part, histogram) in parts.zip(histograms.chunks_exact_mut(bin_count)) {
                histogram.fill(0);
                for y in part * height / bands..(part + 1) * height / bands {
                    let row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "joint histogram source row is outside frame data",
                    })?;
                    accumulate(histogram, y, row.data())?;
                }
            }
            Ok(())
        },
    )?;
    bins_out.fill(0);
    for histogram in partials[..bands * bin_count].chunks_exact(bin_count) {
        for (bin, &count) in bins_out.iter_mut().zip(histogram) {
            *bin = bin.saturating_add(count);
        }
    }
    Ok((execution, bytes_per_pixel))
}

/// The bands a Rayon count splits the rows into, at most one per worker,
/// each with enough samples per bin to pay for clearing and merging its
/// bin array; fewer than two keep the count serial, as do the shared
/// automatic scheduler's gates.
fn joint_histogram_parallel_bands(
    pixels: usize,
    bin_count: usize,
    rows: usize,
    visible_bytes: usize,
) -> usize {
    if !eidos_frame::row_execution::auto_prefers_rayon(rows, visible_bytes) {
        return 1;
    }
    let per_band = bin_count.saturating_mul(JOINT_HISTOGRAM_MIN_SAMPLES_PER_BAND_BIN);
    (pixels / per_band.max(1))
        .min(eidos_frame::row_execution::rayon_worker_threads())
        .min(rows)
}

fn record_joint_histogram_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    descriptor: eidos_core::FrameLeaseDescriptor,
    bin_count: usize,
    execution: ExecutionSummary,
    bytes_per_pixel: usize,
) {
    metrics.select_path(CvPathKind::Native);
    metrics.select_backend(CvBackendKind::ScalarSpecialized);
    execution.record_into(metrics);
    let pixels = u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
    metrics.record_pixels(pixels, 0);
    metrics.record_io_bytes(
        pixels.saturating_mul(bytes_per_pixel as u64),
        joint_histogram_bytes(bin_count) as u64,
    );
    metrics.record_output_items(bin_count as u64);
    metrics.record_scratch_high_water(joint_histogram_scratch_bytes(bin_count, execution));
}

fn joint_histogram_bytes(bin_count: usize) -> usize {
    bin_count.saturating_mul(core::mem::size_of::<u32>())
}

fn joint_histogram_scratch_bytes(bin_count: usize, execution: ExecutionSummary) -> usize {
    let live_accumulators = if execution.used_rayon() {
        execution.worker_threads()
    } else {
        1
    };
    joint_histogram_bytes(bin_count).saturating_mul(live_accumulators)
}
