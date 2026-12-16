//! Stereo calibration from paired views of one planar target
//! (`cv::stereoCalibrate`).
//!
//! Each view's target pose in each camera comes from a normalised DLT
//! homography of the undistorted points; the per-view relative poses give
//! the starting `right_from_left` (the median of their rotation vectors and
//! translations, as OpenCV starts). Levenberg-Marquardt then refines the
//! relative pose and every view's target pose in the left camera, and with
//! `fix_intrinsics = false` both cameras' intrinsics and lens coefficients
//! as well, minimising the reprojection error of every point in both
//! images.

use super::epipolar::{essential_from_pose, fundamental_from_essential};
use crate::camera::bundle::{
    BlockLayout, LeastSquaresProblem, ViewPose, distortion_from, dlt_homography, initial_pose,
    levenberg_marquardt,
};
use crate::lie::{Matrix3, transpose3};
use crate::types::mat3_mul;
use crate::{
    CalibrationSolveError, CalibrationView, CameraCalibration, CameraIntrinsics,
    DistortionCoefficients, EssentialMatrix3, FundamentalMatrix3, LensModel, Point2,
    RodriguesVector, Se3Transform, StereoCalibrationProblem, StereoCameraModel, Translation3,
    distort_norm, matrix_to_rodrigues, rodrigues_to_matrix, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use super::linalg::mat_vec;

/// Settings for [`stereo_calibrate`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StereoCalibrationConfig {
    /// Keep both cameras' intrinsics and lens coefficients as given (OpenCV's
    /// `CALIB_FIX_INTRINSIC`, `cv::stereoCalibrate`'s default) and solve only
    /// the relative pose and the target poses. When `false` the given
    /// calibrations are the starting point (`CALIB_USE_INTRINSIC_GUESS`):
    /// `fx`, `fy`, `cx`, `cy` and the lens coefficients `calibrate_camera`
    /// fits (pinhole `k1`, `k2`, `p1`, `p2`, `k3`; fisheye `k1` to `k4`) are
    /// refined with the extrinsics. Skew and the rational terms stay fixed.
    pub fix_intrinsics: bool,
    /// Upper bound on Levenberg-Marquardt iterations.
    pub max_iterations: u32,
    /// Fewest paired views accepted.
    pub min_views: usize,
}

impl Default for StereoCalibrationConfig {
    fn default() -> Self {
        Self {
            fix_intrinsics: true,
            max_iterations: 100,
            min_views: 1,
        }
    }
}

/// The result of [`stereo_calibrate`].
#[derive(Clone, Debug, PartialEq)]
pub struct StereoCalibrationFit {
    /// Both calibrations (the inputs when intrinsics are fixed) and
    /// `right_from_left`: OpenCV's `R` and `T`, `X_right = R X_left + T`, in
    /// the target's length unit.
    pub model: StereoCameraModel,
    /// `E = [T]x R`.
    pub essential: EssentialMatrix3,
    /// `F = K_right^-T E K_left^-1`, scaled to `F[2][2] = 1` when that entry
    /// is not negligible. It relates undistorted pixels.
    pub fundamental: FundamentalMatrix3,
    /// The target's pose in the left camera per view; its pose in the right
    /// camera is `right_from_left` composed with it.
    pub left_poses: Vec<ViewPose>,
    /// RMS reprojection error per view, `[left, right]`, in pixels (OpenCV's
    /// `perViewErrors`).
    pub view_rms: Vec<[f64; 2]>,
    /// RMS of the Euclidean reprojection error over every point of both
    /// cameras, in pixels: the value `cv::stereoCalibrate` returns.
    pub rms: f64,
    pub iterations: u32,
    pub converged: bool,
}

/// Checks a stereo problem against `config`: enough views, each with the
/// same object points in both images in the same order, and at least four
/// points per view (one homography per camera).
pub fn validate_stereo_calibration_problem(
    problem: &StereoCalibrationProblem,
    config: &StereoCalibrationConfig,
) -> Result<(), CalibrationSolveError> {
    if problem.view_count() < config.min_views.max(1) {
        return Err(CalibrationSolveError::InsufficientViews {
            required: config.min_views.max(1),
            provided: problem.view_count(),
        });
    }
    for (view_index, observation) in problem.observations.iter().enumerate() {
        if !observation.has_matching_point_count() {
            return Err(CalibrationSolveError::MismatchedStereoViewPoints {
                view_index,
                left_points: observation.left.len(),
                right_points: observation.right.len(),
            });
        }
        if !observation.has_matching_object_points() {
            return Err(CalibrationSolveError::MismatchedStereoObjectPoints { view_index });
        }
        if observation.len() < 4 {
            return Err(CalibrationSolveError::InsufficientPoints {
                required: 4,
                provided: observation.len(),
            });
        }
    }
    Ok(())
}

/// Calibrates a stereo pair from paired views of a planar target (see the
/// module docs). Run [`crate::calibrate_camera`] on each camera's views
/// first for the calibrations the problem carries.
pub fn stereo_calibrate(
    problem: &StereoCalibrationProblem,
    config: StereoCalibrationConfig,
) -> Result<StereoCalibrationFit, CalibrationSolveError> {
    validate_stereo_calibration_problem(problem, &config)?;
    let left = problem.left;
    let right = problem.right;
    let mut relative_rotations = Vec::with_capacity(problem.view_count());
    let mut relative_translations = Vec::with_capacity(problem.view_count());
    let mut left_poses = Vec::with_capacity(problem.view_count());
    for observation in &problem.observations {
        let pose_left = planar_view_pose(&observation.left, &left)?;
        let pose_right = planar_view_pose(&observation.right, &right)?;
        let rl = rodrigues_to_matrix(pose_left.rotation).m;
        let rr = rodrigues_to_matrix(pose_right.rotation).m;
        let r = mat3_mul(rr, transpose3(rl));
        let tl = translation_array(pose_left.translation);
        let rtl = mat_vec(r, tl);
        let tr = translation_array(pose_right.translation);
        let om = matrix_to_rodrigues(crate::RotationMatrix3 { m: r });
        relative_rotations.push([om.x, om.y, om.z]);
        relative_translations.push([tr[0] - rtl[0], tr[1] - rtl[1], tr[2] - rtl[2]]);
        left_poses.push(pose_left);
    }
    let om = median3(&relative_rotations);
    let t = median3(&relative_translations);

    let bundle = StereoBundle {
        problem,
        refine: !config.fix_intrinsics,
        nd_left: lens_parameter_count(left.lens_model),
        nd_right: lens_parameter_count(right.lens_model),
    };
    let mut params = Vec::with_capacity(bundle.parameter_count());
    params.extend_from_slice(&om);
    params.extend_from_slice(&t);
    for pose in &left_poses {
        params.extend_from_slice(&pose_array(pose));
    }
    if bundle.refine {
        push_camera(&mut params, &left);
        push_camera(&mut params, &right);
    }
    let outcome = levenberg_marquardt(&bundle, &mut params, config.max_iterations)?;

    let (left, right) = bundle.cameras(&params);
    let rotation = rodrigues_to_matrix(rodrigues(&params[0..3]));
    let right_from_left = Se3Transform {
        rotation,
        translation: Translation3 {
            x: params[3],
            y: params[4],
            z: params[5],
        },
    };
    let left_poses: Vec<ViewPose> = (0..problem.view_count())
        .map(|i| view_pose(&params[6 + 6 * i..12 + 6 * i]))
        .collect();

    let mut view_rms = Vec::with_capacity(problem.view_count());
    let mut total = 0.0;
    let mut count = 0usize;
    for (observation, pose) in problem.observations.iter().zip(&left_poses) {
        let rl = rodrigues_to_matrix(pose.rotation).m;
        let tl = translation_array(pose.translation);
        let mut sums = [0.0f64; 2];
        for (left_pair, right_pair) in observation
            .left
            .points
            .iter()
            .zip(&observation.right.points)
        {
            let xl = target_to_camera(&rl, &tl, left_pair.object);
            let xr = apply_pose(&rotation.m, &params[3..6], xl);
            sums[0] += squared_error(&left, xl, left_pair.image);
            sums[1] += squared_error(&right, xr, right_pair.image);
        }
        let n = observation.len() as f64;
        view_rms.push([(sums[0] / n).sqrt(), (sums[1] / n).sqrt()]);
        total += sums[0] + sums[1];
        count += 2 * observation.len();
    }
    let rms = (total / count as f64).sqrt();
    if !rms.is_finite() {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }

    let essential = essential_from_pose(&right_from_left);
    let fundamental = fundamental_from_essential(essential, left.intrinsics, right.intrinsics);
    Ok(StereoCalibrationFit {
        model: StereoCameraModel::new(left, right, right_from_left),
        essential,
        fundamental,
        left_poses,
        view_rms,
        rms,
        iterations: outcome.iterations,
        converged: outcome.converged,
    })
}

/// The target's pose in one camera with known intrinsics and lens: the DLT
/// homography from the target plane to the undistorted rays, decomposed.
fn planar_view_pose(
    view: &CalibrationView,
    calibration: &CameraCalibration,
) -> Result<ViewPose, CalibrationSolveError> {
    let pairs: Vec<([f64; 2], [f64; 2])> = view
        .points
        .iter()
        .filter_map(|pair| {
            let ray = unproject_pixel(
                crate::PixelCoordinate {
                    u: pair.image.x,
                    v: pair.image.y,
                },
                calibration,
            )?;
            Some(([pair.object.x, pair.object.y], [ray.x, ray.y]))
        })
        .collect();
    let h = dlt_homography(&pairs).ok_or(CalibrationSolveError::DegenerateGeometry)?;
    initial_pose(&h, &[1.0, 1.0, 0.0, 0.0])
}

/// The parameter vector: `[om, T, (rvec, tvec) per view, left camera, right
/// camera]`, the cameras only when refined (`fx, fy, cx, cy`, then the lens
/// coefficients `calibrate_camera` fits).
struct StereoBundle<'a> {
    problem: &'a StereoCalibrationProblem,
    refine: bool,
    nd_left: usize,
    nd_right: usize,
}

impl StereoBundle<'_> {
    fn parameter_count(&self) -> usize {
        let cameras = if self.refine {
            8 + self.nd_left + self.nd_right
        } else {
            0
        };
        6 + 6 * self.problem.view_count() + cameras
    }

    fn cameras(&self, params: &[f64]) -> (CameraCalibration, CameraCalibration) {
        if !self.refine {
            return (self.problem.left, self.problem.right);
        }
        let base = 6 + 6 * self.problem.view_count();
        let left = camera_from(&self.problem.left, &params[base..base + 4 + self.nd_left]);
        let base = base + 4 + self.nd_left;
        let right = camera_from(&self.problem.right, &params[base..base + 4 + self.nd_right]);
        (left, right)
    }
}

impl LeastSquaresProblem for StereoBundle<'_> {
    fn residual_count(&self) -> usize {
        4 * self.problem.point_count()
    }

    fn residuals(&self, params: &[f64], out: &mut Vec<f64>) {
        out.clear();
        let (left, right) = self.cameras(params);
        let rotation = rodrigues_to_matrix(rodrigues(&params[0..3])).m;
        for index in 0..self.problem.observations.len() {
            self.view_residuals(params, (&left, &right), &rotation, index, out);
        }
    }

    fn layout(&self) -> Option<BlockLayout> {
        let mut end = 0;
        Some(BlockLayout {
            first: 6,
            ends: self
                .problem
                .observations
                .iter()
                .map(|observation| {
                    end += 2 * (observation.left.points.len() + observation.right.points.len());
                    end
                })
                .collect(),
        })
    }

    fn block_residuals(&self, params: &[f64], block: usize, out: &mut Vec<f64>) {
        out.clear();
        let (left, right) = self.cameras(params);
        let rotation = rodrigues_to_matrix(rodrigues(&params[0..3])).m;
        self.view_residuals(params, (&left, &right), &rotation, block, out);
    }
}

impl StereoBundle<'_> {
    /// The residuals of view `index`, appended to `out`.
    fn view_residuals(
        &self,
        params: &[f64],
        (left, right): (&CameraCalibration, &CameraCalibration),
        rotation: &Matrix3,
        index: usize,
        out: &mut Vec<f64>,
    ) {
        let observation = &self.problem.observations[index];
        let pose = &params[6 + 6 * index..12 + 6 * index];
        let rl = rodrigues_to_matrix(rodrigues(&pose[0..3])).m;
        let tl = [pose[3], pose[4], pose[5]];
        for pair in &observation.left.points {
            let xl = target_to_camera(&rl, &tl, pair.object);
            push_residual(out, left, xl, pair.image);
        }
        for pair in &observation.right.points {
            let xl = target_to_camera(&rl, &tl, pair.object);
            let xr = apply_pose(rotation, &params[3..6], xl);
            push_residual(out, right, xr, pair.image);
        }
    }
}

fn push_residual(out: &mut Vec<f64>, camera: &CameraCalibration, point: [f64; 3], image: Point2) {
    match project(camera, point) {
        Some((u, v)) => {
            out.push(u - image.x);
            out.push(v - image.y);
        }
        None => {
            out.push(1.0e4);
            out.push(1.0e4);
        }
    }
}

fn squared_error(camera: &CameraCalibration, point: [f64; 3], image: Point2) -> f64 {
    match project(camera, point) {
        Some((u, v)) => (u - image.x).powi(2) + (v - image.y).powi(2),
        None => f64::INFINITY,
    }
}

fn project(camera: &CameraCalibration, point: [f64; 3]) -> Option<(f64, f64)> {
    if point[2] <= 1e-9 {
        return None;
    }
    let normalized = Point2 {
        x: point[0] / point[2],
        y: point[1] / point[2],
    };
    let distorted = distort_norm(normalized, camera.distortion, camera.lens_model);
    let pixel = camera.intrinsics.project_normalized(distorted);
    Some((pixel.u, pixel.v))
}

fn target_to_camera(rotation: &Matrix3, t: &[f64; 3], object: Point2) -> [f64; 3] {
    [
        rotation[0][0] * object.x + rotation[0][1] * object.y + t[0],
        rotation[1][0] * object.x + rotation[1][1] * object.y + t[1],
        rotation[2][0] * object.x + rotation[2][1] * object.y + t[2],
    ]
}

fn apply_pose(rotation: &Matrix3, t: &[f64], point: [f64; 3]) -> [f64; 3] {
    let r = mat_vec(*rotation, point);
    [r[0] + t[0], r[1] + t[1], r[2] + t[2]]
}

fn lens_parameter_count(lens_model: LensModel) -> usize {
    match lens_model {
        LensModel::Pinhole => 5,
        LensModel::Fisheye => 4,
    }
}

fn push_camera(params: &mut Vec<f64>, camera: &CameraCalibration) {
    let k = camera.intrinsics;
    let d = camera.distortion;
    params.extend_from_slice(&[k.fx, k.fy, k.cx, k.cy]);
    match camera.lens_model {
        LensModel::Pinhole => params.extend_from_slice(&[d.k1, d.k2, d.p1, d.p2, d.k3]),
        LensModel::Fisheye => params.extend_from_slice(&[d.k1, d.k2, d.k3, d.k4]),
    }
}

/// `base` with the refined intrinsics and lens coefficients of `values`;
/// skew and the coefficients not refined keep `base`'s values.
fn camera_from(base: &CameraCalibration, values: &[f64]) -> CameraCalibration {
    let fitted = distortion_from(&values[4..], base.lens_model);
    let d = base.distortion;
    let distortion = match base.lens_model {
        LensModel::Pinhole => DistortionCoefficients {
            k1: fitted.k1,
            k2: fitted.k2,
            k3: fitted.k3,
            p1: fitted.p1,
            p2: fitted.p2,
            ..d
        },
        LensModel::Fisheye => DistortionCoefficients {
            k1: fitted.k1,
            k2: fitted.k2,
            k3: fitted.k3,
            k4: fitted.k4,
            ..d
        },
    };
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: values[0],
            fy: values[1],
            cx: values[2],
            cy: values[3],
            skew: base.intrinsics.skew,
        },
        distortion,
        ..*base
    }
}

fn rodrigues(v: &[f64]) -> RodriguesVector {
    RodriguesVector {
        x: v[0],
        y: v[1],
        z: v[2],
    }
}

fn view_pose(v: &[f64]) -> ViewPose {
    ViewPose {
        rotation: rodrigues(&v[0..3]),
        translation: Translation3 {
            x: v[3],
            y: v[4],
            z: v[5],
        },
    }
}

fn pose_array(pose: &ViewPose) -> [f64; 6] {
    [
        pose.rotation.x,
        pose.rotation.y,
        pose.rotation.z,
        pose.translation.x,
        pose.translation.y,
        pose.translation.z,
    ]
}

fn translation_array(t: Translation3) -> [f64; 3] {
    [t.x, t.y, t.z]
}

/// The per-component median (the upper median for an even count).
fn median3(values: &[[f64; 3]]) -> [f64; 3] {
    core::array::from_fn(|k| {
        let mut column: Vec<f64> = values.iter().map(|v| v[k]).collect();
        column.sort_by(f64::total_cmp);
        column[column.len() / 2]
    })
}
