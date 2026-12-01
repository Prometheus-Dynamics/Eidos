use crate::validation::validate_motion_dst;
use crate::{
    AbsoluteDifference, AbsoluteDifferenceArgs, AbsoluteDifferenceRoiArgs, EidosResult,
    FrameDifference, FrameDifferenceArgs, FrameDifferenceConfig, FrameDifferenceRoiArgs,
    HeatMapFade, HeatMapFadeArgs, HeatMapFadeConfig, MotionTrail, MotionTrailArgs,
    MotionTrailConfig, ThresholdDifference, ThresholdDifferenceConfig,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvOperationId, CvPathDeclaration, CvPathKind,
    CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    FrameFormatClass, LumaSourceKind, PackedChannels, luma_source_ref,
    validate_no_alias_if_required_ref, validate_same_dimensions, validate_same_dimensions_ref,
    validate_writable, visible_frame_bytes,
};

mod absolute;
mod baseline;
pub(crate) use baseline::StateRing;
#[cfg(test)]
pub(crate) use baseline::packed_pairs_on_lanes;
mod frame_difference;
mod heatmap;
mod threshold;
mod trail;

pub(crate) fn pointwise_u8_backend(width: usize) -> CvBackendKind {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if width >= 16 && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if width >= 16 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    #[cfg(feature = "simd")]
    if width >= eidos_frame::row_kernels::simd::U8_LANES
        && eidos_frame::row_kernels::simd::is_preferred_u8_backend()
    {
        return CvBackendKind::PortableSimd;
    }
    let _ = width;
    CvBackendKind::ScalarSpecialized
}
