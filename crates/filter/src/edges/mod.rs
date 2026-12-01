use crate::blur::{
    LumaFilterKernel, luma_filter_input_bytes, luma_filter_kernel, luma_filter_output_bytes,
    luma_filter_path,
};
use crate::validation::{validate_edge_dst, validate_luma_dst};
use crate::{
    BorderMode, Canny, DifferenceOfGaussians, DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig,
    EdgeKernel, EdgeLuma, EdgeToEdgeArgs, EidosResult, FrameToFrameArgs, GradientOutput,
    GradientOutputArgs, LaplacianOfGaussian, LaplacianOfGaussianConfig, NonMaxSuppression,
    NonMaxSuppressionConfig, SobelEdges,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError,
    FourCc,
};
use eidos_frame::{
    Gradient3x3MagnitudeMode, LumaPolicy, LumaRow, LumaRows, LumaSourceKind, PackedChannels,
    gradient_3x3_magnitude_u8_clamp_row, luma_source_ref, row_execution,
    validate_no_alias_if_required, validate_no_alias_if_required_ref, validate_same_dimensions,
    validate_same_dimensions_ref, validate_writable,
};
use eidos_sampling::sample_luma;

macro_rules! edge_filter_paths {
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

mod baseline;
mod canny;
pub(crate) use canny::CannyScratch;
mod dog;

/// DoG horizontal sums: `i16` where the vertical pass runs on the vector
/// layer, whose 16-bit rows are signed, and `u16` elsewhere, for the
/// hand-written x86 and NEON kernels and the auto-vectorized scalar pass.
/// Every sum is at most `16 * 255`, so both types hold it exactly.
#[cfg(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
pub(crate) type DogSum = i16;
#[cfg(not(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
)))]
pub(crate) type DogSum = u16;

/// Whether Sobel, Prewitt and Scharr run on the vector layer in this build.
#[cfg(test)]
pub(crate) const fn vector_layer_gradients() -> bool {
    baseline::VECTOR_LAYER_GRADIENTS
}
mod edge_luma;

/// Scratch the serial radius-1 LoG route keeps across calls.
#[derive(Default)]
pub(crate) struct LogRadius1Scratch {
    /// Three blurred rows, slot `y % 3`.
    blurred: Vec<u8>,
    /// One row of vertical sums.
    sums: Vec<i16>,
    /// Decoded luma of derived sources.
    luma: Option<crate::lanes::LumaRing<3>>,
}

impl LogRadius1Scratch {
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.blurred
            .capacity()
            .saturating_add(self.sums.capacity().saturating_mul(2))
            .saturating_add(
                self.luma
                    .as_ref()
                    .map_or(0, crate::lanes::LumaRing::capacity_bytes),
            )
    }
}

/// One task's blurred rows of `log_radius1_clamp_rows_parallel`.
#[derive(Default)]
pub(crate) struct LogBand {
    /// Three blurred rows, slot `y % 3`, and the row each slot holds.
    blurred: Vec<u8>,
    tags: [usize; 3],
    /// One row of vertical sums.
    sums: Vec<i16>,
}

impl LogBand {
    /// Bytes the rows hold.
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.blurred.capacity() + self.sums.capacity() * core::mem::size_of::<i16>()
    }
}

impl crate::scratch_pool::Reusable for LogBand {
    /// Row width.
    type Shape = usize;

    fn build(width: usize) -> Self {
        Self {
            blurred: vec![0; width.saturating_mul(3)],
            tags: [usize::MAX; 3],
            sums: vec![0; width],
        }
    }

    fn reset(&mut self, width: usize) -> bool {
        self.tags = [usize::MAX; 3];
        crate::scratch_pool::fits(&self.blurred, width.saturating_mul(3))
            && crate::scratch_pool::fits(&self.sums, width)
    }
}

#[cfg(all(test, feature = "rayon"))]
pub(crate) use dog::dog_work_hint;
#[cfg(all(test, feature = "rayon"))]
pub(crate) use edge_luma::{EDGE_DERIVED_DECODE_HINT, edge_3x3_vector_route_applies};
mod gradient_output;
mod log;
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
pub(crate) mod neon;
mod non_max;
mod sobel;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
pub(crate) mod x86;
