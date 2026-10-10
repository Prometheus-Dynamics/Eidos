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
//!   change cue, a loss, a request, or a window that already covers them);
//! - **the coarse pass** ([`TrackedTagConfig::coarse_pass`], on by default,
//!   [`CoarseSearch`]) searches the level below the mask's for tags the
//!   finer threshold hollows out, on the first tracked frame after every
//!   full search (the first frame's included), so no frame carries both;
//!   [`TrackedTagDetector::apply_still_into`] runs it on a single image. Its
//!   new detections are merged in last. They count as extra detections against full search;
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
use crate::EidosResult;
use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads,
    CandidateQuadFinder, CandidateQuadFinderConfig, CompactRunImage, CornerRefineCornersArgs,
    CornerRefiner, DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs, MarkerValidator, PointF,
    QuadDetectionDecoder, RefinedCorners, RefinedQuad, ValidatedDetections, rescale_quads_subpixel,
};
use eidos_core::{EidosError, FrameLease};
use eidos_frame::FrameRoi;
use eidos_temporal::{
    FrameChangeCue, FramePlan, FullSearchReason, LossSearch, TagTracker, TagTrackerConfig,
    TrackRoi, TrackUpdate,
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
}

impl TrackedTagConfig {
    /// [`TagTrackerConfig::DEFAULT`], change cue every 8 level pixels,
    /// window threshold offset 3, full-search window pass off (its cost on
    /// full-search frames is not small; see `docs/stage-timing.md`), coarse
    /// pass on.
    pub const DEFAULT: Self = Self {
        tracking: TagTrackerConfig::DEFAULT,
        change_step: 8,
        window_threshold_offset: 3,
        full_window_pass: false,
        window_only_margin: 12.0,
        coarse_pass: true,
    };
}

impl Default for TrackedTagConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Inputs of one frame.
pub struct TrackedTagArgs<'a> {
    /// The full-resolution frame decode, validation and refinement read.
    pub frame: &'a FrameLease,
    /// The plane mask prep thresholds: a pyramid level of `frame` (the
    /// half-size level by default), or `frame` itself.
    pub level: &'a FrameLease,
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
    /// Missed tracks whose recovery window held a candidate quad at the
    /// prediction that did not decode: full search fails on it too, so
    /// these misses do not bring on a full search.
    pub unreadable: usize,
    pub update: TrackUpdate,
    /// Live tracks after the update.
    pub tracks: usize,
}

/// Tracked ArUco/AprilTag detector; see the module docs.
pub struct TrackedTagDetector {
    search: TrackWindowSearch,
    full_window_pass: bool,
    window_only_margin: f32,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    edge_offset: f32,
    tracker: TagTracker,
    cue: FrameChangeCue,
    level_quads: ArucoQuads,
    subpixel: RefinedCorners,
    decoded: ArucoDetections,
    decoded_corners: RefinedCorners,
    /// Detections of the recovery pass, before they join the output.
    recovered: TrackedTagOutput,
    /// Candidate quads of the full-search window pass, and their sub-pixel
    /// corners.
    window_quads: ArucoQuads,
    window_subpixel: RefinedCorners,
    /// The full search's detections of the current frame (id, refined
    /// corners), before the window pass.
    full_pairs: Vec<(u32, [PointF; 4])>,
    /// The coarse pass; `None` with [`TrackedTagConfig::coarse_pass`] off.
    coarse: Option<CoarseSearch>,
    /// The next tracked frame runs the coarse pass (set by a full search).
    coarse_due: bool,
}

impl TrackedTagDetector {
    pub fn new(stages: TrackedTagStages, config: TrackedTagConfig) -> Self {
        let max_tracks = config.tracking.max_tracks;
        let mut window_mask = stages.mask;
        window_mask.adaptive.offset = config.window_threshold_offset;
        Self {
            search: TrackWindowSearch::new(stages.mask, window_mask, stages.quads, max_tracks),
            full_window_pass: config.full_window_pass,
            window_only_margin: config.window_only_margin,
            decoder: stages.decoder,
            validator: stages.validator,
            refiner: stages.refiner,
            edge_offset: stages.edge_offset,
            tracker: TagTracker::new(config.tracking),
            cue: FrameChangeCue::new(config.change_step),
            level_quads: ArucoQuads::default(),
            subpixel: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_corners: RefinedCorners::default(),
            recovered: TrackedTagOutput::default(),
            window_quads: ArucoQuads::default(),
            window_subpixel: RefinedCorners::default(),
            full_pairs: Vec::with_capacity(config.tracking.max_tracks),
            coarse: config
                .coarse_pass
                .then(|| CoarseSearch::new(stages.mask, stages.quads)),
            coarse_due: false,
        }
    }

    pub fn tracker(&self) -> &TagTracker {
        &self.tracker
    }

    /// Makes the next frame a full search.
    pub fn request_full_search(&mut self) {
        self.tracker.request_full_search();
    }

    /// Drops every track and the change cue's previous frame; the next frame
    /// is a full search.
    pub fn reset(&mut self) {
        self.tracker.reset();
        self.cue.reset();
        self.coarse_due = false;
    }

    /// Windows of the last tracked pass, level pixels.
    pub fn last_rois(&self) -> &[FrameRoi] {
        self.search.rois()
    }

    /// Candidate quads of the last pass, level pixels.
    pub fn level_quads(&self) -> &ArucoQuads {
        &self.level_quads
    }

    /// Detects the tags of one frame into `out`; see the module docs.
    pub fn apply_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        let frame_size = size_of_frame(args.frame);
        let level_size = size_of_frame(args.level);
        if level_size.0 > frame_size.0 || level_size.1 > frame_size.1 {
            return Err(EidosError::IncompatibleFrames {
                reason: "tracked detector level is larger than the frame",
            });
        }
        let tracking = self.tracker.config();
        let change = if tracking.change_threshold > 0.0 {
            let rows = eidos_frame::luma_source(args.level, eidos_frame::LumaPolicy::PreferNative)?
                .rows()?;
            self.cue.measure(rows)?
        } else {
            None
        };
        let plan = self.tracker.plan_frame(frame_size.0, frame_size.1, change);
        // Whether this frame, if tracked, has room for a due coarse pass
        // (decided on the planned windows, before any search).
        let coarse_room = coarse_fits(self.tracker.rois(), frame_size, level_size);
        let mut report = TrackedFrameReport {
            change,
            ..TrackedFrameReport::default()
        };
        if plan.full_search.is_none() {
            report.tracked_pass = true;
            report.level_pixels = self.search_windows(args.level, frame_size, false)?;
            report.rois = self.search.rois().len();
            self.decode_chain(args.frame, level_size, frame_size, out)?;
            if tracking.loss_search == LossSearch::Recover
                && self.tracker.fill_recovery_rois(detection_pairs(out)) > 0
            {
                // Widened windows around the missed tracks only; the
                // found tracks keep what the tracked pass gave them.
                report.recovery_pass = true;
                // The retry is at the mask offset (full search's threshold).
                report.level_pixels += self.search_windows(args.level, frame_size, true)?;
                report.recovery_rois = self.search.rois().len();
                report.rois += self.search.rois().len();
                let mut recovered = core::mem::take(&mut self.recovered);
                let result = self.decode_chain(args.frame, level_size, frame_size, &mut recovered);
                report.recovered = merge_new_detections(
                    TrackedDetectionsMut::of(out),
                    TrackedDetections::of(&recovered),
                );
                self.recovered = recovered;
                result?;
                report.unreadable = mark_unreadable_tracks(&mut self.tracker, &self.subpixel);
            }
            let found = self.tracker.all_tracks_found(detection_pairs(out));
            if !found && tracking.loss_search == LossSearch::SameFrame {
                self.tracker
                    .escalate_to_full_search(FullSearchReason::TrackLost);
                report.level_pixels += self
                    .search
                    .apply_full_into(args.level, &mut self.level_quads)?;
                self.decode_chain(args.frame, level_size, frame_size, out)?;
            }
            report.candidate_quads = self.level_quads.items.len();
        } else {
            report.level_pixels = self
                .search
                .apply_full_into(args.level, &mut self.level_quads)?;
            report.candidate_quads = self.level_quads.items.len();
            rescale_quads_subpixel(
                &self.level_quads,
                (level_size.0 as usize, level_size.1 as usize),
                (frame_size.0 as usize, frame_size.1 as usize),
                self.edge_offset,
                &mut self.subpixel,
            );
            // The full search's detections; the window pass below adds to them.
            self.decode_subpixel(args.frame, out)?;
            report.full_detections = out.validated.kept.items.len();
            self.full_pairs.clear();
            self.full_pairs.extend(detection_pairs(out));
            if self.full_window_pass
                && self.tracker.fill_tight_window_rois(self.window_only_margin) > 0
            {
                // Only the tracks whose sightings are window-offset only,
                // in their predicted windows at the window offset: their
                // quads are decoded on their own and merged in, so the full
                // search's detections keep their corners.
                report.full_window_pass = true;
                report.level_pixels += self.search.apply_windows_mask_into(
                    args.level,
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
                    let result = self.decode_subpixel(args.frame, &mut window);
                    report.full_window_added = merge_new_detections(
                        TrackedDetectionsMut::of(out),
                        TrackedDetections::of(&window),
                    );
                    self.recovered = window;
                    result?;
                }
            }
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
                    self.coarse_pass(args, &mut report, out)?;
                }
                None => {}
            }
        }
        report.update = self.tracker.update(detection_pairs(out));
        if report.plan.full_search.is_some() {
            self.tracker
                .mark_window_only(self.full_pairs.iter().copied());
        } else {
            self.tracker.mark_tracked_sightings();
        }
        report.plan = self.tracker.plan();
        report.tracks = self.tracker.tracks().len();
        Ok(report)
    }

    /// Detects the tags of a single image (a still, not a stream) into `out`:
    /// [`Self::reset`], [`Self::apply_into`] (a full search), then the coarse
    /// pass on the same image, which a stream runs on its next frame instead.
    /// Its detections are merged in; the tracks are left as the full search
    /// made them.
    pub fn apply_still_into(
        &mut self,
        args: TrackedTagArgs<'_>,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<TrackedFrameReport> {
        let TrackedTagArgs { frame, level } = args;
        self.reset();
        let mut report = self.apply_into(TrackedTagArgs { frame, level }, out)?;
        if self.coarse.is_some() {
            self.coarse_due = false;
            self.coarse_pass(TrackedTagArgs { frame, level }, &mut report, out)?;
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
        let Some(coarse) = self.coarse.as_mut() else {
            *out = TrackedTagOutput::default();
            return Ok(0);
        };
        let pixels = coarse.apply_into(
            args.frame,
            args.level,
            self.edge_offset,
            &mut self.window_subpixel,
        )?;
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let result = self.decode_subpixel(args.frame, out);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        result.map(|()| pixels)
    }

    /// The coarse pass over the whole coarse level ([`CoarseSearch`]): its
    /// quads are decoded, and the detections the frame does not have yet
    /// are merged in ([`merge_new_detections`]).
    fn coarse_pass(
        &mut self,
        args: TrackedTagArgs<'_>,
        report: &mut TrackedFrameReport,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        let Some(coarse) = self.coarse.as_mut() else {
            return Ok(());
        };
        report.coarse_pixels = coarse.apply_into(
            args.frame,
            args.level,
            self.edge_offset,
            &mut self.window_subpixel,
        )?;
        if self.window_subpixel.items.is_empty() {
            return Ok(());
        }
        // Every coarse quad is decoded; the merge drops the detections the
        // frame already has (same id, centre within half a side).
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        let mut found = core::mem::take(&mut self.recovered);
        let result = self.decode_subpixel(args.frame, &mut found);
        core::mem::swap(&mut self.subpixel, &mut self.window_subpixel);
        report.coarse_added =
            merge_new_detections(TrackedDetectionsMut::of(out), TrackedDetections::of(&found));
        self.recovered = found;
        result
    }

    /// Searches the tracker's windows into `level_quads`
    /// ([`TrackWindowSearch::apply_windows_into`]).
    fn search_windows(
        &mut self,
        level: &FrameLease,
        frame_size: (u32, u32),
        full_mask: bool,
    ) -> EidosResult<u64> {
        self.search.apply_windows_mask_into(
            level,
            self.tracker.rois(),
            frame_size,
            full_mask,
            &mut self.level_quads,
        )
    }

    fn decode_chain(
        &mut self,
        frame: &FrameLease,
        level_size: (u32, u32),
        frame_size: (u32, u32),
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        rescale_quads_subpixel(
            &self.level_quads,
            (level_size.0 as usize, level_size.1 as usize),
            (frame_size.0 as usize, frame_size.1 as usize),
            self.edge_offset,
            &mut self.subpixel,
        );
        self.decode_subpixel(frame, out)
    }

    /// Decode, validation and refinement of the sub-pixel quads
    /// (`self.subpixel`).
    fn decode_subpixel(
        &mut self,
        frame: &FrameLease,
        out: &mut TrackedTagOutput,
    ) -> EidosResult<()> {
        self.decoder.apply_subpixel_into(
            DecodeSubpixelQuadsArgs {
                frame,
                quads: &self.subpixel,
            },
            &mut self.decoded,
            &mut self.decoded_corners,
        )?;
        self.validator.apply_subpixel_into(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_corners,
            },
            &mut out.validated,
            &mut out.corners,
        )?;
        self.refiner.apply_corners_into(
            CornerRefineCornersArgs {
                frame,
                corners: &out.corners,
            },
            &mut out.refined,
        )
    }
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
    let scale_x = level_size.0 as f32 / frame_size.0.max(1) as f32;
    let scale_y = level_size.1 as f32 / frame_size.1.max(1) as f32;
    let area: f32 = windows
        .iter()
        .map(|roi| (roi.x1 - roi.x0).max(0.0) * scale_x * (roi.y1 - roi.y0).max(0.0) * scale_y)
        .sum();
    area <= level_size.0 as f32 * level_size.1 as f32 / 4.0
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

/// Appends to `out` the detections of `extra` (a recovery pass) that `out`
/// does not already hold (same id, centre within half a side), and all of
/// `extra`'s rejections; returns how many detections. A window overlapping
/// an earlier one finds its tags again, bit for bit, so the first copy
/// stays. No allocation once `out` has the room.
pub fn merge_new_detections(out: TrackedDetectionsMut<'_>, extra: TrackedDetections<'_>) -> usize {
    let mut added = 0;
    for (k, detection) in extra.kept.iter().enumerate() {
        let (Some(corners), Some(refined)) = (extra.corners.get(k), extra.refined.get(k)) else {
            continue;
        };
        let c = quad_centre(&refined.corners);
        let side = quad_side(&refined.corners);
        let known = out.kept.iter().zip(out.refined.iter()).any(|(d, r)| {
            let o = quad_centre(&r.corners);
            d.id == detection.id && ((o.0 - c.0).powi(2) + (o.1 - c.1).powi(2)).sqrt() < 0.5 * side
        });
        if known {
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
        let present = quads.items.iter().any(|quad| {
            let (x, y) = quad_centre(&quad.corners);
            let ratio = quad_side(&quad.corners) / side.max(1.0);
            ((x - expected.x).powi(2) + (y - expected.y).powi(2)).sqrt() <= 0.5 * side
                && (0.6..=1.6).contains(&ratio)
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
pub struct TrackWindowSearch {
    /// Full-level mask prep (the mask stage's offset).
    full_mask_prep: ArucoMaskPrep,
    /// Window mask prep ([`TrackedTagConfig::window_threshold_offset`]).
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    runs: CompactRunImage,
    roi_quads: ArucoQuads,
    /// Level windows of the last [`Self::apply_windows_into`].
    rois: Vec<FrameRoi>,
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
            mask_prep: ArucoMaskPrep::new(window_mask),
            quad_finder: CandidateQuadFinder::new(quads),
            runs: CompactRunImage::default(),
            roi_quads: ArucoQuads::default(),
            rois: Vec::with_capacity(max_windows),
        }
    }

    /// The band, in level pixels, a kept quad's corners stay clear of a
    /// window edge: the threshold radius plus 2.
    pub fn band(&self) -> u32 {
        self.mask_prep.radius() as u32 + BAND_SLACK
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
        level: &FrameLease,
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
            mask.apply_runs_roi_into(level, *roi, &mut self.runs)?;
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

    /// Candidate quads of the whole level into `quads` (level pixels).
    /// Returns the level pixels thresholded.
    pub fn apply_full_into(
        &mut self,
        level: &FrameLease,
        quads: &mut ArucoQuads,
    ) -> EidosResult<u64> {
        self.rois.clear();
        self.full_mask_prep.apply_runs_into(level, &mut self.runs)?;
        self.quad_finder.apply_runs_into(&self.runs, quads)?;
        let (width, height) = size_of_frame(level);
        Ok(u64::from(width) * u64::from(height))
    }

    /// Candidate quads of `windows` (full-frame pixels of a `frame_size`
    /// frame) into `quads`, level pixels, window by window. Returns the
    /// level pixels thresholded.
    pub fn apply_windows_into(
        &mut self,
        level: &FrameLease,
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

/// Whether a quad with `corners` repeats one of `known`: its centre within
/// half its side of a known quad's centre, the same physical quad found
/// twice (by two windows, or by a window and a full search).
pub fn repeats_quad(known: &[RefinedQuad], corners: &[PointF; 4]) -> bool {
    let (x, y) = quad_centre(corners);
    let side = quad_side(corners);
    known.iter().any(|k| {
        let (kx, ky) = quad_centre(&k.corners);
        ((kx - x).powi(2) + (ky - y).powi(2)).sqrt() < 0.5 * side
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

fn size_of_frame(frame: &FrameLease) -> (u32, u32) {
    let resolution = frame.meta().format.resolution;
    (resolution.width.get(), resolution.height.get())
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
/// In place, no allocation.
fn merge_overlapping(rois: &mut Vec<FrameRoi>) {
    let overlap = |a: &FrameRoi, b: &FrameRoi| {
        a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
    };
    'restart: loop {
        for i in 0..rois.len() {
            for j in i + 1..rois.len() {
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
                    continue 'restart;
                }
            }
        }
        break;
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

    #[test]
    fn the_interior_skips_the_band_except_at_level_edges() {
        let inner = Interior::of(roi(10, 10, 40, 30), (100, 100), 5);
        assert!(inner.contains(5, 5) && inner.contains(34, 24));
        assert!(!inner.contains(4, 10) && !inner.contains(35, 10) && !inner.contains(10, 25));
        let corner = Interior::of(roi(0, 0, 40, 30), (40, 30), 5);
        assert!(corner.contains(0, 0) && corner.contains(39, 29));
    }
}
