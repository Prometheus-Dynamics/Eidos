use super::*;
use std::collections::BTreeSet;

pub fn support_benchmarks_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Support Matrix Benchmarks\n\n");
    out.push_str("| Crate | Operation | Method | Tag | Fixture | Input | Output | Path | Path Cost | Backend | Size | Iterations | Time/iter | Total op time | Metrics path | Scratch | Scratch Class | Retained Buffers |\n");
    out.push_str(
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- | ---: | --- | ---: |\n",
    );
    for report in reports {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {:?} | {} | {} | {}x{} | {} | {} | {} | {} | {} | {} | {} |\n",
            report.row.crate_name,
            report.row.operation,
            operation_method(report.row.crate_name, report.row.operation),
            operation_tag(&report.row),
            report.input_fixture.label(),
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            report.row.path_kind,
            path_cost_label(report.row.path_kind),
            backend_label(report),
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
    out.push_str("See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.\n\n");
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

pub fn support_metrics_coverage_markdown() -> String {
    let rows = support_matrix_rows();
    let benchmarked = rows
        .iter()
        .filter(|row| row.benchmarkable)
        .map(|row| (row.crate_name, row.operation))
        .collect::<BTreeSet<_>>();
    let summaries = operation_support_summary(&rows);
    let mut out = String::new();
    out.push_str("# Eidos Metrics Coverage Gaps\n\n");
    out.push_str("This report lists catalog operations that have support metadata but do not yet have a support-matrix benchmark runner. Closing these rows is the main path to measuring the repo before architecture-specific acceleration work.\n\n");
    out.push_str("| Crate | Operation | Native Formats | Costly Formats | Gap |\n");
    out.push_str("| --- | --- | ---: | ---: | --- |\n");
    for summary in summaries
        .iter()
        .filter(|summary| !benchmarked.contains(&(summary.crate_name, summary.operation)))
    {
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
            "| {} | {} | {} | {} | runner missing |\n",
            summary.crate_name, summary.operation, native, costly,
        ));
    }
    let unbenchmarked_paths = rows
        .iter()
        .filter(|row| !row.benchmarkable)
        .collect::<Vec<_>>();
    if !unbenchmarked_paths.is_empty() {
        out.push_str("\n## Declared Paths Without Benchmark Coverage\n\n");
        out.push_str("These operation/format paths are declared as supported, but the current support-matrix runner cannot produce a benchmark row for them. Most of these are fixture-generation gaps rather than algorithm gaps.\n\n");
        out.push_str("| Crate | Operation | Input | Output | Path | Gap |\n");
        out.push_str("| --- | --- | --- | --- | --- | --- |\n");
        for row in unbenchmarked_paths {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {:?} | fixture/runner missing |\n",
                row.crate_name,
                row.operation,
                fourcc_label(row.input_format),
                fourcc_label(row.output_format),
                row.path_kind,
            ));
        }
    }
    out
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
    out.push_str("| Fixture | Operation | Method | Tag | Input | Output | Declared Path | Path Cost | Metrics Path | Backend | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Declared Reads/px | Declared Writes/px | Input Read | Prev Read | Model Read | Model Footprint | Output Written | Output Items | Hierarchy Nodes | Label Bits | Label Bytes | Retained Buffers | Points Emitted | Borders Followed | Border Pixels | Queue Pushes | Queue Pops | Op Iterations | Active Pixels | Skipped Rows | Changed Pixels | Stage 1 | Stage 2 | Stage 3 | Stage 4 | Stage 5 | Scratch | Scratch Class | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |\n");
    for report in crate_reports {
        let pixels = u128::from(report.report.scenario.size.width)
            .saturating_mul(u128::from(report.report.scenario.size.height))
            .max(1);
        let ns_per_px = report.report.measurement.ns_per_iter() / pixels;
        let counters = metrics_counters(report);
        let (label_bits, label_bytes) = metrics_label_storage(report);
        let stages = metrics_stage_timings(report);
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {:?} | {} | {} | {} | {}x{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            report.input_fixture.label(),
            report.row.operation,
            operation_method(report.row.crate_name, report.row.operation),
            operation_tag(&report.row),
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            report.row.path_kind,
            path_cost_label(report.row.path_kind),
            report.report.selected_path_label(),
            backend_label(report),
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
