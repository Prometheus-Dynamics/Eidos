//! Staged ArUco/AprilTag pipeline on a raw grey video, single-threaded, with
//! per-stage timing and a per-stage loss breakdown against reference
//! detections.
//!
//! The video is headerless 8-bit grey: `--height` rows of `--stride` bytes
//! per frame, of which the first `--width` are pixels. Each frame is read
//! (untimed) into a frame buffer, then:
//!
//! 1. `pyramid`: the half-size level is box-downscaled from the frame, as a
//!    camera ISP provides it (reported, not counted in `pipeline`); with
//!    `--level-video RAW` it is read instead from a tight half-size GREY
//!    stream captured with the video (an ISP's own downscale). By default
//!    (`--cache cold`) frames are read 16 ahead and the level is made as a
//!    frame is read, so both are cold in the cache when processed, as a
//!    camera's DMA leaves them; `--cache hot` processes each frame just
//!    after reading it;
//! 2. `mask`: `ArucoMaskPrep::apply_runs_into` (or `apply` with
//!    `--route mask`) on the pyramid level `--level`;
//! 3. `quads`: `CandidateQuadFinder::apply_runs_into` (or `apply`), mapped to
//!    the full frame with `rescale_quads_subpixel` (`--corners subpixel`,
//!    the default) or `scale_coord_between_levels` (`--corners integer`);
//! 4. `predecode`: optional `CornerRefiner` pass on every candidate before
//!    decode (`--predecode refine`), for comparison;
//! 5. `decode`: `QuadDetectionDecoder` (default policy: Otsu grid, weak
//!    decodes refined, `--weak-refine none` turns that off) with its
//!    validation off;
//! 6. `validate`: `MarkerValidator` as its own stage;
//! 7. `refine`: `CornerRefiner` on the validated detections.
//!
//! This is the chain of the Daedalus detector template. `pipeline` is stages
//! 2 to 7. With `--reference CSV` (columns `frame`, `id`, `x0..y3`) every
//! reference tag is classified as found or lost at the first stage that
//! loses it: no candidate quad centred on it, no decode, a decode to another
//! id only, or a validation rejection (with the reason). Kept detections that
//! match no reference tag are counted as `unmatched`: a candidate false
//! positive, since the reference can miss real tags; `--unmatched` writes
//! them out and `--unmatched-crops` saves PNG crops for inspection.
//!
//! ```text
//! aruco_video_staged --video RAW --width W --height H [--stride S]
//!     [--reference CSV] [--dict 36h11|4x4_50|...] [--frames N] [--start N]
//!     [--runs N] [--level 0|1] [--level-video RAW] [--cache cold|hot] [--route runs|mask] [--radius R] [--offset O]
//!     [--dp-fraction-x1000 F] [--dp-min-x100 M] [--min-size PX] [--solid-max-side PX]
//!     [--hull-fallback-min-side PX] [--hull-fallback-min-side PX]
//!     [--sampler MODE] [--corners integer|subpixel] [--edge-offset PX]
//!     [--predecode none|refine] [--weak-refine none|default|single]
//!     [--dark-border on|off] [--max-correction BITS] [--error-correction-percent P]
//!     [--jsonl OUT] [--quads OUT] [--losses OUT] [--unmatched OUT] [--unmatched-crops DIR]
//!     [--sha256-prefix HEX] [--stage-repeat N] [--max-order-shifts N]
//!     [--stage-detail OUT.jsonl] [--fps F] [--summary-json PATH|-]
//! ```
//!
//! `--stage-detail OUT.jsonl` writes one stage record per frame of the first
//! run (`eidos_aruco::stage_record`, format in `docs/stage-timing.md`):
//! every stage's wall time and start on `CLOCK_MONOTONIC`, its sub-steps
//! (with the `stage-timing` feature), plane bytes read and written, scratch
//! in use, scratch capacity and growth events, and the frame or plane
//! copies (the software pyramid level), keyed by the frame's sequence number
//! and timestamp from its `FrameLease` metadata. The frames carry their
//! index as sequence number; `--fps F` stamps them `index / F` seconds on a
//! stream-relative clock (the timestamp is the index otherwise). It prints
//! p50/p99 per stage and sub-step, bytes, scratch and copies at the end.
//! Sub-step timers cost time of their own (four clock reads per row in mask
//! prep, three or four per traced contour): compare stage totals with a
//! build without `stage-timing`.
//!
//! Corner order: for every id detected exactly once in each of two
//! consecutive frames, the report counts how often corner 0 moved to another
//! physical corner (`corner_order`, the reported refined corners, and
//! `corner_order_integer`, the integer quads; see `order.rs` for the
//! matching), by `+1`, `+2` or `+3` corners. Every detection should start at
//! the marker's own top-left corner, so on a real video the count is 0;
//! `--max-order-shifts N` makes the run fail above `N`.
//!
//! `--track` also runs the tracked detector (`TrackedTagDetector`: full
//! search every `--full-every N` frames, windows around predicted tags in
//! between) on every frame, once per comma-separated `N`, and scores it
//! against the full-search output of the same frame: misses per tag and the
//! longest miss run, new-tag latency, extra detections, the corner error
//! distribution, and per-frame cost of tracked and full-search frames (see
//! `track.rs`; `--track-check` fails the run when a criterion fails).
//!
//! `--summary-json PATH` writes one JSON object with the run's identity
//! (build, backends, CPU, clock), configuration and the per-frame timing
//! percentiles the report prints, for a CI controller to collect (fields in
//! `docs/benchmark-bundle-schema.md`). `-` prints it as the last line of
//! standard output, after the text report.
//!
//! Pin it to one core (`taskset -c N`) for timing. The video is read frame by
//! frame, so it never has to fit in memory; `--runs N` reads it N times and
//! times every pass (accuracy is from the first). `--sha256-prefix` checks
//! the video's digest while reading it. When the `tools/heap_counter` shim is
//! preloaded, one steady-state call of every stage is measured for heap
//! activity after the timed runs.

use std::{
    collections::BTreeMap,
    fs,
    io::{BufWriter, Read, Write},
    path::PathBuf,
    time::Instant,
};

use eidos_aruco::{
    ArucoDetection2d, ArucoQuad, FrameStageRecord, RefinedQuad, RejectedMarker, StageBytes,
    StageEntry, StageSub,
};
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuads, CompactRunImage, CornerRefineArgs,
    CornerRefineCornersArgs, CornerRefineQuadsArgs, CornerRefiner, CornerRefinerConfig,
    DecodeQuadsArgs, DecodeSubpixelQuadsArgs, MarkerValidateArgs, MarkerValidateSubpixelArgs,
    MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, ValidatedDetections, dictionary,
    parse_bit_grid_sample_mode, rescale_quads_subpixel, scale_coord_between_levels,
};
use eidos_benches::{HeapCallStats, heap_counter};
use eidos_core::stage_timing::{CopyStats, FrameKey, ScratchUse, instant_ns};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, Layouts,
    MaskFrame, MediaFormat, Resolution, allocate_host_frame, layouts_from_slice,
    plane_layout_with_stride,
};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderConfig,
};
use sha2::{Digest, Sha256};

#[path = "aruco_video_staged/detail.rs"]
mod detail;
#[path = "aruco_video_staged/order.rs"]
mod order;
#[path = "aruco_video_staged/reference.rs"]
mod reference;
#[path = "aruco_video_staged/summary.rs"]
mod summary;
#[path = "aruco_video_staged/track.rs"]
mod track;

use reference::{Corners, Loss, ReferenceTag, load_reference_csv, mean_corner_error};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Runs,
    Mask,
}

/// Corners handed from the quad search to decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CornerMode {
    /// `scale_coord_between_levels` on the integer level corners.
    Integer,
    /// `rescale_quads_subpixel` with `--edge-offset`.
    Subpixel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Predecode {
    None,
    /// The two-pass `CornerRefiner` on every candidate quad.
    Refine,
}

#[derive(Clone)]
struct Args {
    video: PathBuf,
    /// `--level-video`: the half-size level of every frame, a tight GREY
    /// raw stream read in step with the video and attached as the frame's
    /// pyramid level 1 (as a capture device with a hardware downscale
    /// provides it) in place of the box downscale.
    level_video: Option<PathBuf>,
    /// `--cache cold|hot`: whether the frame and level are cold in the
    /// cache when processed (read [`RING_FRAMES`] frames ahead, as a
    /// camera's DMA leaves them) or just read.
    cache: CacheMode,
    width: usize,
    height: usize,
    stride: usize,
    reference: Option<PathBuf>,
    dict: ArucoDictionaryKind,
    frames: Option<usize>,
    start: usize,
    runs: usize,
    level: u8,
    route: Route,
    mask: ArucoMaskPrepConfig,
    quads: CandidateQuadFinderConfig,
    policy: QuadDecodePolicy,
    corners: CornerMode,
    edge_offset: f32,
    predecode: Predecode,
    /// Corner refinement of quads that fail to decode, then a second decode.
    weak_refine: Option<CornerRefinerConfig>,
    /// Decoder corrections; `None` is the dictionary's own maximum.
    max_correction: Option<u8>,
    validation: MarkerValidationConfig,
    /// Extra timed repeats of every stage per frame; `*_min` stages report
    /// the fastest of `1 + stage_repeat` calls (less noise on a busy host).
    stage_repeat: usize,
    jsonl: Option<PathBuf>,
    /// Candidate quads of every frame on the mask level (JSONL), to check
    /// that a change leaves the quad stage's output alone.
    quads_out: Option<PathBuf>,
    losses: Option<PathBuf>,
    unmatched: Option<PathBuf>,
    unmatched_crops: Option<PathBuf>,
    sha256_prefix: Option<String>,
    /// Fail when more tracked pairs than this shift their corner order.
    max_order_shifts: Option<usize>,
    /// Per-frame stage records (JSONL) and their summary.
    stage_detail: Option<PathBuf>,
    /// Frame rate for the frames' stream-relative timestamps.
    fps: Option<f64>,
    /// `--track`: tracked detection against full search.
    track: track::TrackArgs,
    /// `--summary-json PATH|-`: a machine-readable summary of the run.
    summary_json: Option<PathBuf>,
}

const USAGE: &str = "aruco_video_staged --video RAW --width W --height H [--stride S] \
[--reference CSV] [--dict 36h11|4x4_50|NAME] [--frames N] [--start N] [--runs N] \
[--level 0|1] [--level-video RAW] [--cache cold|hot] [--route runs|mask] [--radius R] [--offset O] [--dp-fraction-x1000 F] \
[--dp-min-x100 M] [--min-size PX] [--solid-max-side PX] [--hull-fallback-min-side PX] [--sampler MODE] \
[--corners integer|subpixel] [--edge-offset PX] [--predecode none|refine] \
[--weak-refine none|default|single] [--dark-border on|off] [--max-correction BITS] \
[--error-correction-percent P] [--jsonl OUT] [--quads OUT] [--losses OUT] [--unmatched OUT] \
[--unmatched-crops DIR] [--sha256-prefix HEX] [--stage-repeat N] [--max-order-shifts N] \
[--stage-detail OUT.jsonl] [--fps F] [--summary-json PATH|-] [TRACK OPTIONS]";

fn parse_args() -> BoxResult<Args> {
    let mut video = None;
    let (mut width, mut height, mut stride) = (None, None, None);
    let mut policy = QuadDecodePolicy::ADAPTIVE;
    policy.validation = None;
    let mut args = Args {
        video: PathBuf::new(),
        level_video: None,
        cache: CacheMode::Cold,
        width: 0,
        height: 0,
        stride: 0,
        reference: None,
        dict: ArucoDictionaryKind::AprilTag36h11,
        frames: None,
        start: 0,
        runs: 1,
        level: 1,
        route: Route::Runs,
        mask: ArucoMaskPrepConfig::default(),
        quads: CandidateQuadFinderConfig::default(),
        policy,
        corners: CornerMode::Subpixel,
        edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        predecode: Predecode::None,
        weak_refine: Some(CornerRefinerConfig::DEFAULT),
        max_correction: None,
        validation: MarkerValidationConfig::DEFAULT,
        stage_repeat: 0,
        jsonl: None,
        quads_out: None,
        losses: None,
        unmatched: None,
        unmatched_crops: None,
        sha256_prefix: None,
        max_order_shifts: None,
        stage_detail: None,
        fps: None,
        track: track::TrackArgs::default(),
        summary_json: None,
    };
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| iter.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--video" => video = Some(PathBuf::from(value("--video")?)),
            "--width" => width = Some(value("--width")?.parse()?),
            "--height" => height = Some(value("--height")?.parse()?),
            "--stride" => stride = Some(value("--stride")?.parse()?),
            "--level-video" => args.level_video = Some(PathBuf::from(value("--level-video")?)),
            "--cache" => {
                args.cache = match value("--cache")?.as_str() {
                    "cold" => CacheMode::Cold,
                    "hot" => CacheMode::Hot,
                    other => return Err(format!("--cache takes cold|hot, not {other}").into()),
                }
            }
            "--reference" => args.reference = Some(PathBuf::from(value("--reference")?)),
            "--dict" => args.dict = parse_dict(&value("--dict")?)?,
            "--frames" => args.frames = Some(value("--frames")?.parse()?),
            "--start" => args.start = value("--start")?.parse()?,
            "--runs" => args.runs = value("--runs")?.parse()?,
            "--level" => args.level = value("--level")?.parse()?,
            "--route" => {
                args.route = match value("--route")?.as_str() {
                    "runs" => Route::Runs,
                    "mask" => Route::Mask,
                    other => return Err(format!("unknown route {other}").into()),
                }
            }
            "--radius" => args.mask.adaptive.radius = value("--radius")?.parse()?,
            "--offset" => args.mask.adaptive.offset = value("--offset")?.parse()?,
            "--dp-fraction-x1000" => {
                args.quads.douglas_peucker_fraction_x1000 = value("--dp-fraction-x1000")?.parse()?
            }
            "--dp-min-x100" => {
                args.quads.douglas_peucker_min_x100 = value("--dp-min-x100")?.parse()?
            }
            "--hull-fallback-min-side" => {
                args.quads.dp_hull_fallback_min_side = value("--hull-fallback-min-side")?.parse()?
            }
            "--solid-max-side" => args.quads.solid_max_side = value("--solid-max-side")?.parse()?,
            "--min-size" => {
                let size = value("--min-size")?.parse()?;
                args.quads.min_width = size;
                args.quads.min_height = size;
            }
            "--sampler" => {
                args.policy.sample_mode = parse_bit_grid_sample_mode(&value("--sampler")?)?
            }
            "--corners" => {
                args.corners = match value("--corners")?.as_str() {
                    "integer" => CornerMode::Integer,
                    "subpixel" => CornerMode::Subpixel,
                    other => return Err(format!("unknown corner mode {other}").into()),
                }
            }
            "--weak-refine" => {
                args.weak_refine = match value("--weak-refine")?.as_str() {
                    "none" => None,
                    "default" => Some(CornerRefinerConfig::DEFAULT),
                    "single" => Some(CornerRefinerConfig {
                        polish_radius: 0.0,
                        ..CornerRefinerConfig::DEFAULT
                    }),
                    other => return Err(format!("unknown weak refine {other}").into()),
                }
            }
            "--dark-border" => {
                args.policy.require_dark_border = match value("--dark-border")?.as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("--dark-border takes on|off, not {other}").into()),
                }
            }
            "--max-correction" => args.max_correction = Some(value("--max-correction")?.parse()?),
            "--error-correction-percent" => {
                args.validation.error_correction_percent =
                    value("--error-correction-percent")?.parse()?
            }
            "--edge-offset" => args.edge_offset = value("--edge-offset")?.parse()?,
            "--predecode" => {
                args.predecode = match value("--predecode")?.as_str() {
                    "none" => Predecode::None,
                    "refine" => Predecode::Refine,
                    other => return Err(format!("unknown predecode {other}").into()),
                }
            }
            "--stage-repeat" => args.stage_repeat = value("--stage-repeat")?.parse()?,
            "--jsonl" => args.jsonl = Some(PathBuf::from(value("--jsonl")?)),
            "--quads" => args.quads_out = Some(PathBuf::from(value("--quads")?)),
            "--losses" => args.losses = Some(PathBuf::from(value("--losses")?)),
            "--unmatched" => args.unmatched = Some(PathBuf::from(value("--unmatched")?)),
            "--unmatched-crops" => {
                args.unmatched_crops = Some(PathBuf::from(value("--unmatched-crops")?))
            }
            "--sha256-prefix" => args.sha256_prefix = Some(value("--sha256-prefix")?),
            "--max-order-shifts" => {
                args.max_order_shifts = Some(value("--max-order-shifts")?.parse()?)
            }
            "--stage-detail" => args.stage_detail = Some(PathBuf::from(value("--stage-detail")?)),
            "--fps" => args.fps = Some(value("--fps")?.parse()?),
            "--summary-json" => args.summary_json = Some(PathBuf::from(value("--summary-json")?)),
            "--help" | "-h" => {
                println!("{USAGE}\nTRACK OPTIONS: {}", track::TRACK_USAGE);
                std::process::exit(0);
            }
            other => {
                let mut next = |name: &str| -> BoxResult<String> { Ok(value(name)?) };
                if !track::parse_track_arg(&mut args.track, other, &mut next)? {
                    return Err(format!("unknown argument {other}\n{USAGE}").into());
                }
            }
        }
    }
    args.video = video.ok_or("--video is required")?;
    args.width = width.ok_or("--width is required")?;
    args.height = height.ok_or("--height is required")?;
    args.stride = stride.unwrap_or(args.width);
    if args.width == 0 || args.height == 0 || args.stride < args.width {
        return Err("need width, height > 0 and stride >= width".into());
    }
    if args.runs == 0 {
        return Err("--runs must be at least 1".into());
    }
    if args.level > 1 {
        return Err("--level must be 0 or 1".into());
    }
    Ok(args)
}

fn parse_dict(name: &str) -> BoxResult<ArucoDictionaryKind> {
    Ok(match name {
        "36h11" | "apriltag_36h11" => ArucoDictionaryKind::AprilTag36h11,
        "16h5" | "apriltag_16h5" => ArucoDictionaryKind::AprilTag16h5,
        "4x4_50" | "aruco_4x4_50" => ArucoDictionaryKind::Aruco4x4_50,
        "5x5_50" | "aruco_5x5_50" => ArucoDictionaryKind::Aruco5x5_50,
        "6x6_50" | "aruco_6x6_50" => ArucoDictionaryKind::Aruco6x6_50,
        other => return Err(format!("unknown dictionary {other}").into()),
    })
}

/// Per-stage wall times in milliseconds, one entry per timed frame.
#[derive(Default)]
struct Timings {
    stages: BTreeMap<&'static str, Vec<f64>>,
}

impl Timings {
    fn push(&mut self, stage: &'static str, ms: f64) {
        self.stages.entry(stage).or_default().push(ms);
    }
}

/// Order the stages are printed in.
const STAGES: [&str; 13] = [
    "pyramid",
    "mask",
    "quads",
    "predecode",
    "decode",
    "validate",
    "refine",
    "pipeline",
    "pipeline+pyramid",
    "mask_min",
    "quads_min",
    "decode_min",
    "pipeline_min",
];

#[derive(Default)]
struct Accuracy {
    frames: usize,
    reference_tags: usize,
    found: usize,
    losses: BTreeMap<Loss, usize>,
    rejections: BTreeMap<String, usize>,
    /// Frames with at least one tag lost at each stage.
    loss_frames: BTreeMap<Loss, usize>,
    detections: usize,
    unmatched: usize,
    /// Unmatched detections centred on a reference tag of another id.
    unmatched_on_other_tag: usize,
    /// Detections of a reference tag beyond the first.
    duplicates: usize,
    coarse_error: Vec<f64>,
    refined_error: Vec<f64>,
    /// Frame count by number of kept detections.
    detections_per_frame: BTreeMap<usize, usize>,
    candidate_quads: usize,
    refine_retries: usize,
    refine_retry_decodes: usize,
    /// Corner-order stability of the reported (refined) corners and of the
    /// integer quads.
    order: order::OrderTracker,
    integer_order: order::OrderTracker,
}

struct Outputs {
    jsonl: Option<BufWriter<fs::File>>,
    quads: Option<BufWriter<fs::File>>,
    losses: Option<BufWriter<fs::File>>,
    unmatched: Option<BufWriter<fs::File>>,
}

pub(crate) struct VideoFrame {
    pub(crate) full: FrameLease,
    pub(crate) levels: eidos_frame::pyramid::FrameLevels,
}

impl VideoFrame {
    pub(crate) fn level(&self, level: u8) -> Option<&FrameLease> {
        if level == 0 {
            Some(&self.full)
        } else {
            self.levels.level(level)
        }
    }
}

struct Pipeline {
    full_width: usize,
    full_height: usize,
    level: u8,
    route: Route,
    corners: CornerMode,
    edge_offset: f32,
    predecode: Predecode,
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    predecode_refiner: CornerRefiner,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    runs: CompactRunImage,
    mask: Option<MaskFrame>,
    level_quads: ArucoQuads,
    /// Candidate quads on the full frame, integer corners.
    quads: ArucoQuads,
    /// Candidate quads on the full frame, sub-pixel corners (sub-pixel
    /// modes only).
    subpixel_quads: RefinedCorners,
    predecode_refined: RefinedCorners,
    decoded: ArucoDetections,
    decoded_corners: RefinedCorners,
    validated: ValidatedDetections,
    kept_corners: RefinedCorners,
    refined: RefinedCorners,
    /// Phase times summed over the frames, with the substage-timing
    /// features: mask column init, column update, row threshold, runs; quads
    /// join, bounds, paint, trace, Douglas-Peucker, hull fallback, extract
    /// (ns).
    substage_ns: [u128; 11],
    /// Phases of the last quad search (runs route).
    quad_phases: eidos_contour::RunQuadsSubstageNs,
    /// Scratch and output capacity of each stage across frames, for
    /// `--stage-detail`.
    scratch: [ScratchUse; 7],
}

impl Pipeline {
    fn new(args: &Args) -> Self {
        let dict = dictionary(args.dict);
        Self {
            full_width: args.width,
            full_height: args.height,
            level: args.level,
            route: args.route,
            corners: args.corners,
            edge_offset: args.edge_offset,
            predecode: args.predecode,
            mask_prep: ArucoMaskPrep::new(args.mask),
            quad_finder: CandidateQuadFinder::new(args.quads),
            predecode_refiner: CornerRefiner::default(),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                args.max_correction.unwrap_or(dict.max_correction_bits),
                args.policy,
            )
            .with_weak_decode_refine(args.weak_refine),
            validator: MarkerValidator::new(dict, args.validation),
            refiner: CornerRefiner::default(),
            runs: CompactRunImage::default(),
            mask: None,
            level_quads: ArucoQuads::default(),
            quads: ArucoQuads::default(),
            subpixel_quads: RefinedCorners::default(),
            predecode_refined: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_corners: RefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_corners: RefinedCorners::default(),
            refined: RefinedCorners::default(),
            substage_ns: [0; 11],
            quad_phases: Default::default(),
            scratch: [ScratchUse::default(); 7],
        }
    }

    /// Whether decode, validation and refinement read sub-pixel corners.
    fn subpixel(&self) -> bool {
        self.corners == CornerMode::Subpixel || self.predecode != Predecode::None
    }

    /// Attaches the half-size level to `frame` when the run needs it.
    fn pyramid(&self, mut frame: VideoFrame) -> BoxResult<VideoFrame> {
        if self.level == 0 || frame.levels.level(self.level).is_some() {
            return Ok(frame);
        }
        let half = eidos_frame::pyramid::box_downscale_luma(&frame.full, 1)?;
        frame.levels.push(half);
        Ok(frame)
    }

    fn mask(&mut self, frame: &VideoFrame) -> BoxResult<()> {
        let source = frame
            .level(self.level)
            .ok_or("frame has no pyramid level")?;
        match self.route {
            Route::Runs => {
                self.mask_prep
                    .apply_runs_into(source.into(), &mut self.runs)?;
                let diagnostics = self.mask_prep.diagnostics();
                self.substage_ns[0] += diagnostics.column_init_ns;
                self.substage_ns[1] += diagnostics.column_update_ns;
                self.substage_ns[2] += diagnostics.threshold_rows_ns;
                self.substage_ns[3] += diagnostics.runs_ns;
            }
            Route::Mask => {
                let resolution = source.format().resolution;
                // Every frame of a video has the same size.
                if self.mask.is_none() {
                    let format = MediaFormat::new(
                        FourCc::R8,
                        resolution,
                        ColorSpace::Unknown,
                        ColorRange::Unknown,
                    );
                    self.mask = Some(MaskFrame::from_frame_unchecked(allocate_host_frame(
                        format, 0, None, None,
                    )?));
                }
                let dst = self.mask.as_mut().ok_or("mask missing")?;
                self.mask_prep.apply(ArucoMaskPrepArgs {
                    src: source.into(),
                    dst,
                })?;
            }
        }
        Ok(())
    }

    fn quads(&mut self, frame: &VideoFrame) -> BoxResult<()> {
        let source = frame
            .level(self.level)
            .ok_or("frame has no pyramid level")?;
        let resolution = source.format().resolution;
        let level_size = (
            resolution.width.get() as usize,
            resolution.height.get() as usize,
        );
        match self.route {
            Route::Runs => {
                let report = self
                    .quad_finder
                    .apply_runs_into(&self.runs, &mut self.level_quads)?;
                let phases = report.substage_ns;
                self.quad_phases = phases;
                for (slot, ns) in self.substage_ns[4..].iter_mut().zip([
                    phases.join,
                    phases.bounds,
                    phases.paint,
                    phases.trace,
                    phases.douglas_peucker,
                    phases.hull_fallback,
                    phases.extract,
                ]) {
                    *slot += u128::from(ns);
                }
            }
            Route::Mask => {
                let mask = self.mask.as_ref().ok_or("mask missing")?;
                let (found, _) = self.quad_finder.apply(CandidateQuadFinderArgs { mask })?;
                self.level_quads.items.clear();
                self.level_quads.items.extend_from_slice(&found.items);
            }
        }
        let frame_size = (self.full_width, self.full_height);
        self.quads.items.clear();
        for quad in &self.level_quads.items {
            let mut quad = *quad;
            if level_size != frame_size {
                for corner in &mut quad.corners {
                    corner.x = scale_coord_between_levels(corner.x, frame_size.0, level_size.0);
                    corner.y = scale_coord_between_levels(corner.y, frame_size.1, level_size.1);
                }
            }
            self.quads.items.push(quad);
        }
        if self.corners == CornerMode::Subpixel {
            rescale_quads_subpixel(
                &self.level_quads,
                level_size,
                frame_size,
                self.edge_offset,
                &mut self.subpixel_quads,
            );
        }
        Ok(())
    }

    fn predecode(&mut self, frame: &FrameLease) -> BoxResult<()> {
        if self.predecode == Predecode::None {
            return Ok(());
        }
        match self.corners {
            CornerMode::Subpixel => self.predecode_refiner.apply_corners_into(
                CornerRefineCornersArgs {
                    frame: frame.into(),
                    corners: &self.subpixel_quads,
                },
                &mut self.predecode_refined,
            )?,
            CornerMode::Integer => self.predecode_refiner.apply_quads_into(
                CornerRefineQuadsArgs {
                    frame: frame.into(),
                    quads: &self.quads,
                },
                &mut self.predecode_refined,
            )?,
        }
        Ok(())
    }

    fn decode(&mut self, frame: &FrameLease) -> BoxResult<()> {
        if !self.subpixel() {
            self.decoder.apply_into(
                DecodeQuadsArgs {
                    frame: frame.into(),
                    quads: &self.quads,
                },
                &mut self.decoded,
            )?;
            return Ok(());
        }
        let quads = if self.predecode == Predecode::None {
            &self.subpixel_quads
        } else {
            &self.predecode_refined
        };
        self.decoder.apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame: frame.into(),
                quads,
            },
            &mut self.decoded,
            &mut self.decoded_corners,
        )?;
        Ok(())
    }

    fn validate(&mut self, frame: &FrameLease) -> BoxResult<()> {
        if !self.subpixel() {
            self.validator.apply_into(
                MarkerValidateArgs {
                    frame: frame.into(),
                    detections: &self.decoded,
                },
                &mut self.validated,
            )?;
            return Ok(());
        }
        self.validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame: frame.into(),
                detections: &self.decoded,
                corners: &self.decoded_corners,
            },
            &mut self.validated,
            &mut self.kept_corners,
        )?;
        Ok(())
    }

    fn refine(&mut self, frame: &FrameLease) -> BoxResult<()> {
        if !self.subpixel() {
            self.refiner.apply_into(
                CornerRefineArgs {
                    frame: frame.into(),
                    detections: &self.validated.kept,
                },
                &mut self.refined,
            )?;
            return Ok(());
        }
        self.refiner.apply_corners_into(
            CornerRefineCornersArgs {
                frame: frame.into(),
                corners: &self.kept_corners,
            },
            &mut self.refined,
        )?;
        Ok(())
    }

    /// Sub-pixel corners of the `k`-th kept detection before refinement.
    fn kept_corners(&self, k: usize) -> Option<Corners> {
        self.subpixel()
            .then(|| self.kept_corners.items.get(k))
            .flatten()
            .map(|quad| quad.corners.map(|p| [p.x, p.y]))
    }
}

/// The frame's entry: its index as id and, with `--fps`, a stream-relative
/// timestamp in nanoseconds; the index as timestamp otherwise.
fn frame_entry(
    format: MediaFormat,
    layouts: Layouts,
    index: usize,
    fps: Option<f64>,
) -> FrameEntry {
    let timestamp = match fps {
        Some(fps) if fps > 0.0 => (index as f64 * 1e9 / fps).round() as u64,
        _ => index as u64,
    };
    FrameEntry::new(index as u64, timestamp, format, layouts)
}

fn ns(start: Instant, end: Instant) -> u64 {
    (end - start).as_nanos().min(u128::from(u64::MAX)) as u64
}

fn bytes_of<T>(len: usize) -> u64 {
    (len * size_of::<T>()) as u64
}

fn plane_pixels(frame: &FrameLease) -> u64 {
    let resolution = frame.format().resolution;
    u64::from(resolution.width.get()) * u64::from(resolution.height.get())
}

impl Pipeline {
    /// The stage record of the frame just processed: `t` are the instants
    /// around the stages (pyramid, mask, quads, predecode, decode, validate,
    /// refine).
    fn stage_record(
        &mut self,
        index: usize,
        frame: &VideoFrame,
        args: &Args,
        t: [Instant; 8],
    ) -> FrameStageRecord {
        let entry = |name, start: Instant, end: Instant| StageEntry {
            name,
            start_ns: instant_ns(start),
            ns: ns(start, end),
            ..StageEntry::default()
        };
        let mut stages = Vec::with_capacity(7);
        let level = frame.level(self.level);
        let level_pixels = level.map_or(0, plane_pixels);
        if args.level > 0 {
            // The software pyramid: the half-size level box-downscaled here,
            // a copy a camera ISP companion would make unnecessary.
            let mut pyramid = entry("pyramid", t[0], t[1]);
            pyramid.bytes = StageBytes {
                read: plane_pixels(&frame.full),
                written: level_pixels,
                scratch_in_use: 0,
            };
            pyramid.copies = CopyStats::default();
            pyramid.copies.add(level_pixels as usize, pyramid.ns);
            stages.push(pyramid);
        }

        let mut mask = entry("mask", t[1], t[2]);
        let (scratch_live, scratch_capacity) = self.mask_prep.scratch_bytes();
        let (written, output_capacity) = match self.route {
            Route::Runs => {
                mask.sub = StageSub::Mask(self.mask_prep.last_substage_ns());
                (self.runs.used_bytes() as u64, self.runs.retained_bytes())
            }
            Route::Mask => (level_pixels, level_pixels as usize),
        };
        mask.bytes = StageBytes {
            read: level_pixels,
            written,
            scratch_in_use: scratch_live as u64,
        };
        self.scratch[0].observe(scratch_capacity + output_capacity);
        mask.scratch = self.scratch[0];
        stages.push(mask);

        let mut quads = entry("quads", t[2], t[3]);
        if self.route == Route::Runs {
            quads.sub = StageSub::Quads(self.quad_phases);
        }
        quads.bytes = StageBytes {
            read: match self.route {
                Route::Runs => self.runs.used_bytes() as u64,
                Route::Mask => level_pixels,
            },
            written: bytes_of::<ArucoQuad>(self.level_quads.items.len() + self.quads.items.len())
                + bytes_of::<RefinedQuad>(self.subpixel_quads.items.len()),
            scratch_in_use: 0,
        };
        self.scratch[1].observe(
            self.quad_finder.runs_scratch_capacity_bytes()
                + (self.level_quads.items.capacity() + self.quads.items.capacity())
                    * size_of::<ArucoQuad>()
                + self.subpixel_quads.items.capacity() * size_of::<RefinedQuad>(),
        );
        quads.scratch = self.scratch[1];
        stages.push(quads);

        if self.predecode != Predecode::None {
            let mut predecode = entry("predecode", t[3], t[4]);
            predecode.sub = StageSub::Refine(self.predecode_refiner.last_report().substage_ns);
            self.scratch[2]
                .observe(self.predecode_refined.items.capacity() * size_of::<RefinedQuad>());
            predecode.scratch = self.scratch[2];
            stages.push(predecode);
        }

        // Each sampled grid loads 3x3 pixels per cell.
        let marker = usize::from(dictionary(args.dict).marker_size) + 2;
        let grid_loads = (marker * marker * 9) as u64;
        let report = self.decoder.last_report();
        let mut decode = entry("decode", t[4], t[5]);
        decode.sub = StageSub::Decode(report.substage_ns);
        decode.bytes = StageBytes {
            read: (report.input_count + report.weak_refine_count) as u64 * grid_loads,
            written: bytes_of::<ArucoDetection2d>(self.decoded.items.len())
                + bytes_of::<RefinedQuad>(self.decoded_corners.items.len()),
            scratch_in_use: 0,
        };
        self.scratch[3].observe(
            self.decoded.items.capacity() * size_of::<ArucoDetection2d>()
                + self.decoded_corners.items.capacity() * size_of::<RefinedQuad>(),
        );
        decode.scratch = self.scratch[3];
        stages.push(decode);

        let mut validate = entry("validate", t[5], t[6]);
        validate.bytes = StageBytes {
            read: self.decoded.items.len() as u64 * grid_loads,
            written: bytes_of::<ArucoDetection2d>(self.validated.kept.items.len())
                + bytes_of::<RejectedMarker>(self.validated.rejected.len())
                + bytes_of::<RefinedQuad>(self.kept_corners.items.len()),
            scratch_in_use: 0,
        };
        self.scratch[4].observe(
            self.validated.kept.items.capacity() * size_of::<ArucoDetection2d>()
                + self.validated.rejected.capacity() * size_of::<RejectedMarker>()
                + self.kept_corners.items.capacity() * size_of::<RefinedQuad>(),
        );
        validate.scratch = self.scratch[4];
        stages.push(validate);

        let mut refine = entry("refine", t[6], t[7]);
        let refine_phases = self.refiner.last_report().substage_ns;
        refine.sub = StageSub::Refine(refine_phases);
        refine.bytes = StageBytes {
            read: refine_phases.sample_loads,
            written: bytes_of::<RefinedQuad>(self.refined.items.len()),
            scratch_in_use: 0,
        };
        self.scratch[5].observe(self.refined.items.capacity() * size_of::<RefinedQuad>());
        refine.scratch = self.scratch[5];
        stages.push(refine);

        FrameStageRecord {
            frame: index as u64,
            key: FrameKey::of(&frame.full),
            start_ns: instant_ns(t[1]),
            end_ns: instant_ns(t[7]),
            stages,
        }
    }
}

/// Frames read ahead with `--cache cold`: 16 MB of 1280x800 frames, well
/// past a 2 MB last-level cache.
const RING_FRAMES: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CacheMode {
    Cold,
    Hot,
}

fn ms(start: Instant, end: Instant) -> f64 {
    (end - start).as_secs_f64() * 1e3
}

fn main() -> BoxResult<()> {
    let args = parse_args()?;
    let freq_start = summary::cpu_freq_khz();
    let reference = match &args.reference {
        Some(path) => Some(load_reference_csv(path)?),
        None => None,
    };
    let mut pipeline = Pipeline::new(&args);
    let mut timings = Timings::default();
    let mut accuracy = Accuracy::default();
    let mut outputs = Outputs {
        jsonl: open(&args.jsonl)?,
        quads: open(&args.quads_out)?,
        losses: open(&args.losses)?,
        unmatched: open(&args.unmatched)?,
    };
    if let Some(out) = outputs.losses.as_mut() {
        writeln!(
            out,
            "frame,id,stage,reason,cx,cy,side,quad_side_ratio,quad_corner_error,quad"
        )?;
    }
    if let Some(out) = outputs.unmatched.as_mut() {
        writeln!(
            out,
            "frame,id,rotation,hamming,on_other_tag,x0,y0,x1,y1,x2,y2,x3,y3"
        )?;
    }
    if let Some(dir) = &args.unmatched_crops {
        fs::create_dir_all(dir)?;
    }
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
    let frame_pool: FramePool<()> = FramePool::host(
        RING_FRAMES + 2,
        BufferSize::new(frame_bytes.max(layout.len).max(1), 0),
    )?;
    let level_resolution = Resolution::new(args.width as u32 / 2, args.height as u32 / 2)
        .ok_or("invalid level resolution")?;
    let level_format = MediaFormat::new(
        FourCc::GREY,
        level_resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let level_layout = plane_layout_with_stride(
        level_resolution.width,
        level_resolution.height,
        args.width / 2,
    );
    let level_layouts = layouts_from_slice(&[level_layout])?;
    let level_bytes = (args.width / 2) * (args.height / 2);
    let level_pool: FramePool<()> = FramePool::host(
        RING_FRAMES + 2,
        BufferSize::new(level_bytes.max(level_layout.len).max(1), 0),
    )?;
    let mut hasher = args.sha256_prefix.as_ref().map(|_| Sha256::new());
    let mut last_frame = None;
    let mut stage_detail = match &args.stage_detail {
        Some(path) => Some(detail::StageDetail::create(path)?),
        None => None,
    };
    let mut track_bench = if args.track.enabled {
        Some(track::TrackBench::new(&args)?)
    } else {
        None
    };
    let wall = Instant::now();

    for run in 0..args.runs {
        if let Some(track) = track_bench.as_mut() {
            track.start_run();
        }
        // Unbuffered: `read_frame` reads each frame straight into its buffer.
        // A `BufReader` here copied every frame once more in user space.
        let mut file = fs::File::open(&args.video)?;
        let mut level_file = match &args.level_video {
            Some(path) => Some(fs::File::open(path)?),
            None => None,
        };
        // Frames are read ahead into a ring: with `--cache cold` (the
        // default) RING_FRAMES of them, so the frame processed was written
        // RING_FRAMES frames (more than the last-level cache) ago, as a
        // camera's DMA leaves it in DRAM; with `--cache hot` one, just read.
        let ahead = match args.cache {
            CacheMode::Cold => RING_FRAMES,
            CacheMode::Hot => 1,
        };
        let mut ring: std::collections::VecDeque<(usize, VideoFrame)> =
            std::collections::VecDeque::with_capacity(ahead + 1);
        let (mut read_index, mut ended, mut processed) = (0usize, false, 0usize);
        loop {
            if args.frames.is_some_and(|limit| processed >= limit) {
                break;
            }
            while !ended && ring.len() < ahead {
                let index = read_index;
                let mut full = frame_pool.acquire(frame_entry(format, layouts, index, args.fps))?;
                let read_ok = {
                    let mut planes = full.write().ok_or("frame not writable")?;
                    let plane = planes.plane(0).ok_or("missing plane 0")?;
                    if !read_frame(&mut file, &mut plane.data[..frame_bytes])? {
                        false
                    } else {
                        if run == 0
                            && let Some(hasher) = hasher.as_mut()
                        {
                            hasher.update(&plane.data[..frame_bytes]);
                        }
                        true
                    }
                };
                if !read_ok {
                    ended = true;
                    break;
                }
                let level = match level_file.as_mut() {
                    Some(level_file) => {
                        let mut level = level_pool.acquire(frame_entry(
                            level_format,
                            level_layouts,
                            index,
                            args.fps,
                        ))?;
                        let level_ok = {
                            let mut planes = level.write().ok_or("level not writable")?;
                            let plane = planes.plane(0).ok_or("missing level plane 0")?;
                            read_frame(level_file, &mut plane.data[..level_bytes])?
                        };
                        if !level_ok {
                            return Err("--level-video ends before the video".into());
                        }
                        Some(level)
                    }
                    None => None,
                };
                read_index += 1;
                if index < args.start {
                    continue;
                }
                let mut levels = eidos_frame::pyramid::FrameLevels::new();
                match level {
                    Some(level) => levels.push(level),
                    // Cold: the level is made as the frame arrives, so it is
                    // as cold as the frame when processed.
                    None if args.cache == CacheMode::Cold && args.level > 0 => {
                        let mut half = level_pool.acquire(frame_entry(
                            level_format,
                            level_layouts,
                            index,
                            args.fps,
                        ))?;
                        eidos_frame::pyramid::box_downscale_luma_into(&full, &mut half)?;
                        levels.push(half);
                    }
                    None => {}
                }
                ring.push_back((index, VideoFrame { full, levels }));
            }
            let Some((index, frame)) = ring.pop_front() else {
                break;
            };

            let t0 = Instant::now();
            let frame = pipeline.pyramid(frame)?;
            let t1 = Instant::now();
            pipeline.mask(&frame)?;
            let t2 = Instant::now();
            pipeline.quads(&frame)?;
            let t3 = Instant::now();
            pipeline.predecode(&frame.full)?;
            let t4 = Instant::now();
            pipeline.decode(&frame.full)?;
            let t5 = Instant::now();
            pipeline.validate(&frame.full)?;
            let t6 = Instant::now();
            pipeline.refine(&frame.full)?;
            let t7 = Instant::now();

            if let Some(detail) = stage_detail.as_mut() {
                let record =
                    pipeline.stage_record(index, &frame, &args, [t0, t1, t2, t3, t4, t5, t6, t7]);
                detail.push(&record, run == 0)?;
            }

            if args.level > 0 {
                timings.push("pyramid", ms(t0, t1));
            }
            timings.push("mask", ms(t1, t2));
            timings.push("quads", ms(t2, t3));
            if args.predecode != Predecode::None {
                timings.push("predecode", ms(t3, t4));
            }
            timings.push("decode", ms(t4, t5));
            timings.push("validate", ms(t5, t6));
            timings.push("refine", ms(t6, t7));
            timings.push("pipeline", ms(t1, t7));
            timings.push("pipeline+pyramid", ms(t0, t7));
            if args.stage_repeat > 0 {
                let mut best = [ms(t1, t2), ms(t2, t3), ms(t4, t5), ms(t1, t7)];
                for _ in 0..args.stage_repeat {
                    let r0 = Instant::now();
                    pipeline.mask(&frame)?;
                    let r1 = Instant::now();
                    pipeline.quads(&frame)?;
                    let r2 = Instant::now();
                    pipeline.predecode(&frame.full)?;
                    let r3 = Instant::now();
                    pipeline.decode(&frame.full)?;
                    let r4 = Instant::now();
                    pipeline.validate(&frame.full)?;
                    pipeline.refine(&frame.full)?;
                    let r5 = Instant::now();
                    for (slot, value) in
                        best.iter_mut()
                            .zip([ms(r0, r1), ms(r1, r2), ms(r3, r4), ms(r0, r5)])
                    {
                        *slot = slot.min(value);
                    }
                }
                for (stage, value) in ["mask_min", "quads_min", "decode_min", "pipeline_min"]
                    .into_iter()
                    .zip(best)
                {
                    timings.push(stage, value);
                }
            }

            if run == 0 {
                if let Some(out) = outputs.quads.as_mut() {
                    write!(out, "{{\"frame\":{index},\"quads\":[")?;
                    for (k, quad) in pipeline.level_quads.items.iter().enumerate() {
                        let c = quad.corners;
                        write!(
                            out,
                            "{}[{},{},{},{},{},{},{},{}]",
                            if k > 0 { "," } else { "" },
                            c[0].x,
                            c[0].y,
                            c[1].x,
                            c[1].y,
                            c[2].x,
                            c[2].y,
                            c[3].x,
                            c[3].y
                        )?;
                    }
                    writeln!(out, "]}}")?;
                }
                let tags = reference
                    .as_ref()
                    .and_then(|reference| reference.get(&index))
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                score_frame(
                    index,
                    &frame.full,
                    &pipeline,
                    tags,
                    reference.is_some(),
                    &args,
                    &mut accuracy,
                    &mut outputs,
                )?;
            }
            if let Some(track) = track_bench.as_mut() {
                let tags = reference
                    .as_ref()
                    .map(|reference| reference.get(&index).map(Vec::as_slice).unwrap_or(&[]));
                track.frame(
                    index,
                    &frame,
                    args.level,
                    &pipeline,
                    ms(t1, t7),
                    tags,
                    run == 0,
                )?;
            }
            processed += 1;
            last_frame = Some(frame);
        }
    }
    let wall_s = wall.elapsed().as_secs_f64();

    if let (Some(prefix), Some(hasher)) = (&args.sha256_prefix, hasher) {
        let digest: String = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let ok = digest.starts_with(&prefix.to_ascii_lowercase());
        println!("sha256 {digest} {}", if ok { "ok" } else { "MISMATCH" });
        if !ok {
            return Err("video sha256 does not match --sha256-prefix".into());
        }
    }
    for out in [
        &mut outputs.jsonl,
        &mut outputs.quads,
        &mut outputs.losses,
        &mut outputs.unmatched,
    ]
    .into_iter()
    .flatten()
    {
        out.flush()?;
    }

    print_report(
        &args,
        &pipeline,
        &mut timings,
        &mut accuracy,
        reference.is_some(),
        wall_s,
    );
    let track_summary = match track_bench {
        Some(track) => track.finish(accuracy.frames)?,
        None => Vec::new(),
    };
    if let (Some(detail), Some(path)) = (stage_detail, &args.stage_detail) {
        detail.finish(path)?;
    }
    if let Some(frame) = last_frame {
        print_heap(&mut pipeline, &frame)?;
    }
    if let Some(path) = &args.summary_json {
        summary::write(
            path,
            &args,
            &accuracy,
            &timings,
            track_summary,
            wall_s,
            freq_start,
        )?;
    }
    if let Some(max) = args.max_order_shifts {
        let shifted = accuracy
            .order
            .counts
            .shifted()
            .max(accuracy.integer_order.counts.shifted());
        if shifted > max {
            return Err(format!(
                "{shifted} tracked pairs shifted their corner order, more than --max-order-shifts {max}"
            )
            .into());
        }
    }
    Ok(())
}

fn open(path: &Option<PathBuf>) -> BoxResult<Option<BufWriter<fs::File>>> {
    Ok(match path {
        Some(path) => Some(BufWriter::new(fs::File::create(path)?)),
        None => None,
    })
}

/// Reads one frame; `false` at a clean end of file.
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

fn corners_f32(quad: &eidos_aruco::ArucoQuad) -> Corners {
    quad.corners
        .map(|corner| [corner.x as f32, corner.y as f32])
}

#[allow(clippy::too_many_arguments)]
fn score_frame(
    index: usize,
    frame: &FrameLease,
    pipeline: &Pipeline,
    tags: &[ReferenceTag],
    have_reference: bool,
    args: &Args,
    accuracy: &mut Accuracy,
    outputs: &mut Outputs,
) -> BoxResult<()> {
    accuracy.frames += 1;
    accuracy.candidate_quads += pipeline.quads.items.len();
    let decode_report = pipeline.decoder.last_report();
    accuracy.refine_retries += decode_report.weak_refine_count;
    accuracy.refine_retry_decodes += decode_report.weak_refine_improved_count;
    let kept = &pipeline.validated.kept.items;
    accuracy.detections += kept.len();
    *accuracy.detections_per_frame.entry(kept.len()).or_default() += 1;
    accuracy.order.push_frame(
        index,
        kept.iter().enumerate().map(|(k, detection)| {
            let corners = pipeline
                .refined
                .items
                .get(k)
                .map(|refined| refined.corners.map(|p| [p.x, p.y]))
                .unwrap_or_else(|| corners_f32(&detection.quad));
            (detection.id, corners)
        }),
    );
    accuracy.integer_order.push_frame(
        index,
        kept.iter()
            .map(|detection| (detection.id, corners_f32(&detection.quad))),
    );

    if let Some(out) = outputs.jsonl.as_mut() {
        let markers: Vec<String> = kept
            .iter()
            .enumerate()
            .map(|(k, detection)| {
                let corners = pipeline
                    .refined
                    .items
                    .get(k)
                    .map(|refined| refined.corners.map(|p| [p.x, p.y]))
                    .unwrap_or_else(|| corners_f32(&detection.quad));
                format!(
                    "{{\"id\":{},\"rotation\":{},\"hamming\":{},\"corners\":[[{:.2},{:.2}],[{:.2},{:.2}],[{:.2},{:.2}],[{:.2},{:.2}]]}}",
                    detection.id,
                    detection.rotation,
                    detection.hamming_distance,
                    corners[0][0],
                    corners[0][1],
                    corners[1][0],
                    corners[1][1],
                    corners[2][0],
                    corners[2][1],
                    corners[3][0],
                    corners[3][1]
                )
            })
            .collect();
        writeln!(
            out,
            "{{\"frame\":{index},\"markers\":[{}]}}",
            markers.join(",")
        )?;
    }

    if !have_reference {
        return Ok(());
    }
    let mut frame_losses = [false; 4];
    for tag in tags {
        accuracy.reference_tags += 1;
        let matching: Vec<usize> = kept
            .iter()
            .enumerate()
            .filter(|(_, detection)| {
                detection.id == tag.id && tag.near(&corners_f32(&detection.quad))
            })
            .map(|(k, _)| k)
            .collect();
        if let Some(&k) = matching.first() {
            accuracy.found += 1;
            accuracy.duplicates += matching.len() - 1;
            let decoded = pipeline
                .kept_corners(k)
                .unwrap_or_else(|| corners_f32(&kept[k].quad));
            accuracy
                .coarse_error
                .push(f64::from(mean_corner_error(&decoded, &tag.corners)));
            if let Some(refined) = pipeline.refined.items.get(k) {
                accuracy.refined_error.push(f64::from(mean_corner_error(
                    &refined.corners.map(|p| [p.x, p.y]),
                    &tag.corners,
                )));
            }
            continue;
        }
        let near_quad = pipeline
            .quads
            .items
            .iter()
            .any(|quad| tag.near(&corners_f32(quad)));
        let decoded_near: Vec<&eidos_aruco::ArucoDetection2d> = pipeline
            .decoded
            .items
            .iter()
            .filter(|detection| tag.near(&corners_f32(&detection.quad)))
            .collect();
        let mut reason = String::new();
        let loss = if !near_quad {
            Loss::NoQuad
        } else if decoded_near.is_empty() {
            Loss::NoDecode
        } else if decoded_near.iter().all(|detection| detection.id != tag.id) {
            Loss::WrongId
        } else {
            reason = pipeline
                .validated
                .rejected
                .iter()
                .find(|rejected| {
                    rejected.detection.id == tag.id
                        && tag.near(&corners_f32(&rejected.detection.quad))
                })
                .map(|rejected| format!("{:?}", rejected.reason))
                .unwrap_or_else(|| "?".to_owned());
            *accuracy.rejections.entry(reason.clone()).or_default() += 1;
            Loss::Rejected
        };
        *accuracy.losses.entry(loss).or_default() += 1;
        frame_losses[loss as usize] = true;
        if let Some(out) = outputs.losses.as_mut() {
            // The candidate quad closest to the tag, for diagnosis.
            let nearest = pipeline.quads.items.iter().map(corners_f32).min_by(|a, b| {
                reference::distance(reference::centre(a), tag.centre)
                    .total_cmp(&reference::distance(reference::centre(b), tag.centre))
            });
            let (ratio, error, quad) = match nearest.filter(|quad| tag.near(quad)) {
                Some(quad) => (
                    reference::mean_side(&quad) / tag.side,
                    mean_corner_error(&quad, &tag.corners),
                    quad.iter()
                        .map(|[x, y]| format!("{x} {y}"))
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                None => (0.0, 0.0, String::new()),
            };
            writeln!(
                out,
                "{index},{},{},{reason},{:.1},{:.1},{:.1},{ratio:.3},{error:.2},{quad}",
                tag.id,
                loss.name(),
                tag.centre[0],
                tag.centre[1],
                tag.side
            )?;
        }
    }
    for (loss, lost) in [Loss::NoQuad, Loss::NoDecode, Loss::WrongId, Loss::Rejected]
        .into_iter()
        .zip(frame_losses)
    {
        if lost {
            *accuracy.loss_frames.entry(loss).or_default() += 1;
        }
    }

    for detection in kept {
        let corners = corners_f32(&detection.quad);
        if tags
            .iter()
            .any(|tag| tag.id == detection.id && tag.near(&corners))
        {
            continue;
        }
        accuracy.unmatched += 1;
        let on_other_tag = tags.iter().any(|tag| tag.near(&corners));
        accuracy.unmatched_on_other_tag += usize::from(on_other_tag);
        if let Some(out) = outputs.unmatched.as_mut() {
            writeln!(
                out,
                "{index},{},{},{},{},{},{},{},{},{},{},{},{}",
                detection.id,
                detection.rotation,
                detection.hamming_distance,
                u8::from(on_other_tag),
                corners[0][0],
                corners[0][1],
                corners[1][0],
                corners[1][1],
                corners[2][0],
                corners[2][1],
                corners[3][0],
                corners[3][1]
            )?;
        }
        if let Some(dir) = &args.unmatched_crops {
            save_crop(
                frame,
                &corners,
                &dir.join(format!("f{index:05}_id{}.png", detection.id)),
            )?;
        }
    }
    Ok(())
}

/// Saves the quad's bounding box, grown by half its size on each side, as a
/// PNG with the quad's corners marked.
fn save_crop(frame: &FrameLease, corners: &Corners, path: &std::path::Path) -> BoxResult<()> {
    let source = eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let (width, height) = (rows.width() as f32, rows.len() as f32);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for [x, y] in corners {
        x0 = x0.min(*x);
        y0 = y0.min(*y);
        x1 = x1.max(*x);
        y1 = y1.max(*y);
    }
    let (grow_x, grow_y) = ((x1 - x0) * 0.5 + 4.0, (y1 - y0) * 0.5 + 4.0);
    let x0 = (x0 - grow_x).max(0.0) as usize;
    let y0 = (y0 - grow_y).max(0.0) as usize;
    let x1 = ((x1 + grow_x).min(width - 1.0)) as usize;
    let y1 = ((y1 + grow_y).min(height - 1.0)) as usize;
    let (crop_w, crop_h) = (x1 - x0 + 1, y1 - y0 + 1);
    let scale = (256 / crop_w.max(crop_h)).clamp(1, 8);
    let mut image = image::GrayImage::new((crop_w * scale) as u32, (crop_h * scale) as u32);
    for y in 0..crop_h {
        let row = rows.row(y0 + y)?;
        let data = row.data();
        for x in 0..crop_w {
            let value = data[x0 + x];
            for dy in 0..scale {
                for dx in 0..scale {
                    image.put_pixel(
                        (x * scale + dx) as u32,
                        (y * scale + dy) as u32,
                        image::Luma([value]),
                    );
                }
            }
        }
    }
    for (k, [x, y]) in corners.iter().enumerate() {
        let cx = ((x - x0 as f32 + 0.5) * scale as f32) as i64;
        let cy = ((y - y0 as f32 + 0.5) * scale as f32) as i64;
        let value = if k == 0 { 255 } else { 0 };
        for d in -2i64..=2 {
            for (px, py) in [(cx + d, cy), (cx, cy + d)] {
                if px >= 0 && py >= 0 && (px as u32) < image.width() && (py as u32) < image.height()
                {
                    image.put_pixel(px as u32, py as u32, image::Luma([value]));
                }
            }
        }
    }
    image.save(path)?;
    Ok(())
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

fn print_report(
    args: &Args,
    pipeline: &Pipeline,
    timings: &mut Timings,
    accuracy: &mut Accuracy,
    have_reference: bool,
    wall_s: f64,
) {
    println!(
        "== {} {}x{} stride {} dict {:?} level {} route {:?} radius {} offset {} dp {}/{} min_size {} solid_max_side {} hull_fallback_min_side {} sampler {:?} corners {:?} edge_offset {} predecode {:?} weak_refine {} dark_border {} max_correction {:?} ecp {} ==",
        args.video.display(),
        args.width,
        args.height,
        args.stride,
        args.dict,
        args.level,
        args.route,
        args.mask.adaptive.radius,
        args.mask.adaptive.offset,
        args.quads.douglas_peucker_fraction_x1000,
        args.quads.douglas_peucker_min_x100,
        args.quads.min_width,
        args.quads.solid_max_side,
        args.quads.dp_hull_fallback_min_side,
        args.policy.sample_mode,
        args.corners,
        args.edge_offset,
        args.predecode,
        args.weak_refine.is_some(),
        args.policy.require_dark_border,
        args.max_correction,
        args.validation.error_correction_percent,
    );
    println!(
        "frames {} x runs {}  candidate_quads/frame {:.1}  detections {}  wall {:.1} s",
        accuracy.frames,
        args.runs,
        accuracy.candidate_quads as f64 / accuracy.frames.max(1) as f64,
        accuracy.detections,
        wall_s
    );
    if accuracy.refine_retries > 0 {
        println!(
            "weak_refine retries {} decoded {}",
            accuracy.refine_retries, accuracy.refine_retry_decodes
        );
    }
    println!("corner_order {}", accuracy.order.counts);
    println!("corner_order_integer {}", accuracy.integer_order.counts);
    if have_reference {
        println!(
            "reference_tags {}  found {}  unmatched {} (on another reference tag {})  duplicates {}",
            accuracy.reference_tags,
            accuracy.found,
            accuracy.unmatched,
            accuracy.unmatched_on_other_tag,
            accuracy.duplicates
        );
        let lost: Vec<String> = accuracy
            .losses
            .iter()
            .map(|(loss, count)| {
                format!(
                    "{} {count} ({} frames)",
                    loss.name(),
                    accuracy.loss_frames.get(loss).copied().unwrap_or(0)
                )
            })
            .collect();
        println!("lost: {}", lost.join(", "));
        if !accuracy.rejections.is_empty() {
            println!("validation_rejections {:?}", accuracy.rejections);
        }
        print_errors("corner_error_decoded", &mut accuracy.coarse_error);
        print_errors("corner_error_refined", &mut accuracy.refined_error);
    }
    println!("timing (ms per frame, this machine):");
    for stage in STAGES {
        let Some(values) = timings.stages.get_mut(stage) else {
            continue;
        };
        values.sort_by(f64::total_cmp);
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        println!(
            "  {stage:<17} p50 {:.3} p90 {:.3} p99 {:.3} max {:.3} mean {:.3}",
            percentile(values, 0.5),
            percentile(values, 0.9),
            percentile(values, 0.99),
            values[values.len() - 1],
            mean
        );
    }
    if pipeline.substage_ns.iter().any(|ns| *ns > 0) {
        let frames = (timings.stages.get("mask").map_or(1, Vec::len) * (1 + args.stage_repeat))
            .max(1) as f64;
        let us = |ns: u128| ns as f64 / frames / 1e3;
        let p = pipeline.substage_ns;
        println!(
            "substages (us per frame, mean): mask column_init {:.1} column_update {:.1} threshold_rows {:.1} runs {:.1} | quads join {:.1} bounds {:.1} paint {:.1} trace {:.1} dp {:.1} hull {:.1} extract {:.1}",
            us(p[0]),
            us(p[1]),
            us(p[2]),
            us(p[3]),
            us(p[4]),
            us(p[5]),
            us(p[6]),
            us(p[7]),
            us(p[8]),
            us(p[9]),
            us(p[10])
        );
    }
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    println!(
        "threads {}",
        status
            .lines()
            .find_map(|line| line.strip_prefix("Threads:"))
            .unwrap_or("?")
            .trim()
    );
}

fn print_errors(name: &str, values: &mut [f64]) {
    if values.is_empty() {
        return;
    }
    values.sort_by(f64::total_cmp);
    println!(
        "{name} median {:.3} p90 {:.3} mean {:.3} px (n={})",
        percentile(values, 0.5),
        percentile(values, 0.9),
        values.iter().sum::<f64>() / values.len() as f64,
        values.len()
    );
}

/// Heap activity of one steady-state call per stage, when the heap counter
/// shim is preloaded.
fn print_heap(pipeline: &mut Pipeline, frame: &VideoFrame) -> BoxResult<()> {
    let Some(counter) = heap_counter() else {
        return Ok(());
    };
    let report = |name: &str, stats: HeapCallStats| {
        println!(
            "heap {name:<10} allocs {} bytes {} retained {}",
            stats.allocs, stats.alloc_bytes, stats.retained_bytes
        );
    };
    let (result, stats) = counter.measure_call(|| pipeline.mask(frame));
    result?;
    report("mask", stats);
    let (result, stats) = counter.measure_call(|| pipeline.quads(frame));
    result?;
    report("quads", stats);
    let (result, stats) = counter.measure_call(|| pipeline.predecode(&frame.full));
    result?;
    report("predecode", stats);
    let (result, stats) = counter.measure_call(|| pipeline.decode(&frame.full));
    result?;
    report("decode", stats);
    let (result, stats) = counter.measure_call(|| pipeline.validate(&frame.full));
    result?;
    report("validate", stats);
    let (result, stats) = counter.measure_call(|| pipeline.refine(&frame.full));
    result?;
    report("refine", stats);
    Ok(())
}
