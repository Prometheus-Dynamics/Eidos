use super::capabilities::{
    observed_backend_label, observed_executor_label, observed_worker_threads_label,
};
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub fn support_benchmarks_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Support Matrix Benchmarks\n\n");
    out.push_str("| Crate | Operation | Method | Tag | Fixture | Input | Output | Path | Path Cost | Observed Kernel | Observed Executor | Workers | Size | Iterations | Time/iter | Total op time | Metrics path | Scratch | Scratch Class | Retained Buffers |\n");
    out.push_str(
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---: | --- | ---: | ---: | ---: | --- | ---: | --- | ---: |\n",
    );
    for report in reports {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {:?} | {} | {} | {} | {} | {}x{} | {} | {} | {} | {} | {} | {} | {} |\n",
            report.row.crate_name,
            report.row.operation,
            operation_method(report.row.crate_name, report.row.operation),
            operation_tag(&report.row),
            report.input_fixture.label(),
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            report.row.path_kind,
            path_cost_label(report.row.path_kind),
            observed_backend_label(report),
            observed_executor_label(report),
            observed_worker_threads_label(report),
            report.report.scenario.size.width,
            report.report.scenario.size.height,
            report.report.measurement.iterations,
            time_label(report.report.measurement.ns_per_iter()),
            time_label(report.report.measurement.operation_elapsed_ns),
            report.report.selected_path_label(),
            bytes_label(report.report.measurement.scratch_high_water_bytes),
            scratch_class(report),
            bytes_label(report.report.measurement.retained_buffer_bytes),
        ));
    }
    out
}

pub fn support_metrics_index_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Metrics\n\n");
    out.push_str("Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.\n\n");
    out.push_str("See [observed backend/executor capabilities](capabilities.md), the [machine-readable capability CSV](capabilities.csv), and [coverage gaps](coverage.md).\n\n");
    out.push_str("| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Retained | Peak Temp Alloc | Peak Output Alloc |\n");
    out.push_str("| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for crate_name in benchmarked_crates(reports) {
        let crate_reports = reports_for_crate(reports, crate_name);
        let resolutions = resolution_labels(&crate_reports);
        let fixtures = fixture_labels(&crate_reports);
        let best = crate_reports
            .iter()
            .map(|report| report.report.measurement.ns_per_iter())
            .min()
            .unwrap_or(0);
        let worst = crate_reports
            .iter()
            .map(|report| report.report.measurement.ns_per_iter())
            .max()
            .unwrap_or(0);
        let peak_scratch = crate_reports
            .iter()
            .map(|report| report.report.measurement.scratch_high_water_bytes)
            .max()
            .unwrap_or(0);
        let peak_retained = crate_reports
            .iter()
            .map(|report| report.report.measurement.retained_buffer_bytes)
            .max()
            .unwrap_or(0);
        let peak_temp_alloc = crate_reports
            .iter()
            .map(|report| metrics_counters(report).temporary_bytes_allocated)
            .max()
            .unwrap_or(0);
        let peak_output_alloc = crate_reports
            .iter()
            .map(|report| metrics_counters(report).output_bytes_allocated)
            .max()
            .unwrap_or(0);
        out.push_str(&format!(
            "| [{}]({}.md) | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            crate_name,
            crate_name,
            crate_reports.len(),
            fixtures,
            resolutions,
            time_label(best),
            time_label(worst),
            bytes_label(peak_scratch),
            bytes_label(peak_retained),
            bytes_label(peak_temp_alloc),
            bytes_label(peak_output_alloc),
        ));
    }
    let streaming_warnings = streaming_scratch_warnings(reports);
    if !streaming_warnings.is_empty() {
        out.push_str("\n## Scratch Warnings\n\n");
        out.push_str("Streaming-tagged rows over `100 KiB` scratch need review for row streaming, in-place support, or caller-provided reusable scratch.\n\n");
        out.push_str(
            "| Crate | Operation | Fixture | Input | Output | Size | Scratch | Scratch Class |\n",
        );
        out.push_str("| --- | --- | --- | --- | --- | --- | ---: | --- |\n");
        for report in streaming_warnings {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {}x{} | {} | {} |\n",
                report.row.crate_name,
                report.row.operation,
                report.input_fixture.label(),
                fourcc_label(report.row.input_format),
                fourcc_label(report.row.output_format),
                report.report.scenario.size.width,
                report.report.scenario.size.height,
                bytes_label(report.report.measurement.scratch_high_water_bytes),
                scratch_class(report),
            ));
        }
    }
    out
}

pub fn support_metrics_coverage_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let rows = support_matrix_rows();
    let reported_paths = reports
        .iter()
        .map(|report| support_path_key(&report.row))
        .collect::<BTreeSet<_>>();
    let summaries = operation_support_summary(&rows);
    let inventory = observed_support_capabilities(reports);
    let mut operation_coverage = BTreeMap::<_, OperationMetricsCoverage>::new();
    for report in reports {
        let coverage = operation_coverage
            .entry((report.row.crate_name, report.row.operation))
            .or_default();
        coverage.reports += 1;
        if report.report.operation_metrics.is_some() {
            coverage.metrics_reports += 1;
        }
    }
    for execution in &inventory.executions {
        operation_coverage
            .entry((execution.crate_name, execution.operation))
            .or_default()
            .complete_reports += execution.observations;
    }
    for gap in &inventory.gaps {
        let coverage = operation_coverage
            .entry((gap.crate_name, gap.operation))
            .or_default();
        match gap.identity {
            SupportCapabilityAxisStatus::Observed => {}
            SupportCapabilityAxisStatus::Unreported => {
                coverage.identity_unreported += gap.observations;
            }
            SupportCapabilityAxisStatus::Rejected => {
                coverage.identity_rejected += gap.observations;
            }
        }
        match gap.kernel {
            SupportCapabilityAxisStatus::Observed => {}
            SupportCapabilityAxisStatus::Unreported => {
                coverage.kernel_unreported += gap.observations;
            }
            SupportCapabilityAxisStatus::Rejected => {
                coverage.kernel_rejected += gap.observations;
            }
        }
        match gap.executor {
            SupportCapabilityAxisStatus::Observed => {}
            SupportCapabilityAxisStatus::Unreported => {
                coverage.executor_unreported += gap.observations;
            }
            SupportCapabilityAxisStatus::Rejected => {
                coverage.executor_rejected += gap.observations;
            }
        }
    }

    let kernel_unreported = inventory
        .gaps
        .iter()
        .filter(|gap| gap.kernel == SupportCapabilityAxisStatus::Unreported)
        .map(|gap| gap.observations)
        .sum::<usize>();
    let identity_unreported = inventory
        .gaps
        .iter()
        .filter(|gap| gap.identity == SupportCapabilityAxisStatus::Unreported)
        .map(|gap| gap.observations)
        .sum::<usize>();
    let executor_unreported = inventory
        .gaps
        .iter()
        .filter(|gap| gap.executor == SupportCapabilityAxisStatus::Unreported)
        .map(|gap| gap.observations)
        .sum::<usize>();
    let mut out = String::new();
    out.push_str("# Eidos Metrics Coverage Gaps\n\n");
    out.push_str("Coverage is derived from the benchmark reports supplied to this renderer. Catalog `benchmarkable` declarations are not evidence that a runner executed or emitted `operation_metrics`. Identity-rejected metrics do not match their report's operation, formats, or path; rejected backend/executor telemetry selected an unavailable route or invalid executor configuration. Unreported telemetry is an instrumentation gap, not evidence of a scalar fallback.\n\n");

    out.push_str("## Runtime Coverage Summary\n\n");
    out.push_str("| Reports | operation_metrics | Complete Telemetry | operation_metrics Unreported | Identity Unreported | Identity Rejected | Kernel Unreported | Kernel Rejected | Executor Unreported | Executor Rejected |\n");
    out.push_str("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    out.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
        inventory.coverage.reports,
        inventory.coverage.metrics_reports,
        inventory.coverage.complete_reports,
        inventory
            .coverage
            .reports
            .saturating_sub(inventory.coverage.metrics_reports),
        identity_unreported,
        inventory.coverage.rejected_identity_reports,
        kernel_unreported,
        inventory.coverage.rejected_kernel_reports,
        executor_unreported,
        inventory.coverage.rejected_executor_reports,
    ));

    out.push_str("\n## Operation Coverage Gaps\n\n");
    out.push_str("Operations are omitted from this table only when every supplied report has complete, accepted backend and executor telemetry.\n\n");
    out.push_str("| Crate | Operation | Native Formats | Costly Formats | Reports | Metrics | Complete | Identity Unreported | Identity Rejected | Kernel Unreported | Kernel Rejected | Executor Unreported | Executor Rejected | Gap |\n");
    out.push_str("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |\n");
    for summary in &summaries {
        let coverage = operation_coverage
            .get(&(summary.crate_name, summary.operation))
            .copied()
            .unwrap_or_default();
        if coverage.reports > 0 && coverage.complete_reports == coverage.reports {
            continue;
        }
        let native = summary
            .cells
            .iter()
            .filter(|cell| cell.status == FormatSupportStatus::Native)
            .count();
        let costly = summary
            .cells
            .iter()
            .filter(|cell| cell.status == FormatSupportStatus::Costly)
            .count();
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            summary.crate_name,
            summary.operation,
            native,
            costly,
            coverage.reports,
            coverage.metrics_reports,
            coverage.complete_reports,
            coverage.identity_unreported,
            coverage.identity_rejected,
            coverage.kernel_unreported,
            coverage.kernel_rejected,
            coverage.executor_unreported,
            coverage.executor_rejected,
            operation_coverage_gap_label(coverage),
        ));
    }

    let unbenchmarked_paths = rows
        .iter()
        .filter(|row| !reported_paths.contains(&support_path_key(row)))
        .collect::<Vec<_>>();
    if !unbenchmarked_paths.is_empty() {
        out.push_str("\n## Declared Paths Without Benchmark Coverage\n\n");
        out.push_str("These declared operation/format paths do not appear in the supplied benchmark reports. A benchmarkable declaration marks runner intent only; it does not count as observed coverage.\n\n");
        out.push_str("| Crate | Operation | Input | Output | Path | Gap |\n");
        out.push_str("| --- | --- | --- | --- | --- | --- |\n");
        for row in unbenchmarked_paths {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {:?} | {} |\n",
                row.crate_name,
                row.operation,
                fourcc_label(row.input_format),
                fourcc_label(row.output_format),
                row.path_kind,
                if row.benchmarkable {
                    "benchmark report missing"
                } else {
                    "fixture/runner unavailable"
                },
            ));
        }
    }

    if !inventory.gaps.is_empty() {
        out.push_str("\n## Reported Paths With Instrumentation Gaps\n\n");
        out.push_str("These paths did execute, but one or more identity, kernel, or executor telemetry axes were unreported or rejected. Counts include repeated fixture and resolution reports.\n\n");
        out.push_str("| Crate | Operation | Input | Output | Path | Identity | Kernel | Executor | Reports |\n");
        out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | ---: |\n");
        for gap in &inventory.gaps {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {:?} | {} | {} | {} | {} |\n",
                gap.crate_name,
                gap.operation,
                fourcc_label(gap.input_format),
                fourcc_label(gap.output_format),
                gap.path_kind,
                coverage_axis_status_label(gap.identity),
                coverage_axis_status_label(gap.kernel),
                coverage_axis_status_label(gap.executor),
                gap.observations,
            ));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct OperationMetricsCoverage {
    reports: usize,
    metrics_reports: usize,
    complete_reports: usize,
    identity_unreported: usize,
    identity_rejected: usize,
    kernel_unreported: usize,
    kernel_rejected: usize,
    executor_unreported: usize,
    executor_rejected: usize,
}

fn support_path_key(row: &SupportMatrixRow) -> (&'static str, &'static str, u32, u32, u8) {
    (
        row.crate_name,
        row.operation,
        row.input_format.to_u32(),
        row.output_format.to_u32(),
        row.path_kind as u8,
    )
}

fn operation_coverage_gap_label(coverage: OperationMetricsCoverage) -> String {
    if coverage.reports == 0 {
        return "benchmark report missing".to_string();
    }

    let mut gaps = Vec::new();
    if coverage.metrics_reports == 0 {
        gaps.push("operation_metrics unreported");
    } else if coverage.metrics_reports < coverage.reports {
        gaps.push("operation_metrics partially unreported");
    }
    if coverage.identity_unreported > 0 {
        gaps.push("identity unreported");
    }
    if coverage.identity_rejected > 0 {
        gaps.push("identity rejected");
    }
    if coverage.kernel_unreported > 0 {
        gaps.push("kernel unreported");
    }
    if coverage.kernel_rejected > 0 {
        gaps.push("kernel rejected");
    }
    if coverage.executor_unreported > 0 {
        gaps.push("executor unreported");
    }
    if coverage.executor_rejected > 0 {
        gaps.push("executor rejected");
    }
    gaps.join("; ")
}

const fn coverage_axis_status_label(status: SupportCapabilityAxisStatus) -> &'static str {
    match status {
        SupportCapabilityAxisStatus::Observed => "observed",
        SupportCapabilityAxisStatus::Unreported => "unreported",
        SupportCapabilityAxisStatus::Rejected => "rejected",
    }
}

pub fn support_metrics_crate_markdowns(
    reports: &[SupportBenchmarkReport],
) -> Vec<(String, String)> {
    benchmarked_crates(reports)
        .into_iter()
        .map(|crate_name| {
            (
                crate_name.to_string(),
                support_metrics_crate_markdown(crate_name, reports),
            )
        })
        .collect()
}

pub fn support_metrics_crate_markdown(
    crate_name: &str,
    reports: &[SupportBenchmarkReport],
) -> String {
    let crate_reports = reports_for_crate(reports, crate_name);
    let mut out = String::new();
    out.push_str(&format!("# Eidos {} Metrics\n\n", crate_name));
    out.push_str("Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.\n\n");
    out.push_str("| Fixture | Operation | Method | Tag | Input | Output | Declared Path | Path Cost | Metrics Path | Observed Kernel | Observed Executor | Workers | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Declared Reads/px | Declared Writes/px | Input Read | Prev Read | Model Read | Model Footprint | Output Written | Output Items | Hierarchy Nodes | Label Bits | Label Bytes | Retained Buffers | Points Emitted | Borders Followed | Border Pixels | Queue Pushes | Queue Pops | Op Iterations | Active Pixels | Skipped Rows | Changed Pixels | Stage 1 | Stage 2 | Stage 3 | Stage 4 | Stage 5 | Scratch | Scratch Class | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |\n");
    out.push('|');
    for _ in 0..53 {
        out.push_str(" --- |");
    }
    out.push('\n');
    for report in crate_reports {
        let pixels = u128::from(report.report.scenario.size.width)
            .saturating_mul(u128::from(report.report.scenario.size.height))
            .max(1);
        let ns_per_px = report.report.measurement.ns_per_iter() / pixels;
        let counters = metrics_counters(report);
        let (label_bits, label_bytes) = metrics_label_storage(report);
        let stages = metrics_stage_timings(report);
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {:?} | {} | {} | {} | {} | {} | {}x{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            report.input_fixture.label(),
            report.row.operation,
            operation_method(report.row.crate_name, report.row.operation),
            operation_tag(&report.row),
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            report.row.path_kind,
            path_cost_label(report.row.path_kind),
            report.report.selected_path_label(),
            observed_backend_label(report),
            observed_executor_label(report),
            observed_worker_threads_label(report),
            report.report.scenario.size.width,
            report.report.scenario.size.height,
            report.report.measurement.iterations,
            time_label(report.report.measurement.ns_per_iter()),
            ns_per_px,
            megapixels_per_second(pixels, report.report.measurement.ns_per_iter()),
            time_label(report.report.measurement.operation_elapsed_ns),
            report.row.input_reads_per_pixel,
            report.row.output_writes_per_pixel,
            bytes_label(counters.input_bytes_read as usize),
            bytes_label(counters.previous_input_bytes_read as usize),
            bytes_label(counters.model_bytes_read as usize),
            bytes_label(counters.model_footprint_bytes as usize),
            bytes_label(counters.output_bytes_written as usize),
            counters.output_items,
            counters.hierarchy_nodes,
            label_bits
                .map(|bits| bits.to_string())
                .unwrap_or_else(|| "-".to_string()),
            label_bytes
                .map(bytes_label)
                .unwrap_or_else(|| "-".to_string()),
            bytes_label(report.report.measurement.retained_buffer_bytes),
            counters.points_emitted,
            counters.borders_followed,
            counters.border_pixels_visited,
            counters.queue_pushes,
            counters.queue_pops,
            counters.iterations,
            counters.active_pixels,
            counters.skipped_rows,
            counters.changed_pixels,
            time_label(stages[0]),
            time_label(stages[1]),
            time_label(stages[2]),
            time_label(stages[3]),
            time_label(stages[4]),
            bytes_label(report.report.measurement.scratch_high_water_bytes),
            scratch_class(report),
            bytes_per_pixel(report.report.measurement.scratch_high_water_bytes, pixels),
            bytes_label(counters.temporary_bytes_allocated),
            bytes_label(counters.output_bytes_allocated),
            counters.output_allocations,
            counters.conversions,
            counters.materializations,
            yes_no(report.row.materializes_intermediate),
        ));
    }
    out
}
