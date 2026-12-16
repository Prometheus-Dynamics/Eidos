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
//! Per frame and graph the bench reports p50/p99/max/mean of:
//!
//! - `wall`: push + tick + take of the outputs, timed around the calls, and
//!   `wall - bare` (bare: the direct stage calls);
//! - the split: `push`, `tick`, `take`;
//! - per tick: the nodes that ran, and with the `alloc-probe` feature
//!   (Daedalus's counting allocator installed, `daedalus::alloc_probe`)
//!   the allocations of the tick (runner and node handlers together) and of
//!   the host calls (push and take).
//!
//! The Eidos nodes' stage records are removed on Daedalus `next` until it
//! adds per-node custom metrics (ask B10); library stage timing is
//! unchanged (`docs/stage-timing.md`).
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
//! `{"frame","seq","ts_ns","t0_ns","graph","wall_ns","bare_ns","push_ns",
//! "tick_ns","take_ns"}`, keyed like the stage records (`seq` + `ts_ns`).

use std::{
    collections::BTreeMap,
    fs,
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use daedalus::layers::graph::GraphBody;
use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_cpu::CpuBackend;
use eidos_aruco::{
    ArucoDetections, ArucoMaskPrep, ArucoQuads, CandidateQuadFinder, CompactRunImage,
    CornerRefineCornersArgs, CornerRefiner, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs,
    MarkerValidator, QuadDetectionDecoder, RefinedCorners, ValidatedDetections,
};
use eidos_core::stage_timing::instant_ns;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, layouts_from_slice, plane_layout_with_stride,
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
use eidos_frame::pyramid::box_downscale_luma;

#[derive(Clone, Copy, Debug)]
enum MetricsLevel {
    Off,
    Basic,
    Detailed,
}

// Daedalus's counting allocator; `daedalus::alloc_probe::scoped` attributes
// what it counts to the tick (`Runner`) or the host calls (`Host`).
#[cfg(feature = "alloc-probe")]
#[global_allocator]
static ALLOC: daedalus_abi::counting::CountingAlloc = daedalus_abi::counting::CountingAlloc;

/// Whom `counted` attributes allocations to.
#[derive(Clone, Copy)]
enum AllocScope {
    /// The tick: the runner and the node handlers.
    Tick,
    /// The host calls around it (push, take).
    Host,
}

/// Runs `body`; with `alloc-probe`, counts its allocations under `scope`
/// (`daedalus::alloc_probe::counts`).
fn counted<R>(scope: AllocScope, body: impl FnOnce() -> R) -> R {
    #[cfg(feature = "alloc-probe")]
    {
        use daedalus::alloc_probe::{Scope, scoped};
        let scope = match scope {
            AllocScope::Tick => Scope::Runner,
            AllocScope::Host => Scope::Host,
        };
        scoped(scope, body)
    }
    #[cfg(not(feature = "alloc-probe"))]
    {
        let _ = scope;
        body()
    }
}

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
    /// per-node handler times.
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
        metrics: MetricsLevel::Off,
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

    fn run(&mut self, frame: &FrameLease, companion_level: Option<&FrameLease>) -> BoxResult<()> {
        let t0 = Instant::now();
        let downscaled;
        let plane = match companion_level {
            Some(level) => level,
            None => {
                downscaled = box_downscale_luma(frame, 64)?;
                &downscaled
            }
        };
        let t1 = Instant::now();
        let size = |frame: &FrameLease| {
            let resolution = frame.format().resolution;
            (resolution.width.get(), resolution.height.get())
        };
        let ((width, height), (frame_width, frame_height)) = (size(plane), size(frame));
        let placement = PyramidPlacement {
            level: 1,
            width,
            height,
            frame_width,
            frame_height,
            ..PyramidPlacement::default()
        };
        self.prep.apply_runs_into(plane.into(), &mut self.runs)?;
        let t2 = Instant::now();
        self.finder.apply_runs_into(&self.runs, &mut self.quads)?;
        subpixel_quads_to_frame(&self.quads, &placement, true, &mut self.subpixel);
        rescale_quads_to_frame(&mut self.quads, &placement);
        let t3 = Instant::now();
        self.decoder.apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame: frame.into(),
                quads: &self.subpixel,
            },
            &mut self.decoded,
            &mut self.decoded_corners,
        )?;
        let t4 = Instant::now();
        self.validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame: frame.into(),
                detections: &self.decoded,
                corners: &self.decoded_corners,
            },
            &mut self.validated,
            &mut self.kept_corners,
        )?;
        let t5 = Instant::now();
        self.refiner.apply_corners_into(
            CornerRefineCornersArgs {
                frame: frame.into(),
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
    detector: TrackedTagDetector,
    out: TrackedTagOutput,
    /// The last frame was a full search.
    full: bool,
    ns: u64,
}

impl TrackedBare {
    fn new(config: &TrackedGroupConfig) -> Self {
        Self {
            detector: config.detector(),
            out: TrackedTagOutput::default(),
            full: false,
            ns: 0,
        }
    }

    fn run(&mut self, frame: &FrameLease, companion_level: Option<&FrameLease>) -> BoxResult<()> {
        let start = Instant::now();
        let downscaled;
        let level = match companion_level {
            Some(level) => level,
            None => {
                downscaled = box_downscale_luma(frame, 64)?;
                &downscaled
            }
        };
        let report = self.detector.apply_into(
            TrackedTagArgs {
                frame: frame.into(),
                level: level.into(),
            },
            &mut self.out,
        )?;
        self.ns = ns(start.elapsed());
        self.full = !report.tracked_pass;
        Ok(())
    }
}

/// One graph and its per-frame series.
struct GraphRun {
    name: &'static str,
    host: LoadedHost,
    node_count: usize,
    series: BTreeMap<String, Vec<u64>>,
    counters: BTreeMap<&'static str, u64>,
    mismatches: usize,
}

impl GraphRun {
    fn new(name: &'static str, host: LoadedHost, node_count: usize) -> Self {
        Self {
            name,
            host,
            node_count,
            series: BTreeMap::new(),
            counters: BTreeMap::new(),
            mismatches: 0,
        }
    }

    fn push_series(&mut self, name: &str, value: u64) {
        self.series.entry(name.to_owned()).or_default().push(value);
    }
}

fn compile(registry: &Registry, graph: GraphBody) -> BoxResult<(LoadedHost, usize)> {
    let node_count = graph.nodes.len();
    let planned =
        plan(&graph, registry, &[&CpuBackend], &Config::default()).map_err(|e| format!("{e:?}"))?;
    let host = LoadedHost::load(planned, LoadOptions::default()).map_err(|e| format!("{e:?}"))?;
    Ok((host, node_count))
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
    let mut registry = Registry::new();
    eidos_daedalus::register(&mut registry)?;
    let mut graphs = Vec::new();
    if args.group {
        let (host, nodes) = compile(&registry, detector_group_graph(args.dictionary)?)?;
        graphs.push(GraphRun::new("group", host, nodes));
    }
    if args.template {
        let (host, nodes) = compile(
            &registry,
            detector_graph(&DetectorTemplate::aruco(args.dictionary))?,
        )?;
        graphs.push(GraphRun::new("template", host, nodes));
    }
    let tracked_config = TrackedGroupConfig {
        dictionary: args.dictionary,
        full_search_every: args.track_every,
        ..TrackedGroupConfig::default()
    };
    if args.tracked {
        let (host, nodes) = compile(
            &registry,
            tracked_detector_group_graph(args.dictionary, args.track_every)?,
        )?;
        graphs.push(GraphRun::new("tracked_stages", host, nodes));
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
    let layouts = layouts_from_slice(&[layout])?;
    let frame_pool: FramePool<()> =
        FramePool::host(4, BufferSize::new(frame_bytes.max(layout.len).max(1), 0))?;
    let mut frames = 0usize;
    let mut line = String::new();
    let mut raw_buf = vec![0u8; frame_bytes];
    for run in 0..args.runs {
        let mut file = BufReader::with_capacity(frame_bytes * 2, fs::File::open(&args.video)?);
        let (mut index, mut processed) = (0usize, 0usize);
        loop {
            if args.frames.is_some_and(|limit| processed >= limit) {
                break;
            }
            if !read_frame(&mut file, &mut raw_buf)? {
                break;
            }
            if index < args.start {
                index += 1;
                continue;
            }
            let mut frame =
                frame_pool.acquire(FrameEntry::new(index as u64, index as u64, format, layouts))?;
            {
                let mut planes = frame.write().ok_or("frame not writable")?;
                let plane = planes.plane(0).ok_or("missing plane 0")?;
                plane.data[..frame_bytes].copy_from_slice(&raw_buf);
            }
            let companion_level = if args.companion {
                Some(box_downscale_luma(&frame, 64)?)
            } else {
                None
            };
            let frame = Arc::new(frame);

            let (bare_ns, expected, exact, kind) = match tracked_bare.as_mut() {
                Some(tracked) => {
                    tracked.run(&frame, companion_level.as_ref())?;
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
                    bare.run(&frame, companion_level.as_ref())?;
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
                    (sliced, Some(camera))
                } else {
                    (Arc::clone(&frame), None)
                };
                #[cfg(feature = "alloc-probe")]
                daedalus::alloc_probe::reset();
                let start = Instant::now();
                counted(AllocScope::Host, || {
                    graph
                        .host
                        .host()
                        .feed_foreign(
                            ports::FRAME,
                            eidos_daedalus::frames::styx_frame(pushed.share())
                                .expect("frame value")
                                .into_handle(),
                        )
                        .map_err(|e| format!("{e:?}"))
                })?;
                let t_push = Instant::now();
                let _report = counted(AllocScope::Tick, || {
                    graph.host.step().map_err(|e| format!("{e:?}"))
                })?;
                let t_tick = Instant::now();
                if let Some(camera) = camera {
                    camera.join().map_err(|_| "the camera thread panicked")?;
                }
                if let Some(fault) = graph.host.fault_reports().next() {
                    return Err(
                        format!("node {:?} failed: {}", fault.node(), fault.reason()).into(),
                    );
                }
                let (detections, _rejected, refined) = counted(AllocScope::Host, || {
                    let host = graph.host.host();
                    Ok::<_, String>((
                        host.take::<Detections>(ports::DETECTIONS)
                            .map_err(|e| format!("{e:?}"))?,
                        host.take_value(ports::REJECTED)
                            .map_err(|e| format!("{e:?}"))?,
                        host.take::<RefinedOutput>(ports::REFINED_CORNERS)
                            .map_err(|e| format!("{e:?}"))?,
                    ))
                })?;
                let t_take = Instant::now();
                #[cfg(feature = "alloc-probe")]
                let [tick_allocs, _, host_allocs] = daedalus::alloc_probe::counts();
                let push_ns = ns(t_push - start);
                let tick_ns = ns(t_tick - t_push);
                let take_ns = ns(t_take - t_tick);
                let wall = ns(t_take - start);
                let actual = detections
                    .as_ref()
                    .map(|detections| ids(&detections.detections))
                    .unwrap_or_default();
                let mut differs = actual != expected;
                if let Some((kept, corners)) = &exact {
                    differs |= detections.as_ref().map(|found| &found.detections.items)
                        != Some(kept)
                        || refined.as_ref().map(|refined| &refined.corners.items) != Some(corners);
                }
                drop((detections, refined));
                if differs {
                    graph.mismatches += 1;
                }
                graph.push_series("wall (push + tick + take)", wall);
                graph.push_series("wall - bare", wall.saturating_sub(bare_ns));
                graph.push_series("push", push_ns);
                graph.push_series("tick", tick_ns);
                graph.push_series("take", take_ns);
                if let Some(kind) = kind {
                    graph.push_series(&format!("wall [{kind}]"), wall);
                    graph.push_series(
                        &format!("wall - bare [{kind}]"),
                        wall.saturating_sub(bare_ns),
                    );
                }
                *graph.counters.entry("nodes").or_default() += graph.node_count as u64;
                #[cfg(feature = "alloc-probe")]
                {
                    *graph.counters.entry("tick allocs").or_default() += tick_allocs;
                    *graph.counters.entry("host allocs").or_default() += host_allocs;
                }
                if run == 0
                    && let Some(out) = jsonl.as_mut()
                {
                    use std::fmt::Write as _;
                    line.clear();
                    let _ = writeln!(
                        line,
                        "{{\"frame\":{index},\"seq\":{index},\"ts_ns\":{},\"t0_ns\":{},\"graph\":\"{}\",\"wall_ns\":{wall},\"bare_ns\":{bare_ns},\"push_ns\":{push_ns},\"tick_ns\":{tick_ns},\"take_ns\":{take_ns}}}",
                        frame.timestamp_ns(),
                        instant_ns(start),
                        graph.name,
                    );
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
            graph.name, graph.node_count, graph.mismatches
        );
        let first: Vec<String> = [
            "wall (push + tick + take)",
            "wall - bare",
            "push",
            "tick",
            "take",
        ]
        .into_iter()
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
    }
    let mismatched: usize = graphs.iter().map(|graph| graph.mismatches).sum();
    if mismatched > 0 {
        return Err(format!("{mismatched} graph frames differ from the bare stages").into());
    }
    Ok(())
}
