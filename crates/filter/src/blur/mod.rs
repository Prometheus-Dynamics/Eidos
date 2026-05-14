use crate::validation::validate_luma_dst;
use crate::{
    BilateralConfig, BilateralFilter, BilateralSpatialSupport, BlurConfig, BorderMode, BoxBlur,
    EidosResult, FrameToFrameArgs, GaussianBlur, LocalFilter, LocalFilterConfig, LocalFilterMode,
    MedianBlur, SpeckleDenoise, SpeckleDenoiseConfig,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    FrameFormatClass, LumaPolicy, LumaRows, LumaSourceKind, PackedChannels, luma_source,
    median_3x3_u8_clamp_row, validate_no_alias_if_required, validate_same_dimensions,
    validate_writable, visible_frame_bytes,
};
use eidos_sampling::{border_coord, sample_luma};

mod baseline;
mod bilateral;
mod bilateral_backend;
mod box_blur;
mod gaussian;
mod local;
mod median;
mod speckle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LumaFilterKernel {
    pub(crate) input_format: FourCc,
    pub(crate) path_kind: CvPathKind,
    pub(crate) input_reads_per_pixel: u8,
}

pub(crate) fn luma_filter_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
    let format = match input_format {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BG24 | FourCc::BGR3 => {
            FrameFormatClass::PackedColor(PackedChannels::Rgb)
        }
        FourCc::RGBA | FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        _ => return 0,
    };
    visible_frame_bytes(width, height, format).unwrap_or(0) as u64
}

pub(crate) fn luma_filter_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

pub(crate) const fn luma_filter_path(
    operation_id: CvOperationId,
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        operation_id,
        path_kind,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
    .with_scratch(true)
}

pub(crate) fn luma_filter_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<LumaFilterKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    let (path_kind, input_reads_per_pixel) = match input_format {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => (CvPathKind::Native, 1),
        FourCc::YUYV => (CvPathKind::DerivedLuma, 2),
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24 => (CvPathKind::DerivedLuma, 3),
        FourCc::RGBA | FourCc::BGRA => (CvPathKind::DerivedLuma, 4),
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: input_format,
            });
        }
    };
    Ok(LumaFilterKernel {
        input_format,
        path_kind,
        input_reads_per_pixel,
    })
}
