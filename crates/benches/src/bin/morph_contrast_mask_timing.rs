#![allow(clippy::print_stdout)]

use std::{
    error::Error,
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Clone, Debug)]
struct Case {
    width: usize,
    height: usize,
    luma: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Config {
    mode: Mode,
    window: usize,
    range_threshold: u8,
    contrast_threshold: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    DarkBlackHat,
    BrightTopHat,
    LocalRange,
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    repeats: usize,
    warmup: usize,
    configs: Vec<Config>,
}

#[derive(Debug)]
struct Scratch {
    row_min: Vec<u8>,
    row_max: Vec<u8>,
    local_min: Vec<u8>,
    local_max: Vec<u8>,
    mask: Vec<u8>,
    deque_min: Vec<usize>,
    deque_max: Vec<usize>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let cases = load_cases(&args)?;
    let max_pixels = cases
        .iter()
        .map(|case| case.width * case.height)
        .max()
        .unwrap_or(0);
    let max_width = cases.iter().map(|case| case.width).max().unwrap_or(0);
    let max_height = cases.iter().map(|case| case.height).max().unwrap_or(0);
    let mut scratch = Scratch {
        row_min: vec![0; max_pixels],
        row_max: vec![0; max_pixels],
        local_min: vec![0; max_pixels],
        local_max: vec![0; max_pixels],
        mask: vec![0; max_pixels],
        deque_min: vec![0; max_width.max(max_height) + 1],
        deque_max: vec![0; max_width.max(max_height) + 1],
    };
    let mut samples = Vec::<f64>::new();

    println!(
        "cases={},repeats={},warmup={},decode_included=false,input=raw_gray",
        cases.len(),
        args.repeats,
        args.warmup
    );
    for config in args.configs {
        samples.clear();
        let mut checksum = 0u64;
        for repeat in 0..args.repeats + args.warmup {
            for case in &cases {
                let start = Instant::now();
                let stats =
                    morph_contrast_mask(&case.luma, case.width, case.height, config, &mut scratch);
                let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                checksum = checksum.wrapping_add(stats.checksum);
                if repeat >= args.warmup {
                    samples.push(elapsed_ms);
                }
            }
        }
        let summary = summarize(&samples);
        println!(
            "config={},mode={:?},window={},range_threshold={},contrast_threshold={},avg_ms={:.4},p50_ms={:.4},p90_ms={:.4},p95_ms={:.4},p99_ms={:.4},max_ms={:.4},checksum={}",
            config.name(),
            config.mode,
            config.window,
            config.range_threshold,
            config.contrast_threshold,
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            checksum
        );
    }
    Ok(())
}

impl Config {
    fn name(self) -> String {
        let mode = match self.mode {
            Mode::DarkBlackHat => "dark",
            Mode::BrightTopHat => "bright",
            Mode::LocalRange => "range",
        };
        format!(
            "{mode}_w{}_r{}_c{}",
            self.window, self.range_threshold, self.contrast_threshold
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MaskStats {
    pixels: u64,
    row_runs: u64,
    checksum: u64,
}

fn morph_contrast_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    config: Config,
    scratch: &mut Scratch,
) -> MaskStats {
    let pixels = width * height;
    let radius = config.window / 2;
    separable_local_minmax(
        luma,
        width,
        height,
        radius,
        &mut scratch.row_min[..pixels],
        &mut scratch.row_max[..pixels],
        &mut scratch.local_min[..pixels],
        &mut scratch.local_max[..pixels],
        &mut scratch.deque_min,
        &mut scratch.deque_max,
    );

    let mut out = MaskStats::default();
    for y in 0..height {
        let row = y * width;
        let mut was = false;
        for x in 0..width {
            let idx = row + x;
            let min = scratch.local_min[idx];
            let max = scratch.local_max[idx];
            let value = luma[idx];
            let range = max.saturating_sub(min);
            let contrast = match config.mode {
                Mode::DarkBlackHat => max.saturating_sub(value),
                Mode::BrightTopHat => value.saturating_sub(min),
                Mode::LocalRange => range,
            };
            let hit = range >= config.range_threshold && contrast >= config.contrast_threshold;
            scratch.mask[idx] = if hit { 255 } else { 0 };
            out.pixels += u64::from(hit);
            out.row_runs += u64::from(hit && !was);
            if hit {
                out.checksum = out
                    .checksum
                    .wrapping_add(((idx as u64) + 1).wrapping_mul(1_000_003));
            }
            was = hit;
        }
    }
    out.checksum = out
        .checksum
        .wrapping_mul(1_000_033)
        .wrapping_add(out.pixels)
        .wrapping_mul(1_000_003)
        .wrapping_add(out.row_runs);
    out
}

#[allow(clippy::too_many_arguments)]
fn separable_local_minmax(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    row_min: &mut [u8],
    row_max: &mut [u8],
    local_min: &mut [u8],
    local_max: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
) {
    for y in 0..height {
        let row = y * width;
        sliding_row_minmax(
            &src[row..row + width],
            radius,
            &mut row_min[row..row + width],
            &mut row_max[row..row + width],
            deque_min,
            deque_max,
        );
    }

    for x in 0..width {
        sliding_col_minmax(
            row_min, row_max, width, height, x, radius, local_min, local_max, deque_min, deque_max,
        );
    }
}

fn sliding_row_minmax(
    src: &[u8],
    radius: usize,
    dst_min: &mut [u8],
    dst_max: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
) {
    let len = src.len();
    let mut min_head = 0usize;
    let mut min_tail = 0usize;
    let mut max_head = 0usize;
    let mut max_tail = 0usize;
    let mut next_right = 0usize;

    for x in 0..len {
        let left = x.saturating_sub(radius);
        let right = (x + radius).min(len - 1);
        while next_right <= right {
            push_min(src, deque_min, &mut min_head, &mut min_tail, next_right);
            push_max(src, deque_max, &mut max_head, &mut max_tail, next_right);
            next_right += 1;
        }
        while min_head < min_tail && deque_min[min_head] < left {
            min_head += 1;
        }
        while max_head < max_tail && deque_max[max_head] < left {
            max_head += 1;
        }
        dst_min[x] = src[deque_min[min_head]];
        dst_max[x] = src[deque_max[max_head]];
    }
}

#[allow(clippy::too_many_arguments)]
fn sliding_col_minmax(
    row_min: &[u8],
    row_max: &[u8],
    width: usize,
    height: usize,
    x: usize,
    radius: usize,
    dst_min: &mut [u8],
    dst_max: &mut [u8],
    deque_min: &mut [usize],
    deque_max: &mut [usize],
) {
    let mut min_head = 0usize;
    let mut min_tail = 0usize;
    let mut max_head = 0usize;
    let mut max_tail = 0usize;
    let mut next_bottom = 0usize;

    for y in 0..height {
        let top = y.saturating_sub(radius);
        let bottom = (y + radius).min(height - 1);
        while next_bottom <= bottom {
            push_col_min(
                row_min,
                width,
                x,
                deque_min,
                &mut min_head,
                &mut min_tail,
                next_bottom,
            );
            push_col_max(
                row_max,
                width,
                x,
                deque_max,
                &mut max_head,
                &mut max_tail,
                next_bottom,
            );
            next_bottom += 1;
        }
        while min_head < min_tail && deque_min[min_head] < top {
            min_head += 1;
        }
        while max_head < max_tail && deque_max[max_head] < top {
            max_head += 1;
        }
        let idx = y * width + x;
        dst_min[idx] = row_min[deque_min[min_head] * width + x];
        dst_max[idx] = row_max[deque_max[max_head] * width + x];
    }
}

fn push_min(values: &[u8], deque: &mut [usize], head: &mut usize, tail: &mut usize, index: usize) {
    while *head < *tail && values[deque[*tail - 1]] >= values[index] {
        *tail -= 1;
    }
    deque[*tail] = index;
    *tail += 1;
}

fn push_max(values: &[u8], deque: &mut [usize], head: &mut usize, tail: &mut usize, index: usize) {
    while *head < *tail && values[deque[*tail - 1]] <= values[index] {
        *tail -= 1;
    }
    deque[*tail] = index;
    *tail += 1;
}

#[allow(clippy::too_many_arguments)]
fn push_col_min(
    values: &[u8],
    width: usize,
    x: usize,
    deque: &mut [usize],
    head: &mut usize,
    tail: &mut usize,
    y: usize,
) {
    while *head < *tail && values[deque[*tail - 1] * width + x] >= values[y * width + x] {
        *tail -= 1;
    }
    deque[*tail] = y;
    *tail += 1;
}

#[allow(clippy::too_many_arguments)]
fn push_col_max(
    values: &[u8],
    width: usize,
    x: usize,
    deque: &mut [usize],
    head: &mut usize,
    tail: &mut usize,
    y: usize,
) {
    while *head < *tail && values[deque[*tail - 1] * width + x] <= values[y * width + x] {
        *tail -= 1;
    }
    deque[*tail] = y;
    *tail += 1;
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
                "--configs" => configs = parse_configs(&required_string(&mut iter, "--configs")?)?,
                "-h" | "--help" => {
                    println!(
                        "usage: morph_contrast_mask_timing --manifest manifest.csv --input-dir stills [--repeats N] [--warmup N] [--configs dark:31:24:20,bright:31:24:20,range:63:32:32]"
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
            configs,
        })
    }
}

fn default_configs() -> Vec<Config> {
    vec![
        Config {
            mode: Mode::DarkBlackHat,
            window: 31,
            range_threshold: 24,
            contrast_threshold: 20,
        },
        Config {
            mode: Mode::DarkBlackHat,
            window: 45,
            range_threshold: 28,
            contrast_threshold: 24,
        },
        Config {
            mode: Mode::BrightTopHat,
            window: 31,
            range_threshold: 24,
            contrast_threshold: 20,
        },
        Config {
            mode: Mode::LocalRange,
            window: 31,
            range_threshold: 20,
            contrast_threshold: 20,
        },
        Config {
            mode: Mode::LocalRange,
            window: 63,
            range_threshold: 32,
            contrast_threshold: 32,
        },
    ]
}

fn parse_configs(value: &str) -> Result<Vec<Config>, Box<dyn Error>> {
    let mut out = Vec::new();
    for item in value.split(',').filter(|part| !part.is_empty()) {
        let mut parts = item.split(':');
        let mode = match parts.next().ok_or("missing mode")? {
            "dark" | "blackhat" | "black-hat" => Mode::DarkBlackHat,
            "bright" | "tophat" | "top-hat" => Mode::BrightTopHat,
            "range" | "local-range" => Mode::LocalRange,
            other => return Err(format!("unknown mode {other}").into()),
        };
        let window: usize = parts.next().ok_or("missing window")?.parse()?;
        let range_threshold: u8 = parts.next().ok_or("missing range threshold")?.parse()?;
        let contrast_threshold = parts
            .next()
            .map(str::parse)
            .transpose()?
            .unwrap_or(range_threshold);
        if window == 0 {
            return Err(format!("window must be positive in config {item}").into());
        }
        out.push(Config {
            mode,
            window,
            range_threshold,
            contrast_threshold,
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
    let resolution_idx = index_of(&headers, "resolution")?;
    let image_idx = index_of(&headers, "image")?;
    let raw_gray_idx = index_of(&headers, "raw_gray")?;
    let mut cases = Vec::new();
    for row in reader.records() {
        let row = row?;
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let image_rel = row.get(image_idx).ok_or("missing image")?;
        let raw_rel = row
            .get(raw_gray_idx)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("missing raw_gray for {image_rel}"))?;
        let raw_path = args.input_dir.join(raw_rel);
        let luma = read_raw_luma(&raw_path, width, height)?;
        cases.push(Case {
            width,
            height,
            luma,
        });
    }
    Ok(cases)
}

fn index_of(headers: &csv::StringRecord, name: &str) -> Result<usize, Box<dyn Error>> {
    headers
        .iter()
        .position(|header| header == name)
        .ok_or_else(|| format!("missing column {name}").into())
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
