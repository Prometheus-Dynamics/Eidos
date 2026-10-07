//! One camera pose from every visible square tag of a known layout.
//!
//! A [`FieldLayout`] places each tag id in a fixed "field" frame
//! (`field_from_tag`, with the tag frame of
//! [`crate::square_object_corners`]). [`FieldPoseSolver::solve_into`] takes
//! the corners of the tags a camera sees and:
//!
//! 1. solves every known tag on its own ([`crate::solve_square_pnp`], both
//!    IPPE poses, refined in the distorted image);
//! 2. turns each of those poses into a camera-in-field hypothesis and
//!    scores it against the corners of all tags (truncated squared pixel
//!    error), keeping the best: one wrong tag, or the wrong flip of a
//!    small tag, cannot carry the solution;
//! 3. refines that hypothesis on the corners of every tag it explains
//!    (Levenberg-Marquardt with a Huber loss, in the distorted image),
//!    drops tags whose corners stay off by more than the inlier threshold,
//!    and refines again on the rest;
//! 4. reports the camera in the field and, given the camera's mount on a
//!    robot ([`CameraExtrinsics`]), the robot in the field.
//!
//! The solver keeps its scratch: after the first frames with the most tags
//! it makes no allocation.

use crate::{
    CalibrationStatus, CameraCalibration, PixelCoordinate, PnpRefineConfig, Point3, Quaternion,
    RobustLoss, RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3,
    project_camera_point_checked, quaternion_from_rotation_matrix, refine_pose_lm,
    rotation_angle_between, rotation_matrix_from_quaternion, se3_compose, se3_identity,
    se3_inverse, solve_square_pnp, square_object_corners, transform_point,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// One tag of a [`FieldLayout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldTag {
    pub id: u32,
    /// Edge length of the tag's square (the black border's outer edge for
    /// ArUco and AprilTag markers), in the layout's length unit.
    pub side: f64,
    /// The tag's pose in the field: a point in the tag frame
    /// ([`crate::square_object_corners`]: `x` right and `y` down the
    /// marker's face, `z` into the marker) is `field_from_tag * point` in
    /// the field.
    pub field_from_tag: Se3Transform,
}

impl FieldTag {
    /// The tag's corners in the field frame, in marker corner order.
    pub fn field_corners(&self) -> [Point3; 4] {
        square_object_corners(self.side).map(|corner| transform_point(&self.field_from_tag, corner))
    }
}

/// Where every tag of a field is: the typed layout the field solver reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldLayout {
    pub tags: Vec<FieldTag>,
}

/// Why [`FieldLayout::parse_text`] rejected a layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldLayoutParseError {
    /// Line `line` (1-based) is not `tag <id> <side> <x> <y> <z> <qw> <qx>
    /// <qy> <qz>`.
    Malformed { line: usize },
    /// Line `line` gives a tag id an earlier line gave.
    DuplicateId { line: usize, id: u32 },
    /// Line `line` has a side that is not positive or a zero quaternion.
    InvalidValue { line: usize },
}

impl FieldLayout {
    pub fn new(tags: Vec<FieldTag>) -> Self {
        Self { tags }
    }

    /// The tag with `id`.
    pub fn tag(&self, id: u32) -> Option<&FieldTag> {
        self.tags.iter().find(|tag| tag.id == id)
    }

    /// Parses the plain-text layout description: one tag per line,
    ///
    /// ```text
    /// # id side  x    y    z     qw  qx  qy  qz   (field_from_tag)
    /// tag 1  0.165 1.0  0.0  0.5   1.0 0.0 0.0 0.0
    /// ```
    ///
    /// with the tag's translation in the field and its rotation as a unit
    /// quaternion (normalized here). Blank lines and text after `#` are
    /// ignored.
    pub fn parse_text(text: &str) -> Result<Self, FieldLayoutParseError> {
        let mut tags = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let content = raw.split('#').next().unwrap_or("").trim();
            if content.is_empty() {
                continue;
            }
            let mut fields = content.split_whitespace();
            if fields.next() != Some("tag") {
                return Err(FieldLayoutParseError::Malformed { line });
            }
            let id: u32 = fields
                .next()
                .and_then(|value| value.parse().ok())
                .ok_or(FieldLayoutParseError::Malformed { line })?;
            let mut values = [0.0f64; 8];
            for value in &mut values {
                *value = fields
                    .next()
                    .and_then(|value| value.parse().ok())
                    .ok_or(FieldLayoutParseError::Malformed { line })?;
            }
            if fields.next().is_some() {
                return Err(FieldLayoutParseError::Malformed { line });
            }
            let [side, x, y, z, qw, qx, qy, qz] = values;
            let q_norm = (qw * qw + qx * qx + qy * qy + qz * qz).sqrt();
            if !(side.is_finite() && side > 0.0)
                || !q_norm.is_normal()
                || values.iter().any(|value| !value.is_finite())
            {
                return Err(FieldLayoutParseError::InvalidValue { line });
            }
            if tags.iter().any(|tag: &FieldTag| tag.id == id) {
                return Err(FieldLayoutParseError::DuplicateId { line, id });
            }
            tags.push(FieldTag {
                id,
                side,
                field_from_tag: Se3Transform {
                    rotation: rotation_matrix_from_quaternion(Quaternion {
                        w: qw,
                        x: qx,
                        y: qy,
                        z: qz,
                    }),
                    translation: Translation3 { x, y, z },
                },
            });
        }
        Ok(Self { tags })
    }
}

/// How a camera sits on the robot it localizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraExtrinsics {
    /// The camera's optical frame (`x` right, `y` down, `z` forward) in the
    /// robot frame: a camera-frame point is `robot_from_camera * point` in
    /// the robot frame.
    pub robot_from_camera: Se3Transform,
}

impl CameraExtrinsics {
    /// The camera's optical frame as the robot sees it.
    pub fn new(robot_from_camera: Se3Transform) -> Self {
        Self { robot_from_camera }
    }

    /// From the pose of the camera's *body* frame in the robot frame, the
    /// convention robot frames usually have: `x` forward along the optical
    /// axis, `y` left, `z` up. The optical frame is that body frame turned
    /// so `z` is forward, `x` right and `y` down.
    pub fn from_body_pose(robot_from_camera_body: Se3Transform) -> Self {
        Self {
            robot_from_camera: se3_compose(robot_from_camera_body, body_from_optical()),
        }
    }
}

/// The optical frame in a forward-left-up body frame.
pub fn body_from_optical() -> Se3Transform {
    Se3Transform {
        // Optical x (right) is body -y, optical y (down) is body -z,
        // optical z (forward) is body x.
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

/// The corners of one tag the camera sees, in pixels of the distorted
/// image and marker corner order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagCorners {
    pub id: u32,
    pub corners: [PixelCoordinate; 4],
}

/// Parameters of [`FieldPoseSolver`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldPoseConfig {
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

impl Default for FieldPoseConfig {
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

/// One seen tag of a [`FieldPose`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldTagPose {
    pub id: u32,
    /// The tag's own pose in the camera frame, from its corners alone.
    pub single: SquarePoseSolution,
    /// The tag's pose in the camera frame implied by the joint camera pose
    /// and the layout (`camera_from_field * field_from_tag`).
    pub camera_from_tag: Se3Transform,
    /// Root mean square pixel error of the tag's corners under the joint
    /// pose; infinite when a corner falls behind the camera.
    pub field_rms_px: f64,
    /// The joint pose used this tag.
    pub inlier: bool,
}

/// The camera pose in the field from all seen tags.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldPose {
    /// [`CalibrationStatus::Uncalibrated`] when the solve had no usable
    /// calibration: nothing was solved, `valid` is false and `tags` is
    /// empty.
    pub status: CalibrationStatus,
    /// A pose was found; the poses below are meaningless otherwise.
    pub valid: bool,
    /// The field in the camera's optical frame.
    pub camera_from_field: Se3Transform,
    /// The camera's optical frame in the field: the camera's position is
    /// its translation.
    pub field_from_camera: Se3Transform,
    /// The robot frame in the field, when the solve had the camera's
    /// [`CameraExtrinsics`].
    pub field_from_robot: Option<Se3Transform>,
    /// Root mean square pixel error over the inlier tags' corners.
    pub rms_px: f64,
    pub inlier_tags: u32,
    /// With one inlier tag, that tag's own ambiguity
    /// ([`SquarePoseSolution::ambiguity`]); with more, the root mean square
    /// (truncated) error ratio of the chosen camera hypothesis to the best
    /// one rotated more than 5 degrees from it, over all tags, before the
    /// final refinement (0 when every hypothesis agrees).
    pub ambiguity: f64,
    /// Seen tags with an id the layout does not have.
    pub unknown_tags: u32,
    /// Seen tags of the layout whose own pose could not be solved.
    pub unsolved_tags: u32,
    /// Every seen layout tag with an own pose, in input order.
    pub tags: Vec<FieldTagPose>,
}

impl Default for FieldPose {
    fn default() -> Self {
        Self {
            status: CalibrationStatus::Uncalibrated,
            valid: false,
            camera_from_field: se3_identity(),
            field_from_camera: se3_identity(),
            field_from_robot: None,
            rms_px: 0.0,
            inlier_tags: 0,
            ambiguity: 0.0,
            unknown_tags: 0,
            unsolved_tags: 0,
            tags: Vec::new(),
        }
    }
}

/// A seen layout tag in the joint solve.
#[derive(Clone, Copy, Debug)]
struct SolvedTag {
    field_from_tag: Se3Transform,
    tag_from_field: Se3Transform,
    field_corners: [Point3; 4],
    pixels: [PixelCoordinate; 4],
}

/// The camera-in-field solver: a layout, parameters, and the scratch of
/// the joint solve.
#[derive(Clone, Debug, Default)]
pub struct FieldPoseSolver {
    layout: FieldLayout,
    config: FieldPoseConfig,
    /// Each solved tag, parallel to `FieldPose::tags`.
    solved: Vec<SolvedTag>,
    /// Corners of the tags in the current joint refinement.
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
    /// Camera hypotheses and their scores.
    hypotheses: Vec<(Se3Transform, f64)>,
    /// Refined hypotheses: the pose, its score and where it started.
    refined: Vec<(Se3Transform, f64, Se3Transform)>,
}

/// Distinct camera hypotheses refined jointly before choosing one.
const REFINED_HYPOTHESES: usize = 4;

/// Levenberg-Marquardt steps of each hypothesis's screening refinement.
const SCREEN_ITERATIONS: u32 = 8;

/// Two camera poses within 2 degrees and 2 % of their distance from the
/// field origin: a joint refinement takes them to the same minimum.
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

impl FieldPoseSolver {
    /// A solver for `layout`, with its scratch sized for every tag of it.
    pub fn new(layout: FieldLayout, config: FieldPoseConfig) -> Self {
        let mut solver = Self {
            layout,
            config,
            ..Self::default()
        };
        solver.reserve(solver.layout.tags.len());
        solver
    }

    pub fn layout(&self) -> &FieldLayout {
        &self.layout
    }

    pub fn config(&self) -> &FieldPoseConfig {
        &self.config
    }

    /// Replaces the layout; scratch grows to its tag count.
    pub fn set_layout(&mut self, layout: FieldLayout) {
        self.layout = layout;
        self.reserve(self.layout.tags.len());
    }

    pub fn set_config(&mut self, config: FieldPoseConfig) {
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
        out: &mut FieldPose,
    ) -> bool {
        out.status = calibration.status();
        out.valid = false;
        out.camera_from_field = se3_identity();
        out.field_from_camera = se3_identity();
        out.field_from_robot = None;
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
            let Some(tag) = self.layout.tag(observation.id) else {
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
            out.tags.push(FieldTagPose {
                id: observation.id,
                single,
                camera_from_tag: single.best.camera_from_object,
                field_rms_px: f64::INFINITY,
                inlier: false,
            });
            self.solved.push(SolvedTag {
                field_from_tag: tag.field_from_tag,
                tag_from_field: se3_inverse(tag.field_from_tag),
                field_corners: tag.field_corners(),
                pixels: observation.corners,
            });
        }
        if out.tags.is_empty() {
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
            self.object.extend_from_slice(&solved.field_corners);
            self.image.extend_from_slice(&solved.pixels);
        }
        self.hypotheses.clear();
        for (tag, solved) in out.tags.iter().zip(&self.solved) {
            let single = tag.single;
            for candidate in [Some(single.best), single.alternative]
                .into_iter()
                .flatten()
            {
                let hypothesis = se3_compose(candidate.camera_from_object, solved.tag_from_field);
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
                if out.tags.iter().all(|tag| tag.field_rms_px <= threshold) {
                    break;
                }
            }
        }
        let Some(&(mut camera_from_field, best_score, _)) =
            self.refined.iter().min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        // The best hypothesis, refined or not, that disagrees with the
        // chosen one.
        let disagrees = |pose: &Se3Transform| {
            rotation_angle_between(&pose.rotation, &camera_from_field.rotation) > 5f64.to_radians()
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

        // 3. Refine on the tags that pose explains (Huber), until the
        // inlier set settles.
        let joint = PnpRefineConfig {
            max_iterations: self.config.max_iterations,
            loss: RobustLoss::Huber {
                delta: self.config.huber_delta_px.max(1e-6),
            },
        };
        for round in 0..3 {
            self.update_tag_errors(&camera_from_field, calibration, out);
            let mut changed = false;
            self.object.clear();
            self.image.clear();
            for (index, tag) in out.tags.iter_mut().enumerate() {
                let inlier = tag.field_rms_px <= threshold;
                changed |= inlier != tag.inlier;
                tag.inlier = inlier;
                if inlier {
                    self.object
                        .extend_from_slice(&self.solved[index].field_corners);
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
            if let Some(refined) = refine_pose_lm(
                &self.object,
                &self.image,
                calibration,
                camera_from_field,
                joint,
            ) {
                camera_from_field = refined.camera_from_object;
            }
        }
        self.update_tag_errors(&camera_from_field, calibration, out);
        let mut sum = 0.0;
        let mut inliers = 0u32;
        for tag in out.tags.iter_mut() {
            tag.inlier = tag.field_rms_px <= threshold;
            if tag.inlier {
                inliers += 1;
                sum += tag.field_rms_px * tag.field_rms_px;
            }
        }
        if inliers < self.config.min_inlier_tags.max(1) {
            return false;
        }

        // 4. The poses.
        out.valid = true;
        out.inlier_tags = inliers;
        out.rms_px = (sum / f64::from(inliers)).sqrt();
        out.ambiguity = if inliers == 1 {
            out.tags
                .iter()
                .find(|tag| tag.inlier)
                .map_or(0.0, |tag| tag.single.ambiguity)
        } else if rival_score.is_finite() {
            ((best_score + 1e-12) / (rival_score + 1e-12))
                .sqrt()
                .min(1.0)
        } else {
            0.0
        };
        out.camera_from_field = camera_from_field;
        out.field_from_camera = se3_inverse(camera_from_field);
        out.field_from_robot = extrinsics.map(|extrinsics| {
            se3_compose(
                out.field_from_camera,
                se3_inverse(extrinsics.robot_from_camera),
            )
        });
        true
    }

    /// Mean truncated squared pixel error of every solved tag's corners
    /// under `camera_from_field`.
    fn hypothesis_score(
        &self,
        camera_from_field: &Se3Transform,
        calibration: &CameraCalibration,
        truncation: f64,
    ) -> f64 {
        let mut sum = 0.0;
        let mut count = 0usize;
        for solved in &self.solved {
            for (corner, pixel) in solved.field_corners.iter().zip(&solved.pixels) {
                let error = project_camera_point_checked(
                    transform_point(camera_from_field, *corner),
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
        camera_from_field: &Se3Transform,
        calibration: &CameraCalibration,
        out: &mut FieldPose,
    ) {
        for (tag, solved) in out.tags.iter_mut().zip(&self.solved) {
            tag.camera_from_tag = se3_compose(*camera_from_field, solved.field_from_tag);
            let mut sum = 0.0;
            let mut behind = false;
            for (corner, pixel) in solved.field_corners.iter().zip(&solved.pixels) {
                match project_camera_point_checked(
                    transform_point(camera_from_field, *corner),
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
            tag.field_rms_px = if behind {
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
