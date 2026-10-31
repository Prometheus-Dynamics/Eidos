use super::{
    MYRA_OPERATION_VARIANTS, MyraMatrixCell, SupportBackendAxis, SupportExecutorAxis,
    SupportRouteContractError, SupportRouteTelemetry, backend_kind_label, parallelism_kind_label,
    path_kind_label, registered_support_route_contracts, route_fourcc_label,
};
use eidos_core::{
    CvBackendKind, CvOperationId, CvOperationMetrics, CvParallelismKind, CvPathKind, FourCc,
};
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::error::Error;
use std::fmt::{Display, Formatter};

/// Stable identity for one configured public-operation/format cell.
///
/// `configured_variant` is the Myra benchmark variant rather than an
/// implementation symbol. Multiple configurations of one facade therefore
/// remain distinct without multiplying the public API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RouteSidecarKey {
    pub category: &'static str,
    pub public_crate: &'static str,
    pub public_operation: &'static str,
    pub configured_variant: &'static str,
    pub input_format: &'static str,
    pub output_format: &'static str,
}

/// One explicitly registered route identity behind a Myra matrix cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteSidecarDeclaration {
    pub key: RouteSidecarKey,
    pub route_contract_variant: &'static str,
    pub operation_id: CvOperationId,
    pub input_fourcc: FourCc,
    pub output_fourcc: FourCc,
    pub path_kind: CvPathKind,
}

/// Explicit join from a typed route-contract configuration to the configured
/// Myra benchmark variant that exercises it.
///
/// This is declared per configuration. A facade with multiple radii or modes
/// is never joined by public-operation name alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MyraRouteSidecarBinding {
    pub public_crate: &'static str,
    pub public_operation: &'static str,
    pub route_contract_variant: &'static str,
    pub configured_variant: &'static str,
}

pub const REGISTERED_MYRA_ROUTE_SIDECAR_BINDINGS: &[MyraRouteSidecarBinding] = &[
    MyraRouteSidecarBinding {
        public_crate: "filter",
        public_operation: "blur_median_radius2",
        route_contract_variant: "median_5x5_clamp",
        configured_variant: "median_5x5_clamp",
    },
    MyraRouteSidecarBinding {
        public_crate: "filter",
        public_operation: "denoise_speckles",
        route_contract_variant: "speckle_radius1_threshold16_clamp",
        configured_variant: "speckle_radius1_threshold16_clamp",
    },
    MyraRouteSidecarBinding {
        public_crate: "motion",
        public_operation: "threshold_difference",
        route_contract_variant: "low16_high32_hysteresis3x3",
        configured_variant: "threshold_difference_low16_high32_hysteresis3x3",
    },
];

/// The exact feature profile compiled into one matrix runner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompiledRouteProfile {
    pub target_arch: &'static str,
    pub portable_simd: bool,
    pub x86: bool,
    pub neon: bool,
    pub rvv: bool,
    pub rayon: bool,
}

impl CompiledRouteProfile {
    pub const fn current() -> Self {
        Self {
            target_arch: std::env::consts::ARCH,
            portable_simd: cfg!(feature = "simd"),
            x86: cfg!(feature = "x86"),
            neon: cfg!(feature = "neon"),
            rvv: cfg!(feature = "rvv"),
            rayon: cfg!(feature = "rayon"),
        }
    }

    pub const fn new(
        target_arch: &'static str,
        portable_simd: bool,
        x86: bool,
        neon: bool,
        rayon: bool,
    ) -> Self {
        Self {
            target_arch,
            portable_simd,
            x86,
            neon,
            rvv: false,
            rayon,
        }
    }

    /// Canonical feature-token identity shared with the matrix implementation
    /// labels. Architecture tokens precede portable SIMD, and Rayon is last.
    pub fn label(self) -> String {
        let mut features = Vec::with_capacity(4);
        if self.x86 {
            features.push("x86");
        }
        if self.portable_simd {
            features.push("simd");
        }
        if self.neon {
            features.push("neon");
        }
        if self.rvv {
            features.push("rvv");
        }
        if self.rayon {
            features.push("rayon");
        }
        if features.is_empty() {
            "scalar".to_owned()
        } else {
            features.join("+")
        }
    }

    /// Stable dispatch-precedence vocabulary for mixed feature builds.
    ///
    /// This records the allowed preference order; the separately recorded
    /// selected backend remains the runtime truth for the particular cell.
    pub fn backend_precedence(self) -> String {
        let mut backends = Vec::with_capacity(3);
        if matches!(self.target_arch, "x86" | "x86_64") && self.x86 {
            backends.push("x86");
        } else if self.target_arch == "aarch64" && self.neon {
            backends.push("neon");
        } else if self.target_arch == "arm" && self.neon {
            backends.push("neon-armv7");
        }
        if self.portable_simd {
            backends.push("portable-simd");
        }
        backends.push("scalar");
        backends.join(">")
    }

    fn backend_available(self, backend: SupportBackendAxis) -> bool {
        match backend {
            SupportBackendAxis::Scalar => true,
            SupportBackendAxis::PortableSimd => self.portable_simd,
            SupportBackendAxis::X86 => self.x86 && matches!(self.target_arch, "x86" | "x86_64"),
            SupportBackendAxis::Neon => self.neon && matches!(self.target_arch, "aarch64"),
            SupportBackendAxis::Rvv => self.rvv && matches!(self.target_arch, "riscv64"),
            // `neon` is one feature for both ARM architectures; on 32-bit ARM
            // it selects the armv7 kernels.
            SupportBackendAxis::NeonArmv7 => self.neon && matches!(self.target_arch, "arm"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteSidecarError {
    RouteContract(String),
    UnknownMyraCell {
        cell: MyraMatrixCell,
    },
    AmbiguousMyraCell {
        cell: MyraMatrixCell,
    },
    MissingVariantBinding {
        public_crate: &'static str,
        public_operation: &'static str,
        route_contract_variant: &'static str,
    },
    AmbiguousVariantBinding {
        public_crate: &'static str,
        public_operation: &'static str,
        route_contract_variant: &'static str,
    },
    MissingConfiguredVariant {
        binding: MyraRouteSidecarBinding,
    },
    AmbiguousConfiguredVariant {
        binding: MyraRouteSidecarBinding,
    },
    MissingConfiguredFormatCell {
        binding: MyraRouteSidecarBinding,
        input_format: FourCc,
        output_format: FourCc,
    },
    DuplicateDeclaration {
        key: RouteSidecarKey,
    },
    ConflictingDeclaration {
        key: RouteSidecarKey,
    },
    MissingDeclaration {
        keys: Vec<RouteSidecarKey>,
    },
    UndeclaredTelemetry {
        key: RouteSidecarKey,
    },
    TelemetryIdentityMismatch {
        key: RouteSidecarKey,
        field: &'static str,
    },
    UnknownBackend {
        key: RouteSidecarKey,
    },
    BackendNotCompiled {
        key: RouteSidecarKey,
        backend: CvBackendKind,
    },
    UnknownExecutor {
        key: RouteSidecarKey,
    },
    ExecutorNotCompiled {
        key: RouteSidecarKey,
        executor: CvParallelismKind,
    },
    InvalidWorkerCount {
        key: RouteSidecarKey,
        executor: CvParallelismKind,
        workers: u16,
    },
    DuplicateTelemetry {
        key: RouteSidecarKey,
    },
    ConflictingTelemetry {
        key: RouteSidecarKey,
    },
    MissingTelemetry {
        keys: Vec<RouteSidecarKey>,
    },
}

impl Display for RouteSidecarError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RouteContract(error) => write!(formatter, "route contract error: {error}"),
            Self::UnknownMyraCell { cell } => {
                write!(formatter, "unknown Myra route-sidecar cell: {cell:?}")
            }
            Self::AmbiguousMyraCell { cell } => {
                write!(formatter, "ambiguous Myra route-sidecar cell: {cell:?}")
            }
            Self::MissingVariantBinding {
                public_crate,
                public_operation,
                route_contract_variant,
            } => write!(
                formatter,
                "route contract has no explicit Myra configured-variant binding: \
                 {public_crate}/{public_operation}/{route_contract_variant}"
            ),
            Self::AmbiguousVariantBinding {
                public_crate,
                public_operation,
                route_contract_variant,
            } => write!(
                formatter,
                "route contract has conflicting Myra configured-variant bindings: \
                 {public_crate}/{public_operation}/{route_contract_variant}"
            ),
            Self::MissingConfiguredVariant { binding } => write!(
                formatter,
                "route-sidecar binding names no Myra configured variant: {binding:?}"
            ),
            Self::AmbiguousConfiguredVariant { binding } => write!(
                formatter,
                "route-sidecar binding names multiple Myra configured variants: {binding:?}"
            ),
            Self::MissingConfiguredFormatCell {
                binding,
                input_format,
                output_format,
            } => write!(
                formatter,
                "route-sidecar binding has no Myra format cell for \
                 {input_format:?}->{output_format:?}: {binding:?}"
            ),
            Self::DuplicateDeclaration { key } => {
                write!(formatter, "duplicate route-sidecar declaration: {key:?}")
            }
            Self::ConflictingDeclaration { key } => {
                write!(formatter, "conflicting route-sidecar declaration: {key:?}")
            }
            Self::MissingDeclaration { keys } => write!(
                formatter,
                "route sidecar requested undeclared Myra cells: {keys:?}"
            ),
            Self::UndeclaredTelemetry { key } => {
                write!(
                    formatter,
                    "route telemetry has no selected declaration: {key:?}"
                )
            }
            Self::TelemetryIdentityMismatch { key, field } => write!(
                formatter,
                "route telemetry disagrees with the declared {field}: {key:?}"
            ),
            Self::UnknownBackend { key } => {
                write!(
                    formatter,
                    "route telemetry reported an unknown backend: {key:?}"
                )
            }
            Self::BackendNotCompiled { key, backend } => write!(
                formatter,
                "route telemetry selected unavailable backend {backend:?}: {key:?}"
            ),
            Self::UnknownExecutor { key } => {
                write!(
                    formatter,
                    "route telemetry reported an unknown executor: {key:?}"
                )
            }
            Self::ExecutorNotCompiled { key, executor } => write!(
                formatter,
                "route telemetry selected unavailable executor {executor:?}: {key:?}"
            ),
            Self::InvalidWorkerCount {
                key,
                executor,
                workers,
            } => write!(
                formatter,
                "route telemetry reported {workers} workers for {executor:?}: {key:?}"
            ),
            Self::DuplicateTelemetry { key } => {
                write!(
                    formatter,
                    "route telemetry was captured more than once: {key:?}"
                )
            }
            Self::ConflictingTelemetry { key } => {
                write!(
                    formatter,
                    "route telemetry conflicts with an earlier capture: {key:?}"
                )
            }
            Self::MissingTelemetry { keys } => {
                write!(
                    formatter,
                    "route telemetry is missing selected cells: {keys:?}"
                )
            }
        }
    }
}

impl Error for RouteSidecarError {}

impl From<SupportRouteContractError> for RouteSidecarError {
    fn from(error: SupportRouteContractError) -> Self {
        Self::RouteContract(error.to_string())
    }
}

/// Builds the currently migrated Myra-to-route-contract join.
///
/// This intentionally contains only contract-backed variants. A caller that
/// selects any other Myra cell receives `MissingDeclaration` before it can
/// execute benchmark samples.
pub fn registered_myra_route_sidecar_declarations()
-> Result<Vec<RouteSidecarDeclaration>, RouteSidecarError> {
    let contracts = registered_support_route_contracts()?;
    route_sidecar_declarations_from(
        &contracts,
        REGISTERED_MYRA_ROUTE_SIDECAR_BINDINGS,
        MYRA_OPERATION_VARIANTS,
    )
}

fn route_sidecar_declarations_from(
    contracts: &[super::SupportRouteContract],
    bindings: &[MyraRouteSidecarBinding],
    variants: &[super::MyraOperationVariant],
) -> Result<Vec<RouteSidecarDeclaration>, RouteSidecarError> {
    let mut declarations = BTreeMap::<RouteSidecarKey, RouteSidecarDeclaration>::new();
    for contract in contracts {
        let matching_bindings = bindings
            .iter()
            .filter(|binding| {
                binding.public_crate == contract.crate_name
                    && binding.public_operation == contract.operation
                    && binding.route_contract_variant == contract.variant
            })
            .collect::<Vec<_>>();
        let binding = match matching_bindings.as_slice() {
            [] => {
                return Err(RouteSidecarError::MissingVariantBinding {
                    public_crate: contract.crate_name,
                    public_operation: contract.operation,
                    route_contract_variant: contract.variant,
                });
            }
            [binding] => **binding,
            _ => {
                return Err(RouteSidecarError::AmbiguousVariantBinding {
                    public_crate: contract.crate_name,
                    public_operation: contract.operation,
                    route_contract_variant: contract.variant,
                });
            }
        };
        let matching_variants = variants
            .iter()
            .filter(|variant| {
                variant.public_target.crate_name == binding.public_crate
                    && variant.public_target.operation == binding.public_operation
                    && variant.benchmark_operation == binding.configured_variant
            })
            .collect::<Vec<_>>();
        let variant = match matching_variants.as_slice() {
            [] => return Err(RouteSidecarError::MissingConfiguredVariant { binding }),
            [variant] => **variant,
            _ => return Err(RouteSidecarError::AmbiguousConfiguredVariant { binding }),
        };
        let input_label = route_fourcc_label(contract.input_format);
        let output_label = route_fourcc_label(contract.output_format);
        let Some(format_cell) = variant
            .expected_format_cells()
            .iter()
            .find(|cell| cell.input_format == input_label && cell.output_format == output_label)
        else {
            return Err(RouteSidecarError::MissingConfiguredFormatCell {
                binding,
                input_format: contract.input_format,
                output_format: contract.output_format,
            });
        };
        let key = RouteSidecarKey {
            category: variant.category,
            public_crate: variant.public_target.crate_name,
            public_operation: variant.public_target.operation,
            configured_variant: variant.benchmark_operation,
            input_format: format_cell.input_format,
            output_format: format_cell.output_format,
        };
        let declaration = RouteSidecarDeclaration {
            key,
            route_contract_variant: contract.variant,
            operation_id: contract.operation_id,
            input_fourcc: contract.input_format,
            output_fourcc: contract.output_format,
            path_kind: contract.path_kind,
        };
        match declarations.get(&key) {
            None => {
                declarations.insert(key, declaration);
            }
            Some(previous) if *previous == declaration => {}
            Some(_) => return Err(RouteSidecarError::ConflictingDeclaration { key }),
        }
    }
    Ok(declarations.into_values().collect())
}

fn key_for_myra_cell(cell: MyraMatrixCell) -> Result<RouteSidecarKey, RouteSidecarError> {
    let variants = MYRA_OPERATION_VARIANTS
        .iter()
        .filter(|variant| {
            variant.category == cell.category
                && variant.benchmark_operation == cell.benchmark_operation
                && variant.expected_format_cells().iter().any(|format_cell| {
                    format_cell.input_format == cell.input_format
                        && format_cell.output_format == cell.output_format
                })
        })
        .collect::<Vec<_>>();
    match variants.as_slice() {
        [] => Err(RouteSidecarError::UnknownMyraCell { cell }),
        [variant] => Ok(RouteSidecarKey {
            category: variant.category,
            public_crate: variant.public_target.crate_name,
            public_operation: variant.public_target.operation,
            configured_variant: variant.benchmark_operation,
            input_format: cell.input_format,
            output_format: cell.output_format,
        }),
        _ => Err(RouteSidecarError::AmbiguousMyraCell { cell }),
    }
}

/// Fail-closed collector for one optional runner sidecar.
#[derive(Debug)]
pub struct RouteSidecarCollector {
    profile: CompiledRouteProfile,
    expected: BTreeMap<RouteSidecarKey, RouteSidecarDeclaration>,
    observations: BTreeMap<RouteSidecarKey, SupportRouteTelemetry>,
}

impl RouteSidecarCollector {
    pub fn new(
        profile: CompiledRouteProfile,
        selected_cells: &[MyraMatrixCell],
        declarations: &[RouteSidecarDeclaration],
    ) -> Result<Self, RouteSidecarError> {
        let mut declared = BTreeMap::<RouteSidecarKey, RouteSidecarDeclaration>::new();
        for declaration in declarations {
            match declared.insert(declaration.key, *declaration) {
                None => {}
                Some(previous) if previous == *declaration => {
                    return Err(RouteSidecarError::DuplicateDeclaration {
                        key: declaration.key,
                    });
                }
                Some(_) => {
                    return Err(RouteSidecarError::ConflictingDeclaration {
                        key: declaration.key,
                    });
                }
            }
        }

        let mut expected = BTreeMap::new();
        let mut missing = BTreeSet::new();
        for &cell in selected_cells {
            let key = key_for_myra_cell(cell)?;
            match declared.get(&key) {
                Some(declaration) => {
                    expected.insert(key, *declaration);
                }
                None => {
                    missing.insert(key);
                }
            }
        }
        if !missing.is_empty() {
            return Err(RouteSidecarError::MissingDeclaration {
                keys: missing.into_iter().collect(),
            });
        }

        Ok(Self {
            profile,
            expected,
            observations: BTreeMap::new(),
        })
    }

    pub fn expected_count(&self) -> usize {
        self.expected.len()
    }

    pub fn observed_count(&self) -> usize {
        self.observations.len()
    }

    /// Records the post-sample metrics snapshot for exactly one configured
    /// cell. This performs no operation call and owns no timing primitive.
    pub fn record_metrics(
        &mut self,
        cell: MyraMatrixCell,
        metrics: &CvOperationMetrics,
    ) -> Result<(), RouteSidecarError> {
        let key = key_for_myra_cell(cell)?;
        let declaration = self
            .expected
            .get(&key)
            .ok_or(RouteSidecarError::UndeclaredTelemetry { key })?;
        let telemetry =
            SupportRouteTelemetry::from_metrics(metrics, declaration.route_contract_variant);
        self.record_telemetry(cell, telemetry)
    }

    pub fn record_telemetry(
        &mut self,
        cell: MyraMatrixCell,
        telemetry: SupportRouteTelemetry,
    ) -> Result<(), RouteSidecarError> {
        let key = key_for_myra_cell(cell)?;
        let declaration = self
            .expected
            .get(&key)
            .copied()
            .ok_or(RouteSidecarError::UndeclaredTelemetry { key })?;
        for (matches, field) in [
            (
                telemetry.variant == declaration.route_contract_variant,
                "configured route-contract variant",
            ),
            (
                telemetry.operation_id == declaration.operation_id,
                "operation id",
            ),
            (
                telemetry.input_format == Some(declaration.input_fourcc),
                "input format",
            ),
            (
                telemetry.output_format == Some(declaration.output_fourcc),
                "output format",
            ),
            (
                telemetry.selected_path == declaration.path_kind,
                "selected path",
            ),
        ] {
            if !matches {
                return Err(RouteSidecarError::TelemetryIdentityMismatch { key, field });
            }
        }

        let selected_backend =
            SupportBackendAxis::from_selected_backend(telemetry.selected_backend)
                .ok_or(RouteSidecarError::UnknownBackend { key })?;
        if !self.profile.backend_available(selected_backend) {
            return Err(RouteSidecarError::BackendNotCompiled {
                key,
                backend: telemetry.selected_backend,
            });
        }
        let selected_executor =
            SupportExecutorAxis::from_selected_parallelism(telemetry.selected_executor)
                .ok_or(RouteSidecarError::UnknownExecutor { key })?;
        let worker_count_valid = match selected_executor {
            SupportExecutorAxis::Serial => telemetry.worker_threads == 1,
            SupportExecutorAxis::Rayon => telemetry.worker_threads >= 2,
        };
        if !worker_count_valid {
            return Err(RouteSidecarError::InvalidWorkerCount {
                key,
                executor: telemetry.selected_executor,
                workers: telemetry.worker_threads,
            });
        }
        if selected_executor == SupportExecutorAxis::Rayon && !self.profile.rayon {
            return Err(RouteSidecarError::ExecutorNotCompiled {
                key,
                executor: telemetry.selected_executor,
            });
        }

        match self.observations.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(telemetry);
                Ok(())
            }
            Entry::Occupied(entry) if *entry.get() == telemetry => {
                Err(RouteSidecarError::DuplicateTelemetry { key })
            }
            Entry::Occupied(_) => Err(RouteSidecarError::ConflictingTelemetry { key }),
        }
    }

    pub fn finish_csv(&self) -> Result<String, RouteSidecarError> {
        let missing = self
            .expected
            .keys()
            .filter(|key| !self.observations.contains_key(key))
            .copied()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(RouteSidecarError::MissingTelemetry { keys: missing });
        }

        let profile = self.profile.label();
        let precedence = self.profile.backend_precedence();
        let mut output = String::new();
        push_csv_record(
            &mut output,
            &[
                "schema_version",
                "compiled_profile",
                "target_arch",
                "portable_simd_compiled",
                "x86_compiled",
                "neon_compiled",
                "rayon_compiled",
                "backend_precedence",
                "category",
                "public_crate",
                "public_operation",
                "configured_variant",
                "input_format",
                "output_format",
                "route_contract_variant",
                "operation_id",
                "selected_path",
                "selected_backend",
                "selected_backend_axis",
                "selected_executor",
                "worker_threads",
                "capture_phase",
                "capture_count",
                "timed",
                "coverage_evaluation",
            ],
        );
        for (key, telemetry) in &self.observations {
            let declaration = self
                .expected
                .get(key)
                .expect("observations are inserted only for expected declarations");
            let backend_axis =
                SupportBackendAxis::from_selected_backend(telemetry.selected_backend)
                    .expect("validated observations have a known backend");
            push_csv_record(
                &mut output,
                &[
                    "1".to_owned(),
                    profile.clone(),
                    self.profile.target_arch.to_owned(),
                    self.profile.portable_simd.to_string(),
                    self.profile.x86.to_string(),
                    self.profile.neon.to_string(),
                    self.profile.rayon.to_string(),
                    precedence.clone(),
                    key.category.to_owned(),
                    key.public_crate.to_owned(),
                    key.public_operation.to_owned(),
                    key.configured_variant.to_owned(),
                    key.input_format.to_owned(),
                    key.output_format.to_owned(),
                    declaration.route_contract_variant.to_owned(),
                    (telemetry.operation_id as u16).to_string(),
                    path_kind_label(telemetry.selected_path).to_owned(),
                    backend_kind_label(telemetry.selected_backend).to_owned(),
                    backend_axis.label().to_owned(),
                    parallelism_kind_label(telemetry.selected_executor).to_owned(),
                    telemetry.worker_threads.to_string(),
                    "post-samples-metrics-snapshot".to_owned(),
                    "1".to_owned(),
                    "false".to_owned(),
                    "not-evaluated".to_owned(),
                ],
            );
        }
        Ok(output)
    }
}

fn push_csv_record<T: AsRef<str>>(output: &mut String, fields: &[T]) {
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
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

#[cfg(test)]
mod binding_tests {
    use super::*;

    fn threshold_fixture() -> (
        super::super::SupportRouteContract,
        MyraRouteSidecarBinding,
        super::super::MyraOperationVariant,
    ) {
        let contract = super::super::threshold_difference_route_contracts()[0];
        let binding = *REGISTERED_MYRA_ROUTE_SIDECAR_BINDINGS
            .iter()
            .find(|binding| binding.public_operation == "threshold_difference")
            .expect("threshold binding");
        let variant = *MYRA_OPERATION_VARIANTS
            .iter()
            .find(|variant| {
                variant.public_target.crate_name == binding.public_crate
                    && variant.public_target.operation == binding.public_operation
                    && variant.benchmark_operation == binding.configured_variant
            })
            .expect("threshold Myra variant");
        (contract, binding, variant)
    }

    #[test]
    fn explicit_binding_join_fails_on_missing_and_ambiguous_bindings() {
        let (contract, binding, variant) = threshold_fixture();
        assert!(matches!(
            route_sidecar_declarations_from(&[contract], &[], &[variant]),
            Err(RouteSidecarError::MissingVariantBinding { .. })
        ));
        assert!(matches!(
            route_sidecar_declarations_from(&[contract], &[binding, binding], &[variant]),
            Err(RouteSidecarError::AmbiguousVariantBinding { .. })
        ));
    }

    #[test]
    fn explicit_binding_join_fails_on_missing_and_ambiguous_configured_variants() {
        let (contract, binding, variant) = threshold_fixture();
        let missing = MyraRouteSidecarBinding {
            configured_variant: "not_a_registered_myra_variant",
            ..binding
        };
        assert!(matches!(
            route_sidecar_declarations_from(&[contract], &[missing], &[variant]),
            Err(RouteSidecarError::MissingConfiguredVariant { .. })
        ));
        assert!(matches!(
            route_sidecar_declarations_from(&[contract], &[binding], &[variant, variant]),
            Err(RouteSidecarError::AmbiguousConfiguredVariant { .. })
        ));
    }

    #[test]
    fn explicit_binding_join_fails_when_the_configured_format_cell_is_missing() {
        let (mut contract, binding, variant) = threshold_fixture();
        contract.input_format = FourCc::MJPG;
        assert!(matches!(
            route_sidecar_declarations_from(&[contract], &[binding], &[variant]),
            Err(RouteSidecarError::MissingConfiguredFormatCell {
                input_format: FourCc::MJPG,
                ..
            })
        ));
    }
}
