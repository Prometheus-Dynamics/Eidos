use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let eidos = arg_value(&args, "--eidos")
        .map(PathBuf::from)
        .ok_or("--eidos is required")?;
    let opencv = arg_value(&args, "--opencv")
        .map(PathBuf::from)
        .ok_or("--opencv is required")?;
    let out = arg_value(&args, "--out").map(PathBuf::from);

    let eidos_report = parse_report(&fs::read_to_string(&eidos)?);
    let opencv_report = parse_report(&fs::read_to_string(&opencv)?);
    let markdown = render_report(&eidos, &opencv, &eidos_report, &opencv_report);

    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, markdown)?;
    } else {
        print!("{markdown}");
    }
    Ok(())
}

#[derive(Default)]
struct StageReport {
    stages: BTreeMap<String, u128>,
    counts: BTreeMap<String, f64>,
}

fn parse_report(text: &str) -> StageReport {
    let mut report = StageReport::default();
    let mut table = TableKind::None;
    for line in text.lines() {
        if line.starts_with("| Stage |") {
            table = TableKind::Stages;
            continue;
        }
        if line.starts_with("| Count |") {
            table = TableKind::Counts;
            continue;
        }
        if !line.starts_with('|') || line.starts_with("| ---") {
            continue;
        }
        let columns = line
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect::<Vec<_>>();
        if columns.len() < 4 {
            continue;
        }
        match table {
            TableKind::Stages => {
                if let Some(duration) = parse_duration(columns[1]) {
                    report.stages.insert(columns[0].to_owned(), duration);
                }
            }
            TableKind::Counts => {
                if let Ok(avg) = columns[2].replace(',', "").parse::<f64>() {
                    report.counts.insert(columns[0].to_owned(), avg);
                }
            }
            TableKind::None => {}
        }
    }
    report
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TableKind {
    None,
    Stages,
    Counts,
}

fn render_report(
    eidos_path: &Path,
    opencv_path: &Path,
    eidos: &StageReport,
    opencv: &StageReport,
) -> String {
    let stage_pairs = [
        (
            "mask",
            "mask_prep_adaptive_mean_invert",
            "adaptive_threshold",
        ),
        ("contours", "contour_trace", "find_contours"),
        (
            "quad_filter",
            "candidate_filter_approx_poly",
            "approx_filter",
        ),
        (
            "candidate_source",
            "candidate_source_total",
            "total_no_decode",
        ),
    ];
    let count_pairs = [
        (
            "mask_foreground_pixels",
            "mask_foreground_pixels",
            "mask_foreground_pixels",
        ),
        ("contours", "contours", "contours"),
        ("contour_points", "contour_points", "contour_points"),
        ("accepted_quads", "accepted_quads", "accepted_quads"),
        (
            "rejected_contours",
            "rejected_contours",
            "rejected_contours",
        ),
    ];

    let mut out = String::new();
    out.push_str("# Eidos vs OpenCV ArUco-Like Stage Comparison\n\n");
    out.push_str(&format!("- eidos: `{}`\n", eidos_path.display()));
    out.push_str(&format!("- opencv: `{}`\n\n", opencv_path.display()));

    out.push_str("| Stage | Eidos Avg | OpenCV Avg | Eidos / OpenCV |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    for (label, eidos_key, opencv_key) in stage_pairs {
        let eidos_value = eidos.stages.get(eidos_key).copied();
        let opencv_value = opencv.stages.get(opencv_key).copied();
        out.push_str(&format!(
            "| {label} | {} | {} | {} |\n",
            fmt_duration_opt(eidos_value),
            fmt_duration_opt(opencv_value),
            fmt_ratio(eidos_value, opencv_value),
        ));
    }

    out.push_str("\n| Count | Eidos Avg | OpenCV Avg | Delta |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    for (label, eidos_key, opencv_key) in count_pairs {
        let eidos_value = eidos.counts.get(eidos_key).copied();
        let opencv_value = opencv.counts.get(opencv_key).copied();
        out.push_str(&format!(
            "| {label} | {} | {} | {} |\n",
            fmt_count_opt(eidos_value),
            fmt_count_opt(opencv_value),
            fmt_delta(eidos_value, opencv_value),
        ));
    }
    out
}

fn parse_duration(value: &str) -> Option<u128> {
    let mut parts = value.split_whitespace();
    let amount = parts.next()?.replace(',', "").parse::<f64>().ok()?;
    let unit = parts.next()?;
    let nanos = match unit {
        "ms" => amount * 1_000_000.0,
        "us" | "µs" => amount * 1_000.0,
        "ns" => amount,
        _ => return None,
    };
    Some(nanos.round() as u128)
}

fn fmt_duration_opt(value: Option<u128>) -> String {
    value
        .map(|value| {
            let duration = Duration::from_nanos(value.min(u128::from(u64::MAX)) as u64);
            fmt_duration(duration)
        })
        .unwrap_or_else(|| "-".to_owned())
}

fn fmt_duration(value: Duration) -> String {
    let nanos = value.as_nanos();
    if nanos >= 1_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else if nanos >= 1_000 {
        format!("{:.2} us", nanos as f64 / 1_000.0)
    } else {
        format!("{nanos} ns")
    }
}

fn fmt_ratio(eidos: Option<u128>, opencv: Option<u128>) -> String {
    match (eidos, opencv) {
        (Some(eidos), Some(opencv)) if opencv > 0 => {
            format!("{:.2}x", eidos as f64 / opencv as f64)
        }
        _ => "-".to_owned(),
    }
}

fn fmt_count_opt(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.2}"))
        .unwrap_or_else(|| "-".to_owned())
}

fn fmt_delta(eidos: Option<f64>, opencv: Option<f64>) -> String {
    match (eidos, opencv) {
        (Some(eidos), Some(opencv)) => format!("{:+.2}", eidos - opencv),
        _ => "-".to_owned(),
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
