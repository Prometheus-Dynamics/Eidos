//! One camera pose from every visible square tag whose pose is known.
//!
//! [`KnownTagPoses`] gives each tag id its pose in a reference frame the
//! caller defines (`reference_from_tag`, with the tag frame of
//! [`crate::square_object_corners`]). [`MultiTagPoseSolver::solve_into`]
//! takes the corners of the tags a camera sees and:
//!
//! 1. solves every known tag on its own ([`crate::solve_square_pnp`], both
//!    IPPE poses, refined in the distorted image);
//! 2. turns each of those poses into a camera-in-reference hypothesis and
//!    scores it against the corners of all tags (truncated squared pixel
//!    error); the best few distinct hypotheses are refined on all corners
//!    with a Cauchy loss, so one wrong tag, or the wrong flip of a small
//!    tag, cannot carry the solution;
//! 3. refines the best on the corners of every tag it explains
//!    (Levenberg-Marquardt with a Huber loss, in the distorted image),
//!    drops tags whose corners stay off by more than the inlier threshold,
//!    and refines again on the rest;
//! 4. reports the camera's pose in the reference frame
//!    (`reference_from_camera`, optical camera frame), its inverse and,
//!    given the camera's pose on a rig ([`CameraExtrinsics`]), the rig's
//!    pose in the reference frame;
//! 5. when the inlier tags lie in one plane, solves again from the mirrored
//!    start (the plane's normal reflected about the line of sight to the
//!    inliers' centre, the joint form of a square's two IPPE poses) and
//!    keeps both minima; the better fit is the pose. Unless it beats the
//!    mirror by [`MultiTagPoseConfig::mirror_odds`], the pose is ambiguous:
//!    an [`UpPrior`] that tells the two apart picks one
//!    ([`MirrorStatus::Disambiguated`]), and without one the pose is not
//!    valid ([`MirrorStatus::Ambiguous`]). Both minima are reported
//!    ([`MultiTagPose::alternative`]).
//!
//! The solver keeps its scratch: after the first frames with the most tags
//! it makes no allocation.
//!
//! # Frames and units
//!
//! Every transform names its frames: `camera_from_reference` maps reference
//! points into the camera's optical frame, `reference_from_camera` is its
//! inverse, `reference_from_rig` is the rig's pose. Each is an
//! [`Se3Transform`]: a unit rotation (readable as a unit quaternion
//! `(w, x, y, z)` with [`se3_quaternion`]) and a translation in the
//! length unit of the known tags' `side` (metres in the usual setup). The
//! optical frame has `x` right, `y` down, `z` forward. The FLU frame of
//! the same camera has `x` forward, `y` left, `z` up; [`flu_from_optical`],
//! [`optical_from_flu`], [`flu_pose_from_optical`] and
//! [`optical_pose_from_flu`] convert between them.

use crate::lie::transpose3;
use crate::pnp::DEFAULT_CORNER_SIGMA_PX;
use crate::types::mat3_mul;
use crate::{
    CalibrationStatus, CameraCalibration, PixelCoordinate, PnpRefineConfig, Point3, Quaternion,
    RobustLoss, RodriguesVector, RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3,
    project_camera_point_checked, quaternion_from_rotation_matrix, refine_pose_lm,
    refine_translation_lm, rodrigues_to_matrix, rotation_angle_between, se3_adjoint_covariance,
    se3_compose, se3_identity, se3_inverse, solve_square_pnp_with_corner_sigma,
    square_object_corners, transform_point, translation_for_rotation,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One tag of a [`KnownTagPoses`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct KnownTag {
    pub id: u32,
    /// Edge length of the tag's square (the black border's outer edge for
    /// ArUco and AprilTag markers), in the reference frame's length unit;
    /// the camera's translation comes out in the same unit.
    pub side: f64,
    /// The tag's pose in the reference frame: a point in the tag frame
    /// ([`crate::square_object_corners`]: origin at the marker centre, `x`
    /// right and `y` down the marker's face, `z` into the marker) is
    /// `reference_from_tag * point` in the reference frame.
    pub reference_from_tag: Se3Transform,
    /// How far `reference_from_tag` may be from the tag's true placement, as
    /// the 6x6 covariance of the left perturbation `exp([w, v]^) *
    /// reference_from_tag` in the reference frame (rotation `w` in radians
    /// first, then translation `v` in the reference's length unit; row-major,
    /// the convention of the tag pose outputs). `None`: the layout is exact
    /// for this tag. A tag placed by a live mapper carries its placement
    /// error here, so the multi-tag covariance can use it.
    pub placement: Option<[[f64; 6]; 6]>,
}

impl KnownTag {
    /// A tag of the layout that is exact in the reference frame.
    pub fn new(id: u32, side: f64, reference_from_tag: Se3Transform) -> Self {
        Self {
            id,
            side,
            reference_from_tag,
            placement: None,
        }
    }

    /// The tag with the placement covariance of [`placement_sigma_covariance`]:
    /// `sigma_rad` 1 sigma on each rotation axis and `sigma_m` on each
    /// translation axis, about the tag's own centre and axes.
    pub fn with_placement_sigma(mut self, sigma_m: f64, sigma_rad: f64) -> Self {
        self.placement = Some(placement_sigma_covariance(
            self.reference_from_tag,
            sigma_m,
            sigma_rad,
        ));
        self
    }

    /// The tag's corners in the reference frame, in marker corner order.
    pub fn reference_corners(&self) -> [Point3; 4] {
        square_object_corners(self.side)
            .map(|corner| transform_point(&self.reference_from_tag, corner))
    }
}

/// The placement covariance of [`KnownTag::placement`] for a tag at
/// `reference_from_tag`, given a placement error of `sigma_rad` per rotation
/// axis and `sigma_m` per translation axis (1 sigma each), about the tag's own
/// centre and in the tag's axes. That is a diagonal `Sigma_local` of right
/// perturbations of the tag pose, mapped to the reference frame with the
/// adjoint: `Sigma_ref = A Sigma_local A^T`, `A` = [`crate::se3_adjoint_wv`] of
/// `reference_from_tag`. A diagonal in the reference frame would instead
/// rotate the tag about the reference origin.
pub fn placement_sigma_covariance(
    reference_from_tag: Se3Transform,
    sigma_m: f64,
    sigma_rad: f64,
) -> [[f64; 6]; 6] {
    let mut local = [[0.0; 6]; 6];
    for (axis, row) in local.iter_mut().enumerate() {
        let sigma = if axis < 3 { sigma_rad } else { sigma_m };
        row[axis] = sigma * sigma;
    }
    se3_adjoint_covariance(reference_from_tag, &local)
}

/// The known tags: each id's edge length and pose in the caller's
/// reference frame.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct KnownTagPoses {
    pub tags: Vec<KnownTag>,
}

impl KnownTagPoses {
    pub fn new(tags: Vec<KnownTag>) -> Self {
        Self { tags }
    }

    /// The tag with `id`.
    pub fn tag(&self, id: u32) -> Option<&KnownTag> {
        self.tags.iter().find(|tag| tag.id == id)
    }
}

/// The camera's known pose on the rig (the body it is fixed to), in a
/// frame the caller defines.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraExtrinsics {
    /// The camera's optical frame (`x` right, `y` down, `z` forward) in the
    /// rig frame: a camera-frame point is `rig_from_camera * point` in the
    /// rig frame.
    pub rig_from_camera: Se3Transform,
}

impl CameraExtrinsics {
    pub fn new(rig_from_camera: Se3Transform) -> Self {
        Self { rig_from_camera }
    }

    /// From the pose of the camera's forward-left-up frame (`x` forward
    /// along the optical axis, `y` left, `z` up) in the rig frame: composes
    /// [`flu_from_optical`].
    pub fn from_flu_pose(rig_from_camera_flu: Se3Transform) -> Self {
        Self {
            rig_from_camera: se3_compose(rig_from_camera_flu, flu_from_optical()),
        }
    }
}

/// The camera optical frame (`x` right, `y` down, `z` forward out of the
/// lens) in the forward-left-up frame of the same camera (`x` forward, `y`
/// left, `z` up): optical `x` is `-y`, optical `y` is `-z`, optical `z` is
/// `x`.
pub fn flu_from_optical() -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]],
        },
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    }
}

/// The forward-left-up frame of a camera (`x` forward, `y` left, `z` up)
/// in its optical frame (`x` right, `y` down, `z` forward): the inverse of
/// [`flu_from_optical`], a pure rotation. A point given in FLU coordinates
/// is `optical_from_flu() * point` in optical coordinates.
pub fn optical_from_flu() -> Se3Transform {
    se3_inverse(flu_from_optical())
}

/// The pose of a camera from its optical frame to its FLU frame: given
/// `reference_from_camera` (the optical camera frame in the reference
/// frame), returns `reference_from_camera_flu`, the same rigid motion for
/// the FLU camera frame. Its translation is unchanged, only the camera's
/// axes are re-labelled.
pub fn flu_pose_from_optical(reference_from_camera: Se3Transform) -> Se3Transform {
    se3_compose(reference_from_camera, optical_from_flu())
}

/// The inverse of [`flu_pose_from_optical`]: a pose of the FLU camera frame
/// (`reference_from_camera_flu`) as the optical camera frame's pose
/// (`reference_from_camera`).
pub fn optical_pose_from_flu(reference_from_camera_flu: Se3Transform) -> Se3Transform {
    se3_compose(reference_from_camera_flu, flu_from_optical())
}

/// The corners of one tag the camera sees, in pixels of the distorted
/// image and marker corner order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TagCorners {
    pub id: u32,
    pub corners: [PixelCoordinate; 4],
}

/// Parameters of [`MultiTagPoseSolver`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiTagPoseConfig {
    /// Refinement of each tag's own pose.
    pub tag_refine: PnpRefineConfig,
    /// Most Levenberg-Marquardt steps of each joint refinement.
    pub max_iterations: u32,
    /// Huber threshold of the joint refinement, in pixels.
    pub huber_delta_px: f64,
    /// A tag whose corners the joint pose misses by more than this root
    /// mean square, in pixels, is an outlier.
    pub inlier_threshold_px: f64,
    /// Fewest inlier tags of a solution.
    pub min_inlier_tags: u32,
    /// The coplanar mirror check: the odds by which the better of a coplanar
    /// pose and its mirror must fit the corners for the pose to stand on
    /// them alone (a likelihood ratio, see [`DEFAULT_MIRROR_ODDS`]); under
    /// it the pose is ambiguous. With an [`UpPrior`] the prior's odds
    /// multiply these.
    pub mirror_odds: f64,
}

/// The default [`MultiTagPoseConfig::mirror_odds`], 100 to 1.
///
/// Both minima fit the same `n = 8k` corner coordinates of `k` inlier tags
/// with six pose parameters. With the corner noise estimated from the better
/// fit, `s^2 = SSE_best / (n - 6)`, the likelihood ratio of the better
/// minimum over its mirror is `exp((SSE_mirror - SSE_best) / (2 s^2))`, in
/// the RMS ratio `r = rms_best / rms_mirror` ([`MultiTagPose::mirror_ratio`])
/// `exp((1/r^2 - 1) (n - 6) / 2)`. Odds of 100 (a 1 % chance that the
/// mirror is the true pose, the two equally likely beforehand) are a ratio
/// threshold that follows the evidence: `r < 0.42` with one tag, `r < 0.72`
/// with two, `r < 0.81` with three. For one tag that is where a single
/// tag's own IPPE ambiguity is usually cut (0.4); with more tags the
/// same odds take a closer ratio, as each corner adds evidence.
pub const DEFAULT_MIRROR_ODDS: f64 = 100.0;

impl Default for MultiTagPoseConfig {
    fn default() -> Self {
        Self {
            tag_refine: PnpRefineConfig::default(),
            max_iterations: 30,
            huber_delta_px: 2.0,
            inlier_threshold_px: 4.0,
            min_inlier_tags: 1,
            mirror_odds: DEFAULT_MIRROR_ODDS,
        }
    }
}

/// How the coplanar mirror check of a [`MultiTagPose`] came out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MirrorStatus {
    /// No mirror fits about as well: the inlier tags are not in one plane,
    /// the mirrored start refined back to the same pose, or the pose fits
    /// the corners better than its mirror by
    /// [`MultiTagPoseConfig::mirror_odds`] (and the [`UpPrior`], if any,
    /// does not say otherwise).
    #[default]
    Unique,
    /// The [`UpPrior`] decided: the corners alone did not separate the pose
    /// from its mirror by the odds, or the prior overruled them. The pose is
    /// the branch whose up agrees with the prior, and is valid.
    Disambiguated,
    /// The mirror fits about as well and nothing told them apart: the pose
    /// is not valid. Both branches are reported (the better fit as the pose,
    /// the other as [`MultiTagPose::alternative`]).
    Ambiguous,
}

impl MirrorStatus {
    /// `"unique"`, `"disambiguated"` or `"ambiguous"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Unique => "unique",
            Self::Disambiguated => "disambiguated",
            Self::Ambiguous => "ambiguous",
        }
    }
}

/// The other minimum of a coplanar joint solve ([`MultiTagPose::alternative`]):
/// the same inlier tags, the mirrored pose.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MultiTagAlternative {
    pub camera_from_reference: Se3Transform,
    pub reference_from_camera: Se3Transform,
    /// The rig's pose for this branch, when the solve had the camera's
    /// [`CameraExtrinsics`].
    pub reference_from_rig: Option<Se3Transform>,
    /// Root mean square pixel error over the inlier tags' corners.
    pub rms_px: f64,
}

/// Which way is up, to choose between a coplanar pose and its mirror
/// ([`MultiTagPoseSolver::solve_with_prior_into`]). A branch agrees when its
/// rig's up, `reference_from_rig * rig_up`, is near `reference_up`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct UpPrior {
    /// The world's up in the reference frame (the known tags' frame), unit.
    pub reference_up: [f64; 3],
    /// The world's up in the rig frame (the camera's optical frame when the
    /// solve has no [`CameraExtrinsics`]), unit: e.g. an IMU's up turned
    /// into the rig's axes.
    pub rig_up: [f64; 3],
    /// One standard deviation of the angle between the two, radians.
    pub sigma_rad: f64,
}

/// The prior must put the branches' ups this many of its sigmas apart to
/// take part.
pub const UP_PRIOR_SEPARATION_SIGMAS: f64 = 6.0;
/// The chosen branch's up must be within this many sigmas of the prior.
pub const UP_PRIOR_AGREEMENT_SIGMAS: f64 = 3.0;

impl UpPrior {
    /// On a level floor the rig's positive z-axis aligns with the reference
    /// frame's positive z-axis, within `sigma_rad` of tilt.
    pub fn level(sigma_rad: f64) -> Self {
        Self {
            reference_up: [0.0, 0.0, 1.0],
            rig_up: [0.0, 0.0, 1.0],
            sigma_rad,
        }
    }

    /// The rig's up in the reference frame for `reference_from_rig`'s
    /// rotation.
    fn up_in_reference(&self, reference_from_rig: &RotationMatrix3) -> [f64; 3] {
        normalized(mat_vec(reference_from_rig.m, self.rig_up))
    }

    /// The angle between the rig's up for `reference_from_rig` and
    /// `reference_up`, radians.
    pub fn tilt(&self, reference_from_rig: &RotationMatrix3) -> f64 {
        angle_between(
            self.up_in_reference(reference_from_rig),
            normalized(self.reference_up),
        )
    }

    /// The prior's log odds of branch `a` over branch `b` (their
    /// `reference_from_rig` rotations): `(tilt_b^2 - tilt_a^2) / (2
    /// sigma^2)`, the Gaussian prior on the tilt. `None` when the prior does
    /// not tell them apart (their ups closer than
    /// [`UP_PRIOR_SEPARATION_SIGMAS`]), when it agrees with neither (the
    /// nearer further than [`UP_PRIOR_AGREEMENT_SIGMAS`]), or when it has no
    /// usable sigma.
    pub fn log_odds(&self, a: &RotationMatrix3, b: &RotationMatrix3) -> Option<f64> {
        let sigma = self.sigma_rad;
        if !(sigma.is_finite() && sigma > 0.0) {
            return None;
        }
        let separation = angle_between(self.up_in_reference(a), self.up_in_reference(b));
        if separation.is_nan() || separation < UP_PRIOR_SEPARATION_SIGMAS * sigma {
            return None;
        }
        let (tilt_a, tilt_b) = (self.tilt(a), self.tilt(b));
        if tilt_a.min(tilt_b) > UP_PRIOR_AGREEMENT_SIGMAS * sigma {
            return None;
        }
        Some((tilt_b * tilt_b - tilt_a * tilt_a) / (2.0 * sigma * sigma))
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mat_vec(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn normalized(v: [f64; 3]) -> [f64; 3] {
    let n = dot(v, v).sqrt();
    if n > 0.0 {
        [v[0] / n, v[1] / n, v[2] / n]
    } else {
        v
    }
}

/// The angle between two unit vectors, radians (accurate near 0 and pi).
fn angle_between(a: [f64; 3], b: [f64; 3]) -> f64 {
    let c = cross(a, b);
    dot(c, c).sqrt().atan2(dot(a, b))
}

fn point_vec(p: Point3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

/// One seen tag of a [`MultiTagPose`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiTagTagPose {
    pub id: u32,
    /// The tag's own pose in the camera frame, from its corners alone.
    pub single: SquarePoseSolution,
    /// The tag's pose in the camera frame implied by the joint camera pose
    /// and the tag's known pose (`camera_from_reference * reference_from_tag`).
    pub camera_from_tag: Se3Transform,
    /// Root mean square pixel error of the tag's corners under the joint
    /// pose; infinite when a corner falls behind the camera.
    pub rms_px: f64,
    /// The joint pose used this tag.
    pub inlier: bool,
}

/// The camera pose in the reference frame from all seen known tags.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiTagPose {
    /// [`CalibrationStatus::Uncalibrated`] when the solve had no usable
    /// calibration: nothing was solved, `valid` is false and `tags` is
    /// empty.
    pub status: CalibrationStatus,
    /// A pose was found; the poses below are meaningless otherwise.
    pub valid: bool,
    /// The reference frame in the camera's optical frame.
    pub camera_from_reference: Se3Transform,
    /// The camera's optical frame (`x` right, `y` down, `z` forward) in the
    /// reference frame: the camera's position is its translation.
    pub reference_from_camera: Se3Transform,
    /// The rig frame in the reference frame
    /// (`reference_from_camera * inverse(rig_from_camera)`), when the solve
    /// had the camera's [`CameraExtrinsics`].
    pub reference_from_rig: Option<Se3Transform>,
    /// Root mean square pixel error over the inlier tags' corners.
    pub rms_px: f64,
    pub inlier_tags: u32,
    /// With one inlier tag, that tag's own ambiguity
    /// ([`SquarePoseSolution::ambiguity`]); with more, the root mean square
    /// (truncated) error ratio of the chosen camera hypothesis to the best
    /// one rotated more than 5 degrees from it, over all tags, before the
    /// final refinement (0 when every hypothesis agrees).
    pub ambiguity: f64,
    /// Seen tags whose id is not among the known tags.
    pub unknown_tags: u32,
    /// Seen known tags whose own pose could not be solved.
    pub unsolved_tags: u32,
    /// Every seen known tag with an own pose, in input order.
    pub tags: Vec<MultiTagTagPose>,
    /// How the coplanar mirror check came out. With
    /// [`MirrorStatus::Ambiguous`] `valid` is false, yet the poses above are
    /// filled: the better-fitting branch, its mirror in `alternative`.
    pub mirror: MirrorStatus,
    /// The pose's RMS pixel error over its mirror's, over the same inlier
    /// corners, in `[0, 1]`: near 1 when the mirror fits as well. 0 when
    /// there is no mirror (the inliers are not in one plane, or the
    /// mirrored start refined back to this pose).
    pub mirror_ratio: f64,
    /// The mirror minimum of a coplanar solve, when it is a separate pose.
    pub alternative: Option<MultiTagAlternative>,
}

impl MultiTagPose {
    /// The ids of the tags the joint pose used (its inliers), in input
    /// order. Empty unless [`Self::valid`].
    pub fn used_tag_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.tags.iter().filter(|tag| tag.inlier).map(|tag| tag.id)
    }

    /// The corner noise this joint pose's residuals imply, in pixels per
    /// corner coordinate: the unbiased estimate. `rms_px` is the RMS corner
    /// distance over the `4k` inlier corners, so the squared coordinate
    /// residuals sum to `4k rms_px^2` over `8k - 6` degrees of freedom (six
    /// pose parameters). With one tag this is the single tag's
    /// `sqrt(2) rms` (the aruco crate's `residual_corner_sigma_px`); more
    /// tags give less, as the residuals are shared by more corners.
    pub fn corner_sigma_px(&self) -> f64 {
        let k = f64::from(self.inlier_tags.max(1));
        self.rms_px * (4.0 * k / (8.0 * k - 6.0)).sqrt()
    }
}

impl Default for MultiTagPose {
    fn default() -> Self {
        Self {
            status: CalibrationStatus::Uncalibrated,
            valid: false,
            camera_from_reference: se3_identity(),
            reference_from_camera: se3_identity(),
            reference_from_rig: None,
            rms_px: 0.0,
            inlier_tags: 0,
            ambiguity: 0.0,
            unknown_tags: 0,
            unsolved_tags: 0,
            tags: Vec::new(),
            mirror: MirrorStatus::Unique,
            mirror_ratio: 0.0,
            alternative: None,
        }
    }
}

/// A seen known tag in the joint solve.
#[derive(Clone, Copy, Debug)]
struct SolvedTag {
    reference_from_tag: Se3Transform,
    tag_from_reference: Se3Transform,
    reference_corners: [Point3; 4],
    pixels: [PixelCoordinate; 4],
}

/// The camera-in-reference solver: the known tags, parameters, and the
/// scratch of the joint solve.
#[derive(Clone, Debug, Default)]
pub struct MultiTagPoseSolver {
    known_tags: KnownTagPoses,
    config: MultiTagPoseConfig,
    /// Each solved tag, parallel to `MultiTagPose::tags`.
    solved: Vec<SolvedTag>,
    /// Corners of the tags in the current joint refinement.
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
    /// Camera hypotheses and their scores.
    hypotheses: Vec<(Se3Transform, f64)>,
    /// Refined hypotheses: the pose, its score and where it started.
    refined: Vec<(Se3Transform, f64, Se3Transform)>,
}

/// What a joint refinement may move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JointMode {
    /// Rotation and translation ([`MultiTagPoseSolver::solve_into`]).
    Full,
    /// Translation only, the rotation given
    /// ([`MultiTagPoseSolver::solve_with_rotation_into`]).
    TranslationOnly,
}

/// Inlier tags whose faces are within this angle of each other may lie in
/// one plane (the mirror check's first condition).
pub const COPLANAR_NORMAL_DEG: f64 = 5.0;
/// Inlier corners within this share of the set's extent from the first
/// tag's plane lie in it (the mirror check's second condition).
pub const COPLANAR_OFFSET: f64 = 0.05;
/// Floor added to both errors of [`MultiTagPose::mirror_ratio`], in pixels:
/// noise-free corners give errors at rounding level, whose ratio means
/// nothing.
const AMBIGUITY_FLOOR_PX: f64 = 1e-6;

/// The mirrored start of a coplanar pose: the plane's normal (`normal`, in
/// the reference frame) reflected about the line of sight to the centre of
/// `object` (the inlier corners), turning the pose about that centre. A
/// plane seen from afar fits its corners about as well tilted either way
/// about the line of sight: the joint form of a square's two IPPE poses.
/// `None` when the plane faces the camera head-on (one pose).
fn mirrored_start(
    camera_from_reference: &Se3Transform,
    normal: [f64; 3],
    object: &[Point3],
) -> Option<Se3Transform> {
    let mut centre = [0.0f64; 3];
    for corner in object {
        let p = point_vec(transform_point(camera_from_reference, *corner));
        centre = [centre[0] + p[0], centre[1] + p[1], centre[2] + p[2]];
    }
    let count = object.len().max(1) as f64;
    let centre = [centre[0] / count, centre[1] / count, centre[2] / count];
    let sight = normalized(centre);
    let n = normalized(mat_vec(camera_from_reference.rotation.m, normal));
    let along = dot(n, sight);
    let mirrored = [
        2.0 * along * sight[0] - n[0],
        2.0 * along * sight[1] - n[1],
        2.0 * along * sight[2] - n[2],
    ];
    let axis = cross(n, mirrored);
    let sin = dot(axis, axis).sqrt();
    if sin < 1e-9 {
        return None;
    }
    let angle = sin.atan2(dot(n, mirrored));
    let turn = rodrigues_to_matrix(RodriguesVector {
        x: axis[0] / sin * angle,
        y: axis[1] / sin * angle,
        z: axis[2] / sin * angle,
    });
    let t = camera_from_reference.translation;
    let turned_t = mat_vec(turn.m, [t.x, t.y, t.z]);
    let turned_centre = mat_vec(turn.m, centre);
    Some(Se3Transform {
        rotation: RotationMatrix3 {
            m: mat3_mul(turn.m, camera_from_reference.rotation.m),
        },
        translation: Translation3 {
            x: turned_t[0] + centre[0] - turned_centre[0],
            y: turned_t[1] + centre[1] - turned_centre[1],
            z: turned_t[2] + centre[2] - turned_centre[2],
        },
    })
}

/// A [`MultiTagAlternative`] for `camera_from_reference`.
fn alternative(
    camera_from_reference: Se3Transform,
    rms_px: f64,
    extrinsics: Option<&CameraExtrinsics>,
) -> MultiTagAlternative {
    let reference_from_camera = se3_inverse(camera_from_reference);
    MultiTagAlternative {
        camera_from_reference,
        reference_from_camera,
        reference_from_rig: extrinsics.map(|extrinsics| {
            se3_compose(
                reference_from_camera,
                se3_inverse(extrinsics.rig_from_camera),
            )
        }),
        rms_px,
    }
}

/// Distinct camera hypotheses refined jointly before choosing one.
const REFINED_HYPOTHESES: usize = 4;

/// Levenberg-Marquardt steps of each hypothesis's screening refinement.
const SCREEN_ITERATIONS: u32 = 8;

/// Two camera poses within 2 degrees and 2 % of their distance from the
/// reference origin: a joint refinement takes them to the same minimum.
fn near_pose(a: &Se3Transform, b: &Se3Transform) -> bool {
    let dx = a.translation.x - b.translation.x;
    let dy = a.translation.y - b.translation.y;
    let dz = a.translation.z - b.translation.z;
    let scale = (a.translation.x * a.translation.x
        + a.translation.y * a.translation.y
        + a.translation.z * a.translation.z)
        .sqrt()
        .max(1e-9);
    rotation_angle_between(&a.rotation, &b.rotation) < 2f64.to_radians()
        && (dx * dx + dy * dy + dz * dz).sqrt() < 0.02 * scale
}

impl MultiTagPoseSolver {
    /// A solver for `known_tags`, with its scratch sized for every tag of
    /// it.
    pub fn new(known_tags: KnownTagPoses, config: MultiTagPoseConfig) -> Self {
        let mut solver = Self {
            known_tags,
            config,
            ..Self::default()
        };
        solver.reserve(solver.known_tags.tags.len());
        solver
    }

    pub fn known_tags(&self) -> &KnownTagPoses {
        &self.known_tags
    }

    pub fn config(&self) -> &MultiTagPoseConfig {
        &self.config
    }

    /// Replaces the known tags; scratch grows to their count.
    pub fn set_known_tags(&mut self, known_tags: KnownTagPoses) {
        self.known_tags = known_tags;
        self.reserve(self.known_tags.tags.len());
    }

    pub fn set_config(&mut self, config: MultiTagPoseConfig) {
        self.config = config;
    }

    /// Grows the scratch for `tags` seen tags.
    pub fn reserve(&mut self, tags: usize) {
        self.solved.reserve(tags.saturating_sub(self.solved.len()));
        self.object
            .reserve((4 * tags).saturating_sub(self.object.len()));
        self.image
            .reserve((4 * tags).saturating_sub(self.image.len()));
        self.hypotheses
            .reserve((2 * tags).saturating_sub(self.hypotheses.len()));
        self.refined
            .reserve(REFINED_HYPOTHESES.saturating_sub(self.refined.len()));
    }

    /// Solves the camera pose from `observations` into `out` (whose tag
    /// list is reused: grow it once with `out.tags.reserve`). Returns
    /// `out.valid`. An uncalibrated `calibration` sets `out.status` to
    /// [`CalibrationStatus::Uncalibrated`] and solves nothing. A coplanar
    /// pose whose mirror fits about as well is not valid
    /// ([`MirrorStatus::Ambiguous`]); [`Self::solve_with_prior_into`] can
    /// choose between them.
    pub fn solve_into(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        out: &mut MultiTagPose,
    ) -> bool {
        self.solve_with_prior_into(observations, calibration, extrinsics, None, out)
    }

    /// [`Self::solve_into`] with an [`UpPrior`]: when the inlier tags lie in
    /// one plane and the solve has a mirror, the prior's odds
    /// ([`UpPrior::log_odds`], when it tells the two apart) multiply the
    /// corners' and the branch they favour by
    /// [`MultiTagPoseConfig::mirror_odds`] is the pose
    /// ([`MirrorStatus::Disambiguated`] when the prior was needed or
    /// overruled the corners). Nothing else changes: a pose without a mirror,
    /// or one the prior cannot judge, is the same with or without it.
    pub fn solve_with_prior_into(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        up: Option<&UpPrior>,
        out: &mut MultiTagPose,
    ) -> bool {
        self.solve_with_prior_and_corner_sigma_into(
            observations,
            calibration,
            extrinsics,
            up,
            DEFAULT_CORNER_SIGMA_PX,
            out,
        )
    }

    /// [`Self::solve_into`] with independently measured corner noise for
    /// the single-tag ambiguity scores. With one inlier the camera pose
    /// carries that score into fusion. With more inliers the joint score
    /// still comes from their competing camera hypotheses.
    ///
    /// See [`crate::solve_square_pnp_with_corner_sigma`] for units and valid
    /// values. An invalid sigma leaves no usable tag and returns `false`.
    pub fn solve_with_corner_sigma_into(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        corner_sigma_px: f64,
        out: &mut MultiTagPose,
    ) -> bool {
        self.solve_with_prior_and_corner_sigma_into(
            observations,
            calibration,
            extrinsics,
            None,
            corner_sigma_px,
            out,
        )
    }

    /// Combines the up prior for the coplanar mirror check with independently
    /// measured corner noise for the individual square ambiguity scores.
    pub fn solve_with_prior_and_corner_sigma_into(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        up: Option<&UpPrior>,
        corner_sigma_px: f64,
        out: &mut MultiTagPose,
    ) -> bool {
        if !self.begin(observations, calibration, corner_sigma_px, out) {
            return false;
        }

        // 2. Camera hypotheses from every tag's two poses, scored on all
        // tags (truncated squared error); the best few distinct ones are
        // refined on every tag with a loss that all but ignores the tags
        // they miss, and scored again.
        let threshold = self.config.inlier_threshold_px.max(1e-6);
        let truncation = threshold * threshold;
        self.object.clear();
        self.image.clear();
        for solved in &self.solved {
            self.object.extend_from_slice(&solved.reference_corners);
            self.image.extend_from_slice(&solved.pixels);
        }
        self.hypotheses.clear();
        for (tag, solved) in out.tags.iter().zip(&self.solved) {
            let single = tag.single;
            for candidate in [Some(single.best), single.alternative]
                .into_iter()
                .flatten()
            {
                let hypothesis =
                    se3_compose(candidate.camera_from_object, solved.tag_from_reference);
                let score = self.hypothesis_score(&hypothesis, calibration, truncation);
                self.hypotheses.push((hypothesis, score));
            }
        }
        self.hypotheses.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        // One tag's two hypotheses are its own poses already: the refined
        // best and the other IPPE branch.
        let single_tag = out.tags.len() == 1;
        let screen = PnpRefineConfig {
            max_iterations: self.config.max_iterations.min(SCREEN_ITERATIONS),
            loss: RobustLoss::Cauchy { c: threshold },
        };
        self.refined.clear();
        for index in 0..self.hypotheses.len() {
            if self.refined.len() >= REFINED_HYPOTHESES {
                break;
            }
            let (hypothesis, initial_score) = self.hypotheses[index];
            // A hypothesis next to one already refined would refine to the
            // same pose.
            if self.refined.iter().any(|(other, _, start)| {
                near_pose(start, &hypothesis) || near_pose(other, &hypothesis)
            }) {
                continue;
            }
            let (pose, score) = if single_tag {
                (hypothesis, initial_score)
            } else {
                let pose =
                    refine_pose_lm(&self.object, &self.image, calibration, hypothesis, screen)
                        .map_or(hypothesis, |refined| refined.camera_from_object);
                (pose, self.hypothesis_score(&pose, calibration, truncation))
            };
            self.refined.push((pose, score, hypothesis));
            // A pose that already explains every tag ends the search.
            if !single_tag {
                self.update_tag_errors(&pose, calibration, out);
                if out.tags.iter().all(|tag| tag.rms_px <= threshold) {
                    break;
                }
            }
        }
        let Some(&(camera_from_reference, best_score, _)) =
            self.refined.iter().min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        // The best hypothesis, refined or not, that disagrees with the
        // chosen one.
        let disagrees = |pose: &Se3Transform| {
            rotation_angle_between(&pose.rotation, &camera_from_reference.rotation)
                > 5f64.to_radians()
        };
        let rival_score = self
            .refined
            .iter()
            .filter(|(pose, _, _)| disagrees(pose))
            .map(|(_, score, _)| *score)
            .chain(
                self.hypotheses
                    .iter()
                    .filter(|(pose, _)| disagrees(pose))
                    .map(|(_, score)| *score),
            )
            .fold(f64::INFINITY, f64::min);
        let ambiguity = (best_score, rival_score);
        if !self.finish(
            camera_from_reference,
            JointMode::Full,
            single_tag,
            Some(ambiguity),
            calibration,
            extrinsics,
            out,
        ) {
            return false;
        }
        // 5. A coplanar pose and its mirror.
        self.check_mirror(calibration, extrinsics, up, out);
        out.valid
    }

    /// [`Self::solve_into`] with the rotation given: the rig's rotation in
    /// the reference frame (`reference_from_rig`'s rotation; the camera's own
    /// when `extrinsics` is `None`), known from outside the image, e.g. a
    /// rig's inertial heading with its pitch and roll. The image then only
    /// places the camera: three parameters instead of six, so no tag has a
    /// planar flip and a lone distant tag, whose rotation the corners barely
    /// fix, still gives a well-placed camera.
    ///
    /// 1. every known tag is solved on its own, as in [`Self::solve_into`]
    ///    (its own pose and error are still reported per tag);
    /// 2. each tag gives a camera translation in closed form for the given
    ///    rotation ([`translation_for_rotation`]), scored on the corners of
    ///    all tags; the best few distinct ones are refined on all corners
    ///    (translation only, Cauchy loss);
    /// 3. the best is refined on the tags it explains (Huber), until the
    ///    inlier set settles, as in [`Self::solve_into`].
    ///
    /// The pose's rotation is the given one exactly. `ambiguity` is 0: with
    /// the rotation given there is no second solution to choose between.
    /// How well the given rotation suits the corners shows in `rms_px` and
    /// in each tag's error against its own pose.
    pub fn solve_with_rotation_into(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        reference_from_rig: &RotationMatrix3,
        out: &mut MultiTagPose,
    ) -> bool {
        if !self.begin(observations, calibration, DEFAULT_CORNER_SIGMA_PX, out) {
            return false;
        }
        let reference_from_camera = match extrinsics {
            Some(extrinsics) => {
                mat3_mul(reference_from_rig.m, extrinsics.rig_from_camera.rotation.m)
            }
            None => reference_from_rig.m,
        };
        let rotation = RotationMatrix3 {
            m: transpose3(reference_from_camera),
        };

        // 2. One camera translation per tag for the given rotation, scored
        // on all tags; the best few distinct ones refined on all tags.
        let threshold = self.config.inlier_threshold_px.max(1e-6);
        let truncation = threshold * threshold;
        self.object.clear();
        self.image.clear();
        for solved in &self.solved {
            self.object.extend_from_slice(&solved.reference_corners);
            self.image.extend_from_slice(&solved.pixels);
        }
        self.hypotheses.clear();
        for solved in &self.solved {
            let Some(translation) = translation_for_rotation(
                &solved.reference_corners,
                &solved.pixels,
                calibration,
                &rotation,
            ) else {
                continue;
            };
            let hypothesis = Se3Transform {
                rotation,
                translation,
            };
            let score = self.hypothesis_score(&hypothesis, calibration, truncation);
            self.hypotheses.push((hypothesis, score));
        }
        self.hypotheses.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        let screen = PnpRefineConfig {
            max_iterations: self.config.max_iterations.min(SCREEN_ITERATIONS),
            loss: RobustLoss::Cauchy { c: threshold },
        };
        self.refined.clear();
        for index in 0..self.hypotheses.len() {
            if self.refined.len() >= REFINED_HYPOTHESES {
                break;
            }
            let (hypothesis, _) = self.hypotheses[index];
            if self.refined.iter().any(|(other, _, start)| {
                near_pose(start, &hypothesis) || near_pose(other, &hypothesis)
            }) {
                continue;
            }
            let pose =
                refine_translation_lm(&self.object, &self.image, calibration, hypothesis, screen)
                    .map_or(hypothesis, |refined| refined.camera_from_object);
            let score = self.hypothesis_score(&pose, calibration, truncation);
            self.refined.push((pose, score, hypothesis));
            self.update_tag_errors(&pose, calibration, out);
            if out.tags.iter().all(|tag| tag.rms_px <= threshold) {
                break;
            }
        }
        let Some(&(camera_from_reference, _, _)) =
            self.refined.iter().min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        self.finish(
            camera_from_reference,
            JointMode::TranslationOnly,
            false,
            None,
            calibration,
            extrinsics,
            out,
        )
    }

    /// Resets `out` and solves every known tag on its own (step 1 of both
    /// solves). `false` when nothing can be solved.
    fn begin(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        corner_sigma_px: f64,
        out: &mut MultiTagPose,
    ) -> bool {
        out.status = calibration.status();
        out.valid = false;
        out.camera_from_reference = se3_identity();
        out.reference_from_camera = se3_identity();
        out.reference_from_rig = None;
        out.rms_px = 0.0;
        out.inlier_tags = 0;
        out.ambiguity = 0.0;
        out.unknown_tags = 0;
        out.unsolved_tags = 0;
        out.tags.clear();
        out.mirror = MirrorStatus::Unique;
        out.mirror_ratio = 0.0;
        out.alternative = None;
        self.solved.clear();
        if out.status == CalibrationStatus::Uncalibrated {
            return false;
        }

        // 1. Each known tag on its own.
        for observation in observations {
            let Some(tag) = self.known_tags.tag(observation.id) else {
                out.unknown_tags += 1;
                continue;
            };
            let Some(single) = solve_square_pnp_with_corner_sigma(
                &observation.corners,
                tag.side,
                calibration,
                self.config.tag_refine,
                corner_sigma_px,
            ) else {
                out.unsolved_tags += 1;
                continue;
            };
            out.tags.push(MultiTagTagPose {
                id: observation.id,
                single,
                camera_from_tag: single.best.camera_from_object,
                rms_px: f64::INFINITY,
                inlier: false,
            });
            self.solved.push(SolvedTag {
                reference_from_tag: tag.reference_from_tag,
                tag_from_reference: se3_inverse(tag.reference_from_tag),
                reference_corners: tag.reference_corners(),
                pixels: observation.corners,
            });
        }
        !out.tags.is_empty()
    }

    /// Steps 3 and 4 of both solves: refines `camera_from_reference` on the
    /// tags it explains (Huber; `mode` says what moves) until the inlier set
    /// settles, and writes the poses. `lone_tag_refined`: one tag whose own
    /// refinement this pose already is. `ambiguity`: the chosen and the best
    /// rival hypothesis's scores (`None`: no rival, ambiguity 0).
    #[allow(clippy::too_many_arguments)]
    fn finish(
        &mut self,
        mut camera_from_reference: Se3Transform,
        mode: JointMode,
        lone_tag_refined: bool,
        ambiguity: Option<(f64, f64)>,
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        out: &mut MultiTagPose,
    ) -> bool {
        let threshold = self.config.inlier_threshold_px.max(1e-6);
        let single_tag = lone_tag_refined;
        // 3. Refine on the tags that pose explains (Huber), until the
        // inlier set settles.
        let joint = PnpRefineConfig {
            max_iterations: self.config.max_iterations,
            loss: RobustLoss::Huber {
                delta: self.config.huber_delta_px.max(1e-6),
            },
        };
        for round in 0..3 {
            self.update_tag_errors(&camera_from_reference, calibration, out);
            let mut changed = false;
            self.object.clear();
            self.image.clear();
            for (index, tag) in out.tags.iter_mut().enumerate() {
                let inlier = tag.rms_px <= threshold;
                changed |= inlier != tag.inlier;
                tag.inlier = inlier;
                if inlier {
                    self.object
                        .extend_from_slice(&self.solved[index].reference_corners);
                    self.image.extend_from_slice(&self.solved[index].pixels);
                }
            }
            if self.object.is_empty() {
                return false;
            }
            // Settled (or a lone tag, whose own refinement this was).
            if (round > 0 && !changed) || single_tag {
                break;
            }
            let refined = match mode {
                JointMode::Full => refine_pose_lm(
                    &self.object,
                    &self.image,
                    calibration,
                    camera_from_reference,
                    joint,
                ),
                JointMode::TranslationOnly => refine_translation_lm(
                    &self.object,
                    &self.image,
                    calibration,
                    camera_from_reference,
                    joint,
                ),
            };
            if let Some(refined) = refined {
                camera_from_reference = refined.camera_from_object;
            }
        }
        self.update_tag_errors(&camera_from_reference, calibration, out);
        let mut sum = 0.0;
        let mut inliers = 0u32;
        for tag in out.tags.iter_mut() {
            tag.inlier = tag.rms_px <= threshold;
            if tag.inlier {
                inliers += 1;
                sum += tag.rms_px * tag.rms_px;
            }
        }
        if inliers < self.config.min_inlier_tags.max(1) {
            return false;
        }

        // 4. The poses.
        out.valid = true;
        out.inlier_tags = inliers;
        out.rms_px = (sum / f64::from(inliers)).sqrt();
        out.ambiguity = match ambiguity {
            None => 0.0,
            Some(_) if inliers == 1 => out
                .tags
                .iter()
                .find(|tag| tag.inlier)
                .map_or(0.0, |tag| tag.single.ambiguity),
            Some((best_score, rival_score)) if rival_score.is_finite() => ((best_score + 1e-12)
                / (rival_score + 1e-12))
                .sqrt()
                .min(1.0),
            Some(_) => 0.0,
        };
        out.camera_from_reference = camera_from_reference;
        out.reference_from_camera = se3_inverse(camera_from_reference);
        out.reference_from_rig = extrinsics.map(|extrinsics| {
            se3_compose(
                out.reference_from_camera,
                se3_inverse(extrinsics.rig_from_camera),
            )
        });
        true
    }

    /// Step 5: when the inlier tags lie in one plane, refines the mirrored
    /// start on their corners and, when that is a separate minimum, reports
    /// it as `out.alternative` (the better fit of the two becomes the pose),
    /// with the ratio of their errors and the decision ([`MirrorStatus`]).
    fn check_mirror(
        &mut self,
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        up: Option<&UpPrior>,
        out: &mut MultiTagPose,
    ) {
        let Some(normal) = self.inlier_plane(out) else {
            return;
        };
        self.object.clear();
        self.image.clear();
        for (index, tag) in out.tags.iter().enumerate() {
            if tag.inlier {
                self.object
                    .extend_from_slice(&self.solved[index].reference_corners);
                self.image.extend_from_slice(&self.solved[index].pixels);
            }
        }
        let pose = out.camera_from_reference;
        let Some(start) = mirrored_start(&pose, normal, &self.object) else {
            return;
        };
        let joint = PnpRefineConfig {
            max_iterations: self.config.max_iterations,
            loss: RobustLoss::Huber {
                delta: self.config.huber_delta_px.max(1e-6),
            },
        };
        let Some(mirror) = refine_pose_lm(&self.object, &self.image, calibration, start, joint)
            .map(|refined| refined.camera_from_object)
        else {
            return;
        };
        if near_pose(&mirror, &pose) {
            return;
        }
        let Some(mirror_rms) = self.inlier_rms(&mirror, calibration) else {
            return;
        };
        // The better fit of the two is the pose.
        let mut other = (pose, out.rms_px);
        if mirror_rms < out.rms_px {
            self.set_pose(mirror, calibration, extrinsics, out);
        } else {
            other = (mirror, mirror_rms);
        }
        let ratio = ((out.rms_px + AMBIGUITY_FLOOR_PX) / (other.1 + AMBIGUITY_FLOOR_PX)).min(1.0);
        out.mirror_ratio = ratio;
        out.alternative = Some(alternative(other.0, other.1, extrinsics));
        // The log odds of the pose over its mirror on the corners (see
        // `DEFAULT_MIRROR_ODDS`), then with the prior's.
        let dof = f64::from(8 * out.inlier_tags.max(1) - 6);
        let fit = (1.0 / (ratio * ratio) - 1.0) * dof * 0.5;
        let rig_rotation = |camera_from_reference: &Se3Transform| {
            let reference_from_camera = se3_inverse(*camera_from_reference);
            match extrinsics {
                Some(extrinsics) => RotationMatrix3 {
                    m: mat3_mul(
                        reference_from_camera.rotation.m,
                        transpose3(extrinsics.rig_from_camera.rotation.m),
                    ),
                },
                None => reference_from_camera.rotation,
            }
        };
        let prior = up.and_then(|up| {
            up.log_odds(
                &rig_rotation(&out.camera_from_reference),
                &rig_rotation(&other.0),
            )
        });
        let threshold = self.config.mirror_odds.max(1.0).ln();
        let total = fit + prior.unwrap_or(0.0);
        if total >= threshold {
            if fit < threshold {
                out.mirror = MirrorStatus::Disambiguated;
            }
        } else if total <= -threshold {
            // The prior overrules the corners: the mirror is the pose.
            let kept = (out.camera_from_reference, out.rms_px);
            self.set_pose(other.0, calibration, extrinsics, out);
            out.alternative = Some(alternative(kept.0, kept.1, extrinsics));
            out.mirror = MirrorStatus::Disambiguated;
        } else {
            out.mirror = MirrorStatus::Ambiguous;
            out.valid = false;
        }
    }

    /// The inlier tags' common face normal in the reference frame, when
    /// they lie in one plane: every inlier's face within
    /// [`COPLANAR_NORMAL_DEG`] of the first's and every inlier corner within
    /// [`COPLANAR_OFFSET`] of the set's extent from the first's plane.
    fn inlier_plane(&self, out: &MultiTagPose) -> Option<[f64; 3]> {
        let mut inliers = out
            .tags
            .iter()
            .zip(&self.solved)
            .filter(|(tag, _)| tag.inlier)
            .map(|(_, solved)| solved);
        let first = inliers.next()?;
        let column = |pose: &Se3Transform| {
            [
                pose.rotation.m[0][2],
                pose.rotation.m[1][2],
                pose.rotation.m[2][2],
            ]
        };
        let normal = column(&first.reference_from_tag);
        let origin = point_vec(first.reference_corners[0]);
        let mut extent = 0.0f64;
        let mut offset = 0.0f64;
        let cos_limit = COPLANAR_NORMAL_DEG.to_radians().cos();
        for solved in core::iter::once(first).chain(inliers) {
            if dot(column(&solved.reference_from_tag), normal) < cos_limit {
                return None;
            }
            for corner in &solved.reference_corners {
                let d = point_vec(*corner);
                let d = [d[0] - origin[0], d[1] - origin[1], d[2] - origin[2]];
                extent = extent.max(dot(d, d).sqrt());
                offset = offset.max(dot(d, normal).abs());
            }
        }
        (offset <= COPLANAR_OFFSET * extent).then_some(normal)
    }

    /// RMS pixel error of the inlier corners (`self.object`, `self.image`)
    /// under `camera_from_reference`; `None` when a corner falls behind it.
    fn inlier_rms(
        &self,
        camera_from_reference: &Se3Transform,
        calibration: &CameraCalibration,
    ) -> Option<f64> {
        let mut sum = 0.0;
        for (corner, pixel) in self.object.iter().zip(&self.image) {
            let projected = project_camera_point_checked(
                transform_point(camera_from_reference, *corner),
                calibration,
            )?;
            let du = projected.u - pixel.u;
            let dv = projected.v - pixel.v;
            sum += du * du + dv * dv;
        }
        Some((sum / self.object.len().max(1) as f64).sqrt())
    }

    /// Makes `camera_from_reference` the pose of `out`, on the same inlier
    /// tags: the poses, each tag's error under it and the inliers' RMS.
    fn set_pose(
        &self,
        camera_from_reference: Se3Transform,
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        out: &mut MultiTagPose,
    ) {
        self.update_tag_errors(&camera_from_reference, calibration, out);
        let mut sum = 0.0;
        let mut inliers = 0u32;
        for tag in out.tags.iter().filter(|tag| tag.inlier) {
            inliers += 1;
            sum += tag.rms_px * tag.rms_px;
        }
        out.rms_px = (sum / f64::from(inliers.max(1))).sqrt();
        out.camera_from_reference = camera_from_reference;
        out.reference_from_camera = se3_inverse(camera_from_reference);
        out.reference_from_rig = extrinsics.map(|extrinsics| {
            se3_compose(
                out.reference_from_camera,
                se3_inverse(extrinsics.rig_from_camera),
            )
        });
    }

    /// Mean truncated squared pixel error of every solved tag's corners
    /// under `camera_from_reference`.
    fn hypothesis_score(
        &self,
        camera_from_reference: &Se3Transform,
        calibration: &CameraCalibration,
        truncation: f64,
    ) -> f64 {
        let mut sum = 0.0;
        let mut count = 0usize;
        for solved in &self.solved {
            for (corner, pixel) in solved.reference_corners.iter().zip(&solved.pixels) {
                let error = project_camera_point_checked(
                    transform_point(camera_from_reference, *corner),
                    calibration,
                )
                .map_or(truncation, |projected| {
                    let du = projected.u - pixel.u;
                    let dv = projected.v - pixel.v;
                    (du * du + dv * dv).min(truncation)
                });
                sum += error;
                count += 1;
            }
        }
        sum / count.max(1) as f64
    }

    fn update_tag_errors(
        &self,
        camera_from_reference: &Se3Transform,
        calibration: &CameraCalibration,
        out: &mut MultiTagPose,
    ) {
        for (tag, solved) in out.tags.iter_mut().zip(&self.solved) {
            tag.camera_from_tag = se3_compose(*camera_from_reference, solved.reference_from_tag);
            let mut sum = 0.0;
            let mut behind = false;
            for (corner, pixel) in solved.reference_corners.iter().zip(&solved.pixels) {
                match project_camera_point_checked(
                    transform_point(camera_from_reference, *corner),
                    calibration,
                ) {
                    Some(projected) => {
                        let du = projected.u - pixel.u;
                        let dv = projected.v - pixel.v;
                        sum += du * du + dv * dv;
                    }
                    None => behind = true,
                }
            }
            tag.rms_px = if behind {
                f64::INFINITY
            } else {
                (sum * 0.25).sqrt()
            };
        }
    }
}

/// The quaternion (`w`, `x`, `y`, `z`) of a pose's rotation.
pub fn se3_quaternion(pose: &Se3Transform) -> Quaternion {
    quaternion_from_rotation_matrix(pose.rotation)
}
