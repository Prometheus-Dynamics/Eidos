use std::{
    fs::{self, File},
    io::{BufReader, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use eidos_aruco::{
    Aruco3SegmentationConfig, ArucoDetections, ArucoQuads, DecodeQuadsArgs, QuadDetectionDecoder,
    SpatialMergeConfig, aruco3_best_decode_level_by_width, aruco3_segmentation_scale, dictionary,
    quad_manhattan_perimeter, scale_coord_between_levels,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution};
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderConfig,
};
use eidos_geometry::{
    Interpolation, NearestResizer, ResizeArgs, allocate_luma_area_pyramid, build_luma_area_pyramid,
};

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    max_frames: Option<usize>,
    sample_every: usize,
    dictionary: eidos_aruco::ArucoDictionaryKind,
    min_side_length_canonical_img: usize,
    min_marker_length_ratio_original_img: f32,
    interpolation: Interpolation,
    decode_levels: DecodeLevels,
    low_min_size: u32,
}

type ParsedArgs = (Input, Option<PathBuf>, Option<PathBuf>, Args);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DecodeLevels {
    Best,
    All,
}

#[derive(Default)]
struct StageStats {
    values: Vec<u128>,
}

#[derive(Default)]
struct CountStats {
    values: Vec<usize>,
}

#[derive(Default)]
struct PyramidStats {
    frames: usize,
    full_total: StageStats,
    pyramid_build: StageStats,
    downscale: StageStats,
    low_threshold: StageStats,
    low_candidates: StageStats,
    scale_candidates: StageStats,
    full_decode: StageStats,
    pyramid_total: StageStats,
    full_candidates: CountStats,
    full_detections: CountStats,
    low_candidates_count: CountStats,
    pyramid_detections: CountStats,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (input, out, detections_csv, args) = parse_args()?;
    let frame_bytes = args.width.saturating_mul(args.height);
    if frame_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }

    let scale = aruco3_segmentation_scale(Aruco3SegmentationConfig {
        image_width: args.width,
        image_height: args.height,
        min_side_length_canonical_img: args.min_side_length_canonical_img,
        min_marker_length_ratio_original_img_tau_i: args.min_marker_length_ratio_original_img,
    });
    let low_width = ((args.width as f32 * scale).round() as usize).max(1);
    let low_height = ((args.height as f32 * scale).round() as usize).max(1);
    let mut reader = input.open(args.sample_every)?;
    let mut raw = vec![0u8; frame_bytes];
    let mut src = luma_frame(args.width, args.height)?;
    let mut low = luma_frame(low_width, low_height)?;
    let mut low_mask = mask_frame(low_width, low_height)?;
    let mut pyramid =
        allocate_luma_area_pyramid(args.width, args.height, args.min_side_length_canonical_img)?;

    let dictionary = dictionary(args.dictionary);
    let config = ArucoDetectorConfig {
        dictionary: args.dictionary,
        max_correction_bits: dictionary.max_correction_bits,
        ..ArucoDetectorConfig::default()
    };
    let mut full_detector = ArucoDetector::new(config);
    let mut resizer = NearestResizer::new();
    let mut mask_prep = ArucoMaskPrep::new(config.mask);
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_width: args.low_min_size,
        min_height: args.low_min_size,
        ..config.quads
    });
    let mut decoder = QuadDetectionDecoder::new(dictionary, config.max_correction_bits);
    let mut one_quad = ArucoQuads::default();
    let mut decoded_one = ArucoDetections::default();
    let mut scaled_quads = ArucoQuads::default();
    let mut quad_levels = Vec::new();
    let mut pyramid_detections = ArucoDetections::default();
    let mut stats = PyramidStats::default();
    let mut frame_index = 0usize;
    let mut detections_writer = if let Some(path) = detections_csv {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = File::create(path)?;
        writeln!(file, "frame,id,rotation,hamming,x0,y0,x1,y1,x2,y2,x3,y3")?;
        Some(file)
    } else {
        None
    };

    loop {
        match reader.read_exact(&mut raw) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        frame_index = frame_index.saturating_add(1);
        copy_gray_to_frame(&raw, &mut src)?;

        let full_start = Instant::now();
        let full = full_detector.apply_with_report(src.as_frame())?;
        let full_elapsed = full_start.elapsed();
        stats.full_total.push(full_elapsed);
        stats.full_detections.push(full.detections.items.len());
        stats.full_candidates.push(
            full.report
                .stage(eidos_detectors::DetectorStage::CandidateSource)
                .map(|stage| stage.output_count)
                .unwrap_or(0),
        );

        let total_start = Instant::now();
        let stage = Instant::now();
        build_luma_area_pyramid(&mut resizer, &src, &mut pyramid)?;
        stats.pyramid_build.push(stage.elapsed());

        let stage = Instant::now();
        resizer.apply(ResizeArgs {
            src: src.as_frame(),
            dst: low.as_frame_mut(),
            interpolation: args.interpolation,
        })?;
        stats.downscale.push(stage.elapsed());

        let stage = Instant::now();
        mask_prep.apply(ArucoMaskPrepArgs {
            src: low.as_frame(),
            dst: &mut low_mask,
        })?;
        stats.low_threshold.push(stage.elapsed());

        let stage = Instant::now();
        let (low_quads, _) = quad_finder.apply(CandidateQuadFinderArgs { mask: &low_mask })?;
        let low_quad_count = low_quads.items.len();
        stats.low_candidates_count.push(low_quad_count);
        stats.low_candidates.push(stage.elapsed());

        let stage = Instant::now();
        scaled_quads.items.clear();
        scaled_quads.items.reserve(low_quads.items.len());
        quad_levels.clear();
        quad_levels.reserve(low_quads.items.len());
        for quad in &low_quads.items {
            let level = best_decode_level(
                pyramid
                    .iter()
                    .map(|frame| frame.as_frame().descriptor().width as usize),
                low_width,
                quad_manhattan_perimeter(quad),
                args.min_side_length_canonical_img.saturating_mul(4),
            );
            let level_frame = &pyramid[level];
            let level_descriptor = level_frame.as_frame().descriptor();
            let mut scaled = *quad;
            for corner in &mut scaled.corners {
                corner.x = scale_coord_between_levels(
                    corner.x,
                    level_descriptor.width as usize,
                    low_width,
                );
                corner.y = scale_coord_between_levels(
                    corner.y,
                    level_descriptor.height as usize,
                    low_height,
                );
            }
            scaled_quads.items.push(scaled);
            quad_levels.push(level);
        }
        stats.scale_candidates.push(stage.elapsed());

        let stage = Instant::now();
        pyramid_detections.items.clear();
        pyramid_detections.items.reserve(scaled_quads.items.len());
        for (base_quad, best_level) in low_quads.items.iter().zip(quad_levels.iter().copied()) {
            let level_range: Box<dyn Iterator<Item = usize>> = match args.decode_levels {
                DecodeLevels::Best => Box::new(std::iter::once(best_level)),
                DecodeLevels::All => Box::new(0..pyramid.len()),
            };
            for level in level_range {
                let level_frame = &pyramid[level];
                let level_descriptor = level_frame.as_frame().descriptor();
                let mut scaled = *base_quad;
                for corner in &mut scaled.corners {
                    corner.x = scale_coord_between_levels(
                        corner.x,
                        level_descriptor.width as usize,
                        low_width,
                    );
                    corner.y = scale_coord_between_levels(
                        corner.y,
                        level_descriptor.height as usize,
                        low_height,
                    );
                }

                one_quad.items.clear();
                one_quad.items.push(scaled);
                if decoder
                    .apply_into(
                        DecodeQuadsArgs {
                            frame: level_frame.as_frame(),
                            quads: &one_quad,
                        },
                        &mut decoded_one,
                    )
                    .is_ok()
                {
                    for detection in &decoded_one.items {
                        let mut full = *detection;
                        for corner in &mut full.quad.corners {
                            corner.x = scale_coord_between_levels(
                                corner.x,
                                args.width,
                                level_descriptor.width as usize,
                            );
                            corner.y = scale_coord_between_levels(
                                corner.y,
                                args.height,
                                level_descriptor.height as usize,
                            );
                        }
                        pyramid_detections.items.push(full);
                    }
                }
            }
        }
        pyramid_detections.dedup_by_id_center(12.0);
        pyramid_detections.dedup_spatial(SpatialMergeConfig {
            center_dist_px: 16.0,
            min_area_ratio: 0.35,
            max_corner_dist_px: 28.0,
        });
        stats.full_decode.push(stage.elapsed());
        stats
            .pyramid_detections
            .push(pyramid_detections.items.len());
        if let Some(writer) = detections_writer.as_mut() {
            for detection in &pyramid_detections.items {
                writeln!(
                    writer,
                    "{},{},{},{},{},{},{},{},{},{},{},{}",
                    frame_index,
                    detection.id,
                    detection.rotation,
                    detection.hamming_distance,
                    detection.quad.corners[0].x,
                    detection.quad.corners[0].y,
                    detection.quad.corners[1].x,
                    detection.quad.corners[1].y,
                    detection.quad.corners[2].x,
                    detection.quad.corners[2].y,
                    detection.quad.corners[3].x,
                    detection.quad.corners[3].y
                )?;
            }
        }
        stats.pyramid_total.push(total_start.elapsed());
        stats.frames = stats.frames.saturating_add(1);

        if args.max_frames.is_some_and(|max| frame_index >= max) {
            break;
        }
    }

    let report = render_report(&input, args, low_width, low_height, &stats);
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, report)?;
    } else {
        print!("{report}");
    }
    Ok(())
}

fn render_report(
    input: &Input,
    args: Args,
    low_width: usize,
    low_height: usize,
    stats: &PyramidStats,
) -> String {
    let mut out = String::new();
    out.push_str("# ArUco3-Style Pyramid Candidate Pipeline Metrics\n\n");
    out.push_str("- algorithm: `aruco3_tau_i_segmentation_candidates`\n");
    out.push_str(
        "- note: low-resolution adaptive threshold and quad candidates are scaled back to the original frame for decode; this bench does not replace the default full-resolution detector.\n",
    );
    out.push_str(&format!("- source: `{}`\n", input.display_label()));
    out.push_str(&format!("- input_mode: `{}`\n", input.mode_label()));
    out.push_str(&format!("- backend_features: `{}`\n", backend_label()));
    out.push_str(&format!("- dictionary: `{:?}`\n", args.dictionary));
    out.push_str(&format!("- full_size: {}x{}\n", args.width, args.height));
    out.push_str(&format!(
        "- min_side_length_canonical_img: {}\n",
        args.min_side_length_canonical_img
    ));
    out.push_str(&format!(
        "- min_marker_length_ratio_original_img_tau_i: {:.6}\n",
        args.min_marker_length_ratio_original_img
    ));
    out.push_str(&format!(
        "- segmentation_scale: {:.6}\n",
        aruco3_segmentation_scale(Aruco3SegmentationConfig {
            image_width: args.width,
            image_height: args.height,
            min_side_length_canonical_img: args.min_side_length_canonical_img,
            min_marker_length_ratio_original_img_tau_i: args.min_marker_length_ratio_original_img,
        })
    ));
    out.push_str(&format!("- segmentation_size: {low_width}x{low_height}\n"));
    out.push_str(&format!("- interpolation: `{:?}`\n", args.interpolation));
    out.push_str(&format!("- decode_levels: `{:?}`\n", args.decode_levels));
    out.push_str(&format!("- low_min_size: {}\n", args.low_min_size));
    out.push_str(&format!("- frames: {}\n\n", stats.frames));
    out.push_str("| Stage | Avg | P50 | P95 | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: |\n");
    out.push_str(&stats.full_total.row("full_res_current_detector"));
    out.push_str(&stats.pyramid_build.row("pyramid_build"));
    out.push_str(&stats.downscale.row("pyramid_downscale"));
    out.push_str(&stats.low_threshold.row("low_res_adaptive_mean"));
    out.push_str(&stats.low_candidates.row("low_res_candidates"));
    out.push_str(&stats.scale_candidates.row("scale_candidates"));
    out.push_str(&stats.full_decode.row("pyramid_decode_scaled_quads"));
    out.push_str(&stats.pyramid_total.row("pyramid_total"));
    out.push_str("\n| Count | Min | Avg | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    out.push_str(&stats.full_candidates.row("full_res_candidate_quads"));
    out.push_str(&stats.full_detections.row("full_res_detections"));
    out.push_str(&stats.low_candidates_count.row("low_res_candidate_quads"));
    out.push_str(&stats.pyramid_detections.row("pyramid_detections"));
    out
}

impl StageStats {
    fn push(&mut self, duration: Duration) {
        self.values.push(duration.as_nanos());
    }

    fn row(&self, name: &str) -> String {
        let summary = DurationSummary::from_ns(&self.values);
        format!(
            "| {name} | {} | {} | {} | {} |\n",
            format_ns(summary.avg),
            format_ns(summary.p50),
            format_ns(summary.p95),
            format_ns(summary.max)
        )
    }
}

impl CountStats {
    fn push(&mut self, value: usize) {
        self.values.push(value);
    }

    fn row(&self, name: &str) -> String {
        if self.values.is_empty() {
            return format!("| {name} | 0 | 0.00 | 0 |\n");
        }
        let min = self.values.iter().copied().min().unwrap_or(0);
        let max = self.values.iter().copied().max().unwrap_or(0);
        let avg = self.values.iter().sum::<usize>() as f64 / self.values.len() as f64;
        format!("| {name} | {min} | {avg:.2} | {max} |\n")
    }
}

#[derive(Default)]
struct DurationSummary {
    avg: u128,
    p50: u128,
    p95: u128,
    max: u128,
}

impl DurationSummary {
    fn from_ns(values: &[u128]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let total = sorted.iter().sum::<u128>();
        Self {
            avg: total / sorted.len() as u128,
            p50: percentile(&sorted, 50),
            p95: percentile(&sorted, 95),
            max: *sorted.last().unwrap_or(&0),
        }
    }
}

fn percentile(sorted: &[u128], pct: usize) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() - 1) * pct).div_ceil(100);
    sorted[index.min(sorted.len() - 1)]
}

fn format_ns(ns: u128) -> String {
    if ns >= 1_000_000 {
        format!("{:.2} ms", ns as f64 / 1_000_000.0)
    } else if ns >= 1_000 {
        format!("{:.2} us", ns as f64 / 1_000.0)
    } else {
        format!("{ns} ns")
    }
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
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

fn best_decode_level<I>(
    level_widths: I,
    segmentation_width: usize,
    candidate_perimeter: usize,
    min_perimeter: usize,
) -> usize
where
    I: IntoIterator<Item = usize>,
{
    aruco3_best_decode_level_by_width(
        level_widths,
        segmentation_width,
        candidate_perimeter,
        min_perimeter,
    )
}

fn copy_gray_to_frame(raw: &[u8], frame: &mut LumaFrame) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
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
    let width = arg_value(&raw, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&raw, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let max_frames = arg_value(&raw, "--max-frames")
        .map(|value| value.parse::<usize>())
        .transpose()?;
    let sample_every = arg_value(&raw, "--sample-every")
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(1)
        .max(1);
    let dictionary_kind = parse_dictionary_kind(
        &arg_value(&raw, "--dictionary").unwrap_or_else(|| "aruco4x4_50".to_string()),
    )?;
    let min_side_length_canonical_img = arg_value(&raw, "--min-side-length-canonical-img")
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(32)
        .max(1);
    let min_marker_length_ratio_original_img =
        arg_value(&raw, "--min-marker-length-ratio-original-img")
            .or_else(|| arg_value(&raw, "--tau-i"))
            .map(|value| value.parse::<f32>())
            .transpose()?
            .unwrap_or(0.15)
            .max(0.0);
    let interpolation = match arg_value(&raw, "--pyramid-interpolation")
        .or_else(|| arg_value(&raw, "--segmentation-interpolation"))
        .unwrap_or_else(|| "linear".to_string())
        .as_str()
    {
        "area" => Interpolation::Area,
        "linear" => Interpolation::Linear,
        "nearest" => Interpolation::Nearest,
        value => {
            return Err(format!(
                "invalid segmentation interpolation `{value}`; expected `area`, `linear`, or `nearest`"
            )
            .into());
        }
    };
    let decode_levels = match arg_value(&raw, "--decode-levels")
        .unwrap_or_else(|| "best".to_string())
        .as_str()
    {
        "best" => DecodeLevels::Best,
        "all" => DecodeLevels::All,
        value => {
            return Err(
                format!("invalid --decode-levels `{value}`; expected `best` or `all`").into(),
            );
        }
    };
    let low_min_size = arg_value(&raw, "--low-min-size")
        .map(|value| value.parse::<u32>())
        .transpose()?
        .unwrap_or(2)
        .max(1);
    Ok((
        input,
        arg_value(&raw, "--out").map(PathBuf::from),
        arg_value(&raw, "--detections-csv").map(PathBuf::from),
        Args {
            width,
            height,
            max_frames,
            sample_every,
            dictionary: dictionary_kind,
            min_side_length_canonical_img,
            min_marker_length_ratio_original_img,
            interpolation,
            decode_levels,
            low_min_size,
        },
    ))
}

fn parse_dictionary_kind(
    value: &str,
) -> Result<eidos_aruco::ArucoDictionaryKind, Box<dyn std::error::Error>> {
    let normalized = value
        .chars()
        .filter(|ch| *ch != '_' && *ch != '-')
        .flat_map(char::to_lowercase)
        .collect::<String>();
    let kind = match normalized.as_str() {
        "aruco4x450" => eidos_aruco::ArucoDictionaryKind::Aruco4x4_50,
        "aruco4x4100" => eidos_aruco::ArucoDictionaryKind::Aruco4x4_100,
        "aruco4x4250" => eidos_aruco::ArucoDictionaryKind::Aruco4x4_250,
        "aruco4x41000" => eidos_aruco::ArucoDictionaryKind::Aruco4x4_1000,
        "apriltag16h5" => eidos_aruco::ArucoDictionaryKind::AprilTag16h5,
        "apriltag25h9" => eidos_aruco::ArucoDictionaryKind::AprilTag25h9,
        "apriltag36h10" => eidos_aruco::ArucoDictionaryKind::AprilTag36h10,
        "apriltag36h11" | "36h11" => eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
        _ => {
            return Err(format!("unsupported --dictionary `{value}`").into());
        }
    };
    Ok(kind)
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

fn backend_label() -> &'static str {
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
