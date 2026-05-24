use std::{
    fs,
    io::{BufReader, Read},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use eidos_contour::{ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourTraceAlgorithm};
use eidos_core::{
    ColorSpace, CvInstrumentedOp, CvMetricsLevel, FourCc, FrameLease, LumaFrame, MaskFrame,
    MediaFormat, Resolution,
};
use eidos_mask::{AdaptiveMeanThreshold, AdaptiveThresholdConfig, ThresholdArgs};

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    sample_every: usize,
    max_frames: Option<usize>,
    radius: usize,
    offset: i16,
}

#[derive(Default)]
struct StageStats {
    values: Vec<u128>,
}

#[derive(Default)]
struct ContourStats {
    total: StageStats,
    stage1: StageStats,
    stage2: StageStats,
    stage3: StageStats,
    scratch: usize,
    label_bytes: usize,
    output_items: u64,
    points: u64,
    borders: u64,
}

#[derive(Default)]
struct ReportStats {
    frames: usize,
    threshold: StageStats,
    external: ContourStats,
    ccomp: ContourStats,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (input, out, args) = parse_args()?;
    let frame_bytes = args.width.saturating_mul(args.height);
    if frame_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }

    let mut reader = input.open(args.sample_every)?;
    let mut raw = vec![0u8; frame_bytes];
    let mut src = luma_frame(args.width, args.height)?;
    let mut mask = mask_frame(args.width, args.height)?;
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: args.radius,
        offset: args.offset,
    });
    let mut external = contour_finder(ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing);
    let mut ccomp = contour_finder(ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing);
    let mut stats = ReportStats::default();

    loop {
        match reader.read_exact(&mut raw) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        stats.frames = stats.frames.saturating_add(1);
        copy_gray_to_frame(&raw, &mut src)?;

        let start = Instant::now();
        threshold.apply(ThresholdArgs {
            src: src.as_frame(),
            dst: &mut mask,
        })?;
        stats.threshold.push(start.elapsed());

        run_contours(&mut external, &mask, &mut stats.external)?;
        run_contours(&mut ccomp, &mask, &mut stats.ccomp)?;

        if args.max_frames.is_some_and(|max| stats.frames >= max) {
            break;
        }
    }

    let markdown = render_report(&input.display_label(), input.mode_label(), args, &stats);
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

fn contour_finder(algorithm: ContourTraceAlgorithm) -> ContourFinder {
    ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm,
        ..ContourFinderConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Detailed)
}

fn run_contours(
    finder: &mut ContourFinder,
    mask: &MaskFrame,
    stats: &mut ContourStats,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    finder.apply(ContourFinderArgs { mask })?;
    stats.total.push(start.elapsed());
    let metrics = finder.metrics();
    stats.scratch = stats.scratch.max(metrics.counters.scratch_high_water_bytes);
    stats.output_items = stats.output_items.max(metrics.counters.output_items);
    stats.points = stats.points.max(metrics.counters.points_emitted);
    stats.borders = stats.borders.max(metrics.counters.borders_followed);
    for timing in &metrics.stage_timings {
        match timing.stage_id {
            1 => stats.stage1.values.push(timing.elapsed_ns),
            2 => stats.stage2.values.push(timing.elapsed_ns),
            3 => stats.stage3.values.push(timing.elapsed_ns),
            _ => {}
        }
    }
    for event in &metrics.events {
        if matches!(event.kind, eidos_core::CvEventKind::SelectedLabelStorage) {
            stats.label_bytes = stats.label_bytes.max(event.b as usize);
        }
    }
    Ok(())
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::GREY, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn mask_frame(width: usize, height: usize) -> Result<MaskFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(MaskFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn copy_gray_to_frame(raw: &[u8], frame: &mut LumaFrame) -> Result<(), Box<dyn std::error::Error>> {
    let shape = frame.as_frame().plane_shape(0)?;
    if raw.len() != shape.width.saturating_mul(shape.height) {
        return Err("raw frame size does not match dimensions".into());
    }
    let mut planes = frame.as_frame_mut().planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err("luma frame has no plane".into());
    };
    let stride = plane.stride();
    let data = plane.data();
    for y in 0..shape.height {
        let src = &raw[y * shape.width..(y + 1) * shape.width];
        let dst = &mut data[y * stride..y * stride + shape.width];
        dst.copy_from_slice(src);
    }
    Ok(())
}

fn render_report(source: &str, mode: &'static str, args: Args, stats: &ReportStats) -> String {
    let mut out = String::new();
    out.push_str("# Real Video Threshold Contour Metrics\n\n");
    out.push_str(&format!("- source: `{source}`\n"));
    out.push_str(&format!("- input_mode: `{mode}`\n"));
    out.push_str(&format!("- size: {}x{}\n", args.width, args.height));
    out.push_str(&format!("- sample_every: {}\n", args.sample_every));
    out.push_str(&format!(
        "- adaptive_mean: radius={} offset={}\n",
        args.radius, args.offset
    ));
    out.push_str(&format!("- frames: {}\n\n", stats.frames));
    out.push_str("| Stage | Avg | P50 | P95 | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: |\n");
    out.push_str(&stats.threshold.row("adaptive_mean_threshold"));
    out.push_str(&stats.external.total.row("external_total"));
    out.push_str(&stats.external.stage1.row("external_stage1_background"));
    out.push_str(&stats.external.stage3.row("external_stage3_scan_follow"));
    out.push_str(&stats.ccomp.total.row("ccomp_total"));
    out.push_str(&stats.ccomp.stage2.row("ccomp_stage2_label_setup"));
    out.push_str(&stats.ccomp.stage3.row("ccomp_stage3_scan_follow"));
    out.push('\n');
    out.push_str(
        "| Mode | Peak Scratch | Peak Label Bytes | Max Contours | Max Points | Max Borders |\n",
    );
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    out.push_str(&stats.external.summary_row("external"));
    out.push_str(&stats.ccomp.summary_row("ccomp"));
    out
}

impl StageStats {
    fn push(&mut self, value: Duration) {
        self.values.push(value.as_nanos());
    }

    fn row(&self, name: &str) -> String {
        format!(
            "| {name} | {} | {} | {} | {} |\n",
            fmt_ns(avg(&self.values)),
            fmt_ns(percentile(&self.values, 50.0)),
            fmt_ns(percentile(&self.values, 95.0)),
            fmt_ns(self.values.iter().copied().max()),
        )
    }
}

impl ContourStats {
    fn summary_row(&self, name: &str) -> String {
        format!(
            "| {name} | {} | {} | {} | {} | {} |\n",
            bytes_label(self.scratch),
            bytes_label(self.label_bytes),
            self.output_items,
            self.points,
            self.borders
        )
    }
}

fn avg(values: &[u128]) -> Option<u128> {
    (!values.is_empty()).then(|| values.iter().sum::<u128>() / values.len() as u128)
}

fn percentile(values: &[u128], percentile: f64) -> Option<u128> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = ((percentile / 100.0) * sorted.len().saturating_sub(1) as f64).round() as usize;
    sorted.get(rank).copied()
}

fn fmt_ns(value: Option<u128>) -> String {
    let Some(nanos) = value else {
        return "-".to_owned();
    };
    if nanos >= 1_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else if nanos >= 1_000 {
        format!("{:.2} us", nanos as f64 / 1_000.0)
    } else {
        format!("{nanos} ns")
    }
}

fn bytes_label(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.2} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

enum Input {
    Video(PathBuf),
    RawGray(PathBuf),
}

impl Input {
    fn display_label(&self) -> String {
        match self {
            Self::Video(path) => format!("video:{}", path.display()),
            Self::RawGray(path) => format!("raw-gray:{}", path.display()),
        }
    }

    fn mode_label(&self) -> &'static str {
        match self {
            Self::Video(_) => "video",
            Self::RawGray(_) => "raw-gray",
        }
    }

    fn open(&self, sample_every: usize) -> Result<Box<dyn Read>, Box<dyn std::error::Error>> {
        match self {
            Self::RawGray(path) => Ok(Box::new(BufReader::new(std::fs::File::open(path)?))),
            Self::Video(path) => {
                let mut ffmpeg = Command::new("ffmpeg")
                    .args(["-v", "error", "-i"])
                    .arg(path)
                    .args([
                        "-vf",
                        &format!("select='not(mod(n\\,{sample_every}))',format=gray"),
                    ])
                    .args(["-vsync", "0", "-f", "rawvideo", "-pix_fmt", "gray", "-"])
                    .stdout(Stdio::piped())
                    .spawn()?;
                let stdout = ffmpeg
                    .stdout
                    .take()
                    .ok_or("failed to capture ffmpeg stdout")?;
                Ok(Box::new(BufReader::new(stdout)))
            }
        }
    }
}

fn parse_args() -> Result<(Input, Option<PathBuf>, Args), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let video = arg_value(&raw, "--video").map(PathBuf::from);
    let raw_gray = arg_value(&raw, "--raw-gray").map(PathBuf::from);
    let input = match (video, raw_gray) {
        (Some(path), None) => Input::Video(path),
        (None, Some(path)) => Input::RawGray(path),
        (Some(_), Some(_)) => return Err("pass only one of --video or --raw-gray".into()),
        (None, None) => return Err("--video or --raw-gray is required".into()),
    };
    let out = arg_value(&raw, "--out").map(PathBuf::from);
    let width = arg_value(&raw, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&raw, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let sample_every = arg_value(&raw, "--sample-every")
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(1)
        .max(1);
    let max_frames = arg_value(&raw, "--max-frames")
        .map(|value| value.parse::<usize>())
        .transpose()?;
    let radius = arg_value(&raw, "--radius")
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(3);
    let offset = arg_value(&raw, "--offset")
        .map(|value| value.parse::<i16>())
        .transpose()?
        .unwrap_or(7);
    Ok((
        input,
        out,
        Args {
            width,
            height,
            sample_every,
            max_frames,
            radius,
            offset,
        },
    ))
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
