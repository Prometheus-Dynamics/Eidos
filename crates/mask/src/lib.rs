//! FrameLease-backed mask algorithms for Eidos.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;

/// Work hint of the parallel mask copy, fill, sparse-apply and downscale
/// rows: one byte in, one byte out. On the CM5 at 1080p Rayon ran these at
/// 0.58-0.92x of the serial speed, so AArch64 keeps them serial there.
pub(crate) const MASK_PIXEL_WORK_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound;

/// Formats every binary-mask operation reads and writes.
pub(crate) const MASK_FORMATS: [eidos_core::FourCc; 2] =
    [eidos_core::FourCc::R8, eidos_core::FourCc::GREY];

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
mod byte_mask_frame_copy;
mod byte_mask_pixel_count;
mod byte_morphology;
mod byte_roi_cleanup;
mod byte_span_fill;
pub mod catalog;
mod compact_run_roi;
mod components;
pub use components::BitmaskCclRetireBoundary;
mod derived_luma_vector;
mod filters;
mod grid_smooth;
mod labeled_rowrun_range;
mod luma_vector;
mod mask_candidates;
mod ops;
mod row_threshold_runs;
mod run_label;
mod telemetry;
mod threshold;
mod tile_mean;
mod types;

pub use byte_mask_frame_copy::{
    ByteMaskFrameCopier, ByteMaskFrameCopyArgs, ByteMaskFrameCopyConfig, ByteMaskFrameCopyReport,
    ByteMaskFrameCopyScratch, ByteMaskFrameEnsureArgs, ByteMaskFrameEnsureConfig,
    ByteMaskFrameEnsureReport, ByteMaskFrameEnsureScratch, ByteMaskFrameEnsurer,
    TraceByteMaskFrameCopier, TraceByteMaskFrameCopyArgs, TraceByteMaskFrameCopyCleanArgs,
    TraceByteMaskFrameCopyCleanConfig, TraceByteMaskFrameCopyCleanReport,
    TraceByteMaskFrameCopyCleanScratch, TraceByteMaskFrameCopyCleaner,
    TraceByteMaskFrameCopyConfig, TraceByteMaskFrameCopyReport, TraceByteMaskFrameCopyScratch,
    TraceByteMaskFrameEnsureArgs, TraceByteMaskFrameEnsureCleanArgs,
    TraceByteMaskFrameEnsureCleanConfig, TraceByteMaskFrameEnsureCleanReport,
    TraceByteMaskFrameEnsureCleanScratch, TraceByteMaskFrameEnsureCleaner,
    TraceByteMaskFrameEnsureConfig, TraceByteMaskFrameEnsureReport,
    TraceByteMaskFrameEnsureScratch, TraceByteMaskFrameEnsurer, byte_mask_frame,
};
pub use byte_mask_pixel_count::{
    ByteMaskPixelCountArgs, ByteMaskPixelCountConfig, ByteMaskPixelCountReport,
    ByteMaskPixelCountScratch, ByteMaskPixelCounter, ByteMaskRingSupportArgs,
    ByteMaskRingSupportConfig, ByteMaskRingSupportCounter, ByteMaskRingSupportReport,
    ByteMaskRingSupportScratch, TraceByteMaskPixelCountArgs, TraceByteMaskPixelCountCleanArgs,
    TraceByteMaskPixelCountCleanConfig, TraceByteMaskPixelCountCleanReport,
    TraceByteMaskPixelCountCleanScratch, TraceByteMaskPixelCountCleaner,
    TraceByteMaskPixelCountConfig, TraceByteMaskPixelCountReport, TraceByteMaskPixelCountScratch,
    TraceByteMaskPixelCounter, TraceByteMaskRingSupportArgs, TraceByteMaskRingSupportCleanArgs,
    TraceByteMaskRingSupportCleanConfig, TraceByteMaskRingSupportCleanReport,
    TraceByteMaskRingSupportCleanScratch, TraceByteMaskRingSupportCleaner,
    TraceByteMaskRingSupportConfig, TraceByteMaskRingSupportReport,
    TraceByteMaskRingSupportScratch,
};
pub use byte_morphology::{
    ByteMaskMorphology, ByteMaskMorphologyArgs, ByteMaskMorphologyConfig, ByteMaskMorphologyOp,
    ByteMaskMorphologyReport, ByteMaskMorphologyScratch, close_binary_mask_3x3,
    gaussian_blur3x3_u8, histogram_quantile_u8,
};
pub use byte_roi_cleanup::{ByteMaskRoi, ByteMaskRoiBounds};
pub use byte_span_fill::{
    ByteMaskHorizontalGapFill, ByteMaskHorizontalGapFillArgs, ByteMaskHorizontalGapFillConfig,
    ByteMaskHorizontalGapFillReport, ByteMaskHorizontalGapFillScratch, ByteMaskSpanFill,
    ByteMaskSpanFillArgs, ByteMaskSpanFillConfig, ByteMaskSpanFillReport, ByteMaskSpanFillScratch,
};
pub use compact_run_roi::{
    CompactRunForegroundRoiArgs, CompactRunForegroundRoiFinder, CompactRunForegroundRoiScratch,
    CompactRunRoiTraceSelectArgs, CompactRunRoiTraceSelectConfig, CompactRunRoiTraceSelectScratch,
    CompactRunRoiTraceSelector,
};
pub use compact_run_roi::{
    CompactRunForegroundRoiConfig, CompactRunForegroundRoiReport, CompactRunRoiMinPixelsArgs,
    CompactRunRoiMinPixelsChecker, CompactRunRoiMinPixelsConfig, CompactRunRoiMinPixelsReport,
    CompactRunRoiMinPixelsScratch, CompactRunRoiStatsArgs, CompactRunRoiStatsCollector,
    CompactRunRoiStatsConfig, CompactRunRoiStatsReport, CompactRunRoiStatsScratch,
    CompactRunRoiTraceSelectReport,
};
pub use grid_smooth::{
    GridMeanSmoothArgs, GridMeanSmoothConfig, GridMeanSmoothReport, GridMeanSmoothScratch,
    GridMeanSmoother,
};
pub use labeled_rowrun_range::TraceLabeledRowrunTwoRangeJoinCleaner;
pub use labeled_rowrun_range::{
    TraceLabeledRowrunTwoRangeJoinArgs, TraceLabeledRowrunTwoRangeJoinCleanArgs,
    TraceLabeledRowrunTwoRangeJoinCleanConfig, TraceLabeledRowrunTwoRangeJoinCleanReport,
    TraceLabeledRowrunTwoRangeJoinCleanScratch, TraceLabeledRowrunTwoRangeJoinConfig,
    TraceLabeledRowrunTwoRangeJoinReport, TraceLabeledRowrunTwoRangeJoinScratch,
    TraceLabeledRowrunTwoRangeJoiner,
};
pub use ops::InvertMask;
pub use row_threshold_runs::{
    Tile8PairStatsCollector, Tile8PairStatsConfig, Tile8PairSumCollector, Tile8PairSumConfig,
    Tile8StatsCollector, Tile8StatsConfig, Tile8SumCollector, Tile8SumConfig,
    TileRectStatsCollector, TileRectStatsConfig,
};
pub use run_label::{
    ComponentBoundsPrepareMode, ComponentRunRootBounds, ComponentRunSpanEntry,
    TraceComponentRootRunSpanChainAppendCleanScratch,
    TraceComponentRunRelabelBoundsSpanCleanScratch, TraceComponentRunRootChainBuildCleanScratch,
    TraceComponentRunRootRelabelBoundsCleanArgs, TraceComponentRunRootRelabelCleanScratch,
    TraceComponentRunRootScanSpan,
};
pub use run_label::{
    ComponentRootRunSpan, ComponentRunEntrySplitBoundaryMergeArgs,
    ComponentRunEntrySplitBoundaryMergeConfig, ComponentRunEntrySplitBoundaryMergeReport,
    ComponentRunEntrySplitBoundaryMergeScratch, ComponentRunEntrySplitBoundaryMerger,
    ComponentRunRootChainAppendScratch, ComponentRunRootChainBuildScratch,
    ComponentRunSplitBoundaryMergeConfig, ComponentRunSplitBoundaryMergeReport,
    ComponentRunSplitBoundaryMergeScratch, TraceComponentRootRunSpanChainAppendScratch,
    TraceComponentRunRelabelBoundsRunCollectScratch,
    TraceComponentRunRelabelBoundsSpanCollectScratch, TraceComponentRunRootRelabelBoundsArgs,
    TraceComponentRunRootRelabelScratch, TraceComponentRunSplitBoundaryMergeArgs,
    TraceComponentRunSplitBoundaryMergeConfig, TraceComponentRunSplitBoundaryMergeReport,
    TraceComponentRunSplitBoundaryMergeScratch, TraceComponentRunSplitBoundaryMerger,
    component_label_find_compress, component_label_union_min_root,
    component_label_union_min_root_with_stats,
};
pub use threshold::OtsuThreshold;
pub use tile_mean::{
    TileMeanMaskConfig, TileMeanMaskScratch, threshold_tile_mean_to_mask,
    threshold_tile_mean_to_mask_with_scratch,
};
pub use types::{
    AdaptiveGaussianThreshold, AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics,
    AdaptiveThresholdConfig, AreaCleanupConfig, BinaryRun, BorderClear, BradleyRothThreshold,
    BradleyRothThresholdConfig, CompactRunImage, CompactRunSlices, Component, ComponentFeatures,
    ComponentFilterArgs, ComponentFilterConfig, ComponentRunRecord, ComponentRunSpan, Components,
    ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs, Connectivity,
    DistanceMetric, DistanceTransform, DistanceTransformArgs, FloodFillOutputArgs,
    FloodFillOutputMode, GradientGate, GradientGateArgs, GradientGateConfig, GrayscaleArithmetic,
    GrayscaleArithmeticArgs, GrayscaleArithmeticConfig, GrayscaleArithmeticOp,
    GrayscaleMorphology3x3, GrayscaleMorphology3x3Args, GrayscaleMorphology3x3Config,
    GrayscaleMorphology3x3Op, HitOrMiss, HitOrMissArgs, HitOrMissKernel, HitOrMissValue, HoleFill,
    HysteresisThreshold, HysteresisThresholdConfig, IntegralNiblackThreshold,
    IntegralSauvolaThreshold, InvertMaskArgs, LabelImage, LocalThresholdConfig, LumaFloodFillArgs,
    LumaFloodFillConfig, MajorityFilter, MaskCombine, MaskCombineArgs, MaskCombineOp, MaskCopy,
    MaskCopyArgs, MaskDownscale, MaskDownscaleArgs, MaskDownscaleConfig, MaskFill, MaskFillArgs,
    MaskInPlaceArgs, MaskLumaFormatPolicy, MaskOutput, MaskOutputResult, MaskSparseApply,
    MaskSparseApplyArgs, MeanSauvolaCascadeThreshold, MeanSauvolaCascadeThresholdConfig,
    MorphologicalReconstruction, MorphologicalReconstructionArgs, Morphology, MorphologyArgs,
    MorphologyConfig, MorphologyOp, NeighborhoodConfig, NiblackThreshold, OtsuThresholdArgs,
    PackedComponentRun, RemoveSmallHoles, RemoveSmallNoise, RowRun, SauvolaThreshold,
    SeededFloodFill, SeededFloodFillArgs, SeededFloodFillConfig, Skeletonize, SkeletonizeConfig,
    SparsePruner, ThresholdArgs, ThresholdConfig, ThresholdLuma, ThresholdOutputArgs,
    ThresholdPolarity, ToleranceLumaFloodFill, TriangleThreshold, WatershedPrep,
    WatershedPrepConfig,
};
pub use types::{
    BitMaskImage, CclBandBoundaryRun, CclBandComponent, CclBandPlan, CclBandRange,
    ComponentFeature, ComponentMoments, ComponentNormalizedMoments, ConnectedComponentsDiagnostics,
    ConnectedComponentsRoiArgs, DistanceLabelPolicy, FloodFillDiagnostics,
    HysteresisThresholdDiagnostics, LabelImageFormat, LabelStorage, MaskSpec, MorphologyKernel,
    MorphologyKernelConfig, RoiThresholdArgs, RunImage, SeededFloodFillRoiArgs,
    SkeletonizeAlgorithm, WatershedPrepAlgorithm,
};

#[cfg(test)]
mod tests;
