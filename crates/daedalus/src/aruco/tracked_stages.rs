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
//! A sliced frame (rows still arriving, the searched level as a companion)
//! starts at once: the plan's detector (in the track state) runs the
//! searches the frame's speculative plan allows as each slice lands, and
//! the plan is made once the frame completes; the stages that would search
//! again take those searches from the track state (the full search's quads
//! on `sliced_quads`, the windows, the coarse level, the band, the frame
//! windows), so only the rest is left after the last row, and the
//! detections are exactly those of the complete frame.
//!
//! Each stage id appears at most twice, the second instance downstream of
//! the first; Daedalus (`dev` c927136) schedules instances along the edges
//! and keeps each one's state apart, so several groups can share a graph.
//!
//! This is `TrackedTagDetector::apply_into`, step for step, with the same
//! stage objects, so the group reports exactly what the library's detector
//! reports. The tracker lives in the plan node's
//! state and reaches the later stages as the shared [`TrackState`] value;
//! Daedalus graphs are acyclic, so the update cannot hand it back to the
//! plan of the next frame as a value of its own. Nodes on a path that does
//! not run this frame are skipped (conditional outputs, required inputs).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::{Ctx, Fault};
use daedalus_types::{TypeExpr, TypeKey, Typed};
use eidos_aruco::{StageBytes, StageSub};
use eidos_core::{EidosError, FrameLease};
use eidos_detectors::aruco::{
    FINE_FULL_SEARCH_MAX_AREA, FINE_RELEASE_SIDE, FullSearchReason,
    LossSearch as TrackerLossSearch, TagTracker, TrackRoi, TrackWindowSearch, TrackedDetections,
    TrackedDetectionsMut, TrackedTagArgs, TrackedTagDetector, TrackedTagOutput, TrackedTagSlices,
    coarse_fits, fine_band_fits, mark_unreadable_tracks, merge_new_detections,
    probation_windows_into, tracked_pairs,
};
use eidos_frame::ResidentLuma;
use eidos_temporal::FramePlan;

use super::mask::LevelSource;
use super::quads::{rescale_quads_to_frame, subpixel_quads_to_frame};
use super::sliced::{drive_slices, sliced_level};
use super::telemetry::{NodeTelemetry, StageReport};
use super::tracked_config::TrackedGroupConfig;
use super::{MaskPrepConfig, QuadConfig};
use crate::support::{CachedStage, OutputPool, frame_size, node_error, wait_complete};
use crate::types::{Detections, PyramidPlacement, Quads, RefinedCorners, RejectedMarkers};

pub const TRACK_STATE_TYPE_KEY: &str = "eidos:track_state";
pub const TRACK_WINDOWS_TYPE_KEY: &str = "eidos:track_windows";

/// The tracker of one tracked detector (`eidos:track_state`), shared by its
/// stage nodes for one frame: the plan node owns it, the recovery, loss and
/// update nodes read and change it.
///
/// The nodes of one graph run one after the other along their edges, so
/// the lock is never contended; it makes the shared value safe to hand
/// out, not a synchronisation point.
pub struct TrackState {
    tracker: Mutex<TagTracker>,
    /// The next tracked frame runs the coarse pass (`detectors.track_coarse`),
    /// set by the update of a full search, as in `TrackedTagDetector`.
    coarse_due: AtomicBool,
    /// Whether the group runs the coarse pass at all, set by
    /// `detectors.track_plan` from its `coarse_pass` setting.
    coarse_pass: AtomicBool,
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
    /// The one detector of the group's stages: the change cue, the searches
    /// and decode chain of the probation, coarse and full-resolution
    /// stages, and on a sliced frame the searches begun as its rows
    /// arrived, which those stages finish.
    front: Mutex<SlicedFront>,
}

/// The group's detector and the work a sliced frame starts before its last
/// row (`detectors.track_plan` runs `TrackedTagDetector::begin_frame_with`
/// and `rows_ready` on it as the rows land): the detector, one per group so
/// its scratch and the full-resolution band due are not repeated per stage,
/// the frame's slices, and the level copied into host memory when the CPU
/// reads it uncached. `sliced` is set for the frame
/// being processed when it was begun that way; the later stages then take
/// what it already searched (the full search, the windows, the coarse
/// level, the band, the frame windows) instead of searching it again, with
/// the same result.
struct SlicedFront {
    detector: TrackedTagDetector,
    slices: TrackedTagSlices,
    resident: ResidentLuma,
    sliced: bool,
}

/// `(id, refined corners)` of detections read from full-resolution quads.
type Sightings = Vec<(u32, [eidos_aruco::PointF; 4])>;

impl Typed for TrackState {
    const KEY: TypeKey = TypeKey::new(TRACK_STATE_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Opaque(TypeKey::new(TRACK_STATE_TYPE_KEY));
}

impl TrackState {
    fn new(tracker: TagTracker, detector: TrackedTagDetector) -> Self {
        let max_tracks = tracker.config().max_tracks;
        Self {
            tracker: Mutex::new(tracker),
            coarse_due: AtomicBool::new(false),
            coarse_pass: AtomicBool::new(false),
            fine_seen: Mutex::new(Vec::new()),
            probation: Mutex::new(Vec::with_capacity(max_tracks)),
            front: Mutex::new(SlicedFront {
                detector,
                slices: TrackedTagSlices::default(),
                resident: ResidentLuma::default(),
                sliced: false,
            }),
        }
    }

    fn lock_front(&self) -> Result<MutexGuard<'_, SlicedFront>, Fault> {
        self.front.lock().map_err(|_| Fault {
            code: 1,
            reason: "track state lock poisoned",
        })
    }

    fn lock_probation(&self) -> Result<MutexGuard<'_, Vec<TrackRoi>>, Fault> {
        self.probation.lock().map_err(|_| Fault {
            code: 1,
            reason: "track state lock poisoned",
        })
    }

    fn lock_fine_seen(&self) -> Result<MutexGuard<'_, Sightings>, Fault> {
        self.fine_seen.lock().map_err(|_| Fault {
            code: 1,
            reason: "track state lock poisoned",
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, TagTracker>, Fault> {
        self.tracker.lock().map_err(|_| Fault {
            code: 1,
            reason: "track state lock poisoned",
        })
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
    /// The searched pyramid level, for the stages that read it with no
    /// config of their own.
    pub pyramid_level: u8,
    /// Whether a frame without that level gets it downscaled.
    pub downscale_missing: bool,
}

impl Typed for TrackWindows {
    const KEY: TypeKey = TypeKey::new(TRACK_WINDOWS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Opaque(TypeKey::new(TRACK_WINDOWS_TYPE_KEY));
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

/// Plan node state: the tracker and the plan's detector (shared with the
/// later stages), the level source, the reused window lists and the full
/// search's quads of a sliced frame.
#[derive(Default)]
pub struct TrackPlanState {
    built: Option<TrackedGroupConfig>,
    track: Option<Arc<TrackState>>,
    source: LevelSource,
    windows: OutputPool<TrackWindows>,
    probation: OutputPool<TrackWindows>,
    level_quads: eidos_aruco::ArucoQuads,
    sliced_quads: OutputPool<Quads>,
    telemetry: NodeTelemetry,
}

/// Plans a frame of tracked detection: the change cue on the level, then
/// `TagTracker::plan_frame`. A full search hands on the frame
/// (`full_frame`, and `search_frame` for the full search's mask prep), a
/// tracked frame the track windows (`windows`) and, while the last full
/// search left any, its probation windows (`probation`, for
/// `detectors.track_probation`); `track` is the tracker for the later
/// stages. The windows go to `detectors.track_coarse` (`coarse_windows`)
/// and `detectors.track_fine_band` (`band_windows`) only on the frames
/// those can run, so they do not run on the others. This is the only
/// stage that takes the group's settings: it builds the group's detector
/// from them, and the stages on that detector read what they need from
/// the track state and the windows.
///
/// A sliced frame (`FrameLease::progress`, rows still arriving) carrying
/// the searched level as a companion is started on the rows final when the
/// node runs: the plan's detector takes each slice's rows as they land
/// (`TrackedTagDetector::begin_frame_with`, `rows_ready`), measuring the
/// change cue and running the searches the frame's speculative plan allows
/// (the full search when one is due, else the windows, the coarse level,
/// the band, the frame windows), and the plan is made once the frame is
/// complete. A full search begun that way is finished here and its quads
/// handed on (`sliced_quads`, in place of `search_frame`); the later stages
/// take the rest from the track state. The result is exactly that of the
/// complete frame. A sliced frame without that level is read once
/// complete. A frame that fails, or whose rows stop arriving for half a
/// second, is an error, and the tracks are as before it.
#[node(
    id = "eidos:detectors.track_plan",
    summary = "Tracked tag detection, stage 1: full search or windows around the tracks, from the tracker and the change cue",
    inputs(port(name = frame, type_key = "styx:framelease"), config = TrackedGroupConfig),
    outputs(
        "track",
        port(name = full_frame, type_key = "styx:framelease"),
        "windows",
        "probation",
        port(name = search_frame, type_key = "styx:framelease"),
        "sliced_quads",
        "coarse_windows",
        "band_windows"
    ),
    state(TrackPlanState)
)]
#[allow(clippy::type_complexity)]
pub fn track_plan(
    frame: Arc<FrameLease>,
    config: TrackedGroupConfig,
    state: &mut TrackPlanState,
    ctx: &Ctx,
) -> Result<
    (
        Arc<TrackState>,
        Option<Arc<FrameLease>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<FrameLease>>,
        Option<Arc<Quads>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<TrackWindows>>,
    ),
    Fault,
> {
    let TrackPlanState {
        built,
        track,
        source,
        windows,
        probation: probation_pool,
        level_quads,
        sliced_quads,
        telemetry,
    } = state;
    let mut start = telemetry.start();
    let shape = config.shape();
    // The detector is rebuilt when a parameter other than the per-frame
    // `full_search` request changes; the tracker (tracks dropped) only when
    // a tracking parameter or the searched level does.
    if *built != Some(shape) || track.is_none() {
        let keeps_tracks = built.is_some_and(|built| {
            built.tracking() == shape.tracking()
                && built.pyramid_level == shape.pyramid_level
                && built.downscale_missing == shape.downscale_missing
        });
        let detector = config.detector();
        match track {
            Some(track) => {
                track.lock_front()?.detector = detector;
                if !keeps_tracks {
                    let tracker = TagTracker::new(config.tracking().tracking);
                    let max_tracks = tracker.config().max_tracks;
                    *track.lock()? = tracker;
                    track.coarse_due.store(false, Ordering::Relaxed);
                    let mut probation = track.lock_probation()?;
                    probation.clear();
                    probation.reserve(max_tracks);
                }
            }
            None => {
                let tracker = TagTracker::new(config.tracking().tracking);
                *track = Some(Arc::new(TrackState::new(tracker, detector)));
            }
        }
        *built = Some(shape);
        if let Some(track) = track.as_ref() {
            let coarse_pass = config.tracking().coarse_pass;
            track.coarse_pass.store(coarse_pass, Ordering::Relaxed);
            if !coarse_pass {
                track.coarse_due.store(false, Ordering::Relaxed);
            }
        }
    }
    let Some(track) = track.as_ref() else {
        return Err(Fault {
            code: 1,
            reason: "track plan state missing",
        });
    };
    let (frame_width, frame_height) = frame_size(&frame);
    track.lock_fine_seen()?.clear();
    let mut tracker = track.lock()?;
    if config.full_search {
        tracker.request_full_search();
    }
    let mut front = track.lock_front()?;
    let SlicedFront {
        detector,
        slices,
        resident,
        sliced,
    } = &mut *front;
    *sliced = false;
    let sliced_level = sliced_level(&frame, config.pyramid_level);
    let change = match sliced_level {
        Some(level) => {
            let coarse_due = track.coarse_due.load(Ordering::Relaxed);
            drive_slices(
                detector,
                TrackedTagArgs {
                    frame: &frame,
                    level,
                },
                slices,
                resident,
                |detector, args, slices| {
                    detector.begin_frame_with(&tracker, coarse_due, args, slices)
                },
            )?;
            *sliced = true;
            detector
                .finish_change(resident.get(0, level), slices)
                .map_err(node_error)?
        }
        None => {
            wait_complete(&frame)?;
            start = telemetry.start();
            if tracker.config().change_threshold > 0.0 {
                let (level, _) = source
                    .select(&frame, config.pyramid_level, config.downscale_missing)
                    .map_err(node_error)?;
                detector.measure_change(level).map_err(node_error)?
            } else {
                None
            }
        }
    };
    let plan = tracker.plan_frame(frame_width, frame_height, change);
    let (full_frame, planned, probation) = if plan.full_search.is_some() {
        (Some(Arc::clone(&frame)), None, None)
    } else {
        let max_windows = tracker.config().max_tracks;
        let planned = windows.fill::<Fault>(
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
                out.pyramid_level = config.pyramid_level;
                out.downscale_missing = config.downscale_missing;
                Ok(())
            },
        )?;
        let probation = track.lock_probation()?;
        let probation = Some(probation_pool.fill::<Fault>(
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
                out.pyramid_level = config.pyramid_level;
                out.downscale_missing = config.downscale_missing;
                Ok(())
            },
        )?);
        (None, Some(planned), probation)
    };
    // A full search begun as the rows arrived, finished on the complete
    // level: its quads in place of the full search's mask prep and quads.
    let mut early = None;
    if let (Some(level), true) = (sliced_level, plan.full_search.is_some()) {
        let level = resident.get(0, level);
        let quads = &mut *level_quads;
        if detector
            .finish_full_search(level, slices, quads)
            .map_err(node_error)?
            .is_some()
        {
            let (width, height) = frame_size(level);
            let placement = PyramidPlacement {
                level: config.pyramid_level,
                width,
                height,
                frame_width,
                frame_height,
            };
            early = Some(sliced_quads.fill::<Fault>(
                || Ok(Quads::default()),
                |out| {
                    out.quads.items.clear();
                    out.quads.items.extend_from_slice(&quads.items);
                    subpixel_quads_to_frame(&out.quads, &placement, true, &mut out.subpixel);
                    rescale_quads_to_frame(&mut out.quads, &placement);
                    out.frame_width = frame_width;
                    out.frame_height = frame_height;
                    Ok(())
                },
            )?);
        }
    }
    drop(front);
    let search_frame = match (&full_frame, &early) {
        (Some(frame), None) => Some(Arc::clone(frame)),
        _ => None,
    };
    // The coarse pass and the band run only on the frames that can have
    // them. Without the level at hand its size is not known here, and the
    // stages decide.
    let (coarse_windows, band_windows) = match &planned {
        Some(planned) => {
            let dims = (frame_width, frame_height);
            let level_size: Option<(u32, u32)> = None;
            let fits = |room: fn(&[TrackRoi], (u32, u32), (u32, u32)) -> bool| {
                level_size.is_none_or(|size| room(&planned.windows, dims, size))
            };
            let coarse = track.coarse_due.load(Ordering::Relaxed) && fits(coarse_fits);
            let band = config.tracking().fine_pass
                && fits(fine_band_fits)
                && (level_size.is_none() || !coarse);
            (
                coarse.then(|| Arc::clone(planned)),
                band.then(|| Arc::clone(planned)),
            )
        }
        None => (None, None),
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
    Ok((
        Arc::clone(track),
        full_frame,
        planned,
        probation,
        search_frame,
        early,
        coarse_windows,
        band_windows,
    ))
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

/// Combined mask prep and quad config for `detectors.track_windows`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct TrackWindowsConfig {
    #[port(default = 3, min = 1, max = 15)]
    pub radius: usize,
    #[port(default = 7, min = -255, max = 255)]
    pub offset: i16,
    #[port(default = true)]
    pub invert: bool,
    #[port(default = 1, min = 0, max = 3)]
    pub pyramid_level: u8,
    #[port(default = true)]
    pub downscale_missing: bool,
    #[port(default = 4, min = 1, max = 4096)]
    pub min_width: u32,
    #[port(default = 4, min = 1, max = 4096)]
    pub min_height: u32,
    #[port(default = 4, min = 4, max = 100000)]
    pub min_points: usize,
    #[port(default = 50, min = 1, max = 500)]
    pub dp_fraction_x1000: u32,
    #[port(default = 100, min = 0, max = 10000)]
    pub dp_min_x100: u32,
    #[port(default = 12, min = 0, max = 65535)]
    pub solid_max_side: u32,
    #[port(default = 12, min = 0, max = 65535)]
    pub hull_fallback_min_side: u32,
    #[port(default = 0, min = 0, max = 65535)]
    pub min_side: u32,
}

impl Default for TrackWindowsConfig {
    fn default() -> Self {
        let mask = MaskPrepConfig::default();
        let quads = QuadConfig::default();
        Self {
            radius: mask.radius,
            offset: mask.offset,
            invert: mask.invert,
            pyramid_level: mask.pyramid_level,
            downscale_missing: mask.downscale_missing,
            min_width: quads.min_width,
            min_height: quads.min_height,
            min_points: quads.min_points,
            dp_fraction_x1000: quads.dp_fraction_x1000,
            dp_min_x100: quads.dp_min_x100,
            solid_max_side: quads.solid_max_side,
            hull_fallback_min_side: quads.hull_fallback_min_side,
            min_side: quads.min_side,
        }
    }
}

impl TrackWindowsConfig {
    fn mask(&self) -> MaskPrepConfig {
        MaskPrepConfig {
            radius: self.radius,
            offset: self.offset,
            invert: self.invert,
            pyramid_level: self.pyramid_level,
            downscale_missing: self.downscale_missing,
        }
    }

    fn quads(&self) -> QuadConfig {
        QuadConfig {
            min_width: self.min_width,
            min_height: self.min_height,
            min_points: self.min_points,
            dp_fraction_x1000: self.dp_fraction_x1000,
            dp_min_x100: self.dp_min_x100,
            solid_max_side: self.solid_max_side,
            hull_fallback_min_side: self.hull_fallback_min_side,
            min_side: self.min_side,
        }
    }
}

/// Candidate quads of the track windows (`windows`), like
/// `aruco.mask_prep_runs` and `aruco.quads_from_runs` on the whole level
/// but only inside the windows (`TrackWindowSearch`), in full-frame pixels
/// with sub-pixel corners (`subpixel` is ignored: always on). Without
/// windows it passes the full search's quads on unchanged (`full_quads`,
/// or `sliced_quads` when the plan searched the level as a sliced frame's
/// rows arrived), and with neither it outputs nothing. On a sliced frame
/// (`track`), the windows the plan already searched as their rows arrived
/// are taken from the track state instead of searched again.
#[node(
    id = "eidos:detectors.track_windows",
    summary = "Tracked tag detection: candidate quads inside the track windows only",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "windows",
        "full_quads",
        "sliced_quads",
        "track",
        config = TrackWindowsConfig
    ),
    outputs("quads"),
    state(TrackWindowsState),
    shareable
)]
#[allow(clippy::too_many_arguments)]
pub fn track_windows(
    frame: Arc<FrameLease>,
    windows: Option<&TrackWindows>,
    full_quads: Option<Arc<Quads>>,
    sliced_quads: Option<Arc<Quads>>,
    track: Option<&TrackState>,
    config: TrackWindowsConfig,
    state: &mut TrackWindowsState,
    ctx: &Ctx,
) -> Result<Option<Arc<Quads>>, Fault> {
    let mask = config.mask();
    let quads = config.quads();
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let Some(windows) = windows else {
        return Ok(full_quads.or(sliced_quads));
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
    // The windows of a sliced frame's tracked pass, searched as their rows
    // arrived (the retry at the mask offset is searched here).
    let front = match track {
        Some(track) if !windows.full_mask => Some(track.lock_front()?),
        _ => None,
    };
    let slices = front
        .as_ref()
        .filter(|front| front.sliced)
        .map(|front| &front.slices);
    let mut pixels = 0;
    let out = outputs
        .fill(
            || Ok(Quads::default()),
            |out| {
                let frame_dims = (windows.frame_width, windows.frame_height);
                pixels = match slices {
                    Some(slices) => search.apply_windows_sliced_into(
                        level,
                        searched,
                        frame_dims,
                        &mut out.quads,
                        slices,
                    )?,
                    None => {
                        search.apply_windows_into(level, searched, frame_dims, &mut out.quads)?
                    }
                };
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
    id = "eidos:detectors.track_loss",
    summary = "Tracked tag detection: recovery windows around missed tracks, or a full search of the same frame",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        "detections",
        "refined_corners",
        "probation_detections",
        "probation_refined_corners"
    ),
    outputs(
        port(name = second_frame, type_key = "styx:framelease"),
        "recovery_windows",
        port(name = full_frame, type_key = "styx:framelease"),
        "second_pass"
    ),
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
        bool,
    ),
    Fault,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    let mut tracker = track.lock()?;
    let pairs = tracked_pairs(&detections.detections.items, &refined_corners.corners.items);
    match tracker.config().loss_search {
        TrackerLossSearch::Recover => {
            if tracker.fill_recovery_rois(pairs) == 0 {
                return Ok((None, None, None, false));
            }
            let recovery = state.windows.fill::<Fault>(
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
                    out.pyramid_level = windows.pyramid_level;
                    out.downscale_missing = windows.downscale_missing;
                    Ok(())
                },
            )?;
            Ok((Some(frame), Some(recovery), None, true))
        }
        TrackerLossSearch::SameFrame => {
            // The tracked pass with the probation windows' new detections,
            // as `TrackedTagDetector` decides on them.
            let found = match (probation_detections, probation_refined_corners) {
                (Some(extra), Some(extra_refined)) if !extra.detections.items.is_empty() => {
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
                return Ok((None, None, None, false));
            }
            tracker.escalate_to_full_search(FullSearchReason::TrackLost);
            Ok((Some(Arc::clone(&frame)), None, Some(frame), true))
        }
        _ => Ok((None, None, None, false)),
    }
}

/// Probation node state: the level source, the pass's detections and the
/// reused outputs (the probation search and decode chain,
/// `TrackedTagDetector::probation_detections_into`, are the group's detector's).
#[derive(Default)]
pub struct TrackProbationState {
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
    id = "eidos:detectors.track_probation",
    summary = "Tracked tag detection: windows around the quads the last full search turned away",
    inputs(port(name = frame, type_key = "styx:framelease"), "track", "probation"),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackProbationState)
)]
#[allow(clippy::type_complexity)]
pub fn track_probation(
    frame: Arc<FrameLease>,
    track: &TrackState,
    probation: &TrackWindows,
    state: &mut TrackProbationState,
    ctx: &Ctx,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), Fault> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let TrackProbationState {
        source,
        out,
        outputs,
        telemetry,
    } = state;
    if probation.windows.is_empty() {
        out.validated.kept.items.clear();
        out.validated.rejected.clear();
        out.corners.items.clear();
        out.refined.items.clear();
        return outputs.fill(out, frame_size(frame));
    }
    let start = telemetry.start();
    let (level, _) = source
        .select(
            &shared_frame,
            probation.pyramid_level,
            probation.downscale_missing,
        )
        .map_err(node_error)?;
    let (pixels, decoded) = track
        .lock_front()?
        .detector
        .probation_detections_into(TrackedTagArgs { frame, level }, &probation.windows, out)
        .map_err(node_error)?;
    if !decoded {
        out.validated.kept.items.clear();
        out.validated.rejected.clear();
        out.corners.items.clear();
        out.refined.items.clear();
        return outputs.fill(out, frame_size(frame));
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
    Ok((kept, rejected, refined))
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

/// Coarse node state: the level source and the reused outputs (the coarse
/// search and its decode chain are the group's detector's).
#[derive(Default)]
pub struct TrackCoarseState {
    source: LevelSource,
    out: TrackedTagOutput,
    kept: Vec<eidos_aruco::ArucoDetection2d>,
    corners: Vec<eidos_aruco::RefinedQuad>,
    known: Vec<eidos_aruco::RefinedQuad>,
    merge_rejected: Vec<eidos_aruco::RejectedMarker>,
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
/// A quad over a tag the tracked pass or the probation windows hold
/// (`detections`, `refined_corners`, `probation_*`) is not decoded.
/// Nothing on the other frames.
#[node(
    id = "eidos:detectors.track_coarse",
    summary = "Tracked tag detection: candidate quads on the coarse level, on the first tracked frame after each full search",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        "second_pass",
        "detections",
        "refined_corners",
        "probation_detections",
        "probation_refined_corners"
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackCoarseState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_coarse(
    frame: Arc<FrameLease>,
    track: &TrackState,
    windows: &TrackWindows,
    second_pass: Option<bool>,
    detections: &Detections,
    refined_corners: &RefinedCorners,
    probation_detections: Option<&Detections>,
    probation_refined_corners: Option<&RefinedCorners>,
    state: &mut TrackCoarseState,
    ctx: &Ctx,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    Fault,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    // Not due, or the frame runs a second pass (`detectors.track_loss`).
    if track.lock()?.plan().full_search.is_some()
        || !track.coarse_due.load(Ordering::Relaxed)
        || second_pass.unwrap_or(false)
    {
        return Ok((None, None, None));
    }
    let TrackCoarseState {
        source,
        out,
        kept: scratch_kept,
        corners: scratch_corners,
        known: scratch_known,
        merge_rejected,
        detections: detections_pool,
        rejected,
        refined,
        telemetry,
    } = state;
    let start = telemetry.start();
    let (level, _) = source
        .select(
            &shared_frame,
            windows.pyramid_level,
            windows.downscale_missing,
        )
        .map_err(node_error)?;
    if !coarse_fits(
        &windows.windows,
        (windows.frame_width, windows.frame_height),
        frame_size(level),
    ) {
        return Ok((None, None, None));
    }
    // What the frame holds so far: the tracked pass's detections and the
    // probation windows' new ones, as `TrackedTagDetector` has them here.
    let known: &[eidos_aruco::RefinedQuad] = match (probation_detections, probation_refined_corners)
    {
        (Some(extra), Some(extra_refined)) if !extra.detections.items.is_empty() => {
            scratch_kept.clear();
            scratch_kept.extend_from_slice(&detections.detections.items);
            scratch_corners.clear();
            scratch_corners.extend_from_slice(&detections.subpixel.items);
            scratch_known.clear();
            scratch_known.extend_from_slice(&refined_corners.corners.items);
            merge_rejected.clear();
            merge_new_detections(
                TrackedDetectionsMut {
                    kept: scratch_kept,
                    corners: scratch_corners,
                    refined: scratch_known,
                    rejected: merge_rejected,
                },
                TrackedDetections {
                    kept: &extra.detections.items,
                    corners: &extra.subpixel.items,
                    refined: &extra_refined.corners.items,
                    rejected: &[],
                },
            );
            scratch_known
        }
        _ => &refined_corners.corners.items,
    };
    let mut front = track.lock_front()?;
    let SlicedFront { detector, .. } = &mut *front;
    let pixels = detector
        .coarse_new_detections_into(TrackedTagArgs { frame, level }, known, None, out)
        .map_err(node_error)?;
    drop(front);
    let (frame_width, frame_height) = frame_size(frame);
    let kept = detections_pool.fill::<Fault>(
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
    let rejected = rejected.fill::<Fault>(
        || Ok(RejectedMarkers::default()),
        |dst| {
            dst.items.clear();
            dst.items.extend_from_slice(&out.validated.rejected);
            Ok(())
        },
    )?;
    let refined = refined.fill::<Fault>(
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
    ) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), Fault> {
        let kept = self.detections.fill::<Fault>(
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
        let rejected = self.rejected.fill::<Fault>(
            || Ok(RejectedMarkers::default()),
            |dst| {
                dst.items.clear();
                dst.items.extend_from_slice(&out.validated.rejected);
                Ok(())
            },
        )?;
        let refined = self.refined.fill::<Fault>(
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

/// Full-resolution windows node state: the level source, the pass's
/// detections and the reused outputs (the search and decode chain,
/// `TrackedTagDetector::fine_windows_into`, are the group's detector's).
#[derive(Default)]
pub struct TrackFineWindowsState {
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
    id = "eidos:detectors.track_fine_windows",
    summary = "Tracked tag detection: full-resolution windows of the small tracks the level does not read",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        port(name = full_frame, type_key = "styx:framelease"),
        "detections",
        "rejected",
        "refined_corners"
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
    state: &mut TrackFineWindowsState,
    ctx: &Ctx,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), Fault> {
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
        (Some(windows), _) => Some(windows),
        (None, Some(_)) if tracker.plan().full_search.is_some() => {
            if tracker.fill_predicted_rois() == 0 {
                return Ok((detections, rejected, refined_corners));
            }
            None
        }
        _ => return Ok((detections, rejected, refined_corners)),
    };
    let TrackFineWindowsState {
        source,
        out,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    load_output(out, &detections, &rejected, &refined_corners);
    let mut front = track.lock_front()?;
    let SlicedFront {
        detector,
        slices,
        sliced,
        ..
    } = &mut *front;
    let (pixels, added) = match tracked {
        // A tracked pass: the marked tracks' windows on the frame, then
        // the ones that read nothing on the level.
        Some(windows) => {
            let (level, _) = source
                .select(
                    &shared_frame,
                    windows.pyramid_level,
                    windows.downscale_missing,
                )
                .map_err(node_error)?;
            // A sliced frame: the frame windows searched as their rows
            // arrived.
            let slices = sliced.then_some(slices);
            let (fine_pixels, level_pixels, added) = detector
                .fine_tracked_into(
                    TrackedTagArgs { frame, level },
                    &tracker,
                    windows.full_mask,
                    slices,
                    out,
                )
                .map_err(node_error)?;
            (fine_pixels + level_pixels, added)
        }
        // A full search: the predicted windows the search did not read.
        None => detector
            .fine_windows_into(frame, &tracker, false, FINE_FULL_SEARCH_MAX_AREA, out)
            .map_err(node_error)?,
    };
    drop(front);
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

/// Full-resolution band node state: the level source, the band's detections
/// and the reused outputs (the band search and decode chain,
/// `TrackedTagDetector::fine_band_into`, which keeps the band due next, are
/// the group's detector's).
#[derive(Default)]
pub struct TrackFineBandState {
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
    id = "eidos:detectors.track_fine_band",
    summary = "Tracked tag detection: one full-resolution band of the frame on a light tracked frame",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        "second_pass"
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackFineBandState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn track_fine_band(
    frame: Arc<FrameLease>,
    track: &TrackState,
    windows: &TrackWindows,
    second_pass: Option<bool>,
    state: &mut TrackFineBandState,
    ctx: &Ctx,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    Fault,
> {
    // A sliced frame is read once complete.
    wait_complete(&frame)?;
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    if track.lock()?.plan().full_search.is_some() || second_pass.unwrap_or(false) {
        return Ok((None, None, None));
    }
    let TrackFineBandState {
        source,
        out,
        outputs,
        telemetry,
    } = state;
    let start = telemetry.start();
    let (level, _) = source
        .select(
            &shared_frame,
            windows.pyramid_level,
            windows.downscale_missing,
        )
        .map_err(node_error)?;
    let frame_dims = (windows.frame_width, windows.frame_height);
    let level_size = frame_size(level);
    // The coarse pass takes the frame when it is due and has room
    // (`detectors.track_coarse`); the band waits.
    let coarse_runs = track.coarse_due.load(Ordering::Relaxed)
        && coarse_fits(&windows.windows, frame_dims, level_size);
    if coarse_runs || !fine_band_fits(&windows.windows, frame_dims, level_size) {
        return Ok((None, None, None));
    }
    // A sliced frame: the band searched as its rows arrived.
    let mut front = track.lock_front()?;
    let SlicedFront {
        detector,
        slices,
        sliced,
        ..
    } = &mut *front;
    let (_, pixels) = detector
        .fine_band_into(frame, sliced.then_some(slices), out)
        .map_err(node_error)?;
    drop(front);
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
    id = "eidos:detectors.track_update",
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
        port(name = full_frame, type_key = "styx:framelease"),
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
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), Fault> {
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
            track
                .coarse_due
                .store(track.coarse_pass.load(Ordering::Relaxed), Ordering::Relaxed);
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
        (false, Some(kept), Some(rejected), Some(refined))
            if !kept.detections.items.is_empty() || !rejected.items.is_empty() =>
        {
            Some((kept, rejected, refined))
        }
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
            let merged = detections_pool.fill::<Fault>(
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
            let merged_rejected = rejected_pool.fill::<Fault>(
                || Ok(RejectedMarkers::default()),
                |out| {
                    out.items.clear();
                    out.items.extend_from_slice(rejected_scratch);
                    Ok(())
                },
            )?;
            let merged_refined = refined_pool.fill::<Fault>(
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
