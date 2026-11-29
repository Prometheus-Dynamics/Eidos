//! The whole vision graph on one core, as an application deploys it: the
//! tracked tag group, the live mapper on its tags and the dense
//! reconstruction on the mapper's pose, built by
//! `templates::tracked_detector_graph` with the default node configs, ticked
//! once per frame on one thread.
//!
//! ```text
//! whole_graph_bench RAW[,RAW...] WIDTH HEIGHT --tag-size M --calibration JSON
//!     [--frames N] [--frame-ns NS] [--metrics off|detailed]
//!     [--ticks CSV]
//! ```
//!
//! `--calibration` is a `CameraCalibration` as JSON (`live_map_node_bench
//! --save-calibration` writes one); it reaches both mappers as a graph
//! constant. Frames are stamped `frame * NS` (`--frame-ns`, 8,333,333 by
//! default: 120 fps, the frame budget the graph is judged against; the dense
//! node's mesh rate runs on these stamps).
//!
//! Per frame the bench times push, tick and take of every host output, and
//! `--ticks CSV` writes one row per frame: that wall time, the mapper's own
//! `frame_ms` and `map_ms` and its stages, the dense node's work this tick
//! (sweep, fill, integrate, mesh) and whether it finished a keyframe. With
//! `--metrics detailed` the rows also carry each node's handler time,
//! summed into the tag nodes, the mapper and the dense node; the probe
//! itself costs time, so judge the whole-graph numbers on `--metrics off`
//! (the default) and the split on `detailed`.
//!
//! Single-core: pin it with `taskset -c N` (the board: `pincpu N`).

use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::sync::Arc;
use std::time::Instant;

use daedalus::prelude::{Config, LoadOptions, LoadedHost, plan};
use daedalus_cpu::CpuBackend;
use daedalus_registry::Registry;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::dense::{DenseConfig, DenseTiming};
use eidos_daedalus::mapping::{MapPose, MapTiming, MappingConfig};
use eidos_daedalus::templates::{
    StructuredInput, TrackedDetectorTemplate, ports, tracked_detector_graph,
};
use eidos_daedalus::types::CameraCalibration;

type BoxError = Box<dyn Error>;

/// The host outputs read every tick, besides the pose and the two timings.
const DRAINED: [&str; 7] = [
    ports::DETECTIONS,
    ports::REJECTED,
    ports::REFINED_CORNERS,
    ports::MAP_SNAPSHOT,
    ports::MAP_TRAJECTORY,
    ports::DENSE_MESH_CHUNK,
    ports::DENSE_TRANSFORMS,
];

struct Args {
    raw: String,
    width: u32,
    height: u32,
    tag_size: f64,
    calibration: String,
    frames: usize,
    frame_ns: u64,
    detailed: bool,
    ticks: Option<String>,
}

fn parse_args() -> Result<Args, BoxError> {
    let usage = "RAW WIDTH HEIGHT --tag-size M --calibration JSON";
    let mut argv = std::env::args().skip(1);
    let raw = argv.next().ok_or(usage)?;
    let width: u32 = argv.next().ok_or("WIDTH")?.parse()?;
    let height: u32 = argv.next().ok_or("HEIGHT")?.parse()?;
    let mut args = Args {
        raw,
        width,
        height,
        tag_size: f64::NAN,
        calibration: String::new(),
        frames: usize::MAX,
        frame_ns: 8_333_333,
        detailed: false,
        ticks: None,
    };
    while let Some(flag) = argv.next() {
        let value = argv.next().ok_or("flag needs a value")?;
        match flag.as_str() {
            "--tag-size" => args.tag_size = value.parse()?,
            "--calibration" => args.calibration = value,
            "--frames" => args.frames = value.parse()?,
            "--frame-ns" => args.frame_ns = value.parse()?,
            "--metrics" => {
                args.detailed = match value.as_str() {
                    "off" => false,
                    "detailed" => true,
                    other => return Err(format!("--metrics off|detailed, not {other}").into()),
                }
            }
            "--ticks" => args.ticks = Some(value),
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if args.tag_size.is_nan() || args.tag_size <= 0.0 || args.calibration.is_empty() {
        return Err(usage.into());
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
    fn open(args: &Args) -> Self {
        Self {
            paths: args.raw.split(',').map(str::to_owned).collect(),
            next_path: 0,
            reader: None,
            pixels: vec![0u8; (args.width * args.height) as usize],
        }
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

/// A grey frame of the clip's pixels, stamped `t_ns`.
fn grey_frame(pixels: &[u8], width: u32, height: u32, t_ns: u64) -> Arc<FrameLease> {
    let resolution = Resolution::new(width, height).expect("size");
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    Arc::new(frame_from_visible_bytes(format, t_ns, pixels).expect("grey frame"))
}

/// The node a handler label belongs to.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Tags,
    Map,
    Dense,
    Io,
}

/// p50 / p99 / max of `values`: the sample nearest to `(n - 1) * q`, the
/// position `scripts/run_percentiles.py` interpolates at.
fn summary(values: &[f64]) -> (f64, f64, f64) {
    if values.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    (rank(0.5), rank(0.99), sorted[sorted.len() - 1])
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let calibration: CameraCalibration =
        serde_json::from_str(&std::fs::read_to_string(&args.calibration)?)?;

    let mut registry = Registry::new();
    eidos_daedalus::register(&mut registry)?;
    let mut template = TrackedDetectorTemplate::new(Dictionary::AprilTag36h11, 8)
        .with_live_map(MappingConfig {
            tag_size_m: args.tag_size,
            dictionary: Dictionary::AprilTag36h11,
            ..MappingConfig::default()
        })
        .with_dense_map(DenseConfig::default());
    template.camera = StructuredInput::Constant(calibration);
    let graph = tracked_detector_graph(&template)?;
    let planned = plan(&graph, &registry, &[&CpuBackend], &Config::default())
        .map_err(|e| format!("{e:?}"))?;
    let mut host =
        LoadedHost::load(planned, LoadOptions::default()).map_err(|e| format!("{e:?}"))?;

    let mut ticks = match &args.ticks {
        Some(path) => {
            let mut out = BufWriter::new(File::create(path)?);
            writeln!(
                out,
                "frame,tick_ms,tags_ms,map_node_ms,dense_node_ms,io_ms,map_frame_ms,map_ms,\
                 dense_sweep_ms,dense_fill_ms,dense_integrate_ms,dense_mesh_ms,dense_processed,\
                 dense_pending,posed,stages"
            )?;
            Some(out)
        }
        None => None,
    };
    let mut clip = Clip::open(&args);
    let mut tick_ms = Vec::new();
    let mut tags_ms = Vec::new();
    let mut map_ms = Vec::new();
    let mut dense_ms = Vec::new();
    let (mut posed, mut keyframes) = (0usize, 0u64);
    let mut backend = "";
    let mut stages = String::new();
    let mut frame_index = 0usize;
    while frame_index < args.frames && clip.next() {
        let t_ns = frame_index as u64 * args.frame_ns;
        let frame = grey_frame(&clip.pixels, args.width, args.height, t_ns);
        let started = Instant::now();
        host.host()
            .feed_foreign(
                ports::FRAME,
                eidos_daedalus::frames::styx_frame(frame.share())
                    .expect("frame value")
                    .into_handle(),
            )
            .map_err(|e| format!("{e:?}"))?;
        let _report = host.step().map_err(|e| format!("{e:?}"))?;
        if let Some(fault) = host.fault_reports().next() {
            return Err(format!("node {:?} failed: {}", fault.node(), fault.reason()).into());
        }
        let pose = host
            .host()
            .take::<MapPose>(ports::MAP_POSE)
            .map_err(|e| format!("{e:?}"))?;
        let map_timing = host
            .host()
            .take::<MapTiming>(ports::MAP_TIMING)
            .map_err(|e| format!("{e:?}"))?;
        let dense_timing = host
            .host()
            .take::<DenseTiming>(ports::DENSE_TIMING)
            .map_err(|e| format!("{e:?}"))?;
        for port in DRAINED {
            let _ = host.host().take_value(port).map_err(|e| format!("{e:?}"))?;
        }
        let _ = host
            .host()
            .take_value(ports::DENSE_STATUS)
            .map_err(|e| format!("{e:?}"))?;
        let wall = started.elapsed().as_secs_f64() * 1e3;
        tick_ms.push(wall);

        let handlers = [0.0f64; 4];
        let map = map_timing.unwrap_or_default();
        let dense = dense_timing.unwrap_or_default();
        let is_posed = pose.as_ref().is_some_and(|p| p.estimate.is_some());
        posed += usize::from(is_posed);
        keyframes += dense.processed;
        backend = dense.backend;
        let dense_work = dense.sweep_ms + dense.fill_ms + dense.integrate_ms + dense.mesh_ms;
        if args.detailed {
            tags_ms.push(handlers[Part::Tags as usize]);
            map_ms.push(handlers[Part::Map as usize]);
            dense_ms.push(handlers[Part::Dense as usize]);
        } else {
            // Without the probe: the mapper's and the dense node's own clocks,
            // and the rest of the tick for the tags and the runtime.
            map_ms.push(map.frame_ms);
            dense_ms.push(dense_work);
            tags_ms.push((wall - map.frame_ms - dense_work).max(0.0));
        }
        if let Some(out) = ticks.as_mut() {
            stages.clear();
            for (i, (name, ms)) in map.stages.iter().enumerate() {
                use std::fmt::Write as _;
                let sep = if i == 0 { "" } else { "|" };
                let _ = write!(stages, "{sep}{name}:{ms:.4}");
            }
            writeln!(
                out,
                "{frame_index},{wall:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{},{},{},{stages}",
                handlers[Part::Tags as usize],
                handlers[Part::Map as usize],
                handlers[Part::Dense as usize],
                handlers[Part::Io as usize],
                map.frame_ms,
                map.map_ms,
                dense.sweep_ms,
                dense.fill_ms,
                dense.integrate_ms,
                dense.mesh_ms,
                dense.processed,
                dense.pending,
                u8::from(is_posed),
            )?;
        }
        frame_index += 1;
    }
    if let Some(out) = ticks.as_mut() {
        out.flush()?;
    }

    let budget = args.frame_ns as f64 / 1e6;
    let over = tick_ms.iter().filter(|&&ms| ms > budget).count();
    eprintln!(
        "{frame_index} frames, posed {posed}, dense keyframes {keyframes} (backend {backend}), metrics {}",
        if args.detailed { "detailed" } else { "off" }
    );
    for (name, values) in [
        ("whole graph (push+tick+take)", &tick_ms),
        ("tags", &tags_ms),
        ("live map", &map_ms),
        ("dense", &dense_ms),
    ] {
        let (p50, p99, max) = summary(values);
        eprintln!("{name}: p50 {p50:.3} ms, p99 {p99:.3} ms, max {max:.3} ms");
    }
    eprintln!("frames over {budget:.2} ms: {over} of {frame_index}");
    Ok(())
}
