use crate::blur::{luma_filter_input_bytes, luma_filter_kernel, luma_filter_output_bytes};
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsState, CvOperationId,
    CvPathDeclaration, CvPathKind, CvPathPolicy, FourCc,
};
use eidos_frame::{LumaSourceKind, row_execution};

mod api;
pub(crate) use api::*;
#[cfg(all(test, feature = "rayon"))]
pub(crate) use api::{CONVOLUTION_DERIVED_DECODE_HINT, CONVOLUTION_WORK_HINT};
mod i16_rows;
pub(crate) use i16_rows::*;
mod f32_rows;
pub(crate) use f32_rows::*;
mod samples;
pub(crate) use samples::*;
mod detect;
pub(crate) use detect::*;
pub(crate) mod f32_vector;
mod int3x3_vector;
pub(crate) use int3x3_vector::*;
mod utils;
pub(crate) use utils::*;

macro_rules! convolution_paths {
    ($name:ident, $operation_id:expr, $yuyv_expects_scratch:expr) => {
        const $name: &[CvPathDeclaration] = &[
            convolution_path(
                $operation_id,
                FourCc::R8,
                FourCc::R8,
                CvPathKind::Native,
                1,
                false,
            ),
            convolution_path(
                $operation_id,
                FourCc::R8,
                FourCc::GREY,
                CvPathKind::Native,
                1,
                false,
            ),
            convolution_path(
                $operation_id,
                FourCc::GREY,
                FourCc::R8,
                CvPathKind::Native,
                1,
                false,
            ),
            convolution_path(
                $operation_id,
                FourCc::GREY,
                FourCc::GREY,
                CvPathKind::Native,
                1,
                false,
            ),
            convolution_path(
                $operation_id,
                FourCc::NV12,
                FourCc::R8,
                CvPathKind::Native,
                1,
                false,
            ),
            convolution_path(
                $operation_id,
                FourCc::NV12,
                FourCc::GREY,
                CvPathKind::Native,
                1,
                false,
            ),
            convolution_path(
                $operation_id,
                FourCc::YUYV,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                2,
                $yuyv_expects_scratch,
            ),
            convolution_path(
                $operation_id,
                FourCc::YUYV,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                2,
                $yuyv_expects_scratch,
            ),
            convolution_path(
                $operation_id,
                FourCc::RG24,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::RG24,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::RGB3,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::RGB3,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::BGR3,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::BGR3,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::BG24,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::BG24,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::RGBA,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                4,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::RGBA,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                4,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::BGRA,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                4,
                true,
            ),
            convolution_path(
                $operation_id,
                FourCc::BGRA,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                4,
                true,
            ),
        ];
    };
}

convolution_paths!(CONVOLVE_LUMA_PATHS, CvOperationId::FilterConvolveLuma, true);
convolution_paths!(
    CONVOLVE_LUMA_F32_PATHS,
    CvOperationId::FilterConvolveLumaF32,
    false
);

const fn convolution_path(
    operation_id: CvOperationId,
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
    expects_scratch: bool,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        operation_id,
        path_kind,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
    .with_scratch(expects_scratch)
}
