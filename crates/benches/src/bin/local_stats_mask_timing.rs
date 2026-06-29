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

#[derive(Clone, Copy, Debug, PartialEq)]
struct Config {
    variant: Variant,
    window: usize,
    k: f32,
    r: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Sauvola,
    Niblack,
    Wolf,
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    repeats: usize,
    warmup: usize,
    configs: Vec<Config>,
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
    let max_integral_len = (max_width + 1) * (max_height + 1);
    let mut sum_integral = vec![0u32; max_integral_len];
    let mut sumsq_integral = vec![0u64; max_integral_len];
    let mut mask = vec![0u8; max_pixels];
    let mut samples = Vec::<f64>::new();

    println!(
        "cases={},repeats={},warmup={},decode_included=false",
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
                let stats = local_stats_mask(
                    &case.luma,
                    case.width,
                    case.height,
                    config,
                    &mut sum_integral,
                    &mut sumsq_integral,
                    &mut mask[..case.width * case.height],
                );
                let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                checksum = checksum.wrapping_add(stats.checksum);
                if repeat >= args.warmup {
                    samples.push(elapsed_ms);
                }
            }
        }
        let summary = summarize(&samples);
        println!(
            "config={},variant={:?},window={},k={:.3},r={:.1},avg_ms={:.4},p50_ms={:.4},p90_ms={:.4},p95_ms={:.4},p99_ms={:.4},max_ms={:.4},checksum={}",
            config.name(),
            config.variant,
            config.window,
            config.k,
            config.r,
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
        let variant = match self.variant {
            Variant::Sauvola => "sauvola",
            Variant::Niblack => "niblack",
            Variant::Wolf => "wolf",
        };
        match self.variant {
            Variant::Sauvola => {
                format!("{variant}_w{}_k{:.2}_r{:.0}", self.window, self.k, self.r)
            }
            Variant::Niblack | Variant::Wolf => {
                format!("{variant}_w{}_k{:.2}", self.window, self.k)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MaskStats {
    pixels: u64,
    row_runs: u64,
    checksum: u64,
}

fn local_stats_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    config: Config,
    sum_integral: &mut [u32],
    sumsq_integral: &mut [u64],
    mask: &mut [u8],
) -> MaskStats {
    build_integrals(luma, width, height, sum_integral, sumsq_integral);
    let stride = width + 1;
    let radius = config.window / 2;
    let min_luma = luma.iter().copied().min().unwrap_or(0) as f32;
    let max_std = if config.variant == Variant::Wolf {
        max_local_std(width, height, radius, stride, sum_integral, sumsq_integral)
    } else {
        0.0
    };

    let mut out = MaskStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        let row = y * width;
        let mut was = false;
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let (mean, std) = local_mean_std(x0, x1, y0, y1, stride, sum_integral, sumsq_integral);
            let threshold = match config.variant {
                Variant::Sauvola => mean * (1.0 + config.k * (std / config.r - 1.0)),
                Variant::Niblack => mean + config.k * std,
                Variant::Wolf => {
                    if max_std > f32::EPSILON {
                        mean + config.k * (std / max_std - 1.0) * (mean - min_luma)
                    } else {
                        mean
                    }
                }
            };
            let dark = (luma[row + x] as f32) <= threshold;
            mask[row + x] = if dark { 255 } else { 0 };
            out.pixels += u64::from(dark);
            out.row_runs += u64::from(dark && !was);
            was = dark;
        }
    }
    out.checksum = out
        .pixels
        .wrapping_mul(1_000_003)
        .wrapping_add(out.row_runs);
    out
}

fn build_integrals(
    luma: &[u8],
    width: usize,
    height: usize,
    sum_integral: &mut [u32],
    sumsq_integral: &mut [u64],
) {
    let stride = width + 1;
    let needed = stride * (height + 1);
    sum_integral[..needed].fill(0);
    sumsq_integral[..needed].fill(0);
    for y in 0..height {
        let mut row_sum = 0u32;
        let mut row_sumsq = 0u64;
        let src_row = y * width;
        let int_row = (y + 1) * stride;
        let prev_row = y * stride;
        for x in 0..width {
            let value = luma[src_row + x] as u32;
            row_sum += value;
            row_sumsq += (value * value) as u64;
            sum_integral[int_row + x + 1] = sum_integral[prev_row + x + 1] + row_sum;
            sumsq_integral[int_row + x + 1] = sumsq_integral[prev_row + x + 1] + row_sumsq;
        }
    }
}

fn max_local_std(
    width: usize,
    height: usize,
    radius: usize,
    stride: usize,
    sum_integral: &[u32],
    sumsq_integral: &[u64],
) -> f32 {
    let mut max_std = 0.0f32;
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let (_, std) = local_mean_std(x0, x1, y0, y1, stride, sum_integral, sumsq_integral);
            max_std = max_std.max(std);
        }
    }
    max_std
}

fn local_mean_std(
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    stride: usize,
    sum_integral: &[u32],
    sumsq_integral: &[u64],
) -> (f32, f32) {
    let sum = rect_sum_u32(sum_integral, stride, x0, x1, y0, y1) as f32;
    let sumsq = rect_sum_u64(sumsq_integral, stride, x0, x1, y0, y1) as f32;
    let count = ((x1 - x0) * (y1 - y0)) as f32;
    let mean = sum / count;
    let variance = (sumsq / count - mean * mean).max(0.0);
    (mean, variance.sqrt())
}

fn rect_sum_u32(
    integral: &[u32],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> u32 {
    integral[y1 * stride + x1]
        .wrapping_add(integral[y0 * stride + x0])
        .wrapping_sub(integral[y0 * stride + x1])
        .wrapping_sub(integral[y1 * stride + x0])
}

fn rect_sum_u64(
    integral: &[u64],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> u64 {
    integral[y1 * stride + x1]
        .wrapping_add(integral[y0 * stride + x0])
        .wrapping_sub(integral[y0 * stride + x1])
        .wrapping_sub(integral[y1 * stride + x0])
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
                        "usage: local_stats_mask_timing --manifest manifest.csv --input-dir stills [--repeats N] [--warmup N] [--configs sauvola:31:0.34:128,niblack:31:-0.20,wolf:31:0.50]"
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
    let mut out = Vec::new();
    for (variant, values) in [
        (
            Variant::Sauvola,
            [(31, 0.34, 128.0), (45, 0.34, 128.0), (63, 0.25, 128.0)],
        ),
        (
            Variant::Niblack,
            [(31, -0.20, 128.0), (45, -0.20, 128.0), (63, -0.10, 128.0)],
        ),
        (
            Variant::Wolf,
            [(31, 0.50, 128.0), (45, 0.50, 128.0), (63, 0.50, 128.0)],
        ),
    ] {
        for (window, k, r) in values {
            out.push(Config {
                variant,
                window,
                k,
                r,
            });
        }
    }
    out
}

fn parse_configs(value: &str) -> Result<Vec<Config>, Box<dyn Error>> {
    let mut out = Vec::new();
    for item in value.split(',').filter(|part| !part.is_empty()) {
        let mut parts = item.split(':');
        let variant = match parts.next().ok_or("missing variant")? {
            "sauvola" => Variant::Sauvola,
            "niblack" => Variant::Niblack,
            "wolf" | "wolfjolion" | "wolf-jolion" => Variant::Wolf,
            other => return Err(format!("unknown variant {other}").into()),
        };
        let window: usize = parts.next().ok_or("missing window")?.parse()?;
        let k: f32 = parts.next().ok_or("missing k")?.parse()?;
        let r: f32 = parts.next().map(str::parse).transpose()?.unwrap_or(128.0);
        if window == 0 {
            return Err("window must be nonzero".into());
        }
        if variant == Variant::Sauvola && r <= 0.0 {
            return Err("sauvola r must be positive".into());
        }
        out.push(Config {
            variant,
            window,
            k,
            r,
        });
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
    let raw_gray_idx = index_of(&headers, "raw_gray")?;
    let mut cases = Vec::new();
    for row in reader.records() {
        let row = row?;
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let raw_rel = row
            .get(raw_gray_idx)
            .filter(|value| !value.is_empty())
            .ok_or("missing raw_gray value")?;
        let raw_path = input_path(&args.input_dir, raw_rel);
        let luma = read_raw_luma(&raw_path, width, height)?;
        cases.push(Case {
            width,
            height,
            luma,
        });
    }
    Ok(cases)
}

fn input_path(input_dir: &Path, value: &str) -> PathBuf {
    let path = Path::new(value);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        input_dir.join(path)
    }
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
