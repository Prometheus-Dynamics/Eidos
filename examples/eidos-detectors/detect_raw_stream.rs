#![allow(clippy::print_stdout, clippy::print_stderr)]

#[path = "loaded_call_pmu.rs"]
mod loaded_call_pmu;

use eidos::aruco::{
    ArucoDictionaryKind, FamilyGridDiscrimination, FamilyGridDiscriminator,
    FamilyGridDiscriminatorArgs, LiveFastedgeDetector, LiveFastedgeTiming, dictionary,
};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use image::{Rgb, RgbImage};
use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::Arc,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    eidos_fastedge_env::install_live_fastedge_env_defaults();
    #[cfg(feature = "rayon")]
    {
        let threads = env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(2)
            .max(1);
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .use_current_thread()
            .build_global()?;
    }

    fs::create_dir_all(&args.output_dir)?;
    let mut loaded_call_pmu = env::var_os("EIDOS_LOADED_CALL_PMU_CSV")
        .map(|path| loaded_call_pmu::LoadedCallPmu::open(std::path::Path::new(&path)))
        .transpose()
        .map_err(io::Error::other)?;
    let mut timing_csv = BufWriter::new(File::create(args.output_dir.join("frame_timings.csv"))?);
    let mut work_shape_csv = BufWriter::new(File::create(args.output_dir.join("work_shape.csv"))?);
    let mut detections_csv = BufWriter::new(File::create(args.output_dir.join("detections.csv"))?);
    let mut family_grid_csv = args
        .family_grid_report
        .then(|| File::create(args.output_dir.join("family_grid.csv")).map(BufWriter::new))
        .transpose()?;
    let mut stage_videos = args
        .stage_video_dir
        .as_ref()
        .map(|dir| StageVideoWriters::open(dir, args.width, args.height, &args.stage_video_fps))
        .transpose()?;
    writeln!(
        timing_csv,
        "frame,detections,wall_us,internal_total_us,source_setup_us,mask_prep_us,mask_cell_stats_us,mask_grid_build_us,emit_trace_cc_runs_us,trace_publish_us,trace_publish_top_us,trace_publish_bottom_us,trace_publish_top_select_us,trace_publish_bottom_select_us,trace_publish_top_row_emit_us,trace_publish_bottom_row_emit_us,trace_publish_top_row_label_us,trace_publish_bottom_row_label_us,trace_join_us,trace_relabel_us,roi_quads_us,append_hull_dp_quads_us,append_boundary_extrema_quads_us,predecode_edge_refine_us,decode_post_us,decode_base_us,decode_base_primary_us,decode_base_extra_select_us,decode_base_extra_us,decode_base_extra_publish_us,failed_local_filter_build_us,failed_local_split_build_us,failed_local_decode_us,final_postprocess_us"
    )?;
    writeln!(
        work_shape_csv,
        "frame,detections,frame_pixels,mask_pixels,cc_run_count,cc_label_count,trace_candidate_root_count,trace_touched_root_count,trace_pre_filter_run_count,trace_post_filter_run_count,trace_label_new_count,trace_label_union_count,trace_label_find_count,trace_label_root_canonical_hit_count,trace_label_root_full_walk_count,trace_label_previous_scan_count,trace_label_overlap_count,trace_label_event_run_count,trace_label_event_union_count,trace_roi_count,roi_quad_count_before_dedup,roi_quad_count_after_dedup,variant_source_quad_count,decode_base_inputs,failed_local_source_quad_count,failed_local_variant_quad_count"
    )?;
    writeln!(
        detections_csv,
        "frame,detection_index,id,rotation,hamming,x0,y0,x1,y1,x2,y2,x3,y3"
    )?;
    if let Some(writer) = family_grid_csv.as_mut() {
        writeln!(
            writer,
            "frame,detection_index,outcome,configured_error,configured_within_cell_error,configured_contrast,alternative_dictionary,alternative_size,alternative_id,alternative_rotation,alternative_error,alternative_within_cell_error,alternative_contrast,larger_dictionary,larger_size,larger_id,larger_rotation,larger_hamming,larger_threshold,larger_error,larger_within_cell_error,larger_contrast,configured_minus_larger_error,configured_minus_larger_within_cell_error,larger_ambiguous,larger_initial_thresholds_pass"
        )?;
    }

    let frame_bytes = args
        .width
        .checked_mul(args.height)
        .ok_or("frame dimensions overflowed")?;
    let mut frame = vec![0u8; frame_bytes];
    let mut input: Box<dyn Read> = if let Some(path) = args.input.as_ref() {
        Box::new(BufReader::new(File::open(path)?))
    } else {
        Box::new(io::stdin().lock())
    };
    let mut detector =
        LiveFastedgeDetector::new_current_reviewed(args.width, args.height, args.dictionary)?;
    let family_discriminator = args
        .family_grid_report
        .then(|| {
            let alternatives = all_dictionaries()
                .into_iter()
                .filter(|kind| *kind != args.dictionary)
                .map(dictionary)
                .collect::<Vec<_>>();
            FamilyGridDiscriminator::new(dictionary(args.dictionary), &alternatives)
                .map_err(|error| io::Error::other(format!("family discriminator: {error:?}")))
        })
        .transpose()?;
    let mut frame_index = 0usize;
    let mut total_detections = 0usize;

    loop {
        if !read_frame(&mut input, &mut frame)? {
            break;
        }
        let loaded_frame = Arc::<[u8]>::from(frame);
        let detector_frame = Arc::clone(&loaded_frame);
        if let Some(pmu) = loaded_call_pmu.as_mut() {
            pmu.start().map_err(io::Error::other)?;
        }
        let wall_start = Instant::now();
        let output = detector.detect_luma_arc(detector_frame)?;
        let wall = wall_start.elapsed();
        if let Some(pmu) = loaded_call_pmu.as_mut() {
            pmu.finish(&frame_index.to_string())
                .map_err(io::Error::other)?;
        }
        let timing = output.timing;
        let detection_count = output.detections.items.len();
        total_detections = total_detections.saturating_add(detection_count);

        if let Some(videos) = stage_videos.as_mut() {
            videos.write_frame(
                loaded_frame.as_ref(),
                output.cc_runs,
                output.components.parent,
                output.rois,
                output.quads,
                output.detections,
            )?;
        }

        write_timing_row(&mut timing_csv, frame_index, detection_count, wall, timing)?;
        write_work_shape_row(&mut work_shape_csv, frame_index, detection_count, timing)?;
        for (detection_index, detection) in output.detections.items.iter().enumerate() {
            let corners = detection.quad.corners;
            writeln!(
                detections_csv,
                "{frame_index},{detection_index},{},{},{},{},{},{},{},{},{},{},{}",
                detection.id,
                detection.rotation,
                detection.hamming_distance,
                corners[0].x,
                corners[0].y,
                corners[1].x,
                corners[1].y,
                corners[2].x,
                corners[2].y,
                corners[3].x,
                corners[3].y,
            )?;
            if let (Some(discriminator), Some(writer)) =
                (family_discriminator.as_ref(), family_grid_csv.as_mut())
            {
                let result = discriminator
                    .discriminate(FamilyGridDiscriminatorArgs {
                        data: loaded_frame.as_ref(),
                        width: args.width,
                        height: args.height,
                        quad: detection.quad,
                        configured_id: detection.id,
                        configured_rotation: detection.rotation,
                    })
                    .map_err(|error| {
                        io::Error::other(format!("family discriminator: {error:?}"))
                    })?;
                let witness = discriminator
                    .larger_lattice_witness(FamilyGridDiscriminatorArgs {
                        data: loaded_frame.as_ref(),
                        width: args.width,
                        height: args.height,
                        quad: detection.quad,
                        configured_id: detection.id,
                        configured_rotation: detection.rotation,
                    })
                    .map_err(|error| {
                        io::Error::other(format!("family discriminator: {error:?}"))
                    })?;
                write_family_grid_row(writer, frame_index, detection_index, result, witness)?;
            }
        }
        frame_index = frame_index.saturating_add(1);
        if args.max_frames.is_some_and(|max| frame_index >= max) {
            break;
        }
        frame = vec![0u8; frame_bytes];
    }
    timing_csv.flush()?;
    work_shape_csv.flush()?;
    detections_csv.flush()?;
    if let Some(writer) = family_grid_csv.as_mut() {
        writer.flush()?;
    }
    if let Some(pmu) = loaded_call_pmu.as_mut() {
        pmu.flush().map_err(io::Error::other)?;
    }
    if let Some(videos) = stage_videos {
        videos.finish()?;
    }
    fs::write(
        args.output_dir.join("run_summary.txt"),
        format!(
            "frames={frame_index}\ntotal_detections={total_detections}\nwidth={}\nheight={}\ndictionary={}\n",
            args.width,
            args.height,
            dictionary_name(args.dictionary),
        ),
    )?;
    println!("frames={frame_index} total_detections={total_detections}");
    Ok(())
}

fn write_work_shape_row(
    writer: &mut impl Write,
    frame: usize,
    detections: usize,
    timing: LiveFastedgeTiming,
) -> io::Result<()> {
    writeln!(
        writer,
        "{frame},{detections},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        timing.frame_pixels,
        timing.mask_pixels,
        timing.cc_run_count,
        timing.cc_label_count,
        timing.trace_candidate_root_count,
        timing.trace_touched_root_count,
        timing.trace_pre_filter_run_count,
        timing.trace_post_filter_run_count,
        timing.trace_label_new_count,
        timing.trace_label_union_count,
        timing.trace_label_find_count,
        timing.trace_label_root_canonical_hit_count,
        timing.trace_label_root_full_walk_count,
        timing.trace_label_previous_scan_count,
        timing.trace_label_overlap_count,
        timing.trace_label_event_run_count,
        timing.trace_label_event_union_count,
        timing.trace_roi_count,
        timing.roi_quad_count_before_dedup,
        timing.roi_quad_count_after_dedup,
        timing.variant_source_quad_count,
        timing.decode_base_stats.input_count(),
        timing.failed_local_source_quad_count,
        timing.failed_local_variant_quad_count,
    )
}

fn read_frame(reader: &mut impl Read, frame: &mut [u8]) -> io::Result<bool> {
    let mut filled = 0usize;
    while filled < frame.len() {
        match reader.read(&mut frame[filled..])? {
            0 if filled == 0 => return Ok(false),
            0 => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "partial grayscale frame at end of stream",
                ));
            }
            read => filled += read,
        }
    }
    Ok(true)
}

fn write_timing_row(
    writer: &mut impl Write,
    frame: usize,
    detections: usize,
    wall: Duration,
    timing: LiveFastedgeTiming,
) -> io::Result<()> {
    let us = |duration: Duration| duration.as_secs_f64() * 1_000_000.0;
    writeln!(
        writer,
        "{frame},{detections},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        us(wall),
        us(timing.total),
        us(timing.source_setup),
        us(timing.mask_prep),
        us(timing.mask_cell_stats),
        us(timing.mask_grid_build),
        us(timing.emit_trace_cc_runs),
        us(timing.trace_publish),
        us(timing.trace_publish_top),
        us(timing.trace_publish_bottom),
        us(timing.trace_publish_top_select),
        us(timing.trace_publish_bottom_select),
        us(timing.trace_publish_top_row_emit),
        us(timing.trace_publish_bottom_row_emit),
        us(timing.trace_publish_top_row_label),
        us(timing.trace_publish_bottom_row_label),
        us(timing.trace_join),
        us(timing.trace_relabel),
        us(timing.roi_quads),
        us(timing.append_hull_dp_quads),
        us(timing.append_boundary_extrema_quads),
        us(timing.predecode_edge_refine),
        us(timing.decode_post),
        us(timing.decode_base),
        us(timing.decode_base_primary),
        us(timing.decode_base_extra_select),
        us(timing.decode_base_extra),
        us(timing.decode_base_extra_publish),
        us(timing.failed_local_filter_build),
        us(timing.failed_local_split_build),
        us(timing.failed_local_decode),
        us(timing.final_postprocess),
    )
}

struct Args {
    width: usize,
    height: usize,
    output_dir: PathBuf,
    dictionary: ArucoDictionaryKind,
    max_frames: Option<usize>,
    input: Option<PathBuf>,
    family_grid_report: bool,
    stage_video_dir: Option<PathBuf>,
    stage_video_fps: String,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let raw = env::args().skip(1).collect::<Vec<_>>();
        Ok(Self {
            width: value(&raw, "--width")
                .ok_or("--width is required")?
                .parse()?,
            height: value(&raw, "--height")
                .ok_or("--height is required")?
                .parse()?,
            output_dir: PathBuf::from(
                value(&raw, "--output-dir").ok_or("--output-dir is required")?,
            ),
            dictionary: parse_dictionary(
                &value(&raw, "--dictionary").ok_or("--dictionary is required")?,
            )?,
            max_frames: value(&raw, "--max-frames")
                .map(|item| item.parse())
                .transpose()?,
            input: value(&raw, "--input").map(PathBuf::from),
            family_grid_report: raw.iter().any(|item| item == "--family-grid-report"),
            stage_video_dir: value(&raw, "--stage-video-dir").map(PathBuf::from),
            stage_video_fps: value(&raw, "--stage-video-fps").unwrap_or_else(|| "30".to_string()),
        })
    }
}

struct StageVideoWriter {
    name: &'static str,
    child: Child,
    stdin: ChildStdin,
}

impl StageVideoWriter {
    fn open(
        dir: &Path,
        name: &'static str,
        width: usize,
        height: usize,
        fps: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let output = dir.join(format!("{name}.mp4"));
        let mut child = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "rawvideo",
                "-pixel_format",
                "rgb24",
                "-video_size",
                &format!("{width}x{height}"),
                "-framerate",
                fps,
                "-i",
                "-",
                "-an",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "18",
                "-pix_fmt",
                "yuv420p",
                "-y",
            ])
            .arg(output)
            .stdin(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().ok_or("ffmpeg did not expose stdin")?;
        Ok(Self { name, child, stdin })
    }

    fn write(&mut self, image: RgbImage) -> io::Result<()> {
        self.stdin.write_all(image.as_raw())
    }

    fn finish(mut self) -> Result<(), Box<dyn Error>> {
        drop(self.stdin);
        let status = self.child.wait()?;
        if !status.success() {
            return Err(format!("ffmpeg failed for {} with {status}", self.name).into());
        }
        Ok(())
    }
}

struct StageVideoWriters {
    width: usize,
    height: usize,
    mask: StageVideoWriter,
    connected_components: StageVideoWriter,
    roi_quads: StageVideoWriter,
    detections: StageVideoWriter,
}

impl StageVideoWriters {
    fn open(dir: &Path, width: usize, height: usize, fps: &str) -> Result<Self, Box<dyn Error>> {
        fs::create_dir_all(dir)?;
        Ok(Self {
            width,
            height,
            mask: StageVideoWriter::open(dir, "01_mask", width, height, fps)?,
            connected_components: StageVideoWriter::open(
                dir,
                "02_connected_components",
                width,
                height,
                fps,
            )?,
            roi_quads: StageVideoWriter::open(dir, "03_roi_quads", width, height, fps)?,
            detections: StageVideoWriter::open(dir, "04_detections", width, height, fps)?,
        })
    }

    fn write_frame(
        &mut self,
        luma: &[u8],
        runs: &[eidos::mask::ComponentRunRecord],
        parent: &[usize],
        rois: &[eidos::frame::FrameRoi],
        quads: &eidos::aruco::ArucoQuads,
        detections: &eidos::aruco::ArucoDetections,
    ) -> Result<(), Box<dyn Error>> {
        self.mask.write(mask_image(runs, self.width, self.height))?;
        self.connected_components
            .write(component_image(runs, parent, self.width, self.height))?;

        let mut geometry = luma_image(luma, self.width, self.height)?;
        darken(&mut geometry);
        draw_rois(&mut geometry, rois, Rgb([0, 255, 120]));
        draw_quads(&mut geometry, quads, Rgb([255, 220, 0]));
        self.roi_quads.write(geometry)?;

        let mut decoded = luma_image(luma, self.width, self.height)?;
        darken(&mut decoded);
        draw_detections(&mut decoded, detections);
        self.detections.write(decoded)?;
        Ok(())
    }

    fn finish(self) -> Result<(), Box<dyn Error>> {
        self.mask.finish()?;
        self.connected_components.finish()?;
        self.roi_quads.finish()?;
        self.detections.finish()?;
        Ok(())
    }
}

fn luma_image(bytes: &[u8], width: usize, height: usize) -> Result<RgbImage, Box<dyn Error>> {
    if bytes.len() != width.saturating_mul(height) {
        return Err("luma byte count does not match dimensions".into());
    }
    Ok(RgbImage::from_fn(width as u32, height as u32, |x, y| {
        let value = bytes[y as usize * width + x as usize];
        Rgb([value, value, value])
    }))
}

fn mask_image(runs: &[eidos::mask::ComponentRunRecord], width: usize, height: usize) -> RgbImage {
    let mut image = RgbImage::new(width as u32, height as u32);
    for run in runs {
        let y = run.y as usize;
        if y >= height {
            continue;
        }
        for x in (run.x0 as usize).min(width)..(run.x1 as usize).min(width) {
            image.put_pixel(x as u32, y as u32, Rgb([255, 255, 255]));
        }
    }
    image
}

fn component_image(
    runs: &[eidos::mask::ComponentRunRecord],
    parent: &[usize],
    width: usize,
    height: usize,
) -> RgbImage {
    let mut image = RgbImage::new(width as u32, height as u32);
    for run in runs {
        let y = run.y as usize;
        if y >= height {
            continue;
        }
        let root = component_root(parent, run.label as usize) as u32;
        let color = component_color(root);
        for x in (run.x0 as usize).min(width)..(run.x1 as usize).min(width) {
            image.put_pixel(x as u32, y as u32, color);
        }
    }
    image
}

fn component_root(parent: &[usize], mut label: usize) -> usize {
    while label < parent.len() && parent[label] != label {
        label = parent[label];
    }
    label
}

fn component_color(label: u32) -> Rgb<u8> {
    let mut value = label.wrapping_mul(0x045d_9f3b);
    value ^= value >> 16;
    Rgb([
        80 + (value as u8 % 176),
        80 + ((value >> 8) as u8 % 176),
        80 + ((value >> 16) as u8 % 176),
    ])
}

fn darken(image: &mut RgbImage) {
    for pixel in image.pixels_mut() {
        for channel in &mut pixel.0 {
            *channel /= 2;
        }
    }
}

fn draw_rois(image: &mut RgbImage, rois: &[eidos::frame::FrameRoi], color: Rgb<u8>) {
    for roi in rois {
        let x1 = roi.x.saturating_add(roi.width).saturating_sub(1) as i32;
        let y1 = roi.y.saturating_add(roi.height).saturating_sub(1) as i32;
        draw_rect(image, roi.x as i32, roi.y as i32, x1, y1, color);
    }
}

fn draw_quads(image: &mut RgbImage, quads: &eidos::aruco::ArucoQuads, color: Rgb<u8>) {
    for quad in &quads.items {
        draw_quad(image, quad.corners, color);
    }
}

fn draw_detections(image: &mut RgbImage, detections: &eidos::aruco::ArucoDetections) {
    let colors = [
        Rgb([255, 60, 60]),
        Rgb([60, 255, 60]),
        Rgb([80, 140, 255]),
        Rgb([255, 255, 60]),
    ];
    for detection in &detections.items {
        draw_quad(image, detection.quad.corners, Rgb([0, 255, 120]));
        for (index, corner) in detection.quad.corners.iter().enumerate() {
            draw_square(image, corner.x, corner.y, 2, colors[index]);
        }
        let x = detection
            .quad
            .corners
            .iter()
            .map(|p| p.x)
            .min()
            .unwrap_or(0)
            .max(0) as u32;
        let y = detection
            .quad
            .corners
            .iter()
            .map(|p| p.y)
            .min()
            .unwrap_or(0)
            .max(0) as u32;
        draw_text(image, x, y, &detection.id.to_string(), Rgb([255, 255, 255]));
    }
}

fn draw_quad(image: &mut RgbImage, corners: [eidos::aruco::PointI; 4], color: Rgb<u8>) {
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) & 3];
        draw_line(image, a.x, a.y, b.x, b.y, color);
    }
}

fn draw_rect(image: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
    draw_line(image, x0, y0, x1, y0, color);
    draw_line(image, x1, y0, x1, y1, color);
    draw_line(image, x1, y1, x0, y1, color);
    draw_line(image, x0, y1, x0, y0, color);
}

fn draw_line(image: &mut RgbImage, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        put_pixel(image, x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let twice = error.saturating_mul(2);
        if twice >= dy {
            error += dy;
            x0 += sx;
        }
        if twice <= dx {
            error += dx;
            y0 += sy;
        }
    }
}

fn draw_square(image: &mut RgbImage, x: i32, y: i32, radius: i32, color: Rgb<u8>) {
    for yy in y - radius..=y + radius {
        for xx in x - radius..=x + radius {
            put_pixel(image, xx, yy, color);
        }
    }
}

fn put_pixel(image: &mut RgbImage, x: i32, y: i32, color: Rgb<u8>) {
    if x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32 {
        image.put_pixel(x as u32, y as u32, color);
    }
}

fn draw_text(image: &mut RgbImage, x: u32, y: u32, text: &str, color: Rgb<u8>) {
    let mut cursor = x;
    for ch in text.chars() {
        if let Some(glyph) = BASIC_FONTS.get(ch) {
            for (gy, row) in glyph.iter().enumerate() {
                for gx in 0..8 {
                    if (row >> gx) & 1 == 1 {
                        put_pixel(image, (cursor + gx) as i32, (y + gy as u32) as i32, color);
                    }
                }
            }
        }
        cursor += 9;
    }
}

fn all_dictionaries() -> [ArucoDictionaryKind; 22] {
    [
        ArucoDictionaryKind::Aruco4x4_50,
        ArucoDictionaryKind::Aruco4x4_100,
        ArucoDictionaryKind::Aruco4x4_250,
        ArucoDictionaryKind::Aruco4x4_1000,
        ArucoDictionaryKind::Aruco5x5_50,
        ArucoDictionaryKind::Aruco5x5_100,
        ArucoDictionaryKind::Aruco5x5_250,
        ArucoDictionaryKind::Aruco5x5_1000,
        ArucoDictionaryKind::Aruco6x6_50,
        ArucoDictionaryKind::Aruco6x6_100,
        ArucoDictionaryKind::Aruco6x6_250,
        ArucoDictionaryKind::Aruco6x6_1000,
        ArucoDictionaryKind::Aruco7x7_50,
        ArucoDictionaryKind::Aruco7x7_100,
        ArucoDictionaryKind::Aruco7x7_250,
        ArucoDictionaryKind::Aruco7x7_1000,
        ArucoDictionaryKind::ArucoOriginal,
        ArucoDictionaryKind::ArucoMip36h12,
        ArucoDictionaryKind::AprilTag16h5,
        ArucoDictionaryKind::AprilTag25h9,
        ArucoDictionaryKind::AprilTag36h10,
        ArucoDictionaryKind::AprilTag36h11,
    ]
}

fn write_family_grid_row(
    writer: &mut impl Write,
    frame: usize,
    detection_index: usize,
    result: FamilyGridDiscrimination,
    witness: Option<eidos::aruco::FamilyGridLargerLatticeWitness>,
) -> io::Result<()> {
    let (outcome, configured, alternative) = match result {
        FamilyGridDiscrimination::ConfiguredBest { configured } => {
            ("configured_best", Some(configured), None)
        }
        FamilyGridDiscrimination::AlternativeSizeBetter {
            configured,
            alternative,
        } => ("alternative_size_better", configured, Some(alternative)),
        FamilyGridDiscrimination::AmbiguousOrInsufficientEvidence {
            configured,
            alternative,
        } => ("ambiguous", configured, alternative),
        FamilyGridDiscrimination::SameGridAmbiguity {
            configured,
            competing,
        } => ("same_grid_ambiguity", configured, Some(competing)),
    };
    let configured_error = configured.map(|item| item.fit.normalized_error);
    let configured_within_cell_error = configured.map(|item| item.fit.within_cell_error);
    let configured_contrast = configured.map(|item| item.fit.contrast);
    let (
        alternative_dictionary,
        alternative_size,
        alternative_id,
        alternative_rotation,
        alternative_error,
        alternative_within_cell_error,
        alternative_contrast,
    ) = match alternative {
        Some(item) => (
            dictionary_name(item.dictionary),
            item.marker_size.to_string(),
            item.id.to_string(),
            item.rotation.to_string(),
            item.fit.normalized_error.to_string(),
            item.fit.within_cell_error.to_string(),
            item.fit.contrast.to_string(),
        ),
        None => (
            "",
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ),
    };
    let witness = match witness {
        Some(item) => [
            dictionary_name(item.dictionary).to_string(),
            item.marker_size.to_string(),
            item.id.to_string(),
            item.rotation.to_string(),
            item.hamming.to_string(),
            item.threshold.to_string(),
            item.fit.normalized_error.to_string(),
            item.fit.within_cell_error.to_string(),
            item.fit.contrast.to_string(),
            item.configured_error_advantage.to_string(),
            item.configured_within_cell_advantage.to_string(),
            item.ambiguous.to_string(),
            item.initial_thresholds_pass.to_string(),
        ],
        None => Default::default(),
    };
    writeln!(
        writer,
        "{frame},{detection_index},{outcome},{},{},{},{alternative_dictionary},{alternative_size},{alternative_id},{alternative_rotation},{alternative_error},{alternative_within_cell_error},{alternative_contrast},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        configured_error
            .map(|value| value.to_string())
            .unwrap_or_default(),
        configured_within_cell_error
            .map(|value| value.to_string())
            .unwrap_or_default(),
        configured_contrast
            .map(|value| value.to_string())
            .unwrap_or_default(),
        witness[0],
        witness[1],
        witness[2],
        witness[3],
        witness[4],
        witness[5],
        witness[6],
        witness[7],
        witness[8],
        witness[9],
        witness[10],
        witness[11],
        witness[12],
    )
}

fn parse_dictionary(value: &str) -> Result<ArucoDictionaryKind, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['-', '_'], "").as_str() {
        "aruco4x450" => Ok(ArucoDictionaryKind::Aruco4x4_50),
        "aruco4x4100" => Ok(ArucoDictionaryKind::Aruco4x4_100),
        "aruco4x4250" => Ok(ArucoDictionaryKind::Aruco4x4_250),
        "aruco4x41000" => Ok(ArucoDictionaryKind::Aruco4x4_1000),
        "aruco5x550" => Ok(ArucoDictionaryKind::Aruco5x5_50),
        "aruco5x5100" => Ok(ArucoDictionaryKind::Aruco5x5_100),
        "aruco5x5250" => Ok(ArucoDictionaryKind::Aruco5x5_250),
        "aruco5x51000" => Ok(ArucoDictionaryKind::Aruco5x5_1000),
        "aruco6x650" => Ok(ArucoDictionaryKind::Aruco6x6_50),
        "aruco6x6100" => Ok(ArucoDictionaryKind::Aruco6x6_100),
        "aruco6x6250" => Ok(ArucoDictionaryKind::Aruco6x6_250),
        "aruco6x61000" => Ok(ArucoDictionaryKind::Aruco6x6_1000),
        "aruco7x750" => Ok(ArucoDictionaryKind::Aruco7x7_50),
        "aruco7x7100" => Ok(ArucoDictionaryKind::Aruco7x7_100),
        "aruco7x7250" => Ok(ArucoDictionaryKind::Aruco7x7_250),
        "arucooriginal" => Ok(ArucoDictionaryKind::ArucoOriginal),
        "arucomip36h12" | "mip36h12" => Ok(ArucoDictionaryKind::ArucoMip36h12),
        "apriltag16h5" | "16h5" => Ok(ArucoDictionaryKind::AprilTag16h5),
        "apriltag25h9" | "25h9" => Ok(ArucoDictionaryKind::AprilTag25h9),
        "apriltag36h10" | "36h10" => Ok(ArucoDictionaryKind::AprilTag36h10),
        "apriltag36h11" | "36h11" => Ok(ArucoDictionaryKind::AprilTag36h11),
        _ => Err(format!("unsupported --dictionary {value}").into()),
    }
}

fn dictionary_name(dictionary: ArucoDictionaryKind) -> &'static str {
    match dictionary {
        ArucoDictionaryKind::Aruco4x4_50 => "aruco4x4_50",
        ArucoDictionaryKind::Aruco4x4_100 => "aruco4x4_100",
        ArucoDictionaryKind::Aruco4x4_250 => "aruco4x4_250",
        ArucoDictionaryKind::Aruco4x4_1000 => "aruco4x4_1000",
        ArucoDictionaryKind::Aruco5x5_50 => "aruco5x5_50",
        ArucoDictionaryKind::Aruco5x5_100 => "aruco5x5_100",
        ArucoDictionaryKind::Aruco5x5_250 => "aruco5x5_250",
        ArucoDictionaryKind::Aruco5x5_1000 => "aruco5x5_1000",
        ArucoDictionaryKind::Aruco6x6_50 => "aruco6x6_50",
        ArucoDictionaryKind::Aruco6x6_100 => "aruco6x6_100",
        ArucoDictionaryKind::Aruco6x6_250 => "aruco6x6_250",
        ArucoDictionaryKind::Aruco6x6_1000 => "aruco6x6_1000",
        ArucoDictionaryKind::Aruco7x7_50 => "aruco7x7_50",
        ArucoDictionaryKind::Aruco7x7_100 => "aruco7x7_100",
        ArucoDictionaryKind::Aruco7x7_250 => "aruco7x7_250",
        ArucoDictionaryKind::Aruco7x7_1000 => "aruco7x7_1000",
        ArucoDictionaryKind::ArucoOriginal => "aruco_original",
        ArucoDictionaryKind::ArucoMip36h12 => "aruco_mip_36h12",
        ArucoDictionaryKind::AprilTag16h5 => "apriltag16h5",
        ArucoDictionaryKind::AprilTag25h9 => "apriltag25h9",
        ArucoDictionaryKind::AprilTag36h10 => "apriltag36h10",
        ArucoDictionaryKind::AprilTag36h11 => "apriltag36h11",
    }
}

fn value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}
