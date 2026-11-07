//! The tracked detector as stage nodes: the tracker's plan, the window
//! search and the tracker's update are nodes of their own, around the
//! ArUco stage nodes of the untracked chain.
//!
//! One frame through the tracked groups (`eidos:detectors.aruco_tracked`,
//! `eidos:detectors.apriltag_tracked`):
//!
//! 1. `detectors.track_plan` runs the change cue and
//!    `TagTracker::plan_frame`. On a full-search frame it hands the frame
//!    to `aruco.mask_prep_runs` (`full_frame`), on a tracked frame the
//!    tracker's windows to `detectors.track_windows` (`windows`); on every
//!    frame it hands on the tracker (`track`, [`TrackState`]).
//! 2. `aruco.mask_prep_runs` and `aruco.quads_from_runs` search the whole
//!    level (full search only), or `detectors.track_windows` searches the
//!    windows (`eidos_detectors::aruco::TrackWindowSearch`); on a full
//!    search it passes the full search's quads on unchanged.
//! 3. `aruco.decode`, `aruco.validate` and `aruco.refine`, as in the
//!    untracked chain.
//! 4. `detectors.track_probation` searches the probation windows on a tracked
//!    frame (`TrackedTagDetector::probation_detections_into`), for the loss
//!    and the update to join in. The update sets them on a full search,
//!    around the quads the validator turned away, and the plan hands them on
//!    while there are any; without them the node does not run.
//! 5. `detectors.track_loss` (tracked frames) starts the second pass when
//!    the tracked pass missed a track: with `loss_search` `recover` widened
//!    windows around the missed tracks, searched by a second
//!    `detectors.track_windows`; with `same_frame` a second full search
//!    (`aruco.mask_prep_runs`, `aruco.quads_from_runs`), passed on by that
//!    second `detectors.track_windows`. A second decode, validate and refine
//!    follow.
//! 6. `detectors.track_update` joins the second pass in (the recovery's new
//!    detections, or the second full search's in place of the first pass's),
//!    then the probation windows' new detections (dropped when a second full
//!    search replaced the pass),
//!    marks the tracks whose recovery window held an unreadable quad,
//!    matches the frame's detections to the tracks and outputs them.
//!
//! Each stage id appears at most twice, the second instance downstream of
//! the first; Daedalus (`dev` c927136) schedules instances along the edges
//! and keeps each one's state apart, so several groups can share a graph.
//!
//! This is `TrackedTagDetector::apply_into`, step for step, with the same
//! stage objects, so the group reports exactly what `detectors.tracked_detect`
//! (the detector in one node) reports. The tracker lives in the plan node's
//! state and reaches the later stages as the shared [`TrackState`] value;
//! Daedalus graphs are acyclic, so the update cannot hand it back to the
//! plan of the next frame as a value of its own. Nodes on a path that does
//! not run this frame are skipped (conditional outputs, required inputs).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::type_key;
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_aruco::{StageBytes, StageSub};
use eidos_core::{EidosError, FrameLease};
use eidos_detectors::aruco::{
    FINE_FULL_SEARCH_MAX_AREA, FINE_RELEASE_SIDE, FullSearchReason,
    LossSearch as TrackerLossSearch, TagTracker, TagTrackerConfig, TrackRoi, TrackWindowSearch,
    TrackedDetections, TrackedDetectionsMut, TrackedTagArgs, TrackedTagDetector, TrackedTagOutput,
    coarse_fits, fine_band_fits, mark_unreadable_tracks, merge_new_detections,
    probation_windows_into, tracked_pairs,
};
use eidos_temporal::{FrameChangeCue, FramePlan, PredictionMode};

use super::mask::LevelSource;
use super::params::LossSearch;
use super::quads::{rescale_quads_to_frame, subpixel_quads_to_frame};
use super::telemetry::{NodeTelemetry, StageReport};
use super::tracked::TrackedDetectConfig;
use super::{MaskPrepConfig, QuadConfig};
use crate::support::{CachedStage, OutputPool, frame_size, node_error, wait_complete};
use crate::types::{Detections, Quads, RefinedCorners, RejectedMarkers};

pub const TRACK_STATE_TYPE_KEY: &str = "eidos:track_state";
pub const TRACK_WINDOWS_TYPE_KEY: &str = "eidos:track_windows";

/// The tracker of one tracked detector (`eidos:track_state`), shared by its
/// stage nodes for one frame: the plan node owns it, the recovery, loss and
/// update nodes read and change it.
///
/// The nodes of one graph run one after the other along their edges, so
/// the lock is never contended; it makes the shared value safe to hand
/// out, not a synchronisation point.
#[type_key(TRACK_STATE_TYPE_KEY)]
pub struct TrackState {
    tracker: Mutex<TagTracker>,
    /// The next tracked frame runs the coarse pass (`detectors.track_coarse`),
    /// set by the update of a full search, as in `TrackedTagDetector`.
    coarse_due: AtomicBool,
    /// The frame's detections read from full-resolution quads
    /// (`detectors.track_fine_windows`, `detectors.track_fine_band`), that
    /// the update marks on the tracks (`TagTracker::mark_full_res_sightings`).
    fine_seen: Mutex<Sightings>,
    /// The probation windows: around the quads the last full search decoded
    /// and the validator turned away (set by `detectors.track_update`),
    /// handed on by `detectors.track_plan` and searched by
    /// `detectors.track_probation` on every tracked frame until the next full
    /// search, as in `TrackedTagDetector`. At most `max_tracks`.
    probation: Mutex<Vec<TrackRoi>>,
}

/// `(id, refined corners)` of detections read from full-resolution quads.
type Sightings = Vec<(u32, [eidos_aruco::PointF; 4])>;

impl TrackState {
    fn new(tracker: TagTracker) -> Self {
        let max_tracks = tracker.config().max_tracks;
        Self {
            tracker: Mutex::new(tracker),
            coarse_due: AtomicBool::new(false),
            fine_seen: Mutex::new(Vec::new()),
            probation: Mutex::new(Vec::with_capacity(max_tracks)),
        }
    }

    fn lock_probation(&self) -> Result<MutexGuard<'_, Vec<TrackRoi>>, NodeError> {
        self.probation
            .lock()
            .map_err(|_| NodeError::Handler("track state lock poisoned".into()))
    }

    fn lock_fine_seen(&self) -> Result<MutexGuard<'_, Sightings>, NodeError> {
        self.fine_seen
            .lock()
            .map_err(|_| NodeError::Handler("track state lock poisoned".into()))
    }

    fn lock(&self) -> Result<MutexGuard<'_, TagTracker>, NodeError> {
        self.tracker
            .lock()
            .map_err(|_| NodeError::Handler("track state lock poisoned".into()))
    }

    /// The plan of the frame being processed.
    pub fn plan(&self) -> Option<FramePlan> {
        self.tracker.lock().ok().map(|tracker| tracker.plan())
    }

    /// Live tracks.
    pub fn tracks(&self) -> Option<usize> {
        self.tracker
            .lock()
            .ok()
            .map(|tracker| tracker.tracks().len())
    }
}

/// Track windows of one pass (`eidos:track_windows`), full-frame pixels of
/// a `frame_width` x `frame_height` frame (`TagTracker::rois`).
#[type_key(TRACK_WINDOWS_TYPE_KEY)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackWindows {
    pub windows: Vec<TrackRoi>,
    pub frame_width: u32,
    pub frame_height: u32,
    /// The tracker's track capacity: the most windows a pass has.
    pub max_windows: usize,
    /// Adaptive-mean offset of the window search (`window_threshold_offset`).
    pub window_offset: i16,
    /// The retry of a missed track's window: searched at the mask offset
    /// (the full search's threshold) instead of `window_offset`.
    pub full_mask: bool,
    /// Per window, whether its track is marked `TagTrack::full_res`: such a
    /// window is searched on the frame itself by
    /// `detectors.track_fine_windows`, not on the level by
    /// `detectors.track_windows`.
    pub full_res: Vec<bool>,
}

impl TrackWindows {
    /// Copies `tracker`'s current windows ([`TagTracker::rois`]) and their
    /// tracks' `full_res` marks in. No allocation once the lists have room.
    fn copy_from(&mut self, tracker: &TagTracker) {
        let tracks = tracker.tracks();
        self.windows.clear();
        self.windows.extend_from_slice(tracker.rois());
        self.full_res.clear();
        self.full_res.extend(
            tracker
                .rois()
                .iter()
                .map(|roi| tracks.get(roi.track).is_some_and(|track| track.full_res)),
        );
    }
}

/// The tracker's parameters: the tracking ports of the tracked groups
/// (`TrackedDetectConfig`, same names, defaults and meaning) and the
/// pyramid level the change cue samples.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct TrackPlanConfig {
    #[port(
        default = 1,
        min = 0,
        max = 3,
        description = "Pyramid level to threshold: 0 is the full frame, 1 the half-size level, 2 the quarter-size one."
    )]
    pub pyramid_level: u8,
    #[port(
        default = true,
        description = "When the frame carries no companion at `pyramid_level`: true box-downscales the frame in the node, false thresholds the full frame."
    )]
    pub downscale_missing: bool,
    #[port(
        default = 8,
        min = 1,
        max = 100000,
        description = "Search the whole frame at least every this many frames (N); new tags are found at most N - 1 frames after they appear."
    )]
    pub full_search_every: u32,
    #[port(
        default = 16.0,
        min = 0.0,
        max = 4096.0,
        description = "Window margin around a track's predicted corners, in full-frame pixels, times one plus the frames it has been missed.",
        meta(step = 1.0)
    )]
    pub roi_margin: f32,
    #[port(
        default = 0.5,
        min = 0.0,
        max = 16.0,
        description = "Window margin as a fraction of the tag's mean side."
    )]
    pub roi_margin_side: f32,
    #[port(
        default = 0.75,
        min = 0.0,
        max = 16.0,
        description = "Window margin as a fraction of the predicted corner travel since the last sighting."
    )]
    pub roi_margin_velocity: f32,
    #[port(
        default = 32,
        min = 1,
        max = 4096,
        description = "Most tracks held (the track table is allocated for this many); tags past it are reported on full searches only."
    )]
    pub max_tracks: usize,
    #[port(
        default = 12,
        min = 0,
        max = 1000,
        description = "A track missed on more than this many consecutive frames is dropped; until then its window is searched every frame, so a tag lost for a few frames is found again the frame it is back."
    )]
    pub max_missed_frames: u32,
    #[port(
        default = 3,
        min = 0,
        max = 1000,
        description = "The window margin grows per miss, and recovery's widened window applies, for at most this many misses."
    )]
    pub margin_growth_misses: u32,
    #[port(
        default = 3,
        min = 1,
        max = 1000,
        description = "Constant-velocity prediction extrapolates at most this many frames past the last sighting."
    )]
    pub prediction_horizon_frames: u32,
    #[port(
        default = "recover",
        description = "What a missed track brings on: off, a full search the next frame, the same frame again in full, or staged recovery (a widened window on the same frame, a full search only after loss_full_search_after misses)."
    )]
    pub loss_search: LossSearch,
    #[port(
        default = 2.0,
        min = 1.0,
        max = 64.0,
        description = "Recovery: the widened window's margin, as a multiple of the track's normal margin."
    )]
    pub recovery_margin_scale: f32,
    #[port(
        default = 1,
        min = 0,
        max = 1000,
        description = "Recovery: a full search follows the tracked frame on which a track reaches this many consecutive misses; 0 never escalates."
    )]
    pub loss_full_search_after: u32,
    #[port(
        default = true,
        description = "Recovery: a missed track whose prediction leaves the frame ends without a search."
    )]
    pub end_tracks_leaving_frame: bool,
    #[port(
        default = 12.0,
        min = 0.0,
        max = 255.0,
        description = "Recovery: a blind miss brings on its full search only on a frame whose change measure is at least this (the scene moved); 0 escalates on every blind miss."
    )]
    pub loss_escalation_change: f32,
    #[port(
        default = 24.0,
        min = 0.0,
        max = 255.0,
        description = "A frame whose mean absolute grey change from the previous frame (sampled pixels) exceeds this is a full search; 0 turns the cue off."
    )]
    pub change_threshold: f32,
    #[port(
        default = 8,
        min = 1,
        max = 256,
        description = "Grid step of the change cue on the thresholded level, in pixels."
    )]
    pub change_step: usize,
    #[port(
        default = true,
        description = "Predict tracks with constant velocity; false keeps their last corners."
    )]
    pub constant_velocity: bool,
    #[port(
        default = false,
        description = "Search this frame in full (on demand); the track table is kept."
    )]
    pub full_search: bool,
    #[port(
        default = 3,
        min = -255,
        max = 255,
        description = "Adaptive-mean offset of the window searches (tracked passes and recovery); full search keeps the mask offset."
    )]
    pub window_threshold_offset: i16,
}

impl Default for TrackPlanConfig {
    fn default() -> Self {
        let tracking = TagTrackerConfig::DEFAULT;
        let mask = MaskPrepConfig::default();
        let tracked = eidos_detectors::aruco::TrackedTagConfig::DEFAULT;
        Self {
            pyramid_level: mask.pyramid_level,
            downscale_missing: mask.downscale_missing,
            full_search_every: tracking.full_search_every,
            roi_margin: tracking.roi_margin,
            roi_margin_side: tracking.roi_margin_side,
            roi_margin_velocity: tracking.roi_margin_velocity,
            max_tracks: tracking.max_tracks,
            max_missed_frames: tracking.max_missed_frames,
            margin_growth_misses: tracking.margin_growth_misses,
            prediction_horizon_frames: tracking.prediction_horizon_frames,
            loss_search: LossSearch::Recover,
            recovery_margin_scale: tracking.recovery_margin_scale,
            loss_full_search_after: tracking.loss_full_search_after,
            end_tracks_leaving_frame: tracking.end_tracks_leaving_frame,
            loss_escalation_change: tracking.loss_escalation_change,
            change_threshold: tracking.change_threshold,
            change_step: tracked.change_step,
            constant_velocity: true,
            full_search: false,
            window_threshold_offset: tracked.window_threshold_offset,
        }
    }
}

impl TrackPlanConfig {
    /// The tracker settings.
    pub fn tracker(&self) -> TagTrackerConfig {
        TagTrackerConfig {
            full_search_every: self.full_search_every,
            max_tracks: self.max_tracks,
            roi_margin: self.roi_margin,
            roi_margin_side: self.roi_margin_side,
            roi_margin_velocity: self.roi_margin_velocity,
            max_missed_frames: self.max_missed_frames,
            margin_growth_misses: self.margin_growth_misses,
            prediction_horizon_frames: self.prediction_horizon_frames,
            loss_search: self.loss_search.policy(),
            recovery_margin_scale: self.recovery_margin_scale,
            loss_full_search_after: self.loss_full_search_after,
            end_tracks_leaving_frame: self.end_tracks_leaving_frame,
            loss_escalation_change: self.loss_escalation_change,
            change_threshold: self.change_threshold,
            prediction: if self.constant_velocity {
                PredictionMode::ConstantVelocity
            } else {
                PredictionMode::ConstantPosition
            },
            ..TagTrackerConfig::DEFAULT
        }
    }

    /// The settings that shape the tracker: everything but the per-frame
    /// `full_search` request, so toggling it keeps the tracks.
    fn shape(&self) -> Self {
        Self {
            full_search: false,
            ..*self
        }
    }
}

/// Plan node state: the tracker (shared with the later stages), the change
/// cue, the level source and the reused window lists.
#[derive(Default)]
pub struct TrackPlanState {
    built: Option<TrackPlanConfig>,
    track: Option<Arc<TrackState>>,
    cue: Option<FrameChangeCue>,
    source: LevelSource,
    windows: OutputPool<TrackWindows>,
    probation: OutputPool<TrackWindows>,
    telemetry: NodeTelemetry,
}

/// Plans a frame of tracked detection: the change cue on the level, then
/// `TagTracker::plan_frame`. A full search hands on the frame
/// (`full_frame`), a tracked frame the track windows (`windows`) and, while
/// the last full search left any, its probation windows (`probation`, for
/// `detectors.track_probation`); `track` is the tracker for the later
/// stages.
#[node(
    id = "detectors.track_plan",
    summary = "Tracked tag detection, stage 1: full search or windows around the tracks, from the tracker and the change cue",
    inputs("frame", config = TrackPlanConfig),
    outputs("track", "full_frame", "windows", "probation"),
    state(TrackPlanState)
)]
#[allow(clippy::type_complexity)]
pub fn track_plan(
    frame: Arc<FrameLease>,
    config: TrackPlanConfig,
    state: &mut TrackPlanState,
    ctx: &ExecutionContext,
) -> Result<
    (
        Arc<TrackState>,
        Option<Arc<FrameLease>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<TrackWindows>>,
    ),
    NodeError,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    let TrackPlanState {
        built,
        track,
        cue,
        source,
        windows,
        probation: probation_pool,
        telemetry,
    } = state;
    let start = telemetry.start();
    let shape = config.shape();
    // Rebuilt (tracks dropped) only when a parameter other than the
    // per-frame `full_search` request changes.
    if *built != Some(shape) || track.is_none() || cue.is_none() {
        let tracker = TagTracker::new(config.tracker());
        match track {
            Some(track) => {
                let max_tracks = tracker.config().max_tracks;
                *track.lock()? = tracker;
                track.coarse_due.store(false, Ordering::Relaxed);
                let mut probation = track.lock_probation()?;
                probation.clear();
                probation.reserve(max_tracks);
            }
            None => *track = Some(Arc::new(TrackState::new(tracker))),
        }
        *cue = Some(FrameChangeCue::new(config.change_step));
        *built = Some(shape);
    }
    let (Some(track), Some(cue)) = (track.as_ref(), cue.as_mut()) else {
        return Err(NodeError::Handler("track plan state".into()));
    };
    let (frame_width, frame_height) = frame_size(&frame);
    track.lock_fine_seen()?.clear();
    let mut tracker = track.lock()?;
    if config.full_search {
        tracker.request_full_search();
    }
    let change = if tracker.config().change_threshold > 0.0 {
        let (level, _) = source
            .select(&frame, config.pyramid_level, config.downscale_missing)
            .map_err(node_error)?;
        let rows = eidos_frame::luma_source(level, eidos_frame::LumaPolicy::PreferNative)
            .and_then(|luma| luma.rows())
            .map_err(node_error)?;
        cue.measure(rows).map_err(node_error)?
    } else {
        None
    };
    let plan = tracker.plan_frame(frame_width, frame_height, change);
    let (full_frame, planned, probation) = if plan.full_search.is_some() {
        (Some(Arc::clone(&frame)), None, None)
    } else {
        let max_windows = tracker.config().max_tracks;
        let planned = windows.fill::<NodeError>(
            || {
                Ok(TrackWindows {
                    windows: Vec::with_capacity(max_windows),
                    full_res: Vec::with_capacity(max_windows),
                    ..TrackWindows::default()
                })
            },
            |out| {
                out.copy_from(&tracker);
                out.frame_width = frame_width;
                out.frame_height = frame_height;
                out.max_windows = max_windows;
                out.window_offset = config.window_threshold_offset;
                out.full_mask = false;
                Ok(())
            },
        )?;
        let probation = track.lock_probation()?;
        let probation = (!probation.is_empty())
            .then(|| {
                probation_pool.fill::<NodeError>(
                    || {
                        Ok(TrackWindows {
                            windows: Vec::with_capacity(max_windows),
                            ..TrackWindows::default()
                        })
                    },
                    |out| {
                        out.windows.clear();
                        out.windows.extend_from_slice(&probation);
                        out.full_res.clear();
                        out.frame_width = frame_width;
                        out.frame_height = frame_height;
                        out.max_windows = max_windows;
                        out.window_offset = config.window_threshold_offset;
                        out.full_mask = false;
                        Ok(())
                    },
                )
            })
            .transpose()?;
        (None, Some(planned), probation)
    };
    let window_bytes = std::mem::size_of_val(tracker.rois());
    drop(tracker);
    telemetry.record(ctx, start, "track_plan", Some(&frame), || {
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: 0,
                written: window_bytes as u64,
                scratch_in_use: 0,
            },
            0,
        )
    });
    Ok((Arc::clone(track), full_frame, planned, probation))
}

/// Window search node state: the stage, the level source and the reused
/// quads.
#[derive(Default)]
pub struct TrackWindowsState {
    stage: CachedStage<(MaskPrepConfig, QuadConfig, i16), TrackWindowSearch>,
    /// The windows not marked `full_res`.
    level_windows: Vec<TrackRoi>,
    source: LevelSource,
    outputs: OutputPool<Quads>,
    telemetry: NodeTelemetry,
}

/// Candidate quads of the track windows (`windows`), like
/// `aruco.mask_prep_runs` and `aruco.quads_from_runs` on the whole level
/// but only inside the windows (`TrackWindowSearch`), in full-frame pixels
/// with sub-pixel corners (`subpixel` is ignored: always on). Without
/// windows it passes `full_quads` on unchanged, and with neither it outputs
/// nothing.
#[node(
    id = "detectors.track_windows",
    summary = "Tracked tag detection: candidate quads inside the track windows only",
    inputs(
        "frame",
        "windows",
        "full_quads",
        config = MaskPrepConfig,
        config = QuadConfig
    ),
    outputs("quads"),
    state(TrackWindowsState),
    shareable
)]
pub fn track_windows(
    frame: Arc<FrameLease>,
    windows: Option<&TrackWindows>,
    full_quads: Option<Arc<Quads>>,
    mask: MaskPrepConfig,
    quads: QuadConfig,
    state: &mut TrackWindowsState,
    ctx: &ExecutionContext,
) -> Result<Option<Arc<Quads>>, NodeError> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let Some(windows) = windows else {
        return Ok(full_quads);
    };
    let TrackWindowsState {
        stage,
        level_windows,
        source,
        outputs,
        telemetry,
    } = state;
    // The windows of tracks marked `full_res` are the frame's
    // (`detectors.track_fine_windows`).
    let searched = if windows.full_res.iter().any(|&full_res| full_res) {
        level_windows.clear();
        level_windows.extend(
            windows
                .windows
                .iter()
                .zip(&windows.full_res)
                .filter(|(_, full_res)| !**full_res)
                .map(|(roi, _)| *roi),
        );
        &level_windows[..]
    } else {
        &windows.windows[..]
    };
    let start = telemetry.start();
    // The window threshold offset, or the mask's for a retry (`full_mask`).
    let offset = if windows.full_mask {
        mask.offset
    } else {
        windows.window_offset
    };
    let search = stage.get((mask, quads, offset), |(mask, quads, offset)| {
        let mut window_mask = mask.stage_config();
        window_mask.adaptive.offset = *offset;
        TrackWindowSearch::new(
            mask.stage_config(),
            window_mask,
            quads.stage_config(),
            windows.max_windows,
        )
    });
    let (level, placement) = source
        .select(&shared_frame, mask.pyramid_level, mask.downscale_missing)
        .map_err(node_error)?;
    if placement.width > placement.frame_width || placement.height > placement.frame_height {
        return Err(node_error(EidosError::IncompatibleFrames {
            reason: "tracked detector level is larger than the frame",
        }));
    }
    let mut pixels = 0;
    let out = outputs
        .fill(
            || Ok(Quads::default()),
            |out| {
                pixels = search.apply_windows_into(
                    level,
                    searched,
                    (windows.frame_width, windows.frame_height),
                    &mut out.quads,
                )?;
                subpixel_quads_to_frame(&out.quads, &placement, true, &mut out.subpixel);
                rescale_quads_to_frame(&mut out.quads, &placement);
                out.frame_width = placement.frame_width;
                out.frame_height = placement.frame_height;
                Ok(())
            },
        )
        .map_err(node_error)?;
    telemetry.record(ctx, start, "track_windows", Some(frame), || {
        let mut report = StageReport::new(
            StageSub::None,
            StageBytes {
                read: pixels,
                written: (out.quads.items.len() * size_of::<eidos_aruco::ArucoQuad>()) as u64,
                scratch_in_use: 0,
            },
            0,
        );
        report.copies = source.copies;
        report
    });
    Ok(Some(out))
}

/// Loss node state: the reused recovery window lists and the scratch of
/// the tracked pass joined with the probation windows' detections.
#[derive(Default)]
pub struct TrackLossState {
    windows: OutputPool<TrackWindows>,
    kept: Vec<eidos_aruco::ArucoDetection2d>,
    corners: Vec<eidos_aruco::RefinedQuad>,
    refined: Vec<eidos_aruco::RefinedQuad>,
    rejected: Vec<eidos_aruco::RejectedMarker>,
}

/// Track loss on a tracked frame (`windows`, the tracked pass's, only gates
/// it to tracked frames), from the tracked pass's detections. It starts the
/// group's second pass (`second_frame`, the frame) when a track was missed:
///
/// - `loss_search` `recover`: widened windows around the missed tracks
///   (`TagTracker::fill_recovery_rois`, `recovery_windows`) for the second
///   window search;
/// - `same_frame`: a full search of the same frame (`full_frame`, for the
///   second full search's mask prep), the plan turned into one
///   (`TagTracker::escalate_to_full_search`), when a track is missed by the
///   tracked pass and the probation windows' new detections
///   (`probation_*`) together.
///
/// Nothing when every track was found, and with the other policies.
#[node(
    id = "detectors.track_loss",
    summary = "Tracked tag detection: recovery windows around missed tracks, or a full search of the same frame",
    inputs(
        "frame",
        "track",
        "windows",
        "detections",
        "refined_corners",
        "probation_detections",
        "probation_refined_corners"
    ),
    outputs("second_frame", "recovery_windows", "full_frame"),
    state(TrackLossState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_loss(
    frame: Arc<FrameLease>,
    track: &TrackState,
    windows: &TrackWindows,
    detections: &Detections,
    refined_corners: &RefinedCorners,
    probation_detections: Option<&Detections>,
    probation_refined_corners: Option<&RefinedCorners>,
    state: &mut TrackLossState,
) -> Result<
    (
        Option<Arc<FrameLease>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<FrameLease>>,
    ),
    NodeError,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    let mut tracker = track.lock()?;
    let pairs = tracked_pairs(&detections.detections.items, &refined_corners.corners.items);
    match tracker.config().loss_search {
        TrackerLossSearch::Recover => {
            if tracker.fill_recovery_rois(pairs) == 0 {
                return Ok((None, None, None));
            }
            let recovery = state.windows.fill::<NodeError>(
                || {
                    Ok(TrackWindows {
                        windows: Vec::with_capacity(windows.max_windows),
                        full_res: Vec::with_capacity(windows.max_windows),
                        ..TrackWindows::default()
                    })
                },
                |out| {
                    out.copy_from(&tracker);
                    out.frame_width = windows.frame_width;
                    out.frame_height = windows.frame_height;
                    out.max_windows = windows.max_windows;
                    out.window_offset = windows.window_offset;
                    // The retry is at the mask offset.
                    out.full_mask = true;
                    Ok(())
                },
            )?;
            Ok((Some(frame), Some(recovery), None))
        }
        TrackerLossSearch::SameFrame => {
            // The tracked pass with the probation windows' new detections,
            // as `TrackedTagDetector` decides on them.
            let found = match (probation_detections, probation_refined_corners) {
                (Some(extra), Some(extra_refined)) => {
                    let TrackLossState {
                        kept,
                        corners,
                        refined,
                        rejected,
                        ..
                    } = state;
                    kept.clear();
                    kept.extend_from_slice(&detections.detections.items);
                    corners.clear();
                    corners.extend_from_slice(&detections.subpixel.items);
                    refined.clear();
                    refined.extend_from_slice(&refined_corners.corners.items);
                    rejected.clear();
                    merge_new_detections(
                        TrackedDetectionsMut {
                            kept,
                            corners,
                            refined,
                            rejected,
                        },
                        TrackedDetections {
                            kept: &extra.detections.items,
                            corners: &extra.subpixel.items,
                            refined: &extra_refined.corners.items,
                            rejected: &[],
                        },
                    );
                    tracker.all_tracks_found(tracked_pairs(kept, refined))
                }
                _ => tracker.all_tracks_found(pairs),
            };
            if found {
                return Ok((None, None, None));
            }
            tracker.escalate_to_full_search(FullSearchReason::TrackLost);
            Ok((Some(Arc::clone(&frame)), None, Some(frame)))
        }
        _ => Ok((None, None, None)),
    }
}

/// Probation node state: the detector whose probation search and decode
/// chain run here (`TrackedTagDetector::probation_detections_into`), the level
/// source, the pass's detections and the reused outputs.
#[derive(Default)]
pub struct TrackProbationState {
    stage: CachedStage<TrackedDetectConfig, TrackedTagDetector>,
    source: LevelSource,
    out: TrackedTagOutput,
    outputs: PassOutputs,
    telemetry: NodeTelemetry,
}

/// The probation windows of tracked detection, as `TrackedTagDetector` keeps
/// them (`probation`, from `detectors.track_plan`: around the quads the
/// last full search decoded and the validator turned away, set by
/// `detectors.track_update`), searched on a tracked frame on the level at
/// the window offset and their quads decoded, validated and refined, for
/// `detectors.track_loss` (a same-frame search counts what they find) and
/// `detectors.track_update` (which joins their new detections in after the
/// recovery pass). The node runs only while there are such windows, and
/// outputs nothing when they hold no quad.
#[node(
    id = "detectors.track_probation",
    summary = "Tracked tag detection: windows around the quads the last full search turned away",
    inputs("frame", "probation", config = TrackedDetectConfig),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackProbationState)
)]
#[allow(clippy::type_complexity)]
pub fn track_probation(
    frame: Arc<FrameLease>,
    probation: &TrackWindows,
    config: TrackedDetectConfig,
    state: &mut TrackProbationState,
    ctx: &ExecutionContext,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    NodeError,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let TrackProbationState {
        stage,
        source,
        out,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    // The detector `detectors.tracked_detect` builds from these settings;
    // only its probation search and decode chain run here.
    let detector = stage.get(config.shape(), TrackedDetectConfig::detector);
    let mask = config.mask();
    let (level, _) = source
        .select(&shared_frame, mask.pyramid_level, mask.downscale_missing)
        .map_err(node_error)?;
    let (pixels, decoded) = detector
        .probation_detections_into(TrackedTagArgs { frame, level }, &probation.windows, out)
        .map_err(node_error)?;
    if !decoded {
        return Ok((None, None, None));
    }
    let (kept, rejected, refined) = outputs.fill(out, frame_size(frame))?;
    telemetry.record(ctx, start, "track_probation", Some(frame), || {
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: pixels,
                written: (kept.detections.items.len() * size_of::<eidos_aruco::ArucoDetection2d>())
                    as u64,
                scratch_in_use: 0,
            },
            0,
        )
    });
    Ok((Some(kept), Some(rejected), Some(refined)))
}

/// Update node state: the merge scratch and the reused merged outputs.
#[derive(Default)]
pub struct TrackUpdateState {
    kept: Vec<eidos_aruco::ArucoDetection2d>,
    corners: Vec<eidos_aruco::RefinedQuad>,
    refined: Vec<eidos_aruco::RefinedQuad>,
    rejected: Vec<eidos_aruco::RejectedMarker>,
    detections: OutputPool<Detections>,
    rejected_pool: OutputPool<RejectedMarkers>,
    refined_pool: OutputPool<RefinedCorners>,
}

/// Coarse node state: the coarse search and its decode chain (a tracked
/// detector used for `TrackedTagDetector::coarse_detections_into` only), the
/// level source and the reused outputs.
#[derive(Default)]
pub struct TrackCoarseState {
    stage: CachedStage<TrackedDetectConfig, TrackedTagDetector>,
    source: LevelSource,
    out: TrackedTagOutput,
    detections: OutputPool<Detections>,
    rejected: OutputPool<RejectedMarkers>,
    refined: OutputPool<RefinedCorners>,
    telemetry: NodeTelemetry,
}

/// The coarse pass of tracked detection (`eidos_detectors::aruco::CoarseSearch`):
/// candidate quads on the level below the mask's, decoded, validated and
/// refined as the other passes are, on the first tracked frame after every
/// full search with room for it (`coarse_fits` on the planned `windows`;
/// `TrackedTagDetector`'s schedule). `detectors.track_update` merges its detections in last.
/// Nothing on the other frames.
#[node(
    id = "detectors.track_coarse",
    summary = "Tracked tag detection: candidate quads on the coarse level, on the first tracked frame after each full search",
    inputs(
        "frame",
        "track",
        "windows",
        "second_frame",
        config = TrackedDetectConfig
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackCoarseState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_coarse(
    frame: Arc<FrameLease>,
    track: &TrackState,
    windows: Option<&TrackWindows>,
    second_frame: Option<&FrameLease>,
    config: TrackedDetectConfig,
    state: &mut TrackCoarseState,
    ctx: &ExecutionContext,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    NodeError,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    // A tracked frame (planned windows) with the pass due; the room test
    // needs the level, below.
    let (Some(windows), None) = (windows, track.lock()?.plan().full_search) else {
        return Ok((None, None, None));
    };
    // Not due, or the frame runs a second pass (`detectors.track_loss`).
    if !track.coarse_due.load(Ordering::Relaxed) || second_frame.is_some() {
        return Ok((None, None, None));
    }
    let TrackCoarseState {
        stage,
        source,
        out,
        detections,
        rejected,
        refined,
        telemetry,
    } = state;
    let start = telemetry.start();
    // The detector `detectors.tracked_detect` builds from these settings;
    // only its coarse pass and decode chain run here.
    let detector = stage.get(config.shape(), TrackedDetectConfig::detector);
    let mask = config.mask();
    let (level, _) = source
        .select(&shared_frame, mask.pyramid_level, mask.downscale_missing)
        .map_err(node_error)?;
    if !coarse_fits(
        &windows.windows,
        (windows.frame_width, windows.frame_height),
        frame_size(level),
    ) {
        return Ok((None, None, None));
    }
    let pixels = detector
        .coarse_detections_into(TrackedTagArgs { frame, level }, out)
        .map_err(node_error)?;
    let (frame_width, frame_height) = frame_size(frame);
    let kept = detections.fill::<NodeError>(
        || Ok(Detections::default()),
        |dst| {
            dst.frame_width = frame_width;
            dst.frame_height = frame_height;
            dst.detections.items.clear();
            dst.detections
                .items
                .extend_from_slice(&out.validated.kept.items);
            dst.subpixel.items.clear();
            dst.subpixel.items.extend_from_slice(&out.corners.items);
            Ok(())
        },
    )?;
    let rejected = rejected.fill::<NodeError>(
        || Ok(RejectedMarkers::default()),
        |dst| {
            dst.items.clear();
            dst.items.extend_from_slice(&out.validated.rejected);
            Ok(())
        },
    )?;
    let refined = refined.fill::<NodeError>(
        || Ok(RefinedCorners::default()),
        |dst| {
            dst.corners.items.clear();
            dst.corners.items.extend_from_slice(&out.refined.items);
            Ok(())
        },
    )?;
    telemetry.record(ctx, start, "track_coarse", Some(frame), || {
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: pixels,
                written: (kept.detections.items.len() * size_of::<eidos_aruco::ArucoDetection2d>())
                    as u64,
                scratch_in_use: 0,
            },
            0,
        )
    });
    Ok((Some(kept), Some(rejected), Some(refined)))
}

/// Copies a pass's detections, rejected markers and refined corners into
/// `out`.
fn load_output(
    out: &mut TrackedTagOutput,
    detections: &Detections,
    rejected: &RejectedMarkers,
    refined: &RefinedCorners,
) {
    out.validated.kept.items.clear();
    out.validated
        .kept
        .items
        .extend_from_slice(&detections.detections.items);
    out.corners.items.clear();
    out.corners
        .items
        .extend_from_slice(&detections.subpixel.items);
    out.refined.items.clear();
    out.refined.items.extend_from_slice(&refined.corners.items);
    out.validated.rejected.clear();
    out.validated.rejected.extend_from_slice(&rejected.items);
}

/// The reused outputs of a node that hands on a pass's detections.
#[derive(Default)]
pub struct PassOutputs {
    detections: OutputPool<Detections>,
    rejected: OutputPool<RejectedMarkers>,
    refined: OutputPool<RefinedCorners>,
}

impl PassOutputs {
    #[allow(clippy::type_complexity)]
    fn fill(
        &mut self,
        out: &TrackedTagOutput,
        (frame_width, frame_height): (u32, u32),
    ) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), NodeError> {
        let kept = self.detections.fill::<NodeError>(
            || Ok(Detections::default()),
            |dst| {
                dst.frame_width = frame_width;
                dst.frame_height = frame_height;
                dst.detections.items.clear();
                dst.detections
                    .items
                    .extend_from_slice(&out.validated.kept.items);
                dst.subpixel.items.clear();
                dst.subpixel.items.extend_from_slice(&out.corners.items);
                Ok(())
            },
        )?;
        let rejected = self.rejected.fill::<NodeError>(
            || Ok(RejectedMarkers::default()),
            |dst| {
                dst.items.clear();
                dst.items.extend_from_slice(&out.validated.rejected);
                Ok(())
            },
        )?;
        let refined = self.refined.fill::<NodeError>(
            || Ok(RefinedCorners::default()),
            |dst| {
                dst.corners.items.clear();
                dst.corners.items.extend_from_slice(&out.refined.items);
                Ok(())
            },
        )?;
        Ok((kept, rejected, refined))
    }
}

/// Full-resolution windows node state: the detector whose full-resolution
/// search and decode chain run here (`TrackedTagDetector::fine_windows_into`),
/// the pass's detections and the reused outputs.
#[derive(Default)]
pub struct TrackFineWindowsState {
    stage: CachedStage<TrackedDetectConfig, TrackedTagDetector>,
    source: LevelSource,
    out: TrackedTagOutput,
    outputs: PassOutputs,
    telemetry: NodeTelemetry,
}

/// The full-resolution fallback of a pass (`TrackedTagDetector`'s full-resolution
/// searches): the windows of the tracks marked `TagTrack::full_res` that the
/// pass's detections do not read are searched on the frame itself, and
/// their new detections join the pass's. On a tracked pass (`windows`, the
/// tracker's current windows: the planned ones, or the recovery windows of
/// the second pass) at that pass's offset, within `FINE_WINDOW_MAX_AREA`
/// per window; on a full search (`full_frame`) in the tracks' predicted
/// windows at the window offset, within `FINE_FULL_SEARCH_MAX_AREA` in all.
/// The pass's outputs pass through unchanged when nothing joins them.
#[node(
    id = "detectors.track_fine_windows",
    summary = "Tracked tag detection: full-resolution windows of the small tracks the level does not read",
    inputs(
        "frame",
        "track",
        "windows",
        "full_frame",
        "detections",
        "rejected",
        "refined_corners",
        config = TrackedDetectConfig
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackFineWindowsState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_fine_windows(
    frame: Arc<FrameLease>,
    track: &TrackState,
    windows: Option<&TrackWindows>,
    full_frame: Option<&FrameLease>,
    detections: Arc<Detections>,
    rejected: Arc<RejectedMarkers>,
    refined_corners: Arc<RefinedCorners>,
    config: TrackedDetectConfig,
    state: &mut TrackFineWindowsState,
    ctx: &ExecutionContext,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), NodeError> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let mut tracker = track.lock()?;
    if !tracker.tracks().iter().any(|track| track.full_res) {
        return Ok((detections, rejected, refined_corners));
    }
    let tracked = match (windows, full_frame) {
        (Some(windows), _) => Some(windows.full_mask),
        (None, Some(_)) if tracker.plan().full_search.is_some() => {
            if tracker.fill_predicted_rois() == 0 {
                return Ok((detections, rejected, refined_corners));
            }
            None
        }
        _ => return Ok((detections, rejected, refined_corners)),
    };
    let TrackFineWindowsState {
        stage,
        source,
        out,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let detector = stage.get(config.shape(), TrackedDetectConfig::detector);
    load_output(out, &detections, &rejected, &refined_corners);
    let (pixels, added) = match tracked {
        // A tracked pass: the marked tracks' windows on the frame, then
        // the ones that read nothing on the level.
        Some(full_mask) => {
            let mask = config.mask();
            let (level, _) = source
                .select(&shared_frame, mask.pyramid_level, mask.downscale_missing)
                .map_err(node_error)?;
            let (fine_pixels, level_pixels, added) = detector
                .fine_tracked_into(TrackedTagArgs { frame, level }, &tracker, full_mask, out)
                .map_err(node_error)?;
            (fine_pixels + level_pixels, added)
        }
        // A full search: the predicted windows the search did not read.
        None => detector
            .fine_windows_into(frame, &tracker, false, FINE_FULL_SEARCH_MAX_AREA, out)
            .map_err(node_error)?,
    };
    drop(tracker);
    // Nothing joined: the pass's outputs as they came (rejections join too).
    if added == 0 && out.validated.rejected.len() == rejected.items.len() {
        return Ok((detections, rejected, refined_corners));
    }
    let kept = out.validated.kept.items.len();
    track.lock_fine_seen()?.extend(tracked_pairs(
        &out.validated.kept.items[kept - added..],
        &out.refined.items[kept - added..],
    ));
    let result = outputs.fill(out, frame_size(frame))?;
    telemetry.record(ctx, start, "track_fine_windows", Some(frame), || {
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: pixels,
                written: (added * size_of::<eidos_aruco::ArucoDetection2d>()) as u64,
                scratch_in_use: 0,
            },
            0,
        )
    });
    Ok(result)
}

/// Full-resolution band node state: the detector whose band search and
/// decode chain run here (`TrackedTagDetector::fine_band_into`, which keeps
/// the band due next), the level source, the band's detections and the
/// reused outputs.
#[derive(Default)]
pub struct TrackFineBandState {
    stage: CachedStage<TrackedDetectConfig, TrackedTagDetector>,
    source: LevelSource,
    out: TrackedTagOutput,
    outputs: PassOutputs,
    telemetry: NodeTelemetry,
}

/// One full-resolution band of the frame (`TrackedTagDetector`'s
/// full-resolution searches), on a tracked frame whose planned `windows`
/// leave room for it (`fine_band_fits`) and that runs no second pass and
/// no coarse pass, as `TrackedTagDetector` schedules it; the next band is
/// due after it. `detectors.track_update` merges its detections in after
/// the coarse pass's. Nothing on the other frames.
#[node(
    id = "detectors.track_fine_band",
    summary = "Tracked tag detection: one full-resolution band of the frame on a light tracked frame",
    inputs(
        "frame",
        "track",
        "windows",
        "second_frame",
        config = TrackedDetectConfig
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackFineBandState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_fine_band(
    frame: Arc<FrameLease>,
    track: &TrackState,
    windows: Option<&TrackWindows>,
    second_frame: Option<&FrameLease>,
    config: TrackedDetectConfig,
    state: &mut TrackFineBandState,
    ctx: &ExecutionContext,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    NodeError,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let tracking = config.tracking();
    let (Some(windows), None, true) = (
        windows,
        track.lock()?.plan().full_search,
        tracking.fine_pass,
    ) else {
        return Ok((None, None, None));
    };
    if second_frame.is_some() {
        return Ok((None, None, None));
    }
    let TrackFineBandState {
        stage,
        source,
        out,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let mask = config.mask();
    let (level, _) = source
        .select(&shared_frame, mask.pyramid_level, mask.downscale_missing)
        .map_err(node_error)?;
    let frame_dims = (windows.frame_width, windows.frame_height);
    let level_size = frame_size(level);
    // The coarse pass takes the frame when it is due and has room
    // (`detectors.track_coarse`); the band waits.
    let coarse_runs = tracking.coarse_pass
        && track.coarse_due.load(Ordering::Relaxed)
        && coarse_fits(&windows.windows, frame_dims, level_size);
    if coarse_runs || !fine_band_fits(&windows.windows, frame_dims, level_size) {
        return Ok((None, None, None));
    }
    let detector = stage.get(config.shape(), TrackedDetectConfig::detector);
    let (_, pixels) = detector.fine_band_into(frame, out).map_err(node_error)?;
    let (kept, rejected, refined) = outputs.fill(out, frame_size(frame))?;
    telemetry.record(ctx, start, "track_fine_band", Some(frame), || {
        StageReport::new(
            StageSub::None,
            StageBytes {
                read: pixels,
                written: (kept.detections.items.len() * size_of::<eidos_aruco::ArucoDetection2d>())
                    as u64,
                scratch_in_use: 0,
            },
            0,
        )
    });
    Ok((Some(kept), Some(rejected), Some(refined)))
}

/// The tracker's update and the frame's detections: those of the search
/// (`detections`, `rejected`, `refined_corners`), or, when the second pass
/// ran (`second_*`), with `loss_search` `same_frame` those of the second,
/// full, search, and with `recover` the search's joined by the recovery
/// pass's new ones (`merge_new_detections`), the missed tracks whose
/// recovery window held an unreadable quad marked
/// (`mark_unreadable_tracks`). The coarse pass's new detections (`coarse_*`)
/// join last, on the frames `TrackedTagDetector` runs it, and a later full
/// search leaves it due for the next frame. Then `TagTracker::update`
/// matches them to the tracks. On a planned full search (`full_frame`) the
/// probation windows are set around the quads it decoded and the validator
/// turned away (`full_rejected`, the first validation's;
/// `probation_windows_into`), for the tracked frames until the next one.
#[node(
    id = "detectors.track_update",
    summary = "Tracked tag detection, last stage: the second pass joined in, the tracker's update, the frame's detections",
    inputs(
        "track",
        "detections",
        "rejected",
        "refined_corners",
        "second_quads",
        "second_detections",
        "second_rejected",
        "second_refined_corners",
        "probation_detections",
        "probation_rejected",
        "probation_refined_corners",
        "coarse_detections",
        "coarse_rejected",
        "coarse_refined_corners",
        "band_detections",
        "band_rejected",
        "band_refined_corners",
        "full_frame",
        "full_rejected"
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackUpdateState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_update(
    track: &TrackState,
    detections: Arc<Detections>,
    rejected: Arc<RejectedMarkers>,
    refined_corners: Arc<RefinedCorners>,
    second_quads: Option<&Quads>,
    second_detections: Option<Arc<Detections>>,
    second_rejected: Option<Arc<RejectedMarkers>>,
    second_refined_corners: Option<Arc<RefinedCorners>>,
    probation_detections: Option<Arc<Detections>>,
    probation_rejected: Option<Arc<RejectedMarkers>>,
    probation_refined_corners: Option<Arc<RefinedCorners>>,
    coarse_detections: Option<Arc<Detections>>,
    coarse_rejected: Option<Arc<RejectedMarkers>>,
    coarse_refined_corners: Option<Arc<RefinedCorners>>,
    band_detections: Option<Arc<Detections>>,
    band_rejected: Option<Arc<RejectedMarkers>>,
    band_refined_corners: Option<Arc<RefinedCorners>>,
    full_frame: Option<&FrameLease>,
    full_rejected: Option<&RejectedMarkers>,
    state: &mut TrackUpdateState,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), NodeError> {
    let mut tracker = track.lock()?;
    if let (Some(frame), Some(full_rejected)) = (full_frame, full_rejected) {
        // The full search's turned-away quads, until the next full search.
        probation_windows_into(
            &full_rejected.items,
            frame_size(frame),
            tracker.config().max_tracks,
            &mut *track.lock_probation()?,
        );
    }
    // A second full search replaces the pass, the probation windows' too.
    let mut replaced = false;
    // The pass whose detections join the search's: the recovery pass's (or,
    // with `same_frame`, the second full search's in place of them).
    let mut base = (detections, rejected, refined_corners);
    let mut recovery = None;
    match (
        second_quads,
        second_detections,
        second_rejected,
        second_refined_corners,
    ) {
        (Some(_), Some(full), Some(full_rejected), Some(full_refined))
            if tracker.config().loss_search == TrackerLossSearch::SameFrame =>
        {
            base = (full, full_rejected, full_refined);
            replaced = true;
        }
        (Some(quads), Some(extra), Some(extra_rejected), Some(extra_refined)) => {
            recovery = Some((quads, extra, extra_rejected, extra_refined));
        }
        _ => {}
    }
    // The coarse pass on the frame's final plan (`TrackedTagDetector`).
    let coarse_runs = match tracker.plan().full_search {
        Some(_) => {
            track.coarse_due.store(true, Ordering::Relaxed);
            false
        }
        // The coarse node ran (it had room): the pass is done.
        None => {
            let ran = coarse_detections.is_some();
            if ran {
                track.coarse_due.store(false, Ordering::Relaxed);
            }
            ran
        }
    };
    let coarse = match (
        coarse_runs,
        coarse_detections,
        coarse_rejected,
        coarse_refined_corners,
    ) {
        (true, Some(kept), Some(rejected), Some(refined)) => Some((kept, rejected, refined)),
        _ => None,
    };
    let band = match (band_detections, band_rejected, band_refined_corners) {
        (Some(kept), Some(rejected), Some(refined)) => Some((kept, rejected, refined)),
        _ => None,
    };
    let probation = match (
        replaced,
        probation_detections,
        probation_rejected,
        probation_refined_corners,
    ) {
        (false, Some(kept), Some(rejected), Some(refined)) => Some((kept, rejected, refined)),
        _ => None,
    };
    let (detections, rejected, refined_corners) =
        if recovery.is_none() && probation.is_none() && coarse.is_none() && band.is_none() {
            base
        } else {
            let TrackUpdateState {
                kept,
                corners,
                refined,
                rejected: rejected_scratch,
                detections: detections_pool,
                rejected_pool,
                refined_pool,
            } = state;
            let (detections, rejected, refined_corners) = &base;
            kept.clear();
            kept.extend_from_slice(&detections.detections.items);
            corners.clear();
            corners.extend_from_slice(&detections.subpixel.items);
            refined.clear();
            refined.extend_from_slice(&refined_corners.corners.items);
            rejected_scratch.clear();
            rejected_scratch.extend_from_slice(&rejected.items);
            if let Some((quads, extra, extra_rejected, extra_refined)) = &recovery {
                merge_new_detections(
                    TrackedDetectionsMut {
                        kept,
                        corners,
                        refined,
                        rejected: rejected_scratch,
                    },
                    TrackedDetections {
                        kept: &extra.detections.items,
                        corners: &extra.subpixel.items,
                        refined: &extra_refined.corners.items,
                        rejected: &extra_rejected.items,
                    },
                );
                mark_unreadable_tracks(&mut tracker, &quads.subpixel);
            }
            // The probation windows' new detections, after the recovery's.
            if let Some((extra, extra_rejected, extra_refined)) = &probation {
                merge_new_detections(
                    TrackedDetectionsMut {
                        kept,
                        corners,
                        refined,
                        rejected: rejected_scratch,
                    },
                    TrackedDetections {
                        kept: &extra.detections.items,
                        corners: &extra.subpixel.items,
                        refined: &extra_refined.corners.items,
                        rejected: &extra_rejected.items,
                    },
                );
            }
            if let Some((extra, extra_rejected, extra_refined)) = &coarse {
                merge_new_detections(
                    TrackedDetectionsMut {
                        kept,
                        corners,
                        refined,
                        rejected: rejected_scratch,
                    },
                    TrackedDetections {
                        kept: &extra.detections.items,
                        corners: &extra.subpixel.items,
                        refined: &extra_refined.corners.items,
                        rejected: &extra_rejected.items,
                    },
                );
            }
            // The full-resolution band's new detections, read from frame quads.
            if let Some((extra, extra_rejected, extra_refined)) = &band {
                let before = kept.len();
                merge_new_detections(
                    TrackedDetectionsMut {
                        kept,
                        corners,
                        refined,
                        rejected: rejected_scratch,
                    },
                    TrackedDetections {
                        kept: &extra.detections.items,
                        corners: &extra.subpixel.items,
                        refined: &extra_refined.corners.items,
                        rejected: &extra_rejected.items,
                    },
                );
                track
                    .lock_fine_seen()?
                    .extend(tracked_pairs(&kept[before..], &refined[before..]));
            }
            let (frame_width, frame_height) = (detections.frame_width, detections.frame_height);
            let marker_cells = detections.marker_cells;
            let merged = detections_pool.fill::<NodeError>(
                || Ok(Detections::default()),
                |out| {
                    out.frame_width = frame_width;
                    out.frame_height = frame_height;
                    out.marker_cells = marker_cells;
                    out.detections.items.clear();
                    out.detections.items.extend_from_slice(kept);
                    out.subpixel.items.clear();
                    out.subpixel.items.extend_from_slice(corners);
                    Ok(())
                },
            )?;
            let merged_rejected = rejected_pool.fill::<NodeError>(
                || Ok(RejectedMarkers::default()),
                |out| {
                    out.items.clear();
                    out.items.extend_from_slice(rejected_scratch);
                    Ok(())
                },
            )?;
            let merged_refined = refined_pool.fill::<NodeError>(
                || Ok(RefinedCorners::default()),
                |out| {
                    out.corners.items.clear();
                    out.corners.items.extend_from_slice(refined);
                    Ok(())
                },
            )?;
            (merged, merged_rejected, merged_refined)
        };
    tracker.update(tracked_pairs(
        &detections.detections.items,
        &refined_corners.corners.items,
    ));
    let mut seen = track.lock_fine_seen()?;
    tracker.mark_full_res_sightings(seen.iter().copied(), FINE_RELEASE_SIDE);
    seen.clear();
    Ok((detections, rejected, refined_corners))
}
