use crate::{
    BenchFrameSize, BenchInputFixture, BenchMeasurement, BenchReport, BenchReusePolicy,
    FixtureFormat, current_input_fixture, detect_hardware_info, deterministic_frame_fixture,
    selected_harness, with_input_fixture,
};
use eidos_color::*;
use eidos_contour::{ContourFinder, ContourFinderArgs, ContourTraceAlgorithm};
use eidos_core::{
    CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics, CvPathDeclaration,
    CvPathKind, EidosError, FourCc, HeatMapFrame, LumaFrame, MaskFrame, MotionMask,
};
use eidos_filter::*;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::*;
use eidos_mask::*;
use eidos_motion::*;
use std::collections::BTreeSet;
use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;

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

pub fn support_matrix_rows() -> Vec<SupportMatrixRow> {
    let mut rows = Vec::new();
    append_paths(
        &mut rows,
        "mask",
        "threshold",
        ThresholdLuma::supported_paths(),
    );
    append_paths(&mut rows, "filter", "blur_box", BoxBlur::supported_paths());
    append_paths(
        &mut rows,
        "color",
        "convert_to_luma",
        ColorToLuma::supported_paths(),
    );
    append_paths(
        &mut rows,
        "motion",
        "difference",
        FrameDifference::supported_paths(),
    );
    append_paths(
        &mut rows,
        "geometry",
        "resize_nearest",
        NearestResizer::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "connected_component_boundaries",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "connected_component_external_boundaries",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "raster_boundary_scan",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "suzuki_abe_external_border_following",
        ContourFinder::supported_paths(),
    );
    append_paths(
        &mut rows,
        "contour",
        "suzuki_abe_ccomp_border_following",
        ContourFinder::supported_paths(),
    );
    append_mask_catalog_paths(&mut rows);
    append_filter_catalog_paths(&mut rows);
    append_color_catalog_paths(&mut rows);
    append_geometry_catalog_paths(&mut rows);
    append_motion_catalog_paths(&mut rows);
    append_draw_catalog_paths(&mut rows);
    append_aruco_catalog_paths(&mut rows);
    append_detector_catalog_paths(&mut rows);
    append_contour_analysis_catalog_paths(&mut rows);
    append_sampling_catalog_paths(&mut rows);
    append_calibration_catalog_paths(&mut rows);
    append_temporal_catalog_paths(&mut rows);
    rows
}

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
    run_support_rows_benchmarks_with_progress(rows, size, iterations, false)
}

pub fn run_support_rows_benchmarks_with_progress(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
    progress: bool,
) -> Result<Vec<SupportBenchmarkReport>, EidosError> {
    run_support_rows_benchmarks_with_fixture(
        rows,
        size,
        iterations,
        progress,
        BenchInputFixture::Gradient,
    )
}

pub fn run_support_rows_benchmarks_with_fixture(
    rows: &[SupportMatrixRow],
    size: BenchFrameSize,
    iterations: u64,
    progress: bool,
    input_fixture: BenchInputFixture,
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
                "[{}/{}] {}::{} {} -> {} {:?} {}x{} fixture:{}",
                index + 1,
                benchmarkable.len(),
                row.crate_name,
                row.operation,
                fourcc_label(row.input_format),
                fourcc_label(row.output_format),
                row.path_kind,
                size.width,
                size.height,
                input_fixture.label()
            );
        }
        let report = with_input_fixture(input_fixture, || run_support_row(row, size, iterations))?;
        reports.push(SupportBenchmarkReport {
            row: row.clone(),
            report,
            input_fixture,
        });
    }
    Ok(reports)
}

pub fn support_benchmarks_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Support Matrix Benchmarks\n\n");
    out.push_str("| Crate | Operation | Method | Fixture | Input | Output | Path | Size | Iterations | Time/iter | Total op time | Metrics path | Scratch |\n");
    out.push_str(
        "| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | --- | ---: |\n",
    );
    for report in reports {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {:?} | {}x{} | {} | {} | {} | {} | {} |\n",
            report.row.crate_name,
            report.row.operation,
            operation_method(report.row.crate_name, report.row.operation),
            report.input_fixture.label(),
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            report.row.path_kind,
            report.report.scenario.size.width,
            report.report.scenario.size.height,
            report.report.measurement.iterations,
            time_label(report.report.measurement.ns_per_iter()),
            time_label(report.report.measurement.operation_elapsed_ns),
            report.report.selected_path_label(),
            bytes_label(report.report.measurement.scratch_high_water_bytes),
        ));
    }
    out
}

pub fn support_metrics_index_markdown(reports: &[SupportBenchmarkReport]) -> String {
    let mut out = String::new();
    out.push_str("# Eidos Metrics\n\n");
    out.push_str("Generated from support-matrix smoke benchmarks. These numbers are descriptive baselines, not statistically rigorous Criterion results.\n\n");
    out.push_str("See [coverage gaps](coverage.md) for catalog operations that still do not have support-matrix benchmark runners.\n\n");
    out.push_str("| Crate | Bench Rows | Fixtures | Resolutions | Best Time/iter | Worst Time/iter | Peak Scratch | Peak Temp Alloc | Peak Output Alloc |\n");
    out.push_str("| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |\n");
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
            "| [{}]({}.md) | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            crate_name,
            crate_name,
            crate_reports.len(),
            fixtures,
            resolutions,
            time_label(best),
            time_label(worst),
            bytes_label(peak_scratch),
            bytes_label(peak_temp_alloc),
            bytes_label(peak_output_alloc),
        ));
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
    out.push_str("| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |\n");
    for report in crate_reports {
        let pixels = u128::from(report.report.scenario.size.width)
            .saturating_mul(u128::from(report.report.scenario.size.height))
            .max(1);
        let ns_per_px = report.report.measurement.ns_per_iter() / pixels;
        let counters = metrics_counters(report);
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:?} | {} | {}x{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            report.input_fixture.label(),
            report.row.operation,
            operation_method(report.row.crate_name, report.row.operation),
            fourcc_label(report.row.input_format),
            fourcc_label(report.row.output_format),
            report.row.path_kind,
            report.report.selected_path_label(),
            report.report.scenario.size.width,
            report.report.scenario.size.height,
            report.report.measurement.iterations,
            time_label(report.report.measurement.ns_per_iter()),
            ns_per_px,
            megapixels_per_second(pixels, report.report.measurement.ns_per_iter()),
            time_label(report.report.measurement.operation_elapsed_ns),
            bytes_label(report.report.measurement.scratch_high_water_bytes),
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

fn metrics_counters(report: &SupportBenchmarkReport) -> eidos_core::CvOperationCounters {
    report
        .report
        .operation_metrics
        .as_ref()
        .map(|metrics| metrics.counters)
        .unwrap_or_default()
}

fn time_label(ns: u128) -> String {
    if ns >= 1_000_000 {
        format!("{:.2} ms", ns as f64 / 1_000_000.0)
    } else if ns >= 1_000 {
        format!("{:.2} us", ns as f64 / 1_000.0)
    } else {
        format!("{ns} ns")
    }
}

fn bytes_label(bytes: usize) -> String {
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

fn bytes_per_pixel(bytes: usize, pixels: u128) -> String {
    format!("{:.2}", bytes as f64 / pixels.max(1) as f64)
}

fn megapixels_per_second(pixels: u128, ns_per_iter: u128) -> String {
    if ns_per_iter == 0 {
        return "n/a".to_string();
    }
    format!("{:.2}", pixels as f64 * 1_000.0 / ns_per_iter as f64)
}

fn benchmarked_crates(reports: &[SupportBenchmarkReport]) -> Vec<&str> {
    reports
        .iter()
        .map(|report| report.row.crate_name)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn reports_for_crate<'a>(
    reports: &'a [SupportBenchmarkReport],
    crate_name: &str,
) -> Vec<&'a SupportBenchmarkReport> {
    reports
        .iter()
        .filter(|report| report.row.crate_name == crate_name)
        .collect()
}

fn resolution_labels(reports: &[&SupportBenchmarkReport]) -> String {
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

fn fixture_labels(reports: &[&SupportBenchmarkReport]) -> String {
    reports
        .iter()
        .map(|report| report.input_fixture.label())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ")
}

const SUPPORT_SUMMARY_FORMATS: &[FourCc] = &[
    FourCc::R8,
    FourCc::GREY,
    FourCc::NV12,
    FourCc::YUYV,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
    FourCc::RGGB,
    FourCc::BGGR,
    FourCc::GBRG,
    FourCc::GRBG,
];

const EMPTY_FORMATS: &[FourCc] = &[];
const MASK_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
const LUMA_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY, FourCc::NV12];
const LUMA_DERIVED: &[FourCc] = &[
    FourCc::YUYV,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
const PACKED_NATIVE: &[FourCc] = &[
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
const PACKED_COLOR_DEPTH_CHANGE_PATHS: &[(FourCc, FourCc)] = &[
    (FourCc::RG24, FourCc::RGBA),
    (FourCc::RGBA, FourCc::RG24),
    (FourCc::BGR3, FourCc::BGRA),
    (FourCc::BGRA, FourCc::BGR3),
];
const ALPHA_NATIVE: &[FourCc] = &[FourCc::RGBA, FourCc::BGRA];
const BAYER_NATIVE: &[FourCc] = &[FourCc::RGGB, FourCc::BGGR, FourCc::GBRG, FourCc::GRBG];
const COLOR_PLANAR_COSTLY: &[FourCc] = &[FourCc::NV12, FourCc::YUYV];
const HEATMAP_NATIVE: &[FourCc] = &[FourCc::R8, FourCc::GREY];
const GEOMETRY_NATIVE: &[FourCc] = &[
    FourCc::R8,
    FourCc::GREY,
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];
const DRAW_NATIVE: &[FourCc] = &[
    FourCc::RG24,
    FourCc::RGB3,
    FourCc::BGR3,
    FourCc::BG24,
    FourCc::RGBA,
    FourCc::BGRA,
];

impl FormatSupportStatus {
    fn symbol(self) -> &'static str {
        match self {
            Self::Unsupported => "❌",
            Self::Native => "✅",
            Self::Costly => "🟨",
            Self::NotApplicable => "➖",
        }
    }
}

fn summary(
    crate_name: &'static str,
    operation: &'static str,
    native: &[FourCc],
    costly: &[FourCc],
) -> OperationSupportSummary {
    OperationSupportSummary {
        crate_name,
        operation,
        cells: SUPPORT_SUMMARY_FORMATS
            .iter()
            .copied()
            .map(|format| FormatSupportCell {
                format,
                status: format_status(format, native, costly),
            })
            .collect(),
    }
}

fn not_applicable_summary(
    crate_name: &'static str,
    operation: &'static str,
) -> OperationSupportSummary {
    OperationSupportSummary {
        crate_name,
        operation,
        cells: SUPPORT_SUMMARY_FORMATS
            .iter()
            .copied()
            .map(|format| FormatSupportCell {
                format,
                status: FormatSupportStatus::NotApplicable,
            })
            .collect(),
    }
}

fn format_status(format: FourCc, native: &[FourCc], costly: &[FourCc]) -> FormatSupportStatus {
    if native.contains(&format) {
        FormatSupportStatus::Native
    } else if costly.contains(&format) {
        FormatSupportStatus::Costly
    } else {
        FormatSupportStatus::Unsupported
    }
}

fn operation_support_catalog() -> Vec<OperationSupportSummary> {
    let mut summaries = Vec::new();
    for (crate_name, operation, native, costly) in [
        ("mask", "threshold", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_otsu", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_adaptive_mean", LUMA_NATIVE, LUMA_DERIVED),
        (
            "mask",
            "threshold_adaptive_gaussian",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("mask", "threshold_hysteresis", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_triangle", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "threshold_niblack", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "invert", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "apply_luma_arithmetic", LUMA_NATIVE, LUMA_DERIVED),
        ("mask", "combine", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "hit_or_miss", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "reconstruct_morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "connected_components", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "downscale", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "fill_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "clear_border", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "flood_fill_seeded", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "flood_fill_luma_tolerance",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("mask", "distance_transform", MASK_NATIVE, EMPTY_FORMATS),
        (
            "mask",
            "distance_transform_chessboard",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("mask", "distance_transform_l2", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "remove_small_noise", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "remove_small_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "prepare_watershed", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "filter_majority", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "prune_sparse", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "skeletonize", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "skeletonize_zhang_suen", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "gate_by_gradient", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "copy", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "fill", MASK_NATIVE, EMPTY_FORMATS),
        ("mask", "apply_sparse", MASK_NATIVE, EMPTY_FORMATS),
        ("filter", "blur_box", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "blur_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "blur_median", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "convolve_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "edge_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "sobel_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "compute_gradient", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "convolve_luma_f32", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "contrast_stretch", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "min_max_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "apply_lut", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "filter_bilateral", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "filter_local", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "denoise_speckles", LUMA_NATIVE, LUMA_DERIVED),
        (
            "filter",
            "difference_of_gaussians",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("filter", "laplacian_of_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "non_max_suppression", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "build_pyramid", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "gamma_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "equalize_histogram", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter", "unsharp_mask", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "high_boost_sharpen", LUMA_NATIVE, LUMA_DERIVED),
        ("filter", "clahe", LUMA_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "threshold_color",
            PACKED_NATIVE,
            COLOR_PLANAR_COSTLY,
        ),
        ("color", "adjust_color", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "convert_to_luma", EMPTY_FORMATS, PACKED_NATIVE),
        ("color", "bayer_to_luma", BAYER_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "bayer_demosaic_to_rgb",
            BAYER_NATIVE,
            EMPTY_FORMATS,
        ),
        ("color", "channel_swap", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "in_place_channel_swap",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        ("color", "alpha_premultiply", ALPHA_NATIVE, EMPTY_FORMATS),
        ("color", "alpha_unpremultiply", ALPHA_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_hsv", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "hsv_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_ycbcr", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "ycbcr_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "rgb_to_lab", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "lab_to_rgb", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "histogram_color", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "joint_histogram", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "measure_color_stats", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "color",
            "measure_color_percentiles",
            PACKED_NATIVE,
            EMPTY_FORMATS,
        ),
        ("color", "apply_mask", PACKED_NATIVE, EMPTY_FORMATS),
        ("color", "merge_masks", MASK_NATIVE, EMPTY_FORMATS),
        ("motion", "difference", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "absolute_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "threshold_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "trail_motion", MASK_NATIVE, EMPTY_FORMATS),
        ("motion", "heat_map_fade", HEATMAP_NATIVE, EMPTY_FORMATS),
        ("motion", "highlight_motion", PACKED_NATIVE, EMPTY_FORMATS),
        (
            "motion",
            "running_average_background",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        (
            "motion",
            "running_variance_background",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("motion", "sparse_lucas_kanade", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "dense_block_matching", LUMA_NATIVE, LUMA_DERIVED),
        ("motion", "extract_regions", MASK_NATIVE, EMPTY_FORMATS),
        ("motion", "scene_change", LUMA_NATIVE, LUMA_DERIVED),
        ("geometry", "resize_nearest", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "rotate", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "flip", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "crop", GEOMETRY_NATIVE, EMPTY_FORMATS),
        ("geometry", "remap", GEOMETRY_NATIVE, EMPTY_FORMATS),
        (
            "geometry",
            "warp_affine_identity_copy",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "geometry",
            "warp_affine_translation_nearest",
            GEOMETRY_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "connected_component_boundaries",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "connected_component_external_boundaries",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "raster_boundary_scan",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "suzuki_abe_external_border_following",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "contour",
            "suzuki_abe_ccomp_border_following",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        ("draw", "draw_primitives", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_mask", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_contours", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_detections", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_component_labels", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_pose_axes", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_flow_vectors", DRAW_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_heat_map", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "draw_label_map", PACKED_NATIVE, EMPTY_FORMATS),
        ("draw", "overlay_frame", PACKED_NATIVE, EMPTY_FORMATS),
        ("aruco", "sample_bit_grid", LUMA_NATIVE, LUMA_DERIVED),
        (
            "aruco",
            "detect_and_decode_quads",
            LUMA_NATIVE,
            LUMA_DERIVED,
        ),
        ("detectors", "aruco_mask_prep", LUMA_NATIVE, LUMA_DERIVED),
        (
            "detectors",
            "find_candidate_quads",
            MASK_NATIVE,
            EMPTY_FORMATS,
        ),
        (
            "detectors",
            "detect_aruco",
            PACKED_NATIVE,
            COLOR_PLANAR_COSTLY,
        ),
    ] {
        summaries.push(summary(crate_name, operation, native, costly));
    }
    for (crate_name, operation) in [
        ("contour", "measure_contours"),
        ("contour", "filter_contours"),
        ("contour", "select_largest_contour"),
        ("contour", "rank_contours"),
        ("contour", "analyze_contours"),
        ("contour", "convex_hull"),
        ("contour", "convexity_defects"),
        ("contour", "enclosing_circle"),
        ("contour", "simplify_contours"),
        ("contour", "extract_quads"),
        ("contour", "shape_matching"),
        ("sampling", "sample_grid"),
        ("sampling", "extract_patch"),
        ("sampling", "sample_remap"),
        ("calibration", "solve_fixed_intrinsics"),
        ("calibration", "solve_camera_calibration"),
        ("calibration", "undistort_map"),
        ("calibration", "estimate_pose"),
        ("calibration", "solve_stereo"),
        ("temporal", "smooth_detections"),
        ("temporal", "smooth_observations"),
        ("temporal", "smooth_pose_observations"),
        ("temporal", "stabilize_tracks"),
        ("temporal", "fuse_observations"),
        ("temporal", "predict"),
        ("aruco", "decode_quad"),
        ("aruco", "estimate_tag_pose"),
        ("detectors", "run_pipeline"),
    ] {
        summaries.push(not_applicable_summary(crate_name, operation));
    }
    summaries
}

fn best_format_status(
    rows: &[SupportMatrixRow],
    crate_name: &'static str,
    operation: &'static str,
    format: FourCc,
) -> FormatSupportStatus {
    let mut status = FormatSupportStatus::Unsupported;
    for row in rows.iter().filter(|row| {
        row.crate_name == crate_name && row.operation == operation && row.input_format == format
    }) {
        match row.path_kind {
            CvPathKind::Native => return FormatSupportStatus::Native,
            CvPathKind::DerivedLuma
            | CvPathKind::Converted
            | CvPathKind::MaterializedIntermediate => status = FormatSupportStatus::Costly,
            CvPathKind::Unsupported => {}
        }
    }
    status
}

fn append_paths(
    rows: &mut Vec<SupportMatrixRow>,
    crate_name: &'static str,
    operation: &'static str,
    paths: &'static [CvPathDeclaration],
) {
    for path in paths {
        rows.push(SupportMatrixRow {
            crate_name,
            operation,
            operation_id: path.operation_id,
            input_format: path.input_format,
            output_format: path.output_format,
            path_kind: path.path_kind,
            input_reads_per_pixel: path.io_shape.input_reads_per_pixel,
            output_writes_per_pixel: path.io_shape.output_writes_per_pixel,
            materializes_intermediate: path.materializes_intermediate,
            expects_scratch: path.expects_scratch,
            benchmarkable: is_benchmarkable(crate_name, operation, path),
        });
    }
}

fn append_mask_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("threshold_otsu", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_adaptive_mean", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_adaptive_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_hysteresis", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_triangle", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_sauvola", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_niblack", LUMA_NATIVE, LUMA_DERIVED),
        ("invert", MASK_NATIVE, EMPTY_FORMATS),
        ("apply_luma_arithmetic", LUMA_NATIVE, LUMA_DERIVED),
        ("combine", MASK_NATIVE, EMPTY_FORMATS),
        ("morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("hit_or_miss", MASK_NATIVE, EMPTY_FORMATS),
        ("reconstruct_morphology", MASK_NATIVE, EMPTY_FORMATS),
        ("connected_components", MASK_NATIVE, EMPTY_FORMATS),
        ("downscale", MASK_NATIVE, EMPTY_FORMATS),
        ("fill_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("clear_border", MASK_NATIVE, EMPTY_FORMATS),
        ("flood_fill_seeded", MASK_NATIVE, EMPTY_FORMATS),
        ("flood_fill_luma_tolerance", LUMA_NATIVE, LUMA_DERIVED),
        ("distance_transform", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_chessboard", MASK_NATIVE, EMPTY_FORMATS),
        ("distance_transform_l2", MASK_NATIVE, EMPTY_FORMATS),
        ("remove_small_noise", MASK_NATIVE, EMPTY_FORMATS),
        ("remove_small_holes", MASK_NATIVE, EMPTY_FORMATS),
        ("prepare_watershed", MASK_NATIVE, EMPTY_FORMATS),
        ("filter_majority", MASK_NATIVE, EMPTY_FORMATS),
        ("prune_sparse", MASK_NATIVE, EMPTY_FORMATS),
        ("skeletonize", MASK_NATIVE, EMPTY_FORMATS),
        ("skeletonize_zhang_suen", MASK_NATIVE, EMPTY_FORMATS),
        ("gate_by_gradient", MASK_NATIVE, EMPTY_FORMATS),
        ("copy", MASK_NATIVE, EMPTY_FORMATS),
        ("fill", MASK_NATIVE, EMPTY_FORMATS),
        ("apply_sparse", MASK_NATIVE, EMPTY_FORMATS),
    ] {
        let operation_id = mask_operation_id(operation);
        for input_format in native {
            let outputs = if costly.is_empty() {
                &[*input_format][..]
            } else {
                MASK_NATIVE
            };
            for output_format in outputs {
                rows.push(synthetic_row(
                    "mask",
                    operation,
                    operation_id,
                    *input_format,
                    *output_format,
                    CvPathKind::Native,
                ));
            }
        }
        for input_format in costly {
            for output_format in MASK_NATIVE {
                rows.push(synthetic_row(
                    "mask",
                    operation,
                    operation_id,
                    *input_format,
                    *output_format,
                    CvPathKind::DerivedLuma,
                ));
            }
        }
    }
}

fn append_filter_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("blur_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("blur_median", LUMA_NATIVE, LUMA_DERIVED),
        ("convolve_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("edge_luma", LUMA_NATIVE, LUMA_DERIVED),
        ("sobel_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("prewitt_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("scharr_edges", LUMA_NATIVE, LUMA_DERIVED),
        ("compute_gradient", LUMA_NATIVE, LUMA_DERIVED),
        ("convolve_luma_f32", LUMA_NATIVE, LUMA_DERIVED),
        ("contrast_stretch", LUMA_NATIVE, EMPTY_FORMATS),
        ("min_max_normalize", LUMA_NATIVE, EMPTY_FORMATS),
        ("apply_lut", LUMA_NATIVE, EMPTY_FORMATS),
        ("filter_bilateral", LUMA_NATIVE, LUMA_DERIVED),
        ("filter_local", LUMA_NATIVE, LUMA_DERIVED),
        ("denoise_speckles", LUMA_NATIVE, LUMA_DERIVED),
        ("difference_of_gaussians", LUMA_NATIVE, LUMA_DERIVED),
        ("laplacian_of_gaussian", LUMA_NATIVE, LUMA_DERIVED),
        ("non_max_suppression", LUMA_NATIVE, EMPTY_FORMATS),
        ("build_pyramid", LUMA_NATIVE, LUMA_DERIVED),
        ("gamma_correction", LUMA_NATIVE, EMPTY_FORMATS),
        ("equalize_histogram", LUMA_NATIVE, EMPTY_FORMATS),
        ("unsharp_mask", LUMA_NATIVE, LUMA_DERIVED),
        ("high_boost_sharpen", LUMA_NATIVE, LUMA_DERIVED),
        ("clahe", LUMA_NATIVE, EMPTY_FORMATS),
    ] {
        let operation_id = filter_operation_id(operation);
        for input_format in native {
            rows.push(synthetic_row(
                "filter",
                operation,
                operation_id,
                *input_format,
                FourCc::R8,
                CvPathKind::Native,
            ));
        }
        for input_format in costly {
            rows.push(synthetic_row(
                "filter",
                operation,
                operation_id,
                *input_format,
                FourCc::R8,
                CvPathKind::DerivedLuma,
            ));
        }
    }
}

fn append_color_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for input_format in PACKED_NATIVE {
        for output_format in MASK_NATIVE {
            rows.push(color_row(
                "threshold_color",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
    }
    for input_format in COLOR_PLANAR_COSTLY {
        for output_format in MASK_NATIVE {
            rows.push(color_row(
                "threshold_color",
                *input_format,
                *output_format,
                CvPathKind::DerivedLuma,
            ));
        }
    }

    for operation in [
        "adjust_color",
        "in_place_channel_swap",
        "histogram_color",
        "joint_histogram",
        "measure_color_stats",
        "measure_color_percentiles",
        "apply_mask",
    ] {
        for input_format in PACKED_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }

    for input_format in PACKED_NATIVE {
        rows.push(color_row(
            "channel_swap",
            *input_format,
            swapped_color_format(*input_format),
            CvPathKind::Native,
        ));
    }

    for operation in ["alpha_premultiply", "alpha_unpremultiply"] {
        for input_format in ALPHA_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }

    for operation in [
        "rgb_to_hsv",
        "hsv_to_rgb",
        "rgb_to_ycbcr",
        "ycbcr_to_rgb",
        "rgb_to_lab",
        "lab_to_rgb",
    ] {
        for input_format in PACKED_NATIVE {
            rows.push(color_row(
                operation,
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
        for (input_format, output_format) in PACKED_COLOR_DEPTH_CHANGE_PATHS {
            rows.push(color_row(
                operation,
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
    }

    for input_format in BAYER_NATIVE {
        for output_format in MASK_NATIVE {
            rows.push(color_row(
                "bayer_to_luma",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
        for output_format in PACKED_NATIVE {
            rows.push(color_row(
                "bayer_demosaic_to_rgb",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
            rows.push(color_row(
                "bayer_demosaic_bilinear_3x3_to_rgb",
                *input_format,
                *output_format,
                CvPathKind::Native,
            ));
        }
    }

    for input_format in MASK_NATIVE {
        rows.push(color_row(
            "merge_masks",
            *input_format,
            *input_format,
            CvPathKind::Native,
        ));
    }
}

fn color_row(
    operation: &'static str,
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
) -> SupportMatrixRow {
    let mut row = synthetic_row(
        "color",
        operation,
        color_operation_id(operation),
        input_format,
        output_format,
        path_kind,
    );
    row.expects_scratch = matches!(operation, "joint_histogram");
    row
}

fn swapped_color_format(format: FourCc) -> FourCc {
    match format {
        FourCc::RGBA => FourCc::BGRA,
        FourCc::BGRA => FourCc::RGBA,
        FourCc::BGR3 | FourCc::BG24 => FourCc::RGB3,
        FourCc::RG24 | FourCc::RGB3 => FourCc::BGR3,
        _ => format,
    }
}

fn append_geometry_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "rotate",
        "flip",
        "crop",
        "remap",
        "warp_affine_identity_copy",
        "warp_affine_translation_nearest",
    ] {
        for input_format in GEOMETRY_NATIVE {
            rows.push(synthetic_row(
                "geometry",
                operation,
                geometry_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
}

fn append_motion_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for (operation, native, costly) in [
        ("absolute_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("threshold_difference", LUMA_NATIVE, LUMA_DERIVED),
        ("running_average_background", LUMA_NATIVE, LUMA_DERIVED),
        ("running_variance_background", LUMA_NATIVE, LUMA_DERIVED),
        ("sparse_lucas_kanade", LUMA_NATIVE, LUMA_DERIVED),
        ("dense_block_matching", LUMA_NATIVE, LUMA_DERIVED),
        ("scene_change", LUMA_NATIVE, LUMA_DERIVED),
    ] {
        for input_format in native {
            rows.push(synthetic_row(
                "motion",
                operation,
                motion_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::Native,
            ));
        }
        for input_format in costly {
            rows.push(synthetic_row(
                "motion",
                operation,
                motion_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::DerivedLuma,
            ));
        }
    }
    for (operation, native) in [
        ("trail_motion", MASK_NATIVE),
        ("heat_map_fade", HEATMAP_NATIVE),
        ("highlight_motion", PACKED_NATIVE),
        ("extract_regions", MASK_NATIVE),
    ] {
        for input_format in native {
            rows.push(synthetic_row(
                "motion",
                operation,
                motion_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
}

fn append_draw_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "draw_primitives",
        "draw_contours",
        "draw_detections",
        "draw_component_labels",
        "draw_pose_axes",
        "draw_flow_vectors",
    ] {
        for input_format in DRAW_NATIVE {
            rows.push(synthetic_row(
                "draw",
                operation,
                draw_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
    for operation in [
        "overlay_mask",
        "draw_heat_map",
        "draw_label_map",
        "overlay_frame",
    ] {
        for input_format in PACKED_NATIVE {
            rows.push(synthetic_row(
                "draw",
                operation,
                draw_operation_id(operation),
                *input_format,
                *input_format,
                CvPathKind::Native,
            ));
        }
    }
}

fn append_aruco_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in ["sample_bit_grid", "detect_and_decode_quads"] {
        for input_format in LUMA_NATIVE {
            rows.push(synthetic_row(
                "aruco",
                operation,
                aruco_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::Native,
            ));
        }
        for input_format in LUMA_DERIVED {
            rows.push(synthetic_row(
                "aruco",
                operation,
                aruco_operation_id(operation),
                *input_format,
                FourCc::R8,
                CvPathKind::DerivedLuma,
            ));
        }
    }
    for operation in ["decode_quad", "estimate_tag_pose"] {
        rows.push(synthetic_row(
            "aruco",
            operation,
            aruco_operation_id(operation),
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

fn append_detector_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for input_format in LUMA_NATIVE {
        rows.push(synthetic_row(
            "detectors",
            "aruco_mask_prep",
            CvOperationId::DetectorArucoMaskPrep,
            *input_format,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
    for input_format in LUMA_DERIVED {
        rows.push(synthetic_row(
            "detectors",
            "aruco_mask_prep",
            CvOperationId::DetectorArucoMaskPrep,
            *input_format,
            FourCc::R8,
            CvPathKind::DerivedLuma,
        ));
    }
    for input_format in MASK_NATIVE {
        rows.push(synthetic_row(
            "detectors",
            "find_candidate_quads",
            CvOperationId::DetectorCandidateQuadFinder,
            *input_format,
            *input_format,
            CvPathKind::Native,
        ));
    }
    for input_format in PACKED_NATIVE {
        rows.push(synthetic_row(
            "detectors",
            "detect_aruco",
            CvOperationId::DetectorAruco,
            *input_format,
            *input_format,
            CvPathKind::Native,
        ));
    }
    for input_format in COLOR_PLANAR_COSTLY {
        rows.push(synthetic_row(
            "detectors",
            "detect_aruco",
            CvOperationId::DetectorAruco,
            *input_format,
            FourCc::R8,
            CvPathKind::DerivedLuma,
        ));
    }
    rows.push(synthetic_row(
        "detectors",
        "run_pipeline",
        CvOperationId::DetectorAruco,
        FourCc::R8,
        FourCc::R8,
        CvPathKind::Native,
    ));
}

fn append_contour_analysis_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "measure_contours",
        "filter_contours",
        "select_largest_contour",
        "rank_contours",
        "analyze_contours",
        "convex_hull",
        "convexity_defects",
        "enclosing_circle",
        "simplify_contours",
        "extract_quads",
        "shape_matching",
    ] {
        rows.push(synthetic_row(
            "contour",
            operation,
            contour_operation_id(operation),
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

fn append_sampling_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in ["sample_grid", "extract_patch", "sample_remap"] {
        rows.push(synthetic_row(
            "sampling",
            operation,
            CvOperationId::SamplingGridSampler,
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

fn append_calibration_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "solve_fixed_intrinsics",
        "solve_camera_calibration",
        "undistort_map",
        "estimate_pose",
        "solve_stereo",
    ] {
        rows.push(synthetic_row(
            "calibration",
            operation,
            CvOperationId::CalibrationFixedIntrinsicsSolver,
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

fn append_temporal_catalog_paths(rows: &mut Vec<SupportMatrixRow>) {
    for operation in [
        "smooth_detections",
        "smooth_observations",
        "smooth_pose_observations",
        "stabilize_tracks",
        "fuse_observations",
        "predict",
    ] {
        rows.push(synthetic_row(
            "temporal",
            operation,
            CvOperationId::Unknown,
            FourCc::R8,
            FourCc::R8,
            CvPathKind::Native,
        ));
    }
}

fn synthetic_row(
    crate_name: &'static str,
    operation: &'static str,
    operation_id: CvOperationId,
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
) -> SupportMatrixRow {
    SupportMatrixRow {
        crate_name,
        operation,
        operation_id,
        input_format,
        output_format,
        path_kind,
        input_reads_per_pixel: 1,
        output_writes_per_pixel: 1,
        materializes_intermediate: false,
        expects_scratch: !matches!(
            operation,
            "invert" | "copy" | "fill" | "combine" | "apply_sparse"
        ),
        benchmarkable: fixture_format_for_fourcc(input_format).is_some()
            && fixture_format_for_fourcc(output_format).is_some(),
    }
}

fn mask_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "threshold_otsu" => CvOperationId::MaskOtsuThreshold,
        "threshold_adaptive_mean" => CvOperationId::MaskAdaptiveMeanThreshold,
        "threshold_adaptive_gaussian" => CvOperationId::MaskAdaptiveGaussianThreshold,
        "threshold_hysteresis" => CvOperationId::MaskHysteresisThreshold,
        "threshold_triangle" => CvOperationId::MaskTriangleThreshold,
        "threshold_sauvola" => CvOperationId::MaskSauvolaThreshold,
        "threshold_niblack" => CvOperationId::MaskNiblackThreshold,
        "invert" => CvOperationId::MaskInvert,
        "apply_luma_arithmetic" => CvOperationId::MaskGrayscaleArithmetic,
        "combine" => CvOperationId::MaskCombine,
        "morphology" => CvOperationId::MaskMorphology,
        "hit_or_miss" => CvOperationId::MaskHitOrMiss,
        "reconstruct_morphology" => CvOperationId::MaskMorphologicalReconstruction,
        "connected_components" => CvOperationId::MaskConnectedComponents,
        "downscale" => CvOperationId::MaskDownscale,
        "fill_holes" => CvOperationId::MaskHoleFill,
        "clear_border" => CvOperationId::MaskBorderClear,
        "flood_fill_seeded" => CvOperationId::MaskSeededFloodFill,
        "flood_fill_luma_tolerance" => CvOperationId::MaskToleranceLumaFloodFill,
        "distance_transform" | "distance_transform_chessboard" | "distance_transform_l2" => {
            CvOperationId::MaskDistanceTransform
        }
        "remove_small_noise" => CvOperationId::MaskRemoveSmallNoise,
        "remove_small_holes" => CvOperationId::MaskRemoveSmallHoles,
        "prepare_watershed" => CvOperationId::MaskWatershedPrep,
        "filter_majority" => CvOperationId::MaskMajorityFilter,
        "prune_sparse" => CvOperationId::MaskSparsePruner,
        "skeletonize" | "skeletonize_zhang_suen" => CvOperationId::MaskSkeletonize,
        "gate_by_gradient" => CvOperationId::MaskGradientGate,
        "copy" => CvOperationId::MaskCopy,
        "fill" => CvOperationId::MaskFill,
        "apply_sparse" => CvOperationId::MaskSparseApply,
        _ => CvOperationId::Unknown,
    }
}

fn filter_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "blur_gaussian" => CvOperationId::FilterGaussianBlur,
        "blur_median" => CvOperationId::FilterMedianBlur,
        "convolve_luma" => CvOperationId::FilterConvolveLuma,
        "edge_luma" => CvOperationId::FilterEdgeLuma,
        "sobel_edges" => CvOperationId::FilterSobelEdges,
        "prewitt_edges" | "scharr_edges" => CvOperationId::FilterEdgeLuma,
        "compute_gradient" => CvOperationId::FilterGradientOutput,
        "convolve_luma_f32" => CvOperationId::FilterConvolveLumaF32,
        "contrast_stretch" => CvOperationId::FilterContrastStretch,
        "min_max_normalize" => CvOperationId::FilterMinMaxNormalize,
        "apply_lut" => CvOperationId::FilterApplyLut,
        "filter_bilateral" => CvOperationId::FilterBilateral,
        "filter_local" => CvOperationId::FilterLocal,
        "denoise_speckles" => CvOperationId::FilterSpeckleDenoise,
        "difference_of_gaussians" => CvOperationId::FilterDifferenceOfGaussians,
        "laplacian_of_gaussian" => CvOperationId::FilterLaplacianOfGaussian,
        "non_max_suppression" => CvOperationId::FilterNonMaxSuppression,
        "build_pyramid" => CvOperationId::FilterImagePyramid,
        "gamma_correction" => CvOperationId::FilterGammaCorrection,
        "equalize_histogram" => CvOperationId::FilterEqualizeHistogram,
        "unsharp_mask" => CvOperationId::FilterUnsharpMask,
        "high_boost_sharpen" => CvOperationId::FilterHighBoostSharpen,
        "clahe" => CvOperationId::FilterClahe,
        _ => CvOperationId::Unknown,
    }
}

fn color_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "threshold_color" => CvOperationId::ColorMask,
        "adjust_color" => CvOperationId::ColorAdjust,
        "bayer_to_luma" => CvOperationId::ColorBayerToLuma,
        "bayer_demosaic_to_rgb" | "bayer_demosaic_bilinear_3x3_to_rgb" => {
            CvOperationId::ColorBayerDemosaicToRgb
        }
        "channel_swap" => CvOperationId::ColorChannelSwap,
        "in_place_channel_swap" => CvOperationId::ColorInPlaceChannelSwap,
        "alpha_premultiply" => CvOperationId::ColorAlphaPremultiply,
        "alpha_unpremultiply" => CvOperationId::ColorAlphaUnpremultiply,
        "rgb_to_hsv" => CvOperationId::ColorRgbToHsv,
        "hsv_to_rgb" => CvOperationId::ColorHsvToRgb,
        "rgb_to_ycbcr" => CvOperationId::ColorRgbToYcbcr,
        "ycbcr_to_rgb" => CvOperationId::ColorYcbcrToRgb,
        "rgb_to_lab" => CvOperationId::ColorRgbToLab,
        "lab_to_rgb" => CvOperationId::ColorLabToRgb,
        "histogram_color" => CvOperationId::ColorHistogram,
        "joint_histogram" => CvOperationId::ColorJointHistogram,
        "measure_color_stats" => CvOperationId::ColorStats,
        "measure_color_percentiles" => CvOperationId::ColorPercentileStats,
        "apply_mask" => CvOperationId::ColorMaskApplicator,
        "merge_masks" => CvOperationId::ColorMergeMasks,
        _ => CvOperationId::Unknown,
    }
}

fn geometry_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "rotate" => CvOperationId::GeometryFrameRotator,
        "flip" => CvOperationId::GeometryFrameFlipper,
        "crop" => CvOperationId::GeometryFrameCropper,
        "remap" => CvOperationId::GeometryRemapper,
        "warp_affine_identity_copy" | "warp_affine_translation_nearest" => {
            CvOperationId::GeometryFrameWarper
        }
        _ => CvOperationId::Unknown,
    }
}

fn motion_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "absolute_difference" => CvOperationId::MotionAbsoluteDifference,
        "threshold_difference" => CvOperationId::MotionThresholdDifference,
        "trail_motion" => CvOperationId::MotionTrail,
        "heat_map_fade" => CvOperationId::MotionHeatMapFade,
        "highlight_motion" => CvOperationId::MotionHighlighter,
        "running_average_background" => CvOperationId::MotionRunningAverageBackground,
        "running_variance_background" => CvOperationId::MotionRunningVarianceBackground,
        "sparse_lucas_kanade" => CvOperationId::MotionSparseLucasKanade,
        "dense_block_matching" => CvOperationId::MotionDenseBlockMatching,
        "extract_regions" => CvOperationId::MotionRegionTracks,
        "scene_change" => CvOperationId::MotionFrameDifference,
        _ => CvOperationId::Unknown,
    }
}

fn draw_operation_id(_operation: &str) -> CvOperationId {
    CvOperationId::Unknown
}

fn aruco_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "sample_bit_grid" => CvOperationId::ArucoBitGridSampler,
        "detect_and_decode_quads" => CvOperationId::ArucoQuadDetectionDecoder,
        "decode_quad" => CvOperationId::ArucoQuadDecoder,
        "estimate_tag_pose" => CvOperationId::ArucoTagPoseEstimator,
        _ => CvOperationId::Unknown,
    }
}

fn contour_operation_id(operation: &str) -> CvOperationId {
    match operation {
        "measure_contours" => CvOperationId::ContourMeasurer,
        "filter_contours" => CvOperationId::ContourFilter,
        "select_largest_contour" => CvOperationId::ContourLargest,
        "rank_contours" => CvOperationId::ContourRanker,
        "analyze_contours" => CvOperationId::ContourAnalysis,
        "convex_hull" => CvOperationId::ContourConvexHull,
        "convexity_defects" => CvOperationId::ContourConvexityDefects,
        "enclosing_circle" => CvOperationId::ContourEnclosingCircle,
        "simplify_contours" => CvOperationId::ContourSimplifier,
        "extract_quads" => CvOperationId::ContourQuadExtraction,
        "shape_matching" => CvOperationId::ContourAnalysis,
        _ => CvOperationId::Unknown,
    }
}

fn is_benchmarkable(crate_name: &str, operation: &str, path: &CvPathDeclaration) -> bool {
    fixture_format_for_fourcc(path.input_format).is_some()
        && fixture_format_for_fourcc(path.output_format).is_some()
        && matches!(
            (crate_name, operation),
            ("mask", "threshold")
                | ("mask", "threshold_otsu")
                | ("mask", "threshold_adaptive_mean")
                | ("mask", "threshold_adaptive_gaussian")
                | ("mask", "threshold_hysteresis")
                | ("mask", "threshold_triangle")
                | ("mask", "threshold_sauvola")
                | ("mask", "threshold_niblack")
                | ("mask", "invert")
                | ("mask", "apply_luma_arithmetic")
                | ("mask", "combine")
                | ("mask", "morphology")
                | ("mask", "hit_or_miss")
                | ("mask", "reconstruct_morphology")
                | ("mask", "connected_components")
                | ("mask", "downscale")
                | ("mask", "fill_holes")
                | ("mask", "clear_border")
                | ("mask", "flood_fill_seeded")
                | ("mask", "flood_fill_luma_tolerance")
                | ("mask", "distance_transform")
                | ("mask", "distance_transform_chessboard")
                | ("mask", "distance_transform_l2")
                | ("mask", "remove_small_noise")
                | ("mask", "remove_small_holes")
                | ("mask", "prepare_watershed")
                | ("mask", "filter_majority")
                | ("mask", "prune_sparse")
                | ("mask", "skeletonize")
                | ("mask", "skeletonize_zhang_suen")
                | ("mask", "gate_by_gradient")
                | ("mask", "copy")
                | ("mask", "fill")
                | ("mask", "apply_sparse")
                | ("filter", "blur_box")
                | ("filter", "blur_gaussian")
                | ("filter", "blur_median")
                | ("filter", "convolve_luma")
                | ("filter", "edge_luma")
                | ("filter", "sobel_edges")
                | ("filter", "compute_gradient")
                | ("filter", "convolve_luma_f32")
                | ("filter", "contrast_stretch")
                | ("filter", "min_max_normalize")
                | ("filter", "apply_lut")
                | ("filter", "filter_bilateral")
                | ("filter", "filter_local")
                | ("filter", "denoise_speckles")
                | ("filter", "difference_of_gaussians")
                | ("filter", "laplacian_of_gaussian")
                | ("filter", "non_max_suppression")
                | ("filter", "build_pyramid")
                | ("filter", "gamma_correction")
                | ("filter", "equalize_histogram")
                | ("filter", "unsharp_mask")
                | ("filter", "high_boost_sharpen")
                | ("filter", "clahe")
                | ("color", "convert_to_luma")
                | ("color", "threshold_color")
                | ("color", "adjust_color")
                | ("color", "bayer_to_luma")
                | ("color", "bayer_demosaic_to_rgb")
                | ("color", "channel_swap")
                | ("color", "in_place_channel_swap")
                | ("color", "alpha_premultiply")
                | ("color", "alpha_unpremultiply")
                | ("color", "rgb_to_hsv")
                | ("color", "hsv_to_rgb")
                | ("color", "rgb_to_ycbcr")
                | ("color", "ycbcr_to_rgb")
                | ("color", "rgb_to_lab")
                | ("color", "lab_to_rgb")
                | ("color", "histogram_color")
                | ("color", "joint_histogram")
                | ("color", "measure_color_stats")
                | ("color", "measure_color_percentiles")
                | ("color", "apply_mask")
                | ("color", "merge_masks")
                | ("motion", "difference")
                | ("motion", "absolute_difference")
                | ("motion", "threshold_difference")
                | ("motion", "trail_motion")
                | ("motion", "heat_map_fade")
                | ("motion", "highlight_motion")
                | ("motion", "running_average_background")
                | ("motion", "running_variance_background")
                | ("motion", "sparse_lucas_kanade")
                | ("motion", "dense_block_matching")
                | ("motion", "extract_regions")
                | ("motion", "scene_change")
                | ("geometry", "resize_nearest")
                | ("geometry", "rotate")
                | ("geometry", "flip")
                | ("geometry", "crop")
                | ("geometry", "remap")
                | ("geometry", "warp_affine_identity_copy")
                | ("geometry", "warp_affine_translation_nearest")
                | ("contour", "connected_component_boundaries")
                | ("contour", "connected_component_external_boundaries")
                | ("contour", "raster_boundary_scan")
                | ("contour", "suzuki_abe_external_border_following")
                | ("contour", "suzuki_abe_ccomp_border_following")
        )
}

fn run_support_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    match (row.crate_name, row.operation) {
        ("mask", "threshold") => run_threshold_row(row, size, iterations),
        ("mask", _) => run_mask_catalog_row(row, size, iterations),
        ("filter", "blur_box") => run_box_blur_row(row, size, iterations),
        ("filter", _) => run_filter_catalog_row(row, size, iterations),
        ("color", "convert_to_luma") => run_color_to_luma_row(row, size, iterations),
        ("color", _) => run_color_catalog_row(row, size, iterations),
        ("motion", "difference") => run_frame_difference_row(row, size, iterations),
        ("motion", _) => run_motion_catalog_row(row, size, iterations),
        ("geometry", "resize_nearest") => run_nearest_resize_row(row, size, iterations),
        ("geometry", _) => run_geometry_catalog_row(row, size, iterations),
        ("contour", "connected_component_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "connected_component_external_boundaries") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "raster_boundary_scan") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_external_border_following") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", "suzuki_abe_ccomp_border_following") => {
            run_connected_component_boundaries_row(row, size, iterations)
        }
        ("contour", _) => run_contour_analysis_catalog_row(row, size, iterations),
        ("draw", _) => run_draw_catalog_row(row, size, iterations),
        ("aruco", _) => run_aruco_catalog_row(row, size, iterations),
        ("detectors", _) => run_detector_catalog_row(row, size, iterations),
        ("sampling", _) => run_sampling_catalog_row(row, size, iterations),
        ("calibration", _) => run_calibration_catalog_row(row, size, iterations),
        ("temporal", _) => run_temporal_catalog_row(row, size, iterations),
        _ => Err(EidosError::OperationFailed {
            context: "eidos-benches::support_matrix".to_owned(),
            reason: "support matrix row has no benchmark runner".to_owned(),
        }),
    }
}

fn run_threshold_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_mask_frame(size, row.output_format)?;
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 })
        .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        let mask = op.apply_with_output(ThresholdOutputArgs {
            src: &src,
            output: eidos_mask::MaskOutput::Borrowed(&mut dst),
        })?;
        let width = match mask {
            eidos_mask::MaskOutputResult::Borrowed(mask) => mask.as_frame().descriptor().width,
            eidos_mask::MaskOutputResult::Allocated(mask) => mask.as_frame().descriptor().width,
        };
        checksum = checksum.saturating_add(width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

fn run_mask_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let src_b = build_frame(size, row.input_format)?;
    let mask_input_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        row.output_format
    };
    let mask = build_mask_frame(size, mask_input_format)?;
    let mask_b = build_mask_frame(size, mask_input_format)?;
    let mut dst = build_mask_frame(size, row.output_format)?;
    let downscale_size = BenchFrameSize {
        width: size.width.saturating_div(2).max(1),
        height: size.height.saturating_div(2).max(1),
    };
    let mut downscale_dst = build_mask_frame(downscale_size, row.output_format)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "threshold_otsu" => {
            let mut op = OtsuThreshold::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(OtsuThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })? as u64);
            }
        }
        "threshold_triangle" => {
            let mut op = TriangleThreshold::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(OtsuThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })? as u64);
            }
        }
        "threshold_adaptive_mean" => {
            let mut op = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_adaptive_gaussian" => {
            let mut op = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_hysteresis" => {
            let mut op = HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_sauvola" => {
            let mut op = SauvolaThreshold::new(LocalThresholdConfig {
                radius: 3,
                k_milli: 200,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "threshold_niblack" => {
            let mut op = NiblackThreshold::new(LocalThresholdConfig {
                radius: 3,
                k_milli: -200,
            });
            for _ in 0..iterations {
                op.apply(ThresholdArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "invert" => {
            let mut op = InvertMask::new();
            for _ in 0..iterations {
                op.apply(InvertMaskArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "apply_luma_arithmetic" => {
            let mut op = GrayscaleArithmetic::new(GrayscaleArithmeticConfig {
                op: GrayscaleArithmeticOp::AbsDiff,
                threshold: Some(32),
            });
            for _ in 0..iterations {
                op.apply(GrayscaleArithmeticArgs {
                    lhs: &src,
                    rhs: &src_b,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "combine" => {
            let mut op = MaskCombine::new(MaskCombineOp::Or);
            for _ in 0..iterations {
                op.apply(MaskCombineArgs {
                    lhs: &mask,
                    rhs: &mask_b,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "morphology" => {
            let mut op = Morphology::new(MorphologyConfig {
                op: MorphologyOp::Open,
                radius: 1,
            });
            for _ in 0..iterations {
                op.apply(MorphologyArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "hit_or_miss" => {
            let kernel = HitOrMissKernel::new(
                3,
                3,
                1,
                1,
                vec![
                    HitOrMissValue::Any,
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Any,
                    HitOrMissValue::Background,
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Background,
                    HitOrMissValue::Any,
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Any,
                ],
            );
            let mut op = HitOrMiss::new(kernel);
            for _ in 0..iterations {
                op.apply(HitOrMissArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "reconstruct_morphology" => {
            let mut op = MorphologicalReconstruction::new(Connectivity::Four);
            for _ in 0..iterations {
                op.apply(MorphologicalReconstructionArgs {
                    marker: &mask,
                    mask: &mask_b,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "connected_components" => {
            let mut op = ConnectedComponents::new();
            for _ in 0..iterations {
                let components = op.apply(ConnectedComponentsArgs { mask: &mask })?;
                checksum = checksum.saturating_add(components.items.len() as u64);
            }
        }
        "downscale" => {
            let mut op = MaskDownscale::new(MaskDownscaleConfig { factor: 2 });
            for _ in 0..iterations {
                op.apply(MaskDownscaleArgs {
                    src: &mask,
                    dst: &mut downscale_dst,
                })?;
                checksum =
                    checksum.saturating_add(downscale_dst.as_frame().descriptor().width as u64);
            }
        }
        "fill_holes" => {
            let mut op = HoleFill::new();
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "clear_border" => {
            let mut op = BorderClear::new();
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "flood_fill_seeded" => {
            let mut op = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply_output(
                    FloodFillOutputMode::Mask,
                    FloodFillOutputArgs {
                        src: &mask,
                        dst: &mut dst,
                        seed_x: size.width / 2,
                        seed_y: size.height / 2,
                    },
                )? as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "flood_fill_luma_tolerance" => {
            let mut op = ToleranceLumaFloodFill::new(LumaFloodFillConfig {
                tolerance: 8,
                output: FloodFillOutputMode::Mask,
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(LumaFloodFillArgs {
                    src: &src,
                    dst: &mut dst,
                    seed_x: size.width / 2,
                    seed_y: size.height / 2,
                })? as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "distance_transform" | "distance_transform_chessboard" | "distance_transform_l2" => {
            let mut op = DistanceTransform::new();
            let metric = match row.operation {
                "distance_transform" => DistanceMetric::L1,
                "distance_transform_chessboard" => DistanceMetric::Chessboard,
                "distance_transform_l2" => DistanceMetric::L2,
                _ => unreachable!("distance transform operation filter matched unknown metric"),
            };
            for _ in 0..iterations {
                op.apply_metric(
                    metric,
                    DistanceTransformArgs {
                        src: &mask,
                        dst: &mut dst,
                    },
                )?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "remove_small_noise" => {
            let mut op = RemoveSmallNoise::new(AreaCleanupConfig { max_area: 16 });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "remove_small_holes" => {
            let mut op = RemoveSmallHoles::new(AreaCleanupConfig { max_area: 16 });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "prepare_watershed" => {
            let mut op = WatershedPrep::new(WatershedPrepConfig::exact_l2(3));
            for _ in 0..iterations {
                op.apply(DistanceTransformArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_diagnostics().peak_capacity_bytes;
        }
        "filter_majority" => {
            let mut op = MajorityFilter::new(NeighborhoodConfig {
                radius: 1,
                threshold: 5,
            });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "prune_sparse" => {
            let mut op = SparsePruner::new(NeighborhoodConfig {
                radius: 1,
                threshold: 2,
            });
            for _ in 0..iterations {
                op.apply(MaskInPlaceArgs { mask: &mut dst })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "skeletonize" => {
            let mut op = Skeletonize::with_config(SkeletonizeConfig::iterative_morphology());
            for _ in 0..iterations {
                op.apply(MorphologyArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "skeletonize_zhang_suen" => {
            let mut op = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());
            for _ in 0..iterations {
                op.apply(MorphologyArgs {
                    src: &mask,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "gate_by_gradient" => {
            let mut op = GradientGate::new(GradientGateConfig {
                radius: 1,
                min_gradient: 8,
            });
            for _ in 0..iterations {
                op.apply(GradientGateArgs {
                    mask: &mut dst,
                    gray: &src,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "copy" => {
            let mut op = MaskCopy::new();
            for _ in 0..iterations {
                op.apply(MaskCopyArgs {
                    src: &mask,
                    dst: &mut dst,
                    roi: None,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "fill" => {
            let mut op = MaskFill::new();
            for _ in 0..iterations {
                op.apply(MaskFillArgs {
                    mask: &mut dst,
                    value: 255,
                    roi: None,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "apply_sparse" => {
            let mut op = MaskSparseApply::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(MaskSparseApplyArgs {
                    src: &mask,
                    dst: &mut dst,
                    value: 255,
                })? as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!("mask operation `{}` has no benchmark runner", row.operation),
            });
        }
    }

    finish_report_with_scratch(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        scratch_high_water_bytes,
    )
}

fn run_box_blur_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_luma_frame(size, row.output_format)?;
    let mut op = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        op.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })?;
        checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

fn run_filter_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    const SHARPEN_3X3: &[i16] = &[0, -1, 0, -1, 5, -1, 0, -1, 0];
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_luma_frame(size, row.output_format)?;
    let mut luma = build_luma_frame(size, FourCc::R8)?;
    let mut edge = build_edge_frame(size)?;
    let mut edge_b = build_edge_frame(size)?;
    let mut orientation = build_luma_frame(size, FourCc::R8)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "blur_gaussian" => {
            let mut op = GaussianBlur::new(BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
        }
        "blur_median" => {
            let mut op = MedianBlur::new(BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
        }
        "convolve_luma" => {
            let mut op = ConvolveLuma::new(ConvolutionConfig {
                kernel: SHARPEN_3X3,
                width: 3,
                height: 3,
                divisor: 1,
                offset: 0,
                border: BorderMode::Clamp,
                normalization: KernelNormalization::None,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "edge_luma" => {
            let mut op = EdgeLuma::new(EdgeConfig::laplacian());
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "sobel_edges" => {
            let mut op = SobelEdges::new();
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "prewitt_edges" => {
            let mut op = EdgeLuma::new(EdgeConfig::prewitt());
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "scharr_edges" => {
            let mut op = EdgeLuma::new(EdgeConfig::scharr());
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "compute_gradient" => {
            let mut op = GradientOutput::new(EdgeConfig::sobel());
            for _ in 0..iterations {
                op.apply(GradientOutputArgs {
                    src: &src,
                    magnitude: &mut edge,
                    orientation: Some(&mut orientation),
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "convolve_luma_f32" => {
            let plan = F32KernelPlan::new(F32KernelConfig {
                kernel: vec![0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0],
                width: 3,
                height: 3,
                anchor_x: 1,
                anchor_y: 1,
                scale: 1.0,
                offset: 0.0,
                border: BorderMode::Clamp,
            })?;
            let mut op = ConvolveLumaF32::new(plan);
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "contrast_stretch" => {
            let mut op = ContrastStretch::new(ContrastStretchConfig { low: 16, high: 240 });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "min_max_normalize" => {
            let mut op = MinMaxNormalize::new();
            for _ in 0..iterations {
                let (min, max) = op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(u64::from(min) + u64::from(max));
            }
        }
        "apply_lut" => {
            let mut table = [0u8; 256];
            for (index, value) in table.iter_mut().enumerate() {
                *value = 255u8.saturating_sub(index as u8);
            }
            let op = ApplyLut::new(table);
            for _ in 0..iterations {
                op.apply(LutArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "filter_bilateral" => {
            let mut op = BilateralFilter::new(BilateralConfig {
                radius: 1,
                spatial_sigma: 1.5,
                range_sigma: 16.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "filter_local" => {
            let mut op = LocalFilter::new(LocalFilterConfig {
                radius: 1,
                mode: LocalFilterMode::Median,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
        }
        "denoise_speckles" => {
            let mut op = SpeckleDenoise::new(SpeckleDenoiseConfig {
                radius: 1,
                threshold: 8,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_pixels();
        }
        "difference_of_gaussians" => {
            let mut op = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                small_radius: 1,
                large_radius: 2,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "laplacian_of_gaussian" => {
            let mut op = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                radius: 1,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(EdgeArgs {
                    src: &src,
                    dst: &mut edge,
                })?;
                checksum = checksum.saturating_add(edge.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "non_max_suppression" => {
            let mut op = NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 8 });
            for _ in 0..iterations {
                op.apply(EdgeToEdgeArgs {
                    magnitude: &edge,
                    orientation: &orientation,
                    dst: &mut edge_b,
                })?;
                checksum = checksum.saturating_add(edge_b.as_frame().descriptor().width as u64);
            }
        }
        "build_pyramid" => {
            let mut op = ImagePyramid::new(ImagePyramidConfig {
                levels: 4,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                let output = op.apply(FrameToOwnedPyramidArgs { src: &src })?;
                checksum = checksum.saturating_add(output.levels.len() as u64);
            }
        }
        "gamma_correction" => {
            let mut op = GammaCorrection::new(GammaConfig { gamma: 2.2 });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "equalize_histogram" => {
            let mut op = EqualizeHistogram::new();
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        "unsharp_mask" => {
            let mut op = UnsharpMask::new(UnsharpMaskConfig {
                radius: 1,
                amount: 0.75,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "high_boost_sharpen" => {
            let mut op = HighBoostSharpen::new(HighBoostConfig {
                radius: 1,
                boost: 1.5,
                border: BorderMode::Clamp,
            });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "clahe" => {
            let mut op = Clahe::new(ClaheConfig {
                tile_width: 8,
                tile_height: 8,
                clip_limit: 4,
            });
            for _ in 0..iterations {
                op.apply(LumaInPlaceArgs { frame: &mut luma })?;
                checksum = checksum.saturating_add(luma.as_frame().descriptor().width as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "filter operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_scratch(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        scratch_high_water_bytes,
    )
}

fn run_color_to_luma_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_luma_frame(size, row.output_format)?;
    let mut op = ColorToLuma::new().with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        op.apply(ColorToLumaArgs {
            src: &src,
            dst: &mut dst,
        })?;
        checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

fn run_color_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_frame(size, row.output_format)?;
    let mut frame = build_frame(size, row.input_format)?;
    let mask_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        FourCc::R8
    };
    let mask_output_format = if MASK_NATIVE.contains(&row.output_format) {
        row.output_format
    } else {
        FourCc::R8
    };
    let mask = build_mask_frame(size, mask_format)?;
    let mask_b = build_mask_frame(size, mask_format)?;
    let mut mask_dst = build_mask_frame(size, mask_output_format)?;
    let mut luma_dst = if MASK_NATIVE.contains(&row.output_format) {
        Some(build_luma_frame(size, row.output_format)?)
    } else {
        None
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "threshold_color" => {
            let mut op = ColorMask::new(ColorMaskConfig::LumaRange { min: 64, max: 192 });
            for _ in 0..iterations {
                op.apply(ColorMaskArgs {
                    src: &src,
                    dst: &mut mask_dst,
                })?;
                checksum = checksum.saturating_add(mask_dst.as_frame().descriptor().width as u64);
            }
        }
        "adjust_color" => {
            let mut op = ColorAdjust::new(ColorAdjustConfig {
                brightness: 8.0,
                contrast: 1.05,
                saturation: 1.0,
                hue_degrees: 0.0,
            });
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "bayer_to_luma" => {
            let mut op = BayerToLuma::new();
            let dst = luma_dst.as_mut().ok_or(EidosError::UnsupportedFormat {
                fourcc: row.output_format,
            })?;
            for _ in 0..iterations {
                op.apply(ColorToLumaArgs {
                    src: &src,
                    dst: &mut *dst,
                })?;
                checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
            }
        }
        "bayer_demosaic_to_rgb" | "bayer_demosaic_bilinear_3x3_to_rgb" => {
            let algorithm = if row.operation == "bayer_demosaic_bilinear_3x3_to_rgb" {
                BayerDemosaicAlgorithm::Bilinear3x3
            } else {
                BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3
            };
            let mut op = BayerDemosaicToRgb::new_with_algorithm(algorithm);
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "channel_swap" => {
            let mut op = ChannelSwap::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "in_place_channel_swap" => {
            let mut op = InPlaceChannelSwap::new();
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "alpha_premultiply" => {
            let mut op = AlphaPremultiply::new();
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "alpha_unpremultiply" => {
            let mut op = AlphaUnpremultiply::new();
            for _ in 0..iterations {
                op.apply(ColorAdjustArgs { frame: &mut frame })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "rgb_to_hsv" => {
            let mut op = RgbToHsvFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "hsv_to_rgb" => {
            let mut op = HsvToRgbFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "rgb_to_ycbcr" => {
            let mut op = RgbToYcbcrFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "ycbcr_to_rgb" => {
            let mut op = YcbcrToRgbFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "rgb_to_lab" => {
            let mut op = RgbToLabFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "lab_to_rgb" => {
            let mut op = LabToRgbFrame::new();
            for _ in 0..iterations {
                op.apply(ColorConvertArgs {
                    src: &src,
                    dst: &mut dst,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "histogram_color" => {
            let mut op = ColorHistogram::new();
            for _ in 0..iterations {
                let result = op.calculate(ColorHistogramArgs { src: &src })?;
                checksum = checksum.saturating_add(result.channels[0][0] as u64);
            }
        }
        "joint_histogram" => {
            let mut op = JointHistogram::new();
            for _ in 0..iterations {
                let result = op.calculate(JointHistogramArgs { src: &src })?;
                checksum = checksum.saturating_add(result.bins.len() as u64);
            }
            scratch_high_water_bytes = 256usize
                .saturating_mul(256)
                .saturating_mul(size_of::<u32>());
        }
        "measure_color_stats" => {
            let mut op = ColorStats::new();
            for _ in 0..iterations {
                let result = op.calculate(ColorStatsArgs { src: &src })?;
                checksum = checksum.saturating_add(result.count);
            }
        }
        "measure_color_percentiles" => {
            let mut op = ColorPercentileStats::new();
            for _ in 0..iterations {
                let result = op.calculate(ColorStatsArgs { src: &src })?;
                checksum = checksum.saturating_add(result.p50[0] as u64);
            }
        }
        "apply_mask" => {
            let mut op = MaskApplicator::new();
            for _ in 0..iterations {
                op.apply(ApplyMaskArgs {
                    frame: &mut frame,
                    mask: &mask,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "merge_masks" => {
            let masks = [&mask, &mask_b];
            let mut op = MergeMasks::new();
            for _ in 0..iterations {
                op.apply(MergeMasksArgs {
                    masks: &masks,
                    dst: &mut mask_dst,
                })?;
                checksum = checksum.saturating_add(mask_dst.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = masks.len().saturating_mul(size_of::<usize>());
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "color operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_scratch(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        scratch_high_water_bytes,
    )
}

fn run_frame_difference_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let prev = build_frame(size, row.input_format)?;
    let current = build_frame(size, row.input_format)?;
    let mut dst = build_motion_mask(size, row.output_format)?;
    let mut op = FrameDifference::new(FrameDifferenceConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        op.apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })?;
        checksum = checksum.saturating_add(dst.as_frame().descriptor().width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

fn run_motion_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let prev = build_frame(size, row.input_format)?;
    let current = build_frame(size, row.input_format)?;
    let mut motion = build_motion_mask(size, FourCc::R8)?;
    let heatmap_format = if HEATMAP_NATIVE.contains(&row.output_format) {
        row.output_format
    } else {
        FourCc::R8
    };
    let mut heatmap = build_heatmap_frame(size, heatmap_format)?;
    let mut frame = build_frame(size, row.input_format)?;
    let mask_input_format = if MASK_NATIVE.contains(&row.input_format) {
        row.input_format
    } else {
        FourCc::R8
    };
    let mask = build_mask_frame(size, mask_input_format)?;
    let points = [
        MotionPoint { x: 1.0, y: 1.0 },
        MotionPoint {
            x: (size.width.saturating_sub(2)) as f32,
            y: (size.height.saturating_sub(2)) as f32,
        },
    ];
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    let mut scratch_high_water_bytes = 0usize;

    match row.operation {
        "absolute_difference" => {
            let mut op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative);
            for _ in 0..iterations {
                op.apply(AbsoluteDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut heatmap,
                })?;
                checksum = checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
            }
        }
        "threshold_difference" => {
            let mut op = ThresholdDifference::new(ThresholdDifferenceConfig::default());
            for _ in 0..iterations {
                op.apply(FrameDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut motion,
                })?;
                checksum = checksum.saturating_add(motion.as_frame().descriptor().width as u64);
            }
            scratch_high_water_bytes = op.scratch_capacity_bytes();
        }
        "trail_motion" => {
            let mut op = MotionTrail::new(MotionTrailConfig::default());
            for _ in 0..iterations {
                op.apply(MotionTrailArgs {
                    mask: &motion,
                    heatmap: &mut heatmap,
                })?;
                checksum = checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
            }
        }
        "heat_map_fade" => {
            let mut op = HeatMapFade::new(HeatMapFadeConfig::default());
            for _ in 0..iterations {
                op.apply(HeatMapFadeArgs {
                    heatmap: &mut heatmap,
                })?;
                checksum = checksum.saturating_add(heatmap.as_frame().descriptor().width as u64);
            }
        }
        "highlight_motion" => {
            let mut op = MotionHighlighter::new(HighlightMotionConfig::default());
            for _ in 0..iterations {
                op.apply(HighlightMotionArgs {
                    frame: &mut frame,
                    mask: &mask,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "running_average_background" => {
            let mut op = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());
            for _ in 0..iterations {
                op.apply(RunningAverageBackgroundArgs {
                    frame: &current,
                    dst: &mut motion,
                })?;
                checksum = checksum.saturating_add(motion.as_frame().descriptor().width as u64);
            }
        }
        "running_variance_background" => {
            let mut op = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default());
            for _ in 0..iterations {
                op.apply(RunningVarianceBackgroundArgs {
                    frame: &current,
                    dst: &mut motion,
                })?;
                checksum = checksum.saturating_add(motion.as_frame().descriptor().width as u64);
            }
        }
        "sparse_lucas_kanade" => {
            for _ in 0..iterations {
                let plan = plan_sparse_lucas_kanade(
                    SparseLucasKanadeArgs {
                        prev: &prev,
                        current: &current,
                        points: &points,
                    },
                    SparseLucasKanadeConfig::default(),
                )?;
                checksum = checksum.saturating_add(plan.point_count as u64);
            }
        }
        "dense_block_matching" => {
            for _ in 0..iterations {
                let plan = plan_dense_block_matching(
                    &prev,
                    &current,
                    DenseBlockMatchingConfig::default(),
                )?;
                checksum = checksum.saturating_add(plan.grid_width as u64);
            }
        }
        "extract_regions" => {
            for _ in 0..iterations {
                let regions = motion_regions(&motion)?;
                checksum = checksum.saturating_add(regions.items.len() as u64);
            }
        }
        "scene_change" => {
            let config = SceneChangeConfig {
                mode: SceneChangeMode::SumOnly,
                ..SceneChangeConfig::default()
            };
            for _ in 0..iterations {
                let score = score_scene_change(&prev, &current, config)?;
                checksum = checksum.saturating_add(score.mean_abs_delta.to_bits() as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "motion operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_scratch(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        scratch_high_water_bytes,
    )
}

fn run_nearest_resize_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let dst_size = BenchFrameSize {
        width: size.width.saturating_div(2).max(1),
        height: size.height.saturating_div(2).max(1),
    };
    let mut dst = build_frame(dst_size, row.output_format)?;
    let mut op = NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        op.apply(ResizeArgs {
            src: &src,
            dst: &mut dst,
            interpolation: Interpolation::Nearest,
        })?;
        checksum = checksum.saturating_add(dst.descriptor().width as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

fn run_geometry_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let mut dst = build_frame(size, row.output_format)?;
    let map = RemapGrid::from_affine(size.width, size.height, AffineTransform::IDENTITY)?;
    let rect = RectI {
        x: 0,
        y: 0,
        width: size.width,
        height: size.height,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;

    match row.operation {
        "rotate" => {
            let mut op = FrameRotator::new();
            for _ in 0..iterations {
                op.apply(RotateArgs {
                    src: &src,
                    dst: &mut dst,
                    rotation: Rotation::Rotate180,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "flip" => {
            let mut op = FrameFlipper::new();
            for _ in 0..iterations {
                op.apply(FlipArgs {
                    src: &src,
                    dst: &mut dst,
                    axis: FlipAxis::Horizontal,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "crop" => {
            let mut op = FrameCropper::new();
            for _ in 0..iterations {
                op.apply(CropArgs {
                    src: &src,
                    dst: &mut dst,
                    rect,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "remap" => {
            let mut op = Remapper::new();
            for _ in 0..iterations {
                op.apply(RemapArgs {
                    src: &src,
                    dst: &mut dst,
                    map: &map.points,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_identity_copy" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::IDENTITY,
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        "warp_affine_translation_nearest" => {
            let mut op = FrameWarper::new();
            for _ in 0..iterations {
                op.warp_affine(WarpAffineArgs {
                    src: &src,
                    dst: &mut dst,
                    dst_to_src: AffineTransform::translation(1.0, 1.0),
                    interpolation: Interpolation::Nearest,
                    border: BorderMode::Clamp,
                })?;
                checksum = checksum.saturating_add(dst.descriptor().width as u64);
            }
        }
        _ => {
            return Err(EidosError::OperationFailed {
                context: "eidos-benches::support_matrix".to_owned(),
                reason: format!(
                    "geometry operation `{}` has no benchmark runner",
                    row.operation
                ),
            });
        }
    }

    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_connected_component_boundaries_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mask = build_mask_frame(size, row.input_format)?;
    let config = eidos_contour::ContourFinderConfig {
        external_only: row.operation == "connected_component_external_boundaries",
        algorithm: match row.operation {
            "raster_boundary_scan" => ContourTraceAlgorithm::RasterBoundaryScan,
            "suzuki_abe_external_border_following" => {
                ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing
            }
            "suzuki_abe_ccomp_border_following" => {
                ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing
            }
            _ => ContourTraceAlgorithm::ConnectedComponentBoundary,
        },
        ..eidos_contour::ContourFinderConfig::default()
    };
    let mut op = ContourFinder::new(config).with_metrics_level(CvMetricsLevel::Summary);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        let contours = op.apply(ContourFinderArgs { mask: &mask })?;
        checksum = checksum.saturating_add(contours.items.len() as u64);
    }
    finish_report(
        row,
        size,
        iterations,
        setup_elapsed_ns,
        start,
        checksum,
        op.metrics(),
    )
}

fn run_draw_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mut frame = build_frame(size, row.input_format)?;
    let mask = build_mask_frame(size, FourCc::R8)?;
    let contours = synthetic_contours(size);
    let detections = synthetic_aruco_detections();
    let components = synthetic_components();
    let heatmap = build_heatmap_frame(size, FourCc::R8)?;
    let labels = vec![1u32; size.width as usize * size.height as usize];
    let overlay = build_frame(size, row.input_format)?;
    let calibration = synthetic_calibration(size);
    let flow = synthetic_flow_observations();
    let primitives = synthetic_draw_primitives(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "draw_primitives" => {
            let mut op = eidos_draw::PrimitiveDrawer::new(eidos_draw::DrawConfig::default());
            for _ in 0..iterations {
                op.apply(eidos_draw::DrawArgs {
                    frame: &mut frame,
                    primitives: &primitives,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "overlay_mask" => {
            let mut op = eidos_draw::MaskOverlay::new(
                eidos_core::Rgba8 {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 128,
                },
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::MaskOverlayArgs {
                    frame: &mut frame,
                    mask: &mask,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "draw_contours" => {
            let mut op = eidos_draw::ContourDrawer::new(
                eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::ContourDrawArgs {
                    frame: &mut frame,
                    contours: &contours,
                })?;
                checksum = checksum.saturating_add(contours.items.len() as u64);
            }
        }
        "draw_detections" => {
            let mut op = eidos_draw::DetectionDrawer::new(
                eidos_core::Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::DetectionDrawArgs {
                    frame: &mut frame,
                    detections: &detections,
                })?;
                checksum = checksum.saturating_add(detections.items.len() as u64);
            }
        }
        "draw_component_labels" => {
            let mut op = eidos_draw::ComponentLabelDrawer::new(
                eidos_draw::ComponentLabelStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_draw::ComponentLabelDrawArgs {
                        frame: &mut frame,
                        components: &components,
                    })?
                    .len() as u64,
                );
            }
        }
        "draw_pose_axes" => {
            let mut op = eidos_draw::PoseAxesDrawer::new(
                eidos_draw::PoseAxesStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::PoseAxesDrawArgs {
                    frame: &mut frame,
                    pose: synthetic_device_pose(),
                    calibration,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().height as u64);
            }
        }
        "draw_flow_vectors" => {
            let mut op = eidos_draw::FlowVectorDrawer::new(
                eidos_draw::FlowVectorStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::FlowVectorDrawArgs {
                    frame: &mut frame,
                    observations: &flow,
                })?;
                checksum = checksum.saturating_add(flow.len() as u64);
            }
        }
        "draw_heat_map" => {
            let mut op = eidos_draw::HeatMapDrawer::new(
                eidos_draw::HeatMapStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::HeatMapDrawArgs {
                    frame: &mut frame,
                    heatmap: &heatmap,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        "draw_label_map" => {
            let mut op = eidos_draw::LabelMapDrawer::new(
                eidos_draw::LabelMapStyle::default(),
                eidos_draw::DrawConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_draw::LabelMapDrawArgs {
                    frame: &mut frame,
                    labels: eidos_draw::LabelMapView {
                        labels: &labels,
                        width: size.width,
                        height: size.height,
                    },
                })?;
                checksum = checksum.saturating_add(labels.len() as u64);
            }
        }
        "overlay_frame" => {
            let mut op = eidos_draw::FrameOverlay::new(eidos_draw::DrawConfig::default());
            let src = eidos_core::OverlayFrame::try_from_frame(overlay)?;
            for _ in 0..iterations {
                op.apply(eidos_draw::FrameOverlayArgs {
                    src: &src,
                    dst: &mut frame,
                })?;
                checksum = checksum.saturating_add(frame.descriptor().width as u64);
            }
        }
        _ => return missing_runner("draw", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_contour_analysis_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let contours = synthetic_contours(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "measure_contours" => {
            let mut op = eidos_contour::ContourMeasurer::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(&contours).items.len() as u64);
            }
        }
        "filter_contours" => {
            let mut op = eidos_contour::ContourFilter::new(eidos_contour::ContourFilterConfig {
                min_points: Some(4),
                min_width: Some(2),
                min_height: Some(2),
                ..eidos_contour::ContourFilterConfig::default()
            });
            for _ in 0..iterations {
                let mut mutable_contours = contours.clone();
                op.apply(&mut mutable_contours);
                checksum = checksum.saturating_add(mutable_contours.items.len() as u64);
            }
        }
        "select_largest_contour" => {
            let mut op =
                eidos_contour::LargestContour::new(eidos_contour::LargestContourMetric::Area);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(&contours).is_some() as u64);
            }
        }
        "rank_contours" => {
            let mut op = eidos_contour::ContourRanker::new(eidos_contour::ContourRankConfig {
                metric: eidos_contour::LargestContourMetric::Area,
                limit: Some(16),
                ..eidos_contour::ContourRankConfig::default()
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.apply(&contours).indices.len() as u64);
            }
        }
        "analyze_contours" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum
                        .saturating_add(eidos_contour::analyze_contour(contour).point_count as u64);
                }
            }
        }
        "convex_hull" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum
                        .saturating_add(eidos_contour::convex_hull(contour).points.len() as u64);
                }
            }
        }
        "convexity_defects" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum.saturating_add(
                        eidos_contour::convexity_defects(contour).items.len() as u64,
                    );
                }
            }
        }
        "enclosing_circle" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum.saturating_add(
                        eidos_contour::enclosing_circle(contour)
                            .map(|circle| circle.radius as u64)
                            .unwrap_or(0),
                    );
                }
            }
        }
        "simplify_contours" => {
            let mut op =
                eidos_contour::ContourSimplifier::new(eidos_contour::SimplifyConfig::default());
            for _ in 0..iterations {
                let mut mutable_contours = contours.clone();
                op.apply(&mut mutable_contours);
                checksum = checksum.saturating_add(
                    mutable_contours
                        .items
                        .iter()
                        .map(|contour| contour.points.len() as u64)
                        .sum(),
                );
            }
        }
        "extract_quads" => {
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum
                        .saturating_add(eidos_contour::quad_candidate(contour).is_some() as u64);
                }
            }
        }
        "shape_matching" => {
            let reference = &contours.items[0];
            for _ in 0..iterations {
                for contour in &contours.items {
                    checksum = checksum.saturating_add(
                        eidos_contour::match_contour_shapes(
                            reference,
                            contour,
                            eidos_contour::ShapeMatchMetric::HuI2,
                        )
                        .score
                        .to_bits(),
                    );
                }
            }
        }
        _ => return missing_runner("contour", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_sampling_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let src = build_frame(size, row.input_format)?;
    let source = luma_source(&src, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let sample_size = eidos_sampling::SampleSize {
        width: size.width as usize,
        height: size.height as usize,
    };
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "sample_grid" => {
            let grid = eidos_sampling::GridSampler {
                origin: eidos_sampling::SamplePoint { x: 0.0, y: 0.0 },
                step_x: (size.width.max(1) as f32 / 32.0).max(1.0),
                step_y: (size.height.max(1) as f32 / 32.0).max(1.0),
                cells_x: 32,
                cells_y: 32,
            };
            let points = eidos_sampling::sample_grid_cell_centers(grid)?;
            for _ in 0..iterations {
                for point in &points {
                    checksum = checksum.saturating_add(eidos_sampling::sample_luma_bilinear(
                        eidos_sampling::BorderMode::Clamp,
                        rows,
                        sample_size.width,
                        sample_size.height,
                        point.x,
                        point.y,
                    )? as u64);
                }
            }
        }
        "extract_patch" => {
            let patch = eidos_sampling::SampleSize {
                width: 32.min(sample_size.width.max(1)),
                height: 32.min(sample_size.height.max(1)),
            };
            let mut dst = vec![0u8; patch.width * patch.height];
            for _ in 0..iterations {
                eidos_sampling::fill_luma_patch(
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    eidos_sampling::PatchOrigin { x: 0, y: 0 },
                    patch,
                    &mut dst,
                )?;
                checksum = checksum.saturating_add(dst[0] as u64);
            }
        }
        "sample_remap" => {
            let map = (0..sample_size.height)
                .flat_map(|y| {
                    (0..sample_size.width).map(move |x| eidos_sampling::RemapPoint {
                        x: x as f32,
                        y: y as f32,
                    })
                })
                .collect::<Vec<_>>();
            let map =
                eidos_sampling::DenseRemapMap::new(sample_size.width, sample_size.height, map)?;
            let mut dst = vec![0u8; sample_size.width * sample_size.height];
            for _ in 0..iterations {
                eidos_sampling::fill_luma_remap_nearest(
                    eidos_sampling::BorderMode::Clamp,
                    rows,
                    sample_size,
                    &map,
                    &mut dst,
                )?;
                checksum = checksum.saturating_add(dst[0] as u64);
            }
        }
        _ => return missing_runner("sampling", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_aruco_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let quad = synthetic_aruco_quad(size);
    let quads = eidos_aruco::ArucoQuads {
        items: vec![quad.clone()],
    };
    let dictionary = eidos_aruco::dictionary(eidos_aruco::ArucoDictionaryKind::Aruco4x4_50);
    let grid =
        eidos_aruco::BitGrid::from_marker(dictionary, 0, 0).ok_or(EidosError::OperationFailed {
            context: "eidos-benches::support_matrix".to_owned(),
            reason: "synthetic ArUco marker is missing from dictionary".to_owned(),
        })?;
    let detections = synthetic_aruco_detections();
    let calibration = synthetic_calibration(size);
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "sample_bit_grid" => {
            let mut op = eidos_aruco::BitGridSampler::new(eidos_aruco::BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: 128,
            });
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::BitGridSamplerArgs {
                        frame: &frame,
                        quad: &quad,
                    })?
                    .size() as u64,
                );
            }
        }
        "detect_and_decode_quads" => {
            let mut op =
                eidos_aruco::QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::DecodeQuadsArgs {
                        frame: &frame,
                        quads: &quads,
                    })?
                    .items
                    .len() as u64,
                );
            }
        }
        "decode_quad" => {
            let op = eidos_aruco::QuadDecoder::new(dictionary);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.decode_bits(&grid)
                        .map(|marker| marker.id as u64)
                        .unwrap_or(0),
                );
            }
        }
        "estimate_tag_pose" => {
            let mut op = eidos_aruco::TagPoseEstimator::new(0.1);
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_aruco::PoseArgs {
                        detections: &detections,
                        calibration: &calibration,
                    })?
                    .items
                    .len() as u64,
                );
            }
        }
        _ => return missing_runner("aruco", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_detector_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let mut mask = build_mask_frame(size, FourCc::R8)?;
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "aruco_mask_prep" => {
            let mut op = eidos_detectors::aruco::ArucoMaskPrep::new(
                eidos_detectors::aruco::ArucoMaskPrepConfig::default(),
            );
            for _ in 0..iterations {
                op.apply(eidos_detectors::aruco::ArucoMaskPrepArgs {
                    src: &frame,
                    dst: &mut mask,
                })?;
                checksum = checksum.saturating_add(mask.as_frame().descriptor().width as u64);
            }
        }
        "find_candidate_quads" => {
            let mut op = eidos_detectors::aruco::CandidateQuadFinder::new(
                eidos_detectors::aruco::CandidateQuadFinderConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.apply(eidos_detectors::aruco::CandidateQuadFinderArgs { mask: &mask })?
                        .items
                        .len() as u64,
                );
            }
        }
        "detect_aruco" | "run_pipeline" => {
            let mut op = eidos_detectors::aruco::ArucoDetector::new(
                eidos_detectors::aruco::ArucoDetectorConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum
                    .saturating_add(op.apply_with_report(&frame)?.detections.items.len() as u64);
            }
        }
        _ => return missing_runner("detectors", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_calibration_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let calibration = synthetic_calibration(size);
    let (objects, images) = synthetic_calibration_points();
    let views = vec![
        synthetic_calibration_view(),
        synthetic_calibration_view(),
        synthetic_calibration_view(),
    ];
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "solve_fixed_intrinsics" => {
            let mut op = eidos_calibration::FixedIntrinsicsSolver::new();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    op.evaluate(&objects, &images, calibration)
                        .map(|r| r.residuals.len() as u64)
                        .unwrap_or(0),
                );
            }
        }
        "solve_camera_calibration" => {
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::solve_camera_calibration(
                        &views,
                        eidos_calibration::CameraCalibrationSolveConfig::default(),
                    )
                    .map(|r| r.report.total_points as u64)
                    .unwrap_or(0),
                );
            }
        }
        "undistort_map" => {
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::generate_undistort_map(
                        size.width.min(256),
                        size.height.min(256),
                        calibration,
                    )
                    .map(|m| m.points.len() as u64)
                    .unwrap_or(0),
                );
            }
        }
        "estimate_pose" => {
            let pairs = synthetic_planar_pairs();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_calibration::estimate_planar_pnp(
                        &pairs,
                        eidos_calibration::PlanarPnpConfig::default(),
                    )
                    .is_some() as u64,
                );
            }
        }
        "solve_stereo" => {
            for _ in 0..iterations {
                let model =
                    eidos_calibration::default_stereo_camera_model(calibration, calibration);
                let matrix = eidos_calibration::estimate_fundamental_translation_only(&model);
                checksum = checksum.saturating_add(matrix.m[2][1].to_bits());
            }
        }
        _ => return missing_runner("calibration", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn run_temporal_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let mut detections = synthetic_aruco_detections();
    let mut observations = synthetic_observations();
    let mut poses = synthetic_pose_observations();
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "smooth_detections" => {
            let mut op =
                eidos_temporal::DetectionSmoother::new(eidos_temporal::SmoothingConfig::default());
            for i in 0..iterations {
                op.apply_for_frame(&mut detections, i);
                checksum = checksum.saturating_add(detections.items.len() as u64);
            }
        }
        "smooth_observations" => {
            let mut op = eidos_temporal::ObservationSmoother::new(
                eidos_temporal::ObservationSmoothingConfig::default(),
            );
            for i in 0..iterations {
                op.apply_for_frame(&mut observations, i);
                checksum = checksum.saturating_add(observations.len() as u64);
            }
        }
        "smooth_pose_observations" => {
            let mut op = eidos_temporal::PoseObservationSmoother::new(
                eidos_temporal::PoseSmoothingConfig::default(),
                5,
            );
            for i in 0..iterations {
                op.apply_for_frame(&mut poses, i);
                checksum = checksum.saturating_add(poses.len() as u64);
            }
        }
        "stabilize_tracks" => {
            let mut op = eidos_temporal::TrackStabilizer::new(
                eidos_temporal::TrackStabilizationConfig::default(),
            );
            for i in 0..iterations {
                checksum =
                    checksum.saturating_add(op.update_for_frame(&observations, i).len() as u64);
            }
        }
        "fuse_observations" => {
            let mut op = eidos_temporal::ObservationConsensus::new(
                eidos_temporal::ConsensusConfig::default(),
            );
            for _ in 0..iterations {
                checksum = checksum.saturating_add(op.update(&observations).accepted.len() as u64);
            }
        }
        "predict" => {
            let history = observations.clone();
            for _ in 0..iterations {
                checksum = checksum.saturating_add(
                    eidos_temporal::predict_observation(
                        &history,
                        eidos_temporal::PredictionConfig::default(),
                    )
                    .map(|p| p.observation.points.len() as u64)
                    .unwrap_or(0),
                );
            }
        }
        _ => return missing_runner("temporal", row.operation),
    }
    finish_report_with_scratch(row, size, iterations, setup_elapsed_ns, start, checksum, 0)
}

fn finish_report(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    metrics: &CvOperationMetrics,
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
        },
        metrics_enabled: true,
        operation_metrics: Some(metrics.clone()),
    })
}

fn finish_report_with_scratch(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
    setup_elapsed_ns: u128,
    start: Instant,
    checksum: u64,
    scratch_high_water_bytes: usize,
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
        },
        metrics_enabled: false,
        operation_metrics: None,
    })
}

fn build_frame(size: BenchFrameSize, fourcc: FourCc) -> Result<eidos_core::FrameLease, EidosError> {
    let format =
        fixture_format_for_fourcc(fourcc).ok_or(EidosError::UnsupportedFormat { fourcc })?;
    deterministic_frame_fixture(size, format, 0).build()
}

fn build_luma_frame(size: BenchFrameSize, fourcc: FourCc) -> Result<LumaFrame, EidosError> {
    LumaFrame::try_from_frame(build_frame(size, fourcc)?)
}

fn build_edge_frame(size: BenchFrameSize) -> Result<EdgeFrame, EidosError> {
    EdgeFrame::try_from_frame(build_frame(size, FourCc::R8)?)
}

fn build_mask_frame(size: BenchFrameSize, fourcc: FourCc) -> Result<MaskFrame, EidosError> {
    MaskFrame::try_from_frame(build_frame(size, fourcc)?)
}

fn build_motion_mask(size: BenchFrameSize, fourcc: FourCc) -> Result<MotionMask, EidosError> {
    MotionMask::try_from_frame(build_frame(size, fourcc)?)
}

fn build_heatmap_frame(size: BenchFrameSize, fourcc: FourCc) -> Result<HeatMapFrame, EidosError> {
    HeatMapFrame::try_from_frame(build_frame(size, fourcc)?)
}

fn synthetic_contours(size: BenchFrameSize) -> eidos_contour::Contours {
    let width = size.width.max(8) as i32;
    let height = size.height.max(8) as i32;
    let mut items = Vec::with_capacity(64);
    let step_x = (width / 8).max(4);
    let step_y = (height / 8).max(4);
    for y in 0..8 {
        for x in 0..8 {
            let x0 = x * step_x;
            let y0 = y * step_y;
            let x1 = (x0 + step_x / 2).min(width - 1);
            let y1 = (y0 + step_y / 2).min(height - 1);
            items.push(eidos_contour::Contour {
                points: vec![
                    PointI { x: x0, y: y0 },
                    PointI { x: x1, y: y0 },
                    PointI { x: x1, y: y1 },
                    PointI { x: x0, y: y1 },
                    PointI { x: x0, y: y0 },
                ],
            });
        }
    }
    eidos_contour::Contours { items }
}

fn synthetic_draw_primitives(size: BenchFrameSize) -> Vec<eidos_draw::DrawPrimitive> {
    let w = size.width.max(2) as i32 - 1;
    let h = size.height.max(2) as i32 - 1;
    let color = eidos_core::Rgba8 {
        r: 255,
        g: 255,
        b: 0,
        a: 255,
    };
    vec![
        eidos_draw::DrawPrimitive::Line {
            start: PointI { x: 0, y: 0 },
            end: PointI { x: w, y: h },
            color,
        },
        eidos_draw::DrawPrimitive::Rect {
            rect: RectI {
                x: 1,
                y: 1,
                width: (w / 4).max(1) as u32,
                height: (h / 4).max(1) as u32,
            },
            color,
            filled: false,
        },
    ]
}

fn synthetic_aruco_quad(size: BenchFrameSize) -> eidos_aruco::ArucoQuad {
    let w = size.width.max(8) as i32;
    let h = size.height.max(8) as i32;
    eidos_aruco::ArucoQuad {
        corners: [
            PointI { x: 1, y: 1 },
            PointI {
                x: (w / 4).max(2),
                y: 1,
            },
            PointI {
                x: (w / 4).max(2),
                y: (h / 4).max(2),
            },
            PointI {
                x: 1,
                y: (h / 4).max(2),
            },
        ],
    }
}

fn synthetic_aruco_detections() -> eidos_aruco::ArucoDetections {
    eidos_aruco::ArucoDetections {
        items: vec![eidos_aruco::ArucoDetection2d {
            id: 1,
            rotation: 0,
            hamming_distance: 0,
            quad: eidos_aruco::ArucoQuad {
                corners: [
                    PointI { x: 10, y: 10 },
                    PointI { x: 50, y: 10 },
                    PointI { x: 50, y: 50 },
                    PointI { x: 10, y: 50 },
                ],
            },
        }],
    }
}

fn synthetic_components() -> Components {
    Components {
        items: vec![Component {
            label: 1,
            area: 1600,
            min_x: 10,
            min_y: 10,
            max_x: 50,
            max_y: 50,
        }],
    }
}

fn synthetic_flow_observations() -> Vec<SparseFlowObservation> {
    vec![SparseFlowObservation {
        flow: FlowVector {
            start: MotionPoint { x: 8.0, y: 8.0 },
            end: MotionPoint { x: 24.0, y: 16.0 },
            dx: 16.0,
            dy: 8.0,
        },
        status: SparseFlowStatus::Tracked,
        error: 0.0,
    }]
}

fn synthetic_calibration(size: BenchFrameSize) -> eidos_calibration::CameraCalibration {
    eidos_calibration::CameraCalibration {
        intrinsics: eidos_calibration::CameraIntrinsics::new(
            size.width.max(1) as f64,
            size.height.max(1) as f64,
            size.width as f64 * 0.5,
            size.height as f64 * 0.5,
        ),
        distortion: eidos_calibration::DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: eidos_calibration::LensModel::Pinhole,
    }
}

fn synthetic_device_pose() -> eidos_calibration::DevicePose {
    eidos_calibration::DevicePose {
        translation: eidos_calibration::Translation3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        rotation: eidos_calibration::Rotation3 {
            roll: 0.0,
            pitch: 0.0,
            yaw: 0.0,
        },
    }
}

fn synthetic_calibration_points() -> (
    Vec<eidos_calibration::Point3>,
    Vec<eidos_calibration::PixelCoordinate>,
) {
    (
        vec![
            eidos_calibration::Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            eidos_calibration::Point3 {
                x: 1.0,
                y: 0.0,
                z: 1.0,
            },
            eidos_calibration::Point3 {
                x: 0.0,
                y: 1.0,
                z: 1.0,
            },
            eidos_calibration::Point3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
        ],
        vec![
            eidos_calibration::PixelCoordinate { u: 10.0, v: 20.0 },
            eidos_calibration::PixelCoordinate { u: 110.0, v: 20.0 },
            eidos_calibration::PixelCoordinate { u: 10.0, v: 120.0 },
            eidos_calibration::PixelCoordinate { u: 110.0, v: 120.0 },
        ],
    )
}

fn synthetic_planar_pairs() -> Vec<eidos_calibration::CalibrationPointPair> {
    (0..4)
        .map(|i| eidos_calibration::CalibrationPointPair {
            object: eidos_calibration::Point2 {
                x: (i % 2) as f64,
                y: (i / 2) as f64,
            },
            image: eidos_calibration::Point2 {
                x: 10.0 + (i % 2) as f64 * 100.0,
                y: 20.0 + (i / 2) as f64 * 100.0,
            },
        })
        .collect()
}

fn synthetic_calibration_view() -> eidos_calibration::CalibrationView {
    eidos_calibration::CalibrationView::new(synthetic_planar_pairs())
}

fn synthetic_observations() -> Vec<eidos_temporal::StructuredObservation> {
    vec![
        eidos_temporal::StructuredObservation::new(
            1,
            vec![eidos_temporal::ObservationPoint { x: 10.0, y: 10.0 }],
        )
        .with_confidence(0.9),
        eidos_temporal::StructuredObservation::new(
            1,
            vec![eidos_temporal::ObservationPoint { x: 12.0, y: 11.0 }],
        )
        .with_confidence(0.9),
    ]
}

fn synthetic_pose_observations() -> Vec<eidos_temporal::PoseObservation> {
    vec![eidos_temporal::PoseObservation {
        id: 1,
        position: [0.0, 0.0, 1.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        confidence: 1.0,
    }]
}

fn missing_runner<T>(crate_name: &str, operation: &str) -> Result<T, EidosError> {
    Err(EidosError::OperationFailed {
        context: "eidos-benches::support_matrix".to_owned(),
        reason: format!("{crate_name} operation `{operation}` has no benchmark runner"),
    })
}

fn fixture_format_for_fourcc(fourcc: FourCc) -> Option<FixtureFormat> {
    match fourcc {
        FourCc::R8 => Some(FixtureFormat::R8),
        FourCc::GREY => Some(FixtureFormat::Grey),
        FourCc::RG24 => Some(FixtureFormat::Rgb3),
        FourCc::RGB3 => Some(FixtureFormat::Rgb3FourCc),
        FourCc::BGR3 => Some(FixtureFormat::Bgr3),
        FourCc::BG24 => Some(FixtureFormat::Bg24),
        FourCc::RGBA => Some(FixtureFormat::Rgba),
        FourCc::BGRA => Some(FixtureFormat::Bgra),
        FourCc::YUYV => Some(FixtureFormat::Yuyv),
        FourCc::NV12 => Some(FixtureFormat::Nv12),
        FourCc::RGGB => Some(FixtureFormat::BayerRggb),
        FourCc::BGGR => Some(FixtureFormat::BayerBggr),
        FourCc::GBRG => Some(FixtureFormat::BayerGbrg),
        FourCc::GRBG => Some(FixtureFormat::BayerGrbg),
        _ => None,
    }
}

fn format_label(fourcc: FourCc) -> &'static str {
    match fourcc {
        FourCc::R8 => "r8",
        FourCc::GREY => "grey",
        FourCc::RG24 => "rg24",
        FourCc::RGB3 => "rgb3",
        FourCc::BGR3 => "bgr3",
        FourCc::BG24 => "bg24",
        FourCc::RGBA => "rgba",
        FourCc::BGRA => "bgra",
        FourCc::YUYV => "yuyv",
        FourCc::NV12 => "nv12",
        FourCc::RGGB => "rggb",
        FourCc::BGGR => "bggr",
        FourCc::GBRG => "gbrg",
        FourCc::GRBG => "grbg",
        _ => "other",
    }
}

fn fourcc_label(fourcc: FourCc) -> String {
    fourcc.to_string().trim_end().to_owned()
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn operation_method(crate_name: &str, operation: &str) -> &'static str {
    match (crate_name, operation) {
        ("mask", "threshold") => "fixed >= scalar threshold over luma source",
        ("mask", "threshold_otsu") => "Otsu between-class variance histogram threshold",
        ("mask", "threshold_triangle") => "Zack-Rogers-Latt triangle histogram threshold",
        ("mask", "threshold_adaptive_mean") => "box-window local mean adaptive threshold",
        ("mask", "threshold_adaptive_gaussian") => "Gaussian-weighted local adaptive threshold",
        ("mask", "threshold_hysteresis") => "two-level 8-connected hysteresis threshold",
        ("mask", "threshold_sauvola") => "Sauvola local statistics threshold",
        ("mask", "threshold_niblack") => "Niblack local statistics threshold",
        ("mask", "invert") => "in-place mask inversion",
        ("mask", "apply_luma_arithmetic") => "two-source luma arithmetic with optional threshold",
        ("mask", "combine") => "binary mask combine",
        ("mask", "morphology") => "3x3 rectangular binary morphology open",
        ("mask", "hit_or_miss") => "centered 3x3 ternary hit-or-miss transform",
        ("mask", "reconstruct_morphology") => "iterative geodesic morphological reconstruction",
        ("mask", "connected_components") => "run-length connected component labeling",
        ("mask", "downscale") => "binary block-average downscale",
        ("mask", "fill_holes") => "background flood-fill hole filling",
        ("mask", "clear_border") => "run-length 4-connected border component removal",
        ("mask", "flood_fill_seeded") => "seeded 4-connected binary flood fill",
        ("mask", "flood_fill_luma_tolerance") => "seeded 4-connected luma tolerance flood fill",
        ("mask", "distance_transform") => "two-pass city-block L1 distance transform",
        ("mask", "distance_transform_chessboard") => {
            "two-pass chessboard Chebyshev distance transform"
        }
        ("mask", "distance_transform_l2") => {
            "Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap"
        }
        ("mask", "remove_small_noise") => "run-length component max-area foreground cleanup",
        ("mask", "remove_small_holes") => "background inversion plus component max-area hole fill",
        ("mask", "prepare_watershed") => {
            "Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold"
        }
        ("mask", "filter_majority") => "integral-image 3x3 majority filter",
        ("mask", "prune_sparse") => "integral-image 3x3 sparse-neighborhood pruning",
        ("mask", "skeletonize") => "iterative binary morphology skeletonization",
        ("mask", "skeletonize_zhang_suen") => "Zhang-Suen binary thinning skeletonization",
        ("mask", "gate_by_gradient") => "3x3 rectangular morphological-gradient mask gate",
        ("mask", "copy") => "mask copy",
        ("mask", "fill") => "mask fill",
        ("mask", "apply_sparse") => "sparse mask value application",
        ("filter", "blur_box") => "separable sliding-window box blur, clamp border",
        ("filter", "blur_gaussian") => "separable binomial Gaussian blur, clamp border",
        ("filter", "blur_median") => "3x3 windowed median blur, clamp border",
        ("filter", "convolve_luma") => "3x3 i16 sharpen convolution, clamp border",
        ("filter", "edge_luma") => "3x3 Laplacian edge response",
        ("filter", "sobel_edges") => "3x3 Sobel edge magnitude",
        ("filter", "prewitt_edges") => "3x3 Prewitt edge magnitude",
        ("filter", "scharr_edges") => "3x3 Scharr edge magnitude",
        ("filter", "compute_gradient") => "3x3 Sobel magnitude and orientation",
        ("filter", "convolve_luma_f32") => "3x3 f32 sharpen convolution, clamp border",
        ("filter", "contrast_stretch") => "linear low/high contrast stretch",
        ("filter", "min_max_normalize") => "linear min/max normalization",
        ("filter", "apply_lut") => "in-place lookup table transform",
        ("filter", "filter_bilateral") => "radius-1 disc bilateral filter, clamp border",
        ("filter", "filter_local") => "3x3 local median rank filter, clamp border",
        ("filter", "denoise_speckles") => "3x3 local median speckle denoise",
        ("filter", "difference_of_gaussians") => "separable binomial difference of Gaussians",
        ("filter", "laplacian_of_gaussian") => "separable binomial Gaussian plus 3x3 Laplacian",
        ("filter", "non_max_suppression") => "Sobel-gradient directional non-maximum suppression",
        ("filter", "build_pyramid") => "iterative half-scale luma image pyramid build",
        ("filter", "gamma_correction") => "in-place gamma lookup-table correction",
        ("filter", "equalize_histogram") => "CDF histogram equalization",
        ("filter", "unsharp_mask") => "separable Gaussian unsharp mask",
        ("filter", "high_boost_sharpen") => "separable Gaussian high-boost sharpening",
        ("filter", "clahe") => "tile-local CLAHE histogram equalization",
        ("color", "convert_to_luma") => "BT.601 integer weighted luma conversion",
        ("color", "threshold_color") => "luma-range color mask threshold",
        ("color", "adjust_color") => "per-channel brightness/contrast adjustment",
        ("color", "bayer_to_luma") => "raw Bayer plane copy to luma",
        ("color", "bayer_demosaic_to_rgb") => "green-smoothed 3x3 Bayer demosaic",
        ("color", "bayer_demosaic_bilinear_3x3_to_rgb") => "standard 3x3 bilinear Bayer demosaic",
        ("color", "channel_swap") => "out-of-place RGB/BGR channel-order swap",
        ("color", "in_place_channel_swap") => "in-place RGB/BGR channel-order swap",
        ("color", "alpha_premultiply") => "straight-alpha RGB premultiply",
        ("color", "alpha_unpremultiply") => "straight-alpha RGB unpremultiply",
        ("color", "rgb_to_hsv") => "RGB->HSV cylindrical encoded transform",
        ("color", "hsv_to_rgb") => "HSV->RGB cylindrical fixed-point encoded transform",
        ("color", "rgb_to_ycbcr") => "BT.601 fixed-point integer RGB->YCbCr",
        ("color", "ycbcr_to_rgb") => "BT.601 fixed-point integer YCbCr->RGB",
        ("color", "rgb_to_lab") => "CIE Lab D65 encoded sRGB transform",
        ("color", "lab_to_rgb") => "CIE Lab D65 encoded sRGB inverse transform",
        ("color", "histogram_color") => "streamed per-channel 8-bit color histogram",
        ("color", "joint_histogram") => "streamed 2D joint channel histogram",
        ("color", "measure_color_stats") => "streamed per-channel mean/stddev/min/max",
        ("color", "measure_color_percentiles") => "streamed exact 8-bit histogram percentiles",
        ("color", "apply_mask") => "mask-gated RGB zeroing",
        ("color", "merge_masks") => "row-wise OR merge of masks",
        ("motion", "difference") => "absolute luma difference with fixed threshold",
        ("motion", "absolute_difference") => "absolute luma difference heat map",
        ("motion", "threshold_difference") => "low/high threshold luma hysteresis motion mask",
        ("motion", "trail_motion") => "saturating motion trail heat-map accumulation",
        ("motion", "heat_map_fade") => "saturating heat-map decay",
        ("motion", "highlight_motion") => "packed-frame mask highlight",
        ("motion", "running_average_background") => "exponential running-average background model",
        ("motion", "running_variance_background") => {
            "running mean/variance sigma-gated background model"
        }
        ("motion", "sparse_lucas_kanade") => "sparse Lucas-Kanade planning",
        ("motion", "dense_block_matching") => "dense block-matching planning",
        ("motion", "extract_regions") => "run-length connected motion-region extraction",
        ("motion", "scene_change") => "global absolute luma scene-change sum",
        ("geometry", "resize_nearest") => "nearest-neighbor downscale resampling",
        ("geometry", "rotate") => "180-degree frame rotation copy",
        ("geometry", "flip") => "horizontal frame flip copy",
        ("geometry", "crop") => "identity rectangular crop copy",
        ("geometry", "remap") => "identity point-map nearest remap, clamp border",
        ("geometry", "warp_affine_identity_copy") => {
            "identity affine nearest warp copy fast path, clamp border"
        }
        ("geometry", "warp_affine_translation_nearest") => {
            "translated affine nearest warp, clamp border"
        }
        ("contour", "connected_component_boundaries") => {
            "scanline four-connected components, boundary pixels, background-component hole hierarchy"
        }
        ("contour", "connected_component_external_boundaries") => {
            "scanline four-connected components, external boundary pixels only"
        }
        ("contour", "raster_boundary_scan") => {
            "raster boundary-pixel scan, external boundary groups only"
        }
        ("contour", "suzuki_abe_external_border_following") => {
            "Suzuki-Abe-style Moore-neighbor external border following"
        }
        ("contour", "suzuki_abe_ccomp_border_following") => {
            "Suzuki-Abe raster border following with CCOMP outer/hole hierarchy"
        }
        ("contour", "measure_contours") => "axis-aligned contour bounds and point count scan",
        ("contour", "filter_contours") => "predicate filter over contour measurements",
        ("contour", "select_largest_contour") => "single-pass largest contour selection",
        ("contour", "rank_contours") => "sort contour indices by configured metric",
        ("contour", "analyze_contours") => "spatial moments, Hu moments, and shape metrics",
        ("contour", "convex_hull") => "monotonic-chain convex hull",
        ("contour", "convexity_defects") => "convex-hull edge farthest-point defects",
        ("contour", "enclosing_circle") => "Ritter-style minimum enclosing circle approximation",
        ("contour", "simplify_contours") => "Douglas-Peucker contour simplification",
        ("contour", "extract_quads") => "Douglas-Peucker quad candidate extraction",
        ("contour", "shape_matching") => "Hu-moment contour shape distance",
        ("draw", "draw_primitives") => "Bresenham lines, filled rectangles, and circles",
        ("draw", "overlay_mask") => "alpha mask overlay over packed color frame",
        ("draw", "draw_contours") => "polyline contour rasterization",
        ("draw", "draw_detections") => "detection bounding-box overlay",
        ("draw", "draw_component_labels") => "component label colorization overlay",
        ("draw", "draw_pose_axes") => "projected pose-axis line rasterization",
        ("draw", "draw_flow_vectors") => "sparse optical-flow vector rasterization",
        ("draw", "draw_heat_map") => "heat-map lookup colorization",
        ("draw", "draw_label_map") => "label-map palette colorization",
        ("draw", "overlay_frame") => "alpha blend packed color frame overlay",
        ("sampling", "sample_grid") => "regular luma grid point sampling",
        ("sampling", "extract_patch") => "rectangular luma patch extraction",
        ("sampling", "sample_remap") => "nearest-neighbor luma remap sampling",
        ("calibration", "solve_fixed_intrinsics") => "fixed-intrinsics calibration solve",
        ("calibration", "solve_camera_calibration") => "camera calibration normal-equation solve",
        ("calibration", "undistort_map") => "Brown-Conrady undistort map generation",
        ("calibration", "estimate_pose") => "planar pose estimation solve",
        ("calibration", "solve_stereo") => "stereo baseline parameter solve",
        ("temporal", "smooth_detections") => "exponential detection smoothing",
        ("temporal", "smooth_observations") => "exponential observation smoothing",
        ("temporal", "smooth_pose_observations") => "exponential pose observation smoothing",
        ("temporal", "stabilize_tracks") => "track stabilization state update",
        ("temporal", "fuse_observations") => "weighted observation fusion",
        ("temporal", "predict") => "constant-velocity temporal prediction",
        ("aruco", "sample_bit_grid") => "perspective-correct ArUco bit-grid sampling",
        ("aruco", "detect_and_decode_quads") => "quad candidate ArUco decode pipeline",
        ("aruco", "decode_quad") => "ArUco dictionary Hamming decode",
        ("aruco", "estimate_tag_pose") => "single-tag planar pose estimate",
        ("detectors", "aruco_mask_prep") => "adaptive-threshold ArUco mask preparation",
        ("detectors", "find_candidate_quads") => "contour quad candidate detector",
        ("detectors", "detect_aruco") => "ArUco marker detection pipeline",
        ("detectors", "run_pipeline") => "configured detector pipeline dispatch",
        _ => "not benchmarked",
    }
}
