use crate::validation::validate_luma_dst;
use crate::{
    BilateralConfig, BilateralFilter, BilateralSpatialSupport, BlurConfig, BorderMode, BoxBlur,
    EidosResult, FastGuidedFilter, FastGuidedFilterConfig, FrameToFrameArgs, GaussianBlur,
    LocalFilter, LocalFilterConfig, LocalFilterMode, MedianBlur, RecursiveGaussianBlur,
    RecursiveGaussianConfig, SpeckleDenoise, SpeckleDenoiseConfig,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsState, CvOperationId,
    CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    FrameFormatClass, LumaPolicy, LumaRows, LumaSourceKind, PackedChannels, luma_source_ref,
    validate_no_alias_if_required_ref, validate_same_dimensions_ref, validate_writable,
    visible_frame_bytes,
};
use eidos_sampling::{border_coord, sample_luma};

macro_rules! luma_filter_paths {
    ($paths:ident, $path_fn:ident, $operation_id:expr) => {
        const $paths: &[CvPathDeclaration] = &[
            $path_fn(FourCc::R8, FourCc::R8, CvPathKind::Native, 1),
            $path_fn(FourCc::R8, FourCc::GREY, CvPathKind::Native, 1),
            $path_fn(FourCc::GREY, FourCc::R8, CvPathKind::Native, 1),
            $path_fn(FourCc::GREY, FourCc::GREY, CvPathKind::Native, 1),
            $path_fn(FourCc::NV12, FourCc::R8, CvPathKind::Native, 1),
            $path_fn(FourCc::NV12, FourCc::GREY, CvPathKind::Native, 1),
            $path_fn(FourCc::YUYV, FourCc::R8, CvPathKind::DerivedLuma, 2),
            $path_fn(FourCc::YUYV, FourCc::GREY, CvPathKind::DerivedLuma, 2),
            $path_fn(FourCc::RG24, FourCc::R8, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::RG24, FourCc::GREY, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::RGB3, FourCc::R8, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::RGB3, FourCc::GREY, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::BGR3, FourCc::R8, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::BGR3, FourCc::GREY, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::BG24, FourCc::R8, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::BG24, FourCc::GREY, CvPathKind::DerivedLuma, 3),
            $path_fn(FourCc::RGBA, FourCc::R8, CvPathKind::DerivedLuma, 4),
            $path_fn(FourCc::RGBA, FourCc::GREY, CvPathKind::DerivedLuma, 4),
            $path_fn(FourCc::BGRA, FourCc::R8, CvPathKind::DerivedLuma, 4),
            $path_fn(FourCc::BGRA, FourCc::GREY, CvPathKind::DerivedLuma, 4),
        ];

        const fn $path_fn(
            input_format: FourCc,
            output_format: FourCc,
            path_kind: CvPathKind,
            input_reads_per_pixel: u8,
        ) -> CvPathDeclaration {
            luma_filter_path(
                $operation_id,
                input_format,
                output_format,
                path_kind,
                input_reads_per_pixel,
            )
        }
    };
}
pub(crate) use luma_filter_paths;

pub(crate) use color::{BilateralColorTap, ColorChannelPlanes};

pub(crate) mod baseline;
mod bilateral;
mod bilateral_backend;
mod box_blur;
mod color;
mod gaussian;
mod guided;
mod guided_output;
mod local;
mod median;
mod recursive_gaussian;
mod recursive_gaussian_vector;
mod speckle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LumaFilterKernel {
    pub(crate) input_format: FourCc,
    pub(crate) path_kind: CvPathKind,
    pub(crate) input_reads_per_pixel: u8,
}

pub(crate) fn luma_filter_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
    let format = match input_format {
        FourCc::R8
        | FourCc::GREY
        | FourCc::NV12
        | FourCc::NV21
        | FourCc::I420
        | FourCc::YU12
        | FourCc::YV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::UYVY => FrameFormatClass::Uyvy,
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

/// Path a luma source actually took: native luma bytes or luma derived from
/// packed/YUYV samples.
pub(crate) const fn luma_source_path(kind: LumaSourceKind) -> CvPathKind {
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => CvPathKind::Native,
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            CvPathKind::DerivedLuma
        }
    }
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
        FourCc::R8
        | FourCc::GREY
        | FourCc::NV12
        | FourCc::NV21
        | FourCc::I420
        | FourCc::YU12
        | FourCc::YV12 => (CvPathKind::Native, 1),
        FourCc::YUYV | FourCc::UYVY => (CvPathKind::DerivedLuma, 2),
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

/// Work hint of the derived-luma decode ahead of the parallel 3x3 box and
/// Gaussian routes. On the CM5 at 1080p the decode plus Rayon rows ran at
/// 0.55-0.67x of the serial rings for packed and YUYV sources.
pub(crate) const BLUR_3X3_DERIVED_DECODE_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::LightNative;

/// Work hint of the derived-luma decode ahead of the parallel median and
/// local-filter routes of `radius`. On the CM5 at 1080p the packed 3x3
/// median ran at 0.66x and the local median at 0.76x of the serial ring.
pub(crate) const fn window_derived_decode_hint(
    radius: u32,
) -> eidos_frame::row_execution::RowExecutionWorkHint {
    if radius == 1 {
        eidos_frame::row_execution::RowExecutionWorkHint::LightNative
    } else {
        eidos_frame::row_execution::RowExecutionWorkHint::Balanced
    }
}
