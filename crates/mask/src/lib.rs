use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

mod components;
mod filters;
mod ops;
mod threshold;
mod types;

pub use ops::InvertMask;
pub use threshold::OtsuThreshold;
pub use types::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveThresholdConfig, AreaCleanupConfig,
    BorderClear, Component, ComponentFeature, ComponentFeatures, ComponentFilterArgs,
    ComponentFilterConfig, ComponentMoments, ComponentNormalizedMoments, ComponentRunSpan,
    Components, ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs,
    ConnectedComponentsDiagnostics, ConnectedComponentsRoiArgs, Connectivity, DistanceLabelPolicy,
    DistanceMetric, DistanceTransform, DistanceTransformArgs, FloodFillDiagnostics,
    FloodFillOutputArgs, FloodFillOutputMode, GradientGate, GradientGateArgs, GradientGateConfig,
    GrayscaleArithmetic, GrayscaleArithmeticArgs, GrayscaleArithmeticConfig, GrayscaleArithmeticOp,
    HitOrMiss, HitOrMissArgs, HitOrMissKernel, HitOrMissValue, HoleFill, HysteresisThreshold,
    HysteresisThresholdConfig, HysteresisThresholdDiagnostics, InvertMaskArgs, LabelImage,
    LabelImageFormat, LabelStorage, LocalThresholdConfig, LumaFloodFillArgs, LumaFloodFillConfig,
    MajorityFilter, MaskCombine, MaskCombineArgs, MaskCombineOp, MaskCopy, MaskCopyArgs,
    MaskDownscale, MaskDownscaleArgs, MaskDownscaleConfig, MaskFill, MaskFillArgs, MaskInPlaceArgs,
    MaskLumaFormatPolicy, MaskOutput, MaskOutputResult, MaskSparseApply, MaskSparseApplyArgs,
    MaskSpec, MorphologicalReconstruction, MorphologicalReconstructionArgs, Morphology,
    MorphologyArgs, MorphologyConfig, MorphologyKernel, MorphologyKernelConfig, MorphologyOp,
    NeighborhoodConfig, NiblackThreshold, OtsuThresholdArgs, RemoveSmallHoles, RemoveSmallNoise,
    RoiThresholdArgs, SauvolaThreshold, SeededFloodFill, SeededFloodFillArgs,
    SeededFloodFillConfig, SeededFloodFillRoiArgs, Skeletonize, SkeletonizeAlgorithm,
    SkeletonizeConfig, SparsePruner, ThresholdArgs, ThresholdConfig, ThresholdLuma,
    ThresholdOutputArgs, ToleranceLumaFloodFill, TriangleThreshold, WatershedPrep,
    WatershedPrepAlgorithm, WatershedPrepConfig,
};

#[cfg(test)]
mod tests;
