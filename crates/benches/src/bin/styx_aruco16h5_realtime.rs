#[path = "video_aruco_component_prefilter.rs"]
#[allow(dead_code, unused_mut, unused_variables)]
mod component_prefilter;

use eidos_aruco::{ArucoDetections, ArucoDictionaryKind, ArucoQuads, PointI};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution, Rgba8};
use eidos_detectors::aruco::fastedge;
use eidos_draw::{DetectionDrawArgs, DetectionDrawer, DrawArgs, DrawConfig, DrawPrimitive};
use eidos_frame::FrameRoi;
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
        fastedge::install_live_fastedge_env_defaults();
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
    let mut raw_luma_buffers = vec![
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

#[derive(Clone, Debug)]
struct Args {
    max_frames: Option<usize>,
    width: Option<u32>,
    height: Option<u32>,
    backend: BackendChoice,
    dictionary: ArucoDictionaryKind,
    capture_dir: PathBuf,
    profile: DetectorProfile,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            max_frames: None,
            width: Some(1280),
            height: Some(720),
            backend: BackendChoice::Auto,
            dictionary: ArucoDictionaryKind::AprilTag16h5,
            capture_dir: default_capture_dir(),
            profile: DetectorProfile::CurrentNoRescue,
        }
    }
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
                "--backend" => {
                    let value = iter.next().ok_or("--backend requires a value")?;
                    args.backend = parse_backend_choice(&value)?;
                }
                "--dictionary" => {
                    let value = iter.next().ok_or("--dictionary requires a value")?;
                    args.dictionary = parse_dictionary(&value)?;
                }
                "--capture-dir" => {
                    let value = iter.next().ok_or("--capture-dir requires a value")?;
                    args.capture_dir = PathBuf::from(value);
                }
                "--profile" => {
                    let value = iter.next().ok_or("--profile requires a value")?;
                    args.profile = parse_detector_profile(&value)?;
                }
                "--help" | "-h" => {
                    println!(
                        "usage: styx_aruco16h5_realtime [--frames N] [--width W --height H] [--backend libcamera|v4l2|auto] [--dictionary apriltag16h5|apriltag36h11] [--profile current-no-rescue|tested-still-fast|legacy-universal] [--capture-dir DIR]\n\
                         default: --backend auto --width 1280 --height 720 --profile current-no-rescue"
                    );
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DetectorProfile {
    CurrentNoRescue,
    TestedStillFast,
    LegacyUniversal,
}

impl DetectorProfile {
    fn label(self) -> &'static str {
        match self {
            Self::CurrentNoRescue => "current-no-rescue",
            Self::TestedStillFast => "tested-still-fast",
            Self::LegacyUniversal => "legacy-universal",
        }
    }

    fn raw_runner_profile(self) -> &'static str {
        match self {
            Self::CurrentNoRescue => "current-no-rescue",
            Self::TestedStillFast => "cm5-universal-3000",
            Self::LegacyUniversal => "cm5-universal-3000",
        }
    }

    fn detector_label(self) -> &'static str {
        match self {
            Self::CurrentNoRescue => "LiveFastedgeDetector::new_current_reviewed",
            Self::TestedStillFast | Self::LegacyUniversal => {
                "RealtimeComponentPrefilterDetector::detect_luma"
            }
        }
    }
}

fn parse_detector_profile(value: &str) -> Result<DetectorProfile, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "currentnorescue" | "currentfast" | "norescuefast" => Ok(DetectorProfile::CurrentNoRescue),
        "testedstillfast" | "stillfast" => Ok(DetectorProfile::TestedStillFast),
        "legacyuniversal" | "universal" | "cm5universal3000" => {
            Ok(DetectorProfile::LegacyUniversal)
        }
        other => Err(format!("unsupported detector profile `{other}`").into()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackendChoice {
    Libcamera,
    V4l2,
    Auto,
}

impl BackendChoice {
    fn priority(self) -> Vec<BackendKind> {
        match self {
            Self::Libcamera => vec![BackendKind::Libcamera],
            Self::V4l2 => vec![BackendKind::V4l2],
            Self::Auto => vec![BackendKind::Libcamera, BackendKind::V4l2],
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Libcamera => "libcamera",
            Self::V4l2 => "v4l2",
            Self::Auto => "auto",
        }
    }
}

fn default_capture_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| {
            home.join("Pictures")
                .join("Webcam")
                .join("eidos-live-captures")
        })
        .unwrap_or_else(|| PathBuf::from("eidos-live-captures"))
}

fn parse_dictionary(value: &str) -> Result<ArucoDictionaryKind, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "apriltag16h5" | "tag16h5" | "16h5" => Ok(ArucoDictionaryKind::AprilTag16h5),
        "apriltag36h11" | "tag36h11" | "36h11" => Ok(ArucoDictionaryKind::AprilTag36h11),
        other => Err(format!("unsupported live dictionary `{other}`").into()),
    }
}

fn parse_backend_choice(value: &str) -> Result<BackendChoice, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "libcamera" | "libcam" => Ok(BackendChoice::Libcamera),
        "v4l2" | "video4linux" | "video4linux2" => Ok(BackendChoice::V4l2),
        "auto" => Ok(BackendChoice::Auto),
        other => Err(format!("unsupported camera backend `{other}`").into()),
    }
}

fn spawn_enter_capture_thread() -> mpsc::Receiver<()> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            if line.is_err() || tx.send(()).is_err() {
                break;
            }
        }
    });
    rx
}

enum RealtimeDetector {
    FastedgeCurrent(fastedge::LiveFastedgeDetector),
    Component(component_prefilter::RealtimeComponentPrefilterDetector),
}

struct RealtimeDetectorOutput {
    rois: Vec<FrameRoi>,
    quads: ArucoQuads,
    detections: ArucoDetections,
    timing: RealtimeTiming,
}

#[derive(Clone, Copy, Debug, Default)]
struct RealtimeTiming {
    total: Duration,
    mask_prep: Duration,
    ccl_roi_select: Duration,
    roi_quads: Duration,
    decode_post: Duration,
}

impl RealtimeDetector {
    fn new(
        profile: DetectorProfile,
        width: usize,
        height: usize,
        dictionary: ArucoDictionaryKind,
    ) -> Result<Self, Box<dyn Error>> {
        match profile {
            DetectorProfile::CurrentNoRescue => Ok(Self::FastedgeCurrent(
                fastedge::LiveFastedgeDetector::new_current_reviewed(width, height, dictionary)?,
            )),
            DetectorProfile::TestedStillFast => Ok(Self::Component(
                component_prefilter::RealtimeComponentPrefilterDetector::new_tested_still_fast(
                    width, height, dictionary,
                )?,
            )),
            DetectorProfile::LegacyUniversal => Ok(Self::Component(
                component_prefilter::RealtimeComponentPrefilterDetector::new(
                    width, height, dictionary,
                )?,
            )),
        }
    }

    fn detect_luma(&mut self, raw_luma: &[u8]) -> Result<RealtimeDetectorOutput, Box<dyn Error>> {
        match self {
            Self::FastedgeCurrent(detector) => {
                let output = detector.detect_luma(raw_luma)?;
                Ok(RealtimeDetectorOutput {
                    rois: output.rois.to_vec(),
                    quads: output.quads.clone(),
                    detections: output.detections.clone(),
                    timing: output.timing.into(),
                })
            }
            Self::Component(detector) => {
                let output = detector.detect_luma(raw_luma)?;
                Ok(RealtimeDetectorOutput {
                    rois: output.rois.to_vec(),
                    quads: output.quads.clone(),
                    detections: output.detections.clone(),
                    timing: output.timing.into(),
                })
            }
        }
    }

    fn detect_luma_arc(
        &mut self,
        raw_luma: Arc<[u8]>,
    ) -> Result<RealtimeDetectorOutput, Box<dyn Error>> {
        match self {
            Self::FastedgeCurrent(detector) => {
                let output = detector.detect_luma_arc(raw_luma)?;
                Ok(RealtimeDetectorOutput {
                    rois: output.rois.to_vec(),
                    quads: output.quads.clone(),
                    detections: output.detections.clone(),
                    timing: output.timing.into(),
                })
            }
            Self::Component(detector) => {
                let output = detector.detect_luma(raw_luma.as_ref())?;
                Ok(RealtimeDetectorOutput {
                    rois: output.rois.to_vec(),
                    quads: output.quads.clone(),
                    detections: output.detections.clone(),
                    timing: output.timing.into(),
                })
            }
        }
    }

    fn materialize_threshold_mask(&mut self) -> Result<&MaskFrame, Box<dyn Error>> {
        match self {
            Self::FastedgeCurrent(detector) => detector.materialize_threshold_mask(),
            Self::Component(detector) => detector.materialize_threshold_mask(),
        }
    }
}

impl From<fastedge::LiveFastedgeTiming> for RealtimeTiming {
    fn from(timing: fastedge::LiveFastedgeTiming) -> Self {
        Self {
            total: timing.total,
            mask_prep: timing.mask_prep,
            ccl_roi_select: timing.ccl_roi_select,
            roi_quads: timing.roi_quads,
            decode_post: timing.decode_post,
        }
    }
}

impl From<component_prefilter::RealtimeComponentPrefilterTiming> for RealtimeTiming {
    fn from(timing: component_prefilter::RealtimeComponentPrefilterTiming) -> Self {
        Self {
            total: timing.total,
            mask_prep: timing.mask_prep,
            ccl_roi_select: timing.ccl_roi_select,
            roi_quads: timing.roi_quads,
            decode_post: timing.decode_post,
        }
    }
}

#[derive(Default)]
struct TimingStats {
    samples_ns: Vec<u128>,
    mask_ns: Vec<u128>,
    ccl_roi_ns: Vec<u128>,
    roi_quads_ns: Vec<u128>,
    decode_ns: Vec<u128>,
    total_ns: u128,
    total_detections: usize,
    max_detections: usize,
}

impl TimingStats {
    fn record(&mut self, timing: RealtimeTiming, detections: usize) {
        let ns = timing.total.as_nanos();
        self.samples_ns.push(ns);
        self.mask_ns.push(timing.mask_prep.as_nanos());
        self.ccl_roi_ns.push(timing.ccl_roi_select.as_nanos());
        self.roi_quads_ns.push(timing.roi_quads.as_nanos());
        self.decode_ns.push(timing.decode_post.as_nanos());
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
        println!();
        println!("stage,avg_ms,p50_ms,p95_ms,p99_ms,max_ms");
        print_stage_report("mask_prep", &mut self.mask_ns);
        print_stage_report("ccl_roi_select", &mut self.ccl_roi_ns);
        print_stage_report("roi_quads", &mut self.roi_quads_ns);
        print_stage_report("decode_post", &mut self.decode_ns);
    }
}

fn print_stage_report(name: &str, values: &mut [u128]) {
    if values.is_empty() {
        return;
    }
    values.sort_unstable();
    let total = values.iter().copied().sum::<u128>();
    let avg = total / values.len() as u128;
    println!(
        "{},{:.4},{:.4},{:.4},{:.4},{:.4}",
        name,
        ns_to_ms(avg),
        percentile_ms(values, 0.50),
        percentile_ms(values, 0.95),
        percentile_ms(values, 0.99),
        ns_to_ms(*values.last().unwrap_or(&0))
    );
}

fn select_first_camera(
    width: Option<u32>,
    height: Option<u32>,
    backend_choice: BackendChoice,
) -> Result<SelectedCamera, Box<dyn Error>> {
    let devices = probe_all();
    if devices.is_empty() {
        return Err("Styx found no cameras; check v4l2 permissions and connected cameras".into());
    }
    let backend_priority = backend_choice.priority();
    let Some(first) = devices.iter().find(|device| {
        device
            .backends
            .iter()
            .any(|backend| backend_priority.contains(&backend.kind))
    }) else {
        for device in &devices {
            print_supported_modes(device);
        }
        return Err(format!(
            "no first-camera candidate exposes requested backend `{}`",
            backend_choice.label()
        )
        .into());
    };
    println!(
        "selected first {} camera candidate: {}",
        backend_choice.label(),
        first.identity.display
    );
    let mut request = CameraRequest::from_devices(vec![first.clone()])
        .backend_priority(backend_priority)
        .format_priority([
            FourCc::R8,
            FourCc::GREY,
            FourCc::NV12,
            FourCc::MJPG,
            FourCc::JPEG,
            FourCc::YUYV,
            FourCc::RG24,
            FourCc::RGB3,
            FourCc::BGR3,
            FourCc::BG24,
            FourCc::RGBA,
            FourCc::BGRA,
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

fn copy_frame_to_luma_raw(src: &FrameLease, dst: &mut [u8]) -> Result<(), Box<dyn Error>> {
    let descriptor = src.descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    if dst.len() != width.saturating_mul(height) {
        return Err("luma destination size does not match frame dimensions".into());
    }
    let src_planes = src.planes();
    let Some(src_plane) = src_planes.first().copied() else {
        return Err("source frame has no planes".into());
    };
    let src_stride = src_plane.stride();
    let src_data = src_plane.data();
    match descriptor.fourcc {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => {
            require_rows(src_data, src_stride, width, height, "luma source")?;
            for y in 0..height {
                let src_start = y * src_stride;
                let dst_start = y * width;
                dst[dst_start..dst_start + width]
                    .copy_from_slice(&src_data[src_start..src_start + width]);
            }
        }
        FourCc::YUYV => {
            let src_row_bytes = width.saturating_mul(2);
            require_rows(src_data, src_stride, src_row_bytes, height, "YUYV source")?;
            for y in 0..height {
                let src_start = y * src_stride;
                let dst_start = y * width;
                let src_row = &src_data[src_start..src_start + src_row_bytes];
                let dst_row = &mut dst[dst_start..dst_start + width];
                for x in 0..width {
                    dst_row[x] = src_row[x * 2];
                }
            }
        }
        FourCc::RG24 | FourCc::RGB3 => {
            copy_rgb_to_luma(src_data, src_stride, dst, width, height, false)?;
        }
        FourCc::BGR3 | FourCc::BG24 => {
            copy_rgb_to_luma(src_data, src_stride, dst, width, height, true)?;
        }
        FourCc::RGBA => {
            copy_rgba_to_luma(src_data, src_stride, dst, width, height, false)?;
        }
        FourCc::BGRA => {
            copy_rgba_to_luma(src_data, src_stride, dst, width, height, true)?;
        }
        other => return Err(format!("unsupported detector source format {other}").into()),
    }
    Ok(())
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

fn copy_rgb_to_luma(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "rgb source")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * width..y * width + width];
        for x in 0..width {
            let i = x * 3;
            let (r, g, b) = if swap_rb {
                (src_row[i + 2], src_row[i + 1], src_row[i])
            } else {
                (src_row[i], src_row[i + 1], src_row[i + 2])
            };
            dst_row[x] = rgb_luma(r, g, b);
        }
    }
    Ok(())
}

fn copy_rgba_to_luma(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(4);
    require_rows(src, src_stride, src_row_bytes, height, "rgba source")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * width..y * width + width];
        for x in 0..width {
            let i = x * 4;
            let (r, g, b) = if swap_rb {
                (src_row[i + 2], src_row[i + 1], src_row[i])
            } else {
                (src_row[i], src_row[i + 1], src_row[i + 2])
            };
            dst_row[x] = rgb_luma(r, g, b);
        }
    }
    Ok(())
}

#[inline]
fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b) + 128) >> 8) as u8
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

fn draw_rois_and_candidate_quads(
    frame: &mut FrameLease,
    rois: &[FrameRoi],
    quads: &ArucoQuads,
) -> Result<(), Box<dyn Error>> {
    let roi_color = Rgba8 {
        r: 0,
        g: 180,
        b: 255,
        a: 255,
    };
    let quad_color = Rgba8 {
        r: 255,
        g: 220,
        b: 0,
        a: 255,
    };
    let mut primitives = Vec::with_capacity(rois.len() + quads.items.len());
    for roi in rois {
        let x0 = roi.x as i32;
        let y0 = roi.y as i32;
        let x1 = roi.x.saturating_add(roi.width.saturating_sub(1)) as i32;
        let y1 = roi.y.saturating_add(roi.height.saturating_sub(1)) as i32;
        primitives.push(DrawPrimitive::Polyline {
            points: vec![
                PointI { x: x0, y: y0 },
                PointI { x: x1, y: y0 },
                PointI { x: x1, y: y1 },
                PointI { x: x0, y: y1 },
            ],
            closed: true,
            color: roi_color,
        });
    }
    primitives.extend(quads.items.iter().map(|quad| DrawPrimitive::Polyline {
        points: quad.corners.to_vec(),
        closed: true,
        color: quad_color,
    }));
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

fn draw_detection_ids(
    frame: &mut FrameLease,
    detections: &ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    if detections.items.is_empty() {
        return Ok(());
    }
    let descriptor = frame.descriptor();
    if descriptor.fourcc != FourCc::RG24 {
        return Err("detection ID overlay must be RG24".into());
    }
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    let row_bytes = width.saturating_mul(3);
    let mut planes = frame.planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err("detection ID overlay frame has no planes".into());
    };
    let stride = plane.stride();
    let data = plane.data();
    require_rows(data, stride, row_bytes, height, "detection ID overlay")?;

    for detection in &detections.items {
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        for corner in detection.quad.corners {
            min_x = min_x.min(corner.x);
            min_y = min_y.min(corner.y);
        }
        let label = detection.id.to_string();
        let (label_width, label_height) = text_5x7_size(&label, DETECTION_ID_TEXT_SCALE);
        if label_width == 0 || label_height == 0 {
            continue;
        }
        let label_width_i32 = label_width as i32;
        let label_height_i32 = label_height as i32;
        let max_x = (width as i32)
            .saturating_sub(label_width_i32)
            .saturating_sub(DETECTION_ID_TEXT_PADDING * 2 + 1);
        let max_y = (height as i32)
            .saturating_sub(label_height_i32)
            .saturating_sub(DETECTION_ID_TEXT_PADDING * 2 + 1);
        let x = min_x
            .saturating_sub(DETECTION_ID_TEXT_PADDING)
            .clamp(0, max_x.max(0));
        let above_y = min_y
            .saturating_sub(label_height_i32)
            .saturating_sub(DETECTION_ID_TEXT_PADDING * 3);
        let fallback_y = min_y.saturating_add(DETECTION_ID_TEXT_PADDING * 2);
        let y = if above_y >= 0 { above_y } else { fallback_y }.clamp(0, max_y.max(0));
        let box_width = label_width + (DETECTION_ID_TEXT_PADDING as usize) * 2;
        let box_height = label_height + (DETECTION_ID_TEXT_PADDING as usize) * 2;
        fill_rect_rg24(
            data,
            stride,
            width,
            height,
            x as usize,
            y as usize,
            box_width,
            box_height,
            [0, 0, 0],
        );
        draw_text_5x7_rg24(
            data,
            stride,
            width,
            height,
            x.saturating_add(DETECTION_ID_TEXT_PADDING) as usize,
            y.saturating_add(DETECTION_ID_TEXT_PADDING) as usize,
            &label,
            DETECTION_ID_TEXT_SCALE,
            [255, 245, 0],
        );
    }

    Ok(())
}

const DETECTION_ID_TEXT_SCALE: usize = 2;
const DETECTION_ID_TEXT_PADDING: i32 = 2;

fn text_5x7_size(text: &str, scale: usize) -> (usize, usize) {
    let glyphs = text.chars().count();
    if glyphs == 0 {
        return (0, 0);
    }
    let width = glyphs
        .saturating_mul(5 * scale)
        .saturating_add(glyphs.saturating_sub(1).saturating_mul(scale));
    (width, 7 * scale)
}

fn draw_text_5x7_rg24(
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    text: &str,
    scale: usize,
    color: [u8; 3],
) {
    let mut cursor_x = x;
    for ch in text.chars() {
        let glyph = glyph_5x7(ch);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) == 0 {
                    continue;
                }
                fill_rect_rg24(
                    data,
                    stride,
                    width,
                    height,
                    cursor_x + col * scale,
                    y + row * scale,
                    scale,
                    scale,
                    color,
                );
            }
        }
        cursor_x = cursor_x.saturating_add(6 * scale);
    }
}

fn fill_rect_rg24(
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    rect_width: usize,
    rect_height: usize,
    color: [u8; 3],
) {
    let x_end = x.saturating_add(rect_width).min(width);
    let y_end = y.saturating_add(rect_height).min(height);
    if x >= x_end || y >= y_end {
        return;
    }
    for row in y..y_end {
        let row_start = row.saturating_mul(stride);
        for col in x..x_end {
            let offset = row_start + col.saturating_mul(3);
            if offset + 2 < data.len() {
                data[offset] = color[0];
                data[offset + 1] = color[1];
                data[offset + 2] = color[2];
            }
        }
    }
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        _ => [
            0b11111, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
    }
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

fn save_luma_capture(
    args: &Args,
    source_fourcc: FourCc,
    width: usize,
    height: usize,
    frame_index: usize,
    capture_index: usize,
    raw_luma: &[u8],
    detections: &ArucoDetections,
) -> Result<PathBuf, Box<dyn Error>> {
    if raw_luma.len() != width.saturating_mul(height) {
        return Err("raw luma size does not match active camera resolution".into());
    }
    fs::create_dir_all(&args.capture_dir)?;
    let timestamp_ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let dictionary = dictionary_label(args.dictionary);
    let stem = format!(
        "eidos_live_{timestamp_ms}_frame{frame_index:06}_cap{capture_index:03}_{width}x{height}_{dictionary}"
    );
    let raw_path = args.capture_dir.join(format!("{stem}.gray.raw"));
    let pgm_path = args.capture_dir.join(format!("{stem}.pgm"));
    let meta_path = args.capture_dir.join(format!("{stem}.txt"));

    fs::write(&raw_path, raw_luma)?;
    write_pgm(&pgm_path, width, height, raw_luma)?;
    let ids = detection_ids(detections);
    let profile = args.profile.label();
    let raw_runner_profile = args.profile.raw_runner_profile();
    let detector = args.profile.detector_label();
    let metadata = format!(
        "mode=SINGLE_DETECTOR_PROFILE\n\
         detector={detector}\n\
         profile={profile}\n\
         hybrid_wrapper=false\n\
         width={width}\n\
         height={height}\n\
         format=R8\n\
         source_fourcc={source_fourcc}\n\
         dictionary={dictionary}\n\
         frame_index={frame_index}\n\
         capture_index={capture_index}\n\
         detections={}\n\
         ids={ids}\n\
         raw={}\n\
         pgm={}\n\
         replay_command=target/release/styx_aruco16h5_realtime --width {width} --height {height} --dictionary {dictionary} --profile {profile}\n\
         legacy_component_bench_command=cargo run --release -p eidos-benches --features rayon --bin video_aruco_component_prefilter -- --raw-gray {} --width {width} --height {height} --dictionary {dictionary} --profile {raw_runner_profile} --total-only\n",
        detections.items.len(),
        raw_path.display(),
        pgm_path.display(),
        raw_path.display(),
    );
    fs::write(meta_path, metadata)?;
    Ok(raw_path)
}

fn write_pgm(
    path: &Path,
    width: usize,
    height: usize,
    raw_luma: &[u8],
) -> Result<(), Box<dyn Error>> {
    let mut bytes = format!("P5\n{width} {height}\n255\n").into_bytes();
    bytes.extend_from_slice(raw_luma);
    fs::write(path, bytes)?;
    Ok(())
}

fn dictionary_label(dictionary: ArucoDictionaryKind) -> &'static str {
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
        ArucoDictionaryKind::ArucoMip36h12 => "aruco_mip36h12",
        ArucoDictionaryKind::AprilTag16h5 => "apriltag16h5",
        ArucoDictionaryKind::AprilTag25h9 => "apriltag25h9",
        ArucoDictionaryKind::AprilTag36h10 => "apriltag36h10",
        ArucoDictionaryKind::AprilTag36h11 => "apriltag36h11",
    }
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
