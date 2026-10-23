//! `dense.map` in a Daedalus graph over a raw grey clip, with the poses of a
//! `live_map_replay` JSON (the same poses `dense_map_replay` reads). The node
//! runs with no config set, so it measures the defaults.
//!
//! ```text
//! dense_map_node_bench MAP_JSON RAW[,RAW] WIDTH HEIGHT [--frames N] [--out JSON]
//! ```
//!
//! Per tick the bench times push, tick and take; `--out` writes the summary
//! (keyframes, submaps, the last mesh's counts, the per-keyframe medians and
//! the peak resident memory) as one JSON object.
//!
//! Single-core: pin it with `taskset -c N`.

use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, Read};
use std::sync::Arc;
use std::time::Instant;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::engine::{Engine, EngineConfig};
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use daedalus::transport::Payload;
use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_core::FrameLease;
use eidos_daedalus::aruco::Lens;
use eidos_daedalus::dense::{DenseMesh, DenseTiming};
use eidos_daedalus::mapping::{MAP_POSE_TYPE_KEY, MapPose};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::CameraCalibration;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

type BoxError = Box<dyn Error>;

struct Args {
    map: String,
    raws: Vec<String>,
    width: u32,
    height: u32,
    frames: usize,
    out: Option<String>,
}

fn parse_args() -> Result<Args, BoxError> {
    let mut argv = std::env::args().skip(1);
    let map = argv.next().ok_or("MAP_JSON RAW WIDTH HEIGHT")?;
    let raws = argv
        .next()
        .ok_or("RAW")?
        .split(',')
        .map(str::to_owned)
        .collect();
    let width = argv.next().ok_or("WIDTH")?.parse()?;
    let height = argv.next().ok_or("HEIGHT")?.parse()?;
    let mut args = Args {
        map,
        raws,
        width,
        height,
        frames: usize::MAX,
        out: None,
    };
    while let Some(flag) = argv.next() {
        let value = argv.next().ok_or("flag without value")?;
        match flag.as_str() {
            "--frames" => args.frames = value.parse()?,
            "--out" => args.out = Some(value),
            _ => return Err(format!("unknown flag {flag}").into()),
        }
    }
    Ok(args)
}

/// The camera of the map JSON (fisheye, as the replay calibrated it) and the
/// posed frames: frame index to `reference_from_camera`.
fn load_map(path: &str) -> Result<(CameraCalibration, HashMap<u64, Se3Transform>), BoxError> {
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let camera = &json["camera"];
    let number = |v: &serde_json::Value| v.as_f64().ok_or("camera value");
    let k = camera["k"].as_array().ok_or("camera k")?;
    let calibration = CameraCalibration {
        lens: Lens::Fisheye,
        fx: number(&camera["fx"])?,
        fy: number(&camera["fy"])?,
        cx: number(&camera["cx"])?,
        cy: number(&camera["cy"])?,
        k1: number(&k[0])?,
        k2: number(&k[1])?,
        k3: number(&k[2])?,
        k4: number(&k[3])?,
        ..CameraCalibration::default()
    };
    let list = json
        .get("live")
        .or_else(|| json.get("smoothed"))
        .and_then(serde_json::Value::as_array)
        .ok_or("no live or smoothed poses")?;
    let mut poses = HashMap::new();
    for p in list {
        let frame = p["frame"].as_u64().ok_or("frame")?;
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (c, v) in row.iter_mut().enumerate() {
                *v = number(&p["rotation"][r][c])?;
            }
        }
        let t = &p["position"];
        poses.insert(
            frame,
            Se3Transform {
                rotation: RotationMatrix3 { m },
                translation: Translation3 {
                    x: number(&t[0])?,
                    y: number(&t[1])?,
                    z: number(&t[2])?,
                },
            },
        );
    }
    Ok((calibration, poses))
}

/// The `mapping.live_map` pose output of frame `index`: posed when the map
/// has the frame, else not.
fn map_pose(index: u64, pose: Option<Se3Transform>, t_ns: i64) -> MapPose {
    let estimate = pose.map(|reference_from_camera| eidos_mapping::PoseEstimate {
        reference_from_camera,
        covariance: [[0.0; 6]; 6],
        sigma: eidos_estimation::PoseSigma {
            position_m: [0.0; 3],
            rotation_deg: [0.0; 3],
        },
        source: "replay",
        rms_px: 0.0,
        points: 0,
        hypotheses: Vec::new(),
        chosen: 0,
        why: String::new(),
        rig: None,
    });
    MapPose {
        frame: index,
        t_ns,
        state: if pose.is_some() { "tracking" } else { "lost" },
        reason: String::new(),
        estimate,
        calibration: eidos_mapping::CalibrationInfo::default(),
        alignment: eidos_mapping::AlignmentState {
            aligned: false,
            matched_tags: 0,
            residual_m: 0.0,
        },
    }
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

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

/// Peak resident memory (VmHWM) in MB.
fn peak_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<f64>().ok())
        })
        .map_or(0.0, |kb| kb / 1024.0)
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let (calibration, poses) = load_map(&args.map)?;
    let (width, height) = (args.width as usize, args.height as usize);

    let mut registry = PluginRegistry::new();
    eidos_daedalus::install(&mut registry).map_err(|e| format!("{e:?}"))?;
    let node = |port: &str| PortHandle::new("node", port);
    let mut builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)?
        .input_typed::<MapPose>("pose")?
        .input_typed::<CameraCalibration>("calibration")?
        .try_node_id("eidos:dense.map", "node")?
        .try_connect(ports::FRAME, &node("frame"))?
        .try_connect("pose", &node("pose"))?
        .try_connect("calibration", &node("calibration"))?;
    for output in ["mesh", "timing", "depth"] {
        builder = builder.try_connect(&node(output), output)?;
    }
    let mut host = Engine::new(EngineConfig::default())
        .map_err(|e| format!("{e:?}"))?
        .compile_registry(&registry, builder.build())
        .map_err(|e| format!("{e:?}"))?;

    let mut readers: Vec<BufReader<File>> = args
        .raws
        .iter()
        .map(|p| File::open(p).map(BufReader::new))
        .collect::<Result<_, _>>()?;
    let frame_bytes = width * height;
    let mut reader = 0;
    let mut pixels = vec![0u8; frame_bytes];

    let mut sweep_ms = Vec::new();
    let mut integrate_ms = Vec::new();
    let mut tick_ms = Vec::new();
    let mut last_mesh: Option<(u64, u64, u64)> = None;
    let mut max_blocks = 0u64;
    let mut mesh_outputs = 0u64;
    let mut dropped_blocks = 0u64;
    let mut dropped_keyframes = 0u64;
    let mut last_timing: Option<DenseTiming> = None;
    let mut depth_outputs = 0u64;
    let started = Instant::now();
    let mut frame_index = 0usize;
    while frame_index < args.frames {
        let mut got = false;
        while reader < readers.len() {
            if readers[reader].read_exact(&mut pixels).is_ok() {
                got = true;
                break;
            }
            reader += 1;
        }
        if !got {
            break;
        }
        let t_ns = frame_index as i64 * 33_333_333;
        let frame = grey_frame(&pixels, args.width, args.height, t_ns as u64);
        let pose = poses.get(&(frame_index as u64)).copied();
        let tick = Instant::now();
        host.push_payload(ports::FRAME, shared_frame_payload(frame));
        host.push_payload(
            "pose",
            Payload::owned(MAP_POSE_TYPE_KEY, map_pose(frame_index as u64, pose, t_ns)),
        );
        host.push_payload(
            "calibration",
            Payload::owned(CameraCalibration::TYPE_KEY, calibration),
        );
        host.tick()
            .map_err(|e| format!("tick {frame_index}: {e}"))?;
        let timing = host.take_payload("timing").ok_or("timing")?;
        let timing = timing
            .get_ref::<DenseTiming>()
            .ok_or("timing type")?
            .clone();
        if timing.processed > 0 {
            sweep_ms.push(timing.sweep_ms / timing.processed as f64);
            integrate_ms.push(timing.integrate_ms / timing.processed as f64);
        }
        dropped_blocks += timing.dropped_blocks;
        max_blocks = max_blocks.max(timing.blocks);
        dropped_keyframes = timing.dropped_keyframes;
        if let Some(mesh) = host.take_payload("mesh") {
            let mesh = mesh.get_ref::<DenseMesh>().ok_or("mesh type")?;
            mesh_outputs += 1;
            last_mesh = Some((mesh.vertices, mesh.triangles, mesh.submaps));
        }
        if host.take_payload("depth").is_some() {
            depth_outputs += 1;
        }
        tick_ms.push(tick.elapsed().as_secs_f64() * 1e3);
        last_timing = Some(timing);
        frame_index += 1;
    }
    let keyframes = last_timing.as_ref().map_or(0, |t| t.keyframes);
    let (vertices, triangles, submaps) = last_mesh.unwrap_or_default();
    let tick_sorted = tick_ms.clone();
    let summary = serde_json::json!({
        "frames": frame_index,
        "posed": poses.len().min(frame_index),
        "keyframes": keyframes,
        "dropped_keyframes": dropped_keyframes,
        "dropped_blocks": dropped_blocks,
        "max_blocks_seen": max_blocks,
        "submaps": submaps,
        "mesh_outputs": mesh_outputs,
        "depth_outputs": depth_outputs,
        "vertices": vertices,
        "triangles": triangles,
        "sweep_ms_median_per_keyframe": median(&mut sweep_ms.clone()),
        "integrate_ms_median_per_keyframe": median(&mut integrate_ms.clone()),
        "tick_ms_p50": median(&mut tick_sorted.clone()),
        "tick_ms_max": tick_sorted.iter().cloned().fold(0.0, f64::max),
        "wall_s": started.elapsed().as_secs_f64(),
        "peak_rss_mb": peak_mb(),
        "last_timing": last_timing.map(|t| serde_json::json!({
            "blocks": t.blocks,
            "volume_bytes": t.volume_bytes,
            "submaps": t.submaps,
        })),
    });
    println!("{summary}");
    if let Some(out) = args.out {
        std::fs::write(out, summary.to_string())?;
    }
    Ok(())
}
