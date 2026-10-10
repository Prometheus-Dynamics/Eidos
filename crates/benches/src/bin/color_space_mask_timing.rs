#![allow(clippy::print_stdout)]

use std::{
    error::Error,
    hint::black_box,
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Clone, Debug)]
struct Case {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
    source: SourceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceKind {
    ColorImage,
    GrayImageExpanded,
    RawGrayExpanded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    ChannelContrast {
        threshold: u8,
    },
    HsvSatValue {
        min_saturation: u8,
        min_value: u8,
        max_value: u8,
    },
    LabishChroma {
        max_luma: u8,
        min_chroma: u16,
    },
}

impl Variant {
    fn name(self) -> String {
        match self {
            Self::ChannelContrast { threshold } => format!("channel_contrast_t{threshold}"),
            Self::HsvSatValue {
                min_saturation,
                min_value,
                max_value,
            } => format!("hsvish_sat{min_saturation}_v{min_value}_{max_value}"),
            Self::LabishChroma {
                max_luma,
                min_chroma,
            } => format!("labish_l{max_luma}_c{min_chroma}"),
        }
    }
}

#[derive(Clone, Debug)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    repeats: usize,
    warmup: usize,
    variants: Vec<Variant>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MaskStats {
    pixels: u64,
    row_runs: u64,
    checksum: u64,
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

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let cases = load_cases(&args)?;
    if cases.is_empty() {
        return Err("no cases loaded".into());
    }

    let color_cases = cases
        .iter()
        .filter(|case| case.source == SourceKind::ColorImage)
        .count();
    let gray_image_cases = cases
        .iter()
        .filter(|case| case.source == SourceKind::GrayImageExpanded)
        .count();
    let raw_gray_cases = cases
        .iter()
        .filter(|case| case.source == SourceKind::RawGrayExpanded)
        .count();
    if color_cases == 0 {
        println!(
            "note=no_color_manifest_images_found,detail=all_cases_use_gray_expansion,color_masks_are_timing_only"
        );
    } else if gray_image_cases + raw_gray_cases > 0 {
        println!(
            "note=mixed_color_and_gray_sources,detail=gray_cases_are_expanded_to_rgb_for_timing_only"
        );
    }

    println!(
        "cases={},color_cases={},gray_image_expanded_cases={},raw_gray_expanded_cases={},repeats={},warmup={},decode_included=false",
        cases.len(),
        color_cases,
        gray_image_cases,
        raw_gray_cases,
        args.repeats,
        args.warmup
    );

    let max_pixels = cases
        .iter()
        .map(|case| case.width.saturating_mul(case.height))
        .max()
        .unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut samples = Vec::<f64>::new();

    for variant in args.variants {
        samples.clear();
        let mut checksum = 0u64;
        for repeat in 0..args.repeats + args.warmup {
            for case in &cases {
                let len = case.width * case.height;
                let start = Instant::now();
                let stats = match variant {
                    Variant::ChannelContrast { threshold } => channel_contrast_mask(
                        &case.rgb,
                        case.width,
                        case.height,
                        threshold,
                        &mut mask[..len],
                    ),
                    Variant::HsvSatValue {
                        min_saturation,
                        min_value,
                        max_value,
                    } => hsvish_sat_value_mask(
                        &case.rgb,
                        case.width,
                        case.height,
                        min_saturation,
                        min_value,
                        max_value,
                        &mut mask[..len],
                    ),
                    Variant::LabishChroma {
                        max_luma,
                        min_chroma,
                    } => labish_luma_chroma_mask(
                        &case.rgb,
                        case.width,
                        case.height,
                        max_luma,
                        min_chroma,
                        &mut mask[..len],
                    ),
                };
                black_box(&mask[..len]);
                let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                checksum = checksum.wrapping_add(stats.checksum);
                if repeat >= args.warmup {
                    samples.push(elapsed_ms);
                }
            }
        }

        let summary = summarize(&samples);
        println!(
            "variant={},avg_ms={:.4},p50_ms={:.4},p90_ms={:.4},p95_ms={:.4},p99_ms={:.4},max_ms={:.4},checksum={}",
            variant.name(),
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

fn channel_contrast_mask(
    rgb: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    mask: &mut [u8],
) -> MaskStats {
    let mut out = MaskStats::default();
    let threshold = i16::from(threshold);
    for y in 0..height {
        let mut was = false;
        let row = y * width;
        for x in 0..width {
            let src = (row + x) * 3;
            let r = rgb[src] as i16;
            let g = rgb[src + 1] as i16;
            let b = rgb[src + 2] as i16;
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let on = max - min >= threshold;
            mask[row + x] = if on { 255 } else { 0 };
            out.pixels += u64::from(on);
            out.row_runs += u64::from(on && !was);
            was = on;
        }
    }
    finish_stats(out)
}

fn hsvish_sat_value_mask(
    rgb: &[u8],
    width: usize,
    height: usize,
    min_saturation: u8,
    min_value: u8,
    max_value: u8,
    mask: &mut [u8],
) -> MaskStats {
    let mut out = MaskStats::default();
    let min_saturation = u16::from(min_saturation);
    let min_value = u16::from(min_value);
    let max_value = u16::from(max_value);
    for y in 0..height {
        let mut was = false;
        let row = y * width;
        for x in 0..width {
            let src = (row + x) * 3;
            let r = u16::from(rgb[src]);
            let g = u16::from(rgb[src + 1]);
            let b = u16::from(rgb[src + 2]);
            let value = r.max(g).max(b);
            let min = r.min(g).min(b);
            let delta = value - min;
            let saturation = if value == 0 { 0 } else { delta * 255 / value };
            let on = saturation >= min_saturation && value >= min_value && value <= max_value;
            mask[row + x] = if on { 255 } else { 0 };
            out.pixels += u64::from(on);
            out.row_runs += u64::from(on && !was);
            was = on;
        }
    }
    finish_stats(out)
}

fn labish_luma_chroma_mask(
    rgb: &[u8],
    width: usize,
    height: usize,
    max_luma: u8,
    min_chroma: u16,
    mask: &mut [u8],
) -> MaskStats {
    let mut out = MaskStats::default();
    let max_luma = u16::from(max_luma);
    for y in 0..height {
        let mut was = false;
        let row = y * width;
        for x in 0..width {
            let src = (row + x) * 3;
            let r = i16::from(rgb[src]);
            let g = i16::from(rgb[src + 1]);
            let b = i16::from(rgb[src + 2]);
            let luma = ((77 * i32::from(r) + 150 * i32::from(g) + 29 * i32::from(b)) >> 8) as u16;
            let a = (r - g).unsigned_abs();
            let bb = (2 * b - r - g).unsigned_abs();
            let chroma = a + bb / 2;
            let on = luma <= max_luma && chroma >= min_chroma;
            mask[row + x] = if on { 255 } else { 0 };
            out.pixels += u64::from(on);
            out.row_runs += u64::from(on && !was);
            was = on;
        }
    }
    finish_stats(out)
}

fn finish_stats(mut stats: MaskStats) -> MaskStats {
    stats.checksum = stats
        .pixels
        .wrapping_mul(1_000_003)
        .wrapping_add(stats.row_runs);
    stats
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
        let mut root = std::env::var_os("EIDOS_STILLS_ROOT").map(PathBuf::from);
        let mut manifest = None;
        let mut input_dir = None;
        let mut repeats = 10usize;
        let mut warmup = 1usize;
        let mut variants = default_variants();
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--root" => root = Some(PathBuf::from(required(&mut iter, "--root")?)),
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?))
                }
                "--repeats" => repeats = required_string(&mut iter, "--repeats")?.parse()?,
                "--warmup" => warmup = required_string(&mut iter, "--warmup")?.parse()?,
                "--variants" => {
                    variants = parse_variants(&required_string(&mut iter, "--variants")?)?
                }
                "-h" | "--help" => {
                    println!(
                        "usage: color_space_mask_timing [--root DIR | --manifest manifest.csv --input-dir DIR] [--repeats N] [--warmup N] [--variants channel:24,hsv:32:35:245,labish:180:24]\n--root defaults to $EIDOS_STILLS_ROOT; one of the two forms is required."
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }

        let (manifest, input_dir) = match (manifest, input_dir, root) {
            (Some(manifest), Some(input_dir), _) => (manifest, input_dir),
            (manifest, input_dir, Some(root)) => (
                manifest.unwrap_or_else(|| root.join("manifest.csv")),
                input_dir.unwrap_or(root),
            ),
            _ => {
                return Err("no stills root: pass --root DIR, set EIDOS_STILLS_ROOT, or pass both --manifest and --input-dir".into());
            }
        };
        Ok(Self {
            manifest,
            input_dir,
            repeats,
            warmup,
            variants,
        })
    }
}

fn default_variants() -> Vec<Variant> {
    vec![
        Variant::ChannelContrast { threshold: 16 },
        Variant::ChannelContrast { threshold: 32 },
        Variant::HsvSatValue {
            min_saturation: 24,
            min_value: 24,
            max_value: 245,
        },
        Variant::HsvSatValue {
            min_saturation: 48,
            min_value: 32,
            max_value: 235,
        },
        Variant::LabishChroma {
            max_luma: 190,
            min_chroma: 20,
        },
        Variant::LabishChroma {
            max_luma: 150,
            min_chroma: 32,
        },
    ]
}

fn parse_variants(value: &str) -> Result<Vec<Variant>, Box<dyn Error>> {
    let mut out = Vec::new();
    for item in value.split(',').filter(|part| !part.is_empty()) {
        let mut parts = item.split(':');
        match parts.next().ok_or("missing variant")? {
            "channel" | "contrast" | "channel_contrast" => {
                let threshold = parts.next().ok_or("missing channel threshold")?.parse()?;
                out.push(Variant::ChannelContrast { threshold });
            }
            "hsv" | "hsvish" | "sat_value" => {
                let min_saturation = parts.next().ok_or("missing hsv saturation")?.parse()?;
                let min_value = parts.next().ok_or("missing hsv min value")?.parse()?;
                let max_value = parts.next().ok_or("missing hsv max value")?.parse()?;
                out.push(Variant::HsvSatValue {
                    min_saturation,
                    min_value,
                    max_value,
                });
            }
            "lab" | "labish" | "luma_chroma" => {
                let max_luma = parts.next().ok_or("missing labish max luma")?.parse()?;
                let min_chroma = parts.next().ok_or("missing labish min chroma")?.parse()?;
                out.push(Variant::LabishChroma {
                    max_luma,
                    min_chroma,
                });
            }
            other => return Err(format!("unknown variant {other}").into()),
        }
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
        let case = match read_manifest_image_rgb(&image_path, width, height) {
            Ok(case) if case.source == SourceKind::ColorImage => case,
            Ok(_) => load_gray_fallback(&row, raw_gray_idx, args, &image_path, width, height)?,
            Err(image_err) => {
                if raw_gray_idx.is_none() {
                    return Err(format!(
                        "failed to decode color image {} and no raw_gray column exists: {image_err}",
                        image_path.display()
                    )
                    .into());
                }
                load_gray_fallback(&row, raw_gray_idx, args, &image_path, width, height)?
            }
        };
        cases.push(case);
    }
    Ok(cases)
}

fn load_gray_fallback(
    row: &csv::StringRecord,
    raw_gray_idx: Option<usize>,
    args: &Args,
    image_path: &Path,
    width: usize,
    height: usize,
) -> Result<Case, Box<dyn Error>> {
    if let Some(raw_path) = raw_gray_idx
        .and_then(|idx| row.get(idx))
        .filter(|value| !value.is_empty())
        .map(|raw_rel| args.input_dir.join(raw_rel))
        .filter(|path| path.exists())
    {
        let luma = read_raw_luma(&raw_path, width, height)?;
        return Ok(Case {
            width,
            height,
            rgb: expand_luma_to_rgb(&luma),
            source: SourceKind::RawGrayExpanded,
        });
    }

    let luma = read_image_luma(image_path, width, height)?;
    Ok(Case {
        width,
        height,
        rgb: expand_luma_to_rgb(&luma),
        source: SourceKind::GrayImageExpanded,
    })
}

fn read_manifest_image_rgb(
    path: &Path,
    width: usize,
    height: usize,
) -> Result<Case, Box<dyn Error>> {
    let image = image::ImageReader::open(path)?.decode()?;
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
    let is_color = image.color().channel_count() >= 3;
    Ok(Case {
        width,
        height,
        rgb: image.to_rgb8().into_raw(),
        source: if is_color {
            SourceKind::ColorImage
        } else {
            SourceKind::GrayImageExpanded
        },
    })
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

fn expand_luma_to_rgb(luma: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(luma.len().saturating_mul(3));
    for value in luma.iter().copied() {
        rgb.extend_from_slice(&[value, value, value]);
    }
    rgb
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
