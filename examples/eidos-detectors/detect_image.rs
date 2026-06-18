#![allow(clippy::print_stdout, clippy::print_stderr)]

use eidos::{
    aruco,
    core::{ColorSpace, EidosError, FourCc, FrameLease, MediaFormat, Resolution, Rgba8},
    detectors::aruco::fastedge,
    draw::{DetectionDrawArgs, DetectionDrawer, DrawArgs, DrawConfig, DrawPrimitive},
    io::{WriteDebugImage, write_ppm},
};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use image::{Rgb, RgbImage, imageops};
use std::{
    collections::{HashMap, hash_map::Entry},
    env,
    error::Error,
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    if args.dictionary != aruco::ArucoDictionaryKind::AprilTag16h5 {
        return Err("current fastedge detector supports only AprilTag16h5".into());
    }
    fs::create_dir_all(&args.output_dir)?;

    let inputs = args.inputs()?;
    if inputs.is_empty() {
        return Err("no input frames found".into());
    }

    fastedge::install_live_fastedge_env_defaults();

    let detections_dir = args.output_dir.join("detections");
    fs::create_dir_all(&detections_dir)?;
    let overlays_dir = args.output_dir.join("overlays");
    if args.write_overlays {
        fs::create_dir_all(&overlays_dir)?;
    }

    let mut combined = csv::Writer::from_path(args.output_dir.join("detections_all.csv"))?;
    combined.write_record([
        "label",
        "detection_index",
        "id",
        "rotation",
        "hamming",
        "x0",
        "y0",
        "x1",
        "y1",
        "x2",
        "y2",
        "x3",
        "y3",
    ])?;

    let single_input = inputs.len() == 1;
    let mut records = Vec::with_capacity(inputs.len());
    let mut sheet_images = Vec::new();
    let mut detectors = HashMap::<(u32, u32), fastedge::LiveFastedgeDetector>::new();
    for item in inputs {
        let mut loaded = load_input_frame(&item.path, item.raw_luma)?;
        let detector = match detectors.entry((loaded.width, loaded.height)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                entry.insert(fastedge::LiveFastedgeDetector::new_current_reviewed(
                    loaded.width as usize,
                    loaded.height as usize,
                    args.dictionary,
                )?)
            }
        };

        let detect_start = Instant::now();
        let output = detector.detect_luma_arc(std::sync::Arc::clone(&loaded.raw_luma))?;
        let detect_elapsed = detect_start.elapsed();

        let per_frame_csv = detections_dir.join(format!("{}.csv", item.label));
        write_detections_csv(&per_frame_csv, output.detections)?;
        write_combined_detections(&mut combined, &item.label, output.detections)?;

        draw_detections(&mut loaded.overlay, output.detections)?;
        let overlay_image = frame_to_rgb_image(&loaded.overlay)?;
        if args.write_overlays {
            overlay_image.save(overlays_dir.join(format!("{}.png", item.label)))?;
        }
        if args.sheet {
            sheet_images.push(add_label_bar(
                overlay_image,
                &format!("{} det={}", item.label, output.detections.items.len()),
            ));
        }
        if single_input && !args.write_overlays {
            write_ppm(WriteDebugImage {
                frame: &loaded.overlay,
                path: &args.output_dir.join("overlay.ppm"),
            })?;
        }

        records.push(RunRecord {
            label: item.label,
            input: item.path,
            width: loaded.width,
            height: loaded.height,
            detections: output.detections.items.len(),
            detect: detect_elapsed,
            internal_total: output.timing.total,
            source_setup: output.timing.source_setup,
            mask_prep: output.timing.mask_prep,
            mask_cell_stats: output.timing.mask_cell_stats,
            mask_grid_build: output.timing.mask_grid_build,
            mask_emit: output.timing.mask_emit,
            ccl_roi_select: output.timing.ccl_roi_select,
            prepare_trace_rois: output.timing.prepare_trace_rois,
            emit_trace_cc_runs: output.timing.emit_trace_cc_runs,
            materialize_compact_runs: output.timing.materialize_compact_runs,
            roi_quads: output.timing.roi_quads,
            trace_compact_quads: output.timing.trace_compact_quads,
            append_hull_dp_quads: output.timing.append_hull_dp_quads,
            append_boundary_extrema_quads: output.timing.append_boundary_extrema_quads,
            selective_trace_predecode: output.timing.selective_trace_predecode,
            prepare_variant_source: output.timing.prepare_variant_source,
            decode_post: output.timing.decode_post,
            quad_dedup: output.timing.quad_dedup,
            build_primary_variants: output.timing.build_primary_variants,
            decode_base: output.timing.decode_base,
            filter_primary_variants: output.timing.filter_primary_variants,
            pregate_primary_variants: output.timing.pregate_primary_variants,
            decode_primary_variants: output.timing.decode_primary_variants,
            prepare_supplemental_source: output.timing.prepare_supplemental_source,
            pregate_supplemental_source: output.timing.pregate_supplemental_source,
            build_supplemental_variants: output.timing.build_supplemental_variants,
            pregate_supplemental_variants: output.timing.pregate_supplemental_variants,
            decode_supplemental_variants: output.timing.decode_supplemental_variants,
            final_postprocess: output.timing.final_postprocess,
            trace_roi_count: output.timing.trace_roi_count,
            roi_quad_count_before_dedup: output.timing.roi_quad_count_before_dedup,
            roi_quad_count_after_dedup: output.timing.roi_quad_count_after_dedup,
            frame_pixels: output.timing.frame_pixels,
            mask_pixels: output.timing.mask_pixels,
            direct_active_cells: output.timing.direct_active_cells,
            direct_active_indices: output.timing.direct_active_indices,
            cc_run_count: output.timing.cc_run_count,
            trace_run_count: output.timing.trace_run_count,
            trace_binary_run_count: output.timing.trace_binary_run_count,
            trace_fused_run_count: output.timing.trace_fused_run_count,
            trace_touched_root_count: output.timing.trace_touched_root_count,
            compact_run_count: output.timing.compact_run_count,
            trace_roi_area_sum: output.timing.trace_roi_area_sum,
            trace_roi_area_max: output.timing.trace_roi_area_max,
            variant_source_quad_count: output.timing.variant_source_quad_count,
            primary_variant_quad_count: output.timing.primary_variant_quad_count,
            filtered_primary_variant_quad_count: output.timing.filtered_primary_variant_quad_count,
            pregated_primary_variant_quad_count: output.timing.pregated_primary_variant_quad_count,
            base_extra_decode_quad_count: output.timing.base_extra_decode_quad_count,
            supplemental_source_quad_count: output.timing.supplemental_source_quad_count,
            pregated_supplemental_source_quad_count: output
                .timing
                .pregated_supplemental_source_quad_count,
            supplemental_variant_quad_count: output.timing.supplemental_variant_quad_count,
            pregated_supplemental_variant_quad_count: output
                .timing
                .pregated_supplemental_variant_quad_count,
            supplemental_decode_quad_count: output.timing.supplemental_decode_quad_count,
        });
    }
    combined.flush()?;

    write_summary_csv(&args.output_dir.join("summary.csv"), &records)?;
    write_timing_stats_csv(&args.output_dir.join("timing_stats.csv"), &records)?;
    write_work_stats_csv(&args.output_dir.join("work_stats.csv"), &records)?;
    if args.sheet {
        write_contact_sheet(
            &sheet_images,
            4,
            640,
            &args.output_dir.join("detections_sheet.png"),
        )?;
    }

    print_run_report(&records, &args.output_dir);
    Ok(())
}

#[derive(Clone, Debug)]
struct Args {
    input: Option<PathBuf>,
    input_dir: Option<PathBuf>,
    input_list: Option<PathBuf>,
    manifest: Option<PathBuf>,
    output_dir: PathBuf,
    dictionary: aruco::ArucoDictionaryKind,
    raw_luma: Option<(u32, u32)>,
    sheet: bool,
    write_overlays: bool,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut args = Self {
            input: None,
            input_dir: None,
            input_list: None,
            manifest: None,
            output_dir: PathBuf::from("detector-output"),
            dictionary: aruco::ArucoDictionaryKind::AprilTag16h5,
            raw_luma: None,
            sheet: false,
            write_overlays: false,
        };

        let mut iter = env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--input" => {
                    args.input = Some(PathBuf::from(required_value(&mut iter, "--input")?))
                }
                "--input-dir" => {
                    args.input_dir = Some(PathBuf::from(required_value(&mut iter, "--input-dir")?))
                }
                "--input-list" => {
                    args.input_list =
                        Some(PathBuf::from(required_value(&mut iter, "--input-list")?))
                }
                "--manifest" => {
                    args.manifest = Some(PathBuf::from(required_value(&mut iter, "--manifest")?))
                }
                "--output-dir" => {
                    args.output_dir = PathBuf::from(required_value(&mut iter, "--output-dir")?)
                }
                "--dictionary" => {
                    args.dictionary = parse_dictionary(&required_value(&mut iter, "--dictionary")?)?
                }
                "--raw-luma" => {
                    args.raw_luma =
                        Some(parse_resolution(&required_value(&mut iter, "--raw-luma")?)?)
                }
                "--sheet" => args.sheet = true,
                "--write-overlays" => args.write_overlays = true,
                "--help" | "-h" => {
                    print_usage();
                    std::process::exit(0);
                }
                _ if args.input.is_none() => args.input = Some(PathBuf::from(arg)),
                _ => return Err(format!("unknown argument: {arg}").into()),
            }
        }
        Ok(args)
    }

    fn inputs(&self) -> Result<Vec<InputItem>, Box<dyn Error>> {
        if let Some(manifest) = &self.manifest {
            return manifest_inputs(
                manifest,
                self.input_dir.as_deref().or_else(|| manifest.parent()),
            );
        }
        if let Some(list) = &self.input_list {
            return list_inputs(list, self.raw_luma);
        }
        if let Some(dir) = &self.input_dir {
            return directory_inputs(dir, self.raw_luma);
        }
        if let Some(input) = &self.input {
            return Ok(vec![InputItem {
                label: file_stem_label(input),
                path: input.clone(),
                raw_luma: self.raw_luma,
            }]);
        }
        Err("missing --input, --input-dir, --input-list, or --manifest".into())
    }
}

#[derive(Clone, Debug)]
struct InputItem {
    label: String,
    path: PathBuf,
    raw_luma: Option<(u32, u32)>,
}

struct LoadedInput {
    raw_luma: std::sync::Arc<[u8]>,
    overlay: FrameLease,
    width: u32,
    height: u32,
}

#[derive(Clone, Debug)]
struct RunRecord {
    label: String,
    input: PathBuf,
    width: u32,
    height: u32,
    detections: usize,
    detect: Duration,
    internal_total: Duration,
    source_setup: Duration,
    mask_prep: Duration,
    mask_cell_stats: Duration,
    mask_grid_build: Duration,
    mask_emit: Duration,
    ccl_roi_select: Duration,
    prepare_trace_rois: Duration,
    emit_trace_cc_runs: Duration,
    materialize_compact_runs: Duration,
    roi_quads: Duration,
    trace_compact_quads: Duration,
    append_hull_dp_quads: Duration,
    append_boundary_extrema_quads: Duration,
    selective_trace_predecode: Duration,
    prepare_variant_source: Duration,
    decode_post: Duration,
    quad_dedup: Duration,
    build_primary_variants: Duration,
    decode_base: Duration,
    filter_primary_variants: Duration,
    pregate_primary_variants: Duration,
    decode_primary_variants: Duration,
    prepare_supplemental_source: Duration,
    pregate_supplemental_source: Duration,
    build_supplemental_variants: Duration,
    pregate_supplemental_variants: Duration,
    decode_supplemental_variants: Duration,
    final_postprocess: Duration,
    trace_roi_count: usize,
    roi_quad_count_before_dedup: usize,
    roi_quad_count_after_dedup: usize,
    frame_pixels: usize,
    mask_pixels: usize,
    direct_active_cells: usize,
    direct_active_indices: usize,
    cc_run_count: usize,
    trace_run_count: usize,
    trace_binary_run_count: usize,
    trace_fused_run_count: usize,
    trace_touched_root_count: usize,
    compact_run_count: usize,
    trace_roi_area_sum: usize,
    trace_roi_area_max: usize,
    variant_source_quad_count: usize,
    primary_variant_quad_count: usize,
    filtered_primary_variant_quad_count: usize,
    pregated_primary_variant_quad_count: usize,
    base_extra_decode_quad_count: usize,
    supplemental_source_quad_count: usize,
    pregated_supplemental_source_quad_count: usize,
    supplemental_variant_quad_count: usize,
    pregated_supplemental_variant_quad_count: usize,
    supplemental_decode_quad_count: usize,
}

impl RunRecord {
    fn roi_accounted_children(&self) -> Duration {
        self.trace_compact_quads
            + self.append_hull_dp_quads
            + self.append_boundary_extrema_quads
            + self.selective_trace_predecode
            + self.prepare_variant_source
    }

    fn roi_unaccounted(&self) -> Duration {
        self.roi_quads.saturating_sub(self.roi_accounted_children())
    }

    fn decode_accounted_children(&self) -> Duration {
        self.quad_dedup
            + self.build_primary_variants
            + self.decode_base
            + self.filter_primary_variants
            + self.pregate_primary_variants
            + self.decode_primary_variants
            + self.prepare_supplemental_source
            + self.pregate_supplemental_source
            + self.build_supplemental_variants
            + self.pregate_supplemental_variants
            + self.decode_supplemental_variants
            + self.final_postprocess
    }

    fn decode_unaccounted(&self) -> Duration {
        self.decode_post
            .saturating_sub(self.decode_accounted_children())
    }

    fn mask_density_x10000(&self) -> usize {
        if self.frame_pixels == 0 {
            return 0;
        }
        self.mask_pixels.saturating_mul(10_000) / self.frame_pixels
    }

    fn trace_roi_area_avg(&self) -> usize {
        if self.trace_roi_count == 0 {
            return 0;
        }
        self.trace_roi_area_sum / self.trace_roi_count
    }

    fn trace_roi_frame_coverage_x10000(&self) -> usize {
        if self.frame_pixels == 0 {
            return 0;
        }
        self.trace_roi_area_sum.saturating_mul(10_000) / self.frame_pixels
    }

    fn candidate_quads_total(&self) -> usize {
        self.roi_quad_count_after_dedup
            + self.primary_variant_quad_count
            + self.supplemental_decode_quad_count
            + self.base_extra_decode_quad_count
    }

    fn candidate_quads_per_detection_x100(&self) -> usize {
        if self.detections == 0 {
            return self.candidate_quads_total().saturating_mul(100);
        }
        self.candidate_quads_total().saturating_mul(100) / self.detections
    }
}

fn required_value(
    args: &mut impl Iterator<Item = String>,
    name: &'static str,
) -> Result<String, Box<dyn Error>> {
    args.next()
        .ok_or_else(|| format!("missing value for {name}").into())
}

fn print_usage() {
    println!(
        "usage:\n  eidos_detect_image --input image.jpg --output-dir out [--sheet]\n  eidos_detect_image --input frame.gray.raw --raw-luma 1280x960 --output-dir out\n  eidos_detect_image --manifest manifest.csv --input-dir frames --output-dir out --sheet\n  eidos_detect_image --input-dir frames --raw-luma 1280x720 --output-dir out --sheet\n\nOutputs summary.csv, timing_stats.csv, detections_all.csv, detections/<label>.csv, and optionally detections_sheet.png."
    );
}

fn parse_resolution(value: &str) -> Result<(u32, u32), Box<dyn Error>> {
    let Some((width, height)) = value.split_once('x') else {
        return Err(format!("resolution must be WIDTHxHEIGHT, got {value}").into());
    };
    Ok((width.parse()?, height.parse()?))
}

fn parse_dictionary(value: &str) -> Result<aruco::ArucoDictionaryKind, Box<dyn Error>> {
    match value.to_ascii_lowercase().as_str() {
        "apriltag16h5" | "tag16h5" | "16h5" => Ok(aruco::ArucoDictionaryKind::AprilTag16h5),
        _ => Err(format!("unsupported dictionary for current fastedge detector: {value}").into()),
    }
}

fn manifest_inputs(path: &Path, base: Option<&Path>) -> Result<Vec<InputItem>, Box<dyn Error>> {
    let base = base.unwrap_or_else(|| Path::new("."));
    let mut reader = csv::Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let mut items = Vec::new();
    for row in reader.records() {
        let row = row?;
        let label = csv_get(&headers, &row, "id")
            .or_else(|| csv_get(&headers, &row, "label"))
            .ok_or("manifest row missing id/label")?
            .to_string();
        let resolution =
            csv_get(&headers, &row, "resolution").ok_or("manifest row missing resolution")?;
        let raw = csv_get(&headers, &row, "raw_gray")
            .or_else(|| csv_get(&headers, &row, "raw"))
            .unwrap_or("");
        let image = csv_get(&headers, &row, "image").unwrap_or("");
        let rel = if !raw.is_empty() { raw } else { image };
        if rel.is_empty() {
            return Err(format!("manifest row {label} has no raw_gray/image").into());
        }
        let path = resolve_path(base, rel);
        let raw_luma = if raw.is_empty() {
            None
        } else {
            Some(parse_resolution(resolution)?)
        };
        items.push(InputItem {
            label,
            path,
            raw_luma,
        });
    }
    Ok(items)
}

fn csv_get<'a>(
    headers: &'a csv::StringRecord,
    row: &'a csv::StringRecord,
    name: &str,
) -> Option<&'a str> {
    headers
        .iter()
        .position(|header| header == name)
        .and_then(|index| row.get(index))
}

fn list_inputs(
    path: &Path,
    raw_luma: Option<(u32, u32)>,
) -> Result<Vec<InputItem>, Box<dyn Error>> {
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let file = File::open(path)?;
    let mut items = Vec::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts = line.split(',').map(str::trim).collect::<Vec<_>>();
        let (label, rel, item_raw_luma) = match parts.as_slice() {
            [rel] => (file_stem_label(Path::new(rel)), *rel, raw_luma),
            [label, rel] => ((*label).to_string(), *rel, raw_luma),
            [label, rel, resolution] => (
                (*label).to_string(),
                *rel,
                Some(parse_resolution(resolution)?),
            ),
            _ => return Err(format!("invalid input-list line {}: {line}", index + 1).into()),
        };
        items.push(InputItem {
            label,
            path: resolve_path(base, rel),
            raw_luma: item_raw_luma,
        });
    }
    Ok(items)
}

fn directory_inputs(
    dir: &Path,
    raw_luma: Option<(u32, u32)>,
) -> Result<Vec<InputItem>, Box<dyn Error>> {
    let mut paths = fs::read_dir(dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.retain(|path| path.is_file() && supported_input(path, raw_luma.is_some()));
    paths.sort();
    Ok(paths
        .into_iter()
        .map(|path| InputItem {
            label: file_stem_label(&path),
            path,
            raw_luma,
        })
        .collect())
}

fn supported_input(path: &Path, allow_raw: bool) -> bool {
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "pgm" | "pnm"
    ) || (allow_raw && ext.eq_ignore_ascii_case("raw"))
}

fn resolve_path(base: &Path, value: &str) -> PathBuf {
    let path = PathBuf::from(value);
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn file_stem_label(path: &Path) -> String {
    path.file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("frame")
        .to_string()
}

fn load_input_frame(
    path: &Path,
    raw_luma: Option<(u32, u32)>,
) -> Result<LoadedInput, Box<dyn Error>> {
    if let Some((width, height)) = raw_luma {
        let mut bytes = Vec::new();
        File::open(path)?.read_to_end(&mut bytes)?;
        let expected = width as usize * height as usize;
        if bytes.len() != expected {
            return Err(format!(
                "raw luma byte count mismatch for {}: got {}, expected {} for {}x{}",
                path.display(),
                bytes.len(),
                expected,
                width,
                height
            )
            .into());
        }
        let overlay = luma_bytes_to_rgb_frame(&bytes, width, height, 0)?;
        return Ok(LoadedInput {
            raw_luma: std::sync::Arc::from(bytes),
            overlay,
            width,
            height,
        });
    }

    let image = image::open(path)?;
    let luma = image.to_luma8();
    let width = luma.width();
    let height = luma.height();
    let overlay = rgb_image_to_frame(&image.into_rgb8(), 0)?;
    Ok(LoadedInput {
        raw_luma: std::sync::Arc::from(luma.into_raw()),
        overlay,
        width,
        height,
    })
}

fn luma_bytes_to_rgb_frame(
    bytes: &[u8],
    width: u32,
    height: u32,
    timestamp: u64,
) -> Result<FrameLease, EidosError> {
    let resolution = Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "image dimensions must be non-zero",
    })?;
    let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
    let mut frame = FrameLease::allocate_host_owned(format, timestamp)?;
    let row_bytes = width as usize;
    {
        let mut rows = frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|y, mut row| {
            let src_start = y * row_bytes;
            let dst = row.data();
            for (x, value) in bytes[src_start..src_start + row_bytes]
                .iter()
                .copied()
                .enumerate()
            {
                let offset = x * 3;
                dst[offset] = value;
                dst[offset + 1] = value;
                dst[offset + 2] = value;
            }
        });
    }
    Ok(frame)
}

fn rgb_image_to_frame(image: &RgbImage, timestamp: u64) -> Result<FrameLease, EidosError> {
    let resolution = Resolution::new(image.width(), image.height()).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "image dimensions must be non-zero",
        },
    )?;
    let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
    let mut frame = FrameLease::allocate_host_owned(format, timestamp)?;
    let row_bytes = image.width() as usize * 3;
    {
        let mut rows = frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|y, mut row| {
            let start = y * row_bytes;
            row.data()[..row_bytes].copy_from_slice(&image.as_raw()[start..start + row_bytes]);
        });
    }
    Ok(frame)
}

fn frame_to_rgb_image(frame: &FrameLease) -> Result<RgbImage, Box<dyn Error>> {
    let shape = frame.plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let mut image = RgbImage::new(width as u32, height as u32);
    let rows = frame.visible_rows(0)?;
    for (y, row) in rows.iter().take(height).enumerate() {
        let start = y * width * 3;
        image.as_mut()[start..start + width * 3].copy_from_slice(&row.data()[..width * 3]);
    }
    Ok(image)
}

fn write_detections_csv(
    path: &Path,
    detections: &aruco::ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(path)?;
    writeln!(
        file,
        "detection_index,id,rotation,hamming,x0,y0,x1,y1,x2,y2,x3,y3"
    )?;
    for (index, detection) in detections.items.iter().enumerate() {
        let c = detection.quad.corners;
        writeln!(
            file,
            "{},{},{},{},{},{},{},{},{},{},{},{}",
            index,
            detection.id,
            detection.rotation,
            detection.hamming_distance,
            c[0].x,
            c[0].y,
            c[1].x,
            c[1].y,
            c[2].x,
            c[2].y,
            c[3].x,
            c[3].y
        )?;
    }
    Ok(())
}

fn write_combined_detections(
    writer: &mut csv::Writer<File>,
    label: &str,
    detections: &aruco::ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    for (index, detection) in detections.items.iter().enumerate() {
        let c = detection.quad.corners;
        writer.write_record([
            label.to_string(),
            index.to_string(),
            detection.id.to_string(),
            detection.rotation.to_string(),
            detection.hamming_distance.to_string(),
            c[0].x.to_string(),
            c[0].y.to_string(),
            c[1].x.to_string(),
            c[1].y.to_string(),
            c[2].x.to_string(),
            c[2].y.to_string(),
            c[3].x.to_string(),
            c[3].y.to_string(),
        ])?;
    }
    Ok(())
}

fn draw_detections(
    frame: &mut FrameLease,
    detections: &aruco::ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    let mut detection_drawer = DetectionDrawer::new(Rgba8::GREEN, DrawConfig::default());
    detection_drawer.apply(DetectionDrawArgs { frame, detections })?;
    let mut primitives = Vec::new();
    let colors = [
        Rgba8::RED,
        Rgba8::GREEN,
        Rgba8::BLUE,
        Rgba8 {
            r: 255,
            g: 255,
            b: 0,
            a: 255,
        },
    ];
    for detection in &detections.items {
        for (index, corner) in detection.quad.corners.iter().enumerate() {
            primitives.push(DrawPrimitive::Circle {
                center: *corner,
                radius: 3,
                color: colors[index],
                filled: true,
            });
        }
    }
    eidos::draw::PrimitiveDrawer::default().apply(DrawArgs {
        frame,
        primitives: &primitives,
    })?;
    Ok(())
}

fn write_summary_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "input",
        "width",
        "height",
        "detections",
        "detect_us",
        "internal_total_us",
        "source_setup_us",
        "mask_prep_us",
        "mask_cell_stats_us",
        "mask_grid_build_us",
        "mask_emit_us",
        "ccl_roi_select_us",
        "prepare_trace_rois_us",
        "emit_trace_cc_runs_us",
        "materialize_compact_runs_us",
        "roi_quads_us",
        "trace_compact_quads_us",
        "append_hull_dp_quads_us",
        "append_boundary_extrema_quads_us",
        "selective_trace_predecode_us",
        "prepare_variant_source_us",
        "roi_accounted_children_us",
        "roi_unaccounted_us",
        "decode_post_us",
        "quad_dedup_us",
        "build_primary_variants_us",
        "decode_base_us",
        "filter_primary_variants_us",
        "pregate_primary_variants_us",
        "decode_primary_variants_us",
        "prepare_supplemental_source_us",
        "pregate_supplemental_source_us",
        "build_supplemental_variants_us",
        "pregate_supplemental_variants_us",
        "decode_supplemental_variants_us",
        "final_postprocess_us",
        "decode_accounted_children_us",
        "decode_unaccounted_us",
        "trace_roi_count",
        "roi_quad_count_before_dedup",
        "roi_quad_count_after_dedup",
        "frame_pixels",
        "mask_pixels",
        "mask_density_x10000",
        "direct_active_cells",
        "direct_active_indices",
        "cc_run_count",
        "trace_run_count",
        "trace_binary_run_count",
        "trace_fused_run_count",
        "trace_touched_root_count",
        "compact_run_count",
        "trace_roi_area_sum",
        "trace_roi_area_avg",
        "trace_roi_area_max",
        "trace_roi_frame_coverage_x10000",
        "variant_source_quad_count",
        "primary_variant_quad_count",
        "filtered_primary_variant_quad_count",
        "pregated_primary_variant_quad_count",
        "base_extra_decode_quad_count",
        "supplemental_source_quad_count",
        "pregated_supplemental_source_quad_count",
        "supplemental_variant_quad_count",
        "pregated_supplemental_variant_quad_count",
        "supplemental_decode_quad_count",
        "candidate_quads_total",
        "candidate_quads_per_detection_x100",
    ])?;
    for record in records {
        writer.write_record([
            record.label.clone(),
            record.input.display().to_string(),
            record.width.to_string(),
            record.height.to_string(),
            record.detections.to_string(),
            us(record.detect),
            us(record.internal_total),
            us(record.source_setup),
            us(record.mask_prep),
            us(record.mask_cell_stats),
            us(record.mask_grid_build),
            us(record.mask_emit),
            us(record.ccl_roi_select),
            us(record.prepare_trace_rois),
            us(record.emit_trace_cc_runs),
            us(record.materialize_compact_runs),
            us(record.roi_quads),
            us(record.trace_compact_quads),
            us(record.append_hull_dp_quads),
            us(record.append_boundary_extrema_quads),
            us(record.selective_trace_predecode),
            us(record.prepare_variant_source),
            us(record.roi_accounted_children()),
            us(record.roi_unaccounted()),
            us(record.decode_post),
            us(record.quad_dedup),
            us(record.build_primary_variants),
            us(record.decode_base),
            us(record.filter_primary_variants),
            us(record.pregate_primary_variants),
            us(record.decode_primary_variants),
            us(record.prepare_supplemental_source),
            us(record.pregate_supplemental_source),
            us(record.build_supplemental_variants),
            us(record.pregate_supplemental_variants),
            us(record.decode_supplemental_variants),
            us(record.final_postprocess),
            us(record.decode_accounted_children()),
            us(record.decode_unaccounted()),
            record.trace_roi_count.to_string(),
            record.roi_quad_count_before_dedup.to_string(),
            record.roi_quad_count_after_dedup.to_string(),
            record.frame_pixels.to_string(),
            record.mask_pixels.to_string(),
            record.mask_density_x10000().to_string(),
            record.direct_active_cells.to_string(),
            record.direct_active_indices.to_string(),
            record.cc_run_count.to_string(),
            record.trace_run_count.to_string(),
            record.trace_binary_run_count.to_string(),
            record.trace_fused_run_count.to_string(),
            record.trace_touched_root_count.to_string(),
            record.compact_run_count.to_string(),
            record.trace_roi_area_sum.to_string(),
            record.trace_roi_area_avg().to_string(),
            record.trace_roi_area_max.to_string(),
            record.trace_roi_frame_coverage_x10000().to_string(),
            record.variant_source_quad_count.to_string(),
            record.primary_variant_quad_count.to_string(),
            record.filtered_primary_variant_quad_count.to_string(),
            record.pregated_primary_variant_quad_count.to_string(),
            record.base_extra_decode_quad_count.to_string(),
            record.supplemental_source_quad_count.to_string(),
            record.pregated_supplemental_source_quad_count.to_string(),
            record.supplemental_variant_quad_count.to_string(),
            record.pregated_supplemental_variant_quad_count.to_string(),
            record.supplemental_decode_quad_count.to_string(),
            record.candidate_quads_total().to_string(),
            record.candidate_quads_per_detection_x100().to_string(),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn write_timing_stats_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "stage", "avg_ms", "p50_ms", "p90_ms", "p95_ms", "p99_ms", "max_ms",
    ])?;
    write_stage_stats(
        &mut writer,
        "detect_wall",
        records.iter().map(|record| record.detect),
    )?;
    write_stage_stats(
        &mut writer,
        "internal_total",
        records.iter().map(|record| record.internal_total),
    )?;
    write_stage_stats(
        &mut writer,
        "source_setup",
        records.iter().map(|record| record.source_setup),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_prep",
        records.iter().map(|record| record.mask_prep),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_cell_stats",
        records.iter().map(|record| record.mask_cell_stats),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_grid_build",
        records.iter().map(|record| record.mask_grid_build),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_emit",
        records.iter().map(|record| record.mask_emit),
    )?;
    write_stage_stats(
        &mut writer,
        "ccl_roi_select",
        records.iter().map(|record| record.ccl_roi_select),
    )?;
    write_stage_stats(
        &mut writer,
        "prepare_trace_rois",
        records.iter().map(|record| record.prepare_trace_rois),
    )?;
    write_stage_stats(
        &mut writer,
        "emit_trace_cc_runs",
        records.iter().map(|record| record.emit_trace_cc_runs),
    )?;
    write_stage_stats(
        &mut writer,
        "materialize_compact_runs",
        records.iter().map(|record| record.materialize_compact_runs),
    )?;
    write_stage_stats(
        &mut writer,
        "roi_quads",
        records.iter().map(|record| record.roi_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_compact_quads",
        records.iter().map(|record| record.trace_compact_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "append_hull_dp_quads",
        records.iter().map(|record| record.append_hull_dp_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "append_boundary_extrema_quads",
        records
            .iter()
            .map(|record| record.append_boundary_extrema_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "selective_trace_predecode",
        records
            .iter()
            .map(|record| record.selective_trace_predecode),
    )?;
    write_stage_stats(
        &mut writer,
        "prepare_variant_source",
        records.iter().map(|record| record.prepare_variant_source),
    )?;
    write_stage_stats(
        &mut writer,
        "roi_accounted_children",
        records.iter().map(|record| record.roi_accounted_children()),
    )?;
    write_stage_stats(
        &mut writer,
        "roi_unaccounted",
        records.iter().map(|record| record.roi_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_post",
        records.iter().map(|record| record.decode_post),
    )?;
    write_stage_stats(
        &mut writer,
        "quad_dedup",
        records.iter().map(|record| record.quad_dedup),
    )?;
    write_stage_stats(
        &mut writer,
        "build_primary_variants",
        records.iter().map(|record| record.build_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_base",
        records.iter().map(|record| record.decode_base),
    )?;
    write_stage_stats(
        &mut writer,
        "filter_primary_variants",
        records.iter().map(|record| record.filter_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "pregate_primary_variants",
        records.iter().map(|record| record.pregate_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_primary_variants",
        records.iter().map(|record| record.decode_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "prepare_supplemental_source",
        records
            .iter()
            .map(|record| record.prepare_supplemental_source),
    )?;
    write_stage_stats(
        &mut writer,
        "pregate_supplemental_source",
        records
            .iter()
            .map(|record| record.pregate_supplemental_source),
    )?;
    write_stage_stats(
        &mut writer,
        "build_supplemental_variants",
        records
            .iter()
            .map(|record| record.build_supplemental_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "pregate_supplemental_variants",
        records
            .iter()
            .map(|record| record.pregate_supplemental_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_supplemental_variants",
        records
            .iter()
            .map(|record| record.decode_supplemental_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "final_postprocess",
        records.iter().map(|record| record.final_postprocess),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_accounted_children",
        records
            .iter()
            .map(|record| record.decode_accounted_children()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_unaccounted",
        records.iter().map(|record| record.decode_unaccounted()),
    )?;
    writer.flush()?;
    Ok(())
}

fn write_stage_stats(
    writer: &mut csv::Writer<File>,
    name: &str,
    values: impl Iterator<Item = Duration>,
) -> Result<(), Box<dyn Error>> {
    let values = values.map(ms).collect::<Vec<_>>();
    writer.write_record([
        name.to_string(),
        format!("{:.6}", avg(&values)),
        format!("{:.6}", percentile(values.clone(), 0.50)),
        format!("{:.6}", percentile(values.clone(), 0.90)),
        format!("{:.6}", percentile(values.clone(), 0.95)),
        format!("{:.6}", percentile(values.clone(), 0.99)),
        format!("{:.6}", values.iter().copied().fold(0.0, f64::max)),
    ])?;
    Ok(())
}

fn write_work_stats_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["metric", "avg", "p50", "p90", "p95", "p99", "max"])?;
    write_usize_stats(
        &mut writer,
        "mask_pixels",
        records.iter().map(|record| record.mask_pixels),
    )?;
    write_usize_stats(
        &mut writer,
        "mask_density_x10000",
        records.iter().map(|record| record.mask_density_x10000()),
    )?;
    write_usize_stats(
        &mut writer,
        "direct_active_cells",
        records.iter().map(|record| record.direct_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "direct_active_indices",
        records.iter().map(|record| record.direct_active_indices),
    )?;
    write_usize_stats(
        &mut writer,
        "cc_run_count",
        records.iter().map(|record| record.cc_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_run_count",
        records.iter().map(|record| record.trace_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_binary_run_count",
        records.iter().map(|record| record.trace_binary_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_fused_run_count",
        records.iter().map(|record| record.trace_fused_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_touched_root_count",
        records.iter().map(|record| record.trace_touched_root_count),
    )?;
    write_usize_stats(
        &mut writer,
        "compact_run_count",
        records.iter().map(|record| record.compact_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_count",
        records.iter().map(|record| record.trace_roi_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_sum",
        records.iter().map(|record| record.trace_roi_area_sum),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_avg",
        records.iter().map(|record| record.trace_roi_area_avg()),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_max",
        records.iter().map(|record| record.trace_roi_area_max),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_frame_coverage_x10000",
        records
            .iter()
            .map(|record| record.trace_roi_frame_coverage_x10000()),
    )?;
    write_usize_stats(
        &mut writer,
        "roi_quad_count_after_dedup",
        records
            .iter()
            .map(|record| record.roi_quad_count_after_dedup),
    )?;
    write_usize_stats(
        &mut writer,
        "primary_variant_quad_count",
        records
            .iter()
            .map(|record| record.primary_variant_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "supplemental_decode_quad_count",
        records
            .iter()
            .map(|record| record.supplemental_decode_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "candidate_quads_total",
        records.iter().map(|record| record.candidate_quads_total()),
    )?;
    write_usize_stats(
        &mut writer,
        "candidate_quads_per_detection_x100",
        records
            .iter()
            .map(|record| record.candidate_quads_per_detection_x100()),
    )?;
    writer.flush()?;
    Ok(())
}

fn write_usize_stats(
    writer: &mut csv::Writer<File>,
    name: &str,
    values: impl Iterator<Item = usize>,
) -> Result<(), Box<dyn Error>> {
    let values = values.map(|value| value as f64).collect::<Vec<_>>();
    writer.write_record([
        name.to_string(),
        format!("{:.3}", avg(&values)),
        format!("{:.3}", percentile(values.clone(), 0.50)),
        format!("{:.3}", percentile(values.clone(), 0.90)),
        format!("{:.3}", percentile(values.clone(), 0.95)),
        format!("{:.3}", percentile(values.clone(), 0.99)),
        format!("{:.3}", values.iter().copied().fold(0.0, f64::max)),
    ])?;
    Ok(())
}

fn print_run_report(records: &[RunRecord], output_dir: &Path) {
    println!("frames={}", records.len());
    println!(
        "total_detections={}",
        records
            .iter()
            .map(|record| record.detections)
            .sum::<usize>()
    );
    println!("output_dir={}", output_dir.display());
    for record in records.iter().take(10) {
        println!(
            "frame,{},{},{:.3}",
            record.label,
            record.detections,
            ms(record.detect)
        );
    }
}

fn add_label_bar(image: RgbImage, label: &str) -> RgbImage {
    let bar_h = 24;
    let mut out = RgbImage::from_pixel(image.width(), image.height() + bar_h, Rgb([20, 20, 20]));
    imageops::replace(&mut out, &image, 0, bar_h as i64);
    draw_text(&mut out, 6, 6, label, Rgb([255, 255, 255]), 1);
    out
}

fn write_contact_sheet(
    images: &[RgbImage],
    columns: u32,
    thumb_width: u32,
    path: &Path,
) -> Result<(), Box<dyn Error>> {
    if images.is_empty() {
        return Ok(());
    }
    let thumbs = images
        .iter()
        .map(|image| {
            let height = ((image.height() as f32) * (thumb_width as f32 / image.width() as f32))
                .round()
                .max(1.0) as u32;
            imageops::resize(image, thumb_width, height, imageops::FilterType::Lanczos3)
        })
        .collect::<Vec<_>>();
    let row_count = (thumbs.len() as u32).div_ceil(columns);
    let mut row_heights = Vec::with_capacity(row_count as usize);
    for row in 0..row_count {
        let start = (row * columns) as usize;
        let end = ((row + 1) * columns).min(thumbs.len() as u32) as usize;
        row_heights.push(
            thumbs[start..end]
                .iter()
                .map(RgbImage::height)
                .max()
                .unwrap_or(1),
        );
    }
    let sheet_height = row_heights.iter().sum::<u32>();
    let mut sheet = RgbImage::from_pixel(columns * thumb_width, sheet_height, Rgb([20, 20, 20]));
    let mut y = 0;
    for (row, row_h) in row_heights.iter().copied().enumerate() {
        for col in 0..columns as usize {
            let index = row * columns as usize + col;
            if let Some(thumb) = thumbs.get(index) {
                imageops::replace(
                    &mut sheet,
                    thumb,
                    (col as u32 * thumb_width) as i64,
                    y as i64,
                );
            }
        }
        y += row_h;
    }
    sheet.save(path)?;
    Ok(())
}

fn draw_text(image: &mut RgbImage, x: u32, y: u32, text: &str, color: Rgb<u8>, scale: u32) {
    let mut cursor_x = x;
    for ch in text.chars() {
        if let Some(glyph) = BASIC_FONTS.get(ch) {
            for (gy, row) in glyph.iter().enumerate() {
                for gx in 0..8 {
                    if (row >> gx) & 1 == 1 {
                        fill_rect(
                            image,
                            cursor_x + gx * scale,
                            y + gy as u32 * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
        cursor_x += 8 * scale + scale;
    }
}

fn fill_rect(image: &mut RgbImage, x: u32, y: u32, width: u32, height: u32, color: Rgb<u8>) {
    for yy in y..(y + height).min(image.height()) {
        for xx in x..(x + width).min(image.width()) {
            image.put_pixel(xx, yy, color);
        }
    }
}

fn us(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1_000_000.0)
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn avg(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn percentile(mut values: Vec<f64>, percentile: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    if values.len() == 1 {
        return values[0];
    }
    let pos = (values.len() - 1) as f64 * percentile;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    if lo == hi {
        values[lo]
    } else {
        values[lo] * (hi as f64 - pos) + values[hi] * (pos - lo as f64)
    }
}
