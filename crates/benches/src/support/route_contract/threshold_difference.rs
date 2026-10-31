use super::*;
use eidos_motion::ThresholdDifference;

const PORTABLE_SIMD_UNSUPPORTED: &str = "ThresholdDifference has no portable-SIMD dispatch route";
const X86_UNSUPPORTED: &str = "ThresholdDifference has no x86-specific dispatch route";
const NEON_UNSUPPORTED: &str = "ThresholdDifference has no NEON-specific dispatch route";
const RVV_UNSUPPORTED: &str = "ThresholdDifference has no RVV-specific dispatch route";
const NEON_ARMV7_UNSUPPORTED: &str =
    "ThresholdDifference has no armv7 NEON-specific dispatch route";
const RAYON_UNSUPPORTED: &str =
    "ThresholdDifference currently executes serially and does not dispatch through Rayon";
pub const THRESHOLD_DIFFERENCE_ROUTE_VARIANT: &str = "low16_high32_hysteresis3x3";

/// Exact backend/executor contract for every declared ThresholdDifference path.
///
/// The format and path axes come directly from the operation declaration. The
/// backend and executor declarations describe runtime dispatch truth, not merely
/// which crate features happen to compile.
pub fn threshold_difference_route_contracts() -> Vec<SupportRouteContract> {
    let paths = ThresholdDifference::supported_paths();
    let mut contracts = Vec::with_capacity(
        paths.len() * SupportBackendAxis::ALL.len() * SupportExecutorAxis::ALL.len(),
    );

    for path in paths {
        for backend in SupportBackendAxis::ALL {
            for executor in SupportExecutorAxis::ALL {
                contracts.push(SupportRouteContract {
                    crate_name: "motion",
                    operation: "threshold_difference",
                    variant: THRESHOLD_DIFFERENCE_ROUTE_VARIANT,
                    operation_id: path.operation_id,
                    input_format: path.input_format,
                    output_format: path.output_format,
                    path_kind: path.path_kind,
                    backend,
                    backend_status: threshold_difference_backend_status(backend),
                    executor,
                    executor_status: threshold_difference_executor_status(executor),
                });
            }
        }
    }

    contracts
}

/// Validates one ThresholdDifference metrics sample against all eight
/// backend/executor profiles for its declared format path.
///
/// An undeclared telemetry identity fails closed rather than producing an
/// empty report that an aggregate could accidentally count as complete.
pub fn threshold_difference_route_validations_from_metrics(
    metrics: &CvOperationMetrics,
    availability: SupportRouteAvailability,
) -> Result<Vec<SupportRouteValidation>, SupportRouteContractError> {
    let contracts = threshold_difference_route_contracts();
    validate_support_route_manifest(&contracts)?;

    let telemetry =
        SupportRouteTelemetry::from_metrics(metrics, THRESHOLD_DIFFERENCE_ROUTE_VARIANT);
    let matching = contracts
        .iter()
        .filter(|contract| {
            contract.operation_id == telemetry.operation_id
                && Some(contract.input_format) == telemetry.input_format
                && Some(contract.output_format) == telemetry.output_format
                && contract.path_kind == telemetry.selected_path
        })
        .collect::<Vec<_>>();
    if matching.is_empty() {
        return Err(SupportRouteContractError::UndeclaredTelemetryIdentity {
            variant: telemetry.variant,
            operation_id: telemetry.operation_id,
            input_format: telemetry.input_format,
            output_format: telemetry.output_format,
            path_kind: telemetry.selected_path,
        });
    }
    matching
        .into_iter()
        .map(|contract| validate_support_route(contract, Some(&telemetry), availability))
        .collect()
}

const fn threshold_difference_backend_status(backend: SupportBackendAxis) -> SupportRouteStatus {
    match backend {
        SupportBackendAxis::Scalar => SupportRouteStatus::Required,
        SupportBackendAxis::PortableSimd => SupportRouteStatus::Unsupported {
            reason: PORTABLE_SIMD_UNSUPPORTED,
        },
        SupportBackendAxis::X86 => SupportRouteStatus::Unsupported {
            reason: X86_UNSUPPORTED,
        },
        SupportBackendAxis::Neon => SupportRouteStatus::Unsupported {
            reason: NEON_UNSUPPORTED,
        },
        SupportBackendAxis::Rvv => SupportRouteStatus::Unsupported {
            reason: RVV_UNSUPPORTED,
        },
        SupportBackendAxis::NeonArmv7 => SupportRouteStatus::Unsupported {
            reason: NEON_ARMV7_UNSUPPORTED,
        },
    }
}

const fn threshold_difference_executor_status(executor: SupportExecutorAxis) -> SupportRouteStatus {
    match executor {
        SupportExecutorAxis::Serial => SupportRouteStatus::Required,
        SupportExecutorAxis::Rayon => SupportRouteStatus::Unsupported {
            reason: RAYON_UNSUPPORTED,
        },
    }
}
