//! Similarity transforms against their definitions: round trips through the
//! exponential and logarithm, composition, and the adjoint against finite
//! differences.

use crate::{
    Matrix7, Sim3Transform, Vector3, Vector7, se3_identity, sim3_act, sim3_adjoint, sim3_compose,
    sim3_exp, sim3_from_se3, sim3_identity, sim3_inverse, sim3_log, sim3_retract,
};
use core::f64::consts::PI;

fn tangents() -> Vec<Vector7> {
    vec![
        [0.0; 7],
        [1.0, -2.0, 0.5, 0.0, 0.0, 0.0, 0.0],
        [0.3, 0.1, -0.2, 0.0, 0.0, 0.0, 0.7],
        [0.0, 0.0, 0.0, 0.3, -0.2, 0.1, -0.4],
        [2.0, 1.0, -1.5, 1.0, 2.0, -0.5, 0.25],
        [0.5, 0.2, 0.1, 0.0, 0.0, PI - 1e-3, 0.3],
        [1.0, 1.0, 1.0, 1e-5, -2e-5, 3e-5, 1e-5],
        [1.0, 1.0, 1.0, 1e-3, 0.0, 0.0, 1e-3],
        [4.0, -3.0, 2.0, 0.02, 0.01, -0.03, -1.5],
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1e-9],
        [0.5, -0.5, 0.25, 0.7, -0.4, 0.3, 2.0],
    ]
}

fn close_sim3(a: Sim3Transform, b: Sim3Transform, tol: f64) -> bool {
    let mut worst = (a.scale - b.scale).abs();
    for i in 0..3 {
        for j in 0..3 {
            worst = worst.max((a.rotation.m[i][j] - b.rotation.m[i][j]).abs());
        }
    }
    worst = worst.max((a.translation.x - b.translation.x).abs());
    worst = worst.max((a.translation.y - b.translation.y).abs());
    worst = worst.max((a.translation.z - b.translation.z).abs());
    worst <= tol
}

fn close_vec(a: &[f64], b: &[f64], tol: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
}

fn mat_vec(m: &Matrix7, v: &Vector7) -> Vector7 {
    let mut out = [0.0; 7];
    for i in 0..7 {
        for j in 0..7 {
            out[i] += m[i][j] * v[j];
        }
    }
    out
}

#[test]
fn exp_and_log_are_inverse() {
    for xi in tangents() {
        let back = sim3_log(sim3_exp(xi));
        assert!(close_vec(&back, &xi, 1e-9), "{xi:?} -> {back:?}");
    }
}

#[test]
fn zero_rotation_scales_translation_by_the_mean_scale() {
    let sigma = 0.6;
    let s = sim3_exp([2.0, -1.0, 0.5, 0.0, 0.0, 0.0, sigma]);
    assert!((s.scale - sigma.exp()).abs() < 1e-15);
    let k = (sigma.exp() - 1.0) / sigma;
    assert!((s.translation.x - 2.0 * k).abs() < 1e-14);
    assert!((s.translation.y + k).abs() < 1e-14);
    assert!((s.translation.z - 0.5 * k).abs() < 1e-14);
}

#[test]
fn zero_log_scale_is_the_se3_pose() {
    let xi = [0.2, -0.4, 0.1, 0.3, 0.1, -0.2, 0.0];
    let s = sim3_exp(xi);
    assert!((s.scale - 1.0).abs() < 1e-15);
    let rigid = crate::se3_exp([xi[0], xi[1], xi[2], xi[3], xi[4], xi[5]]);
    assert!(close_sim3(s, sim3_from_se3(rigid), 1e-12));
    assert_eq!(sim3_from_se3(se3_identity()), sim3_identity());
}

#[test]
fn compose_with_inverse_is_identity() {
    for xi in tangents() {
        let s = sim3_exp(xi);
        let id = sim3_compose(s, sim3_inverse(s));
        assert!(close_sim3(id, sim3_identity(), 1e-10), "{xi:?}");
    }
}

#[test]
fn compose_acts_as_the_two_maps_in_turn() {
    let all = tangents();
    let a = sim3_exp(all[4]);
    let b = sim3_exp(all[8]);
    for p in [[0.0, 0.0, 0.0], [1.0, -2.0, 3.0], [-0.5, 0.25, 4.0]] {
        let direct = sim3_act(&sim3_compose(a, b), p);
        let stepped = sim3_act(&a, sim3_act(&b, p));
        assert!(close_vec(&direct, &stepped, 1e-9));
    }
}

#[test]
fn adjoint_maps_right_steps_to_left_steps() {
    let eps = 1e-6;
    let deltas: [Vector7; 3] = [
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.5, -0.3, 0.8, -0.2, 0.1, 0.4],
        [0.2, -0.6, 0.4, -0.3, 0.5, 0.2, -0.7],
    ];
    for xi in tangents().into_iter().take(8) {
        let g = sim3_exp(xi);
        let ad = sim3_adjoint(g);
        for delta in deltas {
            // g exp(eps d) g^-1 = exp(eps Ad_g d) up to second order.
            let scaled = delta.map(|v| v * eps);
            let conj = sim3_compose(sim3_compose(g, sim3_exp(scaled)), sim3_inverse(g));
            let log = sim3_log(conj);
            let ad_delta = mat_vec(&ad, &delta);
            for k in 0..7 {
                let numeric = log[k] / eps;
                assert!(
                    (numeric - ad_delta[k]).abs() < 1e-4 * (1.0 + ad_delta[k].abs()),
                    "component {k}: {numeric} vs {}",
                    ad_delta[k]
                );
            }
        }
    }
}

#[test]
fn retraction_moves_the_identity_by_the_tangent() {
    let delta = [1e-6, -2e-6, 3e-6, 4e-6, -1e-6, 2e-6, -3e-6];
    let moved = sim3_retract(sim3_identity(), delta);
    assert!(close_vec(&sim3_log(moved), &delta, 1e-12));
}

#[test]
fn action_uses_the_scale() {
    let quarter_turn = sim3_exp([0.0, 0.0, 0.0, 0.0, 0.0, PI / 2.0, 0.0]);
    let p: Vector3 = [1.0, 0.0, 0.0];
    assert!(close_vec(
        &sim3_act(&quarter_turn, p),
        &[0.0, 1.0, 0.0],
        1e-12
    ));
    let doubled = sim3_exp([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0_f64.ln()]);
    assert!(close_vec(&sim3_act(&doubled, p), &[2.0, 0.0, 0.0], 1e-12));
}
