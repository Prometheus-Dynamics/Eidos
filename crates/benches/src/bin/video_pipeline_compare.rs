use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
struct StageSamples {
    local: Vec<u128>,
    cm5: Vec<u128>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let local = arg_value(&raw, "--local")
        .map(PathBuf::from)
        .ok_or("--local is required")?;
    let cm5 = arg_value(&raw, "--cm5")
        .map(PathBuf::from)
        .ok_or("--cm5 is required")?;
    let out = arg_value(&raw, "--out").map(PathBuf::from);

    let mut stages = BTreeMap::<(String, &'static str), StageSamples>::new();
    collect_csv(&local, Target::Local, &mut stages)?;
    collect_csv(&cm5, Target::Cm5, &mut stages)?;

    let markdown = render_report(&local, &cm5, &stages);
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

#[derive(Clone, Copy)]
enum Target {
    Local,
    Cm5,
}

fn collect_csv(
    path: &Path,
    target: Target,
    stages: &mut BTreeMap<(String, &'static str), StageSamples>,
) -> Result<(), Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines();
    let header = lines.next().ok_or("missing CSV header")?;
    let header = parse_csv_line(header);
    let variant_index = column_index(&header, "variant")?;
    let stage_columns = [
        ("clahe", "clahe_ns"),
        ("adaptive_mean_threshold", "adaptive_mean_threshold_ns"),
        ("candidate_source_contours", "candidate_source_contours_ns"),
        ("detector_total", "detector_total_ns"),
        (
            "pipeline_total_excluding_input_copy",
            "pipeline_total_excluding_input_copy_ns",
        ),
    ]
    .map(|(stage, column)| Ok((stage, column_index(&header, column)?)))
    .into_iter()
    .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;

    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let row = parse_csv_line(line);
        let Some(variant) = row.get(variant_index) else {
            continue;
        };
        for (stage, index) in &stage_columns {
            let Some(value) = row.get(*index).and_then(|value| value.parse::<u128>().ok()) else {
                continue;
            };
            if value == 0 {
                continue;
            }
            let samples = stages.entry((variant.clone(), *stage)).or_default();
            match target {
                Target::Local => samples.local.push(value),
                Target::Cm5 => samples.cm5.push(value),
            }
        }
    }
    Ok(())
}

fn render_report(
    local: &Path,
    cm5: &Path,
    stages: &BTreeMap<(String, &'static str), StageSamples>,
) -> String {
    let mut out = String::new();
    out.push_str("# Video Pipeline x86-to-CM5 Ratios\n\n");
    out.push_str(&format!("- local_csv: `{}`\n", local.display()));
    out.push_str(&format!("- cm5_csv: `{}`\n\n", cm5.display()));
    out.push_str("| Variant | Stage | Local Avg | CM5 Avg | CM5 / Local |\n");
    out.push_str("| --- | --- | ---: | ---: | ---: |\n");
    for ((variant, stage), samples) in stages {
        let local_avg = avg_ns(&samples.local);
        let cm5_avg = avg_ns(&samples.cm5);
        let ratio = match (local_avg, cm5_avg) {
            (Some(local), Some(cm5)) if local > 0.0 => format!("{:.2}x", cm5 / local),
            _ => "-".to_owned(),
        };
        out.push_str(&format!(
            "| {variant} | {stage} | {} | {} | {ratio} |\n",
            fmt_avg(local_avg),
            fmt_avg(cm5_avg),
        ));
    }
    out
}

fn avg_ns(values: &[u128]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<u128>() as f64 / values.len() as f64)
}

fn fmt_avg(value: Option<f64>) -> String {
    let Some(value) = value else {
        return "-".to_owned();
    };
    fmt_duration(Duration::from_nanos(value.min(u64::MAX as f64) as u64))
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

fn column_index(header: &[String], name: &str) -> Result<usize, Box<dyn std::error::Error>> {
    header
        .iter()
        .position(|column| column == name)
        .ok_or_else(|| format!("missing CSV column `{name}`").into())
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut columns = Vec::new();
    let mut column = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                column.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                columns.push(std::mem::take(&mut column));
            }
            _ => column.push(ch),
        }
    }
    columns.push(column);
    columns
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
