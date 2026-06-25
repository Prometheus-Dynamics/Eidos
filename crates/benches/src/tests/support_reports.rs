use super::*;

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
