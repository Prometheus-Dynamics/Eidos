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
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathKind, CvPathPolicy,
};
use eidos_core::{EidosError, MaskFrame};
use eidos_frame::{
    FrameFormatClass, LumaPolicy, allocate_mask_like, luma_source, roi_view, validate_mask_dst,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
    visible_frame_bytes,
};
use eidos_scratch::{Scratch, ScratchDiagnostics};

mod baseline;
mod border_clear;
mod cleanup;
mod distance_transform;
mod downscale;
mod downscale_kernel;
mod flood_fill;
mod gradient_gate;
mod hole_fill;
mod majority;
mod skeletonize;
mod watershed;
