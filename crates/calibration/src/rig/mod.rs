//! Camera rigs: several calibrated cameras fixed to one body.
//!
//! A [`Rig`] is plain data the caller owns: each [`RigCamera`] has its
//! calibration and its `camera_from_rig` extrinsics (a rig-frame point is
//! `camera_from_rig * point` in the camera's optical frame: `x` right, `y`
//! down, `z` forward). The rig frame is whatever the caller defines; the
//! rig's pose in a reference frame the caller also defines is a
//! `reference_from_rig` transform.
//!
//! Two estimators work on it:
//!
//! - [`calibrate_rig`] solves every camera's extrinsics (and optionally its
//!   intrinsics) from synchronised views of calibration targets or of known
//!   landmarks;
//! - [`RigPoseSolver`] estimates the rig's pose at one timestamp from the
//!   tags its cameras see and a map of the tags' poses, with the pose's
//!   covariance ([`RigPose`], what a caller feeds a filter).
//!
//! Both build their least-squares problems from per-corner residual blocks
//! (one observed pixel, the parameters it depends on, and its Jacobian);
//! the blocks are the unit a general sparse solver takes.

mod calibrate;
mod pose;

#[cfg(test)]
pub(crate) use calibrate::{DENSE_REFERENCE, PREVIOUS_PATHS};
pub use calibrate::{
    RigCalibrationConfig, RigCalibrationFit, RigFramePose, RigStaticTargetPose, RigTarget,
    RigTargetPose, RigTargetView, RigViewCache, calibrate_rig, calibrate_rig_cached,
    calibrate_rig_cached_into, calibrate_rig_warm,
};
pub use pose::{RigPoseConfig, RigPoseEstimate, RigPoseSolver, RigTagObservation, RigTagResidual};

use crate::{
    CameraCalibration, CameraExtrinsics, PixelCoordinate, Point3, RodriguesVector, RotationMatrix3,
    Se3Transform, Translation3, project_camera_point_checked, project_camera_point_with_jacobian,
    rodrigues_to_matrix, se3_compose, se3_identity, se3_inverse, transform_point,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One camera of a [`Rig`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RigCamera {
    pub calibration: CameraCalibration,
    /// The rig frame in the camera's optical frame: a rig-frame point is
    /// `camera_from_rig * point` in the camera frame.
    pub camera_from_rig: Se3Transform,
}

impl RigCamera {
    pub fn new(calibration: CameraCalibration, camera_from_rig: Se3Transform) -> Self {
        Self {
            calibration,
            camera_from_rig,
        }
    }

    /// The camera's optical frame in the rig frame.
    pub fn rig_from_camera(&self) -> Se3Transform {
        se3_inverse(self.camera_from_rig)
    }

    /// The camera's pose on the rig, as the single-camera solvers take it.
    pub fn extrinsics(&self) -> CameraExtrinsics {
        CameraExtrinsics::new(self.rig_from_camera())
    }

    /// The pixel a rig-frame point projects to; `None` when it is not in
    /// front of the camera.
    pub fn project(&self, rig_point: Point3) -> Option<PixelCoordinate> {
        project_camera_point_checked(
            transform_point(&self.camera_from_rig, rig_point),
            &self.calibration,
        )
    }
}

/// Cameras fixed to one body, each with its calibration and its pose on
/// the body.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rig {
    pub cameras: Vec<RigCamera>,
}

impl Rig {
    pub fn new(cameras: Vec<RigCamera>) -> Self {
        Self { cameras }
    }

    pub fn len(&self) -> usize {
        self.cameras.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cameras.is_empty()
    }

    pub fn camera(&self, index: usize) -> Option<&RigCamera> {
        self.cameras.get(index)
    }

    /// The pixel in camera `camera` of a reference-frame point, with the rig
    /// at `reference_from_rig`.
    pub fn project(
        &self,
        camera: usize,
        reference_from_rig: &Se3Transform,
        reference_point: Point3,
    ) -> Option<PixelCoordinate> {
        let camera = self.cameras.get(camera)?;
        let camera_from_reference =
            se3_compose(camera.camera_from_rig, se3_inverse(*reference_from_rig));
        project_camera_point_checked(
            transform_point(&camera_from_reference, reference_point),
            &camera.calibration,
        )
    }

    #[cfg(feature = "serde")]
    pub fn from_json_str(data: &str) -> serde_json::Result<Self> {
        serde_json::from_str(data)
    }

    #[cfg(feature = "serde")]
    pub fn to_json_string(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
}

/// The rig's pose in the reference frame at one timestamp, with its
/// uncertainty: the hand-off to a caller's filter or pose graph (a pose
/// prior).
///
/// The covariance is over a perturbation `[w, v]` in the rig frame,
/// rotation first (radians) then translation (the length unit of the
/// map): the true pose is `reference_from_rig * (R(w), v)` with `R(w)` the
/// rotation by the vector `w`. That is the usual right ("body") perturbation
/// of SE(3), rotation before translation.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RigPose {
    /// The caller's timestamp of the observations, echoed.
    pub timestamp_ns: u64,
    pub reference_from_rig: Se3Transform,
    /// Row-major 6x6, see the type docs.
    pub covariance: [[f64; 6]; 6],
}

impl Default for RigPose {
    fn default() -> Self {
        Self {
            timestamp_ns: 0,
            reference_from_rig: se3_identity(),
            covariance: [[0.0; 6]; 6],
        }
    }
}

impl RigPose {
    /// The covariance of the rig's position, in the reference frame
    /// (`R * Cov(v) * R^T`).
    pub fn position_covariance(&self) -> [[f64; 3]; 3] {
        let r = self.reference_from_rig.rotation.m;
        let mut block = [[0.0; 3]; 3];
        for (a, row) in block.iter_mut().enumerate() {
            for (b, value) in row.iter_mut().enumerate() {
                *value = self.covariance[3 + a][3 + b];
            }
        }
        let mut out = [[0.0; 3]; 3];
        for (a, row) in out.iter_mut().enumerate() {
            for (b, value) in row.iter_mut().enumerate() {
                let mut sum = 0.0;
                for i in 0..3 {
                    for j in 0..3 {
                        sum += r[a][i] * block[i][j] * r[b][j];
                    }
                }
                *value = sum;
            }
        }
        out
    }

    /// The covariance of the rig's orientation, in radians squared, in the
    /// rig frame.
    pub fn rotation_covariance(&self) -> [[f64; 3]; 3] {
        let mut out = [[0.0; 3]; 3];
        for (a, row) in out.iter_mut().enumerate() {
            row.copy_from_slice(&self.covariance[a][..3]);
        }
        out
    }
}

/// `(R(step[0..3]) * pose.rotation, R(step[0..3]) * pose.translation +
/// step[3..6])`: the pose moved by a small rigid motion applied after it
/// (on its left).
pub(crate) fn left_step(pose: &Se3Transform, step: &[f64]) -> Se3Transform {
    let delta = Se3Transform {
        rotation: rodrigues_to_matrix(RodriguesVector {
            x: step[0],
            y: step[1],
            z: step[2],
        }),
        translation: Translation3 {
            x: step[3],
            y: step[4],
            z: step[5],
        },
    };
    se3_compose(delta, *pose)
}

/// The residual block of one observed pixel: the observed minus the
/// projected pixel of `point` (in the frame `rig_from_point_frame` maps to
/// the rig frame) through the camera, and the projection's Jacobian with
/// respect to a left step of `rig_from_point_frame` ([`left_step`]). `None`
/// when the point is not in front of the camera.
pub(crate) fn corner_block(
    camera_from_rig: &Se3Transform,
    calibration: &CameraCalibration,
    rig_from_point_frame: &Se3Transform,
    point: Point3,
    pixel: PixelCoordinate,
) -> Option<([f64; 2], [[f64; 6]; 2])> {
    let rig = transform_point(rig_from_point_frame, point);
    let camera = transform_point(camera_from_rig, rig);
    let (projected, jp) = project_camera_point_with_jacobian(camera, calibration)?;
    let residual = [pixel.u - projected.u, pixel.v - projected.v];
    // A left step (w, v) of the pose moves the rig point q to
    // q + w x q + v; the camera point moves by R_c (w x q + v).
    // d(w x q)/dw = -[q]x.
    let q = [rig.x, rig.y, rig.z];
    let skew = [[0.0, q[2], -q[1]], [-q[2], 0.0, q[0]], [q[1], -q[0], 0.0]];
    let rc = camera_from_rig.rotation.m;
    // jp * R_c, a 2x3.
    let mut jr = [[0.0; 3]; 2];
    for row in 0..2 {
        for col in 0..3 {
            jr[row][col] =
                jp[row][0] * rc[0][col] + jp[row][1] * rc[1][col] + jp[row][2] * rc[2][col];
        }
    }
    let mut jacobian = [[0.0; 6]; 2];
    for row in 0..2 {
        for k in 0..3 {
            jacobian[row][k] =
                jr[row][0] * skew[0][k] + jr[row][1] * skew[1][k] + jr[row][2] * skew[2][k];
            jacobian[row][3 + k] = jr[row][k];
        }
    }
    Some((residual, jacobian))
}

/// Solves `a x = b` for a symmetric positive definite `N x N` matrix by
/// Cholesky; `None` when `a` is not positive definite.
pub(crate) fn cholesky_solve<const N: usize>(a: &[[f64; N]; N], b: &[f64; N]) -> Option<[f64; N]> {
    let l = cholesky(a)?;
    let mut y = [0.0; N];
    for i in 0..N {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i][k] * y[k];
        }
        y[i] = sum / l[i][i];
    }
    let mut x = [0.0; N];
    for i in (0..N).rev() {
        let mut sum = y[i];
        for k in i + 1..N {
            sum -= l[k][i] * x[k];
        }
        x[i] = sum / l[i][i];
    }
    x.iter().all(|value| value.is_finite()).then_some(x)
}

/// The inverse of a symmetric positive definite `N x N` matrix.
pub(crate) fn cholesky_inverse<const N: usize>(a: &[[f64; N]; N]) -> Option<[[f64; N]; N]> {
    let mut out = [[0.0; N]; N];
    for col in 0..N {
        let mut e = [0.0; N];
        e[col] = 1.0;
        let x = cholesky_solve(a, &e)?;
        for row in 0..N {
            out[row][col] = x[row];
        }
    }
    // Symmetrise the rounding.
    for a in 0..N {
        for b in a + 1..N {
            let mean = 0.5 * (out[a][b] + out[b][a]);
            out[a][b] = mean;
            out[b][a] = mean;
        }
    }
    Some(out)
}

/// Solves `a x = b` in place for a symmetric positive definite `n x n`
/// row-major `a` (overwritten by its Cholesky factor); `b` becomes `x`.
/// Returns `false` when `a` is not positive definite.
#[cfg(test)]
pub(crate) fn cholesky_solve_dense(a: &mut [f64], n: usize, b: &mut [f64]) -> bool {
    cholesky_factor_dense(a, n) && cholesky_substitute_dense(a, n, b)
}

/// Overwrites the lower triangle of a symmetric positive definite `n x n`
/// row-major `a` with its Cholesky factor `L` (`a = L L^T`).
pub(crate) fn cholesky_factor_dense(a: &mut [f64], n: usize) -> bool {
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

/// Solves `L L^T x = b` in place with the factor of
/// [`cholesky_factor_dense`].
pub(crate) fn cholesky_substitute_dense(l: &[f64], n: usize, b: &mut [f64]) -> bool {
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

fn cholesky<const N: usize>(a: &[[f64; N]; N]) -> Option<[[f64; N]; N]> {
    let mut l = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut sum = a[i][j];
            for k in 0..j {
                sum -= l[i][k] * l[j][k];
            }
            if i == j {
                if sum.is_nan() || sum <= 0.0 || !sum.is_finite() {
                    return None;
                }
                l[i][i] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
    }
    Some(l)
}

/// An orthonormal rotation from a near-rotation matrix (polar projection
/// by a few Newton steps `R <- (R + R^-T) / 2`).
pub(crate) fn orthonormalize(m: [[f64; 3]; 3]) -> RotationMatrix3 {
    let mut r = m;
    for _ in 0..8 {
        let det = r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
            - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
            + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0]);
        if det.abs() < 1e-300 || !det.is_finite() {
            break;
        }
        // Inverse transpose = cofactor matrix / det.
        let cof = [
            [
                r[1][1] * r[2][2] - r[1][2] * r[2][1],
                r[1][2] * r[2][0] - r[1][0] * r[2][2],
                r[1][0] * r[2][1] - r[1][1] * r[2][0],
            ],
            [
                r[0][2] * r[2][1] - r[0][1] * r[2][2],
                r[0][0] * r[2][2] - r[0][2] * r[2][0],
                r[0][1] * r[2][0] - r[0][0] * r[2][1],
            ],
            [
                r[0][1] * r[1][2] - r[0][2] * r[1][1],
                r[0][2] * r[1][0] - r[0][0] * r[1][2],
                r[0][0] * r[1][1] - r[0][1] * r[1][0],
            ],
        ];
        let mut change = 0.0f64;
        for a in 0..3 {
            for b in 0..3 {
                let next = 0.5 * (r[a][b] + cof[a][b] / det);
                change = change.max((next - r[a][b]).abs());
                r[a][b] = next;
            }
        }
        if change < 1e-15 {
            break;
        }
    }
    RotationMatrix3 { m: r }
}

/// Solves `A_i X = X B_i` for the rigid `X` from motion pairs `(A_i, B_i)`
/// (hand-eye calibration): the rotation maps each `B_i`'s rotation axis
/// onto `A_i`'s (Horn's quaternion method on the rotation vectors, after
/// Park and Martin), then the translation solves `(R_A - I) t_X = R_X t_B -
/// t_A` by least squares. Needs rotations about at least two axes; `None`
/// when they do not pin `X` down.
pub(crate) fn solve_hand_eye(pairs: &[(Se3Transform, Se3Transform)]) -> Option<Se3Transform> {
    // S_ab = sum beta_a alpha_b.
    let mut s = [[0.0; 3]; 3];
    for (a, b) in pairs {
        let alpha = crate::matrix_to_rodrigues(a.rotation);
        let beta = crate::matrix_to_rodrigues(b.rotation);
        let alpha = [alpha.x, alpha.y, alpha.z];
        let beta = [beta.x, beta.y, beta.z];
        for i in 0..3 {
            for j in 0..3 {
                s[i][j] += beta[i] * alpha[j];
            }
        }
    }
    let n = [
        [
            s[0][0] + s[1][1] + s[2][2],
            s[1][2] - s[2][1],
            s[2][0] - s[0][2],
            s[0][1] - s[1][0],
        ],
        [
            s[1][2] - s[2][1],
            s[0][0] - s[1][1] - s[2][2],
            s[0][1] + s[1][0],
            s[2][0] + s[0][2],
        ],
        [
            s[2][0] - s[0][2],
            s[0][1] + s[1][0],
            -s[0][0] + s[1][1] - s[2][2],
            s[1][2] + s[2][1],
        ],
        [
            s[0][1] - s[1][0],
            s[2][0] + s[0][2],
            s[1][2] + s[2][1],
            -s[0][0] - s[1][1] + s[2][2],
        ],
    ];
    // The largest eigenvector of N is the smallest of -N.
    let mut negated = [[0.0; 4]; 4];
    for (row, n_row) in negated.iter_mut().zip(&n) {
        for (value, n_value) in row.iter_mut().zip(n_row) {
            *value = -n_value;
        }
    }
    let q = crate::camera::bundle::smallest_eigenvector(negated);
    let rotation = crate::rotation_matrix_from_quaternion(crate::Quaternion {
        w: q[0],
        x: q[1],
        y: q[2],
        z: q[3],
    });
    let mut normal = [[0.0; 3]; 3];
    let mut rhs = [0.0; 3];
    for (a, b) in pairs {
        let mut m = a.rotation.m;
        for (i, row) in m.iter_mut().enumerate() {
            row[i] -= 1.0;
        }
        let tb = transform_point(
            &Se3Transform {
                rotation,
                translation: Translation3 {
                    x: -a.translation.x,
                    y: -a.translation.y,
                    z: -a.translation.z,
                },
            },
            Point3 {
                x: b.translation.x,
                y: b.translation.y,
                z: b.translation.z,
            },
        );
        let r = [tb.x, tb.y, tb.z];
        for i in 0..3 {
            for j in 0..3 {
                normal[i][j] += m[0][i] * m[0][j] + m[1][i] * m[1][j] + m[2][i] * m[2][j];
            }
            rhs[i] += m[0][i] * r[0] + m[1][i] * r[1] + m[2][i] * r[2];
        }
    }
    // A translation is pinned by rotations about two axes; reject a
    // near-singular system rather than return an arbitrary one.
    let trace = normal[0][0] + normal[1][1] + normal[2][2];
    let det = normal[0][0] * (normal[1][1] * normal[2][2] - normal[1][2] * normal[2][1])
        - normal[0][1] * (normal[1][0] * normal[2][2] - normal[1][2] * normal[2][0])
        + normal[0][2] * (normal[1][0] * normal[2][1] - normal[1][1] * normal[2][0]);
    if trace.is_nan() || trace <= 0.0 || det < 1e-6 * trace * trace * trace {
        return None;
    }
    let t = cholesky_solve(&normal, &rhs)?;
    Some(Se3Transform {
        rotation,
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    })
}
