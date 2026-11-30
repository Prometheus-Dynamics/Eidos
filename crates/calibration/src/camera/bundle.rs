//! Camera calibration from planar target views with lens distortion.
//!
//! [`calibrate_camera`] runs Zhang's closed-form initialisation (one
//! homography per view, zero skew) and then a Levenberg-Marquardt bundle
//! adjustment of the intrinsics, the lens coefficients and every view's pose
//! under the pinhole (Brown-Conrady) or the equidistant fisheye model. Each
//! view's residuals depend on the intrinsics and its own pose only, so the
//! poses are eliminated view by view and the cost grows linearly with the
//! views.
//!
//! The object points are planar (`z = 0`); each [`crate::CalibrationView`]
//! gives its object `(x, y)` in the target's metres and the observed pixels.

use crate::camera::with_lens_distortion;
use crate::types::{IntrinsicsSigma, mat3_mul};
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
    /// Largest magnitude a lens coefficient may take: a step that would cross
    /// it is shortened to the bound. Unbounded (infinite) by default; the
    /// mapper's self-calibration bounds it, since a pinhole model with
    /// polynomial distortion otherwise bends to fit a fisheye over the region
    /// the views cover (`k3` in the hundreds).
    pub distortion_bound: f64,
    /// A prior on the camera (see [`CameraPrior`]): the fit starts from its
    /// intrinsics and lens coefficients and is pulled toward them by Gaussian
    /// residuals. `None` (the default) starts from Zhang's closed form and
    /// has no prior. A prior whose lens model is not `lens_model` is not used.
    pub prior: Option<CameraPrior>,
}

impl Default for CameraCalibrationConfig {
    fn default() -> Self {
        Self {
            lens_model: LensModel::Pinhole,
            max_iterations: 100,
            min_views: 3,
            min_points_per_view: 4,
            distortion_bound: f64::INFINITY,
            prior: None,
        }
    }
}

/// Corner noise, pixels, that a prior's residuals are weighed against: a
/// prior residual is `PRIOR_NOISE_PX * (parameter - prior) / sigma`, so the
/// prior is a Gaussian on the parameters on the same scale as the corner
/// residuals (the detector's typical corner noise).
const PRIOR_NOISE_PX: f64 = 0.35;

/// A camera taken as the starting point of a fit, with its uncertainty: a
/// camera of the same make and lens, not necessarily this unit. The fit
/// starts from it and each of fx, fy, cx, cy and the lens coefficients gets a
/// Gaussian residual toward it, so the views decide what the data pins down
/// and the prior holds what they do not. The covariance includes the prior.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPrior {
    /// The prior's intrinsics and lens coefficients (its lens model is the
    /// fit's), at the image size the prior is for (see [`Self::resized`]).
    pub calibration: CameraCalibration,
    /// 1-sigma of fx and fy, relative to the prior's focal length.
    pub focal_sigma: f64,
    /// 1-sigma of cx and cy, pixels.
    pub principal_sigma: [f64; 2],
    /// 1-sigma of each lens coefficient (absolute).
    pub distortion_sigma: f64,
}

impl CameraPrior {
    /// Whether the prior's values are finite and its sigmas positive.
    pub fn is_valid(&self) -> bool {
        let k = self.calibration.intrinsics;
        let d = self.calibration.distortion;
        let finite = [
            k.fx,
            k.fy,
            k.cx,
            k.cy,
            d.k1,
            d.k2,
            d.k3,
            d.k4,
            d.p1,
            d.p2,
            self.focal_sigma,
            self.principal_sigma[0],
            self.principal_sigma[1],
            self.distortion_sigma,
        ]
        .iter()
        .all(|v| v.is_finite());
        finite
            && k.fx > 0.0
            && k.fy > 0.0
            && self.focal_sigma > 0.0
            && self.principal_sigma.iter().all(|&s| s > 0.0)
            && self.distortion_sigma > 0.0
    }

    /// The prior for an image of `to` (width, height) pixels, when it was
    /// taken at an image of `from`: fx and cx scale with the width, fy and cy
    /// with the height, and so do the principal-point sigmas. The lens
    /// coefficients are normalised and do not change. A prior of the same
    /// size is unchanged.
    pub fn resized(self, from: (f64, f64), to: (f64, f64)) -> Self {
        let (sx, sy) = (to.0 / from.0, to.1 / from.1);
        let mut prior = self;
        let k = &mut prior.calibration.intrinsics;
        k.fx *= sx;
        k.cx *= sx;
        k.fy *= sy;
        k.cy *= sy;
        prior.principal_sigma = [self.principal_sigma[0] * sx, self.principal_sigma[1] * sy];
        prior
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
    /// The covariance of the intrinsics and lens coefficients at the solution,
    /// `sigma^2` times the inverse of their Schur-complemented normal matrix
    /// (the poses are marginalised view by view), `4 + n` square row-major, in
    /// the order `fx`, `fy`, `cx`, `cy`, then the distortion coefficients as
    /// [`crate::distortion_order`] gives them for the lens: pinhole `k1`, `k2`, `p1`,
    /// `p2`, `k3`; fisheye `k1` to `k4`. `sigma^2` is the residual sum of
    /// squares over the degrees of freedom. With a prior, the prior's precision
    /// is added to the normal matrix (see [`CameraPrior`]). Empty when it could
    /// not be formed.
    pub covariance: Vec<f64>,
}

impl CameraCalibrationFit {
    /// The fit's uncertainty as [`IntrinsicsSigma`], for
    /// for the pose covariances (`None` when there is no covariance).
    pub fn intrinsics_sigma(&self) -> Option<IntrinsicsSigma> {
        let n = (self.covariance.len() as f64).sqrt().round() as usize;
        if n < 4 || n * n != self.covariance.len() {
            return None;
        }
        let sigma = |i: usize| self.covariance[i * n + i].max(0.0).sqrt();
        let distortion: Vec<f64> = (4..n).map(sigma).collect();
        IntrinsicsSigma::from_fit(
            self.calibration.lens_model,
            sigma(0),
            sigma(1),
            sigma(2),
            sigma(3),
            &distortion,
            Some(&self.covariance),
        )
    }
}

/// Calibrates intrinsics, lens coefficients and per-view poses from planar
/// target views (see the module docs).
pub fn calibrate_camera(
    views: &[CalibrationView],
    config: CameraCalibrationConfig,
) -> Result<CameraCalibrationFit, CalibrationSolveError> {
    calibrate_camera_from(views, config, None)
}

/// [`calibrate_camera`] started from `start` (its intrinsics and lens
/// coefficients, which are used when they are of `config.lens_model`) instead
/// of Zhang's closed form and zero distortion. A prior in `config` takes
/// precedence over `start`.
pub fn calibrate_camera_from(
    views: &[CalibrationView],
    config: CameraCalibrationConfig,
    start: Option<&CameraCalibration>,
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
    let prior = match config.prior {
        Some(prior) if prior.calibration.lens_model != config.lens_model => None,
        Some(prior) if !prior.is_valid() => return Err(CalibrationSolveError::InvalidPrior),
        other => other,
    };

    let homographies = view_homographies(views)?;
    let start = start.filter(|s| s.lens_model == config.lens_model);

    let nd = match config.lens_model {
        LensModel::Pinhole => 5,
        LensModel::Fisheye => 4,
    };
    // A prior starts the fit (its intrinsics and lens coefficients); without
    // one, Zhang's closed form and zero distortion.
    let (intrinsics, distortion) = match prior {
        Some(prior) => {
            let k = prior.calibration.intrinsics;
            (
                [k.fx, k.fy, k.cx, k.cy],
                distortion_values(&prior.calibration.distortion, config.lens_model),
            )
        }
        None => match start {
            Some(start) => {
                let k = start.intrinsics;
                (
                    [k.fx, k.fy, k.cx, k.cy],
                    distortion_values(&start.distortion, config.lens_model),
                )
            }
            None => (
                zhang_intrinsics(&homographies)?,
                core::iter::repeat_n(0.0, nd).collect(),
            ),
        },
    };
    let mut poses = Vec::with_capacity(views.len());
    match prior {
        // Each view's pose under the prior's camera: the closed-form pose
        // of a homography is too rough to start the fit from.
        Some(prior) => {
            let camera = CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: intrinsics[0],
                    fy: intrinsics[1],
                    cx: intrinsics[2],
                    cy: intrinsics[3],
                    skew: 0.0,
                },
                distortion: prior.calibration.distortion,
                undistort_iters: 5,
                lens_model: config.lens_model,
            };
            for (view, h) in views.iter().zip(&homographies) {
                let pose = match fit_view_pose(view, &camera) {
                    Some((pose, _)) => pose,
                    None => initial_pose(h, &intrinsics)?,
                };
                poses.push(pose);
            }
        }
        None => {
            for h in &homographies {
                poses.push(initial_pose(h, &intrinsics)?);
            }
        }
    }

    let mut params = Vec::with_capacity(4 + nd + 6 * views.len());
    params.extend_from_slice(&[intrinsics[0], intrinsics[1], intrinsics[2], intrinsics[3]]);
    params.extend(distortion);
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
        bound: config.distortion_bound,
        prior: prior.map(|prior| PriorTerms::new(&prior, config.lens_model)),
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
    let covariance = intrinsic_covariance(&problem, &params, views.len(), nd).unwrap_or_default();

    Ok(CameraCalibrationFit {
        calibration,
        poses: fitted_poses,
        view_rms,
        rms,
        iterations: outcome.iterations,
        converged: outcome.converged,
        covariance,
    })
}

/// The homography of each view's points (object plane to image).
fn view_homographies(
    views: &[CalibrationView],
) -> Result<Vec<[[f64; 3]; 3]>, CalibrationSolveError> {
    let mut homographies = Vec::with_capacity(views.len());
    for view in views {
        let pairs: Vec<([f64; 2], [f64; 2])> = view
            .points
            .iter()
            .map(|pair| ([pair.object.x, pair.object.y], [pair.image.x, pair.image.y]))
            .collect();
        homographies.push(dlt_homography(&pairs).ok_or(CalibrationSolveError::DegenerateGeometry)?);
    }
    Ok(homographies)
}

/// The pose of one view under a fixed camera, from its own homography and
/// refined by Levenberg-Marquardt, with its RMS reprojection error in pixels.
/// Scores a view the camera was not fitted to (the held-out views of a model
/// choice). `None` when the view is degenerate.
pub fn fit_view_pose(
    view: &CalibrationView,
    calibration: &CameraCalibration,
) -> Option<(ViewPose, f64)> {
    if view.len() < 4 {
        return None;
    }
    let pairs: Vec<([f64; 2], [f64; 2])> = view
        .points
        .iter()
        .map(|pair| ([pair.object.x, pair.object.y], [pair.image.x, pair.image.y]))
        .collect();
    let h = dlt_homography(&pairs)?;
    let k = calibration.intrinsics;
    let start = initial_pose(&h, &[k.fx, k.fy, k.cx, k.cy]).ok()?;
    let mut params = vec![
        start.rotation.x,
        start.rotation.y,
        start.rotation.z,
        start.translation.x,
        start.translation.y,
        start.translation.z,
    ];
    let problem = PoseProblem {
        view,
        calibration: *calibration,
    };
    levenberg_marquardt(&problem, &mut params, 100).ok()?;
    let pose = ViewPose {
        rotation: RodriguesVector {
            x: params[0],
            y: params[1],
            z: params[2],
        },
        translation: Translation3 {
            x: params[3],
            y: params[4],
            z: params[5],
        },
    };
    let total: f64 = view
        .points
        .iter()
        .map(|pair| point_error(pair, &pose, calibration))
        .sum();
    Some((pose, (total / view.len() as f64).sqrt()))
}

/// One view's pose as the unknowns, with the camera fixed.
struct PoseProblem<'a> {
    view: &'a CalibrationView,
    calibration: CameraCalibration,
}

impl LeastSquaresProblem for PoseProblem<'_> {
    fn residual_count(&self) -> usize {
        2 * self.view.len()
    }

    fn residuals(&self, params: &[f64], out: &mut Vec<f64>) {
        out.clear();
        let rotation = rodrigues_to_matrix(RodriguesVector {
            x: params[0],
            y: params[1],
            z: params[2],
        })
        .m;
        let t = [params[3], params[4], params[5]];
        let k = self.calibration.intrinsics;
        with_lens_distortion!(self.calibration.lens_model, |distort| {
            for pair in &self.view.points {
                let (x, y) = (pair.object.x, pair.object.y);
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
                let distorted = distort(normalized, self.calibration.distortion);
                out.push(k.fx * distorted.x + k.cx - pair.image.x);
                out.push(k.fy * distorted.y + k.cy - pair.image.y);
            }
        });
    }
}

/// The covariance of the intrinsics and lens coefficients at `params`
/// (see [`CameraCalibrationFit::covariance`]). Each view's poses are
/// eliminated by their own Schur complement: a view's residuals depend on
/// the shared parameters and its own six alone, so the marginal normal matrix
/// is `A - sum_v B_v D_v^-1 B_v^T` over the shared block `A`, the view's
/// coupling `B_v` and its pose block `D_v`. Forward differences, as the
/// solver's Jacobian. `None` when a matrix is singular.
fn intrinsic_covariance(
    problem: &BundleProblem<'_>,
    params: &[f64],
    views: usize,
    nd: usize,
) -> Option<Vec<f64>> {
    let nk = 4 + nd;
    let mut normal = vec![0.0; nk * nk];
    let mut ssr = 0.0;
    let mut block = Vec::new();
    let mut plus = Vec::new();
    let mut perturbed = params.to_vec();
    let mut residual_count = 0;
    for v in 0..views {
        problem.block_residuals(params, v, &mut block);
        residual_count += block.len();
        ssr += sum_squares(&block);
        let rows = block.len();
        let mut jk = vec![0.0; rows * nk];
        let mut jp = vec![0.0; rows * 6];
        for j in 0..nk + 6 {
            let index = if j < nk { j } else { nk + 6 * v + (j - nk) };
            let step = 1e-7 * params[index].abs().max(1.0);
            perturbed[index] = params[index] + step;
            problem.block_residuals(&perturbed, v, &mut plus);
            perturbed[index] = params[index];
            for i in 0..rows {
                let d = (plus[i] - block[i]) / step;
                if j < nk {
                    jk[i * nk + j] = d;
                } else {
                    jp[i * 6 + (j - nk)] = d;
                }
            }
        }
        for a in 0..nk {
            for b in 0..nk {
                normal[a * nk + b] += (0..rows)
                    .map(|i| jk[i * nk + a] * jk[i * nk + b])
                    .sum::<f64>();
            }
        }
        // D = Jp^T Jp (6 x 6), B = Jk^T Jp (nk x 6).
        let mut d = vec![0.0; 36];
        for a in 0..6 {
            for b in 0..6 {
                d[a * 6 + b] = (0..rows).map(|i| jp[i * 6 + a] * jp[i * 6 + b]).sum();
            }
        }
        let mut b_matrix = vec![0.0; nk * 6];
        for a in 0..nk {
            for c in 0..6 {
                b_matrix[a * 6 + c] = (0..rows).map(|i| jk[i * nk + a] * jp[i * 6 + c]).sum();
            }
        }
        // The columns of D^-1.
        let mut d_inverse = vec![0.0; 36];
        for c in 0..6 {
            let mut unit = vec![0.0; 6];
            unit[c] = 1.0;
            let column = solve_dense(&mut d.clone(), 6, unit)?;
            for r in 0..6 {
                d_inverse[r * 6 + c] = column[r];
            }
        }
        // normal -= B D^-1 B^T.
        for a in 0..nk {
            for b in 0..nk {
                let mut contribution = 0.0;
                for c in 0..6 {
                    for e in 0..6 {
                        contribution +=
                            b_matrix[a * 6 + c] * d_inverse[c * 6 + e] * b_matrix[b * 6 + e];
                    }
                }
                normal[a * nk + b] -= contribution;
            }
        }
    }
    let dof = residual_count.saturating_sub(params.len()).max(1) as f64;
    let sigma2 = ssr / dof;
    // The prior is a Gaussian of the same variance: its precision adds to
    // the data's, sigma^2 / sigma_prior^2 on each shared parameter.
    if let Some(prior) = &problem.prior {
        for i in 0..nk {
            normal[i * nk + i] += sigma2 / (prior.sigma[i] * prior.sigma[i]);
        }
    }
    let mut covariance = vec![0.0; nk * nk];
    for c in 0..nk {
        let mut unit = vec![0.0; nk];
        unit[c] = 1.0;
        let column = solve_dense(&mut normal.clone(), nk, unit)?;
        for r in 0..nk {
            covariance[r * nk + c] = sigma2 * column[r];
        }
    }
    Some(covariance)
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
    bound: f64,
    prior: Option<PriorTerms>,
}

/// A [`CameraPrior`] as the fit's terms: the shared parameters `fx`, `fy`,
/// `cx`, `cy` and the lens coefficients, each with its prior mean and sigma.
struct PriorTerms {
    mean: Vec<f64>,
    sigma: Vec<f64>,
}

impl PriorTerms {
    fn new(prior: &CameraPrior, lens: LensModel) -> Self {
        let k = prior.calibration.intrinsics;
        let mut mean = vec![k.fx, k.fy, k.cx, k.cy];
        mean.extend(distortion_values(&prior.calibration.distortion, lens));
        let mut sigma = vec![
            prior.focal_sigma * k.fx,
            prior.focal_sigma * k.fy,
            prior.principal_sigma[0],
            prior.principal_sigma[1],
        ];
        sigma.extend(core::iter::repeat_n(prior.distortion_sigma, mean.len() - 4));
        Self { mean, sigma }
    }
}

/// The lens coefficients in the fit's order (see [`distortion_from`]).
fn distortion_values(d: &DistortionCoefficients, lens_model: LensModel) -> Vec<f64> {
    match lens_model {
        LensModel::Pinhole => vec![d.k1, d.k2, d.p1, d.p2, d.k3],
        LensModel::Fisheye => vec![d.k1, d.k2, d.k3, d.k4],
    }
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

    /// The problem's block structure, when it has one (see
    /// [`BlockLayout`]).
    fn layout(&self) -> Option<BlockLayout> {
        None
    }

    /// The largest fraction of `delta` (at most 1) that keeps `params +
    /// fraction * delta` feasible; 1 by default.
    fn max_step(&self, _params: &[f64], _delta: &[f64]) -> f64 {
        1.0
    }

    /// The residuals of block `block` alone: exactly its range of
    /// [`Self::residuals`] (the same arithmetic).
    fn block_residuals(&self, params: &[f64], block: usize, out: &mut Vec<f64>) {
        let layout = self.layout().expect("a block layout");
        let mut all = Vec::new();
        self.residuals(params, &mut all);
        out.clear();
        out.extend_from_slice(&all[layout.range(block)]);
    }
}

/// Residual groups that each depend on the shared parameters and on one
/// block of six consecutive parameters (a view's pose) alone: block `b` is
/// parameters `first + 6 b ..first + 6 b + 6` and residuals
/// `ends[b - 1]..ends[b]` (from 0 for the first); every other parameter is
/// shared.
pub(crate) struct BlockLayout {
    pub(crate) first: usize,
    pub(crate) ends: Vec<usize>,
}

impl BlockLayout {
    fn range(&self, block: usize) -> core::ops::Range<usize> {
        let start = if block == 0 { 0 } else { self.ends[block - 1] };
        start..self.ends[block]
    }

    fn blocks(&self) -> usize {
        self.ends.len()
    }

    /// The block of parameter `j`, if it is in one.
    fn block_of(&self, j: usize) -> Option<usize> {
        (j >= self.first && j < self.first + 6 * self.blocks()).then(|| (j - self.first) / 6)
    }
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
        let views: usize = self.views.iter().map(|view| 2 * view.len()).sum();
        views + self.prior.as_ref().map_or(0, |prior| prior.mean.len())
    }

    /// The views' residuals, then the prior's (they depend on the shared
    /// parameters alone, so the block layout does not include them).
    fn residuals(&self, params: &[f64], out: &mut Vec<f64>) {
        out.clear();
        let calibration = self.calibration(params);
        for index in 0..self.views.len() {
            self.view_residuals(params, &calibration, index, out);
        }
        if let Some(prior) = &self.prior {
            for (i, (&mean, &sigma)) in prior.mean.iter().zip(&prior.sigma).enumerate() {
                out.push(PRIOR_NOISE_PX * (params[i] - mean) / sigma);
            }
        }
    }

    fn max_step(&self, params: &[f64], delta: &[f64]) -> f64 {
        let mut fraction: f64 = 1.0;
        for j in 4..4 + self.nd {
            let (p, d) = (params[j], delta[j]);
            let limit = if d > 0.0 && p + d > self.bound {
                (self.bound - p) / d
            } else if d < 0.0 && p + d < -self.bound {
                (-self.bound - p) / d
            } else {
                continue;
            };
            fraction = fraction.min(limit.max(0.0));
        }
        fraction
    }

    fn layout(&self) -> Option<BlockLayout> {
        let mut end = 0;
        Some(BlockLayout {
            first: 4 + self.nd,
            ends: self
                .views
                .iter()
                .map(|view| {
                    end += 2 * view.len();
                    end
                })
                .collect(),
        })
    }

    fn block_residuals(&self, params: &[f64], block: usize, out: &mut Vec<f64>) {
        out.clear();
        let calibration = self.calibration(params);
        self.view_residuals(params, &calibration, block, out);
    }
}

impl BundleProblem<'_> {
    /// The residuals of view `index`, appended to `out`.
    fn view_residuals(
        &self,
        params: &[f64],
        calibration: &CameraCalibration,
        index: usize,
        out: &mut Vec<f64>,
    ) {
        {
            let view = &self.views[index];
            let base = 4 + self.nd + 6 * index;
            let rotation = rodrigues_to_matrix(RodriguesVector {
                x: params[base],
                y: params[base + 1],
                z: params[base + 2],
            })
            .m;
            let t = [params[base + 3], params[base + 4], params[base + 5]];
            with_lens_distortion!(calibration.lens_model, |distort| {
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
                    let distorted = distort(normalized, calibration.distortion);
                    let k = calibration.intrinsics;
                    out.push(k.fx * distorted.x + k.cx - pair.image.x);
                    out.push(k.fy * distorted.y + k.cy - pair.image.y);
                }
            });
        }
    }
}

fn sum_squares(values: &[f64]) -> f64 {
    values.iter().map(|value| value * value).sum()
}

#[cfg(test)]
std::thread_local! {
    /// Makes this thread's [`levenberg_marquardt`] take the dense path even
    /// for a block-structured problem: the reference the block path is
    /// tested against.
    pub(crate) static DENSE_REFERENCE: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Levenberg-Marquardt with a forward-difference Jacobian: through
/// [`levenberg_marquardt_blocks`] when the problem has a block layout, else
/// densely.
pub(crate) fn levenberg_marquardt(
    problem: &impl LeastSquaresProblem,
    params: &mut [f64],
    max_iterations: u32,
) -> Result<LmOutcome, CalibrationSolveError> {
    #[cfg(test)]
    if DENSE_REFERENCE.with(|dense| dense.get()) {
        return levenberg_marquardt_dense(problem, params, max_iterations);
    }
    match problem.layout() {
        Some(layout) => levenberg_marquardt_blocks(problem, &layout, params, max_iterations),
        None => levenberg_marquardt_dense(problem, params, max_iterations),
    }
}

/// The dense iteration: the full Jacobian, the normal equations and
/// Gaussian elimination over every parameter.
fn levenberg_marquardt_dense(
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
            let fraction = problem.max_step(params, &delta);
            let mut candidate = params.to_vec();
            for a in 0..n {
                candidate[a] += fraction * delta[a];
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

/// [`levenberg_marquardt_dense`] for a block-structured problem: the same
/// Jacobian and normal equations, entry for entry, computed from the blocks
/// (a block parameter moves only its block's residuals, so the other entries
/// are exact zeros the dense sums skip over), and each step solved by
/// eliminating the 6x6 blocks onto the shared parameters (Schur complement,
/// Cholesky). The steps agree with the dense elimination's to rounding; the
/// cost is linear in the blocks instead of cubic.
fn levenberg_marquardt_blocks(
    problem: &impl LeastSquaresProblem,
    layout: &BlockLayout,
    params: &mut [f64],
    max_iterations: u32,
) -> Result<LmOutcome, CalibrationSolveError> {
    let n = params.len();
    let m = problem.residual_count();
    let blocks = layout.blocks();
    let globals: Vec<usize> = (0..n).filter(|&j| layout.block_of(j).is_none()).collect();
    let g = globals.len();
    let mut residual = Vec::with_capacity(m);
    let mut trial = Vec::with_capacity(m);
    problem.residuals(params, &mut residual);
    // The zero entries are exact only for finite residuals.
    if !residual.iter().all(|value| value.is_finite()) {
        return levenberg_marquardt_dense(problem, params, max_iterations);
    }
    let mut cost = sum_squares(&residual);
    let mut lambda = 1e-3;
    let mut converged = false;
    let mut iterations = 0;

    // Jacobian columns of the shared parameters (m x g) and of each row's
    // block (m x 6), row-major.
    let mut jg = vec![0.0; m * g];
    let mut jb = vec![0.0; m * 6];
    let mut part = Vec::new();
    // Normal equations: shared g x g, per block 6x6 and 6 x g, gradients.
    let mut hgg = vec![0.0; g * g];
    let mut hbb = vec![[0.0; 36]; blocks];
    let mut hbg = vec![0.0; blocks * 6 * g];
    let mut grad_g = vec![0.0; g];
    let mut grad_b = vec![[0.0; 6]; blocks];
    // Solve scratch.
    let mut s = vec![0.0; g * g];
    let mut rhs_g = vec![0.0; g];
    let mut y = vec![0.0; blocks * 6 * g];
    let mut z = vec![[0.0; 6]; blocks];
    let mut delta = vec![0.0; n];
    let mut candidate = vec![0.0; n];

    while iterations < max_iterations {
        iterations += 1;
        // Forward-difference Jacobian, one parameter at a time.
        let mut perturbed = params.to_vec();
        let mut gi = 0;
        for j in 0..n {
            let step = 1e-7 * params[j].abs().max(1.0);
            perturbed[j] = params[j] + step;
            match layout.block_of(j) {
                None => {
                    problem.residuals(&perturbed, &mut trial);
                    for i in 0..m {
                        jg[i * g + gi] = (trial[i] - residual[i]) / step;
                    }
                    gi += 1;
                }
                Some(b) => {
                    problem.block_residuals(&perturbed, b, &mut part);
                    let k = j - layout.first - 6 * b;
                    for (r, i) in layout.range(b).enumerate() {
                        jb[i * 6 + k] = (part[r] - residual[i]) / step;
                    }
                }
            }
            perturbed[j] = params[j];
        }
        // Normal equations J^T J and J^T r, each entry summed over the rows
        // in order as the dense loop does.
        hgg.fill(0.0);
        grad_g.fill(0.0);
        for i in 0..m {
            let row = &jg[i * g..(i + 1) * g];
            for a in 0..g {
                grad_g[a] += row[a] * residual[i];
                for b in a..g {
                    hgg[a * g + b] += row[a] * row[b];
                }
            }
        }
        for a in 0..g {
            for b in 0..a {
                hgg[a * g + b] = hgg[b * g + a];
            }
        }
        for b in 0..blocks {
            let (h, c, grad) = (
                &mut hbb[b],
                &mut hbg[b * 6 * g..(b + 1) * 6 * g],
                &mut grad_b[b],
            );
            *h = [0.0; 36];
            c.fill(0.0);
            *grad = [0.0; 6];
            for i in layout.range(b) {
                let row = &jb[i * 6..i * 6 + 6];
                let shared = &jg[i * g..(i + 1) * g];
                for k in 0..6 {
                    grad[k] += row[k] * residual[i];
                    for l in k..6 {
                        h[k * 6 + l] += row[k] * row[l];
                    }
                    for a in 0..g {
                        c[k * g + a] += row[k] * shared[a];
                    }
                }
            }
            for k in 0..6 {
                for l in 0..k {
                    h[k * 6 + l] = h[l * 6 + k];
                }
            }
        }

        let mut accepted = false;
        for _ in 0..12 {
            if !solve_blocks(
                &hgg, &hbb, &hbg, &grad_g, &grad_b, lambda, &mut s, &mut rhs_g, &mut y, &mut z,
            ) {
                lambda *= 10.0;
                continue;
            }
            // The step in parameter order.
            for (a, &j) in globals.iter().enumerate() {
                delta[j] = rhs_g[a];
            }
            let mut finite = true;
            for b in 0..blocks {
                let yb = &y[b * 6 * g..(b + 1) * 6 * g];
                for k in 0..6 {
                    let mut value = z[b][k];
                    for a in 0..g {
                        value -= yb[k * g + a] * rhs_g[a];
                    }
                    finite &= value.is_finite();
                    delta[layout.first + 6 * b + k] = value;
                }
            }
            if !finite || !rhs_g.iter().all(|value| value.is_finite()) {
                lambda *= 10.0;
                continue;
            }
            let fraction = problem.max_step(params, &delta);
            for a in 0..n {
                candidate[a] = params[a] + fraction * delta[a];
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

/// One damped step of [`levenberg_marquardt_blocks`]: `(H + lambda
/// max(diag H, 1e-12)) delta = -g` with the blocks eliminated. Leaves the
/// shared step in `rhs_g`, and per block `z = D^-1 (-g_b)` and `y = D^-1
/// H_bg` (its step is `z - y delta_g`). `false` when a factorization fails.
#[allow(clippy::too_many_arguments)]
fn solve_blocks(
    hgg: &[f64],
    hbb: &[[f64; 36]],
    hbg: &[f64],
    grad_g: &[f64],
    grad_b: &[[f64; 6]],
    lambda: f64,
    s: &mut [f64],
    rhs_g: &mut [f64],
    y: &mut [f64],
    z: &mut [[f64; 6]],
) -> bool {
    let g = grad_g.len();
    s.copy_from_slice(hgg);
    for a in 0..g {
        s[a * g + a] += lambda * hgg[a * g + a].max(1e-12);
        rhs_g[a] = -grad_g[a];
    }
    for (b, h) in hbb.iter().enumerate() {
        let mut d = *h;
        for k in 0..6 {
            d[k * 7] += lambda * h[k * 7].max(1e-12);
        }
        if !cholesky_6(&mut d) {
            return false;
        }
        let c = &hbg[b * 6 * g..(b + 1) * 6 * g];
        let yb = &mut y[b * 6 * g..(b + 1) * 6 * g];
        for a in 0..g {
            let mut column = [0.0; 6];
            for k in 0..6 {
                column[k] = c[k * g + a];
            }
            substitute_6(&d, &mut column);
            for k in 0..6 {
                yb[k * g + a] = column[k];
            }
        }
        let mut zb = [0.0; 6];
        for k in 0..6 {
            zb[k] = -grad_b[b][k];
        }
        substitute_6(&d, &mut zb);
        z[b] = zb;
        for a in 0..g {
            let mut sum = 0.0;
            for k in 0..6 {
                sum += c[k * g + a] * zb[k];
            }
            rhs_g[a] -= sum;
            for e in 0..g {
                let mut sum = 0.0;
                for k in 0..6 {
                    sum += c[k * g + a] * yb[k * g + e];
                }
                s[a * g + e] -= sum;
            }
        }
    }
    cholesky_dense(s, g) && substitute_dense(s, g, rhs_g)
}

/// Cholesky factor of a symmetric positive definite 6x6 (row-major) in its
/// lower triangle; `false` when it is not positive definite.
fn cholesky_6(a: &mut [f64; 36]) -> bool {
    cholesky_dense(a, 6)
}

/// Solves `L L^T x = b` in place with [`cholesky_6`]'s factor.
fn substitute_6(l: &[f64; 36], b: &mut [f64; 6]) {
    substitute_dense(l, 6, b);
}

/// Cholesky factor of a symmetric positive definite `n x n` row-major `a` in
/// its lower triangle; `false` when it is not positive definite.
fn cholesky_dense(a: &mut [f64], n: usize) -> bool {
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i * n + j];
            for k in 0..j {
                sum -= a[i * n + k] * a[j * n + k];
            }
            if i == j {
                if sum.is_nan() || sum <= 0.0 || !sum.is_finite() {
                    return false;
                }
                a[i * n + i] = sum.sqrt();
            } else {
                a[i * n + j] = sum / a[j * n + j];
            }
        }
    }
    true
}

/// Solves `L L^T x = b` in place with [`cholesky_dense`]'s factor; `false`
/// when the solution is not finite.
fn substitute_dense(l: &[f64], n: usize, b: &mut [f64]) -> bool {
    for i in 0..n {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i * n + k] * b[k];
        }
        b[i] = sum / l[i * n + i];
    }
    for i in (0..n).rev() {
        let mut sum = b[i];
        for k in i + 1..n {
            sum -= l[k * n + i] * b[k];
        }
        b[i] = sum / l[i * n + i];
    }
    b.iter().all(|value| value.is_finite())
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
pub(crate) fn normalizing(points: impl Iterator<Item = [f64; 2]> + Clone) -> (f64, f64, f64) {
    let mut count = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for p in points.clone() {
        cx += p[0];
        cy += p[1];
        count += 1.0;
    }
    cx /= count;
    cy /= count;
    let mut mean = 0.0;
    for p in points {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `PoseProblem` and `BundleProblem` residuals match the lens model once
    /// per call (ISOLATED-RISES-FIX); they equal the per-point `distort_norm`
    /// code they replace bit for bit, pinhole and fisheye.
    #[test]
    fn hoisted_bundle_residuals_equal_the_per_point_code_bit_for_bit() {
        // The per-point code both residual loops ran before the hoist.
        fn old_view(
            view: &CalibrationView,
            calibration: &CameraCalibration,
            rotation: [[f64; 3]; 3],
            t: [f64; 3],
            out: &mut Vec<f64>,
        ) {
            let k = calibration.intrinsics;
            for pair in &view.points {
                let (x, y) = (pair.object.x, pair.object.y);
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
                out.push(k.fx * distorted.x + k.cx - pair.image.x);
                out.push(k.fy * distorted.y + k.cy - pair.image.y);
            }
        }
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let mut points = Vec::new();
        for r in 0..6 {
            for c in 0..8 {
                points.push(crate::CalibrationPointPair {
                    object: crate::Point2 {
                        x: f64::from(c) * 0.03,
                        y: f64::from(r) * 0.03,
                    },
                    image: crate::Point2 {
                        x: 100.0 + 37.0 * f64::from(c),
                        y: 80.0 + 41.0 * f64::from(r),
                    },
                });
            }
        }
        let views = [
            CalibrationView::new(points.clone()),
            CalibrationView::new(points[..30].to_vec()),
        ];
        let poses = [
            [0.1, -0.2, 0.05, -0.1, -0.08, 0.6],
            // Turned so some points fall behind the camera (the 1e4 rows).
            [0.2, 1.7, -0.1, 0.05, 0.02, 0.01],
        ];
        for (lens_model, distortion) in [
            (
                LensModel::Pinhole,
                DistortionCoefficients {
                    k1: -0.25,
                    k2: 0.08,
                    p1: 0.001,
                    p2: -0.0008,
                    k3: -0.01,
                    ..DistortionCoefficients::default()
                },
            ),
            (
                LensModel::Fisheye,
                DistortionCoefficients {
                    k1: 0.05,
                    k2: -0.01,
                    k3: 0.002,
                    k4: -0.0005,
                    ..DistortionCoefficients::default()
                },
            ),
        ] {
            let calibration = CameraCalibration {
                intrinsics: CameraIntrinsics::new(640.0, 642.0, 322.0, 238.0),
                distortion,
                undistort_iters: 5,
                lens_model,
            };
            let rotation_of = |p: &[f64; 6]| {
                rodrigues_to_matrix(RodriguesVector {
                    x: p[0],
                    y: p[1],
                    z: p[2],
                })
                .m
            };
            let mut behind = 0;
            for (view, pose) in views.iter().zip(&poses) {
                let problem = PoseProblem { view, calibration };
                let (mut new, mut old) = (Vec::new(), Vec::new());
                problem.residuals(pose, &mut new);
                old_view(
                    view,
                    &calibration,
                    rotation_of(pose),
                    [pose[3], pose[4], pose[5]],
                    &mut old,
                );
                assert_eq!(bits(&new), bits(&old), "pose {lens_model:?}");
                behind += old.iter().filter(|v| **v == 1.0e4).count();
            }
            assert!(behind > 0, "{lens_model:?}: no point behind the camera");

            let values = distortion_values(&distortion, lens_model);
            let nd = values.len();
            let mut params = vec![640.0, 642.0, 322.0, 238.0];
            params.extend(&values);
            for pose in &poses {
                params.extend(pose);
            }
            let problem = BundleProblem {
                views: &views,
                lens_model,
                nd,
                bound: f64::INFINITY,
                prior: None,
            };
            let mut new = Vec::new();
            problem.residuals(&params, &mut new);
            let shared = problem.calibration(&params);
            let mut old = Vec::new();
            for (view, pose) in views.iter().zip(&poses) {
                old_view(
                    view,
                    &shared,
                    rotation_of(pose),
                    [pose[3], pose[4], pose[5]],
                    &mut old,
                );
            }
            assert_eq!(bits(&new), bits(&old), "bundle {lens_model:?}");
        }
    }

    /// The block-eliminated damped step equals Gaussian elimination's on the
    /// same normal equations, to rounding.
    #[test]
    fn block_step_matches_gaussian_elimination() {
        let (g, blocks) = (9, 25);
        let n = g + 6 * blocks;
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        // A Jacobian with the block structure: shared columns first, then
        // each block's six columns, over eight rows per block.
        let rows = 8 * blocks;
        let mut jacobian = vec![0.0; rows * n];
        let mut residual = vec![0.0; rows];
        for i in 0..rows {
            let b = i / 8;
            for a in 0..g {
                jacobian[i * n + a] = 100.0 * next();
            }
            for k in 0..6 {
                jacobian[i * n + g + 6 * b + k] = 10.0 * next();
            }
            residual[i] = next();
        }
        let mut normal = vec![0.0; n * n];
        let mut gradient = vec![0.0; n];
        for i in 0..rows {
            for a in 0..n {
                gradient[a] += jacobian[i * n + a] * residual[i];
                for b in 0..n {
                    normal[a * n + b] += jacobian[i * n + a] * jacobian[i * n + b];
                }
            }
        }
        let mut hgg = vec![0.0; g * g];
        let mut hbb = vec![[0.0; 36]; blocks];
        let mut hbg = vec![0.0; blocks * 6 * g];
        for a in 0..g {
            for e in 0..g {
                hgg[a * g + e] = normal[a * n + e];
            }
        }
        for b in 0..blocks {
            for k in 0..6 {
                let row = g + 6 * b + k;
                for l in 0..6 {
                    hbb[b][k * 6 + l] = normal[row * n + g + 6 * b + l];
                }
                for a in 0..g {
                    hbg[b * 6 * g + k * g + a] = normal[row * n + a];
                }
            }
        }
        let grad_b: Vec<[f64; 6]> = (0..blocks)
            .map(|b| core::array::from_fn(|k| gradient[g + 6 * b + k]))
            .collect();
        for lambda in [0.0, 1e-3, 10.0] {
            let mut system = normal.clone();
            for a in 0..n {
                system[a * n + a] += lambda * normal[a * n + a].max(1e-12);
            }
            let rhs: Vec<f64> = gradient.iter().map(|value| -value).collect();
            let dense = solve_dense(&mut system, n, rhs).expect("dense");
            let (mut s, mut rhs_g) = (vec![0.0; g * g], vec![0.0; g]);
            let (mut y, mut z) = (vec![0.0; blocks * 6 * g], vec![[0.0; 6]; blocks]);
            assert!(solve_blocks(
                &hgg,
                &hbb,
                &hbg,
                &gradient[..g],
                &grad_b,
                lambda,
                &mut s,
                &mut rhs_g,
                &mut y,
                &mut z
            ));
            let scale = dense.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            for a in 0..g {
                assert!((rhs_g[a] - dense[a]).abs() <= 1e-10 * scale);
            }
            for b in 0..blocks {
                for k in 0..6 {
                    let mut value = z[b][k];
                    for a in 0..g {
                        value -= y[b * 6 * g + k * g + a] * rhs_g[a];
                    }
                    let d = dense[g + 6 * b + k];
                    assert!((value - d).abs() <= 1e-10 * scale, "{value} vs {d}");
                }
            }
        }
    }
}
