//! Refinement of a square's pose from its four corners: what
//! [`super::refine_pose_lm`] finds, at a fraction of its work.
//!
//! The four corners of a square of half edge `h` are `(±h, ±h, 0)`, so
//! their camera points are sums of the rotation's first two columns. One
//! pass over the corners at a trial pose gives its cost and its normal
//! equations together (nearly every step is taken, so the next step's
//! equations are already there); the 6x6 system is solved by `L D L^T`
//! (it is symmetric and, damped, positive definite), and the search ends
//! when the linear model promises no real decrease, before the pass that
//! would only confirm it.

use super::{MAX_LAMBDA, PnpRefineResult};
use crate::types::mat3_mul;
use crate::{
    CameraCalibration, LensModel, PixelCoordinate, Point3, RotationMatrix3, Se3Transform,
    Translation3, project_camera_point_with_jacobian, so3_exp,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The share of the cost a step must promise to remove to be worth taking:
/// below it the corners would move by under a ten-thousandth of their residual.
const PROMISED_DECREASE: f64 = 1e-8;

/// The damping a refinement starts with, relative to the normal matrix's
/// diagonal: IPPE starts within a step or two of the minimum, so nearly a
/// plain Gauss-Newton step.
const FIRST_LAMBDA: f64 = 1e-6;

/// A pose's sum of squared pixel residuals over the corners, and `J^T J`
/// (its upper triangle) and `J^T r` over the rotation increment (first
/// three) and the translation (last three).
struct Pass {
    cost: f64,
    normal: [[f64; 6]; 6],
    gradient: [f64; 6],
}

/// A value at each of the four corners.
type Corners = [f64; 4];

/// The two image rows at each corner: the residual, and its Jacobian over
/// the camera point.
#[derive(Default)]
struct Projected {
    residual: [Corners; 2],
    jacobian: [[Corners; 3]; 2],
}

/// The corners' pixels at the camera points `camera` against `pixels`,
/// through a pinhole lens: `project_camera_point_with_jacobian`'s
/// arithmetic, four corners at a time. `None` when a corner is not in front
/// of the camera or the lens has a pole there (the general projection
/// decides those).
#[inline(always)]
fn project_pinhole(
    camera: &[Corners; 3],
    pixels: &[Corners; 2],
    calibration: &CameraCalibration,
) -> Option<Projected> {
    let k = calibration.intrinsics;
    let dist = calibration.distortion;
    let mut out = Projected::default();
    let mut usable = true;
    for n in 0..4 {
        let inv_z = 1.0 / camera[2][n];
        let x = camera[0][n] * inv_z;
        let y = camera[1][n] * inv_z;
        let r2 = x * x + y * y;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let numerator = 1.0 + dist.k1 * r2 + dist.k2 * r4 + dist.k3 * r6;
        let d_numerator = dist.k1 + 2.0 * dist.k2 * r2 + 3.0 * dist.k3 * r4;
        let denominator = 1.0 + dist.k4 * r2 + dist.k5 * r4 + dist.k6 * r6;
        let d_denominator = dist.k4 + 2.0 * dist.k5 * r2 + 3.0 * dist.k6 * r4;
        usable &= (camera[2][n] > 1e-9) & (denominator.abs() > 1e-12);
        let inv = 1.0 / denominator;
        let radial = numerator * inv;
        let d_radial = (d_numerator - radial * d_denominator) * inv;
        let xy2 = 2.0 * x * y;
        let dx = x * radial + dist.p1 * xy2 + dist.p2 * (r2 + 2.0 * x * x);
        let dy = y * radial + dist.p1 * (r2 + 2.0 * y * y) + dist.p2 * xy2;
        // d(distorted)/d(normalized), symmetric.
        let d01 = xy2 * d_radial + 2.0 * dist.p1 * x + 2.0 * dist.p2 * y;
        let d00 = radial + 2.0 * x * x * d_radial + 2.0 * dist.p1 * y + 6.0 * dist.p2 * x;
        let d11 = radial + 2.0 * y * y * d_radial + 6.0 * dist.p1 * y + 2.0 * dist.p2 * x;
        out.residual[0][n] = pixels[0][n] - (k.fx * dx + k.skew * dy + k.cx);
        out.residual[1][n] = pixels[1][n] - (k.fy * dy + k.cy);
        let u_x = (k.fx * d00 + k.skew * d01) * inv_z;
        let u_y = (k.fx * d01 + k.skew * d11) * inv_z;
        let v_x = k.fy * d01 * inv_z;
        let v_y = k.fy * d11 * inv_z;
        out.jacobian[0][0][n] = u_x;
        out.jacobian[0][1][n] = u_y;
        out.jacobian[0][2][n] = -(u_x * x + u_y * y);
        out.jacobian[1][0][n] = v_x;
        out.jacobian[1][1][n] = v_y;
        out.jacobian[1][2][n] = -(v_x * x + v_y * y);
    }
    usable.then_some(out)
}

/// [`project_pinhole`] through any lens, a corner at a time.
fn project_any(
    camera: &[Corners; 3],
    pixels: &[Corners; 2],
    calibration: &CameraCalibration,
) -> Option<Projected> {
    let mut out = Projected::default();
    for n in 0..4 {
        let point = Point3 {
            x: camera[0][n],
            y: camera[1][n],
            z: camera[2][n],
        };
        let (pixel, jacobian) = project_camera_point_with_jacobian(point, calibration)?;
        out.residual[0][n] = pixels[0][n] - pixel.u;
        out.residual[1][n] = pixels[1][n] - pixel.v;
        for row in 0..2 {
            for (k, value) in jacobian[row].into_iter().enumerate() {
                out.jacobian[row][k][n] = value;
            }
        }
    }
    Some(out)
}

/// `a . b + c . d`.
#[inline(always)]
fn dot2(a: &Corners, b: &Corners, c: &Corners, d: &Corners) -> f64 {
    let low = [
        a[0] * b[0] + c[0] * d[0] + (a[2] * b[2] + c[2] * d[2]),
        a[1] * b[1] + c[1] * d[1] + (a[3] * b[3] + c[3] * d[3]),
    ];
    low[0] + low[1]
}

/// The pass at `pose`, or `None` when a corner does not project.
fn pass(
    half: f64,
    pixels: &[Corners; 2],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
) -> Option<Pass> {
    let m = &pose.rotation.m;
    let t = [pose.translation.x, pose.translation.y, pose.translation.z];
    // The corners about the square's centre, and from the camera.
    let mut q = [[0.0f64; 4]; 3];
    let mut camera = [[0.0f64; 4]; 3];
    for k in 0..3 {
        let (x, y) = (m[k][0] * half, m[k][1] * half);
        q[k] = [-x - y, x - y, x + y, y - x];
        camera[k] = q[k].map(|v| v + t[k]);
    }
    let pinhole = match calibration.lens_model {
        LensModel::Pinhole => project_pinhole(&camera, pixels, calibration),
        LensModel::Fisheye => None,
    };
    let projected = match pinhole {
        Some(projected) => projected,
        None => project_any(&camera, pixels, calibration)?,
    };
    // Each row's Jacobian over the increments: a rotation increment w moves
    // the camera point by w x q, so its columns are q x (the point's).
    let mut columns = [[[0.0f64; 4]; 6]; 2];
    for (columns, j) in columns.iter_mut().zip(&projected.jacobian) {
        for n in 0..4 {
            columns[0][n] = q[1][n] * j[2][n] - q[2][n] * j[1][n];
            columns[1][n] = q[2][n] * j[0][n] - q[0][n] * j[2][n];
            columns[2][n] = q[0][n] * j[1][n] - q[1][n] * j[0][n];
        }
        columns[3] = j[0];
        columns[4] = j[1];
        columns[5] = j[2];
    }
    let [u, v] = &columns;
    let [ru, rv] = &projected.residual;
    let mut normal = [[0.0f64; 6]; 6];
    let mut gradient = [0.0f64; 6];
    for a in 0..6 {
        for b in a..6 {
            normal[a][b] = dot2(&u[a], &u[b], &v[a], &v[b]);
        }
        gradient[a] = dot2(&u[a], ru, &v[a], rv);
    }
    let cost = dot2(ru, ru, rv, rv);
    cost.is_finite().then_some(Pass {
        cost,
        normal,
        gradient,
    })
}

/// Solves `A x = b` for the symmetric positive definite `A` whose upper
/// triangle is `a`'s, by `A = L D L^T`; `None` when it is not positive
/// definite (or not finite).
fn solve_spd_6x6(a: &[[f64; 6]; 6], b: &[f64; 6]) -> Option<[f64; 6]> {
    // Row `c` of `u` is `D L^T`'s, `x` runs `L^-1 b`.
    let mut u = *a;
    let mut x = *b;
    let mut inverse = [0.0f64; 6];
    for c in 0..6 {
        let d = u[c][c];
        if d.is_nan() || d <= 1e-300 {
            return None;
        }
        inverse[c] = 1.0 / d;
        for r in c + 1..6 {
            let factor = u[c][r] * inverse[c];
            for k in r..6 {
                u[r][k] -= factor * u[c][k];
            }
            x[r] -= factor * x[c];
        }
    }
    for r in (0..6).rev() {
        let mut sum = x[r];
        for k in r + 1..6 {
            sum -= u[r][k] * x[k];
        }
        x[r] = sum * inverse[r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// The rotation of the axis-angle vector `w`: [`so3_exp`], by its series
/// (to rounding) for the small angles a refinement's steps have.
fn increment_rotation(w: [f64; 3]) -> [[f64; 3]; 3] {
    let t2 = w[0] * w[0] + w[1] * w[1] + w[2] * w[2];
    if t2 > 0.04 {
        return so3_exp(w).m;
    }
    // sin(t) / t and (1 - cos(t)) / t^2.
    let s = 1.0
        + t2 * (-1.0 / 6.0 + t2 * (1.0 / 120.0 + t2 * (-1.0 / 5040.0 + t2 * (1.0 / 362_880.0))));
    let c = 0.5
        + t2 * (-1.0 / 24.0
            + t2 * (1.0 / 720.0 + t2 * (-1.0 / 40_320.0 + t2 * (1.0 / 3_628_800.0))));
    let [x, y, z] = w;
    [
        [
            1.0 - c * (y * y + z * z),
            c * x * y - s * z,
            c * x * z + s * y,
        ],
        [
            c * x * y + s * z,
            1.0 - c * (x * x + z * z),
            c * y * z - s * x,
        ],
        [
            c * x * z - s * y,
            c * y * z + s * x,
            1.0 - c * (x * x + y * y),
        ],
    ]
}

/// Refines `initial`, the pose of a square of edge `side`, by
/// Levenberg-Marquardt on the plain squared pixel residuals of its corners,
/// in at most `max_iterations` accepted steps. `None` when `initial` puts a
/// corner behind the camera.
pub(super) fn refine_square(
    corners: &[PixelCoordinate; 4],
    side: f64,
    calibration: &CameraCalibration,
    initial: Se3Transform,
    max_iterations: u32,
) -> Option<PnpRefineResult> {
    let half = side * 0.5;
    let pixels = [corners.map(|c| c.u), corners.map(|c| c.v)];
    let mut pose = initial;
    let mut at = pass(half, &pixels, calibration, &pose)?;
    let initial_rms_px = (at.cost / 4.0).sqrt();
    let mut iterations = 0;
    let mut lambda = FIRST_LAMBDA;
    'outer: for _ in 0..max_iterations {
        // Fits exactly: nothing is left to remove but rounding.
        if at.cost <= 4e-20 {
            break;
        }
        loop {
            let mut damped = at.normal;
            let mut damping = [0.0f64; 6];
            for (r, damping) in damping.iter_mut().enumerate() {
                *damping = lambda * at.normal[r][r].max(1e-12);
                damped[r][r] += *damping;
            }
            if let Some(step) = solve_spd_6x6(&damped, &at.gradient) {
                // What the linear model says the step takes off the cost:
                // 2 s.g - s.N s, with (N + D) s = g.
                let mut promised = 0.0;
                for r in 0..6 {
                    promised += step[r] * (at.gradient[r] + damping[r] * step[r]);
                }
                if promised <= PROMISED_DECREASE * at.cost {
                    break 'outer;
                }
                let candidate = Se3Transform {
                    rotation: RotationMatrix3 {
                        m: mat3_mul(
                            increment_rotation([step[0], step[1], step[2]]),
                            pose.rotation.m,
                        ),
                    },
                    translation: Translation3 {
                        x: pose.translation.x + step[3],
                        y: pose.translation.y + step[4],
                        z: pose.translation.z + step[5],
                    },
                };
                match pass(half, &pixels, calibration, &candidate) {
                    Some(next) if next.cost < at.cost => {
                        pose = candidate;
                        at = next;
                        iterations += 1;
                        lambda = (lambda * 0.1).max(1e-12);
                        break;
                    }
                    _ => {}
                }
            }
            lambda *= 10.0;
            if lambda > MAX_LAMBDA {
                break 'outer;
            }
        }
    }
    Some(PnpRefineResult {
        camera_from_object: pose,
        rms_px: (at.cost / 4.0).sqrt(),
        initial_rms_px,
        iterations,
    })
}
