//! Frame geometry operations: crop, flip, rotate, resize, warp and remap.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;
pub use eidos_core::PixelValue;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
pub mod catalog;
mod helpers;
mod interp_weights;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod kernel_neon;
mod pixel;
mod resize;
mod transform;
mod types;
mod undistort;
mod warp;

pub use pixel::{sample_pixel, write_pixel};
pub use resize::{allocate_luma_area_pyramid, build_luma_area_pyramid};
pub use types::{
    AffineTransform, AlignedEqualBandSplitArgs, AlignedEqualBandSplitCleanArgs,
    AlignedEqualBandSplitCleanConfig, AlignedEqualBandSplitCleanReport,
    AlignedEqualBandSplitCleanScratch, AlignedEqualBandSplitCleaner, AlignedEqualBandSplitConfig,
    AlignedEqualBandSplitReport, AlignedEqualBandSplitScratch, AlignedEqualBandSplitter,
    CameraMapModel, CompactFixedPointRemapGrid, CoordinateOrigin, CropArgs, FitLineF,
    FixedPointRemapArgs, FixedPointRemapGrid, FixedPointRemapWindowArgs, FlipArgs, FlipAxis,
    FrameCropper, FrameFlipper, FrameRotator, FrameWarper, GeometryFormatPolicy,
    GeometryFormatSupport, HalfOpenBoxAreaBalancedSplitArgs, HalfOpenBoxAreaBalancedSplitCleanArgs,
    HalfOpenBoxAreaBalancedSplitCleanConfig, HalfOpenBoxAreaBalancedSplitCleanReport,
    HalfOpenBoxAreaBalancedSplitCleanScratch, HalfOpenBoxAreaBalancedSplitCleaner,
    HalfOpenBoxAreaBalancedSplitConfig, HalfOpenBoxAreaBalancedSplitReport,
    HalfOpenBoxAreaBalancedSplitScratch, HalfOpenBoxAreaBalancedSplitter,
    HalfOpenBoxAreaPartitionArgs, HalfOpenBoxAreaPartitionCleanArgs,
    HalfOpenBoxAreaPartitionCleanConfig, HalfOpenBoxAreaPartitionCleanReport,
    HalfOpenBoxAreaPartitionCleanScratch, HalfOpenBoxAreaPartitionCleaner,
    HalfOpenBoxAreaPartitionConfig, HalfOpenBoxAreaPartitionReport,
    HalfOpenBoxAreaPartitionScratch, HalfOpenBoxAreaPartitioner, HalfOpenBoxAreaRangeGate,
    HalfOpenBoxAreaRangeGateArgs, HalfOpenBoxAreaRangeGateCleanArgs,
    HalfOpenBoxAreaRangeGateCleanConfig, HalfOpenBoxAreaRangeGateCleanReport,
    HalfOpenBoxAreaRangeGateCleanScratch, HalfOpenBoxAreaRangeGateCleaner,
    HalfOpenBoxAreaRangeGateConfig, HalfOpenBoxAreaRangeGateReport,
    HalfOpenBoxAreaRangeGateScratch, HalfOpenBoxAreaThresholdArgs,
    HalfOpenBoxAreaThresholdCleanArgs, HalfOpenBoxAreaThresholdCleanConfig,
    HalfOpenBoxAreaThresholdCleanReport, HalfOpenBoxAreaThresholdCleanScratch,
    HalfOpenBoxAreaThresholdCleaner, HalfOpenBoxAreaThresholdConfig, HalfOpenBoxAreaThresholdGate,
    HalfOpenBoxAreaThresholdReport, HalfOpenBoxAreaThresholdScratch,
    HalfOpenBoxContainedChildPruneArgs, HalfOpenBoxContainedChildPruneConfig,
    HalfOpenBoxContainedChildPruneReport, HalfOpenBoxContainedChildPruneScratch,
    HalfOpenBoxContainedChildPruner, HalfOpenBoxCoverMarkArgs, HalfOpenBoxCoverMarkCleanArgs,
    HalfOpenBoxCoverMarkCleanConfig, HalfOpenBoxCoverMarkCleanReport,
    HalfOpenBoxCoverMarkCleanScratch, HalfOpenBoxCoverMarkCleaner, HalfOpenBoxCoverMarkConfig,
    HalfOpenBoxCoverMarkReport, HalfOpenBoxCoverMarkScratch, HalfOpenBoxCoverMarker,
    HalfOpenBoxCoverageArgs, HalfOpenBoxCoverageCalculator, HalfOpenBoxCoverageConfig,
    HalfOpenBoxCoverageGate, HalfOpenBoxCoverageGateArgs, HalfOpenBoxCoverageGateCleanArgs,
    HalfOpenBoxCoverageGateCleanConfig, HalfOpenBoxCoverageGateCleanReport,
    HalfOpenBoxCoverageGateCleanScratch, HalfOpenBoxCoverageGateCleaner,
    HalfOpenBoxCoverageGateConfig, HalfOpenBoxCoverageGateReport, HalfOpenBoxCoverageGateScratch,
    HalfOpenBoxCoverageReport, HalfOpenBoxCoverageScratch, HalfOpenBoxExactDedupArgs,
    HalfOpenBoxExactDedupReport, HalfOpenBoxExactDedupScratch, HalfOpenBoxExactDeduper,
    HalfOpenBoxLargeParentPruneArgs, HalfOpenBoxLargeParentPruneConfig,
    HalfOpenBoxLargeParentPruneReport, HalfOpenBoxLargeParentPruneScratch,
    HalfOpenBoxLargeParentPruner, HalfOpenBoxMarkFilter, HalfOpenBoxMarkFilterArgs,
    HalfOpenBoxMarkFilterCleanArgs, HalfOpenBoxMarkFilterCleanConfig,
    HalfOpenBoxMarkFilterCleanReport, HalfOpenBoxMarkFilterCleanScratch,
    HalfOpenBoxMarkFilterCleaner, HalfOpenBoxMarkFilterConfig, HalfOpenBoxMarkFilterReport,
    HalfOpenBoxMarkFilterScratch, HalfOpenBoxMergeArgs, HalfOpenBoxMergeConfig,
    HalfOpenBoxMergeFilter, HalfOpenBoxMergePolicy, HalfOpenBoxMergeReport,
    HalfOpenBoxMergeScratch, HalfOpenBoxOverlapDedupArgs, HalfOpenBoxOverlapDedupBatchArgs,
    HalfOpenBoxOverlapDedupBatchReport, HalfOpenBoxOverlapDedupConfig,
    HalfOpenBoxOverlapDedupReport, HalfOpenBoxOverlapDedupScratch, HalfOpenBoxOverlapDeduper,
    HalfOpenBoxParallelGate, HalfOpenBoxParallelGateArgs, HalfOpenBoxParallelGateConfig,
    HalfOpenBoxParallelGateReport, HalfOpenBoxParallelGateScratch, HalfOpenBoxPrepareArgs,
    HalfOpenBoxPrepareCleanArgs, HalfOpenBoxPrepareCleanConfig, HalfOpenBoxPrepareCleanReport,
    HalfOpenBoxPrepareCleanScratch, HalfOpenBoxPrepareCleaner, HalfOpenBoxPrepareConfig,
    HalfOpenBoxPrepareReport, HalfOpenBoxPrepareScratch, HalfOpenBoxPreparer,
    HalfOpenBoxStripeSplitArgs, HalfOpenBoxStripeSplitCleanArgs, HalfOpenBoxStripeSplitCleanConfig,
    HalfOpenBoxStripeSplitCleanReport, HalfOpenBoxStripeSplitCleanScratch,
    HalfOpenBoxStripeSplitCleaner, HalfOpenBoxStripeSplitConfig, HalfOpenBoxStripeSplitReport,
    HalfOpenBoxStripeSplitScratch, HalfOpenBoxStripeSplitter, HalfOpenBoxTotalAreaArgs,
    HalfOpenBoxTotalAreaCalculator, HalfOpenBoxTotalAreaConfig, HalfOpenBoxTotalAreaReport,
    HalfOpenBoxTotalAreaScratch, HalfOpenBoxU, InPlaceTransformPolicy, Interpolation, LineSegment,
    MultiPlaneWritePolicy, NearestResizer, PerspectiveTransform, PointF, PointI,
    PointQuadBoundingBoxArgs, PointQuadBoundingBoxConfig, PointQuadBoundingBoxFinder,
    PointQuadBoundingBoxReport, PointQuadBoundingBoxScratch, PointQuadIBoundingSizeGate,
    PointQuadIBoundingSizeGateArgs, PointQuadIBoundingSizeGateCleanArgs,
    PointQuadIBoundingSizeGateCleanConfig, PointQuadIBoundingSizeGateCleanReport,
    PointQuadIBoundingSizeGateCleanScratch, PointQuadIBoundingSizeGateCleaner,
    PointQuadIBoundingSizeGateConfig, PointQuadIBoundingSizeGateReport,
    PointQuadIBoundingSizeGateScratch, PointQuadIFromFitLinesArgs, PointQuadIFromFitLinesCleanArgs,
    PointQuadIFromFitLinesCleanConfig, PointQuadIFromFitLinesCleanReport,
    PointQuadIFromFitLinesCleanScratch, PointQuadIFromFitLinesCleaner,
    PointQuadIFromFitLinesConfig, PointQuadIFromFitLinesFinder, PointQuadIFromFitLinesReport,
    PointQuadIFromFitLinesScratch, PreparedRemapArgs, PreparedRemapMap, PreparedRemapPlan,
    PreparedRemapWindowArgs, ProjectionSplitBoxArgs, ProjectionSplitBoxConfig,
    ProjectionSplitBoxReport, ProjectionSplitBoxScratch, ProjectionSplitBoxer, ProjectionSplitMode,
    Quad, RectF, RectI, RemapArgs, RemapGrid, RemapWindowArgs, RemapWorkspace, Remapper,
    ResizeArgs, ResizeRoiArgs, RoiDescriptor, RotateArgs, RotatedRect, Rotation, Size, SizeF,
    ThresholdOuterSideLineArgs, ThresholdOuterSideLineCleanArgs, ThresholdOuterSideLineCleanConfig,
    ThresholdOuterSideLineCleanReport, ThresholdOuterSideLineCleanScratch,
    ThresholdOuterSideLineCleaner, ThresholdOuterSideLineConfig, ThresholdOuterSideLineFinder,
    ThresholdOuterSideLineReport, ThresholdOuterSideLineScratch, WarpAffineArgs,
    WarpAffineWindowArgs, WarpPerspectiveArgs, WarpPerspectiveWindowArgs,
    WeightedAlignedBandSplitArgs, WeightedAlignedBandSplitCleanArgs,
    WeightedAlignedBandSplitCleanConfig, WeightedAlignedBandSplitCleanReport,
    WeightedAlignedBandSplitCleanScratch, WeightedAlignedBandSplitCleaner,
    WeightedAlignedBandSplitConfig, WeightedAlignedBandSplitReport,
    WeightedAlignedBandSplitScratch, WeightedAlignedBandSplitter, angle_parallel_delta,
    convex_hull_f32, cross_points_f32, fit_line_pca_f32, half_open_boxes_cover_full_frame,
    intersect_fit_lines_f32, lerp_point_i_ratio, min_area_rect_for_points_f32,
    module_shape_point_quad_i, offset_point_quad_i_in_place, oriented_box_for_axis_f32,
    oriented_box_for_axis_with_area_f32, pca_axis_f32, point_f32_distance, point_f32_in_quad,
    point_i_add_sub, point_i_distance, point_i_distance_x100, point_i_side_angle,
    point_quad_bounding_box, point_quad_i_area, point_quad_i_area2_abs,
    point_quad_i_avg_corner_dist2, point_quad_i_bbox_area, point_quad_i_bounding_size,
    point_quad_i_bounds, point_quad_i_center, point_quad_i_center_x4, point_quad_i_contains_f32,
    point_quad_i_diagonal_ratio, point_quad_i_frame_border_margin, point_quad_i_from_bounds,
    point_quad_i_key_packed, point_quad_i_max_corner_move, point_quad_i_max_side_length,
    point_quad_i_min_cyclic_corner_dist2, point_quad_i_near_center_x4,
    point_quad_i_passes_basic_filters, point_quad_i_sample_bilinear, point_quad_i_shape_penalty,
    point_quad_i_within_frame_slop, scale_point_quad_i_about_center, scale_point_quad_i_in_place,
    signed_area2_points_f32, translate_point_quad_i,
};
pub use undistort::{undistort_frame, undistort_remap_plan};

#[cfg(test)]
mod tests;
