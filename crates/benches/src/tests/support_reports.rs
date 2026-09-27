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
    let coverage = support_metrics_coverage_markdown(&reports);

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
    assert!(!coverage.contains("| color | convert_to_luma |"));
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
fn metrics_coverage_uses_actual_reports_and_surfaces_runtime_telemetry_gaps() {
    let observed = capability_fixture_report(
        eidos_core::CvBackendKind::Scalar,
        eidos_core::CvParallelismKind::Serial,
        1,
    );
    let unavailable_backend = if support_backend_is_compiled(eidos_core::CvBackendKind::X86Avx2) {
        eidos_core::CvBackendKind::Neon
    } else {
        eidos_core::CvBackendKind::X86Avx2
    };
    assert!(!support_backend_is_compiled(unavailable_backend));
    let rejected =
        capability_fixture_report(unavailable_backend, eidos_core::CvParallelismKind::Rayon, 0);
    let mut unreported = observed.clone();
    unreported.report.operation_metrics = None;
    let mut identity_rejected = observed.clone();
    identity_rejected
        .report
        .operation_metrics
        .as_mut()
        .expect("metrics")
        .selected_path = eidos_core::CvPathKind::DerivedLuma;

    let markdown =
        support_metrics_coverage_markdown(&[observed, rejected, unreported, identity_rejected]);

    assert!(markdown.contains("## Runtime Coverage Summary"));
    assert!(markdown.contains("| 4 | 3 | 1 | 1 | 1 | 1 | 2 | 1 | 2 | 1 |"));
    assert!(markdown.contains("operation_metrics partially unreported"));
    assert!(markdown.contains("identity unreported; identity rejected"));
    assert!(markdown.contains("kernel unreported; kernel rejected"));
    assert!(markdown.contains("executor unreported; executor rejected"));
    assert!(markdown.contains(
        "| mask | threshold | R8 | R8 | Native | unreported | unreported | unreported | 1 |"
    ));
    assert!(
        markdown.contains(
            "| mask | threshold | R8 | R8 | Native | observed | rejected | rejected | 1 |"
        )
    );
    assert!(markdown.contains(
        "| mask | threshold | R8 | R8 | Native | rejected | unreported | unreported | 1 |"
    ));
}

#[test]
fn metrics_coverage_does_not_treat_benchmarkable_declarations_as_reports() {
    let observed = capability_fixture_report(
        eidos_core::CvBackendKind::Scalar,
        eidos_core::CvParallelismKind::Serial,
        1,
    );

    let markdown = support_metrics_coverage_markdown(&[observed]);
    let operation_gaps = markdown
        .split("## Declared Paths Without Benchmark Coverage")
        .next()
        .expect("operation coverage section");

    assert!(!operation_gaps.contains("| mask | threshold |"));
    assert!(operation_gaps.contains("| mask | threshold_otsu |"));
    assert!(
        markdown.contains("| mask | threshold | R8 | GREY | Native | benchmark report missing |")
    );
}

#[test]
fn capability_inventory_uses_observed_axes_and_rejects_uncompiled_routes() {
    let observed = capability_fixture_report(
        eidos_core::CvBackendKind::Scalar,
        eidos_core::CvParallelismKind::Serial,
        1,
    );
    let invalid_backend = if support_backend_is_compiled(eidos_core::CvBackendKind::X86Avx2) {
        eidos_core::CvBackendKind::Neon
    } else {
        eidos_core::CvBackendKind::X86Avx2
    };
    assert!(!support_backend_is_compiled(invalid_backend));
    let invalid =
        capability_fixture_report(invalid_backend, eidos_core::CvParallelismKind::Rayon, 0);
    let mut unreported = observed.clone();
    unreported.report.operation_metrics = None;
    let reports = [observed.clone(), observed, invalid, unreported];

    let inventory = observed_support_capabilities(&reports);
    assert_eq!(inventory.coverage.reports, 4);
    assert_eq!(inventory.coverage.metrics_reports, 3);
    assert_eq!(inventory.coverage.kernel_reports, 2);
    assert_eq!(inventory.coverage.executor_reports, 2);
    assert_eq!(inventory.coverage.complete_reports, 2);
    assert_eq!(inventory.coverage.rejected_identity_reports, 0);
    assert_eq!(inventory.coverage.rejected_kernel_reports, 1);
    assert_eq!(inventory.coverage.rejected_executor_reports, 1);
    assert_eq!(inventory.kernels.len(), 1);
    assert_eq!(
        inventory.kernels[0].backend,
        eidos_core::CvBackendKind::Scalar
    );
    assert_eq!(inventory.kernels[0].observations, 2);
    assert_eq!(inventory.executors.len(), 1);
    assert_eq!(
        inventory.executors[0].parallelism,
        eidos_core::CvParallelismKind::Serial
    );
    assert_eq!(inventory.executors[0].observations, 2);
    assert_eq!(inventory.executions.len(), 1);
    assert_eq!(inventory.executions[0].observations, 2);
    assert_eq!(inventory.gaps.len(), 2);
    assert!(inventory.gaps.iter().any(|gap| {
        gap.identity == SupportCapabilityAxisStatus::Observed
            && gap.kernel == SupportCapabilityAxisStatus::Rejected
            && gap.executor == SupportCapabilityAxisStatus::Rejected
    }));
    assert!(inventory.gaps.iter().any(|gap| {
        gap.identity == SupportCapabilityAxisStatus::Unreported
            && gap.kernel == SupportCapabilityAxisStatus::Unreported
            && gap.executor == SupportCapabilityAxisStatus::Unreported
    }));

    let markdown = support_capabilities_markdown(&reports);
    assert!(markdown.contains("# Eidos Observed Operation Capabilities"));
    assert!(markdown.contains("## Telemetry Gaps"));
    assert!(markdown.contains("## Observed Kernel Capabilities"));
    assert!(markdown.contains("## Observed Executor Capabilities"));
    assert!(markdown.contains("## Observed Backend + Executor Combinations"));
    assert!(markdown.contains("| mask | threshold | R8 | R8 | native | scalar | serial | 1 | 2 |"));
    assert!(markdown.contains("| 4 | 3 | 3 | 0 | 2 | 0 | 2 | 0 | 2 | 1 | 1 |"));

    let benchmark_markdown = support_benchmarks_markdown(&reports);
    assert!(benchmark_markdown.contains("| Observed Kernel | Observed Executor | Workers |"));
    assert!(benchmark_markdown.contains("| rejected-unavailable | rejected-unavailable | - |"));

    let csv = support_capabilities_csv(&reports);
    assert!(csv.starts_with("target_arch,portable_simd_gate,x86_gate,neon_gate,rayon_gate,crate,operation,input_format,output_format,path,kernel_backend,executor,worker_threads,observations\n"));
    assert_eq!(csv.lines().count(), 2);
    assert!(csv.contains("mask,threshold,R8,R8,native,scalar,serial,1,2"));
}

#[test]
fn capability_inventory_rejects_metrics_that_do_not_identify_the_catalog_row() {
    let matching = capability_fixture_report(
        eidos_core::CvBackendKind::Scalar,
        eidos_core::CvParallelismKind::Serial,
        1,
    );
    let mut wrong_operation = matching.clone();
    wrong_operation
        .report
        .operation_metrics
        .as_mut()
        .expect("metrics")
        .operation_id = eidos_core::CvOperationId::MaskInvert;
    let mut wrong_input = matching.clone();
    wrong_input
        .report
        .operation_metrics
        .as_mut()
        .expect("metrics")
        .input_format = Some(eidos_core::FourCc::GREY);
    let mut wrong_output = matching.clone();
    wrong_output
        .report
        .operation_metrics
        .as_mut()
        .expect("metrics")
        .output_format = Some(eidos_core::FourCc::GREY);
    let mut wrong_path = matching;
    wrong_path
        .report
        .operation_metrics
        .as_mut()
        .expect("metrics")
        .selected_path = eidos_core::CvPathKind::DerivedLuma;
    let reports = [wrong_operation, wrong_input, wrong_output, wrong_path];

    let inventory = observed_support_capabilities(&reports);
    assert_eq!(inventory.coverage.reports, 4);
    assert_eq!(inventory.coverage.metrics_reports, 4);
    assert_eq!(inventory.coverage.rejected_identity_reports, 4);
    assert_eq!(inventory.coverage.kernel_reports, 0);
    assert_eq!(inventory.coverage.executor_reports, 0);
    assert_eq!(inventory.coverage.complete_reports, 0);
    assert_eq!(inventory.coverage.rejected_kernel_reports, 0);
    assert_eq!(inventory.coverage.rejected_executor_reports, 0);
    assert!(inventory.kernels.is_empty());
    assert!(inventory.executors.is_empty());
    assert!(inventory.executions.is_empty());
    assert_eq!(inventory.gaps.len(), 1);
    assert_eq!(
        inventory.gaps[0].identity,
        SupportCapabilityAxisStatus::Rejected
    );
    assert_eq!(
        inventory.gaps[0].kernel,
        SupportCapabilityAxisStatus::Unreported
    );
    assert_eq!(
        inventory.gaps[0].executor,
        SupportCapabilityAxisStatus::Unreported
    );
    assert_eq!(inventory.gaps[0].observations, 4);

    let markdown = support_capabilities_markdown(&reports);
    assert!(markdown.contains("| 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |"));
    assert!(markdown.contains(
        "| mask | threshold | R8 | R8 | native | rejected | unreported | unreported | 4 |"
    ));
    let benchmark_markdown = support_benchmarks_markdown(&reports);
    assert!(benchmark_markdown.contains("| rejected-row-mismatch | rejected-row-mismatch | - |"));
    assert_eq!(support_capabilities_csv(&reports).lines().count(), 1);
}

#[test]
fn portable_simd_capability_requires_real_hardware_acceleration() {
    let expected_available = {
        #[cfg(feature = "simd")]
        {
            eidos_frame::row_kernels::simd::is_hardware_accelerated()
        }
        #[cfg(not(feature = "simd"))]
        {
            false
        }
    };
    assert_eq!(
        support_backend_is_available(eidos_core::CvBackendKind::PortableSimd),
        expected_available
    );
    assert_eq!(
        support_backend_is_compiled(eidos_core::CvBackendKind::PortableSimd),
        cfg!(feature = "simd")
    );
}

#[test]
fn catalog_runners_forward_observed_color_and_edge_execution_metrics() {
    let observed_rows = [
        ("color", "adjust_color", FourCc::RGBA, FourCc::RGBA),
        ("color", "channel_swap", FourCc::RGBA, FourCc::BGRA),
        ("color", "in_place_channel_swap", FourCc::RGBA, FourCc::RGBA),
        ("color", "alpha_premultiply", FourCc::RGBA, FourCc::RGBA),
        ("color", "alpha_unpremultiply", FourCc::RGBA, FourCc::RGBA),
        ("color", "histogram_color", FourCc::RGBA, FourCc::RGBA),
        ("filter", "edge_luma", FourCc::R8, FourCc::R8),
        ("filter", "sobel_edges", FourCc::R8, FourCc::R8),
        ("filter", "contrast_stretch", FourCc::R8, FourCc::R8),
        ("color", "threshold_color", FourCc::RGBA, FourCc::R8),
    ];
    // Camera solvers have no pixel kernel, so they stay uninstrumented.
    let gap_rows = [("calibration", "estimate_pose", FourCc::R8, FourCc::R8)];
    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            observed_rows.iter().chain(gap_rows.iter()).any(
                |&(crate_name, operation, input, output)| {
                    row.crate_name == crate_name
                        && row.operation == operation
                        && row.input_format == input
                        && row.output_format == output
                },
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), observed_rows.len() + gap_rows.len());

    let reports = run_support_rows_benchmarks(
        &rows,
        BenchFrameSize {
            width: 32,
            height: 16,
        },
        1,
    )
    .expect("catalog capability smoke rows");
    let inventory = observed_support_capabilities(&reports);

    for &(crate_name, operation, input, output) in &observed_rows {
        let report = reports
            .iter()
            .find(|report| {
                report.row.crate_name == crate_name
                    && report.row.operation == operation
                    && report.row.input_format == input
                    && report.row.output_format == output
            })
            .expect("observed catalog report");
        let metrics = report
            .report
            .operation_metrics
            .as_ref()
            .expect("instrumented catalog operation must forward metrics");
        assert_ne!(metrics.selected_backend, eidos_core::CvBackendKind::Unknown);
        assert_ne!(
            metrics.selected_parallelism,
            eidos_core::CvParallelismKind::Unknown
        );
        assert!(metrics.worker_threads > 0);
        assert!(inventory.executions.iter().any(|capability| {
            capability.crate_name == crate_name
                && capability.operation == operation
                && capability.input_format == input
                && capability.output_format == output
        }));
    }

    for &(crate_name, operation, input, output) in &gap_rows {
        let report = reports
            .iter()
            .find(|report| {
                report.row.crate_name == crate_name
                    && report.row.operation == operation
                    && report.row.input_format == input
                    && report.row.output_format == output
            })
            .expect("uninstrumented catalog report");
        assert!(!report.report.metrics_enabled);
        assert!(report.report.operation_metrics.is_none());
        assert!(inventory.gaps.iter().any(|gap| {
            gap.crate_name == crate_name
                && gap.operation == operation
                && gap.input_format == input
                && gap.output_format == output
                && gap.kernel == SupportCapabilityAxisStatus::Unreported
                && gap.executor == SupportCapabilityAxisStatus::Unreported
        }));
    }
}

#[test]
fn catalog_mask_runners_forward_existing_operation_metrics() {
    let cases = [
        ("invert", FourCc::GREY, FourCc::GREY),
        ("combine", FourCc::GREY, FourCc::R8),
        ("apply_luma_arithmetic", FourCc::RGB3, FourCc::GREY),
    ];
    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            row.crate_name == "mask"
                && cases.iter().any(|&(operation, input, output)| {
                    row.operation == operation
                        && row.input_format == input
                        && row.output_format == output
                })
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), cases.len());

    let reports = run_support_rows_benchmarks(
        &rows,
        BenchFrameSize {
            width: 32,
            height: 16,
        },
        1,
    )
    .expect("mask catalog metric rows");
    let inventory = observed_support_capabilities(&reports);
    assert_eq!(inventory.coverage.rejected_identity_reports, 0);

    for &(operation, input, output) in &cases {
        let report = reports
            .iter()
            .find(|report| {
                report.row.operation == operation
                    && report.row.input_format == input
                    && report.row.output_format == output
            })
            .expect("mask catalog report");
        let metrics = report
            .report
            .operation_metrics
            .as_ref()
            .expect("instrumented mask operation must forward metrics");
        assert_eq!(metrics.input_format, Some(input));
        assert_eq!(metrics.output_format, Some(output));
        assert_ne!(metrics.selected_backend, eidos_core::CvBackendKind::Unknown);
        assert_ne!(
            metrics.selected_parallelism,
            eidos_core::CvParallelismKind::Unknown
        );
    }
}

#[test]
fn catalog_motion_runners_execute_declared_input_and_output_formats() {
    let cases = [
        ("trail_motion", FourCc::GREY, FourCc::R8),
        ("threshold_difference", FourCc::RGB3, FourCc::GREY),
        ("running_average_background", FourCc::RGBA, FourCc::GREY),
    ];
    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            row.crate_name == "motion"
                && cases.iter().any(|&(operation, input, output)| {
                    row.operation == operation
                        && row.input_format == input
                        && row.output_format == output
                })
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), cases.len());

    let reports = run_support_rows_benchmarks(
        &rows,
        BenchFrameSize {
            width: 32,
            height: 16,
        },
        1,
    )
    .expect("motion catalog format rows");
    let inventory = observed_support_capabilities(&reports);
    assert_eq!(inventory.coverage.rejected_identity_reports, 0);

    for &(operation, input, output) in &cases {
        let report = reports
            .iter()
            .find(|report| {
                report.row.operation == operation
                    && report.row.input_format == input
                    && report.row.output_format == output
            })
            .expect("motion catalog report");
        let metrics = report
            .report
            .operation_metrics
            .as_ref()
            .expect("instrumented motion operation must forward metrics");
        assert_eq!(metrics.input_format, Some(input));
        assert_eq!(metrics.output_format, Some(output));
    }
}

#[test]
fn catalog_color_reductions_forward_observed_metrics() {
    let operations = ["measure_color_stats", "measure_color_percentiles"];
    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            row.crate_name == "color"
                && operations.contains(&row.operation)
                && row.input_format == FourCc::RGBA
                && row.output_format == FourCc::RGBA
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), operations.len());

    let reports = run_support_rows_benchmarks(
        &rows,
        BenchFrameSize {
            width: 32,
            height: 16,
        },
        1,
    )
    .expect("color reduction capability smoke rows");
    for operation in operations {
        let report = reports
            .iter()
            .find(|report| report.row.operation == operation)
            .expect("color reduction report");
        let metrics = report
            .report
            .operation_metrics
            .as_ref()
            .expect("color reduction operation must forward metrics");
        assert_eq!(metrics.selected_path, eidos_core::CvPathKind::Native);
        // Stats sum on the vector layer; percentiles build a histogram.
        let expected = if operation == "measure_color_stats" {
            expected_vector_route(eidos_core::X86Feature::Avx2, "scalar-specialized")
        } else {
            "scalar-specialized"
        };
        assert_eq!(
            crate::support::backend_label(report),
            expected,
            "{operation}"
        );
        assert_eq!(
            metrics.selected_parallelism,
            eidos_core::CvParallelismKind::Serial
        );
        assert_eq!(metrics.worker_threads, 1);
        assert_eq!(metrics.counters.input_pixels_read, 32 * 16);
        assert!(metrics.counters.output_items > 0);
        assert!(metrics.counters.scratch_high_water_bytes > 0);
    }
}

#[test]
fn catalog_metrics_preserve_explicit_scratch_and_retained_measurements() {
    let rows = support_matrix_rows()
        .into_iter()
        .filter(|row| {
            matches!(
                (
                    row.crate_name,
                    row.operation,
                    row.input_format,
                    row.output_format
                ),
                ("filter", "blur_gaussian", FourCc::R8, FourCc::R8)
                    | ("filter", "build_pyramid", FourCc::R8, FourCc::R8)
                    | ("color", "histogram_color", FourCc::RGBA, FourCc::RGBA)
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 3);

    let reports = run_support_rows_benchmarks(
        &rows,
        BenchFrameSize {
            width: 32,
            height: 16,
        },
        1,
    )
    .expect("catalog memory smoke rows");
    let gaussian = reports
        .iter()
        .find(|report| report.row.operation == "blur_gaussian")
        .expect("Gaussian report");
    assert!(gaussian.report.operation_metrics.is_some());
    assert!(gaussian.report.measurement.scratch_high_water_bytes > 0);
    assert!(gaussian.report.measurement.retained_buffer_bytes > 0);

    let pyramid = reports
        .iter()
        .find(|report| report.row.operation == "build_pyramid")
        .expect("pyramid report");
    assert!(pyramid.report.operation_metrics.is_some());
    assert!(pyramid.report.measurement.retained_buffer_bytes > 0);

    let histogram = reports
        .iter()
        .find(|report| report.row.operation == "histogram_color")
        .expect("histogram report");
    assert!(histogram.report.operation_metrics.is_some());
    assert!(histogram.report.measurement.scratch_high_water_bytes > 0);
}

#[test]
fn compiled_capability_gates_follow_cargo_features_and_target() {
    let compiled = compiled_support_capabilities();
    assert!(compiled.scalar);
    assert!(compiled.serial);
    assert_eq!(compiled.portable_simd, cfg!(feature = "simd"));
    assert_eq!(compiled.rayon, cfg!(feature = "rayon"));
    assert_eq!(
        compiled.x86,
        cfg!(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))
    );
    assert_eq!(
        compiled.neon,
        cfg!(all(feature = "neon", target_arch = "aarch64"))
    );

    #[cfg(not(feature = "x86"))]
    {
        assert!(!support_backend_is_compiled(
            eidos_core::CvBackendKind::X86Avx2
        ));
        assert!(!support_backend_is_available(
            eidos_core::CvBackendKind::X86Avx2
        ));
    }
    #[cfg(not(feature = "neon"))]
    {
        assert!(!support_backend_is_compiled(
            eidos_core::CvBackendKind::Neon
        ));
        assert!(!support_backend_is_available(
            eidos_core::CvBackendKind::Neon
        ));
    }
    #[cfg(not(feature = "rayon"))]
    assert!(!support_executor_is_compiled(
        eidos_core::CvParallelismKind::Rayon
    ));
}

fn capability_fixture_report(
    backend: eidos_core::CvBackendKind,
    parallelism: eidos_core::CvParallelismKind,
    worker_threads: u16,
) -> SupportBenchmarkReport {
    let scenario = BenchScenario::new(
        "mask",
        "threshold",
        "R8",
        BenchFrameSize {
            width: 8,
            height: 8,
        },
        "tight",
        BenchReusePolicy::ReuseOperation,
    );
    let metrics = eidos_core::CvOperationMetrics {
        operation_id: eidos_core::CvOperationId::MaskThresholdLuma,
        selected_path: eidos_core::CvPathKind::Native,
        selected_backend: backend,
        selected_parallelism: parallelism,
        worker_threads,
        input_format: Some(eidos_core::FourCc::R8),
        output_format: Some(eidos_core::FourCc::R8),
        ..eidos_core::CvOperationMetrics::default()
    };
    SupportBenchmarkReport {
        row: SupportMatrixRow {
            crate_name: "mask",
            operation: "threshold",
            operation_id: eidos_core::CvOperationId::MaskThresholdLuma,
            input_format: eidos_core::FourCc::R8,
            output_format: eidos_core::FourCc::R8,
            path_kind: eidos_core::CvPathKind::Native,
            input_reads_per_pixel: 1,
            output_writes_per_pixel: 1,
            materializes_intermediate: false,
            expects_scratch: false,
            benchmarkable: true,
        },
        report: BenchReport {
            harness: BenchmarkHarness::CustomSmoke,
            scenario,
            hardware: HardwareInfo {
                cpu_model: "test-cpu".to_string(),
                compiler_profile: "test".to_string(),
            },
            measurement: BenchMeasurement {
                iterations: 1,
                setup_elapsed_ns: 0,
                operation_elapsed_ns: 1,
                elapsed_ns: 1,
                scratch_high_water_bytes: 0,
                retained_buffer_bytes: 0,
            },
            metrics_enabled: true,
            operation_metrics: Some(metrics),
        },
        input_fixture: BenchInputFixture::Gradient,
    }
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
    assert!(text.contains("metrics_selected_parallelism=n/a\n"));
    assert!(text.contains("metrics_worker_threads=n/a\n"));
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
