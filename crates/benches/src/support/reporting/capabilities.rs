use super::*;
use eidos_core::{CvBackendKind, CvParallelismKind};
use std::collections::BTreeMap;

type KernelKey = (&'static str, &'static str, u32, u32, u8, u8);
type ExecutorKey = (&'static str, &'static str, u32, u32, u8, u8, u16);
type ExecutionKey = (&'static str, &'static str, u32, u32, u8, u8, u8, u16);
type GapKey = (&'static str, &'static str, u32, u32, u8, u8, u8, u8);

#[derive(Clone, Copy)]
struct ClassifiedRouteObservation {
    metrics_reported: bool,
    identity: SupportCapabilityAxisStatus,
    kernel: SupportCapabilityAxisStatus,
    executor: SupportCapabilityAxisStatus,
    backend: CvBackendKind,
    parallelism: CvParallelismKind,
    worker_threads: u16,
}

pub const fn compiled_support_capabilities() -> CompiledSupportCapabilities {
    CompiledSupportCapabilities {
        scalar: true,
        portable_simd: cfg!(feature = "simd"),
        x86: cfg!(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        )),
        neon: cfg!(all(feature = "neon", target_arch = "aarch64")),
        rvv: cfg!(all(feature = "rvv", target_arch = "riscv64")),
        neon_armv7: cfg!(all(
            feature = "neon",
            target_arch = "arm",
            target_os = "linux"
        )),
        serial: true,
        rayon: cfg!(feature = "rayon"),
    }
}

/// Returns whether this benchmark build could legally select `backend`.
///
/// Runtime telemetry is still required before the backend is reported as an
/// operation capability. In particular, host CPU detection alone never makes
/// an x86 or NEON capability visible when the corresponding feature is absent.
pub const fn support_backend_is_compiled(backend: CvBackendKind) -> bool {
    let compiled = compiled_support_capabilities();
    match backend {
        CvBackendKind::Unknown => false,
        CvBackendKind::Scalar | CvBackendKind::ScalarSpecialized => compiled.scalar,
        CvBackendKind::PortableSimd => compiled.portable_simd,
        CvBackendKind::X86Sse2
        | CvBackendKind::X86Ssse3
        | CvBackendKind::X86Sse41
        | CvBackendKind::X86Avx2 => compiled.x86,
        CvBackendKind::Neon => compiled.neon,
        CvBackendKind::Rvv => cfg!(all(feature = "rvv", target_arch = "riscv64")),
        CvBackendKind::NeonArmv7 => compiled.neon_armv7,
    }
}

pub const fn support_executor_is_compiled(parallelism: CvParallelismKind) -> bool {
    let compiled = compiled_support_capabilities();
    match parallelism {
        CvParallelismKind::Unknown => false,
        CvParallelismKind::Serial => compiled.serial,
        CvParallelismKind::Rayon => compiled.rayon,
    }
}

/// Checks both the compile/target gate and the runtime CPU prerequisite.
pub fn support_backend_is_available(backend: CvBackendKind) -> bool {
    if !support_backend_is_compiled(backend) {
        return false;
    }
    match backend {
        CvBackendKind::PortableSimd => portable_simd_backend_is_available(),
        CvBackendKind::X86Sse2
        | CvBackendKind::X86Ssse3
        | CvBackendKind::X86Sse41
        | CvBackendKind::X86Avx2 => x86_backend_is_available(backend),
        CvBackendKind::Neon => neon_backend_is_available(),
        CvBackendKind::Rvv => rvv_backend_is_available(),
        CvBackendKind::NeonArmv7 => neon_armv7_backend_is_available(),
        CvBackendKind::Unknown => false,
        CvBackendKind::Scalar | CvBackendKind::ScalarSpecialized => true,
    }
}

/// Builds an operation capability inventory exclusively from selected runtime
/// metrics. Feature and target gates reject impossible observations, and rows
/// without telemetry contribute to coverage counts rather than guessed paths.
pub fn observed_support_capabilities(
    reports: &[SupportBenchmarkReport],
) -> SupportCapabilityInventory {
    let mut coverage = SupportTelemetryCoverage {
        reports: reports.len(),
        ..SupportTelemetryCoverage::default()
    };
    let mut kernels = BTreeMap::<KernelKey, SupportKernelCapability>::new();
    let mut executors = BTreeMap::<ExecutorKey, SupportExecutorCapability>::new();
    let mut executions = BTreeMap::<ExecutionKey, SupportExecutionCapability>::new();
    let mut gaps = BTreeMap::<GapKey, SupportCapabilityGap>::new();

    for report in reports {
        let observation = classify_route_observation(report);
        if !observation.metrics_reported {
            insert_gap(
                &mut gaps,
                report,
                observation.identity,
                observation.kernel,
                observation.executor,
            );
            continue;
        }
        coverage.metrics_reports += 1;

        if observation.identity != SupportCapabilityAxisStatus::Observed {
            coverage.rejected_identity_reports += 1;
            insert_gap(
                &mut gaps,
                report,
                observation.identity,
                observation.kernel,
                observation.executor,
            );
            continue;
        }

        match observation.kernel {
            SupportCapabilityAxisStatus::Observed => {
                coverage.kernel_reports += 1;
                insert_kernel(&mut kernels, report, observation.backend);
            }
            SupportCapabilityAxisStatus::Rejected => coverage.rejected_kernel_reports += 1,
            SupportCapabilityAxisStatus::Unreported => {}
        }
        match observation.executor {
            SupportCapabilityAxisStatus::Observed => {
                coverage.executor_reports += 1;
                insert_executor(
                    &mut executors,
                    report,
                    observation.parallelism,
                    observation.worker_threads,
                );
            }
            SupportCapabilityAxisStatus::Rejected => coverage.rejected_executor_reports += 1,
            SupportCapabilityAxisStatus::Unreported => {}
        }

        if observation.kernel == SupportCapabilityAxisStatus::Observed
            && observation.executor == SupportCapabilityAxisStatus::Observed
        {
            coverage.complete_reports += 1;
            insert_execution(
                &mut executions,
                report,
                observation.backend,
                observation.parallelism,
                observation.worker_threads,
            );
        } else {
            insert_gap(
                &mut gaps,
                report,
                observation.identity,
                observation.kernel,
                observation.executor,
            );
        }
    }

    SupportCapabilityInventory {
        compiled: compiled_support_capabilities(),
        kernels: kernels.into_values().collect(),
        executors: executors.into_values().collect(),
        executions: executions.into_values().collect(),
        gaps: gaps.into_values().collect(),
        coverage,
    }
}

pub fn support_capabilities_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let inventory = observed_support_capabilities(reports);
    let compiled = inventory.compiled;
    let coverage = inventory.coverage;
    let mut out = String::new();

    out.push_str("# Eidos Observed Operation Capabilities\n\n");
    out.push_str("Kernel backend and executor are independent axes. Operation rows below come only from runtime `selected_backend` and `selected_parallelism` telemetry, hard-gated by this build's Cargo features, target architecture, and runtime CPU prerequisites. An enabled build gate is not itself evidence that an operation used that route.\n\n");
    out.push_str("## Build Route Gates\n\n");
    out.push_str("| Axis | Route | Enabled |\n");
    out.push_str("| --- | --- | :---: |\n");
    push_gate(&mut out, "kernel", "scalar", compiled.scalar);
    push_gate(&mut out, "kernel", "portable-simd", compiled.portable_simd);
    push_gate(&mut out, "kernel", "x86", compiled.x86);
    push_gate(&mut out, "kernel", "neon", compiled.neon);
    push_gate(&mut out, "kernel", "rvv", compiled.rvv);
    push_gate(&mut out, "kernel", "neon-armv7", compiled.neon_armv7);
    push_gate(&mut out, "executor", "serial", compiled.serial);
    push_gate(&mut out, "executor", "rayon", compiled.rayon);

    out.push_str("\n## Telemetry Coverage\n\n");
    out.push_str("| Reports | Metrics | Identity matched | Identity rejected | Kernel observed | Kernel unreported | Executor observed | Executor unreported | Complete combinations | Rejected kernel telemetry | Rejected executor telemetry |\n");
    out.push_str(
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let identity_matched = coverage
        .metrics_reports
        .saturating_sub(coverage.rejected_identity_reports);
    let kernel_unreported = coverage
        .metrics_reports
        .saturating_sub(coverage.rejected_identity_reports)
        .saturating_sub(coverage.kernel_reports + coverage.rejected_kernel_reports);
    let executor_unreported = coverage
        .metrics_reports
        .saturating_sub(coverage.rejected_identity_reports)
        .saturating_sub(coverage.executor_reports + coverage.rejected_executor_reports);
    out.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
        coverage.reports,
        coverage.metrics_reports,
        identity_matched,
        coverage.rejected_identity_reports,
        coverage.kernel_reports,
        kernel_unreported,
        coverage.executor_reports,
        executor_unreported,
        coverage.complete_reports,
        coverage.rejected_kernel_reports,
        coverage.rejected_executor_reports,
    ));
    out.push_str("\nUnobserved axes are instrumentation gaps, not scalar fallbacks. Identity rejection means runtime operation, input/output format, or selected path did not match the catalog row; those reports never contribute capabilities. Backend/executor rejection means telemetry selected a route unavailable for this build/CPU or reported zero workers.\n\n");

    out.push_str("## Telemetry Gaps\n\n");
    out.push_str("| Crate | Operation | Input | Output | Path | Row identity | Kernel telemetry | Executor telemetry | Observations |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | ---: |\n");
    for gap in &inventory.gaps {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            gap.crate_name,
            gap.operation,
            fourcc_label(gap.input_format),
            fourcc_label(gap.output_format),
            path_kind_label(gap.path_kind),
            axis_status_label(gap.identity),
            axis_status_label(gap.kernel),
            axis_status_label(gap.executor),
            gap.observations,
        ));
    }
    out.push('\n');

    out.push_str("## Observed Kernel Capabilities\n\n");
    out.push_str("| Crate | Operation | Input | Output | Path | Kernel backend | Observations |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | ---: |\n");
    for capability in &inventory.kernels {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            capability.crate_name,
            capability.operation,
            fourcc_label(capability.input_format),
            fourcc_label(capability.output_format),
            path_kind_label(capability.path_kind),
            backend_kind_label(capability.backend),
            capability.observations,
        ));
    }

    out.push_str("\n## Observed Executor Capabilities\n\n");
    out.push_str(
        "| Crate | Operation | Input | Output | Path | Executor | Workers | Observations |\n",
    );
    out.push_str("| --- | --- | --- | --- | --- | --- | ---: | ---: |\n");
    for capability in &inventory.executors {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            capability.crate_name,
            capability.operation,
            fourcc_label(capability.input_format),
            fourcc_label(capability.output_format),
            path_kind_label(capability.path_kind),
            parallelism_kind_label(capability.parallelism),
            capability.worker_threads,
            capability.observations,
        ));
    }

    out.push_str("\n## Observed Backend + Executor Combinations\n\n");
    out.push_str("| Crate | Operation | Input | Output | Path | Kernel backend | Executor | Workers | Observations |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | ---: | ---: |\n");
    for capability in &inventory.executions {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            capability.crate_name,
            capability.operation,
            fourcc_label(capability.input_format),
            fourcc_label(capability.output_format),
            path_kind_label(capability.path_kind),
            backend_kind_label(capability.backend),
            parallelism_kind_label(capability.parallelism),
            capability.worker_threads,
            capability.observations,
        ));
    }
    out
}

/// Stable, machine-readable view of fully observed backend/executor pairs.
pub fn support_capabilities_csv(reports: &[SupportBenchmarkReport]) -> String {
    let inventory = observed_support_capabilities(reports);
    let compiled = inventory.compiled;
    let mut out = String::from(
        "target_arch,portable_simd_gate,x86_gate,neon_gate,rayon_gate,crate,operation,input_format,output_format,path,kernel_backend,executor,worker_threads,observations\n",
    );
    for capability in inventory.executions {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            std::env::consts::ARCH,
            compiled.portable_simd,
            compiled.x86,
            compiled.neon,
            compiled.rayon,
            capability.crate_name,
            capability.operation,
            fourcc_label(capability.input_format),
            fourcc_label(capability.output_format),
            path_kind_label(capability.path_kind),
            backend_kind_label(capability.backend),
            parallelism_kind_label(capability.parallelism),
            capability.worker_threads,
            capability.observations,
        ));
    }
    out
}

/// Machine-readable, lossless runtime-route evidence for every supplied
/// benchmark report. Unlike `support_capabilities_csv`, this intentionally
/// retains identity mismatches and unreported/rejected backend or executor
/// axes so a feature-profile matrix cannot silently turn gaps into fallbacks.
pub fn support_route_observations_csv(reports: &[SupportBenchmarkReport]) -> String {
    let compiled = compiled_support_capabilities();
    let mut out = String::from(
        "target_arch,portable_simd_gate,x86_gate,neon_gate,rayon_gate,crate,operation,input_format,output_format,path,fixture,width,height,metrics_status,identity_status,kernel_status,executor_status,runtime_operation_id,runtime_input_format,runtime_output_format,runtime_path,selected_backend,selected_parallelism,worker_threads\n",
    );
    for report in reports {
        let observation = classify_route_observation(report);
        let metrics = report.report.operation_metrics.as_ref();
        let runtime_operation_id = metrics
            .map(|metrics| (metrics.operation_id as u16).to_string())
            .unwrap_or_else(|| "-".to_string());
        let runtime_input = metrics
            .and_then(|metrics| metrics.input_format)
            .map(fourcc_label)
            .unwrap_or_else(|| "-".to_string());
        let runtime_output = metrics
            .and_then(|metrics| metrics.output_format)
            .map(fourcc_label)
            .unwrap_or_else(|| "-".to_string());
        let runtime_path = metrics
            .map(|metrics| path_kind_label(metrics.selected_path))
            .unwrap_or("-");
        let backend = metrics
            .map(|metrics| backend_kind_label(metrics.selected_backend))
            .unwrap_or("-");
        let executor = metrics
            .map(|metrics| parallelism_kind_label(metrics.selected_parallelism))
            .unwrap_or("-");
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            std::env::consts::ARCH,
            compiled.portable_simd,
            compiled.x86,
            compiled.neon,
            compiled.rayon,
            report.row.crate_name,
            report.row.operation,
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            path_kind_label(report.row.path_kind),
            report.input_fixture.label(),
            report.report.scenario.size.width,
            report.report.scenario.size.height,
            if observation.metrics_reported {
                "reported"
            } else {
                "unreported"
            },
            axis_status_label(observation.identity),
            axis_status_label(observation.kernel),
            axis_status_label(observation.executor),
            runtime_operation_id,
            runtime_input,
            runtime_output,
            runtime_path,
            backend,
            executor,
            observation.worker_threads,
        ));
    }
    out
}

pub(crate) fn observed_backend_label(report: &SupportBenchmarkReport) -> &'static str {
    let Some(metrics) = report.report.operation_metrics.as_ref() else {
        return "unreported";
    };
    if !metrics_identify_row(report, metrics) {
        return "rejected-row-mismatch";
    }
    let backend = metrics.selected_backend;
    if backend == CvBackendKind::Unknown {
        "unreported"
    } else if support_backend_is_available(backend) {
        backend_kind_label(backend)
    } else {
        "rejected-unavailable"
    }
}

pub(crate) fn observed_executor_label(report: &SupportBenchmarkReport) -> &'static str {
    let Some(metrics) = report.report.operation_metrics.as_ref() else {
        return "unreported";
    };
    if !metrics_identify_row(report, metrics) {
        return "rejected-row-mismatch";
    }
    let executor = metrics.selected_parallelism;
    if executor == CvParallelismKind::Unknown {
        "unreported"
    } else if !support_executor_is_compiled(executor) || metrics.worker_threads == 0 {
        "rejected-unavailable"
    } else {
        parallelism_kind_label(executor)
    }
}

pub(crate) fn observed_worker_threads_label(report: &SupportBenchmarkReport) -> String {
    let Some(metrics) = report.report.operation_metrics.as_ref() else {
        return "-".to_string();
    };
    if !metrics_identify_row(report, metrics)
        || metrics.selected_parallelism == CvParallelismKind::Unknown
        || !support_executor_is_compiled(metrics.selected_parallelism)
        || metrics.worker_threads == 0
    {
        "-".to_string()
    } else {
        metrics.worker_threads.to_string()
    }
}

const fn backend_kind_label(backend: CvBackendKind) -> &'static str {
    match backend {
        CvBackendKind::Unknown => "unknown",
        CvBackendKind::Scalar => "scalar",
        CvBackendKind::ScalarSpecialized => "scalar-specialized",
        CvBackendKind::PortableSimd => "portable-simd",
        CvBackendKind::X86Sse2 => "x86-sse2",
        CvBackendKind::X86Ssse3 => "x86-ssse3",
        CvBackendKind::X86Sse41 => "x86-sse4.1",
        CvBackendKind::X86Avx2 => "x86-avx2",
        CvBackendKind::Neon => "neon",
        CvBackendKind::Rvv => "rvv",
        CvBackendKind::NeonArmv7 => "neon-armv7",
    }
}

const fn parallelism_kind_label(parallelism: CvParallelismKind) -> &'static str {
    match parallelism {
        CvParallelismKind::Unknown => "unknown",
        CvParallelismKind::Serial => "serial",
        CvParallelismKind::Rayon => "rayon",
    }
}

const fn path_kind_label(path: CvPathKind) -> &'static str {
    match path {
        CvPathKind::Unsupported => "unsupported",
        CvPathKind::Native => "native",
        CvPathKind::DerivedLuma => "derived-luma",
        CvPathKind::Converted => "converted",
        CvPathKind::MaterializedIntermediate => "materialized-intermediate",
    }
}

const fn axis_status_label(status: SupportCapabilityAxisStatus) -> &'static str {
    match status {
        SupportCapabilityAxisStatus::Observed => "observed",
        SupportCapabilityAxisStatus::Unreported => "unreported",
        SupportCapabilityAxisStatus::Rejected => "rejected",
    }
}

fn push_gate(out: &mut String, axis: &str, route: &str, enabled: bool) {
    out.push_str(&format!(
        "| {axis} | {route} | {} |\n",
        if enabled { "yes" } else { "no" }
    ));
}

fn metrics_identify_row(
    report: &SupportBenchmarkReport,
    metrics: &eidos_core::CvOperationMetrics,
) -> bool {
    metrics.operation_id == report.row.operation_id
        && metrics.input_format == Some(report.row.input_format)
        && metrics.output_format == Some(report.row.output_format)
        && metrics.selected_path == report.row.path_kind
}

fn classify_route_observation(report: &SupportBenchmarkReport) -> ClassifiedRouteObservation {
    let Some(metrics) = report.report.operation_metrics.as_ref() else {
        return ClassifiedRouteObservation {
            metrics_reported: false,
            identity: SupportCapabilityAxisStatus::Unreported,
            kernel: SupportCapabilityAxisStatus::Unreported,
            executor: SupportCapabilityAxisStatus::Unreported,
            backend: CvBackendKind::Unknown,
            parallelism: CvParallelismKind::Unknown,
            worker_threads: 0,
        };
    };
    if !metrics_identify_row(report, metrics) {
        return ClassifiedRouteObservation {
            metrics_reported: true,
            identity: SupportCapabilityAxisStatus::Rejected,
            kernel: SupportCapabilityAxisStatus::Unreported,
            executor: SupportCapabilityAxisStatus::Unreported,
            backend: metrics.selected_backend,
            parallelism: metrics.selected_parallelism,
            worker_threads: metrics.worker_threads,
        };
    }
    let kernel = if metrics.selected_backend == CvBackendKind::Unknown {
        SupportCapabilityAxisStatus::Unreported
    } else if support_backend_is_available(metrics.selected_backend) {
        SupportCapabilityAxisStatus::Observed
    } else {
        SupportCapabilityAxisStatus::Rejected
    };
    let executor = if metrics.selected_parallelism == CvParallelismKind::Unknown {
        SupportCapabilityAxisStatus::Unreported
    } else if support_executor_is_compiled(metrics.selected_parallelism)
        && metrics.worker_threads > 0
    {
        SupportCapabilityAxisStatus::Observed
    } else {
        SupportCapabilityAxisStatus::Rejected
    };
    ClassifiedRouteObservation {
        metrics_reported: true,
        identity: SupportCapabilityAxisStatus::Observed,
        kernel,
        executor,
        backend: metrics.selected_backend,
        parallelism: metrics.selected_parallelism,
        worker_threads: metrics.worker_threads,
    }
}

fn portable_simd_backend_is_available() -> bool {
    #[cfg(feature = "simd")]
    {
        eidos_frame::row_kernels::simd::is_hardware_accelerated()
    }
    #[cfg(not(feature = "simd"))]
    {
        false
    }
}

fn x86_backend_is_available(backend: CvBackendKind) -> bool {
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let required = match backend {
            CvBackendKind::X86Sse2 => eidos_core::X86Feature::Sse2,
            CvBackendKind::X86Ssse3 => eidos_core::X86Feature::Ssse3,
            CvBackendKind::X86Sse41 => eidos_core::X86Feature::Sse41,
            CvBackendKind::X86Avx2 => eidos_core::X86Feature::Avx2,
            _ => return false,
        };
        eidos_core::detected_x86_features().supports(required)
    }
    #[cfg(not(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))))]
    {
        let _ = backend;
        false
    }
}

fn rvv_backend_is_available() -> bool {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        eidos_frame::rvv::available()
    }
    #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
    {
        false
    }
}

fn neon_armv7_backend_is_available() -> bool {
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    {
        eidos_frame::armv7::available()
    }
    #[cfg(not(all(feature = "neon", target_arch = "arm", target_os = "linux")))]
    {
        false
    }
}

fn neon_backend_is_available() -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        false
    }
}

fn insert_kernel(
    kernels: &mut BTreeMap<KernelKey, SupportKernelCapability>,
    report: &SupportBenchmarkReport,
    backend: CvBackendKind,
) {
    let row = &report.row;
    let key = (
        row.crate_name,
        row.operation,
        row.input_format.to_u32(),
        row.output_format.to_u32(),
        row.path_kind as u8,
        backend as u8,
    );
    kernels
        .entry(key)
        .and_modify(|capability| capability.observations += 1)
        .or_insert_with(|| SupportKernelCapability {
            crate_name: row.crate_name,
            operation: row.operation,
            input_format: row.input_format,
            output_format: row.output_format,
            path_kind: row.path_kind,
            backend,
            observations: 1,
        });
}

fn insert_executor(
    executors: &mut BTreeMap<ExecutorKey, SupportExecutorCapability>,
    report: &SupportBenchmarkReport,
    parallelism: CvParallelismKind,
    worker_threads: u16,
) {
    let row = &report.row;
    let key = (
        row.crate_name,
        row.operation,
        row.input_format.to_u32(),
        row.output_format.to_u32(),
        row.path_kind as u8,
        parallelism as u8,
        worker_threads,
    );
    executors
        .entry(key)
        .and_modify(|capability| capability.observations += 1)
        .or_insert_with(|| SupportExecutorCapability {
            crate_name: row.crate_name,
            operation: row.operation,
            input_format: row.input_format,
            output_format: row.output_format,
            path_kind: row.path_kind,
            parallelism,
            worker_threads,
            observations: 1,
        });
}

fn insert_execution(
    executions: &mut BTreeMap<ExecutionKey, SupportExecutionCapability>,
    report: &SupportBenchmarkReport,
    backend: CvBackendKind,
    parallelism: CvParallelismKind,
    worker_threads: u16,
) {
    let row = &report.row;
    let key = (
        row.crate_name,
        row.operation,
        row.input_format.to_u32(),
        row.output_format.to_u32(),
        row.path_kind as u8,
        backend as u8,
        parallelism as u8,
        worker_threads,
    );
    executions
        .entry(key)
        .and_modify(|capability| capability.observations += 1)
        .or_insert_with(|| SupportExecutionCapability {
            crate_name: row.crate_name,
            operation: row.operation,
            input_format: row.input_format,
            output_format: row.output_format,
            path_kind: row.path_kind,
            backend,
            parallelism,
            worker_threads,
            observations: 1,
        });
}

fn insert_gap(
    gaps: &mut BTreeMap<GapKey, SupportCapabilityGap>,
    report: &SupportBenchmarkReport,
    identity: SupportCapabilityAxisStatus,
    kernel: SupportCapabilityAxisStatus,
    executor: SupportCapabilityAxisStatus,
) {
    let row = &report.row;
    let key = (
        row.crate_name,
        row.operation,
        row.input_format.to_u32(),
        row.output_format.to_u32(),
        row.path_kind as u8,
        identity as u8,
        kernel as u8,
        executor as u8,
    );
    gaps.entry(key)
        .and_modify(|gap| gap.observations += 1)
        .or_insert_with(|| SupportCapabilityGap {
            crate_name: row.crate_name,
            operation: row.operation,
            input_format: row.input_format,
            output_format: row.output_format,
            path_kind: row.path_kind,
            identity,
            kernel,
            executor,
            observations: 1,
        });
}
