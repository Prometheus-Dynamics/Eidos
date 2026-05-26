use eidos_aruco::{
    dictionary, ArucoDetections, ArucoDictionaryKind, ArucoQuads, DecodeQuadsArgs,
    QuadDetectionDecoder,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution, Rgba8};
use eidos_detectors::aruco::{
    ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, CandidateQuadFinder,
    CandidateQuadFinderArgs,
};
use eidos_draw::{DetectionDrawArgs, DetectionDrawer, DrawArgs, DrawConfig, DrawPrimitive};
use std::error::Error;
use std::time::{Duration, Instant};
use styx::extras::preview_window::PreviewWindow;
use styx::prelude::{
    probe_all, BackendKind, CameraRequest, Codec, MjpegDecoder, ProbedDevice, RecvOutcome,
    SelectedCamera, StyxConfig,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let selected = select_first_camera(args.width, args.height)?;
    let mode = selected.mode.format;
    let capture_bytes = mode
        .code
        .estimated_frame_bytes(
            mode.resolution.width.get() as usize,
            mode.resolution.height.get() as usize,
        )
        .unwrap_or_else(|| {
            (mode.resolution.width.get() as usize)
                .saturating_mul(mode.resolution.height.get() as usize)
                .saturating_mul(3)
        })
        .max(1);

    let selected = SelectedCamera {
        config: Some(
            StyxConfig::new()
                .capture_queue_depth(1)
                .capture_pool(3, capture_bytes, 3),
        ),
        ..selected
    };
    let handle = selected.start()?;
    let active_mode = handle.mode().clone();
    let active_format = active_mode.format;
    let active_res = active_format.resolution;
    println!(
        "opened camera backend={:?} mode={} {}x{} interval={:?}",
        handle.backend(),
        active_format.code,
        active_res.width,
        active_res.height,
        handle.interval()
    );
    println!("detector dictionary=AprilTag16h5; close the window to print the timing report");
    println!(
        "4-grid: top-left=input top-right=threshold bottom-left=candidate-quads bottom-right=decoded; decoded corners red=0 cyan=1 yellow=2 magenta=3"
    );

    let mut preview = PreviewWindow::new(
        "Eidos ArUco AprilTag16h5 realtime 4-grid",
        active_res.width.get().saturating_mul(2),
        active_res.height.get().saturating_mul(2),
    )?;

    let dict = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let detector_config = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::AprilTag16h5,
        max_correction_bits: dict.max_correction_bits,
        ..ArucoDetectorConfig::default()
    };
    let mut mask_prep = ArucoMaskPrep::new(detector_config.mask);
    let mut quad_finder = CandidateQuadFinder::new(detector_config.quads);
    let mut decoder = QuadDetectionDecoder::new(dict, detector_config.max_correction_bits);
    let mut detections = ArucoDetections::default();
    let mut candidate_quads = ArucoQuads::default();
    let mut mask_frame = None;
    let mut source_display_frame = None;
    let mut mask_display_frame = None;
    let mut quads_display_frame = None;
    let mut detections_display_frame = None;
    let mut grid_display_frame = None;
    let mut detect_input_frame = None;
    let mut detect_plane_scratch = Vec::new();
    let mut detector_stats = TimingStats::default();
    let mut capture_frames = 0usize;
    let mut skipped_frames = 0usize;
    let mut decode_errors = 0usize;
    let mut detect_errors = 0usize;
    let mut display_errors = 0usize;
    let mut status_timer = Instant::now();
    let mjpg_decoder = MjpegDecoder::new_for_input(FourCc::MJPG, FourCc::RG24);
    let jpeg_decoder = MjpegDecoder::new_for_input(FourCc::JPEG, FourCc::RG24);
    let run_start = Instant::now();
    let mut detection_drawer = DetectionDrawer::new(Rgba8::GREEN, DrawConfig::default());

    while preview.is_open() && args.max_frames.is_none_or(|max| capture_frames < max) {
        match handle.recv_blocking(Duration::from_millis(10)) {
            RecvOutcome::Data(frame) => {
                capture_frames += 1;
                let detect_frame_storage;
                let detect_frame = if frame.meta().format.code == FourCc::MJPG {
                    match mjpg_decoder.process(frame) {
                        Ok(decoded) => {
                            detect_frame_storage = decoded;
                            &detect_frame_storage
                        }
                        Err(err) => {
                            decode_errors += 1;
                            eprintln!("MJPG decode failed: {err}");
                            continue;
                        }
                    }
                } else if frame.meta().format.code == FourCc::JPEG {
                    match jpeg_decoder.process(frame) {
                        Ok(decoded) => {
                            detect_frame_storage = decoded;
                            &detect_frame_storage
                        }
                        Err(err) => {
                            decode_errors += 1;
                            eprintln!("JPEG decode failed: {err}");
                            continue;
                        }
                    }
                } else {
                    match materialize_detection_frame(
                        &frame,
                        &mut detect_input_frame,
                        &mut detect_plane_scratch,
                    ) {
                        Ok(host_frame) => host_frame,
                        Err(err) => {
                            detect_errors += 1;
                            eprintln!("materialize failed for {}: {err}", frame.meta().format.code);
                            continue;
                        }
                    }
                };

                detections.items.clear();
                candidate_quads.items.clear();
                let detect_start = Instant::now();
                let detect_result = (|| -> Result<(), Box<dyn Error>> {
                    let mask = ensure_mask_frame(&mut mask_frame, detect_frame)?;
                    mask_prep.apply(ArucoMaskPrepArgs {
                        src: detect_frame,
                        dst: mask,
                    })?;
                    let (quads, _) = quad_finder.apply(CandidateQuadFinderArgs { mask })?;
                    candidate_quads.items.extend(quads.items.iter().copied());
                    decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: detect_frame,
                            quads,
                        },
                        &mut detections,
                    )?;
                    Ok(())
                })();
                if let Err(err) = detect_result {
                    detect_errors += 1;
                    eprintln!(
                        "detect failed for {}: {err}",
                        detect_frame.meta().format.code
                    );
                    continue;
                }
                detector_stats.record(detect_start.elapsed(), detections.items.len());

                let display_result = (|| -> Result<bool, Box<dyn Error>> {
                    let source_display =
                        make_display_frame(detect_frame, &mut source_display_frame)?;
                    let mask = mask_frame.as_ref().ok_or("mask frame was not allocated")?;
                    let mask_display =
                        make_display_frame(mask.as_frame(), &mut mask_display_frame)?;
                    let quads_display = make_display_frame(detect_frame, &mut quads_display_frame)?;
                    draw_candidate_quads(quads_display, &candidate_quads)?;
                    let detections_display =
                        make_display_frame(detect_frame, &mut detections_display_frame)?;
                    detection_drawer.apply(DetectionDrawArgs {
                        frame: detections_display,
                        detections: &detections,
                    })?;
                    draw_detection_corner_points(detections_display, &detections)?;
                    let grid = make_grid_frame(
                        source_display,
                        mask_display,
                        quads_display,
                        detections_display,
                        &mut grid_display_frame,
                    )?;
                    Ok(preview.show_if_open(grid))
                })();
                match display_result {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(err) => {
                        display_errors += 1;
                        eprintln!("4-grid preview failed: {err}");
                    }
                }

                if status_timer.elapsed() >= Duration::from_secs(1) {
                    let ids = detection_ids(&detections);
                    println!(
                        "frames={} detections={} ids={} detector_avg_ms={:.3}",
                        capture_frames,
                        detections.items.len(),
                        ids,
                        detector_stats.avg_ms(),
                    );
                    status_timer = Instant::now();
                }
            }
            RecvOutcome::Empty => {
                skipped_frames += 1;
            }
            RecvOutcome::Closed => break,
        }
    }

    handle.stop();
    println!();
    println!("=== detector timing report ===");
    println!("camera_frames={capture_frames}");
    println!("empty_receives={skipped_frames}");
    println!("decode_errors={decode_errors}");
    println!("detect_errors={detect_errors}");
    println!("display_errors={display_errors}");
    println!("wall_time_s={:.3}", run_start.elapsed().as_secs_f64());
    detector_stats.print_report();
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
struct Args {
    max_frames: Option<usize>,
    width: Option<u32>,
    height: Option<u32>,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut args = Self::default();
        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--frames" => {
                    let value = iter.next().ok_or("--frames requires a value")?;
                    args.max_frames = Some(value.parse()?);
                }
                "--width" => {
                    let value = iter.next().ok_or("--width requires a value")?;
                    args.width = Some(value.parse()?);
                }
                "--height" => {
                    let value = iter.next().ok_or("--height requires a value")?;
                    args.height = Some(value.parse()?);
                }
                "--help" | "-h" => {
                    println!("usage: styx_aruco16h5_realtime [--frames N] [--width W --height H]");
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument `{other}`").into()),
            }
        }
        if args.width.is_some() != args.height.is_some() {
            return Err("--width and --height must be supplied together".into());
        }
        Ok(args)
    }
}

#[derive(Default)]
struct TimingStats {
    samples_ns: Vec<u128>,
    total_ns: u128,
    total_detections: usize,
    max_detections: usize,
}

impl TimingStats {
    fn record(&mut self, elapsed: Duration, detections: usize) {
        let ns = elapsed.as_nanos();
        self.samples_ns.push(ns);
        self.total_ns = self.total_ns.saturating_add(ns);
        self.total_detections = self.total_detections.saturating_add(detections);
        self.max_detections = self.max_detections.max(detections);
    }

    fn avg_ms(&self) -> f64 {
        if self.samples_ns.is_empty() {
            0.0
        } else {
            ns_to_ms(self.total_ns / self.samples_ns.len() as u128)
        }
    }

    fn print_report(&mut self) {
        self.samples_ns.sort_unstable();
        let frames = self.samples_ns.len();
        if frames == 0 {
            println!("detector_frames=0");
            return;
        }
        println!("detector_frames={frames}");
        println!("total_detections={}", self.total_detections);
        println!(
            "avg_detections_per_frame={:.3}",
            self.total_detections as f64 / frames as f64
        );
        println!("max_detections_per_frame={}", self.max_detections);
        println!("avg_ms={:.4}", self.avg_ms());
        println!("p50_ms={:.4}", percentile_ms(&self.samples_ns, 0.50));
        println!("p90_ms={:.4}", percentile_ms(&self.samples_ns, 0.90));
        println!("p95_ms={:.4}", percentile_ms(&self.samples_ns, 0.95));
        println!("p99_ms={:.4}", percentile_ms(&self.samples_ns, 0.99));
        println!(
            "min_ms={:.4}",
            ns_to_ms(*self.samples_ns.first().unwrap_or(&0))
        );
        println!(
            "max_ms={:.4}",
            ns_to_ms(*self.samples_ns.last().unwrap_or(&0))
        );
    }
}

fn select_first_camera(
    width: Option<u32>,
    height: Option<u32>,
) -> Result<SelectedCamera, Box<dyn Error>> {
    let mut devices = probe_all();
    if devices.is_empty() {
        return Err("Styx found no cameras; check v4l2 permissions and connected cameras".into());
    }
    let first = devices.remove(0);
    println!("selected first probed camera: {}", first.identity.display);
    let mut request = CameraRequest::from_devices(vec![first.clone()])
        .backend_priority([BackendKind::V4l2, BackendKind::Libcamera])
        .format_priority([
            FourCc::R8,
            FourCc::GREY,
            FourCc::NV12,
            FourCc::YUYV,
            FourCc::RG24,
            FourCc::RGB3,
            FourCc::BGR3,
            FourCc::BG24,
            FourCc::RGBA,
            FourCc::BGRA,
            FourCc::MJPG,
            FourCc::JPEG,
        ])
        .fastest_interval();
    if let (Some(width), Some(height)) = (width, height) {
        request = request
            .min_resolution(width, height)
            .max_resolution(width, height);
    }
    match request.select() {
        Ok(selected) => Ok(selected),
        Err(err) => {
            print_supported_modes(&first);
            Err(format!("failed to select a usable first-camera mode: {err}").into())
        }
    }
}

fn print_supported_modes(device: &ProbedDevice) {
    eprintln!("supported modes for {}:", device.identity.display);
    for backend in &device.backends {
        eprintln!("  backend={:?}", backend.kind);
        for mode in &backend.descriptor.modes {
            let res = mode.format.resolution;
            eprintln!(
                "    {} {}x{} intervals={:?}",
                mode.format.code, res.width, res.height, mode.intervals
            );
        }
    }
}

fn make_display_frame<'a>(
    src: &FrameLease,
    cache: &'a mut Option<FrameLease>,
) -> Result<&'a mut FrameLease, Box<dyn Error>> {
    let descriptor = src.descriptor();
    let width = descriptor.width;
    let height = descriptor.height;
    let needs_alloc = cache.as_ref().is_none_or(|frame| {
        let display = frame.descriptor();
        display.width != width || display.height != height || display.fourcc != FourCc::RG24
    });
    if needs_alloc {
        let resolution = Resolution::new(width, height).ok_or("invalid display resolution")?;
        let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
        *cache = Some(FrameLease::allocate_host_owned(
            format,
            src.meta().timestamp,
        )?);
    }
    let dst = cache.as_mut().ok_or("display frame was not allocated")?;
    dst.meta_mut().timestamp = src.meta().timestamp;
    copy_to_rg24(src, dst)?;
    Ok(dst)
}

fn ensure_mask_frame<'a>(
    cache: &'a mut Option<MaskFrame>,
    src: &FrameLease,
) -> Result<&'a mut MaskFrame, Box<dyn Error>> {
    let descriptor = src.descriptor();
    let needs_alloc = cache.as_ref().is_none_or(|mask| {
        let mask_descriptor = mask.as_frame().descriptor();
        mask_descriptor.width != descriptor.width || mask_descriptor.height != descriptor.height
    });
    if needs_alloc {
        let format = MediaFormat::new(
            FourCc::R8,
            src.meta().format.resolution,
            ColorSpace::Unknown,
        );
        *cache = Some(MaskFrame::from_frame_unchecked(
            FrameLease::allocate_host_owned(format, src.meta().timestamp)?,
        ));
    }
    let mask = cache.as_mut().ok_or("mask frame was not allocated")?;
    mask.as_frame_mut().meta_mut().timestamp = src.meta().timestamp;
    Ok(mask)
}

fn make_grid_frame<'a>(
    top_left: &FrameLease,
    top_right: &FrameLease,
    bottom_left: &FrameLease,
    bottom_right: &FrameLease,
    cache: &'a mut Option<FrameLease>,
) -> Result<&'a mut FrameLease, Box<dyn Error>> {
    let descriptor = top_left.descriptor();
    let width = descriptor.width;
    let height = descriptor.height;
    let grid_width = width.saturating_mul(2);
    let grid_height = height.saturating_mul(2);
    let needs_alloc = cache.as_ref().is_none_or(|frame| {
        let display = frame.descriptor();
        display.width != grid_width
            || display.height != grid_height
            || display.fourcc != FourCc::RG24
    });
    if needs_alloc {
        let resolution =
            Resolution::new(grid_width, grid_height).ok_or("invalid 4-grid resolution")?;
        let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
        *cache = Some(FrameLease::allocate_host_owned(
            format,
            top_left.meta().timestamp,
        )?);
    }
    let grid = cache.as_mut().ok_or("4-grid frame was not allocated")?;
    grid.meta_mut().timestamp = top_left.meta().timestamp;
    clear_rg24(grid)?;
    copy_panel_to_grid(top_left, grid, 0, 0)?;
    copy_panel_to_grid(top_right, grid, width as usize, 0)?;
    copy_panel_to_grid(bottom_left, grid, 0, height as usize)?;
    copy_panel_to_grid(bottom_right, grid, width as usize, height as usize)?;
    Ok(grid)
}

fn clear_rg24(frame: &mut FrameLease) -> Result<(), Box<dyn Error>> {
    let mut planes = frame.planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err("4-grid frame has no planes".into());
    };
    plane.data().fill(0);
    Ok(())
}

fn copy_panel_to_grid(
    panel: &FrameLease,
    grid: &mut FrameLease,
    x_offset: usize,
    y_offset: usize,
) -> Result<(), Box<dyn Error>> {
    let panel_descriptor = panel.descriptor();
    if panel_descriptor.fourcc != FourCc::RG24 {
        return Err("4-grid panel must be RG24".into());
    }
    let width = panel_descriptor.width as usize;
    let height = panel_descriptor.height as usize;
    let row_bytes = width.saturating_mul(3);
    let panel_planes = panel.planes();
    let Some(panel_plane) = panel_planes.first().copied() else {
        return Err("4-grid panel has no planes".into());
    };
    let mut grid_planes = grid.planes_mut();
    let Some(mut grid_plane) = grid_planes.pop() else {
        return Err("4-grid frame has no planes".into());
    };
    let panel_stride = panel_plane.stride();
    let grid_stride = grid_plane.stride();
    let panel_data = panel_plane.data();
    let grid_data = grid_plane.data();
    require_rows(panel_data, panel_stride, row_bytes, height, "4-grid panel")?;
    let grid_required = (y_offset + height - 1)
        .saturating_mul(grid_stride)
        .saturating_add(x_offset.saturating_mul(3))
        .saturating_add(row_bytes);
    if grid_data.len() < grid_required {
        return Err("4-grid destination too small".into());
    }
    for y in 0..height {
        let src_start = y * panel_stride;
        let dst_start = (y_offset + y) * grid_stride + x_offset * 3;
        let src_row = &panel_data[src_start..src_start + row_bytes];
        let dst_row = &mut grid_data[dst_start..dst_start + row_bytes];
        dst_row.copy_from_slice(src_row);
    }
    Ok(())
}

fn materialize_detection_frame<'a>(
    src: &FrameLease,
    cache: &'a mut Option<FrameLease>,
    scratch: &mut Vec<u8>,
) -> Result<&'a FrameLease, Box<dyn Error>> {
    let descriptor = src.descriptor();
    let needs_alloc = cache.as_ref().is_none_or(|frame| {
        let cached = frame.descriptor();
        cached.width != descriptor.width
            || cached.height != descriptor.height
            || cached.fourcc != descriptor.fourcc
    });
    if needs_alloc {
        *cache = Some(FrameLease::allocate_host_owned(
            src.meta().format,
            src.meta().timestamp,
        )?);
    }
    let dst = cache
        .as_mut()
        .ok_or("detection input frame was not allocated")?;
    dst.meta_mut().timestamp = src.meta().timestamp;
    let plane_count = src.layout_slice().len();
    for plane_index in 0..plane_count {
        let visible_len = src.visible_rows(plane_index)?.visible_len();
        scratch.resize(visible_len, 0);
        src.copy_visible_plane_to_slice(plane_index, scratch)?;
        dst.copy_slice_to_visible_plane(plane_index, scratch)?;
    }
    Ok(dst)
}

fn copy_to_rg24(src: &FrameLease, dst: &mut FrameLease) -> Result<(), Box<dyn Error>> {
    let descriptor = src.descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    let src_planes = src.planes();
    let Some(src_plane) = src_planes.first().copied() else {
        return Err("source frame has no planes".into());
    };
    let mut dst_planes = dst.planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err("display frame has no planes".into());
    };
    let src_stride = src_plane.stride();
    let dst_stride = dst_plane.stride();
    let src_data = src_plane.data();
    let dst_data = dst_plane.data();

    match descriptor.fourcc {
        FourCc::RG24 | FourCc::RGB3 => {
            copy_rgb_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, false,
            )?;
        }
        FourCc::BGR3 | FourCc::BG24 => {
            copy_rgb_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, true,
            )?;
        }
        FourCc::RGBA => {
            copy_rgba_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, false,
            )?;
        }
        FourCc::BGRA => {
            copy_rgba_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, true,
            )?;
        }
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => {
            copy_luma_rows(src_data, src_stride, dst_data, dst_stride, width, height, 1)?;
        }
        FourCc::YUYV => {
            copy_luma_rows(src_data, src_stride, dst_data, dst_stride, width, height, 2)?;
        }
        other => return Err(format!("unsupported preview source format {other}").into()),
    }
    Ok(())
}

fn copy_rgb_rows(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(3);
    let dst_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "rgb source")?;
    require_rows(dst, dst_stride, dst_row_bytes, height, "rgb destination")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * dst_stride..y * dst_stride + dst_row_bytes];
        if !swap_rb {
            dst_row.copy_from_slice(src_row);
            continue;
        }
        for x in 0..width {
            let i = x * 3;
            dst_row[i] = src_row[i + 2];
            dst_row[i + 1] = src_row[i + 1];
            dst_row[i + 2] = src_row[i];
        }
    }
    Ok(())
}

fn copy_rgba_rows(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(4);
    let dst_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "rgba source")?;
    require_rows(dst, dst_stride, dst_row_bytes, height, "rgba destination")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * dst_stride..y * dst_stride + dst_row_bytes];
        for x in 0..width {
            let src_i = x * 4;
            let dst_i = x * 3;
            let (r, g, b) = (src_row[src_i], src_row[src_i + 1], src_row[src_i + 2]);
            if swap_rb {
                dst_row[dst_i] = b;
                dst_row[dst_i + 1] = g;
                dst_row[dst_i + 2] = r;
            } else {
                dst_row[dst_i] = r;
                dst_row[dst_i + 1] = g;
                dst_row[dst_i + 2] = b;
            }
        }
    }
    Ok(())
}

fn copy_luma_rows(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    width: usize,
    height: usize,
    src_step: usize,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(src_step);
    let dst_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "luma source")?;
    require_rows(dst, dst_stride, dst_row_bytes, height, "luma destination")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * dst_stride..y * dst_stride + dst_row_bytes];
        for x in 0..width {
            let value = src_row[x * src_step];
            let dst_i = x * 3;
            dst_row[dst_i] = value;
            dst_row[dst_i + 1] = value;
            dst_row[dst_i + 2] = value;
        }
    }
    Ok(())
}

fn require_rows(
    data: &[u8],
    stride: usize,
    row_bytes: usize,
    height: usize,
    label: &str,
) -> Result<(), Box<dyn Error>> {
    let required = stride.saturating_mul(height.saturating_sub(1)) + row_bytes;
    if data.len() < required {
        return Err(format!("{label} too small for visible rows").into());
    }
    Ok(())
}

fn draw_candidate_quads(frame: &mut FrameLease, quads: &ArucoQuads) -> Result<(), Box<dyn Error>> {
    let color = Rgba8 {
        r: 255,
        g: 220,
        b: 0,
        a: 255,
    };
    let primitives = quads
        .items
        .iter()
        .map(|quad| DrawPrimitive::Polyline {
            points: quad.corners.to_vec(),
            closed: true,
            color,
        })
        .collect::<Vec<_>>();
    eidos_draw::PrimitiveDrawer::new(DrawConfig::default()).apply(DrawArgs {
        frame,
        primitives: &primitives,
    })?;
    Ok(())
}

fn draw_detection_corner_points(
    frame: &mut FrameLease,
    detections: &ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    let corner_colors = [
        Rgba8::RED,
        Rgba8 {
            r: 0,
            g: 255,
            b: 255,
            a: 255,
        },
        Rgba8 {
            r: 255,
            g: 220,
            b: 0,
            a: 255,
        },
        Rgba8 {
            r: 255,
            g: 0,
            b: 255,
            a: 255,
        },
    ];
    let mut primitives = Vec::with_capacity(detections.items.len() * 4);
    for detection in &detections.items {
        for (index, corner) in detection.quad.corners.iter().enumerate() {
            if index == 0 {
                primitives.push(DrawPrimitive::Crosshair {
                    center: *corner,
                    arm: 5,
                    color: corner_colors[index],
                });
            } else {
                primitives.push(DrawPrimitive::Circle {
                    center: *corner,
                    radius: 3,
                    color: corner_colors[index],
                    filled: true,
                });
            }
        }
    }
    eidos_draw::PrimitiveDrawer::new(DrawConfig::default()).apply(DrawArgs {
        frame,
        primitives: &primitives,
    })?;
    Ok(())
}

fn detection_ids(detections: &ArucoDetections) -> String {
    if detections.items.is_empty() {
        return "-".to_string();
    }
    let mut ids = String::new();
    for (index, detection) in detections.items.iter().enumerate() {
        if index > 0 {
            ids.push(',');
        }
        ids.push_str(&detection.id.to_string());
    }
    ids
}

fn percentile_ms(sorted_ns: &[u128], q: f64) -> f64 {
    if sorted_ns.is_empty() {
        return 0.0;
    }
    let index = ((sorted_ns.len() - 1) as f64 * q).round() as usize;
    ns_to_ms(sorted_ns[index])
}

fn ns_to_ms(ns: u128) -> f64 {
    ns as f64 / 1_000_000.0
}
