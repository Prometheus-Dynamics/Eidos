use eidos_benches::{
    BenchFrameSize, BenchInputFixture, operation_support_summary,
    operation_support_summary_markdown, run_support_rows_benchmarks,
    run_support_rows_benchmarks_with_fixture, support_benchmarks_markdown, support_matrix_markdown,
    support_matrix_rows, support_metrics_coverage_markdown, support_metrics_crate_markdowns,
    support_metrics_index_markdown,
};
use std::collections::BTreeSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let should_bench = args.iter().any(|arg| arg == "--bench");
    let matrix_out = arg_value(&args, "--matrix-out");
    let summary_out = arg_value(&args, "--summary-out");
    let bench_out = arg_value(&args, "--bench-out");
    let metrics_dir = arg_value(&args, "--metrics-dir");
    let crate_filter = csv_filter(&args, &["--crates", "--crate"]);
    let operation_filter = csv_filter(&args, &["--operations", "--operation", "--ops", "--op"]);
    let progress = args.iter().any(|arg| arg == "--progress");
    let iterations = arg_value(&args, "--iterations")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(10);
    let width = arg_value(&args, "--width")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(64);
    let height = arg_value(&args, "--height")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(48);

    let rows = filter_rows(support_matrix_rows(), &crate_filter, &operation_filter);
    let summary = operation_support_summary_markdown(&operation_support_summary(&rows));
    let should_print_matrix = matrix_out.is_none() && metrics_dir.is_none();
    if let Some(path) = summary_out {
        std::fs::write(path, &summary)?;
    }
    let matrix = support_matrix_markdown(&rows);
    if let Some(path) = matrix_out {
        std::fs::write(path, &matrix)?;
    } else if should_print_matrix {
        print!("{summary}\n");
        print!("{matrix}");
    }
    if should_bench {
        let reports =
            run_support_rows_benchmarks(&rows, BenchFrameSize { width, height }, iterations)?;
        let benchmarks = support_benchmarks_markdown(&reports);
        if let Some(path) = bench_out {
            std::fs::write(path, benchmarks)?;
        } else {
            println!();
            print!("{benchmarks}");
        }
    }
    if let Some(path) = metrics_dir {
        let sizes = arg_value(&args, "--sizes")
            .map(|value| parse_sizes(&value))
            .transpose()?
            .unwrap_or_else(default_metric_sizes);
        let fixtures = arg_value(&args, "--fixtures")
            .or_else(|| arg_value(&args, "--fixture"))
            .map(|value| parse_fixtures(&value))
            .transpose()?
            .unwrap_or_else(default_metric_fixtures);
        let mut reports = Vec::new();
        for size in sizes {
            for fixture in fixtures.iter().copied() {
                reports.extend(run_support_rows_benchmarks_with_fixture(
                    &rows, size, iterations, progress, fixture,
                )?);
            }
        }
        write_metrics_dir(&path, &reports)?;
    }
    Ok(())
}

fn csv_filter(args: &[String], names: &[&str]) -> Option<BTreeSet<String>> {
    let values = names
        .iter()
        .filter_map(|name| arg_value(args, name))
        .flat_map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect::<BTreeSet<_>>();
    (!values.is_empty()).then_some(values)
}

fn filter_rows(
    rows: Vec<eidos_benches::SupportMatrixRow>,
    crate_filter: &Option<BTreeSet<String>>,
    operation_filter: &Option<BTreeSet<String>>,
) -> Vec<eidos_benches::SupportMatrixRow> {
    rows.into_iter()
        .filter(|row| {
            crate_filter
                .as_ref()
                .is_none_or(|filter| filter.contains(row.crate_name))
                && operation_filter
                    .as_ref()
                    .is_none_or(|filter| filter.contains(row.operation))
        })
        .collect()
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|window| window[0] == name)
        .map(|window| window[1].clone())
}

fn default_metric_sizes() -> Vec<BenchFrameSize> {
    vec![BenchFrameSize::VGA, BenchFrameSize::HD, BenchFrameSize::FHD]
}

fn default_metric_fixtures() -> Vec<BenchInputFixture> {
    BenchInputFixture::BENCH_SUITE.to_vec()
}

fn parse_fixtures(value: &str) -> Result<Vec<BenchInputFixture>, Box<dyn std::error::Error>> {
    let mut fixtures = Vec::new();
    for part in value.split(',').filter(|part| !part.trim().is_empty()) {
        let fixture =
            BenchInputFixture::parse(part).ok_or_else(|| format!("invalid fixture `{part}`"))?;
        if !fixtures.contains(&fixture) {
            fixtures.push(fixture);
        }
    }
    if fixtures.is_empty() {
        return Err("at least one --fixtures entry is required".into());
    }
    Ok(fixtures)
}

fn parse_sizes(value: &str) -> Result<Vec<BenchFrameSize>, Box<dyn std::error::Error>> {
    let mut sizes = Vec::new();
    for part in value.split(',').filter(|part| !part.trim().is_empty()) {
        let (width, height) = part
            .trim()
            .split_once('x')
            .ok_or_else(|| format!("invalid size `{part}`, expected WIDTHxHEIGHT"))?;
        sizes.push(BenchFrameSize {
            width: width.parse()?,
            height: height.parse()?,
        });
    }
    if sizes.is_empty() {
        return Err("at least one --sizes entry is required".into());
    }
    Ok(sizes)
}

fn write_metrics_dir(
    path: &str,
    reports: &[eidos_benches::SupportBenchmarkReport],
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(path)?;
    std::fs::write(
        std::path::Path::new(path).join("index.md"),
        support_metrics_index_markdown(reports),
    )?;
    std::fs::write(
        std::path::Path::new(path).join("coverage.md"),
        support_metrics_coverage_markdown(),
    )?;
    for (crate_name, markdown) in support_metrics_crate_markdowns(reports) {
        std::fs::write(
            std::path::Path::new(path).join(format!("{crate_name}.md")),
            markdown,
        )?;
    }
    Ok(())
}
