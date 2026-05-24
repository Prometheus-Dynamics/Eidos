use std::{
    fs,
    fs::File,
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::Instant,
};

use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoDictionaryKind, ArucoQuads, BitGridSampleMode,
    BitGridSamplerConfig, DecodeQuadsArgs, QuadDetectionDecoder, QuadDetectionDecoderConfig,
    dictionary,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution};
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    CandidateQuadFinder, CandidateQuadFinderConfig, CandidateQuadFinderRoiArgs,
};
use eidos_frame::FrameRoi;
use eidos_mask::{
    BinaryRun, BoxLocalHighPassThreshold, BoxLocalHighPassThresholdConfig, ConnectedComponents,
    ConnectedComponentsAlgorithm, ConnectedComponentsArgs, RunImage, ThresholdArgs,
};
#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    max_frames: Option<usize>,
    min_width: u32,
    min_height: u32,
    min_area: u32,
    max_area: u32,
    min_extent_percent: u32,
    rescue_min_extent_percent: Option<u32>,
    rescue_min_side: u32,
    rescue_min_area: u32,
    max_extent_percent: u32,
    min_aspect_x100: u32,
    max_aspect_x100: u32,
    roi_pad: u32,
    roi_pad_max: u32,
    roi_pad_divisor: u32,
    rescue_roi_pad: Option<u32>,
    rescue_roi_pad_max: Option<u32>,
    rescue_roi_pad_divisor: Option<u32>,
    mask_radius: usize,
    mask_offset: i16,
    mask_row_bands: usize,
    quad_dp_fraction_x1000: u32,
    decode_threshold: u8,
    decode_border_bits: u8,
    decode_sample_mode: BitGridSampleMode,
    decode_corrections: Option<u8>,
    mask_mode: MaskMode,
    skip_baseline: bool,
    raw_rgb_stage: Option<OutputStage>,
}

struct VideoWriter {
    child: Child,
    fifo: PathBuf,
    writer: BufWriter<File>,
}

enum InputSource {
    Video {
        child: Child,
        stdout: std::process::ChildStdout,
    },
    RawGray {
        reader: std::io::BufReader<std::fs::File>,
    },
}

#[derive(Clone, Copy)]
enum MaskMode {
    AdaptiveMean,
    BoxLocalHighPass,
}

#[derive(Clone, Copy)]
enum OutputStage {
    Regions,
    Threshold,
    ThresholdRegions,
    Detections,
}

type HighPassRunBand = (BoxLocalHighPassThreshold, Vec<BinaryRun>);

fn new_high_pass_run_bands(args: Args) -> Vec<HighPassRunBand> {
    let band_count = args.mask_row_bands.max(1);
    (0..band_count)
        .map(|_| {
            (
                BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
                    radius: args.mask_radius,
                    dark_contrast: args.mask_offset,
                }),
                Vec::new(),
            )
        })
        .collect()
}

#[cfg(feature = "rayon")]
fn apply_high_pass_runs_row_bands(
    args: Args,
    src: &FrameLease,
    dst: &mut RunImage,
    bands: &mut [HighPassRunBand],
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    if band_count <= 1 {
        if let Some((threshold, _)) = bands.first_mut() {
            threshold.apply_runs(src, dst)?;
            return Ok(());
        }
    }

    let band_height = args.height.div_ceil(band_count).max(1);
    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, runs))| {
            runs.clear();
            let row_start = band_index.saturating_mul(band_height).min(args.height);
            let row_end = row_start.saturating_add(band_height).min(args.height);
            if row_start < row_end {
                runs.reserve(
                    args.width
                        .saturating_mul(row_end - row_start)
                        .saturating_div(32),
                );
                threshold.apply_runs_range(src, runs, row_start, row_end)?;
            }
            Ok::<(), eidos_core::EidosError>(())
        })?;

    let total_runs = bands[..band_count]
        .iter()
        .map(|(_, runs)| runs.len())
        .sum::<usize>();
    dst.reset_dimensions(args.width as u32, args.height as u32);
    dst.reserve_runs(total_runs);
    dst.rebuild_from_sorted_runs(
        args.width as u32,
        args.height as u32,
        bands[..band_count]
            .iter()
            .flat_map(|(_, runs)| runs.iter().copied()),
    )?;
    Ok(())
}

#[cfg(not(feature = "rayon"))]
fn apply_high_pass_runs_row_bands(
    _args: Args,
    _src: &FrameLease,
    _dst: &mut RunImage,
    _bands: &mut [HighPassRunBand],
) -> Result<(), Box<dyn std::error::Error>> {
    Err("--mask-row-bands for box-high-pass requires the rayon feature".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let video = arg_value(&raw, "--video").map(PathBuf::from);
    let raw_gray = arg_value(&raw, "--raw-gray").map(PathBuf::from);
    if video.is_some() == raw_gray.is_some() {
        return Err("provide exactly one of --video or --raw-gray".into());
    }
    let out_dir = arg_value(&raw, "--out-dir")
        .map(PathBuf::from)
        .ok_or("--out-dir is required")?;
    let args = Args {
        width: arg_value(&raw, "--width")
            .ok_or("--width is required")?
            .parse()?,
        height: arg_value(&raw, "--height")
            .ok_or("--height is required")?
            .parse()?,
        max_frames: arg_value(&raw, "--max-frames")
            .map(|value| value.parse())
            .transpose()?,
        min_width: arg_value(&raw, "--min-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(20),
        min_height: arg_value(&raw, "--min-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(20),
        min_area: arg_value(&raw, "--min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(300),
        max_area: arg_value(&raw, "--max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(u32::MAX),
        min_extent_percent: arg_value(&raw, "--min-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(15),
        rescue_min_extent_percent: arg_value(&raw, "--rescue-min-extent-percent")
            .map(|value| value.parse())
            .transpose()?,
        rescue_min_side: arg_value(&raw, "--rescue-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        rescue_min_area: arg_value(&raw, "--rescue-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        max_extent_percent: arg_value(&raw, "--max-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(90),
        min_aspect_x100: arg_value(&raw, "--min-aspect-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        max_aspect_x100: arg_value(&raw, "--max-aspect-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(300),
        roi_pad: arg_value(&raw, "--roi-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        roi_pad_max: arg_value(&raw, "--roi-pad-max")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        roi_pad_divisor: arg_value(&raw, "--roi-pad-divisor")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8),
        rescue_roi_pad: arg_value(&raw, "--rescue-roi-pad")
            .map(|value| value.parse())
            .transpose()?,
        rescue_roi_pad_max: arg_value(&raw, "--rescue-roi-pad-max")
            .map(|value| value.parse())
            .transpose()?,
        rescue_roi_pad_divisor: arg_value(&raw, "--rescue-roi-pad-divisor")
            .map(|value| value.parse())
            .transpose()?,
        mask_radius: arg_value(&raw, "--mask-radius")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(ArucoMaskPrepConfig::default().adaptive.radius),
        mask_offset: arg_value(&raw, "--mask-offset")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(ArucoMaskPrepConfig::default().adaptive.offset),
        mask_row_bands: arg_value(&raw, "--mask-row-bands")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        quad_dp_fraction_x1000: arg_value(&raw, "--quad-dp-fraction-x1000")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(CandidateQuadFinderConfig::default().douglas_peucker_fraction_x1000),
        decode_threshold: arg_value(&raw, "--decode-threshold")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(128),
        decode_border_bits: arg_value(&raw, "--decode-border-bits")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        decode_sample_mode: parse_decode_sample_mode(
            &arg_value(&raw, "--decode-sample-mode").unwrap_or_else(|| "point".to_string()),
        )?,
        decode_corrections: arg_value(&raw, "--decode-corrections")
            .map(|value| value.parse())
            .transpose()?,
        mask_mode: match arg_value(&raw, "--mask-mode")
            .unwrap_or_else(|| "adaptive-mean".to_string())
            .as_str()
        {
            "adaptive-mean" | "adaptive_mean" => MaskMode::AdaptiveMean,
            "box-high-pass" | "box_high_pass" | "high-pass" | "high_pass" => {
                MaskMode::BoxLocalHighPass
            }
            _ => return Err("--mask-mode must be adaptive-mean or box-high-pass".into()),
        },
        skip_baseline: flag_present(&raw, "--skip-baseline"),
        raw_rgb_stage: arg_value(&raw, "--raw-rgb-stage")
            .map(|value| parse_output_stage(&value))
            .transpose()?,
    };
    let fps = arg_value(&raw, "--fps").unwrap_or_else(|| "30".to_string());
    fs::create_dir_all(&out_dir)?;

    let frame_pixels = args.width.saturating_mul(args.height);
    let rgb_bytes = frame_pixels.saturating_mul(3);
    if rgb_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }

    let mut input = open_input(video, raw_gray)?;
    let mut raw_stdout = args
        .raw_rgb_stage
        .map(|_| std::io::BufWriter::new(std::io::stdout().lock()));
    let mut regions_writer = if args.raw_rgb_stage.is_none() {
        Some(spawn_video_writer(
            &out_dir.join("01_regions_overlay.mp4"),
            args.width,
            args.height,
            &fps,
        )?)
    } else {
        None
    };
    let mut threshold_writer = if args.raw_rgb_stage.is_none() {
        Some(spawn_video_writer(
            &out_dir.join("02_threshold_mask.mp4"),
            args.width,
            args.height,
            &fps,
        )?)
    } else {
        None
    };
    let mut threshold_regions_writer = if args.raw_rgb_stage.is_none() {
        Some(spawn_video_writer(
            &out_dir.join("03_threshold_regions_overlay.mp4"),
            args.width,
            args.height,
            &fps,
        )?)
    } else {
        None
    };
    let mut detections_writer = if args.raw_rgb_stage.is_none() {
        Some(spawn_video_writer(
            &out_dir.join("04_final_detections_overlay.mp4"),
            args.width,
            args.height,
            &fps,
        )?)
    } else {
        None
    };

    let mut rgb = vec![0u8; rgb_bytes];
    let mut gray = vec![0u8; frame_pixels];
    let mut mask_rgb = vec![0u8; rgb_bytes];
    let mut src = luma_frame(args.width, args.height)?;
    let mut mask = mask_frame(args.width, args.height)?;
    let mut run_image = RunImage::new(args.width as u32, args.height as u32);
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut ccl = ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_width: args.min_width,
        min_height: args.min_height,
        min_points: 4,
        contour_algorithm: eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        douglas_peucker_fraction_x1000: args.quad_dp_fraction_x1000,
        ..CandidateQuadFinderConfig::default()
    });
    let mut high_pass_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: args.mask_radius,
        dark_contrast: args.mask_offset,
    });
    let mut high_pass_run_bands = new_high_pass_run_bands(args);
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut decoder = QuadDetectionDecoder::new_with_config(
        dictionary,
        QuadDetectionDecoderConfig {
            max_correction_bits: args
                .decode_corrections
                .unwrap_or(dictionary.max_correction_bits),
            sampler: BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: args.decode_threshold,
                border_bits: args.decode_border_bits,
                sample_mode: args.decode_sample_mode,
            },
        },
    );
    let mut roi_quads = ArucoQuads::default();
    let mut detections = ArucoDetections::default();
    let mut baseline_config = ArucoDetectorConfig::default();
    baseline_config.dictionary = ArucoDictionaryKind::AprilTag36h11;
    baseline_config.max_correction_bits = dictionary.max_correction_bits;
    baseline_config.quads.contour_algorithm =
        eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing;
    let mut baseline = (!args.skip_baseline).then(|| ArucoDetector::new(baseline_config));

    let mut frames = 0usize;
    let mut component_detection_frames = 0usize;
    let mut component_detection_total = 0usize;
    let mut baseline_detection_total = 0usize;
    let start = Instant::now();
    loop {
        if !read_frame(&mut input, &mut rgb, &mut gray)? {
            break;
        }
        copy_gray_to_frame(&gray, &mut src)?;

        if let Some(baseline) = &mut baseline {
            let baseline_output = baseline.apply_with_report(src.as_frame())?;
            baseline_detection_total =
                baseline_detection_total.saturating_add(baseline_output.detections.items.len());
        }

        match args.mask_mode {
            MaskMode::AdaptiveMean => {
                if args.mask_row_bands != 1 {
                    return Err("--mask-row-bands currently applies only to box-high-pass".into());
                }
                mask_prep.apply(ArucoMaskPrepArgs {
                    src: src.as_frame(),
                    dst: &mut mask,
                })?;
                ccl.apply_without_label_image(ConnectedComponentsArgs { mask: &mask })?;
            }
            MaskMode::BoxLocalHighPass => {
                if args.mask_row_bands == 1 {
                    high_pass_threshold.apply(ThresholdArgs {
                        src: src.as_frame(),
                        dst: &mut mask,
                    })?;
                    ccl.apply_without_label_image(ConnectedComponentsArgs { mask: &mask })?;
                } else {
                    apply_high_pass_runs_row_bands(
                        args,
                        src.as_frame(),
                        &mut run_image,
                        &mut high_pass_run_bands,
                    )?;
                    run_image.write_mask(&mut mask)?;
                    ccl.apply_run_image_without_label_image(&run_image)?;
                }
            }
        }
        mask_to_rgb(&mask, args.width, args.height, &mut mask_rgb)?;
        roi_quads.items.clear();
        let survivors = ccl
            .components()
            .items
            .iter()
            .copied()
            .filter(|component| component_passes(*component, args))
            .collect::<Vec<_>>();
        for component in &survivors {
            let roi = component_roi(*component, args);
            let (quads, _) =
                quad_finder.apply_roi(CandidateQuadFinderRoiArgs { mask: &mask, roi })?;
            roi_quads.items.extend(quads.items.iter().copied());
        }
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: src.as_frame(),
                quads: &roi_quads,
            },
            &mut detections,
        )?;

        if !detections.items.is_empty() {
            component_detection_frames = component_detection_frames.saturating_add(1);
        }
        component_detection_total =
            component_detection_total.saturating_add(detections.items.len());

        let mut regions_overlay = rgb.clone();
        for component in &survivors {
            draw_rect(
                &mut regions_overlay,
                args.width,
                args.height,
                component_roi(*component, args),
                [0, 255, 0],
            );
        }
        let mut threshold_regions = mask_rgb.clone();
        for component in &survivors {
            draw_rect(
                &mut threshold_regions,
                args.width,
                args.height,
                component_roi(*component, args),
                [0, 255, 0],
            );
        }
        let mut detections_overlay = rgb.clone();
        draw_detections(
            &mut detections_overlay,
            args.width,
            args.height,
            &detections.items,
        );

        if let Some(stage) = args.raw_rgb_stage {
            let frame = match stage {
                OutputStage::Regions => &regions_overlay,
                OutputStage::Threshold => &mask_rgb,
                OutputStage::ThresholdRegions => &threshold_regions,
                OutputStage::Detections => &detections_overlay,
            };
            raw_stdout
                .as_mut()
                .expect("raw stdout writer missing")
                .write_all(frame)?;
        } else {
            regions_writer
                .as_mut()
                .expect("regions writer missing")
                .write_frame(&regions_overlay)?;
            threshold_writer
                .as_mut()
                .expect("threshold writer missing")
                .write_frame(&mask_rgb)?;
            threshold_regions_writer
                .as_mut()
                .expect("threshold regions writer missing")
                .write_frame(&threshold_regions)?;
            detections_writer
                .as_mut()
                .expect("detections writer missing")
                .write_frame(&detections_overlay)?;
        }

        frames = frames.saturating_add(1);
        if args.max_frames.is_some_and(|max| frames >= max) {
            break;
        }
    }
    let input_status = input.finish(args.max_frames.is_none())?;
    if let Some(mut writer) = raw_stdout {
        writer.flush()?;
    }
    let regions_status = finish_optional_writer(regions_writer)?;
    let threshold_status = finish_optional_writer(threshold_writer)?;
    let threshold_regions_status = finish_optional_writer(threshold_regions_writer)?;
    let detections_status = finish_optional_writer(detections_writer)?;
    if !input_status && args.max_frames.is_none() {
        return Err(format!("input ffmpeg failed with {input_status}").into());
    }
    for (label, status) in [
        ("regions overlay", regions_status),
        ("threshold mask", threshold_status),
        ("threshold regions", threshold_regions_status),
        ("detections overlay", detections_status),
    ] {
        let Some(status) = status else {
            continue;
        };
        if !status.success() {
            return Err(format!("{label} ffmpeg failed with {status}").into());
        }
    }

    eprintln!(
        "frames={frames} elapsed={:.2?} component_detections={} component_detection_frames={} baseline_detections={} out_dir={}",
        start.elapsed(),
        component_detection_total,
        component_detection_frames,
        baseline_detection_total,
        out_dir.display()
    );
    Ok(())
}

fn finish_optional_writer(
    writer: Option<VideoWriter>,
) -> Result<Option<std::process::ExitStatus>, Box<dyn std::error::Error>> {
    if let Some(writer) = writer {
        Ok(Some(writer.finish()?))
    } else {
        Ok(None)
    }
}

fn open_input(
    video: Option<PathBuf>,
    raw_gray: Option<PathBuf>,
) -> Result<InputSource, Box<dyn std::error::Error>> {
    if let Some(path) = video {
        let mut child = Command::new("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(path)
            .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
            .stdout(Stdio::piped())
            .spawn()?;
        let stdout = child.stdout.take().ok_or("failed to open ffmpeg stdout")?;
        Ok(InputSource::Video { child, stdout })
    } else if let Some(path) = raw_gray {
        Ok(InputSource::RawGray {
            reader: std::io::BufReader::new(std::fs::File::open(path)?),
        })
    } else {
        Err("input source missing".into())
    }
}

fn read_frame(
    input: &mut InputSource,
    rgb: &mut [u8],
    gray: &mut [u8],
) -> Result<bool, Box<dyn std::error::Error>> {
    match input {
        InputSource::Video { stdout, .. } => match stdout.read_exact(rgb) {
            Ok(()) => {
                rgb_to_gray(rgb, gray);
                Ok(true)
            }
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => Ok(false),
            Err(err) => Err(err.into()),
        },
        InputSource::RawGray { reader } => match reader.read_exact(gray) {
            Ok(()) => {
                gray_to_rgb(gray, rgb);
                Ok(true)
            }
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => Ok(false),
            Err(err) => Err(err.into()),
        },
    }
}

impl InputSource {
    fn finish(self, require_success: bool) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            InputSource::Video { mut child, .. } => {
                if !require_success {
                    let _ = child.kill();
                }
                Ok(child.wait()?.success())
            }
            InputSource::RawGray { .. } => Ok(true),
        }
    }
}

fn spawn_video_writer(
    out: &Path,
    width: usize,
    height: usize,
    fps: &str,
) -> Result<VideoWriter, Box<dyn std::error::Error>> {
    let fifo = out.with_extension("rgb24.fifo");
    let _ = fs::remove_file(&fifo);
    let status = Command::new("mkfifo").arg(&fifo).status()?;
    if !status.success() {
        return Err(format!("mkfifo failed with {status}").into());
    }
    let child = Command::new("ffmpeg")
        .args(["-v", "error", "-y"])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24"])
        .args(["-s", &format!("{width}x{height}")])
        .args(["-r", fps])
        .arg("-i")
        .arg(&fifo)
        .args(["-an", "-c:v", "libx264", "-pix_fmt", "yuv420p"])
        .arg(out)
        .spawn()?;
    let writer = BufWriter::new(File::create(&fifo)?);
    Ok(VideoWriter {
        child,
        fifo,
        writer,
    })
}

impl VideoWriter {
    fn write_frame(&mut self, rgb: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        self.writer.write_all(rgb)?;
        Ok(())
    }

    fn finish(mut self) -> Result<std::process::ExitStatus, Box<dyn std::error::Error>> {
        self.writer.flush()?;
        drop(self.writer);
        let status = self.child.wait()?;
        let _ = fs::remove_file(&self.fifo);
        Ok(status)
    }
}

fn rgb_to_gray(rgb: &[u8], gray: &mut [u8]) {
    for (pixel, dst) in rgb.chunks_exact(3).zip(gray.iter_mut()) {
        let r = pixel[0] as u16;
        let g = pixel[1] as u16;
        let b = pixel[2] as u16;
        *dst = ((77 * r + 150 * g + 29 * b + 128) >> 8) as u8;
    }
}

fn gray_to_rgb(gray: &[u8], rgb: &mut [u8]) {
    for (value, pixel) in gray.iter().copied().zip(rgb.chunks_exact_mut(3)) {
        pixel[0] = value;
        pixel[1] = value;
        pixel[2] = value;
    }
}

fn draw_detections(rgb: &mut [u8], width: usize, height: usize, detections: &[ArucoDetection2d]) {
    for detection in detections {
        for edge in 0..4 {
            let a = detection.quad.corners[edge];
            let b = detection.quad.corners[(edge + 1) & 3];
            draw_line(rgb, width, height, a.x, a.y, b.x, b.y, [255, 0, 0]);
            draw_line(rgb, width, height, a.x + 1, a.y, b.x + 1, b.y, [255, 0, 0]);
        }
    }
}

fn draw_rect(rgb: &mut [u8], width: usize, height: usize, roi: FrameRoi, color: [u8; 3]) {
    let x0 = roi.x as i32;
    let y0 = roi.y as i32;
    let x1 = roi.x.saturating_add(roi.width.saturating_sub(1)) as i32;
    let y1 = roi.y.saturating_add(roi.height.saturating_sub(1)) as i32;
    draw_line(rgb, width, height, x0, y0, x1, y0, color);
    draw_line(rgb, width, height, x1, y0, x1, y1, color);
    draw_line(rgb, width, height, x1, y1, x0, y1, color);
    draw_line(rgb, width, height, x0, y1, x0, y0, color);
}

fn draw_line(
    rgb: &mut [u8],
    width: usize,
    height: usize,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    color: [u8; 3],
) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put_pixel(rgb, width, height, x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = err.saturating_mul(2);
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn put_pixel(rgb: &mut [u8], width: usize, height: usize, x: i32, y: i32, color: [u8; 3]) {
    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
        return;
    }
    let offset = (y as usize * width + x as usize) * 3;
    rgb[offset..offset + 3].copy_from_slice(&color);
}

fn component_roi(component: eidos_mask::Component, args: Args) -> FrameRoi {
    let pad = component_roi_pad(component, args);
    let x0 = component.min_x.saturating_sub(pad);
    let y0 = component.min_y.saturating_sub(pad);
    let x1 = component
        .max_x
        .saturating_add(pad)
        .min(args.width.saturating_sub(1) as u32);
    let y1 = component
        .max_y
        .saturating_add(pad)
        .min(args.height.saturating_sub(1) as u32);
    FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    }
}

fn component_roi_pad(component: eidos_mask::Component, args: Args) -> u32 {
    let rescue_only = component_is_rescue_only(component, args);
    let min_pad = if rescue_only {
        args.rescue_roi_pad.unwrap_or(args.roi_pad)
    } else {
        args.roi_pad
    };
    let max_pad = if rescue_only {
        args.rescue_roi_pad_max.unwrap_or(args.roi_pad_max)
    } else {
        args.roi_pad_max
    }
    .max(min_pad);
    let divisor = if rescue_only {
        args.rescue_roi_pad_divisor.unwrap_or(args.roi_pad_divisor)
    } else {
        args.roi_pad_divisor
    }
    .max(1);
    let dynamic = component.width().min(component.height()) / divisor;
    dynamic.clamp(min_pad, max_pad)
}

fn component_passes(component: eidos_mask::Component, args: Args) -> bool {
    let width = component.width();
    let height = component.height();
    if width < args.min_width || height < args.min_height {
        return false;
    }
    if component.area < args.min_area || component.area > args.max_area {
        return false;
    }
    let extent_percent = component_extent_percent(component);
    if extent_percent < args.min_extent_percent
        && !component_passes_rescue(component, args, extent_percent)
    {
        return false;
    }
    if extent_percent > args.max_extent_percent {
        return false;
    }
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    aspect_x100 >= args.min_aspect_x100 && aspect_x100 <= args.max_aspect_x100
}

fn component_extent_percent(component: eidos_mask::Component) -> u32 {
    let bbox_area = component.width().saturating_mul(component.height()).max(1);
    component.area.saturating_mul(100) / bbox_area
}

fn component_passes_rescue(
    component: eidos_mask::Component,
    args: Args,
    extent_percent: u32,
) -> bool {
    let Some(rescue_min_extent) = args.rescue_min_extent_percent else {
        return false;
    };
    extent_percent >= rescue_min_extent
        && component.width().min(component.height()) >= args.rescue_min_side
        && component.area >= args.rescue_min_area
}

fn component_is_rescue_only(component: eidos_mask::Component, args: Args) -> bool {
    let extent_percent = component_extent_percent(component);
    extent_percent < args.min_extent_percent
        && component_passes_rescue(component, args, extent_percent)
}

fn mask_to_rgb(
    mask: &MaskFrame,
    width: usize,
    height: usize,
    rgb: &mut [u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let rows = mask.as_frame().visible_rows(0)?;
    for y in 0..height {
        let row = rows.row(y).ok_or("missing mask row")?;
        for x in 0..width {
            let value = if row.data()[x] == 0 { 0 } else { 255 };
            let offset = (y * width + x) * 3;
            rgb[offset] = value;
            rgb[offset + 1] = value;
            rgb[offset + 2] = value;
        }
    }
    Ok(())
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

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

fn flag_present(args: &[String], name: &str) -> bool {
    args.iter().any(|arg| arg == name)
}

fn parse_decode_sample_mode(value: &str) -> Result<BitGridSampleMode, Box<dyn std::error::Error>> {
    match value {
        "point" | "single" => Ok(BitGridSampleMode::Point),
        "cross5" | "cross-5" | "cross" => Ok(BitGridSampleMode::Cross5Mean),
        "mean3x3" | "mean-3x3" | "3x3" => Ok(BitGridSampleMode::Mean3x3),
        "mean3x3-otsu" | "mean3x3_otsu" | "otsu" => Ok(BitGridSampleMode::Mean3x3Otsu),
        "mean3x3-border" | "mean3x3_border" | "border-adaptive" | "border_adaptive" => {
            Ok(BitGridSampleMode::Mean3x3BorderAdaptive)
        }
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3" | "border_sweep3" => {
            Ok(BitGridSampleMode::Mean3x3BorderSweep3)
        }
        "mean3x3-minmax" | "mean3x3_minmax" | "minmax" | "min-max" => {
            Ok(BitGridSampleMode::Mean3x3MinMax)
        }
        "mean3x3-sweep5" | "mean3x3_sweep5" | "sweep5" | "threshold-sweep5" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep5)
        }
        "mean3x3-sweep7" | "mean3x3_sweep7" | "sweep7" | "threshold-sweep7" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep7)
        }
        "mean3x3-best-hamming" | "mean3x3_best_hamming" | "best-hamming" | "best_hamming" => {
            Ok(BitGridSampleMode::Mean3x3BestHamming)
        }
        _ => Err("--decode-sample-mode is not recognized".into()),
    }
}

fn parse_output_stage(value: &str) -> Result<OutputStage, Box<dyn std::error::Error>> {
    match value {
        "regions" | "regions-overlay" | "regions_overlay" => Ok(OutputStage::Regions),
        "threshold" | "threshold-mask" | "threshold_mask" => Ok(OutputStage::Threshold),
        "threshold-regions" | "threshold_regions" => Ok(OutputStage::ThresholdRegions),
        "detections" | "detections-overlay" | "detections_overlay" => Ok(OutputStage::Detections),
        _ => Err(
            "--raw-rgb-stage must be regions, threshold, threshold-regions, or detections".into(),
        ),
    }
}
