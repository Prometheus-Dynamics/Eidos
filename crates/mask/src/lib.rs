use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

mod components;
mod filters;
mod ops;
mod tile_mean;
mod threshold;
mod types;

pub use ops::InvertMask;
pub use tile_mean::{TileMeanMaskConfig, threshold_tile_mean_to_mask};
pub use threshold::OtsuThreshold;
pub use types::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics,
    AdaptiveThresholdConfig, AreaCleanupConfig, BinaryRepresentation, BinaryRun, BitMaskImage,
    BorderClear, BoxLocalHighPassThreshold, BoxLocalHighPassThresholdConfig, BradleyRothThreshold,
    BradleyRothThresholdConfig, CclBandBoundaryRun, CclBandComponent, CclBandPlan, CclBandRange,
    CclBoundaryMerge, CclWorkspace, CompactRunImage, Component, ComponentFeature,
    ComponentFeatures, ComponentFilterArgs, ComponentFilterConfig, ComponentMoments,
    ComponentNormalizedMoments, ComponentRunSpan, Components, ConnectedComponents,
    ConnectedComponentsAlgorithm, ConnectedComponentsArgs, ConnectedComponentsDiagnostics,
    ConnectedComponentsRoiArgs, Connectivity, DistanceLabelPolicy, DistanceMetric,
    DistanceTransform, DistanceTransformArgs, FloodFillDiagnostics, FloodFillOutputArgs,
    FloodFillOutputMode, GradientGate, GradientGateArgs, GradientGateConfig, GrayscaleArithmetic,
    GrayscaleArithmeticArgs, GrayscaleArithmeticConfig, GrayscaleArithmeticOp, HitOrMiss,
    HitOrMissArgs, HitOrMissKernel, HitOrMissValue, HoleFill, HysteresisThreshold,
    HysteresisThresholdConfig, HysteresisThresholdDiagnostics, IntegralNiblackThreshold,
    IntegralSauvolaThreshold, InvertMaskArgs, LabelImage, LabelImageFormat, LabelStorage,
    LocalStatsWorkspace, LocalThresholdConfig, LumaFloodFillArgs, LumaFloodFillConfig,
    MajorityFilter, MaskCombine, MaskCombineArgs, MaskCombineOp, MaskCopy, MaskCopyArgs,
    MaskDownscale, MaskDownscaleArgs, MaskDownscaleConfig, MaskFill, MaskFillArgs, MaskInPlaceArgs,
    MaskLumaFormatPolicy, MaskOutput, MaskOutputResult, MaskSparseApply, MaskSparseApplyArgs,
    MaskSpec, MeanSauvolaCascadeThreshold, MeanSauvolaCascadeThresholdConfig,
    MorphologicalReconstruction, MorphologicalReconstructionArgs, Morphology, MorphologyArgs,
    MorphologyConfig, MorphologyKernel, MorphologyKernelConfig, MorphologyOp, NeighborhoodConfig,
    NiblackThreshold, OtsuThresholdArgs, RemoveSmallHoles, RemoveSmallNoise, RoiThresholdArgs,
    RowRun, RunImage, SauvolaThreshold, SeededFloodFill, SeededFloodFillArgs,
    SeededFloodFillConfig, SeededFloodFillRoiArgs, Skeletonize, SkeletonizeAlgorithm,
    SkeletonizeConfig, SparsePruner, ThresholdArgs, ThresholdConfig, ThresholdLuma,
    ThresholdOutputArgs, ThresholdPolarity, ToleranceLumaFloodFill, TriangleThreshold,
    WatershedPrep, WatershedPrepAlgorithm, WatershedPrepConfig,
};

#[cfg(test)]
mod tests;
