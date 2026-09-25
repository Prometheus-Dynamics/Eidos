use eidos_benches::{
    BenchCacheMode, BenchFrameSize, BenchInputFixture, expected_myra_matrix_cells_csv,
    myra_matrix_coverage_markdown, myra_operation_variants_csv, operation_support_summary,
    operation_support_summary_markdown, registered_support_route_contracts,
    run_support_rows_benchmarks_with_cache_mode,
    run_support_rows_benchmarks_with_fixture_and_cache_mode, support_benchmarks_markdown,
    support_capabilities_csv, support_capabilities_markdown, support_matrix_markdown,
    support_matrix_rows, support_metrics_coverage_markdown, support_metrics_crate_markdowns,
    support_metrics_index_markdown, support_route_contract_summary_csv, support_route_manifest_csv,
    support_route_observations_csv,
};
use eidos_core::{CvPathKind, FourCc};
use std::collections::BTreeSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let should_bench = args.iter().any(|arg| arg == "--bench");
    let matrix_out = arg_value(&args, "--matrix-out");
    let summary_out = arg_value(&args, "--summary-out");
    let coverage_out = arg_value(&args, "--coverage-out");
    let variant_manifest_out = arg_value(&args, "--variant-manifest-out");
    let cell_manifest_out = arg_value(&args, "--cell-manifest-out");
    let route_contract_manifest_out = arg_value(&args, "--route-contract-manifest-out");
    let route_contract_summary_out = arg_value(&args, "--route-contract-summary-out");
    let bench_out = arg_value(&args, "--bench-out");
    let metrics_dir = arg_value(&args, "--metrics-dir");
    let crate_filter = csv_filter(&args, &["--crates", "--crate"]);
    let operation_filter = csv_filter(&args, &["--operations", "--operation", "--ops", "--op"]);
    let format_filter = format_filter(&args)?;
    let path_kind_filter = path_kind_filter(&args)?;
    let progress = args.iter().any(|arg| arg == "--progress");
    let cache_mode = arg_value(&args, "--cache-mode")
        .map(|value| parse_cache_mode(&value))
        .transpose()?
        .unwrap_or(BenchCacheMode::Default);
    let iterations = arg_value(&args, "--iterations")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(10);
    let width = arg_value(&args, "--width")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(64);
    let height = arg_value(&args, "--height")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(48);

    let rows = filter_rows(
        support_matrix_rows(),
        &crate_filter,
        &operation_filter,
        &format_filter,
        &path_kind_filter,
    );
    let summary = operation_support_summary_markdown(&operation_support_summary(&rows));
    let should_print_matrix = matrix_out.is_none() && metrics_dir.is_none();
    if let Some(path) = summary_out {
        std::fs::write(path, &summary)?;
    }
    if let Some(path) = coverage_out {
        std::fs::write(path, myra_matrix_coverage_markdown())?;
    }
    if let Some(path) = variant_manifest_out {
        std::fs::write(path, myra_operation_variants_csv())?;
    }
    if let Some(path) = cell_manifest_out {
        std::fs::write(path, expected_myra_matrix_cells_csv())?;
    }
    if let Some(path) = route_contract_manifest_out {
        std::fs::write(
            path,
            support_route_manifest_csv(&registered_support_route_contracts()?)?,
        )?;
    }
    if let Some(path) = route_contract_summary_out {
        std::fs::write(
            path,
            support_route_contract_summary_csv(&registered_support_route_contracts()?)?,
        )?;
    }
    let matrix = support_matrix_markdown(&rows);
    if let Some(path) = matrix_out {
        std::fs::write(path, &matrix)?;
    } else if should_print_matrix {
        println!("{summary}");
        print!("{matrix}");
    }
    if should_bench {
        let reports = run_support_rows_benchmarks_with_cache_mode(
            &rows,
            BenchFrameSize { width, height },
            iterations,
            cache_mode,
        )?;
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
                reports.extend(run_support_rows_benchmarks_with_fixture_and_cache_mode(
                    &rows, size, iterations, progress, fixture, cache_mode,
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
    format_filter: &Option<Vec<FourCc>>,
    path_kind_filter: &Option<Vec<CvPathKind>>,
) -> Vec<eidos_benches::SupportMatrixRow> {
    rows.into_iter()
        .filter(|row| {
            crate_filter
                .as_ref()
                .is_none_or(|filter| filter.contains(row.crate_name))
                && operation_filter
                    .as_ref()
                    .is_none_or(|filter| filter.contains(row.operation))
                && format_filter.as_ref().is_none_or(|filter| {
                    filter.contains(&row.input_format) && filter.contains(&row.output_format)
                })
                && path_kind_filter
                    .as_ref()
                    .is_none_or(|filter| filter.contains(&row.path_kind))
        })
        .collect()
}

fn format_filter(args: &[String]) -> Result<Option<Vec<FourCc>>, Box<dyn std::error::Error>> {
    let mut formats = Vec::new();
    for value in arg_values(args, "--format-set") {
        for part in value
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            let set = match normalize_arg(part).as_str() {
                "commonvideo" => common_video_formats(),
                "nativebest" => native_best_formats(),
                _ => return Err(format!("invalid --format-set `{part}`").into()),
            };
            push_unique_formats(&mut formats, &set);
        }
    }
    for value in arg_values(args, "--formats") {
        for part in value
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            let format = parse_fourcc(part)?;
            if !formats.contains(&format) {
                formats.push(format);
            }
        }
    }
    Ok((!formats.is_empty()).then_some(formats))
}

fn path_kind_filter(
    args: &[String],
) -> Result<Option<Vec<CvPathKind>>, Box<dyn std::error::Error>> {
    let mut kinds = Vec::new();
    for name in ["--path-kind", "--path-kinds"] {
        for value in arg_values(args, name) {
            for part in value
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
            {
                let kind = parse_path_kind(part)?;
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
    }
    if arg_values(args, "--format-set")
        .iter()
        .flat_map(|value| value.split(','))
        .any(|part| normalize_arg(part) == "nativebest")
        && !kinds.contains(&CvPathKind::Native)
    {
        kinds.push(CvPathKind::Native);
    }
    Ok((!kinds.is_empty()).then_some(kinds))
}

fn parse_fourcc(value: &str) -> Result<FourCc, Box<dyn std::error::Error>> {
    let format = match normalize_arg(value).as_str() {
        "r8" => FourCc::R8,
        "grey" | "gray" => FourCc::GREY,
        "nv12" => FourCc::NV12,
        "yuyv" => FourCc::YUYV,
        "rg24" | "rgb" => FourCc::RG24,
        "rgb3" => FourCc::RGB3,
        "bgr3" => FourCc::BGR3,
        "bg24" | "bgr" => FourCc::BG24,
        "rgba" => FourCc::RGBA,
        "bgra" => FourCc::BGRA,
        "rggb" => FourCc::RGGB,
        "bggr" => FourCc::BGGR,
        "gbrg" => FourCc::GBRG,
        "grbg" => FourCc::GRBG,
        _ => return Err(format!("invalid FourCC `{value}`").into()),
    };
    Ok(format)
}

fn parse_path_kind(value: &str) -> Result<CvPathKind, Box<dyn std::error::Error>> {
    let kind = match normalize_arg(value).as_str() {
        "native" => CvPathKind::Native,
        "derivedluma" => CvPathKind::DerivedLuma,
        "converted" => CvPathKind::Converted,
        "materializedintermediate" => CvPathKind::MaterializedIntermediate,
        "unsupported" => CvPathKind::Unsupported,
        _ => return Err(format!("invalid path kind `{value}`").into()),
    };
    Ok(kind)
}

fn common_video_formats() -> Vec<FourCc> {
    vec![
        FourCc::R8,
        FourCc::GREY,
        FourCc::NV12,
        FourCc::YUYV,
        FourCc::RGBA,
        FourCc::BGRA,
    ]
}

fn native_best_formats() -> Vec<FourCc> {
    vec![
        FourCc::R8,
        FourCc::GREY,
        FourCc::NV12,
        FourCc::RGBA,
        FourCc::BGRA,
        FourCc::RGGB,
        FourCc::BGGR,
        FourCc::GBRG,
        FourCc::GRBG,
    ]
}

fn push_unique_formats(dst: &mut Vec<FourCc>, src: &[FourCc]) {
    for format in src {
        if !dst.contains(format) {
            dst.push(*format);
        }
    }
}

fn normalize_arg(value: &str) -> String {
    value
        .chars()
        .filter(|ch| *ch != '_' && *ch != '-' && !ch.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|window| window[0] == name)
        .map(|window| window[1].clone())
}

fn arg_values(args: &[String], name: &str) -> Vec<String> {
    args.windows(2)
        .filter(|window| window[0] == name)
        .map(|window| window[1].clone())
        .collect()
}

fn default_metric_sizes() -> Vec<BenchFrameSize> {
    vec![BenchFrameSize::VGA, BenchFrameSize::HD, BenchFrameSize::FHD]
}

fn default_metric_fixtures() -> Vec<BenchInputFixture> {
    BenchInputFixture::BENCH_SUITE.to_vec()
}

fn parse_cache_mode(value: &str) -> Result<BenchCacheMode, Box<dyn std::error::Error>> {
    BenchCacheMode::parse(value).ok_or_else(|| {
        format!("invalid --cache-mode `{value}`, expected default, warm, or cold").into()
    })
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
        support_metrics_coverage_markdown(reports),
    )?;
    std::fs::write(
        std::path::Path::new(path).join("capabilities.md"),
        support_capabilities_markdown(reports),
    )?;
    std::fs::write(
        std::path::Path::new(path).join("capabilities.csv"),
        support_capabilities_csv(reports),
    )?;
    std::fs::write(
        std::path::Path::new(path).join("route-observations.csv"),
        support_route_observations_csv(reports),
    )?;
    for (crate_name, markdown) in support_metrics_crate_markdowns(reports) {
        std::fs::write(
            std::path::Path::new(path).join(format!("{crate_name}.md")),
            markdown,
        )?;
    }
    Ok(())
}
