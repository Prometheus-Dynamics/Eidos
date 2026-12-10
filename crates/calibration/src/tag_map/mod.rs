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
//!    pose in the reference frame.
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
use crate::types::mat3_mul;
use crate::{
    CalibrationStatus, CameraCalibration, PixelCoordinate, PnpRefineConfig, Point3, Quaternion,
    RobustLoss, RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3,
    project_camera_point_checked, quaternion_from_rotation_matrix, refine_pose_lm,
    refine_translation_lm, rotation_angle_between, se3_adjoint_covariance, se3_compose,
    se3_identity, se3_inverse, solve_square_pnp, square_object_corners, transform_point,
    translation_for_rotation,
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
}

impl Default for MultiTagPoseConfig {
    fn default() -> Self {
        Self {
            tag_refine: PnpRefineConfig::default(),
            max_iterations: 30,
            huber_delta_px: 2.0,
            inlier_threshold_px: 4.0,
            min_inlier_tags: 1,
        }
    }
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
    /// [`CalibrationStatus::Uncalibrated`] and solves nothing.
    pub fn solve_into(
        &mut self,
        observations: &[TagCorners],
        calibration: &CameraCalibration,
        extrinsics: Option<&CameraExtrinsics>,
        out: &mut MultiTagPose,
    ) -> bool {
        if !self.begin(observations, calibration, out) {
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
        // One tag's two hypotheses are its own refined poses already.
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
        self.finish(
            camera_from_reference,
            JointMode::Full,
            single_tag,
            Some(ambiguity),
            calibration,
            extrinsics,
            out,
        )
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
        if !self.begin(observations, calibration, out) {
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
            let Some(single) = solve_square_pnp(
                &observation.corners,
                tag.side,
                calibration,
                self.config.tag_refine,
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
