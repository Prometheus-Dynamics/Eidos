use crate::validation::validate_motion_dst;
use crate::{
    AbsoluteDifference, AbsoluteDifferenceArgs, AbsoluteDifferenceRoiArgs, EidosResult,
    FrameDifference, FrameDifferenceArgs, FrameDifferenceConfig, FrameDifferenceRoiArgs,
    HeatMapFade, HeatMapFadeArgs, HeatMapFadeConfig, MotionTrail, MotionTrailArgs,
    MotionTrailConfig, ThresholdDifference, ThresholdDifferenceConfig,
};
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError,
    FourCc,
};
use eidos_frame::{
    FrameFormatClass, LumaSourceKind, PackedChannels, luma_source, validate_no_alias_if_required,
    validate_same_dimensions, validate_writable, visible_frame_bytes,
};

mod absolute;
mod baseline;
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

pub(crate) fn record_row_execution(
    metrics: &mut eidos_core::CvMetricsState,
    execution: eidos_frame::row_execution::RowExecutionReport,
) {
    metrics.select_parallelism(
        if execution.used_rayon() {
            CvParallelismKind::Rayon
        } else {
            CvParallelismKind::Serial
        },
        execution.worker_threads(),
    );
}
