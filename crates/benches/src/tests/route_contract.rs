use super::*;
use eidos_core::{
    CvBackendKind, CvOperationId, CvOperationMetrics, CvParallelismKind, CvPathKind, FourCc,
};
use eidos_filter::{MedianBlur, SpeckleDenoise};
use eidos_motion::ThresholdDifference;
use std::collections::{BTreeMap, BTreeSet};

fn contract(
    operation: &'static str,
    backend: SupportBackendAxis,
    backend_status: SupportRouteStatus,
    executor: SupportExecutorAxis,
    executor_status: SupportRouteStatus,
) -> SupportRouteContract {
    SupportRouteContract {
        crate_name: "mask",
        operation,
        variant: "default",
        operation_id: CvOperationId::MaskThresholdLuma,
        input_format: FourCc::R8,
        output_format: FourCc::R8,
        path_kind: CvPathKind::Native,
        backend,
        backend_status,
        executor,
        executor_status,
    }
}

fn telemetry(
    backend: CvBackendKind,
    executor: CvParallelismKind,
    worker_threads: u16,
) -> SupportRouteTelemetry {
    SupportRouteTelemetry {
        variant: "default",
        operation_id: CvOperationId::MaskThresholdLuma,
        input_format: Some(FourCc::R8),
        output_format: Some(FourCc::R8),
        selected_path: CvPathKind::Native,
        selected_backend: backend,
        selected_executor: executor,
        worker_threads,
    }
}

#[test]
fn route_axes_collapse_runtime_variants_without_losing_raw_telemetry() {
    assert_eq!(
        SupportBackendAxis::from_selected_backend(CvBackendKind::ScalarSpecialized),
        Some(SupportBackendAxis::Scalar)
    );
    assert_eq!(
        SupportBackendAxis::from_selected_backend(CvBackendKind::X86Sse2),
        Some(SupportBackendAxis::X86)
    );
    assert_eq!(
        SupportBackendAxis::from_selected_backend(CvBackendKind::X86Avx2),
        Some(SupportBackendAxis::X86)
    );
    assert_eq!(
        SupportBackendAxis::from_selected_backend(CvBackendKind::PortableSimd),
        Some(SupportBackendAxis::PortableSimd)
    );
    assert_eq!(
        SupportBackendAxis::from_selected_backend(CvBackendKind::Neon),
        Some(SupportBackendAxis::Neon)
    );
    assert_eq!(
        SupportBackendAxis::from_selected_backend(CvBackendKind::Unknown),
        None
    );
    assert_eq!(
        SupportExecutorAxis::from_selected_parallelism(CvParallelismKind::Rayon),
        Some(SupportExecutorAxis::Rayon)
    );
}

#[test]
fn required_route_gate_accepts_only_the_selected_profile() {
    let expected = contract(
        "threshold",
        SupportBackendAxis::X86,
        SupportRouteStatus::Required,
        SupportExecutorAxis::Rayon,
        SupportRouteStatus::Required,
    );
    let actual = telemetry(CvBackendKind::X86Avx2, CvParallelismKind::Rayon, 8);
    let validation =
        validate_support_route(&expected, Some(&actual), SupportRouteAvailability::all())
            .expect("valid contract");

    assert_eq!(validation.identity_gate, SupportRouteIdentityGate::Matched);
    assert_eq!(validation.backend_gate, SupportRouteAxisGate::Matched);
    assert_eq!(validation.executor_gate, SupportRouteAxisGate::Matched);
    assert!(validation.accepted());
    assert!(validation.backend_covered());
    assert!(validation.executor_covered());

    let scalar = telemetry(CvBackendKind::Scalar, CvParallelismKind::Serial, 1);
    let validation =
        validate_support_route(&expected, Some(&scalar), SupportRouteAvailability::all())
            .expect("valid contract");
    assert_eq!(
        validation.backend_gate,
        SupportRouteAxisGate::RequiredRouteMissed
    );
    assert_eq!(
        validation.executor_gate,
        SupportRouteAxisGate::RequiredRouteMissed
    );
    assert!(!validation.accepted());
}

#[test]
fn explicit_exclusions_require_reasons_and_never_count_as_coverage() {
    let excluded = contract(
        "threshold",
        SupportBackendAxis::Neon,
        SupportRouteStatus::Unsupported {
            reason: "kernel has no NEON implementation",
        },
        SupportExecutorAxis::Rayon,
        SupportRouteStatus::Inapplicable {
            reason: "single-row fixture",
        },
    );
    let validation = validate_support_route(&excluded, None, SupportRouteAvailability::none())
        .expect("reasoned exclusions are valid");

    assert_eq!(
        validation.identity_gate,
        SupportRouteIdentityGate::NotRequired
    );
    assert_eq!(
        validation.backend_gate,
        SupportRouteAxisGate::DeclaredUnsupported
    );
    assert_eq!(
        validation.executor_gate,
        SupportRouteAxisGate::DeclaredInapplicable
    );
    assert!(validation.accepted());
    assert!(!validation.backend_covered());
    assert!(!validation.executor_covered());

    let invalid = contract(
        "threshold",
        SupportBackendAxis::Neon,
        SupportRouteStatus::Unsupported { reason: "  " },
        SupportExecutorAxis::Serial,
        SupportRouteStatus::Required,
    );
    assert!(matches!(
        validate_support_route_manifest(&[invalid]),
        Err(SupportRouteContractError::MissingReason {
            axis: SupportRouteContractAxis::Backend,
            ..
        })
    ));
}

#[test]
fn strict_gate_rejects_unknown_unavailable_and_invalid_worker_telemetry() {
    let expected = contract(
        "threshold",
        SupportBackendAxis::PortableSimd,
        SupportRouteStatus::Required,
        SupportExecutorAxis::Rayon,
        SupportRouteStatus::Required,
    );

    let unknown = telemetry(CvBackendKind::Unknown, CvParallelismKind::Unknown, 0);
    let validation =
        validate_support_route(&expected, Some(&unknown), SupportRouteAvailability::all())
            .expect("valid contract");
    assert_eq!(validation.backend_gate, SupportRouteAxisGate::Unreported);
    assert_eq!(validation.executor_gate, SupportRouteAxisGate::Unreported);
    assert!(!validation.accepted());

    let reported = telemetry(CvBackendKind::PortableSimd, CvParallelismKind::Rayon, 0);
    let validation =
        validate_support_route(&expected, Some(&reported), SupportRouteAvailability::all())
            .expect("valid contract");
    assert_eq!(
        validation.executor_gate,
        SupportRouteAxisGate::InvalidWorkerCount
    );

    let availability = SupportRouteAvailability {
        portable_simd: false,
        rayon: false,
        ..SupportRouteAvailability::all()
    };
    let reported = telemetry(CvBackendKind::PortableSimd, CvParallelismKind::Rayon, 4);
    let validation =
        validate_support_route(&expected, Some(&reported), availability).expect("valid contract");
    assert_eq!(validation.backend_gate, SupportRouteAxisGate::Unavailable);
    assert_eq!(validation.executor_gate, SupportRouteAxisGate::Unavailable);

    let serial_contract = contract(
        "threshold",
        SupportBackendAxis::Scalar,
        SupportRouteStatus::Required,
        SupportExecutorAxis::Serial,
        SupportRouteStatus::Required,
    );
    let serial_with_two_workers = telemetry(CvBackendKind::Scalar, CvParallelismKind::Serial, 2);
    let validation = validate_support_route(
        &serial_contract,
        Some(&serial_with_two_workers),
        SupportRouteAvailability::all(),
    )
    .expect("valid contract");
    assert_eq!(
        validation.executor_gate,
        SupportRouteAxisGate::InvalidWorkerCount
    );

    let rayon_with_one_worker = telemetry(CvBackendKind::PortableSimd, CvParallelismKind::Rayon, 1);
    let validation = validate_support_route(
        &expected,
        Some(&rayon_with_one_worker),
        SupportRouteAvailability::all(),
    )
    .expect("valid contract");
    assert_eq!(
        validation.executor_gate,
        SupportRouteAxisGate::InvalidWorkerCount
    );
}

#[test]
fn identity_mismatch_prevents_axis_credit() {
    let expected = contract(
        "threshold",
        SupportBackendAxis::Scalar,
        SupportRouteStatus::Required,
        SupportExecutorAxis::Serial,
        SupportRouteStatus::Required,
    );
    let mut actual = telemetry(CvBackendKind::Scalar, CvParallelismKind::Serial, 1);
    actual.output_format = Some(FourCc::GREY);

    let validation =
        validate_support_route(&expected, Some(&actual), SupportRouteAvailability::all())
            .expect("valid contract");
    assert_eq!(
        validation.identity_gate,
        SupportRouteIdentityGate::Mismatched
    );
    assert_eq!(validation.backend_gate, SupportRouteAxisGate::NotEvaluated);
    assert_eq!(validation.executor_gate, SupportRouteAxisGate::NotEvaluated);
    assert!(!validation.accepted());

    let mut wrong_variant = telemetry(CvBackendKind::Scalar, CvParallelismKind::Serial, 1);
    wrong_variant.variant = "different-configuration";
    let validation = validate_support_route(
        &expected,
        Some(&wrong_variant),
        SupportRouteAvailability::all(),
    )
    .expect("valid contract");
    assert_eq!(
        validation.identity_gate,
        SupportRouteIdentityGate::Mismatched
    );
    assert!(!validation.accepted());
}

#[test]
fn metrics_conversion_preserves_dispatch_evidence() {
    let metrics = CvOperationMetrics {
        operation_id: CvOperationId::MaskThresholdLuma,
        input_format: Some(FourCc::R8),
        output_format: Some(FourCc::GREY),
        selected_path: CvPathKind::Converted,
        selected_backend: CvBackendKind::X86Ssse3,
        selected_parallelism: CvParallelismKind::Rayon,
        worker_threads: 6,
        ..CvOperationMetrics::default()
    };
    let telemetry = SupportRouteTelemetry::from_metrics(&metrics, "configured");

    assert_eq!(telemetry.variant, "configured");
    assert_eq!(telemetry.operation_id, metrics.operation_id);
    assert_eq!(telemetry.input_format, metrics.input_format);
    assert_eq!(telemetry.output_format, metrics.output_format);
    assert_eq!(telemetry.selected_path, metrics.selected_path);
    assert_eq!(telemetry.selected_backend, metrics.selected_backend);
    assert_eq!(telemetry.selected_executor, metrics.selected_parallelism);
    assert_eq!(telemetry.worker_threads, metrics.worker_threads);
}

#[test]
fn manifests_are_sorted_escaped_and_reject_duplicate_profiles() {
    let alpha = contract(
        "alpha",
        SupportBackendAxis::Scalar,
        SupportRouteStatus::Required,
        SupportExecutorAxis::Serial,
        SupportRouteStatus::Required,
    );
    let zeta = contract(
        "zeta",
        SupportBackendAxis::Neon,
        SupportRouteStatus::Unsupported {
            reason: "not wired, pending parity",
        },
        SupportExecutorAxis::Rayon,
        SupportRouteStatus::Inapplicable {
            reason: "tiny \"control\" case",
        },
    );

    let forward = support_route_manifest_csv(&[alpha, zeta]).expect("manifest");
    let reverse = support_route_manifest_csv(&[zeta, alpha]).expect("manifest");
    assert_eq!(forward, reverse);
    assert!(
        forward
            .lines()
            .nth(1)
            .expect("first data row")
            .starts_with("mask,alpha,")
    );
    assert!(forward.contains("\"not wired, pending parity\""));
    assert!(forward.contains("\"tiny \"\"control\"\" case\""));

    assert!(matches!(
        validate_support_route_manifest(&[alpha, alpha]),
        Err(SupportRouteContractError::DuplicateRoute {
            first_index: 0,
            duplicate_index: 1
        })
    ));

    let mut inconsistent_backend = alpha;
    inconsistent_backend.executor = SupportExecutorAxis::Rayon;
    inconsistent_backend.backend_status = SupportRouteStatus::Unsupported {
        reason: "conflicting backend declaration",
    };
    assert!(matches!(
        validate_support_route_manifest(&[alpha, inconsistent_backend]),
        Err(SupportRouteContractError::InconsistentAxisDeclaration {
            axis: SupportRouteContractAxis::Backend,
            ..
        })
    ));

    let mut inconsistent_executor = alpha;
    inconsistent_executor.backend = SupportBackendAxis::X86;
    inconsistent_executor.executor_status = SupportRouteStatus::Unsupported {
        reason: "conflicting executor declaration",
    };
    assert!(matches!(
        validate_support_route_manifest(&[alpha, inconsistent_executor]),
        Err(SupportRouteContractError::InconsistentAxisDeclaration {
            axis: SupportRouteContractAxis::Executor,
            ..
        })
    ));
}

#[test]
fn validation_csv_contains_expected_and_actual_route_axes() {
    let expected = contract(
        "threshold",
        SupportBackendAxis::X86,
        SupportRouteStatus::Required,
        SupportExecutorAxis::Rayon,
        SupportRouteStatus::Required,
    );
    let actual = telemetry(CvBackendKind::X86Avx2, CvParallelismKind::Rayon, 12);
    let validation =
        validate_support_route(&expected, Some(&actual), SupportRouteAvailability::all())
            .expect("validation");
    let csv = support_route_validations_csv(&[validation]).expect("validation CSV");

    assert!(csv.starts_with("crate,operation,variant,operation_id,"));
    assert!(csv.contains(",x86,required,,rayon,required,"));
    assert!(csv.contains(",x86-avx2,x86,rayon,rayon,12,"));
    assert!(csv.ends_with(",matched,matched,matched,true,true,true\n"));
}

#[test]
fn threshold_difference_contract_exactly_expands_all_declared_paths_and_profiles() {
    let contracts = threshold_difference_route_contracts();
    validate_support_route_manifest(&contracts).expect("valid ThresholdDifference manifest");

    let declared = ThresholdDifference::supported_paths()
        .iter()
        .map(|path| {
            (
                path.operation_id as u16,
                path.input_format.to_u32(),
                path.output_format.to_u32(),
                path.path_kind as u8,
            )
        })
        .collect::<BTreeSet<_>>();
    let contracted = contracts
        .iter()
        .map(|contract| {
            (
                contract.operation_id as u16,
                contract.input_format.to_u32(),
                contract.output_format.to_u32(),
                contract.path_kind as u8,
            )
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(declared.len(), 20);
    assert_eq!(contracted, declared);
    assert_eq!(contracts.len(), 20 * 6 * 2);

    let unique_rows = contracts
        .iter()
        .map(|contract| {
            (
                contract.operation_id as u16,
                contract.input_format.to_u32(),
                contract.output_format.to_u32(),
                contract.path_kind as u8,
                contract.backend as u8,
                contract.executor as u8,
            )
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(unique_rows.len(), 240);

    for declaration in ThresholdDifference::supported_paths() {
        let profiles = contracts
            .iter()
            .filter(|contract| {
                contract.operation_id == declaration.operation_id
                    && contract.input_format == declaration.input_format
                    && contract.output_format == declaration.output_format
                    && contract.path_kind == declaration.path_kind
            })
            .map(|contract| (contract.backend as u8, contract.executor as u8))
            .collect::<BTreeSet<_>>();
        assert_eq!(profiles.len(), 12);
    }
}

#[test]
fn median_5x5_and_speckle_contracts_exactly_expand_declared_format_paths() {
    for (contracts, declared, operation, variant, operation_id) in [
        (
            median_5x5_route_contracts(),
            MedianBlur::supported_paths(),
            "blur_median_radius2",
            MEDIAN_5X5_ROUTE_VARIANT,
            CvOperationId::FilterMedianBlur,
        ),
        (
            speckle_radius1_route_contracts(),
            SpeckleDenoise::supported_paths(),
            "denoise_speckles",
            SPECKLE_RADIUS1_ROUTE_VARIANT,
            CvOperationId::FilterSpeckleDenoise,
        ),
    ] {
        validate_support_route_manifest(&contracts).expect("valid filter route manifest");
        assert_eq!(declared.len(), 20);
        assert_eq!(contracts.len(), 240);
        assert!(contracts.iter().all(|contract| {
            contract.crate_name == "filter"
                && contract.operation == operation
                && contract.variant == variant
                && contract.operation_id == operation_id
        }));

        let declared_paths = declared
            .iter()
            .map(|path| {
                (
                    path.operation_id as u16,
                    path.input_format.to_u32(),
                    path.output_format.to_u32(),
                    path.path_kind as u8,
                )
            })
            .collect::<BTreeSet<_>>();
        let contracted_paths = contracts
            .iter()
            .map(|contract| {
                (
                    contract.operation_id as u16,
                    contract.input_format.to_u32(),
                    contract.output_format.to_u32(),
                    contract.path_kind as u8,
                )
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(contracted_paths, declared_paths);
        assert_eq!(
            contracts
                .iter()
                .map(|contract| {
                    (
                        contract.input_format.to_u32(),
                        contract.output_format.to_u32(),
                        contract.backend as u8,
                        contract.executor as u8,
                    )
                })
                .collect::<BTreeSet<_>>()
                .len(),
            240
        );
    }
}

#[test]
fn median_5x5_keeps_every_applicable_backend_and_executor_as_owed_work() {
    let contracts = median_5x5_route_contracts();
    assert_eq!(contracts.len(), 240);
    assert!(contracts.iter().all(|contract| {
        contract.backend_status == SupportRouteStatus::Required
            && contract.executor_status == SupportRouteStatus::Required
    }));
}

#[test]
fn speckle_keeps_packed_backends_and_executors_as_owed_work() {
    let contracts = speckle_radius1_route_contracts();
    assert_eq!(contracts.len(), 240);
    assert!(contracts.iter().all(|contract| {
        contract.backend_status == SupportRouteStatus::Required
            && contract.executor_status == SupportRouteStatus::Required
    }));
}

#[test]
fn threshold_difference_contract_statuses_match_current_runtime_dispatch_truth() {
    let contracts = threshold_difference_route_contracts();

    let required_profiles = contracts
        .iter()
        .filter(|contract| {
            contract.backend == SupportBackendAxis::Scalar
                && contract.backend_status == SupportRouteStatus::Required
                && contract.executor == SupportExecutorAxis::Serial
                && contract.executor_status == SupportRouteStatus::Required
        })
        .count();
    assert_eq!(required_profiles, 20);

    let backend_counts = contracts.iter().fold(
        BTreeMap::<(SupportBackendAxis, &'static str), usize>::new(),
        |mut counts, contract| {
            *counts
                .entry((contract.backend, contract.backend_status.label()))
                .or_default() += 1;
            counts
        },
    );
    assert_eq!(
        backend_counts,
        BTreeMap::from([
            ((SupportBackendAxis::Scalar, "required"), 40),
            ((SupportBackendAxis::PortableSimd, "unsupported"), 40),
            ((SupportBackendAxis::X86, "unsupported"), 40),
            ((SupportBackendAxis::Neon, "unsupported"), 40),
            ((SupportBackendAxis::Rvv, "unsupported"), 40),
            ((SupportBackendAxis::NeonArmv7, "unsupported"), 40),
        ])
    );

    let executor_counts = contracts.iter().fold(
        BTreeMap::<(SupportExecutorAxis, &'static str), usize>::new(),
        |mut counts, contract| {
            *counts
                .entry((contract.executor, contract.executor_status.label()))
                .or_default() += 1;
            counts
        },
    );
    assert_eq!(
        executor_counts,
        BTreeMap::from([
            ((SupportExecutorAxis::Serial, "required"), 120),
            ((SupportExecutorAxis::Rayon, "unsupported"), 120),
        ])
    );

    for contract in contracts {
        if contract.backend_status == SupportRouteStatus::Required {
            assert_eq!(contract.backend, SupportBackendAxis::Scalar);
            assert_eq!(contract.backend_status.reason(), None);
        } else {
            assert!(
                contract
                    .backend_status
                    .reason()
                    .is_some_and(|reason| !reason.trim().is_empty())
            );
        }

        if contract.executor_status == SupportRouteStatus::Required {
            assert_eq!(contract.executor, SupportExecutorAxis::Serial);
            assert_eq!(contract.executor_status.reason(), None);
        } else {
            assert!(
                contract
                    .executor_status
                    .reason()
                    .is_some_and(|reason| !reason.trim().is_empty())
            );
        }
    }
}

#[test]
fn threshold_difference_manifest_is_deterministic_and_valid_csv() {
    let contracts = threshold_difference_route_contracts();
    let mut reversed = contracts.clone();
    reversed.reverse();

    let manifest = support_route_manifest_csv(&contracts).expect("manifest CSV");
    let reversed_manifest = support_route_manifest_csv(&reversed).expect("reversed manifest CSV");
    assert_eq!(manifest, reversed_manifest);
    assert_eq!(manifest.lines().count(), 241);

    let mut reader = csv::Reader::from_reader(manifest.as_bytes());
    let headers = reader.headers().expect("CSV headers").clone();
    assert_eq!(headers.len(), 13);
    let records = reader
        .records()
        .collect::<Result<Vec<_>, _>>()
        .expect("parse route manifest");
    assert_eq!(records.len(), 240);
    assert!(records.iter().all(|record| record.len() == headers.len()));
}

#[test]
fn registered_route_contracts_are_exactly_the_three_explicitly_migrated_variants() {
    let registered = registered_support_route_contracts().expect("registered route contracts");
    let identities = registered
        .iter()
        .map(|contract| {
            (
                contract.crate_name,
                contract.operation,
                contract.variant,
                contract.operation_id as u16,
            )
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        identities,
        BTreeSet::from([
            (
                "filter",
                "blur_median_radius2",
                MEDIAN_5X5_ROUTE_VARIANT,
                CvOperationId::FilterMedianBlur as u16,
            ),
            (
                "filter",
                "denoise_speckles",
                SPECKLE_RADIUS1_ROUTE_VARIANT,
                CvOperationId::FilterSpeckleDenoise as u16,
            ),
            (
                "motion",
                "threshold_difference",
                THRESHOLD_DIFFERENCE_ROUTE_VARIANT,
                CvOperationId::MotionThresholdDifference as u16,
            ),
        ])
    );
    assert_eq!(registered.len(), 720);

    let summary = support_route_contract_summary(&registered).expect("route summary");
    assert_eq!(
        summary,
        SupportRouteContractSummary {
            public_operations: 3,
            configured_variants: 3,
            format_paths: 60,
            combined_profiles: 720,
            fully_required_profiles: 500,
            backend_routes: 360,
            backend_required: 260,
            backend_unsupported: 100,
            backend_inapplicable: 0,
            executor_routes: 120,
            executor_required: 100,
            executor_unsupported: 20,
            executor_inapplicable: 0,
        }
    );
    assert_eq!(
        support_route_contract_summary_csv(&registered).expect("summary CSV"),
        concat!(
            "public_operations,configured_variants,format_paths,combined_profiles,",
            "fully_required_profiles,backend_routes,backend_required,backend_unsupported,",
            "backend_inapplicable,executor_routes,executor_required,executor_unsupported,",
            "executor_inapplicable\n",
            "3,3,60,720,500,360,260,100,0,120,100,20,0\n"
        )
    );
}

#[test]
fn threshold_difference_metrics_validate_all_profiles_without_crediting_exclusions() {
    let metrics = CvOperationMetrics {
        operation_id: CvOperationId::MotionThresholdDifference,
        input_format: Some(FourCc::YUYV),
        output_format: Some(FourCc::GREY),
        selected_path: CvPathKind::DerivedLuma,
        selected_backend: CvBackendKind::ScalarSpecialized,
        selected_parallelism: CvParallelismKind::Serial,
        worker_threads: 1,
        ..CvOperationMetrics::default()
    };
    let validations = threshold_difference_route_validations_from_metrics(
        &metrics,
        SupportRouteAvailability::all(),
    )
    .expect("validations");

    assert_eq!(validations.len(), 12);
    assert!(validations.iter().all(|validation| validation.accepted()));
    assert_eq!(
        validations
            .iter()
            .filter(|validation| validation.backend_covered())
            .count(),
        2
    );
    assert_eq!(
        validations
            .iter()
            .filter(|validation| validation.executor_covered())
            .count(),
        6
    );
    assert_eq!(
        validations
            .iter()
            .filter(|validation| {
                !validation.contract.backend_status.is_required() && validation.backend_covered()
            })
            .count(),
        0
    );
    assert_eq!(
        validations
            .iter()
            .filter(|validation| {
                !validation.contract.executor_status.is_required() && validation.executor_covered()
            })
            .count(),
        0
    );

    let covered_backends = validations
        .iter()
        .filter(|validation| validation.backend_covered())
        .map(|validation| validation.contract.backend)
        .collect::<BTreeSet<_>>();
    let covered_executors = validations
        .iter()
        .filter(|validation| validation.executor_covered())
        .map(|validation| validation.contract.executor)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        covered_backends,
        BTreeSet::from([SupportBackendAxis::Scalar])
    );
    assert_eq!(
        covered_executors,
        BTreeSet::from([SupportExecutorAxis::Serial])
    );

    let csv = support_route_validations_csv(&validations).expect("validation CSV");
    let mut reader = csv::Reader::from_reader(csv.as_bytes());
    let headers = reader.headers().expect("validation CSV headers").clone();
    let records = reader
        .records()
        .collect::<Result<Vec<_>, _>>()
        .expect("parse validation CSV");
    assert_eq!(records.len(), 12);
    assert!(records.iter().all(|record| record.len() == headers.len()));
}

#[test]
fn threshold_difference_metrics_reject_undeclared_identity() {
    let metrics = CvOperationMetrics {
        operation_id: CvOperationId::MotionThresholdDifference,
        input_format: Some(FourCc::YUYV),
        output_format: Some(FourCc::BGRA),
        selected_path: CvPathKind::DerivedLuma,
        selected_backend: CvBackendKind::ScalarSpecialized,
        selected_parallelism: CvParallelismKind::Serial,
        worker_threads: 1,
        ..CvOperationMetrics::default()
    };

    assert!(matches!(
        threshold_difference_route_validations_from_metrics(
            &metrics,
            SupportRouteAvailability::all()
        ),
        Err(SupportRouteContractError::UndeclaredTelemetryIdentity { .. })
    ));
}
