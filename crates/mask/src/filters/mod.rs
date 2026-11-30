use crate::telemetry::MeasureNoted as _;
use crate::types::ZhangSuenRowRange;
use crate::{
    AreaCleanupConfig, BorderClear, ConnectedComponents, ConnectedComponentsArgs,
    DistanceLabelPolicy, DistanceMetric, DistanceTransform, DistanceTransformArgs, EidosResult,
    FloodFillDiagnostics, FloodFillOutputArgs, FloodFillOutputMode, GradientGate, GradientGateArgs,
    GradientGateConfig, HoleFill, LumaFloodFillArgs, LumaFloodFillConfig, MajorityFilter,
    MaskDownscale, MaskDownscaleArgs, MaskDownscaleConfig, MaskInPlaceArgs, Morphology,
    MorphologyArgs, MorphologyConfig, MorphologyOp, NeighborhoodConfig, RemoveSmallHoles,
    RemoveSmallNoise, SeededFloodFill, SeededFloodFillArgs, SeededFloodFillConfig,
    SeededFloodFillRoiArgs, Skeletonize, SkeletonizeAlgorithm, SkeletonizeConfig, SparsePruner,
    ThresholdArgs, ThresholdConfig, ThresholdLuma, ToleranceLumaFloodFill, WatershedPrep,
    WatershedPrepConfig,
};
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, CvRun,
};
use eidos_core::{EidosError, MaskFrame};
use eidos_frame::{
    FrameFormatClass, LumaPolicy, allocate_mask_like, luma_source_ref, roi_view, validate_mask_dst,
    validate_no_alias_if_required, validate_no_alias_if_required_ref, validate_same_dimensions,
    validate_same_dimensions_ref, validate_writable, visible_frame_bytes,
};
use eidos_scratch::{Scratch, ScratchDiagnostics};

pub(crate) mod baseline;
mod border_clear;
mod cleanup;
mod distance_transform;
mod downscale;
mod downscale_kernel;
mod flood_fill;
mod gradient_gate;
mod hole_fill;
mod majority;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
pub(crate) mod rvv;
mod skeletonize;
mod watershed;

/// Times one in-place mask filter call whose kernel returns the backend it
/// ran, recording a native full-frame read and write of the mask.
fn measure_in_place_mask(
    metrics: &mut eidos_core::CvMetricsState,
    mask: &mut MaskFrame,
    filter: impl FnOnce(&mut MaskFrame) -> EidosResult<CvBackendKind>,
) -> EidosResult<()> {
    measure_in_place_mask_executor(metrics, mask, |mask| {
        Ok((
            filter(mask)?,
            eidos_frame::row_execution::ExecutionSummary::serial(),
        ))
    })
}

/// [`measure_in_place_mask`] for a filter that reports its executor.
fn measure_in_place_mask_executor(
    metrics: &mut eidos_core::CvMetricsState,
    mask: &mut MaskFrame,
    filter: impl FnOnce(
        &mut MaskFrame,
    )
        -> EidosResult<(CvBackendKind, eidos_frame::row_execution::ExecutionSummary)>,
) -> EidosResult<()> {
    let descriptor = mask.as_frame().descriptor();
    metrics.measure_noted(
        descriptor.fourcc,
        descriptor.fourcc,
        CvDimensions::from(&descriptor),
        || {
            let (backend, executor) = filter(mask)?;
            let pixels = crate::telemetry::pixel_count(descriptor.width, descriptor.height);
            Ok((
                (),
                executor.on(crate::telemetry::mask_run(backend, pixels, pixels)),
            ))
        },
    )
}

/// Native paths of an in-place mask filter: each mask format in, same out.
const fn in_place_mask_paths(operation_id: CvOperationId) -> [CvPathDeclaration; 2] {
    CvPathDeclaration::native_for(operation_id, crate::MASK_FORMATS, 1, 1)
}
