use super::*;

#[derive(Clone, Copy)]
pub(crate) struct BenchReportContext<'a> {
    pub(crate) row: &'a SupportMatrixRow,
    pub(crate) size: BenchFrameSize,
    pub(crate) iterations: u64,
    pub(crate) setup_elapsed_ns: u128,
    pub(crate) start: Instant,
    pub(crate) checksum: u64,
}

impl<'a> BenchReportContext<'a> {
    pub(crate) fn new(
        row: &'a SupportMatrixRow,
        size: BenchFrameSize,
        iterations: u64,
        setup_elapsed_ns: u128,
        start: Instant,
        checksum: u64,
    ) -> Self {
        Self {
            row,
            size,
            iterations,
            setup_elapsed_ns,
            start,
            checksum,
        }
    }
}

pub(crate) fn finish_report(
    context: BenchReportContext<'_>,
    metrics: &CvOperationMetrics,
) -> Result<BenchReport, EidosError> {
    finish_report_with_extra_retained(context, metrics, 0)
}

pub(crate) fn finish_report_with_extra_retained(
    context: BenchReportContext<'_>,
    metrics: &CvOperationMetrics,
    extra_retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(context.checksum);
    let operation_elapsed_ns = context.start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            context.row.crate_name,
            context.row.operation,
            format_label(context.row.input_format),
            context.size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(context.row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations: context.iterations,
            setup_elapsed_ns: context.setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: context
                .setup_elapsed_ns
                .saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: metrics.counters.scratch_high_water_bytes,
            retained_buffer_bytes: retained_buffer_bytes(metrics)
                .saturating_add(extra_retained_buffer_bytes),
        },
        metrics_enabled: true,
        operation_metrics: Some(metrics.clone()),
    })
}

pub(crate) fn finish_report_with_retained_override(
    context: BenchReportContext<'_>,
    metrics: &CvOperationMetrics,
    retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(context.checksum);
    let operation_elapsed_ns = context.start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            context.row.crate_name,
            context.row.operation,
            format_label(context.row.input_format),
            context.size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(context.row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations: context.iterations,
            setup_elapsed_ns: context.setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: context
                .setup_elapsed_ns
                .saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: metrics.counters.scratch_high_water_bytes,
            retained_buffer_bytes,
        },
        metrics_enabled: true,
        operation_metrics: Some(metrics.clone()),
    })
}

pub(crate) fn finish_report_with_scratch(
    context: BenchReportContext<'_>,
    scratch_high_water_bytes: usize,
) -> Result<BenchReport, EidosError> {
    finish_report_with_memory(context, scratch_high_water_bytes, 0)
}

pub(crate) fn finish_report_with_memory(
    context: BenchReportContext<'_>,
    scratch_high_water_bytes: usize,
    retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    finish_report_with_optional_metrics_and_memory(
        context,
        None,
        scratch_high_water_bytes,
        retained_buffer_bytes,
    )
}

/// Finishes a catalog-runner report while retaining its explicitly measured
/// memory values and, when available, the operation's runtime telemetry.
///
/// Catalog runners often have more complete scratch/retained measurements than
/// an operation's generic metrics counters (for example, output-owned pyramid
/// storage). Those values must remain authoritative when telemetry is attached.
pub(crate) fn finish_report_with_optional_metrics_and_memory(
    context: BenchReportContext<'_>,
    operation_metrics: Option<CvOperationMetrics>,
    scratch_high_water_bytes: usize,
    retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(context.checksum);
    let operation_elapsed_ns = context.start.elapsed().as_nanos();
    let metrics_enabled = operation_metrics.is_some();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            context.row.crate_name,
            context.row.operation,
            format_label(context.row.input_format),
            context.size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(context.row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations: context.iterations,
            setup_elapsed_ns: context.setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: context
                .setup_elapsed_ns
                .saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes,
            retained_buffer_bytes,
        },
        metrics_enabled,
        operation_metrics,
    })
}

fn retained_buffer_bytes(metrics: &CvOperationMetrics) -> usize {
    metrics
        .events
        .iter()
        .filter(|event| event.kind == eidos_core::CvEventKind::SelectedLabelStorage)
        .map(|event| event.b as usize)
        .max()
        .unwrap_or(0)
}
