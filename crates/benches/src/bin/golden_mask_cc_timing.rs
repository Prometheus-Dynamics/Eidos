#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::{
    convert::TryInto,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use eidos_mask::{
    ComponentRunOnlineBoundsLabelArgs, ComponentRunOnlineBoundsLabeler,
    ComponentRunOnlineLabelConfig, ComponentRunOnlineLabelScratch, ComponentRunSpan,
};

#[derive(Clone)]
struct MaskCase {
    label: String,
    width: usize,
    height: usize,
    bytes: Vec<u8>,
}

#[derive(Clone)]
struct CaseRuns {
    runs: Vec<ComponentRunSpan>,
    row_offsets: Vec<usize>,
    run_count: usize,
    mask_pixels: usize,
}

#[derive(Clone)]
struct Record {
    label: String,
    width: usize,
    height: usize,
    run_count: usize,
    mask_pixels: usize,
    labels: usize,
    unions: usize,
    finds: usize,
    prev_scans: usize,
    same_hit_rows: usize,
    emit_runs: Duration,
    label_runs: Duration,
    total: Duration,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let cases = load_cases(&args.mask_dir)?;
    if cases.is_empty() {
        return Err("no *_solid.png masks found".into());
    }

    let mut records = Vec::with_capacity(cases.len());
    for case in &cases {
        let mut last = None;
        for iteration in 0..args.warmup.saturating_add(args.repeats) {
            let emit_start = Instant::now();
            let runs = match args.emit.as_str() {
                "scalar" => emit_row_runs_scalar_flat(case),
                "chunk8" => emit_row_runs_chunk8_flat(case),
                other => return Err(format!("unknown --emit mode: {other}").into()),
            };
            let emit_elapsed = emit_start.elapsed();

            let label_start = Instant::now();
            let report = label_row_runs(&runs, args.merge_gap)?;
            let label_elapsed = label_start.elapsed();

            if iteration >= args.warmup {
                last = Some(Record {
                    label: case.label.clone(),
                    width: case.width,
                    height: case.height,
                    run_count: runs.run_count,
                    mask_pixels: runs.mask_pixels,
                    labels: report.labels,
                    unions: report.unions,
                    finds: report.finds,
                    prev_scans: report.prev_scans,
                    same_hit_rows: report.same_hit_rows,
                    emit_runs: emit_elapsed,
                    label_runs: label_elapsed,
                    total: emit_elapsed + label_elapsed,
                });
            }
        }
        records.push(last.expect("at least one repeat"));
    }

    write_records(&records);
    write_stats(&records);
    Ok(())
}

struct Args {
    mask_dir: PathBuf,
    repeats: usize,
    warmup: usize,
    merge_gap: u32,
    emit: String,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut mask_dir = None;
        let mut repeats = 5usize;
        let mut warmup = 2usize;
        let mut merge_gap = 5u32;
        let mut emit = "chunk8".to_string();
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--mask-dir" => mask_dir = Some(PathBuf::from(required(&mut iter, "--mask-dir")?)),
                "--repeats" => repeats = required_string(&mut iter, "--repeats")?.parse()?,
                "--warmup" => warmup = required_string(&mut iter, "--warmup")?.parse()?,
                "--merge-gap" => merge_gap = required_string(&mut iter, "--merge-gap")?.parse()?,
                "--emit" => emit = required_string(&mut iter, "--emit")?,
                "-h" | "--help" => {
                    println!(
                        "usage: golden_mask_cc_timing --mask-dir solid_masks [--repeats N] [--warmup N] [--merge-gap N] [--emit scalar|chunk8]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        Ok(Self {
            mask_dir: mask_dir.ok_or("--mask-dir is required")?,
            repeats,
            warmup,
            merge_gap,
            emit,
        })
    }
}

fn required(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    flag: &str,
) -> Result<std::ffi::OsString, Box<dyn Error>> {
    iter.next()
        .ok_or_else(|| format!("missing value for {flag}").into())
}

fn required_string(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    flag: &str,
) -> Result<String, Box<dyn Error>> {
    required(iter, flag)?
        .into_string()
        .map_err(|_| format!("{flag} value must be valid UTF-8").into())
}

fn load_cases(mask_dir: &Path) -> Result<Vec<MaskCase>, Box<dyn Error>> {
    let mut paths = fs::read_dir(mask_dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().ends_with("_solid.png"))
        })
        .collect::<Vec<_>>();
    paths.sort();
    let mut cases = Vec::with_capacity(paths.len());
    for path in paths {
        let label = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix("_solid.png"))
            .ok_or("invalid solid mask filename")?
            .to_string();
        let image = image::open(&path)?.into_luma8();
        cases.push(MaskCase {
            label,
            width: image.width() as usize,
            height: image.height() as usize,
            bytes: image.into_raw(),
        });
    }
    Ok(cases)
}

fn emit_row_runs_scalar_flat(case: &MaskCase) -> CaseRuns {
    let mut runs = Vec::new();
    let mut row_offsets = Vec::with_capacity(case.height.saturating_add(1));
    let mut run_count = 0usize;
    let mut mask_pixels = 0usize;
    for y in 0..case.height {
        row_offsets.push(runs.len());
        let row = &case.bytes[y * case.width..(y + 1) * case.width];
        let mut x = 0usize;
        while x < case.width {
            while x < case.width && row[x] == 0 {
                x += 1;
            }
            if x >= case.width {
                break;
            }
            let start = x;
            while x < case.width && row[x] != 0 {
                x += 1;
            }
            let end = x;
            mask_pixels = mask_pixels.saturating_add(end.saturating_sub(start));
            runs.push(ComponentRunSpan {
                y: y as u32,
                start_x: start as u32,
                end_x: end as u32,
                label: 0,
            });
        }
        run_count = runs.len();
    }
    row_offsets.push(runs.len());
    CaseRuns {
        runs,
        row_offsets,
        run_count,
        mask_pixels,
    }
}

fn emit_row_runs_chunk8_flat(case: &MaskCase) -> CaseRuns {
    let mut runs = Vec::new();
    let mut row_offsets = Vec::with_capacity(case.height.saturating_add(1));
    let mut mask_pixels = 0usize;
    for y in 0..case.height {
        row_offsets.push(runs.len());
        let row = &case.bytes[y * case.width..(y + 1) * case.width];
        let mut x = 0usize;
        while x < case.width {
            while x + 8 <= case.width && load_u64(row, x) == 0 {
                x += 8;
            }
            while x < case.width && row[x] == 0 {
                x += 1;
            }
            if x >= case.width {
                break;
            }
            let start = x;
            while x + 8 <= case.width && load_u64(row, x) == u64::MAX {
                x += 8;
            }
            while x < case.width && row[x] != 0 {
                x += 1;
            }
            let end = x;
            mask_pixels = mask_pixels.saturating_add(end.saturating_sub(start));
            runs.push(ComponentRunSpan {
                y: y as u32,
                start_x: start as u32,
                end_x: end as u32,
                label: 0,
            });
        }
    }
    row_offsets.push(runs.len());
    CaseRuns {
        run_count: runs.len(),
        runs,
        row_offsets,
        mask_pixels,
    }
}

#[inline(always)]
fn load_u64(row: &[u8], x: usize) -> u64 {
    u64::from_ne_bytes(row[x..x + 8].try_into().expect("u64 chunk in bounds"))
}

struct LabelReport {
    labels: usize,
    unions: usize,
    finds: usize,
    prev_scans: usize,
    same_hit_rows: usize,
}

fn label_row_runs(runs: &CaseRuns, merge_gap: u32) -> Result<LabelReport, Box<dyn Error>> {
    let labeler = ComponentRunOnlineBoundsLabeler::new(ComponentRunOnlineLabelConfig {
        merge_gap,
        reuse_identical_previous_row: true,
        resolve_first_previous_label: true,
    });
    let mut scratch = ComponentRunOnlineLabelScratch::default();
    let mut parent = vec![0usize];
    let mut x0 = vec![0usize];
    let mut y0 = vec![0usize];
    let mut x1 = vec![0usize];
    let mut y1 = vec![0usize];
    let mut pixels = vec![0usize];
    let mut previous = Vec::<ComponentRunSpan>::new();
    let mut current = Vec::<ComponentRunSpan>::new();
    let mut unions = 0usize;
    let mut finds = 0usize;
    let mut prev_scans = 0usize;
    let mut same_hit_rows = 0usize;

    for y in 0..runs.row_offsets.len().saturating_sub(1) {
        current.clear();
        let start = runs.row_offsets[y];
        let end = runs.row_offsets[y + 1];
        let row = &runs.runs[start..end];
        current.extend_from_slice(row);
        let report = labeler.apply(
            ComponentRunOnlineBoundsLabelArgs {
                current_runs: current.as_mut_slice(),
                previous_runs: previous.as_slice(),
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        )?;
        unions = unions.saturating_add(report.union_count);
        finds = finds.saturating_add(report.find_count);
        prev_scans = prev_scans.saturating_add(report.previous_scan_count);
        same_hit_rows = same_hit_rows.saturating_add(usize::from(report.same_hit_row));
        previous.clear();
        previous.extend_from_slice(&current);
    }
    Ok(LabelReport {
        labels: parent.len().saturating_sub(1),
        unions,
        finds,
        prev_scans,
        same_hit_rows,
    })
}

fn write_records(records: &[Record]) {
    println!(
        "label,width,height,run_count,mask_pixels,labels,unions,finds,prev_scans,same_hit_rows,emit_runs_us,label_runs_us,total_us"
    );
    for record in records {
        println!(
            "{},{},{},{},{},{},{},{},{},{},{:.3},{:.3},{:.3}",
            record.label,
            record.width,
            record.height,
            record.run_count,
            record.mask_pixels,
            record.labels,
            record.unions,
            record.finds,
            record.prev_scans,
            record.same_hit_rows,
            us(record.emit_runs),
            us(record.label_runs),
            us(record.total),
        );
    }
}

fn write_stats(records: &[Record]) {
    eprintln!("metric,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms");
    stat("emit_runs", records.iter().map(|r| r.emit_runs));
    stat("label_runs", records.iter().map(|r| r.label_runs));
    stat("emit_plus_label", records.iter().map(|r| r.total));
    stat_count("run_count", records.iter().map(|r| r.run_count));
    stat_count("labels", records.iter().map(|r| r.labels));
    stat_count("prev_scans", records.iter().map(|r| r.prev_scans));
}

fn stat(name: &str, values: impl Iterator<Item = Duration>) {
    let values = values.map(ms).collect::<Vec<_>>();
    eprintln!(
        "{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
        name,
        avg(&values),
        percentile(values.clone(), 0.50),
        percentile(values.clone(), 0.90),
        percentile(values.clone(), 0.95),
        percentile(values.clone(), 0.99),
        values.iter().copied().fold(0.0, f64::max)
    );
}

fn stat_count(name: &str, values: impl Iterator<Item = usize>) {
    let values = values.map(|v| v as f64).collect::<Vec<_>>();
    eprintln!(
        "{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        name,
        avg(&values),
        percentile(values.clone(), 0.50),
        percentile(values.clone(), 0.90),
        percentile(values.clone(), 0.95),
        percentile(values.clone(), 0.99),
        values.iter().copied().fold(0.0, f64::max)
    );
}

fn us(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000_000.0
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn avg(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let index = ((values.len() as f64 * p).ceil() as usize)
        .saturating_sub(1)
        .min(values.len().saturating_sub(1));
    values[index]
}
