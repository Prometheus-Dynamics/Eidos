use std::{
    fs::{self, File},
    io::{BufReader, Read},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use eidos_core::{
    ColorSpace, CvInstrumentedOp, CvMetricsLevel, FourCc, FrameLease, LumaFrame, MediaFormat,
    Resolution,
};
use eidos_detectors::aruco::{ArucoDetector, ArucoDetectorConfig};
use eidos_detectors::{DetectorPipelineReport, DetectorStage};
use eidos_filter::{Clahe, Clahe64, ClaheConfig, LumaInPlaceArgs};

#[derive(Clone, Copy, Debug)]
struct Args {
    width: usize,
    height: usize,
    sample_every: usize,
    max_frames: Option<usize>,
    include_clahe: bool,
    clahe_mode: ClaheMode,
    clahe_tile_width: u32,
    clahe_tile_height: u32,
    clahe_clip_limit: u32,
}

type ParsedArgs = (Input, Option<PathBuf>, Option<PathBuf>, Args);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClaheMode {
    Exact,
    Bounded64,
}

enum PipelineClahe {
    Exact(Box<Clahe>),
    Bounded64(Box<Clahe64>),
}

#[derive(Default)]
struct StageStats {
    samples: usize,
    total: Duration,
    min: Option<Duration>,
    max: Option<Duration>,
    values_ns: Vec<u128>,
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
    clahe_histogram: StageStats,
    clahe_clip: StageStats,
    clahe_redistribute: StageStats,
    clahe_output: StageStats,
    clahe_clear: StageStats,
    candidates: CountStats,
    detections: CountStats,
    frames_rows: Vec<FrameStats>,
}

#[derive(Default)]
struct CountStats {
    samples: usize,
    total: usize,
    min: Option<usize>,
    max: usize,
}

#[derive(Clone, Copy, Default)]
struct FrameStats {
    frame_index: usize,
    clahe: Option<Duration>,
    clahe_histogram: Option<Duration>,
    clahe_clip: Option<Duration>,
    clahe_redistribute: Option<Duration>,
    clahe_output: Option<Duration>,
    clahe_clear: Option<Duration>,
    preprocess: Option<Duration>,
    candidate_source: Option<Duration>,
    total: Option<Duration>,
    end_to_end: Option<Duration>,
    candidates: usize,
    detections: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (input, out, csv_out, args) = parse_args()?;
    let frame_bytes = args.width.saturating_mul(args.height);
    if frame_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }

    let source_label = input.display_label();
    let input_mode = input.mode_label();
    let mut reader = input.open(args.sample_every)?;
    let mut raw = vec![0u8; frame_bytes];

    let mut src = luma_frame(args.width, args.height)?;
    let mut clahe_frame = luma_frame(args.width, args.height)?;
    let mut detector = ArucoDetector::new(ArucoDetectorConfig::default());
    let mut clahe_detector = ArucoDetector::new(ArucoDetectorConfig::default());
    let mut clahe = PipelineClahe::new(
        args.clahe_mode,
        ClaheConfig::pixel_tiles(
            args.clahe_tile_width,
            args.clahe_tile_height,
            args.clahe_clip_limit,
        ),
    );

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
        let mut frame_stats = run_detector_frame(
            decoded_frames,
            src.as_frame(),
            &mut detector,
            &mut no_clahe_stats,
        )?;
        let end_to_end = no_clahe_start.elapsed();
        no_clahe_stats.end_to_end.push(end_to_end);
        frame_stats.end_to_end = Some(end_to_end);
        no_clahe_stats.frames_rows.push(frame_stats);

        if args.include_clahe {
            copy_gray_to_frame(&raw, &mut clahe_frame)?;
            let end_to_end_start = Instant::now();
            let clahe_start = Instant::now();
            clahe.apply(LumaInPlaceArgs {
                frame: &mut clahe_frame,
            })?;
            let clahe_elapsed = clahe_start.elapsed();
            let mut frame_stats = run_detector_frame(
                decoded_frames,
                clahe_frame.as_frame(),
                &mut clahe_detector,
                &mut clahe_stats,
            )?;
            clahe_stats.clahe.push(clahe_elapsed);
            frame_stats.clahe = Some(clahe_elapsed);
            clahe.push_stage_timings(&mut clahe_stats, &mut frame_stats);
            let end_to_end = end_to_end_start.elapsed();
            clahe_stats.end_to_end.push(end_to_end);
            frame_stats.end_to_end = Some(end_to_end);
            clahe_stats.frames_rows.push(frame_stats);
        }

        if args.max_frames.is_some_and(|max| decoded_frames >= max) {
            break;
        }
    }

    if let Some(path) = csv_out {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(
            path,
            render_csv(
                &source_label,
                input_mode,
                args,
                &no_clahe_stats,
                args.include_clahe.then_some(&clahe_stats),
            ),
        )?;
    }

    let markdown = render_report(
        &source_label,
        input_mode,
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
    frame_index: usize,
    frame: &FrameLease,
    detector: &mut ArucoDetector,
    stats: &mut PipelineStats,
) -> Result<FrameStats, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let output = detector.apply_with_report(frame)?;
    let total = start.elapsed();
    stats.total.push(total);
    stats.frames = stats.frames.saturating_add(1);
    let (preprocess, candidate_source) = push_stage_timings(&output.report, stats);
    let candidates = output
        .report
        .stage(DetectorStage::CandidateSource)
        .map(|stage| stage.output_count)
        .unwrap_or(0);
    stats.candidates.push(candidates);
    let detections = output.detections.items.len();
    stats.detections.push(detections);
    Ok(FrameStats {
        frame_index,
        preprocess,
        candidate_source,
        total: Some(total),
        candidates,
        detections,
        ..FrameStats::default()
    })
}

fn push_stage_timings(
    report: &DetectorPipelineReport,
    stats: &mut PipelineStats,
) -> (Option<Duration>, Option<Duration>) {
    let mut preprocess = None;
    let mut candidate_source = None;
    for timing in &report.timings {
        match timing.stage {
            DetectorStage::Preprocess => {
                stats.preprocess.push(timing.elapsed);
                preprocess = Some(timing.elapsed);
            }
            DetectorStage::CandidateSource => {
                stats.candidate_source.push(timing.elapsed);
                candidate_source = Some(timing.elapsed);
            }
            DetectorStage::Decode => stats.decode.push(timing.elapsed),
            _ => {}
        }
    }
    (preprocess, candidate_source)
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::GREY, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn copy_gray_to_frame(src: &[u8], dst: &mut LumaFrame) -> Result<(), Box<dyn std::error::Error>> {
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
    input_mode: &'static str,
    args: Args,
    no_clahe: &PipelineStats,
    clahe: Option<&PipelineStats>,
) -> String {
    let mut out = String::new();
    out.push_str("# Real Video Detector Pipeline Metrics\n\n");
    out.push_str(&format!("- source: `{source}`\n"));
    out.push_str(&format!("- input_mode: `{input_mode}`\n"));
    out.push_str(&format!("- backend_features: `{}`\n", backend_features()));
    out.push_str(&format!("- size: {}x{}\n", args.width, args.height));
    out.push_str(&format!("- sample_every: {}\n", args.sample_every));
    if args.include_clahe {
        let (grid_x, grid_y) = ClaheConfig::pixel_tiles(
            args.clahe_tile_width,
            args.clahe_tile_height,
            args.clahe_clip_limit,
        )
        .derived_grid(args.width as u32, args.height as u32);
        out.push_str(&format!(
            "- clahe: mode={} tile={}x{} derived_grid={}x{} clip_limit={}\n",
            args.clahe_mode.label(),
            args.clahe_tile_width,
            args.clahe_tile_height,
            grid_x,
            grid_y,
            args.clahe_clip_limit
        ));
    }
    out.push_str(&format!("- frames: {}\n\n", no_clahe.frames));
    out.push_str("## No CLAHE\n\n");
    out.push_str(&pipeline_table(no_clahe));
    if let Some(clahe) = clahe {
        out.push_str(&format!(
            "\n## With CLAHE ({})\n\n",
            args.clahe_mode.label()
        ));
        out.push_str(&pipeline_table(clahe));
    }
    out
}

fn pipeline_table(stats: &PipelineStats) -> String {
    let mut out = String::new();
    out.push_str("| Stage | Min | P50 | P90 | P95 | P99 | Avg | Max | Worst Frame |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    if stats.clahe.samples > 0 {
        out.push_str(
            &stats
                .clahe
                .row("clahe", &stats.frames_rows, |frame| frame.clahe),
        );
        out.push_str(
            &stats
                .clahe_histogram
                .row("clahe_histogram", &stats.frames_rows, |frame| {
                    frame.clahe_histogram
                }),
        );
        out.push_str(
            &stats
                .clahe_clip
                .row("clahe_clip", &stats.frames_rows, |frame| frame.clahe_clip),
        );
        out.push_str(&stats.clahe_redistribute.row(
            "clahe_redistribute_table",
            &stats.frames_rows,
            |frame| frame.clahe_redistribute,
        ));
        out.push_str(
            &stats
                .clahe_output
                .row("clahe_apply_lut", &stats.frames_rows, |frame| {
                    frame.clahe_output
                }),
        );
        out.push_str(
            &stats
                .clahe_clear
                .row("clahe_clear", &stats.frames_rows, |frame| frame.clahe_clear),
        );
    }
    out.push_str(
        &stats
            .preprocess
            .row("adaptive_mean_threshold", &stats.frames_rows, |frame| {
                frame.preprocess
            }),
    );
    out.push_str(&stats.candidate_source.row(
        "candidate_source_contours",
        &stats.frames_rows,
        |frame| frame.candidate_source,
    ));
    out.push_str(
        &stats
            .total
            .row("detector_total", &stats.frames_rows, |frame| frame.total),
    );
    out.push_str(&stats.end_to_end.row(
        "pipeline_total_excluding_input_copy",
        &stats.frames_rows,
        |frame| frame.end_to_end,
    ));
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
        self.values_ns.push(value.as_nanos());
    }

    fn avg(&self) -> Option<Duration> {
        (self.samples > 0).then(|| self.total / self.samples as u32)
    }

    fn row<F>(&self, name: &str, frames: &[FrameStats], stage: F) -> String
    where
        F: Fn(&FrameStats) -> Option<Duration>,
    {
        format!(
            "| {name} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            fmt_duration(self.min),
            fmt_duration_ns(percentile_ns(&self.values_ns, 50.0)),
            fmt_duration_ns(percentile_ns(&self.values_ns, 90.0)),
            fmt_duration_ns(percentile_ns(&self.values_ns, 95.0)),
            fmt_duration_ns(percentile_ns(&self.values_ns, 99.0)),
            fmt_duration(self.avg()),
            fmt_duration(self.max),
            worst_frame_index(frames, stage)
                .map(|index| index.to_string())
                .unwrap_or_else(|| "-".to_owned()),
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

fn fmt_duration_ns(value: Option<u128>) -> String {
    value
        .map(ns_to_duration)
        .map(Some)
        .map(fmt_duration)
        .unwrap_or_else(|| "-".to_owned())
}

fn ns_to_duration(nanos: u128) -> Duration {
    Duration::from_nanos(nanos.min(u128::from(u64::MAX)) as u64)
}

fn percentile_ns(values: &[u128], percentile: f64) -> Option<u128> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = ((percentile / 100.0) * (sorted.len().saturating_sub(1) as f64)).round() as usize;
    sorted.get(rank).copied()
}

fn worst_frame_index<F>(frames: &[FrameStats], stage: F) -> Option<usize>
where
    F: Fn(&FrameStats) -> Option<Duration>,
{
    frames
        .iter()
        .filter_map(|frame| stage(frame).map(|duration| (frame.frame_index, duration)))
        .max_by_key(|(_, duration)| *duration)
        .map(|(index, _)| index)
}

fn render_csv(
    source: &str,
    input_mode: &'static str,
    args: Args,
    no_clahe: &PipelineStats,
    clahe: Option<&PipelineStats>,
) -> String {
    let mut out = String::new();
    out.push_str("source,input_mode,backend_features,variant,frame_index,width,height,sample_every,clahe_tile_width,clahe_tile_height,clahe_derived_grid_x,clahe_derived_grid_y,clahe_clip_limit,clahe_ns,clahe_histogram_ns,clahe_clip_ns,clahe_redistribute_table_ns,clahe_apply_lut_ns,clahe_clear_ns,adaptive_mean_threshold_ns,candidate_source_contours_ns,detector_total_ns,pipeline_total_excluding_input_copy_ns,candidate_quads,detections\n");
    push_csv_rows(&mut out, source, input_mode, args, "no_clahe", no_clahe);
    if let Some(clahe) = clahe {
        push_csv_rows(
            &mut out,
            source,
            input_mode,
            args,
            args.clahe_mode.variant_label(),
            clahe,
        );
    }
    out
}

fn push_csv_rows(
    out: &mut String,
    source: &str,
    input_mode: &'static str,
    args: Args,
    variant: &str,
    stats: &PipelineStats,
) {
    let (grid_x, grid_y) = ClaheConfig::pixel_tiles(
        args.clahe_tile_width,
        args.clahe_tile_height,
        args.clahe_clip_limit,
    )
    .derived_grid(args.width as u32, args.height as u32);
    for frame in &stats.frames_rows {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_escape(source),
            input_mode,
            backend_features(),
            variant,
            frame.frame_index,
            args.width,
            args.height,
            args.sample_every,
            args.clahe_tile_width,
            args.clahe_tile_height,
            grid_x,
            grid_y,
            args.clahe_clip_limit,
            duration_ns(frame.clahe),
            duration_ns(frame.clahe_histogram),
            duration_ns(frame.clahe_clip),
            duration_ns(frame.clahe_redistribute),
            duration_ns(frame.clahe_output),
            duration_ns(frame.clahe_clear),
            duration_ns(frame.preprocess),
            duration_ns(frame.candidate_source),
            duration_ns(frame.total),
            duration_ns(frame.end_to_end),
            frame.candidates,
            frame.detections,
        ));
    }
}

fn duration_ns(value: Option<Duration>) -> u128 {
    value.map(|value| value.as_nanos()).unwrap_or(0)
}

fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn backend_features() -> &'static str {
    match (
        cfg!(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        )),
        cfg!(all(feature = "neon", target_arch = "aarch64")),
    ) {
        (true, true) => "x86+neon",
        (true, false) => "x86",
        (false, true) => "neon",
        (false, false) => "scalar",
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

fn parse_args() -> Result<ParsedArgs, Box<dyn std::error::Error>> {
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
    let csv_out = arg_value(&raw, "--csv-out").map(PathBuf::from);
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
    let clahe_mode = arg_value(&raw, "--clahe-mode")
        .map(|value| ClaheMode::parse(&value))
        .transpose()?
        .unwrap_or(ClaheMode::Exact);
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
        csv_out,
        Args {
            width,
            height,
            sample_every,
            max_frames,
            include_clahe,
            clahe_mode,
            clahe_tile_width,
            clahe_tile_height,
            clahe_clip_limit,
        },
    ))
}

impl ClaheMode {
    fn parse(value: &str) -> Result<Self, Box<dyn std::error::Error>> {
        match value {
            "exact" | "clahe" | "256" => Ok(Self::Exact),
            "64" | "bounded64" | "clahe64" | "clahe_64" => Ok(Self::Bounded64),
            _ => Err(format!("invalid --clahe-mode `{value}`; expected `exact` or `64`").into()),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Exact => "exact-256",
            Self::Bounded64 => "bounded-64",
        }
    }

    fn variant_label(self) -> &'static str {
        match self {
            Self::Exact => "with_clahe_exact",
            Self::Bounded64 => "with_clahe64",
        }
    }
}

impl PipelineClahe {
    fn new(mode: ClaheMode, config: ClaheConfig) -> Self {
        match mode {
            ClaheMode::Exact => {
                let mut clahe = Clahe::new(config);
                clahe.set_metrics_level(CvMetricsLevel::Detailed);
                Self::Exact(Box::new(clahe))
            }
            ClaheMode::Bounded64 => Self::Bounded64(Box::new(Clahe64::new(config))),
        }
    }

    fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> Result<(), Box<dyn std::error::Error>> {
        match self {
            Self::Exact(clahe) => clahe.apply(args)?,
            Self::Bounded64(clahe) => clahe.apply(args)?,
        }
        Ok(())
    }

    fn push_stage_timings(&self, stats: &mut PipelineStats, frame: &mut FrameStats) {
        let Self::Exact(clahe) = self else {
            return;
        };
        for timing in &clahe.metrics().stage_timings {
            let elapsed = ns_to_duration(timing.elapsed_ns);
            match timing.stage_id {
                1 => {
                    stats.clahe_histogram.push(elapsed);
                    frame.clahe_histogram = Some(elapsed);
                }
                2 => {
                    stats.clahe_clip.push(elapsed);
                    frame.clahe_clip = Some(elapsed);
                }
                3 => {
                    stats.clahe_redistribute.push(elapsed);
                    frame.clahe_redistribute = Some(elapsed);
                }
                4 => {
                    stats.clahe_output.push(elapsed);
                    frame.clahe_output = Some(elapsed);
                }
                5 => {
                    stats.clahe_clear.push(elapsed);
                    frame.clahe_clear = Some(elapsed);
                }
                _ => {}
            }
        }
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
