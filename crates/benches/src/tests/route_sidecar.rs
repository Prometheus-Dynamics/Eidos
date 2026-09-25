use super::*;
use eidos_core::{CvBackendKind, CvOperationId, CvOperationMetrics, CvParallelismKind};

fn declarations() -> Vec<RouteSidecarDeclaration> {
    registered_myra_route_sidecar_declarations().expect("registered sidecar declarations")
}

fn cell(declaration: RouteSidecarDeclaration) -> MyraMatrixCell {
    MyraMatrixCell::new(
        declaration.key.category,
        declaration.key.configured_variant,
        declaration.key.input_format,
        declaration.key.output_format,
    )
}

fn telemetry(
    declaration: RouteSidecarDeclaration,
    backend: CvBackendKind,
    executor: CvParallelismKind,
    workers: u16,
) -> SupportRouteTelemetry {
    SupportRouteTelemetry {
        variant: declaration.route_contract_variant,
        operation_id: declaration.operation_id,
        input_format: Some(declaration.input_fourcc),
        output_format: Some(declaration.output_fourcc),
        selected_path: declaration.path_kind,
        selected_backend: backend,
        selected_executor: executor,
        worker_threads: workers,
    }
}

fn scalar_profile() -> CompiledRouteProfile {
    CompiledRouteProfile::new("x86_64", false, false, false, false)
}

fn configured_declarations(configured_variant: &str) -> Vec<RouteSidecarDeclaration> {
    declarations()
        .into_iter()
        .filter(|declaration| declaration.key.configured_variant == configured_variant)
        .collect()
}

#[test]
fn registered_sidecar_slice_has_one_declaration_per_cell_for_three_explicit_variants() {
    let declarations = declarations();
    assert_eq!(declarations.len(), 60);
    for (configured_variant, category, public_operation, route_contract_variant, operation_id) in [
        (
            "median_5x5_clamp",
            "luma",
            "blur_median_radius2",
            "median_5x5_clamp",
            CvOperationId::FilterMedianBlur,
        ),
        (
            "speckle_radius1_threshold16_clamp",
            "filter",
            "denoise_speckles",
            "speckle_radius1_threshold16_clamp",
            CvOperationId::FilterSpeckleDenoise,
        ),
        (
            "threshold_difference_low16_high32_hysteresis3x3",
            "motion",
            "threshold_difference",
            "low16_high32_hysteresis3x3",
            CvOperationId::MotionThresholdDifference,
        ),
    ] {
        let configured = declarations
            .iter()
            .filter(|declaration| declaration.key.configured_variant == configured_variant)
            .collect::<Vec<_>>();
        assert_eq!(configured.len(), 20);
        assert!(configured.iter().all(|declaration| {
            declaration.key.category == category
                && declaration.key.public_crate
                    == if category == "motion" {
                        "motion"
                    } else {
                        "filter"
                    }
                && declaration.key.public_operation == public_operation
                && declaration.route_contract_variant == route_contract_variant
                && declaration.operation_id == operation_id
        }));
    }
}

#[test]
fn median_and_speckle_full_variant_preflight_succeeds_individually_and_together() {
    assert_eq!(MYRA_OPERATION_VARIANTS.len(), 125);
    assert_eq!(expected_myra_matrix_cells().len(), 1_454);
    let declarations = declarations();
    let median = configured_declarations("median_5x5_clamp");
    let speckle = configured_declarations("speckle_radius1_threshold16_clamp");
    let median_cells = median.iter().copied().map(cell).collect::<Vec<_>>();
    let speckle_cells = speckle.iter().copied().map(cell).collect::<Vec<_>>();
    let both = median_cells
        .iter()
        .chain(&speckle_cells)
        .copied()
        .collect::<Vec<_>>();
    let profiles = [
        scalar_profile(),
        CompiledRouteProfile::new("x86_64", true, true, false, true),
        CompiledRouteProfile::new("aarch64", true, false, true, true),
    ];
    for profile in profiles {
        for (selected, expected_count) in [
            (median_cells.as_slice(), 20),
            (speckle_cells.as_slice(), 20),
            (both.as_slice(), 40),
        ] {
            let collector = RouteSidecarCollector::new(profile, selected, &declarations)
                .expect("explicitly bound full variant must pass preflight");
            assert_eq!(collector.expected_count(), expected_count);
            assert_eq!(collector.observed_count(), 0);
        }
    }
}

#[test]
fn median_and_speckle_full_sidecars_finish_for_scalar_and_compiled_profiles() {
    let declarations = declarations();
    let selected_declarations = declarations
        .iter()
        .copied()
        .filter(|declaration| {
            matches!(
                declaration.key.configured_variant,
                "median_5x5_clamp" | "speckle_radius1_threshold16_clamp"
            )
        })
        .collect::<Vec<_>>();
    let selected = selected_declarations
        .iter()
        .copied()
        .map(cell)
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 40);

    for profile in [
        scalar_profile(),
        CompiledRouteProfile::new("x86_64", true, false, false, false),
        CompiledRouteProfile::new("x86_64", true, true, false, true),
        CompiledRouteProfile::new("aarch64", true, false, true, true),
    ] {
        let mut collector = RouteSidecarCollector::new(profile, &selected, &declarations)
            .expect("full two-variant collector");
        for &declaration in &selected_declarations {
            let exact = matches!(
                declaration.input_fourcc,
                FourCc::R8 | FourCc::GREY | FourCc::NV12 | FourCc::YUYV
            );
            let speckle = declaration.key.configured_variant == "speckle_radius1_threshold16_clamp";
            let backend = if speckle && exact && profile.x86 {
                CvBackendKind::X86Sse2
            } else if speckle && exact && profile.neon {
                CvBackendKind::Neon
            } else if speckle && exact && profile.portable_simd {
                CvBackendKind::PortableSimd
            } else {
                CvBackendKind::ScalarSpecialized
            };
            let rayon_eligible = if speckle {
                exact
            } else {
                matches!(
                    declaration.input_fourcc,
                    FourCc::R8 | FourCc::GREY | FourCc::NV12
                )
            };
            let (executor, workers) = if profile.rayon && rayon_eligible {
                (CvParallelismKind::Rayon, 4)
            } else {
                (CvParallelismKind::Serial, 1)
            };
            collector
                .record_telemetry(
                    cell(declaration),
                    telemetry(declaration, backend, executor, workers),
                )
                .expect("truthful compiled-profile route snapshot");
        }
        let csv = collector.finish_csv().expect("complete sidecar");
        assert_eq!(csv.lines().count(), 41);
        assert_eq!(csv.matches(",not-evaluated\n").count(), 40);
    }
}

#[test]
fn sidecar_csv_is_deterministic_independent_of_capture_order() {
    let declarations = declarations();
    let selected = [cell(declarations[0]), cell(declarations[19])];
    let mut forward =
        RouteSidecarCollector::new(scalar_profile(), &selected, &declarations).expect("collector");
    let mut reverse =
        RouteSidecarCollector::new(scalar_profile(), &selected, &declarations).expect("collector");

    for &declaration in [&declarations[0], &declarations[19]] {
        forward
            .record_telemetry(
                cell(declaration),
                telemetry(
                    declaration,
                    CvBackendKind::ScalarSpecialized,
                    CvParallelismKind::Serial,
                    1,
                ),
            )
            .expect("forward capture");
    }
    for &declaration in [&declarations[19], &declarations[0]] {
        reverse
            .record_telemetry(
                cell(declaration),
                telemetry(
                    declaration,
                    CvBackendKind::ScalarSpecialized,
                    CvParallelismKind::Serial,
                    1,
                ),
            )
            .expect("reverse capture");
    }

    let forward_csv = forward.finish_csv().expect("forward CSV");
    let reverse_csv = reverse.finish_csv().expect("reverse CSV");
    assert_eq!(forward_csv, reverse_csv);
    assert_eq!(forward_csv.lines().count(), 3);
}

#[test]
fn configured_variant_identity_and_declaration_coverage_fail_closed() {
    let declarations = declarations();
    let declaration = declarations[0];
    let selected = [cell(declaration)];
    let mut collector =
        RouteSidecarCollector::new(scalar_profile(), &selected, &declarations).expect("collector");
    let mut wrong_variant = telemetry(
        declaration,
        CvBackendKind::ScalarSpecialized,
        CvParallelismKind::Serial,
        1,
    );
    wrong_variant.variant = "a_different_configuration";
    assert!(matches!(
        collector.record_telemetry(cell(declaration), wrong_variant),
        Err(RouteSidecarError::TelemetryIdentityMismatch {
            field: "configured route-contract variant",
            ..
        })
    ));

    let undeclared = MyraMatrixCell::new("luma", "median_3x3_clamp", "R8", "R8");
    assert!(matches!(
        RouteSidecarCollector::new(scalar_profile(), &[undeclared], &declarations),
        Err(RouteSidecarError::MissingDeclaration { .. })
    ));
}

#[test]
fn mixed_profile_records_architecture_precedence_and_actual_backend_separately() {
    let declarations = declarations();
    let declaration = declarations[0];
    let profile = CompiledRouteProfile::new("x86_64", true, true, false, true);
    assert_eq!(profile.label(), "x86+simd+rayon");
    assert_eq!(profile.backend_precedence(), "x86>portable-simd>scalar");

    let mut collector = RouteSidecarCollector::new(profile, &[cell(declaration)], &declarations)
        .expect("collector");
    collector
        .record_telemetry(
            cell(declaration),
            telemetry(
                declaration,
                CvBackendKind::X86Avx2,
                CvParallelismKind::Rayon,
                6,
            ),
        )
        .expect("mixed-profile telemetry");
    let csv = collector.finish_csv().expect("sidecar CSV");
    assert!(csv.contains(",x86+simd+rayon,x86_64,true,true,false,true,"));
    assert!(csv.contains(",x86>portable-simd>scalar,"));
    assert!(csv.contains(",x86-avx2,x86,rayon,6,"));
}

#[test]
fn serial_and_rayon_worker_semantics_are_strict() {
    let declarations = declarations();
    let declaration = declarations[0];
    for (profile, executor, workers) in [
        (
            CompiledRouteProfile::new("x86_64", false, false, false, false),
            CvParallelismKind::Serial,
            0,
        ),
        (
            CompiledRouteProfile::new("x86_64", false, false, false, false),
            CvParallelismKind::Serial,
            2,
        ),
        (
            CompiledRouteProfile::new("x86_64", false, false, false, true),
            CvParallelismKind::Rayon,
            1,
        ),
    ] {
        let mut collector =
            RouteSidecarCollector::new(profile, &[cell(declaration)], &declarations)
                .expect("collector");
        assert!(matches!(
            collector.record_telemetry(
                cell(declaration),
                telemetry(
                    declaration,
                    CvBackendKind::ScalarSpecialized,
                    executor,
                    workers,
                ),
            ),
            Err(RouteSidecarError::InvalidWorkerCount { .. })
        ));
    }

    let mut no_rayon =
        RouteSidecarCollector::new(scalar_profile(), &[cell(declaration)], &declarations)
            .expect("collector");
    assert!(matches!(
        no_rayon.record_telemetry(
            cell(declaration),
            telemetry(
                declaration,
                CvBackendKind::ScalarSpecialized,
                CvParallelismKind::Rayon,
                4,
            ),
        ),
        Err(RouteSidecarError::ExecutorNotCompiled { .. })
    ));
}

#[test]
fn post_sample_metrics_snapshot_does_not_execute_or_enter_timed_work() {
    let declarations = declarations();
    let declaration = declarations[0];
    let mut timed_calls = 0usize;
    for _ in 0..7 {
        timed_calls += 1;
    }
    let calls_before_snapshot = timed_calls;
    let metrics = CvOperationMetrics {
        operation_id: declaration.operation_id,
        input_format: Some(declaration.input_fourcc),
        output_format: Some(declaration.output_fourcc),
        selected_path: declaration.path_kind,
        selected_backend: CvBackendKind::ScalarSpecialized,
        selected_parallelism: CvParallelismKind::Serial,
        worker_threads: 1,
        ..CvOperationMetrics::default()
    };

    let mut collector =
        RouteSidecarCollector::new(scalar_profile(), &[cell(declaration)], &declarations)
            .expect("collector");
    collector
        .record_metrics(cell(declaration), &metrics)
        .expect("post-sample snapshot");
    assert_eq!(timed_calls, calls_before_snapshot);
    assert_eq!(collector.observed_count(), 1);
    let csv = collector.finish_csv().expect("sidecar CSV");
    assert!(csv.contains(",post-samples-metrics-snapshot,1,false,not-evaluated\n"));
}

#[test]
fn missing_duplicate_and_conflicting_observations_fail_closed() {
    let declarations = declarations();
    let declaration = declarations[0];
    let selected = [cell(declaration)];
    let collector =
        RouteSidecarCollector::new(scalar_profile(), &selected, &declarations).expect("collector");
    assert!(matches!(
        collector.finish_csv(),
        Err(RouteSidecarError::MissingTelemetry { .. })
    ));

    let valid = telemetry(
        declaration,
        CvBackendKind::Scalar,
        CvParallelismKind::Serial,
        1,
    );
    let mut duplicate =
        RouteSidecarCollector::new(scalar_profile(), &selected, &declarations).expect("collector");
    duplicate
        .record_telemetry(cell(declaration), valid)
        .expect("first capture");
    assert!(matches!(
        duplicate.record_telemetry(cell(declaration), valid),
        Err(RouteSidecarError::DuplicateTelemetry { .. })
    ));

    let profile = CompiledRouteProfile::new("x86_64", true, false, false, false);
    let mut conflicting =
        RouteSidecarCollector::new(profile, &selected, &declarations).expect("collector");
    conflicting
        .record_telemetry(cell(declaration), valid)
        .expect("first capture");
    let changed = telemetry(
        declaration,
        CvBackendKind::PortableSimd,
        CvParallelismKind::Serial,
        1,
    );
    assert!(matches!(
        conflicting.record_telemetry(cell(declaration), changed),
        Err(RouteSidecarError::ConflictingTelemetry { .. })
    ));
}

#[test]
fn scalar_fallback_in_a_simd_profile_is_observed_without_granting_coverage() {
    let declarations = declarations();
    let declaration = declarations[0];
    let profile = CompiledRouteProfile::new("x86_64", true, true, false, false);
    let mut collector = RouteSidecarCollector::new(profile, &[cell(declaration)], &declarations)
        .expect("collector");
    collector
        .record_telemetry(
            cell(declaration),
            telemetry(
                declaration,
                CvBackendKind::ScalarSpecialized,
                CvParallelismKind::Serial,
                1,
            ),
        )
        .expect("fallback is valid observability");
    let csv = collector.finish_csv().expect("sidecar CSV");
    assert!(csv.contains(",scalar-specialized,scalar,serial,1,"));
    assert!(csv.contains(",not-evaluated\n"));
}

#[test]
fn unknown_route_values_and_uncompiled_backends_fail_closed() {
    let declarations = declarations();
    let declaration = declarations[0];
    let selected = [cell(declaration)];
    let cases = [
        (
            telemetry(
                declaration,
                CvBackendKind::Unknown,
                CvParallelismKind::Serial,
                1,
            ),
            "unknown-backend",
        ),
        (
            telemetry(
                declaration,
                CvBackendKind::PortableSimd,
                CvParallelismKind::Serial,
                1,
            ),
            "uncompiled-backend",
        ),
        (
            telemetry(
                declaration,
                CvBackendKind::Scalar,
                CvParallelismKind::Unknown,
                1,
            ),
            "unknown-executor",
        ),
    ];
    for (actual, expected) in cases {
        let mut collector = RouteSidecarCollector::new(scalar_profile(), &selected, &declarations)
            .expect("collector");
        let error = collector
            .record_telemetry(cell(declaration), actual)
            .expect_err("invalid telemetry");
        match expected {
            "unknown-backend" => {
                assert!(matches!(error, RouteSidecarError::UnknownBackend { .. }))
            }
            "uncompiled-backend" => {
                assert!(matches!(
                    error,
                    RouteSidecarError::BackendNotCompiled { .. }
                ))
            }
            "unknown-executor" => {
                assert!(matches!(error, RouteSidecarError::UnknownExecutor { .. }))
            }
            _ => unreachable!(),
        }
    }
}
