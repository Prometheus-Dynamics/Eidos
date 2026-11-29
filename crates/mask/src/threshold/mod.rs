use crate::telemetry::MeasureNoted as _;
use crate::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics,
    AdaptiveThresholdConfig, BinaryRun, BradleyRothThreshold, BradleyRothThresholdConfig,
    CompactRunImage, EidosResult, HysteresisThreshold, HysteresisThresholdConfig,
    HysteresisThresholdDiagnostics, IntegralNiblackThreshold, IntegralSauvolaThreshold,
    LocalThresholdConfig, MaskOutput, MaskOutputResult, MaskSpec, MeanSauvolaCascadeThreshold,
    MeanSauvolaCascadeThresholdConfig, NiblackThreshold, OtsuThresholdArgs, RoiThresholdArgs,
    RowRun, RunImage, SauvolaThreshold, ThresholdArgs, ThresholdConfig, ThresholdLuma,
    ThresholdOutputArgs, TriangleThreshold,
};
#[cfg(all(test, feature = "rayon"))]
pub(crate) use baseline::FIXED_THRESHOLD_WORK_HINT;
pub(crate) use baseline::{SlicedRunsRoute, adaptive_mean_threshold_compact_runs_advance};
use eidos_core::FrameLeaseCompat;
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvOperationId, CvPathDeclaration, CvPathPolicy,
    EidosError, FourCc, FrameLease, FrameRef, MaskFrame,
};
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::{
    LumaPolicy, LumaSourceKind, PackedChannels, allocate_mask_like, luma_source, luma_source_ref,
    roi_view, validate_mask_dst, validate_no_alias_if_required, validate_no_alias_if_required_ref,
    validate_same_dimensions, validate_same_dimensions_ref, validate_writable,
};
use eidos_scratch::{Scratch, ScratchDiagnostics};
pub(crate) use parallel::ParallelWindow;
use parallel::try_parallel;

mod adaptive;
mod baseline;
mod fixed;
mod global;
mod hysteresis;
mod output;
mod parallel;

pub use global::OtsuThreshold;

/// Times one luma-to-mask threshold call over a `width` x `height` region of
/// `src`. The recorded backend is the widest kernel the row dispatchers noted
/// while `threshold` ran (scalar when none vectorized), on the native or
/// derived-luma path `src`'s format takes.
fn measure_luma_threshold(
    metrics: &mut eidos_core::CvMetricsState,
    src: FrameRef<'_>,
    dst_format: FourCc,
    region: (u32, u32),
    threshold: impl FnOnce() -> EidosResult<()>,
) -> EidosResult<()> {
    measure_luma_threshold_executor(metrics, src, dst_format, region, || {
        threshold().map(|()| ExecutionSummary::serial())
    })
}

/// [`measure_luma_threshold`] for a threshold that reports its executor.
fn measure_luma_threshold_executor(
    metrics: &mut eidos_core::CvMetricsState,
    src: FrameRef<'_>,
    dst_format: FourCc,
    (width, height): (u32, u32),
    threshold: impl FnOnce() -> EidosResult<ExecutionSummary>,
) -> EidosResult<()> {
    let descriptor = src.descriptor();
    metrics.measure_noted(
        descriptor.fourcc,
        dst_format,
        CvDimensions::from(&descriptor),
        || {
            let (result, backend) =
                eidos_frame::backend_tally::tally(CvBackendKind::Scalar, threshold);
            let run = result?.on(crate::telemetry::luma_to_mask_run(
                descriptor.fourcc,
                width,
                height,
                backend,
            ));
            Ok(((), run))
        },
    )
}

/// The full visible region of `src`.
fn full_region(src: FrameRef<'_>) -> (u32, u32) {
    let descriptor = src.descriptor();
    (descriptor.width, descriptor.height)
}
