//! `mapping.live_map` in a Daedalus graph over a raw grey clip, the way an
//! application wires it: the frame feeds the tracked ArUco/AprilTag node,
//! whose detections, rejected markers and refined corners feed the mapper.
//!
//! ```text
//! live_map_node_bench RAW[,RAW...] WIDTH HEIGHT --tag-size M [--calib-frames N]
//!     [--frames N] [--out JSONL] [--rss-every N] [--packed-bytes 1]
//!     [--calibration JSON] [--save-calibration JSON]
//! ```
//!
//! Several clips play one after another. `--rss-every N` prints the process's
//! VmRSS and VmHWM every N frames (the memory curve of a long run).
//! `--packed-bytes 1` also packs every delta and snapshot into a `Value` to
//! count its packed bytes. It is off by default: building those values on
//! every tick fragments the heap, and on the long input it raised the bench's
//! own peak RSS by about 8 MiB, which is not the node's.
//!
//! The camera is fitted from the first `--calib-frames` frames exactly as
//! `live_map_replay` fits it, and handed to the node as its `calibration`
//! input, so both start the map from frame 0 with the same camera. Per tick
//! the bench times push, tick and take; `--out` writes one JSON line per frame
//! with the state and the pose position, to compare with the replay's
//! `live` records. `--save-calibration FILE` writes that camera as JSON, and
//! `--calibration FILE` takes it instead of fitting, so the clips are read
//! once, from the start: a single fifo works as the input (a board streaming
//! the long input over the network). The JSON reads back within the last bit
//! of each value (serde_json's float parsing), so a run with `--calibration`
//! can drift from a fitting run by rounding; runs with the same file match.
//!
//! Single-core: pin it with `taskset -c N`.

use eidos_daedalus::ids;
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::sync::Arc;
use std::time::Instant;

use daedalus::data::model::Value;
use daedalus::data::to_value::ToValue;
use daedalus::engine::{Engine, EngineConfig};
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::LensModel;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::mapping::{MapDelta, MapPose, MapSnapshot};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::CameraCalibration;
use eidos_mapping::{CalibrationConfig, CalibrationStep, TagCalibrator};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

type BoxError = Box<dyn Error>;

struct Args {
    raw: String,
    width: u32,
    height: u32,
    tag_size: f64,
    calib_frames: usize,
    frames: usize,
    out: Option<String>,
    rss_every: usize,
    packed_bytes: bool,
    calibration: Option<String>,
    save_calibration: Option<String>,
}

fn parse_args() -> Result<Args, BoxError> {
    let mut argv = std::env::args().skip(1);
    let raw = argv.next().ok_or("RAW WIDTH HEIGHT --tag-size M")?;
    let width: u32 = argv.next().ok_or("WIDTH")?.parse()?;
    let height: u32 = argv.next().ok_or("HEIGHT")?.parse()?;
    let mut args = Args {
        raw,
        width,
        height,
        tag_size: f64::NAN,
        calib_frames: 600,
        frames: usize::MAX,
        out: None,
        rss_every: 0,
        packed_bytes: false,
        calibration: None,
        save_calibration: None,
    };
    while let Some(flag) = argv.next() {
        let value = argv.next().ok_or("flag needs a value")?;
        match flag.as_str() {
            "--tag-size" => args.tag_size = value.parse()?,
            "--calib-frames" => args.calib_frames = value.parse()?,
            "--frames" => args.frames = value.parse()?,
            "--out" => args.out = Some(value),
            "--rss-every" => args.rss_every = value.parse()?,
            "--calibration" => args.calibration = Some(value),
            "--save-calibration" => args.save_calibration = Some(value),
            "--packed-bytes" => args.packed_bytes = value.parse::<u8>()? != 0,
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if args.tag_size.is_nan() || args.tag_size <= 0.0 {
        return Err("--tag-size METRES is required".into());
    }
    Ok(args)
}

/// Reads the clips' frames in order, as bytes of `width x height`.
struct Clip {
    paths: Vec<String>,
    next_path: usize,
    reader: Option<BufReader<File>>,
    pixels: Vec<u8>,
}

impl Clip {
    fn open(args: &Args) -> Result<Self, BoxError> {
        let size = (args.width * args.height) as usize;
        Ok(Self {
            paths: args.raw.split(',').map(str::to_owned).collect(),
            next_path: 0,
            reader: None,
            pixels: vec![0u8; size],
        })
    }

    /// Frames in all the clips, from their file sizes (0 where a size is not
    /// readable).
    fn frame_count(&self) -> usize {
        let size = self.pixels.len().max(1) as u64;
        self.paths
            .iter()
            .filter_map(|p| std::fs::metadata(p).ok())
            .map(|m| (m.len() / size) as usize)
            .sum()
    }

    fn next(&mut self) -> bool {
        loop {
            if let Some(reader) = self.reader.as_mut()
                && reader.read_exact(&mut self.pixels).is_ok()
            {
                return true;
            }
            let Some(path) = self.paths.get(self.next_path) else {
                return false;
            };
            self.next_path += 1;
            match File::open(path) {
                Ok(file) => {
                    self.reader = Some(BufReader::with_capacity(self.pixels.len() * 2, file))
                }
                Err(_) => return false,
            }
        }
    }
}

/// Writes a per-frame record into its preallocated slot (pushes past the end
/// when the frame count was not known up front).
fn record<T>(records: &mut Vec<T>, frame: usize, value: T) {
    match records.get_mut(frame) {
        Some(slot) => *slot = value,
        None => records.push(value),
    }
}

/// VmRSS and VmHWM of the process in kB (0 where /proc is not there).
fn rss_kb() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |key: &str| {
        status
            .lines()
            .find(|l| l.starts_with(key))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

/// A grey frame of the clip's pixels, stamped `t_ns`.
fn grey_frame(pixels: &[u8], width: u32, height: u32, t_ns: u64) -> Arc<FrameLease> {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Grey)
        .build()
        .expect("grey frame");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        for (y, row) in pixels.chunks_exact(width as usize).enumerate() {
            plane.data()[y * stride..y * stride + width as usize].copy_from_slice(row);
        }
    }
    frame.meta_mut().timestamp = t_ns;
    Arc::new(frame)
}

/// The camera the replay fits: the same calibrator over the same frames.
fn calibrate(args: &Args) -> Result<CameraCalibration, BoxError> {
    let mut calibrator = TagCalibrator::new(CalibrationConfig {
        tag_size_m: args.tag_size,
        dictionary: ArucoDictionaryKind::AprilTag36h11,
        lens: Some(LensModel::Fisheye),
        width: args.width as usize,
        height: args.height as usize,
        prior: None,
    });
    let mut clip = Clip::open(args)?;
    let mut fitted = None;
    for index in 0..args.calib_frames {
        if !clip.next() {
            break;
        }
        let t_ns = index as i64 * 33_333_333;
        calibrator.observe(
            eidos_frame::BorrowedLuma::grey(
                &clip.pixels,
                args.width as usize,
                args.height as usize,
                args.width as usize,
            )
            .expect("grey view"),
            None,
            t_ns,
        )?;
        let cap = index + 1 == args.calib_frames;
        if let CalibrationStep::Fitted(fit) = calibrator.step(cap)? {
            fitted = Some(fit);
            break;
        }
    }
    let fit = match fitted {
        Some(fit) => fit,
        None => calibrator.finish()?,
    };
    eprintln!(
        "calibrated from the first {} frames: fx {:.2} fy {:.2} cx {:.2} cy {:.2}, rms {:.3} px, {} views",
        args.calib_frames,
        fit.calibration.intrinsics.fx,
        fit.calibration.intrinsics.fy,
        fit.calibration.intrinsics.cx,
        fit.calibration.intrinsics.cy,
        fit.rms_px,
        fit.views
    );
    Ok(CameraCalibration::from_calibration(
        &fit.calibration,
        args.width,
        args.height,
    ))
}

/// The packed bytes a value carries (the points' byte arrays).
fn packed_bytes(value: &Value) -> usize {
    match value {
        Value::Bytes(bytes) => bytes.len(),
        Value::List(items) => items.iter().map(packed_bytes).sum(),
        Value::Struct(fields) => fields.iter().map(|f| packed_bytes(&f.value)).sum(),
        _ => 0,
    }
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * p) as usize]
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let calibration = match &args.calibration {
        Some(path) => serde_json::from_str(&std::fs::read_to_string(path)?)?,
        None => calibrate(&args)?,
    };
    if let Some(path) = &args.save_calibration {
        std::fs::write(path, serde_json::to_string_pretty(&calibration)?)?;
    }

    // Frame, detector and mapper, wired as an application does.
    let mut registry = PluginRegistry::new();
    eidos_daedalus::install(&mut registry)?;
    let node = |alias: &str, port: &str| PortHandle::new(alias, port);
    let mut builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)?
        .try_node_id(
            eidos_daedalus::aruco::APRILTAG_TRACKED_DETECTOR_GROUP_ID,
            "detector",
        )?
        .try_connect(ports::FRAME, &node("detector", "frame"))?
        .try_node_id(ids::LIVE_MAP, "map")?
        .try_connect(ports::FRAME, &node("map", "frame"))?
        .try_connect(&node("detector", "detections"), &node("map", "detections"))?
        .try_connect(&node("detector", "rejected"), &node("map", "rejected"))?
        .try_connect(
            &node("detector", "refined_corners"),
            &node("map", "refined_corners"),
        )?;
    builder = builder.const_input(
        &node("detector", "dictionary"),
        Some(Dictionary::AprilTag36h11.to_value()),
    );
    builder = builder.const_input(&node("map", "tag_size_m"), Some(args.tag_size.to_value()));
    builder = builder.const_input(&node("map", "calibration"), Some(calibration.to_value()));
    for output in ["pose", "delta", "snapshot", "timing"] {
        builder = builder.try_connect(&node("map", output), output)?;
    }
    let mut host =
        Engine::new(EngineConfig::default())?.compile_registry(&registry, builder.build())?;

    let mut out = match &args.out {
        Some(path) => Some(BufWriter::new(File::create(path)?)),
        None => None,
    };
    let mut clip = Clip::open(&args)?;
    // The per-frame records are allocated and written up front, so the RSS
    // growth over the run is the map's own and not the bench's.
    let expected = clip.frame_count().min(args.frames);
    let mut tick_ms = vec![0.0f64; expected];
    let (mut posed, mut max_points, mut keyframes, mut snapshots) =
        (0usize, 0usize, 0usize, 0usize);
    let mut delta_bytes = vec![0usize; if args.packed_bytes { expected } else { 0 }];
    let mut snapshot_bytes = 0usize;
    let mut last_snapshot = None;
    let mut frame_index = 0usize;
    while frame_index < args.frames && clip.next() {
        let t_ns = frame_index as u64 * 33_333_333;
        let frame = grey_frame(&clip.pixels, args.width, args.height, t_ns);
        let started = Instant::now();
        host.push_payload(ports::FRAME, shared_frame_payload(frame));
        let telemetry = host.tick()?;
        if let Some(failure) = telemetry.errors.first() {
            return Err(format!("node {} failed: {}", failure.node_id, failure.message).into());
        }
        host.recycle_telemetry(telemetry);
        let pose_payload = host.take_payload("pose").expect("pose output");
        let delta_payload = host.take_payload("delta").expect("delta output");
        let _timing = host.take_payload("timing").expect("timing output");
        let snapshot_payload = host.take_payload("snapshot");
        record(
            &mut tick_ms,
            frame_index,
            started.elapsed().as_secs_f64() * 1e3,
        );

        let pose = pose_payload.get_ref::<MapPose>().expect("pose type");
        let delta = delta_payload.get_ref::<MapDelta>().expect("delta type");
        let position = pose.estimate.as_ref().map(|e| {
            let t = e.reference_from_camera.translation;
            [t.x, t.y, t.z]
        });
        if position.is_some() {
            posed += 1;
        }
        max_points = max_points.max(delta.points.points.len());
        keyframes += delta.keyframes.len();
        if args.packed_bytes {
            let bytes = packed_bytes(&daedalus::data::to_value::ToValue::to_value(delta));
            record(&mut delta_bytes, frame_index, bytes);
        }
        if let Some(snapshot_payload) = snapshot_payload
            && let Some(snapshot) = snapshot_payload.get_ref::<MapSnapshot>()
        {
            snapshots += 1;
            if args.packed_bytes {
                snapshot_bytes = packed_bytes(&snapshot.to_value());
            }
            last_snapshot = Some(snapshot.snapshot.points.len());
        }
        if let Some(out) = out.as_mut() {
            writeln!(
                out,
                "{}",
                serde_json::json!({
                    "frame": frame_index,
                    "state": pose.state,
                    "reason": pose.reason,
                    "posed": position.is_some(),
                    "position": position,
                    "points": delta.points.points.len(),
                    "seq": delta.seq,
                })
            )?;
        }
        frame_index += 1;
        if args.rss_every > 0 && frame_index.is_multiple_of(args.rss_every) {
            let (rss, hwm) = rss_kb();
            eprintln!("memory frame {frame_index} rss_kb {rss} hwm_kb {hwm}");
        }
    }
    if let Some(out) = out.as_mut() {
        out.flush()?;
    }

    tick_ms.truncate(frame_index);
    if args.packed_bytes {
        delta_bytes.truncate(frame_index);
    }
    let mut sorted = tick_ms.clone();
    sorted.sort_by(f64::total_cmp);
    delta_bytes.sort_unstable();
    eprintln!(
        "{frame_index} frames, posed {posed}; per tick (push+tick+take) p50 {:.2} ms, p90 {:.2} ms, max {:.2} ms",
        percentile(&sorted, 0.5),
        percentile(&sorted, 0.9),
        sorted.last().copied().unwrap_or(0.0)
    );
    eprintln!(
        "points: max per delta {max_points}, last snapshot {last_snapshot:?}; keyframes added {keyframes}"
    );
    if args.packed_bytes {
        eprintln!(
            "delta packed bytes per tick: p50 {}, p90 {}, max {}; snapshots {snapshots}, last snapshot packed bytes {snapshot_bytes}",
            percentile(
                &delta_bytes.iter().map(|b| *b as f64).collect::<Vec<_>>(),
                0.5
            ) as usize,
            percentile(
                &delta_bytes.iter().map(|b| *b as f64).collect::<Vec<_>>(),
                0.9
            ) as usize,
            delta_bytes.last().copied().unwrap_or(0)
        );
    } else {
        eprintln!("snapshots {snapshots}");
    }
    Ok(())
}
