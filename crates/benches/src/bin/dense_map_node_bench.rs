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
//! the peak resident memory) as one JSON object. `--ticks CSV` writes one row
//! per tick (its time, the work it did, the mesh emit) and `--keyframes CSV`
//! one row per keyframe processed: the frames and milliseconds from its
//! arrival to its integration (the arrivals are the node's own: `timing.arrived`
//! counts them, adaptive or every `key_every`-th posed frame).
//!
//! `--budget-ms`, `--budget-fraction` and `--adaptive 0|1` set the node's
//! budget and spacing (the defaults otherwise). With `--flush 1` the stream's
//! end is followed by ticks of the last frame with no pose (up to 3000, and
//! 40 more once nothing is queued), so the keyframes still queued run their
//! budget and the last mesh comes out; `tail_frames` counts them.
//!
//! `--backend gpu` (feature `gpu`) runs the sweep on the engine's GPU; the summary
//! then reports `backend`, `gpu_ms_p50` and the sweep's vision-core time per
//! keyframe (`sweep_ms_per_keyframe`). `--pipeline-cache DIR` gives the
//! engine Daedalus's disk pipeline cache in DIR (loaded at start, saved as it
//! grows); the summary reports `first_tick_ms` and the cache's status.
//!
//! The frames are read ahead on a thread (16 frames, so the input's I/O
//! stays out of the tick loop) and strictly in order, so an input can be a FIFO (give
//! `--frames` then). `--realtime 1` paces the ticks at the frame period of
//! wall time (`late_frames` counts the live ticks that started over a frame
//! late), so work the node defers to later ticks is measured as a camera
//! would feed it.
//!
//! The first tick is the node's setup (`setup_tick_ms`; on the GPU it builds
//! the whole GPU state there): the real-time schedule starts after it.
//! `live` in the summary covers the live frames: every input frame after
//! the first and before the stream's last one, whose tick (`flush_tick`, broken down by stage and
//! GPU wait) runs every queued keyframe with `--flush 1`; the tail ticks
//! after it are not counted (`late_frames_tail`). It gives the tick
//! percentiles and counts over 4, 6 and 8.33 ms, the keyframes submitted and
//! processed, the depth and mesh outputs delivered (and per second of wall
//! time), and the depth latency in ticks. The ticks CSV adds per tick the
//! start lateness, the wall time outside the tick (frame read, frame build),
//! the queues after it and its GPU wait. With the `gpu` feature `audit`
//! counts the GPU resources made (in all, after the warm-up) and, with
//! `EIDOS_GPU_AUDIT=1`, the copies per site.
//!
//! Single-core: pin it with `taskset -c N`.

#![recursion_limit = "256"]

use eidos_daedalus::ids;
use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, Read};
use std::sync::Arc;
use std::time::Instant;

use daedalus::layers::graph::{
    EdgeDoc, EdgePolicyDoc, GraphBody, Lit, NodeDoc, NodeKindDoc, PortRefDoc,
};
use daedalus::prelude::{Config, LoadOptions, LoadedHost, plan};
use daedalus_cpu::CpuBackend;
use daedalus_registry::Registry;
use eidos_calibration::{RotationMatrix3, Se3Transform, Translation3};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, allocate_host_frame,
};
use eidos_daedalus::aruco::Lens;
use eidos_daedalus::dense::{DenseMeshChunks, DenseTiming};
use eidos_daedalus::mapping::{MAP_POSE_TYPE_KEY, MapPose};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::{CAMERA_CALIBRATION_TYPE_KEY, CameraCalibration, FRAME_TYPE_KEY};

type BoxError = Box<dyn Error>;

struct Args {
    map: String,
    raws: Vec<String>,
    width: u32,
    height: u32,
    frames: usize,
    out: Option<String>,
    ticks: Option<String>,
    /// `--step-trace FILE`: one CSV row per keyframe step (the stage, unit,
    /// wall and thread-CPU milliseconds).
    step_trace: Option<String>,
    keyframes: Option<String>,
    budget_ms: Option<f64>,
    /// Frame period, nanoseconds (the timestamps).
    frame_ns: i64,
    /// Refit every this many frames (0: never), for the calibration experiment.
    calib_every: usize,
    budget_fraction: Option<f64>,
    adaptive: Option<bool>,
    max_pending: Option<u32>,
    /// Set `end_frame` to the clip's frame count (the stream's end flushes).
    flush: bool,
    /// `--backend auto`: the node measures, on the engine's GPU.
    auto: bool,
    /// `--dmabuf 1`: frames in dmabufs from the system dma-heap (Linux, the
    /// `gpu` feature), so the GPU frame import has real frames to import.
    dmabuf: bool,
    /// `--backend gpu`: the node's `backend` config, on an engine with its
    /// GPU on (the `gpu` feature).
    gpu: bool,
    /// `--pipeline-cache DIR`: the engine's disk pipeline cache.
    pipeline_cache: Option<String>,
    /// `--realtime 1`: tick `i` starts at `i * frame_ns` of wall time (the
    /// bench sleeps until then), as frames arrive from a camera.
    realtime: bool,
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
        ticks: None,
        step_trace: None,
        keyframes: None,
        budget_ms: None,
        frame_ns: 33_333_333,
        calib_every: 0,
        budget_fraction: None,
        adaptive: None,
        max_pending: None,
        gpu: false,
        flush: false,
        auto: false,
        dmabuf: false,
        pipeline_cache: None,
        realtime: false,
    };
    while let Some(flag) = argv.next() {
        let value = argv.next().ok_or("flag without value")?;
        match flag.as_str() {
            "--frames" => args.frames = value.parse()?,
            "--pipeline-cache" => args.pipeline_cache = Some(value),
            "--realtime" => args.realtime = value == "1",
            "--backend" => {
                args.gpu = value == "gpu" || value == "auto";
                args.auto = value == "auto";
            }
            "--out" => args.out = Some(value),
            "--ticks" => args.ticks = Some(value),
            "--step-trace" => args.step_trace = Some(value),
            "--keyframes" => args.keyframes = Some(value),
            "--budget-ms" => args.budget_ms = Some(value.parse()?),
            "--frame-ns" => args.frame_ns = value.parse()?,
            "--calib-every" => args.calib_every = value.parse()?,
            "--budget-fraction" => args.budget_fraction = Some(value.parse()?),
            "--adaptive" => args.adaptive = Some(value == "1"),
            "--max-pending" => args.max_pending = Some(value.parse()?),
            "--flush" => {
                args.flush = value == "1";
            }
            "--dmabuf" => args.dmabuf = value == "1",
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
        weak: None,
        camera: None,
        calibration: eidos_mapping::CalibrationInfo::default(),
        alignment: eidos_mapping::AlignmentState {
            aligned: false,
            matched_tags: 0,
            residual_m: 0.0,
        },
    }
}

/// The frame of `pixels`, in a frame of `pool` no one holds any more (a
/// camera's buffer pool: no frame built per tick), or a new one.
fn grey_frame(
    pool: &mut Vec<Arc<FrameLease>>,
    pixels: &[u8],
    width: u32,
    height: u32,
    t_ns: u64,
) -> Arc<FrameLease> {
    let reuse = pool.iter().position(|f| Arc::strong_count(f) == 1);
    let mut arc = match reuse {
        Some(at) => pool.swap_remove(at),
        None => {
            let resolution = Resolution::new(width, height).expect("size");
            let format = MediaFormat::new(
                FourCc::GREY,
                resolution,
                ColorSpace::Unknown,
                ColorRange::Unknown,
            );
            Arc::new(allocate_host_frame(format, t_ns, None, None).expect("grey frame"))
        }
    };
    let frame = Arc::get_mut(&mut arc).expect("a frame no one holds");
    {
        let mut planes = frame.write().expect("frame not writable");
        let plane = planes.plane(0).expect("plane");
        let stride = plane.stride;
        for (y, row) in pixels.chunks_exact(width as usize).enumerate() {
            plane.data[y * stride..y * stride + width as usize].copy_from_slice(row);
        }
    }
    let mut entry = *frame.entry();
    entry.timestamp_ns = t_ns;
    frame.set_entry(entry).expect("set timestamp");
    pool.push(arc.clone());
    arc
}

/// What the live frames (before the stream's flush) did and delivered.
#[derive(Default)]
struct LiveCounts {
    ticks: Vec<f64>,
    latency: Vec<f64>,
    depth: u64,
    mesh: u64,
    processed: u64,
    arrived: u64,
    wall_s: f64,
    queued_last: serde_json::Value,
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

/// User and system CPU seconds of this process.
fn cpu_s() -> f64 {
    std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|s| {
            // Fields after the command name (which may hold spaces).
            let rest = s.rsplit_once(')')?.1;
            let f: Vec<&str> = rest.split_whitespace().collect();
            let utime: f64 = f.get(11)?.parse().ok()?;
            let stime: f64 = f.get(12)?.parse().ok()?;
            Some((utime + stime) / 100.0)
        })
        .unwrap_or(0.0)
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
    if args.step_trace.is_some() {
        eidos_daedalus::dense::enable_step_trace();
    }
    let (calibration, poses) = load_map(&args.map)?;
    let (width, height) = (args.width as usize, args.height as usize);
    let frame_bytes = width * height;
    // The frames are read strictly in order, so an input may be a FIFO (a
    // stream too large for the disk); its length is then `--frames`.
    let piped = args
        .raws
        .iter()
        .any(|p| std::fs::metadata(p).is_ok_and(|m| !m.is_file()));
    if piped && args.frames == usize::MAX {
        return Err("an input is not a regular file (a FIFO?): give --frames".into());
    }
    let total_frames: usize = if piped {
        args.frames
    } else {
        args.raws
            .iter()
            .map(|p| {
                std::fs::metadata(p)
                    .map(|m| m.len() as usize / frame_bytes)
                    .unwrap_or(0)
            })
            .sum()
    };

    let mut registry = Registry::new();
    eidos_daedalus::register(&mut registry).map_err(|e| format!("{e:?}"))?;
    let mut bridge = NodeDoc::new("host");
    bridge.kind = NodeKindDoc::HostBridge;
    bridge.label = Some("host".to_owned());
    bridge
        .port_types
        .insert(ports::FRAME.to_owned(), FRAME_TYPE_KEY.to_owned());
    bridge
        .port_types
        .insert("pose".to_owned(), MAP_POSE_TYPE_KEY.to_owned());
    bridge.port_types.insert(
        "calibration".to_owned(),
        CAMERA_CALIBRATION_TYPE_KEY.to_owned(),
    );
    let mut dense_node = NodeDoc::new(ids::DENSE_MAP);
    dense_node.label = Some("node".to_owned());
    if let Some(ms) = args.budget_ms {
        dense_node
            .consts
            .insert("budget_ms".to_owned(), Lit::Float(ms));
    }
    if let Some(fraction) = args.budget_fraction {
        dense_node
            .consts
            .insert("budget_fraction".to_owned(), Lit::Float(fraction));
    }
    if let Some(adaptive) = args.adaptive {
        dense_node
            .consts
            .insert("adaptive_spacing".to_owned(), Lit::Bool(adaptive));
    }
    if args.flush {
        let frames = total_frames.min(args.frames) as i64;
        dense_node
            .consts
            .insert("end_frame".to_owned(), Lit::Int(frames));
    }
    if let Some(pending) = args.max_pending {
        dense_node
            .consts
            .insert("max_pending".to_owned(), Lit::Int(i64::from(pending)));
    }
    if args.gpu {
        #[cfg(not(feature = "gpu"))]
        return Err("--backend gpu needs the `gpu` feature".into());
        #[cfg(feature = "gpu")]
        {
            let backend = if args.auto { "auto" } else { "gpu" };
            dense_node
                .consts
                .insert("backend".to_owned(), Lit::Str(backend.to_owned()));
        }
    }
    let edge = |from: u32, from_port: &str, to: u32, to_port: &str| EdgeDoc {
        from: PortRefDoc {
            node: from,
            port: from_port.to_owned(),
        },
        to: PortRefDoc {
            node: to,
            port: to_port.to_owned(),
        },
        policy: EdgePolicyDoc::default(),
    };
    let graph = GraphBody {
        nodes: vec![bridge, dense_node],
        edges: vec![
            edge(0, ports::FRAME, 1, "frame"),
            edge(0, "pose", 1, "pose"),
            edge(0, "calibration", 1, "calibration"),
            edge(1, "mesh_chunk", 0, "mesh_chunk"),
            edge(1, "timing", 0, "timing"),
            edge(1, "depth", 0, "depth"),
        ],
        groups: Vec::new(),
    };
    let planned = plan(&graph, &registry, &[&CpuBackend], &Config::default())
        .map_err(|e| format!("{e:?}"))?;
    let mut host =
        LoadedHost::load(planned, LoadOptions::default()).map_err(|e| format!("{e:?}"))?;

    let mut readers: Vec<BufReader<File>> = args
        .raws
        .iter()
        .map(|p| File::open(p).map(BufReader::new))
        .collect::<Result<_, _>>()?;
    let frame_bytes = width * height;
    let mut pixels = vec![0u8; frame_bytes];
    // The input read ahead on its own thread (up to `READ_AHEAD` frames), so
    // a slow disk (a 2 GB recording past the page cache on eMMC) stays out
    // of the tick loop, as a camera's frames would. Buffers come back for
    // reuse; the channel closes at the input's end.
    const READ_AHEAD: usize = 16;
    let (frames_tx, frames_rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(READ_AHEAD);
    let (spare_tx, spare_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let input_frames = args.frames;
    std::thread::spawn(move || {
        let mut reader = 0;
        for _ in 0..input_frames {
            let mut buf = spare_rx
                .try_recv()
                .unwrap_or_else(|_| vec![0u8; frame_bytes]);
            let mut got = false;
            while reader < readers.len() {
                if readers[reader].read_exact(&mut buf).is_ok() {
                    got = true;
                    break;
                }
                reader += 1;
            }
            if !got || frames_tx.send(buf).is_err() {
                break;
            }
        }
    });

    let mut tick_ms = Vec::new();
    let mut last_mesh: Option<(u64, u64, u64)> = None;
    let mut chunk_sizes = std::collections::BTreeMap::<u64, (u64, u64)>::new();
    let mut max_blocks = 0u64;
    let mut mesh_outputs = 0u64;
    let mut dropped_blocks = 0u64;
    let mut dropped_keyframes = 0u64;
    let mut last_timing: Option<DenseTiming> = None;
    let mut gpu_ms: Vec<f64> = Vec::new();
    let mut backend = String::new();
    let (mut sweep_total, mut fill_total, mut integrate_total, mut mesh_total) =
        (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut depth_outputs = 0u64;
    let mut wait_total = 0.0f64;
    let started = Instant::now();
    let mut late_frames = 0u64;
    let mut late_tail = 0u64;
    // The live frames: every input frame before the stream's last one (whose
    // tick flushes the queue when `--flush 1`), and what they delivered.
    let live_end = total_frames.min(args.frames).saturating_sub(1);
    let mut live = LiveCounts::default();
    let mut flush_tick: Option<serde_json::Value> = None;
    let mut last_end = started;
    // The real-time schedule starts after the first tick (the node's setup:
    // on the GPU, its whole GPU state; see `setup_tick_ms`), as a camera
    // would start streaming once the graph is up.
    let mut clock0 = started;
    let mut frame_pool: Vec<Arc<FrameLease>> = Vec::new();
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    let mut dmabufs = if args.dmabuf {
        match eidos_benches::DmabufFrames::new(args.width, args.height, 6) {
            Ok(pool) => Some(pool),
            Err(e) => {
                eprintln!("--dmabuf: {e}; the frames are copied instead");
                None
            }
        }
    } else {
        None
    };
    #[cfg(not(all(feature = "gpu", target_os = "linux")))]
    if args.dmabuf {
        eprintln!("--dmabuf needs Linux and the `gpu` feature; the frames are copied instead");
    }
    let mut frame_index = 0usize;
    // Ticks after the stream's end (see the module docs).
    let mut tail = 0usize;
    let mut tail_stop = usize::MAX;
    // The keyframe arrivals the node will count (every 6th posed frame, the
    // default `key_every`), oldest first, and the rows of the CSV outputs.
    let mut arrivals: VecDeque<(u64, Instant)> = VecDeque::new();
    let mut arrived_seen = 0u64;
    let mut last_dropped = 0u64;
    let mut keyframe_latency = Vec::new();
    let mut keyframe_ms = Vec::new();
    let mut mesh_ms = Vec::new();
    let mut ticks_csv = String::from(
        "frame,tick_ms,processed,sweep_ms,fill_ms,integrate_ms,mesh_ms,mesh,pending,dropped_keyframes,start_late_ms,outside_ms,queued_sweeps,queued_integrations,mesh_pending,wait_ms,depth\n",
    );
    let mut keyframes_csv = String::from("key_frame,done_frame,frames_late,ms_late\n");
    while frame_index < args.frames {
        let mut got = false;
        if let Ok(buf) = frames_rx.recv() {
            let _ = spare_tx.send(std::mem::replace(&mut pixels, buf));
            got = true;
        }
        if !got {
            // Once nothing is queued, 40 more ticks let the mesh come due.
            let pending = last_timing.as_ref().map_or(0, |t| t.pending);
            if pending == 0 && tail_stop == usize::MAX {
                tail_stop = tail + 40;
            }
            if !(args.flush && tail < tail_stop.min(3000)) {
                break;
            }
            tail += 1;
        }
        let t_ns = frame_index as i64 * args.frame_ns;
        let mut start_late_ms = 0.0;
        let mut slept = std::time::Duration::ZERO;
        if args.realtime {
            // Tick `i` at `i * frame_ns` of wall time; a tick that starts
            // more than a frame late (slow input or a slow tick before) counts,
            // in the live frames only (the flush's tail is always late).
            let due =
                clock0 + std::time::Duration::from_nanos(frame_index as u64 * args.frame_ns as u64);
            let now = Instant::now();
            if now < due {
                slept = due - now;
                std::thread::sleep(slept);
            } else {
                start_late_ms = (now - due).as_secs_f64() * 1e3;
                if (now - due).as_nanos() > args.frame_ns as u128 {
                    if frame_index <= live_end && tail == 0 {
                        late_frames += 1;
                    } else {
                        late_tail += 1;
                    }
                }
            }
        }
        #[cfg(all(feature = "gpu", target_os = "linux"))]
        let frame = match dmabufs.as_mut().map(|d| d.frame(&pixels, t_ns as u64)) {
            Some(Ok(frame)) => frame,
            Some(Err(e)) => return Err(format!("dmabuf frame: {e}").into()),
            None => grey_frame(
                &mut frame_pool,
                &pixels,
                args.width,
                args.height,
                t_ns as u64,
            ),
        };
        #[cfg(not(all(feature = "gpu", target_os = "linux")))]
        let frame = grey_frame(
            &mut frame_pool,
            &pixels,
            args.width,
            args.height,
            t_ns as u64,
        );
        let pose = if tail > 0 {
            None
        } else {
            poses.get(&(frame_index as u64)).copied()
        };
        let tick = Instant::now();
        // Wall time between ticks not spent sleeping to the due time: the
        // frame read, `grey_frame`, the bench's own bookkeeping.
        let outside_ms = (tick
            .saturating_duration_since(last_end)
            .saturating_sub(slept))
        .as_secs_f64()
            * 1e3;
        host.host()
            .feed_typed(ports::FRAME, frame)
            .map_err(|e| format!("feed frame {frame_index}: {e}"))?;
        host.host()
            .feed_typed("pose", Arc::new(map_pose(frame_index as u64, pose, t_ns)))
            .map_err(|e| format!("feed pose {frame_index}: {e}"))?;
        host.host()
            .feed_typed(
                "calibration",
                Arc::new({
                    // Experiment: a refit every `calib_every` frames (fx + 0.01 px each time).
                    let mut c = calibration;
                    if args.calib_every > 0 {
                        c.fx += 0.01 * (frame_index / args.calib_every) as f64;
                    }
                    c
                }),
            )
            .map_err(|e| format!("feed calibration {frame_index}: {e}"))?;
        let _report = host
            .step()
            .map_err(|e| format!("tick {frame_index}: {e}"))?;
        if let Some(fault) = host.fault_reports().next() {
            return Err(format!("node {:?} failed: {}", fault.node(), fault.reason()).into());
        }
        let timing = host
            .host()
            .take::<DenseTiming>("timing")
            .map_err(|e| format!("take timing: {e}"))?
            .ok_or("timing")?;
        sweep_total += timing.sweep_ms;
        if timing.gpu_ms > 0.0 && timing.processed > 0 {
            gpu_ms.push(timing.gpu_ms);
        }
        fill_total += timing.fill_ms;
        integrate_total += timing.integrate_ms;
        mesh_total += timing.mesh_ms;
        wait_total += timing.wait_ms;
        // The keyframes the node accepted this tick (its own count).
        while arrived_seen < timing.arrived {
            arrivals.push_back((frame_index as u64, tick));
            arrived_seen += 1;
        }
        backend = timing.backend.to_string();
        dropped_blocks += timing.dropped_blocks;
        max_blocks = max_blocks.max(timing.blocks);
        dropped_keyframes = timing.dropped_keyframes;
        while last_dropped < timing.dropped_keyframes {
            arrivals.pop_front();
            last_dropped += 1;
        }
        // A mesh update delivered: a tick that carries submap chunks (the
        // volume's chunk at each emit, a frozen submap's at its freeze).
        let mut emitted = 0;
        if let Some(batch) = host
            .host()
            .take::<DenseMeshChunks>("mesh_chunk")
            .map_err(|e| format!("take mesh_chunk: {e}"))?
        {
            mesh_outputs += 1;
            emitted = 1;
            mesh_ms.push(timing.mesh_ms);
            // The latest chunk of each submap (a frozen one comes after its
            // volume's last current chunk, so it wins); the sizes add up to
            // the mesh.
            for chunk in &batch.chunks {
                chunk_sizes.insert(chunk.submap, (chunk.vertices, chunk.triangles));
            }
            let (vertices, triangles) = chunk_sizes
                .values()
                .fold((0, 0), |(v, t), &(cv, ct)| (v + cv, t + ct));
            last_mesh = Some((vertices, triangles, timing.submaps));
        }
        let mut depth = 0;
        if host
            .host()
            .take_value("depth")
            .map_err(|e| format!("take depth: {e}"))?
            .is_some()
        {
            depth_outputs += 1;
            depth = 1;
        }
        let elapsed = tick.elapsed();
        let tick_ms_now = elapsed.as_secs_f64() * 1e3;
        let is_live = frame_index > 0 && frame_index < live_end && tail == 0;
        if is_live {
            live.ticks.push(tick_ms_now);
            live.depth += depth;
            live.mesh += emitted;
            live.processed += timing.processed;
            live.arrived = timing.arrived;
            live.wall_s = (tick + elapsed).duration_since(clock0).as_secs_f64();
        } else if frame_index == live_end && tail == 0 {
            flush_tick = Some(serde_json::json!({
                "frame": frame_index,
                "tick_ms": tick_ms_now,
                "processed": timing.processed,
                "depth": depth,
                "mesh": emitted,
                "sweep_ms": timing.sweep_ms,
                "fill_ms": timing.fill_ms,
                "integrate_ms": timing.integrate_ms,
                "mesh_ms": timing.mesh_ms,
                "wait_ms": timing.wait_ms,
                "queued_before": live.queued_last,
            }));
        }
        for _ in 0..timing.processed {
            if let Some((key, arrived)) = arrivals.pop_front() {
                let late = frame_index as u64 - key;
                if is_live {
                    live.latency.push(late as f64);
                }
                let ms = (tick + elapsed)
                    .saturating_duration_since(arrived)
                    .as_secs_f64()
                    * 1e3;
                keyframe_latency.push(late as f64);
                keyframe_ms.push(ms);
                keyframes_csv.push_str(&format!("{key},{frame_index},{late},{ms:.3}\n"));
            }
        }
        ticks_csv.push_str(&format!(
            "{frame_index},{:.3},{},{:.3},{:.3},{:.3},{:.3},{emitted},{},{},{start_late_ms:.3},{outside_ms:.3},{},{},{},{:.3},{depth}\n",
            elapsed.as_secs_f64() * 1e3,
            timing.processed,
            timing.sweep_ms,
            timing.fill_ms,
            timing.integrate_ms,
            timing.mesh_ms,
            timing.pending,
            timing.dropped_keyframes,
            timing.queued_sweeps,
            timing.queued_integrations,
            timing.mesh_pending,
            timing.wait_ms,
        ));
        if is_live {
            live.queued_last = serde_json::json!({
                "pending": timing.pending,
                "queued_sweeps": timing.queued_sweeps,
                "queued_integrations": timing.queued_integrations,
                "mesh_pending": timing.mesh_pending,
            });
        }
        last_end = Instant::now();
        if frame_index == 0 {
            clock0 = last_end
                .checked_sub(std::time::Duration::from_nanos(args.frame_ns as u64))
                .unwrap_or(last_end);
        }
        tick_ms.push(elapsed.as_secs_f64() * 1e3);
        last_timing = Some(timing);
        frame_index += 1;
    }
    if let Some(path) = &args.ticks {
        std::fs::write(path, ticks_csv)?;
    }
    if let Some(path) = &args.keyframes {
        std::fs::write(path, keyframes_csv)?;
    }
    if let Some(path) = &args.step_trace {
        let mut csv = String::from("frame,job,unit,realtime,wall_ms,cpu_ms\n");
        for step in eidos_daedalus::dense::take_step_trace() {
            csv.push_str(&format!(
                "{},{},{},{},{:.4},{:.4}\n",
                step.frame,
                step.job,
                step.unit,
                u8::from(step.realtime),
                step.wall_ms,
                step.cpu_ms
            ));
        }
        std::fs::write(path, csv)?;
    }
    let keyframes = last_timing.as_ref().map_or(0, |t| t.keyframes);
    let (vertices, triangles, submaps) = last_mesh.unwrap_or_default();
    let tick_sorted = tick_ms.clone();
    #[cfg(feature = "gpu")]
    let pipeline_cache = {
        if let Err(e) = host.save_pipeline_cache() {
            eprintln!("pipeline cache save: {e:?}");
        }
        host.pipeline_cache_status().map(|c| {
            serde_json::json!({
                "path": c.path,
                "loaded_bytes": c.loaded_bytes,
                "file_bytes": c.file_bytes,
                "saves": c.saves,
                "error": c.error,
            })
        })
    };
    #[cfg(not(feature = "gpu"))]
    let pipeline_cache: Option<serde_json::Value> = None;
    let pct = |v: &[f64], q: f64| -> f64 {
        let mut v = v.to_vec();
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            return 0.0;
        }
        v[((v.len() - 1) as f64 * q).round() as usize]
    };
    let over = |ms: f64| live.ticks.iter().filter(|&&t| t > ms).count();
    let live_json = serde_json::json!({
        "frames": live.ticks.len(),
        "tick_ms_p50": pct(&live.ticks, 0.5),
        "tick_ms_p99": pct(&live.ticks, 0.99),
        "tick_ms_max": live.ticks.iter().cloned().fold(0.0, f64::max),
        "ticks_over_4ms": over(4.0),
        "ticks_over_6ms": over(6.0),
        "ticks_over_8_33ms": over(8.333),
        "late_frames": late_frames,
        "keyframes_submitted": live.arrived,
        "keyframes_processed": live.processed,
        // Depth outputs are capped by the config's `depth_hz` (at most that
        // many a second, after a keyframe): a limiter's count, not the
        // sweep's rate. `keyframes_processed` is the delivered dense work.
        "depth_delivered": live.depth,
        "depth_hz_cap": eidos_daedalus::dense::DenseConfig::default().depth_hz,
        "mesh_delivered": live.mesh,
        "depth_latency_ticks_p50": pct(&live.latency, 0.5),
        "depth_latency_ticks_p99": pct(&live.latency, 0.99),
        "depth_latency_ticks_max": live.latency.iter().cloned().fold(0.0, f64::max),
        "wall_s": live.wall_s,
        "depth_per_s": live.depth as f64 / live.wall_s.max(1e-9),
        "mesh_per_s": live.mesh as f64 / live.wall_s.max(1e-9),
        "keyframes_per_s": live.processed as f64 / live.wall_s.max(1e-9),
        "queued_at_end": live.queued_last,
    });
    #[cfg(feature = "gpu")]
    let audit = {
        let (after, late) = eidos_daedalus::gpu::creates_after_warm();
        serde_json::json!({
            "gpu_creates": eidos_daedalus::gpu::creates(),
            "gpu_creates_after_warm": after,
            "after_warm": late,
            "copies": eidos_daedalus::gpu::copy_report(),
        })
    };
    #[cfg(not(feature = "gpu"))]
    let audit = serde_json::Value::Null;
    let summary = serde_json::json!({
        "live": live_json,
        // The vision core's work per keyframe (every tick, the flush's GPU
        // waits taken out): what the GPU path saves against the CPU's.
        "vision_core_ms_per_keyframe": (sweep_total + fill_total + integrate_total + mesh_total - wait_total)
            / (keyframes.max(1) as f64),
        "flush_tick": flush_tick,
        "late_frames_tail": late_tail,
        "audit": audit,
        "sweep_ms_total": sweep_total,
        "sweep_ms_per_keyframe": sweep_total / (keyframes.max(1) as f64),
        "backend": backend,
        "gpu_ms_p50": median(&mut gpu_ms.clone()),
        "fill_ms_total": fill_total,
        "integrate_ms_total": integrate_total,
        "mesh_ms_total": mesh_total,
        "tick_ms_p90": pct(&tick_ms, 0.9),
        "tick_ms_p99_all": pct(&tick_ms, 0.99),
        "tick_ms_p99": pct(&live.ticks, 0.99),
        "mesh_ms_p50": median(&mut mesh_ms.clone()),
        "mesh_ms_max": mesh_ms.iter().cloned().fold(0.0, f64::max),
        "mesh_emits": mesh_ms.len(),
        "keyframe_frames_late_p50": median(&mut keyframe_latency.clone()),
        "keyframe_frames_late_max": keyframe_latency.iter().cloned().fold(0.0, f64::max),
        "keyframe_ms_p50": median(&mut keyframe_ms.clone()),
        "keyframe_ms_max": keyframe_ms.iter().cloned().fold(0.0, f64::max),
        "cpu_s": cpu_s(),
        "frames": frame_index,
        "tail_frames": tail,
        "posed": poses.len().min(frame_index),
        "keyframes": keyframes,
        "arrived": last_timing.as_ref().map_or(0, |t| t.arrived),
        "keyframe_rate": last_timing.as_ref().map_or(0.0, |t| t.keyframe_rate),
        "budget_ms": last_timing.as_ref().map_or(0.0, |t| t.budget_ms),
        "spacing": last_timing.as_ref().map_or(0, |t| t.spacing),
        "cost_ms": last_timing.as_ref().map_or(0.0, |t| t.cost_ms),
        "dropped_keyframes": dropped_keyframes,
        "dropped_blocks": dropped_blocks,
        "max_blocks_seen": max_blocks,
        "submaps": submaps,
        "mesh_outputs": mesh_outputs,
        "depth_outputs": depth_outputs,
        "vertices": vertices,
        "triangles": triangles,
        "tick_ms_p50": median(&mut tick_sorted.clone()),
        "tick_ms_max": tick_sorted.iter().cloned().fold(0.0, f64::max),
        "first_tick_ms": tick_ms.first().copied().unwrap_or(0.0),
        // The first tick is the node's setup, before the real-time schedule
        // (not in `live`).
        "setup_tick_ms": tick_ms.first().copied().unwrap_or(0.0),
        "realtime": args.realtime,
        "late_frames": late_frames,
        "pipeline_cache": pipeline_cache,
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
