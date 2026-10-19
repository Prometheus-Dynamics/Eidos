//! The similarity group Sim(3): rotations, translations and positive scales,
//! as a Lie group with the same conventions as SE(3) (see the module docs of
//! [`super`]).
//!
//! - A similarity `S = (s, R, t)` maps `p` to `s R p + t`. It composes as the
//!   4x4 matrices `[[s R, t], [0, 1]]` do: `sim3_compose(a, b)` is `a b`.
//! - The tangent is `xi = [rho, phi, sigma]`: translation, rotation (axis
//!   angle), then the log-scale `sigma`, so `s = e^sigma`. Every component
//!   is in the same units as its SE(3) counterpart, and `sigma` is
//!   dimensionless.
//! - [`sim3_exp`] is the matrix exponential of `[[sigma I + hat(phi), rho],
//!   [0, 0]]`: `R = exp(phi)`, `s = e^sigma`, `t = W(phi, sigma) rho` with
//!   `W = integral over [0, 1] of e^(u sigma) exp(u hat(phi)) du`, written
//!   in closed form. [`sim3_log`] inverts it.
//! - A right perturbation `S exp(d)` equals the left one `exp(Ad_S d) S`,
//!   with the adjoint [`sim3_adjoint`].
//!
//! Every function is closed form. Near zero angle and zero log-scale the
//! series take over, so the maps are accurate at identity.

use super::{Matrix3, Vector3, so3_exp, so3_hat, so3_log};
use crate::types::mat3_mul;
use crate::{RotationMatrix3, Sim3Transform, Translation3};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A Sim(3) tangent `[rho, phi, sigma]`.
pub type Vector7 = [f64; 7];
/// A row-major 7x7 matrix over Sim(3) tangents.
pub type Matrix7 = [[f64; 7]; 7];

/// Below this angle (and this `|z|`) the closed forms use their series.
const SERIES: f64 = 1e-2;
/// Below this angle the `W` coefficients take their limits at zero angle.
const ZERO_ANGLE: f64 = 1e-4;

/// The identity similarity.
pub fn sim3_identity() -> Sim3Transform {
    sim3_from_se3(crate::se3_identity())
}

/// A rigid pose as a similarity with unit scale.
pub fn sim3_from_se3(pose: crate::Se3Transform) -> Sim3Transform {
    Sim3Transform {
        rotation: pose.rotation,
        translation: pose.translation,
        scale: 1.0,
    }
}

/// The inverse similarity: `(1/s, R^T, -R^T t / s)`.
pub fn sim3_inverse(transform: Sim3Transform) -> Sim3Transform {
    let r_t = transpose3(transform.rotation.m);
    let t = mat3_vec(
        r_t,
        [
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
        ],
    );
    let inv = 1.0 / transform.scale;
    Sim3Transform {
        rotation: RotationMatrix3 { m: r_t },
        translation: Translation3 {
            x: -inv * t[0],
            y: -inv * t[1],
            z: -inv * t[2],
        },
        scale: inv,
    }
}

/// `a b`: scales multiply, rotations multiply, and `b`'s translation is
/// scaled and rotated by `a` before `a`'s translation is added.
pub fn sim3_compose(a: Sim3Transform, b: Sim3Transform) -> Sim3Transform {
    let rotation = mat3_mul(a.rotation.m, b.rotation.m);
    let bt = mat3_vec(
        a.rotation.m,
        [b.translation.x, b.translation.y, b.translation.z],
    );
    Sim3Transform {
        rotation: RotationMatrix3 { m: rotation },
        translation: Translation3 {
            x: a.translation.x + a.scale * bt[0],
            y: a.translation.y + a.scale * bt[1],
            z: a.translation.z + a.scale * bt[2],
        },
        scale: a.scale * b.scale,
    }
}

/// `S p = s R p + t`.
pub fn sim3_act(transform: &Sim3Transform, point: Vector3) -> Vector3 {
    let p = mat3_vec(transform.rotation.m, point);
    [
        transform.scale * p[0] + transform.translation.x,
        transform.scale * p[1] + transform.translation.y,
        transform.scale * p[2] + transform.translation.z,
    ]
}

/// The adjoint over `[rho, phi, sigma]` tangents:
/// `[[s R, hat(t) R, -t], [0, R, 0], [0, 0, 1]]`, so that
/// `S exp(d) S^-1 = exp(Ad_S d)`.
pub fn sim3_adjoint(transform: Sim3Transform) -> Matrix7 {
    let r = transform.rotation.m;
    let t = [
        transform.translation.x,
        transform.translation.y,
        transform.translation.z,
    ];
    let tr = mat3_mul(so3_hat(t), r);
    let mut out = [[0.0; 7]; 7];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = transform.scale * r[i][j];
            out[i][j + 3] = tr[i][j];
            out[i + 3][j + 3] = r[i][j];
        }
        out[i][6] = -t[i];
    }
    out[6][6] = 1.0;
    out
}

/// `S exp(delta)`: a similarity moved by a tangent step in its own frame
/// (the right retraction solvers use).
pub fn sim3_retract(transform: Sim3Transform, delta: Vector7) -> Sim3Transform {
    sim3_compose(transform, sim3_exp(delta))
}

/// The similarity `exp(xi)` of a Sim(3) tangent `xi = [rho, phi, sigma]`.
pub fn sim3_exp(xi: Vector7) -> Sim3Transform {
    let rho = [xi[0], xi[1], xi[2]];
    let phi = [xi[3], xi[4], xi[5]];
    let sigma = xi[6];
    let w = sim3_w(phi, sigma);
    let t = mat3_vec(w, rho);
    Sim3Transform {
        rotation: so3_exp(phi),
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
        scale: sigma.exp(),
    }
}

/// The Sim(3) tangent `[rho, phi, sigma]` of a similarity; the inverse of
/// [`sim3_exp`]. Its rotation is the principal logarithm (angle in `[0, pi]`).
pub fn sim3_log(transform: Sim3Transform) -> Vector7 {
    let phi = so3_log(transform.rotation);
    let sigma = transform.scale.ln();
    let t = [
        transform.translation.x,
        transform.translation.y,
        transform.translation.z,
    ];
    let rho = mat3_vec(inverse3(sim3_w(phi, sigma)), t);
    [rho[0], rho[1], rho[2], phi[0], phi[1], phi[2], sigma]
}

/// `W(phi, sigma) = alpha I + B hat(phi) + C hat(phi)^2`, the matrix that
/// carries the translation tangent to the translation: `t = W rho`.
///
/// With `z = sigma + i theta` and `q = (e^z - 1) / z`:
/// `alpha = (e^sigma - 1) / sigma`, `B = Im(q) / theta`,
/// `C = (alpha - Re(q)) / theta^2`.
fn sim3_w(phi: Vector3, sigma: f64) -> Matrix3 {
    let theta2 = phi[0] * phi[0] + phi[1] * phi[1] + phi[2] * phi[2];
    let theta = theta2.sqrt();
    let alpha = if sigma.abs() < ZERO_ANGLE * ZERO_ANGLE {
        1.0 + 0.5 * sigma
    } else {
        (sigma.exp() - 1.0) / sigma
    };
    let (b, c) = if theta < ZERO_ANGLE {
        // The limits at zero angle: the cancellation in C would be the
        // same size as C itself, but C multiplies hat(phi)^2 = O(theta^2).
        (0.5 + sigma / 3.0, 1.0 / 6.0 + sigma / 8.0)
    } else {
        let (q_re, q_im) = exp_ratio(sigma, theta);
        (q_im / theta, (alpha - q_re) / theta2)
    };
    let omega = so3_hat(phi);
    let omega2 = mat3_mul(omega, omega);
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = b * omega[i][j] + c * omega2[i][j];
        }
        out[i][i] += alpha;
    }
    out
}

/// `(Re q, Im q)` for `q = (e^z - 1) / z`, `z = sigma + i theta`.
fn exp_ratio(sigma: f64, theta: f64) -> (f64, f64) {
    let (zr, zi) = (sigma, theta);
    let modulus2 = zr * zr + zi * zi;
    if modulus2.sqrt() < SERIES {
        // 1 + z/2 + z^2/6 + ... to the sixth power (error below 1e-14).
        let mut sum = (1.0, 0.0);
        let mut term = (1.0, 0.0);
        for n in 1..=6 {
            term = complex_mul(term, (zr, zi));
            let factor = 1.0 / (n as f64 + 1.0) / (1..=n).map(|k| k as f64).product::<f64>();
            sum = (sum.0 + factor * term.0, sum.1 + factor * term.1);
        }
        return sum;
    }
    let e = sigma.exp();
    let (s, c) = (theta.sin(), theta.cos());
    let num = (e * c - 1.0, e * s);
    // num / z = num conj(z) / |z|^2
    (
        (num.0 * zr + num.1 * zi) / modulus2,
        (num.1 * zr - num.0 * zi) / modulus2,
    )
}

fn complex_mul(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn transpose3(m: Matrix3) -> Matrix3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

fn mat3_vec(m: Matrix3, v: Vector3) -> Vector3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// The inverse of a 3x3 matrix by cofactors (the matrices here are never
/// singular for finite inputs: `W` has `alpha` on the axis of rotation).
fn inverse3(m: Matrix3) -> Matrix3 {
    let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    let c01 = m[1][2] * m[2][0] - m[1][0] * m[2][2];
    let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
    let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
    let inv = 1.0 / det;
    [
        [
            c00 * inv,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv,
        ],
        [
            c01 * inv,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv,
        ],
        [
            c02 * inv,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv,
        ],
    ]
}
