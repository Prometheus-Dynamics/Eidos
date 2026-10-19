//! Pose graphs on a synthetic loop: noise, loop closures, false closures.

use super::{Rng, perturb, pose_error, relative, rms};
use crate::{
    FactorGraph, GraphError, LinearSolver, Method, Ordering, PoseGraph, RelativePoseConstraint,
    Solver, SolverConfig, Termination, Timestamp, pose_information,
};
use core::f64::consts::PI;
use eidos_calibration::{RobustLoss, Se3Transform, Translation3, se3_identity, so3_exp};

const SIGMA_T: f64 = 0.02;
const SIGMA_R: f64 = 0.005;

/// Poses on a 10 m loop that climbs and dips, heading along it.
pub(crate) fn loop_truth(n: usize) -> Vec<Se3Transform> {
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / n as f64;
            let r1 = so3_exp([0.0, 0.0, a + PI / 2.0]).m;
            let r2 = so3_exp([0.1 * (3.0 * a).sin(), 0.05, 0.0]).m;
            let mut m = [[0.0; 3]; 3];
            for x in 0..3 {
                for y in 0..3 {
                    for k in 0..3 {
                        m[x][y] += r1[x][k] * r2[k][y];
                    }
                }
            }
            Se3Transform {
                rotation: eidos_calibration::RotationMatrix3 { m },
                translation: Translation3 {
                    x: 10.0 * a.cos(),
                    y: 10.0 * a.sin(),
                    z: 0.5 * (3.0 * a).sin(),
                },
            }
        })
        .collect()
}

fn measure(
    rng: &mut Rng,
    truth: &[Se3Transform],
    from: usize,
    to: usize,
) -> RelativePoseConstraint {
    let z = perturb(
        relative(&truth[from], &truth[to]),
        rng.normal6(SIGMA_T, SIGMA_R),
    );
    RelativePoseConstraint::new(
        Timestamp(from as i64),
        Timestamp(to as i64),
        z,
        pose_information(SIGMA_T, SIGMA_R),
    )
}

/// Odometry around the loop, closures across it every fifth pose and from
/// the last pose to the first.
pub(crate) fn loop_constraints(
    rng: &mut Rng,
    truth: &[Se3Transform],
) -> Vec<RelativePoseConstraint> {
    let n = truth.len();
    let mut out: Vec<_> = (0..n - 1).map(|i| measure(rng, truth, i, i + 1)).collect();
    for i in (0..n / 2).step_by(5) {
        out.push(measure(rng, truth, i, i + n / 2));
    }
    out.push(measure(rng, truth, n - 1, 0));
    out
}

fn build(
    truth: &[Se3Transform],
    constraints: &[RelativePoseConstraint],
    loss: RobustLoss,
) -> PoseGraph {
    let mut graph = PoseGraph::new();
    for (i, t) in truth.iter().enumerate() {
        let initial = if i == 0 { *t } else { se3_identity() };
        graph.add_pose(Timestamp(i as i64), initial);
    }
    for c in constraints {
        graph.add_constraint(*c, loss).unwrap();
    }
    graph
}

fn translation_rms(poses: &[Se3Transform], truth: &[Se3Transform]) -> f64 {
    rms(poses.iter().zip(truth).map(|(a, b)| pose_error(a, b).0))
}

fn rotation_rms(poses: &[Se3Transform], truth: &[Se3Transform]) -> f64 {
    rms(poses.iter().zip(truth).map(|(a, b)| pose_error(a, b).1))
}

/// Tolerances tight enough that different solvers agree to micrometres.
fn tight() -> SolverConfig {
    SolverConfig {
        max_iterations: 100,
        function_tolerance: 1e-14,
        parameter_tolerance: 1e-12,
        ..SolverConfig::default()
    }
}

#[test]
fn noisy_loop_converges_to_truth_with_every_solver() {
    let mut rng = Rng::new(42);
    let truth = loop_truth(60);
    let constraints = loop_constraints(&mut rng, &truth);
    let mut solver = Solver::new();
    // The optimum reached from the truth itself: every run from the
    // odometry seed must find the same one.
    let mut from_truth = build(&truth, &constraints, RobustLoss::L2);
    for (i, t) in truth.iter().enumerate() {
        from_truth
            .graph_mut()
            .set_pose(crate::PoseId(i), *t)
            .unwrap();
    }
    assert!(from_truth.optimize(&mut solver, &tight()).converged());
    let optimum = from_truth.poses().to_vec();
    // Odometry noise of 2 cm and 0.3 degrees per step leaves the optimum
    // about a decimetre from the truth on a 10 m loop.
    let t = translation_rms(&optimum, &truth);
    assert!(t < 0.2, "optimum {t} from truth");
    assert!(rotation_rms(&optimum, &truth) < 0.02);
    for (method, linear_solver, ordering) in [
        (
            Method::LevenbergMarquardt,
            LinearSolver::Sparse,
            Ordering::MinimumDegree,
        ),
        (
            Method::LevenbergMarquardt,
            LinearSolver::Sparse,
            Ordering::Natural,
        ),
        (
            Method::LevenbergMarquardt,
            LinearSolver::Dense,
            Ordering::Natural,
        ),
        (
            Method::GaussNewton,
            LinearSolver::Sparse,
            Ordering::MinimumDegree,
        ),
    ] {
        let mut graph = build(&truth, &constraints, RobustLoss::L2);
        let seeded = graph.initialize_from_constraints(crate::PoseId(0));
        assert_eq!(seeded, truth.len() - 1);
        let initial = translation_rms(graph.poses(), &truth);
        let config = SolverConfig {
            method,
            linear_solver,
            ordering,
            ..tight()
        };
        let report = graph.optimize(&mut solver, &config);
        assert!(
            report.converged(),
            "{method:?} {linear_solver:?}: {report:?}"
        );
        assert!(report.iterations < 30, "{report:?}");
        assert!(translation_rms(graph.poses(), &truth) < initial);
        // At the optimum 2 cost is chi-square with residuals - unknowns
        // degrees of freedom.
        let dof = 6 * constraints.len() - report.unknowns;
        let chi2 = 2.0 * report.final_cost / dof as f64;
        assert!(
            chi2 > 0.5 && chi2 < 1.8,
            "chi2 per degree of freedom {chi2}"
        );
        for (a, b) in optimum.iter().zip(graph.poses()) {
            let (dt, dr) = pose_error(a, b);
            assert!(
                dt < 1e-6 && dr < 1e-7,
                "{method:?} {linear_solver:?}: {dt} {dr}"
            );
        }
    }
}

#[test]
fn robust_losses_reject_false_loop_closures() {
    let mut rng = Rng::new(5);
    let truth = loop_truth(50);
    let mut constraints = loop_constraints(&mut rng, &truth);
    let inliers = constraints.len();
    // Six closures between unrelated poses, metres and radians off.
    for k in 0..6 {
        let (a, b) = (3 + 7 * k, (20 + 11 * k) % 50);
        let mut c = measure(&mut rng, &truth, a, b);
        c.measurement = perturb(c.measurement, rng.normal6(2.0, 0.5));
        constraints.push(c);
    }
    let mut solver = Solver::new();
    let config = SolverConfig::default();
    let solve = |loss: RobustLoss, solver: &mut Solver| {
        let mut graph = build(&truth, &constraints[..inliers], loss);
        graph.initialize_from_constraints(crate::PoseId(0));
        for c in &constraints[inliers..] {
            graph.add_constraint(*c, loss).unwrap();
        }
        let report = graph.optimize(solver, &config);
        (graph, report)
    };
    let mut clean = build(&truth, &constraints[..inliers], RobustLoss::L2);
    clean.initialize_from_constraints(crate::PoseId(0));
    assert!(clean.optimize(&mut solver, &tight()).converged());
    let (plain, _) = solve(RobustLoss::L2, &mut solver);
    let plain_error = translation_rms(plain.poses(), clean.poses());
    assert!(plain_error > 1.0, "L2 should be pulled off: {plain_error}");
    // Cauchy all but ignores the false closures; Huber's linear tail still
    // pulls a little.
    for (loss, bound) in [
        (RobustLoss::Cauchy { c: 2.0 }, 0.03),
        (RobustLoss::Huber { delta: 2.0 }, 0.3),
    ] {
        let (robust, report) = solve(loss, &mut solver);
        assert!(report.converged(), "{loss:?}: {report:?}");
        let error = translation_rms(robust.poses(), clean.poses());
        assert!(
            error < bound,
            "{loss:?}: {error} from clean (L2 {plain_error})"
        );
        assert!(
            translation_rms(robust.poses(), &truth)
                < translation_rms(clean.poses(), &truth) + bound
        );
        if let RobustLoss::Cauchy { .. } = loss {
            // The closures' errors now single them out.
            for f in 0..constraints.len() {
                let chi2 = robust.graph().factor_error(crate::FactorId(f)).unwrap();
                if f < inliers {
                    assert!(chi2 < 40.0, "inlier {f}: {chi2}");
                } else {
                    assert!(chi2 > 400.0, "outlier {f}: {chi2}");
                }
            }
        }
    }
    // Switching the outliers off and solving again matches the clean loop.
    let (mut robust, _) = solve(RobustLoss::Cauchy { c: 2.0 }, &mut solver);
    for f in inliers..constraints.len() {
        robust
            .graph_mut()
            .set_factor_enabled(crate::FactorId(f), false)
            .unwrap();
    }
    for f in 0..inliers {
        robust
            .graph_mut()
            .set_factor_loss(crate::FactorId(f), RobustLoss::L2)
            .unwrap();
    }
    let report = robust.optimize(&mut solver, &tight());
    assert!(report.converged());
    for (a, b) in robust.poses().iter().zip(clean.poses()) {
        let (dt, _) = pose_error(a, b);
        assert!(dt < 1e-5);
    }
}

#[test]
fn tukey_refines_from_a_cauchy_start() {
    let mut rng = Rng::new(9);
    let truth = loop_truth(40);
    let mut constraints = loop_constraints(&mut rng, &truth);
    let inliers = constraints.len();
    for k in 0..4 {
        let mut c = measure(&mut rng, &truth, 2 + 9 * k, (17 + 5 * k) % 40);
        c.measurement = perturb(c.measurement, rng.normal6(3.0, 1.0));
        constraints.push(c);
    }
    let mut graph = build(
        &truth,
        &constraints[..inliers],
        RobustLoss::Cauchy { c: 2.0 },
    );
    graph.initialize_from_constraints(crate::PoseId(0));
    for c in &constraints[inliers..] {
        graph
            .add_constraint(*c, RobustLoss::Cauchy { c: 2.0 })
            .unwrap();
    }
    let mut solver = Solver::new();
    let mut clean = build(&truth, &constraints[..inliers], RobustLoss::L2);
    clean.initialize_from_constraints(crate::PoseId(0));
    assert!(clean.optimize(&mut solver, &tight()).converged());
    graph.optimize(&mut solver, &SolverConfig::default());
    let cauchy = translation_rms(graph.poses(), clean.poses());
    for f in 0..constraints.len() {
        graph
            .graph_mut()
            .set_factor_loss(crate::FactorId(f), RobustLoss::Tukey { c: 5.0 })
            .unwrap();
    }
    let report = graph.optimize(&mut solver, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    // The analysis is reused: only the losses changed.
    assert!(report.reused_analysis);
    let tukey = translation_rms(graph.poses(), clean.poses());
    // Tukey ignores the false closures entirely; its inlier weights differ
    // a little from L2's.
    assert!(tukey < 0.02, "from clean: cauchy {cauchy}, tukey {tukey}");
    // Tukey gives the false closures no weight at all.
    for f in inliers..constraints.len() {
        let chi2 = graph.graph().factor_error(crate::FactorId(f)).unwrap();
        assert!(chi2 > 25.0);
    }
}

#[test]
fn half_turn_relative_constraints() {
    // Four poses a quarter of a square apart with half-turn headings
    // between neighbours: residuals cross the log's half-turn branch.
    let truth: Vec<Se3Transform> = (0..4)
        .map(|i| Se3Transform {
            rotation: so3_exp([0.0, 0.0, PI * i as f64]),
            translation: Translation3 {
                x: i as f64,
                y: 0.0,
                z: 0.0,
            },
        })
        .collect();
    let mut rng = Rng::new(1);
    let mut graph = PoseGraph::new();
    for (i, t) in truth.iter().enumerate() {
        graph.add_pose(Timestamp(i as i64), perturb(*t, rng.normal6(0.05, 0.05)));
    }
    graph.set_fixed(crate::PoseId(0), true).unwrap();
    graph
        .graph_mut()
        .set_pose(crate::PoseId(0), truth[0])
        .unwrap();
    for i in 0..3 {
        let c = RelativePoseConstraint::isotropic(
            Timestamp(i),
            Timestamp(i + 1),
            relative(&truth[i as usize], &truth[i as usize + 1]),
            0.01,
            0.01,
        );
        graph.add_constraint(c, RobustLoss::L2).unwrap();
    }
    let report = graph.optimize(&mut Solver::new(), &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    for (a, b) in graph.poses().iter().zip(&truth) {
        let (dt, dr) = pose_error(a, b);
        assert!(dt < 1e-8 && dr < 1e-8);
    }
}

#[test]
fn constraints_find_poses_by_timestamp() {
    let mut graph = PoseGraph::new();
    let a = graph.add_pose(Timestamp(100), se3_identity());
    let b = graph.add_pose(Timestamp(250), se3_identity());
    assert_eq!(graph.pose_at(Timestamp(250)), Some(b));
    assert_eq!(graph.time(a), Some(Timestamp(100)));
    let c = RelativePoseConstraint::isotropic(
        Timestamp(100),
        Timestamp(250),
        super::translation(1.0, 0.0, 0.0),
        0.1,
        0.1,
    );
    assert!(graph.add_constraint(c, RobustLoss::L2).is_ok());
    let missing = RelativePoseConstraint {
        to_time: Timestamp(300),
        ..c
    };
    assert_eq!(
        graph.add_constraint(missing, RobustLoss::L2),
        Err(GraphError::NoPoseAt(Timestamp(300)))
    );
    assert_eq!(graph.initialize_from_constraints(a), 1);
    let (dt, _) = pose_error(&graph.pose(b).unwrap(), &super::translation(1.0, 0.0, 0.0));
    assert!(dt < 1e-12);
    let report = graph.optimize(&mut Solver::new(), &SolverConfig::default());
    // Seeded exactly: nothing to do.
    assert_eq!(report.termination, Termination::GradientTolerance);
    let _ = FactorGraph::new();
}
