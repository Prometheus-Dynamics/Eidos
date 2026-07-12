#[path = "video_aruco_component_prefilter.rs"]
#[allow(dead_code, unused_mut, unused_variables)]
mod component_prefilter;

#[path = "styx_aruco16h5_realtime/cli.rs"]
mod cli;
#[path = "styx_aruco16h5_realtime/detector.rs"]
mod detector;
#[path = "styx_aruco16h5_realtime/frame_io.rs"]
mod frame_io;
#[path = "styx_aruco16h5_realtime/overlay.rs"]
mod overlay;

use cli::*;
use detector::*;
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuads, LiveFastedgeDetector, LiveFastedgeTiming,
    PointI,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution, Rgba8};
use eidos_draw::{DetectionDrawArgs, DetectionDrawer, DrawArgs, DrawConfig, DrawPrimitive};
use eidos_frame::FrameRoi;
use frame_io::*;
use overlay::*;
use std::{
    error::Error,
    fs,
    io::BufRead,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use styx::extras::preview_window::PreviewWindow;
use styx::prelude::{
    BackendKind, CameraRequest, Codec, MjpegDecoder, ProbedDevice, RecvOutcome, SelectedCamera,
    StyxConfig, probe_all,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    if args.profile == DetectorProfile::CurrentNoRescue {
        eidos_fastedge_env::install_live_fastedge_env_defaults();
    }
    let selected = select_first_camera(args.width, args.height, args.backend)?;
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
    #[cfg(feature = "rayon")]
    {
        let _ = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .use_current_thread()
            .build_global();
    }
    println!(
        "opened camera backend={:?} mode={} {}x{} interval={:?}",
        handle.backend(),
        active_format.code,
        active_res.width,
        active_res.height,
        handle.interval()
    );
    println!(
        "detector mode=SINGLE_DETECTOR_PROFILE dictionary={:?}; profile={}; current-no-rescue=fastedge-reviewed-no-fallback",
        args.dictionary,
        args.profile.label()
    );
    println!(
        "4-grid: top-left=input top-right=threshold bottom-left=rois+candidate-quads bottom-right=decoded; decoded corners red=0 cyan=1 yellow=2 magenta=3"
    );
    println!(
        "press Enter in this terminal to save the latest detector luma frame to {}",
        args.capture_dir.display()
    );
    fs::create_dir_all(&args.capture_dir)?;
    let capture_rx = spawn_enter_capture_thread();

    let mut preview = PreviewWindow::new(
        "Eidos ArUco realtime standard 4-grid",
        active_res.width.get().saturating_mul(2),
        active_res.height.get().saturating_mul(2),
    )?;

    let mut detector = RealtimeDetector::new(
        args.profile,
        active_res.width.get() as usize,
        active_res.height.get() as usize,
        args.dictionary,
    )?;
    let luma_pixels =
        (active_res.width.get() as usize).saturating_mul(active_res.height.get() as usize);
    let mut raw_luma_buffers = [
        Arc::<[u8]>::from(vec![0; luma_pixels].into_boxed_slice()),
        Arc::<[u8]>::from(vec![0; luma_pixels].into_boxed_slice()),
    ];
    let mut raw_luma_index = 0usize;
    let mut source_display_frame = None;
    let mut mask_display_frame = None;
    let mut quads_display_frame = None;
    let mut detections_display_frame = None;
    let mut grid_display_frame = None;
    let mut detector_stats = TimingStats::default();
    let mut capture_frames = 0usize;
    let mut skipped_frames = 0usize;
    let mut decode_errors = 0usize;
    let mut detect_errors = 0usize;
    let mut display_errors = 0usize;
    let mut saved_frames = 0usize;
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
                    &frame
                };

                {
                    let raw_luma = Arc::make_mut(&mut raw_luma_buffers[raw_luma_index]);
                    if let Err(err) = copy_frame_to_luma_raw(detect_frame, raw_luma) {
                        detect_errors += 1;
                        eprintln!(
                            "luma materialize failed for {}: {err}",
                            detect_frame.meta().format.code
                        );
                        continue;
                    }
                }
                let detect_luma = Arc::clone(&raw_luma_buffers[raw_luma_index]);
                let detect_output = match detector.detect_luma_arc(Arc::clone(&detect_luma)) {
                    Ok(output) => output,
                    Err(err) => {
                        detect_errors += 1;
                        eprintln!(
                            "detect failed for {}: {err}",
                            detect_frame.meta().format.code
                        );
                        continue;
                    }
                };
                let timing = detect_output.timing;
                let rois = detect_output.rois.to_vec();
                let candidate_quads = detect_output.quads.clone();
                let detections = detect_output.detections.clone();
                detector_stats.record(timing, detections.items.len());
                while capture_rx.try_recv().is_ok() {
                    saved_frames += 1;
                    match save_luma_capture(
                        &args,
                        active_format.code,
                        active_res.width.get() as usize,
                        active_res.height.get() as usize,
                        capture_frames,
                        saved_frames,
                        detect_luma.as_ref(),
                        &detections,
                    ) {
                        Ok(path) => println!("saved detector frame: {}", path.display()),
                        Err(err) => eprintln!("failed to save detector frame: {err}"),
                    }
                }

                let display_result = (|| -> Result<bool, Box<dyn Error>> {
                    let source_display =
                        make_display_frame(detect_frame, &mut source_display_frame)?;
                    let mask = detector.materialize_threshold_mask()?;
                    let mask_display =
                        make_display_frame(mask.as_frame(), &mut mask_display_frame)?;
                    let quads_display = make_display_frame(detect_frame, &mut quads_display_frame)?;
                    draw_rois_and_candidate_quads(quads_display, &rois, &candidate_quads)?;
                    let detections_display =
                        make_display_frame(detect_frame, &mut detections_display_frame)?;
                    detection_drawer.apply(DetectionDrawArgs {
                        frame: detections_display,
                        detections: &detections,
                    })?;
                    draw_detection_corner_points(detections_display, &detections)?;
                    draw_detection_ids(detections_display, &detections)?;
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
                raw_luma_index ^= 1;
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
    println!("saved_frames={saved_frames}");
    println!("wall_time_s={:.3}", run_start.elapsed().as_secs_f64());
    detector_stats.print_report();
    Ok(())
}
