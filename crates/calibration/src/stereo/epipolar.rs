//! Two-view epipolar geometry from point matches: the fundamental matrix
//! (normalised 8-point), the essential matrix (normalised 8-point on
//! calibrated rays, projected onto the essential manifold), RANSAC around
//! both, the four-way essential decomposition and the cheirality test that
//! picks the relative pose (OpenCV's `recoverPose`).
//!
//! Conventions (OpenCV's): `left` is the first image, `right` the second.
//! `x_right^T F x_left = 0` for pixels and `y_right^T E y_left = 0` for
//! normalised rays `y = (x/z, y/z, 1)`. A recovered pose maps left-camera
//! points into the right camera, `X_right = R X_left + t`, with `|t| = 1`.
//!
//! The essential solver is the 8-point algorithm, not Nister's 5-point one:
//! a RANSAC sample is eight matches, so it needs more iterations than
//! `cv::findEssentialMat` at the same outlier ratio.

use super::linalg::{
    IDENTITY, SampleRng, column, compose_svd, cross, det, dot, finite, frobenius, mat_vec, norm,
    ransac_iterations, scale, skew, svd3,
};
use crate::camera::bundle::{
    LeastSquaresProblem, apply_norm, levenberg_marquardt, normalizing, smallest_eigenvector,
};
use crate::lie::{Matrix3, transpose3};
use crate::types::mat3_mul;
use crate::{
    CalibrationSolveError, CameraCalibration, CameraIntrinsics, EssentialMatrix3,
    FundamentalMatrix3, PixelCoordinate, Point2, ProjectionMatrix3x4, RodriguesVector,
    RotationMatrix3, Se3Transform, StereoCameraModel, Translation3, rodrigues_to_matrix,
    triangulate_point, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Matches a solve needs: the 8-point algorithm's minimal sample.
const SAMPLE: usize = 8;

/// Refit rounds of each local optimisation.
const LOCAL_REFITS: usize = 4;

/// OpenCV `recoverPose`'s default far limit, in units of the baseline.
pub const RECOVER_POSE_DISTANCE: f64 = 50.0;

/// Settings for [`estimate_fundamental_ransac`] and
/// [`estimate_essential_ransac`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EpipolarRansacConfig {
    /// Inlier threshold in pixels. For the fundamental matrix it bounds the
    /// larger of the two point-to-epipolar-line distances (OpenCV's
    /// `ransacReprojThreshold`, default 3); for the essential matrix it
    /// bounds the Sampson distance after dividing by the mean focal length
    /// (OpenCV's `threshold`, default 1).
    pub threshold: f64,
    /// Probability that the loop draws at least one outlier-free sample; the
    /// iteration count adapts to the best inlier ratio found so far.
    pub confidence: f64,
    /// Upper bound on samples drawn.
    pub max_iterations: usize,
    /// Seed of the sample generator: the same seed and input give the same
    /// result.
    pub seed: u64,
}

impl Default for EpipolarRansacConfig {
    fn default() -> Self {
        Self {
            threshold: 1.0,
            confidence: 0.999,
            max_iterations: 2000,
            seed: 0,
        }
    }
}

/// The result of [`estimate_fundamental_ransac`].
#[derive(Clone, Debug, PartialEq)]
pub struct FundamentalRansacResult {
    pub fundamental: FundamentalMatrix3,
    /// Indices of the matches within the threshold of `fundamental`,
    /// ascending.
    pub inliers: Vec<usize>,
    /// Samples drawn.
    pub iterations: usize,
}

/// The result of [`estimate_essential_ransac`].
#[derive(Clone, Debug, PartialEq)]
pub struct EssentialRansacResult {
    pub essential: EssentialMatrix3,
    /// Indices of the matches within the threshold of `essential`,
    /// ascending.
    pub inliers: Vec<usize>,
    pub iterations: usize,
}

/// The four poses an essential matrix allows (OpenCV's
/// `decomposeEssentialMat`): `(r1, t)`, `(r1, -t)`, `(r2, t)`, `(r2, -t)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EssentialDecomposition {
    pub r1: RotationMatrix3,
    pub r2: RotationMatrix3,
    /// Unit translation, up to sign.
    pub translation: Translation3,
}

/// The pose [`recover_pose`] picks.
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveredPose {
    /// `X_right = rotation X_left + translation`.
    pub rotation: RotationMatrix3,
    /// Unit length: two views fix the baseline only up to scale.
    pub translation: Translation3,
    /// Indices of the matches whose triangulated point is in front of both
    /// cameras and nearer than the distance limit, ascending.
    pub inliers: Vec<usize>,
}

/// The result of [`estimate_relative_pose`].
#[derive(Clone, Debug, PartialEq)]
pub struct RelativePoseEstimate {
    pub essential: EssentialMatrix3,
    /// The pose; its `inliers` are the RANSAC inliers that also pass the
    /// cheirality test, as indices into the input.
    pub pose: RecoveredPose,
    /// The RANSAC inliers of `essential`.
    pub ransac_inliers: Vec<usize>,
    pub iterations: usize,
}

/// The fundamental matrix of a stereo model with known intrinsics and
/// `right_from_left` extrinsics: `F = K_right^-T [t]x R K_left^-1`. The lens
/// coefficients do not enter: `F` relates undistorted pixels.
pub fn fundamental_from_stereo(model: &StereoCameraModel) -> FundamentalMatrix3 {
    fundamental_from_essential(
        essential_from_pose(&model.right_from_left),
        model.left.intrinsics,
        model.right.intrinsics,
    )
}

/// `E = [t]x R` of a `right_from_left` pose.
pub fn essential_from_pose(right_from_left: &Se3Transform) -> EssentialMatrix3 {
    let t = right_from_left.translation;
    EssentialMatrix3 {
        m: mat3_mul(skew([t.x, t.y, t.z]), right_from_left.rotation.m),
    }
}

/// `F = K_right^-T E K_left^-1`, scaled as [`estimate_fundamental_matrix`]
/// scales its result.
pub fn fundamental_from_essential(
    essential: EssentialMatrix3,
    left: CameraIntrinsics,
    right: CameraIntrinsics,
) -> FundamentalMatrix3 {
    let f = mat3_mul(
        mat3_mul(transpose3(intrinsics_inverse(right)), essential.m),
        intrinsics_inverse(left),
    );
    FundamentalMatrix3 {
        m: normalize_fundamental(f),
    }
}

/// The epipolar line `F x_left` in the right image, as `(a, b, c)` with
/// `a u + b v + c = 0`.
pub fn epipolar_line(matrix: FundamentalMatrix3, point: PixelCoordinate) -> [f64; 3] {
    mat_vec(matrix.m, [point.u, point.v, 1.0])
}

/// The larger of the two point-to-epipolar-line distances of a match, in
/// pixels: the square root of the error `cv::findFundamentalMat` thresholds.
pub fn epipolar_distance(
    matrix: FundamentalMatrix3,
    left: PixelCoordinate,
    right: PixelCoordinate,
) -> f64 {
    point_line_error(&matrix.m, [left.u, left.v], [right.u, right.v]).sqrt()
}

/// The fundamental matrix that best fits every match: the normalised
/// 8-point algorithm with rank 2 enforced (OpenCV's `FM_8POINT`). Scaled so that `F[2][2] = 1` when
/// that entry is not negligible (as OpenCV does), otherwise to unit
/// Frobenius norm.
///
/// Needs eight matches in general position; points that all lie on one
/// plane, or a camera that only rotates, leave `F` undetermined.
pub fn estimate_fundamental_matrix(
    left: &[PixelCoordinate],
    right: &[PixelCoordinate],
) -> Result<FundamentalMatrix3, CalibrationSolveError> {
    let (left, right) = pixel_arrays(left, right)?;
    let all: Vec<usize> = (0..left.len()).collect();
    let f = eight_point(&left, &right, &all).ok_or(CalibrationSolveError::DegenerateGeometry)?;
    Ok(FundamentalMatrix3 {
        m: normalize_fundamental(f),
    })
}

/// [`estimate_fundamental_matrix`] inside RANSAC: 8-match samples scored by
/// the larger point-to-line distance (`cv::findFundamentalMat` with
/// `FM_RANSAC`). Each sample model with more inliers than any sample before
/// it is refitted on its inliers and recounted while
/// its inlier set grows (local optimisation, as in LO-RANSAC; OpenCV's
/// `FM_RANSAC` keeps the sample model).
pub fn estimate_fundamental_ransac(
    left: &[PixelCoordinate],
    right: &[PixelCoordinate],
    config: EpipolarRansacConfig,
) -> Result<FundamentalRansacResult, CalibrationSolveError> {
    let (left, right) = pixel_arrays(left, right)?;
    let candidates: Vec<usize> = (0..left.len()).collect();
    let threshold2 = config.threshold * config.threshold;
    let (f, inliers, iterations) = ransac(
        &candidates,
        config,
        |sample| eight_point(&left, &right, sample),
        |set| eight_point(&left, &right, set),
        threshold2,
        |f, i| point_line_error(f, left[i], right[i]),
    )?;
    Ok(FundamentalRansacResult {
        fundamental: FundamentalMatrix3 {
            m: normalize_fundamental(f),
        },
        inliers,
        iterations,
    })
}

/// The essential matrix that best fits every match of normalised rays
/// (`(x/z, y/z)`, for example from [`unproject_pixel`]): the normalised
/// 8-point algorithm projected to the nearest matrix with singular values
/// `(1, 1, 0)`, then a
/// Levenberg-Marquardt refinement of the rotation and the translation
/// direction that minimises the Sampson error.
pub fn estimate_essential_matrix(
    left: &[Point2],
    right: &[Point2],
) -> Result<EssentialMatrix3, CalibrationSolveError> {
    check_counts(left.len(), right.len())?;
    let left: Vec<[f64; 2]> = left.iter().map(|p| [p.x, p.y]).collect();
    let right: Vec<[f64; 2]> = right.iter().map(|p| [p.x, p.y]).collect();
    let all: Vec<usize> = (0..left.len()).collect();
    fit_essential(&left, &right, &all)
        .map(|m| EssentialMatrix3 { m })
        .ok_or(CalibrationSolveError::DegenerateGeometry)
}

/// The essential matrix from pixel matches between two calibrated cameras,
/// in RANSAC (`cv::findEssentialMat` with `RANSAC` and two cameras). Each
/// pixel is undistorted through its camera's lens model; the threshold is in
/// pixels and is divided by the mean of the four focal lengths. Samples are
/// eight matches; each sample model with more inliers than any sample
/// before it is refitted on its inliers (as [`estimate_essential_matrix`]
/// fits) while its inlier set grows. A pixel with no inverse
/// through its lens is never an inlier.
pub fn estimate_essential_ransac(
    left: &[PixelCoordinate],
    right: &[PixelCoordinate],
    left_camera: &CameraCalibration,
    right_camera: &CameraCalibration,
    config: EpipolarRansacConfig,
) -> Result<EssentialRansacResult, CalibrationSolveError> {
    check_counts(left.len(), right.len())?;
    let (left_rays, right_rays, candidates) =
        normalized_matches(left, right, left_camera, right_camera);
    let focal = (left_camera.intrinsics.fx
        + left_camera.intrinsics.fy
        + right_camera.intrinsics.fx
        + right_camera.intrinsics.fy)
        / 4.0;
    let threshold = config.threshold / focal;
    let threshold2 = threshold * threshold;
    if !threshold2.is_finite() {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    let (essential, inliers, iterations) = ransac(
        &candidates,
        config,
        |sample| essential_8point(&left_rays, &right_rays, sample),
        |set| fit_essential(&left_rays, &right_rays, set),
        threshold2,
        |e, i| sampson_error(e, left_rays[i], right_rays[i]),
    )?;
    Ok(EssentialRansacResult {
        essential: EssentialMatrix3 { m: essential },
        inliers,
        iterations,
    })
}

/// The four poses of an essential matrix (OpenCV's `decomposeEssentialMat`):
/// with `E = U diag(1, 1, 0) V^T` (`U` and `V` made proper rotations) and
/// `W` the quarter turn about z, `r1 = U W V^T`, `r2 = U W^T V^T` and
/// `t = U[:, 2]`.
pub fn decompose_essential(essential: EssentialMatrix3) -> EssentialDecomposition {
    let (mut u, _, mut v) = svd3(essential.m);
    if det(u) < 0.0 {
        u = u.map(|row| row.map(|x| -x));
    }
    if det(v) < 0.0 {
        v = v.map(|row| row.map(|x| -x));
    }
    let w = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let vt = transpose3(v);
    let r1 = mat3_mul(mat3_mul(u, w), vt);
    let r2 = mat3_mul(mat3_mul(u, transpose3(w)), vt);
    let t = column(u, 2);
    EssentialDecomposition {
        r1: RotationMatrix3 { m: r1 },
        r2: RotationMatrix3 { m: r2 },
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

/// Picks the pose of [`decompose_essential`] that puts the most matches in
/// front of both cameras (OpenCV's `recoverPose`): each match of normalised
/// rays is triangulated under each of the four poses and counts when its
/// depth is positive in both cameras and below `distance_limit` (in units
/// of the baseline; OpenCV's default is [`RECOVER_POSE_DISTANCE`]). Pass the
/// essential matrix's RANSAC inliers, not every match.
///
/// `DegenerateGeometry` when no pose puts any match in front of both
/// cameras.
pub fn recover_pose(
    essential: EssentialMatrix3,
    left: &[Point2],
    right: &[Point2],
    distance_limit: f64,
) -> Result<RecoveredPose, CalibrationSolveError> {
    check_counts(left.len(), right.len())?;
    let decomposition = decompose_essential(essential);
    let t = decomposition.translation;
    let t = [t.x, t.y, t.z];
    let candidates = [
        (decomposition.r1.m, t),
        (decomposition.r1.m, scale(t, -1.0)),
        (decomposition.r2.m, t),
        (decomposition.r2.m, scale(t, -1.0)),
    ];
    let mut best: Option<(Matrix3, [f64; 3], Vec<usize>)> = None;
    for (rotation, translation) in candidates {
        let good = cheirality_inliers(rotation, translation, left, right, distance_limit);
        if best.as_ref().is_none_or(|b| good.len() > b.2.len()) {
            best = Some((rotation, translation, good));
        }
    }
    let (rotation, translation, inliers) = best.ok_or(CalibrationSolveError::DegenerateGeometry)?;
    if inliers.is_empty() {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    Ok(RecoveredPose {
        rotation: RotationMatrix3 { m: rotation },
        translation: Translation3 {
            x: translation[0],
            y: translation[1],
            z: translation[2],
        },
        inliers,
    })
}

/// [`estimate_essential_ransac`] then [`recover_pose`] on its inliers, with
/// OpenCV's default distance limit: the relative pose of two calibrated
/// cameras from pixel matches, translation up to scale.
pub fn estimate_relative_pose(
    left: &[PixelCoordinate],
    right: &[PixelCoordinate],
    left_camera: &CameraCalibration,
    right_camera: &CameraCalibration,
    config: EpipolarRansacConfig,
) -> Result<RelativePoseEstimate, CalibrationSolveError> {
    let ransac = estimate_essential_ransac(left, right, left_camera, right_camera, config)?;
    let (left_rays, right_rays, _) = normalized_matches(left, right, left_camera, right_camera);
    let pick = |rays: &[[f64; 2]]| -> Vec<Point2> {
        ransac
            .inliers
            .iter()
            .map(|&i| Point2 {
                x: rays[i][0],
                y: rays[i][1],
            })
            .collect()
    };
    let mut pose = recover_pose(
        ransac.essential,
        &pick(&left_rays),
        &pick(&right_rays),
        RECOVER_POSE_DISTANCE,
    )?;
    pose.inliers = pose.inliers.iter().map(|&k| ransac.inliers[k]).collect();
    Ok(RelativePoseEstimate {
        essential: ransac.essential,
        pose,
        ransac_inliers: ransac.inliers,
        iterations: ransac.iterations,
    })
}

fn check_counts(left: usize, right: usize) -> Result<(), CalibrationSolveError> {
    if left != right {
        return Err(CalibrationSolveError::MismatchedPointCounts {
            object_points: left,
            image_points: right,
        });
    }
    if left < SAMPLE {
        return Err(CalibrationSolveError::InsufficientPoints {
            required: SAMPLE,
            provided: left,
        });
    }
    Ok(())
}

type PointArrays = (Vec<[f64; 2]>, Vec<[f64; 2]>);

fn pixel_arrays(
    left: &[PixelCoordinate],
    right: &[PixelCoordinate],
) -> Result<PointArrays, CalibrationSolveError> {
    check_counts(left.len(), right.len())?;
    Ok((
        left.iter().map(|p| [p.u, p.v]).collect(),
        right.iter().map(|p| [p.u, p.v]).collect(),
    ))
}

/// Normalised rays of both sides, with the indices where both unproject.
fn normalized_matches(
    left: &[PixelCoordinate],
    right: &[PixelCoordinate],
    left_camera: &CameraCalibration,
    right_camera: &CameraCalibration,
) -> (Vec<[f64; 2]>, Vec<[f64; 2]>, Vec<usize>) {
    let mut left_rays = Vec::with_capacity(left.len());
    let mut right_rays = Vec::with_capacity(right.len());
    let mut valid = Vec::with_capacity(left.len());
    for (i, (&l, &r)) in left.iter().zip(right).enumerate() {
        match (
            unproject_pixel(l, left_camera),
            unproject_pixel(r, right_camera),
        ) {
            (Some(a), Some(b)) => {
                left_rays.push([a.x, a.y]);
                right_rays.push([b.x, b.y]);
                valid.push(i);
            }
            _ => {
                left_rays.push([f64::NAN; 2]);
                right_rays.push([f64::NAN; 2]);
            }
        }
    }
    (left_rays, right_rays, valid)
}

/// The RANSAC loop shared by both matrices: `candidates` are the usable
/// match indices, `fit_sample` solves a minimal sample, `fit_set` an inlier
/// set, `error` scores one match against a model (compared with
/// `threshold2`). The iteration count adapts to the best
/// inlier ratio (OpenCV's update rule).
fn ransac(
    candidates: &[usize],
    config: EpipolarRansacConfig,
    fit_sample: impl Fn(&[usize]) -> Option<Matrix3>,
    fit_set: impl Fn(&[usize]) -> Option<Matrix3>,
    threshold2: f64,
    error: impl Fn(&Matrix3, usize) -> f64,
) -> Result<(Matrix3, Vec<usize>, usize), CalibrationSolveError> {
    let n = candidates.len();
    if n < SAMPLE {
        return Err(CalibrationSolveError::InsufficientPoints {
            required: SAMPLE,
            provided: n,
        });
    }
    if !(config.threshold.is_finite() && config.threshold > 0.0) {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    let count = |model: &Matrix3| -> Vec<usize> {
        candidates
            .iter()
            .copied()
            .filter(|&i| error(model, i) <= threshold2)
            .collect()
    };
    let mut rng = SampleRng::new(config.seed);
    let mut best: Option<(Matrix3, Vec<usize>)> = None;
    // Local optimisation runs when a sample beats the best *sample* so far
    // (LO-RANSAC's trigger), so a refined wrong model cannot shut out
    // clean but noisy samples whose refits would beat it.
    let mut best_sample = 0;
    let mut limit = config.max_iterations.max(1);
    let mut iterations = 0;
    while iterations < limit {
        iterations += 1;
        let picks = rng.distinct::<SAMPLE>(n).map(|k| candidates[k]);
        let Some(model) = fit_sample(&picks) else {
            continue;
        };
        let inliers = count(&model);
        if inliers.len() <= best_sample {
            continue;
        }
        best_sample = inliers.len();
        let (model, inliers) = local_refit(model, inliers, &fit_set, &count);
        if best.as_ref().is_none_or(|b| inliers.len() > b.1.len()) {
            let outlier_ratio = 1.0 - inliers.len() as f64 / n as f64;
            limit = ransac_iterations(
                config.confidence,
                outlier_ratio,
                SAMPLE as i32,
                config.max_iterations.max(1),
            )
            .max(1)
            .min(limit);
            best = Some((model, inliers));
        }
    }
    let (mut model, mut inliers) = best.ok_or(CalibrationSolveError::DegenerateGeometry)?;
    if inliers.len() < SAMPLE {
        return Err(CalibrationSolveError::DegenerateGeometry);
    }
    // A last fit on the final inliers, so the result is a fit over every
    // inlier even when no refit grew the set; kept unless it loses inliers.
    if let Some(refit) = fit_set(&inliers) {
        let refit_inliers = count(&refit);
        if refit_inliers.len() >= inliers.len() {
            model = refit;
            inliers = refit_inliers;
        }
    }
    Ok((model, inliers, iterations))
}

/// Local optimisation of a sample model: refit on its inliers and recount,
/// while the inlier set grows (at most a few rounds).
fn local_refit(
    mut model: Matrix3,
    mut inliers: Vec<usize>,
    fit_set: &impl Fn(&[usize]) -> Option<Matrix3>,
    count: &impl Fn(&Matrix3) -> Vec<usize>,
) -> (Matrix3, Vec<usize>) {
    for _ in 0..LOCAL_REFITS {
        let Some(refit) = fit_set(&inliers) else {
            break;
        };
        let refit_inliers = count(&refit);
        if refit_inliers.len() <= inliers.len() {
            break;
        }
        model = refit;
        inliers = refit_inliers;
    }
    (model, inliers)
}

/// The normalised 8-point solution over `indices` of `x_right^T F x_left =
/// 0`, in the input coordinates, scaled to unit norm.
fn eight_point(left: &[[f64; 2]], right: &[[f64; 2]], indices: &[usize]) -> Option<Matrix3> {
    let f = linear_8point(left, right, indices)?;
    let norm = frobenius(f);
    (norm > 1e-300 && finite(&f)).then(|| f.map(|row| row.map(|x| x / norm)))
}

/// The 8-point solution projected onto the essential manifold: singular
/// values `(1, 1, 0)`.
fn essential_8point(left: &[[f64; 2]], right: &[[f64; 2]], indices: &[usize]) -> Option<Matrix3> {
    let e = linear_8point(left, right, indices)?;
    let (u, s, v) = svd3(e);
    if s[1] <= 1e-12 * s[0] {
        return None;
    }
    let e = compose_svd(u, [1.0, 1.0, 0.0], v);
    finite(&e).then_some(e)
}

/// The least-squares null vector of the 8-point system in Hartley's
/// normalised coordinates, made rank 2 there (as OpenCV does; enforcing the
/// rank after mapping back fits the matches worse), then mapped back:
/// `F = T_right^T F_n T_left`.
fn linear_8point(left: &[[f64; 2]], right: &[[f64; 2]], indices: &[usize]) -> Option<Matrix3> {
    if indices.len() < SAMPLE {
        return None;
    }
    let tl = normalizing(indices.iter().map(|&i| left[i]));
    let tr = normalizing(indices.iter().map(|&i| right[i]));
    let mut normal = [[0.0; 9]; 9];
    for &i in indices {
        let (x, y) = apply_norm(tl, left[i]);
        let (xp, yp) = apply_norm(tr, right[i]);
        let row = [xp * x, xp * y, xp, yp * x, yp * y, yp, x, y, 1.0];
        for a in 0..9 {
            for b in 0..9 {
                normal[a][b] += row[a] * row[b];
            }
        }
    }
    if !normal.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    let f = smallest_eigenvector(normal);
    let (u, mut s, v) = svd3([[f[0], f[1], f[2]], [f[3], f[4], f[5]], [f[6], f[7], f[8]]]);
    s[2] = 0.0;
    let fn_ = compose_svd(u, s, v);
    let t = |n: (f64, f64, f64)| {
        [
            [n.0, 0.0, -n.0 * n.1],
            [0.0, n.0, -n.0 * n.2],
            [0.0, 0.0, 1.0],
        ]
    };
    let out = mat3_mul(mat3_mul(transpose3(t(tr)), fn_), t(tl));
    finite(&out).then_some(out)
}

/// OpenCV's fundamental-matrix error: the larger squared distance of each
/// point to the other's epipolar line.
fn point_line_error(f: &Matrix3, left: [f64; 2], right: [f64; 2]) -> f64 {
    let xl = [left[0], left[1], 1.0];
    let xr = [right[0], right[1], 1.0];
    let line_right = mat_vec(*f, xl);
    let line_left = mat_vec(transpose3(*f), xr);
    let d_right = xr[0] * line_right[0] + xr[1] * line_right[1] + line_right[2];
    let d_left = xl[0] * line_left[0] + xl[1] * line_left[1] + line_left[2];
    let s_right = line_right[0] * line_right[0] + line_right[1] * line_right[1];
    let s_left = line_left[0] * line_left[0] + line_left[1] * line_left[1];
    if s_right < 1e-300 || s_left < 1e-300 {
        return f64::INFINITY;
    }
    (d_right * d_right / s_right).max(d_left * d_left / s_left)
}

/// Levenberg-Marquardt iterations of the essential refinement.
const POSE_REFINE_ITERATIONS: u32 = 30;

/// The essential matrix of an index set: the 8-point solution, then
/// [`refine_essential`] (kept only when it lowers the Sampson error).
fn fit_essential(left: &[[f64; 2]], right: &[[f64; 2]], indices: &[usize]) -> Option<Matrix3> {
    let e = essential_8point(left, right, indices)?;
    Some(refine_essential(e, left, right, indices).unwrap_or(e))
}

/// Minimises the Sampson error of `indices` over the five degrees of
/// freedom of an essential matrix, `E = [t]x R` with `|t| = 1`, by
/// Levenberg-Marquardt from `e`. The parameters are a rotation vector
/// applied on the left of `e`'s rotation and two steps across its
/// translation. `None` when the refinement does not lower the error.
fn refine_essential(
    e: Matrix3,
    left: &[[f64; 2]],
    right: &[[f64; 2]],
    indices: &[usize],
) -> Option<Matrix3> {
    let decomposition = decompose_essential(EssentialMatrix3 { m: e });
    let t = decomposition.translation;
    let t0 = [t.x, t.y, t.z];
    let b1 = {
        let seed = if t0[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let c = cross(t0, seed);
        scale(c, 1.0 / norm(c))
    };
    let problem = SampsonPose {
        left,
        right,
        indices,
        r0: decomposition.r1.m,
        t0,
        b1,
        b2: cross(t0, b1),
    };
    let start = sampson_cost(&problem, &[0.0; 5]);
    let mut params = [0.0; 5];
    levenberg_marquardt(&problem, &mut params, POSE_REFINE_ITERATIONS).ok()?;
    let refined = problem.essential(&params);
    (finite(&refined) && sampson_cost(&problem, &params) < start).then_some(refined)
}

fn sampson_cost(problem: &SampsonPose<'_>, params: &[f64]) -> f64 {
    let mut residuals = Vec::with_capacity(problem.indices.len());
    problem.residuals(params, &mut residuals);
    residuals.iter().map(|r| r * r).sum()
}

/// The Sampson residuals of an index set under a perturbed pose.
struct SampsonPose<'a> {
    left: &'a [[f64; 2]],
    right: &'a [[f64; 2]],
    indices: &'a [usize],
    r0: Matrix3,
    t0: [f64; 3],
    b1: [f64; 3],
    b2: [f64; 3],
}

impl SampsonPose<'_> {
    fn essential(&self, params: &[f64]) -> Matrix3 {
        let turn = rodrigues_to_matrix(RodriguesVector {
            x: params[0],
            y: params[1],
            z: params[2],
        });
        let rotation = mat3_mul(turn.m, self.r0);
        let t: [f64; 3] =
            core::array::from_fn(|k| self.t0[k] + params[3] * self.b1[k] + params[4] * self.b2[k]);
        let t = scale(t, 1.0 / norm(t));
        mat3_mul(skew(t), rotation)
    }
}

impl LeastSquaresProblem for SampsonPose<'_> {
    fn residual_count(&self) -> usize {
        self.indices.len()
    }

    fn residuals(&self, params: &[f64], out: &mut Vec<f64>) {
        out.clear();
        let e = self.essential(params);
        for &i in self.indices {
            let (l, r) = (self.left[i], self.right[i]);
            let ex = mat_vec(e, [l[0], l[1], 1.0]);
            let algebraic = dot([r[0], r[1], 1.0], ex);
            out.push(algebraic / sampson_denominator(&e, l, r).sqrt());
        }
    }
}

/// `|(M x_left)_xy|^2 + |(M^T x_right)_xy|^2`, floored away from zero.
fn sampson_denominator(m: &Matrix3, left: [f64; 2], right: [f64; 2]) -> f64 {
    let ex = mat_vec(*m, [left[0], left[1], 1.0]);
    let etx = mat_vec(transpose3(*m), [right[0], right[1], 1.0]);
    (ex[0] * ex[0] + ex[1] * ex[1] + etx[0] * etx[0] + etx[1] * etx[1]).max(1e-300)
}

/// The squared Sampson distance of a match under `e`.
fn sampson_error(e: &Matrix3, left: [f64; 2], right: [f64; 2]) -> f64 {
    let xl = [left[0], left[1], 1.0];
    let xr = [right[0], right[1], 1.0];
    let ex = mat_vec(*e, xl);
    let etx = mat_vec(transpose3(*e), xr);
    let r = xr[0] * ex[0] + xr[1] * ex[1] + ex[2];
    let denom = ex[0] * ex[0] + ex[1] * ex[1] + etx[0] * etx[0] + etx[1] * etx[1];
    if denom < 1e-300 {
        return f64::INFINITY;
    }
    r * r / denom
}

/// Matches that triangulate in front of both cameras under `X_right = R
/// X_left + t`, nearer than `limit`.
fn cheirality_inliers(
    rotation: Matrix3,
    translation: [f64; 3],
    left: &[Point2],
    right: &[Point2],
    limit: f64,
) -> Vec<usize> {
    let p_left = ProjectionMatrix3x4::new(core::array::from_fn(|i| {
        [IDENTITY[i][0], IDENTITY[i][1], IDENTITY[i][2], 0.0]
    }));
    let p_right = ProjectionMatrix3x4::new(core::array::from_fn(|i| {
        [
            rotation[i][0],
            rotation[i][1],
            rotation[i][2],
            translation[i],
        ]
    }));
    let mut good = Vec::new();
    for (i, (&l, &r)) in left.iter().zip(right).enumerate() {
        let Ok(point) = triangulate_point(p_left, p_right, l, r) else {
            continue;
        };
        let x = [point.point.x, point.point.y, point.point.z];
        let in_right = mat_vec(rotation, x);
        let z_right = in_right[2] + translation[2];
        if x[2] > 0.0 && x[2] < limit && z_right > 0.0 && z_right < limit {
            good.push(i);
        }
    }
    good
}

/// `K^-1` with skew.
fn intrinsics_inverse(k: CameraIntrinsics) -> Matrix3 {
    [
        [
            1.0 / k.fx,
            -k.skew / (k.fx * k.fy),
            (k.skew * k.cy - k.cx * k.fy) / (k.fx * k.fy),
        ],
        [0.0, 1.0 / k.fy, -k.cy / k.fy],
        [0.0, 0.0, 1.0],
    ]
}

/// `F[2][2] = 1` when that entry is not negligible, else unit norm.
pub(crate) fn normalize_fundamental(f: Matrix3) -> Matrix3 {
    let norm = frobenius(f);
    if norm < 1e-300 {
        return f;
    }
    let divisor = if f[2][2].abs() > f64::EPSILON * norm {
        f[2][2]
    } else {
        norm
    };
    f.map(|row| row.map(|x| x / divisor))
}
