//! SO(3) and SE(3) maps against their definitions: round trips, and every
//! Jacobian and the adjoint against finite differences.

use crate::{
    Matrix3, Matrix6, RotationMatrix3, Se3Transform, Vector3, Vector6, se3_adjoint, se3_compose,
    se3_exp, se3_inverse, se3_left_jacobian, se3_left_jacobian_inverse, se3_log,
    se3_right_jacobian, se3_right_jacobian_inverse, so3_exp, so3_left_jacobian,
    so3_left_jacobian_inverse, so3_log, so3_orthonormalize, so3_right_jacobian,
    so3_right_jacobian_inverse,
};
use core::f64::consts::PI;

fn rotation_vectors() -> Vec<Vector3> {
    let mut out = vec![
        [0.0, 0.0, 0.0],
        [1e-12, -2e-12, 3e-12],
        [1e-9, -2e-9, 3e-9],
        [1e-6, 2e-6, -3e-6],
        [5e-5, 0.0, 0.0],
        [0.3, -0.2, 0.1],
        [1.0, 2.0, -0.5],
        [0.0, 0.0, PI / 2.0],
        [0.0, 0.0, PI - 1e-9],
    ];
    // Half turns and near-half turns about skewed axes.
    for axis in [
        [1.0f64, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0],
        [-0.3, 0.9, 0.2],
    ] {
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        for angle in [PI, PI - 1e-7, PI - 1e-3, 2.8, 2.0] {
            out.push([
                axis[0] / n * angle,
                axis[1] / n * angle,
                axis[2] / n * angle,
            ]);
        }
    }
    out
}

fn max_abs3(a: Matrix3, b: Matrix3) -> f64 {
    let mut m = 0.0f64;
    for i in 0..3 {
        for j in 0..3 {
            m = m.max((a[i][j] - b[i][j]).abs());
        }
    }
    m
}

fn max_abs6(a: &Matrix6, b: &Matrix6) -> f64 {
    let mut m = 0.0f64;
    for i in 0..6 {
        for j in 0..6 {
            m = m.max((a[i][j] - b[i][j]).abs());
        }
    }
    m
}

fn mul3(a: Matrix3, b: Matrix3) -> Matrix3 {
    crate::types::mat3_mul(a, b)
}

fn mul6(a: &Matrix6, b: &Matrix6) -> Matrix6 {
    let mut out = [[0.0; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            for k in 0..6 {
                out[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    out
}

fn transpose(r: RotationMatrix3) -> RotationMatrix3 {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = r.m[j][i];
        }
    }
    RotationMatrix3 { m }
}

fn identity6() -> Matrix6 {
    let mut out = [[0.0; 6]; 6];
    for (i, row) in out.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    out
}

/// The rotation angle between two rotations.
fn angle_between(a: RotationMatrix3, b: RotationMatrix3) -> f64 {
    let w = so3_log(RotationMatrix3 {
        m: mul3(transpose(a).m, b.m),
    });
    (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt()
}

#[test]
fn so3_exp_log_round_trip_from_zero_to_a_half_turn() {
    for phi in rotation_vectors() {
        let r = so3_exp(phi);
        // Orthonormal with determinant one.
        let rtr = mul3(transpose(r).m, r.m);
        assert!(max_abs3(rtr, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) < 1e-14);
        let back = so3_log(r);
        let theta = (phi[0] * phi[0] + phi[1] * phi[1] + phi[2] * phi[2]).sqrt();
        if theta > PI - 1e-6 {
            // At a half turn both signs are the same rotation.
            assert!(
                angle_between(so3_exp(back), r) < 1e-7,
                "{phi:?} -> {back:?}"
            );
        } else {
            for k in 0..3 {
                let tolerance = 1e-12 + 1e-10 * theta;
                assert!((back[k] - phi[k]).abs() < tolerance, "{phi:?} -> {back:?}");
            }
        }
    }
}

#[test]
fn so3_log_of_an_exact_half_turn_matrix() {
    // diag(1, -1, -1): a half turn about x, built without exp.
    let r = RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],
    };
    let w = so3_log(r);
    assert!((w[0].abs() - PI).abs() < 1e-12 && w[1].abs() < 1e-12 && w[2].abs() < 1e-12);
}

#[test]
fn so3_jacobians_match_finite_differences() {
    let h = 1e-6;
    for phi in rotation_vectors() {
        let theta = (phi[0] * phi[0] + phi[1] * phi[1] + phi[2] * phi[2]).sqrt();
        if theta > 3.0 {
            continue; // log wraps within a step of the half turn
        }
        let r = so3_exp(phi);
        let mut left = [[0.0; 3]; 3];
        let mut right = [[0.0; 3]; 3];
        for k in 0..3 {
            let mut plus = phi;
            let mut minus = phi;
            plus[k] += h;
            minus[k] -= h;
            let (rp, rm) = (so3_exp(plus), so3_exp(minus));
            // exp(phi + d) = exp(J_l d) exp(phi) = exp(phi) exp(J_r d).
            let lp = so3_log(RotationMatrix3 {
                m: mul3(rp.m, transpose(r).m),
            });
            let lm = so3_log(RotationMatrix3 {
                m: mul3(rm.m, transpose(r).m),
            });
            let rp_ = so3_log(RotationMatrix3 {
                m: mul3(transpose(r).m, rp.m),
            });
            let rm_ = so3_log(RotationMatrix3 {
                m: mul3(transpose(r).m, rm.m),
            });
            for i in 0..3 {
                left[i][k] = (lp[i] - lm[i]) / (2.0 * h);
                right[i][k] = (rp_[i] - rm_[i]) / (2.0 * h);
            }
        }
        assert!(max_abs3(left, so3_left_jacobian(phi)) < 1e-7, "{phi:?}");
        assert!(max_abs3(right, so3_right_jacobian(phi)) < 1e-7, "{phi:?}");
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let jl = mul3(so3_left_jacobian(phi), so3_left_jacobian_inverse(phi));
        let jr = mul3(so3_right_jacobian(phi), so3_right_jacobian_inverse(phi));
        assert!(max_abs3(jl, identity) < 1e-12, "{phi:?}");
        assert!(max_abs3(jr, identity) < 1e-12, "{phi:?}");
    }
}

fn tangents() -> Vec<Vector6> {
    let mut out = Vec::new();
    for (i, phi) in rotation_vectors().into_iter().enumerate() {
        let s = i as f64 * 0.37 - 2.0;
        out.push([0.5 * s, -0.3, 1.0 + 0.1 * s, phi[0], phi[1], phi[2]]);
    }
    out.push([0.0; 6]);
    out.push([1e-9, 2e-9, 3e-9, 1e-9, 0.0, 0.0]);
    out
}

fn tangent_of(a: &Se3Transform, b: &Se3Transform) -> Vector6 {
    se3_log(se3_compose(se3_inverse(*a), *b))
}

#[test]
fn se3_exp_log_round_trip() {
    for xi in tangents() {
        let theta = (xi[3] * xi[3] + xi[4] * xi[4] + xi[5] * xi[5]).sqrt();
        let t = se3_exp(xi);
        let back = se3_log(t);
        if theta > PI - 1e-6 {
            let again = se3_exp(back);
            assert!(angle_between(again.rotation, t.rotation) < 1e-7);
            let d = [
                again.translation.x - t.translation.x,
                again.translation.y - t.translation.y,
                again.translation.z - t.translation.z,
            ];
            assert!(d.iter().all(|v| v.abs() < 1e-6), "{xi:?}");
            continue;
        }
        for k in 0..6 {
            assert!((back[k] - xi[k]).abs() < 1e-9, "{xi:?} -> {back:?}");
        }
    }
}

#[test]
fn se3_jacobians_and_adjoint_match_finite_differences() {
    let h = 1e-6;
    for xi in tangents() {
        let theta = (xi[3] * xi[3] + xi[4] * xi[4] + xi[5] * xi[5]).sqrt();
        if theta > 3.0 {
            continue;
        }
        let t = se3_exp(xi);
        let t_inv = se3_inverse(t);
        let mut left = [[0.0; 6]; 6];
        let mut right = [[0.0; 6]; 6];
        let mut adjoint = [[0.0; 6]; 6];
        for k in 0..6 {
            let mut plus = xi;
            let mut minus = xi;
            plus[k] += h;
            minus[k] -= h;
            let (tp, tm) = (se3_exp(plus), se3_exp(minus));
            let lp = se3_log(se3_compose(tp, t_inv));
            let lm = se3_log(se3_compose(tm, t_inv));
            let rp = tangent_of(&t, &tp);
            let rm = tangent_of(&t, &tm);
            // T exp(d) T^-1 = exp(Ad_T d).
            let mut d = [0.0; 6];
            d[k] = h;
            let ap = se3_log(se3_compose(se3_compose(t, se3_exp(d)), t_inv));
            d[k] = -h;
            let am = se3_log(se3_compose(se3_compose(t, se3_exp(d)), t_inv));
            for i in 0..6 {
                left[i][k] = (lp[i] - lm[i]) / (2.0 * h);
                right[i][k] = (rp[i] - rm[i]) / (2.0 * h);
                adjoint[i][k] = (ap[i] - am[i]) / (2.0 * h);
            }
        }
        assert!(max_abs6(&left, &se3_left_jacobian(xi)) < 1e-6, "{xi:?}");
        assert!(max_abs6(&right, &se3_right_jacobian(xi)) < 1e-6, "{xi:?}");
        assert!(max_abs6(&adjoint, &se3_adjoint(t)) < 1e-6, "{xi:?}");
        let jl = mul6(&se3_left_jacobian(xi), &se3_left_jacobian_inverse(xi));
        let jr = mul6(&se3_right_jacobian(xi), &se3_right_jacobian_inverse(xi));
        assert!(max_abs6(&jl, &identity6()) < 1e-10, "{xi:?}");
        assert!(max_abs6(&jr, &identity6()) < 1e-10, "{xi:?}");
    }
}

/// The largest entry of `R^T R - I`.
fn orthonormality_error(r: RotationMatrix3) -> f64 {
    max_abs3(
        mul3(transpose(r).m, r.m),
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    )
}

#[test]
fn constant_velocity_prediction_stays_a_rotation_when_projected() {
    // A prediction `p1 * (inverse(p0) * p1)` with the inverse a transpose
    // squares a scale error each step: from 1e-12 it leaves SO(3) within a
    // few dozen steps unless each prediction is projected back.
    let tilt = |r: RotationMatrix3| {
        let mut m = r.m;
        m[0][0] *= 1.0 + 1e-12;
        RotationMatrix3 { m }
    };
    let step = so3_exp([0.01, -0.02, 0.005]);
    let pose = |rotation| Se3Transform {
        rotation,
        translation: crate::Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };
    for project in [false, true] {
        let mut p0 = pose(tilt(so3_exp([0.2, 0.1, -0.3])));
        let mut p1 = se3_compose(p0, pose(step));
        let mut worst = 0.0f64;
        for _ in 0..200 {
            let mut next = se3_compose(p1, se3_compose(se3_inverse(p0), p1));
            if project {
                next.rotation = so3_orthonormalize(next.rotation);
            }
            worst = worst.max(orthonormality_error(next.rotation));
            if !worst.is_finite() || worst > 1.0 {
                break;
            }
            (p0, p1) = (p1, next);
        }
        if project {
            assert!(worst < 1e-12, "projected: {worst}");
        } else {
            assert!(worst > 1e-6, "unprojected stayed on SO(3): {worst}");
        }
    }
}

#[test]
fn so3_orthonormalize_returns_the_nearest_rotation() {
    let r = so3_exp([0.4, -0.7, 1.1]);
    let mut m = r.m;
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v *= 1.0 + 1e-3 * ((i * 3 + j) as f64 - 4.0) / 4.0;
        }
    }
    let fixed = so3_orthonormalize(RotationMatrix3 { m });
    assert!(orthonormality_error(fixed) < 1e-14);
    assert!(angle_between(fixed, r) < 2e-3);
}
