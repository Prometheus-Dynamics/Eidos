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
    window: usize,
    threshold_pct: u32,
    method: Method,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Method {
    Integral,
    Rolling,
    RollingU16,
    RollingRuns,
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
    let mut mask = vec![0u8; max_pixels];
    let mut integral = vec![0u32; (max_width + 1) * (max_height + 1)];
    let mut vertical = vec![0u32; max_width];
    let mut vertical16 = vec![0u16; max_width];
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
                let stats = match config.method {
                    Method::Integral => bradley_integral(
                        &case.luma,
                        case.width,
                        case.height,
                        config.window,
                        config.threshold_pct,
                        &mut integral,
                        &mut mask[..case.width * case.height],
                    ),
                    Method::Rolling => bradley_rolling(
                        &case.luma,
                        case.width,
                        case.height,
                        config.window,
                        config.threshold_pct,
                        &mut vertical,
                        &mut mask[..case.width * case.height],
                    ),
                    Method::RollingU16 => bradley_rolling_u16_mask(
                        &case.luma,
                        case.width,
                        case.height,
                        config.window,
                        config.threshold_pct,
                        &mut vertical16,
                        &mut vertical,
                        &mut mask[..case.width * case.height],
                    ),
                    Method::RollingRuns => bradley_rolling_runs(
                        &case.luma,
                        case.width,
                        case.height,
                        config.window,
                        config.threshold_pct,
                        &mut vertical16,
                        &mut vertical,
                    ),
                };
                let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                checksum = checksum.wrapping_add(stats.checksum);
                if repeat >= args.warmup {
                    samples.push(elapsed_ms);
                }
            }
        }
        let summary = summarize(&samples);
        println!(
            "config={},method={:?},window={},threshold_pct={},avg_ms={:.4},p50_ms={:.4},p90_ms={:.4},p95_ms={:.4},p99_ms={:.4},max_ms={:.4},checksum={}",
            config.name(),
            config.method,
            config.window,
            config.threshold_pct,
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
        let method = match self.method {
            Method::Integral => "integral",
            Method::Rolling => "rolling",
            Method::RollingU16 => "rolling_u16",
            Method::RollingRuns => "rolling_runs",
        };
        format!("{method}_w{}_t{}", self.window, self.threshold_pct)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MaskStats {
    pixels: u64,
    row_runs: u64,
    checksum: u64,
}

fn bradley_integral(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    integral: &mut [u32],
    mask: &mut [u8],
) -> MaskStats {
    let stride = width + 1;
    let needed = stride * (height + 1);
    integral[..needed].fill(0);
    for y in 0..height {
        let mut row_sum = 0u32;
        let src_row = y * width;
        let int_row = (y + 1) * stride;
        let prev_row = y * stride;
        for x in 0..width {
            row_sum += luma[src_row + x] as u32;
            integral[int_row + x + 1] = integral[prev_row + x + 1] + row_sum;
        }
    }

    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    let mut out = MaskStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        let row = y * width;
        let mut was = false;
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let sum = integral[y1 * stride + x1]
                .wrapping_add(integral[y0 * stride + x0])
                .wrapping_sub(integral[y0 * stride + x1])
                .wrapping_sub(integral[y1 * stride + x0]) as u64;
            let count = ((x1 - x0) * (y1 - y0)) as u64;
            let dark = (luma[row + x] as u64) * count * 100 <= sum * keep_pct;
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

fn bradley_rolling(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u32],
    mask: &mut [u8],
) -> MaskStats {
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    vertical[..width].fill(0);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = MaskStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 {
            let row = y1_prev * width;
            for x in 0..width {
                vertical[x] += luma[row + x] as u32;
            }
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            for x in 0..width {
                vertical[x] -= luma[row + x] as u32;
            }
            y0_prev += 1;
        }

        let mut x0_prev = 0usize;
        let mut x1_prev = 0usize;
        let mut sum = 0u32;
        let row = y * width;
        let mut was = false;
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            while x1_prev < x1 {
                sum += vertical[x1_prev];
                x1_prev += 1;
            }
            while x0_prev < x0 {
                sum -= vertical[x0_prev];
                x0_prev += 1;
            }
            let count = ((x1 - x0) * (y1 - y0)) as u64;
            let dark = (luma[row + x] as u64) * count * 100 <= (sum as u64) * keep_pct;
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

fn bradley_rolling_u16_mask(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical16: &mut [u16],
    vertical32: &mut [u32],
    mask: &mut [u8],
) -> MaskStats {
    if rolling_window_fits_u16(height, window) {
        bradley_rolling_u16::<true>(luma, width, height, window, threshold_pct, vertical16, mask)
    } else {
        bradley_rolling(luma, width, height, window, threshold_pct, vertical32, mask)
    }
}

fn bradley_rolling_runs(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical16: &mut [u16],
    vertical32: &mut [u32],
) -> MaskStats {
    if rolling_window_fits_u16(height, window) {
        bradley_rolling_u16::<false>(
            luma,
            width,
            height,
            window,
            threshold_pct,
            vertical16,
            &mut [],
        )
    } else {
        bradley_rolling_runs_u32(luma, width, height, window, threshold_pct, vertical32)
    }
}

fn rolling_window_fits_u16(height: usize, window: usize) -> bool {
    let radius = window / 2;
    let max_vertical_count = radius.saturating_mul(2).saturating_add(1).min(height);
    max_vertical_count <= (u16::MAX as usize / u8::MAX as usize)
}

fn bradley_rolling_u16<const WRITE_MASK: bool>(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u16],
    mask: &mut [u8],
) -> MaskStats {
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    vertical[..width].fill(0);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = MaskStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 && y0_prev < y0 {
            let add_row = y1_prev * width;
            let sub_row = y0_prev * width;
            add_sub_luma_row_u16(
                &luma[add_row..add_row + width],
                &luma[sub_row..sub_row + width],
                &mut vertical[..width],
            );
            y1_prev += 1;
            y0_prev += 1;
        }
        while y1_prev < y1 {
            let row = y1_prev * width;
            add_luma_row_u16(&luma[row..row + width], &mut vertical[..width]);
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            subtract_luma_row_u16(&luma[row..row + width], &mut vertical[..width]);
            y0_prev += 1;
        }

        let mut x0_prev = 0usize;
        let mut x1_prev = 0usize;
        let mut sum = 0u64;
        let row = y * width;
        let mut was = false;
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            while x1_prev < x1 {
                sum += vertical[x1_prev] as u64;
                x1_prev += 1;
            }
            while x0_prev < x0 {
                sum -= vertical[x0_prev] as u64;
                x0_prev += 1;
            }
            let count = ((x1 - x0) * (y1 - y0)) as u64;
            let dark = (luma[row + x] as u64) * count * 100 <= sum * keep_pct;
            if WRITE_MASK {
                mask[row + x] = if dark { 255 } else { 0 };
            }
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

fn bradley_rolling_runs_u32(
    luma: &[u8],
    width: usize,
    height: usize,
    window: usize,
    threshold_pct: u32,
    vertical: &mut [u32],
) -> MaskStats {
    let radius = window / 2;
    let keep_pct = 100u64.saturating_sub(threshold_pct as u64);
    vertical[..width].fill(0);
    let mut y0_prev = 0usize;
    let mut y1_prev = 0usize;
    let mut out = MaskStats::default();
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        while y1_prev < y1 && y0_prev < y0 {
            let add_row = y1_prev * width;
            let sub_row = y0_prev * width;
            add_sub_luma_row_u32(
                &luma[add_row..add_row + width],
                &luma[sub_row..sub_row + width],
                &mut vertical[..width],
            );
            y1_prev += 1;
            y0_prev += 1;
        }
        while y1_prev < y1 {
            let row = y1_prev * width;
            add_luma_row_u32(&luma[row..row + width], &mut vertical[..width]);
            y1_prev += 1;
        }
        while y0_prev < y0 {
            let row = y0_prev * width;
            subtract_luma_row_u32(&luma[row..row + width], &mut vertical[..width]);
            y0_prev += 1;
        }

        let mut x0_prev = 0usize;
        let mut x1_prev = 0usize;
        let mut sum = 0u64;
        let row = y * width;
        let mut was = false;
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            while x1_prev < x1 {
                sum += vertical[x1_prev] as u64;
                x1_prev += 1;
            }
            while x0_prev < x0 {
                sum -= vertical[x0_prev] as u64;
                x0_prev += 1;
            }
            let count = ((x1 - x0) * (y1 - y0)) as u64;
            let dark = (luma[row + x] as u64) * count * 100 <= sum * keep_pct;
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

fn add_luma_row_u16(data: &[u8], vertical: &mut [u16]) {
    for (sum, value) in vertical.iter_mut().zip(data.iter().copied()) {
        *sum += u16::from(value);
    }
}

fn subtract_luma_row_u16(data: &[u8], vertical: &mut [u16]) {
    for (sum, value) in vertical.iter_mut().zip(data.iter().copied()) {
        *sum -= u16::from(value);
    }
}

fn add_sub_luma_row_u16(add: &[u8], sub: &[u8], vertical: &mut [u16]) {
    for ((sum, add), sub) in vertical
        .iter_mut()
        .zip(add.iter().copied())
        .zip(sub.iter().copied())
    {
        *sum += u16::from(add);
        *sum -= u16::from(sub);
    }
}

fn add_luma_row_u32(data: &[u8], vertical: &mut [u32]) {
    for (sum, value) in vertical.iter_mut().zip(data.iter().copied()) {
        *sum += u32::from(value);
    }
}

fn subtract_luma_row_u32(data: &[u8], vertical: &mut [u32]) {
    for (sum, value) in vertical.iter_mut().zip(data.iter().copied()) {
        *sum -= u32::from(value);
    }
}

fn add_sub_luma_row_u32(add: &[u8], sub: &[u8], vertical: &mut [u32]) {
    for ((sum, add), sub) in vertical
        .iter_mut()
        .zip(add.iter().copied())
        .zip(sub.iter().copied())
    {
        *sum += u32::from(add);
        *sum -= u32::from(sub);
    }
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
                        "usage: bradley_roth_mask_timing --manifest manifest.csv --input-dir stills [--repeats N] [--warmup N] [--configs integral:31:12,rolling:31:12,rolling_u16:31:12,rolling_runs:31:12]"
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
    for method in [
        Method::RollingRuns,
        Method::RollingU16,
        Method::Rolling,
        Method::Integral,
    ] {
        for (window, threshold_pct) in [(31, 12), (45, 12), (63, 15), (91, 15), (127, 18)] {
            out.push(Config {
                window,
                threshold_pct,
                method,
            });
        }
    }
    out
}

fn parse_configs(value: &str) -> Result<Vec<Config>, Box<dyn Error>> {
    let mut out = Vec::new();
    for item in value.split(',').filter(|part| !part.is_empty()) {
        let mut parts = item.split(':');
        let method = match parts.next().ok_or("missing method")? {
            "integral" => Method::Integral,
            "rolling" => Method::Rolling,
            "rolling_u16" | "rolling-u16" | "rolling16" => Method::RollingU16,
            "rolling_runs" | "rolling-runs" | "runs" => Method::RollingRuns,
            other => return Err(format!("unknown method {other}").into()),
        };
        let window: usize = parts.next().ok_or("missing window")?.parse()?;
        let threshold_pct: u32 = parts.next().ok_or("missing threshold")?.parse()?;
        out.push(Config {
            window,
            threshold_pct,
            method,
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
    let image_idx = index_of(&headers, "image")?;
    let raw_gray_idx = headers.iter().position(|header| header == "raw_gray");
    let mut cases = Vec::new();
    for row in reader.records() {
        let row = row?;
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let image_rel = row.get(image_idx).ok_or("missing image")?;
        let image_path = args.input_dir.join(image_rel);
        let luma = raw_gray_idx
            .and_then(|idx| row.get(idx))
            .filter(|value| !value.is_empty())
            .map(|raw_rel| args.input_dir.join(raw_rel))
            .filter(|path| path.exists())
            .map_or_else(
                || read_image_luma(&image_path, width, height),
                |path| read_raw_luma(&path, width, height),
            )?;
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

fn read_image_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let image = image::ImageReader::open(path)?.decode()?.to_luma8();
    if image.width() as usize != width || image.height() as usize != height {
        return Err(format!(
            "image {} metadata {}x{} does not match expected {}x{}",
            path.display(),
            image.width(),
            image.height(),
            width,
            height
        )
        .into());
    }
    Ok(image.into_raw())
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
