use std::{
    fs,
    fs::File,
    io::Write,
    io::{BufReader, Read},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, DecodeQuadsArgs, QuadDetectionDecoder, dictionary,
};
use eidos_contour::ContourTraceAlgorithm;
use eidos_core::{
    ColorSpace, CvMetricsLevel, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution,
};
use eidos_detectors::aruco::{
    ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, CandidateQuadFinder,
    CandidateQuadFinderArgs,
};

#[derive(Default)]
struct Timings {
    frames: usize,
    mode: RunMode,
    wall_elapsed: Duration,
    mask: Samples,
    contour: Samples,
    contour_background: Samples,
    contour_label_setup: Samples,
    contour_raster_follow: Samples,
    filter: Samples,
    candidates_total: Samples,
    decode: Samples,
    total: Samples,
    mask_foreground: Counts,
    contours: Counts,
    contour_points: Counts,
    candidates: Counts,
    accepted: Counts,
    rejected: Counts,
    below_min_points: Counts,
    below_min_bounds: Counts,
    approximation_not_four: Counts,
    non_convex: Counts,
    degenerate_area: Counts,
    decode_rejected: Counts,
    decode_sampler_out_of_bounds: Counts,
    decode_correction_rejected: Counts,
    decode_empty_dictionary_rejected: Counts,
    decode_wrong_size_rejected: Counts,
    decode_output_capacity_bytes: Counts,
    decode_packed_marker_scratch_bytes: Counts,
    detections: Counts,
}

impl Timings {
    fn push_report(&mut self, report: FrameReport) {
        self.mask.push(report.mask);
        self.contour.push(report.contour);
        self.contour_background.push(report.contour_background);
        self.contour_label_setup.push(report.contour_label_setup);
        self.contour_raster_follow
            .push(report.contour_raster_follow);
        self.filter.push(report.filter);
        self.candidates_total.push(report.candidates_total);
        self.decode.push(report.decode);
        self.total.push(report.total);
        self.mask_foreground.push(report.mask_foreground);
        self.contours.push(report.contours);
        self.contour_points.push(report.contour_points);
        self.candidates.push(report.candidates);
        self.accepted.push(report.accepted);
        self.rejected.push(report.rejected);
        self.below_min_points.push(report.below_min_points);
        self.below_min_bounds.push(report.below_min_bounds);
        self.approximation_not_four
            .push(report.approximation_not_four);
        self.non_convex.push(report.non_convex);
        self.degenerate_area.push(report.degenerate_area);
        self.decode_rejected.push(report.decode_rejected);
        self.decode_sampler_out_of_bounds
            .push(report.decode_sampler_out_of_bounds);
        self.decode_correction_rejected
            .push(report.decode_correction_rejected);
        self.decode_empty_dictionary_rejected
            .push(report.decode_empty_dictionary_rejected);
        self.decode_wrong_size_rejected
            .push(report.decode_wrong_size_rejected);
        self.decode_output_capacity_bytes
            .push(report.decode_output_capacity_bytes);
        self.decode_packed_marker_scratch_bytes
            .push(report.decode_packed_marker_scratch_bytes);
        self.detections.push(report.detections);
        self.frames += 1;
    }
}

#[derive(Default)]
struct Samples {
    values: Vec<u128>,
}

#[derive(Default)]
struct Counts {
    values: Vec<usize>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let raw_gray = arg_value(&args, "--raw-gray")
        .map(PathBuf::from)
        .ok_or("--raw-gray is required")?;
    let width = arg_value(&args, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&args, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let max_frames = arg_value(&args, "--max-frames")
        .map(|v| v.parse::<usize>())
        .transpose()?;
    let out = arg_value(&args, "--out").map(PathBuf::from);
    let mask_raw_out = arg_value(&args, "--mask-raw-out").map(PathBuf::from);
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut config = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::AprilTag36h11,
        max_correction_bits: dictionary.max_correction_bits,
        ..ArucoDetectorConfig::default()
    };
    let contour_algorithm = arg_value(&args, "--contour-algorithm")
        .map(|value| parse_contour_algorithm(&value))
        .transpose()?
        .unwrap_or(config.quads.contour_algorithm);
    config.quads.contour_algorithm = contour_algorithm;
    let wall_start = Instant::now();
    let mut stats = run_sequential(
        &raw_gray,
        width,
        height,
        max_frames,
        config,
        dictionary,
        mask_raw_out,
    )?;
    stats.wall_elapsed = wall_start.elapsed();
    stats.mode = RunMode::Sequential;

    let report = render(&raw_gray, width, height, contour_algorithm, &stats);
    if let Some(out) = out {
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(out, report)?;
    } else {
        print!("{report}");
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum RunMode {
    #[default]
    Sequential,
}

struct DetectorWorker {
    frame: LumaFrame,
    mask: MaskFrame,
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    detections: ArucoDetections,
}

#[derive(Default)]
struct FrameReport {
    mask: Duration,
    contour: Duration,
    contour_background: Duration,
    contour_label_setup: Duration,
    contour_raster_follow: Duration,
    filter: Duration,
    candidates_total: Duration,
    decode: Duration,
    total: Duration,
    mask_foreground: usize,
    contours: usize,
    contour_points: usize,
    candidates: usize,
    accepted: usize,
    rejected: usize,
    below_min_points: usize,
    below_min_bounds: usize,
    approximation_not_four: usize,
    non_convex: usize,
    degenerate_area: usize,
    decode_rejected: usize,
    decode_sampler_out_of_bounds: usize,
    decode_correction_rejected: usize,
    decode_empty_dictionary_rejected: usize,
    decode_wrong_size_rejected: usize,
    decode_output_capacity_bytes: usize,
    decode_packed_marker_scratch_bytes: usize,
    detections: usize,
}

impl DetectorWorker {
    fn new(
        width: usize,
        height: usize,
        config: ArucoDetectorConfig,
        dictionary: &'static eidos_aruco::ArucoDictionary,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut quad_finder = CandidateQuadFinder::new(config.quads);
        quad_finder.set_contour_metrics_level(CvMetricsLevel::Detailed);
        Ok(Self {
            frame: luma_frame(width, height)?,
            mask: mask_frame(width, height)?,
            mask_prep: ArucoMaskPrep::new(config.mask),
            quad_finder,
            decoder: QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits),
            detections: ArucoDetections::default(),
        })
    }

    fn process(&mut self, raw: &[u8]) -> Result<FrameReport, Box<dyn std::error::Error>> {
        copy_gray_to_frame(raw, &mut self.frame)?;
        let total_start = Instant::now();

        let start = Instant::now();
        self.mask_prep.apply(ArucoMaskPrepArgs {
            src: self.frame.as_frame(),
            dst: &mut self.mask,
        })?;
        let mask = start.elapsed();
        let mask_foreground = count_mask_foreground(&self.mask)?;

        let start = Instant::now();
        let (quads_ref, report) = self
            .quad_finder
            .apply(CandidateQuadFinderArgs { mask: &self.mask })?;
        let candidates_total = start.elapsed();
        let candidates = quads_ref.items.len();

        let start = Instant::now();
        self.decoder.apply_into(
            DecodeQuadsArgs {
                frame: self.frame.as_frame(),
                quads: quads_ref,
            },
            &mut self.detections,
        )?;
        let decode = start.elapsed();
        let decode_report = self.decoder.last_report();
        Ok(FrameReport {
            mask,
            contour: report.contour_elapsed,
            contour_background: report.contour_background_elapsed,
            contour_label_setup: report.contour_label_setup_elapsed,
            contour_raster_follow: report.contour_raster_follow_elapsed,
            filter: report.filter_elapsed,
            candidates_total,
            decode,
            total: total_start.elapsed(),
            mask_foreground,
            contours: report.contour_count,
            contour_points: report.contour_point_count,
            candidates,
            accepted: report.accepted_count,
            rejected: report.rejected_count,
            below_min_points: report.below_min_points_count,
            below_min_bounds: report.below_min_bounds_count,
            approximation_not_four: report.approximation_not_four_count,
            non_convex: report.non_convex_count,
            degenerate_area: report.degenerate_area_count,
            decode_rejected: decode_report.rejected_count,
            decode_sampler_out_of_bounds: decode_report.sampler_out_of_bounds_count,
            decode_correction_rejected: decode_report.correction_reject_count,
            decode_empty_dictionary_rejected: decode_report.empty_dictionary_reject_count,
            decode_wrong_size_rejected: decode_report.wrong_size_reject_count,
            decode_output_capacity_bytes: decode_report.output_capacity_bytes,
            decode_packed_marker_scratch_bytes: decode_report.packed_marker_scratch_bytes,
            detections: self.detections.items.len(),
        })
    }
}

fn run_sequential(
    raw_gray: &Path,
    width: usize,
    height: usize,
    max_frames: Option<usize>,
    config: ArucoDetectorConfig,
    dictionary: &'static eidos_aruco::ArucoDictionary,
    mask_raw_out: Option<PathBuf>,
) -> Result<Timings, Box<dyn std::error::Error>> {
    let frame_bytes = width.saturating_mul(height);
    let mut reader = BufReader::new(fs::File::open(raw_gray)?);
    let mut raw = vec![0u8; frame_bytes];
    let mut worker = DetectorWorker::new(width, height, config, dictionary)?;
    let mut stats = Timings::default();
    let mut mask_writer = match mask_raw_out {
        Some(path) => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            Some(File::create(path)?)
        }
        None => None,
    };

    loop {
        match reader.read_exact(&mut raw) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        let report = worker.process(&raw)?;
        if let Some(writer) = mask_writer.as_mut() {
            write_mask_frame(writer, &worker.mask)?;
        }
        stats.push_report(report);
        if max_frames.is_some_and(|max| stats.frames >= max) {
            break;
        }
    }
    Ok(stats)
}

fn render(
    input: &Path,
    width: usize,
    height: usize,
    contour_algorithm: ContourTraceAlgorithm,
    stats: &Timings,
) -> String {
    let mut out = String::new();
    out.push_str("# ArUco Stage Breakdown\n\n");
    out.push_str(&format!("- source: `{}`\n", input.display()));
    out.push_str("- dictionary: `AprilTag36h11`\n");
    out.push_str(&format!("- backend_features: `{}`\n", backend_features()));
    out.push_str(&format!("- contour_algorithm: `{contour_algorithm:?}`\n"));
    out.push_str(&format!("- run_mode: `{:?}`\n", stats.mode));
    out.push_str(&format!(
        "- wall_elapsed: `{}`\n",
        format_ns(stats.wall_elapsed.as_nanos())
    ));
    if stats.frames != 0 {
        out.push_str(&format!(
            "- wall_time_per_frame: `{}`\n",
            format_ns(stats.wall_elapsed.as_nanos() / stats.frames as u128)
        ));
    }
    out.push_str(&format!("- size: {}x{}\n", width, height));
    out.push_str(&format!("- frames: {}\n\n", stats.frames));
    out.push_str("| Stage | Avg | P50 | P95 | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: |\n");
    out.push_str(&stats.mask.row("mask_prep_adaptive_mean_invert"));
    out.push_str(&stats.contour.row("contour_trace"));
    out.push_str(&stats.contour_background.row("contour_background_mark"));
    out.push_str(&stats.contour_label_setup.row("contour_label_setup"));
    out.push_str(
        &stats
            .contour_raster_follow
            .row("contour_raster_scan_border_follow"),
    );
    out.push_str(&stats.filter.row("candidate_filter_approx_poly"));
    out.push_str(&stats.candidates_total.row("candidate_source_total"));
    out.push_str(&stats.decode.row("decode_all_candidates"));
    out.push_str(&stats.total.row("detector_total"));
    out.push_str("\n| Count | Min | Avg | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    out.push_str(&stats.contours.row("contours"));
    out.push_str(&stats.contour_points.row("contour_points"));
    out.push_str(&stats.candidates.row("candidate_quads"));
    out.push_str(&stats.accepted.row("accepted_quads"));
    out.push_str(&stats.rejected.row("rejected_contours"));
    out.push_str(&stats.below_min_points.row("reject_below_min_points"));
    out.push_str(&stats.below_min_bounds.row("reject_below_min_bounds"));
    out.push_str(
        &stats
            .approximation_not_four
            .row("reject_approximation_not_four"),
    );
    out.push_str(&stats.non_convex.row("reject_non_convex"));
    out.push_str(&stats.degenerate_area.row("reject_degenerate_area"));
    out.push_str(&stats.decode_rejected.row("decode_rejected"));
    out.push_str(
        &stats
            .decode_sampler_out_of_bounds
            .row("decode_sampler_out_of_bounds"),
    );
    out.push_str(
        &stats
            .decode_correction_rejected
            .row("decode_reject_too_many_corrections"),
    );
    out.push_str(
        &stats
            .decode_empty_dictionary_rejected
            .row("decode_reject_empty_dictionary"),
    );
    out.push_str(
        &stats
            .decode_wrong_size_rejected
            .row("decode_reject_wrong_size"),
    );
    out.push_str(
        &stats
            .decode_output_capacity_bytes
            .row("decode_output_capacity_bytes"),
    );
    out.push_str(
        &stats
            .decode_packed_marker_scratch_bytes
            .row("decode_packed_marker_scratch_bytes"),
    );
    out.push_str(&stats.mask_foreground.row("mask_foreground_pixels"));
    out.push_str(&stats.detections.row("detections"));
    out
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

impl Samples {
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

impl Counts {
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

fn copy_gray_to_frame(raw: &[u8], frame: &mut LumaFrame) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
}

fn count_mask_foreground(mask: &MaskFrame) -> Result<usize, Box<dyn std::error::Error>> {
    let descriptor = mask.as_frame().descriptor();
    let width = descriptor.width as usize;
    let rows = mask.as_frame().visible_rows(0)?;
    let mut count = 0usize;
    for y in 0..descriptor.height as usize {
        let row = rows.row(y).ok_or("mask row missing")?;
        count = count.saturating_add(
            row.data()[..width]
                .iter()
                .filter(|&&value| value != 0)
                .count(),
        );
    }
    Ok(count)
}

fn write_mask_frame(writer: &mut File, mask: &MaskFrame) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = mask.as_frame().descriptor();
    let width = descriptor.width as usize;
    let rows = mask.as_frame().visible_rows(0)?;
    for y in 0..descriptor.height as usize {
        let row = rows.row(y).ok_or("mask row missing")?;
        writer.write_all(&row.data()[..width])?;
    }
    Ok(())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

fn parse_contour_algorithm(value: &str) -> Result<ContourTraceAlgorithm, String> {
    match value {
        "suzuki_abe_external" | "SuzukiAbeExternalBorderFollowing" => {
            Ok(ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing)
        }
        "suzuki_abe_ccomp" | "SuzukiAbeCcompBorderFollowing" => {
            Ok(ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing)
        }
        "link_runs_external" | "LinkRunsExternalBoundary" => {
            Ok(ContourTraceAlgorithm::LinkRunsExternalBoundary)
        }
        "connected_component_boundary" | "ConnectedComponentBoundary" => {
            Ok(ContourTraceAlgorithm::ConnectedComponentBoundary)
        }
        other => Err(format!("unknown contour algorithm `{other}`")),
    }
}
