use std::{
    fs::{self, File},
    io::{BufReader, Read},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use eidos_core::{
    ColorSpace, FourCc, FrameLease, LumaFrame, MediaFormat, Resolution,
};
use eidos_detectors::aruco::{ArucoDetector, ArucoDetectorConfig};
use eidos_detectors::{DetectorPipelineReport, DetectorStage};
use eidos_filter::{Clahe, ClaheConfig, LumaInPlaceArgs};

#[derive(Clone, Copy, Debug)]
struct Args {
    width: usize,
    height: usize,
    sample_every: usize,
    max_frames: Option<usize>,
    include_clahe: bool,
    clahe_tile_width: u32,
    clahe_tile_height: u32,
    clahe_clip_limit: u32,
}

#[derive(Default)]
struct StageStats {
    samples: usize,
    total: Duration,
    min: Option<Duration>,
    max: Option<Duration>,
}

#[derive(Default)]
struct PipelineStats {
    frames: usize,
    preprocess: StageStats,
    candidate_source: StageStats,
    decode: StageStats,
    total: StageStats,
    end_to_end: StageStats,
    clahe: StageStats,
    candidates: CountStats,
    detections: CountStats,
}

#[derive(Default)]
struct CountStats {
    samples: usize,
    total: usize,
    min: Option<usize>,
    max: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (input, out, args) = parse_args()?;
    let frame_bytes = args.width.saturating_mul(args.height);
    if frame_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }

    let source_label = input.display_label();
    let mut reader = input.open(args.sample_every)?;
    let mut raw = vec![0u8; frame_bytes];

    let mut src = luma_frame(args.width, args.height)?;
    let mut clahe_frame = luma_frame(args.width, args.height)?;
    let mut detector = ArucoDetector::new(ArucoDetectorConfig::default());
    let mut clahe_detector = ArucoDetector::new(ArucoDetectorConfig::default());
    let mut clahe = Clahe::new(ClaheConfig {
        tile_width: args.clahe_tile_width,
        tile_height: args.clahe_tile_height,
        clip_limit: args.clahe_clip_limit,
    });

    let mut no_clahe_stats = PipelineStats::default();
    let mut clahe_stats = PipelineStats::default();
    let mut decoded_frames = 0usize;

    loop {
        match reader.read_exact(&mut raw) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        decoded_frames = decoded_frames.saturating_add(1);
        copy_gray_to_frame(&raw, &mut src)?;

        let no_clahe_start = Instant::now();
        run_detector_frame(src.as_frame(), &mut detector, &mut no_clahe_stats)?;
        no_clahe_stats.end_to_end.push(no_clahe_start.elapsed());

        if args.include_clahe {
            copy_gray_to_frame(&raw, &mut clahe_frame)?;
            let end_to_end_start = Instant::now();
            let clahe_start = Instant::now();
            clahe.apply(LumaInPlaceArgs {
                frame: &mut clahe_frame,
            })?;
            let clahe_elapsed = clahe_start.elapsed();
            run_detector_frame(clahe_frame.as_frame(), &mut clahe_detector, &mut clahe_stats)?;
            clahe_stats.clahe.push(clahe_elapsed);
            clahe_stats.end_to_end.push(end_to_end_start.elapsed());
        }

        if args.max_frames.is_some_and(|max| decoded_frames >= max) {
            break;
        }
    }

    let markdown = render_report(
        &source_label,
        args,
        &no_clahe_stats,
        args.include_clahe.then_some(&clahe_stats),
    );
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

fn run_detector_frame(
    frame: &FrameLease,
    detector: &mut ArucoDetector,
    stats: &mut PipelineStats,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let output = detector.apply_with_report(frame)?;
    stats.total.push(start.elapsed());
    stats.frames = stats.frames.saturating_add(1);
    push_stage_timings(&output.report, stats);
    let candidates = output
        .report
        .stage(DetectorStage::CandidateSource)
        .map(|stage| stage.output_count)
        .unwrap_or(0);
    stats.candidates.push(candidates);
    stats.detections.push(output.detections.items.len());
    Ok(())
}

fn push_stage_timings(report: &DetectorPipelineReport, stats: &mut PipelineStats) {
    for timing in &report.timings {
        match timing.stage {
            DetectorStage::Preprocess => stats.preprocess.push(timing.elapsed),
            DetectorStage::CandidateSource => stats.candidate_source.push(timing.elapsed),
            DetectorStage::Decode => stats.decode.push(timing.elapsed),
            _ => {}
        }
    }
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::GREY, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(FrameLease::allocate_host_owned(format, 0)?))
}

fn copy_gray_to_frame(
    src: &[u8],
    dst: &mut LumaFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        let start = y * width;
        let end = start + width;
        if y < height {
            row.data()[..width].copy_from_slice(&src[start..end]);
        }
    });
    Ok(())
}

fn render_report(
    source: &str,
    args: Args,
    no_clahe: &PipelineStats,
    clahe: Option<&PipelineStats>,
) -> String {
    let mut out = String::new();
    out.push_str("# Real Video Detector Pipeline Metrics\n\n");
    out.push_str(&format!("- source: `{source}`\n"));
    out.push_str(&format!("- size: {}x{}\n", args.width, args.height));
    out.push_str(&format!("- sample_every: {}\n", args.sample_every));
    if args.include_clahe {
        out.push_str(&format!(
            "- clahe: tile={}x{} clip_limit={}\n",
            args.clahe_tile_width, args.clahe_tile_height, args.clahe_clip_limit
        ));
    }
    out.push_str(&format!("- frames: {}\n\n", no_clahe.frames));
    out.push_str("## No CLAHE\n\n");
    out.push_str(&pipeline_table(no_clahe));
    if let Some(clahe) = clahe {
        out.push_str("\n## With CLAHE\n\n");
        out.push_str(&pipeline_table(clahe));
    }
    out
}

fn pipeline_table(stats: &PipelineStats) -> String {
    let mut out = String::new();
    out.push_str("| Stage | Min | Avg | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    if stats.clahe.samples > 0 {
        out.push_str(&stats.clahe.row("clahe"));
    }
    out.push_str(&stats.preprocess.row("adaptive_mean_threshold"));
    out.push_str(&stats.candidate_source.row("candidate_source_contours"));
    out.push_str(&stats.decode.row("decode"));
    out.push_str(&stats.total.row("detector_total"));
    out.push_str(&stats.end_to_end.row("pipeline_total_excluding_input_copy"));
    out.push('\n');
    out.push_str("| Count | Min | Avg | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    out.push_str(&stats.candidates.row("candidate_quads"));
    out.push_str(&stats.detections.row("detections"));
    out
}

impl StageStats {
    fn push(&mut self, value: Duration) {
        self.samples = self.samples.saturating_add(1);
        self.total += value;
        self.min = Some(self.min.map_or(value, |min| min.min(value)));
        self.max = Some(self.max.map_or(value, |max| max.max(value)));
    }

    fn avg(&self) -> Option<Duration> {
        (self.samples > 0).then(|| self.total / self.samples as u32)
    }

    fn row(&self, name: &str) -> String {
        format!(
            "| {name} | {} | {} | {} |\n",
            fmt_duration(self.min),
            fmt_duration(self.avg()),
            fmt_duration(self.max),
        )
    }
}

impl CountStats {
    fn push(&mut self, value: usize) {
        self.samples = self.samples.saturating_add(1);
        self.total = self.total.saturating_add(value);
        self.min = Some(self.min.map_or(value, |min| min.min(value)));
        self.max = self.max.max(value);
    }

    fn row(&self, name: &str) -> String {
        let avg = self
            .min
            .map(|_| self.total as f64)
            .map(|total| total / self.samples.max(1) as f64)
            .unwrap_or(0.0);
        format!(
            "| {name} | {} | {:.2} | {} |\n",
            self.min.unwrap_or(0),
            avg,
            self.max
        )
    }
}

fn fmt_duration(value: Option<Duration>) -> String {
    let Some(value) = value else {
        return "-".to_owned();
    };
    let nanos = value.as_nanos();
    if nanos >= 1_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else if nanos >= 1_000 {
        format!("{:.2} us", nanos as f64 / 1_000.0)
    } else {
        format!("{nanos} ns")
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

    fn open(&self, sample_every: usize) -> Result<Box<dyn Read>, Box<dyn std::error::Error>> {
        match self {
            Self::RawGray(path) => Ok(Box::new(BufReader::new(File::open(path)?))),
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
    let include_clahe = raw.iter().any(|arg| arg == "--clahe");
    let clahe_tile_width = arg_value(&raw, "--clahe-tile-width")
        .map(|value| value.parse::<u32>())
        .transpose()?
        .unwrap_or(64)
        .max(1);
    let clahe_tile_height = arg_value(&raw, "--clahe-tile-height")
        .map(|value| value.parse::<u32>())
        .transpose()?
        .unwrap_or(64)
        .max(1);
    let clahe_clip_limit = arg_value(&raw, "--clahe-clip-limit")
        .map(|value| value.parse::<u32>())
        .transpose()?
        .unwrap_or(40);
    Ok((
        input,
        out,
        Args {
            width,
            height,
            sample_every,
            max_frames,
            include_clahe,
            clahe_tile_width,
            clahe_tile_height,
            clahe_clip_limit,
        },
    ))
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
