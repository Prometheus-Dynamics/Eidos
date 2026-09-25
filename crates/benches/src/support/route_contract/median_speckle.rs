use super::*;
use eidos_filter::{MedianBlur, SpeckleDenoise};

pub const MEDIAN_5X5_ROUTE_VARIANT: &str = "median_5x5_clamp";
pub const SPECKLE_RADIUS1_ROUTE_VARIANT: &str = "speckle_radius1_threshold16_clamp";

/// Complete route contract for the configured 5x5 clamp median variant.
///
/// This is intentionally distinct from the public `blur_median` family:
/// radius 2 has different scalar and executor routing from radius 1. Every
/// applicable backend/executor axis remains a required obligation: a missing
/// implementation must fail future expected-vs-actual sealing instead of
/// disappearing behind an `Unsupported` exclusion.
pub fn median_5x5_route_contracts() -> Vec<SupportRouteContract> {
    expand_luma_filter_contracts(
        "blur_median_radius2",
        MEDIAN_5X5_ROUTE_VARIANT,
        MedianBlur::supported_paths(),
        required_backend,
        required_executor,
    )
}

/// Complete route contract for the configured radius-1/threshold-16 Speckle
/// variant. The eight native/NV12/YUYV cells currently own vector row-pair
/// leaves; packed vector/executor work remains a required later obligation.
pub fn speckle_radius1_route_contracts() -> Vec<SupportRouteContract> {
    expand_luma_filter_contracts(
        "denoise_speckles",
        SPECKLE_RADIUS1_ROUTE_VARIANT,
        SpeckleDenoise::supported_paths(),
        required_backend,
        required_executor,
    )
}

fn expand_luma_filter_contracts(
    operation: &'static str,
    variant: &'static str,
    paths: &'static [eidos_core::CvPathDeclaration],
    backend_status: fn(FourCc, SupportBackendAxis) -> SupportRouteStatus,
    executor_status: fn(FourCc, SupportExecutorAxis) -> SupportRouteStatus,
) -> Vec<SupportRouteContract> {
    let mut contracts = Vec::with_capacity(
        paths.len() * SupportBackendAxis::ALL.len() * SupportExecutorAxis::ALL.len(),
    );
    for path in paths {
        for backend in SupportBackendAxis::ALL {
            for executor in SupportExecutorAxis::ALL {
                contracts.push(SupportRouteContract {
                    crate_name: "filter",
                    operation,
                    variant,
                    operation_id: path.operation_id,
                    input_format: path.input_format,
                    output_format: path.output_format,
                    path_kind: path.path_kind,
                    backend,
                    backend_status: backend_status(path.input_format, backend),
                    executor,
                    executor_status: executor_status(path.input_format, executor),
                });
            }
        }
    }
    contracts
}

const fn required_backend(
    _input_format: FourCc,
    _backend: SupportBackendAxis,
) -> SupportRouteStatus {
    SupportRouteStatus::Required
}

const fn required_executor(
    _input_format: FourCc,
    _executor: SupportExecutorAxis,
) -> SupportRouteStatus {
    SupportRouteStatus::Required
}
