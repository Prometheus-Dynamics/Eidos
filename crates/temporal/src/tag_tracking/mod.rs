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
//! full search, when a track was missed on the previous frame (with
//! [`LossSearch::NextFrame`]), when the frame changed by more than
//! [`TagTrackerConfig::change_threshold`] (the caller measures it, for
//! example with [`FrameChangeCue`]), and when
//! [`TagTracker::request_full_search`] asked for one. Every other frame is
//! tracked; a tracked frame with no live track searches nothing.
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
//! `roi_margin` (times one plus the frames the track has been missed),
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
//! - a tag that moved outside its window: the track is missed, and the next
//!   frame is a full search ([`LossSearch::NextFrame`], the default) or the
//!   detector repeats the frame as a full search ([`LossSearch::SameFrame`]),
//!   so a tag full search keeps finding is missed for at most one frame, or
//!   none;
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
use eidos_frame::LumaRows;

use crate::PredictionMode;

/// When a missed track brings on a full search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LossSearch {
    /// A missed track does not change the schedule.
    Off,
    /// The frame after a missed track is a full search: a tag full search
    /// keeps finding is missed for at most one frame.
    #[default]
    NextFrame,
    /// The detector repeats a frame with a missed track as a full search:
    /// no frame misses a tag full search finds, at the cost of two passes
    /// on that frame.
    SameFrame,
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
    /// until then it keeps its window (grown, see `roi_margin`).
    pub max_missed_frames: u32,
    /// Whether and when a missed track brings on a full search.
    pub loss_search: LossSearch,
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
}

impl TagTrackerConfig {
    /// Full search every 8 frames, 32 tracks, constant velocity, a window
    /// margin of 16 px + half a side + 0.75 of the predicted travel, a
    /// missed track dropped after 2 frames and a full search on the next
    /// frame, the change cue at 24 grey levels.
    pub const DEFAULT: Self = Self {
        full_search_every: 8,
        max_tracks: 32,
        roi_margin: 16.0,
        roi_margin_side: 0.5,
        roi_margin_velocity: 0.75,
        max_missed_frames: 2,
        loss_search: LossSearch::NextFrame,
        change_threshold: 24.0,
        prediction: PredictionMode::ConstantVelocity,
        velocity_damping: 1.0,
        match_distance_sides: 1.0,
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
}

/// Tag tracks and the full-search schedule; see the module docs.
#[derive(Clone, Debug)]
pub struct TagTracker {
    config: TagTrackerConfig,
    tracks: Vec<TagTrack>,
    /// Per-track flags of the current update: matched this frame.
    matched: Vec<bool>,
    rois: Vec<TrackRoi>,
    /// Frames planned so far; the next plan's index.
    next_frame: u64,
    last_full: Option<u64>,
    pending: Option<FullSearchReason>,
    next_key: u64,
    /// Plan of the frame being processed.
    plan: FramePlan,
}

impl TagTracker {
    pub fn new(config: TagTrackerConfig) -> Self {
        let capacity = config.max_tracks;
        Self {
            config,
            tracks: Vec::with_capacity(capacity),
            matched: Vec::with_capacity(capacity),
            rois: Vec::with_capacity(capacity),
            next_frame: 0,
            last_full: None,
            pending: None,
            next_key: 0,
            plan: FramePlan::default(),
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
        self.rois.clear();
        self.last_full = None;
        self.pending = None;
    }

    /// Makes the next planned frame a full search.
    pub fn request_full_search(&mut self) {
        self.add_pending(FullSearchReason::Requested);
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

    /// Plans the next frame of a `frame_width` x `frame_height` stream.
    /// `change` is the frame's change measure (see
    /// [`TagTrackerConfig::change_threshold`]), `None` when unknown.
    pub fn plan_frame(
        &mut self,
        frame_width: u32,
        frame_height: u32,
        change: Option<f32>,
    ) -> FramePlan {
        let frame = self.next_frame;
        self.next_frame += 1;
        let every = u64::from(self.config.full_search_every.max(1));
        let threshold = self.config.change_threshold;
        // Every reason that applies; the report names the first in
        // `FullSearchReason` order.
        let mut reason = self.pending.take();
        let mut add = |found: FullSearchReason| {
            reason = Some(reason.map_or(found, |reason| reason.min(found)));
        };
        match self.last_full {
            None => add(FullSearchReason::Start),
            Some(last) if frame.saturating_sub(last) >= every => add(FullSearchReason::Schedule),
            Some(_) => {}
        }
        if threshold > 0.0 && change.is_some_and(|change| change > threshold) {
            add(FullSearchReason::FrameChange);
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
        let gap = frame.saturating_sub(track.last_seen) as f32;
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
        let travel = predicted
            .iter()
            .zip(&track.corners)
            .map(|(p, c)| ((p.x - c.x).powi(2) + (p.y - c.y).powi(2)).sqrt())
            .fold(0.0f32, f32::max);
        let config = self.config;
        finite(config.roi_margin) * (1.0 + track.missed as f32)
            + finite(config.roi_margin_side) * track.side()
            + finite(config.roi_margin_velocity) * travel
    }

    fn fill_rois(&mut self, frame: u64, width: f32, height: f32) {
        for (index, track) in self.tracks.iter().enumerate() {
            let predicted = self.predicted_corners(track, frame);
            let margin = self.margin(track, &predicted);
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
    }

    /// Whether every live track has a matching detection among `detections`
    /// (`(id, corners)`, full-frame pixels, marker order) on the current
    /// frame. Changes nothing; [`LossSearch::SameFrame`] uses it to decide
    /// on a full pass before [`Self::update`].
    pub fn all_tracks_found<I>(&self, detections: I) -> bool
    where
        I: IntoIterator<Item = (u32, [PointF; 4])> + Clone,
    {
        self.tracks.iter().all(|track| {
            let predicted = self.predicted_corners(track, self.plan.frame);
            let gate = self.gate(track, &predicted);
            let expected = centre(&predicted);
            detections
                .clone()
                .into_iter()
                .any(|(id, corners)| id == track.id && distance(centre(&corners), expected) <= gate)
        })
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
        self.matched.clear();
        self.matched.resize(self.tracks.len(), false);
        let known = self.tracks.len();
        for (id, corners) in detections {
            let observed = centre(&corners);
            let mut best: Option<(usize, f32)> = None;
            for index in 0..known {
                if self.matched[index] || self.tracks[index].id != id {
                    continue;
                }
                let track = &self.tracks[index];
                let predicted = self.predicted_corners(track, frame);
                let d = distance(observed, centre(&predicted));
                if d <= self.gate(track, &predicted) && best.is_none_or(|(_, b)| d < b) {
                    best = Some((index, d));
                }
            }
            match best {
                Some((index, _)) => {
                    self.matched[index] = true;
                    let track = &mut self.tracks[index];
                    let gap = frame.saturating_sub(track.last_seen).max(1) as f32;
                    track.velocity = core::array::from_fn(|k| PointF {
                        x: (corners[k].x - track.corners[k].x) / gap,
                        y: (corners[k].y - track.corners[k].y) / gap,
                    });
                    track.corners = corners;
                    track.last_seen = frame;
                    track.hits += 1;
                    track.missed = 0;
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
                    });
                    self.next_key += 1;
                    update.started += 1;
                }
                None => update.overflow += 1,
            }
        }
        // Age the tracks that were not seen; drop in place, keeping order.
        let max_missed = self.config.max_missed_frames;
        let mut index = 0;
        let mut kept = 0;
        while index < self.tracks.len() {
            let seen = self.matched.get(index).copied().unwrap_or(true);
            let mut keep = true;
            if !seen {
                update.missed += 1;
                let track = &mut self.tracks[index];
                track.missed += 1;
                if track.missed > max_missed {
                    keep = false;
                    update.dropped += 1;
                }
            }
            if keep {
                self.tracks.swap(kept, index);
                kept += 1;
            }
            index += 1;
        }
        self.tracks.truncate(kept);
        if update.missed > 0 && self.config.loss_search == LossSearch::NextFrame {
            self.add_pending(FullSearchReason::TrackLost);
        }
        self.rois.clear();
        update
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

fn distance(a: PointF, b: PointF) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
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
        let mut total = 0u64;
        let mut slot = 0usize;
        for y in (0..height).step_by(step) {
            let row = rows.row(y)?;
            for x in (0..width).step_by(step) {
                let value = row.value(x)?;
                let old = core::mem::replace(&mut self.samples[slot], value);
                total += u64::from(value.abs_diff(old));
                slot += 1;
            }
        }
        self.size = Some((width, height));
        Ok(previous.map(|()| total as f32 / count.max(1) as f32))
    }
}

#[cfg(test)]
mod tests;
