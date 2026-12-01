//! Tag tracks across frames and the search plan of each frame: which frames
//! search the whole image and which only windows around predicted tags.
//!
//! [`TagTracker`] is the state half of tracked tag detection; the detector
//! half, which runs the ArUco/AprilTag stages on the plan, is
//! `eidos_detectors::aruco::TrackedTagDetector`. Per frame:
//!
//! 1. [`TagTracker::plan_frame`] decides between a full search and a tracked
//!    frame, and for a tracked frame fills [`TagTracker::rois`] with one
//!    window per live track around its predicted corners;
//! 2. the detector searches the plan;
//! 3. [`TagTracker::update`] matches the frame's detections to the tracks,
//!    starts tracks for new tags and ages the tracks it did not see.
//!
//! # Full-search schedule
//!
//! A frame is a full search ([`FullSearchReason`]) when it is the first
//! frame or the first after [`TagTracker::reset`], when
//! [`TagTrackerConfig::full_search_every`] frames have passed since the last
//! full search, after a track loss (see below), when the frame changed by more than
//! [`TagTrackerConfig::change_threshold`] (the caller measures it, for
//! example with [`FrameChangeCue`]), and when
//! [`TagTracker::request_full_search`] asked for one. Every other frame is
//! tracked; a tracked frame with no live track searches nothing.
//!
//! # Track loss
//!
//! With [`LossSearch::Recover`] (the default) a track the tracked pass
//! misses is recovered in stages instead of with a full search:
//!
//! 1. the same frame, the detector searches a widened window around it
//!    ([`TagTracker::fill_recovery_rois`]: `recovery_margin_scale` times its
//!    margin), the other tracks keeping their windows;
//! 2. a track still missed keeps the widened window, growing per miss, on
//!    the next frames;
//! 3. a full search follows only the tracked frame on which the track
//!    reaches `loss_full_search_after` (K) consecutive *blind* misses: a
//!    miss on which the recovery window held a candidate quad at the
//!    prediction that did not decode ([`TagTracker::mark_unreadable`]) is
//!    not blind, since full search would read the same pixels and fail on
//!    the same quad; nor is a miss on a full search. A blind miss escalates
//!    only on a frame whose change measure reaches `loss_escalation_change`
//!    (12): on a still frame a tag cannot have escaped its window, and its
//!    dormant window keeps looking;
//! 4. a missed track whose prediction leaves the frame ends at once
//!    (`end_tracks_leaving_frame`);
//! 5. otherwise the missed track stays, dormant, for `max_missed_frames`
//!    (12): its window (widened for the first `margin_growth_misses`
//!    misses, then the normal margin grown that far, its prediction held
//!    after `prediction_horizon_frames`) is searched every tracked frame, so a tag
//!    full search itself lost for a few frames is found again the frame it
//!    is back, without waiting for a full search. The full search of step 3
//!    happens once per loss, not on every later miss.
//!
//! [`LossSearch::NextFrame`] (a full search after every miss) and
//! [`LossSearch::SameFrame`] (the missed frame again in full) remain.
//!
//! # Prediction and windows
//!
//! Each track keeps its last corners (full-frame pixels, as reported) and a
//! per-corner velocity in pixels per frame, from its last two sightings.
//! With [`PredictionMode::ConstantVelocity`] the predicted corners are the
//! last corners moved by the velocity (scaled by `velocity_damping`) times
//! the frames since the last sighting; with
//! [`PredictionMode::ConstantPosition`] they are the last corners. A track's
//! window is the bounding box of its last and predicted corners grown by
//! `roi_margin` (times one plus the frames the track has been missed, up to
//! `margin_growth_misses`),
//! `roi_margin_side` times the tag's mean side and `roi_margin_velocity`
//! times the predicted corner travel, clipped to the frame.
//!
//! # Guarantees
//!
//! Tracking never invents a tag: a tracked frame searches a subset of the
//! frame with the full-search stages, so (with the detector's interior
//! rule, see `TrackedTagDetector`) every tracked detection is one full
//! search reports on that frame. What tracking can lose:
//!
//! - a tag that moved outside its window: with [`LossSearch::Recover`] it
//!   is found the same frame when it is inside the recovery window, and
//!   otherwise missed that frame and found by the full search of the next
//!   (K = 1, the default): a tag full search keeps finding is missed for
//!   at most one frame. The exception is a miss that an unreadable quad at
//!   the prediction excused while the tag itself was elsewhere; with K > 1
//!   a tag outside its recovery window can be missed up to K frames.
//!   [`LossSearch::NextFrame`] and [`LossSearch::SameFrame`] miss it at most
//!   one frame, or never;
//! - a tag that appeared away from every window: it is found by the next
//!   full search, at most `full_search_every - 1` frames after it appeared
//!   (sooner when the change cue or a loss triggers one, or when it appears
//!   inside another tag's window);
//! - tags beyond [`TagTrackerConfig::max_tracks`]: they are reported on full
//!   frames but not tracked ([`TrackUpdate::overflow`]).
//!
//! # Allocation
//!
//! The track table and the window list are allocated once in
//! [`TagTracker::new`] with room for `max_tracks`; tracks appearing and
//! disappearing never allocate.

use eidos_aruco::PointF;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::LumaRows;

use crate::PredictionMode;

/// When a missed track brings on a full search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LossSearch {
    /// A missed track does not change the schedule.
    Off,
    /// The frame after a missed track is a full search: a tag full search
    /// keeps finding is missed for at most one frame.
    NextFrame,
    /// The detector repeats a frame with a missed track as a full search:
    /// no frame misses a tag full search finds, at the cost of two passes
    /// on that frame.
    SameFrame,
    /// Staged recovery, the default: the detector re-searches a widened
    /// window around each missed track on the same frame
    /// ([`TagTracker::fill_recovery_rois`], `recovery_margin_scale`), the
    /// other tracks keeping their windows; a track still missed keeps a
    /// window that grows per miss on the next frames. A full search follows
    /// only once a track has been missed `loss_full_search_after`
    /// consecutive tracked frames. A track whose prediction leaves the
    /// frame ends without one (`end_tracks_leaving_frame`).
    #[default]
    Recover,
}

/// The tracker's schedule, prediction and windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagTrackerConfig {
    /// A full search at least every this many frames (`N`): new tags are
    /// found at most `N - 1` frames after they appear. 1 searches every
    /// frame in full; 0 is read as 1.
    pub full_search_every: u32,
    /// Most tracks held; detections past it are reported but not tracked.
    pub max_tracks: usize,
    /// Window margin around the predicted corners, in full-frame pixels,
    /// times one plus the frames the track has been missed.
    pub roi_margin: f32,
    /// Window margin as a fraction of the tag's mean side.
    pub roi_margin_side: f32,
    /// Window margin as a fraction of the predicted corner travel since the
    /// last sighting.
    pub roi_margin_velocity: f32,
    /// A track missed on more than this many consecutive frames is dropped;
    /// until then it keeps its window (grown, see `roi_margin`), so a tag
    /// that full search itself loses for a few frames is found again the
    /// frame it is back, without waiting for a full search.
    pub max_missed_frames: u32,
    /// The window margin grows per miss for at most this many misses, and
    /// [`LossSearch::Recover`]'s widened window applies for those misses;
    /// a track missed longer keeps that window.
    pub margin_growth_misses: u32,
    /// Constant-velocity prediction extrapolates at most this many frames
    /// past the last sighting.
    pub prediction_horizon_frames: u32,
    /// [`LossSearch::Recover`]: a blind miss brings on its full search only
    /// on a frame whose change measure ([`FrameChangeCue`]) is at least this
    /// (the camera or scene moved, so a tag may have left its window); on a
    /// still frame the tag cannot have escaped and the dormant window keeps
    /// looking. 0 escalates on every blind miss; the default, 12, is above
    /// the 36h11 test recording's median change (9).
    pub loss_escalation_change: f32,
    /// Whether and when a missed track brings on a full search.
    pub loss_search: LossSearch,
    /// [`LossSearch::Recover`]: the recovery window's margin as a multiple
    /// of the track's normal margin (which already grows per miss).
    pub recovery_margin_scale: f32,
    /// [`LossSearch::Recover`]: a full search follows the tracked frame on
    /// which a track reaches this many consecutive misses (its recovery
    /// search failed too); 0 never escalates.
    pub loss_full_search_after: u32,
    /// [`LossSearch::Recover`]: a missed track whose predicted centre is
    /// outside the frame, or whose predicted box lies less than half inside
    /// it, ends at once instead of being searched for.
    pub end_tracks_leaving_frame: bool,
    /// A frame whose change measure (mean absolute grey difference of
    /// sampled pixels, [`FrameChangeCue`]) exceeds this is a full search;
    /// 0 turns the cue off.
    pub change_threshold: f32,
    /// How tracks are predicted.
    pub prediction: PredictionMode,
    /// Velocity scale in `[0, 1]` for [`PredictionMode::ConstantVelocity`].
    pub velocity_damping: f32,
    /// A detection matches a track of its id when its centre is within this
    /// many tag sides (plus the track's margin) of the predicted centre.
    pub match_distance_sides: f32,
    /// Incremental horizontal band-sliced discovery count:
    /// - `0` or `1` (default): legacy monolithic full-frame search every
    ///   `full_search_every` frames (and on start, frame-change, or track-loss
    ///   escalation).
    /// - `>= 2` (e.g. `4`, `6`, or `8`): suppresses startup, periodic,
    ///   change-cue, and tag-loss monolithic full-frame searches; instead,
    ///   each frame runs fast tracked relock plus ONE overlapping horizontal
    ///   discovery strip so full-FOV discovery completes every
    ///   `discovery_slices` frames while flattening worst-case `MAX` frame
    ///   latency (`P50 ≈ P90 ≈ P99 ≈ MAX`). Explicit
    ///   [`TagTracker::request_full_search`] calls still trigger a full search.
    pub discovery_slices: u8,
    /// Upper bound on novel candidate quads decoded per incremental discovery
    /// slice when `discovery_slices >= 2` (`0` = unlimited; default `32`).
    /// Keeps worst-case per-frame decode latency strictly bounded even on
    /// cluttered textured scenes.
    pub max_discovery_quads_per_slice: u16,
}

impl TagTrackerConfig {
    /// Full search every 8 frames, 32 tracks, constant velocity (at most 3
    /// frames ahead), a window margin of 16 px + half a side + 0.75 of the
    /// predicted travel, growing over 3 misses, staged recovery, a missed
    /// track kept (dormant) for 12 frames, the change cue at 24 grey
    /// levels.
    pub const DEFAULT: Self = Self {
        full_search_every: 8,
        max_tracks: 32,
        roi_margin: 16.0,
        roi_margin_side: 0.5,
        roi_margin_velocity: 0.75,
        max_missed_frames: 12,
        margin_growth_misses: 3,
        prediction_horizon_frames: 3,
        loss_escalation_change: 12.0,
        loss_search: LossSearch::Recover,
        recovery_margin_scale: 2.0,
        loss_full_search_after: 1,
        end_tracks_leaving_frame: true,
        change_threshold: 24.0,
        prediction: PredictionMode::ConstantVelocity,
        velocity_damping: 1.0,
        match_distance_sides: 1.0,
        discovery_slices: 0,
        max_discovery_quads_per_slice: 32,
    };

    /// Tight velocity-adaptive tracking preset for high-FPS streams: tracks up
    /// to 64 concurrent tags (handling dense 30–64 tag calibration boards with
    /// zero overflow or per-frame allocation), uses a compact window margin
    /// (`10 px + 0.12 * side + 1.0 * travel`) around the last and predicted
    /// corners so steady or constant-velocity tags search ~2.4x fewer ROI
    /// pixels, lowers scheduled full-search cadence to every 24 frames (3x less
    /// amortized full-frame overhead), requires 3 consecutive blind misses
    /// before escalating to a full search (preventing single-tag flicker
    /// cascades on dense multi-tag boards), and retains dormant tracks for 6
    /// frames while [`LossSearch::Recover`] (`recovery_margin_scale: 3.0`)
    /// immediately widens on the same frame if a tag accelerates abruptly.
    pub const FAST_TRACK: Self = Self {
        full_search_every: 24,
        max_tracks: 64,
        max_missed_frames: 6,
        loss_full_search_after: 3,
        roi_margin: 10.0,
        roi_margin_side: 0.12,
        roi_margin_velocity: 1.0,
        recovery_margin_scale: 3.0,
        ..Self::DEFAULT
    };
}

impl Default for TagTrackerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Why a frame is a full search.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FullSearchReason {
    /// The first frame, or the first after a reset.
    Start,
    /// `full_search_every` frames since the last full search.
    Schedule,
    /// A track was missed on the previous frame, or on this frame's tracked
    /// pass ([`LossSearch::SameFrame`]).
    TrackLost,
    /// The frame changed more than `change_threshold`.
    FrameChange,
    /// [`TagTracker::request_full_search`].
    Requested,
}

impl FullSearchReason {
    /// Every reason, in report order.
    pub const ALL: [Self; 5] = [
        Self::Start,
        Self::Schedule,
        Self::TrackLost,
        Self::FrameChange,
        Self::Requested,
    ];

    /// Stable snake-case name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Schedule => "schedule",
            Self::TrackLost => "track_lost",
            Self::FrameChange => "frame_change",
            Self::Requested => "requested",
        }
    }
}

/// The plan of one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FramePlan {
    /// Index of the frame (counted by [`TagTracker::plan_frame`]).
    pub frame: u64,
    /// `Some` for a full search, with its reason; `None` for a tracked frame,
    /// which searches [`TagTracker::rois`].
    pub full_search: Option<FullSearchReason>,
}

/// One tracked tag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagTrack {
    /// Stable track number, unique for the tracker's lifetime.
    pub key: u64,
    pub id: u32,
    /// Corners at the last sighting, full-frame pixels, marker order.
    pub corners: [PointF; 4],
    /// Per-corner velocity, pixels per frame.
    pub velocity: [PointF; 4],
    /// Frame of the last sighting.
    pub last_seen: u64,
    /// Frame the track started.
    pub first_seen: u64,
    /// Frames the track was seen.
    pub hits: u32,
    /// Consecutive frames the track was searched for and not seen.
    pub missed: u32,
    /// Of those, the frames on which no unreadable candidate quad sat at
    /// its prediction ([`TagTracker::mark_unreadable`]): the misses that
    /// count toward a recovery full search.
    pub blind: u32,
    /// The last full-search frame that saw the track did not find it at the
    /// mask offset: its sightings are window-offset only, so the full-search
    /// window pass searches it ([`TagTracker::retain_window_only_rois`]).
    pub window_only: bool,
    /// A sighting came through a full-resolution quad the level did not
    /// read ([`TagTracker::mark_full_res_sightings`]): the detector also
    /// searches the track's windows on the frame itself, until the tag
    /// grows past the release side or the track ends.
    pub full_res: bool,
}

impl TagTrack {
    /// Mean side length of the last corners.
    pub fn side(&self) -> f32 {
        mean_side(&self.corners)
    }

    /// Centre of the last corners.
    pub fn centre(&self) -> PointF {
        centre(&self.corners)
    }
}

/// A track's search window on a tracked frame, full-frame pixels,
/// half-open `[x0, x1) x [y0, y1)`, inside the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackRoi {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    /// Index of the track in [`TagTracker::tracks`].
    pub track: usize,
}

/// What [`TagTracker::update`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackUpdate {
    /// Detections matched to a live track.
    pub matched: usize,
    /// Tracks started for detections no track matched.
    pub started: usize,
    /// Tracks searched for and not seen this frame (kept or dropped).
    pub missed: usize,
    /// Tracks dropped (missed more than `max_missed_frames`).
    pub dropped: usize,
    /// Detections not tracked because the table was full.
    pub overflow: usize,
    /// Missed tracks ended because their prediction left the frame.
    pub left_frame: usize,
}

/// Tag tracks and the full-search schedule; see the module docs.
#[derive(Clone, Debug)]
pub struct TagTracker {
    config: TagTrackerConfig,
    tracks: Vec<TagTrack>,
    /// Per-track flags of the current update: matched this frame.
    matched: Vec<bool>,
    /// Per-track flags of the current frame: an unreadable candidate quad
    /// sat at the prediction.
    unreadable: Vec<bool>,
    rois: Vec<TrackRoi>,
    /// Frames planned so far; the next plan's index.
    next_frame: u64,
    last_full: Option<u64>,
    pending: Option<FullSearchReason>,
    next_key: u64,
    /// Change measure of the current frame.
    change: Option<f32>,
    /// Plan of the frame being processed.
    plan: FramePlan,
    /// Full-frame size of the current frame.
    frame_size: (f32, f32),
}

impl TagTracker {
    pub fn new(config: TagTrackerConfig) -> Self {
        let capacity = config.max_tracks;
        Self {
            config,
            tracks: Vec::with_capacity(capacity),
            matched: Vec::with_capacity(capacity),
            unreadable: Vec::with_capacity(capacity),
            rois: Vec::with_capacity(capacity),
            next_frame: 0,
            last_full: None,
            pending: None,
            next_key: 0,
            change: None,
            plan: FramePlan::default(),
            frame_size: (0.0, 0.0),
        }
    }

    pub fn config(&self) -> TagTrackerConfig {
        self.config
    }

    /// Drops every track; the next frame is a full search
    /// ([`FullSearchReason::Start`]). Keeps the allocations.
    pub fn reset(&mut self) {
        self.tracks.clear();
        self.matched.clear();
        self.unreadable.clear();
        self.rois.clear();
        self.last_full = None;
        self.pending = None;
    }

    /// Makes the next planned frame a full search.
    pub fn request_full_search(&mut self) {
        self.add_pending(FullSearchReason::Requested);
    }

    /// Updates [`TagTrackerConfig::discovery_slices`] in place.
    pub fn set_discovery_slices(&mut self, slices: u8) {
        self.config.discovery_slices = slices;
    }

    /// Updates [`TagTrackerConfig::max_discovery_quads_per_slice`] in place.
    pub fn set_max_discovery_quads_per_slice(&mut self, max_quads: u16) {
        self.config.max_discovery_quads_per_slice = max_quads;
    }

    /// Whether incremental horizontal band-sliced discovery is active
    /// (`discovery_slices >= 2`).
    #[inline]
    pub fn sliced_discovery_enabled(&self) -> bool {
        self.config.discovery_slices >= 2
    }

    fn add_pending(&mut self, reason: FullSearchReason) {
        self.pending = Some(self.pending.map_or(reason, |pending| pending.min(reason)));
    }

    /// Live tracks.
    pub fn tracks(&self) -> &[TagTrack] {
        &self.tracks
    }

    /// Windows of the current tracked frame (empty on a full search).
    pub fn rois(&self) -> &[TrackRoi] {
        &self.rois
    }

    /// Plan of the frame being processed.
    pub fn plan(&self) -> FramePlan {
        self.plan
    }

    /// Records the frame's measured change cue after [`Self::plan_frame`] was
    /// called with `None` (used when `direct_relock` defers the whole-frame
    /// change-cue scan until a track misses).
    pub fn set_change(&mut self, change: Option<f32>) {
        self.change = change;
    }

    /// Whether [`Self::plan_frame`] would plan the next frame as a full
    /// search for this `change` measure, without planning it. A full search
    /// that is due without the change measure (a start, the schedule, a
    /// request or a loss) is due whatever the measure: the measure only adds
    /// a reason.
    pub fn full_search_due(&self, change: Option<f32>) -> bool {
        if self.sliced_discovery_enabled() {
            return self.pending.is_some();
        }
        let frame = self.next_frame;
        let threshold = self.config.change_threshold;
        let every = u64::from(self.config.full_search_every.max(1));
        self.pending.is_some()
            || match self.last_full {
                None => true,
                Some(last) => frame.saturating_sub(last) >= every,
            }
            || (threshold > 0.0 && change.is_some_and(|change| change > threshold))
    }

    /// Plans the next frame of a `frame_width` x `frame_height` stream.
    /// `change` is the frame's change measure (see
    /// [`TagTrackerConfig::change_threshold`]), `None` when unknown.
    #[inline(never)]
    pub fn plan_frame(
        &mut self,
        frame_width: u32,
        frame_height: u32,
        change: Option<f32>,
    ) -> FramePlan {
        let frame = self.next_frame;
        self.next_frame += 1;
        self.frame_size = (frame_width as f32, frame_height as f32);
        self.change = change;
        let threshold = self.config.change_threshold;
        let every = u64::from(self.config.full_search_every.max(1));
        // Every reason that applies; the report names the first in
        // `FullSearchReason` order.
        let mut reason = self.pending.take();
        if !self.sliced_discovery_enabled() {
            let mut add = |found: FullSearchReason| {
                reason = Some(reason.map_or(found, |reason| reason.min(found)));
            };
            match self.last_full {
                None => add(FullSearchReason::Start),
                Some(last) if frame.saturating_sub(last) >= every => {
                    add(FullSearchReason::Schedule)
                }
                Some(_) => {}
            }
            if threshold > 0.0 && change.is_some_and(|change| change > threshold) {
                add(FullSearchReason::FrameChange);
            }
        }
        self.plan = FramePlan {
            frame,
            full_search: reason,
        };
        self.rois.clear();
        if reason.is_some() {
            self.last_full = Some(frame);
        } else {
            self.fill_rois(frame, frame_width as f32, frame_height as f32);
        }
        self.plan
    }

    /// Windows of the tracks as the current frame's tracked pass would
    /// search them, whatever the frame's plan: the previous frame's tracks
    /// predicted to the current frame. Used on full-search frames by the
    /// window pass that keeps a held tag from dropping out on them.
    /// Replaces [`Self::rois`]; no allocation.
    pub fn fill_predicted_rois(&mut self) -> usize {
        self.rois.clear();
        let (width, height) = self.frame_size;
        self.fill_rois(self.plan.frame, width, height);
        self.rois.len()
    }

    /// Keeps only the windows of tracks whose sightings are window-offset
    /// only ([`TagTrack::window_only`]) among [`Self::rois`]; returns how
    /// many remain. No allocation.
    pub fn retain_window_only_rois(&mut self) -> usize {
        let tracks = &self.tracks;
        self.rois.retain(|roi| tracks[roi.track].window_only);
        self.rois.len()
    }

    /// Replaces [`Self::rois`] with tight windows of the window-only tracks
    /// ([`TagTrack::window_only`]): the box of the predicted and last corners
    /// grown by `margin` full-frame pixels, clipped to the frame. Unlike the
    /// tracked windows it has no side or velocity term, which is most of a
    /// window's area. Returns the number of windows. No allocation.
    pub fn fill_tight_window_rois(&mut self, margin: f32) -> usize {
        self.rois.clear();
        let (width, height) = self.frame_size;
        let margin = finite(margin).max(0.0);
        for index in 0..self.tracks.len() {
            let track = &self.tracks[index];
            if !track.window_only {
                continue;
            }
            let predicted = self.predicted_corners(track, self.plan.frame);
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for p in predicted.iter().chain(&track.corners) {
                x0 = x0.min(p.x);
                y0 = y0.min(p.y);
                x1 = x1.max(p.x);
                y1 = y1.max(p.y);
            }
            let roi = TrackRoi {
                x0: (x0 - margin).max(0.0),
                y0: (y0 - margin).max(0.0),
                x1: (x1 + margin + 1.0).min(width),
                y1: (y1 + margin + 1.0).min(height),
                track: index,
            };
            if roi.x1 > roi.x0 && roi.y1 > roi.y0 {
                self.rois.push(roi);
            }
        }
        self.rois.len()
    }

    /// Marks every track sighted on the current tracked frame window-only:
    /// a window-offset sighting is not yet confirmed by a full search. Call
    /// after [`Self::update`] on a tracked frame. No allocation.
    pub fn mark_tracked_sightings(&mut self) {
        let frame = self.plan.frame;
        for track in &mut self.tracks {
            if track.last_seen == frame {
                track.window_only = true;
            }
        }
    }

    /// Sets [`TagTrack::window_only`] of every track sighted on the current
    /// full-search frame: true unless `full` (the frame's full-search
    /// detections, before the window pass) reports the track. Call after
    /// [`Self::update`] on a full-search frame. No allocation.
    #[cold]
    #[inline(never)]
    pub fn mark_window_only<I>(&mut self, full: I)
    where
        I: IntoIterator<Item = (u32, [PointF; 4])> + Clone,
    {
        let frame = self.plan.frame;
        for index in 0..self.tracks.len() {
            if self.tracks[index].last_seen != frame {
                continue;
            }
            let found = self.found_in(&self.tracks[index], full.clone());
            self.tracks[index].window_only = !found;
        }
    }

    /// Sets [`TagTrack::full_res`] of every track sighted on the current
    /// frame through one of `sightings` (detections read from
    /// full-resolution quads), and clears it once a held track's mean side
    /// reaches `release_side`. Call after [`Self::update`]. No allocation.
    #[cold]
    #[inline(never)]
    pub fn mark_full_res_sightings<I>(&mut self, sightings: I, release_side: f32)
    where
        I: IntoIterator<Item = (u32, [PointF; 4])> + Clone,
    {
        let frame = self.plan.frame;
        for index in 0..self.tracks.len() {
            if self.tracks[index].last_seen != frame {
                continue;
            }
            let track = &self.tracks[index];
            if !track.full_res {
                if self.found_in(track, sightings.clone()) {
                    self.tracks[index].full_res = true;
                }
            } else if track.side() >= release_side {
                self.tracks[index].full_res = false;
            }
        }
    }

    /// Turns the current frame into a full search after its tracked pass
    /// (for [`LossSearch::SameFrame`]); the detector then searches it in
    /// full and passes those detections to [`Self::update`].
    pub fn escalate_to_full_search(&mut self, reason: FullSearchReason) {
        self.plan.full_search = Some(reason);
        self.last_full = Some(self.plan.frame);
        self.rois.clear();
    }

    /// Predicted corners of `track` at `frame`.
    pub fn predicted_corners(&self, track: &TagTrack, frame: u64) -> [PointF; 4] {
        // Constant velocity no further than `prediction_horizon_frames`
        // past the last sighting: a track missed for longer waits near it.
        let horizon = u64::from(self.config.prediction_horizon_frames.max(1));
        let gap = (frame.saturating_sub(track.last_seen).min(horizon) as u32) as f32;
        match self.config.prediction {
            PredictionMode::ConstantPosition => track.corners,
            PredictionMode::ConstantVelocity => {
                let scale = gap * damping(self.config.velocity_damping);
                core::array::from_fn(|k| PointF {
                    x: track.corners[k].x + track.velocity[k].x * scale,
                    y: track.corners[k].y + track.velocity[k].y * scale,
                })
            }
        }
    }

    /// Margin of `track`'s window at `frame`, full-frame pixels.
    fn margin(&self, track: &TagTrack, predicted: &[PointF; 4]) -> f32 {
        let travel_sq = predicted
            .iter()
            .zip(&track.corners)
            .map(|(p, c)| distance_sq(*p, *c))
            .fold(0.0f32, f32::max);
        let travel = if travel_sq > 0.0 {
            travel_sq.sqrt()
        } else {
            0.0
        };
        let config = self.config;
        let growth = track.missed.min(config.margin_growth_misses);
        finite(config.roi_margin) * (1.0 + growth as f32)
            + finite(config.roi_margin_side) * track.side()
            + finite(config.roi_margin_velocity) * travel
    }

    fn fill_rois(&mut self, frame: u64, width: f32, height: f32) {
        self.frame_size = (width, height);
        let recover = self.config.loss_search == LossSearch::Recover;
        let recovery_scale = finite(self.config.recovery_margin_scale).max(1.0);
        for index in 0..self.tracks.len() {
            // With staged recovery a missed track keeps its widened window.
            let missed = self.tracks[index].missed;
            let scale = if recover && missed > 0 && missed <= self.config.margin_growth_misses {
                recovery_scale
            } else {
                1.0
            };
            if let Some(roi) = self.roi_for(index, frame, scale) {
                self.rois.push(roi);
            }
        }
    }

    /// Window of track `index` at `frame`: its last and predicted corners
    /// grown by `scale` times its margin, clipped to the frame.
    fn roi_for(&self, index: usize, frame: u64, scale: f32) -> Option<TrackRoi> {
        let track = &self.tracks[index];
        let (width, height) = self.frame_size;
        let predicted = self.predicted_corners(track, frame);
        let margin = self.margin(track, &predicted) * scale;
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in predicted.iter().chain(&track.corners) {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        let roi = TrackRoi {
            x0: (x0 - margin).max(0.0),
            y0: (y0 - margin).max(0.0),
            x1: (x1 + margin + 1.0).min(width),
            y1: (y1 + margin + 1.0).min(height),
            track: index,
        };
        (roi.x1 > roi.x0 && roi.y1 > roi.y0).then_some(roi)
    }

    /// Whether `track`'s prediction at the current frame has left the frame:
    /// its centre is outside, or less than half of its box is inside.
    pub fn leaving_frame(&self, track: &TagTrack) -> bool {
        let (width, height) = self.frame_size;
        let predicted = self.predicted_corners(track, self.plan.frame);
        let c = centre(&predicted);
        if !(c.x >= 0.0 && c.y >= 0.0 && c.x < width && c.y < height) {
            return true;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in &predicted {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        let area = (x1 - x0).max(1.0) * (y1 - y0).max(1.0);
        let inside =
            (x1.min(width) - x0.max(0.0)).max(0.0) * (y1.min(height) - y0.max(0.0)).max(0.0);
        inside < 0.5 * area
    }

    /// Whether `track` has a matching detection among `detections` on the
    /// current frame.
    fn found_in<I>(&self, track: &TagTrack, detections: I) -> bool
    where
        I: IntoIterator<Item = (u32, [PointF; 4])>,
    {
        let predicted = self.predicted_corners(track, self.plan.frame);
        let gate = self.gate(track, &predicted);
        let expected = centre(&predicted);
        detections
            .into_iter()
            .any(|(id, corners)| id == track.id && distance(centre(&corners), expected) <= gate)
    }

    /// Predicted centre and mean side of track `index` on the current frame.
    pub fn predicted_centre_side(&self, index: usize) -> Option<(PointF, f32)> {
        let track = self.tracks.get(index)?;
        let predicted = self.predicted_corners(track, self.plan.frame);
        Some((centre(&predicted), mean_side(&predicted)))
    }

    /// Records that track `index`'s recovery window holds a candidate quad
    /// at its prediction that did not decode or validate: full search sees
    /// the same quad with the same pixels and fails on it too, so this miss
    /// does not count toward `loss_full_search_after`. Cleared by
    /// [`Self::update`].
    pub fn mark_unreadable(&mut self, index: usize) {
        if index < self.tracks.len() {
            if self.unreadable.len() < self.tracks.len() {
                self.unreadable.resize(self.tracks.len(), false);
            }
            self.unreadable[index] = true;
        }
    }

    /// [`LossSearch::Recover`]: replaces [`Self::rois`] with a widened
    /// window (`recovery_margin_scale` times the normal margin) for every
    /// track with no match among `detections` (the tracked pass's), except
    /// tracks leaving the frame when `end_tracks_leaving_frame` is set.
    /// Returns the number of windows; the detector searches them and adds
    /// their detections before [`Self::update`]. No allocation.
    pub fn fill_recovery_rois<I>(&mut self, detections: I) -> usize
    where
        I: IntoIterator<Item = (u32, [PointF; 4])> + Clone,
    {
        self.rois.clear();
        let scale = finite(self.config.recovery_margin_scale).max(1.0);
        for index in 0..self.tracks.len() {
            let track = &self.tracks[index];
            if self.found_in(track, detections.clone()) {
                continue;
            }
            // A track already missed searched its window in the tracked pass
            // (grown by `margin_growth_misses`): the retry is that same
            // window, unwidened.
            let scale = if track.missed > 0 { 1.0 } else { scale };
            if self.config.end_tracks_leaving_frame && self.leaving_frame(track) {
                continue;
            }
            if let Some(roi) = self.roi_for(index, self.plan.frame, scale) {
                self.rois.push(roi);
            }
        }
        self.rois.len()
    }

    /// Whether every live track has a matching detection among `detections`
    /// (`(id, corners)`, full-frame pixels, marker order) on the current
    /// frame. Changes nothing; [`LossSearch::SameFrame`] uses it to decide
    /// on a full pass before [`Self::update`].
    pub fn all_tracks_found<I>(&self, detections: I) -> bool
    where
        I: IntoIterator<Item = (u32, [PointF; 4])> + Clone,
    {
        self.tracks
            .iter()
            .all(|track| self.found_in(track, detections.clone()))
    }

    fn gate(&self, track: &TagTrack, predicted: &[PointF; 4]) -> f32 {
        finite(self.config.match_distance_sides) * track.side() + self.margin(track, predicted)
    }

    /// Matches the current frame's detections (`(id, corners)`, full-frame
    /// pixels, marker order) to the tracks: each detection takes the
    /// nearest unmatched track of its id whose predicted centre is within
    /// the gate, else starts a track. Tracks not seen are missed and, past
    /// `max_missed_frames`, dropped; with [`LossSearch::NextFrame`] a miss
    /// makes the next frame a full search. No allocation.
    pub fn update<I>(&mut self, detections: I) -> TrackUpdate
    where
        I: IntoIterator<Item = (u32, [PointF; 4])>,
    {
        let frame = self.plan.frame;
        let mut update = TrackUpdate::default();
        let known = self.tracks.len();
        self.matched.clear();
        self.matched.resize(known, false);
        for (id, corners) in detections {
            self.update_detection(frame, known, id, corners, &mut update);
        }
        if update.matched < known {
            self.age_unmatched_tracks(&mut update);
        }
        self.unreadable.clear();
        self.rois.clear();
        update
    }

    #[inline(never)]
    fn update_detection(
        &mut self,
        frame: u64,
        known: usize,
        id: u32,
        corners: [PointF; 4],
        update: &mut TrackUpdate,
    ) {
        let observed = centre(&corners);
        let mut best: Option<(usize, f32)> = None;
        for index in 0..known {
            if self.matched[index] || self.tracks[index].id != id {
                continue;
            }
            let track = &self.tracks[index];
            let predicted = self.predicted_corners(track, frame);
            let d_sq = distance_sq(observed, centre(&predicted));
            let gate = self.gate(track, &predicted);
            if d_sq <= gate * gate && best.is_none_or(|(_, b_sq)| d_sq < b_sq) {
                best = Some((index, d_sq));
            }
        }
        match best {
            Some((index, _)) => {
                self.matched[index] = true;
                let track = &mut self.tracks[index];
                let gap_u32 = frame
                    .saturating_sub(track.last_seen)
                    .clamp(1, u64::from(u32::MAX)) as u32;
                track.velocity = if gap_u32 == 1 {
                    core::array::from_fn(|k| PointF {
                        x: corners[k].x - track.corners[k].x,
                        y: corners[k].y - track.corners[k].y,
                    })
                } else {
                    let inv_gap = 1.0 / gap_u32 as f32;
                    core::array::from_fn(|k| PointF {
                        x: (corners[k].x - track.corners[k].x) * inv_gap,
                        y: (corners[k].y - track.corners[k].y) * inv_gap,
                    })
                };
                track.corners = corners;
                track.last_seen = frame;
                track.hits += 1;
                track.missed = 0;
                track.blind = 0;
                update.matched += 1;
            }
            None if self.tracks.len() < self.config.max_tracks => {
                self.tracks.push(TagTrack {
                    key: self.next_key,
                    id,
                    corners,
                    velocity: [PointF::default(); 4],
                    last_seen: frame,
                    first_seen: frame,
                    hits: 1,
                    missed: 0,
                    blind: 0,
                    window_only: false,
                    full_res: false,
                });
                self.next_key += 1;
                update.started += 1;
            }
            None => update.overflow += 1,
        }
    }

    #[cold]
    #[inline(never)]
    fn age_unmatched_tracks(&mut self, update: &mut TrackUpdate) {
        // Age the tracks that were not seen; drop in place, keeping order.
        let max_missed = self.config.max_missed_frames;
        let recover = self.config.loss_search == LossSearch::Recover;
        let tracked_frame = self.plan.full_search.is_none();
        let escalate_after = self.config.loss_full_search_after;
        let moved = {
            let gate = finite(self.config.loss_escalation_change);
            gate <= 0.0 || self.change.is_none_or(|change| change >= gate)
        };
        let mut escalate = false;
        let mut index = 0;
        let mut kept = 0;
        while index < self.tracks.len() {
            let seen = self.matched.get(index).copied().unwrap_or(true);
            let mut keep = true;
            if !seen {
                update.missed += 1;
                if recover
                    && self.config.end_tracks_leaving_frame
                    && self.leaving_frame(&self.tracks[index])
                {
                    keep = false;
                    update.left_frame += 1;
                    update.dropped += 1;
                } else {
                    let unreadable = self.unreadable.get(index).copied().unwrap_or(false);
                    let track = &mut self.tracks[index];
                    track.missed += 1;
                    // A miss on a full search needs no second one: full
                    // search did not see the tag either; nor does a miss on
                    // an unreadable quad at the prediction.
                    if tracked_frame && !unreadable {
                        track.blind += 1;
                    }
                    if recover
                        && tracked_frame
                        && escalate_after > 0
                        && track.blind == escalate_after
                        && moved
                    {
                        escalate = true;
                    }
                    if track.missed > max_missed {
                        keep = false;
                        update.dropped += 1;
                    }
                }
            }
            if keep {
                if kept != index {
                    self.tracks.swap(kept, index);
                }
                kept += 1;
            }
            index += 1;
        }
        self.tracks.truncate(kept);
        if !self.sliced_discovery_enabled()
            && ((update.missed > 0 && self.config.loss_search == LossSearch::NextFrame) || escalate)
        {
            self.add_pending(FullSearchReason::TrackLost);
        }
    }
}

fn damping(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

fn finite(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn centre(corners: &[PointF; 4]) -> PointF {
    PointF {
        x: corners.iter().map(|p| p.x).sum::<f32>() * 0.25,
        y: corners.iter().map(|p| p.y).sum::<f32>() * 0.25,
    }
}

#[inline]
fn distance_sq(a: PointF, b: PointF) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx * dx + dy * dy
}

fn distance(a: PointF, b: PointF) -> f32 {
    distance_sq(a, b).sqrt()
}

fn mean_side(corners: &[PointF; 4]) -> f32 {
    (0..4)
        .map(|k| distance(corners[k], corners[(k + 1) % 4]))
        .sum::<f32>()
        * 0.25
}

/// A cheap global change measure between consecutive frames: the mean
/// absolute grey difference of pixels sampled on a grid, every `step`
/// pixels in x and y.
///
/// [`FrameChangeCue::measure`] compares a frame with the previous one
/// measured and stores it; about `width * height / step^2` pixel reads.
/// The sample buffer is allocated on the first frame of a size and reused.
#[derive(Clone, Debug)]
pub struct FrameChangeCue {
    step: usize,
    samples: Vec<u8>,
    size: Option<(usize, usize)>,
}

impl FrameChangeCue {
    /// Samples every `step` pixels (at least 1).
    pub fn new(step: usize) -> Self {
        Self {
            step: step.max(1),
            samples: Vec::new(),
            size: None,
        }
    }

    pub fn step(&self) -> usize {
        self.step
    }

    /// Forgets the previous frame.
    pub fn reset(&mut self) {
        self.size = None;
    }

    /// The change from the previous frame measured, `None` for the first
    /// frame or after a size change.
    pub fn measure(&mut self, rows: LumaRows<'_>) -> eidos_core::EidosResult<Option<f32>> {
        let (width, height) = (rows.width(), rows.len());
        let step = self.step;
        let previous = (self.size == Some((width, height))).then_some(());
        let count = width.div_ceil(step) * height.div_ceil(step);
        if previous.is_none() {
            self.samples.clear();
            self.samples.resize(count, 0);
        }
        // Every sampled row holds `per_row` samples, row-major; a native row
        // is read as a slice (one byte a pixel), other kinds per pixel.
        let per_row = width.div_ceil(step);
        let mut total = 0u32;
        for (index, y) in (0..height).step_by(step).enumerate() {
            let row = rows.row(y)?;
            let samples = &mut self.samples[index * per_row..(index + 1) * per_row];
            let native = matches!(
                row.kind(),
                eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
            );
            if native && row.data().len() >= width {
                let data = &row.data()[..width];
                let mut row_total = 0u32;
                for (old, chunk) in samples.iter_mut().zip(data.chunks(step)) {
                    let value = chunk[0];
                    row_total += u32::from(value.abs_diff(*old));
                    *old = value;
                }
                total = total.saturating_add(row_total);
            } else {
                for (old, x) in samples.iter_mut().zip((0..width).step_by(step)) {
                    let value = row.value(x)?;
                    total = total
                        .saturating_add(u32::from(value.abs_diff(core::mem::replace(old, value))));
                }
            }
        }
        self.size = Some((width, height));
        Ok(previous.map(|()| total as f32 / count.max(1) as f32))
    }

    /// Sparse 2×2 box-averaged equivalent of [`Self::measure`] directly on the
    /// full-resolution `frame_rows` (whose half-resolution box level has size
    /// `(frame_rows.width() / 2, frame_rows.len() / 2)`).
    ///
    /// Reads only the `step`-spaced 2×2 blocks directly from `frame_rows`
    /// without downscaling or writing entire half-resolution rows, producing
    /// the bit-exact same change value as downscaling the level and calling
    /// [`Self::measure`].
    pub fn measure_box2_luma(
        &mut self,
        frame_rows: LumaRows<'_>,
    ) -> eidos_core::EidosResult<Option<f32>> {
        self.measure_box_luma_shifted(frame_rows, 1)
    }

    /// Sparse level-equivalent change cue directly from full-resolution
    /// `frame_rows` for either `shift == 1` (2× half-res) or `shift == 2`
    /// (4× quarter-res, 4× fewer sampled blocks and cache-line touches).
    pub fn measure_box_luma_shifted(
        &mut self,
        frame_rows: LumaRows<'_>,
        shift: u8,
    ) -> eidos_core::EidosResult<Option<f32>> {
        let shift = shift.clamp(1, 2);
        let width = frame_rows.width() >> shift;
        let height = frame_rows.len() >> shift;
        let step = self.step;
        let previous = (self.size == Some((width, height))).then_some(());
        let per_row = width.div_ceil(step);
        let count = per_row * height.div_ceil(step);
        if previous.is_none() {
            self.samples.clear();
            self.samples.resize(count, 0);
        }
        let native = matches!(
            frame_rows.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        );
        let scale = 1usize << shift;
        let frame_w = width * scale;
        let stride_x = step * scale;
        let mut total = 0u32;
        for (index, y) in (0..height).step_by(step).enumerate() {
            let fy = y * scale;
            let top = frame_rows.row(fy)?;
            let bot = frame_rows.row(fy + 1)?;
            let samples = &mut self.samples[index * per_row..(index + 1) * per_row];
            if native && top.data().len() >= frame_w && bot.data().len() >= frame_w {
                let t = &top.data()[..frame_w];
                let b = &bot.data()[..frame_w];
                let mut row_total = 0u32;
                for ((old, tc), bc) in samples
                    .iter_mut()
                    .zip(t.chunks(stride_x))
                    .zip(b.chunks(stride_x))
                {
                    let sum =
                        u16::from(tc[0]) + u16::from(tc[1]) + u16::from(bc[0]) + u16::from(bc[1]);
                    let value = ((sum + 2) >> 2) as u8;
                    row_total += u32::from(value.abs_diff(*old));
                    *old = value;
                }
                total = total.saturating_add(row_total);
            } else {
                for (old, x) in samples.iter_mut().zip((0..width).step_by(step)) {
                    let fx = x * scale;
                    let sum = u16::from(top.value(fx)?)
                        + u16::from(top.value(fx + 1)?)
                        + u16::from(bot.value(fx)?)
                        + u16::from(bot.value(fx + 1)?);
                    let value = ((sum + 2) >> 2) as u8;
                    total = total
                        .saturating_add(u32::from(value.abs_diff(core::mem::replace(old, value))));
                }
            }
        }
        self.size = Some((width, height));
        Ok(previous.map(|()| total as f32 / count.max(1) as f32))
    }

    /// Sparse level-equivalent change cue directly from a single-byte-per-pixel
    /// strided plane (including raw Bayer8 `RGGB`/`BGGR`/`GRBG`/`GBRG`/`BA81`
    /// where every aligned 2×2 block holds `R + 2G + B`) for `shift` in `1..=2`.
    pub fn measure_box_plane_shifted(
        &mut self,
        data: &[u8],
        stride: usize,
        frame_width: usize,
        frame_height: usize,
        shift: u8,
    ) -> eidos_core::EidosResult<Option<f32>> {
        let shift = shift.clamp(1, 2);
        let width = frame_width >> shift;
        let height = frame_height >> shift;
        let step = self.step;
        let previous = (self.size == Some((width, height))).then_some(());
        let per_row = width.div_ceil(step);
        let count = per_row * height.div_ceil(step);
        if previous.is_none() {
            self.samples.clear();
            self.samples.resize(count, 0);
        }
        let scale = 1usize << shift;
        let frame_w = width * scale;
        let stride_x = step * scale;
        let mut total = 0u32;
        for (index, y) in (0..height).step_by(step).enumerate() {
            let fy = y * scale;
            let top_start = fy * stride;
            let bot_start = (fy + 1) * stride;
            let t = &data[top_start..top_start + frame_w];
            let b = &data[bot_start..bot_start + frame_w];
            let samples = &mut self.samples[index * per_row..(index + 1) * per_row];
            let mut row_total = 0u32;
            for ((old, tc), bc) in samples
                .iter_mut()
                .zip(t.chunks(stride_x))
                .zip(b.chunks(stride_x))
            {
                let sum = u16::from(tc[0]) + u16::from(tc[1]) + u16::from(bc[0]) + u16::from(bc[1]);
                let value = ((sum + 2) >> 2) as u8;
                row_total += u32::from(value.abs_diff(*old));
                *old = value;
            }
            total = total.saturating_add(row_total);
        }
        self.size = Some((width, height));
        Ok(previous.map(|()| total as f32 / count.max(1) as f32))
    }

    /// Sparse level-equivalent change cue directly from any [`eidos_frame::DirectLumaFormat`]
    /// strided plane (`Plane1Bpp`, `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`)
    /// for `shift` in `1..=2`, with zero intermediate conversion buffer.
    pub fn measure_box_direct_shifted(
        &mut self,
        fmt: eidos_frame::DirectLumaFormat,
        data: &[u8],
        stride: usize,
        frame_width: usize,
        frame_height: usize,
        shift: u8,
    ) -> eidos_core::EidosResult<Option<f32>> {
        if matches!(
            fmt,
            eidos_frame::DirectLumaFormat::Plane1Bpp | eidos_frame::DirectLumaFormat::Bayer8
        ) {
            return self.measure_box_plane_shifted(data, stride, frame_width, frame_height, shift);
        }
        let shift = shift.clamp(1, 2);
        let width = frame_width >> shift;
        let height = frame_height >> shift;
        let step = self.step;
        let previous = (self.size == Some((width, height))).then_some(());
        let per_row = width.div_ceil(step);
        let count = per_row * height.div_ceil(step);
        if previous.is_none() {
            self.samples.clear();
            self.samples.resize(count, 0);
        }
        let scale = 1usize << shift;
        let frame_w_bytes = width * scale * 2;
        let stride_x_bytes = step * scale * 2;
        let mut total = 0u32;
        for (index, y) in (0..height).step_by(step).enumerate() {
            let fy = y * scale;
            let top_start = fy * stride;
            let bot_start = (fy + 1) * stride;
            let t = &data[top_start..top_start + frame_w_bytes];
            let b = &data[bot_start..bot_start + frame_w_bytes];
            let samples = &mut self.samples[index * per_row..(index + 1) * per_row];
            let mut row_total = 0u32;
            match fmt {
                eidos_frame::DirectLumaFormat::Yuyv => {
                    for ((old, tc), bc) in samples
                        .iter_mut()
                        .zip(t.chunks(stride_x_bytes))
                        .zip(b.chunks(stride_x_bytes))
                    {
                        let sum = u16::from(tc[0])
                            + u16::from(tc[2])
                            + u16::from(bc[0])
                            + u16::from(bc[2]);
                        let value = ((sum + 2) >> 2) as u8;
                        row_total += u32::from(value.abs_diff(*old));
                        *old = value;
                    }
                }
                eidos_frame::DirectLumaFormat::Uyvy => {
                    for ((old, tc), bc) in samples
                        .iter_mut()
                        .zip(t.chunks(stride_x_bytes))
                        .zip(b.chunks(stride_x_bytes))
                    {
                        let sum = u16::from(tc[1])
                            + u16::from(tc[3])
                            + u16::from(bc[1])
                            + u16::from(bc[3]);
                        let value = ((sum + 2) >> 2) as u8;
                        row_total += u32::from(value.abs_diff(*old));
                        *old = value;
                    }
                }
                eidos_frame::DirectLumaFormat::Rgb565Le => {
                    for ((old, tc), bc) in samples
                        .iter_mut()
                        .zip(t.chunks(stride_x_bytes))
                        .zip(b.chunks(stride_x_bytes))
                    {
                        let p00 = u16::from_le_bytes([tc[0], tc[1]]);
                        let p01 = u16::from_le_bytes([tc[2], tc[3]]);
                        let p10 = u16::from_le_bytes([bc[0], bc[1]]);
                        let p11 = u16::from_le_bytes([bc[2], bc[3]]);
                        let rs = u32::from(p00 >> 11)
                            + u32::from(p01 >> 11)
                            + u32::from(p10 >> 11)
                            + u32::from(p11 >> 11);
                        let gs = u32::from((p00 >> 5) & 0x3F)
                            + u32::from((p01 >> 5) & 0x3F)
                            + u32::from((p10 >> 5) & 0x3F)
                            + u32::from((p11 >> 5) & 0x3F);
                        let bs = u32::from(p00 & 0x1F)
                            + u32::from(p01 & 0x1F)
                            + u32::from(p10 & 0x1F)
                            + u32::from(p11 & 0x1F);
                        let value = ((rs * 633 + gs * 607 + bs * 239 + 512) >> 10) as u8;
                        row_total += u32::from(value.abs_diff(*old));
                        *old = value;
                    }
                }
                eidos_frame::DirectLumaFormat::Rgb565Be => {
                    for ((old, tc), bc) in samples
                        .iter_mut()
                        .zip(t.chunks(stride_x_bytes))
                        .zip(b.chunks(stride_x_bytes))
                    {
                        let p00 = u16::from_be_bytes([tc[0], tc[1]]);
                        let p01 = u16::from_be_bytes([tc[2], tc[3]]);
                        let p10 = u16::from_be_bytes([bc[0], bc[1]]);
                        let p11 = u16::from_be_bytes([bc[2], bc[3]]);
                        let rs = u32::from(p00 >> 11)
                            + u32::from(p01 >> 11)
                            + u32::from(p10 >> 11)
                            + u32::from(p11 >> 11);
                        let gs = u32::from((p00 >> 5) & 0x3F)
                            + u32::from((p01 >> 5) & 0x3F)
                            + u32::from((p10 >> 5) & 0x3F)
                            + u32::from((p11 >> 5) & 0x3F);
                        let bs = u32::from(p00 & 0x1F)
                            + u32::from(p01 & 0x1F)
                            + u32::from(p10 & 0x1F)
                            + u32::from(p11 & 0x1F);
                        let value = ((rs * 633 + gs * 607 + bs * 239 + 512) >> 10) as u8;
                        row_total += u32::from(value.abs_diff(*old));
                        *old = value;
                    }
                }
                eidos_frame::DirectLumaFormat::Plane1Bpp
                | eidos_frame::DirectLumaFormat::Bayer8 => unreachable!(),
            }
            total = total.saturating_add(row_total);
        }
        self.size = Some((width, height));
        Ok(previous.map(|()| total as f32 / count.max(1) as f32))
    }

    /// Starts [`Self::measure`] on a `width` x `height` frame whose rows
    /// arrive top to bottom: [`Self::advance_slices`] measures them as they
    /// come, [`Self::finish_slices`] the rest. Until it finishes, the
    /// previous frame's samples are untouched, so a dropped frame changes
    /// nothing.
    pub fn begin_slices(&self, width: usize, height: usize, slices: &mut ChangeCueSlices) {
        let step = self.step;
        slices.width = width;
        slices.height = height;
        slices.previous = self.size == Some((width, height));
        slices.count = width.div_ceil(step) * height.div_ceil(step);
        slices.next_row = 0;
        slices.total = 0;
        slices.samples.clear();
        slices.samples.resize(slices.count, 0);
    }

    /// Measures the sampled rows of `rows` among rows `0..rows_ready` not
    /// measured yet. Rows past `rows_ready` are not read.
    pub fn advance_slices(
        &self,
        rows: LumaRows<'_>,
        rows_ready: usize,
        slices: &mut ChangeCueSlices,
    ) -> eidos_core::EidosResult<()> {
        let (width, step) = (slices.width, self.step);
        let per_row = width.div_ceil(step);
        let rows_ready = rows_ready.min(slices.height);
        while slices.next_row < rows_ready {
            let y = slices.next_row;
            let index = y / step;
            let row = rows.row(y)?;
            let start = index * per_row;
            let new = &mut slices.samples[start..start + per_row];
            // The previous frame's samples, or zeros after a size change.
            let old = self
                .samples
                .get(start..start + per_row)
                .filter(|_| slices.previous);
            let old_at = |i: usize| old.map_or(0, |old| old[i]);
            let native = matches!(
                row.kind(),
                eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
            );
            if native && row.data().len() >= width {
                let data = &row.data()[..width];
                let mut row_total = 0u32;
                for (i, (sample, chunk)) in new.iter_mut().zip(data.chunks(step)).enumerate() {
                    let value = chunk[0];
                    row_total += u32::from(value.abs_diff(old_at(i)));
                    *sample = value;
                }
                slices.total = slices.total.saturating_add(row_total);
            } else {
                for (i, (sample, x)) in new.iter_mut().zip((0..width).step_by(step)).enumerate() {
                    let value = row.value(x)?;
                    slices.total = slices
                        .total
                        .saturating_add(u32::from(value.abs_diff(old_at(i))));
                    *sample = value;
                }
            }
            slices.next_row += step;
        }
        Ok(())
    }

    /// The measure so far is above `threshold`, so the whole frame's is too
    /// (the sum only grows): `false` for a first frame or after a size
    /// change, which measure nothing.
    pub fn exceeds_so_far(&self, slices: &ChangeCueSlices, threshold: f32) -> bool {
        slices.previous && slices.total as f32 / slices.count.max(1) as f32 > threshold
    }

    /// Finishes the measure [`Self::begin_slices`] started on the complete
    /// `rows`: what [`Self::measure`] returns for them, however the rows
    /// arrived. The frame's samples become the previous frame's.
    pub fn finish_slices(
        &mut self,
        rows: LumaRows<'_>,
        slices: &mut ChangeCueSlices,
    ) -> eidos_core::EidosResult<Option<f32>> {
        self.advance_slices(rows, slices.height, slices)?;
        core::mem::swap(&mut self.samples, &mut slices.samples);
        self.size = Some((slices.width, slices.height));
        Ok(slices
            .previous
            .then(|| slices.total as f32 / slices.count.max(1) as f32))
    }
}

/// A [`FrameChangeCue`] measure of a frame whose rows arrive top to bottom:
/// the frame's samples so far and their summed change. Reused across
/// frames, so steady state makes no heap allocations.
#[derive(Clone, Debug, Default)]
pub struct ChangeCueSlices {
    width: usize,
    height: usize,
    count: usize,
    previous: bool,
    /// The next row to measure (a multiple of the step).
    next_row: usize,
    total: u32,
    samples: Vec<u8>,
}

#[cfg(test)]
mod tests;
