use eidos_core::{
    CvBackendKind, CvOperationId, CvOperationMetrics, CvParallelismKind, CvPathKind, FourCc,
};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

mod median_speckle;
pub use median_speckle::*;
mod threshold_difference;
pub use threshold_difference::*;

/// Stable backend families used by the operation route matrix.
///
/// The x86 instruction-set variants remain visible in runtime telemetry, but
/// contract coverage is intentionally counted once on the x86 family axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum SupportBackendAxis {
    Scalar = 0,
    PortableSimd = 1,
    X86 = 2,
    Neon = 3,
    Rvv = 4,
    NeonArmv7 = 5,
}

impl SupportBackendAxis {
    pub const ALL: [Self; 6] = [
        Self::Scalar,
        Self::PortableSimd,
        Self::X86,
        Self::Neon,
        Self::Rvv,
        Self::NeonArmv7,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Scalar => "scalar",
            Self::PortableSimd => "portable-simd",
            Self::X86 => "x86",
            Self::Neon => "neon",
            Self::Rvv => "rvv",
            Self::NeonArmv7 => "neon-armv7",
        }
    }

    pub const fn from_selected_backend(backend: CvBackendKind) -> Option<Self> {
        match backend {
            CvBackendKind::Unknown => None,
            CvBackendKind::Scalar | CvBackendKind::ScalarSpecialized => Some(Self::Scalar),
            CvBackendKind::PortableSimd => Some(Self::PortableSimd),
            CvBackendKind::X86Sse2
            | CvBackendKind::X86Ssse3
            | CvBackendKind::X86Sse41
            | CvBackendKind::X86Avx2 => Some(Self::X86),
            CvBackendKind::Neon => Some(Self::Neon),
            CvBackendKind::Rvv => Some(Self::Rvv),
            CvBackendKind::NeonArmv7 => Some(Self::NeonArmv7),
        }
    }
}

/// Stable executor families used by the operation route matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum SupportExecutorAxis {
    Serial = 0,
    Rayon = 1,
}

impl SupportExecutorAxis {
    pub const ALL: [Self; 2] = [Self::Serial, Self::Rayon];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Serial => "serial",
            Self::Rayon => "rayon",
        }
    }

    pub const fn from_selected_parallelism(parallelism: CvParallelismKind) -> Option<Self> {
        match parallelism {
            CvParallelismKind::Unknown => None,
            CvParallelismKind::Serial => Some(Self::Serial),
            CvParallelismKind::Rayon => Some(Self::Rayon),
        }
    }
}

/// Required coverage or an explicit, reviewable exclusion.
///
/// Unsupported and inapplicable declarations must carry a non-empty reason;
/// the manifest validator rejects empty reasons rather than treating them as
/// completed coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportRouteStatus {
    Required,
    Unsupported { reason: &'static str },
    Inapplicable { reason: &'static str },
}

impl SupportRouteStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Unsupported { .. } => "unsupported",
            Self::Inapplicable { .. } => "inapplicable",
        }
    }

    pub const fn reason(self) -> Option<&'static str> {
        match self {
            Self::Required => None,
            Self::Unsupported { reason } | Self::Inapplicable { reason } => Some(reason),
        }
    }

    pub const fn is_required(self) -> bool {
        matches!(self, Self::Required)
    }
}

/// One operation/path/format route under one backend and executor profile.
///
/// Keeping the two axes independent permits, for example, a required x86
/// kernel with an explicitly unsupported Rayon executor without inventing a
/// fused operation API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportRouteContract {
    pub crate_name: &'static str,
    pub operation: &'static str,
    /// Stable configured-variant identity within the public operation.
    ///
    /// This is separate from `operation` so one facade may select different
    /// routes for modes, radii, interpolation policies, or other parameters
    /// without multiplying the user-facing API.
    pub variant: &'static str,
    pub operation_id: CvOperationId,
    pub input_format: FourCc,
    pub output_format: FourCc,
    pub path_kind: CvPathKind,
    pub backend: SupportBackendAxis,
    pub backend_status: SupportRouteStatus,
    pub executor: SupportExecutorAxis,
    pub executor_status: SupportRouteStatus,
}

/// Runtime evidence emitted by an operation after dispatch.
///
/// The raw backend kind is retained so reports distinguish x86 SSE2 from AVX2,
/// while contract validation maps it onto the stable x86 family axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportRouteTelemetry {
    pub variant: &'static str,
    pub operation_id: CvOperationId,
    pub input_format: Option<FourCc>,
    pub output_format: Option<FourCc>,
    pub selected_path: CvPathKind,
    pub selected_backend: CvBackendKind,
    pub selected_executor: CvParallelismKind,
    pub worker_threads: u16,
}

impl SupportRouteTelemetry {
    /// Adds benchmark/configuration context that raw operation metrics cannot
    /// carry on their own.
    pub fn from_metrics(metrics: &CvOperationMetrics, variant: &'static str) -> Self {
        Self {
            variant,
            operation_id: metrics.operation_id,
            input_format: metrics.input_format,
            output_format: metrics.output_format,
            selected_path: metrics.selected_path,
            selected_backend: metrics.selected_backend,
            selected_executor: metrics.selected_parallelism,
            worker_threads: metrics.worker_threads,
        }
    }
}

/// Availability of a feature profile on the machine executing the route.
///
/// This is explicit input to the gate so cross-target reports do not silently
/// inherit the machine that happens to aggregate their CSV files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportRouteAvailability {
    pub scalar: bool,
    pub portable_simd: bool,
    pub x86: bool,
    pub neon: bool,
    pub rvv: bool,
    pub neon_armv7: bool,
    pub serial: bool,
    pub rayon: bool,
}

impl SupportRouteAvailability {
    pub const fn all() -> Self {
        Self {
            scalar: true,
            portable_simd: true,
            x86: true,
            neon: true,
            rvv: true,
            neon_armv7: true,
            serial: true,
            rayon: true,
        }
    }

    pub const fn none() -> Self {
        Self {
            scalar: false,
            portable_simd: false,
            x86: false,
            neon: false,
            rvv: false,
            neon_armv7: false,
            serial: false,
            rayon: false,
        }
    }

    pub const fn backend_available(self, backend: SupportBackendAxis) -> bool {
        match backend {
            SupportBackendAxis::Scalar => self.scalar,
            SupportBackendAxis::PortableSimd => self.portable_simd,
            SupportBackendAxis::X86 => self.x86,
            SupportBackendAxis::Neon => self.neon,
            SupportBackendAxis::Rvv => self.rvv,
            SupportBackendAxis::NeonArmv7 => self.neon_armv7,
        }
    }

    pub const fn executor_available(self, executor: SupportExecutorAxis) -> bool {
        match executor {
            SupportExecutorAxis::Serial => self.serial,
            SupportExecutorAxis::Rayon => self.rayon,
        }
    }
}

impl From<super::CompiledSupportCapabilities> for SupportRouteAvailability {
    fn from(compiled: super::CompiledSupportCapabilities) -> Self {
        Self {
            scalar: compiled.scalar,
            portable_simd: compiled.portable_simd,
            x86: compiled.x86,
            neon: compiled.neon,
            rvv: compiled.rvv,
            neon_armv7: compiled.neon_armv7,
            serial: compiled.serial,
            rayon: compiled.rayon,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportRouteIdentityGate {
    Matched,
    NotRequired,
    Unreported,
    Mismatched,
}

impl SupportRouteIdentityGate {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Matched => "matched",
            Self::NotRequired => "not-required",
            Self::Unreported => "unreported",
            Self::Mismatched => "mismatched",
        }
    }

    const fn accepted(self) -> bool {
        matches!(self, Self::Matched | Self::NotRequired)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportRouteAxisGate {
    Matched,
    DeclaredUnsupported,
    DeclaredInapplicable,
    Unreported,
    Unavailable,
    RequiredRouteMissed,
    UnexpectedSelection,
    InvalidWorkerCount,
    NotEvaluated,
}

impl SupportRouteAxisGate {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Matched => "matched",
            Self::DeclaredUnsupported => "declared-unsupported",
            Self::DeclaredInapplicable => "declared-inapplicable",
            Self::Unreported => "unreported",
            Self::Unavailable => "unavailable",
            Self::RequiredRouteMissed => "required-route-missed",
            Self::UnexpectedSelection => "unexpected-selection",
            Self::InvalidWorkerCount => "invalid-worker-count",
            Self::NotEvaluated => "not-evaluated",
        }
    }

    const fn accepted(self) -> bool {
        matches!(
            self,
            Self::Matched | Self::DeclaredUnsupported | Self::DeclaredInapplicable
        )
    }
}

/// Auditable result of checking one expected profile against runtime evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportRouteValidation {
    pub contract: SupportRouteContract,
    pub telemetry: Option<SupportRouteTelemetry>,
    pub availability: SupportRouteAvailability,
    pub identity_gate: SupportRouteIdentityGate,
    pub backend_gate: SupportRouteAxisGate,
    pub executor_gate: SupportRouteAxisGate,
}

impl SupportRouteValidation {
    pub const fn accepted(self) -> bool {
        self.identity_gate.accepted()
            && self.backend_gate.accepted()
            && self.executor_gate.accepted()
    }

    pub const fn backend_covered(self) -> bool {
        matches!(self.backend_gate, SupportRouteAxisGate::Matched)
    }

    pub const fn executor_covered(self) -> bool {
        matches!(self.executor_gate, SupportRouteAxisGate::Matched)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportRouteContractAxis {
    Backend,
    Executor,
}

impl SupportRouteContractAxis {
    const fn label(self) -> &'static str {
        match self {
            Self::Backend => "backend",
            Self::Executor => "executor",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SupportRouteContractError {
    EmptyCrateName {
        index: usize,
    },
    EmptyOperationName {
        index: usize,
    },
    EmptyVariantName {
        index: usize,
    },
    UnknownOperationId {
        index: usize,
    },
    MissingReason {
        index: usize,
        axis: SupportRouteContractAxis,
        status: &'static str,
    },
    DuplicateRoute {
        first_index: usize,
        duplicate_index: usize,
    },
    InconsistentAxisDeclaration {
        first_index: usize,
        inconsistent_index: usize,
        axis: SupportRouteContractAxis,
    },
    UndeclaredTelemetryIdentity {
        variant: &'static str,
        operation_id: CvOperationId,
        input_format: Option<FourCc>,
        output_format: Option<FourCc>,
        path_kind: CvPathKind,
    },
}

impl Display for SupportRouteContractError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyCrateName { index } => {
                write!(formatter, "route contract {index} has an empty crate name")
            }
            Self::EmptyOperationName { index } => {
                write!(
                    formatter,
                    "route contract {index} has an empty operation name"
                )
            }
            Self::EmptyVariantName { index } => {
                write!(
                    formatter,
                    "route contract {index} has an empty variant name"
                )
            }
            Self::UnknownOperationId { index } => {
                write!(
                    formatter,
                    "route contract {index} has an unknown operation id"
                )
            }
            Self::MissingReason {
                index,
                axis,
                status,
            } => write!(
                formatter,
                "route contract {index} declares {} {status} without a reason",
                axis.label()
            ),
            Self::DuplicateRoute {
                first_index,
                duplicate_index,
            } => write!(
                formatter,
                "route contract {duplicate_index} duplicates route contract {first_index}"
            ),
            Self::InconsistentAxisDeclaration {
                first_index,
                inconsistent_index,
                axis,
            } => write!(
                formatter,
                "route contract {inconsistent_index} conflicts with route contract {first_index} on the {} axis",
                axis.label()
            ),
            Self::UndeclaredTelemetryIdentity {
                variant,
                operation_id,
                input_format,
                output_format,
                path_kind,
            } => write!(
                formatter,
                "runtime telemetry has no declared route: variant={variant}, operation_id={}, input={input_format:?}, output={output_format:?}, path={path_kind:?}",
                *operation_id as u16
            ),
        }
    }
}

impl Error for SupportRouteContractError {}

type SupportRouteKey = (
    &'static str,
    &'static str,
    &'static str,
    u16,
    u32,
    u32,
    u8,
    u8,
    u8,
);
type SupportBackendRouteKey = (
    &'static str,
    &'static str,
    &'static str,
    u16,
    u32,
    u32,
    u8,
    u8,
);
type SupportExecutorRouteKey = (
    &'static str,
    &'static str,
    &'static str,
    u16,
    u32,
    u32,
    u8,
    u8,
);

fn support_route_key(contract: &SupportRouteContract) -> SupportRouteKey {
    (
        contract.crate_name,
        contract.operation,
        contract.variant,
        contract.operation_id as u16,
        contract.input_format.to_u32(),
        contract.output_format.to_u32(),
        contract.path_kind as u8,
        contract.backend as u8,
        contract.executor as u8,
    )
}

fn support_backend_route_key(contract: &SupportRouteContract) -> SupportBackendRouteKey {
    (
        contract.crate_name,
        contract.operation,
        contract.variant,
        contract.operation_id as u16,
        contract.input_format.to_u32(),
        contract.output_format.to_u32(),
        contract.path_kind as u8,
        contract.backend as u8,
    )
}

fn support_executor_route_key(contract: &SupportRouteContract) -> SupportExecutorRouteKey {
    (
        contract.crate_name,
        contract.operation,
        contract.variant,
        contract.operation_id as u16,
        contract.input_format.to_u32(),
        contract.output_format.to_u32(),
        contract.path_kind as u8,
        contract.executor as u8,
    )
}

fn validate_contract_at(
    contract: &SupportRouteContract,
    index: usize,
) -> Result<(), SupportRouteContractError> {
    if contract.crate_name.trim().is_empty() {
        return Err(SupportRouteContractError::EmptyCrateName { index });
    }
    if contract.operation.trim().is_empty() {
        return Err(SupportRouteContractError::EmptyOperationName { index });
    }
    if contract.variant.trim().is_empty() {
        return Err(SupportRouteContractError::EmptyVariantName { index });
    }
    if contract.operation_id == CvOperationId::Unknown {
        return Err(SupportRouteContractError::UnknownOperationId { index });
    }
    validate_status_reason(
        contract.backend_status,
        SupportRouteContractAxis::Backend,
        index,
    )?;
    validate_status_reason(
        contract.executor_status,
        SupportRouteContractAxis::Executor,
        index,
    )
}

fn validate_status_reason(
    status: SupportRouteStatus,
    axis: SupportRouteContractAxis,
    index: usize,
) -> Result<(), SupportRouteContractError> {
    if let Some(reason) = status.reason()
        && reason.trim().is_empty()
    {
        return Err(SupportRouteContractError::MissingReason {
            index,
            axis,
            status: status.label(),
        });
    }
    Ok(())
}

pub fn validate_support_route_manifest(
    contracts: &[SupportRouteContract],
) -> Result<(), SupportRouteContractError> {
    let mut seen = BTreeMap::<SupportRouteKey, usize>::new();
    let mut backend_axes = BTreeMap::<SupportBackendRouteKey, (SupportRouteStatus, usize)>::new();
    let mut executor_axes = BTreeMap::<SupportExecutorRouteKey, (SupportRouteStatus, usize)>::new();
    for (index, contract) in contracts.iter().enumerate() {
        validate_contract_at(contract, index)?;
        let key = support_route_key(contract);
        if let Some(first_index) = seen.insert(key, index) {
            return Err(SupportRouteContractError::DuplicateRoute {
                first_index,
                duplicate_index: index,
            });
        }
        let backend_key = support_backend_route_key(contract);
        if let Some((status, first_index)) = backend_axes.get(&backend_key) {
            if *status != contract.backend_status {
                return Err(SupportRouteContractError::InconsistentAxisDeclaration {
                    first_index: *first_index,
                    inconsistent_index: index,
                    axis: SupportRouteContractAxis::Backend,
                });
            }
        } else {
            backend_axes.insert(backend_key, (contract.backend_status, index));
        }
        let executor_key = support_executor_route_key(contract);
        if let Some((status, first_index)) = executor_axes.get(&executor_key) {
            if *status != contract.executor_status {
                return Err(SupportRouteContractError::InconsistentAxisDeclaration {
                    first_index: *first_index,
                    inconsistent_index: index,
                    axis: SupportRouteContractAxis::Executor,
                });
            }
        } else {
            executor_axes.insert(executor_key, (contract.executor_status, index));
        }
    }
    Ok(())
}

/// De-aliased declaration counts for progress reporting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SupportRouteContractSummary {
    pub public_operations: usize,
    pub configured_variants: usize,
    pub format_paths: usize,
    pub combined_profiles: usize,
    pub fully_required_profiles: usize,
    pub backend_routes: usize,
    pub backend_required: usize,
    pub backend_unsupported: usize,
    pub backend_inapplicable: usize,
    pub executor_routes: usize,
    pub executor_required: usize,
    pub executor_unsupported: usize,
    pub executor_inapplicable: usize,
}

pub fn support_route_contract_summary(
    contracts: &[SupportRouteContract],
) -> Result<SupportRouteContractSummary, SupportRouteContractError> {
    validate_support_route_manifest(contracts)?;

    let public_operations = contracts
        .iter()
        .map(|contract| {
            (
                contract.crate_name,
                contract.operation,
                contract.operation_id as u16,
            )
        })
        .collect::<BTreeSet<_>>()
        .len();
    let configured_variants = contracts
        .iter()
        .map(|contract| {
            (
                contract.crate_name,
                contract.operation,
                contract.variant,
                contract.operation_id as u16,
            )
        })
        .collect::<BTreeSet<_>>()
        .len();
    let format_paths = contracts
        .iter()
        .map(|contract| {
            (
                contract.crate_name,
                contract.operation,
                contract.variant,
                contract.operation_id as u16,
                contract.input_format.to_u32(),
                contract.output_format.to_u32(),
                contract.path_kind as u8,
            )
        })
        .collect::<BTreeSet<_>>()
        .len();

    let backend_routes = contracts
        .iter()
        .map(|contract| (support_backend_route_key(contract), contract.backend_status))
        .collect::<BTreeMap<_, _>>();
    let executor_routes = contracts
        .iter()
        .map(|contract| {
            (
                support_executor_route_key(contract),
                contract.executor_status,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut summary = SupportRouteContractSummary {
        public_operations,
        configured_variants,
        format_paths,
        combined_profiles: contracts.len(),
        fully_required_profiles: contracts
            .iter()
            .filter(|contract| {
                contract.backend_status.is_required() && contract.executor_status.is_required()
            })
            .count(),
        backend_routes: backend_routes.len(),
        executor_routes: executor_routes.len(),
        ..SupportRouteContractSummary::default()
    };
    for status in backend_routes.values().copied() {
        match status {
            SupportRouteStatus::Required => summary.backend_required += 1,
            SupportRouteStatus::Unsupported { .. } => summary.backend_unsupported += 1,
            SupportRouteStatus::Inapplicable { .. } => summary.backend_inapplicable += 1,
        }
    }
    for status in executor_routes.values().copied() {
        match status {
            SupportRouteStatus::Required => summary.executor_required += 1,
            SupportRouteStatus::Unsupported { .. } => summary.executor_unsupported += 1,
            SupportRouteStatus::Inapplicable { .. } => summary.executor_inapplicable += 1,
        }
    }
    Ok(summary)
}

pub fn support_route_contract_summary_csv(
    contracts: &[SupportRouteContract],
) -> Result<String, SupportRouteContractError> {
    let summary = support_route_contract_summary(contracts)?;
    let mut output = String::new();
    push_csv_record(
        &mut output,
        &[
            "public_operations",
            "configured_variants",
            "format_paths",
            "combined_profiles",
            "fully_required_profiles",
            "backend_routes",
            "backend_required",
            "backend_unsupported",
            "backend_inapplicable",
            "executor_routes",
            "executor_required",
            "executor_unsupported",
            "executor_inapplicable",
        ],
    );
    push_csv_record(
        &mut output,
        &[
            summary.public_operations.to_string(),
            summary.configured_variants.to_string(),
            summary.format_paths.to_string(),
            summary.combined_profiles.to_string(),
            summary.fully_required_profiles.to_string(),
            summary.backend_routes.to_string(),
            summary.backend_required.to_string(),
            summary.backend_unsupported.to_string(),
            summary.backend_inapplicable.to_string(),
            summary.executor_routes.to_string(),
            summary.executor_required.to_string(),
            summary.executor_unsupported.to_string(),
            summary.executor_inapplicable.to_string(),
        ],
    );
    Ok(output)
}

/// All operation route contracts migrated to the strict typed model.
///
/// The registry is intentionally partial until every represented operation
/// has an explicit provider. Its name prevents callers from mistaking current
/// migration coverage for the final complete operation matrix.
pub fn registered_support_route_contracts()
-> Result<Vec<SupportRouteContract>, SupportRouteContractError> {
    let mut contracts = threshold_difference_route_contracts();
    contracts.extend(median_5x5_route_contracts());
    contracts.extend(speckle_radius1_route_contracts());
    validate_support_route_manifest(&contracts)?;
    Ok(contracts)
}

/// Strictly checks the selected backend/executor and worker telemetry for one
/// feature profile.
///
/// Missing telemetry can satisfy a route only when both relevant declarations
/// are explicit unsupported/inapplicable exclusions. Unknown selections,
/// unavailable routes, identity mismatches, and zero workers never earn
/// coverage.
pub fn validate_support_route(
    contract: &SupportRouteContract,
    telemetry: Option<&SupportRouteTelemetry>,
    availability: SupportRouteAvailability,
) -> Result<SupportRouteValidation, SupportRouteContractError> {
    validate_contract_at(contract, 0)?;

    let telemetry = telemetry.copied();
    let telemetry_required =
        contract.backend_status.is_required() || contract.executor_status.is_required();
    let identity_gate = match telemetry {
        None if telemetry_required => SupportRouteIdentityGate::Unreported,
        None => SupportRouteIdentityGate::NotRequired,
        Some(actual) if telemetry_identifies_contract(contract, actual) => {
            SupportRouteIdentityGate::Matched
        }
        Some(_) => SupportRouteIdentityGate::Mismatched,
    };

    let (backend_gate, executor_gate) = match (identity_gate, telemetry) {
        (SupportRouteIdentityGate::Matched, Some(actual)) => (
            validate_backend_axis(contract, actual, availability),
            validate_executor_axis(contract, actual, availability),
        ),
        (SupportRouteIdentityGate::NotRequired, None)
        | (SupportRouteIdentityGate::Unreported, None) => (
            missing_axis_gate(contract.backend_status),
            missing_axis_gate(contract.executor_status),
        ),
        _ => (
            SupportRouteAxisGate::NotEvaluated,
            SupportRouteAxisGate::NotEvaluated,
        ),
    };

    Ok(SupportRouteValidation {
        contract: *contract,
        telemetry,
        availability,
        identity_gate,
        backend_gate,
        executor_gate,
    })
}

fn telemetry_identifies_contract(
    contract: &SupportRouteContract,
    telemetry: SupportRouteTelemetry,
) -> bool {
    telemetry.variant == contract.variant
        && telemetry.operation_id == contract.operation_id
        && telemetry.input_format == Some(contract.input_format)
        && telemetry.output_format == Some(contract.output_format)
        && telemetry.selected_path == contract.path_kind
}

fn missing_axis_gate(status: SupportRouteStatus) -> SupportRouteAxisGate {
    match status {
        SupportRouteStatus::Required => SupportRouteAxisGate::Unreported,
        SupportRouteStatus::Unsupported { .. } => SupportRouteAxisGate::DeclaredUnsupported,
        SupportRouteStatus::Inapplicable { .. } => SupportRouteAxisGate::DeclaredInapplicable,
    }
}

fn validate_backend_axis(
    contract: &SupportRouteContract,
    telemetry: SupportRouteTelemetry,
    availability: SupportRouteAvailability,
) -> SupportRouteAxisGate {
    let Some(selected) = SupportBackendAxis::from_selected_backend(telemetry.selected_backend)
    else {
        return SupportRouteAxisGate::Unreported;
    };
    if !availability.backend_available(selected) {
        return SupportRouteAxisGate::Unavailable;
    }

    match contract.backend_status {
        SupportRouteStatus::Required => {
            if !availability.backend_available(contract.backend) {
                SupportRouteAxisGate::Unavailable
            } else if selected == contract.backend {
                SupportRouteAxisGate::Matched
            } else {
                SupportRouteAxisGate::RequiredRouteMissed
            }
        }
        SupportRouteStatus::Unsupported { .. } => {
            if selected == contract.backend {
                SupportRouteAxisGate::UnexpectedSelection
            } else {
                SupportRouteAxisGate::DeclaredUnsupported
            }
        }
        SupportRouteStatus::Inapplicable { .. } => {
            if selected == contract.backend {
                SupportRouteAxisGate::UnexpectedSelection
            } else {
                SupportRouteAxisGate::DeclaredInapplicable
            }
        }
    }
}

fn validate_executor_axis(
    contract: &SupportRouteContract,
    telemetry: SupportRouteTelemetry,
    availability: SupportRouteAvailability,
) -> SupportRouteAxisGate {
    let Some(selected) =
        SupportExecutorAxis::from_selected_parallelism(telemetry.selected_executor)
    else {
        return SupportRouteAxisGate::Unreported;
    };
    let valid_worker_count = match selected {
        SupportExecutorAxis::Serial => telemetry.worker_threads == 1,
        SupportExecutorAxis::Rayon => telemetry.worker_threads >= 2,
    };
    if !valid_worker_count {
        return SupportRouteAxisGate::InvalidWorkerCount;
    }
    if !availability.executor_available(selected) {
        return SupportRouteAxisGate::Unavailable;
    }

    match contract.executor_status {
        SupportRouteStatus::Required => {
            if !availability.executor_available(contract.executor) {
                SupportRouteAxisGate::Unavailable
            } else if selected == contract.executor {
                SupportRouteAxisGate::Matched
            } else {
                SupportRouteAxisGate::RequiredRouteMissed
            }
        }
        SupportRouteStatus::Unsupported { .. } => {
            if selected == contract.executor {
                SupportRouteAxisGate::UnexpectedSelection
            } else {
                SupportRouteAxisGate::DeclaredUnsupported
            }
        }
        SupportRouteStatus::Inapplicable { .. } => {
            if selected == contract.executor {
                SupportRouteAxisGate::UnexpectedSelection
            } else {
                SupportRouteAxisGate::DeclaredInapplicable
            }
        }
    }
}

/// Deterministic, machine-readable declaration manifest.
pub fn support_route_manifest_csv(
    contracts: &[SupportRouteContract],
) -> Result<String, SupportRouteContractError> {
    validate_support_route_manifest(contracts)?;
    let mut contracts = contracts.to_vec();
    contracts.sort_by_key(support_route_key);

    let mut output = String::new();
    push_csv_record(
        &mut output,
        &[
            "crate",
            "operation",
            "variant",
            "operation_id",
            "input_format",
            "output_format",
            "path",
            "backend_axis",
            "backend_status",
            "backend_reason",
            "executor_axis",
            "executor_status",
            "executor_reason",
        ],
    );
    for contract in contracts {
        let fields = vec![
            contract.crate_name.to_owned(),
            contract.operation.to_owned(),
            contract.variant.to_owned(),
            (contract.operation_id as u16).to_string(),
            route_fourcc_label(contract.input_format),
            route_fourcc_label(contract.output_format),
            path_kind_label(contract.path_kind).to_owned(),
            contract.backend.label().to_owned(),
            contract.backend_status.label().to_owned(),
            contract.backend_status.reason().unwrap_or("").to_owned(),
            contract.executor.label().to_owned(),
            contract.executor_status.label().to_owned(),
            contract.executor_status.reason().unwrap_or("").to_owned(),
        ];
        push_csv_record(&mut output, &fields);
    }
    Ok(output)
}

/// Deterministic expected-vs-actual gate report.
pub fn support_route_validations_csv(
    validations: &[SupportRouteValidation],
) -> Result<String, SupportRouteContractError> {
    let contracts = validations
        .iter()
        .map(|validation| validation.contract)
        .collect::<Vec<_>>();
    validate_support_route_manifest(&contracts)?;
    let mut validations = validations.to_vec();
    validations.sort_by_key(|validation| support_route_key(&validation.contract));

    let mut output = String::new();
    push_csv_record(
        &mut output,
        &[
            "crate",
            "operation",
            "variant",
            "operation_id",
            "input_format",
            "output_format",
            "path",
            "expected_backend_axis",
            "backend_status",
            "backend_reason",
            "expected_executor_axis",
            "executor_status",
            "executor_reason",
            "actual_operation_id",
            "actual_variant",
            "actual_input_format",
            "actual_output_format",
            "actual_path",
            "selected_backend",
            "selected_backend_axis",
            "selected_executor",
            "selected_executor_axis",
            "worker_threads",
            "expected_backend_available",
            "selected_backend_available",
            "expected_executor_available",
            "selected_executor_available",
            "identity_gate",
            "backend_gate",
            "executor_gate",
            "accepted",
            "backend_covered",
            "executor_covered",
        ],
    );
    for validation in validations {
        let contract = validation.contract;
        let telemetry = validation.telemetry;
        let selected_backend_axis = telemetry
            .and_then(|actual| SupportBackendAxis::from_selected_backend(actual.selected_backend));
        let selected_executor_axis = telemetry.and_then(|actual| {
            SupportExecutorAxis::from_selected_parallelism(actual.selected_executor)
        });
        let fields = vec![
            contract.crate_name.to_owned(),
            contract.operation.to_owned(),
            contract.variant.to_owned(),
            (contract.operation_id as u16).to_string(),
            route_fourcc_label(contract.input_format),
            route_fourcc_label(contract.output_format),
            path_kind_label(contract.path_kind).to_owned(),
            contract.backend.label().to_owned(),
            contract.backend_status.label().to_owned(),
            contract.backend_status.reason().unwrap_or("").to_owned(),
            contract.executor.label().to_owned(),
            contract.executor_status.label().to_owned(),
            contract.executor_status.reason().unwrap_or("").to_owned(),
            telemetry
                .map(|actual| (actual.operation_id as u16).to_string())
                .unwrap_or_default(),
            telemetry
                .map(|actual| actual.variant.to_owned())
                .unwrap_or_default(),
            telemetry
                .and_then(|actual| actual.input_format)
                .map(route_fourcc_label)
                .unwrap_or_default(),
            telemetry
                .and_then(|actual| actual.output_format)
                .map(route_fourcc_label)
                .unwrap_or_default(),
            telemetry
                .map(|actual| path_kind_label(actual.selected_path).to_owned())
                .unwrap_or_default(),
            telemetry
                .map(|actual| backend_kind_label(actual.selected_backend).to_owned())
                .unwrap_or_default(),
            selected_backend_axis
                .map(|backend| backend.label().to_owned())
                .unwrap_or_default(),
            telemetry
                .map(|actual| parallelism_kind_label(actual.selected_executor).to_owned())
                .unwrap_or_default(),
            selected_executor_axis
                .map(|executor| executor.label().to_owned())
                .unwrap_or_default(),
            telemetry
                .map(|actual| actual.worker_threads.to_string())
                .unwrap_or_default(),
            validation
                .availability
                .backend_available(contract.backend)
                .to_string(),
            selected_backend_axis
                .map(|backend| {
                    validation
                        .availability
                        .backend_available(backend)
                        .to_string()
                })
                .unwrap_or_default(),
            validation
                .availability
                .executor_available(contract.executor)
                .to_string(),
            selected_executor_axis
                .map(|executor| {
                    validation
                        .availability
                        .executor_available(executor)
                        .to_string()
                })
                .unwrap_or_default(),
            validation.identity_gate.label().to_owned(),
            validation.backend_gate.label().to_owned(),
            validation.executor_gate.label().to_owned(),
            validation.accepted().to_string(),
            validation.backend_covered().to_string(),
            validation.executor_covered().to_string(),
        ];
        push_csv_record(&mut output, &fields);
    }
    Ok(output)
}

pub fn route_fourcc_label(fourcc: FourCc) -> String {
    fourcc.to_string().trim_end().to_owned()
}

pub const fn path_kind_label(path: CvPathKind) -> &'static str {
    match path {
        CvPathKind::Unsupported => "unsupported",
        CvPathKind::Native => "native",
        CvPathKind::DerivedLuma => "derived-luma",
        CvPathKind::Converted => "converted",
        CvPathKind::MaterializedIntermediate => "materialized-intermediate",
    }
}

pub const fn backend_kind_label(backend: CvBackendKind) -> &'static str {
    match backend {
        CvBackendKind::Unknown => "unknown",
        CvBackendKind::Scalar => "scalar",
        CvBackendKind::ScalarSpecialized => "scalar-specialized",
        CvBackendKind::X86Sse2 => "x86-sse2",
        CvBackendKind::X86Ssse3 => "x86-ssse3",
        CvBackendKind::X86Sse41 => "x86-sse4.1",
        CvBackendKind::X86Avx2 => "x86-avx2",
        CvBackendKind::Neon => "neon",
        CvBackendKind::PortableSimd => "portable-simd",
        CvBackendKind::Rvv => "rvv",
        CvBackendKind::NeonArmv7 => "neon-armv7",
    }
}

pub const fn parallelism_kind_label(parallelism: CvParallelismKind) -> &'static str {
    match parallelism {
        CvParallelismKind::Unknown => "unknown",
        CvParallelismKind::Serial => "serial",
        CvParallelismKind::Rayon => "rayon",
    }
}

fn push_csv_record<T: AsRef<str>>(output: &mut String, fields: &[T]) {
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        push_csv_field(output, field.as_ref());
    }
    output.push('\n');
}

fn push_csv_field(output: &mut String, field: &str) {
    if field
        .bytes()
        .any(|byte| matches!(byte, b',' | b'"' | b'\r' | b'\n'))
    {
        output.push('"');
        for character in field.chars() {
            if character == '"' {
                output.push('"');
            }
            output.push(character);
        }
        output.push('"');
    } else {
        output.push_str(field);
    }
}
