//! Tracked ArUco/AprilTag detection: the staged chain on the whole frame on
//! a schedule, and only in windows around predicted tags in between.
//!
//! [`TrackedTagDetector`] runs the chain of the staged pipeline (mask prep
//! into runs on a pyramid level, candidate quads, sub-pixel rescale,
//! decode, validation, corner refinement) and an
//! [`eidos_temporal::TagTracker`] that plans every frame:
//!
//! - a **full-search frame** runs the chain on the whole level, exactly as
//!   the untracked pipeline does (with [`TrackedTagConfig::full_window_pass`],
//!   also the tracks' windows at the window threshold offset, merged into the
//!   same decode);
//! - a **tracked frame** runs mask prep and the quad search only in one
//!   window per track around its predicted corners (merged where windows
//!   overlap), then decode, validation and refinement on those quads.
//!
//! # What "tracked" guarantees against full search
//!
//! Windows threshold at [`TrackedTagConfig::window_threshold_offset`] (3 by
//! default), full search at the mask stage's offset (7 in the default
//! stages). A window pixel at least the threshold radius from every window
//! edge that is not also a level edge gets the value it has on the level
//! at that offset. Each window is grown by a band of `radius + 2` level
//! pixels around the track's predicted region, and a candidate quad is kept
//! only when every corner lies outside that band: its contour lies on
//! pixels that threshold exactly as on the level. Such a quad is the quad a
//! full search at the window offset finds for that contour, bit for bit, so
//! decode, validation and refinement (which read the full frame) report the
//! same id, rotation and corners. Hence:
//!
//! - **valid detections**: every detection of a tracked frame is an exact
//!   detection (same id, corners) of a full search at the mask offset or at
//!   the window offset on that frame, decoded and validated on that frame:
//!   nothing is carried over from earlier frames;
//! - **no loss on tracked frames**: a full-search detection of a tag the
//!   tracker holds is found on a tracked frame when its motion since the
//!   last sighting stays within the window margin. With
//!   [`LossSearch::Recover`] (the default) one that left its window is
//!   searched for the same frame in a widened window around its track only
//!   (found there, it is not missed; a recovery window is exact like any
//!   window), and if that fails the next frame is a full search once the
//!   track has `loss_full_search_after` (1) blind misses: a tag full search
//!   keeps finding is missed for at most one frame. A miss with an
//!   undecodable candidate quad at the prediction is not blind (full search
//!   fails on the same quad), so a tag that jumped while a lookalike quad
//!   sat at its prediction is the one way to a longer miss.
//!   [`LossSearch::NextFrame`] searches in full after every miss,
//!   [`LossSearch::SameFrame`] repeats the frame in full;
//! - **extra detections**: a tracked frame can report a tag that full search
//!   at the mask offset misses (the window offset is lower, so it keeps
//!   low-contrast tags). Those are counted, not failures. Setting
//!   `window_threshold_offset` to the mask offset makes the windows a subset
//!   of full search again;
//! - **full-search frames** run the full search at the mask offset and, with
//!   [`TrackedTagConfig::full_window_pass`], the window pass: the tracks whose
//!   sightings are window-offset only ([`TagTrack::window_only`]) are searched
//!   in their predicted windows at the window offset, and their quads that
//!   repeat no full-search quad ([`repeats_quad`]) are decoded and merged in.
//!   The full search's corners stand where both find a tag;
//! - **retries**: a held track whose tracked window gives no detection is
//!   searched again, in its window (widened as recovery widens it), at the
//!   mask offset before it counts as missed, so a tag full search finds is
//!   not lost to the lower offset;
//! - **new tags** are found by the next full search, at most
//!   `full_search_every - 1` frames after they appear, or sooner (the
//!   change cue, a loss, a request, or a window that already covers them).
//!   A quad the full search decoded and the validator turned away (a tag
//!   entering the view, read with a bit or two wrong) is searched around on
//!   every tracked frame until the next full search, in a probation window
//!   that is exact like a track's, so the tag is picked up as soon as it
//!   reads cleanly;
//! - **the coarse pass** ([`TrackedTagConfig::coarse_pass`], on by default,
//!   [`CoarseSearch`]) searches the level below the mask's for tags the
//!   finer threshold hollows out, on the first tracked frame after every
//!   full search (the first frame's included), so no frame carries both;
//!   [`TrackedTagDetector::apply_still_into`] runs it on a single image. Its
//!   new detections are merged in last. They count as extra detections against full search;
//! - **the full-resolution searches** ([`TrackedTagConfig::fine_pass`], on
//!   by default) find and hold tags too thin for the level (a distant
//!   oblique 16h5 tag of 2 px cells): one band of the frame itself
//!   ([`fine_band`], 112 rows, 48 shared with the next) on each tracked frame
//!   light enough ([`fine_band_fits`]) that runs no second and no coarse
//!   pass, so 12 frames sweep a 1280x800 frame (in an order whose
//!   consecutive bands lie far apart, so an entering tag waits about as
//!   long at every phase of the sweep); a track read from a frame
//!   quad the level did not read is marked [`TagTrack::full_res`](eidos_temporal::TagTrack::full_res) until it
//!   grows to [`FINE_RELEASE_SIDE`], and its windows are searched on the
//!   frame (then on the level when that reads nothing), and on a full
//!   search when the full search does not read it, within
//!   [`FINE_FULL_SEARCH_MAX_AREA`]. The band's and the frame windows'
//!   detections are exact detections of a full-resolution search of the
//!   frame at the mask or the window offset
//!   ([`TrackedTagDetector::fine_detections_into`]), and count as extra
//!   detections against full search;
//! - up to `max_tracks` tags are tracked; more are reported on full frames
//!   only ([`TrackUpdate::overflow`]).
//!
//! # Allocation
//!
//! Every scratch buffer and output lives in the detector or the output and
//! is reused, the track table and window lists are allocated with room for
//! `max_tracks` up front: after warm-up on a full frame of the stream's
//! size, frames (tracked or full, tracks appearing and disappearing) make no
//! heap allocation.

use super::CoarseSearch;
use super::coarse::CoarseSlices;
use crate::EidosResult;
use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoDictionary, ArucoMaskPrep, ArucoMaskPrepConfig,
    ArucoQuad, ArucoQuads, CandidateQuadFinder, CandidateQuadFinderConfig, CompactRunImage,
    CompactRunSlices, CornerRefineCornersArgs, CornerRefiner, CornerRefinerConfig,
    DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs, MarkerValidationConfig, MarkerValidator,
    PointF, QuadDecodePolicy, QuadDetectionDecoder, RefinedCorners, RefinedQuad, RelockCandidate,
    RunQuadSlices, SUBPIXEL_QUAD_EDGE_OFFSET, ValidatedDetections, rescale_quads_subpixel,
};
use eidos_core::prelude::*;
use eidos_core::stage_probe::StageScope;
use eidos_core::{EidosError, FrameLease, FrameRef};
use eidos_frame::FrameRoi;
use eidos_frame::pyramid::{
    DirectLumaFormat, box_downscale_luma_into_with_executor, box_downscale_luma_ref,
    box2_row_direct, box4_coarse_row_direct, box4_downscale_luma_into_with_executor,
    is_box_downscale_luma_source,
};
use eidos_temporal::{
    ChangeCueSlices, FrameChangeCue, FramePlan, FullSearchReason, LossSearch, TagTracker,
    TagTrackerConfig, TrackRoi, TrackUpdate,
};

/// Level pixels beyond the threshold radius in a window's band: the
/// interior rule keeps quads whose corners are at least `radius + 2` from a
/// window edge inside the level.
const BAND_SLACK: u32 = 2;

/// The stages of the tracked detector: the configuration of mask prep and
/// the quad search, and the decode, validation and refinement stages (built
/// as for the untracked chain; decode's own validation off, validation is
/// its own stage).
pub struct TrackedTagStages {
    pub mask: ArucoMaskPrepConfig,
    pub quads: CandidateQuadFinderConfig,
    pub decoder: QuadDetectionDecoder,
    pub validator: MarkerValidator,
    pub refiner: CornerRefiner,
    /// Outward offset of the sub-pixel quad outline (`rescale_quads_subpixel`).
    pub edge_offset: f32,
}

impl TrackedTagStages {
    /// Builds default high-accuracy tracked stages directly from a static
    /// dictionary table (e.g. `&eidos_aruco::dictionaries::DICT_APRILTAG_36H11`),
    /// allowing bare-metal linkers to dead-strip unused dictionary tables.
    pub fn for_dictionary(dictionary: &'static ArucoDictionary) -> Self {
        Self::with_refiner(dictionary, CornerRefinerConfig::DEFAULT, None)
    }

    /// Builds high-FPS tracked stages directly from a static dictionary table
    /// using [`CornerRefinerConfig::FAST`] for both corner refinement and
    /// weak-decode retry (single-pass parabolic edge fit, skipping multi-pass
    /// centroid/lobe polishing).
    pub fn fast(dictionary: &'static ArucoDictionary) -> Self {
        Self::with_refiner(
            dictionary,
            CornerRefinerConfig::FAST,
            Some(CornerRefinerConfig::FAST),
        )
    }

    fn with_refiner(
        dictionary: &'static ArucoDictionary,
        refiner_config: CornerRefinerConfig,
        weak_refine_override: Option<CornerRefinerConfig>,
    ) -> Self {
        let mut decoder = QuadDetectionDecoder::new_with_policy(
            dictionary,
            dictionary.max_correction_bits,
            QuadDecodePolicy {
                validation: None,
                ..QuadDecodePolicy::ADAPTIVE
            },
        );
        if let Some(weak) = weak_refine_override {
            decoder = decoder.with_weak_decode_refine(Some(weak));
        }
        Self {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder,
            validator: MarkerValidator::new(dictionary, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::new(refiner_config),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        }
    }
}

/// Configuration of [`TrackedTagDetector`] besides its stages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackedTagConfig {
    pub tracking: TagTrackerConfig,
    /// Grid step of the change cue ([`FrameChangeCue`]) on the level, in
    /// pixels; the cue runs only with a non-zero `change_threshold`.
    pub change_step: usize,
    /// Adaptive-mean offset of the window searches (tracked passes, the
    /// recovery pass and the full-search window pass). Full search keeps
    /// the mask stage's offset. A lower offset keeps low-contrast tags
    /// that full search at the mask offset drops.
    pub window_threshold_offset: i16,
    /// On a full-search frame, also search the tracks' windows (the
    /// previous frame's tracks predicted to this frame) at
    /// `window_threshold_offset` and add the detections full search did
    /// not report, so a held tag does not drop out on full-search frames.
    pub full_window_pass: bool,
    /// Margin, full-frame pixels, of the window-only pass's tight windows
    /// around the window-only tracks' predicted corners
    /// ([`TagTracker::fill_tight_window_rois`]).
    pub window_only_margin: f32,
    /// The coarse quad search ([`CoarseSearch`]): the whole coarse level on
    /// the first tracked frame after every full search (full-search frames
    /// keep their cost), and on a single image with
    /// [`TrackedTagDetector::apply_still_into`].
    pub coarse_pass: bool,
    /// The full-resolution searches: one horizontal band
    /// of the frame itself is searched on each light tracked frame
    /// ([`fine_band_fits`]), so tags too small for the level are found, and
    /// a track last seen through a frame quad is searched in its windows on
    /// the frame as well as the level, so it is held.
    pub fine_pass: bool,
    /// Probation windows around full-search quads that decoded in the raw
    /// decoder and were rejected by [`MarkerValidator`]: searched on every
    /// tracked frame until the next full search so an entering tag is picked
    /// up one frame earlier. On compact low-Hamming dictionaries (e.g. 16h5)
    /// over real textured scenes, background clutter can populate probation
    /// windows and add per-frame ROI thresholding even when every active tag
    /// locks directly; disabled in [`Self::FAST_TRACK`].
    pub probation_pass: bool,
    /// Direct corner-relock + decode fast path on locked tracked frames:
    /// refines each locked track's predicted corners directly on the
    /// full-resolution luma plane and verifies dark border, dictionary ID,
    /// corner-jump bounds, and every [`MarkerValidator`] gate without running
    /// level downscale, ROI adaptive thresholding, CCL, or contour tracing.
    ///
    /// Any track that fails direct relock (abrupt motion, occlusion, blur, or
    /// ID mismatch) automatically falls back on the **same frame** to the
    /// exact ROI threshold + CCL + contour + recovery pass, preventing both
    /// false positives and missed tracks.
    pub direct_relock: bool,
    /// Opt-in clamped temporal corner-velocity extrapolation before
    /// [`Self::direct_relock`]: predicts
    /// `c_next = c_t + clamp(c_t - c_{t-1}, relock_max_velocity_px)` per
    /// corner so fast pan/motion (`> 16 px/frame`, e.g. `+24..+48 px/frame`)
    /// stays on the direct corner-relock fast path without falling back to
    /// ROI thresholding.
    ///
    /// When enabled and an extrapolated seed fails direct relock (e.g. a
    /// sudden stop), the detector automatically attempts a zero-velocity
    /// retry at `c_t` (same strict validation gates) before falling back on
    /// the same frame to ROI + recovery for reversals or occlusions. When
    /// `false`, direct relock seeds strictly at `c_t`.
    pub relock_velocity_extrapolation: bool,
    /// Maximum per-corner Euclidean displacement (in full-frame pixels)
    /// allowed by [`Self::relock_velocity_extrapolation`]. Velocity vectors
    /// longer than this bound are clamped along their direction so noisy or
    /// stale velocities cannot overshoot wildly.
    pub relock_max_velocity_px: f32,
}

impl TrackedTagConfig {
    /// [`TagTrackerConfig::DEFAULT`], change cue every 8 level pixels,
    /// window threshold offset 3, full-search window pass off (its cost on
    /// full-search frames is not small; see `docs/stage-timing.md`), coarse
    /// pass on, full-resolution searches on, direct corner-relock off.
    pub const DEFAULT: Self = Self {
        tracking: TagTrackerConfig::DEFAULT,
        change_step: 8,
        window_threshold_offset: 3,
        full_window_pass: false,
        window_only_margin: 12.0,
        coarse_pass: true,
        fine_pass: true,
        probation_pass: true,
        direct_relock: false,
        relock_velocity_extrapolation: false,
        relock_max_velocity_px: 48.0,
    };

    /// High-FPS embedded tracking preset (`TagTrackerConfig::FAST_TRACK`,
    /// `change_step: 16`, `coarse_pass: false`, `fine_pass: false`,
    /// `probation_pass: false`, `direct_relock: true`,
    /// `relock_velocity_extrapolation: true`, `relock_max_velocity_px: 48.0`).
    ///
    /// On locked frames, attempts direct corner-relock + validated decode on
    /// the full-resolution luma plane using clamped temporal corner-velocity
    /// extrapolation (with zero-velocity sudden-stop retry, skipping level
    /// downscale, ROI adaptive thresholding, CCL, and contour tracing), and
    /// falls back automatically on the same frame to a tight velocity-adaptive
    /// ROI pass (with 3x `LossSearch::Recover` widening on abrupt motion or
    /// reversals) for any track that does not cleanly re-lock.
    pub const FAST_TRACK: Self = Self {
        tracking: TagTrackerConfig::FAST_TRACK,
        change_step: 16,
        coarse_pass: false,
        fine_pass: false,
        probation_pass: false,
        direct_relock: true,
        relock_velocity_extrapolation: true,
        ..Self::DEFAULT
    };
}

impl Default for TrackedTagConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A level search whose rows arrive top to bottom
/// ([`TrackWindowSearch::begin_full_slices`]): the level's runs so far and
/// the sliced mask and quad passes over them.
#[derive(Clone, Debug, Default)]
pub struct LevelSlices {
    runs: CompactRunImage,
    mask: CompactRunSlices,
    quads: RunQuadSlices,
    /// The quads are found once, whole, when the search finishes
    /// ([`TrackWindowSearch::advance_full_mask`]).
    quads_at_end: bool,
}

/// The tracked pass's level windows of a frame whose rows arrive top to
/// bottom, searched as their rows land: the windows the frame's plan gives
/// when it is not a full search, and the quads of each one searched so far.
#[derive(Clone, Debug, Default)]
pub(crate) struct WindowSlices {
    rois: Vec<FrameRoi>,
    /// Per window: its quads' span in `quads`, once searched.
    spans: Vec<Option<(usize, usize)>>,
    quads: Vec<ArucoQuad>,
}

impl WindowSlices {
    fn clear(&mut self) {
        self.rois.clear();
        self.spans.clear();
        self.quads.clear();
    }

    /// The quads of window `index`, once searched.
    fn found(&self, index: usize) -> Option<&[ArucoQuad]> {
        self.spans
            .get(index)
            .copied()
            .flatten()
            .map(|(start, end)| &self.quads[start..end])
    }
}

/// A frame whose rows arrive top to bottom, between
/// [`TrackedTagDetector::begin_frame`] and [`TrackedTagDetector::finish`]:
/// the work its rows can start before the frame is complete. Reused across
/// frames, so steady state makes no heap allocations.
#[derive(Clone, Debug, Default)]
pub struct TrackedTagSlices {
    /// The frame is a full search whatever its change measure: its level is
    /// searched as its rows arrive.
    full: bool,
    level: LevelSlices,
    /// On a frame planned as tracked: its windows, searched early.
    windows: WindowSlices,
    /// The tracker as the frame's plan leaves it when the change measure
    /// does not make it a full search (a spare, reused across frames).
    planned: Option<TagTracker>,
    /// The planned tracked pass's level windows, full-frame pixels.
    level_windows: Vec<TrackRoi>,
    /// The planned frame's full-resolution searches, run early.
    fine: FineEarly,
    /// The frame's change measure, taken as the level's rows arrive.
    cue: ChangeCueSlices,
    /// The coarse pass the planned frame runs, searched early.
    coarse: CoarseSlices,
    cue_on: bool,
    /// The change cue's threshold of the tracker the frame began with.
    change_threshold: f32,
    /// Scratch windows, level or frame pixels.
    rois: Vec<FrameRoi>,
    started: bool,
    /// The detector's frame count when this frame began
    /// ([`TrackedTagDetector::begin_frame`]); another frame since makes it
    /// stale.
    generation: u64,
    /// The last watermarks, and the frame's and level's heights.
    ready: (usize, usize),
    heights: (usize, usize),
}

/// The full-resolution searches of a tracked frame whose rows arrive top
/// to bottom ([`TrackedTagConfig::fine_pass`]), run once the rows they read
/// have landed: the band due, and the tracked pass's frame windows. Each
/// result is used only if the frame's final plan runs the same search.
#[derive(Clone, Debug, Default)]
struct FineEarly {
    /// The band due, the frame rows it needs, and once searched its pixels
    /// and detections.
    band: Option<usize>,
    band_rows: usize,
    band_pixels: Option<u64>,
    band_found: TrackedTagOutput,
    /// The planned frame windows, the frame rows they need, and once
    /// searched their pixels and detections.
    small: Vec<TrackRoi>,
    small_rows: usize,
    small_pixels: Option<u64>,
    small_found: TrackedTagOutput,
}

impl FineEarly {
    fn clear(&mut self) {
        self.band = None;
        self.band_pixels = None;
        self.small.clear();
        self.small_pixels = None;
    }
}

/// Frame rows below a window that its decode may read: the corner
/// refinement reaches about 17 px past a quad, whose corners lie in the
/// window.
const DECODE_ROWS_BELOW: usize = 24;

/// Inputs of one frame.
#[derive(Clone, Copy)]
pub struct TrackedTagArgs<'a> {
    /// The full-resolution frame decode, validation and refinement read.
    pub frame: FrameRef<'a>,
    /// The plane mask prep thresholds: a pyramid level of `frame` (the
    /// half-size level by default), or `frame` itself.
    pub level: FrameRef<'a>,
}

/// Outputs of one frame, reused across frames.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackedTagOutput {
    /// Kept detections (marker order, rotation 0) and the rejected ones.
    pub validated: ValidatedDetections,
    /// Sub-pixel corners of the kept detections before refinement,
    /// parallel to `validated.kept`.
    pub corners: RefinedCorners,
    /// Refined corners, parallel to `validated.kept`.
    pub refined: RefinedCorners,
}

/// What one frame did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackedFrameReport {
    /// The frame's final plan: `full_search` is `Some` for a full search
    /// (also when a [`LossSearch::SameFrame`] miss escalated a tracked
    /// pass).
    pub plan: FramePlan,
    /// A tracked pass ran (windows only); with `plan.full_search` also set,
    /// it was repeated in full.
    pub tracked_pass: bool,
    /// Windows searched on the level (after merging).
    pub rois: usize,
    /// Level pixels thresholded: the windows' area, or the whole level.
    pub level_pixels: u64,
    /// Candidate quads handed to decode (last pass).
    pub candidate_quads: usize,
    /// The change measure of the frame, when the cue runs.
    pub change: Option<f32>,
    /// A recovery pass ran ([`LossSearch::Recover`]): widened windows
    /// around the tracks the tracked pass missed.
    pub recovery_pass: bool,
    /// Windows of the recovery pass (after merging).
    pub recovery_rois: usize,
    /// Detections the recovery pass added.
    pub recovered: usize,
    /// Detections the probation windows added: windows around the quads the
    /// last full search read and the validator turned away (see the module
    /// docs).
    pub probation_added: usize,
    /// On a full-search frame, the full search's detections (before the
    /// window pass joins its own; the window pass's detections come last).
    pub full_detections: usize,
    /// A full-search frame ran the window pass ([`TrackedTagConfig::full_window_pass`]).
    pub full_window_pass: bool,
    /// Windows of the full-search window pass (after merging).
    pub full_window_rois: usize,
    /// Candidate quads the full-search window pass added to the full
    /// search's (the ones not repeating a full-search quad).
    pub full_window_added: usize,
    /// Coarse-level pixels the coarse pass thresholded (the whole coarse
    /// level on the frames that run it, else 0).
    pub coarse_pixels: u64,
    /// Detections the coarse pass added.
    pub coarse_added: usize,
    /// Frame pixels the full-resolution searches thresholded: the small
    /// tracks' windows and the band ([`TrackedTagConfig::fine_pass`]).
    pub fine_pixels: u64,
    /// The band searched on this frame, when one was.
    pub fine_band: Option<usize>,
    /// Detections the full-resolution band and, on full-search frames, the
    /// small tracks' windows added.
    pub fine_added: usize,
    /// Missed tracks whose recovery window held a candidate quad at the
    /// prediction that did not decode: full search fails on it too, so
    /// these misses do not bring on a full search.
    pub unreadable: usize,
    /// Locked tracks re-locked directly on the full-resolution luma plane
    /// without level downscale or ROI thresholding
    /// ([`TrackedTagConfig::direct_relock`]).
    pub direct_relock_hits: usize,
    /// Horizontal discovery slice index scanned on this frame when incremental
    /// band-sliced discovery (`TagTrackerConfig::discovery_slices >= 2`) is
    /// enabled, or `None` when no discovery slice ran.
    pub discovery_slice: Option<u8>,
    /// New detections discovered and merged by the incremental discovery slice
    /// on this frame.
    pub discovery_added: usize,
    pub update: TrackUpdate,
    /// Live tracks after the update.
    pub tracks: usize,
}

/// Tracked ArUco/AprilTag detector; see the module docs.
pub struct TrackedTagDetector {
    search: Box<TrackWindowSearch>,
    full_window_pass: bool,
    window_only_margin: f32,
    stages: Box<DecodeStages>,
    edge_offset: f32,
    tracker: Box<TagTracker>,
    cue: FrameChangeCue,
    level_quads: ArucoQuads,
    subpixel: RefinedCorners,
    /// Detections of the recovery pass, before they join the output.
    recovered: TrackedTagOutput,
    /// Candidate quads of the full-search window pass, and their sub-pixel
    /// corners.
    window_quads: ArucoQuads,
    window_subpixel: RefinedCorners,
    /// Probation windows ([`probation_windows_into`]): around the quads the
    /// last full search decoded and the validator turned away, searched on
    /// every tracked frame until the next full search. At most `max_tracks`.
    probation: Vec<TrackRoi>,
    /// Whether probation windows are collected and searched on tracked frames
    /// ([`TrackedTagConfig::probation_pass`]).
    probation_pass: bool,
    /// The full search's detections of the current frame (id, refined
    /// corners), before the window pass.
    full_pairs: Vec<(u32, [PointF; 4])>,
    /// The coarse pass; `None` with [`TrackedTagConfig::coarse_pass`] off.
    coarse: Option<Box<CoarseSearch>>,
    /// The next tracked frame runs the coarse pass (set by a full search).
    coarse_due: bool,
    /// Frames begun or run, for the staleness check of
    /// [`TrackedTagSlices`].
    slice_generation: u64,
    /// The full-resolution searches; `None` with
    /// [`TrackedTagConfig::fine_pass`] off.
    fine: Option<Box<FineSearch>>,
    /// The half level [`Self::apply_still_frame_into`] builds, reused from
    /// image to image, and its lazily-allocated sliced state.
    still_level: Option<FrameLease>,
    still_slices: Option<Box<TrackedTagSlices>>,
    /// The half/quarter level [`Self::apply_frame_into`] builds where a frame's
    /// passes read it, reused from frame to frame (`None` until the first
    /// such frame, and while one runs).
    lazy_level: Option<Box<LazyLevel>>,
    /// Power-of-two downscale shift for [`Self::apply_frame_into`] (`1` = 2×
    /// half-res default, `2` = 4× quarter-res for high-resolution 720p/1080p
    /// acquisition and tracking; decoding and corner refinement still run on
    /// the full-resolution frame).
    level_shift: u8,
    /// Original unshifted quad-finder config from construction so
    /// [`Self::with_level_shift`] can cleanly rescale level thresholds for
    /// `shift = 1` (2×) vs `shift = 2` (4×).
    base_quads_cfg: CandidateQuadFinderConfig,
    /// Frame index of the most recent [`FrameChangeCue`] sample, used to detect
    /// stale multi-frame baselines after long `defer_change_cue` runs.
    cue_last_frame: Option<u64>,
    /// Next horizontal strip index for incremental band-sliced discovery
    /// (`TagTrackerConfig::discovery_slices >= 2`).
    discovery_slice_idx: u8,
    /// Frame-throttle counter suppressing dense-board discovery slices on
    /// heavy locked frames (`direct_relock_hits >= 10` -> every 2nd frame;
    /// `>= 20` -> every 3rd frame).
    discovery_throttle_tick: u8,
    /// Opt-in direct corner-relock + validated decode fast path on locked
    /// tracked frames ([`TrackedTagConfig::direct_relock`]).
    direct_relock: bool,
    /// Opt-in clamped temporal corner-velocity extrapolation before direct
    /// relock ([`TrackedTagConfig::relock_velocity_extrapolation`]).
    relock_velocity_extrapolation: bool,
    /// Maximum per-corner Euclidean displacement (px) for relock velocity
    /// extrapolation ([`TrackedTagConfig::relock_max_velocity_px`]).
    relock_max_velocity_px: f32,
    /// Reusable direct-relock scratch buffers (preallocated to `max_tracks`
    /// when `direct_relock` is enabled; zero per-frame heap allocation).
    relock_candidates: Vec<RelockCandidate>,
    /// Parallel to `relock_candidates`: `(track_index, shifted_by_velocity)`.
    relock_track_indices: Vec<(usize, bool)>,
    relock_matched: Vec<usize>,
    relock_matched_w1: Vec<usize>,
    relock_hit_flags: Vec<bool>,
    relock_fallback_rois: Vec<TrackRoi>,
    /// Track IDs that missed direct relock on the previous tracked frame (e.g.
    /// intermittently clipped border tags). When non-empty alongside healthy
    /// tracks on a multi-core executor, the next tracked frame skips
    /// speculative discovery and runs healthy `direct_relock` in parallel with
    /// the missed/border track's fallback ROI inside a single barrier.
    relock_prev_missed_ids: Vec<u32>,
}

/// Half-level rows [`TrackedTagDetector::apply_still_frame_into`] builds and
/// thresholds in one step, with the quarter-level rows they complete: the
/// rows it wrote are still in cache when the threshold reads them. Bigger
/// strips measured the same on the CM5, smaller ones slower.
const STILL_LEVEL_STRIP_ROWS: usize = 16;

/// Smallest larger bounding-box side, in level pixels, of a component the
/// level search traces (`CandidateQuadFinderConfig::min_side`): 6 on the
/// half level is a 12 px component in the frame. Textured frames have
/// thousands of small blobs that never decode; skipping the ones under this
/// size takes them out of tracing, Douglas-Peucker and decode.
/// Measured on the comparison corpus (all sizes and the range set), its
/// real-image sets and the recording: no detection changes at 6; at 7 four
/// tags of the 640x480 real set are lost. The coarse and full-resolution
/// searches keep every component.
pub const LEVEL_MIN_COMPONENT_SIDE: u32 = 6;

impl TrackedTagDetector {
    /// Cells across the black square of the markers it decodes, border
    /// included.
    pub fn marker_cells(&self) -> u8 {
        self.stages.decoder.marker_cells()
    }

    #[inline(never)]
    pub fn new(stages: TrackedTagStages, config: TrackedTagConfig) -> Self {
        let max_tracks = config.tracking.max_tracks;
        let marker_cells = stages.decoder.marker_cells();
        let mut window_mask = stages.mask;
        window_mask.adaptive.offset = config.window_threshold_offset;
        let level_quads = CandidateQuadFinderConfig {
            min_side: stages.quads.min_side.max(LEVEL_MIN_COMPONENT_SIDE),
            ..stages.quads
        };
        let mut search =
            TrackWindowSearch::new_boxed(stages.mask, window_mask, level_quads, max_tracks);
        let mut coarse = config
            .coarse_pass
            .then(|| CoarseSearch::new_boxed(stages.mask, stages.quads));
        if stages.mask.adaptive.radius == 3 {
            let base_offset = stages.mask.adaptive.offset.unsigned_abs().clamp(1, 255) as u8;
            search.set_tile_extrema(Some(eidos_mask::TileExtremaConfig {
                tile: 2,
                min_contrast: 18,
                mode: eidos_mask::TileCutoffMode::AdaptiveMean {
                    offset: base_offset,
                    range_shift: 3,
                },
            }));
            if let Some(c) = coarse.as_deref_mut() {
                c.set_tile_extrema(
                    Some(eidos_mask::TileExtremaConfig {
                        tile: 4,
                        min_contrast: 32,
                        mode: eidos_mask::TileCutoffMode::AdaptiveMean {
                            offset: base_offset.saturating_add(4),
                            range_shift: 3,
                        },
                    }),
                    Some(10),
                );
            }
        }
        let fine = config
            .fine_pass
            .then(|| FineSearch::new_boxed(stages.mask, window_mask, stages.quads, max_tracks));
        let decode_stages = DecodeStages::new_boxed(
            stages.decoder,
            stages.validator,
            stages.refiner.with_marker_cells(marker_cells),
        );
        let tracker = new_tracker_boxed(config.tracking);
        Self {
            search,
            full_window_pass: config.full_window_pass,
            window_only_margin: config.window_only_margin,
            stages: decode_stages,
            edge_offset: stages.edge_offset,
            tracker,
            cue: FrameChangeCue::new(config.change_step),
            level_quads: ArucoQuads::default(),
            subpixel: RefinedCorners::default(),
            recovered: TrackedTagOutput::default(),
            window_quads: ArucoQuads::default(),
            window_subpixel: RefinedCorners::default(),
            probation: if config.probation_pass {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            probation_pass: config.probation_pass,
            full_pairs: if config.full_window_pass {
                Vec::with_capacity(config.tracking.max_tracks)
            } else {
                Vec::new()
            },
            coarse,
            coarse_due: false,
            slice_generation: 0,
            still_level: None,
            still_slices: None,
            lazy_level: None,
            level_shift: 1,
            base_quads_cfg: stages.quads,
            cue_last_frame: None,
            discovery_slice_idx: 0,
            discovery_throttle_tick: 0,
            direct_relock: config.direct_relock,
            relock_velocity_extrapolation: config.relock_velocity_extrapolation,
            relock_max_velocity_px: config.relock_max_velocity_px,
            relock_candidates: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            relock_track_indices: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            relock_matched: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            relock_matched_w1: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            relock_hit_flags: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            relock_fallback_rois: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            relock_prev_missed_ids: if config.direct_relock {
                Vec::with_capacity(max_tracks)
            } else {
                Vec::new()
            },
            fine,
        }
    }

    /// Convenience constructor for high-FPS MCU / embedded tag tracking:
    /// combines [`TrackedTagStages::fast`] ([`CornerRefinerConfig::FAST`]) with
    /// [`TrackedTagConfig::FAST_TRACK`] (`O(ROI)` tracked frames, no full-res
    /// `fine_pass` band sweep or `coarse_pass`), referencing only `dictionary`
    /// so bare-metal linkers dead-strip all unused dictionary tables.
    #[inline(never)]
    pub fn new_fast(dictionary: &'static ArucoDictionary) -> Self {
        Self::new(
            TrackedTagStages::fast(dictionary),
            TrackedTagConfig::FAST_TRACK,
        )
    }

    /// Selects the power-of-two downscale level shift for
    /// [`Self::apply_frame_into`] and [`Self::apply_frame_into_with_executor`]:
    /// `1` = 2× half-resolution (default), `2` = 4× quarter-resolution (4×
    /// fewer full-search and ROI mask pixels on 720p/1080p streams, with
    /// decode and corner refinement still running on the full-resolution
    /// frame). Values outside `1..=2` are clamped.
    ///
    /// Automatically scales the level quad-finder minimum component size and
    /// Douglas-Peucker floor to match the downscale factor so small dense tags
    /// (down to 16–24 full-res px) remain detectable at `shift = 2`.
    #[inline(never)]
    pub fn with_level_shift(mut self, shift: u8) -> Self {
        let shift = shift.clamp(1, 2);
        self.level_shift = shift;
        self.lazy_level = None;
        let scaled_quads = if shift == 2 {
            CandidateQuadFinderConfig {
                min_side: (self.base_quads_cfg.min_side.max(LEVEL_MIN_COMPONENT_SIDE) >> 1).max(3),
                min_width: self.base_quads_cfg.min_width.min(3),
                min_height: self.base_quads_cfg.min_height.min(3),
                solid_max_side: if self.base_quads_cfg.solid_max_side > 0 {
                    (self.base_quads_cfg.solid_max_side >> 1).max(6)
                } else {
                    0
                },
                dp_hull_fallback_min_side: (self.base_quads_cfg.dp_hull_fallback_min_side >> 1)
                    .max(4),
                douglas_peucker_min_x100: (self.base_quads_cfg.douglas_peucker_min_x100 >> 1)
                    .max(50),
                ..self.base_quads_cfg
            }
        } else {
            CandidateQuadFinderConfig {
                min_side: self.base_quads_cfg.min_side.max(LEVEL_MIN_COMPONENT_SIDE),
                ..self.base_quads_cfg
            }
        };
        let max_tracks = self.tracker.config().max_tracks;
        let tile_cfg = self.search.tile_extrema.as_ref().map(|t| t.config());
        self.search = TrackWindowSearch::new_boxed(
            self.search.full_mask_cfg,
            self.search.window_mask_cfg,
            scaled_quads,
            max_tracks,
        );
        self.search.set_tile_extrema(tile_cfg);
        self
    }

    /// Returns the configured level downscale shift (`1` = 2×, `2` = 4×).
    pub fn level_shift(&self) -> u8 {
        self.level_shift
    }

    /// Enables or disables the direct corner-relock + validated decode fast
    /// path on locked tracked frames ([`TrackedTagConfig::direct_relock`]).
    pub fn with_direct_relock(mut self, enabled: bool) -> Self {
        self.direct_relock = enabled;
        if enabled {
            let cap = self.tracker.config().max_tracks;
            self.relock_candidates.reserve(cap);
            self.relock_track_indices.reserve(cap);
            self.relock_matched.reserve(cap);
            self.relock_matched_w1.reserve(cap);
            self.relock_hit_flags.reserve(cap);
            self.relock_fallback_rois.reserve(cap);
            self.relock_prev_missed_ids.reserve(cap);
        }
        self
    }

    /// Whether the direct corner-relock fast path is enabled.
    pub fn direct_relock(&self) -> bool {
        self.direct_relock
    }

    /// Enables or disables probation-window searching on tracked frames
    /// ([`TrackedTagConfig::probation_pass`]).
    pub fn with_probation_pass(mut self, enabled: bool) -> Self {
        self.probation_pass = enabled;
        if enabled {
            self.probation.reserve(self.tracker.config().max_tracks);
        } else {
            self.probation.clear();
        }
        self
    }

    /// Whether probation-window searching is enabled on tracked frames.
    pub fn probation_pass(&self) -> bool {
        self.probation_pass
    }

    /// Enables or disables clamped temporal corner-velocity extrapolation
    /// before direct corner relock
    /// ([`TrackedTagConfig::relock_velocity_extrapolation`]).
    pub fn with_relock_velocity_extrapolation(mut self, enabled: bool) -> Self {
        self.relock_velocity_extrapolation = enabled;
        self
    }

    /// Whether clamped temporal corner-velocity extrapolation before direct
    /// corner relock is enabled.
    pub fn relock_velocity_extrapolation(&self) -> bool {
        self.relock_velocity_extrapolation
    }

    /// Sets the maximum per-corner Euclidean displacement (in full-frame
    /// pixels) for direct-relock velocity extrapolation
    /// ([`TrackedTagConfig::relock_max_velocity_px`]). Non-finite or negative
    /// values clamp to `0.0`.
    pub fn with_relock_max_velocity(mut self, max_velocity_px: f32) -> Self {
        self.relock_max_velocity_px = if max_velocity_px.is_finite() {
            max_velocity_px.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Returns the maximum per-corner displacement (px) for direct-relock
    /// velocity extrapolation.
    pub fn relock_max_velocity(&self) -> f32 {
        self.relock_max_velocity_px
    }

    /// Enables or disables incremental horizontal band-sliced discovery
    /// ([`TagTrackerConfig::discovery_slices`]).
    ///
    /// - `0` or `1` (default): legacy monolithic full-frame search cadence.
    /// - `>= 2` (e.g. `4`, `6`, or `8`): suppresses startup, periodic,
    ///   change-cue, and tag-loss full-frame searches and instead scans ONE
    ///   overlapping horizontal discovery strip per frame alongside fast
    ///   tracked relock, eliminating full-search latency spikes (`P50 ≈ MAX`)
    ///   while sweeping the entire FOV every `slices` frames.
    pub fn with_discovery_slices(mut self, slices: u8) -> Self {
        self.tracker.set_discovery_slices(slices);
        self.discovery_slice_idx = 0;
        self.discovery_throttle_tick = 0;
        self
    }

    /// Returns the configured incremental discovery slice count (`0`/`1` = off).
    pub fn discovery_slices(&self) -> u8 {
        self.tracker.config().discovery_slices
    }

    /// Sets the hard upper bound on novel candidate quads decoded per
    /// incremental discovery slice (`0` = unlimited; default `32`).
    pub fn with_max_discovery_quads_per_slice(mut self, max_quads: u16) -> Self {
        self.tracker.set_max_discovery_quads_per_slice(max_quads);
        self
    }

    /// Returns the maximum novel candidate quads decoded per discovery slice.
    pub fn max_discovery_quads_per_slice(&self) -> u16 {
        self.tracker.config().max_discovery_quads_per_slice
    }

    /// Convenience constructor for high-resolution (720p / 1080p) high-FPS
    /// tracking: combines [`Self::new_fast`] with 4× quarter-resolution
    /// acquisition and ROI search ([`Self::with_level_shift`]`(2)`), keeping
    /// full-resolution decode and sub-pixel corner refinement.
    pub fn new_fast_coarse(dictionary: &'static ArucoDictionary) -> Self {
        Self::new_fast(dictionary).with_level_shift(2)
    }

    pub fn tracker(&self) -> &TagTracker {
        &self.tracker
    }

    /// Makes the next frame a full search.
    pub fn request_full_search(&mut self) {
        self.tracker.request_full_search();
    }

    /// Starts the full-resolution band sweep at band `band` (taken modulo the
    /// frame's [`fine_band_count`]) instead of band 0, until the next
    /// [`Self::reset`]. Bench-only: the sweep's starting phase alone moves a
    /// recording's tracked count, so the recording gate runs every start.
    #[cfg(feature = "bench-hooks")]
    pub fn start_fine_sweep_at(&mut self, band: usize) {
        if let Some(fine) = self.fine.as_mut() {
            fine.band = band;
        }
    }

    /// Drops every track and the change cue's previous frame; the next frame
    /// is a full search.
    pub fn reset(&mut self) {
        self.tracker.reset();
        self.cue.reset();
        self.cue_last_frame = None;
        self.discovery_slice_idx = 0;
        self.discovery_throttle_tick = 0;
        self.relock_prev_missed_ids.clear();
        self.coarse_due = false;
        self.probation.clear();
        if let Some(fine) = self.fine.as_mut() {
            fine.band = 0;
        }
    }

    /// Windows of the last tracked pass, level pixels.
    pub fn last_rois(&self) -> &[FrameRoi] {
        self.search.rois()
    }

    /// Candidate quads of the last pass, level pixels.
    pub fn level_quads(&self) -> &ArucoQuads {
        &self.level_quads
    }

    /// Starts a frame whose rows arrive top to bottom: `args` are the
    /// frame and level buffers, filled from the top as the rows arrive
    /// ([`Self::rows_ready`]), and `slices` the frame's state. Reads no
    /// pixels. [`Self::finish`] on the complete frame then gives exactly
    /// what [`Self::apply_into`] gives for it, however the rows arrived; the
    /// work the rows allow is done as they arrive instead of all at the end.
    pub fn begin_frame(
        &mut self,
        args: TrackedTagArgs<'_>,
        slices: &mut TrackedTagSlices,
    ) -> EidosResult<()> {
        self.begin_frame_from(None, args, slices)
    }

    /// [`Self::begin_frame`] for the stage nodes, which hold the tracker
    /// apart: the frame's speculative plan comes from `tracker`, and the
    /// coarse pass is due when `coarse_due` is. The searches begun are this
    /// detector's; the frame is finished piece by piece by the
    /// stage nodes: [`Self::finish_change`], [`Self::finish_full_search`],
    /// [`TrackWindowSearch::apply_windows_sliced_into`],
    /// [`Self::coarse_new_detections_into`], [`Self::fine_band_into`] and
    /// [`Self::fine_tracked_into`], each with the same result as on the
    /// complete frame. The tracker is not changed.
    pub fn begin_frame_with(
        &mut self,
        tracker: &TagTracker,
        coarse_due: bool,
        args: TrackedTagArgs<'_>,
        slices: &mut TrackedTagSlices,
    ) -> EidosResult<()> {
        self.begin_frame_from(Some((tracker, coarse_due)), args, slices)
    }

    fn begin_frame_from(
        &mut self,
        planner: Option<(&TagTracker, bool)>,
        args: TrackedTagArgs<'_>,
        slices: &mut TrackedTagSlices,
    ) -> EidosResult<()> {
        // A new frame: slices begun before it are stale from now on.
        self.slice_generation = self.slice_generation.wrapping_add(1);
        slices.started = false;
        match self.begin_frame_state(planner, args, slices) {
            Ok(()) => {
                slices.started = true;
                slices.generation = self.slice_generation;
                slices.ready = (0, 0);
                slices.heights = (
                    size_of_frame(args.frame).1 as usize,
                    size_of_frame(args.level).1 as usize,
                );
                Ok(())
            }
            Err(error) => {
                // Nothing half-started is left for rows_ready or finish.
                self.abandon(slices);
                Err(error)
            }
        }
    }

    /// The fallible part of [`Self::begin_frame`]: the frame's speculative
    /// plan and the searches it starts.
    fn begin_frame_state(
        &mut self,
        planner: Option<(&TagTracker, bool)>,
        args: TrackedTagArgs<'_>,
        slices: &mut TrackedTagSlices,
    ) -> EidosResult<()> {
        let (tracker, coarse_due) = planner.unwrap_or((&self.tracker, self.coarse_due));
        let frame_size = size_of_frame(args.frame);
        let level_size = size_of_frame(args.level);
        if level_size.0 > frame_size.0 || level_size.1 > frame_size.1 {
            return Err(EidosError::IncompatibleFrames {
                reason: "tracked detector level is larger than the frame",
            });
        }
        // A full search due without the change measure is due whatever it
        // is, so its level search can start on the first rows.
        slices.full = tracker.full_search_due(None);
        slices.windows.clear();
        slices.fine.clear();
        CoarseSearch::stop_slices(&mut slices.coarse);
        slices.change_threshold = tracker.config().change_threshold;
        slices.cue_on = slices.change_threshold > 0.0;
        if slices.cue_on {
            let rows =
                eidos_frame::luma_source_ref(args.level, eidos_frame::LumaPolicy::PreferNative)?
                    .rows()?;
            self.cue
                .begin_slices(rows.width(), rows.len(), &mut slices.cue);
        }
        if slices.full {
            self.search
                .begin_full_slices(args.level, &mut slices.level)?;
        } else {
            // The plan the frame gets unless its change measure makes it a
            // full search (the windows do not depend on the measure), and
            // its tracked pass's level windows, searched as rows land.
            let planned = slices.planned.get_or_insert_with(|| tracker.clone());
            planned.clone_from(tracker);
            planned.plan_frame(frame_size.0, frame_size.1, None);
            slices.level_windows.clear();
            let fine = self.fine.is_some();
            slices.level_windows.extend(
                planned
                    .rois()
                    .iter()
                    .filter(|roi| !(fine && is_frame_window(planned, roi)))
                    .copied(),
            );
            self.search.level_window_rois(
                level_size,
                &slices.level_windows,
                frame_size,
                &mut slices.windows.rois,
            );
            slices.windows.spans.resize(slices.windows.rois.len(), None);
            // The coarse pass runs on the first tracked frame with room for
            // it after a full search (and no recovery pass, known only at
            // the end).
            let coarse_planned = coarse_due && coarse_fits(planned.rois(), frame_size, level_size);
            if let (Some(coarse), true) = (self.coarse.as_mut(), coarse_planned) {
                coarse.begin_slices(args.frame, args.level, &mut slices.coarse)?;
            }
            if let Some(fine) = self.fine.as_ref() {
                // The band due and the frame windows, and the frame rows
                // their searches and decodes read.
                let early = &mut slices.fine;
                let band = fine.band_due(frame_size);
                // The band runs on a light tracked frame with no coarse
                // pass (and no recovery pass, known only at the end).
                let coarse = self.coarse.is_some() && coarse_planned;
                let room = fine_band_fits(planned.rois(), frame_size, level_size);
                early.band = (room && !coarse).then_some(band);
                fine.search.level_window_rois(
                    frame_size,
                    &[fine_band(band, frame_size)],
                    frame_size,
                    &mut slices.rois,
                );
                early.band_rows = rows_below(&slices.rois, frame_size.1);
                early.small.extend(
                    planned
                        .rois()
                        .iter()
                        .filter(|roi| is_frame_window(planned, roi))
                        .map(|roi| fit_window(*roi, FINE_WINDOW_MAX_AREA)),
                );
                fine.search.level_window_rois(
                    frame_size,
                    &early.small,
                    frame_size,
                    &mut slices.rois,
                );
                early.small_rows = rows_below(&slices.rois, frame_size.1);
            }
        }
        Ok(())
    }

    /// Rows `0..frame_rows` of the frame and `0..level_rows` of the level
    /// are final: does the work they allow. Rows past them are not read.
    pub fn rows_ready(
        &mut self,
        args: TrackedTagArgs<'_>,
        frame_rows: usize,
        level_rows: usize,
        slices: &mut TrackedTagSlices,
    ) -> EidosResult<()> {
        if !slices.started {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tracked detector rows arrived before begin_frame",
            });
        }
        if slices.generation != self.slice_generation {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tracked detector ran another frame since begin_frame",
            });
        }
        debug_assert!(
            frame_rows >= slices.ready.0 && level_rows >= slices.ready.1,
            "rows_ready watermarks only move forward"
        );
        debug_assert!(
            frame_rows <= slices.heights.0 && level_rows <= slices.heights.1,
            "rows_ready watermarks within the frame and level heights"
        );
        slices.ready = (frame_rows, level_rows);
        if slices.cue_on {
            let rows =
                eidos_frame::luma_source_ref(args.level, eidos_frame::LumaPolicy::PreferNative)?
                    .rows()?;
            self.cue.advance_slices(rows, level_rows, &mut slices.cue)?;
            let threshold = slices.change_threshold;
            if !slices.full && self.cue.exceeds_so_far(&slices.cue, threshold) {
                // The frame changed enough to be a full search whatever its
                // remaining rows hold: its level search starts now.
                slices.full = true;
                slices.windows.clear();
                slices.fine.clear();
                CoarseSearch::stop_slices(&mut slices.coarse);
                self.search
                    .begin_full_slices(args.level, &mut slices.level)?;
            }
        }
        if slices.full {
            self.search
                .advance_full_slices(args.level, level_rows, &mut slices.level)?;
        } else {
            self.search
                .advance_windows(args.level, level_rows, &mut slices.windows)?;
            if let Some(coarse) = self.coarse.as_mut() {
                coarse.advance_slices(args.level, level_rows, &mut slices.coarse)?;
            }
            if let Some(fine) = self.fine.as_mut() {
                let early = &mut slices.fine;
                if let Some(band) = early.band
                    && early.band_pixels.is_none()
                    && frame_rows >= early.band_rows
                {
                    early.band_pixels = Some(fine.band_at(
                        &mut self.stages,
                        self.edge_offset,
                        args.frame,
                        band,
                        &mut early.band_found,
                    )?);
                }
                if !early.small.is_empty()
                    && early.small_pixels.is_none()
                    && frame_rows >= early.small_rows
                {
                    early.small_pixels = Some(fine.small_found(
                        &mut self.stages,
                        self.edge_offset,
                        args.frame,
                        &early.small,
                        false,
                        &mut early.small_found,
                    )?);
                }
            }
        }
        Ok(())
    }

    /// Finishes the frame [`Self::begin_frame`] started, now complete: the
    /// detections, tracks and report of [`Self::apply_into`] on it.
    pub fn finish(
        &mut self,
        args: TrackedTagArgs<'_>,
        slices: &mut TrackedTagSlices,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        if !slices.started {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tracked detector finish without begin_frame",
            });
        }
        slices.started = false;
        if slices.generation != self.slice_generation {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tracked detector ran another frame since begin_frame",
            });
        }
        self.frame_into(
            args.frame,
            &mut LevelInput::Given(args.level),
            Some(slices),
            false,
            out,
            &eidos_core::InlineExecutor,
        )
    }

    /// Drops a frame [`Self::begin_frame`] started: the tracks are left as
    /// they were.
    pub fn abandon(&mut self, slices: &mut TrackedTagSlices) {
        slices.started = false;
        slices.full = false;
        slices.windows.clear();
        slices.fine.clear();
        CoarseSearch::stop_slices(&mut slices.coarse);
    }

    /// Detects the tags of one frame into `out`; see the module docs.
    pub fn apply_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        self.apply_into_with_executor(args, out, &eidos_core::InlineExecutor)
    }

    /// Runs [`Self::apply_into`] dispatching full-search adaptive compact-run
    /// thresholding, candidate quad decoding, and sub-pixel corner refinement
    /// through `exec`.
    pub fn apply_into_with_executor(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<TrackedFrameReport> {
        // A frame begun with begin_frame and not finished is stale now.
        self.slice_generation = self.slice_generation.wrapping_add(1);
        self.frame_into(
            args.frame,
            &mut LevelInput::Given(args.level),
            None,
            false,
            out,
            exec,
        )
    }

    /// [`Self::apply_frame_into_ref`] on a lease from a pool with any metadata
    /// type (`FrameLease<()>` included): the frame's CPU read window is open
    /// for the call and closed when it returns; nothing is copied.
    pub fn apply_frame_into<M>(
        &mut self,
        frame: &FrameLease<M>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_frame_into_ref(
            FrameRef::new(frame.entry(), read.bytes(), frame.memory_kind()),
            out,
        )
    }

    /// [`Self::apply_into`] for a frame with no level: the half-size box
    /// level (each pixel the rounded mean of a 2x2 block, as
    /// `with_box_pyramid_in` and [`Self::apply_still_frame_into`] build it)
    /// is built only where the frame's passes read it. A full search or a
    /// coarse pass reads all of it; a tracked frame reads its windows
    /// (grown by the band) and the change cue's rows (every
    /// [`FrameChangeCue::step`]-th). Every pixel a pass reads is
    /// the one a whole level holds, so the detections, tracks and report
    /// are those of building the level and calling [`Self::apply_into`].
    /// The level buffer is kept for the next frame of its size.
    pub fn apply_frame_into_ref(
        &mut self,
        frame: FrameRef<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        self.apply_frame_into_with_executor(frame, out, &eidos_core::InlineExecutor)
    }

    /// Runs [`Self::apply_frame_into`] dispatching the half-size 2x2 box
    /// downscale, full-search compact-run thresholding, quad decoding, and
    /// corner refinement through `exec`.
    ///
    /// Matches [`Self::apply_frame_into`] bit-for-bit across any worker count
    /// or heterogeneous band weights.
    pub fn apply_frame_into_with_executor<'a>(
        &mut self,
        frame: impl Into<FrameRef<'a>>,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<TrackedFrameReport> {
        let frame: FrameRef<'a> = frame.into();
        self.slice_generation = self.slice_generation.wrapping_add(1);
        let mut lazy = self.lazy_level.take().unwrap_or_default();
        let shift = self.level_shift;
        let result = match lazy.begin_with_executor(frame, shift, exec) {
            Ok(()) => self.frame_into(
                frame,
                &mut LevelInput::Lazy {
                    frame,
                    lazy: &mut lazy,
                },
                None,
                false,
                out,
                exec,
            ),
            Err(error) => Err(error),
        };
        self.lazy_level = Some(lazy);
        result
    }

    /// [`Self::apply_into`], with the level search of a sliced full-search
    /// frame finished from `slices` instead of run whole.
    fn frame_into(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        mut slices: Option<&mut TrackedTagSlices>,
        skip_change_cue: bool,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<TrackedFrameReport> {
        let frame_size = size_of_frame(frame);
        let level_size = size_of_frame(level.level());
        if level_size.0 > frame_size.0 || level_size.1 > frame_size.1 {
            return Err(EidosError::IncompatibleFrames {
                reason: "tracked detector level is larger than the frame",
            });
        }
        let tracking = self.tracker.config();
        let sliced_discovery = tracking.discovery_slices >= 2;
        let plan_stage = StageScope::enter("tag.plan");
        // When `direct_relock` is enabled with active locked tracks (`missed == 0`)
        // and no periodic/pending full search is due, defer the whole-frame
        // change-cue PSRAM scan until AFTER `direct_relock`: if every active
        // track cleanly re-locks on the full-res plane, skip the 480–1,920
        // scattered PSRAM reads completely (saving 5–6 ms on 720p/1080p MCUs!).
        // If any track fails direct relock, measure the change cue before
        // recovery/update so `loss_escalation_change` behaves identically.
        // When `sliced_discovery` is active, monolithic change-cue / loss full
        // searches are disabled altogether, so skip the change cue completely.
        let defer_change_cue = !sliced_discovery
            && self.direct_relock
            && slices.is_none()
            && tracking.change_threshold > 0.0
            && !self.tracker.full_search_due(None)
            && !self.tracker.tracks().is_empty()
            && self.tracker.tracks().iter().all(|t| t.missed == 0);
        let change = match slices.as_deref_mut() {
            // Measured as the level's rows arrived.
            Some(slices) => {
                let c = self.finish_change(level.level(), slices)?;
                self.cue_last_frame = Some(self.tracker.plan().frame.saturating_add(1));
                c
            }
            None if !skip_change_cue
                && !sliced_discovery
                && tracking.change_threshold > 0.0
                && !defer_change_cue =>
            {
                let next_frame = self.tracker.plan().frame.saturating_add(1);
                let stale = self
                    .cue_last_frame
                    .is_some_and(|last| next_frame.saturating_sub(last) > 4);
                let c = self.measure_level_change(level)?;
                self.cue_last_frame = Some(next_frame);
                if stale { None } else { c }
            }
            None => None,
        };
        let plan = self.tracker.plan_frame(frame_size.0, frame_size.1, change);
        drop(plan_stage);
        // Whether this frame, if tracked, has room for a due coarse pass
        // (decided on the planned windows, before any search). Skip ROI scans
        // completely when the optional coarse/fine passes are not configured.
        let coarse_room =
            self.coarse.is_some() && coarse_fits(self.tracker.rois(), frame_size, level_size);
        let fine_room =
            self.fine.is_some() && fine_band_fits(self.tracker.rois(), frame_size, level_size);
        if let Some(fine) = self.fine.as_mut() {
            fine.seen.clear();
        }
        let mut report = TrackedFrameReport {
            change,
            ..TrackedFrameReport::default()
        };
        if plan.full_search.is_none() {
            report.tracked_pass = true;
            let early = slices.as_deref_mut();
            let mut ran_direct_relock_fallback = false;
            let mut fallback_tracks = 0usize;
            let mut discovery_done = false;
            let mut expected_fallback_count = 0usize;
            let mut healthy_relock_count = 0usize;
            if exec.worker_count() >= 2 && self.direct_relock && early.is_none() {
                for roi in self.tracker.rois() {
                    let Some(track) = self.tracker.tracks().get(roi.track) else {
                        continue;
                    };
                    if self.is_expected_fallback_track(track) {
                        expected_fallback_count += 1;
                    } else {
                        healthy_relock_count += 1;
                    }
                }
            }
            let can_overlap_relock_fallback = exec.worker_count() >= 2
                && self.direct_relock
                && early.is_none()
                && self.fine.is_none()
                && expected_fallback_count > 0
                && expected_fallback_count <= 4
                && healthy_relock_count > 0
                && healthy_relock_count <= 12;
            let overlap_discovery_due = if self.tracker.rois().len() >= 20 {
                self.discovery_throttle_tick.is_multiple_of(3)
            } else if self.tracker.rois().len() >= 10 {
                (self.discovery_throttle_tick & 1) == 0
            } else {
                true
            };
            let can_overlap_relock_discovery = exec.worker_count() >= 2
                && sliced_discovery
                && self.direct_relock
                && early.is_none()
                && !self.tracker.rois().is_empty()
                && self.tracker.rois().len() <= 64
                && (!self.probation_pass || self.probation.is_empty())
                && self.search.can_fuse_box_downscale()
                && matches!(level, LevelInput::Lazy { frame, .. } if is_box_downscale_luma_source(*frame))
                && expected_fallback_count == 0
                && overlap_discovery_due;
            let all_relocked = if self.tracker.rois().is_empty() && sliced_discovery {
                self.relock_prev_missed_ids.clear();
                out.validated.kept.items.clear();
                out.validated.rejected.clear();
                out.corners.items.clear();
                out.refined.items.clear();
                self.level_quads.items.clear();
                true
            } else if can_overlap_relock_fallback {
                let relocked = self.overlap_relock_and_fallback_rois_with_executor(
                    frame,
                    level,
                    frame_size,
                    level_size,
                    plan.frame,
                    &mut report,
                    out,
                    exec,
                )?;
                ran_direct_relock_fallback = report.rois > 0;
                fallback_tracks = self.relock_fallback_rois.len();
                relocked
            } else if can_overlap_relock_discovery {
                let (relocked, disc_done) = self.overlap_relock_and_discovery_slice_with_executor(
                    frame,
                    level,
                    frame_size,
                    level_size,
                    plan.frame,
                    &mut report,
                    out,
                    exec,
                )?;
                ran_direct_relock_fallback = report.rois > 0;
                fallback_tracks = self.relock_fallback_rois.len();
                discovery_done = disc_done;
                relocked
            } else if self.direct_relock && early.is_none() && !self.tracker.rois().is_empty() {
                let relocked = self.direct_relock_pass_with_executor(
                    frame,
                    level,
                    frame_size,
                    level_size,
                    plan.frame,
                    &mut report,
                    out,
                    exec,
                )?;
                ran_direct_relock_fallback = report.rois > 0;
                fallback_tracks = self.relock_fallback_rois.len();
                relocked
            } else {
                let args = TrackedTagArgs {
                    frame,
                    level: level.windows(&self.search, self.tracker.rois(), frame_size)?,
                };
                report.level_pixels =
                    self.windows_pass_with_executor(args, false, early, &mut report, out, exec)?;
                report.rois = self.search.rois().len();
                false
            };
            if defer_change_cue && !all_relocked {
                let stale = self
                    .cue_last_frame
                    .is_some_and(|last| plan.frame.saturating_sub(last) > 4);
                let raw = self.measure_level_change(level)?;
                self.cue_last_frame = Some(plan.frame);
                let deferred = if stale { None } else { raw };
                self.tracker.set_change(deferred);
                report.change = deferred;
            }
            if !all_relocked
                && !sliced_discovery
                && !(ran_direct_relock_fallback && fallback_tracks >= 4)
                && tracking.loss_search == LossSearch::Recover
                && self.tracker.fill_recovery_rois(detection_pairs(out)) > 0
            {
                self.recovery_pass_with_executor(frame, level, frame_size, &mut report, out, exec)?;
            }
            if self.probation_pass && !self.probation.is_empty() {
                eidos_core::dataflow::set_pass(eidos_core::dataflow::P_PROBATION);
                let args = TrackedTagArgs {
                    frame,
                    level: level.windows(&self.search, &self.probation, frame_size)?,
                };
                report.probation_added =
                    self.probation_pass_with_executor(args, &mut report, out, exec)?;
            }
            let discovery_due = if discovery_done {
                if report.direct_relock_hits >= 10 {
                    self.discovery_throttle_tick = self.discovery_throttle_tick.wrapping_add(1);
                } else {
                    self.discovery_throttle_tick = 0;
                }
                false
            } else if report.direct_relock_hits >= 20 {
                let tick = self.discovery_throttle_tick;
                self.discovery_throttle_tick = tick.wrapping_add(1);
                tick.is_multiple_of(3)
            } else if report.direct_relock_hits >= 10 {
                let tick = self.discovery_throttle_tick;
                self.discovery_throttle_tick = tick.wrapping_add(1);
                (tick & 1) == 0
            } else {
                self.discovery_throttle_tick = 0;
                true
            };
            if sliced_discovery
                && !report.recovery_pass
                && !ran_direct_relock_fallback
                && discovery_due
            {
                self.discovery_slice_pass_with_executor(
                    frame,
                    level,
                    frame_size,
                    level_size,
                    &mut report,
                    out,
                    exec,
                )?;
            }
            if !sliced_discovery
                && tracking.loss_search == LossSearch::SameFrame
                && !all_relocked
                && !self.tracker.all_tracks_found(detection_pairs(out))
            {
                self.escalate_same_frame_full_search_with_executor(
                    frame,
                    level,
                    frame_size,
                    level_size,
                    &mut report,
                    out,
                    exec,
                )?;
            }
            report.candidate_quads = self.level_quads.items.len();
        } else {
            self.full_search_pass_with_executor(
                frame,
                level,
                slices.as_deref_mut(),
                frame_size,
                level_size,
                &mut report,
                out,
                exec,
            )?;
        }
        // On a full-search frame the level misses what only the frame shows:
        // the small tracks are searched in their predicted windows on the
        // frame, and what they add is merged in.
        if plan.full_search.is_some() && frame.has_luma_plane() {
            eidos_core::dataflow::set_pass(eidos_core::dataflow::P_FINE_WINDOWS);
            // Reads the frame only.
            let args = TrackedTagArgs {
                frame,
                level: level.level(),
            };
            self.fine_track_windows(args, &mut report, out)?;
        }
        // The coarse pass, on the frame's final plan: a full search leaves it
        // due, and the next tracked frame with room for it ([`coarse_fits`],
        // and no second pass) runs it, so no frame carries both (a stream's first frame included;
        // a single image runs it through `apply_still_into`).
        if self.coarse.is_some() {
            match self.tracker.plan().full_search {
                Some(_) => self.coarse_due = true,
                None if self.coarse_due && coarse_room && !report.recovery_pass => {
                    self.coarse_due = false;
                    let early = slices.as_deref_mut().map(|slices| &mut slices.coarse);
                    let args = TrackedTagArgs {
                        frame,
                        level: level.whole_with_executor(exec)?,
                    };
                    self.coarse_pass(args, &mut report, early, out)?;
                }
                None => {}
            }
        }
        // One band of the frame at full resolution, on a light tracked frame
        // that runs no other extra pass ([`fine_band_fits`], no recovery pass,
        // no coarse pass), so new small tags are found within a sweep.
        if self.fine.is_some()
            && frame.has_luma_plane()
            && self.tracker.plan().full_search.is_none()
            && fine_room
            && !report.recovery_pass
            && report.coarse_pixels == 0
        {
            let early = slices.map(|slices| &mut slices.fine);
            // Reads the frame only.
            let args = TrackedTagArgs {
                frame,
                level: level.level(),
            };
            self.fine_band_pass(args, &mut report, early, out)?;
        }
        let update_stage = StageScope::enter("tag.update");
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_NONE);
        report.update = self.tracker.update(detection_pairs(out));
        if let Some(fine) = self.fine.as_ref() {
            self.tracker
                .mark_full_res_sightings(fine.seen.iter().copied(), FINE_RELEASE_SIDE);
        }
        report.plan = self.tracker.plan();
        if report.plan.full_search.is_some() {
            self.tracker
                .mark_window_only(self.full_pairs.iter().copied());
        } else {
            self.tracker.mark_tracked_sightings();
        }
        drop(update_stage);
        report.tracks = self.tracker.tracks().len();
        Ok(report)
    }

    #[cold]
    #[inline(never)]
    fn recovery_pass_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        // Widened windows around the missed tracks only; the
        // found tracks keep what the tracked pass gave them.
        report.recovery_pass = true;
        // The retry is at the mask offset (full search's threshold).
        let mut recovered = core::mem::take(&mut self.recovered);
        let args = TrackedTagArgs {
            frame,
            level: level.windows(&self.search, self.tracker.rois(), frame_size)?,
        };
        let result =
            self.windows_pass_with_executor(args, true, None, report, &mut recovered, exec);
        report.level_pixels += *result.as_ref().unwrap_or(&0);
        report.recovery_rois = self.search.rois().len();
        report.rois += self.search.rois().len();
        let result = result.map(|_| ());
        report.recovered = merge_new_detections(
            TrackedDetectionsMut::of(out),
            TrackedDetections::of(&recovered),
        );
        self.recovered = recovered;
        result?;
        report.unreadable = mark_unreadable_tracks(&mut self.tracker, &self.subpixel);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    #[cold]
    #[inline(never)]
    fn escalate_same_frame_full_search_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.tracker
            .escalate_to_full_search(FullSearchReason::TrackLost);
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_FULL);
        report.level_pixels += match level {
            LevelInput::Lazy { frame, lazy }
                if self.search.can_fuse_box_downscale()
                    && !lazy.dirty
                    && is_box_downscale_luma_source(*frame) =>
            {
                self.search.apply_full_box_downscaled_into_with_executor(
                    *frame,
                    u32::from(lazy.shift),
                    &mut self.level_quads,
                    exec,
                )?
            }
            _ => self.search.apply_full_into_with_executor(
                level.whole_with_executor(exec)?,
                &mut self.level_quads,
                exec,
            )?,
        };
        self.decode_chain_with_executor(frame, level_size, frame_size, out, exec)
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn full_search_pass_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        slices: Option<&mut TrackedTagSlices>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.relock_prev_missed_ids.clear();
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_FULL);
        let can_fuse_lazy = slices.is_none()
            && self.search.can_fuse_box_downscale()
            && match level {
                LevelInput::Lazy { frame, lazy } => {
                    !lazy.dirty && is_box_downscale_luma_source(*frame)
                }
                LevelInput::Given(_) => false,
            };
        let want_fused_box4 = self.search.uses_tile_extrema() && self.coarse.is_some();
        report.level_pixels = if can_fuse_lazy {
            let LevelInput::Lazy { frame, lazy } = level else {
                unreachable!();
            };
            let box4_out = if want_fused_box4 {
                self.coarse.as_mut().map(|c| &mut c.fused_box4)
            } else {
                None
            };
            self.search
                .apply_full_box_downscaled_into_with_box4_executor(
                    *frame,
                    u32::from(lazy.shift),
                    &mut self.level_quads,
                    box4_out,
                    exec,
                )?
        } else {
            let level_frame = level.whole_with_executor(exec)?;
            let early = match slices {
                Some(slices) => {
                    let mut quads = core::mem::take(&mut self.level_quads);
                    let result = self.finish_full_search(level_frame, slices, &mut quads);
                    self.level_quads = quads;
                    result?
                }
                None => None,
            };
            match early {
                Some(pixels) => pixels,
                None => {
                    let box4_out = if want_fused_box4 {
                        self.coarse.as_mut().map(|c| &mut c.fused_box4)
                    } else {
                        None
                    };
                    self.search.apply_full_into_with_box4_executor(
                        level_frame,
                        &mut self.level_quads,
                        box4_out,
                        exec,
                    )?
                }
            }
        };
        if let Some(coarse) = self.coarse.as_mut() {
            if want_fused_box4 && !coarse.fused_box4.is_empty() {
                coarse.fused_size = (level_size.0 as usize / 2, level_size.1 as usize / 2);
            } else {
                coarse.fused_size = (0, 0);
            }
        }
        report.candidate_quads = self.level_quads.items.len();
        rescale_quads_subpixel(
            &self.level_quads,
            (level_size.0 as usize, level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            self.edge_offset,
            &mut self.subpixel,
        );
        // The full search's detections; the window pass below adds to them.
        self.decode_subpixel_with_executor(frame, out, exec)?;
        if self.probation_pass {
            probation_windows_into(
                &out.validated.rejected,
                frame_size,
                self.tracker.config().max_tracks,
                &mut self.probation,
            );
        } else {
            self.probation.clear();
        }
        report.full_detections = out.validated.kept.items.len();
        self.full_pairs.clear();
        self.full_pairs.extend(detection_pairs(out));
        if self.full_window_pass && self.tracker.fill_tight_window_rois(self.window_only_margin) > 0
        {
            // Only the tracks whose sightings are window-offset only,
            // in their predicted windows at the window offset: their
            // quads are decoded on their own and merged in, so the full
            // search's detections keep their corners.
            report.full_window_pass = true;
            let window_level = level.windows(&self.search, self.tracker.rois(), frame_size)?;
            report.level_pixels += self.search.apply_windows_mask_into(
                window_level,
                self.tracker.rois(),
                frame_size,
                false,
                &mut self.window_quads,
            )?;
            report.full_window_rois = self.search.rois().len();
            rescale_quads_subpixel(
                &self.window_quads,
                (level_size.0 as usize, level_size.1 as usize),
                (frame_size.0 as usize, frame_size.1 as usize),
                self.edge_offset,
                &mut self.window_subpixel,
            );
            // A window quad repeating a full-search quad is the same tag:
            // it is not decoded again.
            let full = &self.subpixel.items;
            self.window_subpixel
                .items
                .retain(|quad| !repeats_quad(full, &quad.corners));
            if !self.window_subpixel.items.is_empty() {
                core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
                let mut window = core::mem::take(&mut self.recovered);
                let result = self.decode_subpixel(frame, &mut window);
                report.full_window_added = merge_new_detections(
                    TrackedDetectionsMut::of(out),
                    TrackedDetections::of(&window),
                );
                self.recovered = window;
                result?;
            }
        }
        Ok(())
    }

    /// Measures the change cue of `level`, supporting native luma planes
    /// (`R8`/`GREY`), planar/semi-planar YUV420 (`NV12`/`NV21`/`I420`/`YU12`/`YV12`),
    /// raw Bayer8 (`RGGB`/`BGGR`/`GRBG`/`GBRG`/`BA81`), packed 4:2:2 YUV
    /// (`YUYV`/`YVYU`/`UYVY`/`VYUY`), and packed RGB565 (`FOURCC_RGB565` /
    /// `FOURCC_RGB565_BE`) zero-copy.
    fn measure_level_change(&mut self, level: &LevelInput<'_>) -> EidosResult<Option<f32>> {
        match level {
            LevelInput::Given(given) => self.measure_change_ref(*given),
            LevelInput::Lazy { frame, lazy } => {
                if let Some(fmt) = DirectLumaFormat::from_fourcc(frame.format().code) {
                    frame.validate_plane_layouts()?;
                    let shape = frame.plane_shape(0)?;
                    let planes = frame.planes();
                    let Some(plane) = planes.first() else {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "direct-luma frame plane missing",
                        });
                    };
                    self.cue.measure_box_direct_shifted(
                        fmt,
                        plane.data(),
                        plane.stride(),
                        shape.width,
                        shape.height,
                        lazy.shift,
                    )
                } else {
                    let rows = eidos_frame::luma_source_ref(
                        *frame,
                        eidos_frame::LumaPolicy::PreferNative,
                    )?
                    .rows()?;
                    self.cue.measure_box_luma_shifted(rows, lazy.shift)
                }
            }
        }
    }

    /// [`Self::measure_change_ref`] on a lease from a pool with any metadata
    /// type, read in place as for [`Self::apply_frame_into`].
    pub fn measure_change<M>(&mut self, level: &FrameLease<M>) -> EidosResult<Option<f32>> {
        let read = level.read().ok_or(EidosError::FrameNotReadable {
            residency: level.memory_kind(),
        })?;
        self.measure_change_ref(FrameRef::new(
            level.entry(),
            read.bytes(),
            level.memory_kind(),
        ))
    }

    /// The change measure ([`FrameChangeCue::measure`]) of the complete
    /// `level` against the last one measured; `None` on the first.
    pub fn measure_change_ref(&mut self, level: FrameRef<'_>) -> EidosResult<Option<f32>> {
        let rows =
            eidos_frame::luma_source_ref(level, eidos_frame::LumaPolicy::PreferNative)?.rows()?;
        self.cue.measure(rows)
    }

    /// The change measure of the sliced frame `slices` began, taken as the
    /// level's rows arrived, on the complete `level`: what
    /// [`Self::measure_change`] gives for it. `None` when the tracker the
    /// frame began with runs no change cue.
    pub fn finish_change(
        &mut self,
        level: FrameRef<'_>,
        slices: &mut TrackedTagSlices,
    ) -> EidosResult<Option<f32>> {
        if !slices.cue_on {
            return Ok(None);
        }
        let rows =
            eidos_frame::luma_source_ref(level, eidos_frame::LumaPolicy::PreferNative)?.rows()?;
        self.cue.finish_slices(rows, &mut slices.cue)
    }

    /// The full search of the complete `level` of a sliced frame whose
    /// level search started as its rows arrived (the frame was due a full
    /// search, or its change measure made it one before the last row):
    /// `quads` gets the level quads [`TrackWindowSearch::apply_full_into`]
    /// gives, and the level pixels are returned. `None`, `quads` untouched,
    /// when no level search started.
    pub fn finish_full_search(
        &mut self,
        level: FrameRef<'_>,
        slices: &mut TrackedTagSlices,
        quads: &mut ArucoQuads,
    ) -> EidosResult<Option<u64>> {
        if !slices.full {
            return Ok(None);
        }
        slices.full = false;
        self.search
            .finish_full_slices(level, &mut slices.level, quads)
            .map(Some)
    }

    /// Detects the tags of a single image (a still, not a stream) into `out`:
    /// [`Self::reset`], [`Self::apply_into`] (a full search), then the coarse
    /// pass on the same image, which a stream runs on its next frame instead.
    /// Its detections are merged in; the tracks are left as the full search
    /// made them.
    /// Configures streaming tile-extrema thresholding for full-frame searches.
    pub fn set_full_tile_extrema(&mut self, config: Option<eidos_mask::TileExtremaConfig>) {
        self.search.set_tile_extrema(config);
    }

    /// Configures streaming tile-extrema thresholding and minimum coarse-level
    /// side for the secondary coarse pass.
    pub fn set_coarse_tile_extrema(
        &mut self,
        config: Option<eidos_mask::TileExtremaConfig>,
        min_side_override: Option<u32>,
    ) {
        if let Some(coarse) = self.coarse.as_mut() {
            coarse.set_tile_extrema(config, min_side_override);
        }
    }

    /// Enables or disables the secondary coarse pass at runtime.
    pub fn set_coarse_pass_enabled(&mut self, enabled: bool) {
        if !enabled {
            self.coarse = None;
            self.coarse_due = false;
        }
    }

    pub fn apply_still_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        let TrackedTagArgs { frame, level } = args;
        self.reset();
        self.slice_generation = self.slice_generation.wrapping_add(1);
        let mut report = self.frame_into(
            frame,
            &mut LevelInput::Given(level),
            None,
            true,
            out,
            &eidos_core::InlineExecutor,
        )?;
        if self.coarse.is_some() {
            self.coarse_due = false;
            if self
                .coarse
                .as_ref()
                .is_some_and(|c| c.fused_size.0 > 0 && c.fused_size.1 > 0)
            {
                if self.search.last_run_count() > 0 {
                    self.coarse_pass_fused(frame, &mut report, out)?;
                }
            } else {
                self.coarse_pass(TrackedTagArgs { frame, level }, &mut report, None, out)?;
            }
        }
        Ok(report)
    }

    /// [`Self::apply_still_frame_into_ref`] on a lease from a pool with any
    /// metadata type, read in place as for [`Self::apply_frame_into`].
    pub fn apply_still_frame_into<M>(
        &mut self,
        frame: &FrameLease<M>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_still_frame_into_ref(
            FrameRef::new(frame.entry(), read.bytes(), frame.memory_kind()),
            out,
        )
    }

    /// [`Self::apply_still_into`] for an image with no level yet: the half
    /// and quarter levels are built here and thresholded strip by strip as
    /// they are written, for exactly the detections of building them first
    /// and calling [`Self::apply_still_into`]. The level is kept for the
    /// next image of its size.
    pub fn apply_still_frame_into_ref(
        &mut self,
        frame: FrameRef<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        if self.search.uses_tile_extrema() && is_box_downscale_luma_source(frame) {
            self.reset();
            self.slice_generation = self.slice_generation.wrapping_add(1);
            let mut lazy = self.lazy_level.take().unwrap_or_default();
            let shift = self.level_shift;
            let result = match lazy.begin_with_executor(frame, shift, &eidos_core::InlineExecutor) {
                Ok(()) => self.frame_into(
                    frame,
                    &mut LevelInput::Lazy {
                        frame,
                        lazy: &mut lazy,
                    },
                    None,
                    true,
                    out,
                    &eidos_core::InlineExecutor,
                ),
                Err(error) => Err(error),
            };
            self.lazy_level = Some(lazy);
            let mut report = result?;
            if self.coarse.is_some() {
                self.coarse_due = false;
                if self.search.last_run_count() > 0 {
                    self.coarse_pass_fused(frame, &mut report, out)?;
                }
            }
            return Ok(report);
        }
        let (width, height) = size_of_frame(frame);
        let reuse = self
            .still_level
            .as_ref()
            .is_some_and(|level| size_of_frame(level.into()) == (width / 2, height / 2));
        let mut level = match self.still_level.take() {
            Some(level) if reuse => level,
            _ => box_downscale_luma_ref(frame, 1).map_err(|_| {
                EidosError::InvalidFrameDescriptor {
                    reason: "half level could not be built from the frame",
                }
            })?,
        };
        let mut slices = self
            .still_slices
            .take()
            .unwrap_or_else(|| Box::new(TrackedTagSlices::default()));
        let result = if reuse {
            self.still_strips(frame, &mut level, &mut slices, out)
        } else {
            let level = &level;
            self.apply_still_into(
                TrackedTagArgs {
                    frame,
                    level: level.into(),
                },
                out,
            )
        };
        self.still_slices = Some(slices);
        self.still_level = Some(level);
        result
    }

    /// [`Self::apply_still_frame_into`] into the uncropped half-level buffer
    /// `level`, whose pixels are rewritten.
    fn still_strips(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut FrameLease,
        slices: &mut TrackedTagSlices,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        self.reset();
        self.begin_frame(
            TrackedTagArgs {
                frame,
                level: level.frame_ref(),
            },
            slices,
        )?;
        if let Some(coarse) = self.coarse.as_mut()
            && coarse.begin_slices(frame, level.frame_ref(), &mut slices.coarse)?
        {
            CoarseSearch::defer_quads(&mut slices.coarse);
        }
        let direct_fmt = DirectLumaFormat::from_fourcc(frame.format().code);
        let fmt = direct_fmt.unwrap_or(DirectLumaFormat::Plane1Bpp);
        let source = if direct_fmt.is_some() {
            frame.visible_rows(0)
        } else {
            frame.luma_rows()
        }
        .map_err(|_| EidosError::InvalidFrameDescriptor {
            reason: "tracked detector frame has no direct-luma rows",
        })?;
        let (width, height) = size_of_frame(level.frame_ref());
        let (width, height) = (width as usize, height as usize);
        let mut done = 0;
        while done < height {
            let end = (done + STILL_LEVEL_STRIP_ROWS).min(height);
            {
                let _stage = StageScope::enter("tag.level");
                let mut planes = level.write().ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "half level buffer is not writable",
                })?;
                let plane = planes.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "half level plane missing",
                })?;
                let stride = plane.stride;
                let data = plane.data;
                for y in done..end {
                    let (Some(top), Some(bottom)) = (source.row(2 * y), source.row(2 * y + 1))
                    else {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "tracked detector frame rows missing",
                        });
                    };
                    let row = &mut data[y * stride..y * stride + width];
                    box2_row_direct(fmt, top.data(), bottom.data(), row, width);
                }
            }
            done = end;
            let stage = StageScope::enter("tag.mask");
            if slices.full {
                self.search
                    .advance_full_mask(level.frame_ref(), done, &mut slices.level)?;
            }
            drop(stage);
            if let Some(coarse) = self.coarse.as_mut() {
                let _stage = StageScope::enter("tag.coarse");
                coarse.advance_slices(level.frame_ref(), done, &mut slices.coarse)?;
            }
        }
        let args = TrackedTagArgs {
            frame,
            level: level.frame_ref(),
        };
        let mut report = self.finish(args, slices, out)?;
        if self.coarse.is_some() {
            self.coarse_due = false;
            self.coarse_pass(args, &mut report, Some(&mut slices.coarse), out)?;
        }
        Ok(report)
    }

    /// Every detection of the coarse search alone on this frame into `out`
    /// (decoded, validated and refined as tracked frames do, none dropped
    /// for repeating another), without touching the tracks; `out` is empty
    /// with [`TrackedTagConfig::coarse_pass`] off. For checking a tracked
    /// frame's coarse detections against the frame. Returns the coarse-level
    /// pixels thresholded.
    pub fn coarse_detections_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<u64> {
        self.coarse_detections_from(args, &[], None, out)
    }

    /// [`Self::coarse_detections_into`] for a frame already holding the
    /// refined quads `known`: a coarse quad whose corners are a known quad's
    /// is not decoded, as on a tracked frame's coarse pass, since the merge
    /// would drop it. On the complete frame of a sliced frame
    /// [`Self::begin_frame_with`] began on this detector (`slices`), the
    /// coarse level built and searched as its rows arrived is finished
    /// instead of searched again (searched whole when the frame began none).
    /// Returns the coarse-level pixels thresholded.
    pub fn coarse_new_detections_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        known: &[RefinedQuad],
        slices: Option<&mut TrackedTagSlices>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<u64> {
        self.coarse_detections_from(args, known, slices.map(|slices| &mut slices.coarse), out)
    }

    fn coarse_detections_from(
        &mut self,
        args: TrackedTagArgs<'_>,
        known: &[RefinedQuad],
        early: Option<&mut CoarseSlices>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<u64> {
        let Some(coarse) = self.coarse.as_mut() else {
            *out = TrackedTagOutput::default();
            return Ok(0);
        };
        let pixels = match early {
            Some(early) => coarse.finish_slices_into(
                args.frame,
                args.level,
                self.edge_offset,
                &mut self.window_subpixel,
                early,
            )?,
            None => coarse.apply_into(
                args.frame,
                args.level,
                self.edge_offset,
                &mut self.window_subpixel,
            )?,
        };
        self.window_subpixel
            .items
            .retain(|quad| !coarse_overlaps_known(known, &quad.corners));
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let result = self.decode_subpixel(args.frame, out);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        result.map(|()| pixels)
    }

    /// The coarse pass over the whole coarse level ([`CoarseSearch`]): its
    /// quads are decoded, and the detections the frame does not have yet
    /// are merged in ([`merge_new_detections`]).
    /// Runs the secondary coarse pass directly on the `box4` plane emitted for
    /// free during the preceding `TILE = 2` full-search pass (zero extra
    /// downscale pass).
    #[inline(never)]
    fn coarse_pass_fused(
        &mut self,
        frame: FrameRef<'_>,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        let _stage = StageScope::enter("tag.coarse");
        let Some(coarse) = self.coarse.as_mut() else {
            return Ok(());
        };
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_COARSE);
        let frame_size = size_of_frame(frame);
        let known = &out.refined.items;
        report.coarse_pixels = coarse.apply_fused_plane_into(
            frame_size,
            self.edge_offset,
            known,
            &mut self.window_subpixel,
        )?;
        self.window_subpixel
            .items
            .retain(|quad| !coarse_overlaps_known(known, &quad.corners));
        if self.window_subpixel.items.is_empty() {
            return Ok(());
        }
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let mut found = core::mem::take(&mut self.recovered);
        let result = self.decode_subpixel(frame, &mut found);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        report.coarse_added =
            merge_new_detections(TrackedDetectionsMut::of(out), TrackedDetections::of(&found));
        self.recovered = found;
        result
    }

    #[inline(never)]
    fn coarse_pass(
        &mut self,
        args: TrackedTagArgs<'_>,
        report: &mut TrackedFrameReport,
        early: Option<&mut CoarseSlices>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        let _stage = StageScope::enter("tag.coarse");
        let Some(coarse) = self.coarse.as_mut() else {
            return Ok(());
        };
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_COARSE);
        report.coarse_pixels = match early {
            // Built and searched as the level's rows arrived.
            Some(early) => coarse.finish_slices_into(
                args.frame,
                args.level,
                self.edge_offset,
                &mut self.window_subpixel,
                early,
            )?,
            None => coarse.apply_into(
                args.frame,
                args.level,
                self.edge_offset,
                &mut self.window_subpixel,
            )?,
        };
        // A coarse quad over a tag the frame already holds would decode to
        // it again, and the merge below would drop it (same id, centre
        // within half a side): a coarse quad whose corners are a known
        // quad's is not decoded at all.
        let known = &out.refined.items;
        self.window_subpixel
            .items
            .retain(|quad| !coarse_overlaps_known(known, &quad.corners));
        if self.window_subpixel.items.is_empty() {
            return Ok(());
        }
        // The other coarse quads are decoded; the merge drops the detections
        // the frame already has.
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let mut found = core::mem::take(&mut self.recovered);
        let result = self.decode_subpixel(args.frame, &mut found);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        report.coarse_added =
            merge_new_detections(TrackedDetectionsMut::of(out), TrackedDetections::of(&found));
        self.recovered = found;
        result
    }

    /// Whether `track` is expected to need an ROI fallback on this tracked
    /// frame (already missed, leaving the frame, or missed direct relock on
    /// the previous tracked frame).
    fn is_expected_fallback_track(&self, track: &eidos_temporal::TagTrack) -> bool {
        track.missed > 0
            || self.tracker.leaving_frame(track)
            || self.relock_prev_missed_ids.contains(&track.id)
    }

    /// Updates [`Self::relock_prev_missed_ids`] with every `missed == 0 &&
    /// !leaving_frame` track that attempted direct relock on this frame and
    /// failed to re-lock (zero steady-state heap allocation).
    fn record_relock_missed_ids(&mut self) {
        self.relock_prev_missed_ids.clear();
        for roi in self.tracker.rois() {
            let Some(track) = self.tracker.tracks().get(roi.track) else {
                continue;
            };
            if track.missed == 0
                && !self.tracker.leaving_frame(track)
                && !self
                    .relock_hit_flags
                    .get(roi.track)
                    .copied()
                    .unwrap_or(false)
                && !self.relock_prev_missed_ids.contains(&track.id)
            {
                self.relock_prev_missed_ids.push(track.id);
            }
        }
    }

    /// Commits a speculative discovery slice already decoded on Worker 1 into
    /// `(self.stages.decoded, self.stages.decoded_corners)`: advances
    /// `self.discovery_slice_idx`, records `report.discovery_slice` and
    /// `disc_pixels`, and validates/refines/merges ONLY genuinely decoded novel
    /// markers (zero post-barrier work when Worker 1 rejected all clutter).
    #[allow(clippy::too_many_arguments)]
    fn commit_overlapped_discovery_slice_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        slice_idx: u8,
        slices: u8,
        run_shift: u32,
        disc_pixels: u64,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        report.discovery_slice = Some(slice_idx);
        report.level_pixels += disc_pixels;
        self.discovery_slice_idx = (slice_idx + 1) % slices;

        if self.stages.decoded.items.is_empty() {
            return Ok(());
        }
        // Drop any marker decoded on Worker 1 that overlaps a detection already
        // present in `out` (from Worker 0/1 direct relock or Pass 2 / fallback).
        if !out.refined.items.is_empty() {
            let known = &out.refined.items;
            let mut keep = 0usize;
            for i in 0..self.stages.decoded.items.len() {
                if !quad_overlaps_known_detection(
                    known,
                    &self.stages.decoded_corners.items[i].corners,
                ) {
                    if keep != i {
                        self.stages.decoded.items[keep] = self.stages.decoded.items[i];
                        self.stages.decoded_corners.items[keep] =
                            self.stages.decoded_corners.items[i];
                    }
                    keep += 1;
                }
            }
            self.stages.decoded.items.truncate(keep);
            self.stages.decoded_corners.items.truncate(keep);
            if keep == 0 {
                return Ok(());
            }
        }

        let mut window = core::mem::take(&mut self.recovered);
        let result = self.validate_and_refine_decoded_for_shift_with_executor(
            frame,
            run_shift,
            &mut window,
            exec,
        );
        if result.is_ok() {
            report.discovery_added = merge_new_detections(
                TrackedDetectionsMut::of(out),
                TrackedDetections::of(&window),
            );
        }
        self.recovered = window;
        result
    }

    /// Overlapped dual-core fast path when 1..=4 tracks are expected to need
    /// fallback ROIs (`missed > 0`, `leaving_frame`, or missed direct relock
    /// on the previous frame) while 1..=12 healthy tracks can direct-relock:
    /// skips speculative discovery and runs healthy `direct_relock` on worker 0
    /// **concurrently** with the fallback ROI build + threshold + CCL + quad
    /// extraction on worker 1 inside a **single** `exec.run_bands(2, ...)`
    /// barrier.
    ///
    /// Previously-missed `missed == 0 && !leaving_frame` tracks are also
    /// probed on worker 0 for free; as soon as a flickering border track
    /// stabilizes and passes direct relock again, it is cleared from
    /// [`Self::relock_prev_missed_ids`] and the next frame returns to
    /// `direct_relock || discovery_slice`.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn overlap_relock_and_fallback_rois_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        frame_index: u64,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<bool> {
        out.validated.kept.items.clear();
        out.validated.rejected.clear();
        out.corners.items.clear();
        out.refined.items.clear();

        self.relock_candidates.clear();
        self.relock_track_indices.clear();
        self.relock_matched.clear();
        self.relock_fallback_rois.clear();
        let track_count = self.tracker.tracks().len();
        self.relock_hit_flags.clear();
        self.relock_hit_flags.resize(track_count, false);

        for roi in self.tracker.rois() {
            let Some(track) = self.tracker.tracks().get(roi.track) else {
                continue;
            };
            let expected_fb = self.is_expected_fallback_track(track);
            if expected_fb {
                self.relock_fallback_rois.push(*roi);
            }
            if track.missed == 0 && !self.tracker.leaving_frame(track) {
                let (seed, shifted) = clamped_relock_corners(
                    &self.tracker,
                    track,
                    frame_index,
                    self.relock_velocity_extrapolation,
                    self.relock_max_velocity_px,
                );
                let max_jump = (0.25 * track.side()).clamp(6.0, 18.0);
                self.relock_candidates.push(RelockCandidate {
                    expected_id: track.id,
                    corners: seed,
                    max_corner_jump: max_jump,
                });
                self.relock_track_indices.push((roi.track, shifted));
            }
        }

        if self.relock_candidates.is_empty() || self.relock_fallback_rois.is_empty() {
            return self.direct_relock_pass_with_executor(
                frame,
                level,
                frame_size,
                level_size,
                frame_index,
                report,
                out,
                exec,
            );
        }

        let fallback_rois = core::mem::take(&mut self.relock_fallback_rois);
        let refiner_cfg = self.stages.refiner.config();
        let marker_cells = self.stages.refiner.marker_cells();
        let validator_cfg = self.stages.validator.config();
        let edge_offset = self.edge_offset;

        let relock_candidates = self.relock_candidates.as_slice();
        let fallback_rois_slice = fallback_rois.as_slice();
        let task0_state = eidos_core::sync::Mutex::new((
            &mut self.stages.decoder,
            &mut out.validated.kept,
            &mut out.corners,
            &mut self.relock_matched,
            Ok::<(), EidosError>(()),
        ));
        let task1_state = eidos_core::sync::Mutex::new((
            &mut *level,
            &mut self.search,
            &mut self.window_quads,
            &mut self.window_subpixel,
            Ok::<(u64, usize), EidosError>((0, 0)),
        ));

        {
            let _stage = StageScope::enter("tag.relock");
            exec.run_bands(2, |_band_idx, range| {
                for task_id in range {
                    if task_id == 0 {
                        let mut guard = match task0_state.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        let (decoder, kept, corners, matched, res) = &mut *guard;
                        *res = decoder.relock_subpixel_into_with_executor(
                            frame,
                            relock_candidates,
                            refiner_cfg,
                            marker_cells,
                            validator_cfg,
                            kept,
                            corners,
                            matched,
                            &eidos_core::InlineExecutor,
                        );
                    } else {
                        let mut guard = match task1_state.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        let (level_in, search, window_quads, window_subpixel, res) = &mut *guard;
                        *res = level_in
                            .windows(search, fallback_rois_slice, frame_size)
                            .and_then(|level_frame| {
                                let pixels = search.apply_windows_mask_with_executor(
                                    level_frame,
                                    fallback_rois_slice,
                                    frame_size,
                                    false,
                                    window_quads,
                                    None,
                                    &eidos_core::InlineExecutor,
                                )?;
                                let roi_count = search.rois().len();
                                if !window_quads.items.is_empty() {
                                    rescale_quads_subpixel(
                                        window_quads,
                                        (level_size.0 as usize, level_size.1 as usize),
                                        (frame_size.0 as usize, frame_size.1 as usize),
                                        edge_offset,
                                        window_subpixel,
                                    );
                                } else {
                                    window_subpixel.items.clear();
                                }
                                Ok((pixels, roi_count))
                            });
                    }
                }
            });
        }

        let relock_res = match task0_state.into_inner() {
            Ok(g) => g.4,
            Err(p) => p.into_inner().4,
        };
        let fb_res = match task1_state.into_inner() {
            Ok(g) => g.4,
            Err(p) => p.into_inner().4,
        };
        self.relock_fallback_rois = fallback_rois;
        relock_res?;
        let (fb_pixels, fb_roi_count) = fb_res?;

        out.refined.items.extend_from_slice(&out.corners.items);
        for &cand_idx in &self.relock_matched {
            if let Some(&(track_idx, _)) = self.relock_track_indices.get(cand_idx)
                && let Some(slot) = self.relock_hit_flags.get_mut(track_idx)
            {
                *slot = true;
            }
        }
        report.direct_relock_hits = out.validated.kept.items.len();
        self.record_relock_missed_ids();

        // Filter Worker 1's fallback quads against Worker 0's freshly relocked
        // detections and decode/merge any remaining quads.
        if !self.window_subpixel.items.is_empty() && !out.refined.items.is_empty() {
            let known = &out.refined.items;
            self.window_subpixel
                .items
                .retain(|quad| !quad_overlaps_known_detection(known, &quad.corners));
        }
        if !self.window_subpixel.items.is_empty() {
            let mut fb_out = core::mem::take(&mut self.recovered);
            fb_out.validated.kept.items.clear();
            fb_out.validated.rejected.clear();
            fb_out.corners.items.clear();
            fb_out.refined.items.clear();
            core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
            let decode_res = self.decode_subpixel_with_executor(frame, &mut fb_out, exec);
            core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
            if decode_res.is_ok() && !fb_out.validated.kept.items.is_empty() {
                if out.validated.kept.items.is_empty() {
                    core::mem::swap(out, &mut fb_out);
                } else {
                    merge_new_detections(
                        TrackedDetectionsMut::of(out),
                        TrackedDetections::of(&fb_out),
                    );
                }
            }
            self.recovered = fb_out;
            decode_res?;
        }

        // Check whether any *unexpected* track (not already searched by Worker 1)
        // also missed Worker 0's Pass 1.
        let any_unsearched_miss = self.tracker.rois().iter().any(|roi| {
            !self
                .relock_hit_flags
                .get(roi.track)
                .copied()
                .unwrap_or(false)
                && !self
                    .relock_fallback_rois
                    .iter()
                    .any(|fb| fb.track == roi.track)
        });
        if !any_unsearched_miss {
            report.level_pixels = fb_pixels;
            report.rois = fb_roi_count;
            let all_tracks_relocked =
                track_count > 0 && self.relock_hit_flags.iter().all(|&hit| hit);
            return Ok(all_tracks_relocked);
        }

        // Mark Worker 1's already-searched fallback tracks as handled so the
        // tail pass only retries / searches the newly missed healthy track(s),
        // preserving Worker 0's miss record for those tracks.
        let mut prev_missed_fb = [u32::MAX; 4];
        let mut prev_missed_fb_len = 0usize;
        for fb in &self.relock_fallback_rois {
            if let Some(track) = self.tracker.tracks().get(fb.track)
                && self.relock_prev_missed_ids.contains(&track.id)
                && prev_missed_fb_len < prev_missed_fb.len()
            {
                prev_missed_fb[prev_missed_fb_len] = track.id;
                prev_missed_fb_len += 1;
            }
            if let Some(slot) = self.relock_hit_flags.get_mut(fb.track) {
                *slot = true;
            }
        }
        self.relock_fallback_rois.clear();
        let _ = self.finish_direct_relock_after_pass1_with_executor(
            frame,
            level,
            frame_size,
            level_size,
            track_count,
            report,
            out,
            exec,
        )?;
        for &id in &prev_missed_fb[..prev_missed_fb_len] {
            if !self.relock_prev_missed_ids.contains(&id) {
                self.relock_prev_missed_ids.push(id);
            }
        }
        report.level_pixels += fb_pixels;
        report.rois += fb_roi_count;
        Ok(false)
    }

    /// Overlapped dual-core fast path for steady-state tracked frames with
    /// incremental discovery slices (`exec.worker_count() >= 2`, `1..=12`
    /// locked tracks): runs `direct_relock` Pass 1 on worker 0 **concurrently**
    /// with the fused `discovery_slice` (box downscale + adaptive threshold +
    /// CCL + contour walk + quad fit + subpixel rescale) on worker 1 inside a
    /// **single** `exec.run_bands(2, ...)` barrier.
    ///
    /// Eliminates 3 sequential cross-core barriers and keeps Core 1 busy during
    /// serial CCL / bit-plane painting / contour filtering. When every locked
    /// track hits Pass 1 (steady state), commits the discovery slice, filters
    /// against the freshly refined tracks, and decodes any novel quads across
    /// all workers; when `1..=2` tracks unexpectedly miss Pass 1, finishes
    /// their fallback ROI **and still commits** the already-computed
    /// speculative discovery slice (deduplicated against fallback detections)
    /// so zero Core 1 work is wasted, while recording the missed track ID(s)
    /// so subsequent frames route to overlapped `direct_relock || fallback_roi`.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn overlap_relock_and_discovery_slice_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        frame_index: u64,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<(bool, bool)> {
        let cfg = self.tracker.config();
        let slices = cfg.discovery_slices;
        let base_shift = match level {
            LevelInput::Lazy { lazy, .. } => u32::from(lazy.shift),
            LevelInput::Given(_) => {
                let relocked = self.direct_relock_pass_with_executor(
                    frame,
                    level,
                    frame_size,
                    level_size,
                    frame_index,
                    report,
                    out,
                    exec,
                )?;
                return Ok((relocked, false));
            }
        };
        let slice_idx = self.discovery_slice_idx % slices;
        let Some(disc_plan) = compute_fused_discovery_slice_plan(
            slice_idx, slices, base_shift, frame_size, level_size,
        ) else {
            let relocked = self.direct_relock_pass_with_executor(
                frame,
                level,
                frame_size,
                level_size,
                frame_index,
                report,
                out,
                exec,
            )?;
            return Ok((relocked, false));
        };

        out.validated.kept.items.clear();
        out.validated.rejected.clear();
        out.corners.items.clear();
        out.refined.items.clear();

        self.relock_candidates.clear();
        self.relock_track_indices.clear();
        self.relock_matched.clear();
        self.relock_fallback_rois.clear();
        let track_count = self.tracker.tracks().len();
        self.relock_hit_flags.clear();
        self.relock_hit_flags.resize(track_count, false);

        for roi in self.tracker.rois() {
            let Some(track) = self.tracker.tracks().get(roi.track) else {
                continue;
            };
            if track.missed == 0 && !self.tracker.leaving_frame(track) {
                let (seed, shifted) = clamped_relock_corners(
                    &self.tracker,
                    track,
                    frame_index,
                    self.relock_velocity_extrapolation,
                    self.relock_max_velocity_px,
                );
                let max_jump = (0.25 * track.side()).clamp(6.0, 18.0);
                self.relock_candidates.push(RelockCandidate {
                    expected_id: track.id,
                    corners: seed,
                    max_corner_jump: max_jump,
                });
                self.relock_track_indices.push((roi.track, shifted));
            }
        }
        if self.relock_candidates.is_empty() {
            let relocked = self.direct_relock_pass_with_executor(
                frame,
                level,
                frame_size,
                level_size,
                frame_index,
                report,
                out,
                exec,
            )?;
            return Ok((relocked, false));
        }

        let cap = usize::from(cfg.max_discovery_quads_per_slice);
        let max_kept_components = cap.saturating_mul(3);
        let mut skip_boxes = [[0u16; 4]; 64];
        let n_skip = project_skip_boxes_iter(
            self.relock_candidates.iter().map(|c| &c.corners),
            disc_plan.run_shift,
            disc_plan.row_start,
            disc_plan.row_end,
            disc_plan.run_size.0 as usize,
            &mut skip_boxes,
        );
        let filter = eidos_aruco::RunComponentFilter {
            skip_boxes: &skip_boxes[..n_skip],
            max_kept: max_kept_components,
            min_side_override: disc_plan.min_side_override,
            clip_top: false,
            clip_bot: false,
        };

        let refiner_cfg = self.stages.refiner.config();
        let marker_cells = self.stages.refiner.marker_cells();
        let validator_cfg = self.stages.validator.config();
        let edge_offset = self.edge_offset;
        let src_frame = match level {
            LevelInput::Lazy { frame, .. } => *frame,
            LevelInput::Given(_) => unreachable!(),
        };

        let relock_candidates = self.relock_candidates.as_slice();
        let n_cands = relock_candidates.len();
        // Load-balance direct-relock tracks across Worker 0 and Worker 1 so
        // both cores finish simultaneously inside ONE barrier (`DISC_TAG_EQUIV`
        // reflects external-RAM-bound discovery slice + clutter decode cost):
        // - 1..=8 tags: Worker 0 = all N tags, Worker 1 = discovery + decode
        // - 30 tags:    Worker 0 = 19 tags, Worker 1 = 11 tags + discovery + decode
        const DISC_TAG_EQUIV: usize = 8;
        let w0_count = ((n_cands + DISC_TAG_EQUIV) / 2).clamp(1, n_cands);
        let cands_w0 = &relock_candidates[..w0_count];
        let cands_w1 = &relock_candidates[w0_count..];

        let decoder = &self.stages.decoder;
        let task0_state = eidos_core::sync::Mutex::new((
            &mut out.validated.kept,
            &mut out.corners,
            &mut self.relock_matched,
            Ok::<(), EidosError>(()),
        ));
        let task1_state = eidos_core::sync::Mutex::new((
            &mut self.recovered.validated.kept,
            &mut self.recovered.corners,
            &mut self.relock_matched_w1,
            &mut self.search,
            &mut self.window_quads,
            &mut self.window_subpixel,
            &mut self.stages.decoded,
            &mut self.stages.decoded_corners,
            Ok::<(), EidosError>(()),
            Ok::<u64, EidosError>(0),
        ));

        {
            let _stage = StageScope::enter("tag.relock");
            exec.run_bands(2, |_band_idx, range| {
                for task_id in range {
                    if task_id == 0 {
                        let mut guard = match task0_state.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        let (kept, corners, matched, res) = &mut *guard;
                        *res = decoder.relock_subpixel_inline(
                            frame,
                            cands_w0,
                            refiner_cfg,
                            marker_cells,
                            validator_cfg,
                            kept,
                            corners,
                            matched,
                        );
                    } else {
                        let mut guard = match task1_state.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        let (
                            w1_kept,
                            w1_corners,
                            w1_matched,
                            search,
                            window_quads,
                            window_subpixel,
                            disc_decoded,
                            disc_corners,
                            w1_relock_res,
                            disc_res,
                        ) = &mut *guard;
                        if !cands_w1.is_empty() {
                            *w1_relock_res = decoder.relock_subpixel_inline(
                                frame,
                                cands_w1,
                                refiner_cfg,
                                marker_cells,
                                validator_cfg,
                                w1_kept,
                                w1_corners,
                                w1_matched,
                            );
                        } else {
                            w1_kept.items.clear();
                            w1_corners.items.clear();
                            w1_matched.clear();
                        }
                        *disc_res = search
                            .apply_box_downscaled_row_range_into_with_executor(
                                src_frame,
                                disc_plan.run_shift,
                                disc_plan.row_start,
                                disc_plan.row_end,
                                disc_plan.run_size.1 as usize,
                                true,
                                filter,
                                window_quads,
                                &eidos_core::InlineExecutor,
                            )
                            .and_then(|pixels| {
                                disc_decoded.items.clear();
                                disc_corners.items.clear();
                                if window_quads.items.is_empty() {
                                    window_subpixel.items.clear();
                                    return Ok(pixels);
                                }
                                rescale_quads_subpixel(
                                    window_quads,
                                    (disc_plan.run_size.0 as usize, disc_plan.run_size.1 as usize),
                                    (frame_size.0 as usize, frame_size.1 as usize),
                                    edge_offset,
                                    window_subpixel,
                                );
                                if disc_plan.coarse_min_side_sq > 0.0 {
                                    let min_sq = disc_plan.coarse_min_side_sq;
                                    window_subpixel
                                        .items
                                        .retain(|quad| quad_mean_edge_sq(&quad.corners) >= min_sq);
                                }
                                window_subpixel.items.retain(|quad| {
                                    !quad_overlaps_relock_candidates(
                                        relock_candidates,
                                        &quad.corners,
                                    )
                                });
                                if !window_subpixel.items.is_empty() {
                                    cap_largest_quads(&mut window_subpixel.items, cap);
                                    decoder.decode_subpixel_inline(
                                        DecodeSubpixelQuadsArgs {
                                            frame,
                                            quads: window_subpixel,
                                        },
                                        disc_decoded,
                                        disc_corners,
                                    )?;
                                }
                                Ok(pixels)
                            });
                    }
                }
            });
        }

        let relock_res = match task0_state.into_inner() {
            Ok(g) => g.3,
            Err(p) => p.into_inner().3,
        };
        let (w1_relock_res, disc_res) = match task1_state.into_inner() {
            Ok(g) => (g.8, g.9),
            Err(p) => {
                let g = p.into_inner();
                (g.8, g.9)
            }
        };
        relock_res?;
        w1_relock_res?;
        let disc_pixels = disc_res?;

        if !self.recovered.validated.kept.items.is_empty() {
            out.validated
                .kept
                .items
                .extend_from_slice(&self.recovered.validated.kept.items);
            out.corners
                .items
                .extend_from_slice(&self.recovered.corners.items);
            for &rel_idx in &self.relock_matched_w1 {
                self.relock_matched.push(w0_count + rel_idx);
            }
        }
        out.refined.items.extend_from_slice(&out.corners.items);
        for &cand_idx in &self.relock_matched {
            if let Some(&(track_idx, _)) = self.relock_track_indices.get(cand_idx)
                && let Some(slot) = self.relock_hit_flags.get_mut(track_idx)
            {
                *slot = true;
            }
        }
        report.direct_relock_hits = out.validated.kept.items.len();

        let missed_rois = self
            .tracker
            .rois()
            .iter()
            .filter(|roi| {
                !self
                    .relock_hit_flags
                    .get(roi.track)
                    .copied()
                    .unwrap_or(false)
            })
            .count();
        if missed_rois == 0 {
            self.relock_prev_missed_ids.clear();
            self.search.clear_rois();
            self.level_quads.items.clear();
            report.rois = 0;
            report.level_pixels = 0;
            self.commit_overlapped_discovery_slice_with_executor(
                frame,
                slice_idx,
                slices,
                disc_plan.run_shift,
                disc_pixels,
                report,
                out,
                exec,
            )?;
            let all_tracks_relocked =
                track_count > 0 && self.relock_hit_flags.iter().all(|&hit| hit);
            return Ok((all_tracks_relocked, true));
        }

        // Small unexpected miss (`1..=2` tracks): never waste Core 1's
        // already-decoded speculative discovery slice — preserve its decoded
        // markers, run Pass 2 + tiny fallback ROI, and commit/deduplicate/merge
        // any novel detections so `discovery_slice_idx` advances cleanly.
        if missed_rois <= 2 {
            let spec_decoded = core::mem::take(&mut self.stages.decoded);
            let spec_corners = core::mem::take(&mut self.stages.decoded_corners);
            let finish_res = self.finish_direct_relock_after_pass1_with_executor(
                frame,
                level,
                frame_size,
                level_size,
                track_count,
                report,
                out,
                exec,
            );
            self.stages.decoded = spec_decoded;
            self.stages.decoded_corners = spec_corners;
            let relocked = finish_res?;
            self.commit_overlapped_discovery_slice_with_executor(
                frame,
                slice_idx,
                slices,
                disc_plan.run_shift,
                disc_pixels,
                report,
                out,
                exec,
            )?;
            return Ok((relocked, true));
        }

        // Large multi-track miss (> 2 tracks, e.g. sudden camera whip): discard
        // the speculative discovery slice (without advancing `discovery_slice_idx`)
        // and run Pass 2 sudden-stop retry + fallback ROI cleanly.
        let relocked = self.finish_direct_relock_after_pass1_with_executor(
            frame,
            level,
            frame_size,
            level_size,
            track_count,
            report,
            out,
            exec,
        )?;
        Ok((relocked, false))
    }

    /// Direct corner-relock + validated decode pass on locked tracks, falling
    /// back on the same frame to the exact ROI search for any track that does
    /// not cleanly re-lock. Returns `true` when every live track in
    /// `self.tracker` was directly re-locked (so no ROI or recovery pass is
    /// needed).
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn direct_relock_pass_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        frame_index: u64,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<bool> {
        out.validated.kept.items.clear();
        out.validated.rejected.clear();
        out.corners.items.clear();
        out.refined.items.clear();

        self.relock_candidates.clear();
        self.relock_track_indices.clear();
        self.relock_matched.clear();
        self.relock_fallback_rois.clear();
        let track_count = self.tracker.tracks().len();
        self.relock_hit_flags.clear();
        self.relock_hit_flags.resize(track_count, false);

        for roi in self.tracker.rois() {
            let Some(track) = self.tracker.tracks().get(roi.track) else {
                continue;
            };
            if track.missed == 0 && !self.tracker.leaving_frame(track) {
                let (seed, shifted) = clamped_relock_corners(
                    &self.tracker,
                    track,
                    frame_index,
                    self.relock_velocity_extrapolation,
                    self.relock_max_velocity_px,
                );
                let max_jump = (0.25 * track.side()).clamp(6.0, 18.0);
                self.relock_candidates.push(RelockCandidate {
                    expected_id: track.id,
                    corners: seed,
                    max_corner_jump: max_jump,
                });
                self.relock_track_indices.push((roi.track, shifted));
            }
        }

        let mut unique_hits = 0usize;
        if !self.relock_candidates.is_empty() {
            let _stage = StageScope::enter("tag.relock");
            self.stages.decoder.relock_subpixel_into_with_executor(
                frame,
                &self.relock_candidates,
                self.stages.refiner.config(),
                self.stages.refiner.marker_cells(),
                self.stages.validator.config(),
                &mut out.validated.kept,
                &mut out.corners,
                &mut self.relock_matched,
                exec,
            )?;
            out.refined.items.extend_from_slice(&out.corners.items);
            for &cand_idx in &self.relock_matched {
                if let Some(&(track_idx, _)) = self.relock_track_indices.get(cand_idx)
                    && let Some(slot) = self.relock_hit_flags.get_mut(track_idx)
                    && !*slot
                {
                    *slot = true;
                    unique_hits += 1;
                }
            }
            report.direct_relock_hits = out.validated.kept.items.len();
        }

        // Clean steady-state fast exit: every active track relocked on Pass 1,
        // so skip Pass 2 retry scans, missed-ID bookkeeping, and ROI fallback.
        if track_count > 0 && unique_hits == track_count {
            self.relock_prev_missed_ids.clear();
            self.search.clear_rois();
            self.level_quads.items.clear();
            report.level_pixels = 0;
            report.rois = 0;
            return Ok(true);
        }

        self.finish_direct_relock_after_pass1_with_executor(
            frame,
            level,
            frame_size,
            level_size,
            track_count,
            report,
            out,
            exec,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn finish_direct_relock_after_pass1_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        track_count: usize,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<bool> {
        // Sudden-stop fast-path: if an extrapolated track (displaced > 2 px
        // from `c_t`) missed direct relock, attempt one zero-velocity direct
        // relock at `c_t` (same strict 5-gate validation) before falling back
        // to ROI thresholding. When a large multi-tag board misses the majority
        // of shifted tracks (`>= 4` and `> 50%`), probe only the first 2 tracks
        // first: if 0/2 hit (fast board motion), bail out immediately instead
        // of burning Pass 2 on all remaining tracks; if >= 1/2 hit (sudden stop
        // or post-jump deceleration), finish the remaining tracks and avoid an
        // expensive full-board ROI fallback.
        if self.relock_velocity_extrapolation {
            let mut shifted_total = 0usize;
            let mut shifted_missed = 0usize;
            for &(track_idx, shifted) in &self.relock_track_indices {
                if shifted {
                    shifted_total += 1;
                    if !self
                        .relock_hit_flags
                        .get(track_idx)
                        .copied()
                        .unwrap_or(false)
                    {
                        shifted_missed += 1;
                    }
                }
            }
            let probe_first = shifted_missed >= 4 && shifted_missed * 2 > shifted_total;
            self.relock_candidates.clear();
            let mut retry_count = 0usize;
            for i in 0..self.relock_track_indices.len() {
                let (track_idx, shifted) = self.relock_track_indices[i];
                if !shifted
                    || self
                        .relock_hit_flags
                        .get(track_idx)
                        .copied()
                        .unwrap_or(false)
                {
                    continue;
                }
                let Some(track) = self.tracker.tracks().get(track_idx) else {
                    continue;
                };
                let max_jump = (0.25 * track.side()).clamp(6.0, 18.0);
                self.relock_candidates.push(RelockCandidate {
                    expected_id: track.id,
                    corners: track.corners,
                    max_corner_jump: max_jump,
                });
                self.relock_track_indices[retry_count] = (track_idx, false);
                retry_count += 1;
            }
            self.relock_track_indices.truncate(retry_count);
            if !self.relock_candidates.is_empty() {
                let _stage = StageScope::enter("tag.relock");
                let mut retry_out = core::mem::take(&mut self.recovered);
                let mut run_retry_slice = |slice: &[RelockCandidate],
                                           offset: usize|
                 -> EidosResult<usize> {
                    retry_out.validated.kept.items.clear();
                    retry_out.validated.rejected.clear();
                    retry_out.corners.items.clear();
                    retry_out.refined.items.clear();
                    self.stages.decoder.relock_subpixel_into_with_executor(
                        frame,
                        slice,
                        self.stages.refiner.config(),
                        self.stages.refiner.marker_cells(),
                        self.stages.validator.config(),
                        &mut retry_out.validated.kept,
                        &mut retry_out.corners,
                        &mut self.relock_matched,
                        exec,
                    )?;
                    let hits = self.relock_matched.len();
                    if hits == 0 {
                        return Ok(0);
                    }
                    retry_out
                        .refined
                        .items
                        .extend_from_slice(&retry_out.corners.items);
                    if out.validated.kept.items.is_empty() {
                        core::mem::swap(out, &mut retry_out);
                        for &rel_idx in &self.relock_matched {
                            if let Some(&(track_idx, _)) =
                                self.relock_track_indices.get(offset + rel_idx)
                                && let Some(slot) = self.relock_hit_flags.get_mut(track_idx)
                            {
                                *slot = true;
                            }
                        }
                    } else {
                        for (k, &rel_idx) in self.relock_matched.iter().enumerate() {
                            let single = TrackedDetections {
                                kept: &retry_out.validated.kept.items[k..k + 1],
                                corners: &retry_out.corners.items[k..k + 1],
                                refined: &retry_out.refined.items[k..k + 1],
                                rejected: &[],
                            };
                            let added = merge_new_detections(TrackedDetectionsMut::of(out), single);
                            if added > 0
                                && let Some(&(track_idx, _)) =
                                    self.relock_track_indices.get(offset + rel_idx)
                                && let Some(slot) = self.relock_hit_flags.get_mut(track_idx)
                            {
                                *slot = true;
                            }
                        }
                    }
                    Ok(hits)
                };

                let res = if probe_first && self.relock_candidates.len() > 2 {
                    match run_retry_slice(&self.relock_candidates[..2], 0) {
                        Ok(0) => Ok(()),
                        Ok(_) => run_retry_slice(&self.relock_candidates[2..], 2).map(|_| ()),
                        Err(err) => Err(err),
                    }
                } else {
                    run_retry_slice(&self.relock_candidates, 0).map(|_| ())
                };
                self.recovered = retry_out;
                res?;
                report.direct_relock_hits = out.validated.kept.items.len();
            }
        }

        self.record_relock_missed_ids();
        for roi in self.tracker.rois() {
            if !self
                .relock_hit_flags
                .get(roi.track)
                .copied()
                .unwrap_or(false)
            {
                self.relock_fallback_rois.push(*roi);
            }
        }

        if self.relock_fallback_rois.is_empty() {
            self.search.clear_rois();
            self.level_quads.items.clear();
            report.level_pixels = 0;
            report.rois = 0;
            let all_tracks_relocked =
                track_count > 0 && self.relock_hit_flags.iter().all(|&hit| hit);
            return Ok(all_tracks_relocked);
        }

        // Same-frame ROI fallback for every track that failed direct relock
        // (or was already missed/dormant). When fallback ROIs cover a wide
        // horizontal band (e.g. a dense calibration board) on a lazy direct-luma
        // frame, fuse downscale + window-offset adaptive mean directly into
        // compact runs across `exec` with `skip_boxes` for already-relocked
        // tracks, avoiding a serial `LazyLevel::build` write/read pass and
        // skipping redundant decode/refine on already-relocked detections.
        let fallback_rois = core::mem::take(&mut self.relock_fallback_rois);
        let mut fallback_out = core::mem::take(&mut self.recovered);
        fallback_out.validated.kept.items.clear();
        fallback_out.validated.rejected.clear();
        fallback_out.corners.items.clear();
        fallback_out.refined.items.clear();

        let fused_range = if self.fine.is_none()
            && self.search.can_fuse_box_downscale()
            && matches!(level, LevelInput::Lazy { frame, .. } if is_box_downscale_luma_source(*frame))
        {
            self.search
                .fused_fallback_row_range(level_size, &fallback_rois, frame_size)
        } else {
            None
        };

        let (result, roi_count) = if let Some((row_start, row_end, count)) = fused_range {
            let LevelInput::Lazy {
                frame: src_frame,
                lazy,
            } = level
            else {
                unreachable!();
            };
            let base_shift = u32::from(lazy.shift);
            // Promote dense large-tag fallback passes (`min_side >= 72 px`) to
            // `shift == 3` (160×120 on 1280×960, reading 1-in-8 rows <= 307 KiB
            // PSRAM total and 4× fewer thresholded/traced pixels).
            let mut min_fallback_side = f32::MAX;
            for roi in &fallback_rois {
                if let Some(track) = self.tracker.tracks().get(roi.track) {
                    min_fallback_side = min_fallback_side.min(track.side());
                } else {
                    min_fallback_side = 0.0;
                }
            }
            let coarse_w = (frame_size.0 >> 3) as usize;
            let coarse_h = (frame_size.1 >> 3) as usize;
            let promote_coarse =
                base_shift < 3 && min_fallback_side >= 72.0 && coarse_w >= 48 && coarse_h >= 48;
            let (run_shift, run_w, run_h, r_start, r_end, use_full_mask) = if promote_coarse {
                let dshift = 3 - base_shift;
                let rs = row_start >> dshift;
                let re = (row_end.div_ceil(1usize << dshift)).min(coarse_h);
                (3u32, coarse_w, coarse_h, rs, re, true)
            } else {
                (
                    base_shift,
                    level_size.0 as usize,
                    level_size.1 as usize,
                    row_start,
                    row_end,
                    false,
                )
            };
            let mut skip_boxes = [[0u16; 4]; 64];
            let n_skip = project_skip_boxes(
                &out.refined.items,
                run_shift,
                r_start,
                r_end,
                run_w,
                &mut skip_boxes,
            );
            let filter = eidos_aruco::RunComponentFilter {
                skip_boxes: &skip_boxes[..n_skip],
                max_kept: 0,
                min_side_override: 0,
                clip_top: false,
                clip_bot: false,
            };
            let _stage = StageScope::enter("tag.windows");
            let mask_res = self
                .search
                .apply_box_downscaled_row_range_into_with_executor(
                    *src_frame,
                    run_shift,
                    r_start,
                    r_end,
                    run_h,
                    use_full_mask,
                    filter,
                    &mut self.level_quads,
                    exec,
                );
            let res = match mask_res {
                Ok(pixels) => {
                    rescale_quads_subpixel(
                        &self.level_quads,
                        (run_w, run_h),
                        (frame_size.0 as usize, frame_size.1 as usize),
                        self.edge_offset,
                        &mut self.subpixel,
                    );
                    if !out.refined.items.is_empty() {
                        let known = &out.refined.items;
                        self.subpixel
                            .items
                            .retain(|quad| !quad_overlaps_known_detection(known, &quad.corners));
                    }
                    if self.subpixel.items.is_empty() {
                        Ok(pixels)
                    } else {
                        self.decode_subpixel_with_executor(frame, &mut fallback_out, exec)
                            .map(|()| pixels)
                    }
                }
                Err(err) => Err(err),
            };
            (res, count)
        } else {
            let level_frame = level.windows(&self.search, &fallback_rois, frame_size)?;
            let res = self.windows_pass_for_rois_with_executor(
                TrackedTagArgs {
                    frame,
                    level: level_frame,
                },
                &fallback_rois,
                &out.refined.items,
                false,
                None,
                report,
                &mut fallback_out,
                exec,
            );
            (res, self.search.rois().len())
        };
        self.relock_fallback_rois = fallback_rois;
        let pixels = match result {
            Ok(pixels) => pixels,
            Err(err) => {
                self.recovered = fallback_out;
                return Err(err);
            }
        };
        if out.validated.kept.items.is_empty() {
            core::mem::swap(out, &mut fallback_out);
        } else if !fallback_out.validated.kept.items.is_empty() {
            merge_new_detections(
                TrackedDetectionsMut::of(out),
                TrackedDetections::of(&fallback_out),
            );
        }
        self.recovered = fallback_out;
        report.level_pixels = pixels;
        report.rois = roi_count;
        Ok(false)
    }

    /// The tracker's windows into `out`: the windows of the tracks marked
    /// [`TagTrack::full_res`](eidos_temporal::TagTrack::full_res) on the frame itself, the others on the level
    /// ([`FineSearch::split_tracked`]); the frame's new detections are merged
    /// in. At the window offset, or the mask offset
    /// with `full_mask`. Returns the level pixels thresholded; the
    /// frame pixels go to `report.fine_pixels`.
    #[inline(never)]
    fn windows_pass_with_executor(
        &mut self,
        args: TrackedTagArgs<'_>,
        full_mask: bool,
        early: Option<&mut TrackedTagSlices>,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        let _stage = StageScope::enter("tag.windows");
        eidos_core::dataflow::set_pass(if full_mask {
            eidos_core::dataflow::P_RECOVERY
        } else {
            eidos_core::dataflow::P_WINDOWS
        });
        let frame_size = size_of_frame(args.frame);
        let level_size = size_of_frame(args.level);
        let (early, fine_early) = match early {
            Some(slices) => (Some(&slices.windows), Some(&mut slices.fine)),
            None => (None, None),
        };
        let Some(fine) = self.fine.as_mut() else {
            let pixels = self.search.apply_windows_mask_with_executor(
                args.level,
                self.tracker.rois(),
                frame_size,
                full_mask,
                &mut self.level_quads,
                early,
                exec,
            )?;
            self.decode_chain_with_executor(args.frame, level_size, frame_size, out, exec)?;
            return Ok(pixels);
        };
        fine.split_tracked(&self.tracker);
        let pixels = self.search.apply_windows_mask_with_executor(
            args.level,
            &fine.level,
            frame_size,
            full_mask,
            &mut self.level_quads,
            early,
            exec,
        )?;
        self.decode_chain_with_executor(args.frame, level_size, frame_size, out, exec)?;
        let Some(fine) = self.fine.as_mut() else {
            return Ok(pixels);
        };
        let pass = eidos_core::dataflow::pass();
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_FINE_WINDOWS);
        let fine_result = fine.tracked(
            &mut self.search,
            &mut self.stages,
            self.edge_offset,
            &self.tracker,
            args,
            full_mask,
            fine_early,
            out,
        );
        eidos_core::dataflow::set_pass(pass);
        let (fine_pixels, added, retry_pixels) = fine_result?;
        report.fine_pixels += fine_pixels;
        report.fine_added += added;
        Ok(pixels + retry_pixels)
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn windows_pass_for_rois_with_executor(
        &mut self,
        args: TrackedTagArgs<'_>,
        windows: &[TrackRoi],
        known: &[RefinedQuad],
        full_mask: bool,
        early: Option<&mut TrackedTagSlices>,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        let _stage = StageScope::enter("tag.windows");
        eidos_core::dataflow::set_pass(if full_mask {
            eidos_core::dataflow::P_RECOVERY
        } else {
            eidos_core::dataflow::P_WINDOWS
        });
        let frame_size = size_of_frame(args.frame);
        let level_size = size_of_frame(args.level);
        let (early, fine_early) = match early {
            Some(slices) => (Some(&slices.windows), Some(&mut slices.fine)),
            None => (None, None),
        };
        let Some(fine) = self.fine.as_mut() else {
            let pixels = self.search.apply_windows_mask_with_executor(
                args.level,
                windows,
                frame_size,
                full_mask,
                &mut self.level_quads,
                early,
                exec,
            )?;
            self.decode_novel_chain_with_executor(
                args.frame, level_size, frame_size, known, out, exec,
            )?;
            return Ok(pixels);
        };
        fine.split_tracked_rois(&self.tracker, windows);
        let pixels = self.search.apply_windows_mask_with_executor(
            args.level,
            &fine.level,
            frame_size,
            full_mask,
            &mut self.level_quads,
            early,
            exec,
        )?;
        self.decode_novel_chain_with_executor(
            args.frame, level_size, frame_size, known, out, exec,
        )?;
        let Some(fine) = self.fine.as_mut() else {
            return Ok(pixels);
        };
        let pass = eidos_core::dataflow::pass();
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_FINE_WINDOWS);
        let fine_result = fine.tracked(
            &mut self.search,
            &mut self.stages,
            self.edge_offset,
            &self.tracker,
            args,
            full_mask,
            fine_early,
            out,
        );
        eidos_core::dataflow::set_pass(pass);
        let (fine_pixels, added, retry_pixels) = fine_result?;
        report.fine_pixels += fine_pixels;
        report.fine_added += added;
        Ok(pixels + retry_pixels)
    }

    /// On a full-search frame, the predicted windows of the tracks last seen
    /// through a frame quad that the full search did not read
    /// ([`FineSearch::split`]), on the frame itself at the window offset,
    /// within [`FINE_FULL_SEARCH_MAX_AREA`]; their new detections are merged
    /// into `out`.
    #[inline(never)]
    fn fine_track_windows(
        &mut self,
        args: TrackedTagArgs<'_>,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        let _stage = StageScope::enter("tag.fine windows");
        let Some(fine) = self.fine.as_mut() else {
            return Ok(());
        };
        if self.tracker.fill_predicted_rois() == 0 {
            return Ok(());
        }
        let (pixels, added) = fine.windows(
            &mut self.stages,
            self.edge_offset,
            &self.tracker,
            args.frame,
            false,
            FINE_FULL_SEARCH_MAX_AREA,
            out,
        )?;
        report.fine_pixels += pixels;
        report.fine_added += added;
        Ok(())
    }

    /// One band of the frame at full resolution, at the mask offset; its
    /// new detections are merged into `out`, and the next band is due.
    #[inline(never)]
    fn fine_band_pass(
        &mut self,
        args: TrackedTagArgs<'_>,
        report: &mut TrackedFrameReport,
        early: Option<&mut FineEarly>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        let _stage = StageScope::enter("tag.fine band");
        let Some(fine) = self.fine.as_mut() else {
            return Ok(());
        };
        eidos_core::dataflow::set_pass(eidos_core::dataflow::P_FINE_BAND);
        let mut found = core::mem::take(&mut fine.band_found);
        let frame_size = size_of_frame(args.frame);
        // The same band searched as the frame's rows arrived.
        let due = fine.band_due(frame_size);
        let early = early.filter(|early| early.band_pixels.is_some() && early.band == Some(due));
        let result = match early {
            Some(early) => {
                core::mem::swap(&mut found, &mut early.band_found);
                Ok((
                    fine.take_band(frame_size),
                    early.band_pixels.take().unwrap_or(0),
                ))
            }
            None => fine.band(&mut self.stages, self.edge_offset, args.frame, &mut found),
        };
        if let Ok((band, pixels)) = result {
            report.fine_band = Some(band);
            report.fine_pixels += pixels;
            report.fine_added += fine.merge(out, &found);
        }
        fine.band_found = found;
        result.map(|_| ())
    }

    /// The full-resolution fallback windows of `tracker`'s current windows
    /// ([`TagTracker::rois`]) into `out`, as a frame of
    /// [`Self::apply_into`] runs them: the windows of the tracks marked
    /// [`TagTrack::full_res`](eidos_temporal::TagTrack::full_res) that `out` does not read, within `budget`
    /// full-frame pixels, at the window offset or, with `full_mask`, the
    /// mask offset; their new detections are merged into `out`. For the
    /// stage nodes, which hold the tracker apart; nothing with
    /// [`TrackedTagConfig::fine_pass`] off. Returns the frame pixels
    /// thresholded and the detections added (the last ones of `out`).
    pub fn fine_windows_into(
        &mut self,
        frame: FrameRef<'_>,
        tracker: &TagTracker,
        full_mask: bool,
        budget: f32,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, usize)> {
        let Some(fine) = self.fine.as_mut() else {
            return Ok((0, 0));
        };
        fine.windows(
            &mut self.stages,
            self.edge_offset,
            tracker,
            frame,
            full_mask,
            budget,
            out,
        )
    }

    /// The full-resolution part of a tracked pass over `tracker`'s current
    /// windows ([`TagTracker::rois`]) into `out`, which holds the pass's
    /// level detections of the windows not marked [`TagTrack::full_res`](eidos_temporal::TagTrack::full_res):
    /// the marked tracks' windows on the frame itself, then those that read
    /// nothing on the level too, their new detections merged in, as a frame
    /// of [`Self::apply_into`] runs them. At the window offset or, with
    /// `full_mask`, the mask offset. For the stage nodes, which hold the
    /// tracker apart; nothing with [`TrackedTagConfig::fine_pass`] off.
    /// Returns the frame pixels and the level pixels thresholded and the
    /// detections added (the last ones of `out`).
    ///
    /// With `slices`, a sliced frame begun by [`Self::begin_frame_with`] (on
    /// any detector of these settings): the frame windows it already
    /// searched as their rows arrived are taken from it when they are this
    /// pass's, with the same result.
    pub fn fine_tracked_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        tracker: &TagTracker,
        full_mask: bool,
        slices: Option<&mut TrackedTagSlices>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, u64, usize)> {
        let Some(fine) = self.fine.as_mut() else {
            return Ok((0, 0, 0));
        };
        fine.split_tracked(tracker);
        let before = out.validated.kept.items.len();
        let (fine_pixels, _, retry_pixels) = fine.tracked(
            &mut self.search,
            &mut self.stages,
            self.edge_offset,
            tracker,
            args,
            full_mask,
            slices.map(|slices| &mut slices.fine),
            out,
        )?;
        Ok((
            fine_pixels,
            retry_pixels,
            out.validated.kept.items.len() - before,
        ))
    }

    /// The next full-resolution band of `frame` into `out` (every
    /// detection, none merged), as a frame of [`Self::apply_into`] searches
    /// it; the band after it is due next. For the stage nodes; `out` is
    /// empty with [`TrackedTagConfig::fine_pass`] off. Returns the band and
    /// the frame pixels thresholded.
    ///
    /// With `slices`, a sliced frame begun by [`Self::begin_frame_with`] (on
    /// any detector of these settings): the band it already searched as its
    /// rows arrived is taken from it when it is the band due, with the same
    /// result.
    pub fn fine_band_into(
        &mut self,
        frame: FrameRef<'_>,
        slices: Option<&mut TrackedTagSlices>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(usize, u64)> {
        let Some(fine) = self.fine.as_mut() else {
            *out = TrackedTagOutput::default();
            return Ok((0, 0));
        };
        let frame_size = size_of_frame(frame);
        let due = fine.band_due(frame_size);
        let early = slices
            .map(|slices| &mut slices.fine)
            .filter(|early| early.band_pixels.is_some() && early.band == Some(due));
        match early {
            Some(early) => {
                core::mem::swap(out, &mut early.band_found);
                let pixels = early.band_pixels.take().unwrap_or(0);
                Ok((fine.take_band(frame_size), pixels))
            }
            None => fine.band(&mut self.stages, self.edge_offset, frame, out),
        }
    }

    /// Every detection of a full-resolution search of the whole frame, at
    /// the mask offset and at the window offset, into `out` (each search
    /// decoded, validated and refined on its own as tracked frames do, the
    /// window offset's appended, none dropped for repeating another), without touching the tracks; `out` is empty with
    /// [`TrackedTagConfig::fine_pass`] off. The full-resolution windows and
    /// bands report exact detections of these searches: for checking a
    /// tracked frame against the frame. Returns the frame pixels
    /// thresholded.
    pub fn fine_detections_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<u64> {
        let Some(fine) = self.fine.as_mut() else {
            *out = TrackedTagOutput::default();
            return Ok(0);
        };
        let frame_size = size_of_frame(args.frame);
        let mut pixels = fine.search.apply_full_into(args.frame, &mut fine.quads)?;
        let whole = TrackRoi {
            x0: 0.0,
            y0: 0.0,
            x1: frame_size.0 as f32,
            y1: frame_size.1 as f32,
            track: 0,
        };
        fine.decode(&mut self.stages, self.edge_offset, args.frame, out)?;
        // The window offset's search, decoded on its own and appended.
        pixels += fine.search.apply_windows_mask_into(
            args.frame,
            core::slice::from_ref(&whole),
            frame_size,
            false,
            &mut fine.quads,
        )?;
        let mut found = core::mem::take(&mut fine.found);
        let result = fine.decode(&mut self.stages, self.edge_offset, args.frame, &mut found);
        out.validated
            .kept
            .items
            .extend_from_slice(&found.validated.kept.items);
        out.corners.items.extend_from_slice(&found.corners.items);
        out.refined.items.extend_from_slice(&found.refined.items);
        out.validated
            .rejected
            .extend_from_slice(&found.validated.rejected);
        fine.found = found;
        result.map(|()| pixels)
    }

    /// Rescales `level_quads` to sub-pixel frame coordinates, decodes,
    /// validates, and refines corners using `exec`.
    fn decode_chain_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level_size: (u32, u32),
        frame_size: (u32, u32),
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        rescale_quads_subpixel(
            &self.level_quads,
            (level_size.0 as usize, level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            self.edge_offset,
            &mut self.subpixel,
        );
        self.decode_subpixel_with_executor(frame, out, exec)
    }

    /// Rescales `level_quads` to sub-pixel frame coordinates, filters out quads
    /// already overlapping `known` detections, and decodes, validates, and
    /// refines only novel quads using `exec`.
    fn decode_novel_chain_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level_size: (u32, u32),
        frame_size: (u32, u32),
        known: &[RefinedQuad],
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        rescale_quads_subpixel(
            &self.level_quads,
            (level_size.0 as usize, level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            self.edge_offset,
            &mut self.subpixel,
        );
        if !known.is_empty() {
            self.subpixel
                .items
                .retain(|quad| !quad_overlaps_known_detection(known, &quad.corners));
        }
        if self.subpixel.items.is_empty() {
            out.validated.kept.items.clear();
            out.validated.rejected.clear();
            out.corners.items.clear();
            out.refined.items.clear();
            return Ok(());
        }
        self.decode_subpixel_with_executor(frame, out, exec)
    }

    /// Incremental discovery pass:
    /// - When fused box-downscaling is available on a lazy level and a coarser
    ///   power-of-two shift (`shift + 1 <= 3`) fits at `>= 48×48`:
    ///   - **Slice `0`** runs a whole-frame coarse discovery sweep at
    ///     `shift + 1` (e.g. `160×120` on `1280×960` at `level_shift == 2`),
    ///     catching close/large/medium tags (`~80 px` up to full-screen) in a
    ///     single unsliced pass with bandwidth-reduced row reads.
    ///   - **Slices `1..slices`** scan `slices - 1` thin overlapping horizontal
    ///     strips at `level_shift` to catch small/distant tags.
    /// - Otherwise falls back to `slices` overlapping horizontal strips at
    ///   `level_shift`.
    ///
    /// Filters out quads already overlapping active detections in `out`,
    /// enforces `max_discovery_quads_per_slice`, decodes only novel quads, and
    /// merges them cleanly into `out`.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn discovery_slice_pass_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        level: &mut LevelInput<'_>,
        frame_size: (u32, u32),
        level_size: (u32, u32),
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let cfg = self.tracker.config();
        let slices = cfg.discovery_slices;
        if slices < 2 || frame_size.0 == 0 || frame_size.1 == 0 {
            return Ok(());
        }
        let slice_idx = self.discovery_slice_idx % slices;
        self.discovery_slice_idx = (slice_idx + 1) % slices;
        report.discovery_slice = Some(slice_idx);

        let _stage = StageScope::enter("tag.discovery_slice");
        let cap = usize::from(cfg.max_discovery_quads_per_slice);
        let max_kept_components = cap.saturating_mul(3);
        let can_fuse = self.search.can_fuse_box_downscale()
            && matches!(level, LevelInput::Lazy { frame, .. } if is_box_downscale_luma_source(*frame));
        let (pixels, quad_level_size, run_shift, coarse_min_side_sq) = if can_fuse {
            let LevelInput::Lazy { frame, lazy } = level else {
                unreachable!();
            };
            let base_shift = u32::from(lazy.shift);
            let Some(plan) = compute_fused_discovery_slice_plan(
                slice_idx, slices, base_shift, frame_size, level_size,
            ) else {
                return Ok(());
            };

            let mut skip_boxes = [[0u16; 4]; 64];
            let n_skip = project_skip_boxes(
                &out.refined.items,
                plan.run_shift,
                plan.row_start,
                plan.row_end,
                plan.run_size.0 as usize,
                &mut skip_boxes,
            );
            let filter = eidos_aruco::RunComponentFilter {
                skip_boxes: &skip_boxes[..n_skip],
                max_kept: max_kept_components,
                min_side_override: plan.min_side_override,
                clip_top: false,
                clip_bot: false,
            };
            let px = self
                .search
                .apply_box_downscaled_row_range_into_with_executor(
                    *frame,
                    plan.run_shift,
                    plan.row_start,
                    plan.row_end,
                    plan.run_size.1 as usize,
                    true,
                    filter,
                    &mut self.window_quads,
                    exec,
                )?;
            (px, plan.run_size, plan.run_shift, plan.coarse_min_side_sq)
        } else {
            let (y0_px, y1_px) = discovery_slice_y_range(slice_idx, slices, frame_size.1);
            if y1_px <= y0_px {
                return Ok(());
            }
            let roi = TrackRoi {
                x0: 0.0,
                y0: y0_px as f32,
                x1: frame_size.0 as f32,
                y1: y1_px as f32,
                track: 0,
            };
            let level_frame =
                level.windows(&self.search, core::slice::from_ref(&roi), frame_size)?;
            let px = self.search.apply_windows_mask_with_executor(
                level_frame,
                core::slice::from_ref(&roi),
                frame_size,
                true,
                &mut self.window_quads,
                None,
                exec,
            )?;
            (px, level_size, 0u32, 0.0f32)
        };
        report.level_pixels += pixels;

        if self.window_quads.items.is_empty() {
            return Ok(());
        }
        rescale_quads_subpixel(
            &self.window_quads,
            (quad_level_size.0 as usize, quad_level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            self.edge_offset,
            &mut self.window_subpixel,
        );
        if coarse_min_side_sq > 0.0 {
            self.window_subpixel
                .items
                .retain(|quad| quad_mean_edge_sq(&quad.corners) >= coarse_min_side_sq);
        }
        // Skip decoding quads that already match or lie inside an active
        // detection in `out` so steady-state frames decode zero redundant tags.
        if !out.refined.items.is_empty() {
            let known = &out.refined.items;
            self.window_subpixel
                .items
                .retain(|quad| !quad_overlaps_known_detection(known, &quad.corners));
        }
        if self.window_subpixel.items.is_empty() {
            return Ok(());
        }
        // Hard per-slice decode cap so cluttered scenes can never spike MAX.
        cap_largest_quads(&mut self.window_subpixel.items, cap);

        let mut window = core::mem::take(&mut self.recovered);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let result =
            self.decode_subpixel_for_shift_with_executor(frame, run_shift, &mut window, exec);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        if result.is_ok() {
            report.discovery_added = merge_new_detections(
                TrackedDetectionsMut::of(out),
                TrackedDetections::of(&window),
            );
        }
        self.recovered = window;
        result
    }

    /// The probation windows on a tracked frame: searched on the level at the
    /// window offset like a track's window, decoded, and merged into `out`
    /// as new detections. Returns how many were added.
    #[inline(never)]
    fn probation_pass_with_executor(
        &mut self,
        args: TrackedTagArgs<'_>,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<usize> {
        let _stage = StageScope::enter("tag.probation");
        let windows = core::mem::take(&mut self.probation);
        let mut window = core::mem::take(&mut self.recovered);
        let result =
            self.probation_detections_into_with_executor(args, &windows, &mut window, exec);
        self.probation = windows;
        let added = match &result {
            Ok((pixels, decoded)) => {
                report.level_pixels += pixels;
                if *decoded {
                    merge_new_detections(
                        TrackedDetectionsMut::of(out),
                        TrackedDetections::of(&window),
                    )
                } else {
                    0
                }
            }
            Err(_) => 0,
        };
        self.recovered = window;
        result.map(|_| added)
    }

    /// The search of probation `windows` ([`probation_windows_into`]) on
    /// `args.level` at the window offset, like a track's window, and the
    /// decode, validation and refinement of its quads into `out`: the pass
    /// [`Self::apply_into`] runs on a tracked frame after the recovery pass,
    /// for the tracked groups' stage nodes, which merge `out` in themselves.
    /// Returns the level pixels read and whether any quad was decoded (`out`
    /// is left as it was when none was).
    pub fn probation_detections_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        windows: &[TrackRoi],
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, bool)> {
        self.probation_detections_into_with_executor(
            args,
            windows,
            out,
            &eidos_core::InlineExecutor,
        )
    }

    fn probation_detections_into_with_executor(
        &mut self,
        args: TrackedTagArgs<'_>,
        windows: &[TrackRoi],
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<(u64, bool)> {
        let frame_size = size_of_frame(args.frame);
        let level_size = size_of_frame(args.level);
        let pixels = self.search.apply_windows_mask_with_executor(
            args.level,
            windows,
            frame_size,
            false,
            &mut self.window_quads,
            None,
            exec,
        )?;
        rescale_quads_subpixel(
            &self.window_quads,
            (level_size.0 as usize, level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            self.edge_offset,
            &mut self.window_subpixel,
        );
        if self.window_subpixel.items.is_empty() {
            return Ok((pixels, false));
        }
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let result = self.decode_subpixel_with_executor(args.frame, out, exec);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        result.map(|()| (pixels, true))
    }

    /// Decode, validation and refinement of the sub-pixel quads
    /// (`self.subpixel`).
    fn decode_subpixel(
        &mut self,
        frame: FrameRef<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        self.stages.run(frame, &self.subpixel, out)
    }

    fn decode_subpixel_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.stages
            .run_with_executor(frame, &self.subpixel, out, exec)
    }

    /// Decodes/validates/refines `self.subpixel` from a discovery slice at
    /// `run_shift`: for `run_shift >= 4` (`16×` giant-tag sweep, up to `±8 px`
    /// contour quantization), temporarily widens `CornerRefinerConfig::max_radius`
    /// to at least `12.0 px` so giant close-up tags snap to sub-pixel precision
    /// on the very first frame.
    fn decode_subpixel_for_shift_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        run_shift: u32,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if run_shift >= 4 {
            let orig = self.stages.refiner.config();
            if orig.max_radius < 12.0 {
                let mut wide = orig;
                wide.max_radius = 12.0;
                self.stages.refiner.set_config(wide);
                let res = self
                    .stages
                    .run_with_executor(frame, &self.subpixel, out, exec);
                self.stages.refiner.set_config(orig);
                return res;
            }
        }
        self.stages
            .run_with_executor(frame, &self.subpixel, out, exec)
    }

    /// Validates and refines markers already decoded into `(self.stages.decoded,
    /// self.stages.decoded_corners)` (e.g. by Worker 1 inside an overlapped
    /// discovery slice), temporarily widening `CornerRefinerConfig::max_radius`
    /// to `12.0 px` for `run_shift >= 4`.
    fn validate_and_refine_decoded_for_shift_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        run_shift: u32,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let wide_orig = if run_shift >= 4 {
            let orig = self.stages.refiner.config();
            if orig.max_radius < 12.0 {
                let mut wide = orig;
                wide.max_radius = 12.0;
                self.stages.refiner.set_config(wide);
                Some(orig)
            } else {
                None
            }
        } else {
            None
        };
        let stage = StageScope::enter("tag.validate");
        let res = self
            .stages
            .validator
            .apply_subpixel_into_with_executor(
                MarkerValidateSubpixelArgs {
                    frame,
                    detections: &self.stages.decoded,
                    corners: &self.stages.decoded_corners,
                },
                &mut out.validated,
                &mut out.corners,
                exec,
            )
            .and_then(|()| {
                drop(stage);
                let _stage = StageScope::enter("tag.refine");
                self.stages.refiner.apply_corners_into_with_executor(
                    CornerRefineCornersArgs {
                        frame,
                        corners: &out.corners,
                    },
                    &mut out.refined,
                    exec,
                )
            });
        if let Some(orig) = wide_orig {
            self.stages.refiner.set_config(orig);
        }
        res
    }
}

/// The decode, validation and refinement stages of [`TrackedTagDetector`],
/// with their scratch.
struct DecodeStages {
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    decoded: ArucoDetections,
    decoded_corners: RefinedCorners,
}

#[inline(never)]
fn new_tracker_boxed(config: TagTrackerConfig) -> Box<TagTracker> {
    Box::new(TagTracker::new(config))
}

impl DecodeStages {
    #[inline(never)]
    fn new_boxed(
        decoder: QuadDetectionDecoder,
        validator: MarkerValidator,
        refiner: CornerRefiner,
    ) -> Box<Self> {
        Box::new(Self {
            decoder,
            validator,
            refiner,
            decoded: ArucoDetections::default(),
            decoded_corners: RefinedCorners::default(),
        })
    }

    /// Decode, validation and refinement of the sub-pixel `quads` into `out`.
    fn run(
        &mut self,
        frame: FrameRef<'_>,
        quads: &RefinedCorners,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        self.run_with_executor(frame, quads, out, &eidos_core::InlineExecutor)
    }

    fn run_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        quads: &RefinedCorners,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        use eidos_core::dataflow as flow;
        flow::set_sub(flow::S_DECODE);
        flow::add(flow::TRIES, quads.items.len() as u64);
        let result = self.run_stages(frame, quads, out, exec);
        flow::set_sub(flow::S_SEARCH);
        result
    }

    fn run_stages(
        &mut self,
        frame: FrameRef<'_>,
        quads: &RefinedCorners,
        out: &mut TrackedTagOutput,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let stage = StageScope::enter("tag.decode");
        self.decoder.apply_subpixel_into_with_executor(
            DecodeSubpixelQuadsArgs { frame, quads },
            &mut self.decoded,
            &mut self.decoded_corners,
            exec,
        )?;
        drop(stage);
        let stage = StageScope::enter("tag.validate");
        if eidos_core::dataflow::ENABLED {
            use eidos_core::dataflow as flow;
            let r = self.decoder.last_report();
            flow::add(flow::REJ, r.rejected_count as u64);
            flow::add(flow::BORDER_REJ, r.border_reject_count as u64);
            flow::add(flow::CORR_REJ, r.correction_reject_count as u64);
            flow::add(flow::WEAK, r.weak_refine_count as u64);
        }
        eidos_core::dataflow::set_sub(eidos_core::dataflow::S_VALIDATE);
        self.validator.apply_subpixel_into_with_executor(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_corners,
            },
            &mut out.validated,
            &mut out.corners,
            exec,
        )?;
        drop(stage);
        let _stage = StageScope::enter("tag.refine");
        eidos_core::dataflow::set_sub(eidos_core::dataflow::S_REFINE);
        self.refiner.apply_corners_into_with_executor(
            CornerRefineCornersArgs {
                frame,
                corners: &out.corners,
            },
            &mut out.refined,
            exec,
        )
    }
}

/// Largest window, full-frame pixels, searched on the frame itself for a
/// track the level misses (a wider one is shrunk to it about its centre on
/// tracked frames, and left out of a full search's fallback): about 0.04 ms
/// on a Cortex-A76 (CM5).
pub const FINE_WINDOW_MAX_AREA: f32 = 32768.0;

/// Largest summed area, full-frame pixels, of the frame windows on a
/// full-search frame, already the heaviest of the stream: room for a
/// distant tag's window or two (one 20 px tag's is about 7000).
pub const FINE_FULL_SEARCH_MAX_AREA: f32 = 8192.0;

/// Frame rows the searches and decodes of the windows `rois` read: down
/// to the lowest window's last row and [`DECODE_ROWS_BELOW`] more, within
/// `height`. Zero without windows.
fn rows_below(rois: &[FrameRoi], height: u32) -> usize {
    rois.iter()
        .map(|roi| (roi.y + roi.height) as usize + DECODE_ROWS_BELOW)
        .max()
        .unwrap_or(0)
        .min(height as usize)
}

/// A tracked window searched on the frame itself
/// ([`TrackedTagConfig::fine_pass`]): its track holds a tag too thin for the
/// level.
fn is_frame_window(tracker: &TagTracker, roi: &TrackRoi) -> bool {
    tracker
        .tracks()
        .get(roi.track)
        .is_some_and(|track| track.full_res)
}

/// `roi` shrunk about its centre, aspect kept, to at most `area` pixels.
fn fit_window(roi: TrackRoi, area: f32) -> TrackRoi {
    let (width, height) = (roi.x1 - roi.x0, roi.y1 - roi.y0);
    if width * height <= area {
        return roi;
    }
    let scale = (area / (width * height)).sqrt();
    let (cx, cy) = ((roi.x0 + roi.x1) * 0.5, (roi.y0 + roi.y1) * 0.5);
    let (half_w, half_h) = (width * scale * 0.5, height * scale * 0.5);
    TrackRoi {
        x0: cx - half_w,
        y0: cy - half_h,
        x1: cx + half_w,
        y1: cy + half_h,
        track: roi.track,
    }
}

/// Mean side, full-frame pixels, from which a track the frame's windows
/// hold goes back to the level's alone.
pub const FINE_RELEASE_SIDE: f32 = 32.0;

/// Rows of one full-resolution band ([`TrackedTagConfig::fine_pass`]), and
/// the rows neighbouring bands share: a tag up to that tall lies wholly
/// inside one band (each band's window is grown by the window band, so its
/// trusted interior is the band itself). Tags of 32 px and more are the
/// level's to find, and one under 32 px is at most 45 px tall at any angle.
pub const FINE_BAND_ROWS: u32 = 112;
pub const FINE_BAND_OVERLAP: u32 = 48;

/// How many full-resolution bands cover a frame `height` rows tall.
pub fn fine_band_count(height: u32) -> usize {
    if height <= FINE_BAND_ROWS {
        return 1;
    }
    let step = FINE_BAND_ROWS - FINE_BAND_OVERLAP;
    (height - FINE_BAND_OVERLAP).div_ceil(step) as usize
}

/// How many bands the sweep steps from one band to the next, out of
/// `count`: the largest step up to half of `count` that shares no factor
/// with it (5 of 12 bands at 800 rows, 8 of 17 at 1080), so a sweep still
/// visits every band once, but consecutive bands lie far apart in the
/// frame. A tag entering a region the sweep has just left is then reached
/// within a few bands at every phase of the sweep, instead of waiting for
/// the whole sweep to come back round (measured on the recording: the
/// spread of tracked sightings over the 12 starting bands halves).
fn fine_band_stride(count: usize) -> usize {
    let gcd = |mut a: usize, mut b: usize| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    (1..=(count / 2).max(1))
        .rev()
        .find(|&step| gcd(step, count) == 1)
        .unwrap_or(1)
}

/// Band `index` of a `frame_size` frame, full-frame pixels: the whole
/// width, [`FINE_BAND_ROWS`] rows from `index` steps of
/// `FINE_BAND_ROWS - FINE_BAND_OVERLAP`, the last band ending on the
/// frame's last row.
pub fn fine_band(index: usize, frame_size: (u32, u32)) -> TrackRoi {
    let (width, height) = frame_size;
    let step = FINE_BAND_ROWS - FINE_BAND_OVERLAP;
    let rows = FINE_BAND_ROWS.min(height);
    let y0 = (index as u32 * step).min(height - rows);
    TrackRoi {
        x0: 0.0,
        y0: y0 as f32,
        x1: width as f32,
        y1: (y0 + rows) as f32,
        track: 0,
    }
}

/// The full-resolution searches of [`TrackedTagDetector`]
/// ([`TrackedTagConfig::fine_pass`]): their window search on the frame, the
/// fallback windows, scratch quads and detections, the frame sightings of
/// the current frame, and the next band.
struct FineSearch {
    search: TrackWindowSearch,
    /// Windows of the current pass searched on the frame itself.
    small: Vec<TrackRoi>,
    /// Windows of the current tracked pass searched on the level
    /// ([`Self::split_tracked`]).
    level: Vec<TrackRoi>,
    /// The windows of `small` whose tag the frame did not read, searched on
    /// the level after it ([`Self::unread_small`]).
    retry: Vec<TrackRoi>,
    quads: ArucoQuads,
    subpixel: RefinedCorners,
    /// Detections of the frame quads, before they join the output.
    found: TrackedTagOutput,
    /// Detections of the band, before they join the output.
    band_found: TrackedTagOutput,
    /// Detections of the current frame read from frame quads.
    seen: Vec<(u32, [PointF; 4])>,
    band: usize,
}

impl FineSearch {
    #[inline(never)]
    fn new_boxed(
        full_mask: ArucoMaskPrepConfig,
        window_mask: ArucoMaskPrepConfig,
        quads: CandidateQuadFinderConfig,
        max_tracks: usize,
    ) -> Box<Self> {
        Box::new(Self {
            search: TrackWindowSearch::new(full_mask, window_mask, quads, max_tracks),
            small: Vec::with_capacity(max_tracks),
            level: Vec::with_capacity(max_tracks),
            retry: Vec::with_capacity(max_tracks),
            quads: ArucoQuads::default(),
            subpixel: RefinedCorners::default(),
            found: TrackedTagOutput::default(),
            band_found: TrackedTagOutput::default(),
            seen: Vec::with_capacity(max_tracks),
            band: 0,
        })
    }

    /// The tracker's windows into `small` whose track is marked
    /// [`TagTrack::full_res`](eidos_temporal::TagTrack::full_res), is not read in `out` (no detection of its id
    /// centred in the window) and spans at most [`FINE_WINDOW_MAX_AREA`], in
    /// tracker order while their summed area stays within `budget`; whether
    /// there are any. The frame's windows are a fallback for the tags the
    /// level misses, sized for small tags. No allocation.
    fn split(&mut self, tracker: &TagTracker, out: &TrackedTagOutput, budget: f32) -> bool {
        self.small.clear();
        let tracks = tracker.tracks();
        let read = |id: u32, roi: &TrackRoi| {
            out.validated
                .kept
                .items
                .iter()
                .zip(&out.refined.items)
                .any(|(d, r)| {
                    let (x, y) = quad_centre(&r.corners);
                    d.id == id && x >= roi.x0 && x < roi.x1 && y >= roi.y0 && y < roi.y1
                })
        };
        let mut area = 0.0;
        for roi in tracker.rois() {
            let roi_area = (roi.x1 - roi.x0) * (roi.y1 - roi.y0);
            let wanted = roi_area <= FINE_WINDOW_MAX_AREA
                && area + roi_area <= budget
                && tracks
                    .get(roi.track)
                    .is_some_and(|track| track.full_res && !read(track.id, roi));
            if wanted {
                area += roi_area;
                self.small.push(*roi);
            }
        }
        !self.small.is_empty()
    }

    /// The tracked pass's windows of `tracker` split by where they are
    /// searched: the windows of the tracks marked [`TagTrack::full_res`](eidos_temporal::TagTrack::full_res)
    /// into `small` (the frame itself; one wider than
    /// [`FINE_WINDOW_MAX_AREA`] shrunk to that area about its centre), the
    /// others into `level`. A level window around a tag the level cannot
    /// outline would trace contours cut by its edge. No allocation.
    fn split_tracked(&mut self, tracker: &TagTracker) {
        self.split_tracked_rois(tracker, tracker.rois());
    }

    fn split_tracked_rois(&mut self, tracker: &TagTracker, rois: &[TrackRoi]) {
        self.small.clear();
        self.level.clear();
        for roi in rois {
            if is_frame_window(tracker, roi) {
                self.small.push(fit_window(*roi, FINE_WINDOW_MAX_AREA));
            } else {
                self.level.push(*roi);
            }
        }
    }

    /// The tracked pass's frame windows (`small`, from
    /// [`Self::split_tracked`]) on `args.frame`, their new detections merged
    /// into `out`, then the ones that read nothing on `args.level` with
    /// `level_search`, decoded on their own and merged too, so a tag the
    /// level reads is not lost to the frame. Returns the frame pixels, the
    /// detections the frame added and the level pixels.
    #[allow(clippy::too_many_arguments)]
    fn tracked(
        &mut self,
        level_search: &mut TrackWindowSearch,
        stages: &mut DecodeStages,
        edge_offset: f32,
        tracker: &TagTracker,
        args: TrackedTagArgs<'_>,
        full_mask: bool,
        early: Option<&mut FineEarly>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, usize, u64)> {
        let (pixels, added) =
            self.search_small(stages, edge_offset, args.frame, full_mask, early, out)?;
        if !self.unread_small(tracker, out) {
            return Ok((pixels, added, 0));
        }
        let frame_size = size_of_frame(args.frame);
        let level_size = size_of_frame(args.level);
        let retry_pixels = level_search.apply_windows_mask_into(
            args.level,
            &self.retry,
            frame_size,
            full_mask,
            &mut self.quads,
        )?;
        rescale_quads_subpixel(
            &self.quads,
            (level_size.0 as usize, level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            edge_offset,
            &mut self.subpixel,
        );
        let mut found = core::mem::take(&mut self.found);
        let result = stages.run(args.frame, &self.subpixel, &mut found);
        merge_new_detections(TrackedDetectionsMut::of(out), TrackedDetections::of(&found));
        self.found = found;
        result.map(|()| (pixels, added, retry_pixels))
    }

    /// The windows of `small` whose track `out` does not read into `retry`;
    /// whether there are any. No allocation.
    fn unread_small(&mut self, tracker: &TagTracker, out: &TrackedTagOutput) -> bool {
        self.retry.clear();
        let tracks = tracker.tracks();
        for roi in &self.small {
            let read = tracks.get(roi.track).is_some_and(|track| {
                out.validated
                    .kept
                    .items
                    .iter()
                    .zip(&out.refined.items)
                    .any(|(d, r)| {
                        let (x, y) = quad_centre(&r.corners);
                        d.id == track.id && x >= roi.x0 && x < roi.x1 && y >= roi.y0 && y < roi.y1
                    })
            });
            if !read {
                self.retry.push(*roi);
            }
        }
        !self.retry.is_empty()
    }

    /// Searches `small` on `frame`, decodes it on its own and merges the new
    /// detections into `out`. Returns the frame pixels thresholded and the
    /// detections added.
    fn search_small(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        frame: FrameRef<'_>,
        full_mask: bool,
        early: Option<&mut FineEarly>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, usize)> {
        // The same windows searched as the frame's rows arrived.
        let early = early.filter(|early| {
            !full_mask && early.small_pixels.is_some() && early.small == self.small
        });
        let Some(early) = early else {
            return self.search_small_whole(stages, edge_offset, frame, full_mask, out);
        };
        if self.small.is_empty() {
            return Ok((0, 0));
        }
        let mut found = core::mem::take(&mut self.found);
        core::mem::swap(&mut found, &mut early.small_found);
        let pixels = early.small_pixels.take().unwrap_or(0);
        let added = self.merge(out, &found);
        self.found = found;
        Ok((pixels, added))
    }

    /// The frame windows searched and decoded whole, their new detections
    /// merged into `out`.
    fn search_small_whole(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        frame: FrameRef<'_>,
        full_mask: bool,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, usize)> {
        if self.small.is_empty() {
            return Ok((0, 0));
        }
        let pixels = self.search.apply_windows_mask_into(
            frame,
            &self.small,
            size_of_frame(frame),
            full_mask,
            &mut self.quads,
        )?;
        let mut found = core::mem::take(&mut self.found);
        let result = self.decode(stages, edge_offset, frame, &mut found);
        let added = self.merge(out, &found);
        self.found = found;
        result.map(|()| (pixels, added))
    }

    /// The fallback windows ([`Self::split`]) of `tracker`'s windows on
    /// `frame`, decoded on their own, their new detections merged into
    /// `out`. Returns the frame pixels thresholded and the detections
    /// added.
    #[allow(clippy::too_many_arguments)]
    fn windows(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        tracker: &TagTracker,
        frame: FrameRef<'_>,
        full_mask: bool,
        budget: f32,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(u64, usize)> {
        if !self.split(tracker, out, budget) {
            return Ok((0, 0));
        }
        self.search_small(stages, edge_offset, frame, full_mask, None, out)
    }

    /// The next band of `frame` at the mask offset, decoded into `out`; the
    /// band after it is due next. Returns the band and the frame pixels.
    fn band(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        frame: FrameRef<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<(usize, u64)> {
        let frame_size = size_of_frame(frame);
        let count = fine_band_count(frame_size.1);
        let band = self.band % count;
        self.band = (band + fine_band_stride(count)) % count;
        let window = fine_band(band, frame_size);
        let pixels = self.search.apply_windows_mask_into(
            frame,
            core::slice::from_ref(&window),
            frame_size,
            true,
            &mut self.quads,
        )?;
        self.decode(stages, edge_offset, frame, out)?;
        Ok((band, pixels))
    }

    /// The band due next on a `frame_size` frame.
    fn band_due(&self, frame_size: (u32, u32)) -> usize {
        self.band % fine_band_count(frame_size.1)
    }

    /// The band due next; the one after it is due from now on.
    fn take_band(&mut self, frame_size: (u32, u32)) -> usize {
        let band = self.band_due(frame_size);
        let count = fine_band_count(frame_size.1);
        self.band = (band + fine_band_stride(count)) % count;
        band
    }

    /// Band `band` of `frame` searched at the mask offset and its quads
    /// decoded into `out`. Returns the frame pixels thresholded.
    fn band_at(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        frame: FrameRef<'_>,
        band: usize,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<u64> {
        let frame_size = size_of_frame(frame);
        let window = fine_band(band, frame_size);
        let pixels = self.search.apply_windows_mask_into(
            frame,
            core::slice::from_ref(&window),
            frame_size,
            true,
            &mut self.quads,
        )?;
        self.decode(stages, edge_offset, frame, out)?;
        Ok(pixels)
    }

    /// `windows` searched on `frame` and their quads decoded into `found`
    /// (the window offset, or the mask offset with `full_mask`). Returns
    /// the frame pixels thresholded.
    fn small_found(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        frame: FrameRef<'_>,
        windows: &[TrackRoi],
        full_mask: bool,
        found: &mut TrackedTagOutput,
    ) -> EidosResult<u64> {
        let pixels = self.search.apply_windows_mask_into(
            frame,
            windows,
            size_of_frame(frame),
            full_mask,
            &mut self.quads,
        )?;
        self.decode(stages, edge_offset, frame, found)?;
        Ok(pixels)
    }

    /// Decode, validation and refinement of `quads` (frame pixels) into
    /// `out`.
    fn decode(
        &mut self,
        stages: &mut DecodeStages,
        edge_offset: f32,
        frame: FrameRef<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        let frame_size = size_of_frame(frame);
        rescale_quads_subpixel(
            &self.quads,
            (frame_size.0 as usize, frame_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            edge_offset,
            &mut self.subpixel,
        );
        stages.run(frame, &self.subpixel, out)
    }

    /// Merges into `out` the detections of `found` it does not have yet
    /// ([`merge_new_detections`]) and records them as frame sightings
    /// (`seen`). Returns how many.
    fn merge(&mut self, out: &mut TrackedTagOutput, found: &TrackedTagOutput) -> usize {
        let before = out.validated.kept.items.len();
        let added =
            merge_new_detections(TrackedDetectionsMut::of(out), TrackedDetections::of(found));
        self.seen.extend(tracked_pairs(
            &out.validated.kept.items[before..],
            &out.refined.items[before..],
        ));
        added
    }
}

/// Whether a tracked frame whose planned windows are `windows` (full-frame
/// pixels of a `frame_size` frame) has room for a full-resolution band
/// ([`TrackedTagConfig::fine_pass`]): their summed area at the level's scale
/// is at most a sixteenth of the level. A band costs about a third of a
/// level's full search; on the recorded test video the tracked frames that
/// light stay under 0.72 ms on a Cortex-A76 (CM5) without it.
pub fn fine_band_fits(
    windows: &[TrackRoi],
    frame_size: (u32, u32),
    level_size: (u32, u32),
) -> bool {
    windows_level_area(windows, frame_size, level_size)
        <= level_size.0 as f32 * level_size.1 as f32 / 16.0
}

fn windows_level_area(windows: &[TrackRoi], frame_size: (u32, u32), level_size: (u32, u32)) -> f32 {
    let scale_x = level_size.0 as f32 / frame_size.0.max(1) as f32;
    let scale_y = level_size.1 as f32 / frame_size.1.max(1) as f32;
    windows
        .iter()
        .map(|roi| (roi.x1 - roi.x0).max(0.0) * scale_x * (roi.y1 - roi.y0).max(0.0) * scale_y)
        .sum()
}

/// Whether a tracked frame whose planned windows are `windows` (full-frame
/// pixels of a `frame_size` frame) has room for the coarse pass: their
/// summed area at the level's scale (`level_size`) is at most a quarter of
/// the level. A tracked frame searching more than that, or one that runs a
/// second pass (the recovery windows), is already a heavy one; a due coarse
/// pass waits for the next light tracked frame. On the
/// recorded test video the coarse pass still runs in about 85 % of the
/// full-search intervals, and the tracked frames' p99 stays what it is
/// without it.
pub fn coarse_fits(windows: &[TrackRoi], frame_size: (u32, u32), level_size: (u32, u32)) -> bool {
    windows_level_area(windows, frame_size, level_size)
        <= level_size.0 as f32 * level_size.1 as f32 / 4.0
}

/// Detections of one pass, by part: kept detections, their sub-pixel
/// corners before refinement and their refined corners (all parallel), and
/// the rejected ones.
#[derive(Clone, Copy, Debug)]
pub struct TrackedDetections<'a> {
    pub kept: &'a [ArucoDetection2d],
    pub corners: &'a [RefinedQuad],
    pub refined: &'a [RefinedQuad],
    pub rejected: &'a [eidos_aruco::RejectedMarker],
}

impl<'a> TrackedDetections<'a> {
    pub fn of(output: &'a TrackedTagOutput) -> Self {
        Self {
            kept: &output.validated.kept.items,
            corners: &output.corners.items,
            refined: &output.refined.items,
            rejected: &output.validated.rejected,
        }
    }
}

/// [`TrackedDetections`] to append to.
#[derive(Debug)]
pub struct TrackedDetectionsMut<'a> {
    pub kept: &'a mut Vec<ArucoDetection2d>,
    pub corners: &'a mut Vec<RefinedQuad>,
    pub refined: &'a mut Vec<RefinedQuad>,
    pub rejected: &'a mut Vec<eidos_aruco::RejectedMarker>,
}

impl<'a> TrackedDetectionsMut<'a> {
    pub fn of(output: &'a mut TrackedTagOutput) -> Self {
        Self {
            kept: &mut output.validated.kept.items,
            corners: &mut output.corners.items,
            refined: &mut output.refined.items,
            rejected: &mut output.validated.rejected,
        }
    }
}

/// Fills `windows` with the probation windows of a full search: one around
/// each quad it decoded that the validator turned away (`rejected`, frame
/// pixels), grown by half the quad's larger side plus `PROBATION_MARGIN` for
/// the motion until the next frame, and clamped to the frame. At most `cap`.
///
/// A tag entering the view is often first read on a full-search frame with a
/// bit or two wrong (motion blur, a steep view), and turned away. On the
/// next frames it reads cleanly, but a tracked frame searches only the
/// tracks' windows, so it would wait for the next full search. Searching the
/// rejected quads' surroundings until then picks it up on the next frame
/// instead, whatever the schedule's phase. The windows are exact like any
/// window, so what they find is an exact detection at the window offset.
pub fn probation_windows_into(
    rejected: &[eidos_aruco::RejectedMarker],
    frame_size: (u32, u32),
    cap: usize,
    windows: &mut Vec<TrackRoi>,
) {
    windows.clear();
    let (width, height) = (frame_size.0 as f32, frame_size.1 as f32);
    for marker in rejected.iter().take(cap) {
        let corners = &marker.detection.quad.corners;
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for c in corners {
            x0 = x0.min(c.x);
            y0 = y0.min(c.y);
            x1 = x1.max(c.x);
            y1 = y1.max(c.y);
        }
        let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
        let margin = 0.5 * (x1 - x0).max(y1 - y0) + PROBATION_MARGIN;
        let roi = TrackRoi {
            x0: (x0 - margin).max(0.0),
            y0: (y0 - margin).max(0.0),
            x1: (x1 + margin + 1.0).min(width),
            y1: (y1 + margin + 1.0).min(height),
            track: 0,
        };
        if roi.x1 > roi.x0 && roi.y1 > roi.y0 {
            windows.push(roi);
        }
    }
}

/// Frame pixels added around a probation window's quad beyond half its
/// larger side ([`probation_windows_into`]).
const PROBATION_MARGIN: f32 = 8.0;

/// Appends to `out` the detections of `extra` (a recovery pass) that `out`
/// does not already hold (same id, centre within half a side), and all of
/// `extra`'s rejections; returns how many detections. A window overlapping
/// an earlier one finds its tags again, bit for bit, so the first copy
/// stays. Of a marker and a reading inside it (`eidos_aruco::is_nested_read`)
/// only the marker stays. No allocation once `out` has the room.
pub fn merge_new_detections(out: TrackedDetectionsMut<'_>, extra: TrackedDetections<'_>) -> usize {
    let mut added = 0;
    for (k, detection) in extra.kept.iter().enumerate() {
        let (Some(corners), Some(refined)) = (extra.corners.get(k), extra.refined.get(k)) else {
            continue;
        };
        let c = quad_centre(&refined.corners);
        let side = quad_side(&refined.corners);
        let reach_sq = (0.5 * side) * (0.5 * side);
        let known = out.kept.iter().zip(out.refined.iter()).any(|(d, r)| {
            if d.id != detection.id {
                return false;
            }
            let o = quad_centre(&r.corners);
            let dx = o.0 - c.0;
            let dy = o.1 - c.1;
            dx * dx + dy * dy < reach_sq
        });
        // A reading inside a marker another pass found (or the marker
        // around such a reading) keeps only the marker
        // ([`eidos_aruco::is_nested_read`]): the new one is dropped, or takes
        // the inner reading's place, so the detections before it keep their
        // indices.
        let nested =
            |d: &ArucoDetection2d, c: &RefinedQuad, o: &ArucoDetection2d, oc: &RefinedQuad| {
                eidos_aruco::is_nested_read(d, &c.corners, o, &oc.corners)
            };
        if known
            || out
                .kept
                .iter()
                .zip(out.corners.iter())
                .any(|(o, oc)| nested(detection, corners, o, oc))
        {
            continue;
        }
        if let Some(k) = out
            .kept
            .iter()
            .zip(out.corners.iter())
            .position(|(o, oc)| nested(o, oc, detection, corners))
        {
            out.kept[k] = *detection;
            out.corners[k] = *corners;
            if let Some(slot) = out.refined.get_mut(k) {
                *slot = *refined;
            }
            added += 1;
            continue;
        }
        out.kept.push(*detection);
        out.corners.push(*corners);
        out.refined.push(*refined);
        added += 1;
    }
    out.rejected.extend_from_slice(extra.rejected);
    added
}

/// Computes the direct-relock seed corners for `track` at `frame_index`.
///
/// When `extrapolate` is `true`, predicts
/// `c_next[k] = track.corners[k] + clamp(track.velocity[k] * scale, max_velocity_px)`
/// with per-corner Euclidean clamping so fast motion (`+24..+48 px/frame`)
/// stays on the direct corner-relock fast path without runaway overshoot.
/// Returns `(seed_corners, shifted)` where `shifted` is `true` whenever
/// extrapolation moved at least one corner by more than `2.0 px` from
/// `track.corners` (signaling that a zero-velocity sudden-stop retry at
/// `track.corners` is worthwhile if the extrapolated seed misses).
fn clamped_relock_corners(
    tracker: &TagTracker,
    track: &eidos_temporal::TagTrack,
    frame_index: u64,
    extrapolate: bool,
    max_velocity_px: f32,
) -> ([PointF; 4], bool) {
    if !extrapolate {
        return (track.corners, false);
    }
    let max_v = if max_velocity_px.is_finite() {
        max_velocity_px.max(0.0)
    } else {
        0.0
    };
    if max_v <= 0.0 {
        return (track.corners, false);
    }
    let cfg = tracker.config();
    let horizon = u64::from(cfg.prediction_horizon_frames.max(1));
    let gap = (frame_index.saturating_sub(track.last_seen).min(horizon) as u32) as f32;
    let damping = if cfg.velocity_damping.is_finite() {
        cfg.velocity_damping.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let scale = gap * damping;
    // Extrapolate all 4 corners with their shared rigid centroid velocity so
    // per-corner edge noise can never self-amplify into a trapezoid/scissor
    // tilt across consecutive frames.
    let mut sum_vx = 0.0f32;
    let mut sum_vy = 0.0f32;
    for v in &track.velocity {
        if v.x.is_finite() && v.y.is_finite() {
            sum_vx += v.x;
            sum_vy += v.y;
        }
    }
    let mut dx = (sum_vx * 0.25) * scale;
    let mut dy = (sum_vy * 0.25) * scale;
    let max_v_sq = max_v * max_v;
    let d2 = dx * dx + dy * dy;
    if !d2.is_finite() {
        dx = 0.0;
        dy = 0.0;
    } else if d2 > max_v_sq {
        let inv = max_v / d2.sqrt();
        dx *= inv;
        dy *= inv;
    }
    let shifted = dx * dx + dy * dy > 4.0;
    let corners = core::array::from_fn(|k| PointF {
        x: track.corners[k].x + dx,
        y: track.corners[k].y + dy,
    });
    (corners, shifted)
}

/// After a recovery pass: marks every track of `tracker`'s (recovery)
/// windows that has a candidate quad of the recovery pass (`quads`,
/// full-frame sub-pixel corners) at its predicted centre (within half a
/// side, side ratio 0.6 to 1.6), which therefore did not decode or
/// validate ([`TagTracker::mark_unreadable`]). Returns how many.
pub fn mark_unreadable_tracks(tracker: &mut TagTracker, quads: &RefinedCorners) -> usize {
    let mut marked = 0;
    for k in 0..tracker.rois().len() {
        let track = tracker.rois()[k].track;
        let Some((expected, side)) = tracker.predicted_centre_side(track) else {
            continue;
        };
        let max_dist_sq = (0.5 * side) * (0.5 * side);
        let inv_side = 1.0 / side.max(1.0);
        let present = quads.items.iter().any(|quad| {
            let (x, y) = quad_centre(&quad.corners);
            let dx = x - expected.x;
            let dy = y - expected.y;
            if dx * dx + dy * dy > max_dist_sq {
                return false;
            }
            let ratio = quad_side(&quad.corners) * inv_side;
            (0.6..=1.6).contains(&ratio)
        });
        if present {
            tracker.mark_unreadable(track);
            marked += 1;
        }
    }
    marked
}

/// Mask prep and the candidate quad search of tracked detection on a
/// pyramid level: the whole level, or only windows around tracks.
///
/// [`Self::apply_windows_into`] turns full-frame track windows into level
/// windows grown by a band of `radius + 2` level pixels and merged until
/// disjoint, thresholds each window and keeps the quads whose corners all
/// lie outside the band (see the module docs for why those are the quads
/// full search finds). Scratch lives in the stage; after warm-up no call
/// allocates.
struct RoiBandWorker {
    full_mask_prep: ArucoMaskPrep,
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    runs: CompactRunImage,
    roi_quads: ArucoQuads,
    out_quads: Vec<ArucoQuad>,
    active: bool,
}

impl RoiBandWorker {
    fn new(
        full_mask: ArucoMaskPrepConfig,
        window_mask: ArucoMaskPrepConfig,
        quads: CandidateQuadFinderConfig,
    ) -> Self {
        Self {
            full_mask_prep: ArucoMaskPrep::new(full_mask),
            mask_prep: ArucoMaskPrep::new(window_mask),
            quad_finder: CandidateQuadFinder::new(quads),
            runs: CompactRunImage::default(),
            roi_quads: ArucoQuads::default(),
            out_quads: Vec::new(),
            active: false,
        }
    }

    fn process_roi(
        &mut self,
        level: FrameRef<'_>,
        roi: FrameRoi,
        level_size: (u32, u32),
        band: u32,
        full_mask: bool,
    ) -> EidosResult<()> {
        let mask = if full_mask {
            &mut self.full_mask_prep
        } else {
            &mut self.mask_prep
        };
        mask.apply_runs_roi_into(level, roi, &mut self.runs)?;
        self.quad_finder
            .apply_runs_into(&self.runs, &mut self.roi_quads)?;
        let interior = Interior::of(roi, level_size, band);
        for quad in &self.roi_quads.items {
            if !quad.corners.iter().all(|c| interior.contains(c.x, c.y)) {
                continue;
            }
            let mut quad = *quad;
            for corner in &mut quad.corners {
                corner.x += roi.x as i32;
                corner.y += roi.y as i32;
            }
            self.out_quads.push(quad);
        }
        Ok(())
    }
}

pub struct TrackWindowSearch {
    /// Full-level mask prep (the mask stage's offset).
    full_mask_prep: ArucoMaskPrep,
    /// Optional streaming tile-extrema threshold for full-frame searches.
    tile_extrema: Option<Box<eidos_mask::TileExtremaThreshold>>,
    /// Window mask prep ([`TrackedTagConfig::window_threshold_offset`]).
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    full_mask_cfg: ArucoMaskPrepConfig,
    window_mask_cfg: ArucoMaskPrepConfig,
    quads_cfg: CandidateQuadFinderConfig,
    runs: CompactRunImage,
    roi_quads: ArucoQuads,
    /// Level windows of the last [`Self::apply_windows_into`].
    rois: Vec<FrameRoi>,
    /// Reusable per-worker scratch for multi-ROI parallel fan-out; stays empty
    /// (zero heap bytes) on single-core executors.
    roi_workers: Vec<eidos_core::sync::Mutex<RoiBandWorker>>,
}

impl TrackWindowSearch {
    /// `full_mask`: the full-level mask prep; `window_mask`: the window
    /// mask prep (same radius, the window offset). `max_windows`: the
    /// window list's room (the tracker's `max_tracks`).
    pub fn new(
        full_mask: ArucoMaskPrepConfig,
        window_mask: ArucoMaskPrepConfig,
        quads: CandidateQuadFinderConfig,
        max_windows: usize,
    ) -> Self {
        Self {
            full_mask_prep: ArucoMaskPrep::new(full_mask),
            tile_extrema: None,
            mask_prep: ArucoMaskPrep::new(window_mask),
            quad_finder: CandidateQuadFinder::new(quads),
            full_mask_cfg: full_mask,
            window_mask_cfg: window_mask,
            quads_cfg: quads,
            runs: CompactRunImage::default(),
            roi_quads: ArucoQuads::default(),
            rois: Vec::with_capacity(max_windows),
            roi_workers: Vec::new(),
        }
    }

    #[inline(never)]
    pub(crate) fn new_boxed(
        full_mask: ArucoMaskPrepConfig,
        window_mask: ArucoMaskPrepConfig,
        quads: CandidateQuadFinderConfig,
        max_windows: usize,
    ) -> Box<Self> {
        Box::new(Self::new(full_mask, window_mask, quads, max_windows))
    }

    fn clear_rois(&mut self) {
        self.rois.clear();
    }

    /// The band, in level pixels, a kept quad's corners stay clear of a
    /// window edge: the threshold radius plus 2.
    pub fn band(&self) -> u32 {
        self.mask_prep.radius() as u32 + BAND_SLACK
    }

    /// The settings of [`Self::apply_windows_mask_into`] with `full_mask`
    /// (a GPU route's): the mask prep, the quad finder's run route and the
    /// band; `None` where the finder refuses the run route.
    #[doc(hidden)]
    pub fn window_route(&self, full_mask: bool) -> Option<TrackWindowRoute> {
        let mask = if full_mask {
            &self.full_mask_prep
        } else {
            &self.mask_prep
        };
        Some(TrackWindowRoute {
            mask: mask.config(),
            quads: self.quad_finder.run_quad_route()?,
            band: self.band(),
        })
    }

    /// Level windows of the last [`Self::apply_windows_into`] (after
    /// merging); empty after [`Self::apply_full_into`].
    pub fn rois(&self) -> &[FrameRoi] {
        &self.rois
    }

    /// [`Self::apply_windows_into`] with the window mask (`full_mask`
    /// false) or the full search's mask (`full_mask` true).
    pub fn apply_windows_mask_into(
        &mut self,
        level: FrameRef<'_>,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        full_mask: bool,
        quads: &mut ArucoQuads,
    ) -> EidosResult<u64> {
        let level_size = size_of_frame(level);
        let band = self.band();
        let scale_x = level_size.0 as f32 / frame_size.0.max(1) as f32;
        let scale_y = level_size.1 as f32 / frame_size.1.max(1) as f32;
        self.rois.clear();
        for roi in windows {
            let x0 = ((roi.x0 * scale_x).floor() as u32).saturating_sub(band);
            let y0 = ((roi.y0 * scale_y).floor() as u32).saturating_sub(band);
            let x1 = ((roi.x1 * scale_x).ceil() as u32)
                .saturating_add(band)
                .min(level_size.0);
            let y1 = ((roi.y1 * scale_y).ceil() as u32)
                .saturating_add(band)
                .min(level_size.1);
            if x1 > x0 && y1 > y0 {
                self.rois.push(FrameRoi {
                    x: x0,
                    y: y0,
                    width: x1 - x0,
                    height: y1 - y0,
                });
            }
        }
        merge_overlapping(&mut self.rois);
        quads.items.clear();
        let mut pixels = 0u64;
        for roi in &self.rois {
            pixels += u64::from(roi.width) * u64::from(roi.height);
            let mask = if full_mask {
                &mut self.full_mask_prep
            } else {
                &mut self.mask_prep
            };
            let stage = StageScope::enter("tag.mask");
            mask.apply_runs_roi_into(level, *roi, &mut self.runs)?;
            drop(stage);
            let stage = StageScope::enter("tag.quads");
            self.quad_finder
                .apply_runs_into(&self.runs, &mut self.roi_quads)?;
            drop(stage);
            let interior = Interior::of(*roi, level_size, band);
            for quad in &self.roi_quads.items {
                if !quad.corners.iter().all(|c| interior.contains(c.x, c.y)) {
                    continue;
                }
                let mut quad = *quad;
                for corner in &mut quad.corners {
                    corner.x += roi.x as i32;
                    corner.y += roi.y as i32;
                }
                quads.items.push(quad);
            }
        }
        Ok(pixels)
    }

    /// The level windows [`Self::apply_windows_mask_into`] searches for
    /// `windows` (full-frame pixels of a `frame_size` frame) on a
    /// `level_size` level: each grown by the band and clipped, overlapping
    /// ones merged. Into `rois`.
    pub fn level_window_rois(
        &self,
        level_size: (u32, u32),
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        rois: &mut Vec<FrameRoi>,
    ) {
        let band = self.band();
        let scale_x = level_size.0 as f32 / frame_size.0.max(1) as f32;
        let scale_y = level_size.1 as f32 / frame_size.1.max(1) as f32;
        rois.clear();
        for roi in windows {
            let x0 = ((roi.x0 * scale_x).floor() as u32).saturating_sub(band);
            let y0 = ((roi.y0 * scale_y).floor() as u32).saturating_sub(band);
            let x1 = ((roi.x1 * scale_x).ceil() as u32)
                .saturating_add(band)
                .min(level_size.0);
            let y1 = ((roi.y1 * scale_y).ceil() as u32)
                .saturating_add(band)
                .min(level_size.1);
            if x1 > x0 && y1 > y0 {
                rois.push(FrameRoi {
                    x: x0,
                    y: y0,
                    width: x1 - x0,
                    height: y1 - y0,
                });
            }
        }
        merge_overlapping(rois);
    }

    /// The quads of one level window `roi` whose corners lie in its trusted
    /// interior, level pixels, appended to `quads`. Reads level rows
    /// `roi.y..roi.y + roi.height` only.
    fn window_quads(
        &mut self,
        level: FrameRef<'_>,
        roi: FrameRoi,
        full_mask: bool,
        quads: &mut Vec<ArucoQuad>,
    ) -> EidosResult<()> {
        self.window_quads_with_executor(level, roi, full_mask, quads, &eidos_core::InlineExecutor)
    }

    fn window_quads_with_executor(
        &mut self,
        level: FrameRef<'_>,
        roi: FrameRoi,
        full_mask: bool,
        quads: &mut Vec<ArucoQuad>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let level_size = size_of_frame(level);
        let band = self.band();
        let mask = if full_mask {
            &mut self.full_mask_prep
        } else {
            &mut self.mask_prep
        };
        let stage = StageScope::enter("tag.mask");
        mask.apply_runs_roi_with_executor(level, roi, &mut self.runs, exec)?;
        drop(stage);
        let stage = StageScope::enter("tag.quads");
        self.quad_finder
            .apply_runs_into_with_executor(&self.runs, &mut self.roi_quads, exec)?;
        drop(stage);
        let interior = Interior::of(roi, level_size, band);
        for quad in &self.roi_quads.items {
            if !quad.corners.iter().all(|c| interior.contains(c.x, c.y)) {
                continue;
            }
            let mut quad = *quad;
            for corner in &mut quad.corners {
                corner.x += roi.x as i32;
                corner.y += roi.y as i32;
            }
            quads.push(quad);
        }
        Ok(())
    }

    /// [`Self::apply_windows_mask_into`], taking the quads of the windows
    /// `early` already searched (the same windows, at the window offset)
    /// from it instead of searching them again.
    fn apply_windows_mask_with(
        &mut self,
        level: FrameRef<'_>,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        full_mask: bool,
        quads: &mut ArucoQuads,
        early: Option<&WindowSlices>,
    ) -> EidosResult<u64> {
        self.apply_windows_mask_with_executor(
            level,
            windows,
            frame_size,
            full_mask,
            quads,
            early,
            &eidos_core::InlineExecutor,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_windows_mask_with_executor(
        &mut self,
        level: FrameRef<'_>,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        full_mask: bool,
        quads: &mut ArucoQuads,
        early: Option<&WindowSlices>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        let level_size = size_of_frame(level);
        let mut rois = core::mem::take(&mut self.rois);
        self.level_window_rois(level_size, windows, frame_size, &mut rois);
        let early = early.filter(|early| !full_mask && early.rois == rois);
        quads.items.clear();
        let mut pixels = 0u64;
        let mut max_roi_area = 0u64;
        for roi in &rois {
            let area = u64::from(roi.width) * u64::from(roi.height);
            pixels += area;
            max_roi_area = max_roi_area.max(area);
        }
        // Dispatch per-ROI across `roi_workers` only when multiple balanced ROIs
        // exist; if one merged dense-board ROI dominates (>50% of total area),
        // fall through to `window_quads_with_executor` so all cores split that
        // large ROI in parallel instead of running it serially on one core.
        let balanced_multi_roi = rois.len() > 1 && max_roi_area.saturating_mul(2) <= pixels;
        if early.is_none() && exec.worker_count() > 1 && balanced_multi_roi {
            let band = self.band();
            let full_mask_cfg = self.full_mask_cfg;
            let window_mask_cfg = self.window_mask_cfg;
            let quads_cfg = self.quads_cfg;
            let needed = exec.worker_count();
            if self.roi_workers.len() < needed {
                self.roi_workers.resize_with(needed, || {
                    eidos_core::sync::Mutex::new(RoiBandWorker::new(
                        full_mask_cfg,
                        window_mask_cfg,
                        quads_cfg,
                    ))
                });
            }
            for slot in &mut self.roi_workers {
                let worker = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                worker.active = false;
            }
            let workers = &self.roi_workers;
            let rois_slice = rois.as_slice();
            let overflow = eidos_core::sync::Mutex::new(Vec::<(usize, Vec<ArucoQuad>)>::new());
            let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

            exec.run_bands(rois_slice.len(), |band_idx, range| {
                if let Some(slot) = workers.get(band_idx) {
                    let mut worker = match slot.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    worker.out_quads.clear();
                    let mut ok = true;
                    for &roi in &rois_slice[range] {
                        if let Err(err) =
                            worker.process_roi(level, roi, level_size, band, full_mask)
                        {
                            let mut guard = match first_err.lock() {
                                Ok(g) => g,
                                Err(p) => p.into_inner(),
                            };
                            if guard.is_none() {
                                *guard = Some(err);
                            }
                            ok = false;
                            break;
                        }
                    }
                    worker.active = ok;
                } else {
                    let mut worker = RoiBandWorker::new(full_mask_cfg, window_mask_cfg, quads_cfg);
                    let mut ok = true;
                    for &roi in &rois_slice[range] {
                        if let Err(err) =
                            worker.process_roi(level, roi, level_size, band, full_mask)
                        {
                            let mut guard = match first_err.lock() {
                                Ok(g) => g,
                                Err(p) => p.into_inner(),
                            };
                            if guard.is_none() {
                                *guard = Some(err);
                            }
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        let mut guard = match overflow.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        guard.push((band_idx, worker.out_quads));
                    }
                }
            });

            self.rois = rois;
            if let Some(err) = match first_err.into_inner() {
                Ok(e) => e,
                Err(p) => p.into_inner(),
            } {
                return Err(err);
            }
            let mut extra = match overflow.into_inner() {
                Ok(v) => v,
                Err(p) => p.into_inner(),
            };
            if !extra.is_empty() {
                extra.sort_unstable_by_key(|(idx, _)| *idx);
            }
            for slot in &mut self.roi_workers {
                let worker = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                if worker.active {
                    quads.items.extend_from_slice(&worker.out_quads);
                }
            }
            for (_, items) in &extra {
                quads.items.extend_from_slice(items);
            }
            return Ok(pixels);
        }

        let mut result = Ok(());
        for (index, roi) in rois.iter().enumerate() {
            match early.and_then(|early| early.found(index)) {
                Some(found) => quads.items.extend_from_slice(found),
                None => {
                    result = self.window_quads_with_executor(
                        level,
                        *roi,
                        full_mask,
                        &mut quads.items,
                        exec,
                    );
                    if result.is_err() {
                        break;
                    }
                }
            }
        }
        self.rois = rois;
        result.map(|()| pixels)
    }

    /// [`Self::apply_windows_mask_into`] at the window offset (`full_mask`
    /// false) on the complete frame of a sliced frame `slices`: the
    /// windows the frame's tracked pass searched as their rows arrived (on
    /// any search of these settings, [`TrackedTagDetector::begin_frame_with`])
    /// are taken from it when they are these windows, the others searched.
    /// The same quads and return value.
    pub fn apply_windows_sliced_into(
        &mut self,
        level: FrameRef<'_>,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        quads: &mut ArucoQuads,
        slices: &TrackedTagSlices,
    ) -> EidosResult<u64> {
        self.apply_windows_mask_with(
            level,
            windows,
            frame_size,
            false,
            quads,
            Some(&slices.windows),
        )
    }

    /// Searches the windows of `early` that rows `0..level_rows` of `level`
    /// complete and that are not searched yet, at the window offset.
    fn advance_windows(
        &mut self,
        level: FrameRef<'_>,
        level_rows: usize,
        early: &mut WindowSlices,
    ) -> EidosResult<()> {
        for index in 0..early.rois.len() {
            let roi = early.rois[index];
            if early.spans[index].is_some() || (roi.y + roi.height) as usize > level_rows {
                continue;
            }
            let start = early.quads.len();
            self.window_quads(level, roi, false, &mut early.quads)?;
            early.spans[index] = Some((start, early.quads.len()));
        }
        Ok(())
    }

    /// Candidate quads of the whole level into `quads` (level pixels).
    /// Returns the level pixels thresholded.
    pub fn apply_full_into(
        &mut self,
        level: FrameRef<'_>,
        quads: &mut ArucoQuads,
    ) -> EidosResult<u64> {
        self.apply_full_into_with_executor(level, quads, &eidos_core::InlineExecutor)
    }

    /// Configures streaming tile-extrema thresholding for full-frame searches.
    #[inline(never)]
    pub fn set_tile_extrema(&mut self, config: Option<eidos_mask::TileExtremaConfig>) {
        self.tile_extrema = config.map(|c| Box::new(eidos_mask::TileExtremaThreshold::new(c)));
    }

    /// Whether full-frame searches use streaming tile-extrema thresholding.
    #[inline]
    pub fn uses_tile_extrema(&self) -> bool {
        self.tile_extrema.is_some()
    }

    /// Number of foreground runs produced by the most recent full search.
    #[inline]
    pub(crate) fn last_run_count(&self) -> usize {
        self.runs.runs().len()
    }

    /// Whether [`Self::apply_full_box_downscaled_into_with_executor`] can fuse
    /// 2x2 / 4x4 box downscaling with radius-3 adaptive thresholding.
    #[inline]
    pub(crate) fn can_fuse_box_downscale(&self) -> bool {
        self.tile_extrema.is_some() || self.full_mask_prep.radius() == 3
    }

    /// Runs [`Self::apply_full_into_with_executor`] by fusing 2x2 (`shift == 1`)
    /// or 4x4 (`shift == 2`) box downscaling of `src` directly with compact-run
    /// extraction in a single `exec` pass.
    pub(crate) fn apply_full_box_downscaled_into_with_executor(
        &mut self,
        src: FrameRef<'_>,
        shift: u32,
        quads: &mut ArucoQuads,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        self.apply_full_box_downscaled_into_with_box4_executor(src, shift, quads, None, exec)
    }

    /// Runs [`Self::apply_full_into_with_executor`] by fusing 2x2 (`shift == 1`)
    /// or 4x4 (`shift == 2`) box downscaling of `src` directly with compact-run
    /// extraction in a single `exec` pass, optionally also emitting the `2×2`
    /// rounded box-mean plane (`box4`) when `TILE = 2`.
    pub(crate) fn apply_full_box_downscaled_into_with_box4_executor(
        &mut self,
        src: FrameRef<'_>,
        shift: u32,
        quads: &mut ArucoQuads,
        box4_out: Option<&mut Vec<u8>>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        self.rois.clear();
        let stage = StageScope::enter("tag.mask");
        if let Some(tile_extrema) = self.tile_extrema.as_mut() {
            let polarity = if self.full_mask_cfg.invert {
                eidos_mask::ThresholdPolarity::BinaryInv
            } else {
                eidos_mask::ThresholdPolarity::Binary
            };
            tile_extrema.apply_box_downscaled_compact_runs_with_box4_executor(
                src,
                shift,
                false,
                &mut self.runs,
                polarity,
                box4_out,
                exec,
            )?;
        } else {
            self.full_mask_prep
                .apply_box_downscaled_runs_with_executor(src, shift, &mut self.runs, exec)?;
        }
        drop(stage);
        let _stage = StageScope::enter("tag.quads");
        self.quad_finder
            .apply_runs_into_with_executor(&self.runs, quads, exec)?;
        Ok(u64::from(self.runs.width()) * u64::from(self.runs.height()))
    }

    /// Computes merged level ROIs for `windows`; when their combined area
    /// covers at least half of their horizontal row span across the level,
    /// returns `Some((row_start, row_end, roi_count))` so callers can dispatch
    /// a single fused parallel row-range pass instead of a serial
    /// `LazyLevel::build` + per-ROI mask pass.
    pub(crate) fn fused_fallback_row_range(
        &mut self,
        level_size: (u32, u32),
        windows: &[TrackRoi],
        frame_size: (u32, u32),
    ) -> Option<(usize, usize, usize)> {
        let mut rois = core::mem::take(&mut self.rois);
        self.level_window_rois(level_size, windows, frame_size, &mut rois);
        let result = if rois.is_empty() {
            None
        } else {
            let mut min_y = u32::MAX;
            let mut max_y = 0u32;
            let mut total_area = 0u64;
            for roi in &rois {
                min_y = min_y.min(roi.y);
                max_y = max_y.max(roi.y + roi.height);
                total_area += u64::from(roi.width) * u64::from(roi.height);
            }
            let strip_area = u64::from(level_size.0) * u64::from(max_y.saturating_sub(min_y));
            if strip_area > 0 && total_area.saturating_mul(2) >= strip_area {
                Some((min_y as usize, max_y as usize, rois.len()))
            } else {
                None
            }
        };
        self.rois = rois;
        result
    }

    /// Runs fused 2x2 (`shift == 1`), 4x4 (`shift == 2`), or 8x coarse
    /// (`shift == 3`) box downscaling + radius-3 adaptive-mean compact-run
    /// extraction + quad finding over only downscaled rows `row_start..row_end`
    /// across `exec`, dropping border-clipped quads on interior seams and
    /// shifting surviving quads back into full level coordinates.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn apply_box_downscaled_row_range_into_with_executor(
        &mut self,
        src: FrameRef<'_>,
        shift: u32,
        row_start: usize,
        row_end: usize,
        level_height: usize,
        full_mask: bool,
        filter: eidos_aruco::RunComponentFilter<'_>,
        quads: &mut ArucoQuads,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        self.rois.clear();
        let stage = StageScope::enter("tag.mask");
        let mask = if full_mask {
            &mut self.full_mask_prep
        } else {
            &mut self.mask_prep
        };
        mask.apply_coarse_downscaled_runs_row_range_with_executor(
            src,
            shift,
            row_start,
            row_end,
            &mut self.runs,
            exec,
        )?;
        drop(stage);
        let _stage = StageScope::enter("tag.quads");
        let clip_top = row_start > 0;
        let clip_bot = row_end < level_height;
        let filter = eidos_aruco::RunComponentFilter {
            clip_top: filter.clip_top | clip_top,
            clip_bot: filter.clip_bot | clip_bot,
            ..filter
        };
        self.quad_finder
            .apply_runs_filtered_into_with_executor(&self.runs, filter, quads, exec)?;
        let band_h = self.runs.height() as i32;
        let y_off = row_start as i32;
        quads.items.retain_mut(|quad| {
            if clip_top && quad.corners.iter().any(|p| p.y <= 0) {
                return false;
            }
            if clip_bot && quad.corners.iter().any(|p| p.y >= band_h - 1) {
                return false;
            }
            for p in &mut quad.corners {
                p.y += y_off;
            }
            true
        });
        Ok(u64::from(self.runs.width()) * u64::from(self.runs.height()))
    }

    /// Runs [`Self::apply_full_into`] dispatching compact-run adaptive
    /// thresholding through `exec`.
    pub fn apply_full_into_with_executor<'a>(
        &mut self,
        level: impl Into<FrameRef<'a>>,
        quads: &mut ArucoQuads,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        self.apply_full_into_with_box4_executor(level.into(), quads, None, exec)
    }

    pub(crate) fn apply_full_into_with_box4_executor(
        &mut self,
        level: FrameRef<'_>,
        quads: &mut ArucoQuads,
        box4_out: Option<&mut Vec<u8>>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u64> {
        self.rois.clear();
        let stage = StageScope::enter("tag.mask");
        if let Some(tile_extrema) = self.tile_extrema.as_mut() {
            let polarity = if self.full_mask_cfg.invert {
                eidos_mask::ThresholdPolarity::BinaryInv
            } else {
                eidos_mask::ThresholdPolarity::Binary
            };
            tile_extrema.apply_compact_runs_with_box4_executor(
                level,
                &mut self.runs,
                polarity,
                box4_out,
                exec,
            )?;
        } else {
            self.full_mask_prep
                .apply_runs_with_executor(level, &mut self.runs, exec)?;
        }
        drop(stage);
        let _stage = StageScope::enter("tag.quads");
        self.quad_finder
            .apply_runs_into_with_executor(&self.runs, quads, exec)?;
        let (width, height) = size_of_frame(level);
        Ok(u64::from(width) * u64::from(height))
    }

    /// Starts [`Self::apply_full_into`] on a level whose rows arrive top to
    /// bottom; [`Self::advance_full_slices`] searches them as they come.
    pub fn begin_full_slices(
        &mut self,
        level: FrameRef<'_>,
        slices: &mut LevelSlices,
    ) -> EidosResult<()> {
        if self.tile_extrema.is_some() {
            let source =
                eidos_frame::luma_source_ref(level, eidos_frame::LumaPolicy::PreferNative)?;
            let rows = source.rows()?;
            if rows.width() > usize::from(u16::MAX) {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run image width exceeds u16 coordinates",
                });
            }
            slices.quads_at_end = true;
            return Ok(());
        }
        self.full_mask_prep
            .begin_runs_slices(level, &mut slices.runs, &mut slices.mask)?;
        self.quad_finder.begin_runs_slices(&mut slices.quads);
        slices.quads_at_end = false;
        Ok(())
    }

    /// Thresholds the level rows that rows `0..rows_ready` of `level`
    /// complete and leaves the quads for [`Self::finish_full_slices`], which
    /// then finds them whole.
    pub(crate) fn advance_full_mask(
        &mut self,
        level: FrameRef<'_>,
        rows_ready: usize,
        slices: &mut LevelSlices,
    ) -> EidosResult<()> {
        if self.tile_extrema.is_some() {
            slices.quads_at_end = true;
            return Ok(());
        }
        slices.quads_at_end = true;
        self.full_mask_prep.advance_runs_slices(
            level,
            rows_ready,
            &mut slices.runs,
            &mut slices.mask,
        )?;
        Ok(())
    }

    /// Thresholds and joins the level rows that rows `0..rows_ready` of
    /// `level` complete, and traces the components they close.
    pub fn advance_full_slices(
        &mut self,
        level: FrameRef<'_>,
        rows_ready: usize,
        slices: &mut LevelSlices,
    ) -> EidosResult<()> {
        if self.tile_extrema.is_some() {
            slices.quads_at_end = true;
            return Ok(());
        }
        let done = self.full_mask_prep.advance_runs_slices(
            level,
            rows_ready,
            &mut slices.runs,
            &mut slices.mask,
        )?;
        self.quad_finder
            .advance_runs_slices(&slices.runs, done, &mut slices.quads)
    }

    /// Finishes the sliced search on the complete `level`: `quads` gets the
    /// quads [`Self::apply_full_into`] gives, in the same order. Returns
    /// the level pixels thresholded.
    pub fn finish_full_slices(
        &mut self,
        level: FrameRef<'_>,
        slices: &mut LevelSlices,
        quads: &mut ArucoQuads,
    ) -> EidosResult<u64> {
        if self.tile_extrema.is_some() {
            return self.apply_full_into(level, quads);
        }
        self.rois.clear();
        let (width, height) = size_of_frame(level);
        if slices.quads_at_end {
            self.advance_full_mask(level, height as usize, slices)?;
            self.quad_finder.apply_runs_into(&slices.runs, quads)?;
        } else {
            self.advance_full_slices(level, height as usize, slices)?;
            self.quad_finder
                .finish_runs_slices(&slices.runs, &mut slices.quads, quads)?;
        }
        Ok(u64::from(width) * u64::from(height))
    }

    /// Candidate quads of `windows` (full-frame pixels of a `frame_size`
    /// frame) into `quads`, level pixels, window by window. Returns the
    /// level pixels thresholded.
    pub fn apply_windows_into(
        &mut self,
        level: FrameRef<'_>,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        quads: &mut ArucoQuads,
    ) -> EidosResult<u64> {
        let level_size = size_of_frame(level);
        let band = self.band();
        let scale_x = level_size.0 as f32 / frame_size.0.max(1) as f32;
        let scale_y = level_size.1 as f32 / frame_size.1.max(1) as f32;
        self.rois.clear();
        for roi in windows {
            let x0 = ((roi.x0 * scale_x).floor() as u32).saturating_sub(band);
            let y0 = ((roi.y0 * scale_y).floor() as u32).saturating_sub(band);
            let x1 = ((roi.x1 * scale_x).ceil() as u32)
                .saturating_add(band)
                .min(level_size.0);
            let y1 = ((roi.y1 * scale_y).ceil() as u32)
                .saturating_add(band)
                .min(level_size.1);
            if x1 > x0 && y1 > y0 {
                self.rois.push(FrameRoi {
                    x: x0,
                    y: y0,
                    width: x1 - x0,
                    height: y1 - y0,
                });
            }
        }
        merge_overlapping(&mut self.rois);
        quads.items.clear();
        let mut pixels = 0u64;
        for roi in &self.rois {
            pixels += u64::from(roi.width) * u64::from(roi.height);
            self.mask_prep
                .apply_runs_roi_into(level, *roi, &mut self.runs)?;
            self.quad_finder
                .apply_runs_into(&self.runs, &mut self.roi_quads)?;
            let interior = Interior::of(*roi, level_size, band);
            for quad in &self.roi_quads.items {
                if !quad.corners.iter().all(|c| interior.contains(c.x, c.y)) {
                    continue;
                }
                let mut quad = *quad;
                for corner in &mut quad.corners {
                    corner.x += roi.x as i32;
                    corner.y += roi.y as i32;
                }
                quads.items.push(quad);
            }
        }
        Ok(pixels)
    }
}

#[derive(Clone, Copy)]
struct FusedDiscoveryPlan {
    run_shift: u32,
    run_size: (u32, u32),
    row_start: usize,
    row_end: usize,
    coarse_min_side_sq: f32,
    min_side_override: u32,
}

/// Computes the fused downscale + row-range parameters for discovery slice
/// `slice_idx` of `slices`.
///
/// When `base_shift == 2` (`coarse_shift == 3`) and `slices >= 6` on high-res
/// frames (`>= 768×640`, where `shift == 4` yields at least `48×40`):
/// - `slice 0` runs an ultra-light whole-frame `shift == 4` sweep (e.g. `80×45`
///   = `3,600` px on 720p, reading 1-in-16 rows with 1 aligned `lw` per 32 B)
///   with `min_side_override = 8` (`>= 128 px`) to catch giant close-up tags
///   anywhere in the frame — including tags straddling interior seams —
///   on the very first frame without spiking latency.
/// - When `slices >= 10`, `slices 1..=3` split the `shift == 3` sweep (`160×90`
///   on 720p, `160×120` on 960p) into three equal-height overlapping bands
///   (`42×160` on 720p, `52×160` on 960p; `18` coarse rows = `144 px` overlap
///   across both seams) with `min_side_override = 8` (`>= 64 px`, exact match
///   for `coarse_min_side_sq = 64²`), cutting `shift == 3` rows, external-RAM
///   bandwidth, and room clutter per slice so `s1..3` stays at or below fine
///   strips `4..slices`.
/// - When `slices` is `6..=9`, `slices 1..=2` split `shift == 3` into two
///   overlapping halves (`overlap = 9` coarse rows each side = `144 px` midline
///   overlap) with `min_side_override = 8`.
///
/// When `slices` is `4..=5` at `coarse_shift == 3`, splits `shift == 3` into
/// two overlapping halves (`slices 0..=1`) plus `slices - 2` fine strips.
fn compute_fused_discovery_slice_plan(
    slice_idx: u8,
    slices: u8,
    base_shift: u32,
    frame_size: (u32, u32),
    level_size: (u32, u32),
) -> Option<FusedDiscoveryPlan> {
    let coarse_shift = base_shift.saturating_add(1).min(3);
    let coarse_size = (frame_size.0 >> coarse_shift, frame_size.1 >> coarse_shift);
    let use_coarse = coarse_shift > base_shift && coarse_size.0 >= 48 && coarse_size.1 >= 48;
    let giant_size = (frame_size.0 >> 4, frame_size.1 >> 4);
    let use_giant_and_split_coarse =
        use_coarse && coarse_shift == 3 && slices >= 6 && giant_size.0 >= 48 && giant_size.1 >= 40;
    let use_split_coarse_only =
        !use_giant_and_split_coarse && use_coarse && coarse_shift == 3 && slices >= 4;

    // Overlap constants in `shift == 3` coarse rows (1 coarse row = 8 full-res px):
    // - When `shift == 4` slice 0 covers all `>= 128 px` giant tags whole-frame,
    //   18 coarse rows (`144 px`) of seam overlap guarantees zero dead zone for
    //   every `64..144 px` tag across any seam.
    // - Without a `shift == 4` slice (`slices` 4..=5), keep `11` rows each side
    //   (`176 px` midline overlap).
    const COARSE_THIRD_SEAM_OVERLAP: usize = 18;
    const COARSE_GIANT_HALF_OVERLAP: usize = 9;
    const COARSE_HALF_OVERLAP: usize = 11;
    let coarse_h = coarse_size.1 as usize;
    let half_h = coarse_h / 2;

    if use_giant_and_split_coarse && slices >= 10 {
        let band_h = coarse_h
            .saturating_add(2 * COARSE_THIRD_SEAM_OVERLAP)
            .div_ceil(3)
            .min(coarse_h);
        let mid_start = coarse_h.saturating_sub(band_h) / 2;
        return match slice_idx {
            0 => Some(FusedDiscoveryPlan {
                run_shift: 4,
                run_size: giant_size,
                row_start: 0,
                row_end: giant_size.1 as usize,
                coarse_min_side_sq: 128.0f32 * 128.0f32,
                min_side_override: 8,
            }),
            1 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: 0,
                row_end: band_h,
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            2 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: mid_start,
                row_end: (mid_start + band_h).min(coarse_h),
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            3 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: coarse_h.saturating_sub(band_h),
                row_end: coarse_h,
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            _ => {
                let (y0_px, y1_px) =
                    discovery_strip_y_range(slice_idx - 4, slices - 4, frame_size.1);
                if y1_px <= y0_px {
                    return None;
                }
                let scale = 1u32 << base_shift;
                let level_h = level_size.1 as usize;
                let r_start = (y0_px >> base_shift) as usize;
                let r_end = (y1_px.div_ceil(scale) as usize).min(level_h);
                Some(FusedDiscoveryPlan {
                    run_shift: base_shift,
                    run_size: level_size,
                    row_start: r_start,
                    row_end: r_end,
                    coarse_min_side_sq: 0.0,
                    min_side_override: 0,
                })
            }
        };
    }

    if use_giant_and_split_coarse {
        return match slice_idx {
            0 => Some(FusedDiscoveryPlan {
                run_shift: 4,
                run_size: giant_size,
                row_start: 0,
                row_end: giant_size.1 as usize,
                coarse_min_side_sq: 128.0f32 * 128.0f32,
                min_side_override: 8,
            }),
            1 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: 0,
                row_end: (half_h + COARSE_GIANT_HALF_OVERLAP).min(coarse_h),
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            2 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: half_h.saturating_sub(COARSE_GIANT_HALF_OVERLAP),
                row_end: coarse_h,
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            _ => {
                let (y0_px, y1_px) =
                    discovery_strip_y_range(slice_idx - 3, slices - 3, frame_size.1);
                if y1_px <= y0_px {
                    return None;
                }
                let scale = 1u32 << base_shift;
                let level_h = level_size.1 as usize;
                let r_start = (y0_px >> base_shift) as usize;
                let r_end = (y1_px.div_ceil(scale) as usize).min(level_h);
                Some(FusedDiscoveryPlan {
                    run_shift: base_shift,
                    run_size: level_size,
                    row_start: r_start,
                    row_end: r_end,
                    coarse_min_side_sq: 0.0,
                    min_side_override: 0,
                })
            }
        };
    }

    if use_split_coarse_only {
        return match slice_idx {
            0 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: 0,
                row_end: (half_h + COARSE_HALF_OVERLAP).min(coarse_h),
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            1 => Some(FusedDiscoveryPlan {
                run_shift: 3,
                run_size: coarse_size,
                row_start: half_h.saturating_sub(COARSE_HALF_OVERLAP),
                row_end: coarse_h,
                coarse_min_side_sq: 64.0f32 * 64.0f32,
                min_side_override: 8,
            }),
            _ => {
                let (y0_px, y1_px) =
                    discovery_strip_y_range(slice_idx - 2, slices - 2, frame_size.1);
                if y1_px <= y0_px {
                    return None;
                }
                let scale = 1u32 << base_shift;
                let level_h = level_size.1 as usize;
                let r_start = (y0_px >> base_shift) as usize;
                let r_end = (y1_px.div_ceil(scale) as usize).min(level_h);
                Some(FusedDiscoveryPlan {
                    run_shift: base_shift,
                    run_size: level_size,
                    row_start: r_start,
                    row_end: r_end,
                    coarse_min_side_sq: 0.0,
                    min_side_override: 0,
                })
            }
        };
    }

    let is_coarse_sweep = slice_idx == 0 && use_coarse;
    let (run_shift, run_size, row_start, row_end) = if is_coarse_sweep {
        (coarse_shift, coarse_size, 0usize, coarse_size.1 as usize)
    } else {
        let (y0_px, y1_px) = if use_coarse {
            discovery_strip_y_range(slice_idx - 1, slices - 1, frame_size.1)
        } else {
            discovery_slice_y_range(slice_idx, slices, frame_size.1)
        };
        if y1_px <= y0_px {
            return None;
        }
        let scale = 1u32 << base_shift;
        let level_h = level_size.1 as usize;
        let r_start = (y0_px >> base_shift) as usize;
        let r_end = (y1_px.div_ceil(scale) as usize).min(level_h);
        (base_shift, level_size, r_start, r_end)
    };
    let (coarse_min_side_sq, min_side_override) = if is_coarse_sweep && run_shift >= 3 {
        (64.0f32 * 64.0f32, 8u32)
    } else {
        (0.0f32, 0u32)
    };
    Some(FusedDiscoveryPlan {
        run_shift,
        run_size,
        row_start,
        row_end,
        coarse_min_side_sq,
        min_side_override,
    })
}

/// Projects already-tracked detections into a downscaled row-band's local
/// `[lx0, by0, lx1, by1]` skip boxes so Suzuki-Abe / Douglas-Peucker skips
/// their borders and interior bit cells before painting or walking contours.
fn project_skip_boxes(
    known: &[RefinedQuad],
    shift: u32,
    row_start: usize,
    row_end: usize,
    level_w: usize,
    out: &mut [[u16; 4]],
) -> usize {
    project_skip_boxes_iter(
        known.iter().map(|q| &q.corners),
        shift,
        row_start,
        row_end,
        level_w,
        out,
    )
}

fn project_skip_boxes_iter<'a>(
    quads: impl Iterator<Item = &'a [PointF; 4]>,
    shift: u32,
    row_start: usize,
    row_end: usize,
    level_w: usize,
    out: &mut [[u16; 4]],
) -> usize {
    let band_h = row_end.saturating_sub(row_start);
    if band_h == 0 || level_w == 0 || out.is_empty() {
        return 0;
    }
    let max_x_i = (level_w - 1) as i32;
    let max_y_i = (band_h - 1) as i32;
    let r_start_i = row_start as i32;
    let r_end_i = row_end as i32;
    let mut n = 0usize;
    for corners in quads {
        if n >= out.len() {
            break;
        }
        let (mut min_x, mut max_x) = (corners[0].x, corners[0].x);
        let (mut min_y, mut max_y) = (corners[0].y, corners[0].y);
        for p in &corners[1..] {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        let ly0 = ((min_y as i32) >> shift) - 2;
        let ly1 = ((max_y as i32) >> shift) + 2;
        if ly1 < r_start_i || ly0 >= r_end_i {
            continue;
        }
        let lx0 = (((min_x as i32) >> shift) - 2).clamp(0, max_x_i) as u16;
        let lx1 = (((max_x as i32) >> shift) + 2).clamp(0, max_x_i) as u16;
        let by0 = (ly0 - r_start_i).clamp(0, max_y_i) as u16;
        let by1 = (ly1 - r_start_i).clamp(0, max_y_i) as u16;
        out[n] = [lx0, by0, lx1, by1];
        n += 1;
    }
    n
}

/// Thin overlapping horizontal discovery strip `[y0, y1)` in full-frame pixels
/// for fine strip `strip_idx` of `strip_count` (used for slices `1..slices`
/// when slice `0` performs the whole-frame coarse sweep at `shift + 1`).
///
/// Tightens `half_pad` to `clamp(height / (3 * strip_count), 36, 40)` (capped
/// at `height / 4`) so fine strips cover small/distant tags straddling interior
/// seams while avoiding redundant over-reading, leaving large/close tags
/// (`>= ~72 px`) to the unsliced coarse sweep on slice `0`.
#[inline]
fn discovery_strip_y_range(strip_idx: u8, strip_count: u8, height: u32) -> (u32, u32) {
    if strip_count <= 1 {
        return (0, height);
    }
    let count_u32 = u32::from(strip_count);
    let idx = u32::from(strip_idx) % count_u32;
    let base_h = height.div_ceil(count_u32);
    let half_pad = (height / (3 * count_u32)).clamp(36, 40).min(height / 4);
    let base_y0 = idx.saturating_mul(base_h).min(height);
    let base_y1 = base_y0.saturating_add(base_h).min(height);
    let y0 = base_y0.saturating_sub(half_pad);
    let y1 = base_y1.saturating_add(half_pad).min(height);
    (y0, y1)
}

/// Overlapping horizontal discovery strip `[y0, y1)` in full-frame pixels for
/// `slice_idx` of `slices` (`slices >= 2`), padded by at least `64 px` on each
/// interior seam (`>= 128 px` total overlap) so tags straddling a slice
/// boundary remain completely unclipped in at least one slice (non-fused fallback).
#[inline]
fn discovery_slice_y_range(slice_idx: u8, slices: u8, height: u32) -> (u32, u32) {
    let slices_u32 = u32::from(slices.max(2));
    let idx = u32::from(slice_idx) % slices_u32;
    let base_h = height.div_ceil(slices_u32);
    let half_pad = (height / (3 * slices_u32)).max(64).min(height / 4);
    let base_y0 = idx.saturating_mul(base_h).min(height);
    let base_y1 = base_y0.saturating_add(base_h).min(height);
    let y0 = base_y0.saturating_sub(half_pad);
    let y1 = base_y1.saturating_add(half_pad).min(height);
    (y0, y1)
}

/// Sum of squared edge lengths (`sqrt`-free pure `f32`).
#[inline]
fn quad_edge_sq_sum(corners: &[PointF; 4]) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) & 3];
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        sum += dx * dx + dy * dy;
    }
    sum
}

/// Rotation-invariant squared mean side length (`sqrt`-free pure `f32`).
#[inline]
fn quad_mean_edge_sq(corners: &[PointF; 4]) -> f32 {
    0.25 * quad_edge_sq_sum(corners)
}

#[inline(never)]
fn cmp_quad_edge_sq_desc(a: &RefinedQuad, b: &RefinedQuad) -> core::cmp::Ordering {
    quad_edge_sq_sum(&b.corners).total_cmp(&quad_edge_sq_sum(&a.corners))
}

/// Keeps the `cap` largest quads by squared side length without allocating.
/// Uses a single shared comparator function so `select_nth_unstable_by` is
/// instantiated once and stays compact on small-flash MCUs.
#[inline(never)]
fn cap_largest_quads(quads: &mut Vec<RefinedQuad>, cap: usize) {
    if cap > 0 && quads.len() > cap {
        quads.select_nth_unstable_by(
            cap,
            cmp_quad_edge_sq_desc as fn(&RefinedQuad, &RefinedQuad) -> core::cmp::Ordering,
        );
        quads.truncate(cap);
    }
}

/// Pure-`f32` `sqrt`-free check whether a candidate discovery quad either
/// repeats an already-detected tag's outer border or sits inside its body.
#[inline]
fn quad_overlaps_known_detection(known: &[RefinedQuad], corners: &[PointF; 4]) -> bool {
    let (cx, cy) = quad_centre(corners);
    let cand_side_sq = quad_mean_edge_sq(corners);
    for k in known {
        let (kx, ky) = quad_centre(&k.corners);
        let k_side_sq = quad_mean_edge_sq(&k.corners);
        let dx = cx - kx;
        let dy = cy - ky;
        // Center within `0.5 * known_side` and candidate side <= `1.25 * known_side`.
        if dx * dx + dy * dy < 0.25 * k_side_sq && cand_side_sq <= 1.5625 * k_side_sq {
            return true;
        }
    }
    false
}

fn quad_overlaps_relock_candidates(cands: &[RelockCandidate], corners: &[PointF; 4]) -> bool {
    let (cx, cy) = quad_centre(corners);
    let cand_side_sq = quad_mean_edge_sq(corners);
    for k in cands {
        let (kx, ky) = quad_centre(&k.corners);
        let k_side_sq = quad_mean_edge_sq(&k.corners);
        let dx = cx - kx;
        let dy = cy - ky;
        if dx * dx + dy * dy < 0.25 * k_side_sq && cand_side_sq <= 1.5625 * k_side_sq {
            return true;
        }
    }
    false
}

/// Whether a quad with `corners` repeats one of `known`: its centre within
/// half its side of a known quad's centre, the same physical quad found
/// twice (by two windows, or by a window and a full search).
pub fn repeats_quad(known: &[RefinedQuad], corners: &[PointF; 4]) -> bool {
    let (x, y) = quad_centre(corners);
    let half_side = 0.5 * quad_side(corners);
    let half_side_sq = half_side * half_side;
    known.iter().any(|k| {
        let (kx, ky) = quad_centre(&k.corners);
        let dx = kx - x;
        let dy = ky - y;
        dx * dx + dy * dy < half_side_sq
    })
}

/// Returns `true` if a coarse-pass quad repeats or overlaps an already-decoded
/// `known` quad (either by 4-corner proximity via [`covers_known`], or by its
/// centroid falling inside a known quad's bounding box at comparable scale).
/// Concentric/nested markers at different scales (`< 0.45×` or `> 2.2×`) are
/// still allowed through.
fn coarse_overlaps_known(known: &[RefinedQuad], corners: &[PointF; 4]) -> bool {
    if known.is_empty() {
        return false;
    }
    if covers_known(known, corners) {
        return true;
    }
    let cx = 0.25 * (corners[0].x + corners[1].x + corners[2].x + corners[3].x);
    let cy = 0.25 * (corners[0].y + corners[1].y + corners[2].y + corners[3].y);
    let side = quad_side(corners);
    known.iter().any(|k| {
        let mut x0 = f32::MAX;
        let mut y0 = f32::MAX;
        let mut x1 = f32::MIN;
        let mut y1 = f32::MIN;
        for p in &k.corners {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        if cx < x0 || cx > x1 || cy < y0 || cy > y1 {
            return false;
        }
        let k_side = quad_side(&k.corners);
        side >= 0.45 * k_side && side <= 2.2 * k_side
    })
}

/// Whether a quad with `corners` is one of the `known` quads again: each
/// corner, in some rotation of the order, within a quarter of the smaller
/// of the two sides of the known quad's corner. A larger quad around a
/// known one, or a smaller one inside it, is not.
fn covers_known(known: &[RefinedQuad], corners: &[PointF; 4]) -> bool {
    let side = quad_side(corners);
    let upper_reach = 0.25 * side;
    let upper_reach2 = upper_reach * upper_reach;
    known.iter().any(|k| {
        // Since `reach = 0.25 * min(side, k_side) <= 0.25 * side`, any
        // matching rotation must first pass `upper_reach2`; checking that
        // first avoids 4 `sqrt` calls in `quad_side(&k.corners)` for every
        // non-overlapping known quad.
        let near = (0..4).any(|r| {
            (0..4).all(|c| {
                let (a, b) = (corners[c], k.corners[(c + r) & 3]);
                let dx = a.x - b.x;
                let dy = a.y - b.y;
                dx * dx + dy * dy < upper_reach2
            })
        });
        if !near {
            return false;
        }
        let reach = 0.25 * side.min(quad_side(&k.corners));
        let reach2 = reach * reach;
        (0..4).any(|r| {
            (0..4).all(|c| {
                let (a, b) = (corners[c], k.corners[(c + r) & 3]);
                let dx = a.x - b.x;
                let dy = a.y - b.y;
                dx * dx + dy * dy < reach2
            })
        })
    })
}

/// Appends to `full` the quads of `extra` that do not repeat one of
/// `full`'s quads ([`repeats_quad`]), in order; returns how many. Both are
/// sub-pixel quads in the same pixels. No allocation once `full` has room.
pub fn union_subpixel(full: &mut RefinedCorners, extra: &RefinedCorners) -> usize {
    let known = full.items.len();
    let mut added = 0;
    for quad in &extra.items {
        if !repeats_quad(&full.items[..known], &quad.corners) {
            full.items.push(*quad);
            added += 1;
        }
    }
    added
}

fn quad_centre(corners: &[PointF; 4]) -> (f32, f32) {
    (
        corners.iter().map(|p| p.x).sum::<f32>() * 0.25,
        corners.iter().map(|p| p.y).sum::<f32>() * 0.25,
    )
}

fn quad_side(corners: &[PointF; 4]) -> f32 {
    (0..4)
        .map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
        })
        .sum::<f32>()
        * 0.25
}

/// `(id, refined corners)` of the kept detections.
fn detection_pairs(
    out: &TrackedTagOutput,
) -> impl Iterator<Item = (u32, [PointF; 4])> + Clone + '_ {
    tracked_pairs(&out.validated.kept.items, &out.refined.items)
}

/// `(id, refined corners)` of kept detections and their refined corners
/// (parallel): what [`TagTracker`] matches.
pub fn tracked_pairs<'a>(
    kept: &'a [ArucoDetection2d],
    refined: &'a [RefinedQuad],
) -> impl Iterator<Item = (u32, [PointF; 4])> + Clone + 'a {
    kept.iter()
        .zip(refined)
        .map(|(detection, refined)| (detection.id, refined.corners))
}

fn size_of_frame(frame: FrameRef<'_>) -> (u32, u32) {
    let resolution = frame.format().resolution;
    (resolution.width.get(), resolution.height.get())
}

/// The settings of [`TrackWindowSearch::apply_windows_mask_into`] a GPU
/// route takes ([`TrackWindowSearch::window_route`]).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackWindowRoute {
    pub mask: ArucoMaskPrepConfig,
    pub quads: eidos_contour::RunQuadRoute,
    pub band: u32,
}

/// The level a frame's passes read: given whole by the caller, or built on
/// demand from the frame ([`TrackedTagDetector::apply_frame_into`]).
enum LevelInput<'a> {
    Given(FrameRef<'a>),
    Lazy {
        frame: FrameRef<'a>,
        lazy: &'a mut LazyLevel,
    },
}

impl LevelInput<'_> {
    /// The level, as built so far (for its size, or for a pass that reads
    /// only the frame).
    fn level(&self) -> FrameRef<'_> {
        match self {
            Self::Given(level) => *level,
            Self::Lazy { lazy, .. } => lazy.level(),
        }
    }

    fn whole_with_executor(
        &mut self,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<FrameRef<'_>> {
        match self {
            Self::Given(level) => Ok(*level),
            Self::Lazy { frame, lazy } => {
                let none_built = !lazy.dirty;
                if (none_built
                    || (exec.worker_count() > 1 && lazy.built.iter().any(|&bits| bits != u64::MAX)))
                    && let Some(level_mut) = lazy.level.as_mut()
                {
                    let _stage = StageScope::enter("tag.level");
                    if lazy.shift == 2 {
                        box4_downscale_luma_into_with_executor(*frame, level_mut, exec)?;
                    } else {
                        box_downscale_luma_into_with_executor(*frame, level_mut, exec)?;
                    }
                    lazy.built.fill(u64::MAX);
                    lazy.dirty = true;
                    return Ok(lazy.level());
                }
                let (width, height) = size_of_frame(lazy.level());
                lazy.build(
                    *frame,
                    FrameRoi {
                        x: 0,
                        y: 0,
                        width,
                        height,
                    },
                )?;
                Ok(lazy.level())
            }
        }
    }

    /// The level with the windows `search` thresholds for `windows`
    /// (full-frame pixels of a `frame_size` frame) built.
    fn windows(
        &mut self,
        search: &TrackWindowSearch,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
    ) -> EidosResult<FrameRef<'_>> {
        match self {
            Self::Given(level) => Ok(*level),
            Self::Lazy { frame, lazy } => {
                let mut rois = core::mem::take(&mut lazy.rois);
                search.level_window_rois(
                    size_of_frame(lazy.level()),
                    windows,
                    frame_size,
                    &mut rois,
                );
                let result = rois.iter().try_for_each(|roi| lazy.build(*frame, *roi));
                lazy.rois = rois;
                result.map(|()| lazy.level())
            }
        }
    }
}

/// A half-size (shift 1) or quarter-size (shift 2) box level built region by
/// region from its frame: per level row, a bit per column tile already built
/// this frame.
struct LazyLevel {
    level: Option<FrameLease>,
    /// Power-of-two downscale shift (`1` = 2×, `2` = 4×).
    shift: u8,
    /// Per level row, the tiles built (bit `t`: columns `t * tile` to
    /// `(t + 1) * tile`).
    built: Vec<u64>,
    /// Whether any tile bit in `built` has been set on the current frame.
    /// Avoids a per-frame `memset` over `built` on direct-relock + fused
    /// discovery frames that never touch the lazy level buffer.
    dirty: bool,
    /// Tile width in level columns: at most 64 tiles a row.
    tile: usize,
    rois: Vec<FrameRoi>,
}

impl Default for LazyLevel {
    fn default() -> Self {
        Self {
            level: None,
            shift: 1,
            built: Vec::new(),
            dirty: false,
            tile: 16,
            rois: Vec::new(),
        }
    }
}

impl LazyLevel {
    fn level(&self) -> FrameRef<'_> {
        self.level
            .as_ref()
            .expect("the lazy level is begun before it is read")
            .into()
    }

    #[cold]
    #[inline(never)]
    fn allocate_level(
        &mut self,
        frame: FrameRef<'_>,
        shift: u8,
        target_size: (u32, u32),
    ) -> EidosResult<()> {
        self.level = None;
        let err_reason = if shift == 2 {
            "quarter level could not be built from the frame"
        } else {
            "half level could not be built from the frame"
        };
        if !is_box_downscale_luma_source(frame) {
            return Err(EidosError::InvalidFrameDescriptor { reason: err_reason });
        }
        let src_fmt = frame.format();
        let dst_res = eidos_core::Resolution::new(target_size.0, target_size.1)
            .ok_or(EidosError::InvalidFrameDescriptor { reason: err_reason })?;
        let dst_fmt = eidos_core::MediaFormat::new(
            eidos_core::FourCc::GREY,
            dst_res,
            src_fmt.color,
            src_fmt.range,
        );
        #[allow(unused_mut)]
        let mut built_level =
            eidos_core::allocate_host_frame(dst_fmt, frame.timestamp_ns(), Some(4), Some(16))?;
        #[cfg(debug_assertions)]
        if let Some(mut planes) = built_level.write()
            && let Some(plane) = planes.plane(0)
        {
            plane.data.fill(0xa5);
        }
        self.level = Some(built_level);
        Ok(())
    }

    /// Starts a frame: the buffer of the last frame is reused when the
    /// sizes and shift match (and nothing of it counts as built); otherwise a
    /// new level is allocated lazily.
    fn begin_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        shift: u8,
        _exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let shift = shift.clamp(1, 2);
        let (width, height) = size_of_frame(frame);
        let target_size = (width >> shift, height >> shift);
        let reuse = self.shift == shift
            && self
                .level
                .as_ref()
                .is_some_and(|level| size_of_frame(level.into()) == target_size);
        self.shift = shift;
        if reuse {
            // Debug builds poison the pixels nothing has built yet, so a
            // pass reading one shows in the tests.
            #[cfg(debug_assertions)]
            if let Some(level) = self.level.as_mut()
                && let Some(mut planes) = level.write()
                && let Some(plane) = planes.plane(0)
            {
                plane.data.fill(0xa5);
            }
        } else {
            self.allocate_level(frame, shift, target_size)?;
        }
        let (level_width, level_height) = size_of_frame(self.level());
        let min_tile = if shift == 2 { 8 } else { 16 };
        self.tile = (level_width as usize)
            .div_ceil(64)
            .next_multiple_of(min_tile)
            .max(min_tile);
        let level_height = level_height as usize;
        if self.built.len() != level_height {
            self.built.clear();
            self.built.resize(level_height, 0);
            self.dirty = false;
        } else if self.dirty {
            self.built.fill(0);
            self.dirty = false;
        }
        Ok(())
    }

    /// Builds the tiles of `roi` not built yet this frame.
    fn build(&mut self, frame: FrameRef<'_>, roi: FrameRoi) -> EidosResult<()> {
        if roi.width == 0 || roi.height == 0 {
            return Ok(());
        }
        let shift = self.shift;
        let tile = self.tile;
        let (first, last) = (
            roi.x as usize / tile,
            (roi.x + roi.width - 1) as usize / tile,
        );
        let need = tile_span(first, last + 1 - first);
        let rows = roi.y as usize..(roi.y + roi.height) as usize;
        if self.built[rows.clone()]
            .iter()
            .all(|&built| need & !built == 0)
        {
            return Ok(());
        }
        let _stage = StageScope::enter("tag.level");
        let direct_fmt = DirectLumaFormat::from_frame(frame);
        let bpp = direct_fmt.map_or(1, DirectLumaFormat::bytes_per_pixel);
        let fmt = direct_fmt.unwrap_or(DirectLumaFormat::Plane1Bpp);
        let source = if direct_fmt.is_some() {
            frame.visible_rows(0)
        } else {
            frame.luma_rows()
        }
        .map_err(|_| EidosError::InvalidFrameDescriptor {
            reason: "tracked detector frame has no direct-luma rows",
        })?;
        let Some(level) = self.level.as_mut() else {
            return Ok(());
        };
        let width = size_of_frame(level.frame_ref()).0 as usize;
        let mut planes = level.write().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "lazy level buffer is not writable",
        })?;
        let plane = planes.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "lazy level plane missing",
        })?;
        let stride = plane.stride;
        let data = plane.data;
        for y in rows {
            let mut missing = need & !self.built[y];
            if missing == 0 {
                continue;
            }
            self.built[y] |= need;
            self.dirty = true;
            if shift == 2 {
                // Use 1-in-4 row reads (`4*y + 2`) for packed 2-bpp formats
                // (UYVY/YUYV/RGB565 = 4x less external-RAM bandwidth) and
                // aligned 2-in-4 rows (`4*y + 2`, `4*y + 3`) for 1-bpp
                // Bayer8/GREY (2x less bandwidth, exact R+2G+B), matching
                // the fused coarse discovery/fallback downscaler.
                let (Some(r2), Some(r3)) = (
                    source.row(4 * y + 2),
                    if fmt == DirectLumaFormat::Bayer8 {
                        source.row(4 * y + 3)
                    } else {
                        source.row(4 * y + 2)
                    },
                ) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "tracked detector frame rows missing",
                    });
                };
                while missing != 0 {
                    let start = missing.trailing_zeros() as usize;
                    let count = (missing >> start).trailing_ones() as usize;
                    missing &= !tile_span(start, count);
                    let x0 = start * tile;
                    let x1 = ((start + count) * tile).min(width);
                    let off = 4 * x0 * bpp;
                    box4_coarse_row_direct(
                        fmt,
                        &r2.data()[off..],
                        &r3.data()[off..],
                        &mut data[y * stride + x0..y * stride + x1],
                        x1 - x0,
                    );
                }
            } else {
                let (Some(top), Some(bottom)) = (source.row(2 * y), source.row(2 * y + 1)) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "tracked detector frame rows missing",
                    });
                };
                while missing != 0 {
                    let start = missing.trailing_zeros() as usize;
                    let count = (missing >> start).trailing_ones() as usize;
                    missing &= !tile_span(start, count);
                    let x0 = start * tile;
                    let x1 = ((start + count) * tile).min(width);
                    let off = 2 * x0 * bpp;
                    box2_row_direct(
                        fmt,
                        &top.data()[off..],
                        &bottom.data()[off..],
                        &mut data[y * stride + x0..y * stride + x1],
                        x1 - x0,
                    );
                }
            }
        }
        Ok(())
    }
}

/// Bits `start..start + count` of a tile mask.
fn tile_span(start: usize, count: usize) -> u64 {
    let ones = if count >= 64 {
        u64::MAX
    } else {
        (1u64 << count) - 1
    };
    ones << start
}

/// The trusted interior of a window, window pixels: `band` in from every
/// edge that is not a level edge.
struct Interior {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl Interior {
    fn of(roi: FrameRoi, level: (u32, u32), band: u32) -> Self {
        let band = band as i32;
        let (w, h) = (roi.width as i32, roi.height as i32);
        Self {
            x0: if roi.x > 0 { band } else { 0 },
            y0: if roi.y > 0 { band } else { 0 },
            x1: if roi.x + roi.width < level.0 {
                w - band
            } else {
                w
            },
            y1: if roi.y + roi.height < level.1 {
                h - band
            } else {
                h
            },
        }
    }

    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}

/// Merges overlapping windows into their bounding box until none overlap.
/// In place, no allocation, `O(N^2)` worst case per pass without per-merge
/// restarts from index `0`.
fn merge_overlapping(rois: &mut Vec<FrameRoi>) {
    let overlap = |a: &FrameRoi, b: &FrameRoi| {
        a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
    };
    let mut changed = true;
    while changed {
        changed = false;
        let mut i = 0usize;
        while i < rois.len() {
            let mut merged_i = false;
            let mut j = i + 1;
            while j < rois.len() {
                if overlap(&rois[i], &rois[j]) {
                    let (a, b) = (rois[i], rois[j]);
                    let x0 = a.x.min(b.x);
                    let y0 = a.y.min(b.y);
                    let x1 = (a.x + a.width).max(b.x + b.width);
                    let y1 = (a.y + a.height).max(b.y + b.height);
                    rois[i] = FrameRoi {
                        x: x0,
                        y: y0,
                        width: x1 - x0,
                        height: y1 - y0,
                    };
                    rois.swap_remove(j);
                    merged_i = true;
                    changed = true;
                } else {
                    j += 1;
                }
            }
            if !merged_i {
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roi(x: u32, y: u32, width: u32, height: u32) -> FrameRoi {
        FrameRoi {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn overlapping_windows_merge_until_disjoint() {
        let mut rois = vec![roi(0, 0, 10, 10), roi(20, 0, 10, 10), roi(9, 9, 12, 2)];
        merge_overlapping(&mut rois);
        assert_eq!(rois, [roi(0, 0, 30, 11)]);
        // Touching is not overlapping.
        let mut rois = vec![roi(0, 0, 10, 10), roi(10, 0, 10, 10)];
        merge_overlapping(&mut rois);
        assert_eq!(rois.len(), 2);
    }

    fn quad_at(x: f32, y: f32, side: f32) -> RefinedQuad {
        let h = side * 0.5;
        RefinedQuad {
            corners: [
                PointF { x: x - h, y: y - h },
                PointF { x: x + h, y: y - h },
                PointF { x: x + h, y: y + h },
                PointF { x: x - h, y: y + h },
            ],
            refined: true,
        }
    }

    #[test]
    fn a_window_quad_repeating_a_full_quad_is_dropped() {
        let mut full = RefinedCorners {
            items: vec![quad_at(100.0, 100.0, 40.0)],
        };
        let extra = RefinedCorners {
            items: vec![
                // Centre 5 px from the full quad (half side 20): the same tag.
                quad_at(105.0, 100.0, 40.0),
                // Far away: a new tag.
                quad_at(300.0, 200.0, 40.0),
                // Repeats the second one of this set, but not the full quad:
                // the full quads are the only ones it is checked against.
                quad_at(301.0, 200.0, 40.0),
            ],
        };
        assert_eq!(union_subpixel(&mut full, &extra), 2);
        let centres: Vec<(f32, f32)> = full.items.iter().map(|q| quad_centre(&q.corners)).collect();
        assert_eq!(centres, [(100.0, 100.0), (300.0, 200.0), (301.0, 200.0)]);
        // Nothing is added twice when the same set is merged again.
        assert_eq!(union_subpixel(&mut full, &extra), 0);
    }

    fn rejected_at(x: i32, y: i32, side: i32) -> eidos_aruco::RejectedMarker {
        let p = |x, y| eidos_aruco::PointI { x, y };
        eidos_aruco::RejectedMarker {
            index: 0,
            detection: ArucoDetection2d {
                id: 9,
                rotation: 0,
                hamming_distance: 1,
                quad: ArucoQuad {
                    corners: [
                        p(x, y),
                        p(x + side, y),
                        p(x + side, y + side),
                        p(x, y + side),
                    ],
                },
            },
            reason: eidos_aruco::MarkerRejectReason::TooManyCorrections,
        }
    }

    #[test]
    fn probation_windows_surround_the_rejected_quads_within_the_frame() {
        let mut windows = Vec::new();
        // A 40 px quad: grown by 20 + 8 on each side (and the far pixel).
        probation_windows_into(&[rejected_at(100, 200, 40)], (640, 480), 4, &mut windows);
        assert_eq!(windows.len(), 1);
        let w = windows[0];
        assert_eq!((w.x0, w.y0, w.x1, w.y1), (72.0, 172.0, 169.0, 269.0));
        // Clamped at the frame's edges; capped; refilled, not appended.
        let rejected: Vec<_> = (0..6).map(|k| rejected_at(k * 100, 0, 20)).collect();
        probation_windows_into(&rejected, (300, 480), 3, &mut windows);
        assert_eq!(windows.len(), 3);
        assert_eq!((windows[0].x0, windows[0].y0), (0.0, 0.0));
        assert_eq!(windows[2].x1, 239.0);
        probation_windows_into(&[], (300, 480), 3, &mut windows);
        assert!(windows.is_empty());
    }

    #[test]
    fn the_band_sweep_visits_every_band_once_with_distant_neighbours() {
        assert_eq!(fine_band_count(800), 12);
        assert_eq!(fine_band_stride(12), 5);
        assert_eq!(fine_band_stride(fine_band_count(1080)), 8);
        assert_eq!(fine_band_stride(15), 7);
        assert_eq!((fine_band_stride(1), fine_band_stride(2)), (1, 1));
        for count in 1..64 {
            let stride = fine_band_stride(count);
            let mut seen = vec![false; count];
            let mut band = 0;
            for _ in 0..count {
                assert!(!seen[band], "count {count}: band {band} twice");
                seen[band] = true;
                band = (band + stride) % count;
            }
            assert_eq!(band, 0, "count {count}");
        }
    }

    #[test]
    fn the_interior_skips_the_band_except_at_level_edges() {
        let inner = Interior::of(roi(10, 10, 40, 30), (100, 100), 5);
        assert!(inner.contains(5, 5) && inner.contains(34, 24));
        assert!(!inner.contains(4, 10) && !inner.contains(35, 10) && !inner.contains(10, 25));
        let corner = Interior::of(roi(0, 0, 40, 30), (40, 30), 5);
        assert!(corner.contains(0, 0) && corner.contains(39, 29));
    }

    /// Of a marker and a smaller, noisier reading inside it found by
    /// another pass, the merge keeps only the marker, whichever pass came
    /// first; the marker takes the reading's place, so the detections
    /// before the merge keep their indices.
    #[test]
    fn a_reading_inside_a_marker_from_another_pass_is_not_kept() {
        let read = |id: u32, hamming_distance: u8| ArucoDetection2d {
            id,
            rotation: 0,
            hamming_distance,
            quad: ArucoQuad {
                corners: [eidos_aruco::PointI { x: 0, y: 0 }; 4],
            },
        };
        let (marker, marker_quad) = (read(3, 0), quad_at(100.0, 100.0, 80.0));
        let (cell, cell_quad) = (read(9, 6), quad_at(95.0, 105.0, 30.0));
        let (other, other_quad) = (read(4, 1), quad_at(300.0, 100.0, 40.0));
        let merge = |first: &[(ArucoDetection2d, RefinedQuad)],
                     second: &[(ArucoDetection2d, RefinedQuad)]| {
            let mut kept: Vec<ArucoDetection2d> = first.iter().map(|d| d.0).collect();
            let mut corners: Vec<RefinedQuad> = first.iter().map(|d| d.1).collect();
            let mut refined = corners.clone();
            let mut rejected = Vec::new();
            let extra_kept: Vec<ArucoDetection2d> = second.iter().map(|d| d.0).collect();
            let extra_corners: Vec<RefinedQuad> = second.iter().map(|d| d.1).collect();
            let added = merge_new_detections(
                TrackedDetectionsMut {
                    kept: &mut kept,
                    corners: &mut corners,
                    refined: &mut refined,
                    rejected: &mut rejected,
                },
                TrackedDetections {
                    kept: &extra_kept,
                    corners: &extra_corners,
                    refined: &extra_corners,
                    rejected: &[],
                },
            );
            (kept.iter().map(|d| d.id).collect::<Vec<_>>(), added)
        };
        assert_eq!(
            merge(
                &[(marker, marker_quad), (other, other_quad)],
                &[(cell, cell_quad)]
            ),
            (vec![3, 4], 0)
        );
        assert_eq!(
            merge(
                &[(cell, cell_quad), (other, other_quad)],
                &[(marker, marker_quad)]
            ),
            (vec![3, 4], 1)
        );
        // A whole marker's worth of corrections: both stay.
        assert_eq!(
            merge(&[(marker, marker_quad)], &[(read(9, 0), cell_quad)]),
            (vec![3, 9], 1)
        );
    }
}
