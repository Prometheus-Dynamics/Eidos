use super::*;
pub(crate) const SUPPORT_SUMMARY_FORMATS: &[FourCc] = &[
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
    FourCc::RGGB,
    FourCc::BGGR,
    FourCc::GBRG,
    FourCc::GRBG,
];

pub(crate) const EMPTY_FORMATS: &[FourCc] = &[];
pub(crate) const MASK_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
pub(crate) const LUMA_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY, FourCc::NV12];
pub(crate) const LUMA_DERIVED: &[FourCc] = &[
    FourCc::YUYV,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
pub(crate) const PACKED_NATIVE: &[FourCc] = &[
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
pub(crate) const PACKED_COLOR_DEPTH_CHANGE_PATHS: &[(FourCc, FourCc)] = &[
    (FourCc::RG24, FourCc::RGBA),
    (FourCc::RGBA, FourCc::RG24),
    (FourCc::BGR3, FourCc::BGRA),
    (FourCc::BGRA, FourCc::BGR3),
];
pub(crate) const ALPHA_NATIVE: &[FourCc] = &[FourCc::RGBA, FourCc::BGRA];
pub(crate) const BAYER_NATIVE: &[FourCc] =
    &[FourCc::RGGB, FourCc::BGGR, FourCc::GBRG, FourCc::GRBG];
pub(crate) const COLOR_PLANAR_COSTLY: &[FourCc] = &[FourCc::NV12, FourCc::YUYV];
pub(crate) const HEATMAP_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
pub(crate) const GEOMETRY_NATIVE: &[FourCc] = &[
    FourCc::R8,
    FourCc::GREY,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
pub(crate) const DRAW_NATIVE: &[FourCc] = &[
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];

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
        ("mask", "threshold", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_otsu", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_adaptive_mean", LUMA_NATIVE, LUMA_DERIVED),
        (
            "mask",
            "threshold_adaptive_gaussian",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("mask", "threshold_hysteresis", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_triangle", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_niblack", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "invert", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "apply_luma_arithmetic", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "combine", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "hit_or_miss", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "reconstruct_morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "connected_components", MASK_NATIVE, EMPTY_FORMATS),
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
            "distance_transform_chessboard",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("mask", "distance_transform_l2", MASK_NATIVE, EMPTY_FORMATS),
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
        ("filter", "convolve_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "edge_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "sobel_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "compute_gradient", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "convolve_luma_f32", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "contrast_stretch", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "min_max_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "apply_lut", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "filter_bilateral", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "filter_local", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "denoise_speckles", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "difference_of_gaussians",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("filter", "laplacian_of_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "non_max_suppression", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "build_pyramid", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "gamma_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "equalize_histogram", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "unsharp_mask", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "high_boost_sharpen", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "clahe", LUMA_NATIVE, EMPTY_FORMATS),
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
        ("geometry", "rotate", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "flip", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "crop", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "remap", GEOMETRY_NATIVE, EMPTY_FORMATS),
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
        ("draw", "draw_primitives", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_mask", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_contours", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_detections", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_component_labels", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_pose_axes", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_flow_vectors", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_heat_map", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_label_map", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_frame", PACKED_NATIVE, EMPTY_FORMATS),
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
        ("sampling", "sample_grid"),
        ("sampling", "extract_patch"),
        ("sampling", "sample_remap"),
        ("calibration", "solve_fixed_intrinsics"),
        ("calibration", "solve_camera_calibration"),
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
        ("threshold_adaptive_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_hysteresis", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_triangle", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_niblack", LUMA_NATIVE, LUMA_DERIVED),
        ("invert", MASK_NATIVE, EMPTY_FORMATS),
        ("apply_luma_arithmetic", LUMA_NATIVE, LUMA_DERIVED),
        ("combine", MASK_NATIVE, EMPTY_FORMATS),
        ("morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("hit_or_miss", MASK_NATIVE, EMPTY_FORMATS),
        ("reconstruct_morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("connected_components", MASK_NATIVE, EMPTY_FORMATS),
        ("downscale", MASK_NATIVE, EMPTY_FORMATS),
        ("fill_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("clear_border", MASK_NATIVE, EMPTY_FORMATS),
        ("flood_fill_seeded", MASK_NATIVE, EMPTY_FORMATS),
        ("flood_fill_luma_tolerance", LUMA_NATIVE, LUMA_DERIVED),
        ("distance_transform", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_chessboard", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_l2", MASK_NATIVE, EMPTY_FORMATS),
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

pub(crate) fn append_filter_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("blur_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("blur_median", LUMA_NATIVE, LUMA_DERIVED),
        ("convolve_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("edge_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("sobel_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("prewitt_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("scharr_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("compute_gradient", LUMA_NATIVE, LUMA_DERIVED),
        ("convolve_luma_f32", LUMA_NATIVE, LUMA_DERIVED),
        ("contrast_stretch", LUMA_NATIVE, EMPTY_FORMATS),
        ("min_max_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        ("apply_lut", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter_bilateral", LUMA_NATIVE, LUMA_DERIVED),
        ("filter_local", LUMA_NATIVE, LUMA_DERIVED),
        ("denoise_speckles", LUMA_NATIVE, LUMA_DERIVED),
        ("difference_of_gaussians", LUMA_NATIVE, LUMA_DERIVED),
        ("laplacian_of_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("non_max_suppression", LUMA_NATIVE, EMPTY_FORMATS),
        ("build_pyramid", LUMA_NATIVE, LUMA_DERIVED),
        ("gamma_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("equalize_histogram", LUMA_NATIVE, EMPTY_FORMATS),
        ("unsharp_mask", LUMA_NATIVE, LUMA_DERIVED),
        ("high_boost_sharpen", LUMA_NATIVE, LUMA_DERIVED),
        ("clahe", LUMA_NATIVE, EMPTY_FORMATS),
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
        "warp_affine_identity_copy",
        "warp_affine_translation_nearest",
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
        "draw_heat_map",
        "draw_label_map",
        "overlay_frame",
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
    for operation in ["sample_grid", "extract_patch", "sample_remap"] {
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
            "invert" | "copy" | "fill" | "combine" | "apply_sparse"
        ),
        benchmarkable: fixture_format_for_fourcc(input_format).is_some()
            && fixture_format_for_fourcc(output_format).is_some(),
    }
}

pub(crate) fn mask_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "threshold_otsu" => CvOperationId::MaskOtsuThreshold,
        "threshold_adaptive_mean" => CvOperationId::MaskAdaptiveMeanThreshold,
        "threshold_adaptive_gaussian" => CvOperationId::MaskAdaptiveGaussianThreshold,
        "threshold_hysteresis" => CvOperationId::MaskHysteresisThreshold,
        "threshold_triangle" => CvOperationId::MaskTriangleThreshold,
        "threshold_sauvola" => CvOperationId::MaskSauvolaThreshold,
        "threshold_niblack" => CvOperationId::MaskNiblackThreshold,
        "invert" => CvOperationId::MaskInvert,
        "apply_luma_arithmetic" => CvOperationId::MaskGrayscaleArithmetic,
        "combine" => CvOperationId::MaskCombine,
        "morphology" => CvOperationId::MaskMorphology,
        "hit_or_miss" => CvOperationId::MaskHitOrMiss,
        "reconstruct_morphology" => CvOperationId::MaskMorphologicalReconstruction,
        "connected_components" => CvOperationId::MaskConnectedComponents,
        "downscale" => CvOperationId::MaskDownscale,
        "fill_holes" => CvOperationId::MaskHoleFill,
        "clear_border" => CvOperationId::MaskBorderClear,
        "flood_fill_seeded" => CvOperationId::MaskSeededFloodFill,
        "flood_fill_luma_tolerance" => CvOperationId::MaskToleranceLumaFloodFill,
        "distance_transform" | "distance_transform_chessboard" | "distance_transform_l2" => {
            CvOperationId::MaskDistanceTransform
        }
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
        "blur_median" => CvOperationId::FilterMedianBlur,
        "convolve_luma" => CvOperationId::FilterConvolveLuma,
        "edge_luma" => CvOperationId::FilterEdgeLuma,
        "sobel_edges" => CvOperationId::FilterSobelEdges,
        "prewitt_edges" | "scharr_edges" => CvOperationId::FilterEdgeLuma,
        "compute_gradient" => CvOperationId::FilterGradientOutput,
        "convolve_luma_f32" => CvOperationId::FilterConvolveLumaF32,
        "contrast_stretch" => CvOperationId::FilterContrastStretch,
        "min_max_normalize" => CvOperationId::FilterMinMaxNormalize,
        "apply_lut" => CvOperationId::FilterApplyLut,
        "filter_bilateral" => CvOperationId::FilterBilateral,
        "filter_local" => CvOperationId::FilterLocal,
        "denoise_speckles" => CvOperationId::FilterSpeckleDenoise,
        "difference_of_gaussians" => CvOperationId::FilterDifferenceOfGaussians,
        "laplacian_of_gaussian" => CvOperationId::FilterLaplacianOfGaussian,
        "non_max_suppression" => CvOperationId::FilterNonMaxSuppression,
        "build_pyramid" => CvOperationId::FilterImagePyramid,
        "gamma_correction" => CvOperationId::FilterGammaCorrection,
        "equalize_histogram" => CvOperationId::FilterEqualizeHistogram,
        "unsharp_mask" => CvOperationId::FilterUnsharpMask,
        "high_boost_sharpen" => CvOperationId::FilterHighBoostSharpen,
        "clahe" => CvOperationId::FilterClahe,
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
        "remap" => CvOperationId::GeometryRemapper,
        "warp_affine_identity_copy" | "warp_affine_translation_nearest" => {
            CvOperationId::GeometryFrameWarper
        }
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

pub(crate) fn draw_operation_id(_operation: &str) -> CvOperationId {
    CvOperationId::Unknown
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

pub(crate) fn is_benchmarkable(
    crate_name: &str,
    operation: &str,
    path: &CvPathDeclaration,
) -> bool {
    fixture_format_for_fourcc(path.input_format).is_some()
        && fixture_format_for_fourcc(path.output_format).is_some()
        && matches!(
            (crate_name, operation),
            ("mask", "threshold")
                | ("mask", "threshold_otsu")
                | ("mask", "threshold_adaptive_mean")
                | ("mask", "threshold_adaptive_gaussian")
                | ("mask", "threshold_hysteresis")
                | ("mask", "threshold_triangle")
                | ("mask", "threshold_sauvola")
                | ("mask", "threshold_niblack")
                | ("mask", "invert")
                | ("mask", "apply_luma_arithmetic")
                | ("mask", "combine")
                | ("mask", "morphology")
                | ("mask", "hit_or_miss")
                | ("mask", "reconstruct_morphology")
                | ("mask", "connected_components")
                | ("mask", "downscale")
                | ("mask", "fill_holes")
                | ("mask", "clear_border")
                | ("mask", "flood_fill_seeded")
                | ("mask", "flood_fill_luma_tolerance")
                | ("mask", "distance_transform")
                | ("mask", "distance_transform_chessboard")
                | ("mask", "distance_transform_l2")
                | ("mask", "remove_small_noise")
                | ("mask", "remove_small_holes")
                | ("mask", "prepare_watershed")
                | ("mask", "filter_majority")
                | ("mask", "prune_sparse")
                | ("mask", "skeletonize")
                | ("mask", "skeletonize_zhang_suen")
                | ("mask", "gate_by_gradient")
                | ("mask", "copy")
                | ("mask", "fill")
                | ("mask", "apply_sparse")
                | ("filter", "blur_box")
                | ("filter", "blur_gaussian")
                | ("filter", "blur_median")
                | ("filter", "convolve_luma")
                | ("filter", "edge_luma")
                | ("filter", "sobel_edges")
                | ("filter", "compute_gradient")
                | ("filter", "convolve_luma_f32")
                | ("filter", "contrast_stretch")
                | ("filter", "min_max_normalize")
                | ("filter", "apply_lut")
                | ("filter", "filter_bilateral")
                | ("filter", "filter_local")
                | ("filter", "denoise_speckles")
                | ("filter", "difference_of_gaussians")
                | ("filter", "laplacian_of_gaussian")
                | ("filter", "non_max_suppression")
                | ("filter", "build_pyramid")
                | ("filter", "gamma_correction")
                | ("filter", "equalize_histogram")
                | ("filter", "unsharp_mask")
                | ("filter", "high_boost_sharpen")
                | ("filter", "clahe")
                | ("color", "convert_to_luma")
                | ("color", "threshold_color")
                | ("color", "adjust_color")
                | ("color", "bayer_to_luma")
                | ("color", "bayer_demosaic_to_rgb")
                | ("color", "channel_swap")
                | ("color", "in_place_channel_swap")
                | ("color", "alpha_premultiply")
                | ("color", "alpha_unpremultiply")
                | ("color", "rgb_to_hsv")
                | ("color", "hsv_to_rgb")
                | ("color", "rgb_to_ycbcr")
                | ("color", "ycbcr_to_rgb")
                | ("color", "rgb_to_lab")
                | ("color", "lab_to_rgb")
                | ("color", "histogram_color")
                | ("color", "joint_histogram")
                | ("color", "measure_color_stats")
                | ("color", "measure_color_percentiles")
                | ("color", "apply_mask")
                | ("color", "merge_masks")
                | ("motion", "difference")
                | ("motion", "absolute_difference")
                | ("motion", "threshold_difference")
                | ("motion", "trail_motion")
                | ("motion", "heat_map_fade")
                | ("motion", "highlight_motion")
                | ("motion", "running_average_background")
                | ("motion", "running_variance_background")
                | ("motion", "sparse_lucas_kanade")
                | ("motion", "dense_block_matching")
                | ("motion", "extract_regions")
                | ("motion", "scene_change")
                | ("geometry", "resize_nearest")
                | ("geometry", "rotate")
                | ("geometry", "flip")
                | ("geometry", "crop")
                | ("geometry", "remap")
                | ("geometry", "warp_affine_identity_copy")
                | ("geometry", "warp_affine_translation_nearest")
                | ("contour", "connected_component_boundaries")
                | ("contour", "connected_component_external_boundaries")
                | ("contour", "raster_boundary_scan")
                | ("contour", "suzuki_abe_external_border_following")
                | ("contour", "suzuki_abe_ccomp_border_following")
        )
}
