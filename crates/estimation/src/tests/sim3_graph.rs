//! Similarity pose graphs: Jacobians against finite differences, exact
//! recovery of consistent problems, loops on a monocular keyframe chain with
//! scale drift, robustness to a bad loop, the SE(3) reduction to the pose
//! graph, and the fixed and gauge rules.

use super::pose_graph::loop_truth;
use super::{Rng, pose_error, rms};
use crate::sim3_graph::{Sim3Config, Sim3NodeId, Sim3PoseGraph, prior_terms, relative_terms};
use crate::{
    ChainNoise, LoopConstraint, PoseGraph, PoseId, RelativePoseConstraint, Sim3Constraint, Solver,
    SolverConfig, Timestamp, chain_from_keyframes, correct_loops, pose_information,
};
use core::f64::consts::PI;
use eidos_calibration::{
    Matrix7, RobustLoss, Se3Transform, Sim3Transform, Translation3, Vector7, se3_compose, se3_exp,
    se3_identity, se3_inverse, sim3_compose, sim3_exp, sim3_identity, sim3_inverse, sim3_log,
    sim3_retract,
};

/// A random similarity with translation, rotation and log-scale spread.
fn random_sim(rng: &mut Rng) -> Sim3Transform {
    sim3_exp([
        rng.range(-2.0, 2.0),
        rng.range(-2.0, 2.0),
        rng.range(-2.0, 2.0),
        rng.range(-0.8, 0.8),
        rng.range(-0.8, 0.8),
        rng.range(-0.8, 0.8),
        rng.range(-0.6, 0.6),
    ])
}

/// The norm of the tangent of `a^-1 b`.
fn sim_error(a: Sim3Transform, b: Sim3Transform) -> f64 {
    let log = sim3_log(sim3_compose(sim3_inverse(a), b));
    log.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// A residual's derivative with respect to a right step of `at`, by central
/// differences over the seven components.
fn fd_matrix(residual: impl Fn(Sim3Transform) -> Vector7, at: Sim3Transform) -> [[f64; 7]; 7] {
    let eps = 1e-6;
    let mut out = [[0.0; 7]; 7];
    for k in 0..7 {
        let mut plus = [0.0; 7];
        plus[k] = eps;
        let mut minus = [0.0; 7];
        minus[k] = -eps;
        let rp = residual(sim3_retract(at, plus));
        let rm = residual(sim3_retract(at, minus));
        for i in 0..7 {
            out[i][k] = (rp[i] - rm[i]) / (2.0 * eps);
        }
    }
    out
}

fn assert_matrix_close(analytic: &Matrix7, numeric: &[[f64; 7]; 7], what: &str) {
    for i in 0..7 {
        for k in 0..7 {
            let scale = 1.0 + numeric[i][k].abs().max(analytic[i][k].abs());
            assert!(
                (numeric[i][k] - analytic[i][k]).abs() < 1e-6 * scale,
                "{what}[{i}][{k}]: analytic {} numeric {}",
                analytic[i][k],
                numeric[i][k]
            );
        }
    }
}

#[test]
fn relative_and_prior_jacobians_match_finite_differences() {
    let mut rng = Rng::new(7);
    for _ in 0..20 {
        let from = random_sim(&mut rng);
        let to = random_sim(&mut rng);
        let measurement = random_sim(&mut rng);
        let (_, jac) = relative_terms(from, to, measurement, true);
        let (ji, jj) = jac.expect("relative Jacobians");
        let fd_i = fd_matrix(|s| relative_terms(s, to, measurement, false).0, from);
        let fd_j = fd_matrix(|s| relative_terms(from, s, measurement, false).0, to);
        assert_matrix_close(&ji, &fd_i, "Ji");
        assert_matrix_close(&jj, &fd_j, "Jj");
    }
    for _ in 0..10 {
        let node = random_sim(&mut rng);
        let prior = random_sim(&mut rng);
        let (_, jac) = prior_terms(node, prior, true);
        let fd = fd_matrix(|s| prior_terms(s, prior, false).0, node);
        assert_matrix_close(&jac.expect("prior Jacobian"), &fd, "prior J");
    }
}

#[test]
fn consistent_graph_is_recovered_from_a_perturbed_start() {
    let mut rng = Rng::new(11);
    let truth: Vec<Sim3Transform> = (0..12).map(|_| random_sim(&mut rng)).collect();
    let mut graph = Sim3PoseGraph::new();
    for (i, t) in truth.iter().enumerate() {
        // The anchor starts at its truth; the rest are perturbed.
        let start = if i == 0 {
            *t
        } else {
            sim3_retract(*t, [0.05, -0.04, 0.03, 0.02, -0.01, 0.02, 0.03])
        };
        graph.add_node(start);
    }
    graph.set_fixed(Sim3NodeId(0), true).unwrap();
    let mut pairs: Vec<(usize, usize)> = (0..truth.len() - 1).map(|i| (i, i + 1)).collect();
    pairs.extend([(0, 4), (3, 7), (7, 11)]);
    for (i, j) in pairs {
        let z = sim3_compose(sim3_inverse(truth[i]), truth[j]);
        graph
            .add_constraint(
                Sim3NodeId(i),
                Sim3NodeId(j),
                Sim3Constraint::isotropic(z, 0.01, 0.01, 0.01),
                RobustLoss::L2,
            )
            .unwrap();
    }
    let report = graph.optimize(&Sim3Config::default());
    assert!(report.converged(), "{report:?}");
    assert!(report.final_cost < 1e-16, "{report:?}");
    for (node, t) in graph.nodes().iter().zip(&truth) {
        assert!(sim_error(*node, *t) < 1e-8);
    }
}

#[test]
fn first_node_is_held_when_nothing_else_fixes_the_graph() {
    let mut rng = Rng::new(3);
    let start = random_sim(&mut rng);
    let mut graph = Sim3PoseGraph::new();
    let a = graph.add_node(start);
    let b = graph.add_node(random_sim(&mut rng));
    let z = sim3_exp([0.5, 0.1, 0.0, 0.0, 0.0, 0.2, 0.1]);
    graph
        .add_constraint(
            a,
            b,
            Sim3Constraint::isotropic(z, 0.01, 0.01, 0.01),
            RobustLoss::L2,
        )
        .unwrap();
    let report = graph.optimize(&Sim3Config::default());
    assert!(report.converged(), "{report:?}");
    assert_eq!(graph.node(a), Some(start));
    assert!(sim_error(graph.node(b).unwrap(), sim3_compose(start, z)) < 1e-8);
}

#[test]
fn a_scale_held_by_its_flag_stays_put() {
    let mut graph = Sim3PoseGraph::new();
    let a = graph.add_node(sim3_identity());
    let b = graph.add_node(sim3_identity());
    // The measurement says node b is twice as large in node a's frame.
    let z = sim3_exp([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0f64.ln()]);
    graph
        .add_constraint(
            a,
            b,
            Sim3Constraint::isotropic(z, 0.01, 0.01, 0.01),
            RobustLoss::L2,
        )
        .unwrap();
    graph.set_fixed(a, true).unwrap();
    graph.set_scale_fixed(b, true).unwrap();
    let report = graph.optimize(&Sim3Config::default());
    assert!(report.converged(), "{report:?}");
    let node = graph.node(b).unwrap();
    assert!((node.scale - 1.0).abs() < 1e-15);
    // Node b keeps scale 1, so its translation is the measurement's
    // translation: (2 - 1) / ln 2 along x.
    let expected = (2.0 - 1.0) / 2.0f64.ln();
    assert!(
        (node.translation.x - expected).abs() < 1e-6,
        "{:?}",
        node.translation
    );
}

/// A monocular keyframe chain on the loop. The target keyframe `k` is the
/// truth `G_k` with scale `c_k = 1 / (1 + drift k / (n - 1))`, the inverse of
/// the map's drift. The chain is the target's own relative similarities (the
/// per-step scale change included), and the keyframe poses are what the
/// mapper integrates from them, which drops the scale: they drift.
/// Returns the keyframes, the chain and the target similarities.
fn monocular_chain(
    n: usize,
    drift: f64,
) -> (Vec<Se3Transform>, Vec<Sim3Transform>, Vec<Sim3Transform>) {
    let truth = loop_truth(n);
    let targets: Vec<Sim3Transform> = truth
        .iter()
        .enumerate()
        .map(|(k, g)| Sim3Transform {
            rotation: g.rotation,
            translation: g.translation,
            scale: 1.0 / (1.0 + drift * k as f64 / (n - 1) as f64),
        })
        .collect();
    let chain: Vec<Sim3Transform> = targets
        .windows(2)
        .map(|pair| sim3_compose(sim3_inverse(pair[0]), pair[1]))
        .collect();
    let mut keyframes = vec![truth[0]];
    for step in &chain {
        let last = *keyframes.last().unwrap();
        let rigid = Se3Transform {
            rotation: step.rotation,
            translation: step.translation,
        };
        keyframes.push(se3_compose(last, rigid));
    }
    (keyframes, chain, targets)
}

/// The RMS and the worst translation error of `poses` against `truth`.
fn translation_error(poses: &[Se3Transform], truth: &[Se3Transform]) -> (f64, f64) {
    let errors: Vec<f64> = poses
        .iter()
        .zip(truth)
        .map(|(a, b)| pose_error(a, b).0)
        .collect();
    let worst = errors.iter().fold(0.0f64, |m, e| m.max(*e));
    (rms(errors.into_iter()), worst)
}

/// A loop between two keyframes, measured as the target says it is.
fn loop_between(targets: &[Sim3Transform], from: usize, to: usize) -> LoopConstraint {
    LoopConstraint::sim3(
        from,
        to,
        sim3_compose(sim3_inverse(targets[from]), targets[to]),
        0.01,
        0.005,
        0.01,
        RobustLoss::Cauchy { c: 3.0 },
    )
}

fn chain_noise() -> ChainNoise {
    ChainNoise {
        translation_sigma: 0.01,
        rotation_sigma: 0.005,
        scale_sigma: 0.01,
    }
}

#[test]
fn monocular_loops_spread_the_scale_drift_back_along_the_chain() {
    let n = 120;
    let drift = 0.2;
    let (keyframes, chain, targets) = monocular_chain(n, drift);
    let truth = loop_truth(n);
    let loops = [
        loop_between(&targets, n - 1, 0),
        loop_between(&targets, n / 2, n - 1),
        loop_between(&targets, 0, n / 2),
    ];
    let before = translation_error(&keyframes, &truth);
    let corrected = correct_loops(
        &keyframes,
        &chain,
        chain_noise(),
        &loops,
        &Sim3Config::default(),
    )
    .expect("valid chain and loops");
    assert!(corrected.report.converged(), "{:?}", corrected.report);
    let after = translation_error(&corrected.poses, &truth);
    assert!(after.0 < before.0 / 10.0, "{before:?} -> {after:?}");
    assert!(after.0 < 1e-3, "rms {:.2e} m", after.0);
    assert!(after.1 < 5e-3, "worst keyframe {:.2e} m", after.1);
    for (k, s) in corrected.scales.iter().enumerate() {
        let want = 1.0 / (1.0 + drift * k as f64 / (n - 1) as f64);
        assert!((s - want).abs() < 1e-3, "keyframe {k}: scale {s} vs {want}");
    }
}

#[test]
fn a_bad_loop_is_rejected_by_a_robust_loss() {
    let n = 80;
    let (keyframes, chain, targets) = monocular_chain(n, 0.1);
    let truth = loop_truth(n);
    let base = [
        loop_between(&targets, n - 1, 0),
        loop_between(&targets, n / 2, n - 1),
        loop_between(&targets, 0, n / 2),
    ];
    // A false loop: 3 m off, 30 degrees turned, scale 1.5.
    let bad_measurement = Sim3Transform {
        rotation: sim3_exp([0.0, 0.0, 0.0, 0.0, 0.0, PI / 6.0, 0.0]).rotation,
        translation: Translation3 {
            x: 3.0,
            y: -2.0,
            z: 1.0,
        },
        scale: 1.5,
    };
    let bad =
        |loss: RobustLoss| LoopConstraint::sim3(0, n / 2, bad_measurement, 0.01, 0.005, 0.01, loss);
    let config = Sim3Config::default();
    let mut with_l2 = base.to_vec();
    with_l2.push(bad(RobustLoss::L2));
    let l2 = correct_loops(&keyframes, &chain, chain_noise(), &with_l2, &config).unwrap();
    let mut with_cauchy = base.to_vec();
    with_cauchy.push(bad(RobustLoss::Cauchy { c: 3.0 }));
    let robust = correct_loops(&keyframes, &chain, chain_noise(), &with_cauchy, &config).unwrap();

    let l2_error = translation_error(&l2.poses, &truth).0;
    let robust_error = translation_error(&robust.poses, &truth).0;
    assert!(l2_error > 0.1, "L2 should be pulled off: {l2_error}");
    assert!(
        robust_error < 0.02,
        "Cauchy should reject it: {robust_error}"
    );
}

#[test]
fn se3_loops_with_known_scale_reduce_to_the_pose_graph() {
    let n = 40;
    let truth = loop_truth(n);
    let mut rng = Rng::new(21);
    let sigma = 0.01;
    let mut measure = |from: usize, to: usize| {
        let noise = se3_exp(rng.normal6(sigma, sigma / 4.0));
        se3_compose(se3_compose(se3_inverse(truth[from]), truth[to]), noise)
    };
    let chain: Vec<(usize, usize, Se3Transform)> =
        (0..n - 1).map(|i| (i, i + 1, measure(i, i + 1))).collect();
    let loops: Vec<(usize, usize, Se3Transform)> =
        vec![(n - 1, 0, measure(n - 1, 0)), (n / 2, 0, measure(n / 2, 0))];

    // The pose graph from the same relative measurements, seeded from them.
    // Pose 0 anchors at the truth's first pose, as the helper's does.
    let mut pose_graph = PoseGraph::new();
    for i in 0..n {
        let initial = if i == 0 { truth[0] } else { se3_identity() };
        pose_graph.add_pose(Timestamp(i as i64), initial);
    }
    let info = pose_information(0.02, 0.005);
    for (from, to, z) in chain.iter().chain(loops.iter()) {
        pose_graph
            .add_constraint(
                RelativePoseConstraint::new(
                    Timestamp(*from as i64),
                    Timestamp(*to as i64),
                    *z,
                    info,
                ),
                RobustLoss::L2,
            )
            .unwrap();
    }
    pose_graph.set_fixed(PoseId(0), true).unwrap();
    pose_graph.initialize_from_constraints(PoseId(0));
    let mut solver = Solver::default();
    let report = pose_graph.optimize(
        &mut solver,
        &SolverConfig {
            max_iterations: 200,
            function_tolerance: 1e-14,
            parameter_tolerance: 1e-12,
            ..SolverConfig::default()
        },
    );
    assert!(report.converged(), "{report:?}");

    // The similarity graph on the same keyframes: the chain composed from
    // the measurements, rigid, and the loops with the scale held at 1.
    let mut keyframes = vec![truth[0]; n];
    for (from, to, z) in &chain {
        keyframes[*to] = se3_compose(keyframes[*from], *z);
    }
    let loop_list: Vec<LoopConstraint> = loops
        .iter()
        .map(|(from, to, z)| LoopConstraint::se3(*from, *to, *z, 0.02, 0.005, 1e-4, RobustLoss::L2))
        .collect();
    let rigid_chain = chain_from_keyframes(&keyframes);
    let noise = ChainNoise {
        translation_sigma: 0.02,
        rotation_sigma: 0.005,
        scale_sigma: 1e-4,
    };
    let corrected = correct_loops(
        &keyframes,
        &rigid_chain,
        noise,
        &loop_list,
        &Sim3Config::default(),
    )
    .expect("valid chain and loops");
    assert!(corrected.report.converged(), "{:?}", corrected.report);
    for s in &corrected.scales {
        assert!((s - 1.0).abs() < 1e-3, "scale {s}");
    }
    let mut worst = 0.0f64;
    for (i, pose) in corrected.poses.iter().enumerate() {
        let reference = pose_graph.pose(PoseId(i)).unwrap();
        worst = worst.max(pose_error(pose, &reference).0);
    }
    assert!(worst < 5e-3, "{worst}");
}

/// A straight chain of `n` nodes one decimetre apart along x, each step
/// measured exactly, and a start that stretches it by 4 per cent.
fn stretched_line(n: usize) -> (Sim3PoseGraph, Vec<Sim3NodeId>, Vec<Sim3Transform>) {
    let truth: Vec<Sim3Transform> = (0..n)
        .map(|i| sim3_exp([0.1 * i as f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))
        .collect();
    let mut graph = Sim3PoseGraph::new();
    let ids: Vec<Sim3NodeId> = (0..n)
        .map(|i| graph.add_node(sim3_exp([0.104 * i as f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])))
        .collect();
    for i in 0..n - 1 {
        let step = sim3_compose(sim3_inverse(truth[i]), truth[i + 1]);
        graph
            .add_constraint(
                ids[i],
                ids[i + 1],
                Sim3Constraint::isotropic(step, 0.01, 0.01, 0.01),
                RobustLoss::L2,
            )
            .unwrap();
    }
    graph.set_fixed(ids[0], true).unwrap();
    (graph, ids, truth)
}

#[test]
fn a_wrong_mixture_loop_is_ignored_and_a_right_one_kept() {
    let n = 30;
    let config = Sim3Config::default();
    // The right loop: last node to first, as measured.
    let (mut graph, ids, truth) = stretched_line(n);
    let right = sim3_compose(sim3_inverse(truth[0]), truth[n - 1]);
    let loop_sigma = |m| Sim3Constraint::isotropic(m, 0.01, 0.005, 0.01);
    graph
        .add_mixture_constraint(
            ids[0],
            ids[n - 1],
            loop_sigma(right),
            RobustLoss::L2,
            1e-4,
            0.5,
        )
        .unwrap();
    // A wrong loop from the middle: 3 m off, the sort of match a repeated
    // view makes.
    let wrong = Sim3Transform {
        translation: Translation3 {
            x: 3.0,
            y: -2.0,
            z: 0.5,
        },
        ..sim3_identity()
    };
    graph
        .add_mixture_constraint(
            ids[5],
            ids[25],
            loop_sigma(wrong),
            RobustLoss::L2,
            1e-4,
            0.5,
        )
        .unwrap();
    let choices = graph.optimize_max_mixture(&config, 10);
    assert!(
        choices[0].accepted,
        "the right loop was rejected: {choices:?}"
    );
    assert!(choices[0].probability > 0.99, "{choices:?}");
    assert!(!choices[1].accepted, "the wrong loop was kept: {choices:?}");
    assert!(choices[1].probability < 0.01, "{choices:?}");
    let worst = ids
        .iter()
        .zip(&truth)
        .map(|(id, t)| sim_error(graph.node(*id).unwrap(), *t))
        .fold(0.0, f64::max);
    assert!(worst < 0.02, "chain off the truth by {worst}");
}
