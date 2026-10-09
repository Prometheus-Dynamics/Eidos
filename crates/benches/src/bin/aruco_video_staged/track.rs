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
use eidos_core::FrameLease;
use eidos_detectors::aruco::{
    FullSearchReason, LossSearch, TagTrackerConfig, TrackedTagArgs, TrackedTagConfig,
    TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
};
use eidos_temporal::PredictionMode;

use super::reference::{Corners, centre, distance, mean_side};
use super::{Args, BoxResult, Pipeline, percentile};

/// `--track` options.
#[derive(Clone, Debug)]
pub(crate) struct TrackArgs {
    pub(crate) enabled: bool,
    pub(crate) full_every: Vec<u32>,
    pub(crate) config: TrackedTagConfig,
    pub(crate) log: Option<PathBuf>,
    /// Fail when a criterion fails: a miss run over 1, a latency of N or
    /// more, or an extra detection.
    pub(crate) check: bool,
    /// Motion regime thresholds, px/frame: slow below the first, fast from
    /// the second.
    pub(crate) regime_px: (f32, f32),
}

impl Default for TrackArgs {
    fn default() -> Self {
        Self {
            enabled: false,
            full_every: vec![8],
            config: TrackedTagConfig::DEFAULT,
            log: None,
            check: false,
            regime_px: (5.0, 20.0),
        }
    }
}

pub(crate) const TRACK_USAGE: &str = "[--track] [--full-every N[,N...]] [--roi-margin PX] \
[--roi-margin-side F] [--roi-margin-velocity F] [--max-tracks N] [--max-missed N] \
[--loss-search off|next|same|recover] [--recovery-scale F] [--loss-full-after K] [--end-leaving on|off] [--change-threshold T] [--change-step PX] \
[--prediction velocity|position] [--track-log OUT.csv] [--track-check] [--regime-px SLOW,FAST]";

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
        "--prediction" => {
            tracking.prediction = match value(arg)?.as_str() {
                "velocity" => PredictionMode::ConstantVelocity,
                "position" => PredictionMode::ConstantPosition,
                other => return Err(format!("unknown --prediction {other}").into()),
            }
        }
        "--track-log" => track.log = Some(PathBuf::from(value(arg)?)),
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
}

pub(crate) struct TrackBench {
    tracked: Vec<Tracked>,
    log: Option<BufWriter<fs::File>>,
    check: bool,
    level_pixels: u64,
    regime_px: (f32, f32),
    /// The previous frame's full-search detections.
    previous: Vec<Detection>,
    /// Per regime: frames and the reference pipeline's cost (ms).
    reference_ms: [Vec<f64>; 4],
    /// Fastest tag motion of each frame with a pair, px/frame.
    speeds: Vec<f64>,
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
                }
            })
            .collect();
        let mut log = match &track.log {
            Some(path) => Some(BufWriter::new(fs::File::create(path)?)),
            None => None,
        };
        if let Some(out) = log.as_mut() {
            writeln!(
                out,
                "frame,every,full,reason,rois,level_pixels,change,ms,detections,full_detections,matched,extra,missed,tracks"
            )?;
        }
        Ok(Self {
            tracked,
            log,
            check: track.check,
            level_pixels: 0,
            regime_px: track.regime_px,
            previous: Vec::new(),
            reference_ms: Default::default(),
            speeds: Vec::new(),
        })
    }

    /// Starts a pass over the video: every detector forgets its tracks.
    pub(crate) fn start_run(&mut self) {
        for tracked in &mut self.tracked {
            tracked.detector.reset();
            tracked.states.clear();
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
        frame: &FrameLease,
        level: u8,
        pipeline: &Pipeline,
        reference_ms: f64,
        score: bool,
    ) -> BoxResult<()> {
        let level = frame
            .pyramid_level(level)
            .ok_or("frame has no pyramid level")?;
        let resolution = level.meta().format.resolution;
        self.level_pixels = u64::from(resolution.width.get()) * u64::from(resolution.height.get());
        let full = full_detections(pipeline);
        let regime = self.regime(&full, score);
        let r = regime as usize;
        self.reference_ms[r].push(reference_ms);
        for tracked in &mut self.tracked {
            let start = Instant::now();
            let report = tracked
                .detector
                .apply_into(TrackedTagArgs { frame, level }, &mut tracked.out)?;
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
            if let Some(change) = report.change {
                tracked.changes.push(f64::from(change));
            }
            if !score {
                continue;
            }
            tracked.regimes[r].frames += 1;
            tracked.regimes[r].tracked_frames += usize::from(report.plan.full_search.is_none());
            let (matched, extra, missed) = tracked.score(index, &full, r);
            if let Some(out) = self.log.as_mut() {
                writeln!(
                    out,
                    "{index},{},{},{},{},{},{},{ms:.4},{},{},{matched},{extra},{missed},{}",
                    tracked.every,
                    u8::from(report.plan.full_search.is_some()),
                    report.plan.full_search.map_or("", FullSearchReason::name),
                    report.rois,
                    report.level_pixels,
                    report.change.map_or(String::new(), |c| format!("{c:.2}")),
                    tracked.out.validated.kept.items.len(),
                    full.len(),
                    report.tracks,
                )?;
            }
        }
        Ok(())
    }

    /// Prints the report; with `--track-check`, errors when a criterion
    /// fails.
    pub(crate) fn finish(mut self, frames: usize) -> BoxResult<()> {
        if let Some(out) = self.log.as_mut() {
            out.flush()?;
        }
        let mut failures = Vec::new();
        print_speeds(&mut self.speeds, self.regime_px, &mut self.reference_ms);
        for tracked in &mut self.tracked {
            tracked.print(frames, self.level_pixels);
            let every = tracked.every as usize;
            let longest = tracked
                .stats
                .values()
                .map(|s| s.longest_run)
                .max()
                .unwrap_or(0);
            let worst_latency = tracked.latencies.iter().copied().max().unwrap_or(0);
            if longest > 1 {
                failures.push(format!("N={every}: a miss run of {longest} frames"));
            }
            if worst_latency >= every.max(1) {
                failures.push(format!(
                    "N={every}: a new-tag latency of {worst_latency} frames"
                ));
            }
            if tracked.extra > 0 {
                failures.push(format!("N={every}: {} extra detections", tracked.extra));
            }
        }
        if failures.is_empty() {
            println!("track_check ok");
            return Ok(());
        }
        println!("track_check FAILED: {}", failures.join("; "));
        if self.check {
            return Err(failures.join("; ").into());
        }
        Ok(())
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

fn max_corner_error(a: &Corners, b: &Corners) -> f64 {
    a.iter()
        .zip(b)
        .map(|(p, q)| f64::from(distance(*p, *q)))
        .fold(0.0, f64::max)
}

impl Tracked {
    /// Scores this frame's tracked output against `full`; returns
    /// (matched, extra, missed).
    fn score(&mut self, index: usize, full: &[Detection], r: usize) -> (usize, usize, usize) {
        let out = &self.out;
        let tracked: Vec<Detection> = out
            .validated
            .kept
            .items
            .iter()
            .enumerate()
            .map(|(k, detection)| Detection {
                id: detection.id,
                refined: out.refined.items[k].corners.map(|p| [p.x, p.y]),
                decoded: out.corners.items[k].corners.map(|p| [p.x, p.y]),
            })
            .collect();
        let mut used = vec![false; tracked.len()];
        // Per id: whether every full-search instance was found.
        let mut found_ids: BTreeMap<u32, bool> = BTreeMap::new();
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
