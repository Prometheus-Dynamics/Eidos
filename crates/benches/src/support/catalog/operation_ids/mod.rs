use super::*;
pub(crate) fn mask_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "threshold_otsu" => CvOperationId::MaskOtsuThreshold,
        "threshold_adaptive_mean" | "threshold_adaptive_mean_radius8" => {
            CvOperationId::MaskAdaptiveMeanThreshold
        }
        "threshold_adaptive_gaussian" => CvOperationId::MaskAdaptiveGaussianThreshold,
        "threshold_bradley_roth" => CvOperationId::MaskBradleyRothThreshold,
        "threshold_hysteresis" => CvOperationId::MaskHysteresisThreshold,
        "threshold_triangle" => CvOperationId::MaskTriangleThreshold,
        "threshold_sauvola" => CvOperationId::MaskSauvolaThreshold,
        "threshold_niblack" => CvOperationId::MaskNiblackThreshold,
        "threshold_integral_sauvola" => CvOperationId::MaskIntegralSauvolaThreshold,
        "threshold_integral_niblack" => CvOperationId::MaskIntegralNiblackThreshold,
        "threshold_mean_sauvola_cascade" => CvOperationId::MaskMeanSauvolaCascadeThreshold,
        "invert" => CvOperationId::MaskInvert,
        "apply_luma_arithmetic" => CvOperationId::MaskGrayscaleArithmetic,
        "combine" => CvOperationId::MaskCombine,
        "morphology" | "morphology_erode_rect_radius2" | "morphology_dilate_rect_radius2" => {
            CvOperationId::MaskMorphology
        }
        "hit_or_miss" => CvOperationId::MaskHitOrMiss,
        "reconstruct_morphology" => CvOperationId::MaskMorphologicalReconstruction,
        "connected_components"
        | "component_stats_run_length"
        | "component_stats_block2x2_run_length"
        | "component_stats_quad_like_candidates"
        | "component_stats_run_length_release_workspace" => CvOperationId::MaskConnectedComponents,
        "downscale" => CvOperationId::MaskDownscale,
        "fill_holes" => CvOperationId::MaskHoleFill,
        "clear_border" => CvOperationId::MaskBorderClear,
        "flood_fill_seeded" => CvOperationId::MaskSeededFloodFill,
        "flood_fill_luma_tolerance" => CvOperationId::MaskToleranceLumaFloodFill,
        "distance_transform"
        | "distance_transform_cityblock"
        | "distance_transform_chessboard"
        | "distance_transform_l2"
        | "distance_transform_signed_l2_bias128" => CvOperationId::MaskDistanceTransform,
        "remove_small_noise" => CvOperationId::MaskRemoveSmallNoise,
        "remove_small_holes" => CvOperationId::MaskRemoveSmallHoles,
        "prepare_watershed" => CvOperationId::MaskWatershedPrep,
        "filter_majority" => CvOperationId::MaskMajorityFilter,
        "prune_sparse" => CvOperationId::MaskSparsePruner,
        "skeletonize" | "skeletonize_zhang_suen" => CvOperationId::MaskSkeletonize,
        "gate_by_gradient" => CvOperationId::MaskGradientGate,
        "copy" => CvOperationId::MaskCopy,
        "fill" => CvOperationId::MaskFill,
        "apply_sparse" => CvOperationId::MaskSparseApply,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn filter_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "blur_gaussian" => CvOperationId::FilterGaussianBlur,
        "blur_median" | "blur_median_radius2" => CvOperationId::FilterMedianBlur,
        "convolve_luma" => CvOperationId::FilterConvolveLuma,
        "edge_luma" => CvOperationId::FilterEdgeLuma,
        "sobel_edges" => CvOperationId::FilterSobelEdges,
        "prewitt_edges" | "scharr_edges" => CvOperationId::FilterEdgeLuma,
        "compute_gradient" => CvOperationId::FilterGradientOutput,
        "convolve_luma_f32" => CvOperationId::FilterConvolveLumaF32,
        "contrast_stretch" => CvOperationId::FilterContrastStretch,
        "tile_percentile_contrast_stretch" => CvOperationId::FilterTilePercentileContrastStretch,
        "tile_mean_stddev_normalize" => CvOperationId::FilterTileMeanStddevNormalize,
        "tile_mean_stddev_fixed_point_normalize" => {
            CvOperationId::FilterTileMeanStddevFixedPointNormalize
        }
        "integral_mean_stddev_normalize" => CvOperationId::FilterIntegralMeanStddevNormalize,
        "row_ring_mean_stddev_normalize" => CvOperationId::FilterRowRingMeanStddevNormalize,
        "tile_mean_gain_map_correction" => CvOperationId::FilterTileMeanGainMapCorrection,
        "min_max_normalize" => CvOperationId::FilterMinMaxNormalize,
        "apply_lut" => CvOperationId::FilterApplyLut,
        "filter_bilateral" => CvOperationId::FilterBilateral,
        "filter_fast_guided" => CvOperationId::FilterFastGuided,
        "filter_local" | "filter_local_range_radius2" => CvOperationId::FilterLocal,
        "denoise_speckles" => CvOperationId::FilterSpeckleDenoise,
        "difference_of_gaussians" => CvOperationId::FilterDifferenceOfGaussians,
        "laplacian_of_gaussian" => CvOperationId::FilterLaplacianOfGaussian,
        "non_max_suppression" => CvOperationId::FilterNonMaxSuppression,
        "build_pyramid" => CvOperationId::FilterImagePyramid,
        "gamma_correction" => CvOperationId::FilterGammaCorrection,
        "log_intensity_correction" => CvOperationId::FilterLogIntensityCorrection,
        "equalize_histogram" => CvOperationId::FilterEqualizeHistogram,
        "unsharp_mask" => CvOperationId::FilterUnsharpMask,
        "high_boost_sharpen" => CvOperationId::FilterHighBoostSharpen,
        "clahe" => CvOperationId::FilterClahe,
        "clahe_64bin" => CvOperationId::FilterClahe64,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn color_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "threshold_color" => CvOperationId::ColorMask,
        "adjust_color" => CvOperationId::ColorAdjust,
        "bayer_to_luma" => CvOperationId::ColorBayerToLuma,
        "bayer_demosaic_to_rgb" | "bayer_demosaic_bilinear_3x3_to_rgb" => {
            CvOperationId::ColorBayerDemosaicToRgb
        }
        "channel_swap" => CvOperationId::ColorChannelSwap,
        "in_place_channel_swap" => CvOperationId::ColorInPlaceChannelSwap,
        "alpha_premultiply" => CvOperationId::ColorAlphaPremultiply,
        "alpha_unpremultiply" => CvOperationId::ColorAlphaUnpremultiply,
        "rgb_to_hsv" => CvOperationId::ColorRgbToHsv,
        "hsv_to_rgb" => CvOperationId::ColorHsvToRgb,
        "rgb_to_ycbcr" => CvOperationId::ColorRgbToYcbcr,
        "ycbcr_to_rgb" => CvOperationId::ColorYcbcrToRgb,
        "rgb_to_lab" => CvOperationId::ColorRgbToLab,
        "lab_to_rgb" => CvOperationId::ColorLabToRgb,
        "histogram_color" => CvOperationId::ColorHistogram,
        "joint_histogram" => CvOperationId::ColorJointHistogram,
        "measure_color_stats" => CvOperationId::ColorStats,
        "measure_color_percentiles" => CvOperationId::ColorPercentileStats,
        "apply_mask" => CvOperationId::ColorMaskApplicator,
        "merge_masks" => CvOperationId::ColorMergeMasks,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn geometry_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "rotate" => CvOperationId::GeometryFrameRotator,
        "flip" => CvOperationId::GeometryFrameFlipper,
        "crop" => CvOperationId::GeometryFrameCropper,
        "remap"
        | "remap_linear"
        | "remap_general_nearest"
        | "remap_prepared_translation_nearest"
        | "remap_prepared_fixed_point_linear"
        | "remap_prepared_compact_fixed_point_linear" => CvOperationId::GeometryRemapper,
        "warp_affine_identity_copy" | "warp_affine_translation_nearest" => {
            CvOperationId::GeometryFrameWarper
        }
        "warp_affine_linear" => CvOperationId::GeometryFrameWarper,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn motion_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "absolute_difference" => CvOperationId::MotionAbsoluteDifference,
        "threshold_difference" => CvOperationId::MotionThresholdDifference,
        "trail_motion" => CvOperationId::MotionTrail,
        "heat_map_fade" => CvOperationId::MotionHeatMapFade,
        "highlight_motion" => CvOperationId::MotionHighlighter,
        "running_average_background" => CvOperationId::MotionRunningAverageBackground,
        "running_variance_background" => CvOperationId::MotionRunningVarianceBackground,
        "sparse_lucas_kanade" => CvOperationId::MotionSparseLucasKanade,
        "dense_block_matching" => CvOperationId::MotionDenseBlockMatching,
        "extract_regions" => CvOperationId::MotionRegionTracks,
        "scene_change" => CvOperationId::MotionFrameDifference,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn draw_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "draw_primitives" => CvOperationId::DrawPrimitives,
        "overlay_mask" | "overlay_mask_source_over" => CvOperationId::DrawMaskOverlaySourceOver,
        "overlay_mask_replace" => CvOperationId::DrawMaskOverlayReplace,
        "overlay_mask_additive" => CvOperationId::DrawMaskOverlayAdditive,
        "draw_contours" => CvOperationId::DrawContours,
        "draw_detections" => CvOperationId::DrawDetections,
        "draw_component_labels" => CvOperationId::DrawComponentLabels,
        "draw_pose_axes" => CvOperationId::DrawPoseAxes,
        "draw_flow_vectors" => CvOperationId::DrawFlowVectors,
        "draw_heat_map" => CvOperationId::DrawHeatMap,
        "draw_label_map" => CvOperationId::DrawLabelMap,
        "overlay_frame" | "overlay_frame_source_over" => CvOperationId::DrawFrameOverlaySourceOver,
        "overlay_frame_replace" => CvOperationId::DrawFrameOverlayReplace,
        "overlay_frame_additive" => CvOperationId::DrawFrameOverlayAdditive,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn aruco_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "sample_bit_grid" => CvOperationId::ArucoBitGridSampler,
        "detect_and_decode_quads" => CvOperationId::ArucoQuadDetectionDecoder,
        "decode_quad" => CvOperationId::ArucoQuadDecoder,
        "estimate_tag_pose" => CvOperationId::ArucoTagPoseEstimator,
        _ => CvOperationId::Unknown,
    }
}

pub(crate) fn contour_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "measure_contours" => CvOperationId::ContourMeasurer,
        "filter_contours" => CvOperationId::ContourFilter,
        "select_largest_contour" => CvOperationId::ContourLargest,
        "rank_contours" => CvOperationId::ContourRanker,
        "analyze_contours" => CvOperationId::ContourAnalysis,
        "convex_hull" => CvOperationId::ContourConvexHull,
        "convexity_defects" => CvOperationId::ContourConvexityDefects,
        "enclosing_circle" => CvOperationId::ContourEnclosingCircle,
        "simplify_contours" => CvOperationId::ContourSimplifier,
        "extract_quads" => CvOperationId::ContourQuadExtraction,
        "shape_matching" => CvOperationId::ContourAnalysis,
        _ => CvOperationId::Unknown,
    }
}
