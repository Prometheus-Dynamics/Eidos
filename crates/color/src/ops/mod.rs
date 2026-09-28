use crate::rows::{
    PackedAdjustmentPlan, color_matches, encoded_hsv_to_rgb, encoded_lab_to_rgb8, hsv_to_rgb_row,
    lab_to_rgb_row, mask_nv12_rows, mask_rows, mask_yuyv_rows, rgb_to_encoded_hsv,
    rgb_to_encoded_lab, rgb_to_hsv_row, rgb_to_lab_row, rgb_to_ycbcr_row, rgb_to_ycbcr_rows,
    rgb8_to_luma, validate_luma_dst, ycbcr_to_rgb_row, ycbcr_to_rgb_rows,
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
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsState, CvOperationId,
    CvPathDeclaration, CvPathKind, CvPathPolicy, CvRun, EidosError, FourCc, FrameLeaseDescriptor,
    Rgba8,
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

/// Single-channel one-byte layouts: binary masks and luma planes.
const SINGLE_BYTE_FORMATS: [(FourCc, u8); 2] = [(FourCc::R8, 1), (FourCc::GREY, 1)];

/// Single-plane Bayer mosaics, one byte per pixel.
const BAYER_FORMATS: [(FourCc, u8); 4] = [
    (FourCc::RGGB, 1),
    (FourCc::BGGR, 1),
    (FourCc::GBRG, 1),
    (FourCc::GRBG, 1),
];

/// Writes one `path_kind` declaration for every `inputs` x `outputs` pair
/// into `paths` from `start`, and returns the index after the last one.
const fn write_format_pair_paths(
    paths: &mut [CvPathDeclaration],
    start: usize,
    operation_id: CvOperationId,
    path_kind: CvPathKind,
    inputs: &[(FourCc, u8)],
    outputs: &[(FourCc, u8)],
) -> usize {
    let mut index = start;
    let mut input_index = 0;
    while input_index < inputs.len() {
        let (input_format, input_bytes) = inputs[input_index];
        let mut output_index = 0;
        while output_index < outputs.len() {
            let (output_format, output_bytes) = outputs[output_index];
            paths[index] = CvPathDeclaration::new(
                operation_id,
                path_kind,
                input_format,
                output_format,
                input_bytes,
                output_bytes,
            );
            index += 1;
            output_index += 1;
        }
        input_index += 1;
    }
    index
}

/// Declares `path_kind` for every `inputs` x `outputs` pair.
const fn format_pair_paths<const N: usize>(
    operation_id: CvOperationId,
    path_kind: CvPathKind,
    inputs: &[(FourCc, u8)],
    outputs: &[(FourCc, u8)],
) -> [CvPathDeclaration; N] {
    let mut paths =
        [CvPathDeclaration::new(operation_id, path_kind, FourCc::R8, FourCc::R8, 1, 1); N];
    let end = write_format_pair_paths(&mut paths, 0, operation_id, path_kind, inputs, outputs);
    assert!(end == N, "declared path count does not match format pairs");
    paths
}

/// A call record for an operation that reads and writes `pixels` pixels at
/// the given per-pixel byte widths.
fn color_run(
    path: CvPathKind,
    backend: CvBackendKind,
    pixels: u64,
    input_bytes_per_pixel: usize,
    output_bytes_per_pixel: usize,
) -> CvRun {
    CvRun::new(path, backend)
        .with_pixels(pixels, pixels)
        .with_io_bytes(
            pixels.saturating_mul(input_bytes_per_pixel as u64),
            pixels.saturating_mul(output_bytes_per_pixel as u64),
        )
}

fn frame_pixels(descriptor: &FrameLeaseDescriptor) -> u64 {
    u64::from(descriptor.width) * u64::from(descriptor.height)
}

fn roi_dimensions(roi: FrameRoi) -> CvDimensions {
    CvDimensions {
        width: roi.width,
        height: roi.height,
    }
}

fn roi_pixels(roi: FrameRoi) -> u64 {
    u64::from(roi.width) * u64::from(roi.height)
}

/// Times one pixel call on a frame described by `input` and records the
/// [`CvRun`] its `work` returns.
fn measure_color(
    metrics: &mut CvMetricsState,
    input: &FrameLeaseDescriptor,
    output_format: FourCc,
    roi: Option<FrameRoi>,
    work: impl FnOnce() -> EidosResult<CvRun>,
) -> EidosResult<()> {
    metrics.measure_roi(
        input.fourcc,
        output_format,
        CvDimensions::from(input),
        roi.map(roi_dimensions),
        || work().map(|run| ((), run)),
    )
}

/// Runs `row(y, visible_row)` over every row of plane 0 and returns the
/// executor that ran. Under an automatic policy the rows go to the shared
/// executor only when it picks Rayon for `hint`; otherwise they keep a frame
/// loop here: through the executor's serial loop, apply-mask rows measured
/// 1.1-1.2x slower.
#[inline(always)]
fn for_each_packed_row<F>(
    frame: &mut eidos_core::FrameLease,
    policy: eidos_frame::row_execution::RowExecutionPolicy,
    hint: eidos_frame::row_execution::RowExecutionWorkHint,
    row: F,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    use eidos_frame::row_execution::{
        ExecutionSummary, RowExecutionPolicy, auto_prefers_rayon_with_hint,
        for_each_visible_row_mut_with_policy_and_hint,
    };
    let shape = frame.plane_shape(0)?;
    if policy == RowExecutionPolicy::Auto
        && auto_prefers_rayon_with_hint(
            shape.height,
            shape.row_bytes.saturating_mul(shape.height),
            hint,
        )
    {
        return for_each_visible_row_mut_with_policy_and_hint(
            frame,
            0,
            RowExecutionPolicy::Rayon,
            hint,
            row,
        )
        .map(ExecutionSummary::from);
    }
    let mut result = Ok(());
    frame
        .visible_rows_mut(0)?
        .for_each_row_mut(|y, mut visible| {
            if result.is_ok() {
                result = row(y, visible.data());
            }
        });
    result.map(|()| ExecutionSummary::serial())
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
    execution.record_into(metrics);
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
