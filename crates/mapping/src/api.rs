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
//! - The reference frame has no defined up axis: without a known layout it
//!   is the first reliable tag's frame (`z` the tag's normal), with a layout
//!   the layout's. A consumer that needs a "yaw" takes the rotation about the
//!   reference frame's `z` axis (`rotation_deg[2]`, covariance index `rz`),
//!   which is vertical only when the caller's layout puts `z` up.
//! - Timestamps are `t_ns`: nanoseconds on the caller's clock, carried on
//!   every frame and never interpreted by the mapper.
//! - Pixels: `u` right, `v` down, pixel centres at integer coordinates.
//! - Frame indices count the frames given to [`crate::LiveMapper::process`],
//!   from 0.

use eidos_core::FrameRef;
use eidos_frame::BorrowedLuma;
use std::collections::HashMap;
use std::hash::Hash;

use eidos_calibration::{
    CameraCalibration, KnownTagPoses, PixelCoordinate, Point3, RotationMatrix3, Se3Transform,
    Sim3Transform, Translation3,
};
use eidos_estimation::PoseSigma;

use crate::held::MapFrame;
use crate::mapper::TrajectoryRecord;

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
    /// that pose's adjoint. A dead-reckoning model: the mapper cannot see its
    /// own drift. A step that is not positive and finite (0 included) means
    /// [`DEFAULT_PLACEMENT_STEP_RAD`]: a chain never has zero drift (see
    /// [`MapperConfig::placement_step`]).
    pub placement_step_rad: f64,
    /// The same per-frame step in metres (translation), in the camera frame.
    /// A step that is not positive and finite means
    /// [`DEFAULT_PLACEMENT_STEP_M`].
    pub placement_step_m: f64,
}

impl MapperConfig {
    /// The per-frame placement step the mapper uses, radians then metres:
    /// [`Self::placement_step_rad`] and [`Self::placement_step_m`], each
    /// replaced by its default when it is not positive and finite.
    pub fn placement_step(&self) -> (f64, f64) {
        let or_default = |value: f64, default: f64| {
            if value.is_finite() && value > 0.0 {
                value
            } else {
                default
            }
        };
        (
            or_default(self.placement_step_rad, DEFAULT_PLACEMENT_STEP_RAD),
            or_default(self.placement_step_m, DEFAULT_PLACEMENT_STEP_M),
        )
    }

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
/// conservative (see the CHANGELOG for the table). The poses depend on it
/// through the placement covariances (the tags' weights and gates).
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
    /// The checks the fit passed (see `TagCalibrator`).
    pub quality: FitQuality,
}

/// The fit's quality, as the self-calibration's checks see it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FitQuality {
    /// The larger of the fx and fy sigmas over the focal length.
    pub focal_sigma: f64,
    /// `|fx - fy|` over the larger focal length.
    pub focal_asymmetry: f64,
    /// Held-out reprojection error of the chosen model, pixels.
    pub held_out_px: f64,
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
    /// Accepted refits of the self-calibration so far (0 after the first fit,
    /// and for a known calibration).
    pub revision: u32,
    /// True once the self-calibration needs no further refit and its latest
    /// fit passed every check (never for a refused fit).
    pub converged: bool,
    /// The image size the intrinsics are for: the size of the frames the
    /// mapper runs on (0 until a frame is seen).
    pub width: usize,
    pub height: usize,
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
                revision: 0,
                converged: false,
                width: 0,
                height: 0,
            },
        }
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

/// The pixels of one [`FrameInput`].
pub enum FrameSource<'a> {
    /// The caller's frame, read in place for the tick (see [`FrameInput::new`]).
    Frame(FrameRef<'a>),
    /// A frame the mapper holds past the tick, read in place (see
    /// [`FrameInput::held`]).
    Held(MapFrame),
    /// A grey view the mapper copies (see [`FrameInput::copied`]).
    CopyOf(BorrowedLuma<'a>),
}

/// A half-size level of the frame offered to the mapper (see
/// [`FrameInput::half`]).
#[derive(Clone, Copy)]
pub struct HalfLevel<'a> {
    pub level: FrameRef<'a>,
    /// The caller vouches that `level` is the frame's 2x2 box reduction, so
    /// the sampled check is skipped.
    pub trusted: bool,
}

/// One frame given to the mapper. Build it with [`FrameInput::new`] and the
/// `with_*` methods; it is `#[non_exhaustive]` so new inputs can be added.
#[non_exhaustive]
pub struct FrameInput<'a> {
    /// Capture time, nanoseconds: the frame's mid-exposure on the caller's
    /// CLOCK_MONOTONIC. The mapper never interprets it except to order
    /// constraints against frames.
    pub t_ns: i64,
    /// The frame. Its size must match [`MapperConfig`]'s `width x height`.
    pub frame: FrameSource<'a>,
    /// The frame given to the previous successful [`FrameInput`] of this
    /// mapper, which the tracker reads. The caller keeps it alive across the
    /// tick; `None` tracks nothing this frame. Unused by [`FrameInput::held`]
    /// and [`FrameInput::copied`] frames (the mapper holds the previous one
    /// itself).
    pub previous: Option<FrameRef<'a>>,
    /// The half-size level the tag detector and the map-guided search read:
    /// used when it is the frame's 2x2 box reduction (checked on sampled rows
    /// unless trusted), else built by the mapper. `None` offers the frame's
    /// own level 1 companion, checked. Unused by [`FrameInput::copied`] frames.
    pub half: Option<HalfLevel<'a>>,
    /// Tags seen in this frame, from the caller's detector: the detector's
    /// own output (its validated detections and their refined corners, in the
    /// detector's marker order). `None` runs the mapper's own detector.
    pub tags: Option<&'a eidos_detectors::aruco::TrackedTagOutput>,
    /// For a [`FrameInput::copied`] frame only: coarser levels of the frame
    /// (half size each, as strided views, finest first) for the tracker to
    /// use instead of building its own pyramid. Each level is used only when it is the 2x2 box reduction
    /// of the level above it (checked on sampled rows) unless
    /// `pyramid_trusted` is set; the first level that fails the check and
    /// every level after it are built by the mapper.
    pub pyramid: Option<&'a [BorrowedLuma<'a>]>,
    /// The caller vouches that `pyramid` is exact (the 2x2 box reduction
    /// above), so it is used without the sampled check. A provider with
    /// another filter (its own scaler) gives different output; judge it with
    /// the multi-seed gate.
    pub pyramid_trusted: bool,
    /// Pose priors whose time is this frame's (or earlier, and not yet used).
    pub pose_priors: &'a [PosePrior],
    /// Relative motions ending at this frame. Accepted and passed through in
    /// v1: the mapper does not use them yet.
    pub relative_motions: &'a [RelativeMotion],
}

impl<'a> FrameInput<'a> {
    /// A frame read in place, with the mapper's own detector and no
    /// constraints: an Eidos lease (`&FrameLease`) or any borrowed
    /// [`FrameRef`]. Nothing of it is copied per frame. The tracker reads the
    /// previous frame too: give it with [`Self::with_previous`] and keep it
    /// alive for the tick.
    ///
    /// The one copy on this path: with a map budget set
    /// ([`MapperConfig::map_budget_us`]), a commit the budget defers past the
    /// tick cannot keep a frame lent for one call, so it holds a copy of the
    /// frame's luma. [`Self::held`] never copies; a host feeding camera
    /// frames (a graph node included) uses it for every frame.
    pub fn new(t_ns: i64, frame: impl Into<FrameRef<'a>>) -> Self {
        Self::from_source(t_ns, FrameSource::Frame(frame.into()))
    }

    /// A frame the mapper holds past the tick, read in place: an Eidos lease,
    /// a share of a lease of any metadata, or a caller's [`FrameHolder`]
    /// (a frame of another build). The mapper keeps it as the next frame's
    /// previous frame (so [`FrameInput::previous`] is not used), and a
    /// commit the map budget leaves queued holds another share of it.
    /// Nothing of it is ever copied.
    ///
    /// [`FrameHolder`]: crate::FrameHolder
    pub fn held(t_ns: i64, frame: impl Into<MapFrame>) -> Self {
        Self::from_source(t_ns, FrameSource::Held(frame.into()))
    }

    /// For callers without a [`FrameLease`](eidos_core::FrameLease); copies the frame. The mapper
    /// then holds the copy as the next frame's previous frame. Prefer
    /// [`Self::new`].
    pub fn copied(t_ns: i64, grey: BorrowedLuma<'a>) -> Self {
        Self::from_source(t_ns, FrameSource::CopyOf(grey))
    }

    fn from_source(t_ns: i64, frame: FrameSource<'a>) -> Self {
        Self {
            t_ns,
            frame,
            previous: None,
            half: None,
            tags: None,
            pyramid: None,
            pyramid_trusted: false,
            pose_priors: &[],
            relative_motions: &[],
        }
    }

    /// The frame this mapper was last given (see [`FrameInput::previous`]).
    pub fn with_previous(mut self, previous: impl Into<FrameRef<'a>>) -> Self {
        self.previous = Some(previous.into());
        self
    }

    /// A half-size level of the frame, used if it passes the sampled box
    /// check (see [`FrameInput::half`]).
    pub fn with_half(mut self, level: impl Into<FrameRef<'a>>) -> Self {
        self.half = Some(HalfLevel {
            level: level.into(),
            trusted: false,
        });
        self
    }

    /// [`FrameInput::with_half`] for a level known to be the frame's 2x2 box
    /// reduction: no check.
    pub fn with_trusted_half(mut self, level: impl Into<FrameRef<'a>>) -> Self {
        self.half = Some(HalfLevel {
            level: level.into(),
            trusted: true,
        });
        self
    }

    /// The caller's tag detections for this frame (`Some(&TrackedTagOutput::default())`
    /// says no tag is in view).
    pub fn with_tags(mut self, tags: &'a eidos_detectors::aruco::TrackedTagOutput) -> Self {
        self.tags = Some(tags);
        self
    }

    /// Coarser pyramid levels of the frame, finest first. Used where each is
    /// the 2x2 box reduction of the one above (see [`FrameInput::pyramid`]).
    pub fn with_pyramid(mut self, levels: &'a [BorrowedLuma<'a>]) -> Self {
        self.pyramid = Some(levels);
        self.pyramid_trusted = false;
        self
    }

    /// [`FrameInput::with_pyramid`] without the exactness check (see
    /// [`FrameInput::pyramid_trusted`]).
    pub fn with_trusted_pyramid(mut self, levels: &'a [BorrowedLuma<'a>]) -> Self {
        self.pyramid = Some(levels);
        self.pyramid_trusted = true;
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
    /// `true` once a placed tag is in the layout: one such tag fixes the
    /// frame by its own pose (its pose error carries into the alignment's
    /// covariance), two or more by agreeing on it. Without a layout the map
    /// is its own reference: `false`, and the world is the first reliable tag.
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

/// A lone small or ambiguous tag's pose, output beside the main track.
///
/// The tag is not in the map: nothing from the frame enters the map, and the
/// main track has no pose for it (its status is `Coasting` or `Lost`, with
/// `reason` equal to `source`). The pose comes from the tag's own four corners
/// (both square-PnP solutions and the last weak pose as the anchor), and its
/// covariance carries the tag's rotation ambiguity: a small far tag is 4 to
/// 15 degrees off in rotation, which at 3 to 4 m is 30 to 100 cm of position.
/// A tag the detector saw in a frame: its id and its refined corners (pixel
/// centres), in the detector's corner order. For debugging and calibration
/// studies; the mapper's own use of them is unchanged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObservedTag {
    pub id: u32,
    pub corners: [PixelCoordinate; 4],
}

/// A feature track the mapper follows, as sighted in one frame (see
/// [`FrameOutput::tracked`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackedFeature {
    /// The track's id: stable for the track's life, so the same id in
    /// consecutive frames is the same image feature. Ids are given out by
    /// one counter per mapper as tracks start, and are not reused by later
    /// tracks until the counter wraps at `u32::MAX`.
    pub id: u32,
    /// The feature's pixel in this frame, in the full-size input image: the
    /// resolution the mapper runs at, and the pixel coordinates its
    /// calibration projects to (not a pyramid level's).
    pub u: f32,
    pub v: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WeakPose {
    /// `reference_from_camera`, in the reference frame.
    pub reference_from_camera: Se3Transform,
    /// Its covariance (reference frame, left perturbation, rotation first),
    /// as [`PoseEstimate::covariance`].
    pub covariance: [[f64; 6]; 6],
    /// The same uncertainty as standard deviations.
    pub sigma: PoseSigma,
    /// Why it is weak: `"lone small tag, not mapped"`,
    /// `"lone ambiguous tag, not mapped"`, or `"small tags, not mapped"`.
    pub source: &'static str,
    /// The tag it is posed from.
    pub tag: u32,
    /// The tag's side in pixels (the smallest, for several).
    pub side_px: f64,
    /// The angle between the tag's normal and the camera's optical axis, degrees.
    pub view_deg: f64,
    /// Reprojection error of the tag's corners, pixels.
    pub rms_px: f64,
    /// The rig's pose, when the rig's offset is configured (as
    /// [`PoseEstimate::rig`]: the covariance is the camera's).
    pub rig: Option<RigPose>,
}

/// What a committed pose rests on: the mapped tags in view, the tracked map
/// points, or both. Set from the correspondences the committed solve used,
/// not from the free-text [`PoseEstimate::source`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PoseFrom {
    /// Mapped tags' corners and no tracked map point (a bootstrap, a tag-only
    /// pose, a relocalization confirmed by tags).
    Tags,
    /// Mapped tags' corners and tracked map points together.
    TagsAndFeatures,
    /// Tracked map points alone, no mapped tag in view (feature tracking
    /// between tag views, a relocalization on features).
    Features,
}

/// The mapper's motion prediction of a coasting frame (see
/// [`FrameOutput::predicted`]): where the camera is expected to be, not a
/// measurement. It has no covariance and never enters the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PredictedPose {
    /// The predicted `reference_from_camera`, in the reference frame.
    pub reference_from_camera: Se3Transform,
    /// The predicted `reference_from_rig`, when the rig's offset is
    /// configured.
    pub rig: Option<Se3Transform>,
    /// Frames since the last committed pose (1 on the first frame without
    /// one).
    pub frames_since_pose: usize,
}

/// The pose of one frame.
#[derive(Debug, PartialEq)]
pub struct PoseEstimate {
    /// `reference_from_camera`, in the reference frame.
    pub reference_from_camera: Se3Transform,
    /// The covariance of `reference_from_camera`, 6x6 as described in the
    /// module docs (`[rx, ry, rz, tx, ty, tz]`, the reference frame). An
    /// unknown covariance is the loud default of a 1 m and 90 deg sigma.
    /// It includes the mapper's floor for the map's rigid error (0.3 deg
    /// and 1 cm, added in the map frame before the reference export), and,
    /// on a frame that sees no mapped tag, the 0.2 m translation floor of a
    /// pose carried by the map's points alone.
    pub covariance: [[f64; 6]; 6],
    /// The same uncertainty as standard deviations.
    pub sigma: PoseSigma,
    /// What the pose rests on (tags, features or both).
    pub pose_from: PoseFrom,
    /// How the pose was found and what it used. A lone small or ambiguous tag
    /// that the mapper does not map yet is posed from its own corners, with
    /// source `"lone small tag, not mapped"`, `"lone ambiguous tag, not
    /// mapped"` or `"small tags, not mapped"` (the tags are not in the map;
    /// the covariance carries the tag's rotation ambiguity).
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

/// `clone_from` keeps the hypotheses' and the reason's storage.
impl Clone for PoseEstimate {
    fn clone(&self) -> Self {
        Self {
            reference_from_camera: self.reference_from_camera,
            covariance: self.covariance,
            sigma: self.sigma,
            pose_from: self.pose_from,
            source: self.source,
            rms_px: self.rms_px,
            points: self.points,
            hypotheses: self.hypotheses.clone(),
            chosen: self.chosen,
            why: self.why.clone(),
            rig: self.rig.clone(),
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.reference_from_camera = source.reference_from_camera;
        self.covariance = source.covariance;
        self.sigma = source.sigma;
        self.pose_from = source.pose_from;
        self.source = source.source;
        self.rms_px = source.rms_px;
        self.points = source.points;
        self.hypotheses.clone_from(&source.hypotheses);
        self.chosen = source.chosen;
        self.why.clone_from(&source.why);
        self.rig.clone_from(&source.rig);
    }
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

    /// Empties the buffer, keeping its storage.
    pub(crate) fn clear(&mut self) {
        self.ids.clear();
        self.xyz.clear();
        self.observations.clear();
        self.grey.clear();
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
    /// Stable id: the one the deltas and snapshots give the point.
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
    /// Whether the frame is a map keyframe. Never goes back to false for a
    /// frame once sent true (see [`MapDelta::new_keyframes`]).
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
    /// The chain's start (`from`), its map keyframes and the closing frame
    /// (`to`), with what moved. Only announced keyframes are named; the
    /// trajectory stream's corrections cover every frame of the chain.
    pub moved: Vec<KeyframeMove>,
}

/// One frame's pose as the trajectory stream gives it (see
/// [`TrajectoryDelta`]): the pose the map first held for the frame, in the
/// reference frame then, with its sigma then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrajectoryPose {
    pub frame: usize,
    /// `reference_from_camera`.
    pub pose: Se3Transform,
    pub sigma: PoseSigma,
    /// Whether the frame is a map keyframe: a frame only goes from plain to
    /// keyframe, never back, and a promoted frame is re-sent under the same
    /// `frame`. Map keyframes are chosen when their frame is posed, so the
    /// first record already carries it.
    pub keyframe: bool,
    /// The corrections issued before this pose: it already includes every
    /// correction up to this revision, and takes only the later ones.
    pub revision: u64,
}

/// A correction of poses already streamed: every streamed pose of frames
/// `from_seq ..= to_seq` (frame indices) whose `revision` is below this one's
/// moves by `transform`, a similarity of the reference frame. A pose
/// `(R, t)` becomes `(T.R R, T.scale T.R t + T.t)` (see [`Self::apply`]): the
/// camera's position moves as a point, and its orientation turns with `T.R`.
///
/// The mapper's edits of its trajectory are all of this form, exactly: a
/// loop closure moves the stretch since the last tag view by one similarity
/// per keyframe span (the span's frames hang from that keyframe); a window
/// adjustment, the tag map's optimization or the online calibration moves a
/// keyframe on its own; a new alignment to the tag layout moves the whole
/// trajectory rigidly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrajectoryCorrection {
    pub from_seq: usize,
    pub to_seq: usize,
    pub transform: Sim3Transform,
    /// 1, 2, ... within the run: the corrections' order, and how a pose
    /// knows which ones it already includes.
    pub revision: u64,
}

impl TrajectoryCorrection {
    /// The pose moved by the correction.
    pub fn apply(&self, pose: &Se3Transform) -> Se3Transform {
        let r = &self.transform.rotation.m;
        let p = &pose.rotation.m;
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = r[i][0] * p[0][j] + r[i][1] * p[1][j] + r[i][2] * p[2][j];
            }
        }
        let t = pose.translation;
        let (s, d) = (self.transform.scale, self.transform.translation);
        let rot = |i: usize| r[i][0] * t.x + r[i][1] * t.y + r[i][2] * t.z;
        Se3Transform {
            rotation: RotationMatrix3 { m },
            translation: Translation3 {
                x: s * rot(0) + d.x,
                y: s * rot(1) + d.y,
                z: s * rot(2) + d.z,
            },
        }
    }
}

/// The trajectory's changes since the last `process` call: the frames newly
/// posed in the map and the corrections of frames posed before. The mapper
/// holds only the recent frames' poses (and the keyframes'); a consumer that
/// keeps the whole trajectory applies these in order (see
/// [`StreamedTrajectory`]) and holds the same trajectory the mapper would
/// have had in full.
#[derive(Debug, Default, PartialEq)]
pub struct TrajectoryDelta {
    pub poses: Vec<TrajectoryPose>,
    pub corrections: Vec<TrajectoryCorrection>,
}

/// `clone_from` keeps the lists' storage.
impl Clone for TrajectoryDelta {
    fn clone(&self) -> Self {
        Self {
            poses: self.poses.clone(),
            corrections: self.corrections.clone(),
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.poses.clone_from(&source.poses);
        self.corrections.clone_from(&source.corrections);
    }
}

impl TrajectoryDelta {
    pub fn clear(&mut self) {
        self.poses.clear();
        self.corrections.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.poses.is_empty() && self.corrections.is_empty()
    }
}

/// A consumer's whole trajectory, built from the [`TrajectoryDelta`]s of
/// one run: each new pose is stored, each correction moves the stored poses
/// of its frames that predate it. Costs a binary search per pose and the
/// frames in a correction's range.
///
/// Applying is idempotent over overlapping deltas (a log of the last ticks
/// read again): a frame already stored keeps its stored pose, and a
/// correction at or below the last applied revision is skipped. A delta
/// that skips ticks (one whose poses or corrections were never applied)
/// leaves the trajectory without them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamedTrajectory {
    poses: Vec<TrajectoryPose>,
    applied: u64,
}

impl StreamedTrajectory {
    /// Applies one call's trajectory changes.
    pub fn apply(&mut self, delta: &TrajectoryDelta) {
        for p in &delta.poses {
            if let Err(i) = self.poses.binary_search_by_key(&p.frame, |q| q.frame) {
                self.poses.insert(i, *p);
            }
        }
        for c in &delta.corrections {
            if c.revision <= self.applied {
                continue;
            }
            self.applied = c.revision;
            let lo = self.poses.partition_point(|q| q.frame < c.from_seq);
            let hi = self.poses.partition_point(|q| q.frame <= c.to_seq);
            for q in &mut self.poses[lo..hi] {
                if q.revision < c.revision {
                    q.pose = c.apply(&q.pose);
                }
            }
        }
    }

    /// The poses, by frame.
    pub fn poses(&self) -> &[TrajectoryPose] {
        &self.poses
    }

    /// The last correction applied (0: none).
    pub fn revision(&self) -> u64 {
        self.applied
    }

    pub fn clear(&mut self) {
        self.poses.clear();
        self.applied = 0;
    }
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
    /// Map keyframes added, in order: window keyframes whose view adds
    /// something to the map (a revisit of a mapped place adds none). A
    /// keyframe is announced on the tick its frame is posed, with its pose
    /// record in `poses` under the same frame number, and is never removed:
    /// a frame's `keyframe` flag only goes from plain to keyframe.
    pub new_keyframes: Vec<usize>,
    /// Poses the mapper holds (the keyframes' and the recent frames') that
    /// are new or whose pose or sigma changed, including keyframes moved by
    /// bundle adjustment, map optimization and loop corrections. A change of
    /// the reference frame re-sends all of them. The whole trajectory streams
    /// with [`FrameOutput::trajectory`].
    pub poses: Vec<PosedFrame>,
    /// Tags placed or moved.
    pub tags: Vec<TagRecord>,
    /// Loop corrections applied.
    pub loop_corrections: Vec<LoopCorrection>,
}

impl MapDelta {
    pub(crate) fn clear(&mut self) {
        self.points.clear();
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
    pub pose: Option<&'a PoseEstimate>,
    /// The weak candidate of this frame, if any: a lone small or ambiguous tag
    /// that the main track holds. It is not part of the track, not in the map,
    /// and not used for any later frame; a consumer that wants it weights it by
    /// `sigma`.
    pub weak: Option<WeakPose>,
    /// The calibration the mapper runs with.
    pub calibration: CalibrationInfo,
    /// The map's alignment to the reference frame.
    pub alignment: AlignmentState,
    /// Per-stage timings of this frame, in milliseconds, in the order the
    /// stages ran (a stage that did not run is absent).
    pub stage_ms: &'a [(&'static str, f64)],
    /// The frame each entry of `stage_ms` belongs to (a map step can run for
    /// an earlier frame than this one).
    pub stage_frames: &'a [usize],
    /// This frame's trajectory record, when it got a pose. A later window
    /// step may edit its pose: see `revised`.
    pub record: Option<&'a TrajectoryRecord>,
    /// Earlier frames' trajectory records whose pose a window step edited
    /// during this call, as `(frame, pose)`. The record is otherwise final.
    pub revised: &'a [(usize, Se3Transform)],
    /// Total time in `process`, milliseconds.
    pub total_ms: f64,
    /// The part of `total_ms` spent on map work: window bundle adjustment,
    /// point triangulation, the point budget, tag-map optimization and loop
    /// correction. Map
    /// work runs inside `process` today and can take about 14 ms per frame on
    /// the CM5 in a bad frame; the frame path is `total_ms - map_ms`.
    pub map_ms: f64,
    /// Map work steps still waiting after this frame (always zero without a
    /// [`MapperConfig::map_budget_us`]).
    pub pending_map: usize,
    /// Map changes this frame.
    pub delta: &'a MapDelta,
    /// Trajectory changes this frame: the frames newly posed in the map and
    /// the corrections of earlier ones (see [`TrajectoryDelta`]).
    pub trajectory: &'a TrajectoryDelta,
    /// The tags the detector kept in this frame, with their corners.
    pub observed: &'a [ObservedTag],
    /// The feature tracks alive and sighted in this frame, each with its
    /// stable id and its pixel in this frame, in full-size input image
    /// coordinates (the tracker's sightings are kept at full resolution,
    /// whatever pyramid level found them). The tracks of a
    /// relocalization that waits for confirmation are left out until it is
    /// confirmed (then they appear with the ids they started with); a
    /// rejected candidate's tracks never appear. Sorted by nothing in
    /// particular: the tracker's own order.
    pub tracked: &'a [TrackedFeature],
    /// The motion prediction of a [`TrackingState::Coasting`] frame (no
    /// committed pose, the last one within the coast limit): the pose the
    /// mapper started this frame's solve from (constant velocity from the
    /// last two poses, or the newest pose prior), in the reference frame,
    /// with the frames since the last committed pose. `None` on every other
    /// state. It is a guess, never a measurement: `pose` stays `None`.
    pub predicted: Option<PredictedPose>,
}

/// How much the mapper holds now: the counts its memory grows with, for a
/// consumer that watches the map's size on a long run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapSizes {
    /// Map points held, valid or not.
    pub points: usize,
    /// Of them, the valid ones (the rest wait to be evicted or reused).
    pub points_valid: usize,
    /// Frames whose pose the mapper holds.
    pub poses: usize,
    /// Frames whose covariance the mapper holds.
    pub covariances: usize,
    pub keyframes: usize,
    /// Descriptor rows of the map's points (for relocalization).
    pub descriptors: usize,
    /// Image tracks held, alive or not.
    pub tracks: usize,
    /// Budget cells of space the settled points are kept in.
    pub cells: usize,
    /// Of them, those opened after the cells' setup pool ran out: each took
    /// an allocation while the map ran.
    pub cells_beyond_pool: usize,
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
    /// Keyframe frame indices, ascending.
    pub keyframes: Vec<usize>,
    /// The keyframes' poses, by frame. The other frames' poses are not kept:
    /// the trajectory streams with [`FrameOutput::trajectory`].
    pub keyframe_poses: Vec<PosedFrame>,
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
            keyframes: Vec::new(),
            keyframe_poses: Vec::new(),
            points: PointBuffer::default(),
            tags: Vec::new(),
        }
    }

    /// Applies one frame's deltas. Costs one binary search per record.
    pub fn apply(&mut self, delta: &MapDelta) {
        self.seq = delta.seq;
        self.run_id = delta.run_id;
        for p in delta.poses.iter().filter(|p| p.keyframe) {
            match self
                .keyframe_poses
                .binary_search_by_key(&p.frame, |t| t.frame)
            {
                Ok(i) => self.keyframe_poses[i] = *p,
                Err(i) => self.keyframe_poses.insert(i, *p),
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

/// Default cap of a [`DeltaLog`]: deltas since the last snapshot.
pub const DEFAULT_DELTA_LOG_DELTAS: usize = 256;
/// Default cap of a [`DeltaLog`]: bytes of the deltas it merged (1 MiB).
pub const DEFAULT_DELTA_LOG_BYTES: usize = 1 << 20;

/// Packed size of one point of a delta: id, three positions, observations
/// and grey.
const POINT_BYTES: usize = 4 + 3 * 4 + 2 + 1;

/// Rows keyed by an id: a vector in insertion order and an index by key.
#[derive(Clone, Debug)]
struct Rows<K, V> {
    items: Vec<(K, V)>,
    index: HashMap<K, usize>,
}

impl<K, V> Default for Rows<K, V> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            index: HashMap::new(),
        }
    }
}

impl<K: Hash + Eq + Copy, V> Rows<K, V> {
    fn clear(&mut self) {
        self.items.clear();
        self.index.clear();
    }

    /// Inserts `value` under `key`, or replaces the row that has the key.
    fn put(&mut self, key: K, value: V) {
        match self.index.get(&key) {
            Some(&i) => self.items[i].1 = value,
            None => {
                self.index.insert(key, self.items.len());
                self.items.push((key, value));
            }
        }
    }

    /// Removes the row of `key`; `true` when there was one.
    fn take(&mut self, key: K) -> bool {
        let Some(i) = self.index.remove(&key) else {
            return false;
        };
        self.items.swap_remove(i);
        if let Some(&(moved, _)) = self.items.get(i) {
            self.index.insert(moved, i);
        }
        true
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

/// One point of a [`DeltaLog`]: its latest position and counts.
#[derive(Clone, Copy, Debug)]
struct PointRow {
    xyz: [f32; 3],
    observations: u16,
    grey: u8,
}

/// Rough size of a delta's records in bytes, the unit of a log's byte cap.
fn delta_bytes(delta: &MapDelta) -> usize {
    delta.points.len() * POINT_BYTES
        + delta.removed_point_ids.len() * 4
        + delta.new_keyframes.len() * std::mem::size_of::<usize>()
        + delta.poses.len() * std::mem::size_of::<PosedFrame>()
        + delta.tags.len() * std::mem::size_of::<TagRecord>()
        + delta
            .loop_corrections
            .iter()
            .map(|c| {
                std::mem::size_of::<LoopCorrection>()
                    + c.moved.len() * std::mem::size_of::<KeyframeMove>()
            })
            .sum::<usize>()
}

/// The deltas of several ticks merged into one, for a consumer that reads
/// only the latest value and may miss the ticks in between.
///
/// The log covers `from_seq ..= to_seq` of one run, starting after a snapshot
/// ([`DeltaLog::reset`]). [`DeltaLog::write_to`] gives one delta that, applied
/// to that snapshot with [`MapSnapshot::apply`], gives the same map as applying
/// the deltas one by one. Within the log a later record wins: a point that was
/// upserted and then removed is dropped from the points (its id goes to the
/// removed list, which is harmless when the base did not have it), a point
/// removed and then upserted is shown with its latest values, and poses and
/// tags are overwritten by their latest record.
///
/// The log holds at most `max_deltas` deltas and `max_bytes` of their records.
/// A delta that would go over either truncates the log: it stops merging and
/// reports [`DeltaLog::truncated`] until the next reset, and the consumer must
/// take a snapshot. A delta that does not follow the last one (another run, or
/// a gap in the sequence) starts the log again at its own sequence number.
#[derive(Clone, Debug)]
pub struct DeltaLog {
    run_id: u64,
    from_seq: u64,
    to_seq: u64,
    deltas: usize,
    bytes: usize,
    truncated: bool,
    max_deltas: usize,
    max_bytes: usize,
    points: Rows<u32, PointRow>,
    removed: Rows<u32, ()>,
    keyframes: Rows<usize, ()>,
    poses: Rows<usize, PosedFrame>,
    tags: Rows<u32, TagRecord>,
    loop_corrections: Vec<LoopCorrection>,
}

impl Default for DeltaLog {
    fn default() -> Self {
        Self::new(DEFAULT_DELTA_LOG_DELTAS, DEFAULT_DELTA_LOG_BYTES)
    }
}

impl DeltaLog {
    /// An empty log with the given caps, from sequence number 1.
    pub fn new(max_deltas: usize, max_bytes: usize) -> Self {
        Self {
            run_id: 0,
            from_seq: 1,
            to_seq: 0,
            deltas: 0,
            bytes: 0,
            truncated: false,
            max_deltas,
            max_bytes,
            points: Rows::default(),
            removed: Rows::default(),
            keyframes: Rows::default(),
            poses: Rows::default(),
            tags: Rows::default(),
            loop_corrections: Vec::new(),
        }
    }

    /// The run the log belongs to.
    pub fn run_id(&self) -> u64 {
        self.run_id
    }

    /// The first sequence number the log covers (`to_seq + 1` when empty).
    pub fn from_seq(&self) -> u64 {
        self.from_seq
    }

    /// The last sequence number the log covers.
    pub fn to_seq(&self) -> u64 {
        self.to_seq
    }

    /// Whether the log was cut short: its `from_seq` alone is not enough, and
    /// the consumer must take a snapshot before it can use the log again.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    /// The number of deltas merged since the last reset.
    pub fn deltas(&self) -> usize {
        self.deltas
    }

    /// Starts the log after a snapshot that includes every delta up to `seq`:
    /// the merged records are dropped, and a truncation is cleared.
    pub fn reset(&mut self, seq: u64) {
        self.clear_records();
        self.truncated = false;
        self.from_seq = seq + 1;
        self.to_seq = seq;
    }

    /// Folds one tick's delta into the log.
    pub fn push(&mut self, delta: &MapDelta) {
        if delta.run_id != self.run_id || delta.seq != self.to_seq + 1 {
            self.clear_records();
            self.truncated = false;
            self.run_id = delta.run_id;
            self.from_seq = delta.seq;
        }
        self.to_seq = delta.seq;
        if self.truncated {
            return;
        }
        let bytes = delta_bytes(delta);
        if self.deltas + 1 > self.max_deltas || self.bytes + bytes > self.max_bytes {
            self.clear_records();
            self.truncated = true;
            return;
        }
        self.deltas += 1;
        self.bytes += bytes;
        // The same order as `MapSnapshot::apply`: upserts, then removals,
        // then the records that overwrite.
        let points = &delta.points;
        for (row, &id) in points.ids.iter().enumerate() {
            self.removed.take(id);
            self.points.put(
                id,
                PointRow {
                    xyz: [
                        points.xyz[3 * row],
                        points.xyz[3 * row + 1],
                        points.xyz[3 * row + 2],
                    ],
                    observations: points.observations[row],
                    grey: points.grey[row],
                },
            );
        }
        for &id in &delta.removed_point_ids {
            self.points.take(id);
            self.removed.put(id, ());
        }
        for &frame in &delta.new_keyframes {
            self.keyframes.put(frame, ());
        }
        for pose in &delta.poses {
            self.poses.put(pose.frame, *pose);
        }
        for tag in &delta.tags {
            self.tags.put(tag.id, *tag);
        }
        self.loop_corrections
            .extend(delta.loop_corrections.iter().cloned());
    }

    /// Writes the merged changes into `out` (its `seq` is `to_seq`, its
    /// `run_id` the log's). Reuses the buffers of `out`.
    pub fn write_to(&self, out: &mut MapDelta) {
        out.seq = self.to_seq;
        out.run_id = self.run_id;
        out.points.ids.clear();
        out.points.xyz.clear();
        out.points.observations.clear();
        out.points.grey.clear();
        for (id, row) in self.points.items.iter() {
            out.points.ids.push(*id);
            out.points.xyz.extend_from_slice(&row.xyz);
            out.points.observations.push(row.observations);
            out.points.grey.push(row.grey);
        }
        out.removed_point_ids.clear();
        out.removed_point_ids
            .extend(self.removed.items.iter().map(|(id, _)| *id));
        out.new_keyframes.clear();
        out.new_keyframes
            .extend(self.keyframes.items.iter().map(|(frame, _)| *frame));
        out.poses.clear();
        out.poses
            .extend(self.poses.items.iter().map(|(_, pose)| *pose));
        out.tags.clear();
        out.tags.extend(self.tags.items.iter().map(|(_, tag)| *tag));
        out.loop_corrections.clear();
        out.loop_corrections
            .extend(self.loop_corrections.iter().cloned());
    }

    /// Whether the log holds no record (a truncated log holds none either).
    pub fn is_empty(&self) -> bool {
        self.points.len() == 0
            && self.removed.len() == 0
            && self.keyframes.len() == 0
            && self.poses.len() == 0
            && self.tags.len() == 0
            && self.loop_corrections.is_empty()
    }

    fn clear_records(&mut self) {
        self.points.clear();
        self.removed.clear();
        self.keyframes.clear();
        self.poses.clear();
        self.tags.clear();
        self.loop_corrections.clear();
        self.deltas = 0;
        self.bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, LensModel, Translation3, se3_identity,
    };

    #[test]
    fn empty_delta_changes_nothing() {
        let mut d = MapDelta::default();
        assert!(d.is_empty());
        d.new_keyframes.push(0);
        assert!(!d.is_empty());
    }

    /// A small deterministic generator for the test deltas.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n
        }
    }

    fn pose_at(frame: usize, step: f64) -> PosedFrame {
        PosedFrame {
            frame,
            pose: Se3Transform {
                translation: Translation3 {
                    x: step,
                    y: 0.0,
                    z: 0.0,
                },
                ..se3_identity()
            },
            sigma: PoseSigma {
                position_m: [0.01; 3],
                rotation_deg: [0.1; 3],
            },
            keyframe: frame.is_multiple_of(3),
        }
    }

    /// Delta `seq` of a run with overlapping ids, so that points are
    /// upserted, removed, and upserted again across the sequence.
    fn random_delta(rng: &mut Lcg, run_id: u64, seq: u64) -> MapDelta {
        let mut delta = MapDelta {
            seq,
            run_id,
            ..MapDelta::default()
        };
        for _ in 0..rng.next(6) {
            let id = rng.next(12) as u32;
            delta.points.ids.push(id);
            delta.points.xyz.extend_from_slice(&[
                id as f32,
                seq as f32,
                rng.next(100) as f32 / 10.0,
            ]);
            delta.points.observations.push(rng.next(9) as u16);
            delta.points.grey.push(rng.next(255) as u8);
        }
        for _ in 0..rng.next(3) {
            delta.removed_point_ids.push(rng.next(12) as u32);
        }
        if rng.next(2) == 0 {
            let frame = (seq as usize) * 2;
            delta.new_keyframes.push(frame);
            delta.poses.push(pose_at(frame, seq as f64));
        }
        for _ in 0..rng.next(3) {
            let frame = rng.next(20) as usize;
            delta.poses.push(pose_at(frame, seq as f64 * 0.1));
        }
        if rng.next(3) == 0 {
            delta.tags.push(TagRecord {
                id: rng.next(4) as u32,
                pose: Se3Transform {
                    translation: Translation3 {
                        x: seq as f64,
                        y: 0.0,
                        z: 0.0,
                    },
                    ..se3_identity()
                },
                placed: seq as usize,
                covariance: [[0.0; 6]; 6],
            });
        }
        delta
    }

    fn empty_map() -> MapSnapshot {
        MapSnapshot::empty(
            CalibrationInfo::default(),
            CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 500.0,
                    fy: 500.0,
                    cx: 320.0,
                    cy: 200.0,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients::default(),
                undistort_iters: 5,
                lens_model: LensModel::Pinhole,
            },
            0.1651,
        )
    }

    /// The map as the consumer compares it: every record the deltas carry.
    fn same_map(a: &MapSnapshot, b: &MapSnapshot) -> bool {
        a.keyframe_poses == b.keyframe_poses
            && a.keyframes == b.keyframes
            && a.points == b.points
            && a.tags == b.tags
    }

    /// Deltas `1..=count` of one run, with the snapshot after each: index
    /// `i` is the map after delta `i` (index 0 is the empty map).
    fn history(count: u64, seed: u64) -> (Vec<MapDelta>, Vec<MapSnapshot>) {
        let mut rng = Lcg(seed);
        let mut deltas = Vec::new();
        let mut maps = vec![empty_map()];
        for seq in 1..=count {
            let delta = random_delta(&mut rng, 42, seq);
            let mut next = maps.last().expect("a map").clone();
            next.apply(&delta);
            deltas.push(delta);
            maps.push(next);
        }
        (deltas, maps)
    }

    #[test]
    fn a_merged_log_applied_to_the_base_is_the_map_at_its_end() {
        for seed in 1..=5 {
            let (deltas, maps) = history(60, seed);
            // A snapshot every 7 deltas: each log starts after one and
            // covers the next 7.
            for start in (0..60).step_by(7) {
                let mut log = DeltaLog::new(usize::MAX, usize::MAX);
                log.reset(start as u64);
                let end = (start + 7).min(60);
                for delta in &deltas[start..end] {
                    log.push(delta);
                }
                assert!(!log.truncated());
                assert_eq!(log.from_seq(), start as u64 + 1);
                assert_eq!(log.to_seq(), end as u64);
                let mut merged = MapDelta::default();
                log.write_to(&mut merged);
                let mut applied = maps[start].clone();
                applied.apply(&merged);
                assert!(
                    same_map(&applied, &maps[end]),
                    "seed {seed}, log {start}..{end}"
                );
            }
        }
    }

    #[test]
    fn a_point_removed_after_it_was_added_is_not_shown() {
        let mut log = DeltaLog::new(usize::MAX, usize::MAX);
        log.reset(0);
        let mut add = MapDelta {
            seq: 1,
            run_id: 1,
            ..MapDelta::default()
        };
        add.points.upsert(5, [1.0, 2.0, 3.0], 2, 9);
        let remove = MapDelta {
            seq: 2,
            run_id: 1,
            removed_point_ids: vec![5],
            ..MapDelta::default()
        };
        log.push(&add);
        log.push(&remove);
        let mut merged = MapDelta::default();
        log.write_to(&mut merged);
        assert!(merged.points.is_empty());
        assert_eq!(merged.removed_point_ids, vec![5]);
    }

    #[test]
    fn truncation_flags_the_log_until_a_reset_then_merges_again() {
        let (deltas, maps) = history(20, 9);
        let mut log = DeltaLog::new(3, usize::MAX);
        log.reset(0);
        for delta in &deltas[..3] {
            log.push(delta);
        }
        assert!(!log.truncated());
        // The fourth delta goes over the cap of three.
        log.push(&deltas[3]);
        assert!(log.truncated());
        assert_eq!(log.to_seq(), 4);
        assert!(log.is_empty());
        for delta in &deltas[4..10] {
            log.push(delta);
        }
        assert!(log.truncated(), "a truncated log stays flagged");
        assert_eq!(log.to_seq(), 10);

        // The consumer takes a snapshot at 10 and the log starts again.
        log.reset(10);
        assert!(!log.truncated());
        assert_eq!(log.from_seq(), 11);
        for delta in &deltas[10..13] {
            log.push(delta);
        }
        assert!(!log.truncated());
        let mut merged = MapDelta::default();
        log.write_to(&mut merged);
        let mut applied = maps[10].clone();
        applied.apply(&merged);
        assert!(same_map(&applied, &maps[13]));
    }

    #[test]
    fn a_gap_or_another_run_starts_the_log_again() {
        let (deltas, _) = history(4, 3);
        let mut log = DeltaLog::new(usize::MAX, usize::MAX);
        log.push(&deltas[0]);
        log.push(&deltas[1]);
        // Delta 3 without delta 2: the log starts at 3.
        log.push(&deltas[2]);
        assert_eq!(log.from_seq(), 1);
        log.push(&deltas[3]);
        log.reset(0);
        log.push(&deltas[0]);
        // Delta 4 without deltas 2 and 3: the log starts at 4 again.
        log.push(&deltas[3]);
        assert_eq!(log.from_seq(), 4);
        let other = MapDelta {
            seq: 1,
            run_id: 99,
            ..MapDelta::default()
        };
        log.push(&other);
        assert_eq!(log.run_id(), 99);
        assert_eq!(log.from_seq(), 1);
        assert_eq!(log.to_seq(), 1);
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
        assert!(BorrowedLuma::grey(&data, 8, 10, 10).is_ok());
        assert!(BorrowedLuma::grey(&data, 8, 10, 16).is_err());
        assert!(BorrowedLuma::grey(&data, 8, 10, 4).is_err());
    }

    /// Ticks of a stream: frame `k` posed at tick `k`, and every third tick
    /// a correction of a random span, with the poses as an unbounded mapper
    /// would hold them after each tick.
    fn stream_ticks(count: usize) -> (Vec<TrajectoryDelta>, Vec<Se3Transform>) {
        let mut rng = Lcg(3);
        let (mut ticks, mut held) = (Vec::new(), Vec::new());
        let mut revision = 0;
        for k in 0..count {
            let mut delta = TrajectoryDelta::default();
            let at = pose_at(k, 0.1 * k as f64);
            let pose = at.pose;
            delta.poses.push(TrajectoryPose {
                frame: k,
                pose,
                sigma: at.sigma,
                keyframe: false,
                revision,
            });
            held.push(pose);
            if k % 3 == 2 {
                revision += 1;
                let from = rng.next(k as u64 + 1) as usize;
                let angle = 0.01 * rng.next(100) as f64;
                let (c, sn) = (angle.cos(), angle.sin());
                let correction = TrajectoryCorrection {
                    from_seq: from,
                    to_seq: k,
                    transform: Sim3Transform {
                        rotation: RotationMatrix3 {
                            m: [[c, -sn, 0.0], [sn, c, 0.0], [0.0, 0.0, 1.0]],
                        },
                        translation: Translation3 {
                            x: 0.01 * rng.next(10) as f64,
                            y: 0.0,
                            z: -0.02,
                        },
                        scale: 1.0 + 0.001 * rng.next(20) as f64,
                    },
                    revision,
                };
                for p in &mut held[from..=k] {
                    *p = correction.apply(p);
                }
                delta.corrections.push(correction);
            }
            ticks.push(delta);
        }
        (ticks, held)
    }

    #[test]
    fn a_streamed_trajectory_is_the_held_one_also_from_overlapping_logs() {
        let (ticks, held) = stream_ticks(60);
        let mut each = StreamedTrajectory::default();
        for t in &ticks {
            each.apply(t);
        }
        // A consumer that reads a log of the last 8 ticks every 5 ticks.
        let mut logs = StreamedTrajectory::default();
        for end in (5..=60usize).step_by(5) {
            let mut log = TrajectoryDelta::default();
            for t in &ticks[end.saturating_sub(8)..end] {
                log.poses.extend_from_slice(&t.poses);
                log.corrections.extend_from_slice(&t.corrections);
            }
            logs.apply(&log);
        }
        assert_eq!(each, logs);
        assert_eq!(each.poses().len(), held.len());
        for (p, want) in each.poses().iter().zip(&held) {
            assert_eq!(p.pose, *want);
        }
    }

    #[test]
    fn a_placement_step_that_is_not_positive_means_the_default() {
        let mut config = MapperConfig::new(0.1, 64, 48);
        let default = (DEFAULT_PLACEMENT_STEP_RAD, DEFAULT_PLACEMENT_STEP_M);
        assert_eq!(config.placement_step(), default);
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            config.placement_step_rad = bad;
            config.placement_step_m = bad;
            assert_eq!(config.placement_step(), default);
        }
        config.placement_step_rad = 0.001;
        config.placement_step_m = 0.003;
        assert_eq!(config.placement_step(), (0.001, 0.003));
    }
}
