//! Per-frame overhead of running the staged ArUco/AprilTag pipeline as a
//! Daedalus graph, against the same stages called directly, on a raw grey
//! video. Single-threaded; pin it to one core (`taskset -c N`).
//!
//! ```text
//! aruco_graph_overhead --video RAW --width W --height H [--stride S]
//!     [--dict 36h11|4x4_50|NAME] [--frames N] [--start N] [--runs N]
//!     [--graph group|template|both|tracked] [--track-every N] [--companion on|off]
//!     [--metrics off|basic|detailed] [--daedalus-report] [--jsonl OUT]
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
//! With `--graph tracked` the chain is tracked detection instead
//! (`--track-every N`, full search at least every N frames, 8 by default):
//!
//! - `bare`: `TrackedTagDetector` called directly;
//! - `tracked_stages`: the tracked group (`eidos:detectors.*_tracked`), which
//!   the planner expands into the tracked stage nodes (`detectors.track_plan`,
//!   `track_windows`, the ArUco stages, `track_loss`, a second pass,
//!   `track_update`); its rows `... [full]` and `... [tracked]` split the
//!   frames by the plan, and `graph_overhead per node run` divides the
//!   overhead by the nodes that ran.
//!
//! The graphs' detections are checked against the bare chain's on every
//! frame (ids, in order; with `--graph tracked` the detections and refined
//! corners exactly); any difference fails the run.
//!
//! Per frame and graph the bench reads Daedalus's frame-path probe
//! (`HostGraph::enable_frame_overhead`, `last_frame_tick`: any metrics
//! level, no allocation in the tick) and reports p50/p99/max/mean of:
//!
//! - `wall`: push + tick + take of the outputs, timed around the calls, and
//!   `wall - handlers`, `wall - bare` (bare: the direct stage calls);
//! - the probe's split: `push`, `tick` = `inject + inputs + adapters
//!   (zero-copy, copying) + handlers + node_io + drain + dispatch`, `take`,
//!   `graph_overhead` (`tick - handlers`) and `queue_wait`;
//! - per tick: adapter runs, runtime copies and copied bytes, shared
//!   (`Arc`) clones, and with the `alloc-probe` feature (Daedalus's counting
//!   allocator installed) runtime, node-handler and host allocations.
//!
//! `--metrics` sets the engine's `MetricsLevel`: `off` (default without
//! `stage-timing`) measures the overhead alone; `detailed` (default with
//! `stage-timing`) adds per-node handler times and, in `stage-timing`
//! builds, the Eidos nodes' stage records (`record ...` rows: their
//! sub-steps; `node_copies`: the levels they downscaled), at the cost of
//! Daedalus's own telemetry. `--daedalus-report` prints Daedalus's
//! `frame_overhead()` table per graph as well.
//!
//! `--companion off` pushes frames without their half-size pyramid level:
//! the mask node downscales it itself (a copy), and the bare chain does the
//! same downscale, timed as its `pyramid`. With `--companion on` (default)
//! the level is attached before the push, as a camera ISP provides it, and
//! not timed.
//!
//! `--slices N` (with the companion) hands each graph its frame as a camera
//! does while the frame is still being read out: the frame and its level
//! carry `FrameProgress`, and a thread publishes their rows in `N` slices
//! over `--readout-us` (8000 by default; the pixels are final from the
//! start, only the progress moves). The tracked group's stage nodes read the
//! frame once complete.
//!
//! `--jsonl OUT` writes one line per frame and graph (first run):
//! `{"frame","seq","ts_ns","t0_ns","graph","wall_ns","bare_ns","tick":
//! FrameTickSample,"nodes":{label:ns},"node_copies","node_copy_bytes",
//! "records":{label:eidos.stage}}`, keyed like the stage records (`seq` +
//! `ts_ns`); `nodes` only at `detailed`, `records` only with `stage-timing`.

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
use daedalus::runtime::{CustomMetricValue, ExecutionTelemetry, FrameTickSample};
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
    DecodeConfig, Dictionary, MaskPrepConfig, QuadConfig, RefineConfig, TrackedGroupConfig,
    ValidateConfig, rescale_quads_to_frame, subpixel_quads_to_frame,
};
use eidos_daedalus::templates::{
    DetectorTemplate, detector_graph, detector_group_graph, ports, tracked_detector_group_graph,
};
use eidos_daedalus::types::{Detections, PyramidPlacement, RefinedCorners as RefinedOutput};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagDetector, TrackedTagOutput};
use styx_core::buffer::box_downscale_luma_in;
use styx_core::daedalus::shared_frame_payload;

// Daedalus's counting allocator, attributing allocations to the runtime,
// the node handlers and the host-bridge calls (`FrameTickSample::*_allocs`).
#[cfg(feature = "alloc-probe")]
#[global_allocator]
static ALLOC: daedalus::alloc_probe::CountingAllocator =
    daedalus::alloc_probe::CountingAllocator::system();

#[path = "aruco_graph_overhead/sliced.rs"]
mod sliced;

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "aruco_graph_overhead --video RAW --width W --height H [--stride S] \
[--dict 36h11|4x4_50|NAME] [--frames N] [--start N] [--runs N] \
[--graph group|template|both|tracked] [--track-every N] [--companion on|off] [--slices N] [--readout-us US] [--metrics off|basic|detailed] [--daedalus-report] [--jsonl OUT]";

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
    /// Tracked detection: the library detector against the stage nodes.
    tracked: bool,
    track_every: u32,
    companion: bool,
    /// Hand the frames over in this many row slices (0: complete).
    slices: usize,
    /// Readout time the slices spread over, in microseconds.
    readout_us: u64,
    jsonl: Option<PathBuf>,
    /// Engine metrics level: `off` for the overhead itself, `detailed` for
    /// per-node handler times and the nodes' stage records.
    metrics: MetricsLevel,
    /// Print Daedalus's own `frame_overhead()` table per graph.
    daedalus_report: bool,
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
        tracked: false,
        track_every: 8,
        companion: true,
        slices: 0,
        readout_us: 8000,
        jsonl: None,
        metrics: if eidos_aruco::STAGE_TIMING {
            MetricsLevel::Detailed
        } else {
            MetricsLevel::Off
        },
        daedalus_report: false,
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
                (args.group, args.template, args.tracked) = match value("--graph")?.as_str() {
                    "group" => (true, false, false),
                    "template" => (false, true, false),
                    "both" => (true, true, false),
                    "tracked" => (false, false, true),
                    other => return Err(format!("unknown graph {other}").into()),
                }
            }
            "--track-every" => args.track_every = value("--track-every")?.parse()?,
            "--companion" => {
                args.companion = match value("--companion")?.as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("--companion takes on|off, not {other}").into()),
                }
            }
            "--slices" => args.slices = value("--slices")?.parse()?,
            "--readout-us" => args.readout_us = value("--readout-us")?.parse()?,
            "--jsonl" => args.jsonl = Some(PathBuf::from(value("--jsonl")?)),
            "--metrics" => {
                args.metrics = match value("--metrics")?.as_str() {
                    "off" => MetricsLevel::Off,
                    "basic" => MetricsLevel::Basic,
                    "detailed" => MetricsLevel::Detailed,
                    other => {
                        return Err(
                            format!("--metrics takes off|basic|detailed, not {other}").into()
                        );
                    }
                }
            }
            "--daedalus-report" => args.daedalus_report = true,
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
    if args.slices > 0 && !args.companion {
        return Err("--slices needs the companion level (--companion on)".into());
    }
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

/// `TrackedTagDetector` called directly.
struct TrackedBare {
    level_pool: BufferPool,
    detector: TrackedTagDetector,
    out: TrackedTagOutput,
    /// The last frame was a full search.
    full: bool,
    ns: u64,
}

impl TrackedBare {
    fn new(config: &TrackedGroupConfig) -> Self {
        Self {
            level_pool: BufferPool::lazy(0, 4),
            detector: config.detector(),
            out: TrackedTagOutput::default(),
            full: false,
            ns: 0,
        }
    }

    fn run(&mut self, frame: &FrameLease) -> BoxResult<()> {
        let start = Instant::now();
        let downscaled;
        let level = match frame.pyramid_level(1) {
            Some(level) => level,
            None => {
                downscaled = box_downscale_luma_in(frame, 64, &self.level_pool)?;
                &downscaled
            }
        };
        let report = self
            .detector
            .apply_into(TrackedTagArgs { frame, level }, &mut self.out)?;
        self.ns = ns(start.elapsed());
        self.full = !report.tracked_pass;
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
    fn new(name: &'static str, mut host: HostGraph<HandlerRegistry>, window: usize) -> Self {
        host.enable_frame_overhead(window.max(1));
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
    level: MetricsLevel,
) -> BoxResult<HostGraph<HandlerRegistry>> {
    let engine = Engine::new(EngineConfig::default().with_metrics_level(level))?;
    Ok(engine.compile_registry(registry, graph)?)
}

/// What one tick cost, from Daedalus's frame-path probe
/// (`HostGraph::last_frame_tick`, any metrics level, no allocation in the
/// tick), plus, at `--metrics detailed`, the per-node handler times and the
/// Eidos nodes' custom metrics from the tick's `ExecutionTelemetry`.
struct TickSample {
    frame: FrameTickSample,
    /// Handler time per node label (`--metrics detailed`).
    nodes: BTreeMap<String, u64>,
    /// The nodes' `eidos.stage` records, as JSON (`stage-timing` builds).
    records: Vec<(String, String)>,
    /// The nodes' `Duration` custom metrics (`eidos.<stage>.<sub-step>`).
    sub_steps: Vec<(String, u64)>,
    /// Copies the Eidos nodes made (`eidos.copies`, `eidos.copy_bytes`).
    node_copies: u64,
    node_copy_bytes: u64,
}

fn tick_sample(
    host: &HostGraph<HandlerRegistry>,
    telemetry: &ExecutionTelemetry,
    labels: &[String],
) -> TickSample {
    let mut sample = TickSample {
        frame: host.last_frame_tick().unwrap_or_default(),
        nodes: BTreeMap::new(),
        records: Vec::new(),
        sub_steps: Vec::new(),
        node_copies: 0,
        node_copy_bytes: 0,
    };
    for (node, metrics) in telemetry.node_metrics.iter() {
        let label = labels
            .get(node)
            .cloned()
            .unwrap_or_else(|| format!("node{node}"));
        for (name, value) in &metrics.custom {
            match value {
                CustomMetricValue::Json(record) if name == "eidos.stage" => {
                    sample.records.push((label.clone(), record.to_string()));
                }
                CustomMetricValue::Duration(duration) => {
                    sample
                        .sub_steps
                        .push((format!("{label} {name}"), ns(*duration)));
                }
                CustomMetricValue::Counter(n) if name == "eidos.copies" => sample.node_copies += n,
                CustomMetricValue::Bytes(n) if name == "eidos.copy_bytes" => {
                    sample.node_copy_bytes += n
                }
                _ => {}
            }
        }
        sample.nodes.insert(label, ns(metrics.handler_duration));
    }
    sample
}

/// Time rows of a [`FrameTickSample`], in the order printed.
fn frame_times(frame: &FrameTickSample) -> [(&'static str, u64); 13] {
    [
        ("push", frame.push_ns),
        ("tick", frame.tick_ns),
        ("  inject", frame.inject_ns),
        ("  inputs", frame.inputs_ns),
        ("  adapters_zero_copy", frame.adapters_zero_copy_ns),
        ("  adapters_copying", frame.adapters_copying_ns),
        ("  handlers", frame.handlers_ns),
        ("  node_io", frame.node_io_ns),
        ("  drain", frame.drain_ns),
        ("  dispatch", frame.dispatch_ns),
        ("take", frame.take_ns),
        ("graph_overhead (tick - handlers)", frame.graph_overhead_ns),
        ("queue_wait", frame.queue_wait_ns),
    ]
}

/// Per-tick counters of a [`FrameTickSample`].
fn frame_counters(frame: &FrameTickSample) -> [(&'static str, u64); 11] {
    [
        ("nodes", frame.nodes),
        ("zero_copy_adapts", frame.zero_copy_adapts),
        ("copies", frame.copies),
        ("copied_bytes", frame.copied_bytes),
        ("shared_clones", frame.shared_clones),
        ("runtime_allocs", frame.runtime_allocs),
        ("runtime_alloc_bytes", frame.runtime_alloc_bytes),
        ("node_allocs", frame.node_allocs),
        ("node_alloc_bytes", frame.node_alloc_bytes),
        ("host_allocs", frame.host_allocs),
        ("gpu_transfers", frame.gpu_uploads + frame.gpu_downloads),
    ]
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

fn main() -> BoxResult<()> {
    let args = parse_args()?;
    let mut registry = PluginRegistry::new();
    eidos_daedalus::install(&mut registry)?;
    let window = args.frames.unwrap_or(4096) * args.runs;
    let mut graphs = Vec::new();
    if args.group {
        graphs.push(GraphRun::new(
            "group",
            compile(
                &registry,
                detector_group_graph(&registry, args.dictionary)?,
                args.metrics,
            )?,
            window,
        ));
    }
    if args.template {
        graphs.push(GraphRun::new(
            "template",
            compile(
                &registry,
                detector_graph(&registry, &DetectorTemplate::aruco(args.dictionary))?,
                args.metrics,
            )?,
            window,
        ));
    }
    let tracked_config = TrackedGroupConfig {
        dictionary: args.dictionary,
        full_search_every: args.track_every,
        ..TrackedGroupConfig::default()
    };
    if args.tracked {
        graphs.push(GraphRun::new(
            "tracked_stages",
            compile(
                &registry,
                tracked_detector_group_graph(&registry, args.dictionary, args.track_every)?,
                args.metrics,
            )?,
            window,
        ));
    }
    let mut tracked_bare = args.tracked.then(|| TrackedBare::new(&tracked_config));
    let mut bare = BareChain::new(args.dictionary);
    let mut bare_series: BTreeMap<&'static str, Vec<u64>> = BTreeMap::new();
    let mut jsonl = match &args.jsonl {
        Some(path) => Some(BufWriter::new(fs::File::create(path)?)),
        None => None,
    };

    let frame_bytes = args.stride * args.height;
    let resolution =
        Resolution::new(args.width as u32, args.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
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

            let (bare_ns, expected, exact, kind) = match tracked_bare.as_mut() {
                Some(tracked) => {
                    tracked.run(&frame)?;
                    let kind = if tracked.full { "full" } else { "tracked" };
                    bare_series.entry("total").or_default().push(tracked.ns);
                    bare_series
                        .entry(if tracked.full {
                            "total [full]"
                        } else {
                            "total [tracked]"
                        })
                        .or_default()
                        .push(tracked.ns);
                    (
                        tracked.ns,
                        ids(&tracked.out.validated.kept),
                        Some((
                            tracked.out.validated.kept.items.clone(),
                            tracked.out.refined.items.clone(),
                        )),
                        Some(kind),
                    )
                }
                None => {
                    bare.run(&frame)?;
                    let bare_ns: u64 = bare.stage_ns.iter().sum();
                    for (stage, value) in BARE_STAGES.iter().zip(bare.stage_ns) {
                        if *stage != "pyramid" || !args.companion {
                            bare_series.entry(stage).or_default().push(value);
                        }
                    }
                    bare_series.entry("total").or_default().push(bare_ns);
                    (bare_ns, ids(&bare.validated.kept), None, None)
                }
            };

            // Rotate which graph runs first, right after the bare stages, so
            // the cache state the bare chain leaves behind falls on each graph
            // equally rather than always on the first one.
            let count = graphs.len();
            for step in 0..count {
                let graph = &mut graphs[(index + step) % count];
                let (pushed, camera) = if args.slices > 0 {
                    let (sliced, camera) = sliced::hand_over(
                        &frame,
                        args.slices,
                        Duration::from_micros(args.readout_us),
                    )?;
                    (Arc::new(sliced), Some(camera))
                } else {
                    (Arc::clone(&frame), None)
                };
                let start = Instant::now();
                graph
                    .host
                    .push_payload(ports::FRAME, shared_frame_payload(pushed));
                let telemetry = graph.host.tick()?;
                if let Some(camera) = camera {
                    camera.join().map_err(|_| "the camera thread panicked")?;
                }
                if let Some(failure) = telemetry.errors.first() {
                    return Err(
                        format!("node {} failed: {}", failure.node_id, failure.message).into(),
                    );
                }
                let detections = graph.host.take_payload(ports::DETECTIONS);
                let rejected = graph.host.take_payload(ports::REJECTED);
                let refined = graph.host.take_payload(ports::REFINED_CORNERS);
                let wall = ns(start.elapsed());
                let found = detections
                    .as_ref()
                    .and_then(|payload| payload.get_ref::<Detections>());
                let actual = found
                    .map(|detections| ids(&detections.detections))
                    .unwrap_or_default();
                let mut differs = actual != expected;
                if let Some((kept, corners)) = &exact {
                    let refined = refined
                        .as_ref()
                        .and_then(|payload| payload.get_ref::<RefinedOutput>());
                    differs |= found.map(|found| &found.detections.items) != Some(kept)
                        || refined.map(|refined| &refined.corners.items) != Some(corners);
                }
                drop((detections, rejected, refined));
                if differs {
                    graph.mismatches += 1;
                }
                let sample = tick_sample(&graph.host, &telemetry, &graph.labels);
                // Handed back so the next tick records into its buffers.
                graph.host.recycle_telemetry(telemetry);
                let handlers = sample.frame.handlers_ns;
                graph.push_series("wall (push + tick + take)", wall);
                graph.push_series("wall - handlers", wall.saturating_sub(handlers));
                graph.push_series("wall - bare", wall.saturating_sub(bare_ns));
                for (name, value) in frame_times(&sample.frame) {
                    graph.push_series(name, value);
                }
                if let Some(kind) = kind {
                    let overhead = sample.frame.graph_overhead_ns;
                    let nodes = sample.frame.nodes.max(1);
                    graph.push_series("graph_overhead per node run", overhead / nodes);
                    graph.push_series(&format!("wall [{kind}]"), wall);
                    graph.push_series(
                        &format!("wall - bare [{kind}]"),
                        wall.saturating_sub(bare_ns),
                    );
                    graph.push_series(&format!("graph_overhead [{kind}]"), overhead);
                    graph.push_series(
                        &format!("nodes run (count) [{kind}]"),
                        sample.frame.nodes * 1000,
                    );
                    graph.push_series(
                        &format!("graph_overhead per node run [{kind}]"),
                        overhead / nodes,
                    );
                }
                for (label, value) in &sample.nodes {
                    graph.push_series(&format!("node {label}"), *value);
                }
                for (name, value) in &sample.sub_steps {
                    graph.push_series(&format!("record {name}"), *value);
                }
                for (name, value) in frame_counters(&sample.frame) {
                    *graph.counters.entry(name).or_default() += value;
                }
                *graph.counters.entry("node_copies").or_default() += sample.node_copies;
                *graph.counters.entry("node_copy_bytes").or_default() += sample.node_copy_bytes;
                if run == 0
                    && let Some(out) = jsonl.as_mut()
                {
                    use std::fmt::Write as _;
                    line.clear();
                    let _ = write!(
                        line,
                        "{{\"frame\":{index},\"seq\":{index},\"ts_ns\":{},\"t0_ns\":{},\"graph\":\"{}\",\"wall_ns\":{wall},\"bare_ns\":{bare_ns},\"tick\":{}",
                        frame.meta().timestamp,
                        instant_ns(start),
                        graph.name,
                        serde_json::to_string(&sample.frame)?,
                    );
                    if !sample.nodes.is_empty() {
                        line.push_str(",\"nodes\":{");
                        for (k, (label, value)) in sample.nodes.iter().enumerate() {
                            let comma = if k > 0 { "," } else { "" };
                            let _ = write!(line, "{comma}\"{label}\":{value}");
                        }
                        line.push('}');
                    }
                    let _ = write!(
                        line,
                        ",\"node_copies\":{},\"node_copy_bytes\":{}",
                        sample.node_copies, sample.node_copy_bytes
                    );
                    if !sample.records.is_empty() {
                        line.push_str(",\"records\":{");
                        for (k, (label, record)) in sample.records.iter().enumerate() {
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
        "== {} {}x{} dict {} frames {} x runs {} companion {} metrics {:?} stage_timing {} alloc_probe {} ==",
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
        args.metrics,
        eidos_aruco::STAGE_TIMING,
        cfg!(feature = "alloc-probe"),
    );
    println!("bare stages (us per frame, this machine):");
    for stage in [
        "pyramid",
        "mask",
        "quads",
        "decode",
        "validate",
        "refine",
        "total",
        "total [full]",
        "total [tracked]",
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
        let first: Vec<String> = [
            "wall (push + tick + take)",
            "wall - handlers",
            "wall - bare",
        ]
        .into_iter()
        .chain(
            frame_times(&FrameTickSample::default())
                .into_iter()
                .map(|(name, _)| name),
        )
        .map(str::to_owned)
        .collect();
        let rest: Vec<String> = graph
            .series
            .keys()
            .filter(|name| !first.contains(name))
            .cloned()
            .collect();
        for name in first.iter().chain(&rest) {
            if let Some(values) = graph.series.get_mut(name) {
                print_series(name, values);
            }
        }
        let per_frame = |total: u64| total as f64 / frames.max(1) as f64;
        let counters: Vec<String> = graph
            .counters
            .iter()
            .map(|(name, total)| format!("{name} {:.2}", per_frame(*total)))
            .collect();
        println!("  per tick (mean): {}", counters.join(", "));
        if args.daedalus_report
            && let Some(report) = graph.host.frame_overhead()
        {
            println!("  Daedalus frame_overhead():");
            for row in report.to_table().lines() {
                println!("    {row}");
            }
        }
    }
    let mismatched: usize = graphs.iter().map(|graph| graph.mismatches).sum();
    if mismatched > 0 {
        return Err(format!("{mismatched} graph frames differ from the bare stages").into());
    }
    Ok(())
}
