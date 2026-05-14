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
