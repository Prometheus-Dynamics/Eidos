//! `--track`: tracked detection (`TrackedTagDetector`) against full search
//! on every frame.
//!
//! Every frame first runs the staged pipeline in full (the reference), then
//! one tracked detector per `--full-every N` value on the same frame. The
//! tracked output is compared with the full-search output of that frame: a
//! full-search detection is found when a tracked detection of the same id is
//! centred within half a side of it; tracked detections that match none are
//! `extra` (false positives against full search).
//!
//! Per tag id (an appearance starts on a frame where full search reports the
//! id and did not on the previous frame):
//!
//! - **latency**: frames from an appearance to the first frame the tracked
//!   detector reports the tag (0 when found at once; the full-search
//!   interval bounds it by `N - 1`);
//! - **misses**: after that, frames full search reports the tag and tracking
//!   does not, with the longest consecutive run (the contract: at most 1).
//!
//! **Motion regimes.** Every frame is classed by the fastest tag motion in
//! the full-search output: the largest corner displacement, px/frame, of a
//! tag matched (same id, nearest centre within two sides) to the previous
//! frame's full-search output. `slow` is below the first `--regime-px`
//! threshold (default 5), `medium` below the second (20), `fast` above;
//! `no_pair` frames have no tag seen on both frames. Misses, the longest
//! miss run, new-tag latency (by the regime of the appearance frame),
//! corner error, extra detections and cost are reported per regime.
//!
//! **Against the reference** (`--reference`): the tracked detections are
//! scored like full search's, same id and centre within
//! `MATCH_RADIUS_RATE` of the tag's side on the integer quads, overall and
//! per regime.
//!
//! **Miss breakdown.** Every full-search detection the tracked output
//! misses is classed when its appearance ends: `latency` (before the
//! tracked detector first reported the appearance: waiting for a full
//! search), `brief` (the appearance lasts 1-2 frames in full search) or
//! `other` (after acquisition, or an id seen twice on the frame), counted
//! per regime with examples of `other`. Reference tags the tracked output
//! misses are split into `detection` (full search misses them too) and
//! the class of the missed full-search detection on them.
//! `--track-misses OUT.csv` writes every missed full-search detection with
//! its class, regime, position and appearance.
//!
//! Matched detections report the corner error between the tracked and the
//! full-search corners, refined and decoded (identical windows give 0).
//! Timing: the tracked detector's call per frame, split into tracked frames
//! (windows only) and full-search frames (including tracked passes a
//! same-frame loss repeated in full).

use std::{
    collections::BTreeMap,
    fs,
    io::{BufWriter, Write},
    path::PathBuf,
    time::Instant,
};

use eidos_aruco::{CornerRefiner, MarkerValidator, QuadDetectionDecoder, dictionary};
use eidos_detectors::aruco::{
    FullSearchReason, LossSearch, TagTrackerConfig, TrackedFrameReport, TrackedTagArgs,
    TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
};
use eidos_temporal::PredictionMode;

use super::reference::{Corners, ReferenceTag, centre, distance, mean_side};
use super::{Args, BoxResult, Pipeline, percentile};

/// `--track` options.
#[derive(Clone, Debug)]
pub(crate) struct TrackArgs {
    pub(crate) enabled: bool,
    pub(crate) full_every: Vec<u32>,
    pub(crate) config: TrackedTagConfig,
    pub(crate) log: Option<PathBuf>,
    /// One CSV row per full-search detection the tracked output missed,
    /// with its class (`--track-misses`).
    pub(crate) misses_out: Option<PathBuf>,
    /// Fail when a criterion fails: a miss run over 1, a latency of N or
    /// more, or an extra detection.
    pub(crate) check: bool,
    /// Motion regime thresholds, px/frame: slow below the first, fast from
    /// the second.
    pub(crate) regime_px: (f32, f32),
    /// Per-frame detections and reference misses (`--dump-detections`).
    pub(crate) dump: Option<PathBuf>,
    /// Every frame is a single image (`--still`): `apply_still_into`, the
    /// full search and the coarse pass on the same frame.
    pub(crate) still: bool,
}

impl Default for TrackArgs {
    fn default() -> Self {
        Self {
            enabled: false,
            full_every: vec![8],
            config: TrackedTagConfig::DEFAULT,
            log: None,
            misses_out: None,
            check: false,
            regime_px: (5.0, 20.0),
            dump: None,
            still: false,
        }
    }
}

pub(crate) const TRACK_USAGE: &str = "[--track] [--full-every N[,N...]] [--roi-margin PX] \
[--roi-margin-side F] [--roi-margin-velocity F] [--max-tracks N] [--max-missed N] [--loss-escalation-change C] [--margin-growth-misses N] [--prediction-horizon N] \
[--loss-search off|next|same|recover] [--recovery-scale F] [--loss-full-after K] [--end-leaving on|off] [--change-threshold T] [--change-step PX] [--window-offset O] [--full-window-pass on|off] [--coarse-pass on|off] [--still] \
[--fine-pass on|off] [--prediction velocity|position] [--track-log OUT.csv] [--track-misses OUT.csv] [--track-check] [--regime-px SLOW,FAST] [--dump-detections OUT.csv]";

/// Parses one `--track` option; `false` when `arg` is not one.
pub(crate) fn parse_track_arg(
    track: &mut TrackArgs,
    arg: &str,
    value: &mut dyn FnMut(&str) -> BoxResult<String>,
) -> BoxResult<bool> {
    let tracking: &mut TagTrackerConfig = &mut track.config.tracking;
    match arg {
        "--track" => track.enabled = true,
        "--track-check" => track.check = true,
        "--full-every" => {
            track.full_every = value(arg)?
                .split(',')
                .map(|n| n.trim().parse::<u32>())
                .collect::<Result<_, _>>()?;
            if track.full_every.is_empty() || track.full_every.contains(&0) {
                return Err("--full-every takes positive frame counts".into());
            }
        }
        "--roi-margin" => tracking.roi_margin = value(arg)?.parse()?,
        "--roi-margin-side" => tracking.roi_margin_side = value(arg)?.parse()?,
        "--roi-margin-velocity" => tracking.roi_margin_velocity = value(arg)?.parse()?,
        "--max-tracks" => tracking.max_tracks = value(arg)?.parse()?,
        "--max-missed" => tracking.max_missed_frames = value(arg)?.parse()?,
        "--loss-escalation-change" => tracking.loss_escalation_change = value(arg)?.parse()?,
        "--margin-growth-misses" => tracking.margin_growth_misses = value(arg)?.parse()?,
        "--prediction-horizon" => tracking.prediction_horizon_frames = value(arg)?.parse()?,
        "--loss-search" => {
            tracking.loss_search = match value(arg)?.as_str() {
                "off" => LossSearch::Off,
                "next" => LossSearch::NextFrame,
                "same" => LossSearch::SameFrame,
                "recover" => LossSearch::Recover,
                other => return Err(format!("unknown --loss-search {other}").into()),
            }
        }
        "--recovery-scale" => tracking.recovery_margin_scale = value(arg)?.parse()?,
        "--loss-full-after" => tracking.loss_full_search_after = value(arg)?.parse()?,
        "--end-leaving" => {
            tracking.end_tracks_leaving_frame = match value(arg)?.as_str() {
                "on" => true,
                "off" => false,
                other => return Err(format!("--end-leaving takes on|off, not {other}").into()),
            }
        }
        "--change-threshold" => tracking.change_threshold = value(arg)?.parse()?,
        "--change-step" => track.config.change_step = value(arg)?.parse()?,
        "--window-offset" => track.config.window_threshold_offset = value(arg)?.parse()?,
        "--window-only-margin" => track.config.window_only_margin = value(arg)?.parse()?,
        "--full-window-pass" => {
            track.config.full_window_pass = match value(arg)?.as_str() {
                "on" => true,
                "off" => false,
                other => return Err(format!("--full-window-pass takes on|off, not {other}").into()),
            }
        }
        "--still" => track.still = true,
        "--coarse-pass" => {
            track.config.coarse_pass = match value(arg)?.as_str() {
                "on" => true,
                "off" => false,
                other => return Err(format!("--coarse-pass takes on|off, not {other}").into()),
            }
        }
        "--fine-pass" => {
            track.config.fine_pass = match value(arg)?.as_str() {
                "on" => true,
                "off" => false,
                other => return Err(format!("--fine-pass takes on|off, not {other}").into()),
            }
        }
        "--prediction" => {
            tracking.prediction = match value(arg)?.as_str() {
                "velocity" => PredictionMode::ConstantVelocity,
                "position" => PredictionMode::ConstantPosition,
                other => return Err(format!("unknown --prediction {other}").into()),
            }
        }
        "--track-log" => track.log = Some(PathBuf::from(value(arg)?)),
        "--track-misses" => track.misses_out = Some(PathBuf::from(value(arg)?)),
        "--dump-detections" => track.dump = Some(PathBuf::from(value(arg)?)),
        "--regime-px" => {
            let text = value(arg)?;
            let (slow, fast) = text.split_once(',').ok_or("--regime-px takes SLOW,FAST")?;
            track.regime_px = (slow.trim().parse()?, fast.trim().parse()?);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Motion regime of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Regime {
    NoPair,
    Slow,
    Medium,
    Fast,
}

const REGIMES: [Regime; 4] = [Regime::NoPair, Regime::Slow, Regime::Medium, Regime::Fast];

impl Regime {
    fn name(self) -> &'static str {
        match self {
            Self::NoPair => "no_pair",
            Self::Slow => "slow",
            Self::Medium => "medium",
            Self::Fast => "fast",
        }
    }
}

/// Scores of one tracked detector in one motion regime.
#[derive(Default)]
struct RegimeStats {
    frames: usize,
    tracked_frames: usize,
    matched: usize,
    extra: usize,
    misses: usize,
    longest_run: usize,
    latencies: Vec<usize>,
    refined_error: Vec<f64>,
    tracked_ms: Vec<f64>,
    research_ms: Vec<f64>,
    full_ms: Vec<f64>,
    all_ms: Vec<f64>,
}

/// Why the tracked output missed a full-search detection, decided when
/// the tag's appearance in full search ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MissClass {
    /// Before the tracked detector first reported the appearance: the tag
    /// waits for the next full search (new-tag latency).
    Latency,
    /// The appearance lasts 1-2 frames in full search.
    Brief,
    /// Anything else (after acquisition, or ids seen twice in a frame).
    Other,
}

const MISS_CLASSES: [MissClass; 3] = [MissClass::Latency, MissClass::Brief, MissClass::Other];

impl MissClass {
    fn name(self) -> &'static str {
        match self {
            Self::Latency => "latency",
            Self::Brief => "brief",
            Self::Other => "other",
        }
    }
}

/// One appearance of an id in full search: consecutive frames with it.
#[derive(Default)]
struct Appearance {
    id: u32,
    first: usize,
    len: usize,
}

/// One full-search detection the tracked output missed.
struct MissEvent {
    frame: usize,
    appearance: usize,
    regime: usize,
    /// The tracked detector had already reported this appearance.
    acquired: bool,
    /// The id has more than one full-search instance on this frame.
    duplicate_id: bool,
    centre: [f32; 2],
    side: f32,
}

/// A reference tag the tracked output missed.
struct RefMiss {
    regime: usize,
    /// The missed full-search detection on the tag (`misses` index), or
    /// `None` when full search missed the tag too.
    full_miss: Option<usize>,
}

/// Flicker of one tracked detector's output: ids reported on frames t-1 and
/// t+1 and missing on frame t, a full-search frame.
#[derive(Default)]
struct Flicker {
    older: Vec<u32>,
    prev: Vec<u32>,
    prev_full: bool,
}

impl Flicker {
    /// Observes frame t+1 with output ids `ids` (sorted, unique); returns the
    /// flickers of the frame before it.
    fn observe(&mut self, ids: &[u32], full: bool) -> usize {
        let count = if self.prev_full {
            self.older
                .iter()
                .filter(|id| ids.binary_search(id).is_ok() && self.prev.binary_search(id).is_err())
                .count()
        } else {
            0
        };
        self.older.clone_from(&self.prev);
        self.prev.clear();
        self.prev.extend_from_slice(ids);
        self.prev_full = full;
        count
    }
}

/// Where a dumped detection was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    FullSearch,
    TrackedWindow,
    /// A widened recovery window, or the offset-7 retry of a missed track's
    /// window: the detections the recovery pass appended.
    RecoveryWindow,
    /// The full-frame window pass over the window-only tracks.
    WindowOnlyWindow,
    /// A tracked-pass window of a track missed on earlier frames.
    DormantWindow,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Self::FullSearch => "full_search",
            Self::TrackedWindow => "tracked_window",
            Self::RecoveryWindow => "recovery_window",
            Self::WindowOnlyWindow => "window_only_window",
            Self::DormantWindow => "dormant_window",
        }
    }
}

/// What a dump row is.
#[derive(Clone, Copy, Debug)]
enum DumpKind {
    /// One per frame and mode: the frame's full-search flag and reason.
    Frame,
    /// A detection of the mode and whether it matches a reference tag.
    Detection(Source, Option<bool>),
    /// A reference tag the mode missed: `None` when full search misses it
    /// too, else the `misses` index of the missed full-search detection on
    /// it (`usize::MAX` when none was linked).
    ReferenceMiss(Option<usize>),
}

/// One `--dump-detections` row.
#[derive(Clone, Copy, Debug)]
struct DumpRow {
    frame: usize,
    full: Option<&'static str>,
    kind: DumpKind,
    id: u32,
    corners: Corners,
}

impl DumpRow {
    fn frame(frame: usize, full: Option<&'static str>) -> Self {
        Self {
            frame,
            full,
            kind: DumpKind::Frame,
            id: 0,
            corners: [[0.0; 2]; 4],
        }
    }
}

fn write_dump_row(
    out: &mut impl Write,
    mode: &str,
    row: &DumpRow,
    miss_class: &str,
) -> BoxResult<()> {
    write!(
        out,
        "{},{mode},{},{},",
        row.frame,
        u8::from(row.full.is_some()),
        row.full.unwrap_or("")
    )?;
    let (kind, source, in_reference) = match row.kind {
        DumpKind::Frame => {
            writeln!(out, "frame,,,,,,,,,,,,")?;
            return Ok(());
        }
        DumpKind::Detection(source, matched) => (
            "detection",
            source.name(),
            matched.map_or("", |m| if m { "1" } else { "0" }),
        ),
        DumpKind::ReferenceMiss(_) => ("reference_miss", "", ""),
    };
    write!(
        out,
        "{kind},{},{source},{miss_class},{in_reference}",
        row.id
    )?;
    for [x, y] in row.corners {
        write!(out, ",{x:.2},{y:.2}")?;
    }
    writeln!(out)?;
    Ok(())
}

/// Whether a detection with integer quad `quad` matches one of `tags`.
fn in_reference(tags: Option<&[ReferenceTag]>, id: u32, quad: &Corners) -> Option<bool> {
    tags.map(|tags| tags.iter().any(|tag| tag.id == id && tag.near(quad)))
}

/// Per-id presence bookkeeping of one tracked detector.
#[derive(Default)]
struct TagState {
    /// Full search reported the id on the previous frame.
    present: bool,
    /// The tracked detector has reported the current appearance.
    acquired: bool,
    appeared: usize,
    appeared_regime: usize,
    run: usize,
    /// Index of the current appearance in `Tracked::appearances`.
    appearance: usize,
}

#[derive(Default)]
struct TagStats {
    misses: usize,
    longest_run: usize,
    appearances: usize,
    full_frames: usize,
}

/// One tracked detector and its scores.
struct Tracked {
    every: u32,
    detector: TrackedTagDetector,
    out: TrackedTagOutput,
    states: BTreeMap<u32, TagState>,
    stats: BTreeMap<u32, TagStats>,
    latencies: Vec<usize>,
    /// Appearances that vanished before the tracked detector reported them:
    /// (frames present).
    unacquired: Vec<usize>,
    extra: usize,
    matched: usize,
    refined_error: Vec<f64>,
    decoded_error: Vec<f64>,
    exact: usize,
    tracked_ms: Vec<f64>,
    /// Tracked frames that ran a recovery pass.
    research_ms: Vec<f64>,
    full_ms: Vec<f64>,
    all_ms: Vec<f64>,
    reasons: BTreeMap<FullSearchReason, usize>,
    escalated: usize,
    recovery_passes: usize,
    recovery_rois: usize,
    recovered: usize,
    unreadable: usize,
    left_frame: usize,
    rois: usize,
    tracked_pixels: u64,
    tracked_frames: usize,
    overflow: usize,
    changes: Vec<f64>,
    regimes: [RegimeStats; 4],
    appearances: Vec<Appearance>,
    misses: Vec<MissEvent>,
    /// Reference tags found, per regime, and the tags missed.
    reference_found: [usize; 4],
    reference_tags: [usize; 4],
    reference_misses: Vec<RefMiss>,
    /// This frame's missed full-search detections: (id, centre, `misses`
    /// index).
    frame_misses: Vec<(u32, [f32; 2], usize)>,
    flicker: Flicker,
    flickers: usize,
    /// `--dump-detections` rows, and the tracks (key, missed) before the
    /// current frame.
    dump: Vec<DumpRow>,
    tracks_before: Vec<(u64, u32)>,
    /// Full-search frames that ran the window pass; its windows and added
    /// detections.
    window_frames: usize,
    window_rois: usize,
    window_added: usize,
    /// Check (i): tracked detections that match no full-search detection at
    /// the mask offset or at the window offset, exactly.
    invalid: usize,
    /// Check (ii): full-search detections of an acquired tag that tracked
    /// frames miss although the full search at the window offset finds them.
    lost: usize,
    /// Full-search detections of an acquired tag that tracked frames miss
    /// and the full search at the window offset misses too.
    lost_inherent: usize,
    /// Tracked detections that match no reference tag.
    reference_unmatched: usize,
    /// Misses of acquired tags on tracked frames, unclassified (no
    /// --track-check: the window-offset full search was not run).
    unclassified: usize,
}

pub(crate) struct TrackBench {
    tracked: Vec<Tracked>,
    log: Option<BufWriter<fs::File>>,
    check: bool,
    level_pixels: u64,
    frame_size: (f32, f32),
    misses_path: Option<PathBuf>,
    regime_px: (f32, f32),
    /// The previous frame's full-search detections.
    previous: Vec<Detection>,
    /// Per regime: frames and the reference pipeline's cost (ms).
    reference_ms: [Vec<f64>; 4],
    /// Fastest tag motion of each frame with a pair, px/frame.
    speeds: Vec<f64>,
    /// Full search at the window offset, run with `--track-check` for
    /// check (i).
    window_pipeline: Option<Pipeline>,
    /// The coarse pass's reference for check (i): every coarse detection of
    /// the frame (`TrackedTagDetector::coarse_detections_into`).
    coarse_reference: Option<(TrackedTagDetector, TrackedTagOutput)>,
    /// `--still`: each frame through `apply_still_into`.
    still: bool,
    dump_path: Option<PathBuf>,
    /// Full search's `--dump-detections` rows.
    full_dump: Vec<DumpRow>,
}

impl TrackBench {
    pub(crate) fn new(args: &Args) -> BoxResult<Self> {
        let track = &args.track;
        if args.route != super::Route::Runs
            || args.corners != super::CornerMode::Subpixel
            || args.predecode != super::Predecode::None
        {
            return Err(
                "--track runs the default chain: --route runs, --corners subpixel, --predecode none"
                    .into(),
            );
        }
        let tracked = track
            .full_every
            .iter()
            .map(|&every| {
                let mut config = track.config;
                config.tracking.full_search_every = every;
                Tracked {
                    every,
                    detector: TrackedTagDetector::new(stages(args), config),
                    out: TrackedTagOutput::default(),
                    states: BTreeMap::new(),
                    stats: BTreeMap::new(),
                    latencies: Vec::new(),
                    unacquired: Vec::new(),
                    extra: 0,
                    matched: 0,
                    refined_error: Vec::new(),
                    decoded_error: Vec::new(),
                    exact: 0,
                    tracked_ms: Vec::new(),
                    research_ms: Vec::new(),
                    full_ms: Vec::new(),
                    all_ms: Vec::new(),
                    reasons: BTreeMap::new(),
                    escalated: 0,
                    recovery_passes: 0,
                    recovery_rois: 0,
                    recovered: 0,
                    unreadable: 0,
                    left_frame: 0,
                    rois: 0,
                    tracked_pixels: 0,
                    tracked_frames: 0,
                    overflow: 0,
                    changes: Vec::new(),
                    regimes: Default::default(),
                    appearances: Vec::new(),
                    misses: Vec::new(),
                    reference_found: [0; 4],
                    reference_tags: [0; 4],
                    reference_misses: Vec::new(),
                    frame_misses: Vec::new(),
                    dump: Vec::new(),
                    tracks_before: Vec::new(),
                    flicker: Flicker::default(),
                    flickers: 0,
                    window_frames: 0,
                    window_rois: 0,
                    window_added: 0,
                    invalid: 0,
                    lost: 0,
                    lost_inherent: 0,
                    reference_unmatched: 0,
                    unclassified: 0,
                }
            })
            .collect();
        let window_pipeline = if track.check {
            let mut window_args = args.clone();
            window_args.mask.adaptive.offset = track.config.window_threshold_offset;
            Some(Pipeline::new(&window_args))
        } else {
            None
        };
        let coarse_reference =
            (track.check && (track.config.coarse_pass || track.config.fine_pass)).then(|| {
                (
                    TrackedTagDetector::new(stages(args), track.config),
                    TrackedTagOutput::default(),
                )
            });
        let mut log = match &track.log {
            Some(path) => Some(BufWriter::new(fs::File::create(path)?)),
            None => None,
        };
        if let Some(out) = log.as_mut() {
            writeln!(
                out,
                "frame,every,full,reason,rois,level_pixels,change,ms,detections,full_detections,matched,extra,missed,tracks,tracked_pass,recovery_rois,recovered,coarse_pixels,coarse_added,fine_pixels,fine_band,fine_added,unreadable,candidate_quads"
            )?;
        }
        Ok(Self {
            tracked,
            log,
            check: track.check,
            level_pixels: 0,
            frame_size: (args.width as f32, args.height as f32),
            misses_path: track.misses_out.clone(),
            regime_px: track.regime_px,
            previous: Vec::new(),
            reference_ms: Default::default(),
            speeds: Vec::new(),
            window_pipeline,
            coarse_reference,
            still: track.still,
            dump_path: track.dump.clone(),
            full_dump: Vec::new(),
        })
    }

    /// Starts a pass over the video: every detector forgets its tracks.
    pub(crate) fn start_run(&mut self) {
        for tracked in &mut self.tracked {
            tracked.detector.reset();
            tracked.states.clear();
            tracked.flicker = Flicker::default();
        }
        self.previous.clear();
    }

    /// The motion regime of a frame whose full-search output is `full`.
    fn regime(&mut self, full: &[Detection], score: bool) -> Regime {
        let mut fastest: Option<f32> = None;
        for f in full {
            let gate = 2.0 * mean_side(&f.refined);
            let previous = self
                .previous
                .iter()
                .filter(|p| p.id == f.id)
                .map(|p| (p, distance(centre(&p.refined), centre(&f.refined))))
                .filter(|(_, d)| *d <= gate)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((p, _)) = previous {
                let speed = max_corner_error(&p.refined, &f.refined) as f32;
                fastest = Some(fastest.map_or(speed, |s| s.max(speed)));
            }
        }
        self.previous.clear();
        self.previous.extend_from_slice(full);
        match fastest {
            None => Regime::NoPair,
            Some(speed) => {
                if score {
                    self.speeds.push(f64::from(speed));
                }
                if speed < self.regime_px.0 {
                    Regime::Slow
                } else if speed < self.regime_px.1 {
                    Regime::Medium
                } else {
                    Regime::Fast
                }
            }
        }
    }

    /// Runs every tracked detector on `frame` and, on the first run, scores
    /// it against `pipeline`'s full-search output of the same frame.
    pub(crate) fn frame(
        &mut self,
        index: usize,
        frame: &super::VideoFrame,
        level: u8,
        pipeline: &Pipeline,
        reference_ms: f64,
        tags: Option<&[ReferenceTag]>,
        score: bool,
    ) -> BoxResult<()> {
        let level = frame.level(level).ok_or("frame has no pyramid level")?;
        let resolution = level.format().resolution;
        self.level_pixels = u64::from(resolution.width.get()) * u64::from(resolution.height.get());
        let full = full_detections(pipeline);
        let regime = self.regime(&full, score);
        let r = regime as usize;
        self.reference_ms[r].push(reference_ms);
        // Full search at the window offset, for check (i).
        let window_full = match self.window_pipeline.as_mut() {
            Some(window) if score => {
                window.mask(frame)?;
                window.quads(frame)?;
                window.decode(&frame.full)?;
                window.validate(&frame.full)?;
                window.refine(&frame.full)?;
                Some(full_detections(window))
            }
            _ => None,
        };
        // The coarse pass's and the full-resolution searches' detections on
        // this frame, for check (i).
        let coarse_full = match self.coarse_reference.as_mut() {
            Some((detector, out)) if score => {
                detector.coarse_detections_into(
                    TrackedTagArgs {
                        frame: (&frame.full).into(),
                        level: level.into(),
                    },
                    out,
                )?;
                let mut found = detections_of(out);
                detector.fine_detections_into(
                    TrackedTagArgs {
                        frame: (&frame.full).into(),
                        level: level.into(),
                    },
                    out,
                )?;
                found.extend(detections_of(out));
                found
            }
            _ => Vec::new(),
        };
        let window_full = window_full.map(|mut window| {
            window.extend(coarse_full);
            window
        });
        let dump = score && self.dump_path.is_some();
        if dump {
            self.dump_full(index, pipeline, &full, tags);
        }
        for tracked in &mut self.tracked {
            if dump {
                tracked.tracks_before.clear();
                tracked.tracks_before.extend(
                    tracked
                        .detector
                        .tracker()
                        .tracks()
                        .iter()
                        .map(|t| (t.key, t.missed)),
                );
            }
            let start = Instant::now();
            let args = TrackedTagArgs {
                frame: (&frame.full).into(),
                level: level.into(),
            };
            let report = if self.still {
                tracked.detector.apply_still_into(args, &mut tracked.out)?
            } else {
                tracked.detector.apply_into(args, &mut tracked.out)?
            };
            let ms = start.elapsed().as_secs_f64() * 1e3;
            tracked.all_ms.push(ms);
            tracked.regimes[r].all_ms.push(ms);
            let research = report.recovery_pass && report.plan.full_search.is_none();
            match report.plan.full_search {
                None if research => tracked.regimes[r].research_ms.push(ms),
                None => tracked.regimes[r].tracked_ms.push(ms),
                Some(_) => tracked.regimes[r].full_ms.push(ms),
            }
            tracked.recovery_passes += usize::from(report.recovery_pass);
            tracked.recovery_rois += report.recovery_rois;
            tracked.recovered += report.recovered;
            tracked.unreadable += report.unreadable;
            tracked.left_frame += report.update.left_frame;
            match report.plan.full_search {
                None => {
                    if research {
                        tracked.research_ms.push(ms);
                    } else {
                        tracked.tracked_ms.push(ms);
                    }
                    tracked.tracked_frames += 1;
                    tracked.rois += report.rois;
                    tracked.tracked_pixels += report.level_pixels;
                }
                Some(reason) => {
                    tracked.full_ms.push(ms);
                    *tracked.reasons.entry(reason).or_default() += 1;
                    tracked.escalated += usize::from(report.tracked_pass);
                }
            }
            tracked.overflow += report.update.overflow;
            if report.full_window_pass {
                tracked.window_frames += 1;
                tracked.window_rois += report.full_window_rois;
                tracked.window_added += report.full_window_added;
            }
            let mut ids: Vec<u32> = tracked
                .out
                .validated
                .kept
                .items
                .iter()
                .map(|d| d.id)
                .collect();
            ids.sort_unstable();
            ids.dedup();
            tracked.flickers += tracked
                .flicker
                .observe(&ids, report.plan.full_search.is_some());
            if let Some(change) = report.change {
                tracked.changes.push(f64::from(change));
            }
            if !score {
                continue;
            }
            tracked.regimes[r].frames += 1;
            tracked.regimes[r].tracked_frames += usize::from(report.plan.full_search.is_none());
            if let Some(window_full) = window_full.as_deref() {
                tracked.score_exact(&full, window_full);
            }
            let (matched, extra, missed) = tracked.score(
                index,
                &full,
                r,
                report.plan.full_search.is_none(),
                window_full.as_deref(),
            );
            if dump {
                tracked.dump_detections(index, &report, tags);
            }
            if let Some(tags) = tags {
                let reason = dump.then(|| report.plan.full_search.map(FullSearchReason::name));
                tracked.score_reference(index, tags, pipeline, r, reason);
            }
            if let Some(out) = self.log.as_mut() {
                writeln!(
                    out,
                    "{index},{},{},{},{},{},{},{ms:.4},{},{},{matched},{extra},{missed},{},{},{},{},{},{},{},{},{},{},{}",
                    tracked.every,
                    u8::from(report.plan.full_search.is_some()),
                    report.plan.full_search.map_or("", FullSearchReason::name),
                    report.rois,
                    report.level_pixels,
                    report.change.map_or(String::new(), |c| format!("{c:.2}")),
                    tracked.out.validated.kept.items.len(),
                    full.len(),
                    report.tracks,
                    u8::from(report.tracked_pass),
                    report.recovery_rois,
                    report.recovered,
                    report.coarse_pixels,
                    report.coarse_added,
                    report.fine_pixels,
                    report.fine_band.map_or(-1, |b| b as i64),
                    report.fine_added,
                    report.unreadable,
                    report.candidate_quads,
                )?;
            }
        }
        Ok(())
    }

    /// Prints the report; with `--track-check`, errors when a criterion
    /// fails.
    pub(crate) fn finish(mut self, frames: usize) -> BoxResult<Vec<serde_json::Value>> {
        let mut summaries = Vec::new();
        if let Some(out) = self.log.as_mut() {
            out.flush()?;
        }
        let mut failures = Vec::new();
        print_speeds(&mut self.speeds, self.regime_px, &mut self.reference_ms);
        let mut misses_out = match &self.misses_path {
            Some(path) => {
                let mut out = BufWriter::new(fs::File::create(path)?);
                writeln!(
                    out,
                    "every,frame,id,class,regime,cx,cy,side,edge_distance,appearance_first,appearance_len"
                )?;
                Some(out)
            }
            None => None,
        };
        if let Some(path) = &self.dump_path {
            self.write_dump(path)?;
        }
        for tracked in &mut self.tracked {
            tracked.print(frames, self.level_pixels);
            summaries.push(tracked.summary(frames));
            tracked.print_breakdown(self.frame_size, misses_out.as_mut())?;
            let every = tracked.every as usize;
            let worst_latency = tracked.latencies.iter().copied().max().unwrap_or(0);
            if tracked.invalid > 0 {
                failures.push(format!(
                    "N={every}: {} tracked detections not exact on their frame",
                    tracked.invalid
                ));
            }
            if tracked.lost + tracked.lost_inherent > 0 {
                failures.push(format!(
                    "N={every}: {} full-search detections of tracked tags lost on tracked frames ({} the window offset's full search finds too)",
                    tracked.lost + tracked.lost_inherent, tracked.lost
                ));
            }
            if worst_latency >= every.max(1) {
                failures.push(format!(
                    "N={every}: a new-tag latency of {worst_latency} frames"
                ));
            }
        }
        if failures.is_empty() {
            println!("track_check ok");
            return Ok(summaries);
        }
        println!("track_check FAILED: {}", failures.join("; "));
        if self.check {
            return Err(failures.join("; ").into());
        }
        Ok(summaries)
    }
}

impl TrackBench {
    /// Full search's dump rows of one frame: its detections and the
    /// reference tags it missed.
    fn dump_full(
        &mut self,
        index: usize,
        pipeline: &Pipeline,
        full: &[Detection],
        tags: Option<&[ReferenceTag]>,
    ) {
        const REASON: Option<&str> = Some("every_frame");
        let kept = &pipeline.validated.kept.items;
        self.full_dump.push(DumpRow::frame(index, REASON));
        for (detection, f) in kept.iter().zip(full) {
            let quad = super::corners_f32(&detection.quad);
            self.full_dump.push(DumpRow {
                frame: index,
                full: REASON,
                kind: DumpKind::Detection(
                    Source::FullSearch,
                    in_reference(tags, detection.id, &quad),
                ),
                id: detection.id,
                corners: f.refined,
            });
        }
        for tag in tags.unwrap_or(&[]) {
            let found = kept
                .iter()
                .any(|d| d.id == tag.id && tag.near(&super::corners_f32(&d.quad)));
            if !found {
                self.full_dump.push(DumpRow {
                    frame: index,
                    full: REASON,
                    kind: DumpKind::ReferenceMiss(None),
                    id: tag.id,
                    corners: tag.corners,
                });
            }
        }
    }

    fn write_dump(&self, path: &PathBuf) -> BoxResult<()> {
        let mut out = BufWriter::new(fs::File::create(path)?);
        writeln!(
            out,
            "frame,mode,full_search,reason,kind,id,source,miss_class,in_reference,x0,y0,x1,y1,x2,y2,x3,y3"
        )?;
        for row in &self.full_dump {
            let class = match row.kind {
                DumpKind::ReferenceMiss(_) => "detection",
                DumpKind::Frame | DumpKind::Detection(..) => "",
            };
            write_dump_row(&mut out, "full", row, class)?;
        }
        for tracked in &self.tracked {
            let mode = format!("every_{}", tracked.every);
            for row in &tracked.dump {
                let class = match row.kind {
                    DumpKind::Frame | DumpKind::Detection(..) => "",
                    DumpKind::ReferenceMiss(None) => "detection",
                    DumpKind::ReferenceMiss(Some(k)) => tracked
                        .misses
                        .get(k)
                        .map_or("other", |event| tracked.miss_class(event).name()),
                };
                write_dump_row(&mut out, &mode, row, class)?;
            }
        }
        out.flush()?;
        Ok(())
    }
}

impl Tracked {
    /// This frame's dump rows of the tracked output. A full-search frame's
    /// detections are full search's, then the window-only pass's (appended
    /// after `report.full_detections`). On a tracked frame the recovery pass
    /// (which is also the offset-7 retry) appends its `report.recovered`
    /// detections last; a tracked-pass detection whose track was missed
    /// before this frame is from a dormant window.
    fn dump_detections(
        &mut self,
        index: usize,
        report: &TrackedFrameReport,
        tags: Option<&[ReferenceTag]>,
    ) {
        let reason = report.plan.full_search.map(FullSearchReason::name);
        self.dump.push(DumpRow::frame(index, reason));
        let out = &self.out;
        let kept = &out.validated.kept.items;
        let full_frame = report.plan.full_search.is_some();
        let recovered_from = kept.len().saturating_sub(report.recovered);
        let tracks = self.detector.tracker().tracks();
        for (k, detection) in kept.iter().enumerate() {
            let refined = out.refined.items[k].corners;
            let source = if full_frame {
                if k < report.full_detections {
                    Source::FullSearch
                } else {
                    Source::WindowOnlyWindow
                }
            } else if k >= recovered_from {
                Source::RecoveryWindow
            } else {
                let dormant = tracks
                    .iter()
                    .find(|t| {
                        t.id == detection.id
                            && t.last_seen == report.plan.frame
                            && t.corners == refined
                    })
                    .and_then(|t| self.tracks_before.iter().find(|(key, _)| *key == t.key))
                    .is_some_and(|(_, missed)| *missed > 0);
                if dormant {
                    Source::DormantWindow
                } else {
                    Source::TrackedWindow
                }
            };
            let quad = super::corners_f32(&detection.quad);
            self.dump.push(DumpRow {
                frame: index,
                full: reason,
                kind: DumpKind::Detection(source, in_reference(tags, detection.id, &quad)),
                id: detection.id,
                corners: refined.map(|p| [p.x, p.y]),
            });
        }
    }
}

/// The stages of the default staged chain, as `Pipeline` builds them.
fn stages(args: &Args) -> TrackedTagStages {
    let dict = dictionary(args.dict);
    TrackedTagStages {
        mask: args.mask,
        quads: args.quads,
        decoder: QuadDetectionDecoder::new_with_policy(
            dict,
            args.max_correction.unwrap_or(dict.max_correction_bits),
            args.policy,
        )
        .with_weak_decode_refine(args.weak_refine),
        validator: MarkerValidator::new(dict, args.validation),
        refiner: CornerRefiner::default(),
        edge_offset: args.edge_offset,
    }
}

/// One detection: id, refined corners, decoded corners.
#[derive(Clone, Copy)]
struct Detection {
    id: u32,
    refined: Corners,
    decoded: Corners,
}

fn full_detections(pipeline: &Pipeline) -> Vec<Detection> {
    pipeline
        .validated
        .kept
        .items
        .iter()
        .enumerate()
        .map(|(k, detection)| {
            let decoded = pipeline
                .kept_corners(k)
                .unwrap_or_else(|| super::corners_f32(&detection.quad));
            Detection {
                id: detection.id,
                refined: pipeline
                    .refined
                    .items
                    .get(k)
                    .map_or(decoded, |r| r.corners.map(|p| [p.x, p.y])),
                decoded,
            }
        })
        .collect()
}

/// The kept detections of a tracked output, with their corners.
fn detections_of(out: &TrackedTagOutput) -> Vec<Detection> {
    out.validated
        .kept
        .items
        .iter()
        .enumerate()
        .map(|(k, detection)| Detection {
            id: detection.id,
            refined: out.refined.items[k].corners.map(|p| [p.x, p.y]),
            decoded: out.corners.items[k].corners.map(|p| [p.x, p.y]),
        })
        .collect()
}

fn max_corner_error(a: &Corners, b: &Corners) -> f64 {
    a.iter()
        .zip(b)
        .map(|(p, q)| f64::from(distance(*p, *q)))
        .fold(0.0, f64::max)
}

impl Tracked {
    /// Scores this frame's tracked output against `full`; returns
    /// (matched, extra, missed).
    /// Check (i) on this frame: every tracked detection is an exact
    /// detection of full search at the mask offset or at the window offset.
    fn score_exact(&mut self, full: &[Detection], window_full: &[Detection]) {
        for detection in detections_of(&self.out) {
            let exact = full.iter().chain(window_full).any(|f| {
                f.id == detection.id && max_corner_error(&f.refined, &detection.refined) <= 1e-4
            });
            if !exact {
                self.invalid += 1;
            }
        }
    }

    /// Scores this frame's tracked output against `full`; returns
    /// (matched, extra, missed). `tracked_frame`: the frame was tracked
    /// (windows only), so its misses of acquired tags count as lost.
    fn score(
        &mut self,
        index: usize,
        full: &[Detection],
        r: usize,
        tracked_frame: bool,
        window: Option<&[Detection]>,
    ) -> (usize, usize, usize) {
        let tracked = detections_of(&self.out);
        let mut used = vec![false; tracked.len()];
        // Per id: whether every full-search instance was found.
        let mut found_ids: BTreeMap<u32, bool> = BTreeMap::new();
        let mut instances: BTreeMap<u32, usize> = BTreeMap::new();
        for f in full {
            *instances.entry(f.id).or_default() += 1;
        }
        // Open the appearances of ids new on this frame first, so misses
        // can point at them.
        for &id in instances.keys() {
            let state = self.states.entry(id).or_default();
            if !state.present {
                state.appearance = self.appearances.len();
                self.appearances.push(Appearance {
                    id,
                    first: index,
                    len: 0,
                });
            }
            self.appearances[state.appearance].len += 1;
        }
        self.frame_misses.clear();
        let mut matched = 0;
        let mut missed = 0;
        for f in full {
            let gate = 0.5 * mean_side(&f.refined);
            let hit = tracked
                .iter()
                .enumerate()
                .filter(|(k, t)| !used[*k] && t.id == f.id)
                .map(|(k, t)| (k, distance(centre(&t.refined), centre(&f.refined))))
                .filter(|(_, d)| *d <= gate)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let found = found_ids.entry(f.id).or_insert(true);
            match hit {
                Some((k, _)) => {
                    used[k] = true;
                    matched += 1;
                    let refined = max_corner_error(&tracked[k].refined, &f.refined);
                    self.refined_error.push(refined);
                    self.regimes[r].refined_error.push(refined);
                    self.decoded_error
                        .push(max_corner_error(&tracked[k].decoded, &f.decoded));
                    self.exact += usize::from(refined == 0.0);
                }
                None => {
                    *found = false;
                    missed += 1;
                    let state = &self.states[&f.id];
                    if tracked_frame && state.present && state.acquired {
                        // Lost to tracking when the window offset's full search
                        // finds the tag too (without check: every such miss).
                        let found_at_window = window.is_none_or(|window| {
                            window.iter().any(|w| {
                                w.id == f.id
                                    && distance(centre(&w.refined), centre(&f.refined)) <= gate
                            })
                        });
                        match window {
                            // Without --track-check the window search is not
                            // run: the miss is not classified.
                            None => self.unclassified += 1,
                            Some(_) if found_at_window => self.lost += 1,
                            Some(_) => self.lost_inherent += 1,
                        }
                    }
                    self.frame_misses
                        .push((f.id, centre(&f.refined), self.misses.len()));
                    self.misses.push(MissEvent {
                        frame: index,
                        appearance: state.appearance,
                        regime: r,
                        acquired: state.present && state.acquired,
                        duplicate_id: instances[&f.id] > 1,
                        centre: centre(&f.refined),
                        side: mean_side(&f.refined),
                    });
                }
            }
        }
        let extra = used.iter().filter(|u| !**u).count();
        self.extra += extra;
        self.matched += matched;
        self.regimes[r].extra += extra;
        self.regimes[r].matched += matched;
        // Presence and latency per id.
        for (&id, &found) in &found_ids {
            let state = self.states.entry(id).or_default();
            let stats = self.stats.entry(id).or_default();
            stats.full_frames += 1;
            if !state.present {
                state.present = true;
                state.acquired = false;
                state.appeared = index;
                state.appeared_regime = r;
                state.run = 0;
                stats.appearances += 1;
            }
            if found {
                if !state.acquired {
                    state.acquired = true;
                    self.latencies.push(index - state.appeared);
                    self.regimes[state.appeared_regime]
                        .latencies
                        .push(index - state.appeared);
                }
                state.run = 0;
            } else if state.acquired {
                state.run += 1;
                stats.misses += 1;
                stats.longest_run = stats.longest_run.max(state.run);
                self.regimes[r].misses += 1;
                self.regimes[r].longest_run = self.regimes[r].longest_run.max(state.run);
            }
        }
        for (id, state) in &mut self.states {
            if state.present && !found_ids.contains_key(id) {
                if !state.acquired {
                    self.unacquired.push(index - state.appeared);
                }
                state.present = false;
            }
        }
        (matched, extra, missed)
    }

    /// Scores this frame's tracked output against the reference tags, as
    /// the full-search scorer does (same id, centre within
    /// `MATCH_RADIUS_RATE` of the tag's side, on the integer quads), and
    /// links each missed tag to the missed full-search detection on it.
    /// With `dump` (the frame's full-search reason), the missed tags join
    /// the dump.
    fn score_reference(
        &mut self,
        index: usize,
        tags: &[ReferenceTag],
        pipeline: &Pipeline,
        r: usize,
        dump: Option<Option<&'static str>>,
    ) {
        for d in &self.out.validated.kept.items {
            let corners = super::corners_f32(&d.quad);
            if !tags.iter().any(|tag| tag.id == d.id && tag.near(&corners)) {
                self.reference_unmatched += 1;
            }
        }
        for tag in tags {
            self.reference_tags[r] += 1;
            let tracked = self
                .out
                .validated
                .kept
                .items
                .iter()
                .any(|d| d.id == tag.id && tag.near(&super::corners_f32(&d.quad)));
            if tracked {
                self.reference_found[r] += 1;
                continue;
            }
            let full = pipeline
                .validated
                .kept
                .items
                .iter()
                .any(|d| d.id == tag.id && tag.near(&super::corners_f32(&d.quad)));
            let full_miss = full
                .then(|| {
                    self.frame_misses
                        .iter()
                        .filter(|(id, _, _)| *id == tag.id)
                        .min_by(|a, b| {
                            distance(a.1, tag.centre).total_cmp(&distance(b.1, tag.centre))
                        })
                        .map(|(_, _, k)| *k)
                })
                .flatten();
            let full_miss = if full {
                full_miss.or(Some(usize::MAX))
            } else {
                None
            };
            self.reference_misses.push(RefMiss {
                regime: r,
                full_miss,
            });
            if let Some(reason) = dump {
                self.dump.push(DumpRow {
                    frame: index,
                    full: reason,
                    kind: DumpKind::ReferenceMiss(full_miss),
                    id: tag.id,
                    corners: tag.corners,
                });
            }
        }
    }

    fn miss_class(&self, miss: &MissEvent) -> MissClass {
        if miss.duplicate_id || miss.acquired {
            MissClass::Other
        } else if self.appearances[miss.appearance].len <= 2 {
            MissClass::Brief
        } else {
            MissClass::Latency
        }
    }

    /// The miss breakdown against full search and against the reference,
    /// per regime; `out` gets one row per missed full-search detection.
    fn print_breakdown(
        &self,
        frame_size: (f32, f32),
        mut out: Option<&mut BufWriter<fs::File>>,
    ) -> BoxResult<()> {
        let mut by: BTreeMap<(MissClass, usize), usize> = BTreeMap::new();
        let mut examples = Vec::new();
        for miss in &self.misses {
            let class = self.miss_class(miss);
            *by.entry((class, miss.regime)).or_default() += 1;
            let appearance = &self.appearances[miss.appearance];
            if class == MissClass::Other && examples.len() < 8 {
                examples.push(format!(
                    "frame {} id {} (appearance from {} for {} frames{}{})",
                    miss.frame,
                    appearance.id,
                    appearance.first,
                    appearance.len,
                    if miss.acquired {
                        ", after acquisition"
                    } else {
                        ""
                    },
                    if miss.duplicate_id { ", id twice" } else { "" }
                ));
            }
            if let Some(out) = out.as_deref_mut() {
                let [x, y] = miss.centre;
                let edge = x.min(y).min(frame_size.0 - x).min(frame_size.1 - y);
                writeln!(
                    out,
                    "{},{},{},{},{},{x:.1},{y:.1},{:.1},{edge:.1},{},{}",
                    self.every,
                    miss.frame,
                    appearance.id,
                    class.name(),
                    REGIMES[miss.regime].name(),
                    miss.side,
                    appearance.first,
                    appearance.len
                )?;
            }
        }
        let row = |by: &BTreeMap<(MissClass, usize), usize>, class: MissClass| {
            let per: Vec<String> = REGIMES
                .iter()
                .enumerate()
                .map(|(r, regime)| {
                    format!(
                        "{} {}",
                        regime.name(),
                        by.get(&(class, r)).copied().unwrap_or(0)
                    )
                })
                .collect();
            let total: usize = (0..4)
                .map(|r| by.get(&(class, r)).copied().unwrap_or(0))
                .sum();
            format!("{} {total} ({})", class.name(), per.join(", "))
        };
        println!(
            "track full_search_misses {}: {}",
            self.misses.len(),
            MISS_CLASSES
                .iter()
                .map(|class| row(&by, *class))
                .collect::<Vec<_>>()
                .join("; ")
        );
        if !examples.is_empty() {
            println!("track other_miss_examples: {}", examples.join("; "));
        }
        let tags: usize = self.reference_tags.iter().sum();
        if tags == 0 {
            return Ok(());
        }
        let found: usize = self.reference_found.iter().sum();
        let per: Vec<String> = REGIMES
            .iter()
            .enumerate()
            .map(|(r, regime)| {
                format!(
                    "{} {}/{}",
                    regime.name(),
                    self.reference_found[r],
                    self.reference_tags[r]
                )
            })
            .collect();
        println!(
            "track reference_found {found} of {tags} ({})",
            per.join(", ")
        );
        // Reference misses: detection (full search misses the tag too) or
        // the tracking class of the full-search detection on it.
        let mut ref_by: BTreeMap<(&'static str, usize), usize> = BTreeMap::new();
        for miss in &self.reference_misses {
            let class = match miss.full_miss {
                None => "detection",
                Some(k) => self
                    .misses
                    .get(k)
                    .map_or("other", |event| self.miss_class(event).name()),
            };
            *ref_by.entry((class, miss.regime)).or_default() += 1;
        }
        let classes = ["detection", "latency", "brief", "other"];
        let rows: Vec<String> = classes
            .iter()
            .map(|class| {
                let per: Vec<String> = REGIMES
                    .iter()
                    .enumerate()
                    .map(|(r, regime)| {
                        format!(
                            "{} {}",
                            regime.name(),
                            ref_by.get(&(*class, r)).copied().unwrap_or(0)
                        )
                    })
                    .collect();
                let total: usize = (0..4)
                    .map(|r| ref_by.get(&(*class, r)).copied().unwrap_or(0))
                    .sum();
                format!("{class} {total} ({})", per.join(", "))
            })
            .collect();
        println!(
            "track reference_misses {}: {}",
            self.reference_misses.len(),
            rows.join("; ")
        );
        Ok(())
    }

    /// The `--summary-json` entry; call after `print`, which sorts the
    /// timing vectors.
    fn summary(&self, frames: usize) -> serde_json::Value {
        let timing = |values: &[f64]| super::summary::timing_json(values);
        serde_json::json!({
            "full_every": self.every,
            "frames": frames,
            "tracked_frames": self.tracked_frames,
            "full_frames": self.full_ms.len(),
            "detections": { "matched": self.matched, "extra": self.extra },
            "timing_ms": {
                "all": timing(&self.all_ms),
                "tracked": timing(&self.tracked_ms),
                "research": timing(&self.research_ms),
                "full": timing(&self.full_ms),
            },
        })
    }

    fn print(&mut self, frames: usize, level_pixels: u64) {
        println!("== track N={} ==", self.every);
        let total_misses: usize = self.stats.values().map(|s| s.misses).sum();
        let longest = self
            .stats
            .values()
            .map(|s| s.longest_run)
            .max()
            .unwrap_or(0);
        println!(
            "track frames {frames}  tracked {}  full {}  escalated {}  overflow {}",
            self.tracked_frames,
            self.full_ms.len(),
            self.escalated,
            self.overflow
        );
        println!(
            "track effective_full_search_every {:.2}",
            frames as f64 / self.full_ms.len().max(1) as f64
        );
        println!(
            "track recovery passes {} (windows {})  recovered {}  unreadable {}  ended_leaving_frame {}",
            self.recovery_passes,
            self.recovery_rois,
            self.recovered,
            self.unreadable,
            self.left_frame
        );
        let reasons: Vec<String> = self
            .reasons
            .iter()
            .map(|(reason, count)| format!("{} {count}", reason.name()))
            .collect();
        println!("track full_search_reasons: {}", reasons.join(", "));
        if self.tracked_frames > 0 {
            let pixels = self.tracked_pixels as f64 / self.tracked_frames as f64;
            println!(
                "track windows/tracked_frame {:.2}  level_pixels/tracked_frame {:.0} ({:.1}% of the level)",
                self.rois as f64 / self.tracked_frames as f64,
                pixels,
                100.0 * pixels / level_pixels.max(1) as f64
            );
        }
        println!(
            "track matched {}  extra {}  misses {}  longest_miss_run {}",
            self.matched, self.extra, total_misses, longest
        );
        println!(
            "track check (i) invalid {}  (ii) lost {}  (ii) lost_inherent {}  (iii) extra {}  flickers {}",
            self.invalid, self.lost, self.lost_inherent, self.extra, self.flickers
        );
        println!("track reference_unmatched {}", self.reference_unmatched);
        println!("track lost_unclassified {}", self.unclassified);
        println!(
            "track window_pass full_frames {}  windows {}  added {}",
            self.window_frames, self.window_rois, self.window_added
        );
        let per_tag: Vec<String> = self
            .stats
            .iter()
            .map(|(id, s)| {
                format!(
                    "{id}:{}/{} run {} app {}",
                    s.misses, s.full_frames, s.longest_run, s.appearances
                )
            })
            .collect();
        println!(
            "track misses_per_tag (id:misses/full_frames run longest app appearances): {}",
            per_tag.join("  ")
        );
        self.latencies.sort_unstable();
        let mut histogram: BTreeMap<usize, usize> = BTreeMap::new();
        for latency in &self.latencies {
            *histogram.entry(*latency).or_default() += 1;
        }
        println!(
            "track new_tag_latency frames: n {}  max {}  histogram {:?}",
            self.latencies.len(),
            self.latencies.last().copied().unwrap_or(0),
            histogram
        );
        self.unacquired.sort_unstable();
        println!(
            "track appearances_gone_before_found {} (frames present: {:?})",
            self.unacquired.len(),
            self.unacquired
        );
        print_distribution(
            "track corner_error_refined_px",
            &mut self.refined_error,
            Some(self.exact),
        );
        print_distribution(
            "track corner_error_decoded_px",
            &mut self.decoded_error,
            None,
        );
        print_distribution("track change", &mut self.changes, None);
        self.print_regimes();
        println!("track timing (ms per frame, this machine):");
        for (name, values) in [
            ("tracked", &mut self.tracked_ms),
            ("research", &mut self.research_ms),
            ("full", &mut self.full_ms),
            ("all", &mut self.all_ms),
        ] {
            if values.is_empty() {
                continue;
            }
            values.sort_by(f64::total_cmp);
            println!(
                "  {name:<8} n {:>6} p50 {:.3} p90 {:.3} p99 {:.3} max {:.3} mean {:.3}",
                values.len(),
                percentile(values, 0.5),
                percentile(values, 0.9),
                percentile(values, 0.99),
                values[values.len() - 1],
                values.iter().sum::<f64>() / values.len() as f64
            );
        }
    }
}

fn ms_summary(values: &mut [f64]) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    values.sort_by(f64::total_cmp);
    format!(
        "{:.3}/{:.3} (n {})",
        percentile(values, 0.5),
        percentile(values, 0.99),
        values.len()
    )
}

/// The frames' motion and the reference pipeline's cost per regime.
fn print_speeds(speeds: &mut [f64], thresholds: (f32, f32), reference: &mut [Vec<f64>; 4]) {
    print_distribution("track motion_px_per_frame", speeds, None);
    let classes: Vec<String> = REGIMES
        .iter()
        .zip(reference.iter_mut())
        .map(|(regime, ms)| {
            format!(
                "{} {} frames, full pipeline p50/p99 {}",
                regime.name(),
                ms.len(),
                ms_summary(ms)
            )
        })
        .collect();
    println!(
        "track regimes (slow < {} <= medium < {} <= fast px/frame): {}",
        thresholds.0,
        thresholds.1,
        classes.join("; ")
    );
}

impl Tracked {
    fn print_regimes(&mut self) {
        for (regime, stats) in REGIMES.iter().zip(self.regimes.iter_mut()) {
            stats.latencies.sort_unstable();
            stats.refined_error.sort_by(f64::total_cmp);
            let error = if stats.refined_error.is_empty() {
                "-".to_owned()
            } else {
                format!(
                    "p50 {:.4} p99 {:.4} max {:.4}",
                    percentile(&stats.refined_error, 0.5),
                    percentile(&stats.refined_error, 0.99),
                    stats.refined_error[stats.refined_error.len() - 1]
                )
            };
            println!(
                "track regime {:<7} frames {} (tracked {})  matched {}  extra {}  misses {}  longest_miss_run {}  latency max {} (n {})  corner_error {}  ms p50/p99 tracked {} research {} full {} all {}",
                regime.name(),
                stats.frames,
                stats.tracked_frames,
                stats.matched,
                stats.extra,
                stats.misses,
                stats.longest_run,
                stats.latencies.last().copied().unwrap_or(0),
                stats.latencies.len(),
                error,
                ms_summary(&mut stats.tracked_ms),
                ms_summary(&mut stats.research_ms),
                ms_summary(&mut stats.full_ms),
                ms_summary(&mut stats.all_ms),
            );
        }
    }
}

fn print_distribution(name: &str, values: &mut [f64], exact: Option<usize>) {
    if values.is_empty() {
        println!("{name} n 0");
        return;
    }
    values.sort_by(f64::total_cmp);
    let exact = exact.map_or(String::new(), |exact| format!("  exact {exact}"));
    println!(
        "{name} n {}  p50 {:.4} p90 {:.4} p99 {:.4} max {:.4} mean {:.4}{exact}",
        values.len(),
        percentile(values, 0.5),
        percentile(values, 0.9),
        percentile(values, 0.99),
        values[values.len() - 1],
        values.iter().sum::<f64>() / values.len() as f64
    );
}
