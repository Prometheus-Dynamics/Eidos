//! The rotation group SO(3), the rigid-motion group SE(3) and the similarity
//! group Sim(3) (rotations, translations and positive scales, in `sim3`)
//! as Lie groups: exponential and logarithm maps, adjoints and Jacobians, for
//! solvers that update rotations and poses on the manifold.
//!
//! Conventions:
//!
//! - A rotation tangent is an axis-angle vector `phi` (radians, the same as
//!   a [`RodriguesVector`]); [`so3_exp`] is Rodrigues' formula.
//! - An SE(3) tangent is `xi = [rho, phi]`: translation part first, then
//!   rotation. [`se3_exp`] gives `R = exp(phi)` and `t = J_l(phi) rho`.
//! - A pose `T` acts on points as `T p = R p + t`, and composes as the
//!   matrices do (`se3_compose(a, b)` is `a b`).
//! - Jacobians follow Barfoot's conventions (*State Estimation*, 2017): for small
//!   `d`, `exp(x + d) ~ exp(J_l(x) d) exp(x) ~ exp(x) exp(J_r(x) d)`, with
//!   `J_r(x) = J_l(-x)`. A right perturbation `T exp(d)` equals the left one
//!   `exp(Ad_T d) T`.
//!
//! Every function is closed form with series near zero angle, and
//! [`so3_log`] is accurate up to and at a half turn.

mod sim3;

use crate::types::mat3_mul;
use crate::{RodriguesVector, RotationMatrix3, Se3Transform, Translation3};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub use sim3::{
    Matrix7, Vector7, sim3_act, sim3_adjoint, sim3_compose, sim3_exp, sim3_from_se3, sim3_identity,
    sim3_inverse, sim3_log, sim3_retract,
};

/// A 3-vector.
pub type Vector3 = [f64; 3];
/// A row-major 3x3 matrix.
pub type Matrix3 = [[f64; 3]; 3];
/// An SE(3) tangent `[rho, phi]` (translation, then rotation).
pub type Vector6 = [f64; 6];
/// A row-major 6x6 matrix over SE(3) tangents.
pub type Matrix6 = [[f64; 6]; 6];

/// Below this angle the Jacobians and the SE(3) maps use their series.
const SMALL_ANGLE: f64 = 1e-4;

const IDENTITY3: Matrix3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The skew-symmetric matrix of `w`: `so3_hat(w) v = w x v`.
pub fn so3_hat(w: Vector3) -> Matrix3 {
    [[0.0, -w[2], w[1]], [w[2], 0.0, -w[0]], [-w[1], w[0], 0.0]]
}

/// The vector of a skew-symmetric matrix (the inverse of [`so3_hat`]); the
/// symmetric part of `m` is ignored.
pub fn so3_vee(m: Matrix3) -> Vector3 {
    [
        0.5 * (m[2][1] - m[1][2]),
        0.5 * (m[0][2] - m[2][0]),
        0.5 * (m[1][0] - m[0][1]),
    ]
}

/// The transpose of a 3x3 matrix.
pub(crate) fn transpose3(m: Matrix3) -> Matrix3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

/// The nearest rotation to a near-rotation matrix (polar projection). Long
/// chains of products, and a transpose used as an inverse, let a rotation's
/// small scale and skew error grow; projecting keeps it on SO(3).
pub fn so3_orthonormalize(rotation: RotationMatrix3) -> RotationMatrix3 {
    crate::rig::orthonormalize(rotation.m)
}

/// The rotation `exp(hat(phi))`: Rodrigues' formula, a turn of `|phi|`
/// radians about `phi`'s direction.
pub fn so3_exp(phi: Vector3) -> RotationMatrix3 {
    let theta = (phi[0] * phi[0] + phi[1] * phi[1] + phi[2] * phi[2]).sqrt();
    if theta <= 1e-12 {
        return RotationMatrix3 { m: IDENTITY3 };
    }
    let kx = phi[0] / theta;
    let ky = phi[1] / theta;
    let kz = phi[2] / theta;
    let c = theta.cos();
    let s = theta.sin();
    let v = 1.0 - c;
    RotationMatrix3 {
        m: [
            [kx * kx * v + c, kx * ky * v - kz * s, kx * kz * v + ky * s],
            [ky * kx * v + kz * s, ky * ky * v + c, ky * kz * v - kx * s],
            [kz * kx * v - ky * s, kz * ky * v + kx * s, kz * kz * v + c],
        ],
    }
}

/// The axis-angle vector of a rotation, with angle in `[0, pi]`; the
/// inverse of [`so3_exp`]. At a half turn either axis sign describes the
/// rotation; the one the antisymmetric part leans to is returned.
pub fn so3_log(rotation: RotationMatrix3) -> Vector3 {
    let m = rotation.m;
    let cos_theta = ((m[0][0] + m[1][1] + m[2][2] - 1.0) * 0.5).clamp(-1.0, 1.0);
    // vee(R - R^T) / 2 = sin(theta) axis.
    let v = so3_vee(m);
    let sin_theta = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let theta = sin_theta.atan2(cos_theta);
    if cos_theta > -0.9 {
        // theta / sin(theta), by its series near zero.
        let scale = if theta < SMALL_ANGLE {
            1.0 + theta * theta / 6.0
        } else {
            theta / sin_theta
        };
        return [v[0] * scale, v[1] * scale, v[2] * scale];
    }
    // Near a half turn sin(theta) carries no axis; the symmetric part does:
    // (R + R^T) / 2 = cos(theta) I + (1 - cos(theta)) k k^T.
    let one_minus_cos = 1.0 - cos_theta;
    let mut outer = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let symmetric = 0.5 * (m[i][j] + m[j][i]);
            let identity = if i == j { cos_theta } else { 0.0 };
            outer[i][j] = (symmetric - identity) / one_minus_cos;
        }
    }
    let mut pivot = 0;
    for i in 1..3 {
        if outer[i][i] > outer[pivot][pivot] {
            pivot = i;
        }
    }
    let norm = outer[pivot][pivot].max(0.0).sqrt();
    if norm <= 0.0 {
        return [0.0; 3];
    }
    let mut axis = [
        outer[pivot][0] / norm,
        outer[pivot][1] / norm,
        outer[pivot][2] / norm,
    ];
    let axis_norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    for value in &mut axis {
        *value /= axis_norm;
    }
    if axis[0] * v[0] + axis[1] * v[1] + axis[2] * v[2] < 0.0 {
        for value in &mut axis {
            *value = -*value;
        }
    }
    [axis[0] * theta, axis[1] * theta, axis[2] * theta]
}

/// The left Jacobian of SO(3), `J_l(phi) = sum_n hat(phi)^n / (n + 1)!`.
pub fn so3_left_jacobian(phi: Vector3) -> Matrix3 {
    let theta2 = dot3(phi, phi);
    let theta = theta2.sqrt();
    let (a, b) = if theta < SMALL_ANGLE {
        (0.5 - theta2 / 24.0, 1.0 / 6.0 - theta2 / 120.0)
    } else {
        (
            (1.0 - theta.cos()) / theta2,
            (theta - theta.sin()) / (theta2 * theta),
        )
    };
    let k = so3_hat(phi);
    let k2 = mat3_mul(k, k);
    let mut out = IDENTITY3;
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] += a * k[i][j] + b * k2[i][j];
        }
    }
    out
}

/// The inverse of [`so3_left_jacobian`], for angles below a full turn.
pub fn so3_left_jacobian_inverse(phi: Vector3) -> Matrix3 {
    let theta2 = dot3(phi, phi);
    let theta = theta2.sqrt();
    let b = if theta < SMALL_ANGLE {
        1.0 / 12.0 + theta2 / 720.0
    } else {
        1.0 / theta2 - (1.0 + theta.cos()) / (2.0 * theta * theta.sin())
    };
    let k = so3_hat(phi);
    let k2 = mat3_mul(k, k);
    let mut out = IDENTITY3;
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] += -0.5 * k[i][j] + b * k2[i][j];
        }
    }
    out
}

/// The right Jacobian of SO(3), `J_r(phi) = J_l(-phi)`.
pub fn so3_right_jacobian(phi: Vector3) -> Matrix3 {
    so3_left_jacobian(neg3(phi))
}

/// The inverse of [`so3_right_jacobian`].
pub fn so3_right_jacobian_inverse(phi: Vector3) -> Matrix3 {
    so3_left_jacobian_inverse(neg3(phi))
}

/// The pose `exp(xi)` of an SE(3) tangent `xi = [rho, phi]`.
pub fn se3_exp(xi: Vector6) -> Se3Transform {
    let rho = [xi[0], xi[1], xi[2]];
    let phi = [xi[3], xi[4], xi[5]];
    let t = mat3_vec(so3_left_jacobian(phi), rho);
    Se3Transform {
        rotation: so3_exp(phi),
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

/// The SE(3) tangent `[rho, phi]` of a pose; the inverse of [`se3_exp`].
pub fn se3_log(pose: Se3Transform) -> Vector6 {
    let phi = so3_log(pose.rotation);
    let t = [pose.translation.x, pose.translation.y, pose.translation.z];
    let rho = mat3_vec(so3_left_jacobian_inverse(phi), t);
    [rho[0], rho[1], rho[2], phi[0], phi[1], phi[2]]
}

/// The adjoint of a pose over `[rho, phi]` tangents:
/// `[[R, hat(t) R], [0, R]]`, so that `T exp(d) T^-1 = exp(Ad_T d)`.
pub fn se3_adjoint(pose: Se3Transform) -> Matrix6 {
    let r = pose.rotation.m;
    let t = pose.translation;
    let tr = mat3_mul(so3_hat([t.x, t.y, t.z]), r);
    let mut out = [[0.0; 6]; 6];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = r[i][j];
            out[i][j + 3] = tr[i][j];
            out[i + 3][j + 3] = r[i][j];
        }
    }
    out
}

/// The adjoint of a pose over `[w, v]` tangents, rotation first:
/// `[[R, 0], [hat(t) R, R]]`, so that `T exp(eta) = exp(Ad eta) T` for every
/// tangent `eta`. A right perturbation of `T` in its own frame becomes the
/// left perturbation `Ad eta` in the frame `T` maps into; the rotation's
/// centre is `T`'s origin, so `Ad` moves the translation by `hat(t) R w`.
pub fn se3_adjoint_wv(pose: Se3Transform) -> Matrix6 {
    let r = pose.rotation.m;
    let t = pose.translation;
    let tr = mat3_mul(so3_hat([t.x, t.y, t.z]), r);
    let mut out = [[0.0; 6]; 6];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = r[i][j];
            out[i + 3][j] = tr[i][j];
            out[i + 3][j + 3] = r[i][j];
        }
    }
    out
}

/// The covariance `A C A^T` of a `[w, v]` tangent `C` moved by the pose's
/// adjoint `A` ([`se3_adjoint_wv`]): the covariance of the same perturbation
/// expressed in the frame the pose maps into.
pub fn se3_adjoint_covariance(pose: Se3Transform, covariance: &Matrix6) -> Matrix6 {
    let a = se3_adjoint_wv(pose);
    let mut ac = [[0.0; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            ac[i][j] = (0..6).map(|k| a[i][k] * covariance[k][j]).sum();
        }
    }
    let mut out = [[0.0; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            out[i][j] = (0..6).map(|k| ac[i][k] * a[j][k]).sum();
        }
    }
    out
}

/// The left Jacobian of SE(3), `[[J_l(phi), Q(rho, phi)], [0, J_l(phi)]]`.
pub fn se3_left_jacobian(xi: Vector6) -> Matrix6 {
    let phi = [xi[3], xi[4], xi[5]];
    let j = so3_left_jacobian(phi);
    let q = se3_q(xi);
    let mut out = [[0.0; 6]; 6];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = j[r][c];
            out[r][c + 3] = q[r][c];
            out[r + 3][c + 3] = j[r][c];
        }
    }
    out
}

/// The inverse of [`se3_left_jacobian`]:
/// `[[J^-1, -J^-1 Q J^-1], [0, J^-1]]`.
pub fn se3_left_jacobian_inverse(xi: Vector6) -> Matrix6 {
    let phi = [xi[3], xi[4], xi[5]];
    let j_inv = so3_left_jacobian_inverse(phi);
    let q = se3_q(xi);
    let corner = mat3_mul(mat3_mul(j_inv, q), j_inv);
    let mut out = [[0.0; 6]; 6];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = j_inv[r][c];
            out[r][c + 3] = -corner[r][c];
            out[r + 3][c + 3] = j_inv[r][c];
        }
    }
    out
}

/// The right Jacobian of SE(3), `J_r(xi) = J_l(-xi)`.
pub fn se3_right_jacobian(xi: Vector6) -> Matrix6 {
    se3_left_jacobian(neg6(xi))
}

/// The inverse of [`se3_right_jacobian`].
pub fn se3_right_jacobian_inverse(xi: Vector6) -> Matrix6 {
    se3_left_jacobian_inverse(neg6(xi))
}

/// `T p = R p + t`.
pub fn se3_act(pose: &Se3Transform, point: Vector3) -> Vector3 {
    let p = mat3_vec(pose.rotation.m, point);
    [
        p[0] + pose.translation.x,
        p[1] + pose.translation.y,
        p[2] + pose.translation.z,
    ]
}

/// `T exp(delta)`: a pose moved by a tangent step in its own frame (the
/// right retraction solvers use).
pub fn se3_retract(pose: Se3Transform, delta: Vector6) -> Se3Transform {
    crate::se3_compose(pose, se3_exp(delta))
}

/// Barfoot's `Q(rho, phi)`, the upper-right block of the SE(3) left
/// Jacobian.
fn se3_q(xi: Vector6) -> Matrix3 {
    let rho = so3_hat([xi[0], xi[1], xi[2]]);
    let phi = so3_hat([xi[3], xi[4], xi[5]]);
    let theta2 = xi[3] * xi[3] + xi[4] * xi[4] + xi[5] * xi[5];
    let theta = theta2.sqrt();
    let (c1, c2, c3) = if theta < SMALL_ANGLE {
        (
            1.0 / 6.0 - theta2 / 120.0,
            1.0 / 24.0 - theta2 / 720.0,
            1.0 / 120.0 - theta2 / 2520.0,
        )
    } else {
        let (s, c) = (theta.sin(), theta.cos());
        let theta4 = theta2 * theta2;
        (
            (theta - s) / (theta2 * theta),
            (theta2 + 2.0 * c - 2.0) / (2.0 * theta4),
            (2.0 * theta - 3.0 * s + theta * c) / (2.0 * theta4 * theta),
        )
    };
    let pr = mat3_mul(phi, rho);
    let rp = mat3_mul(rho, phi);
    let prp = mat3_mul(pr, phi);
    let ppr = mat3_mul(phi, pr);
    let rpp = mat3_mul(rp, phi);
    let prpp = mat3_mul(prp, phi);
    let pprp = mat3_mul(phi, prp);
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = 0.5 * rho[i][j]
                + c1 * (pr[i][j] + rp[i][j] + prp[i][j])
                + c2 * (ppr[i][j] + rpp[i][j] - 3.0 * prp[i][j])
                + c3 * (prpp[i][j] + pprp[i][j]);
        }
    }
    out
}

/// `phi` as a [`RodriguesVector`].
pub fn rodrigues_vector(phi: Vector3) -> RodriguesVector {
    RodriguesVector {
        x: phi[0],
        y: phi[1],
        z: phi[2],
    }
}

fn dot3(a: Vector3, b: Vector3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn neg3(a: Vector3) -> Vector3 {
    [-a[0], -a[1], -a[2]]
}

fn neg6(a: Vector6) -> Vector6 {
    [-a[0], -a[1], -a[2], -a[3], -a[4], -a[5]]
}

fn mat3_vec(m: Matrix3, v: Vector3) -> Vector3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}
