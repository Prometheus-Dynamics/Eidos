use super::*;
pub(crate) fn append_paths(
    rows: &mut Vec<SupportMatrixRow>,
    crate_name: &'static str,
    operation: &'static str,
    paths: &'static [CvPathDeclaration],
) {
    for path in paths {
        rows.push(SupportMatrixRow {
            crate_name,
            operation,
            operation_id: path.operation_id,
            input_format: path.input_format,
            output_format: path.output_format,
            path_kind: path.path_kind,
            input_reads_per_pixel: path.io_shape.input_reads_per_pixel,
            output_writes_per_pixel: path.io_shape.output_writes_per_pixel,
            materializes_intermediate: path.materializes_intermediate,
            expects_scratch: path.expects_scratch,
            benchmarkable: is_benchmarkable(crate_name, operation, path),
        });
    }
}

pub(crate) fn append_mask_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("threshold_otsu", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_adaptive_mean", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_adaptive_mean_radius8", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_adaptive_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_bradley_roth", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_hysteresis", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_triangle", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_niblack", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_integral_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_integral_niblack", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_mean_sauvola_cascade", LUMA_NATIVE, LUMA_DERIVED),
        ("invert", MASK_NATIVE, EMPTY_FORMATS),
        ("apply_luma_arithmetic", LUMA_NATIVE, LUMA_DERIVED),
        ("combine", MASK_NATIVE, EMPTY_FORMATS),
        ("morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("morphology_erode_rect_radius2", MASK_NATIVE, EMPTY_FORMATS),
        ("morphology_dilate_rect_radius2", MASK_NATIVE, EMPTY_FORMATS),
        ("hit_or_miss", MASK_NATIVE, EMPTY_FORMATS),
        ("reconstruct_morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("connected_components", MASK_NATIVE, EMPTY_FORMATS),
        ("component_stats_run_length", MASK_NATIVE, EMPTY_FORMATS),
        (
            "component_stats_block2x2_run_length",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "component_stats_quad_like_candidates",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "component_stats_run_length_release_workspace",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("downscale", MASK_NATIVE, EMPTY_FORMATS),
        ("fill_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("clear_border", MASK_NATIVE, EMPTY_FORMATS),
        ("flood_fill_seeded", MASK_NATIVE, EMPTY_FORMATS),
        ("flood_fill_luma_tolerance", LUMA_NATIVE, LUMA_DERIVED),
        ("distance_transform", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_cityblock", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_chessboard", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_l2", MASK_NATIVE, EMPTY_FORMATS),
        (
            "distance_transform_signed_l2_bias128",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("remove_small_noise", MASK_NATIVE, EMPTY_FORMATS),
        ("remove_small_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("prepare_watershed", MASK_NATIVE, EMPTY_FORMATS),
        ("filter_majority", MASK_NATIVE, EMPTY_FORMATS),
        ("prune_sparse", MASK_NATIVE, EMPTY_FORMATS),
        ("skeletonize", MASK_NATIVE, EMPTY_FORMATS),
        ("skeletonize_zhang_suen", MASK_NATIVE, EMPTY_FORMATS),
        ("gate_by_gradient", MASK_NATIVE, EMPTY_FORMATS),
        ("copy", MASK_NATIVE, EMPTY_FORMATS),
        ("fill", MASK_NATIVE, EMPTY_FORMATS),
        ("apply_sparse", MASK_NATIVE, EMPTY_FORMATS),
    ] {
        let operation_id = mask_operation_id(operation);
        for input_format in native {
            let outputs = if costly.is_empty() {
                &[*input_format][..]
            } else {
                MASK_NATIVE
            };
            for output_format in outputs {
                rows.push(synthetic_row(
                    "mask",
                    operation,
                    operation_id,
                    *input_format,
                    *output_format,
                    CvPathKind::Native,
                ));
            }
        }
        for input_format in costly {
            for output_format in MASK_NATIVE {
                rows.push(synthetic_row(
                    "mask",
                    operation,
                    operation_id,
                    *input_format,
                    *output_format,
                    CvPathKind::DerivedLuma,
                ));
            }
        }
    }
}

pub(crate) fn append_frame_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for input_format in [
        FourCc::R8,
        FourCc::GREY,
        FourCc::NV12,
        FourCc::YUYV,
        FourCc::RG24,
        FourCc::RGB3,
        FourCc::BGR3,
        FourCc::BG24,
        FourCc::RGBA,
        FourCc::BGRA,
    ] {
        let path_kind = match input_format {
            FourCc::R8 | FourCc::GREY | FourCc::NV12 => CvPathKind::Native,
            _ => CvPathKind::DerivedLuma,
        };
        rows.push(synthetic_row(
            "frame",
            "luma_access",
            CvOperationId::FrameLumaAccess,
            input_format,
            FourCc::R8,
            path_kind,
        ));
    }
}

pub(crate) fn append_filter_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("blur_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("blur_median", LUMA_NATIVE, LUMA_DERIVED),
        ("blur_median_radius2", LUMA_NATIVE, LUMA_DERIVED),
        ("convolve_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("edge_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("sobel_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("prewitt_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("scharr_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("compute_gradient", LUMA_NATIVE, LUMA_DERIVED),
        ("convolve_luma_f32", LUMA_NATIVE, LUMA_DERIVED),
        ("contrast_stretch", LUMA_NATIVE, EMPTY_FORMATS),
        (
            "tile_percentile_contrast_stretch",
            LUMA_NATIVE,
            EMPTY_FORMATS,
        ),
        ("tile_mean_stddev_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        (
            "tile_mean_stddev_fixed_point_normalize",
            LUMA_NATIVE,
            EMPTY_FORMATS,
        ),
        ("integral_mean_stddev_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        ("row_ring_mean_stddev_normalize", LUMA_NATIVE, LUMA_DERIVED),
        ("tile_mean_gain_map_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("min_max_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        ("apply_lut", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter_bilateral", LUMA_NATIVE, LUMA_DERIVED),
        ("filter_fast_guided", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter_local", LUMA_NATIVE, LUMA_DERIVED),
        ("filter_local_range_radius2", LUMA_NATIVE, LUMA_DERIVED),
        ("denoise_speckles", LUMA_NATIVE, LUMA_DERIVED),
        ("difference_of_gaussians", LUMA_NATIVE, LUMA_DERIVED),
        ("laplacian_of_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("non_max_suppression", LUMA_NATIVE, EMPTY_FORMATS),
        ("build_pyramid", LUMA_NATIVE, LUMA_DERIVED),
        ("gamma_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("log_intensity_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("equalize_histogram", LUMA_NATIVE, EMPTY_FORMATS),
        ("unsharp_mask", LUMA_NATIVE, LUMA_DERIVED),
        ("high_boost_sharpen", LUMA_NATIVE, LUMA_DERIVED),
        ("clahe", LUMA_NATIVE, EMPTY_FORMATS),
        ("clahe_64bin", LUMA_NATIVE, EMPTY_FORMATS),
    ] {
        let operation_id = filter_operation_id(operation);
        for input_format in native {
            rows.push(synthetic_row(
                "filter",
                operation,
                operation_id,
                *input_format,
                FourCc::R8,
                CvPathKind::Native,
            ));
        }
        for input_format in costly {
            rows.push(synthetic_row(
                "filter",
                operation,
                operation_id,
                *input_format,
                FourCc::R8,
                CvPathKind::DerivedLuma,
            ));
        }
    }
}

pub(crate) fn append_color_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for input_format in PACKED_NATIVE {
        for output_format in MASK_NATIVE {
            rows.push(color_row(
                "threshold_color",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
    }
    for input_format in COLOR_PLANAR_COSTLY {
        for output_format in MASK_NATIVE {
            rows.push(color_row(
                "threshold_color",
                *input_format,
                *output_format,
                CvPathKind::DerivedLuma,
            ));
        }
    }

    for operation in [
        "adjust_color",
        "in_place_channel_swap",
        "histogram_color",
        "joint_histogram",
        "measure_color_stats",
        "measure_color_percentiles",
        "apply_mask",
    ] {
        for input_format in PACKED_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }

    for input_format in PACKED_NATIVE {
        rows.push(color_row(
            "channel_swap",
            *input_format,
            swapped_color_format(*input_format),
            CvPathKind::Native,
        ));
    }

    for operation in ["alpha_premultiply", "alpha_unpremultiply"] {
        for input_format in ALPHA_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }

    for operation in [
        "rgb_to_hsv",
        "hsv_to_rgb",
        "rgb_to_ycbcr",
        "ycbcr_to_rgb",
        "rgb_to_lab",
        "lab_to_rgb",
    ] {
        for input_format in PACKED_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
        for (input_format, output_format) in PACKED_COLOR_DEPTH_CHANGE_PATHS {
            rows.push(color_row(
                operation,
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
    }

    for input_format in BAYER_NATIVE {
        for output_format in MASK_NATIVE {
            rows.push(color_row(
                "bayer_to_luma",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
        for output_format in PACKED_NATIVE {
            rows.push(color_row(
                "bayer_demosaic_to_rgb",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
            rows.push(color_row(
                "bayer_demosaic_bilinear_3x3_to_rgb",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
    }

    for input_format in MASK_NATIVE {
        rows.push(color_row(
            "merge_masks",
            *input_format,
            *input_format,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn color_row(
    operation: &'static str,
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
) -> SupportMatrixRow {
    let mut row = synthetic_row(
        "color",
        operation,
        color_operation_id(operation),
        input_format,
        output_format,
        path_kind,
    );
    row.expects_scratch = matches!(operation, "joint_histogram");
    row
}

pub(crate) fn swapped_color_format(format: FourCc) -> FourCc {
    match format {
        FourCc::RGBA => FourCc::BGRA,
        FourCc::BGRA => FourCc::RGBA,
        FourCc::BGR3 | FourCc::BG24 => FourCc::RGB3,
        FourCc::RG24 | FourCc::RGB3 => FourCc::BGR3,
        _ => format,
    }
}

pub(crate) fn append_geometry_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "rotate",
        "flip",
        "crop",
        "remap",
        "remap_linear",
        "remap_general_nearest",
        "remap_prepared_translation_nearest",
        "remap_prepared_fixed_point_linear",
        "remap_prepared_compact_fixed_point_linear",
        "warp_affine_identity_copy",
        "warp_affine_translation_nearest",
        "warp_affine_linear",
    ] {
        for input_format in GEOMETRY_NATIVE {
            rows.push(synthetic_row(
                "geometry",
                operation,
                geometry_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
}

pub(crate) fn append_motion_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("absolute_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("running_average_background", LUMA_NATIVE, LUMA_DERIVED),
        ("running_variance_background", LUMA_NATIVE, LUMA_DERIVED),
        ("sparse_lucas_kanade", LUMA_NATIVE, LUMA_DERIVED),
        ("dense_block_matching", LUMA_NATIVE, LUMA_DERIVED),
        ("scene_change", LUMA_NATIVE, LUMA_DERIVED),
    ] {
        for input_format in native {
            rows.push(synthetic_row(
                "motion",
                operation,
                motion_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::Native,
            ));
        }
        for input_format in costly {
            rows.push(synthetic_row(
                "motion",
                operation,
                motion_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::DerivedLuma,
            ));
        }
    }
    for (operation, native) in [
        ("trail_motion", MASK_NATIVE),
        ("heat_map_fade", HEATMAP_NATIVE),
        ("highlight_motion", PACKED_NATIVE),
        ("extract_regions", MASK_NATIVE),
    ] {
        for input_format in native {
            rows.push(synthetic_row(
                "motion",
                operation,
                motion_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
}

pub(crate) fn append_draw_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "draw_primitives",
        "draw_contours",
        "draw_detections",
        "draw_component_labels",
        "draw_pose_axes",
        "draw_flow_vectors",
    ] {
        for input_format in DRAW_NATIVE {
            rows.push(synthetic_row(
                "draw",
                operation,
                draw_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
    for operation in [
        "overlay_mask",
        "overlay_mask_replace",
        "overlay_mask_source_over",
        "overlay_mask_additive",
        "draw_heat_map",
        "draw_label_map",
        "overlay_frame",
        "overlay_frame_replace",
        "overlay_frame_source_over",
        "overlay_frame_additive",
    ] {
        for input_format in PACKED_NATIVE {
            rows.push(synthetic_row(
                "draw",
                operation,
                draw_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
}

pub(crate) fn append_aruco_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in ["sample_bit_grid", "detect_and_decode_quads"] {
        for input_format in LUMA_NATIVE {
            rows.push(synthetic_row(
                "aruco",
                operation,
                aruco_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::Native,
            ));
        }
        for input_format in LUMA_DERIVED {
            rows.push(synthetic_row(
                "aruco",
                operation,
                aruco_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::DerivedLuma,
            ));
        }
    }
    for operation in ["decode_quad", "estimate_tag_pose"] {
        rows.push(synthetic_row(
            "aruco",
            operation,
            aruco_operation_id(operation),
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn append_detector_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for input_format in LUMA_NATIVE {
        rows.push(synthetic_row(
            "detectors",
            "aruco_mask_prep",
            CvOperationId::DetectorArucoMaskPrep,
            *input_format,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
    for input_format in LUMA_DERIVED {
        rows.push(synthetic_row(
            "detectors",
            "aruco_mask_prep",
            CvOperationId::DetectorArucoMaskPrep,
            *input_format,
            FourCc::R8,
            CvPathKind::DerivedLuma,
        ));
    }
    for input_format in MASK_NATIVE {
        rows.push(synthetic_row(
            "detectors",
            "find_candidate_quads",
            CvOperationId::DetectorCandidateQuadFinder,
            *input_format,
            *input_format,
            CvPathKind::Native,
        ));
    }
    for input_format in PACKED_NATIVE {
        rows.push(synthetic_row(
            "detectors",
            "detect_aruco",
            CvOperationId::DetectorAruco,
            *input_format,
            *input_format,
            CvPathKind::Native,
        ));
    }
    for input_format in COLOR_PLANAR_COSTLY {
        rows.push(synthetic_row(
            "detectors",
            "detect_aruco",
            CvOperationId::DetectorAruco,
            *input_format,
            FourCc::R8,
            CvPathKind::DerivedLuma,
        ));
    }
    rows.push(synthetic_row(
        "detectors",
        "run_pipeline",
        CvOperationId::DetectorAruco,
        FourCc::R8,
        FourCc::R8,
        CvPathKind::Native,
    ));
}

pub(crate) fn append_contour_analysis_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "measure_contours",
        "filter_contours",
        "select_largest_contour",
        "rank_contours",
        "analyze_contours",
        "convex_hull",
        "convexity_defects",
        "enclosing_circle",
        "simplify_contours",
        "extract_quads",
        "shape_matching",
    ] {
        rows.push(synthetic_row(
            "contour",
            operation,
            contour_operation_id(operation),
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn append_sampling_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "sample_grid",
        "sample_grid_direct",
        "sample_homography_grid_direct",
        "sample_cell_grid_direct",
        "extract_patch",
        "sample_remap",
        "sample_remap_linear",
    ] {
        rows.push(synthetic_row(
            "sampling",
            operation,
            CvOperationId::SamplingGridSampler,
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn append_calibration_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "solve_fixed_intrinsics",
        "solve_camera_calibration",
        "undistort_map",
        "estimate_pose",
        "solve_stereo",
    ] {
        rows.push(synthetic_row(
            "calibration",
            operation,
            CvOperationId::CalibrationFixedIntrinsicsSolver,
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn append_temporal_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "smooth_detections",
        "smooth_observations",
        "smooth_pose_observations",
        "stabilize_tracks",
        "fuse_observations",
        "predict",
    ] {
        rows.push(synthetic_row(
            "temporal",
            operation,
            CvOperationId::Unknown,
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn synthetic_row(
    crate_name: &'static str,
    operation: &'static str,
    operation_id: CvOperationId,
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
) -> SupportMatrixRow {
    SupportMatrixRow {
        crate_name,
        operation,
        operation_id,
        input_format,
        output_format,
        path_kind,
        input_reads_per_pixel: 1,
        output_writes_per_pixel: 1,
        materializes_intermediate: false,
        expects_scratch: !matches!(
            operation,
            "luma_access"
                | "invert"
                | "copy"
                | "fill"
                | "combine"
                | "apply_sparse"
                | "sample_grid"
                | "sample_grid_direct"
                | "sample_homography_grid_direct"
                | "sample_cell_grid_direct"
        ),
        benchmarkable: fixture_format_for_fourcc(input_format).is_some()
            && fixture_format_for_fourcc(output_format).is_some(),
    }
}
