use std::{
    fs,
    fs::File,
    io::Write,
    io::{BufReader, Read},
    path::PathBuf,
    time::{Duration, Instant},
};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, DecodeQuadsArgs, QuadDetectionDecoder, dictionary,
};
use eidos_core::{
    ColorSpace, CvMetricsLevel, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution,
};
use eidos_contour::ContourTraceAlgorithm;
use eidos_detectors::aruco::{
    ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, CandidateQuadFinder,
    CandidateQuadFinderArgs,
};

#[derive(Default)]
struct Timings {
    frames: usize,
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
    let mut config = ArucoDetectorConfig::default();
    config.dictionary = ArucoDictionaryKind::AprilTag36h11;
    config.max_correction_bits = dictionary.max_correction_bits;
    let contour_algorithm = arg_value(&args, "--contour-algorithm")
        .map(|value| parse_contour_algorithm(&value))
        .transpose()?
        .unwrap_or(config.quads.contour_algorithm);
    config.quads.contour_algorithm = contour_algorithm;
    let mut mask_prep = ArucoMaskPrep::new(config.mask);
    let mut quad_finder = CandidateQuadFinder::new(config.quads);
    quad_finder.set_contour_metrics_level(CvMetricsLevel::Detailed);
    let mut decoder = QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);

    let mut reader = BufReader::new(fs::File::open(&raw_gray)?);
    let mut raw = vec![0u8; width.saturating_mul(height)];
    let mut frame = luma_frame(width, height)?;
    let mut mask = mask_frame(width, height)?;
    let mut detections = ArucoDetections::default();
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
        copy_gray_to_frame(&raw, &mut frame)?;
        let total_start = Instant::now();

        let start = Instant::now();
        mask_prep.apply(ArucoMaskPrepArgs {
            src: frame.as_frame(),
            dst: &mut mask,
        })?;
        stats.mask.push(start.elapsed());
        stats.mask_foreground.push(count_mask_foreground(&mask)?);
        if let Some(writer) = mask_writer.as_mut() {
            write_mask_frame(writer, &mask)?;
        }

        let start = Instant::now();
        let (quads_ref, report) = quad_finder.apply(CandidateQuadFinderArgs { mask: &mask })?;
        stats.candidates_total.push(start.elapsed());
        stats.contour.push(report.contour_elapsed);
        stats
            .contour_background
            .push(report.contour_background_elapsed);
        stats
            .contour_label_setup
            .push(report.contour_label_setup_elapsed);
        stats
            .contour_raster_follow
            .push(report.contour_raster_follow_elapsed);
        stats.filter.push(report.filter_elapsed);
        stats.contours.push(report.contour_count);
        stats.contour_points.push(report.contour_point_count);
        stats.candidates.push(quads_ref.items.len());
        stats.accepted.push(report.accepted_count);
        stats.rejected.push(report.rejected_count);
        stats.below_min_points.push(report.below_min_points_count);
        stats.below_min_bounds.push(report.below_min_bounds_count);
        stats
            .approximation_not_four
            .push(report.approximation_not_four_count);
        stats.non_convex.push(report.non_convex_count);
        stats.degenerate_area.push(report.degenerate_area_count);

        let start = Instant::now();
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: frame.as_frame(),
                quads: quads_ref,
            },
            &mut detections,
        )?;
        let decode_report = decoder.last_report();
        stats.decode.push(start.elapsed());
        stats.decode_rejected.push(decode_report.rejected_count);
        stats
            .decode_sampler_out_of_bounds
            .push(decode_report.sampler_out_of_bounds_count);
        stats
            .decode_correction_rejected
            .push(decode_report.correction_reject_count);
        stats
            .decode_empty_dictionary_rejected
            .push(decode_report.empty_dictionary_reject_count);
        stats
            .decode_wrong_size_rejected
            .push(decode_report.wrong_size_reject_count);
        stats
            .decode_output_capacity_bytes
            .push(decode_report.output_capacity_bytes);
        stats
            .decode_packed_marker_scratch_bytes
            .push(decode_report.packed_marker_scratch_bytes);
        stats.detections.push(detections.items.len());
        stats.total.push(total_start.elapsed());
        stats.frames += 1;

        if max_frames.is_some_and(|max| stats.frames >= max) {
            break;
        }
    }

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

fn render(
    input: &PathBuf,
    width: usize,
    height: usize,
    contour_algorithm: ContourTraceAlgorithm,
    stats: &Timings,
) -> String {
    let mut out = String::new();
    out.push_str("# ArUco Stage Breakdown\n\n");
    out.push_str(&format!("- source: `{}`\n", input.display()));
    out.push_str("- dictionary: `AprilTag36h11`\n");
    out.push_str("- backend_features: `neon`\n");
    out.push_str(&format!("- contour_algorithm: `{contour_algorithm:?}`\n"));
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
