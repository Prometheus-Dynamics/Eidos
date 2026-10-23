//! The public types of the live mapper.
//!
//! Frame conventions used throughout:
//! - `reference_from_camera` is an [`Se3Transform`] mapping points in the
//!   camera frame to the reference frame: `p_ref = R * p_cam + t`. The
//!   camera frame is the calibration's: `x` right, `y` down, `z` forward
//!   (the optical axis), in metres.
//! - [`Se3Transform::rotation`] is a row-major 3x3 matrix; the translation
//!   is in metres.
//! - Covariances are 6x6 in the order `[rx, ry, rz, tx, ty, tz]`: the
//!   rotation increment about each axis in radians, then the translation in
//!   metres, in the frame of the pose they describe (the reference frame).
//! - [`PoseSigma`] is the same uncertainty as standard deviations: metres
//!   for the position, degrees for the rotation's three axes.
//! - Timestamps are `t_ns`: nanoseconds on the caller's clock, carried on
//!   every frame and never interpreted by the mapper.
//! - Pixels: `u` right, `v` down, pixel centres at integer coordinates.
//! - Frame indices count the frames given to [`crate::LiveMapper::process`],
//!   from 0.

use eidos_calibration::{CameraCalibration, KnownTagPoses, Point3, Se3Transform};
use eidos_estimation::PoseSigma;

/// Errors from the mapper and the calibrator.
///
/// Every payload is a message, so the error is `Send + Sync`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    /// The caller gave a frame or option the mapper cannot use (a grey view
    /// of the wrong size, a stride shorter than the width). Recoverable.
    InvalidInput(String),
    /// The calibration could not be fitted from the frames given (too few
    /// tag views, a singular fit). Recoverable: give it more frames.
    Calibration(String),
    /// A primitive failed inside a frame, or an internal invariant broke.
    /// Not recoverable: the mapper's state may be inconsistent, so drop it.
    Internal(String),
}

impl MapError {
    /// `true` when the frame is skipped and the mapper stays valid: the
    /// next frame can be processed normally. `false` for [`MapError::Internal`],
    /// after which the mapper should be discarded.
    pub fn is_recoverable(&self) -> bool {
        !matches!(self, Self::Internal(_))
    }

    pub(crate) fn internal(error: impl std::fmt::Display) -> Self {
        Self::Internal(error.to_string())
    }
}

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(m) => write!(f, "invalid input: {m}"),
            Self::Calibration(m) => write!(f, "calibration: {m}"),
            Self::Internal(m) => write!(f, "internal: {m}"),
        }
    }
}

impl std::error::Error for MapError {}

/// Settings of the tracker: the image front end and the detector.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackerConfig {
    /// Tag family the internal detector looks for (used when a frame has no
    /// external detections).
    pub dictionary: eidos_aruco::ArucoDictionaryKind,
    /// Lucas-Kanade window size (pixels, OpenCV's `winSize`).
    pub lk_window: u32,
    /// Pyramid levels of the Lucas-Kanade tracker.
    pub lk_levels: u8,
    /// Tracked points kept alive; the corners detected to top them up.
    pub target_tracks: usize,
    pub max_corners: u32,
}

impl Default for TrackerConfig {
    /// The defaults the replay has always used: 36h11 tags, 11x11 windows
    /// over 4 levels, about 250 tracks.
    fn default() -> Self {
        Self {
            dictionary: eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
            lk_window: 11,
            lk_levels: 4,
            target_tracks: 250,
            max_corners: 450,
        }
    }
}

/// Frame-independent settings of a mapper.
#[derive(Clone, Debug, PartialEq)]
pub struct MapperConfig {
    /// Side of the tags, in metres (the outer black border's side).
    pub tag_size_m: f64,
    /// Image size in pixels. Every frame must have it.
    pub width: usize,
    pub height: usize,
    /// A known tag layout, in the reference frame the caller wants outputs
    /// in. Once two placed tags match layout tags, the map is aligned to
    /// it (see [`AlignmentState`]). `None`: the world is the first reliable
    /// tag.
    pub reference: Option<KnownTagPoses>,
    /// The tracker's knobs.
    pub tracker: TrackerConfig,
    /// The rig's offset from the camera: `rig_from_camera` maps camera
    /// coordinates to rig coordinates. `None`: the rig is the camera.
    pub rig_from_camera: Option<Se3Transform>,
    /// Frames `A..=B` whose candidate evidence is recorded in the run
    /// record (a debugging aid; empty by default).
    pub evidence_ranges: Vec<(usize, usize)>,
    /// Refine the camera's intrinsics and lens during the map optimization,
    /// from the keyframes chosen by spread (prototype; off by default).
    pub online_calibration: bool,
    /// The map work's time per frame, in microseconds. `None` (the default):
    /// the map work runs in full inside each frame. `Some(us)`: it is cut into
    /// steps (one bundle-adjustment iteration, one keyframe's commit) and each
    /// frame runs steps until `us` are spent; the rest waits for the next
    /// frame. [`FrameOutput::pending_map`] counts the steps still waiting.
    pub map_budget_us: Option<u64>,
    /// The chain's per-frame uncertainty, 1 sigma, in radians: each posed
    /// frame adds this step to a random walk of the chain's error, and a tag
    /// placed at frame `f` carries the walk up to `f` as its placement
    /// covariance (see [`TagRecord::covariance`]). The step is a right
    /// perturbation of the frame's camera pose, so it enters the walk through
    /// that pose's adjoint. 0 leaves the tag's fit alone. A dead-reckoning
    /// model: the mapper cannot see its own drift.
    pub placement_step_rad: f64,
    /// The same per-frame step in metres (translation), in the camera frame.
    pub placement_step_m: f64,
}

impl MapperConfig {
    /// The simple path: tags of `tag_size_m`, `width x height` frames, the
    /// default tracker, no known layout.
    pub fn new(tag_size_m: f64, width: usize, height: usize) -> Self {
        Self {
            tag_size_m,
            width,
            height,
            reference: None,
            tracker: TrackerConfig::default(),
            rig_from_camera: None,
            evidence_ranges: Vec::new(),
            online_calibration: false,
            map_budget_us: None,
            placement_step_rad: DEFAULT_PLACEMENT_STEP_RAD,
            placement_step_m: DEFAULT_PLACEMENT_STEP_M,
        }
    }
}

/// The default per-frame placement step, in the camera frame: 2 mm and 0.6
/// mrad. Chosen on the test video: the step under which the two late tags
/// (placed at frames 960 and 1141, 13.6-15.3 cm off) are covered at 1.5-1.8
/// sigma, without making the early tags or the multi-tag NEES wildly
/// conservative (see the CHANGELOG for the table). The poses do not depend on it.
pub const DEFAULT_PLACEMENT_STEP_M: f64 = 0.002;
/// See [`DEFAULT_PLACEMENT_STEP_M`].
pub const DEFAULT_PLACEMENT_STEP_RAD: f64 = 0.0006;

/// The result of a self-calibration from tag views.
#[derive(Clone, Debug, PartialEq)]
pub struct SelfCalibration {
    pub calibration: CameraCalibration,
    /// RMS reprojection error of the fit over every corner, in pixels.
    pub rms_px: f64,
    /// Tag views the fit used.
    pub views: usize,
    /// Frames the calibrator observed.
    pub frames: usize,
}

/// The uncertainty of an estimated calibration. A placeholder until
/// `eidos-calibration` exposes its parameter covariance; it is always `None`
/// in [`CalibrationInfo`] for now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalibrationUncertainty {}

/// The camera a mapper runs with.
#[derive(Clone, Debug, PartialEq)]
pub enum CameraSetup {
    /// A calibration known beforehand (a file, a previous run).
    Known(CameraCalibration),
    /// A calibration estimated from the opening frames with
    /// [`crate::TagCalibrator`]. Reported as `estimated`.
    Estimated(SelfCalibration),
}

/// Where the camera's calibration came from, for display and saving.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CalibrationInfo {
    /// `true` when the mapper estimated it from frames it was given.
    pub estimated: bool,
    pub rms_px: f64,
    /// Tag views and frames the estimate used (0 for a known calibration).
    pub views: usize,
    pub frames: usize,
    /// The parameters' uncertainty, once the calibration reports one.
    pub uncertainty: Option<CalibrationUncertainty>,
}

impl CameraSetup {
    /// The calibration the mapper uses.
    pub fn calibration(&self) -> CameraCalibration {
        match self {
            Self::Known(c) => *c,
            Self::Estimated(s) => s.calibration,
        }
    }

    /// Provenance of the calibration.
    pub fn info(&self) -> CalibrationInfo {
        match self {
            Self::Known(_) => CalibrationInfo::default(),
            Self::Estimated(s) => CalibrationInfo {
                estimated: true,
                rms_px: s.rms_px,
                views: s.views,
                frames: s.frames,
                uncertainty: None,
            },
        }
    }
}

/// One grey frame: 8-bit, row-major. Row `y` starts at `y * stride` and its
/// first `width` bytes are the pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GreyView<'a> {
    pub data: &'a [u8],
    pub width: usize,
    pub height: usize,
    /// Bytes from one row's start to the next (at least `width`).
    pub stride: usize,
}

impl GreyView<'_> {
    /// Checks the view's size and stride against its data.
    pub fn validate(&self) -> Result<(), MapError> {
        if self.width == 0 || self.height == 0 {
            return Err(MapError::InvalidInput("empty frame".into()));
        }
        if self.stride < self.width {
            return Err(MapError::InvalidInput(format!(
                "stride {} is shorter than width {}",
                self.stride, self.width
            )));
        }
        let needed = self.stride * (self.height - 1) + self.width;
        if self.data.len() < needed {
            return Err(MapError::InvalidInput(format!(
                "{} bytes given, {needed} needed for {}x{} at stride {}",
                self.data.len(),
                self.width,
                self.height,
                self.stride
            )));
        }
        Ok(())
    }
}

/// A pose known from outside the images, at one time: the rig's pose in the
/// reference frame, with its covariance (`[rx, ry, rz, tx, ty, tz]`, as for
/// [`PoseEstimate::covariance`]). The caller's sensor layer makes it; the
/// mapper uses it as a prior on the pose at `t_ns`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PosePrior {
    pub t_ns: i64,
    pub reference_from_rig: Se3Transform,
    pub covariance: [[f64; 6]; 6],
}

/// The motion between two times, from outside the images: the rig's pose at
/// `t1_ns` in the rig's frame at `t0_ns` (`rig0_from_rig1`), with its
/// covariance. Accepted in v1 and passed through unused (see the crate docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelativeMotion {
    pub t0_ns: i64,
    pub t1_ns: i64,
    pub rig0_from_rig1: Se3Transform,
    pub covariance: [[f64; 6]; 6],
}

/// One frame given to the mapper. Build it with [`FrameInput::new`] and the
/// `with_*` methods; it is `#[non_exhaustive]` so new inputs can be added.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct FrameInput<'a> {
    /// Capture time, nanoseconds: the frame's mid-exposure on the caller's
    /// CLOCK_MONOTONIC. The mapper never interprets it except to order
    /// constraints against frames.
    pub t_ns: i64,
    /// The frame. Its size must match [`MapperConfig`]'s `width x height`.
    pub grey: GreyView<'a>,
    /// Tags seen in this frame, from the caller's detector: the detector's
    /// own output (its validated detections and their refined corners, in the
    /// detector's marker order). `None` runs the mapper's own detector.
    pub tags: Option<&'a eidos_detectors::aruco::TrackedTagOutput>,
    /// Optional coarser levels of the frame (half size each, as strided
    /// views, finest first) for the tracker to use instead of building its
    /// own pyramid. Accepted; the tracker builds its pyramid until it can use
    /// these.
    pub pyramid: Option<&'a [GreyView<'a>]>,
    /// Pose priors whose time is this frame's (or earlier, and not yet used).
    pub pose_priors: &'a [PosePrior],
    /// Relative motions ending at this frame. Accepted and passed through in
    /// v1: the mapper does not use them yet.
    pub relative_motions: &'a [RelativeMotion],
}

impl<'a> FrameInput<'a> {
    /// A frame with the mapper's own detector and no constraints.
    pub fn new(t_ns: i64, grey: GreyView<'a>) -> Self {
        Self {
            t_ns,
            grey,
            tags: None,
            pyramid: None,
            pose_priors: &[],
            relative_motions: &[],
        }
    }

    /// The caller's tag detections for this frame (`Some(&TrackedTagOutput::default())`
    /// says no tag is in view).
    pub fn with_tags(mut self, tags: &'a eidos_detectors::aruco::TrackedTagOutput) -> Self {
        self.tags = Some(tags);
        self
    }

    /// Coarser pyramid levels of the frame, finest first.
    pub fn with_pyramid(mut self, levels: &'a [GreyView<'a>]) -> Self {
        self.pyramid = Some(levels);
        self
    }

    /// Pose priors for this frame.
    pub fn with_pose_priors(mut self, priors: &'a [PosePrior]) -> Self {
        self.pose_priors = priors;
        self
    }

    /// Relative motions ending at this frame.
    pub fn with_relative_motion(mut self, motions: &'a [RelativeMotion]) -> Self {
        self.relative_motions = motions;
        self
    }
}

/// Tracking state of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackingState {
    /// No pose yet: waiting for the first clear tag view.
    Bootstrapping,
    /// Posed from tags and/or features.
    Tracking,
    /// No evidence this frame; the motion prediction is carried.
    Coasting,
    /// No pose and no usable prediction.
    Lost,
    /// Posed again after losing the camera, from features or tags.
    Relocalized,
}

/// The state and why it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub state: TrackingState,
    /// A short reason: how the pose was found, or why there is none.
    pub reason: &'static str,
}

/// How the map relates to the known layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlignmentState {
    /// `true` once at least two placed tags agree on a reference frame.
    /// Without a layout the map is its own reference: `false`, and the
    /// world is the first reliable tag.
    pub aligned: bool,
    /// Placed tags that are in the layout.
    pub matched_tags: usize,
    /// Largest distance, metres, between a matched tag's centre in the
    /// reference frame and its layout position.
    pub residual_m: f64,
}

/// One scored pose hypothesis for a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Hypothesis {
    /// `reference_from_camera` of this hypothesis.
    pub pose: Se3Transform,
    /// Its share of the hypotheses' likelihood (the weights sum to 1).
    pub weight: f64,
    pub rms_px: f64,
    /// Correspondences the hypothesis kept.
    pub kept: usize,
    /// How it was found (`"prediction"`, `"tags"`, `"relocalized"`, ...).
    pub source: &'static str,
}

/// The rig's pose, when the mapper knows the rig's offset from the camera.
///
/// The covariance is the camera's: the offset is fixed, and the covariance
/// is a left perturbation in the reference frame, which a fixed offset on
/// the right does not change.
#[derive(Clone, Debug, PartialEq)]
pub struct RigPose {
    /// `reference_from_rig = reference_from_camera * camera_from_rig`.
    pub reference_from_rig: Se3Transform,
    pub covariance: [[f64; 6]; 6],
}

/// The pose of one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseEstimate {
    /// `reference_from_camera`, in the reference frame.
    pub reference_from_camera: Se3Transform,
    /// The covariance of `reference_from_camera`, 6x6 as described in the
    /// module docs (`[rx, ry, rz, tx, ty, tz]`, the reference frame). An
    /// unknown covariance is the loud default of a 1 m and 90 deg sigma.
    /// It includes the mapper's floor for the map's rigid error (0.3 deg
    /// and 1 cm, added in the map frame before the reference export).
    pub covariance: [[f64; 6]; 6],
    /// The same uncertainty as standard deviations.
    pub sigma: PoseSigma,
    /// How the pose was found and what it used.
    pub source: &'static str,
    pub rms_px: f64,
    /// Tracked points the pose used.
    pub points: usize,
    /// The candidate poses the frame scored, the committed one first when
    /// there were two or more (empty for a frame with one candidate).
    pub hypotheses: Vec<Hypothesis>,
    /// Index into `hypotheses` of the chosen pose.
    pub chosen: usize,
    /// Why that pose was chosen (empty when there was no choice).
    pub why: String,
    /// The rig's pose, when the rig's offset is configured.
    pub rig: Option<RigPose>,
}

/// A packed set of map points, one row per point, in structure-of-arrays form.
///
/// Positions are `f32` to halve the size of a snapshot or a delta; the run
/// record keeps `f64` (see `MapRun` in the mapper).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointBuffer {
    /// Stable point ids, ascending in a snapshot.
    pub ids: Vec<u32>,
    /// Positions in the reference frame, three values per point (`x, y, z`).
    pub xyz: Vec<f32>,
    /// Window observations counted at the last bundle adjustment that saw the
    /// point (saturating at `u16::MAX`).
    pub observations: Vec<u16>,
    /// Grey level at the first sighting.
    pub grey: Vec<u8>,
}

impl PointBuffer {
    /// Number of points.
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// `true` when the buffer holds no point.
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Inserts or replaces the row of point `id`, keeping ids ascending.
    pub(crate) fn upsert(&mut self, id: u32, xyz: [f32; 3], observations: u16, grey: u8) {
        match self.ids.binary_search(&id) {
            Ok(i) => {
                self.xyz[3 * i..3 * i + 3].copy_from_slice(&xyz);
                self.observations[i] = observations;
                self.grey[i] = grey;
            }
            Err(i) => {
                self.ids.insert(i, id);
                self.xyz.splice(3 * i..3 * i, xyz);
                self.observations.insert(i, observations);
                self.grey.insert(i, grey);
            }
        }
    }

    /// Removes the row of point `id`, if present.
    pub(crate) fn remove(&mut self, id: u32) {
        if let Ok(i) = self.ids.binary_search(&id) {
            self.ids.remove(i);
            self.xyz.drain(3 * i..3 * i + 3);
            self.observations.remove(i);
            self.grey.remove(i);
        }
    }
}

/// A map point, in the reference frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointRecord {
    /// Stable id: the point's index in the mapper's point table.
    pub id: usize,
    pub p: Point3,
    /// Grey level at its first sighting.
    pub grey: u8,
    /// Frame index that created it.
    pub created: usize,
}

/// A tag's pose in the reference frame (`reference_from_tag`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagRecord {
    pub id: u32,
    pub pose: Se3Transform,
    /// Frame index that placed it.
    pub placed: usize,
    /// The placement error of `pose`: the 6x6 covariance of its left
    /// perturbation in the reference frame (rotation radians first, then
    /// translation metres), the convention of [`PoseEstimate::covariance`].
    /// It is the uncertainty of the tag's pose itself, not of the detection:
    /// the placing sightings' pose uncertainty, accumulated over the frames
    /// the map has walked since its start. The tag that defines the map frame
    /// is zero. Feed it to a layout as the tag's placement covariance
    /// (`eidos_calibration::KnownTag::placement`) and the uncertainty
    /// survives the round trip.
    pub covariance: [[f64; 6]; 6],
}

/// A frame's pose in the trajectory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PosedFrame {
    pub frame: usize,
    /// `reference_from_camera`.
    pub pose: Se3Transform,
    /// Its standard deviations (position in metres, rotation in degrees).
    pub sigma: PoseSigma,
    /// Whether the frame is a keyframe.
    pub keyframe: bool,
}

/// One keyframe moved by a loop correction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyframeMove {
    pub frame: usize,
    pub from: Se3Transform,
    pub to: Se3Transform,
    /// Scale of the chain at this keyframe after the correction (1 for a
    /// metric map).
    pub scale: f64,
}

/// A loop closure: the chain from the last tag view to this frame, corrected
/// so its end matches the tags.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopCorrection {
    /// Frame of the last tag view the chain starts from.
    pub from: usize,
    /// The closing frame.
    pub to: usize,
    /// Distance between the motion's pose and the tags' pose, metres.
    pub miss_m: f64,
    /// The chain's keyframes (and the closing frame), with what moved.
    pub moved: Vec<KeyframeMove>,
}

/// Map changes since the last `process` call.
///
/// Every record is a full new value in the reference frame, so applying the
/// deltas in order to a [`MapSnapshot`] (see [`MapSnapshot::apply`])
/// reproduces [`crate::LiveMapper::snapshot`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapDelta {
    /// Sequence number of this delta within its run: 1, 2, ... (one per
    /// `process` call, empty or not).
    pub seq: u64,
    /// Random id of the mapper instance that made the delta. Deltas from
    /// another run must not be applied to this one.
    pub run_id: u64,
    /// Shown points that are new or changed.
    pub points: PointBuffer,
    /// Ids of points that were shown and no longer are (culled, or no longer
    /// well constrained).
    pub removed_point_ids: Vec<u32>,
    /// Keyframes added, in order.
    pub new_keyframes: Vec<usize>,
    /// Trajectory entries that are new or whose pose or sigma changed,
    /// including keyframes moved by bundle adjustment, map optimization and
    /// loop corrections. A change of the reference frame re-sends all of them.
    pub poses: Vec<PosedFrame>,
    /// Tags placed or moved.
    pub tags: Vec<TagRecord>,
    /// Loop corrections applied.
    pub loop_corrections: Vec<LoopCorrection>,
}

impl MapDelta {
    pub(crate) fn clear(&mut self) {
        self.points = PointBuffer::default();
        self.removed_point_ids.clear();
        self.new_keyframes.clear();
        self.poses.clear();
        self.tags.clear();
        self.loop_corrections.clear();
    }

    /// Whether the delta carries no change.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
            && self.removed_point_ids.is_empty()
            && self.new_keyframes.is_empty()
            && self.poses.is_empty()
            && self.tags.is_empty()
            && self.loop_corrections.is_empty()
    }
}

/// What `process` returns for one frame. Borrows the mapper's delta and
/// stage log: consume it before the next call, or copy what you keep.
#[derive(Debug)]
pub struct FrameOutput<'a> {
    pub frame: usize,
    pub t_ns: i64,
    pub status: Status,
    /// The pose of this frame, if it has one.
    pub pose: Option<PoseEstimate>,
    /// The calibration the mapper runs with.
    pub calibration: CalibrationInfo,
    /// The map's alignment to the reference frame.
    pub alignment: AlignmentState,
    /// Per-stage timings of this frame, in milliseconds, in the order the
    /// stages ran (a stage that did not run is absent).
    pub stage_ms: &'a [(&'static str, f64)],
    /// Total time in `process`, milliseconds.
    pub total_ms: f64,
    /// The part of `total_ms` spent on map work: window bundle adjustment,
    /// point triangulation, tag-map optimization and loop correction. Map
    /// work runs inside `process` today and can take about 14 ms per frame on
    /// the CM5 in a bad frame; the frame path is `total_ms - map_ms`.
    pub map_ms: f64,
    /// Map work steps still waiting after this frame (always zero without a
    /// [`MapperConfig::map_budget_us`]).
    pub pending_map: usize,
    /// Map changes this frame.
    pub delta: &'a MapDelta,
}

/// The whole map at one moment, in the reference frame: plain data, cheap to
/// produce (a copy of the map), and equal to the map that the deltas build.
#[derive(Clone, Debug, PartialEq)]
pub struct MapSnapshot {
    /// The last delta sequence number this snapshot includes (0: none).
    pub seq: u64,
    pub run_id: u64,
    pub calibration: CalibrationInfo,
    pub camera: CameraCalibration,
    pub tag_size_m: f64,
    pub alignment: AlignmentState,
    /// Every posed frame, by frame index.
    pub trajectory: Vec<PosedFrame>,
    /// Keyframe frame indices, ascending.
    pub keyframes: Vec<usize>,
    /// Shown points, by id.
    pub points: PointBuffer,
    /// Tags, by id.
    pub tags: Vec<TagRecord>,
}

impl MapSnapshot {
    /// An empty map for `camera`, to apply deltas to.
    pub fn empty(calibration: CalibrationInfo, camera: CameraCalibration, tag_size_m: f64) -> Self {
        Self {
            seq: 0,
            run_id: 0,
            calibration,
            camera,
            tag_size_m,
            alignment: AlignmentState {
                aligned: false,
                matched_tags: 0,
                residual_m: 0.0,
            },
            trajectory: Vec::new(),
            keyframes: Vec::new(),
            points: PointBuffer::default(),
            tags: Vec::new(),
        }
    }

    /// Applies one frame's deltas. Costs one binary search per record.
    pub fn apply(&mut self, delta: &MapDelta) {
        self.seq = delta.seq;
        self.run_id = delta.run_id;
        for p in &delta.poses {
            match self.trajectory.binary_search_by_key(&p.frame, |t| t.frame) {
                Ok(i) => self.trajectory[i] = *p,
                Err(i) => self.trajectory.insert(i, *p),
            }
        }
        for &f in &delta.new_keyframes {
            if let Err(i) = self.keyframes.binary_search(&f) {
                self.keyframes.insert(i, f);
            }
        }
        let points = &delta.points;
        for (row, &id) in points.ids.iter().enumerate() {
            let xyz = [
                points.xyz[3 * row],
                points.xyz[3 * row + 1],
                points.xyz[3 * row + 2],
            ];
            self.points
                .upsert(id, xyz, points.observations[row], points.grey[row]);
        }
        for &id in &delta.removed_point_ids {
            self.points.remove(id);
        }
        for t in &delta.tags {
            match self.tags.binary_search_by_key(&t.id, |q| q.id) {
                Ok(i) => self.tags[i] = *t,
                Err(i) => self.tags.insert(i, *t),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_delta_changes_nothing() {
        let mut d = MapDelta::default();
        assert!(d.is_empty());
        d.new_keyframes.push(0);
        assert!(!d.is_empty());
    }

    #[test]
    fn only_internal_errors_are_fatal() {
        assert!(MapError::InvalidInput("x".into()).is_recoverable());
        assert!(MapError::Calibration("x".into()).is_recoverable());
        assert!(!MapError::Internal("x".into()).is_recoverable());
    }

    #[test]
    fn grey_view_checks_stride_and_length() {
        let data = vec![0u8; 100];
        let ok = GreyView {
            data: &data,
            width: 8,
            height: 10,
            stride: 10,
        };
        assert!(ok.validate().is_ok());
        let short = GreyView {
            data: &data,
            width: 8,
            height: 10,
            stride: 16,
        };
        assert!(short.validate().is_err());
        let narrow = GreyView {
            data: &data,
            width: 8,
            height: 10,
            stride: 4,
        };
        assert!(narrow.validate().is_err());
    }
}
