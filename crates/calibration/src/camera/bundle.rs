//! Camera calibration from planar target views with lens distortion.
//!
//! [`calibrate_camera`] runs Zhang's closed-form initialisation (one
//! homography per view, zero skew) and then a Levenberg-Marquardt bundle
//! adjustment of the intrinsics, the lens coefficients and every view's pose
//! under the pinhole (Brown-Conrady) or the equidistant fisheye model.
//!
//! The object points are planar (`z = 0`); each [`crate::CalibrationView`]
//! gives its object `(x, y)` in the target's metres and the observed pixels.

use crate::types::mat3_mul;
use crate::{
    CalibrationSolveError, CalibrationView, CameraCalibration, CameraIntrinsics,
    DistortionCoefficients, LensModel, RodriguesVector, RotationMatrix3, Translation3,
    distort_norm, matrix_to_rodrigues, rodrigues_to_matrix,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use alloc::vec;
use alloc::vec::Vec;

/// Settings for [`calibrate_camera`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraCalibrationConfig {
    pub lens_model: LensModel,
    /// Upper bound on Levenberg-Marquardt iterations.
    pub max_iterations: u32,
    /// Fewest views accepted; Zhang's method needs three.
    pub min_views: usize,
    /// Fewest points per view.
    pub min_points_per_view: usize,
}

impl Default for CameraCalibrationConfig {
    fn default() -> Self {
        Self {
            lens_model: LensModel::Pinhole,
            max_iterations: 100,
            min_views: 3,
            min_points_per_view: 4,
        }
    }
}

/// The pose of one view: the target's frame in the camera frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPose {
    pub rotation: RodriguesVector,
    pub translation: Translation3,
}

/// The result of [`calibrate_camera`].
#[derive(Clone, Debug, PartialEq)]
pub struct CameraCalibrationFit {
    pub calibration: CameraCalibration,
    /// One pose per input view, in input order.
    pub poses: Vec<ViewPose>,
    /// Per-view RMS reprojection error in pixels (Euclidean per point).
    pub view_rms: Vec<f64>,
    /// RMS reprojection error over every point of every view, in pixels.
    pub rms: f64,
    pub iterations: u32,
    pub converged: bool,
}

/// Calibrates intrinsics, lens coefficients and per-view poses from planar
/// target views (see the module docs).
pub fn calibrate_camera(
    views: &[CalibrationView],
    config: CameraCalibrationConfig,
) -> Result<CameraCalibrationFit, CalibrationSolveError> {
    if views.len() < config.min_views {
        return Err(CalibrationSolveError::InsufficientViews {
            required: config.min_views,
            provided: views.len(),
        });
    }
    for view in views {
        if view.len() < config.min_points_per_view {
            return Err(CalibrationSolveError::InsufficientPoints {
                required: config.min_points_per_view,
                provided: view.len(),
            });
        }
    }

    let mut homographies = Vec::with_capacity(views.len());
    for view in views {
        let pairs: Vec<([f64; 2], [f64; 2])> = view
            .points
            .iter()
            .map(|pair| ([pair.object.x, pair.object.y], [pair.image.x, pair.image.y]))
            .collect();
        homographies.push(dlt_homography(&pairs).ok_or(CalibrationSolveError::DegenerateGeometry)?);
    }

    let intrinsics = zhang_intrinsics(&homographies)?;
    let mut poses = Vec::with_capacity(views.len());
    for h in &homographies {
        poses.push(initial_pose(h, &intrinsics)?);
    }

    let nd = match config.lens_model {
        LensModel::Pinhole => 5,
        LensModel::Fisheye => 4,
    };
    let mut params = Vec::with_capacity(4 + nd + 6 * views.len());
    params.extend_from_slice(&[intrinsics[0], intrinsics[1], intrinsics[2], intrinsics[3]]);
    params.extend(core::iter::repeat_n(0.0, nd));
    for pose in &poses {
        params.extend_from_slice(&[
            pose.rotation.x,
            pose.rotation.y,
            pose.rotation.z,
            pose.translation.x,
            pose.translation.y,
            pose.translation.z,
        ]);
    }

    let problem = BundleProblem {
        views,
        lens_model: config.lens_model,
        nd,
    };
    let outcome = levenberg_marquardt(&problem, &mut params, config.max_iterations)?;

    let distortion = distortion_from(&params[4..4 + nd], config.lens_model);
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: params[0],
            fy: params[1],
            cx: params[2],
            cy: params[3],
            skew: 0.0,
        },
        distortion,
        undistort_iters: 5,
        lens_model: config.lens_model,
    };
    let mut fitted_poses = Vec::with_capacity(views.len());
    for index in 0..views.len() {
        let base = 4 + nd + 6 * index;
        fitted_poses.push(ViewPose {
            rotation: RodriguesVector {
                x: params[base],
                y: params[base + 1],
                z: params[base + 2],
            },
            translation: Translation3 {
                x: params[base + 3],
                y: params[base + 4],
                z: params[base + 5],
            },
        });
    }
    let (view_rms, rms) = rms_per_view(views, &calibration, &fitted_poses);

    Ok(CameraCalibrationFit {
        calibration,
        poses: fitted_poses,
        view_rms,
        rms,
        iterations: outcome.iterations,
        converged: outcome.converged,
    })
}

pub(crate) fn distortion_from(values: &[f64], lens_model: LensModel) -> DistortionCoefficients {
    match lens_model {
        LensModel::Pinhole => DistortionCoefficients {
            k1: values[0],
            k2: values[1],
            p1: values[2],
            p2: values[3],
            k3: values[4],
            ..DistortionCoefficients::default()
        },
        LensModel::Fisheye => DistortionCoefficients {
            k1: values[0],
            k2: values[1],
            k3: values[2],
            k4: values[3],
            ..DistortionCoefficients::default()
        },
    }
}

fn rms_per_view(
    views: &[CalibrationView],
    calibration: &CameraCalibration,
    poses: &[ViewPose],
) -> (Vec<f64>, f64) {
    let mut view_rms = Vec::with_capacity(views.len());
    let mut total = 0.0;
    let mut count = 0usize;
    for (view, pose) in views.iter().zip(poses) {
        let mut sum = 0.0;
        for pair in &view.points {
            let error = point_error(pair, pose, calibration);
            sum += error;
            total += error;
            count += 1;
        }
        view_rms.push((sum / view.len() as f64).sqrt());
    }
    let rms = if count == 0 {
        0.0
    } else {
        (total / count as f64).sqrt()
    };
    (view_rms, rms)
}

/// Squared pixel error of one correspondence under `pose`.
fn point_error(
    pair: &crate::CalibrationPointPair,
    pose: &ViewPose,
    calibration: &CameraCalibration,
) -> f64 {
    let rotation = rodrigues_to_matrix(pose.rotation).m;
    let t = pose.translation;
    let x = pair.object.x;
    let y = pair.object.y;
    let cam = [
        rotation[0][0] * x + rotation[0][1] * y + t.x,
        rotation[1][0] * x + rotation[1][1] * y + t.y,
        rotation[2][0] * x + rotation[2][1] * y + t.z,
    ];
    if cam[2] <= 1e-12 {
        return f64::MAX / 4.0;
    }
    let normalized = crate::Point2 {
        x: cam[0] / cam[2],
        y: cam[1] / cam[2],
    };
    let distorted = distort_norm(normalized, calibration.distortion, calibration.lens_model);
    let k = calibration.intrinsics;
    let du = k.fx * distorted.x + k.cx - pair.image.x;
    let dv = k.fy * distorted.y + k.cy - pair.image.y;
    du * du + dv * dv
}

struct BundleProblem<'a> {
    views: &'a [CalibrationView],
    lens_model: LensModel,
    nd: usize,
}

pub(crate) struct LmOutcome {
    pub(crate) iterations: u32,
    pub(crate) converged: bool,
}

/// A nonlinear least-squares problem for [`levenberg_marquardt`]: a fixed
/// number of residuals as a function of the parameter vector.
pub(crate) trait LeastSquaresProblem {
    fn residual_count(&self) -> usize;
    fn residuals(&self, params: &[f64], out: &mut Vec<f64>);
}

impl BundleProblem<'_> {
    fn calibration(&self, params: &[f64]) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: params[0],
                fy: params[1],
                cx: params[2],
                cy: params[3],
                skew: 0.0,
            },
            distortion: distortion_from(&params[4..4 + self.nd], self.lens_model),
            undistort_iters: 5,
            lens_model: self.lens_model,
        }
    }
}

impl LeastSquaresProblem for BundleProblem<'_> {
    fn residual_count(&self) -> usize {
        self.views.iter().map(|view| 2 * view.len()).sum()
    }

    fn residuals(&self, params: &[f64], out: &mut Vec<f64>) {
        out.clear();
        let calibration = self.calibration(params);
        for (index, view) in self.views.iter().enumerate() {
            let base = 4 + self.nd + 6 * index;
            let rotation = rodrigues_to_matrix(RodriguesVector {
                x: params[base],
                y: params[base + 1],
                z: params[base + 2],
            })
            .m;
            let t = [params[base + 3], params[base + 4], params[base + 5]];
            for pair in &view.points {
                let x = pair.object.x;
                let y = pair.object.y;
                let cam = [
                    rotation[0][0] * x + rotation[0][1] * y + t[0],
                    rotation[1][0] * x + rotation[1][1] * y + t[1],
                    rotation[2][0] * x + rotation[2][1] * y + t[2],
                ];
                if cam[2] <= 1e-9 {
                    out.push(1.0e4);
                    out.push(1.0e4);
                    continue;
                }
                let normalized = crate::Point2 {
                    x: cam[0] / cam[2],
                    y: cam[1] / cam[2],
                };
                let distorted =
                    distort_norm(normalized, calibration.distortion, calibration.lens_model);
                let k = calibration.intrinsics;
                out.push(k.fx * distorted.x + k.cx - pair.image.x);
                out.push(k.fy * distorted.y + k.cy - pair.image.y);
            }
        }
    }
}

fn sum_squares(values: &[f64]) -> f64 {
    values.iter().map(|value| value * value).sum()
}

pub(crate) fn levenberg_marquardt(
    problem: &impl LeastSquaresProblem,
    params: &mut [f64],
    max_iterations: u32,
) -> Result<LmOutcome, CalibrationSolveError> {
    let n = params.len();
    let m = problem.residual_count();
    let mut residual = Vec::with_capacity(m);
    let mut trial = Vec::with_capacity(m);
    let mut jacobian = vec![0.0; m * n];
    problem.residuals(params, &mut residual);
    let mut cost = sum_squares(&residual);
    let mut lambda = 1e-3;
    let mut converged = false;
    let mut iterations = 0;

    while iterations < max_iterations {
        iterations += 1;
        // Forward-difference Jacobian, one parameter at a time.
        let mut perturbed = params.to_vec();
        for j in 0..n {
            let step = 1e-7 * params[j].abs().max(1.0);
            perturbed[j] = params[j] + step;
            problem.residuals(&perturbed, &mut trial);
            perturbed[j] = params[j];
            for i in 0..m {
                jacobian[i * n + j] = (trial[i] - residual[i]) / step;
            }
        }
        // Normal equations J^T J and J^T r.
        let mut normal = vec![0.0; n * n];
        let mut gradient = vec![0.0; n];
        for i in 0..m {
            let row = &jacobian[i * n..(i + 1) * n];
            for a in 0..n {
                gradient[a] += row[a] * residual[i];
                for b in a..n {
                    normal[a * n + b] += row[a] * row[b];
                }
            }
        }
        for a in 0..n {
            for b in 0..a {
                normal[a * n + b] = normal[b * n + a];
            }
        }
        let diagonal: Vec<f64> = (0..n).map(|a| normal[a * n + a]).collect();

        let mut accepted = false;
        for _ in 0..12 {
            let mut system = normal.clone();
            for a in 0..n {
                system[a * n + a] += lambda * diagonal[a].max(1e-12);
            }
            let rhs: Vec<f64> = gradient.iter().map(|value| -value).collect();
            let Some(delta) = solve_dense(&mut system, n, rhs) else {
                lambda *= 10.0;
                continue;
            };
            let mut candidate = params.to_vec();
            for a in 0..n {
                candidate[a] += delta[a];
            }
            problem.residuals(&candidate, &mut trial);
            let trial_cost = sum_squares(&trial);
            if trial_cost.is_finite() && trial_cost < cost {
                let decrease = cost - trial_cost;
                let step_norm = sum_squares(&delta).sqrt();
                params.copy_from_slice(&candidate);
                core::mem::swap(&mut residual, &mut trial);
                cost = trial_cost;
                lambda = (lambda / 3.0).max(1e-12);
                accepted = true;
                if decrease <= 1e-12 * cost.max(1e-30) || step_norm <= 1e-10 {
                    converged = true;
                }
                break;
            }
            lambda *= 4.0;
        }
        // A rejected step at every damping level means no descent direction
        // is left: the cost is at a minimum to working precision.
        if !accepted {
            converged = true;
            break;
        }
        if converged {
            break;
        }
    }

    if !cost.is_finite() {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    Ok(LmOutcome {
        iterations,
        converged,
    })
}

/// Solves the `n x n` system `a x = b` by Gaussian elimination with partial
/// pivoting. `a` is row-major and is overwritten.
fn solve_dense(a: &mut [f64], n: usize, mut b: Vec<f64>) -> Option<Vec<f64>> {
    for pivot in 0..n {
        let mut best = pivot;
        for row in pivot + 1..n {
            if a[row * n + pivot].abs() > a[best * n + pivot].abs() {
                best = row;
            }
        }
        if a[best * n + pivot].abs() < 1e-300 {
            return None;
        }
        if best != pivot {
            for col in 0..n {
                a.swap(pivot * n + col, best * n + col);
            }
            b.swap(pivot, best);
        }
        let div = a[pivot * n + pivot];
        for row in pivot + 1..n {
            let factor = a[row * n + pivot] / div;
            if factor == 0.0 {
                continue;
            }
            for col in pivot..n {
                a[row * n + col] -= factor * a[pivot * n + col];
            }
            b[row] -= factor * b[pivot];
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let mut sum = b[row];
        for col in row + 1..n {
            sum -= a[row * n + col] * x[col];
        }
        x[row] = sum / a[row * n + row];
    }
    x.iter().all(|value| value.is_finite()).then_some(x)
}

/// The eigenvector of the smallest eigenvalue of a symmetric matrix, by
/// cyclic Jacobi rotations.
pub(crate) fn smallest_eigenvector<const N: usize>(mut a: [[f64; N]; N]) -> [f64; N] {
    let mut v = [[0.0; N]; N];
    for (i, row) in v.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for _ in 0..64 {
        let mut off = 0.0;
        for p in 0..N {
            for q in p + 1..N {
                off += a[p][q] * a[p][q];
            }
        }
        if off < 1e-30 {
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
                for k in 0..N {
                    let akp = a[k][p];
                    let akq = a[k][q];
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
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
    let mut best = 0;
    for i in 1..N {
        if a[i][i] < a[best][best] {
            best = i;
        }
    }
    let mut out = [0.0; N];
    for (k, value) in out.iter_mut().enumerate() {
        *value = v[k][best];
    }
    out
}

/// Hartley-normalised DLT homography from `(object, image)` pairs.
/// Returns a row-major 3x3 matrix mapping object points to image pixels.
pub(crate) fn dlt_homography(pairs: &[([f64; 2], [f64; 2])]) -> Option<[[f64; 3]; 3]> {
    if pairs.len() < 4 {
        return None;
    }
    let (to, tp) = (
        normalizing(pairs.iter().map(|p| p.0)),
        normalizing(pairs.iter().map(|p| p.1)),
    );
    let mut normal = [[0.0; 9]; 9];
    for (object, image) in pairs {
        let (x, y) = apply_norm(to, *object);
        let (u, v) = apply_norm(tp, *image);
        let rows = [
            [-x, -y, -1.0, 0.0, 0.0, 0.0, u * x, u * y, u],
            [0.0, 0.0, 0.0, -x, -y, -1.0, v * x, v * y, v],
        ];
        for row in rows {
            for a in 0..9 {
                for b in 0..9 {
                    normal[a][b] += row[a] * row[b];
                }
            }
        }
    }
    let h = smallest_eigenvector(normal);
    let hn = [[h[0], h[1], h[2]], [h[3], h[4], h[5]], [h[6], h[7], h[8]]];
    // H = T_image^-1 * Hn * T_object.
    let inv_image = [
        [1.0 / tp.0, 0.0, tp.1],
        [0.0, 1.0 / tp.0, tp.2],
        [0.0, 0.0, 1.0],
    ];
    let t_obj = [
        [to.0, 0.0, -to.0 * to.1],
        [0.0, to.0, -to.0 * to.2],
        [0.0, 0.0, 1.0],
    ];
    let mut out = mat3_mul(mat3_mul(inv_image, hn), t_obj);
    let scale = out[2][2];
    if scale.abs() < 1e-300 {
        return None;
    }
    for row in out.iter_mut() {
        for value in row.iter_mut() {
            *value /= scale;
        }
    }
    out.iter()
        .flatten()
        .all(|value| value.is_finite())
        .then_some(out)
}

/// `(scale, centre_x, centre_y)` of Hartley's normalisation.
pub(crate) fn normalizing(points: impl Iterator<Item = [f64; 2]>) -> (f64, f64, f64) {
    let mut count = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    let collected: Vec<[f64; 2]> = points.collect();
    for p in &collected {
        cx += p[0];
        cy += p[1];
        count += 1.0;
    }
    cx /= count;
    cy /= count;
    let mut mean = 0.0;
    for p in &collected {
        mean += ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
    }
    mean /= count;
    let scale = if mean > 1e-12 {
        core::f64::consts::SQRT_2 / mean
    } else {
        1.0
    };
    (scale, cx, cy)
}

pub(crate) fn apply_norm(t: (f64, f64, f64), p: [f64; 2]) -> (f64, f64) {
    (t.0 * (p[0] - t.1), t.0 * (p[1] - t.2))
}

/// Zhang's intrinsics from the view homographies with zero skew. Returns
/// `[fx, fy, cx, cy]`.
fn zhang_intrinsics(homographies: &[[[f64; 3]; 3]]) -> Result<[f64; 4], CalibrationSolveError> {
    // The image of the absolute conic, with B12 = 0: b = [B11, B22, B13, B23, B33].
    let mut normal = [[0.0; 5]; 5];
    for h in homographies {
        let column = |k: usize| [h[0][k], h[1][k], h[2][k]];
        let (h1, h2) = (column(0), column(1));
        let v = |a: [f64; 3], b: [f64; 3]| -> [f64; 6] {
            [
                a[0] * b[0],
                a[0] * b[1] + a[1] * b[0],
                a[1] * b[1],
                a[2] * b[0] + a[0] * b[2],
                a[2] * b[1] + a[1] * b[2],
                a[2] * b[2],
            ]
        };
        let v12 = v(h1, h2);
        let v11 = v(h1, h1);
        let v22 = v(h2, h2);
        let diff: [f64; 6] = core::array::from_fn(|i| v11[i] - v22[i]);
        for row in [
            [v12[0], v12[2], v12[3], v12[4], v12[5]],
            [diff[0], diff[2], diff[3], diff[4], diff[5]],
        ] {
            for a in 0..5 {
                for b in 0..5 {
                    normal[a][b] += row[a] * row[b];
                }
            }
        }
    }
    let mut b = smallest_eigenvector(normal);
    if b[0] < 0.0 {
        for value in &mut b {
            *value = -*value;
        }
    }
    let (b11, b22, b13, b23, b33) = (b[0], b[1], b[2], b[3], b[4]);
    if b11 <= 0.0 || b22 <= 0.0 {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    let v0 = -b23 / b22;
    let lambda = b33 - (b13 * b13 + v0 * (-b11 * b23)) / b11;
    if lambda / b11 <= 0.0 || lambda / b22 <= 0.0 || !lambda.is_finite() {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    let fx = (lambda / b11).sqrt();
    let fy = (lambda / b22).sqrt();
    let cx = -b13 / b11;
    let cy = v0;
    if !(fx.is_finite() && fy.is_finite() && cx.is_finite() && cy.is_finite()) {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    Ok([fx, fy, cx, cy])
}

/// Extrinsics of one view from its homography and the intrinsics, with a
/// Gram-Schmidt rotation.
pub(crate) fn initial_pose(
    h: &[[f64; 3]; 3],
    k: &[f64; 4],
) -> Result<ViewPose, CalibrationSolveError> {
    let kinv = [
        [1.0 / k[0], 0.0, -k[2] / k[0]],
        [0.0, 1.0 / k[1], -k[3] / k[1]],
        [0.0, 0.0, 1.0],
    ];
    let apply = |column: usize| -> [f64; 3] {
        let v = [h[0][column], h[1][column], h[2][column]];
        [
            kinv[0][0] * v[0] + kinv[0][1] * v[1] + kinv[0][2] * v[2],
            kinv[1][0] * v[0] + kinv[1][1] * v[1] + kinv[1][2] * v[2],
            kinv[2][0] * v[0] + kinv[2][1] * v[1] + kinv[2][2] * v[2],
        ]
    };
    let g1 = apply(0);
    let g2 = apply(1);
    let g3 = apply(2);
    let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let lambda = 2.0 / (norm(g1) + norm(g2));
    if !lambda.is_finite() || lambda <= 0.0 {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    let mut r1 = [g1[0] * lambda, g1[1] * lambda, g1[2] * lambda];
    let mut r2 = [g2[0] * lambda, g2[1] * lambda, g2[2] * lambda];
    let mut t = [g3[0] * lambda, g3[1] * lambda, g3[2] * lambda];
    if t[2] < 0.0 {
        for value in r1.iter_mut().chain(r2.iter_mut()).chain(t.iter_mut()) {
            *value = -*value;
        }
    }
    let n1 = norm(r1);
    let u1 = [r1[0] / n1, r1[1] / n1, r1[2] / n1];
    let dot = u1[0] * r2[0] + u1[1] * r2[1] + u1[2] * r2[2];
    let mut u2 = [
        r2[0] - dot * u1[0],
        r2[1] - dot * u1[1],
        r2[2] - dot * u1[2],
    ];
    let n2 = norm(u2);
    if n2 < 1e-12 {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    for value in &mut u2 {
        *value /= n2;
    }
    let u3 = [
        u1[1] * u2[2] - u1[2] * u2[1],
        u1[2] * u2[0] - u1[0] * u2[2],
        u1[0] * u2[1] - u1[1] * u2[0],
    ];
    let rotation = RotationMatrix3 {
        m: [
            [u1[0], u2[0], u3[0]],
            [u1[1], u2[1], u3[1]],
            [u1[2], u2[2], u3[2]],
        ],
    };
    let rvec = matrix_to_rodrigues(rotation);
    Ok(ViewPose {
        rotation: rvec,
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    })
}
