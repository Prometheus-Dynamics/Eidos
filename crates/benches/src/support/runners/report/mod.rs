use super::*;
pub(crate) fn finish_report(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    metrics: &CvOperationMetrics,
) -> Result<BenchReport, EidosError> {
    finish_report_with_extra_retained(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        metrics,
        0,
    )
}

pub(crate) fn finish_report_with_extra_retained(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    metrics: &CvOperationMetrics,
    extra_retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            row.crate_name,
            row.operation,
            format_label(row.input_format),
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: metrics.counters.scratch_high_water_bytes,
            retained_buffer_bytes: retained_buffer_bytes(metrics)
                .saturating_add(extra_retained_buffer_bytes),
        },
        metrics_enabled: true,
        operation_metrics: Some(metrics.clone()),
    })
}

pub(crate) fn finish_report_with_retained_override(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    metrics: &CvOperationMetrics,
    retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            row.crate_name,
            row.operation,
            format_label(row.input_format),
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes: metrics.counters.scratch_high_water_bytes,
            retained_buffer_bytes,
        },
        metrics_enabled: true,
        operation_metrics: Some(metrics.clone()),
    })
}

pub(crate) fn finish_report_with_scratch(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    scratch_high_water_bytes: usize,
) -> Result<BenchReport, EidosError> {
    finish_report_with_memory(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        scratch_high_water_bytes,
        0,
    )
}

pub(crate) fn finish_report_with_memory(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    scratch_high_water_bytes: usize,
    retained_buffer_bytes: usize,
) -> Result<BenchReport, EidosError> {
    black_box(checksum);
    let operation_elapsed_ns = start.elapsed().as_nanos();
    Ok(BenchReport {
        harness: selected_harness(),
        scenario: crate::BenchScenario::new(
            row.crate_name,
            row.operation,
            format_label(row.input_format),
            size,
            "tight",
            BenchReusePolicy::ReuseOperation,
        )
        .with_input_fixture(current_input_fixture())
        .with_output_format(format_label(row.output_format)),
        hardware: detect_hardware_info(),
        measurement: BenchMeasurement {
            iterations,
            setup_elapsed_ns,
            operation_elapsed_ns,
            elapsed_ns: setup_elapsed_ns.saturating_add(operation_elapsed_ns),
            scratch_high_water_bytes,
            retained_buffer_bytes,
        },
        metrics_enabled: false,
        operation_metrics: None,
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
