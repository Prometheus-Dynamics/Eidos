#![allow(clippy::print_stdout)]

use std::{
    error::Error,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
struct Case {
    label: String,
    width: usize,
    height: usize,
    luma: Vec<u8>,
}

impl Case {
    fn pixels(&self) -> usize {
        self.width.saturating_mul(self.height)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EmitMode {
    FullMask,
    RowRuns,
    RowRunsChunkPrecheck,
}

impl EmitMode {
    fn name(self) -> &'static str {
        match self {
            Self::FullMask => "full-mask",
            Self::RowRuns => "row-runs",
            Self::RowRunsChunkPrecheck => "row-runs-chunk-precheck",
        }
    }

    fn parse(value: &str) -> Result<Self, Box<dyn Error>> {
        match value {
            "full-mask" | "mask" => Ok(Self::FullMask),
            "row-runs" | "runs" => Ok(Self::RowRuns),
            "row-runs-chunk-precheck" | "chunk" | "runs-chunk" => Ok(Self::RowRunsChunkPrecheck),
            other => Err(format!("unknown emit mode: {other}").into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PredicateMode {
    Threshold,
    LocalContrast,
}

impl PredicateMode {
    fn name(self) -> &'static str {
        match self {
            Self::Threshold => "threshold",
            Self::LocalContrast => "local-contrast",
        }
    }

    fn parse(value: &str) -> Result<Self, Box<dyn Error>> {
        match value {
            "threshold" | "simple" => Ok(Self::Threshold),
            "local-contrast" | "contrast" => Ok(Self::LocalContrast),
            other => Err(format!("unknown predicate mode: {other}").into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Config {
    emit: EmitMode,
    predicate: PredicateMode,
}

impl Config {
    fn name(self) -> String {
        format!("{}:{}", self.emit.name(), self.predicate.name())
    }
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    repeats: usize,
    warmup: usize,
    threshold: u8,
    contrast: u8,
    local_radius: usize,
    chunk_width: usize,
    limit: Option<usize>,
    configs: Vec<Config>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RowRun {
    y: u32,
    start_x: u32,
    end_x: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EmitStats {
    active_pixels: u64,
    runs: u64,
    checksum: u64,
}

#[derive(Clone, Debug, Default)]
struct ConfigTotals {
    samples: Vec<f64>,
    total_active_pixels: u128,
    total_runs: u128,
    max_runs: u64,
    checksum: u64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let cases = load_cases(&args)?;
    if cases.is_empty() {
        return Err("no cases loaded".into());
    }

    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let max_runs_capacity = cases
        .iter()
        .map(|case| case.height.saturating_mul(case.width / 8 + 1))
        .max()
        .unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut runs = Vec::<RowRun>::with_capacity(max_runs_capacity);

    println!(
        "cases={},repeats={},warmup={},decode_included=false,threshold={},contrast={},local_radius={},chunk_width={},precheck_impl={}",
        cases.len(),
        args.repeats,
        args.warmup,
        args.threshold,
        args.contrast,
        args.local_radius,
        args.chunk_width,
        precheck_impl_name(),
    );
    println!(
        "| config | avg ms | p50 | p90 | p95 | p99 | max | avg runs | max runs | avg active px | checksum |"
    );
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");

    for config in &args.configs {
        let mut totals = ConfigTotals::default();
        for repeat in 0..args.repeats + args.warmup {
            for case in &cases {
                let started = Instant::now();
                let stats = match config.emit {
                    EmitMode::FullMask => {
                        emit_full_mask(case, config.predicate, &args, &mut mask[..case.pixels()])
                    }
                    EmitMode::RowRuns => emit_row_runs(case, config.predicate, &args, &mut runs),
                    EmitMode::RowRunsChunkPrecheck => {
                        emit_row_runs_chunk_precheck(case, config.predicate, &args, &mut runs)
                    }
                };
                let elapsed = started.elapsed();
                consume_outputs(config.emit, case, &mask, &runs);
                if repeat >= args.warmup {
                    record_sample(&mut totals, elapsed, stats);
                }
            }
        }
        let summary = summarize(&totals.samples);
        let sample_count = totals.samples.len().max(1) as f64;
        println!(
            "| {} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.1} | {} | {:.1} | {} |",
            config.name(),
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            totals.total_runs as f64 / sample_count,
            totals.max_runs,
            totals.total_active_pixels as f64 / sample_count,
            totals.checksum,
        );
    }

    Ok(())
}

fn emit_full_mask(
    case: &Case,
    predicate: PredicateMode,
    args: &Args,
    mask: &mut [u8],
) -> EmitStats {
    let mut stats = EmitStats::default();
    for y in 0..case.height {
        let row_start = y * case.width;
        let row = &case.luma[row_start..row_start + case.width];
        let out = &mut mask[row_start..row_start + case.width];
        let mut in_run = false;
        for x in 0..case.width {
            let active = is_active(row, x, predicate, args);
            out[x] = if active { 255 } else { 0 };
            if active {
                stats.active_pixels += 1;
                stats.runs += u64::from(!in_run);
                stats.checksum = update_pixel_checksum(stats.checksum, x, y);
            }
            in_run = active;
        }
    }
    stats
}

fn emit_row_runs(
    case: &Case,
    predicate: PredicateMode,
    args: &Args,
    runs: &mut Vec<RowRun>,
) -> EmitStats {
    runs.clear();
    let mut stats = EmitStats::default();
    for y in 0..case.height {
        let row_start = y * case.width;
        let row = &case.luma[row_start..row_start + case.width];
        let mut x = 0usize;
        while x < case.width {
            while x < case.width && !is_active(row, x, predicate, args) {
                x += 1;
            }
            let start = x;
            while x < case.width && is_active(row, x, predicate, args) {
                stats.checksum = update_pixel_checksum(stats.checksum, x, y);
                x += 1;
            }
            if start < x {
                push_run(runs, &mut stats, y, start, x);
            }
        }
    }
    stats
}

fn emit_row_runs_chunk_precheck(
    case: &Case,
    predicate: PredicateMode,
    args: &Args,
    runs: &mut Vec<RowRun>,
) -> EmitStats {
    runs.clear();
    let mut stats = EmitStats::default();
    let chunk_width = args.chunk_width.max(1);
    for y in 0..case.height {
        let row_start = y * case.width;
        let row = &case.luma[row_start..row_start + case.width];
        let mut pending_start: Option<usize> = None;
        let mut x = 0usize;
        while x < case.width {
            let end = (x + chunk_width).min(case.width);
            if predicate == PredicateMode::Threshold {
                if !any_le_threshold_scalar_words(&row[x..end], args.threshold) {
                    flush_pending_run(runs, &mut stats, y, &mut pending_start, x);
                } else {
                    scan_row_range_into_runs(
                        row,
                        x,
                        end,
                        y,
                        predicate,
                        args,
                        runs,
                        &mut stats,
                        &mut pending_start,
                    );
                }
                x = end;
                continue;
            }

            let (chunk_min, chunk_max) = min_max_u8_scalar_chunks(&row[x..end]);
            if chunk_max <= args.threshold {
                if pending_start.is_none() {
                    pending_start = Some(x);
                }
                for px in x..end {
                    stats.checksum = update_pixel_checksum(stats.checksum, px, y);
                }
            } else if can_skip_chunk(row, x, end, chunk_min, predicate, args) {
                flush_pending_run(runs, &mut stats, y, &mut pending_start, x);
            } else {
                scan_row_range_into_runs(
                    row,
                    x,
                    end,
                    y,
                    predicate,
                    args,
                    runs,
                    &mut stats,
                    &mut pending_start,
                );
            }
            x = end;
        }
        flush_pending_run(runs, &mut stats, y, &mut pending_start, case.width);
    }
    stats
}

#[allow(clippy::too_many_arguments)]
fn scan_row_range_into_runs(
    row: &[u8],
    start: usize,
    end: usize,
    y: usize,
    predicate: PredicateMode,
    args: &Args,
    runs: &mut Vec<RowRun>,
    stats: &mut EmitStats,
    pending_start: &mut Option<usize>,
) {
    for px in start..end {
        if is_active(row, px, predicate, args) {
            if pending_start.is_none() {
                *pending_start = Some(px);
            }
            stats.checksum = update_pixel_checksum(stats.checksum, px, y);
        } else {
            flush_pending_run(runs, stats, y, pending_start, px);
        }
    }
}

fn can_skip_chunk(
    row: &[u8],
    start: usize,
    end: usize,
    chunk_min: u8,
    predicate: PredicateMode,
    args: &Args,
) -> bool {
    if chunk_min <= args.threshold {
        return false;
    }
    match predicate {
        PredicateMode::Threshold => true,
        PredicateMode::LocalContrast => {
            let halo_start = start.saturating_sub(args.local_radius);
            let halo_end = (end + args.local_radius).min(row.len());
            let (_, halo_max) = min_max_u8_scalar_chunks(&row[halo_start..halo_end]);
            halo_max.saturating_sub(chunk_min) < args.contrast
        }
    }
}

fn is_active(row: &[u8], x: usize, predicate: PredicateMode, args: &Args) -> bool {
    let value = row[x];
    if value <= args.threshold {
        return true;
    }
    if predicate == PredicateMode::Threshold {
        return false;
    }
    let start = x.saturating_sub(args.local_radius);
    let end = (x + args.local_radius + 1).min(row.len());
    let local_max = row[start..end].iter().copied().max().unwrap_or(value);
    local_max.saturating_sub(value) >= args.contrast
}

fn push_run(runs: &mut Vec<RowRun>, stats: &mut EmitStats, y: usize, start: usize, end: usize) {
    runs.push(RowRun {
        y: y as u32,
        start_x: start as u32,
        end_x: end as u32,
    });
    stats.runs += 1;
    stats.active_pixels += (end - start) as u64;
    stats.checksum = stats
        .checksum
        .wrapping_mul(1_000_003)
        .wrapping_add(((y as u64) << 32) ^ ((start as u64) << 16) ^ end as u64);
}

fn flush_pending_run(
    runs: &mut Vec<RowRun>,
    stats: &mut EmitStats,
    y: usize,
    pending_start: &mut Option<usize>,
    end: usize,
) {
    if let Some(start) = pending_start.take()
        && start < end
    {
        push_run(runs, stats, y, start, end);
    }
}

fn update_pixel_checksum(checksum: u64, x: usize, y: usize) -> u64 {
    checksum
        .wrapping_mul(16_777_619)
        .wrapping_add(((y as u64) << 32) ^ x as u64)
}

#[allow(
    clippy::chunks_exact_to_as_chunks,
    reason = "the scalar chunk shape is what this timing compares"
)]
fn min_max_u8_scalar_chunks(bytes: &[u8]) -> (u8, u8) {
    if bytes.is_empty() {
        return (u8::MAX, u8::MIN);
    }
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    let mut chunks = bytes.chunks_exact(16);
    for chunk in &mut chunks {
        for &value in chunk {
            min_value = min_value.min(value);
            max_value = max_value.max(value);
        }
    }
    for &value in chunks.remainder() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    (min_value, max_value)
}

#[allow(
    clippy::chunks_exact_to_as_chunks,
    reason = "the scalar chunk shape is what this timing compares"
)]
fn any_le_threshold_scalar_words(bytes: &[u8], threshold: u8) -> bool {
    if threshold >= 127 {
        return bytes.iter().any(|value| *value <= threshold);
    }

    let limit = threshold + 1;
    let repeated = u64::from_ne_bytes([limit; 8]);
    let high_bits = u64::from_ne_bytes([0x80; 8]);
    let mut chunks = bytes.chunks_exact(8);
    for chunk in &mut chunks {
        let word = u64::from_ne_bytes(chunk.try_into().expect("chunk has eight bytes"));
        if (word.wrapping_sub(repeated) & !word & high_bits) != 0 {
            return true;
        }
    }
    chunks.remainder().iter().any(|value| *value <= threshold)
}

fn consume_outputs(emit: EmitMode, case: &Case, mask: &[u8], runs: &[RowRun]) {
    match emit {
        EmitMode::FullMask => {
            std::hint::black_box(&mask[..case.pixels()]);
        }
        EmitMode::RowRuns | EmitMode::RowRunsChunkPrecheck => {
            std::hint::black_box(runs);
        }
    }
}

fn record_sample(totals: &mut ConfigTotals, elapsed: Duration, stats: EmitStats) {
    totals.samples.push(elapsed.as_secs_f64() * 1000.0);
    totals.total_active_pixels += stats.active_pixels as u128;
    totals.total_runs += stats.runs as u128;
    totals.max_runs = totals.max_runs.max(stats.runs);
    totals.checksum = totals
        .checksum
        .wrapping_mul(1_000_000_007)
        .wrapping_add(stats.checksum)
        .wrapping_add(stats.active_pixels.rotate_left(11))
        .wrapping_add(stats.runs.rotate_left(23));
}

#[derive(Clone, Copy, Debug, Default)]
struct Summary {
    avg: f64,
    p50: f64,
    p90: f64,
    p95: f64,
    p99: f64,
    max: f64,
}

fn summarize(samples: &[f64]) -> Summary {
    if samples.is_empty() {
        return Summary::default();
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let avg = sorted.iter().sum::<f64>() / sorted.len() as f64;
    Summary {
        avg,
        p50: percentile(&sorted, 50.0),
        p90: percentile(&sorted, 90.0),
        p95: percentile(&sorted, 95.0),
        p99: percentile(&sorted, 99.0),
        max: *sorted.last().unwrap_or(&0.0),
    }
}

fn percentile(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((pct / 100.0) * (sorted.len().saturating_sub(1) as f64)).ceil() as usize;
    sorted[rank.min(sorted.len() - 1)]
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut manifest = None;
        let mut input_dir = None;
        let mut repeats = 10usize;
        let mut warmup = 1usize;
        let mut threshold = 96u8;
        let mut contrast = 24u8;
        let mut local_radius = 2usize;
        let mut chunk_width = 32usize;
        let mut limit = None;
        let mut configs = default_configs();

        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?))
                }
                "--repeats" => repeats = required_string(&mut iter, "--repeats")?.parse()?,
                "--warmup" => warmup = required_string(&mut iter, "--warmup")?.parse()?,
                "--threshold" => threshold = required_string(&mut iter, "--threshold")?.parse()?,
                "--contrast" => contrast = required_string(&mut iter, "--contrast")?.parse()?,
                "--local-radius" => {
                    local_radius = required_string(&mut iter, "--local-radius")?.parse()?
                }
                "--chunk-width" => {
                    chunk_width = required_string(&mut iter, "--chunk-width")?.parse()?
                }
                "--limit" => limit = Some(required_string(&mut iter, "--limit")?.parse()?),
                "--configs" => configs = parse_configs(&required_string(&mut iter, "--configs")?)?,
                "-h" | "--help" => {
                    println!(
                        "usage: sparse_emit_mask_timing --manifest manifest.csv --input-dir stills [--repeats N] [--warmup N] [--threshold 96] [--contrast 24] [--local-radius 2] [--chunk-width 32] [--limit N] [--configs full-mask:threshold,row-runs:threshold,row-runs-chunk-precheck:threshold,full-mask:local-contrast,row-runs:local-contrast,row-runs-chunk-precheck:local-contrast]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }

        Ok(Self {
            manifest: manifest.ok_or("--manifest is required")?,
            input_dir: input_dir.ok_or("--input-dir is required")?,
            repeats,
            warmup,
            threshold,
            contrast,
            local_radius,
            chunk_width,
            limit,
            configs,
        })
    }
}

fn default_configs() -> Vec<Config> {
    let mut out = Vec::new();
    for predicate in [PredicateMode::Threshold, PredicateMode::LocalContrast] {
        for emit in [
            EmitMode::FullMask,
            EmitMode::RowRuns,
            EmitMode::RowRunsChunkPrecheck,
        ] {
            out.push(Config { emit, predicate });
        }
    }
    out
}

fn parse_configs(value: &str) -> Result<Vec<Config>, Box<dyn Error>> {
    let mut out = Vec::new();
    for item in value.split(',').filter(|part| !part.is_empty()) {
        let (emit, predicate) = item
            .split_once(':')
            .ok_or_else(|| format!("bad config {item}; expected emit:predicate"))?;
        out.push(Config {
            emit: EmitMode::parse(emit)?,
            predicate: PredicateMode::parse(predicate)?,
        });
    }
    if out.is_empty() {
        return Err("--configs produced no configs".into());
    }
    Ok(out)
}

fn required(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<std::ffi::OsString, Box<dyn Error>> {
    iter.next()
        .ok_or_else(|| format!("{name} requires a value").into())
}

fn required_string(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<String, Box<dyn Error>> {
    Ok(required(iter, name)?.to_string_lossy().into_owned())
}

fn load_cases(args: &Args) -> Result<Vec<Case>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(&args.manifest)?;
    let headers = reader.headers()?.clone();
    let resolution_idx = find_header(&headers, &["resolution"]);
    let width_idx = find_header(&headers, &["width", "w"]);
    let height_idx = find_header(&headers, &["height", "h"]);
    let raw_idx = find_header(&headers, &["raw_gray", "rawgray", "raw", "gray"]);
    let label_idx = find_header(&headers, &["label", "image", "name", "id"]);
    let mut cases = Vec::new();

    for row in reader.records() {
        let row = row?;
        if let Some(limit) = args.limit
            && cases.len() >= limit
        {
            break;
        }
        let (width, height) = match (resolution_idx, width_idx, height_idx) {
            (Some(idx), _, _) => parse_resolution(row.get(idx).ok_or("missing resolution")?)?,
            (None, Some(w_idx), Some(h_idx)) => (
                row.get(w_idx).ok_or("missing width")?.parse()?,
                row.get(h_idx).ok_or("missing height")?.parse()?,
            ),
            _ => return Err("manifest needs resolution or width/height columns".into()),
        };
        let raw_rel = raw_idx
            .and_then(|idx| row.get(idx))
            .filter(|value| !value.trim().is_empty())
            .ok_or("manifest row has no raw_gray value; decode is intentionally excluded")?;
        let raw_path = args.input_dir.join(raw_rel);
        let luma = read_raw_luma(&raw_path, width, height)?;
        let label = label_idx
            .and_then(|idx| row.get(idx))
            .filter(|value| !value.is_empty())
            .map_or_else(|| raw_rel.to_owned(), str::to_owned);
        cases.push(Case {
            label,
            width,
            height,
            luma,
        });
    }

    let total_pixels: usize = cases.iter().map(Case::pixels).sum();
    let labels_checksum = cases
        .iter()
        .fold(0u64, |acc, case| acc.wrapping_add(case.label.len() as u64));
    println!(
        "loaded_raw_cases={},total_pixels={},labels_checksum={}",
        cases.len(),
        total_pixels,
        labels_checksum
    );
    Ok(cases)
}

fn find_header(headers: &csv::StringRecord, candidates: &[&str]) -> Option<usize> {
    headers.iter().position(|header| {
        let normalized = normalize_header(header);
        candidates
            .iter()
            .any(|candidate| normalized == normalize_header(candidate))
    })
}

fn normalize_header(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn parse_resolution(value: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let (width, height) = value
        .split_once('x')
        .ok_or_else(|| format!("invalid resolution: {value}"))?;
    Ok((width.parse()?, height.parse()?))
}

fn read_raw_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    let pixels = width
        .checked_mul(height)
        .ok_or_else(|| format!("image dimensions overflow for {}", path.display()))?;
    if bytes.len() != pixels {
        return Err(format!(
            "raw image {} has {} bytes, expected {} for {}x{}",
            path.display(),
            bytes.len(),
            pixels,
            width,
            height
        )
        .into());
    }
    Ok(bytes)
}

fn precheck_impl_name() -> &'static str {
    #[cfg(all(target_arch = "aarch64", feature = "neon"))]
    {
        "safe-scalar-chunks(aarch64+neon feature; unsafe NEON intrinsics not used)"
    }
    #[cfg(all(target_arch = "aarch64", not(feature = "neon")))]
    {
        "safe-scalar-chunks(aarch64)"
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        "safe-scalar-chunks"
    }
}
