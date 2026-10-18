use super::*;
impl FormatSupportStatus {
    pub(crate) fn symbol(self) -> &'static str {
        match self {
            Self::Unsupported => "❌",
            Self::Native => "✅",
            Self::Costly => "🟨",
            Self::NotApplicable => "➖",
        }
    }
}

pub(crate) fn summary(
    crate_name: &'static str,
    operation: &'static str,
    native: &[FourCc],
    costly: &[FourCc],
) -> OperationSupportSummary {
    OperationSupportSummary {
        crate_name,
        operation,
        cells: SUPPORT_SUMMARY_FORMATS
            .iter()
            .copied()
            .map(|format| FormatSupportCell {
                format,
                status: format_status(format, native, costly),
            })
            .collect(),
    }
}

pub(crate) fn not_applicable_summary(
    crate_name: &'static str,
    operation: &'static str,
) -> OperationSupportSummary {
    OperationSupportSummary {
        crate_name,
        operation,
        cells: SUPPORT_SUMMARY_FORMATS
            .iter()
            .copied()
            .map(|format| FormatSupportCell {
                format,
                status: FormatSupportStatus::NotApplicable,
            })
            .collect(),
    }
}

pub(crate) fn format_status(
    format: FourCc,
    native: &[FourCc],
    costly: &[FourCc],
) -> FormatSupportStatus {
    if native.contains(&format) {
        FormatSupportStatus::Native
    } else if costly.contains(&format) {
        FormatSupportStatus::Costly
    } else {
        FormatSupportStatus::Unsupported
    }
}

pub(crate) fn operation_support_catalog() -> Vec<OperationSupportSummary> {
    let mut summaries = Vec::new();
    for (crate_name, operation, native, costly) in [
        ("frame", "luma_access", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_otsu", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_adaptive_mean", LUMA_NATIVE, LUMA_DERIVED),
        (
            "mask",
            "threshold_adaptive_mean_radius8",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "mask",
            "threshold_adaptive_gaussian",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("mask", "threshold_bradley_roth", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_hysteresis", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_triangle", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_niblack", LUMA_NATIVE, LUMA_DERIVED),
        (
            "mask",
            "threshold_integral_sauvola",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "mask",
            "threshold_integral_niblack",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "mask",
            "threshold_mean_sauvola_cascade",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("mask", "invert", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "apply_luma_arithmetic", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "combine", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "morphology", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "morphology_erode_rect_radius2",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "mask",
            "morphology_dilate_rect_radius2",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("mask", "hit_or_miss", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "reconstruct_morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "connected_components", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "component_stats_run_length",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "mask",
            "component_stats_block2x2_run_length",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "mask",
            "component_stats_quad_like_candidates",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "mask",
            "component_stats_run_length_release_workspace",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("mask", "downscale", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "fill_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "clear_border", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "flood_fill_seeded", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "flood_fill_luma_tolerance",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("mask", "distance_transform", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "distance_transform_cityblock",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "mask",
            "distance_transform_chessboard",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("mask", "distance_transform_l2", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "distance_transform_signed_l2_bias128",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("mask", "remove_small_noise", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "remove_small_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "prepare_watershed", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "filter_majority", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "prune_sparse", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "skeletonize", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "skeletonize_zhang_suen", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "gate_by_gradient", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "copy", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "fill", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "apply_sparse", MASK_NATIVE, EMPTY_FORMATS),
        ("filter", "blur_box", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "blur_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "blur_median", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "blur_median_radius2", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "convolve_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "edge_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "sobel_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "canny", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "compute_gradient", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "convolve_luma_f32", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "contrast_stretch",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "tile_percentile_contrast_stretch",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "tile_mean_stddev_normalize",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "tile_mean_stddev_fixed_point_normalize",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "integral_mean_stddev_normalize",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "row_ring_mean_stddev_normalize",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "filter",
            "tile_mean_gain_map_correction",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "min_max_normalize",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        ("filter", "apply_lut", LUMA_FRAME_NATIVE, EMPTY_FORMATS),
        ("filter", "filter_bilateral", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "filter_fast_guided", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "filter_local", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "filter_local_range_radius2",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("filter", "denoise_speckles", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "difference_of_gaussians",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("filter", "laplacian_of_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "non_max_suppression",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        ("filter", "build_pyramid", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "gamma_correction",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "log_intensity_correction",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "filter",
            "equalize_histogram",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        ("filter", "unsharp_mask", LUMA_FRAME_NATIVE, EMPTY_FORMATS),
        (
            "filter",
            "high_boost_sharpen",
            LUMA_FRAME_NATIVE,
            EMPTY_FORMATS,
        ),
        ("filter", "clahe", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "clahe_64bin", LUMA_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "threshold_color",
            PACKED_NATIVE,
            COLOR_PLANAR_COSTLY,
        ),
        ("color", "adjust_color", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "convert_to_luma", EMPTY_FORMATS, PACKED_NATIVE),
        ("color", "bayer_to_luma", BAYER_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "bayer_demosaic_to_rgb",
            BAYER_NATIVE,
            EMPTY_FORMATS,
        ),
        ("color", "channel_swap", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "in_place_channel_swap",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        ("color", "alpha_premultiply", ALPHA_NATIVE, EMPTY_FORMATS),
        ("color", "alpha_unpremultiply", ALPHA_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_hsv", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "hsv_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_ycbcr", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "ycbcr_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_lab", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "lab_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_hls", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "hls_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_xyz", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "xyz_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_luv", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "luv_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "yuv_to_rgb", EMPTY_FORMATS, YUV_CONVERTED),
        ("color", "histogram_color", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "joint_histogram", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "measure_color_stats", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "measure_color_percentiles",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        ("color", "apply_mask", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "merge_masks", MASK_NATIVE, EMPTY_FORMATS),
        ("motion", "difference", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "absolute_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "threshold_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "trail_motion", MASK_NATIVE, EMPTY_FORMATS),
        ("motion", "heat_map_fade", HEATMAP_NATIVE, EMPTY_FORMATS),
        ("motion", "highlight_motion", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "motion",
            "running_average_background",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "motion",
            "running_variance_background",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("motion", "sparse_lucas_kanade", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "dense_block_matching", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "extract_regions", MASK_NATIVE, EMPTY_FORMATS),
        ("motion", "scene_change", LUMA_NATIVE, LUMA_DERIVED),
        ("geometry", "resize_nearest", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "resize_area", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "resize_linear", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "resize_cubic", GEOMETRY_NATIVE, EMPTY_FORMATS),
        (
            "geometry",
            "resize_lanczos3",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        ("geometry", "rotate", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "flip", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "crop", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "remap", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "remap_linear", GEOMETRY_NATIVE, EMPTY_FORMATS),
        (
            "geometry",
            "remap_general_nearest",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "remap_prepared_translation_nearest",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "remap_prepared_fixed_point_linear",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "remap_prepared_compact_fixed_point_linear",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_affine_identity_copy",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_affine_translation_nearest",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_affine_linear",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_affine_cubic",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_affine_lanczos3",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_perspective_linear",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_perspective_cubic",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_perspective_lanczos3",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        ("geometry", "remap_cubic", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "remap_lanczos3", GEOMETRY_NATIVE, EMPTY_FORMATS),
        (
            "contour",
            "connected_component_boundaries",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "connected_component_external_boundaries",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "raster_boundary_scan",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "link_runs_external_boundaries",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "link_runs_ccomp_boundaries",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "suzuki_abe_external_border_following",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "suzuki_abe_ccomp_border_following",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "suzuki_abe_ccomp_border_following_release_scratch",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("draw", "draw_primitives", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_mask", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_mask_replace", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "draw",
            "overlay_mask_source_over",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "draw",
            "overlay_mask_additive",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        ("draw", "draw_contours", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_detections", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_component_labels", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_pose_axes", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_flow_vectors", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_heat_map", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_label_map", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_frame", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "draw",
            "overlay_frame_replace",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "draw",
            "overlay_frame_source_over",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "draw",
            "overlay_frame_additive",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        ("aruco", "sample_bit_grid", LUMA_NATIVE, LUMA_DERIVED),
        (
            "aruco",
            "detect_and_decode_quads",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("detectors", "aruco_mask_prep", LUMA_NATIVE, LUMA_DERIVED),
        (
            "detectors",
            "find_candidate_quads",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "detectors",
            "detect_aruco",
            PACKED_NATIVE,
            COLOR_PLANAR_COSTLY,
        ),
        ("sampling", "sample_grid", LUMA_NATIVE, LUMA_DERIVED),
        ("sampling", "sample_grid_direct", LUMA_NATIVE, LUMA_DERIVED),
        (
            "sampling",
            "sample_homography_grid_direct",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "sampling",
            "sample_cell_grid_direct",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
    ] {
        summaries.push(summary(crate_name, operation, native, costly));
    }
    for (crate_name, operation) in [
        ("contour", "measure_contours"),
        ("contour", "filter_contours"),
        ("contour", "select_largest_contour"),
        ("contour", "rank_contours"),
        ("contour", "analyze_contours"),
        ("contour", "convex_hull"),
        ("contour", "convexity_defects"),
        ("contour", "enclosing_circle"),
        ("contour", "simplify_contours"),
        ("contour", "extract_quads"),
        ("contour", "shape_matching"),
        ("sampling", "extract_patch"),
        ("sampling", "sample_remap"),
        ("sampling", "sample_remap_linear"),
        ("calibration", "solve_fixed_intrinsics"),
        ("calibration", "calibrate_camera"),
        ("calibration", "undistort_map"),
        ("calibration", "estimate_pose"),
        ("calibration", "solve_stereo"),
        ("temporal", "smooth_detections"),
        ("temporal", "smooth_observations"),
        ("temporal", "smooth_pose_observations"),
        ("temporal", "stabilize_tracks"),
        ("temporal", "fuse_observations"),
        ("temporal", "predict"),
        ("aruco", "decode_quad"),
        ("aruco", "estimate_tag_pose"),
        ("detectors", "run_pipeline"),
    ] {
        summaries.push(not_applicable_summary(crate_name, operation));
    }
    summaries
}

pub(crate) fn best_format_status(
    rows: &[SupportMatrixRow],
    crate_name: &'static str,
    operation: &'static str,
    format: FourCc,
) -> FormatSupportStatus {
    let mut status = FormatSupportStatus::Unsupported;
    for row in rows.iter().filter(|row| {
        row.crate_name == crate_name && row.operation == operation && row.input_format == format
    }) {
        match row.path_kind {
            CvPathKind::Native => return FormatSupportStatus::Native,
            CvPathKind::DerivedLuma
            | CvPathKind::Converted
            | CvPathKind::MaterializedIntermediate => status = FormatSupportStatus::Costly,
            CvPathKind::Unsupported => {}
        }
    }
    status
}
