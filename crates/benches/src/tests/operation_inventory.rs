use super::*;

#[test]
fn operation_benchmark_scenarios_cover_major_crates() {
    let scenarios = [
        mask_operation_scenario(
            "threshold_fixed",
            "r8",
            BenchFrameSize::HD,
            "tight",
            BenchReusePolicy::ReuseOperation,
        ),
        mask_operation_scenario(
            "threshold_otsu",
            "bgr3",
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        mask_operation_scenario(
            "morphology",
            "mask",
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        filter_operation_scenario(
            "blur",
            "bgr3",
            BenchFrameSize::FHD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        filter_operation_scenario(
            "convolution",
            "r8",
            BenchFrameSize::FHD,
            "tight",
            BenchReusePolicy::ReuseOperation,
        ),
        filter_operation_scenario(
            "edge",
            "bgr3",
            BenchFrameSize::FHD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        contour_extraction_scenario(
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        aruco_detector_scenario(
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        sampling_luma_scenario(
            "luma_bilinear",
            "r8",
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        sampling_aruco_quad_scenario(
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
        draw_overlay_scenario(
            "rgba",
            BenchFrameSize::HD,
            "padded",
            BenchReusePolicy::ReuseOperation,
        ),
    ];

    assert_eq!(
        scenarios[0].name,
        "mask/threshold_fixed/r8/1280x720/tight/reused"
    );
    assert_eq!(
        scenarios[5].name,
        "filter/edge/bgr3/1920x1080/padded/reused"
    );
    assert_eq!(
        scenarios[10].name,
        "draw/overlay/rgba/1280x720/padded/reused"
    );
}

#[test]
fn sampling_benchmark_scenarios_cover_aruco_primitives() {
    let bilinear = sampling_luma_scenario(
        "luma_bilinear",
        "r8",
        BenchFrameSize::VGA,
        "tight",
        BenchReusePolicy::ReuseOperation,
    );
    let quad = sampling_aruco_quad_scenario(
        BenchFrameSize::VGA,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        bilinear.name,
        "sampling/luma_bilinear/r8/640x480/tight/reused"
    );
    assert_eq!(
        quad.name,
        "sampling/aruco_quad_patch/luma/640x480/padded/reused"
    );
}

#[test]
fn sampling_smoke_benchmark_runners_return_reports() {
    let bilinear = run_sampling_luma_bilinear_smoke(
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        4,
    )
    .expect("run");
    let quad = run_sampling_aruco_quad_patch_smoke(
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        4,
    )
    .expect("run");

    assert_eq!(bilinear.measurement.iterations, 4);
    assert_eq!(quad.measurement.iterations, 4);
    assert_eq!(
        bilinear.scenario.name,
        "sampling/luma_bilinear/r8/custom/tight/reused"
    );
    assert_eq!(
        quad.scenario.name,
        "sampling/aruco_quad_patch/luma/custom/padded/reused"
    );
}

#[test]
fn support_matrix_reports_declared_and_benchmarkable_paths() {
    let rows = support_matrix_rows();
    let markdown = support_matrix_markdown(&rows);
    let summary = operation_support_summary(&rows);
    let summary_markdown = operation_support_summary_markdown(&summary);

    let benchmarkable_rows = rows.iter().filter(|row| row.benchmarkable).count();
    let operation_keys = rows
        .iter()
        .map(|row| (row.crate_name, row.operation))
        .collect::<std::collections::BTreeSet<_>>();
    let benchmarkable_operation_keys = rows
        .iter()
        .filter(|row| row.benchmarkable)
        .map(|row| (row.crate_name, row.operation))
        .collect::<std::collections::BTreeSet<_>>();

    assert_eq!(rows.len(), 1_622);
    assert_eq!(benchmarkable_rows, 1_601);
    assert_eq!(rows.len() - benchmarkable_rows, 21);
    assert_eq!(operation_keys.len(), 194);
    assert_eq!(benchmarkable_operation_keys.len(), 182);
    assert!(rows.iter().all(|row| {
        row.benchmarkable
            == crate::support::is_benchmarkable(
                row.crate_name,
                row.operation,
                row.input_format,
                row.output_format,
            )
    }));

    assert!(rows.iter().any(|row| row.crate_name == "mask"
        && row.operation == "threshold"
        && row.path_kind == eidos_core::CvPathKind::Native));
    assert!(rows.iter().any(|row| row.crate_name == "frame"
        && row.operation == "luma_access"
        && row.input_format == eidos_core::FourCc::NV12
        && row.path_kind == eidos_core::CvPathKind::Native));
    assert!(rows.iter().any(|row| row.crate_name == "frame"
        && row.operation == "luma_access"
        && row.input_format == eidos_core::FourCc::BGR3
        && row.path_kind == eidos_core::CvPathKind::DerivedLuma));
    assert!(rows.iter().any(|row| row.crate_name == "color"
        && row.operation == "convert_to_luma"
        && row.path_kind == eidos_core::CvPathKind::Converted));
    assert!(rows.iter().any(|row| row.crate_name == "mask"
        && row.operation == "threshold_otsu"
        && row.benchmarkable));
    assert!(rows.iter().any(|row| row.crate_name == "frame"
        && row.operation == "luma_access"
        && !row.benchmarkable));
    assert!(rows.iter().any(|row| row.crate_name == "contour"
        && row.operation == "convex_hull"
        && !row.benchmarkable));

    let unsupported_fixture_row = crate::support::synthetic_row(
        "mask",
        "threshold_otsu",
        eidos_core::CvOperationId::MaskOtsuThreshold,
        eidos_core::FourCc::MJPG,
        eidos_core::FourCc::R8,
        eidos_core::CvPathKind::DerivedLuma,
    );
    assert!(!unsupported_fixture_row.benchmarkable);
    assert!(markdown.contains("| filter | blur_box | separable sliding-window box blur"));
    assert!(
        markdown.contains("| contour | connected_component_boundaries | scanline four-connected")
    );
    assert!(markdown.contains("| contour | convex_hull | monotonic-chain convex hull"));
    assert!(
        markdown.contains("| contour | simplify_contours | Douglas-Peucker contour simplification")
    );
    assert!(markdown.contains("| draw | draw_primitives | Bresenham lines"));
    assert!(
        markdown
            .contains("| aruco | sample_bit_grid | perspective-correct ArUco bit-grid sampling")
    );
    assert!(markdown.contains("| detectors | detect_aruco | ArUco marker detection pipeline"));
    assert!(markdown.contains("| temporal | predict | constant-velocity temporal prediction"));
    assert!(markdown.contains("| geometry | resize_nearest |"));
    assert!(summary_markdown.contains("Legend: ✅ native/direct"));
    assert!(summary_markdown.contains("| mask | threshold |"));
    assert!(summary_markdown.contains("| frame | luma_access |"));
    assert!(summary_markdown.contains("🟨"));
    assert!(summary_markdown.contains("❌"));
}

#[test]
fn support_matrix_uses_the_exact_colorspace_pyramid_and_sharpen_contracts() {
    let rows = support_matrix_rows();

    for operation in [
        "rgb_to_hsv",
        "hsv_to_rgb",
        "rgb_to_ycbcr",
        "ycbcr_to_rgb",
        "rgb_to_lab",
        "lab_to_rgb",
    ] {
        let operation_rows = rows
            .iter()
            .filter(|row| row.crate_name == "color" && row.operation == operation)
            .collect::<Vec<_>>();
        assert_eq!(operation_rows.len(), 36, "{operation}");
        assert_eq!(
            operation_rows
                .iter()
                .filter(|row| row.path_kind == eidos_core::CvPathKind::Native)
                .count(),
            6,
            "{operation} native paths"
        );
        assert_eq!(
            operation_rows
                .iter()
                .filter(|row| row.path_kind == eidos_core::CvPathKind::Converted)
                .count(),
            30,
            "{operation} converted paths"
        );
    }

    let pyramid_rows = rows
        .iter()
        .filter(|row| row.crate_name == "filter" && row.operation == "build_pyramid")
        .collect::<Vec<_>>();
    assert_eq!(pyramid_rows.len(), 10);
    assert_eq!(
        pyramid_rows
            .iter()
            .filter(|row| row.path_kind == eidos_core::CvPathKind::Native)
            .count(),
        3
    );
    assert_eq!(
        pyramid_rows
            .iter()
            .filter(|row| row.path_kind == eidos_core::CvPathKind::DerivedLuma)
            .count(),
        7
    );

    for operation in ["unsharp_mask", "high_boost_sharpen"] {
        let operation_rows = rows
            .iter()
            .filter(|row| row.crate_name == "filter" && row.operation == operation)
            .collect::<Vec<_>>();
        assert_eq!(operation_rows.len(), 2, "{operation}");
        assert!(operation_rows.iter().all(|row| {
            row.path_kind == eidos_core::CvPathKind::Native
                && row.input_format == row.output_format
                && matches!(
                    row.input_format,
                    eidos_core::FourCc::R8 | eidos_core::FourCc::GREY
                )
        }));
    }
}

#[test]
fn support_matrix_operation_methods_are_named() {
    let rows = support_matrix_rows();
    let mut missing = Vec::new();
    for row in &rows {
        if operation_method(row.crate_name, row.operation) == "not benchmarked" {
            missing.push(format!("{}/{}", row.crate_name, row.operation));
        }
    }

    missing.sort();
    missing.dedup();
    assert!(
        missing.is_empty(),
        "support-matrix operations missing method naming: {}",
        missing.join(", ")
    );
}

#[test]
fn algorithm_sensitive_operation_methods_name_the_algorithm() {
    let cases = [
        (
            "contour",
            "suzuki_abe_external_border_following",
            "Suzuki-Abe",
        ),
        ("contour", "suzuki_abe_ccomp_border_following", "CCOMP"),
        ("mask", "skeletonize_zhang_suen", "Zhang-Suen"),
        (
            "color",
            "bayer_demosaic_bilinear_3x3_to_rgb",
            "3x3 bilinear",
        ),
        ("filter", "blur_gaussian", "binomial Gaussian"),
        ("geometry", "remap_linear", "bilinear"),
    ];

    for (crate_name, operation, expected) in cases {
        let method = operation_method(crate_name, operation);
        assert!(
            method.contains(expected),
            "{crate_name}/{operation} method {method:?} does not mention {expected:?}"
        );
    }
}

#[test]
fn approximate_operation_methods_are_opt_in_and_named() {
    let cases = [
        ("filter", "clahe_64bin", "64-bin CLAHE"),
        (
            "filter",
            "tile_mean_stddev_fixed_point_normalize",
            "fixed-point",
        ),
    ];

    for (crate_name, operation, expected) in cases {
        let method = operation_method(crate_name, operation);
        assert!(
            method.contains(expected),
            "{crate_name}/{operation} method {method:?} does not mention approximate mode {expected:?}"
        );
    }
}
