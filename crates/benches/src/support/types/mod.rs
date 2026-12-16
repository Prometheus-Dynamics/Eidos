pub(crate) use crate::{
    BenchCacheMode, BenchFrameSize, BenchInputFixture, BenchMeasurement, BenchReport,
    BenchReusePolicy, FixtureFormat, current_input_fixture, detect_hardware_info,
    deterministic_frame_fixture, selected_harness, with_input_fixture,
};
pub(crate) use eidos_color::*;
pub(crate) use eidos_contour::{ContourFinder, ContourFinderArgs, ContourTraceAlgorithm};
pub(crate) use eidos_core::{
    CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics, CvPathDeclaration,
    CvPathKind, EidosError, FourCc, HeatMapFrame, LumaFrame, MaskFrame, MotionMask,
};
pub(crate) use eidos_filter::*;
pub(crate) use eidos_frame::{LumaPolicy, luma_source};
pub(crate) use eidos_geometry::*;
pub(crate) use eidos_mask::*;
pub(crate) use eidos_motion::*;
pub(crate) use std::collections::BTreeSet;
pub(crate) use std::hint::black_box;
pub(crate) use std::mem::size_of;
pub(crate) use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportMatrixRow {
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub operation_id: CvOperationId,
    pub input_format: FourCc,
    pub output_format: FourCc,
    pub path_kind: CvPathKind,
    pub input_reads_per_pixel: u8,
    pub output_writes_per_pixel: u8,
    pub materializes_intermediate: bool,
    pub expects_scratch: bool,
    pub benchmarkable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportBenchmarkReport {
    pub row: SupportMatrixRow,
    pub report: BenchReport,
    pub input_fixture: BenchInputFixture,
}

/// Backend and executor gates compiled into the benchmark harness.
///
/// These are deliberately separate from observed capabilities: enabling a
/// feature only makes a route eligible, while an observed capability requires
/// an operation smoke run to select that route in its metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompiledSupportCapabilities {
    pub scalar: bool,
    pub portable_simd: bool,
    pub x86: bool,
    pub neon: bool,
    pub rvv: bool,
    pub neon_armv7: bool,
    pub serial: bool,
    pub rayon: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportKernelCapability {
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub input_format: FourCc,
    pub output_format: FourCc,
    pub path_kind: CvPathKind,
    pub backend: eidos_core::CvBackendKind,
    pub observations: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportExecutorCapability {
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub input_format: FourCc,
    pub output_format: FourCc,
    pub path_kind: CvPathKind,
    pub parallelism: eidos_core::CvParallelismKind,
    pub worker_threads: u16,
    pub observations: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportExecutionCapability {
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub input_format: FourCc,
    pub output_format: FourCc,
    pub path_kind: CvPathKind,
    pub backend: eidos_core::CvBackendKind,
    pub parallelism: eidos_core::CvParallelismKind,
    pub worker_threads: u16,
    pub observations: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SupportCapabilityAxisStatus {
    Observed = 0,
    Unreported = 1,
    Rejected = 2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportCapabilityGap {
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub input_format: FourCc,
    pub output_format: FourCc,
    pub path_kind: CvPathKind,
    /// Whether runtime operation/path/format telemetry identifies this row.
    pub identity: SupportCapabilityAxisStatus,
    pub kernel: SupportCapabilityAxisStatus,
    pub executor: SupportCapabilityAxisStatus,
    pub observations: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SupportTelemetryCoverage {
    pub reports: usize,
    pub metrics_reports: usize,
    pub kernel_reports: usize,
    pub executor_reports: usize,
    pub complete_reports: usize,
    pub rejected_identity_reports: usize,
    pub rejected_kernel_reports: usize,
    pub rejected_executor_reports: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportCapabilityInventory {
    pub compiled: CompiledSupportCapabilities,
    pub kernels: Vec<SupportKernelCapability>,
    pub executors: Vec<SupportExecutorCapability>,
    pub executions: Vec<SupportExecutionCapability>,
    pub gaps: Vec<SupportCapabilityGap>,
    pub coverage: SupportTelemetryCoverage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationSupportSummary {
    pub crate_name: &'static str,
    pub operation: &'static str,
    pub cells: Vec<FormatSupportCell>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatSupportCell {
    pub format: FourCc,
    pub status: FormatSupportStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatSupportStatus {
    Unsupported,
    Native,
    Costly,
    NotApplicable,
}
