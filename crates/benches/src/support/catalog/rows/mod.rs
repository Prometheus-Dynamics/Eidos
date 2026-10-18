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
            benchmarkable: is_benchmarkable(
                crate_name,
                operation,
                path.input_format,
                path.output_format,
            ),
        });
    }
}

pub(crate) fn append_mask_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    append_paths(rows, "mask", "invert", InvertMask::supported_paths());
    append_paths(rows, "mask", "combine", MaskCombine::supported_paths());
    append_paths(
        rows,
        "mask",
        "apply_luma_arithmetic",
        GrayscaleArithmetic::supported_paths(),
    );
    for operation in [
        "morphology",
        "morphology_erode_rect_radius2",
        "morphology_dilate_rect_radius2",
    ] {
        append_paths(rows, "mask", operation, Morphology::supported_paths());
    }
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
    for (operation, paths) in [
        ("blur_gaussian", GaussianBlur::supported_paths()),
        ("blur_median", MedianBlur::supported_paths()),
        ("blur_median_radius2", MedianBlur::supported_paths()),
        ("convolve_luma", ConvolveLuma::supported_paths()),
        ("edge_luma", EdgeLuma::supported_paths()),
        ("sobel_edges", SobelEdges::supported_paths()),
        ("canny", Canny::supported_paths()),
        ("prewitt_edges", EdgeLuma::supported_paths()),
        ("scharr_edges", EdgeLuma::supported_paths()),
        ("convolve_luma_f32", ConvolveLumaF32::supported_paths()),
        ("filter_bilateral", BilateralFilter::supported_paths()),
        ("filter_fast_guided", FastGuidedFilter::supported_paths()),
        ("filter_local", LocalFilter::supported_paths()),
        ("filter_local_range_radius2", LocalFilter::supported_paths()),
        ("denoise_speckles", SpeckleDenoise::supported_paths()),
        (
            "difference_of_gaussians",
            DifferenceOfGaussians::supported_paths(),
        ),
        (
            "laplacian_of_gaussian",
            LaplacianOfGaussian::supported_paths(),
        ),
        ("build_pyramid", ImagePyramid::supported_paths()),
        ("unsharp_mask", UnsharpMask::supported_paths()),
        ("high_boost_sharpen", HighBoostSharpen::supported_paths()),
        ("clahe", Clahe::supported_paths()),
        ("clahe_64bin", Clahe64::supported_paths()),
        ("apply_lut", ApplyLut::supported_paths()),
        ("gamma_correction", GammaCorrection::supported_paths()),
        (
            "log_intensity_correction",
            LogIntensityCorrection::supported_paths(),
        ),
        ("equalize_histogram", EqualizeHistogram::supported_paths()),
        ("compute_gradient", GradientOutput::supported_paths()),
        ("contrast_stretch", ContrastStretch::supported_paths()),
        (
            "tile_percentile_contrast_stretch",
            TilePercentileContrastStretch::supported_paths(),
        ),
        (
            "tile_mean_stddev_normalize",
            TileMeanStddevNormalize::supported_paths(),
        ),
        (
            "tile_mean_stddev_fixed_point_normalize",
            TileMeanStddevFixedPointNormalize::supported_paths(),
        ),
        (
            "integral_mean_stddev_normalize",
            IntegralMeanStddevNormalize::supported_paths(),
        ),
        (
            "row_ring_mean_stddev_normalize",
            RowRingMeanStddevNormalize::supported_paths(),
        ),
        (
            "tile_mean_gain_map_correction",
            TileMeanGainMapCorrection::supported_paths(),
        ),
        ("min_max_normalize", MinMaxNormalize::supported_paths()),
        ("non_max_suppression", NonMaxSuppression::supported_paths()),
    ] {
        append_paths(rows, "filter", operation, paths);
    }
}

pub(crate) fn append_color_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, paths) in [
        ("adjust_color", ColorAdjust::supported_paths()),
        (
            "in_place_channel_swap",
            InPlaceChannelSwap::supported_paths(),
        ),
        ("channel_swap", ChannelSwap::supported_paths()),
        ("alpha_premultiply", AlphaPremultiply::supported_paths()),
        ("alpha_unpremultiply", AlphaUnpremultiply::supported_paths()),
        ("rgb_to_hsv", RgbToHsvFrame::supported_paths()),
        ("hsv_to_rgb", HsvToRgbFrame::supported_paths()),
        ("rgb_to_ycbcr", RgbToYcbcrFrame::supported_paths()),
        ("ycbcr_to_rgb", YcbcrToRgbFrame::supported_paths()),
        ("rgb_to_lab", RgbToLabFrame::supported_paths()),
        ("lab_to_rgb", LabToRgbFrame::supported_paths()),
        ("rgb_to_hls", RgbToHlsFrame::supported_paths()),
        ("hls_to_rgb", HlsToRgbFrame::supported_paths()),
        ("rgb_to_xyz", RgbToXyzFrame::supported_paths()),
        ("xyz_to_rgb", XyzToRgbFrame::supported_paths()),
        ("rgb_to_luv", RgbToLuvFrame::supported_paths()),
        ("luv_to_rgb", LuvToRgbFrame::supported_paths()),
        ("yuv_to_rgb", YuvToRgbFrame::supported_paths()),
        ("histogram_color", ColorHistogram::supported_paths()),
        ("joint_histogram", JointHistogram::supported_paths()),
        ("measure_color_stats", ColorStats::supported_paths()),
        (
            "measure_color_percentiles",
            ColorPercentileStats::supported_paths(),
        ),
    ] {
        append_paths(rows, "color", operation, paths);
    }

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

    for operation in ["apply_mask"] {
        for input_format in PACKED_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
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

pub(crate) fn append_geometry_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, paths) in [
        ("rotate", FrameRotator::supported_paths()),
        ("flip", FrameFlipper::supported_paths()),
        ("crop", FrameCropper::supported_paths()),
        ("remap", Remapper::supported_paths()),
        ("remap_linear", Remapper::supported_paths()),
        ("remap_general_nearest", Remapper::supported_paths()),
        (
            "remap_prepared_translation_nearest",
            Remapper::supported_paths(),
        ),
        (
            "remap_prepared_fixed_point_linear",
            Remapper::supported_paths(),
        ),
        (
            "remap_prepared_compact_fixed_point_linear",
            Remapper::supported_paths(),
        ),
        ("warp_affine_identity_copy", FrameWarper::supported_paths()),
        (
            "warp_affine_translation_nearest",
            FrameWarper::supported_paths(),
        ),
        ("warp_affine_linear", FrameWarper::supported_paths()),
        ("warp_affine_cubic", FrameWarper::supported_paths()),
        ("warp_affine_lanczos3", FrameWarper::supported_paths()),
        ("warp_perspective_linear", FrameWarper::supported_paths()),
        ("warp_perspective_cubic", FrameWarper::supported_paths()),
        ("warp_perspective_lanczos3", FrameWarper::supported_paths()),
        ("remap_cubic", Remapper::supported_paths()),
        ("remap_lanczos3", Remapper::supported_paths()),
    ] {
        append_paths(rows, "geometry", operation, paths);
    }
}

pub(crate) fn append_motion_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, paths) in [
        ("absolute_difference", AbsoluteDifference::supported_paths()),
        (
            "threshold_difference",
            ThresholdDifference::supported_paths(),
        ),
        ("trail_motion", MotionTrail::supported_paths()),
        ("heat_map_fade", HeatMapFade::supported_paths()),
        ("highlight_motion", MotionHighlighter::supported_paths()),
        (
            "running_average_background",
            RunningAverageBackground::supported_paths(),
        ),
        (
            "running_variance_background",
            RunningVarianceBackground::supported_paths(),
        ),
    ] {
        append_paths(rows, "motion", operation, paths);
    }
    for (operation, native, costly) in [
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
    for (operation, native) in [("extract_regions", MASK_NATIVE)] {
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
            sampling_operation_id(operation),
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

pub(crate) fn append_calibration_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "solve_fixed_intrinsics",
        "calibrate_camera",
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
        benchmarkable: is_benchmarkable(crate_name, operation, input_format, output_format),
    }
}
