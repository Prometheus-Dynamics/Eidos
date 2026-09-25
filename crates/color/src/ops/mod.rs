use crate::rows::{
    PackedAdjustmentPlan, color_matches, encoded_hsv_to_rgb, encoded_lab_to_rgb8, hsv_to_rgb_rows,
    lab_to_rgb_rows, mask_nv12_rows, mask_rows, mask_yuyv_rows, rgb_to_encoded_hsv,
    rgb_to_encoded_lab, rgb_to_hsv_rows, rgb_to_lab_rows, rgb_to_ycbcr_rows, rgb8_to_luma,
    validate_luma_dst, ycbcr_to_rgb_rows,
};
use crate::{
    AlphaPremultiply, AlphaUnpremultiply, ApplyMaskArgs, BayerColorPolicy, BayerDemosaicAlgorithm,
    BayerDemosaicToRgb, BayerToLuma, ChannelSwap, ColorAdjust, ColorAdjustArgs, ColorAdjustConfig,
    ColorAdjustmentBoundaries, ColorConversionAlgorithm, ColorConvertArgs, ColorConvertRoiArgs,
    ColorHistogram, ColorHistogramArgs, ColorHistogramResult, ColorHistogramRoiArgs, ColorMask,
    ColorMaskArgs, ColorMaskConfig, ColorMaskMaskedArgs, ColorMaskRoiArgs, ColorPercentileStats,
    ColorPercentiles, ColorStats, ColorStatsArgs, ColorStatsMaskedArgs, ColorStatsResult,
    ColorStatsRoiArgs, ColorToLuma, ColorToLumaArgs, ColorToLumaRoiArgs, EidosResult,
    HighBitDepthColorPolicy, HsvToRgbFrame, InPlaceChannelSwap, JointHistogram, JointHistogramArgs,
    JointHistogramResult, LabConversionPolicy, LabToRgbFrame, LumaCoefficientPolicy,
    LumaCoefficients, MaskApplicator, MergeMasks, MergeMasksArgs, PreparedColorConvertPlan,
    RgbToHsvFrame, RgbToLabFrame, RgbToYcbcrFrame, WeightedColorSample, YcbcrToRgbFrame,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc, Rgba8,
};
use eidos_frame::{
    BayerPattern, FrameFormatClass, FrameRoi, PackedChannels, mask_clear_rgb_packed_row,
    read_rgba8, validate_host_readable_layout, validate_mask_dst, validate_no_alias_if_required,
    validate_readable, validate_same_dimensions, validate_writable, visible_frame_bytes,
    write_rgba8,
};

const PACKED_COLOR_FORMATS: [(FourCc, u8); 6] = [
    (FourCc::RG24, 3),
    (FourCc::RGB3, 3),
    (FourCc::BGR3, 3),
    (FourCc::BG24, 3),
    (FourCc::RGBA, 4),
    (FourCc::BGRA, 4),
];

const fn packed_native_paths(operation_id: CvOperationId) -> [CvPathDeclaration; 6] {
    let mut paths = [CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::RG24,
        FourCc::RG24,
        3,
        3,
    ); 6];
    let mut index = 0;
    while index < PACKED_COLOR_FORMATS.len() {
        let (format, bytes_per_pixel) = PACKED_COLOR_FORMATS[index];
        paths[index] = CvPathDeclaration::new(
            operation_id,
            CvPathKind::Native,
            format,
            format,
            bytes_per_pixel,
            bytes_per_pixel,
        );
        index += 1;
    }
    paths
}

const fn packed_conversion_paths(operation_id: CvOperationId) -> [CvPathDeclaration; 36] {
    let mut paths = [CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::RG24,
        FourCc::RG24,
        3,
        3,
    ); 36];
    let mut input_index = 0;
    while input_index < PACKED_COLOR_FORMATS.len() {
        let (input_format, input_bytes) = PACKED_COLOR_FORMATS[input_index];
        let mut output_index = 0;
        while output_index < PACKED_COLOR_FORMATS.len() {
            let (output_format, output_bytes) = PACKED_COLOR_FORMATS[output_index];
            paths[input_index * PACKED_COLOR_FORMATS.len() + output_index] = CvPathDeclaration::new(
                operation_id,
                if input_index == output_index {
                    CvPathKind::Native
                } else {
                    CvPathKind::Converted
                },
                input_format,
                output_format,
                input_bytes,
                output_bytes,
            );
            output_index += 1;
        }
        input_index += 1;
    }
    paths
}

fn packed_conversion_path(input_format: FourCc, output_format: FourCc) -> CvPathKind {
    if input_format == output_format {
        CvPathKind::Native
    } else {
        CvPathKind::Converted
    }
}

fn record_row_parallelism(
    metrics: &mut eidos_core::CvMetricsState,
    execution: eidos_frame::row_execution::RowExecutionReport,
) {
    metrics.select_parallelism(
        if execution.used_rayon() {
            eidos_core::CvParallelismKind::Rayon
        } else {
            eidos_core::CvParallelismKind::Serial
        },
        execution.worker_threads(),
    );
}

fn finish_color_row_operation(
    metrics: &mut eidos_core::CvMetricsState,
    timer: eidos_core::CvTimer,
    result: EidosResult<eidos_frame::row_execution::RowExecutionReport>,
    pixels: u64,
    input_bytes_per_pixel: usize,
    output_bytes_per_pixel: usize,
) -> EidosResult<()> {
    if let Ok(execution) = &result {
        record_row_parallelism(metrics, *execution);
        metrics.record_pixels(pixels, pixels);
        metrics.record_io_bytes(
            pixels.saturating_mul(input_bytes_per_pixel as u64),
            pixels.saturating_mul(output_bytes_per_pixel as u64),
        );
    }
    metrics.finish(timer);
    result.map(|_| ())
}

macro_rules! impl_color_instrumented_op {
    ($type:ty, $operation_id:expr, $paths:expr) => {
        impl $type {
            pub fn supported_paths() -> &'static [CvPathDeclaration] {
                $paths
            }

            pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
                self.set_metrics_level(level);
                self
            }

            pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
                self.set_path_policy(policy);
                self
            }
        }

        impl CvInstrumentedOp for $type {
            fn operation_id(&self) -> CvOperationId {
                $operation_id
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
    };
}

mod adjust;
mod alpha;
mod baseline;
mod bayer;
mod channel_swap;
mod colorspace;
mod histogram;
mod mask;
mod mask_applicator;
mod merge_masks;
mod policies;
mod stats;
mod to_luma;
