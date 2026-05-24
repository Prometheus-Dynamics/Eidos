use super::*;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
use eidos_core::NeonFeature;
use eidos_core::{CvBackendKind, CvEventKind, X86Feature};

const DEFAULT_COLD_EVICTION_BYTES: usize = 64 * 1024 * 1024;

pub fn operation_support_summary(rows: &[SupportMatrixRow]) -> Vec<OperationSupportSummary> {
    let mut summaries = operation_support_catalog();
    for summary in &mut summaries {
        let has_declared_paths = rows
            .iter()
            .any(|row| row.crate_name == summary.crate_name && row.operation == summary.operation);
        if has_declared_paths {
            for cell in &mut summary.cells {
                cell.status =
                    best_format_status(rows, summary.crate_name, summary.operation, cell.format);
            }
        }
    }
    summaries
}

pub fn operation_support_summary_markdown(summaries: &[OperationSupportSummary]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Operation Support Summary\n\n");
    out.push_str("Legend: ✅ native/direct, 🟨 supported with derived-luma/conversion/materialization cost, ❌ unsupported, ➖ not frame-format applicable.\n\n");
    out.push_str("| Crate | Operation |");
    for format in SUPPORT_SUMMARY_FORMATS.iter().copied() {
        out.push_str(&format!(" {} |", fourcc_label(format)));
    }
    out.push('\n');
    out.push_str("| --- | --- |");
    for _ in SUPPORT_SUMMARY_FORMATS {
        out.push_str(" :---: |");
    }
    out.push('\n');
    for summary in summaries {
        out.push_str(&format!(
            "| {} | {} |",
            summary.crate_name, summary.operation
        ));
        for cell in &summary.cells {
            out.push_str(&format!(" {} |", cell.status.symbol()));
        }
        out.push('\n');
    }
    out
}

pub fn support_matrix_markdown(rows: &[SupportMatrixRow]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Support Matrix\n\n");
    out.push_str("| Crate | Operation | Method | Input | Output | Path | Reads/px | Writes/px | Scratch | Materializes | Bench |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | ---: | ---: | --- | --- | --- |\n");
    for row in rows {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:?} | {} | {} | {} | {} | {} |\n",
            row.crate_name,
            row.operation,
            operation_method(row.crate_name, row.operation),
            fourcc_label(row.input_format),
            fourcc_label(row.output_format),
            row.path_kind,
            row.input_reads_per_pixel,
            row.output_writes_per_pixel,
            yes_no(row.expects_scratch),
            yes_no(row.materializes_intermediate),
            yes_no(row.benchmarkable),
        ));
    }
    out
}

pub fn run_support_matrix_benchmarks(
    size: BenchFrameSize,
    iterations: u64,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    run_support_rows_benchmarks(&support_matrix_rows(), size, iterations)
}

pub fn run_support_rows_benchmarks(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    run_support_rows_benchmarks_with_cache_mode(rows, size, iterations, BenchCacheMode::Default)
}

pub fn run_support_rows_benchmarks_with_cache_mode(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
    cache_mode: BenchCacheMode,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    run_support_rows_benchmarks_with_fixture_and_cache_mode(
        rows,
        size,
        iterations,
        false,
        BenchInputFixture::Gradient,
        cache_mode,
    )
}

pub fn run_support_rows_benchmarks_with_progress(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
    progress: bool,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    run_support_rows_benchmarks_with_fixture_and_cache_mode(
        rows,
        size,
        iterations,
        progress,
        BenchInputFixture::Gradient,
        BenchCacheMode::Default,
    )
}

pub fn run_support_rows_benchmarks_with_fixture(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
    progress: bool,
    input_fixture: BenchInputFixture,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    run_support_rows_benchmarks_with_fixture_and_cache_mode(
        rows,
        size,
        iterations,
        progress,
        input_fixture,
        BenchCacheMode::Default,
    )
}

pub fn run_support_rows_benchmarks_with_fixture_and_cache_mode(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
    progress: bool,
    input_fixture: BenchInputFixture,
    cache_mode: BenchCacheMode,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    let iterations = iterations.max(1);
    let mut reports = Vec::new();
    let benchmarkable = rows
        .iter()
        .filter(|row| row.benchmarkable)
        .cloned()
        .collect::<Vec<_>>();
    for (index, row) in benchmarkable.iter().enumerate() {
        if progress {
            eprintln!(
                "[{}/{}] {}::{} {} -> {} {:?} {}x{} fixture:{} cache:{}",
                index + 1,
                benchmarkable.len(),
                row.crate_name,
                row.operation,
                fourcc_label(row.input_format),
                fourcc_label(row.output_format),
                row.path_kind,
                size.width,
                size.height,
                input_fixture.label(),
                cache_mode.label()
            );
        }
        let report =
            run_support_row_with_cache_mode(row, size, iterations, input_fixture, cache_mode)?;
        reports.push(SupportBenchmarkReport {
            row: row.clone(),
            report,
            input_fixture,
        });
    }
    Ok(reports)
}

fn run_support_row_with_cache_mode(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    input_fixture: BenchInputFixture,
    cache_mode: BenchCacheMode,
) -> Result<BenchReport, EidosError> {
    match cache_mode {
        BenchCacheMode::Default => {
            with_input_fixture(input_fixture, || run_support_row(row, size, iterations))
        }
        BenchCacheMode::Warm => {
            let _ = with_input_fixture(input_fixture, || run_support_row(row, size, 1))?;
            with_input_fixture(input_fixture, || run_support_row(row, size, iterations))
        }
        BenchCacheMode::Cold => {
            evict_cpu_caches(DEFAULT_COLD_EVICTION_BYTES);
            with_input_fixture(input_fixture, || run_support_row(row, size, iterations))
        }
    }
}

fn evict_cpu_caches(bytes: usize) {
    let mut data = vec![0u8; bytes.max(1)];
    let mut checksum = 0u8;
    for (index, byte) in data.iter_mut().enumerate() {
        let value = (index as u8).wrapping_mul(31).wrapping_add(17);
        *byte = value;
        checksum ^= value;
    }
    black_box(checksum);
    black_box(&data);
}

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

pub(crate) fn metrics_stage_timings(report: &SupportBenchmarkReport) -> [u128; 5] {
    let mut stages = [0u128; 5];
    if let Some(metrics) = &report.report.operation_metrics {
        for timing in &metrics.stage_timings {
            let index = timing.stage_id.saturating_sub(1) as usize;
            if index < stages.len() {
                stages[index] = stages[index].saturating_add(timing.elapsed_ns);
            }
        }
    }
    if report.report.measurement.iterations > 0 {
        for stage in &mut stages {
            *stage /= u128::from(report.report.measurement.iterations);
        }
    }
    stages
}

pub(crate) fn metrics_counters(report: &SupportBenchmarkReport) -> eidos_core::CvOperationCounters {
    report
        .report
        .operation_metrics
        .as_ref()
        .map(|metrics| metrics.counters)
        .unwrap_or_default()
}

pub(crate) fn metrics_label_storage(
    report: &SupportBenchmarkReport,
) -> (Option<u32>, Option<usize>) {
    report
        .report
        .operation_metrics
        .as_ref()
        .and_then(|metrics| {
            metrics
                .events
                .iter()
                .find(|event| event.kind == CvEventKind::SelectedLabelStorage)
        })
        .map(|event| (Some(event.a), Some(event.b as usize)))
        .unwrap_or((None, None))
}

pub(crate) fn backend_label(report: &SupportBenchmarkReport) -> &'static str {
    if let Some(label) = metrics_backend_label(report) {
        return label;
    }
    let row = &report.row;
    let input = row.input_format;
    let output = row.output_format;
    match (row.crate_name, row.operation) {
        ("color", "convert_to_luma") if is_rgb_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("color", "channel_swap")
            if is_four_channel_packed(input) && is_four_channel_packed(output) =>
        {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("color", "alpha_premultiply") if is_four_channel_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("color", "rgb_to_ycbcr" | "ycbcr_to_rgb")
            if is_four_channel_packed(input) && is_four_channel_packed(output) =>
        {
            detected_x86_backend(X86Feature::Sse41)
        }
        ("color", "bayer_demosaic_bilinear_3x3_to_rgb") if is_three_channel_packed(output) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("color", "bayer_demosaic_bilinear_3x3_to_rgb") if is_four_channel_packed(output) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("mask", "threshold") if is_luma_native(input) => detected_x86_backend(X86Feature::Sse2),
        ("mask", "threshold") if is_rgb_packed(input) => detected_x86_backend(X86Feature::Ssse3),
        ("mask", "threshold") if input == FourCc::YUYV => detected_x86_backend(X86Feature::Sse2),
        ("mask", "threshold_adaptive_mean" | "threshold_adaptive_mean_radius8")
            if is_luma_native(input) || input == FourCc::YUYV =>
        {
            detected_x86_backend_with_fallback(X86Feature::Avx2, X86Feature::Sse2)
        }
        ("mask", "threshold_adaptive_mean" | "threshold_adaptive_mean_radius8")
            if is_rgb_packed(input) =>
        {
            detected_x86_backend_with_fallback(X86Feature::Avx2, X86Feature::Ssse3)
        }
        ("mask", "threshold_adaptive_gaussian") if is_rgb_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("mask", "threshold_adaptive_gaussian") if is_luma_native(input) => {
            detected_x86_backend_with_fallback(X86Feature::Avx2, X86Feature::Sse2)
        }
        ("mask", "apply_luma_arithmetic") if is_luma_native(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("mask", "apply_luma_arithmetic") if input == FourCc::YUYV => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("mask", "apply_luma_arithmetic") if is_rgb_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("mask", "combine" | "invert" | "morphology" | "apply_sparse") => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("mask", "downscale") => detected_x86_backend(X86Feature::Ssse3),
        ("motion", "difference" | "absolute_difference" | "threshold_difference")
            if is_luma_native(input) =>
        {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("motion", "difference" | "absolute_difference" | "threshold_difference")
            if is_rgb_packed(input) =>
        {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("motion", "scene_change") if is_luma_native(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("motion", "scene_change") if is_rgb_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("motion", "highlight_motion") if is_four_channel_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("motion", "running_variance_background") if is_luma_native(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        (
            "filter",
            "blur_gaussian" | "difference_of_gaussians" | "unsharp_mask" | "high_boost_sharpen",
        ) if is_luma_native(input) => {
            detected_x86_backend_with_fallback(X86Feature::Avx2, X86Feature::Sse2)
        }
        ("filter", "edge_luma" | "sobel_edges" | "prewitt_edges" | "scharr_edges")
            if is_luma_native(input) =>
        {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("filter", "edge_luma" | "sobel_edges" | "prewitt_edges" | "scharr_edges")
            if is_rgb_packed(input) =>
        {
            detected_x86_edge_packed_backend()
        }
        ("filter", "non_max_suppression") => detected_x86_backend(X86Feature::Ssse3),
        ("filter", "blur_median") => detected_x86_backend(X86Feature::Sse2),
        (
            "contour",
            "suzuki_abe_external_border_following" | "suzuki_abe_ccomp_border_following",
        ) => detected_x86_scan_backend(),
        ("draw", "draw_primitives" | "draw_contours") if is_four_channel_packed(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("draw", "overlay_mask" | "overlay_mask_replace") if is_four_channel_packed(input) => {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("draw", "overlay_frame" | "overlay_frame_source_over")
            if is_four_channel_packed(input) =>
        {
            detected_x86_backend(X86Feature::Ssse3)
        }
        ("geometry", "warp_affine_identity_copy") => "row-copy",
        ("geometry", "warp_affine_translation_nearest")
            if is_luma_native(input) || is_four_channel_packed(input) =>
        {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "warp_affine_translation_nearest") => "row-copy",
        ("geometry", "warp_affine_linear")
            if is_luma_native(input) || is_four_channel_packed(input) =>
        {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "warp_affine_linear") if is_three_channel_packed(input) => {
            "scalar-halfpixel-row"
        }
        ("geometry", "warp_affine_linear") => "scalar-bilinear-translation-row",
        ("geometry", "remap_prepared_translation_nearest") => "prepared-translation-row",
        ("geometry", "remap_prepared_fixed_point_linear")
            if is_luma_native(input) || is_four_channel_packed(input) =>
        {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "remap_prepared_fixed_point_linear") if is_three_channel_packed(input) => {
            "scalar-halfpixel-row"
        }
        ("geometry", "remap_prepared_fixed_point_linear") => "scalar-fixed-point-remap-row",
        ("geometry", "remap_prepared_compact_fixed_point_linear")
            if is_luma_native(input) || is_four_channel_packed(input) =>
        {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "remap_prepared_compact_fixed_point_linear")
            if is_three_channel_packed(input) =>
        {
            "scalar-halfpixel-row"
        }
        ("geometry", "remap_prepared_compact_fixed_point_linear") => {
            "scalar-compact-fixed-point-remap-row"
        }
        ("geometry", "remap_linear") if is_luma_native(input) || is_four_channel_packed(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "remap_linear") if is_three_channel_packed(input) => "scalar-halfpixel-row",
        ("geometry", "resize_area") if is_luma_native(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "resize_area") => "scalar-area-downscale",
        ("geometry", "resize_linear") => "scalar-bilinear-resize",
        ("sampling", "sample_remap_linear") if is_luma_native(input) => {
            detected_x86_backend(X86Feature::Sse2)
        }
        ("geometry", "remap") => "row-copy",
        ("detectors", "aruco_mask_prep") => detected_upstream_mask_backend(),
        ("detectors", "find_candidate_quads") => detected_x86_scan_backend(),
        ("detectors", "detect_aruco") => detected_upstream_mask_contour_backend(),
        ("aruco", "sample_bit_grid" | "detect_and_decode_quads" | "decode_quad") => "scalar",
        _ => "scalar",
    }
}

fn metrics_backend_label(report: &SupportBenchmarkReport) -> Option<&'static str> {
    let backend = report.report.operation_metrics.as_ref()?.selected_backend;
    match backend {
        CvBackendKind::Unknown => None,
        CvBackendKind::Scalar => Some("scalar"),
        CvBackendKind::ScalarSpecialized => Some("scalar-specialized"),
        CvBackendKind::X86Sse2 => Some("x86-sse2"),
        CvBackendKind::X86Ssse3 => Some("x86-ssse3"),
        CvBackendKind::X86Sse41 => Some("x86-sse4.1"),
        CvBackendKind::X86Avx2 => Some("x86-avx2"),
        CvBackendKind::Neon => Some("neon"),
    }
}

fn detected_x86_backend(backend: X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = backend;
        return eidos_core::detected_neon_features().backend_label(NeonFeature::Neon);
    }

    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    eidos_core::detected_x86_features().backend_label(backend)
}

fn detected_x86_backend_with_fallback(primary: X86Feature, fallback: X86Feature) -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let _ = (primary, fallback);
        return eidos_core::detected_neon_features().backend_label(NeonFeature::Neon);
    }

    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    eidos_core::detected_x86_features().backend_label_with_fallback(primary, fallback)
}

fn detected_x86_scan_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(NeonFeature::Neon) {
            return "neon-scan";
        }
    }

    if detected_x86_backend(X86Feature::Sse2) == "x86-sse2" {
        "x86-sse2-scan"
    } else {
        "scalar"
    }
}

fn detected_x86_edge_packed_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(NeonFeature::Neon) {
            return "neon";
        }
    }

    if detected_x86_backend(X86Feature::Sse2) == "x86-sse2"
        && detected_x86_backend(X86Feature::Ssse3) == "x86-ssse3"
    {
        "x86-sse2+ssse3"
    } else if detected_x86_backend(X86Feature::Sse2) == "x86-sse2" {
        "x86-sse2"
    } else {
        "scalar"
    }
}

fn detected_upstream_mask_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(NeonFeature::Neon) {
            return "upstream-mask+neon";
        }
    }

    "upstream-mask"
}

fn detected_upstream_mask_contour_backend() -> &'static str {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if eidos_core::detected_neon_features().supports(NeonFeature::Neon) {
            return "upstream-mask+neon+neon-scan";
        }
    }

    "upstream-mask+contour"
}

fn is_luma_native(fourcc: FourCc) -> bool {
    matches!(fourcc, FourCc::R8 | FourCc::GREY | FourCc::NV12)
}

fn is_rgb_packed(fourcc: FourCc) -> bool {
    matches!(
        fourcc,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24 | FourCc::RGBA | FourCc::BGRA
    )
}

fn is_four_channel_packed(fourcc: FourCc) -> bool {
    matches!(fourcc, FourCc::RGBA | FourCc::BGRA)
}

fn is_three_channel_packed(fourcc: FourCc) -> bool {
    matches!(
        fourcc,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24
    )
}

pub(crate) fn operation_tag(row: &SupportMatrixRow) -> &'static str {
    match row.crate_name {
        "draw" => "draw",
        "color" => "color-math",
        "filter" => "stencil",
        "geometry" => match row.operation {
            "resize_nearest" => "resize-nearest",
            "resize_area" => "resize-area",
            "resize_linear" => "resize-linear",
            "remap" => "remap-nearest",
            "remap_linear" => "remap-linear",
            "remap_prepared_translation_nearest" => "remap-prepared-translation-nearest",
            "remap_prepared_fixed_point_linear" => "remap-prepared-fixed-point-linear",
            "remap_prepared_compact_fixed_point_linear" => {
                "remap-prepared-compact-fixed-point-linear"
            }
            "warp_affine_identity_copy" => "affine-identity",
            "warp_affine_translation_nearest" => "affine-translation-nearest",
            "warp_affine_linear" => "affine-general-linear",
            _ => "region",
        },
        "sampling" | "calibration" => "region",
        "contour" | "detectors" | "aruco" => "region",
        "motion" => match row.operation {
            "difference"
            | "absolute_difference"
            | "threshold_difference"
            | "scene_change"
            | "running_average_background"
            | "running_variance_background" => "streaming",
            "highlight_motion" => "draw",
            _ => "region",
        },
        "mask" => match row.operation {
            "threshold" | "invert" | "combine" | "apply_luma_arithmetic" | "apply_sparse" => {
                "streaming"
            }
            "threshold_adaptive_mean"
            | "threshold_adaptive_mean_radius8"
            | "threshold_adaptive_gaussian"
            | "threshold_local_mean_variance"
            | "morphology"
            | "downscale"
            | "gradient_gate"
            | "hit_or_miss" => "stencil",
            "skeletonize" | "skeletonize_zhang_suen" | "hysteresis" => "topology",
            _ => "region",
        },
        _ => "region",
    }
}

pub(crate) fn scratch_class(report: &SupportBenchmarkReport) -> &'static str {
    let bytes = report.report.measurement.scratch_high_water_bytes;
    if bytes == 0 {
        return "zero";
    }
    if report.row.crate_name == "geometry" && report.row.operation == "resize_linear" {
        return "index-table";
    }
    let pixels = report.report.scenario.size.pixels().max(1);
    let width = usize::try_from(report.report.scenario.size.width)
        .unwrap_or(usize::MAX)
        .max(1);
    if bytes <= 4 * 1024 {
        "small-table"
    } else if bytes <= pixels.div_ceil(8).saturating_add(width) {
        "bitset-frame"
    } else if bytes <= width.saturating_mul(64) {
        "row-ring"
    } else if bytes <= pixels.saturating_add(width) {
        "byte-frame"
    } else if bytes <= pixels.saturating_mul(2).saturating_add(width) {
        "u16-frame"
    } else if bytes <= pixels.saturating_mul(4).saturating_add(width) {
        "u32-frame"
    } else {
        "multi-frame"
    }
}

fn streaming_scratch_warnings(reports: &[SupportBenchmarkReport]) -> Vec<&SupportBenchmarkReport> {
    const STREAMING_SCRATCH_LIMIT: usize = 100 * 1024;
    reports
        .iter()
        .filter(|report| {
            operation_tag(&report.row) == "streaming"
                && report.report.measurement.scratch_high_water_bytes > STREAMING_SCRATCH_LIMIT
        })
        .collect()
}

pub(crate) fn time_label(ns: u128) -> String {
    if ns >= 1_000_000 {
        format!("{:.2} ms", ns as f64 / 1_000_000.0)
    } else if ns >= 1_000 {
        format!("{:.2} us", ns as f64 / 1_000.0)
    } else {
        format!("{ns} ns")
    }
}

pub(crate) fn bytes_label(bytes: usize) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes >= 1024 * 1024 {
        format!("{:.2} MiB", bytes as f64 / MIB)
    } else if bytes >= 1024 {
        format!("{:.2} KiB", bytes as f64 / KIB)
    } else {
        format!("{bytes} B")
    }
}

pub(crate) fn bytes_per_pixel(bytes: usize, pixels: u128) -> String {
    format!("{:.2}", bytes as f64 / pixels.max(1) as f64)
}

pub(crate) fn megapixels_per_second(pixels: u128, ns_per_iter: u128) -> String {
    if ns_per_iter == 0 {
        return "n/a".to_string();
    }
    format!("{:.2}", pixels as f64 * 1_000.0 / ns_per_iter as f64)
}

pub(crate) fn benchmarked_crates(reports: &[SupportBenchmarkReport]) -> Vec<&str> {
    reports
        .iter()
        .map(|report| report.row.crate_name)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub(crate) fn reports_for_crate<'a>(
    reports: &'a [SupportBenchmarkReport],
    crate_name: &str,
) -> Vec<&'a SupportBenchmarkReport> {
    reports
        .iter()
        .filter(|report| report.row.crate_name == crate_name)
        .collect()
}

pub(crate) fn resolution_labels(reports: &[&SupportBenchmarkReport]) -> String {
    reports
        .iter()
        .map(|report| {
            format!(
                "{}x{}",
                report.report.scenario.size.width, report.report.scenario.size.height
            )
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn fixture_labels(reports: &[&SupportBenchmarkReport]) -> String {
    reports
        .iter()
        .map(|report| report.input_fixture.label())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ")
}
