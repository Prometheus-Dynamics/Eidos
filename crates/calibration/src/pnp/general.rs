//! The pose of a camera from arbitrary 3D-2D correspondences, as visual
//! odometry and relocalization need it: P3P (every pose of three points),
//! EPnP (four or more points) and SQPnP (three or more, globally optimal),
//! and minimal-sample RANSAC over them that ends with [`refine_pose_lm`] on
//! the inliers.
//!
//! The solvers take undistorted normalized image points (`x/z`, `y/z`, as
//! [`crate::unproject_pixel`] gives them), so one solver serves pinhole and
//! fisheye cameras. [`PnpSolver`] unprojects pixels through the
//! calibration's lens model, solves on the rays, and refines in the
//! distorted image. The methods are OpenCV's `solvePnP` flags
//! `SOLVEPNP_P3P`, `SOLVEPNP_EPNP` and `SOLVEPNP_SQPNP`, and
//! [`solve_pnp_ransac`] is its `solvePnPRansac`.
//!
//! - **P3P** follows Lambda Twist (Persson and Nordberg, "Lambda Twist: An
//!   Accurate Fast Robust Perspective Three Point (P3P) Solver", 2018). The
//!   three distance constraints on the depths give two homogeneous conics;
//!   a degenerate member of their pencil (a root of a cubic) factors into
//!   two planes, and each plane meets a conic in at most two depth rays.
//!   Every candidate's depths are polished by Gauss-Newton on the distances.
//! - **EPnP** (Lepetit, Moreno-Noguer and Fua, "EPnP: An Accurate O(n)
//!   Solution to the PnP Problem", 2009) writes each point in four control
//!   points along the points' principal axes (three for planar points),
//!   finds the control points in the camera in the null space of a 12x12
//!   system, and fits the null space weights to the control points' known
//!   distances from OpenCV's three linearised starts, by Levenberg-Marquardt
//!   to convergence where OpenCV takes five Gauss-Newton steps. With
//!   exactly four points the fit has local minima (in OpenCV too): P3P or
//!   SQPnP suit four points better.
//! - **SQPnP** (Terzakis and Lourakis, "A Consistently Fast and Globally
//!   Optimal Solution to the Perspective-n-Point Problem", 2020) minimises
//!   the object-space error, a quadratic form in the rotation's nine
//!   entries once the translation is eliminated, by sequential quadratic
//!   programming from the nearest rotations of the form's smallest
//!   eigenvectors (each step solved in the rotation's tangent space and
//!   retracted onto SO(3)), and keeps the best solution in front of the
//!   camera.
//!
//! Poses are `camera_from_object`, as in the rest of the module. The
//! solvers allocate nothing; [`PnpSolver`] keeps its buffers between calls.

use super::{PnpRefineConfig, PnpRefineResult, refine_pose_lm, solve_3x3, transform_point};
use crate::lie::{Matrix3, Vector3, transpose3};
use crate::stereo::linalg::{
    IDENTITY, SampleRng, column, cross, det, dot, mat_vec, norm, ransac_iterations, scale, skew,
    svd3, symmetric_eigen,
};
use crate::types::mat3_mul;
use crate::{
    CalibrationSolveError, CalibrationStatus, CameraCalibration, PixelCoordinate, Point2, Point3,
    RotationMatrix3, Se3Transform, Translation3, project_camera_point_checked, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

const IDENTITY_POSE: Se3Transform = Se3Transform {
    rotation: RotationMatrix3 { m: IDENTITY },
    translation: Translation3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
};

/// The point pairs of a triangle, in the order P3P keeps their distances.
const PAIRS: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];

/// Relative distance error past which a P3P candidate is dropped: exact
/// solutions meet it by orders of magnitude, spurious ones from a badly
/// conditioned factorisation do not.
const P3P_DISTANCE_TOLERANCE: f64 = 1e-5;

/// Smallest to largest principal variance below which EPnP treats the
/// points as planar (three control points), and above which as general
/// (four); in between it solves both and keeps the better.
const EPNP_PLANAR_RATIO: f64 = 1e-12;
const EPNP_GENERAL_RATIO: f64 = 1e-4;

/// Most cost evaluations of EPnP's fit of the null space weights.
const EPNP_BETA_EVALUATIONS: usize = 60;

/// Most SQP steps from one start, and the step length that ends them.
const SQP_MAX_ITERATIONS: usize = 15;
const SQP_STEP_TOLERANCE: f64 = 1e-10;

/// Eigenvalues of SQPnP's form below this fraction of the largest count as
/// null: each adds a start, as planar points null the third column.
const SQP_NULL_RATIO: f64 = 1e-9;

/// A solver for [`PnpSolver::solve`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PnpMethod {
    /// P3P on the first three points; the rest only choose among its up to
    /// four poses (by reprojection error). OpenCV's `SOLVEPNP_P3P`, which
    /// takes exactly four points.
    P3p,
    /// EPnP on every point, four or more (`SOLVEPNP_EPNP`).
    Epnp,
    /// SQPnP on every point, three or more (`SOLVEPNP_SQPNP`): the global
    /// minimum of the object-space error.
    #[default]
    Sqpnp,
}

impl PnpMethod {
    /// The fewest points the method solves from.
    pub const fn min_points(self) -> usize {
        match self {
            Self::P3p | Self::Sqpnp => 3,
            Self::Epnp => 4,
        }
    }
}

/// The poses of three points that P3P finds: up to four, in no particular
/// order, each with every depth positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct P3pSolutions {
    poses: [Se3Transform; 4],
    count: usize,
}

impl P3pSolutions {
    const EMPTY: Self = Self {
        poses: [IDENTITY_POSE; 4],
        count: 0,
    };

    pub fn as_slice(&self) -> &[Se3Transform] {
        &self.poses[..self.count]
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn push(&mut self, pose: Se3Transform) {
        let duplicate = self.as_slice().iter().any(|kept| {
            super::rotation_angle_between(&kept.rotation, &pose.rotation) < 1e-9
                && distance(translation_array(kept), translation_array(&pose))
                    <= 1e-9 * (1.0 + norm(translation_array(&pose)))
        });
        if !duplicate && self.count < self.poses.len() {
            self.poses[self.count] = pose;
            self.count += 1;
        }
    }
}

/// How [`solve_pnp_ransac`] draws and solves its samples.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PnpRansacSample {
    /// Three points through P3P, each of its poses a hypothesis: the
    /// minimal sample, so the fewest draws at a given outlier ratio.
    #[default]
    P3p,
    /// `points` (at least four) through EPnP, one hypothesis per sample:
    /// OpenCV's default (five points), steadier under noise.
    Epnp { points: usize },
}

impl PnpRansacSample {
    /// Points per sample.
    pub const fn size(self) -> usize {
        match self {
            Self::P3p => 3,
            Self::Epnp { points } => {
                if points < 4 {
                    4
                } else {
                    points
                }
            }
        }
    }
}

/// Settings for [`solve_pnp_ransac`]; the defaults are `solvePnPRansac`'s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PnpRansacConfig {
    /// Inlier threshold on a point's reprojection error in the distorted
    /// image, in pixels (`reprojectionError`, default 8).
    pub threshold_px: f64,
    /// Probability that the loop draws at least one outlier-free sample; the
    /// iteration count adapts to the best inlier ratio found so far
    /// (`confidence`, default 0.99).
    pub confidence: f64,
    /// Upper bound on samples drawn (`iterationsCount`, default 100).
    pub max_iterations: usize,
    /// Seed of the sample generator: the same seed and input give the same
    /// result.
    pub seed: u64,
    pub sample: PnpRansacSample,
    /// The final refinement on the inliers; `max_iterations: 0` keeps the
    /// best sample's pose.
    pub refine: PnpRefineConfig,
}

impl Default for PnpRansacConfig {
    fn default() -> Self {
        Self {
            threshold_px: 8.0,
            confidence: 0.99,
            max_iterations: 100,
            seed: 0,
            sample: PnpRansacSample::P3p,
            refine: PnpRefineConfig::default(),
        }
    }
}

/// The result of [`solve_pnp_ransac`].
#[derive(Clone, Debug, PartialEq)]
pub struct PnpRansacResult {
    pub camera_from_object: Se3Transform,
    /// Indices of the points within the threshold of the final pose,
    /// ascending (`solvePnPRansac`'s `inliers`).
    pub inliers: Vec<usize>,
    /// Samples drawn.
    pub iterations: usize,
    /// Root mean square pixel error over the inliers.
    pub rms_px: f64,
}

impl Default for PnpRansacResult {
    fn default() -> Self {
        Self {
            camera_from_object: IDENTITY_POSE,
            inliers: Vec::new(),
            iterations: 0,
            rms_px: 0.0,
        }
    }
}

/// Pose from correspondences with caller-owned scratch: its buffers grow to
/// the largest input seen and are reused, so repeated solves allocate
/// nothing once warm.
#[derive(Clone, Debug, Default)]
pub struct PnpSolver {
    normalized: Vec<Point2>,
    candidates: Vec<usize>,
    inliers: Vec<usize>,
    best_inliers: Vec<usize>,
    sample: Vec<usize>,
    sample_object: Vec<Point3>,
    sample_normalized: Vec<Point2>,
    subset_object: Vec<Point3>,
    subset_image: Vec<PixelCoordinate>,
}

impl PnpSolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Grows the buffers for `points` correspondences up front.
    pub fn reserve(&mut self, points: usize) {
        for buffer in [
            &mut self.candidates,
            &mut self.inliers,
            &mut self.best_inliers,
        ] {
            buffer.reserve(points.saturating_sub(buffer.len()));
        }
        self.normalized
            .reserve(points.saturating_sub(self.normalized.len()));
        self.subset_object
            .reserve(points.saturating_sub(self.subset_object.len()));
        self.subset_image
            .reserve(points.saturating_sub(self.subset_image.len()));
    }

    /// The pose of `object` (object frame) seen at `image` (pixels of the
    /// distorted image) by `method`, then refined by [`refine_pose_lm`]
    /// with `refine` (`max_iterations: 0` keeps the method's own pose, as
    /// `solvePnP` returns it). `None` when the calibration is
    /// uncalibrated, a pixel has no ray, there are too few points, or the
    /// points are degenerate for the method.
    pub fn solve(
        &mut self,
        object: &[Point3],
        image: &[PixelCoordinate],
        calibration: &CameraCalibration,
        method: PnpMethod,
        refine: PnpRefineConfig,
    ) -> Option<PnpRefineResult> {
        let n = object.len();
        if n != image.len()
            || n < method.min_points()
            || calibration.status() == CalibrationStatus::Uncalibrated
        {
            return None;
        }
        self.normalized.clear();
        for pixel in image {
            self.normalized.push(unproject_pixel(*pixel, calibration)?);
        }
        let initial = match method {
            PnpMethod::P3p => {
                let solutions = p3p(
                    &[object[0], object[1], object[2]],
                    &[self.normalized[0], self.normalized[1], self.normalized[2]],
                );
                let mut best: Option<(Se3Transform, f64)> = None;
                for pose in solutions.as_slice() {
                    let Some(rms) = super::reprojection_rms(object, image, calibration, pose)
                    else {
                        continue;
                    };
                    if best.is_none_or(|(_, kept)| rms < kept) {
                        best = Some((*pose, rms));
                    }
                }
                best?.0
            }
            PnpMethod::Epnp => epnp(object, &self.normalized)?,
            PnpMethod::Sqpnp => sqpnp(object, &self.normalized)?,
        };
        refine_pose_lm(object, image, calibration, initial, refine)
    }

    /// [`solve_pnp_ransac`] into `out`, reusing its inlier list.
    pub fn solve_ransac_into(
        &mut self,
        object: &[Point3],
        image: &[PixelCoordinate],
        calibration: &CameraCalibration,
        config: PnpRansacConfig,
        out: &mut PnpRansacResult,
    ) -> Result<(), CalibrationSolveError> {
        let n = object.len();
        if image.len() != n {
            return Err(CalibrationSolveError::MismatchedPointCounts {
                object_points: n,
                image_points: image.len(),
            });
        }
        if !(config.threshold_px.is_finite() && config.threshold_px > 0.0)
            || !(config.confidence > 0.0 && config.confidence <= 1.0)
            || calibration.status() == CalibrationStatus::Uncalibrated
        {
            return Err(CalibrationSolveError::DegenerateGeometry);
        }
        let sample_size = config.sample.size();
        self.normalized.clear();
        self.candidates.clear();
        for (index, pixel) in image.iter().enumerate() {
            match unproject_pixel(*pixel, calibration) {
                Some(point) => {
                    self.normalized.push(point);
                    self.candidates.push(index);
                }
                None => self.normalized.push(Point2::default()),
            }
        }
        let usable = self.candidates.len();
        if usable < sample_size {
            return Err(CalibrationSolveError::InsufficientPoints {
                required: sample_size,
                provided: usable,
            });
        }
        let threshold2 = config.threshold_px * config.threshold_px;
        let mut rng = SampleRng::new(config.seed);
        let mut best_pose = IDENTITY_POSE;
        let mut best_count = 0usize;
        let mut best_score = f64::INFINITY;
        let max_iterations = config.max_iterations.max(1);
        let mut limit = max_iterations;
        let mut iterations = 0usize;
        while iterations < limit {
            iterations += 1;
            let mut hypotheses = P3pSolutions::EMPTY;
            match config.sample {
                PnpRansacSample::P3p => {
                    let picks = rng.distinct::<3>(usable).map(|k| self.candidates[k]);
                    hypotheses = p3p(
                        &picks.map(|i| object[i]),
                        &picks.map(|i| self.normalized[i]),
                    );
                }
                PnpRansacSample::Epnp { .. } => {
                    distinct_into(&mut rng, usable, sample_size, &mut self.sample);
                    self.sample_object.clear();
                    self.sample_normalized.clear();
                    for &k in &self.sample {
                        let i = self.candidates[k];
                        self.sample_object.push(object[i]);
                        self.sample_normalized.push(self.normalized[i]);
                    }
                    if let Some(pose) = epnp(&self.sample_object, &self.sample_normalized) {
                        hypotheses.push(pose);
                    }
                }
            }
            for pose in hypotheses.as_slice() {
                let (count, score) = score_pose(
                    object,
                    image,
                    calibration,
                    &self.candidates,
                    pose,
                    threshold2,
                    &mut self.inliers,
                );
                if count > best_count || (count == best_count && count > 0 && score < best_score) {
                    core::mem::swap(&mut self.inliers, &mut self.best_inliers);
                    best_pose = *pose;
                    best_count = count;
                    best_score = score;
                    let outlier_ratio = 1.0 - count as f64 / usable as f64;
                    limit = ransac_iterations(
                        config.confidence,
                        outlier_ratio,
                        sample_size as i32,
                        max_iterations,
                    )
                    .max(1)
                    .min(limit);
                }
            }
        }
        if best_count < 3 {
            return Err(CalibrationSolveError::DegenerateGeometry);
        }
        // Refine on the inliers and recount, while the set changes (a few
        // rounds): a noisy minimal sample can miss inliers near the
        // threshold that the refined pose takes in.
        for _ in 0..3 {
            self.gather_subset(object, image);
            let Some(refined) = refine_pose_lm(
                &self.subset_object,
                &self.subset_image,
                calibration,
                best_pose,
                config.refine,
            ) else {
                break;
            };
            let (count, _) = score_pose(
                object,
                image,
                calibration,
                &self.candidates,
                &refined.camera_from_object,
                threshold2,
                &mut self.inliers,
            );
            if count < best_count {
                break;
            }
            let changed = self.inliers != self.best_inliers;
            core::mem::swap(&mut self.inliers, &mut self.best_inliers);
            best_pose = refined.camera_from_object;
            best_count = count;
            if !changed {
                break;
            }
        }
        let mut sum = 0.0;
        for &i in &self.best_inliers {
            let pixel =
                project_camera_point_checked(transform_point(&best_pose, object[i]), calibration)
                    .ok_or(CalibrationSolveError::DegenerateGeometry)?;
            let du = pixel.u - image[i].u;
            let dv = pixel.v - image[i].v;
            sum += du * du + dv * dv;
        }
        out.camera_from_object = best_pose;
        out.inliers.clear();
        out.inliers.extend_from_slice(&self.best_inliers);
        out.iterations = iterations;
        out.rms_px = (sum / best_count as f64).sqrt();
        Ok(())
    }

    fn gather_subset(&mut self, object: &[Point3], image: &[PixelCoordinate]) {
        self.subset_object.clear();
        self.subset_image.clear();
        for &i in &self.best_inliers {
            self.subset_object.push(object[i]);
            self.subset_image.push(image[i]);
        }
    }
}

/// The pose of `object` seen at `image` (pixels of the distorted image)
/// by `method`, refined with `refine`: [`PnpSolver::solve`] with a fresh
/// solver.
pub fn solve_pnp(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    method: PnpMethod,
    refine: PnpRefineConfig,
) -> Option<PnpRefineResult> {
    PnpSolver::new().solve(object, image, calibration, method, refine)
}

/// The pose of `object` seen at `image` (pixels of the distorted image)
/// when some correspondences are wrong, OpenCV's `solvePnPRansac`: samples
/// of [`PnpRansacConfig::sample`] drawn from the points with a ray, each
/// pose scored by the points within `threshold_px` of their reprojection
/// (ties broken by the truncated squared error), the iteration count
/// adapting to the best inlier ratio, then [`refine_pose_lm`] on the best
/// pose's inliers, recounted. [`PnpSolver::solve_ransac_into`] reuses the
/// buffers between calls.
pub fn solve_pnp_ransac(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    config: PnpRansacConfig,
) -> Result<PnpRansacResult, CalibrationSolveError> {
    let mut out = PnpRansacResult::default();
    PnpSolver::new().solve_ransac_into(object, image, calibration, config, &mut out)?;
    Ok(out)
}

/// The candidates within `threshold2` (squared pixels) of their
/// reprojection under `pose`, into `inliers`, with their count and the
/// truncated squared error over every candidate.
fn score_pose(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    candidates: &[usize],
    pose: &Se3Transform,
    threshold2: f64,
    inliers: &mut Vec<usize>,
) -> (usize, f64) {
    inliers.clear();
    let mut score = 0.0;
    for &i in candidates {
        let error2 = project_camera_point_checked(transform_point(pose, object[i]), calibration)
            .map(|pixel| {
                let du = pixel.u - image[i].u;
                let dv = pixel.v - image[i].v;
                du * du + dv * dv
            });
        match error2 {
            Some(e) if e <= threshold2 => {
                inliers.push(i);
                score += e;
            }
            _ => score += threshold2,
        }
    }
    (inliers.len(), score)
}

/// `k` distinct indices below `n` (`n >= k`) into `out`.
fn distinct_into(rng: &mut SampleRng, n: usize, k: usize, out: &mut Vec<usize>) {
    out.clear();
    while out.len() < k {
        let candidate = rng.below(n);
        if !out.contains(&candidate) {
            out.push(candidate);
        }
    }
}

// ---------------------------------------------------------------- P3P

/// Every pose (up to four) that puts the three `object` points on the rays
/// through the undistorted normalized image points `normalized`, each in
/// front of the camera. Empty for collinear points or rays that admit no
/// solution.
pub fn p3p(object: &[Point3; 3], normalized: &[Point2; 3]) -> P3pSolutions {
    let mut out = P3pSolutions::EMPTY;
    let x = object.map(|p| point_array(&p));
    let mut rays = [[0.0; 3]; 3];
    for (ray, point) in rays.iter_mut().zip(normalized) {
        let v = [point.x, point.y, 1.0];
        let length = norm(v);
        if !length.is_finite() {
            return out;
        }
        *ray = scale(v, 1.0 / length);
    }
    let a = PAIRS.map(|(i, j)| distance2(x[i], x[j]));
    let c = PAIRS.map(|(i, j)| dot(rays[i], rays[j]));
    let longest = a[0].max(a[1]).max(a[2]);
    let area2 = norm2(cross(sub(x[1], x[0]), sub(x[2], x[0])));
    if !(longest.is_finite() && longest > 0.0) || area2 <= 1e-20 * longest * longest {
        return out;
    }
    // q_k(depths) = d_i^2 + d_j^2 - 2 c_k d_i d_j must equal a_k for each
    // pair k = (i, j). Against the longest pair r, the homogeneous conics
    // a_p q_r - a_r q_p = 0 and a_q q_r - a_r q_q = 0 hold at any scale.
    let forms = [0, 1, 2].map(|k| pair_form(PAIRS[k], c[k]));
    let r = if a[0] >= a[1] && a[0] >= a[2] {
        0
    } else if a[1] >= a[2] {
        1
    } else {
        2
    };
    let (p, q) = ((r + 1) % 3, (r + 2) % 3);
    let d1 = sub_m(scale_m(forms[r], a[p] / a[r]), forms[p]);
    let d2 = sub_m(scale_m(forms[r], a[q] / a[r]), forms[q]);
    let Some(planes) = line_pair(d1, d2) else {
        return out;
    };
    let total: f64 = a.iter().sum();
    for normal in planes {
        let Some(n) = unit(normal) else {
            continue;
        };
        let b1 = orthogonal_unit(n);
        let b2 = cross(n, b1);
        // The conics restricted to the plane are proportional; the larger
        // is the better conditioned.
        let restrict = |m: &Matrix3| [quad(m, b1), bilinear(m, b1, b2), quad(m, b2)];
        let f1 = restrict(&d1);
        let f2 = restrict(&d2);
        let f = if max_abs3(f1) >= max_abs3(f2) { f1 } else { f2 };
        let (directions, count) = quadratic_directions(f[0], f[1], f[2]);
        for &(s, t) in &directions[..count] {
            let mut depths = add(scale(b1, s), scale(b2, t));
            if depths[0] + depths[1] + depths[2] < 0.0 {
                depths = scale(depths, -1.0);
            }
            if !(depths[0] > 0.0 && depths[1] > 0.0 && depths[2] > 0.0) {
                continue;
            }
            let measured: f64 = forms.iter().map(|m| quad(m, depths)).sum();
            if measured.is_nan() || measured <= 0.0 {
                continue;
            }
            let depths = refine_depths(scale(depths, (total / measured).sqrt()), a, c);
            if !depths.iter().all(|&d| d > 0.0 && d.is_finite()) {
                continue;
            }
            let consistent = (0..3).all(|k| {
                (quad(&forms[k], depths) - a[k]).abs() <= P3P_DISTANCE_TOLERANCE * longest
            });
            if !consistent {
                continue;
            }
            let camera = [0, 1, 2].map(|i| scale(rays[i], depths[i]));
            if let Some(pose) = align_triangles(&x, &camera) {
                out.push(pose);
            }
        }
    }
    out
}

/// The quadratic form `d_i^2 + d_j^2 - 2 c d_i d_j` as a symmetric matrix.
fn pair_form((i, j): (usize, usize), c: f64) -> Matrix3 {
    let mut m = [[0.0; 3]; 3];
    m[i][i] = 1.0;
    m[j][j] = 1.0;
    m[i][j] = -c;
    m[j][i] = -c;
    m
}

/// The two planes whose union is a degenerate member `d1 + g d2` (or `d2`
/// itself) of the pencil of two conics: the indefinite rank-2 member best
/// conditioned, factored through its eigenvectors. Every real point on both
/// conics lies on one of the planes.
fn line_pair(d1: Matrix3, d2: Matrix3) -> Option<[Vector3; 2]> {
    // det(d1 + g d2) = det d1 + g tr(adj(d1) d2) + g^2 tr(d1 adj(d2)) + g^3 det d2.
    let c0 = det(d1);
    let c1 = trace_product(adjugate(d1), d2);
    let c2 = trace_product(d1, adjugate(d2));
    let c3 = det(d2);
    let (roots, count) = cubic_roots(c3, c2, c1, c0);
    let mut best: Option<(f64, [f64; 3], Matrix3)> = None;
    for member in roots[..count]
        .iter()
        .map(|&g| add_m(d1, scale_m(d2, g)))
        .chain([d2])
    {
        let size = frobenius(member);
        if !(size > 0.0 && size.is_finite()) {
            continue;
        }
        let (values, vectors) = symmetric_eigen(scale_m(member, 1.0 / size));
        if !(values[0] > 0.0 && values[2] < 0.0) {
            continue;
        }
        let quality = values[1].abs() / values[0].min(-values[2]);
        if best.as_ref().is_none_or(|kept| quality < kept.0) {
            best = Some((quality, values, vectors));
        }
    }
    let (_, values, vectors) = best?;
    let e0 = scale(column(vectors, 0), values[0].sqrt());
    let e2 = scale(column(vectors, 2), (-values[2]).sqrt());
    Some([sub(e0, e2), add(e0, e2)])
}

/// The real roots of `c3 g^3 + c2 g^2 + c1 g + c0`, polished by Newton
/// steps; a vanishing leading term falls back to the quadratic.
fn cubic_roots(c3: f64, c2: f64, c1: f64, c0: f64) -> ([f64; 3], usize) {
    let mut roots = [0.0; 3];
    let size = c3.abs().max(c2.abs()).max(c1.abs()).max(c0.abs());
    if !(size > 0.0 && size.is_finite()) {
        return (roots, 0);
    }
    let mut count = 0;
    if c3.abs() <= 1e-12 * size {
        if c2.abs() <= 1e-12 * size {
            if c1.abs() > 1e-12 * size {
                roots[0] = -c0 / c1;
                count = 1;
            }
        } else {
            let disc = c1 * c1 - 4.0 * c2 * c0;
            if disc >= 0.0 {
                let q = -0.5 * (c1 + disc.sqrt().copysign(c1));
                roots[0] = q / c2;
                count = 1;
                if q != 0.0 {
                    roots[1] = c0 / q;
                    count = 2;
                }
            }
        }
    } else {
        let (b, c, d) = (c2 / c3, c1 / c3, c0 / c3);
        let p = c - b * b / 3.0;
        let q = 2.0 * b * b * b / 27.0 - b * c / 3.0 + d;
        let disc = 0.25 * q * q + p * p * p / 27.0;
        if disc > 0.0 {
            let s = disc.sqrt();
            roots[0] = (-0.5 * q + s).cbrt() + (-0.5 * q - s).cbrt() - b / 3.0;
            count = 1;
        } else {
            let radius = (-p / 3.0).max(0.0).sqrt();
            let cosine = if radius > 0.0 {
                (-0.5 * q / (radius * radius * radius)).clamp(-1.0, 1.0)
            } else {
                1.0
            };
            let angle = cosine.acos() / 3.0;
            for (k, root) in roots.iter_mut().enumerate() {
                *root = 2.0 * radius * (angle - 2.0 * core::f64::consts::PI * k as f64 / 3.0).cos()
                    - b / 3.0;
            }
            count = 3;
        }
    }
    for root in &mut roots[..count] {
        for _ in 0..2 {
            let g = *root;
            let value = ((c3 * g + c2) * g + c1) * g + c0;
            let slope = (3.0 * c3 * g + 2.0 * c2) * g + c1;
            if slope.abs() > 1e-300 {
                let next = g - value / slope;
                if next.is_finite() {
                    *root = next;
                }
            }
        }
    }
    (roots, count)
}

/// Directions `(s, t)` with `a s^2 + 2 b s t + c t^2 = 0`: two, one for a
/// double root, none for complex ones.
fn quadratic_directions(a: f64, b: f64, c: f64) -> ([(f64, f64); 2], usize) {
    let mut out = [(0.0, 0.0); 2];
    let size = a.abs().max(b.abs()).max(c.abs());
    if !(size > 0.0 && size.is_finite()) {
        return (out, 0);
    }
    let (a, b, c) = (a / size, b / size, c / size);
    let mut disc = b * b - a * c;
    if disc < 0.0 {
        if disc < -1e-12 {
            return (out, 0);
        }
        disc = 0.0;
    }
    // q = -(b + sign(b) sqrt(disc)) avoids cancellation; s/t = q/a = c/q.
    let q = -(b + disc.sqrt().copysign(b));
    let mut count = 0;
    for (s, t) in [(q, a), (c, q)] {
        let length = (s * s + t * t).sqrt();
        if length > 1e-12 {
            out[count] = (s / length, t / length);
            count += 1;
        }
    }
    if count == 2 && disc == 0.0 {
        count = 1;
    }
    (out, count)
}

/// Gauss-Newton on the depths against the three squared distances.
fn refine_depths(mut depths: Vector3, a: [f64; 3], c: [f64; 3]) -> Vector3 {
    let residuals = |d: Vector3| {
        let mut r = [0.0; 3];
        for (k, &(i, j)) in PAIRS.iter().enumerate() {
            r[k] = d[i] * d[i] + d[j] * d[j] - 2.0 * c[k] * d[i] * d[j] - a[k];
        }
        r
    };
    let mut r = residuals(depths);
    let mut cost = norm2(r);
    for _ in 0..5 {
        if cost == 0.0 {
            break;
        }
        let mut jacobian = [[0.0; 3]; 3];
        for (k, &(i, j)) in PAIRS.iter().enumerate() {
            jacobian[k][i] = 2.0 * (depths[i] - c[k] * depths[j]);
            jacobian[k][j] = 2.0 * (depths[j] - c[k] * depths[i]);
        }
        let Some(step) = solve_3x3(jacobian, r) else {
            break;
        };
        let candidate = sub(depths, step);
        let candidate_r = residuals(candidate);
        let candidate_cost = norm2(candidate_r);
        if candidate_cost.is_nan() || candidate_cost >= cost {
            break;
        }
        depths = candidate;
        r = candidate_r;
        cost = candidate_cost;
    }
    depths
}

/// The rigid motion taking the object triangle `object` onto the camera
/// triangle `camera` (equal side lengths), through the orthonormal frames
/// both triangles span.
fn align_triangles(object: &[Vector3; 3], camera: &[Vector3; 3]) -> Option<Se3Transform> {
    let frame = |p: &[Vector3; 3]| -> Option<Matrix3> {
        let e1 = unit(sub(p[1], p[0]))?;
        let normal = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])))?;
        let e2 = cross(normal, e1);
        Some(from_columns([e1, e2, normal]))
    };
    let rotation = mat3_mul(frame(camera)?, transpose3(frame(object)?));
    let object_centroid = scale(add(add(object[0], object[1]), object[2]), 1.0 / 3.0);
    let camera_centroid = scale(add(add(camera[0], camera[1]), camera[2]), 1.0 / 3.0);
    pose_from(
        rotation,
        sub(camera_centroid, mat_vec(rotation, object_centroid)),
    )
}

// --------------------------------------------------------------- EPnP

/// EPnP's pose of `object` seen at the undistorted normalized points
/// `normalized` (four or more), OpenCV's `SOLVEPNP_EPNP`: control points on
/// the points' principal axes (three of them when the points are planar),
/// their camera coordinates from the null space of the projection system
/// with the weights fitted to their known distances by Levenberg-Marquardt, and
/// the pose that best reprojects of the three fits. `None` for fewer than
/// four points or collinear ones.
pub fn epnp(object: &[Point3], normalized: &[Point2]) -> Option<Se3Transform> {
    let n = object.len();
    if n < 4 || normalized.len() != n {
        return None;
    }
    let (centroid, values, vectors) = principal_axes(object)?;
    let ratio = values[2].max(0.0) / values[0];
    let frame = EpnpFrame {
        centroid,
        axes: [0, 1, 2].map(|k| column(vectors, k)),
        spreads: values.map(|v| (v.max(0.0) / n as f64).sqrt()),
    };
    let general = (ratio > EPNP_PLANAR_RATIO)
        .then(|| epnp_with::<12>(object, normalized, &frame))
        .flatten();
    let planar = (ratio < EPNP_GENERAL_RATIO)
        .then(|| epnp_with::<9>(object, normalized, &frame))
        .flatten();
    match (general, planar) {
        (Some(g), Some(p)) => Some(if p.1 < g.1 { p.0 } else { g.0 }),
        (Some(only), None) | (None, Some(only)) => Some(only.0),
        (None, None) => None,
    }
}

/// The points' centroid and the eigenvalues (descending) and eigenvectors
/// (columns) of their scatter matrix; `None` for non-finite, coincident or
/// collinear points.
fn principal_axes(object: &[Point3]) -> Option<(Vector3, [f64; 3], Matrix3)> {
    let mut centroid = [0.0; 3];
    for p in object {
        centroid = add(centroid, point_array(p));
    }
    let centroid = scale(centroid, 1.0 / object.len() as f64);
    let mut scatter = [[0.0; 3]; 3];
    for p in object {
        let d = sub(point_array(p), centroid);
        for (row, &di) in scatter.iter_mut().zip(&d) {
            for (value, &dj) in row.iter_mut().zip(&d) {
                *value += di * dj;
            }
        }
    }
    if !scatter
        .iter()
        .flatten()
        .chain(&centroid)
        .all(|v| v.is_finite())
    {
        return None;
    }
    let (values, vectors) = symmetric_eigen(scatter);
    let size = norm2(centroid) + values[0];
    if values[0] <= 1e-24 * size || values[1] <= 1e-14 * values[0] {
        return None;
    }
    Some((centroid, values, vectors))
}

/// The object points' centroid, principal axes (largest spread first) and
/// the standard deviations along them: EPnP's control points are the
/// centroid and the centroid plus each spread along its axis.
struct EpnpFrame {
    centroid: Vector3,
    axes: [Vector3; 3],
    spreads: [f64; 3],
}

impl EpnpFrame {
    /// The weights of the control points (`controls` of them) that give `p`.
    fn alphas(&self, p: &Point3, controls: usize) -> [f64; 4] {
        let d = sub(point_array(p), self.centroid);
        let mut alphas = [0.0; 4];
        let mut sum = 0.0;
        for k in 1..controls {
            alphas[k] = dot(self.axes[k - 1], d) / self.spreads[k - 1];
            sum += alphas[k];
        }
        alphas[0] = 1.0 - sum;
        alphas
    }

    fn control(&self, j: usize) -> Vector3 {
        if j == 0 {
            self.centroid
        } else {
            add(self.centroid, scale(self.axes[j - 1], self.spreads[j - 1]))
        }
    }
}

/// Index of the product `beta_k beta_l` (`k <= l`) in OpenCV's order
/// (b11, b12, b22, b13, b23, b33, b14, b24, b34, b44).
const fn beta_product(k: usize, l: usize) -> usize {
    l * (l + 1) / 2 + k
}

/// EPnP with `N / 3` control points: the pose and its mean normalized
/// reprojection error.
fn epnp_with<const N: usize>(
    object: &[Point3],
    normalized: &[Point2],
    frame: &EpnpFrame,
) -> Option<(Se3Transform, f64)> {
    let controls = N / 3;
    let mut mtm = [[0.0; N]; N];
    for (p, x) in object.iter().zip(normalized) {
        let alphas = frame.alphas(p, controls);
        let mut r1 = [0.0; N];
        let mut r2 = [0.0; N];
        for j in 0..controls {
            r1[3 * j] = alphas[j];
            r1[3 * j + 2] = -alphas[j] * x.x;
            r2[3 * j + 1] = alphas[j];
            r2[3 * j + 2] = -alphas[j] * x.y;
        }
        for a in 0..N {
            for b in a..N {
                mtm[a][b] += r1[a] * r1[b] + r2[a] * r2[b];
            }
        }
    }
    for a in 0..N {
        for b in 0..a {
            mtm[a][b] = mtm[b][a];
        }
    }
    if !mtm.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    let (_, null) = symmetric_eigen_n(mtm);
    // null[k] holds every control point in the camera for weight vector k,
    // the smallest eigenvalue's first.
    let control_of = |k: usize, j: usize| -> Vector3 {
        [null[k][3 * j], null[k][3 * j + 1], null[k][3 * j + 2]]
    };
    // L * products(beta) = rho over the control point pairs.
    let mut l = [[0.0; 10]; 6];
    let mut rho = [0.0; 6];
    let mut pairs = 0;
    for a in 0..controls {
        for b in a + 1..controls {
            let dv = [0, 1, 2, 3].map(|k| {
                if k < controls {
                    sub(control_of(k, a), control_of(k, b))
                } else {
                    [0.0; 3]
                }
            });
            for hi in 0..controls {
                for lo in 0..=hi {
                    let weight = if lo == hi { 1.0 } else { 2.0 };
                    l[pairs][beta_product(lo, hi)] = weight * dot(dv[lo], dv[hi]);
                }
            }
            rho[pairs] = distance2(frame.control(a), frame.control(b));
            pairs += 1;
        }
    }
    let system = BetaSystem {
        l,
        rho,
        pairs,
        controls,
    };
    let mut best: Option<(Se3Transform, f64)> = None;
    let mut consider = |betas: Option<[f64; 4]>| {
        let Some(betas) = betas else {
            return;
        };
        let betas = system.refine(betas);
        let mut camera_controls = [[0.0; 3]; 4];
        for (j, control) in camera_controls.iter_mut().enumerate().take(controls) {
            for (k, &beta) in betas.iter().enumerate().take(controls) {
                *control = add(*control, scale(control_of(k, j), beta));
            }
        }
        if let Some(found) = epnp_pose(object, normalized, frame, controls, camera_controls)
            && best.as_ref().is_none_or(|kept| found.1 < kept.1)
        {
            best = Some(found);
        }
    };
    consider(system.approximate_all());
    consider(system.approximate_two());
    if controls == 4 {
        consider(system.approximate_three());
    }
    best
}

/// EPnP's distance equations on the null space weights.
struct BetaSystem {
    l: [[f64; 10]; 6],
    rho: [f64; 6],
    pairs: usize,
    controls: usize,
}

impl BetaSystem {
    /// Least squares on the chosen product columns.
    fn least_squares(&self, columns: &[usize]) -> Option<[f64; 5]> {
        let k = columns.len();
        let mut normal = [[0.0; 6]; 5];
        for p in 0..self.pairs {
            for (a, &ca) in columns.iter().enumerate() {
                for (b, &cb) in columns.iter().enumerate() {
                    normal[a][b] += self.l[p][ca] * self.l[p][cb];
                }
                normal[a][k] += self.l[p][ca] * self.rho[p];
            }
        }
        solve_dense(&mut normal, k)
    }

    /// Every weight from the products with the first: b11, b12, b13 (b14).
    fn approximate_all(&self) -> Option<[f64; 4]> {
        let columns: &[usize] = if self.controls == 4 {
            &[0, 1, 3, 6]
        } else {
            &[0, 1, 3]
        };
        let b = self.least_squares(columns)?;
        let first = b[0].abs().sqrt();
        if first.is_nan() || first <= 0.0 {
            return None;
        }
        let sign = if b[0] < 0.0 { -1.0 } else { 1.0 };
        let mut betas = [0.0; 4];
        betas[0] = first;
        for k in 1..columns.len() {
            betas[k] = sign * b[k] / first;
        }
        Some(betas)
    }

    /// Two weights from b11, b12, b22.
    fn approximate_two(&self) -> Option<[f64; 4]> {
        let b = self.least_squares(&[0, 1, 2])?;
        let (mut first, second) = if b[0] < 0.0 {
            (
                (-b[0]).sqrt(),
                if b[2] < 0.0 { (-b[2]).sqrt() } else { 0.0 },
            )
        } else {
            (b[0].sqrt(), if b[2] > 0.0 { b[2].sqrt() } else { 0.0 })
        };
        if b[1] < 0.0 {
            first = -first;
        }
        (first != 0.0).then_some([first, second, 0.0, 0.0])
    }

    /// Three weights from b11, b12, b22, b13, b23.
    fn approximate_three(&self) -> Option<[f64; 4]> {
        let b = self.least_squares(&[0, 1, 2, 3, 4])?;
        let (mut first, second) = if b[0] < 0.0 {
            (
                (-b[0]).sqrt(),
                if b[2] < 0.0 { (-b[2]).sqrt() } else { 0.0 },
            )
        } else {
            (b[0].sqrt(), if b[2] > 0.0 { b[2].sqrt() } else { 0.0 })
        };
        if b[1] < 0.0 {
            first = -first;
        }
        (first != 0.0).then(|| [first, second, b[3] / first, 0.0])
    }

    fn residuals(&self, betas: &[f64; 4]) -> ([f64; 6], f64) {
        let mut r = [0.0; 6];
        let mut cost = 0.0;
        for (p, value) in r.iter_mut().enumerate().take(self.pairs) {
            let mut sum = -self.rho[p];
            for hi in 0..self.controls {
                for lo in 0..=hi {
                    sum += self.l[p][beta_product(lo, hi)] * betas[lo] * betas[hi];
                }
            }
            *value = sum;
            cost += sum * sum;
        }
        (r, cost)
    }

    /// Levenberg-Marquardt on every weight against the distance error. From
    /// the coarse starts plain Gauss-Newton (OpenCV's five steps) often
    /// overshoots and stalls, which leaves four-point solves inexact.
    fn refine(&self, mut betas: [f64; 4]) -> [f64; 4] {
        let m = self.controls;
        let scale: f64 = self.rho[..self.pairs].iter().map(|r| r * r).sum();
        let (mut r, mut cost) = self.residuals(&betas);
        let mut lambda = 1e-6;
        let mut evaluations = 0;
        while evaluations < EPNP_BETA_EVALUATIONS && cost > 1e-30 * scale {
            let mut normal = [[0.0; 4]; 4];
            let mut gradient = [0.0; 4];
            for p in 0..self.pairs {
                let mut jacobian = [0.0; 4];
                for hi in 0..m {
                    for lo in 0..=hi {
                        let coefficient = self.l[p][beta_product(lo, hi)];
                        jacobian[lo] += coefficient * betas[hi];
                        jacobian[hi] += coefficient * betas[lo];
                    }
                }
                for a in 0..m {
                    for b in 0..m {
                        normal[a][b] += jacobian[a] * jacobian[b];
                    }
                    gradient[a] -= jacobian[a] * r[p];
                }
            }
            let mut improved = false;
            while evaluations < EPNP_BETA_EVALUATIONS {
                evaluations += 1;
                let mut damped = [[0.0; 5]; 4];
                for a in 0..m {
                    damped[a][..m].copy_from_slice(&normal[a][..m]);
                    damped[a][a] += lambda * normal[a][a].max(1e-12 * scale.sqrt());
                    damped[a][m] = gradient[a];
                }
                let Some(step) = solve_dense(&mut damped, m) else {
                    lambda *= 10.0;
                    continue;
                };
                let mut candidate = betas;
                for (beta, delta) in candidate.iter_mut().zip(step) {
                    *beta += delta;
                }
                let (candidate_r, candidate_cost) = self.residuals(&candidate);
                if candidate_cost < cost {
                    improved = cost - candidate_cost > 1e-12 * cost;
                    betas = candidate;
                    r = candidate_r;
                    cost = candidate_cost;
                    lambda = (lambda * 0.1).max(1e-12);
                    break;
                }
                lambda *= 10.0;
                if lambda > 1e12 {
                    return betas;
                }
            }
            if !improved {
                break;
            }
        }
        betas
    }
}

/// The pose aligning the object points with their camera coordinates from
/// the control points, and its mean normalized reprojection error.
fn epnp_pose(
    object: &[Point3],
    normalized: &[Point2],
    frame: &EpnpFrame,
    controls: usize,
    mut camera_controls: [Vector3; 4],
) -> Option<(Se3Transform, f64)> {
    let camera_point = |cc: &[Vector3; 4], p: &Point3| {
        let alphas = frame.alphas(p, controls);
        let mut c = [0.0; 3];
        for (control, &alpha) in cc.iter().zip(&alphas).take(controls) {
            c = add(c, scale(*control, alpha));
        }
        c
    };
    // The null space fixes the control points up to sign: the points go in
    // front of the camera.
    let behind = object
        .iter()
        .filter(|p| camera_point(&camera_controls, p)[2] < 0.0)
        .count();
    if 2 * behind > object.len() {
        for control in &mut camera_controls {
            *control = scale(*control, -1.0);
        }
    }
    // The object centroid's weights are (1, 0, 0, 0): its camera point is
    // the first control point.
    let camera_centroid = camera_controls[0];
    let mut covariance = [[0.0; 3]; 3];
    for p in object {
        let c = sub(camera_point(&camera_controls, p), camera_centroid);
        let o = sub(point_array(p), frame.centroid);
        for (row, &ci) in covariance.iter_mut().zip(&c) {
            for (value, &oj) in row.iter_mut().zip(&o) {
                *value += ci * oj;
            }
        }
    }
    let rotation = nearest_rotation(covariance)?;
    let pose = pose_from(
        rotation,
        sub(camera_centroid, mat_vec(rotation, frame.centroid)),
    )?;
    Some((pose, mean_normalized_error(object, normalized, &pose)))
}

// -------------------------------------------------------------- SQPnP

/// SQPnP's pose of `object` seen at the undistorted normalized points
/// `normalized` (three or more), OpenCV's `SOLVEPNP_SQPNP`: the global
/// minimum of the object-space error `sum |(I - x x^T / x^T x)(R X + t)|^2`
/// over poses with the points' centroid in front of the camera and most
/// points too. `None` for fewer than three points or degenerate ones.
pub fn sqpnp(object: &[Point3], normalized: &[Point2]) -> Option<Se3Transform> {
    let n = object.len();
    if n < 3 || normalized.len() != n {
        return None;
    }
    let (centroid, _, _) = principal_axes(object)?;
    // With r the rotation's entries row by row and m the centred point,
    // R m = A r. Per point Q = I - u u^T with u the unit ray; the error is
    // sum |Q (A r + t)|^2, minimised over t at t = P r, P = -S^-1 B with
    // S = sum Q and B = sum Q A, leaving r^T Omega r,
    // Omega = sum A^T Q A - B^T S^-1 B. With w = u (x) m (w_3k+j = u_k m_j),
    // sum A^T Q A = I (x) sum m m^T - sum w w^T and
    // B = e (x) sum m^T - sum u w^T: one symmetric rank-1 update per point.
    let mut uu = [[0.0; 3]; 3];
    let mut mm = [[0.0; 3]; 3];
    let mut m_sum = [0.0; 3];
    let mut uw = [[0.0; 9]; 3];
    let mut ww = [[0.0; 9]; 9];
    for (p, x) in object.iter().zip(normalized) {
        let m = sub(point_array(p), centroid);
        let u = unit([x.x, x.y, 1.0])?;
        let w: [f64; 9] = core::array::from_fn(|i| u[i / 3] * m[i % 3]);
        m_sum = add(m_sum, m);
        for a in 0..3 {
            for c in a..3 {
                uu[a][c] += u[a] * u[c];
                mm[a][c] += m[a] * m[c];
            }
            for (value, wc) in uw[a].iter_mut().zip(&w) {
                *value += u[a] * wc;
            }
        }
        for a in 0..9 {
            for c in a..9 {
                ww[a][c] += w[a] * w[c];
            }
        }
    }
    let mut s = [[0.0; 3]; 3];
    let mut b = [[0.0; 9]; 3];
    let mut g = [[0.0; 9]; 9];
    for a in 0..3 {
        for c in 0..3 {
            let (lo, hi) = (a.min(c), a.max(c));
            s[a][c] = f64::from(u8::from(a == c)) * n as f64 - uu[lo][hi];
        }
        for c in 0..9 {
            let along = if c / 3 == a { m_sum[c % 3] } else { 0.0 };
            b[a][c] = along - uw[a][c];
        }
    }
    for a in 0..9 {
        for c in 0..9 {
            let (lo, hi) = (a.min(c), a.max(c));
            let spread = if a / 3 == c / 3 {
                let (j, i) = ((a % 3).min(c % 3), (a % 3).max(c % 3));
                mm[j][i]
            } else {
                0.0
            };
            g[a][c] = spread - ww[lo][hi];
        }
    }
    let s_inverse = invert3(s)?;
    let mut p = [[0.0; 9]; 3];
    for (row, s_row) in p.iter_mut().zip(&s_inverse) {
        for (c, value) in row.iter_mut().enumerate() {
            *value = -(s_row[0] * b[0][c] + s_row[1] * b[1][c] + s_row[2] * b[2][c]);
        }
    }
    let mut omega = g;
    for (a, row) in omega.iter_mut().enumerate() {
        for (c, value) in row.iter_mut().enumerate() {
            *value += b[0][a] * p[0][c] + b[1][a] * p[1][c] + b[2][a] * p[2][c];
        }
    }
    for a in 0..9 {
        for c in 0..a {
            let mean = 0.5 * (omega[a][c] + omega[c][a]);
            omega[a][c] = mean;
            omega[c][a] = mean;
        }
    }
    if !omega.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    let (values, vectors) = symmetric_eigen_n(omega);
    let largest = values[8].abs().max(f64::MIN_POSITIVE);
    let nulls = values
        .iter()
        .filter(|&&v| v <= SQP_NULL_RATIO * largest)
        .count();
    let starts = (nulls + 2).clamp(3, 9);
    // Ranked by every point in front, then by cost: exact data has
    // zero-cost poses that put some points behind the camera, on the far
    // side of their rays.
    let mut best: Option<(bool, f64, Se3Transform)> = None;
    for vector in &vectors[..starts] {
        for sign in [1.0, -1.0] {
            let start: [f64; 9] = core::array::from_fn(|i| sign * vector[i]);
            let Some(rotation) = nearest_rotation(rows_matrix(&start)) else {
                continue;
            };
            let rotation = sqp_rotation(&omega, rotation);
            let r = flatten(&rotation);
            let cost = quad9(&omega, &r);
            let t =
                core::array::from_fn::<f64, 3, _>(|k| (0..9).map(|c| p[k][c] * r[c]).sum::<f64>());
            // The centred points' centroid is the origin: its depth is t_z.
            if t[2].is_nan() || t[2] <= 0.0 {
                continue;
            }
            let in_front = object
                .iter()
                .filter(|q| {
                    let m = sub(point_array(q), centroid);
                    dot(rotation[2], m) + t[2] > 0.0
                })
                .count();
            if 2 * in_front <= n {
                continue;
            }
            let all = in_front == n;
            if best
                .as_ref()
                .is_none_or(|kept| (all && !kept.0) || (all == kept.0 && cost < kept.1))
            {
                let Some(pose) = pose_from(rotation, sub(t, mat_vec(rotation, centroid))) else {
                    continue;
                };
                best = Some((all, cost, pose));
            }
        }
    }
    best.map(|(_, _, pose)| pose)
}

/// SQPnP's sequential quadratic programming on `r^T omega r` over
/// rotations (`r` row by row), from `rotation`. At a rotation the step of
/// the KKT system (the quadratic cost with the orthonormality constraints
/// linearised) lies in the tangent space `[w]x R`, so it is the 3x3 solve
/// for `w`; the step is then retracted onto SO(3) by the exponential map
/// rather than projected back, halved while it raises the cost.
fn sqp_rotation(omega: &[[f64; 9]; 9], mut rotation: Matrix3) -> Matrix3 {
    let mut r = flatten(&rotation);
    let mut cost = quad9(omega, &r);
    for _ in 0..SQP_MAX_ITERATIONS {
        // Column k of the tangent basis: [e_k]x R, row by row.
        let mut basis = [[0.0; 9]; 3];
        for (k, column) in basis.iter_mut().enumerate() {
            let mut axis = [0.0; 3];
            axis[k] = 1.0;
            *column = flatten(&mat3_mul(skew(axis), rotation));
        }
        let projected =
            basis.map(|column| core::array::from_fn::<f64, 9, _>(|i| dot9(&omega[i], &column)));
        let mut hessian = [[0.0; 3]; 3];
        let mut gradient = [0.0; 3];
        for a in 0..3 {
            for c in 0..3 {
                hessian[a][c] = dot9(&basis[a], &projected[c]);
            }
            gradient[a] = -dot9(&projected[a], &r);
        }
        let Some(step) = solve_3x3(hessian, gradient) else {
            break;
        };
        // Halve a step that overshoots (three points have several
        // zero-cost rotations, and the cost is not quadratic along SO(3)).
        let mut scale_factor = 1.0;
        let mut accepted = None;
        for _ in 0..12 {
            let w = scale(step, scale_factor);
            let candidate = mat3_mul(
                crate::rodrigues_to_matrix(crate::RodriguesVector {
                    x: w[0],
                    y: w[1],
                    z: w[2],
                })
                .m,
                rotation,
            );
            let candidate_r = flatten(&candidate);
            let candidate_cost = quad9(omega, &candidate_r);
            if candidate_cost <= cost {
                accepted = Some((candidate, candidate_r, candidate_cost, norm(w)));
                break;
            }
            scale_factor *= 0.5;
        }
        let Some((candidate, candidate_r, candidate_cost, length)) = accepted else {
            break;
        };
        rotation = candidate;
        r = candidate_r;
        cost = candidate_cost;
        if length < SQP_STEP_TOLERANCE {
            break;
        }
    }
    rotation
}

fn dot9(a: &[f64; 9], b: &[f64; 9]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn quad9(omega: &[[f64; 9]; 9], r: &[f64; 9]) -> f64 {
    let mut sum = 0.0;
    for (row, &ri) in omega.iter().zip(r) {
        sum += ri * row.iter().zip(r).map(|(o, rj)| o * rj).sum::<f64>();
    }
    sum
}

fn rows_matrix(r: &[f64; 9]) -> Matrix3 {
    [[r[0], r[1], r[2]], [r[3], r[4], r[5]], [r[6], r[7], r[8]]]
}

fn flatten(m: &Matrix3) -> [f64; 9] {
    core::array::from_fn(|i| m[i / 3][i % 3])
}

// ------------------------------------------------------------ helpers

/// The rotation nearest `m` in the Frobenius norm (`U V^T` of its SVD,
/// the last left vector flipped when that is a reflection).
fn nearest_rotation(m: Matrix3) -> Option<Matrix3> {
    if !m.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    let (mut u, _, v) = svd3(m);
    let mut rotation = mat3_mul(u, transpose3(v));
    if det(rotation) < 0.0 {
        for row in &mut u {
            row[2] = -row[2];
        }
        rotation = mat3_mul(u, transpose3(v));
    }
    rotation
        .iter()
        .flatten()
        .all(|v| v.is_finite())
        .then_some(rotation)
}

fn pose_from(rotation: Matrix3, translation: Vector3) -> Option<Se3Transform> {
    let finite = rotation
        .iter()
        .flatten()
        .chain(&translation)
        .all(|v| v.is_finite());
    finite.then_some(Se3Transform {
        rotation: RotationMatrix3 { m: rotation },
        translation: Translation3 {
            x: translation[0],
            y: translation[1],
            z: translation[2],
        },
    })
}

/// Mean distance between the normalized points and the pose's projections;
/// a point behind the camera counts 1 (a 45 degree miss).
fn mean_normalized_error(object: &[Point3], normalized: &[Point2], pose: &Se3Transform) -> f64 {
    let mut sum = 0.0;
    for (p, x) in object.iter().zip(normalized) {
        let c = transform_point(pose, *p);
        sum += if c.z > 1e-12 {
            let du = c.x / c.z - x.x;
            let dv = c.y / c.z - x.y;
            (du * du + dv * dv).sqrt()
        } else {
            1.0
        };
    }
    sum / object.len() as f64
}

/// Eigenvalues ascending and their eigenvectors (`vectors[k]` for
/// `values[k]`) of a symmetric matrix, by cyclic Jacobi rotations.
fn symmetric_eigen_n<const N: usize>(mut a: [[f64; N]; N]) -> ([f64; N], [[f64; N]; N]) {
    let mut v = [[0.0; N]; N];
    for (i, row) in v.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let size2: f64 = a.iter().flatten().map(|x| x * x).sum();
    for _ in 0..100 {
        let mut off = 0.0;
        for p in 0..N {
            for q in p + 1..N {
                off += a[p][q] * a[p][q];
            }
        }
        if off <= 1e-30 * size2 || off < 1e-300 {
            break;
        }
        for p in 0..N {
            for q in p + 1..N {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for row in a.iter_mut() {
                    let akp = row[p];
                    let akq = row[q];
                    row[p] = c * akp - s * akq;
                    row[q] = s * akp + c * akq;
                }
                for k in 0..N {
                    let apk = a[p][k];
                    let aqk = a[q][k];
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for row in v.iter_mut() {
                    let vkp = row[p];
                    let vkq = row[q];
                    row[p] = c * vkp - s * vkq;
                    row[q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut order: [usize; N] = core::array::from_fn(|i| i);
    order.sort_unstable_by(|&i, &j| a[i][i].total_cmp(&a[j][j]));
    let values = order.map(|i| a[i][i]);
    let vectors = order.map(|k| core::array::from_fn(|i| v[i][k]));
    (values, vectors)
}

/// Solves the leading `n x n` block of `m` against its column `n` by
/// Gaussian elimination with partial pivoting; `None` when a pivot is
/// negligible against the block's largest entry.
fn solve_dense<const R: usize, const C: usize>(
    m: &mut [[f64; C]; R],
    n: usize,
) -> Option<[f64; R]> {
    debug_assert!(n <= R && n < C);
    let mut size = 0.0f64;
    for row in m.iter().take(n) {
        for value in &row[..n] {
            size = size.max(value.abs());
        }
    }
    if !(size > 0.0 && size.is_finite()) {
        return None;
    }
    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }
        if m[pivot][col].is_nan() || m[pivot][col].abs() <= 1e-14 * size {
            return None;
        }
        m.swap(pivot, col);
        for row in col + 1..n {
            let factor = m[row][col] / m[col][col];
            if factor != 0.0 {
                for k in col..=n {
                    m[row][k] -= factor * m[col][k];
                }
            }
        }
    }
    let mut x = [0.0; R];
    for row in (0..n).rev() {
        let mut sum = m[row][n];
        for k in row + 1..n {
            sum -= m[row][k] * x[k];
        }
        x[row] = sum / m[row][row];
        if !x[row].is_finite() {
            return None;
        }
    }
    Some(x)
}

fn invert3(m: Matrix3) -> Option<Matrix3> {
    let d = det(m);
    let size = frobenius(m);
    if d.is_nan() || d.abs() <= 1e-15 * size * size * size {
        return None;
    }
    let adj = adjugate(m);
    Some(scale_m(adj, 1.0 / d))
}

/// The adjugate (transposed cofactor matrix): `adj(m) m = det(m) I`.
fn adjugate(m: Matrix3) -> Matrix3 {
    let c =
        |r0: usize, r1: usize, c0: usize, c1: usize| m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
    [
        [c(1, 2, 1, 2), -c(0, 2, 1, 2), c(0, 1, 1, 2)],
        [-c(1, 2, 0, 2), c(0, 2, 0, 2), -c(0, 1, 0, 2)],
        [c(1, 2, 0, 1), -c(0, 2, 0, 1), c(0, 1, 0, 1)],
    ]
}

fn trace_product(a: Matrix3, b: Matrix3) -> f64 {
    let mut sum = 0.0;
    for i in 0..3 {
        for k in 0..3 {
            sum += a[i][k] * b[k][i];
        }
    }
    sum
}

fn from_columns(c: [Vector3; 3]) -> Matrix3 {
    core::array::from_fn(|i| core::array::from_fn(|j| c[j][i]))
}

/// A unit vector orthogonal to the unit vector `u`.
fn orthogonal_unit(u: Vector3) -> Vector3 {
    let axis = if u[0].abs() <= u[1].abs() && u[0].abs() <= u[2].abs() {
        [1.0, 0.0, 0.0]
    } else if u[1].abs() <= u[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let c = cross(u, axis);
    scale(c, 1.0 / norm(c))
}

fn quad(m: &Matrix3, v: Vector3) -> f64 {
    dot(v, mat_vec(*m, v))
}

fn bilinear(m: &Matrix3, u: Vector3, v: Vector3) -> f64 {
    dot(u, mat_vec(*m, v))
}

fn max_abs3(v: [f64; 3]) -> f64 {
    v[0].abs().max(v[1].abs()).max(v[2].abs())
}

fn point_array(p: &Point3) -> Vector3 {
    [p.x, p.y, p.z]
}

fn translation_array(pose: &Se3Transform) -> Vector3 {
    [pose.translation.x, pose.translation.y, pose.translation.z]
}

fn add(a: Vector3, b: Vector3) -> Vector3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Vector3, b: Vector3) -> Vector3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norm2(v: Vector3) -> f64 {
    dot(v, v)
}

fn distance2(a: Vector3, b: Vector3) -> f64 {
    norm2(sub(a, b))
}

fn distance(a: Vector3, b: Vector3) -> f64 {
    distance2(a, b).sqrt()
}

fn unit(v: Vector3) -> Option<Vector3> {
    let length = norm(v);
    (length > 1e-300 && length.is_finite()).then(|| scale(v, 1.0 / length))
}

fn add_m(a: Matrix3, b: Matrix3) -> Matrix3 {
    core::array::from_fn(|i| core::array::from_fn(|j| a[i][j] + b[i][j]))
}

fn sub_m(a: Matrix3, b: Matrix3) -> Matrix3 {
    core::array::from_fn(|i| core::array::from_fn(|j| a[i][j] - b[i][j]))
}

fn scale_m(a: Matrix3, s: f64) -> Matrix3 {
    core::array::from_fn(|i| core::array::from_fn(|j| a[i][j] * s))
}

fn frobenius(m: Matrix3) -> f64 {
    m.iter().flatten().map(|v| v * v).sum::<f64>().sqrt()
}
