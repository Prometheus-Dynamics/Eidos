use super::*;

fn expected_backend(feature: eidos_core::X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = feature;
        return eidos_core::detected_neon_features().backend_label(eidos_core::NeonFeature::Neon);
    }

    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    eidos_core::detected_x86_features().backend_label(feature)
}

fn expected_backend_with_fallback(
    primary: eidos_core::X86Feature,
    fallback: eidos_core::X86Feature,
) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = (primary, fallback);
        return eidos_core::detected_neon_features().backend_label(eidos_core::NeonFeature::Neon);
    }

    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    eidos_core::detected_x86_features().backend_label_with_fallback(primary, fallback)
}

fn expected_scan_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon-scan";
        }
    }

    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        "x86-sse2-scan"
    } else {
        "scalar"
    }
}

fn expected_edge_packed_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "neon";
        }
    }

    let features = eidos_core::detected_x86_features();
    if features.supports(eidos_core::X86Feature::Sse2)
        && features.supports(eidos_core::X86Feature::Ssse3)
    {
        "x86-sse2+ssse3"
    } else if features.supports(eidos_core::X86Feature::Sse2) {
        "x86-sse2"
    } else {
        "scalar"
    }
}

fn expected_upstream_mask_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "upstream-mask+neon";
        }
    }

    "upstream-mask"
}

fn expected_upstream_mask_contour_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return "upstream-mask+neon+neon-scan";
        }
    }

    "upstream-mask+contour"
}

#[test]
fn scenario_names_include_required_dimensions() {
    let scenario = BenchScenario::new(
        "mask",
        "threshold",
        "bgr3",
        BenchFrameSize::HD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(scenario.name, "mask/threshold/bgr3/1280x720/padded/reused");
    assert_eq!(scenario.family, BenchPrimitiveFamily::Mask);
    assert_eq!(scenario.output_format, "bgr3");
    assert_eq!(scenario.roi_label(), "full-frame");
}

#[test]
fn bench_cache_mode_parses_cli_labels() {
    assert_eq!(
        BenchCacheMode::parse("default"),
        Some(BenchCacheMode::Default)
    );
    assert_eq!(
        BenchCacheMode::parse("warm-cache"),
        Some(BenchCacheMode::Warm)
    );
    assert_eq!(
        BenchCacheMode::parse("cache-cold"),
        Some(BenchCacheMode::Cold)
    );
    assert_eq!(BenchCacheMode::parse("unknown"), None);
}

#[test]
fn scratch_reuse_observation_exposes_growth_difference() {
    let observation = observe_scratch_reuse(4, |scratch| {
        scratch.named_bytes("tmp", BenchFrameSize::VGA.pixels());
    });

    assert_eq!(observation.iterations, 4);
    assert_eq!(observation.reused.growth_events, 1);
    assert_eq!(observation.one_shot_growth_events, 4);
    assert!(observation.reused.peak_capacity_bytes >= BenchFrameSize::VGA.pixels());
}

#[test]
fn histogram_benchmark_rows_report_retained_scratch() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let cases = [
        ("mask", "threshold_otsu", std::mem::size_of::<[u32; 256]>()),
        (
            "mask",
            "threshold_triangle",
            std::mem::size_of::<[u32; 256]>(),
        ),
        (
            "filter",
            "equalize_histogram",
            std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>(),
        ),
    ];

    for (crate_name, operation, expected_scratch) in cases {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing {crate_name}::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("support row");
        assert_eq!(
            report.measurement.scratch_high_water_bytes, expected_scratch,
            "{crate_name}::{operation} should report retained histogram scratch"
        );
    }

    let clahe = rows
        .iter()
        .find(|row| {
            row.crate_name == "filter" && row.operation == "clahe" && row.input_format == FourCc::R8
        })
        .expect("missing filter::clahe R8 support row");
    let report = crate::support::run_support_row(clahe, size, 1).expect("clahe support row");
    assert!(
        report.measurement.scratch_high_water_bytes
            >= std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>(),
        "filter::clahe should report retained histogram/table scratch"
    );

    for operation in ["histogram_color", "measure_color_percentiles"] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "color"
                    && row.operation == operation
                    && row.input_format == FourCc::BGR3
            })
            .unwrap_or_else(|| panic!("missing color::{operation} BGR3 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("color support row");
        assert_eq!(
            report.measurement.scratch_high_water_bytes,
            std::mem::size_of::<[[u32; 256]; 4]>(),
            "color::{operation} should report retained histogram scratch"
        );
    }
}

#[test]
fn neighborhood_benchmark_rows_report_row_ring_scratch() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 4;

    for operation in ["filter_majority", "prune_sparse"] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing mask::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
        assert!(
            report.measurement.scratch_high_water_bytes <= row_scratch_budget,
            "mask::{operation} should stay on the radius-1 row-ring scratch path"
        );
    }
}

#[test]
fn cleanup_benchmark_rows_report_low_scratch_paths() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 2;

    for (operation, max_scratch) in [
        ("remove_small_noise", size.pixels() * 8),
        ("remove_small_holes", row_scratch_budget),
    ] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing mask::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
        assert!(
            report.measurement.scratch_high_water_bytes <= max_scratch,
            "mask::{operation} should avoid full-frame component/background scratch"
        );
    }
}

#[test]
fn topology_benchmark_rows_report_low_scratch_paths() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 2;

    for (operation, max_scratch) in [
        ("reconstruct_morphology", 0),
        ("connected_components", size.pixels() * 8),
        ("clear_border", row_scratch_budget),
    ] {
        let row = rows
            .iter()
            .find(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
            })
            .unwrap_or_else(|| panic!("missing mask::{operation} R8 support row"));
        let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
        assert!(
            report.measurement.scratch_high_water_bytes <= max_scratch,
            "mask::{operation} should avoid full-frame topology scratch"
        );
    }
}

#[test]
fn gradient_gate_benchmark_row_reports_zero_scratch_path() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row = rows
        .iter()
        .find(|row| {
            row.crate_name == "mask"
                && row.operation == "gate_by_gradient"
                && row.input_format == FourCc::R8
        })
        .expect("missing mask::gate_by_gradient R8 support row");
    let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
    assert_eq!(
        report.measurement.scratch_high_water_bytes, 0,
        "mask::gate_by_gradient should stay on the in-place zero-scratch path"
    );
}

#[test]
fn morphology_benchmark_row_reports_row_ring_scratch() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 8,
    };
    let row_scratch_budget = size.width as usize * 4;
    let row = rows
        .iter()
        .find(|row| {
            row.crate_name == "mask"
                && row.operation == "morphology"
                && row.input_format == FourCc::R8
        })
        .expect("missing mask::morphology R8 support row");
    let report = crate::support::run_support_row(row, size, 1).expect("mask support row");
    assert!(
        report.measurement.scratch_high_water_bytes <= row_scratch_budget,
        "mask::morphology should stay on the row-ring scratch path"
    );
}

#[test]
fn deterministic_fixture_helper_builds_shared_inputs() {
    let frame = deterministic_frame_fixture(BenchFrameSize::VGA, FixtureFormat::Bgr3, 4)
        .build()
        .expect("fixture");

    assert_eq!(frame.meta().format.code, FixtureFormat::Bgr3.fourcc());
}

#[test]
fn motion_highlight_benchmark_is_named_separately_from_difference() {
    let difference = motion_frame_difference_scenario(
        "bgr3",
        BenchFrameSize::VGA,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );
    let highlight = motion_highlight_scenario(
        "bgr3",
        BenchFrameSize::VGA,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        difference.name,
        "motion/frame_difference/bgr3/640x480/padded/reused"
    );
    assert_eq!(
        highlight.name,
        "motion/highlight/bgr3/640x480/padded/reused"
    );
}

#[test]
fn frame_luma_access_benchmark_covers_padded_stride() {
    let scenario = frame_luma_access_scenario(
        "nv12",
        BenchFrameSize::FHD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        scenario.name,
        "frame/luma_access/nv12/1920x1080/padded/reused"
    );
}

#[test]
fn frame_packed_pixel_access_benchmark_covers_packed_helpers() {
    let scenario = frame_packed_pixel_access_scenario(
        "rgba",
        BenchFrameSize::HD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );

    assert_eq!(
        scenario.name,
        "frame/packed_pixel_access/rgba/1280x720/padded/reused"
    );
}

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
    assert!(rows.iter().all(|row| row.benchmarkable));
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

#[test]
fn bayer_bilinear_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let cases = [
        (
            FourCc::RGB3,
            expected_backend(eidos_core::X86Feature::Ssse3),
        ),
        (FourCc::RGBA, expected_backend(eidos_core::X86Feature::Sse2)),
    ];

    for (output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "color"
                    && row.operation == "bayer_demosaic_bilinear_3x3_to_rgb"
                    && row.input_format == FourCc::RGGB
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing Bayer RGGB->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "Bayer RGGB->{output_format:?} backend label should track the active row path"
        );
    }
}

#[test]
fn color_packed_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    let expected_sse41 = expected_backend(eidos_core::X86Feature::Sse41);
    let cases = [
        ("convert_to_luma", FourCc::RGB3, FourCc::R8, expected_ssse3),
        ("channel_swap", FourCc::RGBA, FourCc::BGRA, expected_ssse3),
        (
            "alpha_premultiply",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_ssse3,
        ),
        ("rgb_to_ycbcr", FourCc::RGBA, FourCc::RGBA, expected_sse41),
        ("ycbcr_to_rgb", FourCc::RGBA, FourCc::RGBA, expected_sse41),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "color"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing color/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "color/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn threshold_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    let expected_luma =
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Sse2);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let expected_luma = "scalar";
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let expected_ssse3 = "scalar-specialized";
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    let expected_yuyv = expected_luma;
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let expected_yuyv = "scalar-specialized";
    let cases = [
        (FourCc::R8, FourCc::R8, expected_luma),
        (FourCc::RGB3, FourCc::R8, expected_ssse3),
        (FourCc::YUYV, FourCc::R8, expected_yuyv),
    ];

    for (input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "mask"
                    && row.operation == "threshold"
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing threshold {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "threshold {input_format:?}->{output_format:?} backend label should track the active row path"
        );
    }
}

#[test]
fn adaptive_threshold_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_luma =
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Sse2);
    let expected_rgb =
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Ssse3);
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    let cases = [
        (
            "threshold_adaptive_mean",
            FourCc::R8,
            FourCc::R8,
            expected_luma,
        ),
        (
            "threshold_adaptive_mean",
            FourCc::YUYV,
            FourCc::R8,
            expected_luma,
        ),
        (
            "threshold_adaptive_mean",
            FourCc::RGB3,
            FourCc::R8,
            expected_rgb,
        ),
        (
            "threshold_adaptive_gaussian",
            FourCc::R8,
            FourCc::R8,
            expected_luma,
        ),
        (
            "threshold_adaptive_gaussian",
            FourCc::RGB3,
            FourCc::R8,
            expected_ssse3,
        ),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn derived_luma_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_sse2 = expected_backend(eidos_core::X86Feature::Sse2);
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    let cases = [
        ("mask", "apply_luma_arithmetic", FourCc::R8, expected_sse2),
        ("mask", "apply_luma_arithmetic", FourCc::YUYV, expected_sse2),
        (
            "mask",
            "apply_luma_arithmetic",
            FourCc::RGB3,
            expected_ssse3,
        ),
        ("motion", "absolute_difference", FourCc::R8, expected_sse2),
        (
            "motion",
            "absolute_difference",
            FourCc::RGB3,
            expected_ssse3,
        ),
        (
            "motion",
            "threshold_difference",
            FourCc::RGB3,
            expected_ssse3,
        ),
        ("motion", "scene_change", FourCc::R8, expected_sse2),
        ("motion", "scene_change", FourCc::RGB3, expected_ssse3),
    ];

    for (crate_name, operation, input_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == FourCc::R8
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {crate_name}/{operation} {input_format:?}->R8 support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{crate_name}/{operation} {input_format:?}->R8 backend label should track support reporting"
        );
    }
}

#[test]
fn mask_native_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_sse2 = expected_backend(eidos_core::X86Feature::Sse2);
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    let cases = [
        ("invert", FourCc::R8, FourCc::R8, expected_sse2),
        ("combine", FourCc::R8, FourCc::R8, expected_sse2),
        ("morphology", FourCc::R8, FourCc::R8, expected_sse2),
        ("apply_sparse", FourCc::R8, FourCc::R8, expected_sse2),
        ("downscale", FourCc::R8, FourCc::R8, expected_ssse3),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "mask"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing mask/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "mask/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn gaussian_family_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_backend =
        expected_backend_with_fallback(eidos_core::X86Feature::Avx2, eidos_core::X86Feature::Sse2);
    let cases = [
        "blur_gaussian",
        "difference_of_gaussians",
        "unsharp_mask",
        "high_boost_sharpen",
    ];

    for operation in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "filter"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
                    && row.output_format == FourCc::R8
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing filter/{operation} R8->R8 support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "filter/{operation} R8->R8 backend label should track the active Gaussian row path"
        );
    }
}

#[test]
fn suzuki_abe_support_reports_expected_scan_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_backend = expected_scan_backend();
    let cases = [
        "suzuki_abe_external_border_following",
        "suzuki_abe_ccomp_border_following",
    ];

    for operation in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "contour"
                    && row.operation == operation
                    && row.input_format == FourCc::R8
                    && row.output_format == FourCc::R8
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing contour/{operation} R8->R8 support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "contour/{operation} R8->R8 backend label should track the active scan row path"
        );
    }
}

#[test]
fn geometry_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_sse2 = expected_backend(eidos_core::X86Feature::Sse2);
    let cases = [
        (
            "warp_affine_identity_copy",
            FourCc::R8,
            FourCc::R8,
            "row-copy",
        ),
        (
            "warp_affine_translation_nearest",
            FourCc::R8,
            FourCc::R8,
            expected_sse2,
        ),
        (
            "warp_affine_translation_nearest",
            FourCc::RGB3,
            FourCc::RGB3,
            "row-copy",
        ),
        ("warp_affine_linear", FourCc::R8, FourCc::R8, expected_sse2),
        (
            "warp_affine_linear",
            FourCc::RGB3,
            FourCc::RGB3,
            "scalar-halfpixel-row",
        ),
        ("remap_linear", FourCc::RGBA, FourCc::RGBA, expected_sse2),
        (
            "remap_linear",
            FourCc::RGB3,
            FourCc::RGB3,
            "scalar-halfpixel-row",
        ),
        ("remap", FourCc::R8, FourCc::R8, "row-copy"),
    ];

    for (operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == "geometry"
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing geometry/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "geometry/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn draw_motion_filter_sampling_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_sse2 = expected_backend(eidos_core::X86Feature::Sse2);
    let expected_ssse3 = expected_backend(eidos_core::X86Feature::Ssse3);
    let expected_edge_packed = expected_edge_packed_backend();
    let cases = [
        (
            "draw",
            "draw_primitives",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_sse2,
        ),
        (
            "draw",
            "draw_contours",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_sse2,
        ),
        (
            "draw",
            "overlay_mask_replace",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_ssse3,
        ),
        (
            "draw",
            "overlay_frame_source_over",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_ssse3,
        ),
        (
            "motion",
            "highlight_motion",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_ssse3,
        ),
        (
            "motion",
            "running_variance_background",
            FourCc::R8,
            FourCc::R8,
            "scalar-specialized",
        ),
        (
            "filter",
            "blur_median",
            FourCc::R8,
            FourCc::R8,
            expected_sse2,
        ),
        (
            "filter",
            "non_max_suppression",
            FourCc::R8,
            FourCc::R8,
            expected_ssse3,
        ),
        ("filter", "edge_luma", FourCc::R8, FourCc::R8, expected_sse2),
        (
            "filter",
            "sobel_edges",
            FourCc::RGB3,
            FourCc::R8,
            expected_edge_packed,
        ),
        (
            "sampling",
            "sample_remap_linear",
            FourCc::R8,
            FourCc::R8,
            expected_sse2,
        ),
    ];

    for (crate_name, operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {crate_name}/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{crate_name}/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn aruco_detector_support_reports_expected_backend_labels() {
    let rows = support_matrix_rows();
    let size = BenchFrameSize {
        width: 16,
        height: 16,
    };
    let expected_scan = expected_scan_backend();
    let cases = [
        (
            "detectors",
            "aruco_mask_prep",
            FourCc::R8,
            FourCc::R8,
            expected_upstream_mask_backend(),
        ),
        (
            "detectors",
            "find_candidate_quads",
            FourCc::R8,
            FourCc::R8,
            expected_scan,
        ),
        (
            "detectors",
            "detect_aruco",
            FourCc::RGBA,
            FourCc::RGBA,
            expected_upstream_mask_contour_backend(),
        ),
        ("aruco", "sample_bit_grid", FourCc::R8, FourCc::R8, "scalar"),
        (
            "aruco",
            "detect_and_decode_quads",
            FourCc::R8,
            FourCc::R8,
            "scalar",
        ),
        ("aruco", "decode_quad", FourCc::R8, FourCc::R8, "scalar"),
    ];

    for (crate_name, operation, input_format, output_format, expected_backend) in cases {
        let rows = rows
            .iter()
            .filter(|row| {
                row.crate_name == crate_name
                    && row.operation == operation
                    && row.input_format == input_format
                    && row.output_format == output_format
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing {crate_name}/{operation} {input_format:?}->{output_format:?} support row"
        );
        let reports = run_support_rows_benchmarks(&rows, size, 1).expect("support row");
        let report = reports.first().expect("support report");
        assert_eq!(
            crate::support::backend_label(report),
            expected_backend,
            "{crate_name}/{operation} {input_format:?}->{output_format:?} backend label should track support reporting"
        );
    }
}

#[test]
fn draw_support_matrix_rows_have_blend_specific_operation_ids() {
    let rows = support_matrix_rows();

    let operation_id = |operation: &str| {
        rows.iter()
            .find(|row| row.crate_name == "draw" && row.operation == operation)
            .map(|row| row.operation_id)
            .expect("draw operation row")
    };

    assert_eq!(
        operation_id("overlay_mask_replace"),
        eidos_core::CvOperationId::DrawMaskOverlayReplace
    );
    assert_eq!(
        operation_id("overlay_mask_source_over"),
        eidos_core::CvOperationId::DrawMaskOverlaySourceOver
    );
    assert_eq!(
        operation_id("overlay_mask_additive"),
        eidos_core::CvOperationId::DrawMaskOverlayAdditive
    );
    assert_eq!(
        operation_id("overlay_frame_replace"),
        eidos_core::CvOperationId::DrawFrameOverlayReplace
    );
    assert_eq!(
        operation_id("overlay_frame_source_over"),
        eidos_core::CvOperationId::DrawFrameOverlaySourceOver
    );
    assert_eq!(
        operation_id("overlay_frame_additive"),
        eidos_core::CvOperationId::DrawFrameOverlayAdditive
    );
    assert!(
        rows.iter()
            .filter(|row| row.crate_name == "draw")
            .all(|row| row.operation_id != eidos_core::CvOperationId::Unknown)
    );
}

#[test]
fn support_matrix_benchmark_smoke_runs_all_current_runners() {
    let reports = run_support_matrix_benchmarks(
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        1,
    )
    .expect("support benchmarks");
    let markdown = support_benchmarks_markdown(&reports);

    assert!(reports.iter().any(|report| report.row.crate_name == "mask"));
    assert!(
        reports
            .iter()
            .any(|report| report.row.crate_name == "filter")
    );
    assert!(
        reports
            .iter()
            .any(|report| report.row.crate_name == "color")
    );
    assert!(
        reports
            .iter()
            .any(|report| report.row.crate_name == "motion")
    );
    assert!(
        reports
            .iter()
            .any(|report| report.row.crate_name == "geometry")
    );
    assert!(
        reports
            .iter()
            .any(|report| report.row.crate_name == "contour")
    );
    assert!(
        reports.iter().any(
            |report| report.report.metrics_enabled && report.report.operation_metrics.is_some()
        )
    );
    assert!(
        reports
            .iter()
            .all(|report| report.report.measurement.iterations == 1)
    );
    assert!(markdown.contains("# Eidos Support Matrix Benchmarks"));
    assert!(markdown.contains("| Path Cost |"));
    assert!(markdown.contains("Retained Buffers"));
    assert!(markdown.contains("| slow-derived-luma |"));
    assert!(markdown.contains("| geometry | resize_nearest |"));
    assert!(markdown.contains("| resize-nearest |"));
    assert!(markdown.contains("| remap-nearest |"));
    assert!(markdown.contains("| remap-linear |"));
    assert!(markdown.contains("| affine-identity |"));
    assert!(markdown.contains("| affine-translation-nearest |"));
    assert!(markdown.contains("| affine-general-linear |"));
}

#[test]
fn support_metrics_fixture_suite_covers_required_input_shapes() {
    assert_eq!(
        BenchInputFixture::BENCH_SUITE,
        &[
            BenchInputFixture::Gradient,
            BenchInputFixture::Random,
            BenchInputFixture::Sparse,
            BenchInputFixture::Dense,
            BenchInputFixture::EqualRows,
            BenchInputFixture::Flat,
            BenchInputFixture::CameraFrame,
        ]
    );

    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            matches!(
                (row.crate_name, row.operation),
                ("mask", "threshold") | ("filter", "blur_box") | ("geometry", "resize_nearest")
            ) && row.input_format == eidos_core::FourCc::R8
                && row.output_format == eidos_core::FourCc::R8
                && row.path_kind == eidos_core::CvPathKind::Native
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 3);

    for fixture in BenchInputFixture::BENCH_SUITE {
        let reports = run_support_rows_benchmarks_with_fixture(
            &rows,
            BenchFrameSize {
                width: 8,
                height: 8,
            },
            1,
            false,
            *fixture,
        )
        .expect("fixture support benchmark");
        assert_eq!(reports.len(), rows.len(), "fixture {}", fixture.label());
        assert!(
            reports
                .iter()
                .all(|report| report.input_fixture == *fixture),
            "fixture {} was not preserved in reports",
            fixture.label()
        );
    }
}

#[test]
fn support_matrix_streaming_rows_guard_hot_path_allocations() {
    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            matches!(
                (
                    row.crate_name,
                    row.operation,
                    row.input_format,
                    row.output_format,
                    row.path_kind
                ),
                (
                    "mask",
                    "threshold",
                    eidos_core::FourCc::R8,
                    eidos_core::FourCc::R8,
                    eidos_core::CvPathKind::Native
                ) | (
                    "mask",
                    "threshold",
                    eidos_core::FourCc::RGBA,
                    eidos_core::FourCc::R8,
                    eidos_core::CvPathKind::DerivedLuma
                )
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(rows.len(), 2);
    let reports = run_support_rows_benchmarks(
        &rows,
        BenchFrameSize {
            width: 17,
            height: 9,
        },
        2,
    )
    .expect("support benchmarks");

    for report in reports {
        let metrics = report
            .report
            .operation_metrics
            .as_ref()
            .expect("allocation guard row must expose operation metrics");
        assert_eq!(
            metrics.counters.temporary_bytes_allocated, 0,
            "{} {} should not allocate temporary hot-path bytes",
            report.row.crate_name, report.row.operation
        );
        assert_eq!(
            metrics.counters.output_bytes_allocated, 0,
            "{} {} should not allocate output hot-path bytes",
            report.row.crate_name, report.row.operation
        );
        assert_eq!(
            metrics.counters.output_allocations, 0,
            "{} {} should not allocate outputs in the hot path",
            report.row.crate_name, report.row.operation
        );
    }
}

#[test]
fn support_metrics_markdown_groups_reports_by_crate() {
    let reports = run_support_matrix_benchmarks(
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        1,
    )
    .expect("support benchmarks");
    let index = support_metrics_index_markdown(&reports);
    let crate_markdowns = support_metrics_crate_markdowns(&reports);
    let coverage = support_metrics_coverage_markdown();

    assert!(index.contains("# Eidos Metrics"));
    assert!(index.contains("[filter](filter.md)"));
    assert!(index.contains("[coverage gaps](coverage.md)"));
    assert!(index.contains("Peak Retained"));
    assert!(coverage.contains("# Eidos Metrics Coverage Gaps"));
    assert!(!coverage.contains("| mask | threshold_otsu |"));
    assert!(!coverage.contains("| filter | blur_gaussian |"));
    assert!(!coverage.contains("| color | threshold_color |"));
    assert!(!coverage.contains("| color | bayer_to_luma |"));
    assert!(!coverage.contains("| color | bayer_demosaic_to_rgb |"));
    assert!(!coverage.contains("| color | convert_color |"));
    assert!(
        crate_markdowns
            .iter()
            .any(|(crate_name, markdown)| crate_name == "filter"
                && markdown.contains("# Eidos filter Metrics")
                && markdown.contains(
                    "| Operation | Method | Tag | Input | Output | Declared Path | Path Cost |"
                )
                && markdown.contains("Declared Reads/px")
                && markdown.contains("Declared Writes/px")
                && markdown.contains("Model Footprint")
                && markdown.contains("Retained Buffers")
                && markdown.contains("Scratch B/px")
                && markdown.contains("Scratch Class"))
    );
    assert!(
        crate_markdowns
            .iter()
            .any(|(crate_name, markdown)| crate_name == "contour"
                && markdown.contains("connected_component_boundaries")
                && markdown.contains("background-component hole hierarchy"))
    );
}

#[test]
fn benchmark_reports_use_stable_text_and_include_hardware() {
    let report = BenchReport {
        harness: selected_harness(),
        scenario: frame_luma_access_scenario(
            "r8",
            BenchFrameSize::VGA,
            "tight",
            BenchReusePolicy::ReuseOperation,
        ),
        hardware: HardwareInfo {
            cpu_model: "test-cpu".to_string(),
            compiler_profile: "release".to_string(),
        },
        measurement: BenchMeasurement {
            iterations: 10,
            setup_elapsed_ns: 15,
            operation_elapsed_ns: 250,
            elapsed_ns: 250,
            scratch_high_water_bytes: 64,
            retained_buffer_bytes: 32,
        },
        metrics_enabled: false,
        operation_metrics: None,
    };

    let text = report.to_stable_text();

    assert!(text.starts_with("format=eidos-bench-report-v1\n"));
    assert!(text.contains("scenario=frame/luma_access/r8/640x480/tight/reused\n"));
    assert!(text.contains("crate=frame\n"));
    assert!(text.contains("operation=luma_access\n"));
    assert!(text.contains("input_format=r8\n"));
    assert!(text.contains("output_format=r8\n"));
    assert!(text.contains("dimensions=640x480\n"));
    assert!(text.contains("roi=full-frame\n"));
    assert!(text.contains("cpu_model=test-cpu\n"));
    assert!(text.contains("compiler_profile=release\n"));
    assert!(text.contains("setup_elapsed_ns=15\n"));
    assert!(text.contains("operation_elapsed_ns=250\n"));
    assert!(text.contains("ns_per_iter=25\n"));
    assert!(text.contains("retained_buffer_bytes=32\n"));
    assert!(text.contains("metrics_enabled=false\n"));
    assert!(text.contains("metrics_selected_path=n/a\n"));
    assert!(text.contains("metrics_selected_backend=n/a\n"));
    assert!(text.contains("notes=descriptive baseline measurement only\n"));
}

#[test]
fn operation_smoke_benchmark_reports_operation_metrics() {
    let report = run_mask_threshold_luma_smoke(
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        4,
        eidos_core::CvMetricsLevel::Summary,
    )
    .expect("run");
    let metrics = report.operation_metrics.as_ref().expect("metrics");

    assert!(report.metrics_enabled);
    assert_eq!(report.measurement.iterations, 4);
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::MaskThresholdLuma
    );
    assert_eq!(metrics.selected_path, eidos_core::CvPathKind::Native);
    assert_eq!(metrics.dimensions.expect("dimensions").width, 8);
    assert_eq!(metrics.roi_dimensions, None);
    assert_eq!(metrics.counters.input_pixels_read, 64);
    assert_eq!(metrics.counters.output_pixels_written, 64);

    let text = report.to_stable_text();
    assert!(text.contains("metrics_enabled=true\n"));
    assert!(text.contains("metrics_selected_path=Native\n"));
    assert!(text.contains("metrics_selected_backend="));
    assert!(text.contains("metrics_roi=full-frame\n"));
}

#[test]
fn operation_smoke_benchmark_can_compare_metrics_overhead() {
    let report = run_mask_threshold_luma_metrics_overhead_smoke(
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        2,
    )
    .expect("run");

    assert!(!report.metrics_off.metrics_enabled);
    assert!(report.metrics_on.metrics_enabled);
    assert!(report.metrics_off.operation_metrics.is_none());
    assert!(report.metrics_on.operation_metrics.is_some());
    assert_eq!(report.metrics_on.measurement.iterations, 2);
}

#[test]
fn regression_detection_compares_same_scenario_reports() {
    let scenario = filter_operation_scenario(
        "blur",
        "bgr3",
        BenchFrameSize::HD,
        "padded",
        BenchReusePolicy::ReuseOperation,
    );
    let baseline = BenchReport {
        harness: BenchmarkHarness::CustomSmoke,
        scenario: scenario.clone(),
        hardware: HardwareInfo {
            cpu_model: "cpu".to_string(),
            compiler_profile: "release".to_string(),
        },
        measurement: BenchMeasurement {
            iterations: 10,
            setup_elapsed_ns: 0,
            operation_elapsed_ns: 1_000,
            elapsed_ns: 1_000,
            scratch_high_water_bytes: 0,
            retained_buffer_bytes: 0,
        },
        metrics_enabled: false,
        operation_metrics: None,
    };
    let candidate = BenchReport {
        measurement: BenchMeasurement {
            iterations: 10,
            setup_elapsed_ns: 0,
            operation_elapsed_ns: 1_300,
            elapsed_ns: 1_300,
            scratch_high_water_bytes: 0,
            retained_buffer_bytes: 0,
        },
        ..baseline.clone()
    };

    let regression = detect_regression(&baseline, &candidate, 20).expect("regression");

    assert_eq!(regression.scenario_name, scenario.name);
    assert_eq!(regression.percent, 30);
}

#[test]
fn baseline_scenario_inventory_covers_pre_acceleration_primitive_families() {
    let scenarios = all_baseline_scenarios();
    let families = [
        BenchPrimitiveFamily::Mask,
        BenchPrimitiveFamily::Filter,
        BenchPrimitiveFamily::Sampling,
        BenchPrimitiveFamily::Geometry,
        BenchPrimitiveFamily::Color,
        BenchPrimitiveFamily::Contour,
        BenchPrimitiveFamily::Calibration,
        BenchPrimitiveFamily::Motion,
        BenchPrimitiveFamily::Temporal,
    ];

    for family in families {
        assert!(
            scenarios.iter().any(|scenario| scenario.family == family),
            "missing family {family:?}"
        );
    }

    assert!(
        scenarios
            .iter()
            .any(|scenario| scenario.name == "contour/measure/mask/1280x720/padded/reused")
    );
    assert!(scenarios.iter().any(
        |scenario| scenario.name == "calibration/project_points/points_f32/640x480/n/a/reused"
    ));
    assert!(
        scenarios
            .iter()
            .any(|scenario| scenario.name == "motion/scene_change/r8/1280x720/padded/reused")
    );
}

#[test]
fn baseline_scenarios_record_format_roi_and_output_contracts() {
    let roi = baseline_geometry_scenarios()
        .into_iter()
        .find(|scenario| scenario.operation == "resize_roi")
        .expect("roi scenario");
    let labels = baseline_mask_scenarios()
        .into_iter()
        .find(|scenario| scenario.operation == "connected_components")
        .expect("component scenario");

    assert_eq!(roi.roi_label(), "640x480");
    assert_eq!(roi.format, "bgr3");
    assert_eq!(roi.output_format, "bgr3");
    assert_eq!(labels.format, "mask");
    assert_eq!(labels.output_format, "labels_u32");
}

#[test]
fn baseline_geometry_scenarios_cover_warp_and_remap() {
    let scenarios = baseline_geometry_scenarios();
    for operation in [
        "affine_warp",
        "perspective_warp",
        "remap",
        "fixed_point_map",
    ] {
        assert!(
            scenarios
                .iter()
                .any(|scenario| scenario.operation == operation),
            "missing geometry benchmark scenario {operation}"
        );
    }
}

#[test]
fn baseline_method_scenarios_cover_mask_filter_and_contour_batches() {
    let mask = baseline_mask_scenarios();
    for operation in [
        "threshold_fixed",
        "threshold_otsu",
        "threshold_triangle",
        "threshold_adaptive",
        "morphology",
        "connected_components",
        "flood_fill",
        "distance_transform",
        "thinning_skeleton",
    ] {
        assert!(
            mask.iter().any(|scenario| scenario.operation == operation),
            "missing mask benchmark scenario {operation}"
        );
    }

    let filter = baseline_filter_scenarios();
    for operation in [
        "box_blur",
        "gaussian_blur",
        "bilateral",
        "convolution_f32",
        "sobel",
        "scharr",
        "dog",
        "log",
        "high_boost",
        "pyramid",
        "rank",
    ] {
        assert!(
            filter
                .iter()
                .any(|scenario| scenario.operation == operation),
            "missing filter benchmark scenario {operation}"
        );
    }

    let contour = baseline_contour_scenarios();
    for operation in [
        "extract",
        "extract_hierarchy",
        "measure",
        "rank_top_n",
        "simplify",
        "convex_hull",
        "min_area_rect",
        "quad_candidate",
        "shape_match",
    ] {
        assert!(
            contour
                .iter()
                .any(|scenario| scenario.operation == operation),
            "missing contour benchmark scenario {operation}"
        );
    }
}

#[test]
fn approximate_quality_report_includes_clahe_64bin_quality_metrics() {
    let report = approximate_quality_report_markdown(
        &[BenchFrameSize {
            width: 8,
            height: 8,
        }],
        &[BenchInputFixture::Gradient],
    )
    .expect("quality report");

    assert!(report.contains("# Approximate Operation Quality"));
    assert!(report.contains("filter::clahe_64bin"));
    assert!(report.contains("filter::clahe"));
    assert!(report.contains("Threshold Disagreements"));
    assert!(report.contains("Region IoU"));
}
