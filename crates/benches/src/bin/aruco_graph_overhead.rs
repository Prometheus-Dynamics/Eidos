//! Per-frame overhead of running the staged ArUco/AprilTag pipeline as a
//! Daedalus graph, against the same stages called directly, on a raw grey
//! video. Single-threaded; pin it to one core (`taskset -c N`).
//!
//! ```text
//! aruco_graph_overhead --video RAW --width W --height H [--stride S]
//!     [--dict 36h11|4x4_50|NAME] [--frames N] [--start N] [--runs N]
//!     [--graph group|template|both] [--companion on|off] [--jsonl OUT]
//! ```
//!
//! Each frame goes through, in turn:
//!
//! - `bare`: the stage objects called directly (mask prep on the half-size
//!   level into runs, quads from runs, decode with its validation off,
//!   validation, refinement), the chain of the detector template;
//! - `group`: the `eidos:detectors.aruco` / `eidos:detectors.apriltag`
//!   node group in a `HostGraph` (the planner expands it into the stage
//!   nodes);
//! - `template`: the per-stage detector template graph (`detector_graph`).
//!
//! Graphs run at `MetricsLevel::Detailed`. Per frame and graph the bench
//! reports:
//!
//! - `wall`: push + tick + take of the outputs, timed around the calls;
//! - `handlers`: the sum of the nodes' `handler_duration`;
//! - `overhead` = `wall - handlers`, and `tick_overhead` = the tick's
//!   `graph_duration - handlers`; `unattributed`: the executor's own
//!   `unattributed_runtime_duration`;
//! - `vs_bare` = `wall - bare` (bare is the sum of the direct stage calls);
//! - from the edge metrics: adapter conversions, payload clones and copied
//!   bytes, transports; from the nodes (built with `stage-timing`): the
//!   `eidos.copies` / `eidos.copy_bytes` copies they made, and their
//!   `eidos.<stage>.<sub-step>` times (`record ...` rows) next to the bare
//!   chain's.
//!
//! The graph's detections are checked against the bare chain's on every
//! frame (counts and ids). `--companion off` pushes frames without their
//! half-size pyramid level: the mask node downscales it itself (a copy),
//! and the bare chain does the same downscale, timed as its `pyramid`.
//! With `--companion on` (default) the level is attached before the push,
//! as a camera ISP provides it, and not timed.
//!
//! `--jsonl OUT` writes one line per frame and graph: `{"frame","seq",
//! "ts_ns","graph","wall_ns","handlers_ns","overhead_ns","tick_ns",
//! "tick_overhead_ns","unattributed_ns","bare_ns","nodes":{label:ns},
//! "adapters","clones","copied_bytes","transports","node_copies",
//! "node_copy_bytes","records":{label:eidos.stage}}`, keyed like the stage
//! records (`seq` + `ts_ns`); `records` (the nodes' `eidos.stage` Json
//! metrics) only with `stage-timing`. Build without `stage-timing` to
//! measure the overhead: the nodes' records cost time and allocations of
//! their own.
//!
//! Daedalus is adding a rolling per-frame overhead report
//! (`HostGraph::frame_overhead()`, `last_frame_tick()`) with the tick split
//! into inject/inputs/adapters/handlers/drain/dispatch and runtime copy and
//! allocation counters. TODO: read those once Eidos is on that Daedalus;
//! until then this bench derives the overhead from `ExecutionTelemetry`
//! (per-tick, which itself allocates), all of it in `tick_sample`, the one
//! place that changes.

use std::{
    collections::BTreeMap,
    fs,
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use daedalus::engine::{Engine, EngineConfig, HostGraph, MetricsLevel};
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::plugins::PluginRegistry;
use daedalus::runtime::{CustomMetricValue, ExecutionTelemetry};
use eidos_aruco::{
    ArucoDetections, ArucoMaskPrep, ArucoQuads, CandidateQuadFinder, CompactRunImage,
    CornerRefineCornersArgs, CornerRefiner, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs,
    MarkerValidator, QuadDetectionDecoder, RefinedCorners, ValidatedDetections,
};
use eidos_core::stage_timing::instant_ns;
use eidos_core::{
    BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution,
    plane_layout_with_stride,
};
use eidos_daedalus::aruco::{
    DecodeConfig, Dictionary, MaskPrepConfig, QuadConfig, RefineConfig, ValidateConfig,
    rescale_quads_to_frame, subpixel_quads_to_frame,
};
use eidos_daedalus::templates::{DetectorTemplate, detector_graph, detector_group_graph, ports};
use eidos_daedalus::types::{Detections, PyramidPlacement};
use styx_core::buffer::box_downscale_luma_in;
use styx_core::daedalus::shared_frame_payload;

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "aruco_graph_overhead --video RAW --width W --height H [--stride S] \
[--dict 36h11|4x4_50|NAME] [--frames N] [--start N] [--runs N] [--graph group|template|both] \
[--companion on|off] [--jsonl OUT]";

struct Args {
    video: PathBuf,
    width: usize,
    height: usize,
    stride: usize,
    dictionary: Dictionary,
    frames: Option<usize>,
    start: usize,
    runs: usize,
    group: bool,
    template: bool,
    companion: bool,
    jsonl: Option<PathBuf>,
}

fn parse_args() -> BoxResult<Args> {
    let mut args = Args {
        video: PathBuf::new(),
        width: 0,
        height: 0,
        stride: 0,
        dictionary: Dictionary::AprilTag36h11,
        frames: None,
        start: 0,
        runs: 1,
        group: true,
        template: true,
        companion: true,
        jsonl: None,
    };
    let (mut video, mut width, mut height, mut stride) = (None, None, None, None);
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| iter.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--video" => video = Some(PathBuf::from(value("--video")?)),
            "--width" => width = Some(value("--width")?.parse()?),
            "--height" => height = Some(value("--height")?.parse()?),
            "--stride" => stride = Some(value("--stride")?.parse()?),
            "--dict" => args.dictionary = parse_dictionary(&value("--dict")?)?,
            "--frames" => args.frames = Some(value("--frames")?.parse()?),
            "--start" => args.start = value("--start")?.parse()?,
            "--runs" => args.runs = value("--runs")?.parse()?,
            "--graph" => {
                (args.group, args.template) = match value("--graph")?.as_str() {
                    "group" => (true, false),
                    "template" => (false, true),
                    "both" => (true, true),
                    other => return Err(format!("unknown graph {other}").into()),
                }
            }
            "--companion" => {
                args.companion = match value("--companion")?.as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("--companion takes on|off, not {other}").into()),
                }
            }
            "--jsonl" => args.jsonl = Some(PathBuf::from(value("--jsonl")?)),
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}").into()),
        }
    }
    args.video = video.ok_or("--video is required")?;
    args.width = width.ok_or("--width is required")?;
    args.height = height.ok_or("--height is required")?;
    args.stride = stride.unwrap_or(args.width);
    if args.width == 0 || args.height == 0 || args.stride < args.width || args.runs == 0 {
        return Err("need width, height > 0, stride >= width and runs >= 1".into());
    }
    Ok(args)
}

fn parse_dictionary(name: &str) -> BoxResult<Dictionary> {
    Ok(match name {
        "36h11" | "apriltag_36h11" => Dictionary::AprilTag36h11,
        "16h5" | "apriltag_16h5" => Dictionary::AprilTag16h5,
        "4x4_50" | "aruco_4x4_50" => Dictionary::Aruco4x4_50,
        other => return Err(format!("unknown dictionary {other}").into()),
    })
}

fn ns(duration: Duration) -> u64 {
    duration.as_nanos().min(u128::from(u64::MAX)) as u64
}

/// The detector template's stages, called directly.
struct BareChain {
    level_pool: BufferPool,
    prep: ArucoMaskPrep,
    finder: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    runs: CompactRunImage,
    quads: ArucoQuads,
    subpixel: RefinedCorners,
    decoded: ArucoDetections,
    decoded_corners: RefinedCorners,
    validated: ValidatedDetections,
    kept_corners: RefinedCorners,
    refined: RefinedCorners,
    /// Per-stage times of the last frame: pyramid (only without a
    /// companion), mask, quads, decode, validate, refine.
    stage_ns: [u64; 6],
}

const BARE_STAGES: [&str; 6] = ["pyramid", "mask", "quads", "decode", "validate", "refine"];

impl BareChain {
    fn new(dictionary: Dictionary) -> Self {
        let decode = DecodeConfig {
            dictionary,
            validate: false,
            ..DecodeConfig::default()
        };
        let validate = ValidateConfig {
            dictionary,
            ..ValidateConfig::default()
        };
        Self {
            level_pool: BufferPool::lazy(0, 4),
            prep: ArucoMaskPrep::new(MaskPrepConfig::default().stage_config()),
            finder: CandidateQuadFinder::new(QuadConfig::default().stage_config()),
            decoder: decode.decoder(),
            validator: validate.validator(),
            refiner: CornerRefiner::new(RefineConfig::default().stage_config()),
            runs: CompactRunImage::default(),
            quads: ArucoQuads::default(),
            subpixel: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_corners: RefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_corners: RefinedCorners::default(),
            refined: RefinedCorners::default(),
            stage_ns: [0; 6],
        }
    }

    fn run(&mut self, frame: &FrameLease) -> BoxResult<()> {
        let t0 = Instant::now();
        let downscaled;
        let plane = match frame.pyramid_level(1) {
            Some(level) => level,
            None => {
                downscaled = box_downscale_luma_in(frame, 64, &self.level_pool)?;
                &downscaled
            }
        };
        let t1 = Instant::now();
        let size = |frame: &FrameLease| {
            let resolution = frame.meta().format.resolution;
            (resolution.width.get(), resolution.height.get())
        };
        let ((width, height), (frame_width, frame_height)) = (size(plane), size(frame));
        let placement = PyramidPlacement {
            level: 1,
            width,
            height,
            frame_width,
            frame_height,
        };
        self.prep.apply_runs_into(plane, &mut self.runs)?;
        let t2 = Instant::now();
        self.finder.apply_runs_into(&self.runs, &mut self.quads)?;
        subpixel_quads_to_frame(&self.quads, &placement, true, &mut self.subpixel);
        rescale_quads_to_frame(&mut self.quads, &placement);
        let t3 = Instant::now();
        self.decoder.apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame,
                quads: &self.subpixel,
            },
            &mut self.decoded,
            &mut self.decoded_corners,
        )?;
        let t4 = Instant::now();
        self.validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_corners,
            },
            &mut self.validated,
            &mut self.kept_corners,
        )?;
        let t5 = Instant::now();
        self.refiner.apply_corners_into(
            CornerRefineCornersArgs {
                frame,
                corners: &self.kept_corners,
            },
            &mut self.refined,
        )?;
        let t6 = Instant::now();
        self.stage_ns = [t1 - t0, t2 - t1, t3 - t2, t4 - t3, t5 - t4, t6 - t5].map(ns);
        Ok(())
    }
}

/// One graph and its per-frame series.
struct GraphRun {
    name: &'static str,
    host: HostGraph<HandlerRegistry>,
    labels: Vec<String>,
    series: BTreeMap<String, Vec<u64>>,
    counters: BTreeMap<&'static str, u64>,
    mismatches: usize,
}

impl GraphRun {
    fn new(name: &'static str, host: HostGraph<HandlerRegistry>) -> Self {
        let labels = host.node_labels();
        Self {
            name,
            host,
            labels,
            series: BTreeMap::new(),
            counters: BTreeMap::new(),
            mismatches: 0,
        }
    }

    fn push_series(&mut self, name: &str, value: u64) {
        self.series.entry(name.to_owned()).or_default().push(value);
    }
}

fn compile(
    registry: &PluginRegistry,
    graph: daedalus::planner::Graph,
) -> BoxResult<HostGraph<HandlerRegistry>> {
    let engine = Engine::new(EngineConfig::default().with_metrics_level(MetricsLevel::Detailed))?;
    Ok(engine.compile_registry(registry, graph)?)
}

/// Sums of the per-edge counters of one tick.
#[derive(Default)]
struct EdgeTotals {
    adapters: u64,
    adapter_ns: u64,
    clones: u64,
    copied_bytes: u64,
    transports: u64,
    transport_bytes: u64,
}

fn edge_totals(telemetry: &ExecutionTelemetry) -> EdgeTotals {
    let mut totals = EdgeTotals::default();
    for edge in telemetry.edge_metrics.values() {
        totals.adapters += edge.adapter_count;
        totals.adapter_ns += ns(edge.adapter_duration);
        totals.clones += edge.payload_clone_count;
        totals.copied_bytes += edge.copied_bytes;
        totals.transports += edge.transport_count;
        totals.transport_bytes += edge.transport_bytes;
    }
    totals
}

/// Copies the Eidos nodes made (custom metrics, `stage-timing` builds).
fn node_copies(telemetry: &ExecutionTelemetry) -> (u64, u64) {
    let (mut count, mut bytes) = (0, 0);
    for node in telemetry.node_metrics.values() {
        if let Some(CustomMetricValue::Counter(n)) = node.custom.get("eidos.copies") {
            count += n;
        }
        if let Some(CustomMetricValue::Bytes(n)) = node.custom.get("eidos.copy_bytes") {
            bytes += n;
        }
    }
    (count, bytes)
}

/// What one tick cost, read from the runtime: the seam between this bench
/// and Daedalus's counters. Today it reads the per-tick
/// `ExecutionTelemetry` (Daedalus e7e88fc); once Eidos is on a Daedalus with
/// `HostGraph::last_frame_tick()` / `frame_overhead()`, only this reader
/// changes (TODO: switch after the dependency upgrade).
struct TickSample {
    /// The executor's `graph_duration`.
    tick: u64,
    /// Sum of the nodes' `handler_duration`.
    handlers: u64,
    /// The executor's `unattributed_runtime_duration`.
    unattributed: u64,
    /// Handler time per node label.
    nodes: BTreeMap<String, u64>,
    /// The nodes' `eidos.stage` records, as JSON (`stage-timing` builds).
    records: Vec<(String, String)>,
    /// The nodes' `Duration` custom metrics (`eidos.<stage>.<sub-step>`).
    sub_steps: Vec<(String, u64)>,
    edges: EdgeTotals,
    /// Copies the Eidos nodes made (`eidos.copies`, `eidos.copy_bytes`).
    copies: u64,
    copy_bytes: u64,
}

fn tick_sample(telemetry: &ExecutionTelemetry, labels: &[String]) -> TickSample {
    let mut handlers = 0u64;
    let mut nodes = BTreeMap::new();
    let mut records = Vec::new();
    let mut sub_steps = Vec::new();
    for (node, metrics) in telemetry.node_metrics.iter() {
        let handler = ns(metrics.handler_duration);
        handlers += handler;
        let label = labels
            .get(node)
            .cloned()
            .unwrap_or_else(|| format!("node{node}"));
        for (name, value) in &metrics.custom {
            match value {
                CustomMetricValue::Json(record) if name == "eidos.stage" => {
                    records.push((label.clone(), record.to_string()));
                }
                CustomMetricValue::Duration(duration) => {
                    sub_steps.push((format!("{label} {name}"), ns(*duration)));
                }
                _ => {}
            }
        }
        nodes.insert(label, handler);
    }
    let (copies, copy_bytes) = node_copies(telemetry);
    TickSample {
        tick: ns(telemetry.graph_duration),
        handlers,
        unattributed: ns(telemetry.unattributed_runtime_duration),
        nodes,
        records,
        sub_steps,
        edges: edge_totals(telemetry),
        copies,
        copy_bytes,
    }
}

fn read_frame(file: &mut impl Read, buffer: &mut [u8]) -> BoxResult<bool> {
    let mut filled = 0usize;
    while filled < buffer.len() {
        let read = file.read(&mut buffer[filled..])?;
        if read == 0 {
            if filled == 0 {
                return Ok(false);
            }
            return Err(format!("video ends inside a frame ({filled} bytes)").into());
        }
        filled += read;
    }
    Ok(true)
}

fn ids(detections: &ArucoDetections) -> Vec<u32> {
    detections
        .items
        .iter()
        .map(|detection| detection.id)
        .collect()
}

fn percentile(sorted: &[u64], q: f64) -> u64 {
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

fn print_series(name: &str, values: &mut [u64]) {
    if values.is_empty() {
        return;
    }
    values.sort_unstable();
    let mean = values.iter().map(|v| *v as f64).sum::<f64>() / values.len() as f64;
    println!(
        "  {name:<28} p50 {:>8.1} p99 {:>8.1} max {:>8.1} mean {:>8.1}",
        percentile(values, 0.5) as f64 / 1e3,
        percentile(values, 0.99) as f64 / 1e3,
        values[values.len() - 1] as f64 / 1e3,
        mean / 1e3
    );
}

#[allow(clippy::too_many_lines)]
fn main() -> BoxResult<()> {
    let args = parse_args()?;
    let mut registry = PluginRegistry::new();
    eidos_daedalus::install(&mut registry)?;
    let mut graphs = Vec::new();
    if args.group {
        graphs.push(GraphRun::new(
            "group",
            compile(&registry, detector_group_graph(&registry, args.dictionary)?)?,
        ));
    }
    if args.template {
        graphs.push(GraphRun::new(
            "template",
            compile(
                &registry,
                detector_graph(&registry, &DetectorTemplate::aruco(args.dictionary))?,
            )?,
        ));
    }
    let mut bare = BareChain::new(args.dictionary);
    let mut bare_series: BTreeMap<&'static str, Vec<u64>> = BTreeMap::new();
    let mut jsonl = match &args.jsonl {
        Some(path) => Some(BufWriter::new(fs::File::create(path)?)),
        None => None,
    };

    let frame_bytes = args.stride * args.height;
    let resolution =
        Resolution::new(args.width as u32, args.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::GREY, resolution, ColorSpace::Unknown);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, args.stride);
    let frame_pool = BufferPool::with_limits(4, frame_bytes.max(layout.len), 4);
    let pyramid_pool = BufferPool::lazy(0, 4);
    let mut frames = 0usize;
    let mut line = String::new();
    for run in 0..args.runs {
        let mut file = BufReader::with_capacity(frame_bytes * 2, fs::File::open(&args.video)?);
        let (mut index, mut processed) = (0usize, 0usize);
        loop {
            if args.frames.is_some_and(|limit| processed >= limit) {
                break;
            }
            let mut buffer = frame_pool.lease();
            buffer.resize(frame_bytes);
            if !read_frame(&mut file, buffer.as_mut_slice())? {
                break;
            }
            if index < args.start {
                index += 1;
                continue;
            }
            let mut meta = FrameMeta::new(format, index as u64);
            meta.backend = Some(styx_core::buffer::BackendFrameMeta::Native(
                styx_core::buffer::NativeFrameMeta {
                    sequence: index as u32,
                    ..Default::default()
                },
            ));
            let mut frame = FrameLease::single_plane(meta, buffer, layout.len, args.stride);
            if args.companion {
                frame = frame.with_box_pyramid_in(1, 64, &pyramid_pool)?;
            }
            let frame = Arc::new(frame);

            bare.run(&frame)?;
            let bare_ns: u64 = bare.stage_ns.iter().sum();
            for (stage, value) in BARE_STAGES.iter().zip(bare.stage_ns) {
                if *stage != "pyramid" || !args.companion {
                    bare_series.entry(stage).or_default().push(value);
                }
            }
            bare_series.entry("total").or_default().push(bare_ns);
            let expected = ids(&bare.validated.kept);

            for graph in &mut graphs {
                let start = Instant::now();
                graph
                    .host
                    .push_payload(ports::FRAME, shared_frame_payload(Arc::clone(&frame)));
                let telemetry = graph.host.tick()?;
                let detections = graph.host.take_payload(ports::DETECTIONS);
                let rejected = graph.host.take_payload(ports::REJECTED);
                let refined = graph.host.take_payload(ports::REFINED_CORNERS);
                let wall = ns(start.elapsed());
                let actual = detections
                    .as_ref()
                    .and_then(|payload| payload.get_ref::<Detections>())
                    .map(|detections| ids(&detections.detections))
                    .unwrap_or_default();
                drop((detections, rejected, refined));
                if actual != expected {
                    graph.mismatches += 1;
                }
                let TickSample {
                    tick,
                    handlers,
                    unattributed,
                    nodes,
                    records,
                    sub_steps,
                    edges,
                    copies,
                    copy_bytes,
                } = tick_sample(&telemetry, &graph.labels);
                for (name, value) in sub_steps {
                    graph.push_series(&format!("record {name}"), value);
                }
                graph.push_series("wall", wall);
                graph.push_series("handlers", handlers);
                graph.push_series("overhead (wall - handlers)", wall.saturating_sub(handlers));
                graph.push_series("tick", tick);
                graph.push_series("tick - handlers", tick.saturating_sub(handlers));
                graph.push_series("unattributed", unattributed);
                graph.push_series("vs bare (wall - bare)", wall.saturating_sub(bare_ns));
                for (label, value) in &nodes {
                    graph.push_series(&format!("node {label}"), *value);
                }
                for (name, value) in [
                    ("adapters", edges.adapters),
                    ("adapter_ns", edges.adapter_ns),
                    ("payload_clones", edges.clones),
                    ("copied_bytes", edges.copied_bytes),
                    ("transports", edges.transports),
                    ("transport_bytes", edges.transport_bytes),
                    ("node_copies", copies),
                    ("node_copy_bytes", copy_bytes),
                ] {
                    *graph.counters.entry(name).or_default() += value;
                }
                if run == 0
                    && let Some(out) = jsonl.as_mut()
                {
                    use std::fmt::Write as _;
                    line.clear();
                    let _ = write!(
                        line,
                        "{{\"frame\":{index},\"seq\":{index},\"ts_ns\":{},\"t0_ns\":{},\"graph\":\"{}\",\"wall_ns\":{wall},\"handlers_ns\":{handlers},\"overhead_ns\":{},\"tick_ns\":{tick},\"tick_overhead_ns\":{},\"unattributed_ns\":{},\"bare_ns\":{bare_ns},\"nodes\":{{",
                        frame.meta().timestamp,
                        instant_ns(start),
                        graph.name,
                        wall.saturating_sub(handlers),
                        tick.saturating_sub(handlers),
                        unattributed,
                    );
                    for (k, (label, value)) in nodes.iter().enumerate() {
                        let comma = if k > 0 { "," } else { "" };
                        let _ = write!(line, "{comma}\"{label}\":{value}");
                    }
                    let _ = write!(
                        line,
                        "}},\"adapters\":{},\"clones\":{},\"copied_bytes\":{},\"transports\":{},\"node_copies\":{copies},\"node_copy_bytes\":{copy_bytes}",
                        edges.adapters, edges.clones, edges.copied_bytes, edges.transports
                    );
                    if !records.is_empty() {
                        line.push_str(",\"records\":{");
                        for (k, (label, record)) in records.iter().enumerate() {
                            let comma = if k > 0 { "," } else { "" };
                            let _ = write!(line, "{comma}\"{label}\":{record}");
                        }
                        line.push('}');
                    }
                    line.push_str("}\n");
                    out.write_all(line.as_bytes())?;
                }
            }
            frames += 1;
            index += 1;
            processed += 1;
        }
    }
    if let Some(out) = jsonl.as_mut() {
        out.flush()?;
    }

    println!(
        "== {} {}x{} dict {} frames {} x runs {} companion {} stage_timing {} ==",
        args.video.display(),
        args.width,
        args.height,
        args.dictionary.name(),
        frames / args.runs.max(1),
        args.runs,
        if args.companion {
            "on"
        } else {
            "off (nodes downscale)"
        },
        eidos_aruco::STAGE_TIMING,
    );
    println!("bare stages (us per frame, this machine):");
    for stage in [
        "pyramid", "mask", "quads", "decode", "validate", "refine", "total",
    ] {
        if let Some(values) = bare_series.get_mut(stage) {
            print_series(stage, values);
        }
    }
    for graph in &mut graphs {
        println!(
            "graph {} ({} nodes; detections differ from bare on {} frames):",
            graph.name,
            graph.labels.len(),
            graph.mismatches
        );
        let order: Vec<String> = graph.series.keys().cloned().collect();
        let first = [
            "wall",
            "handlers",
            "overhead (wall - handlers)",
            "tick",
            "tick - handlers",
            "unattributed",
            "vs bare (wall - bare)",
        ];
        for name in first.iter().map(|name| name.to_string()).chain(
            order
                .into_iter()
                .filter(|name| !first.contains(&name.as_str())),
        ) {
            if let Some(values) = graph.series.get_mut(&name) {
                print_series(&name, values);
            }
        }
        let per_frame = |total: u64| total as f64 / frames.max(1) as f64;
        let counters: Vec<String> = graph
            .counters
            .iter()
            .map(|(name, total)| format!("{name} {:.2}", per_frame(*total)))
            .collect();
        println!("  per frame: {}", counters.join(", "));
    }
    let mismatched: usize = graphs.iter().map(|graph| graph.mismatches).sum();
    if mismatched > 0 {
        return Err(format!("{mismatched} graph frames differ from the bare stages").into());
    }
    Ok(())
}
