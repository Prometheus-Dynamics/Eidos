//! The pose of a camera rig from the tags its cameras see, at one
//! timestamp, given each tag's pose in the reference frame.
//!
//! [`RigPoseSolver::solve_into`] takes the corners of every tag every
//! camera of a [`Rig`] sees and a [`KnownTagPoses`] map, and:
//!
//! 1. solves every seen known tag on its own in its camera
//!    ([`crate::solve_square_pnp`]: both IPPE poses, refined in the
//!    distorted image);
//! 2. turns each of those poses into a rig-in-reference hypothesis (one tag
//!    is a minimal sample, so every hypothesis of the largest tags is
//!    tried rather than a random draw) and scores it on the corners of every
//!    tag in every camera (truncated squared pixel error). The best few
//!    distinct hypotheses are refined on all corners with a Cauchy loss,
//!    wide first and then narrowed to the inlier threshold, and scored again: a wrong detection, or the wrong flip of a small tag,
//!    cannot carry the solution, and a tag seen by a second camera or next
//!    to another tag resolves the flip;
//! 3. refines the winner jointly over every camera and corner it explains
//!    (Levenberg-Marquardt, Huber loss by default), drops tags whose corners
//!    stay off by more than the inlier threshold, and refines again;
//! 4. reports the pose ([`RigPose`]: `reference_from_rig`, its covariance
//!    and the caller's timestamp) and every tag's residual.
//!
//! One camera with one tag works (the tag's own IPPE choice, refined);
//! cameras that see nothing simply add no corners. The covariance is
//! `sigma^2 (J^T W J)^-1` over the inlier corners at the solution, with
//! `sigma` the configured pixel noise.
//!
//! The solver keeps its scratch: after the frames with the most tags it
//! makes no allocation.

use super::{RigPose, cholesky_inverse, cholesky_solve, corner_block, left_step};
use crate::{
    CalibrationStatus, KnownTagPoses, PixelCoordinate, PnpRefineConfig, Point3, RobustLoss,
    Se3Transform, SquarePoseSolution, TagCorners, project_camera_point_checked, robust_loss_weight,
    rotation_angle_between, se3_compose, se3_inverse, solve_square_pnp, transform_point,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use super::Rig;

/// One tag one camera of the rig sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigTagObservation {
    /// Index of the camera in the [`Rig`].
    pub camera: usize,
    pub tag: TagCorners,
}

/// Parameters of [`RigPoseSolver`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigPoseConfig {
    /// Refinement of each tag's own pose in its camera.
    pub tag_refine: PnpRefineConfig,
    /// Most Levenberg-Marquardt steps of each joint refinement.
    pub max_iterations: u32,
    /// Loss of the joint refinement on each corner's pixel residual.
    pub loss: RobustLoss,
    /// A tag whose corners the joint pose misses by more than this root
    /// mean square, in pixels, is an outlier.
    pub inlier_threshold_px: f64,
    /// Fewest inlier tags of a solution.
    pub min_inlier_tags: u32,
    /// Most tag observations whose poses become hypotheses (the largest in
    /// the image first); each gives up to two.
    pub max_hypothesis_tags: usize,
    /// Standard deviation of a corner's pixel noise, per axis: scales the
    /// covariance.
    pub pixel_sigma: f64,
}

impl Default for RigPoseConfig {
    fn default() -> Self {
        Self {
            tag_refine: PnpRefineConfig::default(),
            max_iterations: 30,
            loss: RobustLoss::Huber { delta: 2.0 },
            inlier_threshold_px: 4.0,
            min_inlier_tags: 1,
            max_hypothesis_tags: 32,
            pixel_sigma: 1.0,
        }
    }
}

/// One seen known tag of a [`RigPoseEstimate`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigTagResidual {
    pub camera: usize,
    pub id: u32,
    /// The tag's own pose in its camera, from its corners alone.
    pub single: SquarePoseSolution,
    /// Each corner's pixel residual (observed minus projected) under the
    /// joint pose; zero for a corner behind the camera.
    pub corner_residuals: [[f64; 2]; 4],
    /// Root mean square pixel error of the corners under the joint pose;
    /// infinite when a corner falls behind the camera.
    pub rms_px: f64,
    /// The joint pose used this tag.
    pub inlier: bool,
}

/// The rig's pose from all seen known tags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigPoseEstimate {
    /// A pose was found; the pose below is meaningless otherwise.
    pub valid: bool,
    /// The pose, its covariance and the timestamp.
    pub pose: RigPose,
    /// Root mean square pixel error over the inlier tags' corners.
    pub rms_px: f64,
    pub inlier_tags: u32,
    /// Cameras with at least one inlier tag.
    pub cameras_used: u32,
    /// The (truncated) error ratio of the chosen hypothesis to the best one
    /// rotated more than 5 degrees from it, over all tags, before the final
    /// refinement: near 0 the pose is certain, near 1 another pose explains
    /// the corners about as well (one small tag seen head-on). With a single
    /// inlier tag, that tag's own ambiguity.
    pub ambiguity: f64,
    /// Seen tags whose id is not in the map.
    pub unknown_tags: u32,
    /// Seen known tags whose own pose could not be solved, or whose camera
    /// is not in the rig or not calibrated.
    pub unsolved_tags: u32,
    /// Accepted steps of the final refinement.
    pub iterations: u32,
    /// Every seen known tag with an own pose, in input order.
    pub tags: Vec<RigTagResidual>,
}

impl RigPoseEstimate {
    /// The (camera, id) pairs the pose used, in input order.
    pub fn used_tags(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.tags
            .iter()
            .filter(|tag| tag.inlier)
            .map(|tag| (tag.camera, tag.id))
    }
}

/// A solved tag observation.
#[derive(Clone, Copy, Debug)]
struct SolvedTag {
    camera: usize,
    reference_corners: [Point3; 4],
    pixels: [PixelCoordinate; 4],
    tag_from_reference: Se3Transform,
    area_px: f64,
}

/// The rig-in-reference solver: parameters and the scratch of the joint
/// solve.
#[derive(Clone, Debug, Default)]
pub struct RigPoseSolver {
    config: RigPoseConfig,
    solved: Vec<SolvedTag>,
    /// Indices into `solved` of the corners in the current refinement.
    active: Vec<usize>,
    /// Order of `solved` by image area, largest first.
    order: Vec<usize>,
    /// `rig_from_reference` hypotheses and their scores.
    hypotheses: Vec<(Se3Transform, f64)>,
    /// Refined hypotheses: the pose, its score and where it started.
    refined: Vec<(Se3Transform, f64, Se3Transform)>,
}

/// Distinct hypotheses refined jointly before choosing one.
const REFINED_HYPOTHESES: usize = 4;

/// Levenberg-Marquardt steps of each stage of a hypothesis's screening
/// refinement.
const SCREEN_ITERATIONS: u32 = 8;

/// Cauchy scales of the screening stages, in inlier thresholds.
const SCREEN_SCALES: [f64; 3] = [8.0, 2.0, 1.0];

/// The pixel error a corner behind its camera counts as in a refinement.
const BEHIND_CAMERA_PX: f64 = 1000.0;

/// Damping past which a refinement stops.
const MAX_LAMBDA: f64 = 1e8;

/// Two rig poses within 2 degrees and 2 % of their distance from the
/// reference origin.
fn near_pose(a: &Se3Transform, b: &Se3Transform) -> bool {
    let dx = a.translation.x - b.translation.x;
    let dy = a.translation.y - b.translation.y;
    let dz = a.translation.z - b.translation.z;
    let t = &a.translation;
    let scale = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt().max(1e-9);
    rotation_angle_between(&a.rotation, &b.rotation) < 2f64.to_radians()
        && (dx * dx + dy * dy + dz * dz).sqrt() < 0.02 * scale
}

/// Twice the area of a quadrilateral (shoelace), in pixels squared.
fn quad_area(corners: &[PixelCoordinate; 4]) -> f64 {
    let mut sum = 0.0;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        sum += a.u * b.v - b.u * a.v;
    }
    (0.5 * sum).abs()
}

impl RigPoseSolver {
    pub fn new(config: RigPoseConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &RigPoseConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: RigPoseConfig) {
        self.config = config;
    }

    /// Grows the scratch for `tags` tag observations per frame.
    pub fn reserve(&mut self, tags: usize) {
        self.solved.reserve(tags.saturating_sub(self.solved.len()));
        self.active.reserve(tags.saturating_sub(self.active.len()));
        self.order.reserve(tags.saturating_sub(self.order.len()));
        self.hypotheses
            .reserve((2 * tags).saturating_sub(self.hypotheses.len()));
        self.refined
            .reserve(REFINED_HYPOTHESES.saturating_sub(self.refined.len()));
    }

    /// Solves the rig pose at `timestamp_ns` from `observations` into `out`
    /// (whose tag list is reused). Returns `out.valid`.
    pub fn solve_into(
        &mut self,
        observations: &[RigTagObservation],
        rig: &Rig,
        map: &KnownTagPoses,
        timestamp_ns: u64,
        out: &mut RigPoseEstimate,
    ) -> bool {
        out.valid = false;
        out.pose = RigPose {
            timestamp_ns,
            ..RigPose::default()
        };
        out.rms_px = 0.0;
        out.inlier_tags = 0;
        out.cameras_used = 0;
        out.ambiguity = 0.0;
        out.unknown_tags = 0;
        out.unsolved_tags = 0;
        out.iterations = 0;
        out.tags.clear();
        self.solved.clear();

        // 1. Each known tag on its own, in its camera.
        for observation in observations {
            let Some(tag) = map.tag(observation.tag.id) else {
                out.unknown_tags += 1;
                continue;
            };
            let Some(camera) = rig.camera(observation.camera) else {
                out.unsolved_tags += 1;
                continue;
            };
            if camera.calibration.status() == CalibrationStatus::Uncalibrated {
                out.unsolved_tags += 1;
                continue;
            }
            let Some(single) = solve_square_pnp(
                &observation.tag.corners,
                tag.side,
                &camera.calibration,
                self.config.tag_refine,
            ) else {
                out.unsolved_tags += 1;
                continue;
            };
            out.tags.push(RigTagResidual {
                camera: observation.camera,
                id: observation.tag.id,
                single,
                corner_residuals: [[0.0; 2]; 4],
                rms_px: f64::INFINITY,
                inlier: false,
            });
            self.solved.push(SolvedTag {
                camera: observation.camera,
                reference_corners: tag.reference_corners(),
                pixels: observation.tag.corners,
                tag_from_reference: se3_inverse(tag.reference_from_tag),
                area_px: quad_area(&observation.tag.corners),
            });
        }
        if self.solved.is_empty() {
            return false;
        }

        // 2. Hypotheses from the largest tags' two poses, scored on every
        // tag; the best few distinct ones refined on every corner with a
        // loss that all but ignores the tags they miss.
        let threshold = self.config.inlier_threshold_px.max(1e-6);
        let truncation = threshold * threshold;
        self.order.clear();
        self.order.extend(0..self.solved.len());
        let solved = &self.solved;
        self.order
            .sort_unstable_by(|&a, &b| solved[b].area_px.total_cmp(&solved[a].area_px));
        self.hypotheses.clear();
        for &index in self
            .order
            .iter()
            .take(self.config.max_hypothesis_tags.max(1))
        {
            let tag = &self.solved[index];
            let single = out.tags[index].single;
            let rig_from_camera = rig.cameras[tag.camera].rig_from_camera();
            for candidate in [Some(single.best), single.alternative]
                .into_iter()
                .flatten()
            {
                let hypothesis = se3_compose(
                    rig_from_camera,
                    se3_compose(candidate.camera_from_object, tag.tag_from_reference),
                );
                let score = self.score(&hypothesis, rig, truncation);
                self.hypotheses.push((hypothesis, score));
            }
        }
        self.hypotheses.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        let single_tag = self.solved.len() == 1;
        self.active.clear();
        self.active.extend(0..self.solved.len());
        let screen_iterations = self.config.max_iterations.min(SCREEN_ITERATIONS);
        self.refined.clear();
        for index in 0..self.hypotheses.len() {
            if self.refined.len() >= REFINED_HYPOTHESES {
                break;
            }
            let (hypothesis, initial_score) = self.hypotheses[index];
            if self.refined.iter().any(|(other, _, start)| {
                near_pose(start, &hypothesis) || near_pose(other, &hypothesis)
            }) {
                continue;
            }
            // One tag's two hypotheses are its own refined poses already.
            let (pose, score) = if single_tag {
                (hypothesis, initial_score)
            } else {
                // Annealed: a wide loss first pulls a rough single-tag
                // hypothesis in, the narrow one then sheds the outliers.
                let mut pose = hypothesis;
                for scale in SCREEN_SCALES {
                    let loss = RobustLoss::Cauchy {
                        c: scale * threshold,
                    };
                    pose = self.refine(pose, rig, loss, screen_iterations).0;
                }
                (pose, self.score(&pose, rig, truncation))
            };
            self.refined.push((pose, score, hypothesis));
            // A pose that explains every tag ends the search.
            if !single_tag {
                self.update_tag_errors(&pose, rig, out);
                if out.tags.iter().all(|tag| tag.rms_px <= threshold) {
                    break;
                }
            }
        }
        let Some(&(mut rig_from_reference, best_score, _)) =
            self.refined.iter().min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        let disagrees = |pose: &Se3Transform| {
            rotation_angle_between(&pose.rotation, &rig_from_reference.rotation) > 5f64.to_radians()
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

        // 3. Refine jointly on the tags the pose explains, until the inlier
        // set settles.
        let mut iterations = 0;
        for round in 0..3 {
            self.update_tag_errors(&rig_from_reference, rig, out);
            let mut changed = false;
            self.active.clear();
            for (index, tag) in out.tags.iter_mut().enumerate() {
                let inlier = tag.rms_px <= threshold;
                changed |= inlier != tag.inlier;
                tag.inlier = inlier;
                if inlier {
                    self.active.push(index);
                }
            }
            if self.active.is_empty() {
                return false;
            }
            if round > 0 && !changed {
                break;
            }
            let (pose, steps) = self.refine(
                rig_from_reference,
                rig,
                self.config.loss,
                self.config.max_iterations,
            );
            rig_from_reference = pose;
            iterations = steps;
        }
        self.update_tag_errors(&rig_from_reference, rig, out);
        let mut sum = 0.0;
        let mut inliers = 0u32;
        let mut cameras_used = 0u32;
        self.active.clear();
        for index in 0..out.tags.len() {
            let tag = &mut out.tags[index];
            tag.inlier = tag.rms_px <= threshold;
            if tag.inlier {
                inliers += 1;
                sum += tag.rms_px * tag.rms_px;
                self.active.push(index);
                let camera = tag.camera;
                if !out.tags[..index]
                    .iter()
                    .any(|other| other.inlier && other.camera == camera)
                {
                    cameras_used += 1;
                }
            }
        }
        if inliers < self.config.min_inlier_tags.max(1) {
            return false;
        }

        // 4. The covariance at the solution, over the inlier corners.
        let information = self.information(&rig_from_reference, rig, self.config.loss);
        let Some(inverse) = cholesky_inverse(&information) else {
            return false;
        };
        let sigma2 = self.config.pixel_sigma * self.config.pixel_sigma;
        let mut covariance = [[0.0; 6]; 6];
        for (row, inverse_row) in covariance.iter_mut().zip(&inverse) {
            for (value, inverse_value) in row.iter_mut().zip(inverse_row) {
                *value = sigma2 * inverse_value;
            }
        }

        out.valid = true;
        out.inlier_tags = inliers;
        out.cameras_used = cameras_used;
        out.rms_px = (sum / f64::from(inliers)).sqrt();
        out.iterations = iterations;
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
        // The solve moves rig_from_reference by a left step d; the pose
        // reference_from_rig then moves by the right step -d, whose
        // covariance is the same.
        out.pose.reference_from_rig = se3_inverse(rig_from_reference);
        out.pose.covariance = covariance;
        true
    }

    /// Mean truncated squared pixel error of every solved tag's corners
    /// with the rig at `rig_from_reference`.
    fn score(&self, rig_from_reference: &Se3Transform, rig: &Rig, truncation: f64) -> f64 {
        let mut sum = 0.0;
        let mut count = 0usize;
        for tag in &self.solved {
            let camera = &rig.cameras[tag.camera];
            let camera_from_reference = se3_compose(camera.camera_from_rig, *rig_from_reference);
            for (corner, pixel) in tag.reference_corners.iter().zip(&tag.pixels) {
                let error = project_camera_point_checked(
                    transform_point(&camera_from_reference, *corner),
                    &camera.calibration,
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
        rig_from_reference: &Se3Transform,
        rig: &Rig,
        out: &mut RigPoseEstimate,
    ) {
        for (tag, solved) in out.tags.iter_mut().zip(&self.solved) {
            let camera = &rig.cameras[solved.camera];
            let camera_from_reference = se3_compose(camera.camera_from_rig, *rig_from_reference);
            let mut sum = 0.0;
            let mut behind = false;
            for (k, (corner, pixel)) in solved
                .reference_corners
                .iter()
                .zip(&solved.pixels)
                .enumerate()
            {
                match project_camera_point_checked(
                    transform_point(&camera_from_reference, *corner),
                    &camera.calibration,
                ) {
                    Some(projected) => {
                        let du = pixel.u - projected.u;
                        let dv = pixel.v - projected.v;
                        tag.corner_residuals[k] = [du, dv];
                        sum += du * du + dv * dv;
                    }
                    None => {
                        tag.corner_residuals[k] = [0.0, 0.0];
                        behind = true;
                    }
                }
            }
            tag.rms_px = if behind {
                f64::INFINITY
            } else {
                (sum * 0.25).sqrt()
            };
        }
    }

    /// Robust cost of the active tags' corners; a corner behind its camera
    /// costs as much as one [`BEHIND_CAMERA_PX`] off.
    fn cost(&self, rig_from_reference: &Se3Transform, rig: &Rig, loss: RobustLoss) -> f64 {
        let behind = rho(BEHIND_CAMERA_PX * BEHIND_CAMERA_PX, loss);
        let mut sum = 0.0;
        for &index in &self.active {
            let tag = &self.solved[index];
            let camera = &rig.cameras[tag.camera];
            let camera_from_reference = se3_compose(camera.camera_from_rig, *rig_from_reference);
            for (corner, pixel) in tag.reference_corners.iter().zip(&tag.pixels) {
                sum += project_camera_point_checked(
                    transform_point(&camera_from_reference, *corner),
                    &camera.calibration,
                )
                .map_or(behind, |projected| {
                    let du = projected.u - pixel.u;
                    let dv = projected.v - pixel.v;
                    rho(du * du + dv * dv, loss)
                });
            }
        }
        sum
    }

    /// `J^T W J` and `J^T W r` of the active corners in front of their
    /// cameras over a left step of `rig_from_reference`.
    fn normal_equations(
        &self,
        rig_from_reference: &Se3Transform,
        rig: &Rig,
        loss: RobustLoss,
    ) -> ([[f64; 6]; 6], [f64; 6]) {
        let mut normal = [[0.0; 6]; 6];
        let mut gradient = [0.0; 6];
        for &index in &self.active {
            let tag = &self.solved[index];
            let camera = &rig.cameras[tag.camera];
            for (corner, pixel) in tag.reference_corners.iter().zip(&tag.pixels) {
                let Some((r, j)) = corner_block(
                    &camera.camera_from_rig,
                    &camera.calibration,
                    rig_from_reference,
                    *corner,
                    *pixel,
                ) else {
                    continue;
                };
                let w = robust_loss_weight((r[0] * r[0] + r[1] * r[1]).sqrt(), loss);
                for a in 0..6 {
                    for b in a..6 {
                        normal[a][b] += w * (j[0][a] * j[0][b] + j[1][a] * j[1][b]);
                    }
                    gradient[a] += w * (j[0][a] * r[0] + j[1][a] * r[1]);
                }
            }
        }
        for a in 0..6 {
            for b in 0..a {
                normal[a][b] = normal[b][a];
            }
        }
        (normal, gradient)
    }

    /// `J^T W J` of the active corners: the pose's information in pixel
    /// units.
    fn information(
        &self,
        rig_from_reference: &Se3Transform,
        rig: &Rig,
        loss: RobustLoss,
    ) -> [[f64; 6]; 6] {
        self.normal_equations(rig_from_reference, rig, loss).0
    }

    /// Levenberg-Marquardt over the active tags' corners from `initial`;
    /// returns the pose and the accepted steps.
    fn refine(
        &self,
        initial: Se3Transform,
        rig: &Rig,
        loss: RobustLoss,
        max_iterations: u32,
    ) -> (Se3Transform, u32) {
        let mut pose = initial;
        let mut cost = self.cost(&pose, rig, loss);
        let mut lambda = 1e-3;
        let mut steps = 0;
        'outer: for _ in 0..max_iterations {
            let (normal, gradient) = self.normal_equations(&pose, rig, loss);
            loop {
                let mut damped = normal;
                for (a, row) in damped.iter_mut().enumerate() {
                    row[a] += lambda * normal[a][a].max(1e-12);
                }
                let Some(step) = cholesky_solve(&damped, &gradient) else {
                    lambda *= 10.0;
                    if lambda > MAX_LAMBDA {
                        break 'outer;
                    }
                    continue;
                };
                let candidate = left_step(&pose, &step);
                match self.cost(&candidate, rig, loss) {
                    candidate_cost if candidate_cost < cost => {
                        let improvement = cost - candidate_cost;
                        pose = candidate;
                        cost = candidate_cost;
                        steps += 1;
                        lambda = (lambda * 0.1).max(1e-12);
                        let t = &pose.translation;
                        let scale = 1.0 + (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
                        let rotation_step =
                            (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt();
                        let translation_step =
                            (step[3] * step[3] + step[4] * step[4] + step[5] * step[5]).sqrt();
                        if (rotation_step < 1e-10 && translation_step < 1e-10 * scale)
                            || improvement <= 1e-10 * cost
                            || cost <= 1e-20
                        {
                            break 'outer;
                        }
                        break;
                    }
                    _ => {
                        lambda *= 10.0;
                        if lambda > MAX_LAMBDA {
                            break 'outer;
                        }
                    }
                }
            }
        }
        (pose, steps)
    }
}

/// `rho(e^2)` of a residual of squared length `squared`, matching
/// [`robust_loss_weight`] as its derivative.
pub(crate) fn rho(squared: f64, loss: RobustLoss) -> f64 {
    match loss {
        RobustLoss::L2 => squared,
        RobustLoss::Huber { delta } => {
            let delta = delta.abs().max(1e-12);
            let e = squared.sqrt();
            if e <= delta {
                squared
            } else {
                2.0 * delta * e - delta * delta
            }
        }
        RobustLoss::Cauchy { c } => {
            let c2 = (c * c).max(1e-24);
            c2 * (squared / c2).ln_1p()
        }
    }
}
