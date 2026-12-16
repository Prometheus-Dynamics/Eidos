//! Residuals and Jacobians of the factor types.
//!
//! Every residual is whitened by its square-root information `W`
//! (`W^T W` is the information), so the solver sees unit-variance
//! residuals. Poses move by right perturbation, `T exp(d)` with
//! `d = [rho, phi]`; landmarks by addition.
//!
//! - Reprojection: `r = project(T_bc^-1 T_wb^-1 p_w) - z`, in pixels, through
//!   the camera's lens model (pinhole Brown-Conrady or equidistant fisheye).
//! - Relative pose: `r = log(Z^-1 T_a^-1 T_b)`.
//! - Pose prior: `r = log(Z^-1 T)`.
//! - Landmark prior: `r = p - z`.

use crate::graph::{Factor, FactorKind, RigCamera, Variable};
use eidos_calibration::{
    Matrix6, Point2, Point3, Se3Transform, distort_norm, project_camera_point_with_jacobian,
    se3_adjoint, se3_compose, se3_inverse, se3_log, se3_right_jacobian_inverse, so3_hat,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A factor's whitened residual and Jacobians at one point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Linearization {
    pub dim: usize,
    pub residual: [f64; 6],
    /// `jacobians[v][row][col]`: the residual's derivative with respect to
    /// the factor's variable `v`.
    pub jacobians: [[[f64; 6]; 6]; 2],
}

impl Linearization {
    pub(crate) fn new(dim: usize) -> Self {
        Self {
            dim,
            residual: [0.0; 6],
            jacobians: [[[0.0; 6]; 6]; 2],
        }
    }

    pub(crate) fn squared_norm(&self) -> f64 {
        self.residual[..self.dim].iter().map(|r| r * r).sum()
    }
}

/// A reprojection's whitened residual and Jacobians, compactly: bundle
/// adjustment's factors, which the solver linearizes every step, in a
/// quarter of a `Linearization`'s memory.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Reprojected {
    pub residual: [f64; 2],
    /// Camera-frame depth clamped at `1e-6`, matching `Solver::camera_depth`.
    pub depth: f64,
    /// The residual's derivative with respect to the pose and the point.
    pub pose: [[f64; 6]; 2],
    pub point: [[f64; 3]; 2],
}

impl Reprojected {
    pub(crate) fn squared_norm(&self) -> f64 {
        self.residual.iter().map(|r| r * r).sum()
    }
}

/// `linearize` of a reprojection factor into `out`, with the same values:
/// whether it could be evaluated.
pub(crate) fn linearize_reprojection(
    factor: &Factor,
    poses: &[Se3Transform],
    landmarks: &[[f64; 3]],
    cameras: &[RigCamera],
    jacobians: bool,
    out: &mut Reprojected,
) -> bool {
    let FactorKind::Reprojection {
        pose,
        camera,
        landmark,
        observation,
    } = factor.kind
    else {
        return false;
    };
    if !reprojection_into(
        &poses[pose],
        &cameras[camera],
        landmarks[landmark],
        [observation.pixel.u, observation.pixel.v],
        jacobians,
        out,
    ) {
        return false;
    }
    whiten_reprojected(out, &factor.sqrt_information, jacobians);
    out.residual.iter().all(|r| r.is_finite())
}

/// Evaluates `factor` at the given values, with its Jacobians when
/// `jacobians` is set; `None` when it cannot be evaluated there (a landmark
/// behind its camera).
pub(crate) fn linearize(
    factor: &Factor,
    poses: &[Se3Transform],
    landmarks: &[[f64; 3]],
    cameras: &[RigCamera],
    jacobians: bool,
) -> Option<Linearization> {
    let mut out = match factor.kind {
        FactorKind::Reprojection {
            pose,
            camera,
            landmark,
            observation,
        } => reprojection(
            &poses[pose],
            &cameras[camera],
            landmarks[landmark],
            [observation.pixel.u, observation.pixel.v],
            jacobians,
        )?,
        FactorKind::RelativePose {
            from,
            to,
            constraint,
        } => relative_pose(&poses[from], &poses[to], &constraint.measurement, jacobians),
        FactorKind::PosePrior { pose, prior } => pose_prior(&poses[pose], &prior.pose, jacobians),
        FactorKind::LandmarkPrior { landmark, prior } => {
            let p = landmarks[landmark];
            let z = prior.position;
            let mut out = Linearization::new(3);
            out.residual[..3].copy_from_slice(&[p[0] - z.x, p[1] - z.y, p[2] - z.z]);
            for k in 0..3 {
                out.jacobians[0][k][k] = 1.0;
            }
            out
        }
    };
    whiten(
        &mut out,
        &factor.sqrt_information,
        factor.variables(),
        jacobians,
    );
    out.residual[..out.dim]
        .iter()
        .all(|r| r.is_finite())
        .then_some(out)
}

fn whiten(
    out: &mut Linearization,
    w: &[[f64; 6]; 6],
    variables: [Option<Variable>; 2],
    jacobians: bool,
) {
    // The residual sizes the factors produce, as constants so the loops
    // unroll; the same operations in the same order as the general case.
    match out.dim {
        2 => whiten_fixed::<2>(out, w, variables, jacobians),
        3 => whiten_fixed::<3>(out, w, variables, jacobians),
        6 => whiten_fixed::<6>(out, w, variables, jacobians),
        _ => whiten_any(out, w, variables, jacobians),
    }
}

#[inline(always)]
fn whiten_fixed<const DIM: usize>(
    out: &mut Linearization,
    w: &[[f64; 6]; 6],
    variables: [Option<Variable>; 2],
    jacobians: bool,
) {
    for i in 0..DIM {
        let mut s = 0.0;
        for k in i..DIM {
            s += w[i][k] * out.residual[k];
        }
        out.residual[i] = s;
    }
    if !jacobians {
        return;
    }
    for (v, variable) in variables.iter().enumerate() {
        let Some(variable) = variable else { continue };
        let jac = &mut out.jacobians[v];
        let mut whiten_columns = |cols: usize| {
            for c in 0..cols {
                for i in 0..DIM {
                    let mut s = 0.0;
                    for k in i..DIM {
                        s += w[i][k] * jac[k][c];
                    }
                    jac[i][c] = s;
                }
            }
        };
        match variable.dim() {
            3 => whiten_columns(3),
            6 => whiten_columns(6),
            cols => whiten_columns(cols),
        }
    }
}

fn whiten_any(
    out: &mut Linearization,
    w: &[[f64; 6]; 6],
    variables: [Option<Variable>; 2],
    jacobians: bool,
) {
    let dim = out.dim;
    // W is upper triangular: row i only reads entries i.. of the input,
    // so the rows can be overwritten in order.
    for i in 0..dim {
        let mut s = 0.0;
        for k in i..dim {
            s += w[i][k] * out.residual[k];
        }
        out.residual[i] = s;
    }
    if !jacobians {
        return;
    }
    for (v, variable) in variables.iter().enumerate() {
        let Some(variable) = variable else { continue };
        let cols = variable.dim();
        for c in 0..cols {
            for i in 0..dim {
                let mut s = 0.0;
                for k in i..dim {
                    s += w[i][k] * out.jacobians[v][k][c];
                }
                out.jacobians[v][i][c] = s;
            }
        }
    }
}

/// `whiten_fixed` of a reprojection's two rows: the same operations in
/// the same order, on its compact blocks.
fn whiten_reprojected(out: &mut Reprojected, w: &[[f64; 6]; 6], jacobians: bool) {
    let (w00, w01, w11) = (w[0][0], w[0][1], w[1][1]);
    if w01 == 0.0 {
        out.residual[0] *= w00;
        out.residual[1] *= w11;
        if !jacobians {
            return;
        }
        for c in 0..6 {
            out.pose[0][c] *= w00;
            out.pose[1][c] *= w11;
        }
        for c in 0..3 {
            out.point[0][c] *= w00;
            out.point[1][c] *= w11;
        }
        return;
    }
    out.residual[0] = w00 * out.residual[0] + w01 * out.residual[1];
    out.residual[1] *= w11;
    if !jacobians {
        return;
    }
    for c in 0..6 {
        out.pose[0][c] = w00 * out.pose[0][c] + w01 * out.pose[1][c];
        out.pose[1][c] *= w11;
    }
    for c in 0..3 {
        out.point[0][c] = w00 * out.point[0][c] + w01 * out.point[1][c];
        out.point[1][c] *= w11;
    }
}

fn reprojection(
    pose: &Se3Transform,
    camera: &RigCamera,
    point: [f64; 3],
    pixel: [f64; 2],
    jacobians: bool,
) -> Option<Linearization> {
    let mut r = Reprojected::default();
    if !reprojection_into(pose, camera, point, pixel, jacobians, &mut r) {
        return None;
    }
    let mut out = Linearization::new(2);
    out.residual[..2].copy_from_slice(&r.residual);
    for i in 0..2 {
        out.jacobians[0][i] = r.pose[i];
        out.jacobians[1][i][..3].copy_from_slice(&r.point[i]);
    }
    Some(out)
}

/// The reprojection's residual (and Jacobians) into `out`: `false` for a
/// point the camera cannot see.
#[inline(always)]
fn reprojection_into(
    pose: &Se3Transform,
    camera: &RigCamera,
    point: [f64; 3],
    pixel: [f64; 2],
    jacobians: bool,
    out: &mut Reprojected,
) -> bool {
    let r_wb = pose.rotation.m;
    let t_wb = pose.translation;
    let d = [point[0] - t_wb.x, point[1] - t_wb.y, point[2] - t_wb.z];
    // p_b = R_wb^T (p_w - t_wb), p_c = R_bc^T (p_b - t_bc).
    let mut p_b = [0.0; 3];
    for (k, value) in p_b.iter_mut().enumerate() {
        *value = r_wb[0][k] * d[0] + r_wb[1][k] * d[1] + r_wb[2][k] * d[2];
    }
    let r_bc = camera.body_from_camera.rotation.m;
    let t_bc = camera.body_from_camera.translation;
    let identity_ext = t_bc.x == 0.0
        && t_bc.y == 0.0
        && t_bc.z == 0.0
        && r_bc == [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p_c = if identity_ext {
        p_b
    } else {
        let e = [p_b[0] - t_bc.x, p_b[1] - t_bc.y, p_b[2] - t_bc.z];
        [
            r_bc[0][0] * e[0] + r_bc[1][0] * e[1] + r_bc[2][0] * e[2],
            r_bc[0][1] * e[0] + r_bc[1][1] * e[1] + r_bc[2][1] * e[2],
            r_bc[0][2] * e[0] + r_bc[1][2] * e[1] + r_bc[2][2] * e[2],
        ]
    };
    out.depth = p_c[2].max(1e-6);
    if !jacobians {
        if p_c[2].is_nan() || p_c[2] <= 1e-9 || !p_c[0].is_finite() || !p_c[1].is_finite() {
            return false;
        }
        let inv_z = 1.0 / p_c[2];
        let normalized = Point2 {
            x: p_c[0] * inv_z,
            y: p_c[1] * inv_z,
        };
        let distorted = distort_norm(
            normalized,
            camera.calibration.distortion,
            camera.calibration.lens_model,
        );
        let projected = camera.calibration.intrinsics.project_normalized(distorted);
        out.residual[0] = projected.u - pixel[0];
        out.residual[1] = projected.v - pixel[1];
        return true;
    }
    let Some((projected, jp)) = project_camera_point_with_jacobian(
        Point3 {
            x: p_c[0],
            y: p_c[1],
            z: p_c[2],
        },
        &camera.calibration,
    ) else {
        return false;
    };
    out.residual[0] = projected.u - pixel[0];
    out.residual[1] = projected.v - pixel[1];
    // A = J_pi R_bc^T: the pixel's derivative with respect to p_b.
    let a = if identity_ext {
        jp
    } else {
        let mut a = [[0.0; 3]; 2];
        for i in 0..2 {
            for k in 0..3 {
                a[i][k] = jp[i][0] * r_bc[k][0] + jp[i][1] * r_bc[k][1] + jp[i][2] * r_bc[k][2];
            }
        }
        a
    };
    // Under T_wb exp(d), p_b moves by -rho + hat(p_b) phi.
    let hat = so3_hat(p_b);
    for i in 0..2 {
        for k in 0..3 {
            out.pose[i][k] = -a[i][k];
            out.pose[i][k + 3] = a[i][0] * hat[0][k] + a[i][1] * hat[1][k] + a[i][2] * hat[2][k];
            out.point[i][k] = a[i][0] * r_wb[k][0] + a[i][1] * r_wb[k][1] + a[i][2] * r_wb[k][2];
        }
    }
    true
}

fn relative_pose(
    from: &Se3Transform,
    to: &Se3Transform,
    measurement: &Se3Transform,
    jacobians: bool,
) -> Linearization {
    let between = se3_compose(se3_inverse(*from), *to);
    let error = se3_compose(se3_inverse(*measurement), between);
    let r = se3_log(error);
    let mut out = Linearization::new(6);
    out.residual = r;
    if !jacobians {
        return out;
    }
    let jr_inv = se3_right_jacobian_inverse(r);
    // T_a exp(d) gives E exp(-Ad(T_b^-1 T_a) d).
    let adjoint = se3_adjoint(se3_inverse(between));
    let ja = mat6_mul(&jr_inv, &adjoint);
    for i in 0..6 {
        for k in 0..6 {
            out.jacobians[0][i][k] = -ja[i][k];
            out.jacobians[1][i][k] = jr_inv[i][k];
        }
    }
    out
}

fn pose_prior(pose: &Se3Transform, prior: &Se3Transform, jacobians: bool) -> Linearization {
    let r = se3_log(se3_compose(se3_inverse(*prior), *pose));
    let mut out = Linearization::new(6);
    out.residual = r;
    if jacobians {
        out.jacobians[0] = se3_right_jacobian_inverse(r);
    }
    out
}

fn mat6_mul(a: &Matrix6, b: &Matrix6) -> Matrix6 {
    let mut out = [[0.0; 6]; 6];
    for i in 0..6 {
        for k in 0..6 {
            let aik = a[i][k];
            if aik == 0.0 {
                continue;
            }
            for j in 0..6 {
                out[i][j] += aik * b[k][j];
            }
        }
    }
    out
}
