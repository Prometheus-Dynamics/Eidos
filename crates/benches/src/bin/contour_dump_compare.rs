use std::{collections::BTreeMap, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let eidos = arg_value(&args, "--eidos")
        .map(PathBuf::from)
        .ok_or("--eidos is required")?;
    let opencv = arg_value(&args, "--opencv")
        .map(PathBuf::from)
        .ok_or("--opencv is required")?;
    let out = arg_value(&args, "--out").map(PathBuf::from);

    let eidos_frames = read_contours(&eidos)?;
    let opencv_frames = read_contours(&opencv)?;
    let markdown = render_report(&eidos, &opencv, &eidos_frames, &opencv_frames);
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

#[derive(Clone, Copy, Debug, Default)]
struct ContourRow {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    points: usize,
    area: f64,
    perimeter: f64,
}

fn read_contours(
    path: &PathBuf,
) -> Result<BTreeMap<usize, Vec<ContourRow>>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut frames = BTreeMap::<usize, Vec<ContourRow>>::new();
    for line in text.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let cols = line.split(',').collect::<Vec<_>>();
        if cols.len() != 9 {
            return Err(format!("invalid contour CSV row in {}: {line}", path.display()).into());
        }
        let frame = cols[0].parse::<usize>()?;
        frames.entry(frame).or_default().push(ContourRow {
            x: cols[2].parse()?,
            y: cols[3].parse()?,
            width: cols[4].parse()?,
            height: cols[5].parse()?,
            points: cols[6].parse()?,
            area: cols[7].parse()?,
            perimeter: cols[8].parse()?,
        });
    }
    Ok(frames)
}

fn render_report(
    eidos_path: &PathBuf,
    opencv_path: &PathBuf,
    eidos: &BTreeMap<usize, Vec<ContourRow>>,
    opencv: &BTreeMap<usize, Vec<ContourRow>>,
) -> String {
    let mut frames = eidos.keys().copied().collect::<Vec<_>>();
    for frame in opencv.keys().copied() {
        if !frames.contains(&frame) {
            frames.push(frame);
        }
    }
    frames.sort_unstable();

    let mut stats = CompareStats::default();
    for frame in frames {
        let empty = Vec::new();
        let e = eidos.get(&frame).unwrap_or(&empty);
        let o = opencv.get(&frame).unwrap_or(&empty);
        stats.frames += 1;
        stats.eidos_contours += e.len();
        stats.opencv_contours += o.len();
        stats.eidos_points += e.iter().map(|row| row.points).sum::<usize>();
        stats.opencv_points += o.iter().map(|row| row.points).sum::<usize>();
        let mut opencv_by_bounds = BTreeMap::<(i32, i32, i32, i32), Vec<ContourRow>>::new();
        for row in o {
            opencv_by_bounds.entry(row.bounds()).or_default().push(*row);
        }
        for row in e {
            if let Some(candidates) = opencv_by_bounds.get_mut(&row.bounds()) {
                if let Some(other) = candidates.pop() {
                    stats.bounds_matches += 1;
                    stats.area_abs_delta += (row.area - other.area).abs();
                    stats.perimeter_abs_delta += (row.perimeter - other.perimeter).abs();
                }
            }
        }
    }

    let mut out = String::new();
    out.push_str("# Contour Dump Comparison\n\n");
    out.push_str(&format!("- eidos: `{}`\n", eidos_path.display()));
    out.push_str(&format!("- opencv: `{}`\n", opencv_path.display()));
    out.push_str(&format!("- frames: {}\n\n", stats.frames));
    out.push_str("| Metric | Value |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!(
        "| eidos_contours_avg | {:.2} |\n",
        avg(stats.eidos_contours, stats.frames)
    ));
    out.push_str(&format!(
        "| opencv_contours_avg | {:.2} |\n",
        avg(stats.opencv_contours, stats.frames)
    ));
    out.push_str(&format!(
        "| eidos_points_avg | {:.2} |\n",
        avg(stats.eidos_points, stats.frames)
    ));
    out.push_str(&format!(
        "| opencv_points_avg | {:.2} |\n",
        avg(stats.opencv_points, stats.frames)
    ));
    out.push_str(&format!(
        "| bounds_match_count | {} |\n",
        stats.bounds_matches
    ));
    out.push_str(&format!(
        "| bounds_match_rate_vs_eidos | {:.4}% |\n",
        percent(stats.bounds_matches, stats.eidos_contours)
    ));
    out.push_str(&format!(
        "| matched_area_abs_delta_avg | {:.4} |\n",
        avg_f64(stats.area_abs_delta, stats.bounds_matches)
    ));
    out.push_str(&format!(
        "| matched_perimeter_abs_delta_avg | {:.4} |\n",
        avg_f64(stats.perimeter_abs_delta, stats.bounds_matches)
    ));
    out
}

#[derive(Default)]
struct CompareStats {
    frames: usize,
    eidos_contours: usize,
    opencv_contours: usize,
    eidos_points: usize,
    opencv_points: usize,
    bounds_matches: usize,
    area_abs_delta: f64,
    perimeter_abs_delta: f64,
}

impl ContourRow {
    fn bounds(self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }
}

fn avg(value: usize, frames: usize) -> f64 {
    value as f64 / frames.max(1) as f64
}

fn avg_f64(value: f64, count: usize) -> f64 {
    if count == 0 {
        0.0
    } else {
        value / count as f64
    }
}

fn percent(value: usize, total: usize) -> f64 {
    if total == 0 {
        100.0
    } else {
        value as f64 * 100.0 / total as f64
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
