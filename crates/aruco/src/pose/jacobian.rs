//! Analytic derivatives of a tag's corners, for the pose covariances: the
//! pixel of each corner with respect to the pose, the tag's size, a known
//! tag's placement and the intrinsic parameters.
//!
//! The projection's derivative with respect to the camera-frame point comes
//! from [`eidos_calibration::project_camera_point_with_jacobian`]. The
//! intrinsics need the distortion's derivative with respect to each of its
//! coefficients, which follows the lens model (pinhole Brown-Conrady or
//! equidistant fisheye, whose unused coefficients have no derivative).

use eidos_calibration::{
    CameraCalibration, DistortionCoefficients, INTRINSIC_PARAMETERS, LensModel, Point2, Point3,
    RotationMatrix3, Se3Transform, distort_norm_with_jacobian, project_camera_point_with_jacobian,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The 2 x 3 derivative of a pixel with respect to the camera-frame point it
/// projects from.
pub(super) type PointJacobian = [[f64; 3]; 2];

/// `pose` applied to the point `p`.
pub(super) fn apply(pose: &Se3Transform, p: [f64; 3]) -> [f64; 3] {
    let m = pose.rotation.m;
    let t = pose.translation;
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + t.x,
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + t.y,
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + t.z,
    ]
}

/// `rotation` applied to the vector `p` (no translation).
pub(super) fn rotate(rotation: &RotationMatrix3, p: [f64; 3]) -> [f64; 3] {
    let m = rotation.m;
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2],
    ]
}

/// The pixel's derivative with respect to the camera-frame point `x`, or
/// `None` for a point not in front of the camera.
pub(super) fn point_jacobian(
    x: [f64; 3],
    calibration: &CameraCalibration,
) -> Option<PointJacobian> {
    let point = Point3 {
        x: x[0],
        y: x[1],
        z: x[2],
    };
    let (_, jacobian) = project_camera_point_with_jacobian(point, calibration)?;
    Some(jacobian)
}

/// The pixel's derivative with respect to the left perturbation `(w, v)` of
/// a point `r`, which moves to `r + w x r + v`: `d/dw = J (-[r]x)` and
/// `d/dv = J`, one row per pixel coordinate. The rotation columns come
/// first, as in [`crate::PoseCovarianceMatrix`].
pub(super) fn left_rows(jacobian: &PointJacobian, r: [f64; 3]) -> [[f64; 6]; 2] {
    let [px, py, pz] = r;
    let mut rows = [[0.0; 6]; 2];
    for (row, j) in rows.iter_mut().zip(jacobian) {
        let [a, b, c] = *j;
        // The row j times -[r]x = [[0, z, -y], [-z, 0, x], [y, -x, 0]].
        row[0] = -b * pz + c * py;
        row[1] = a * pz - c * px;
        row[2] = -a * py + b * px;
        row[3..].copy_from_slice(j);
    }
    rows
}

/// The pixel's derivative with respect to each intrinsic parameter at the
/// camera-frame point `x`, in [`eidos_calibration::IntrinsicsSigma`]'s order
/// (`fx`, `fy`, `cx`, `cy`, `k1` to `k6`, `p1`, `p2`), as `(du, dv)`. The
/// skew is not an estimated parameter and has no derivative here.
pub(super) fn intrinsic_derivatives(
    x: [f64; 3],
    calibration: &CameraCalibration,
) -> [[f64; 2]; INTRINSIC_PARAMETERS] {
    let normalized = Point2 {
        x: x[0] / x[2],
        y: x[1] / x[2],
    };
    let (distorted, _) =
        distort_norm_with_jacobian(normalized, calibration.distortion, calibration.lens_model);
    let k = calibration.intrinsics;
    let mut out = [[0.0; 2]; INTRINSIC_PARAMETERS];
    // u = fx x_d + skew y_d + cx and v = fy y_d + cy.
    out[0] = [distorted.x, 0.0];
    out[1] = [0.0, distorted.y];
    out[2] = [1.0, 0.0];
    out[3] = [0.0, 1.0];
    for (param, g) in out[4..].iter_mut().zip(distortion_derivatives(
        normalized,
        calibration.distortion,
        calibration.lens_model,
    )) {
        *param = [k.fx * g[0] + k.skew * g[1], k.fy * g[1]];
    }
    out
}

/// The distorted normalized point's derivative with respect to each
/// distortion coefficient (`k1` to `k6`, `p1`, `p2`), as `(dx_d, dy_d)`; the
/// coefficients a lens model does not use have zero derivative.
fn distortion_derivatives(p: Point2, d: DistortionCoefficients, lens: LensModel) -> [[f64; 2]; 8] {
    match lens {
        LensModel::Pinhole => pinhole_derivatives(p, d),
        LensModel::Fisheye => fisheye_derivatives(p),
    }
}

fn pinhole_derivatives(p: Point2, d: DistortionCoefficients) -> [[f64; 2]; 8] {
    let (x, y) = (p.x, p.y);
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let numerator = 1.0 + d.k1 * r2 + d.k2 * r4 + d.k3 * r6;
    let denominator = 1.0 + d.k4 * r2 + d.k5 * r4 + d.k6 * r6;
    // The radial factor's derivatives with respect to k1 to k6. Where the
    // distortion's guard takes the numerator alone, k4 to k6 do not act.
    let mut radial = [0.0; 6];
    if denominator.abs() <= 1e-12 {
        radial[..3].copy_from_slice(&[r2, r4, r6]);
    } else {
        let inverse = 1.0 / denominator;
        radial[..3].copy_from_slice(&[r2 * inverse, r4 * inverse, r6 * inverse]);
        let scale = -numerator * inverse * inverse;
        radial[3..].copy_from_slice(&[scale * r2, scale * r4, scale * r6]);
    }
    let mut out = [[0.0; 2]; 8];
    for (g, dr) in out.iter_mut().zip(radial) {
        *g = [x * dr, y * dr];
    }
    // x_d += 2 p1 x y + p2 (r2 + 2 x^2) and y_d += p1 (r2 + 2 y^2) + 2 p2 x y.
    out[6] = [2.0 * x * y, r2 + 2.0 * y * y];
    out[7] = [r2 + 2.0 * x * x, 2.0 * x * y];
    out
}

fn fisheye_derivatives(p: Point2) -> [[f64; 2]; 8] {
    // x_d = x theta_d / r with theta_d = theta (1 + k1 theta^2 + ...), so
    // d x_d / d k_i = x theta^(2i) (theta / r), the ratio's limit being 1.
    let r = (p.x * p.x + p.y * p.y).sqrt();
    let theta = r.atan();
    let ratio = if r > 1e-12 { theta / r } else { 1.0 };
    let t2 = theta * theta;
    let mut out = [[0.0; 2]; 8];
    let mut power = 1.0;
    for g in out.iter_mut().take(4) {
        power *= t2;
        let s = power * ratio;
        *g = [p.x * s, p.y * s];
    }
    out
}

/// Adds `sum_pq C_pq a_p a_q^T` to `sum`, where `grads[p]` is the 6-vector
/// `a_p` and `cov` the `N` x `N` covariance of the `N` error sources (zero
/// entries are skipped).
pub(super) fn add_covariance_terms<const N: usize>(
    sum: &mut [[f64; 6]; 6],
    cov: &[[f64; N]; N],
    grads: &[[f64; 6]; N],
) {
    for p in 0..N {
        for q in 0..N {
            let c = cov[p][q];
            if c == 0.0 {
                continue;
            }
            for a in 0..6 {
                let scaled = c * grads[p][a];
                for b in 0..6 {
                    sum[a][b] += scaled * grads[q][b];
                }
            }
        }
    }
}

/// `sum[j] += sum_r rows[r][j] * weights[r]`: the pose columns of a
/// per-pixel-coordinate gradient, accumulated into a 6-vector.
pub(super) fn add_weighted(sum: &mut [f64; 6], rows: &[[f64; 6]; 2], weights: [f64; 2]) {
    for (j, value) in sum.iter_mut().enumerate() {
        *value += rows[0][j] * weights[0] + rows[1][j] * weights[1];
    }
}

/// The pixel's derivative with respect to a point that is first rotated:
/// `jacobian * rotation`, the derivative for `R dq` from the point `dq`.
pub(super) fn times_rotation(
    jacobian: &PointJacobian,
    rotation: &RotationMatrix3,
) -> PointJacobian {
    let mut out = [[0.0; 3]; 2];
    for (row, j) in out.iter_mut().zip(jacobian) {
        for (c, value) in row.iter_mut().enumerate() {
            *value = (0..3).map(|k| j[k] * rotation.m[k][c]).sum();
        }
    }
    out
}
