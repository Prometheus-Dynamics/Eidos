//! Bundle adjustment on synthetic scenes: a camera rig moving past a cloud
//! of landmarks, observed with pixel noise.

use super::{Rng, fisheye, perturb, pinhole, pose, pose_error, rms};
use crate::{
    FactorGraph, LandmarkId, LandmarkPrior, LinearSolver, PixelObservation, PoseId, RigCamera,
    Solver, SolverConfig, Termination, Timestamp,
};
use eidos_calibration::{
    PixelCoordinate, Point3, RobustLoss, Se3Transform, project_camera_point_checked, se3_act,
    se3_compose, se3_inverse,
};

pub(crate) struct Scene {
    pub poses: Vec<Se3Transform>,
    pub points: Vec<[f64; 3]>,
    pub cameras: Vec<RigCamera>,
    /// (pose, camera, landmark, pixel without noise)
    pub observations: Vec<(usize, usize, usize, PixelCoordinate)>,
}

/// A stereo pair of pinhole cameras 30 cm apart, both looking along the
/// body's `z`.
pub(crate) fn stereo_rig() -> Vec<RigCamera> {
    vec![
        RigCamera::at_body_origin(pinhole()),
        RigCamera {
            calibration: pinhole(),
            body_from_camera: pose([0.3, 0.0, 0.0, 0.0, 0.02, 0.0]),
        },
    ]
}

/// A pinhole camera forward and a fisheye turned 40 degrees to the side.
pub(crate) fn mixed_rig() -> Vec<RigCamera> {
    vec![
        RigCamera::at_body_origin(pinhole()),
        RigCamera {
            calibration: fisheye(),
            body_from_camera: pose([0.1, 0.0, 0.05, 0.0, 0.7, 0.0]),
        },
    ]
}

pub(crate) fn scene(
    rng: &mut Rng,
    poses: usize,
    landmarks: usize,
    cameras: Vec<RigCamera>,
) -> Scene {
    let poses: Vec<Se3Transform> = (0..poses)
        .map(|i| {
            let s = i as f64 / (poses.max(2) - 1) as f64 - 0.5;
            pose([
                4.0 * s,
                0.2 * (3.0 * s).sin(),
                0.5 * s * s,
                0.03 * rng.normal(),
                -0.3 * s + 0.03 * rng.normal(),
                0.03 * rng.normal(),
            ])
        })
        .collect();
    let points: Vec<[f64; 3]> = (0..landmarks)
        .map(|_| {
            [
                rng.range(-5.0, 5.0),
                rng.range(-2.5, 2.5),
                rng.range(5.0, 12.0),
            ]
        })
        .collect();
    let mut observations = Vec::new();
    for (p, world_from_body) in poses.iter().enumerate() {
        for (c, camera) in cameras.iter().enumerate() {
            let camera_from_world =
                se3_inverse(se3_compose(*world_from_body, camera.body_from_camera));
            for (l, point) in points.iter().enumerate() {
                let q = se3_act(&camera_from_world, *point);
                // Fisheye rays further than 75 degrees off axis are dropped.
                if q[2] <= 0.2 || (q[0] * q[0] + q[1] * q[1]).sqrt() > 3.7 * q[2] {
                    continue;
                }
                let Some(pixel) = project_camera_point_checked(
                    Point3 {
                        x: q[0],
                        y: q[1],
                        z: q[2],
                    },
                    &camera.calibration,
                ) else {
                    continue;
                };
                if (0.0..1280.0).contains(&pixel.u) && (0.0..800.0).contains(&pixel.v) {
                    observations.push((p, c, l, pixel));
                }
            }
        }
    }
    Scene {
        poses,
        points,
        cameras,
        observations,
    }
}

/// The scene's graph: pose 0 fixed at its truth, the other poses and the
/// landmarks perturbed, pixels with `sigma` noise.
pub(crate) fn build(rng: &mut Rng, scene: &Scene, sigma: f64, loss: RobustLoss) -> FactorGraph {
    let mut graph = FactorGraph::new();
    let cameras: Vec<_> = scene.cameras.iter().map(|c| graph.add_camera(*c)).collect();
    for (i, truth) in scene.poses.iter().enumerate() {
        let initial = if i == 0 {
            *truth
        } else {
            perturb(*truth, rng.normal6(0.1, 0.03))
        };
        graph.add_pose(initial);
    }
    graph.set_pose_fixed(PoseId(0), true).unwrap();
    for point in &scene.points {
        graph.add_landmark(Point3 {
            x: point[0] + 0.3 * rng.normal(),
            y: point[1] + 0.3 * rng.normal(),
            z: point[2] + 0.3 * rng.normal(),
        });
    }
    for &(p, c, l, pixel) in &scene.observations {
        let noisy = PixelCoordinate {
            u: pixel.u + sigma * rng.normal(),
            v: pixel.v + sigma * rng.normal(),
        };
        let observation = PixelObservation::isotropic(Timestamp(p as i64), noisy, sigma);
        graph
            .add_reprojection(PoseId(p), cameras[c], LandmarkId(l), observation, loss)
            .unwrap();
    }
    graph
}

pub(crate) fn landmark_rms(graph: &FactorGraph, points: &[[f64; 3]]) -> f64 {
    rms((0..points.len()).map(|l| {
        let p = graph.landmark(LandmarkId(l)).unwrap();
        let t = points[l];
        ((p.x - t[0]).powi(2) + (p.y - t[1]).powi(2) + (p.z - t[2]).powi(2)).sqrt()
    }))
}

fn worst_pose_error(graph: &FactorGraph, poses: &[Se3Transform]) -> (f64, f64) {
    let mut worst = (0.0f64, 0.0f64);
    for (a, b) in graph.poses().iter().zip(poses) {
        let (t, r) = pose_error(a, b);
        worst = (worst.0.max(t), worst.1.max(r));
    }
    worst
}

fn tight() -> SolverConfig {
    SolverConfig {
        max_iterations: 100,
        function_tolerance: 1e-14,
        parameter_tolerance: 1e-12,
        ..SolverConfig::default()
    }
}

#[test]
fn stereo_rig_bundle_adjustment_recovers_the_scene() {
    crate::accel::conform_scalar(
        &["eidos.estimation.schur_eliminate"],
        stereo_rig_bundle_adjustment,
    );
}

/// The scalar lane's evidence for estimation.schur_eliminate: a stereo
/// rig's bundle adjustment with the landmarks eliminated.
fn stereo_rig_bundle_adjustment() {
    let mut rng = Rng::new(2024);
    let scene = scene(&mut rng, 15, 300, stereo_rig());
    let sigma = 0.5;
    let mut graph = build(&mut rng, &scene, sigma, RobustLoss::L2);
    let initial_points = landmark_rms(&graph, &scene.points);
    let mut solver = Solver::new();
    let report = solver.solve(&mut graph, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    assert!(report.landmarks_eliminated);
    assert_eq!(report.factored_unknowns, 6 * 14);
    // The whitened cost is chi-square: the pixel residuals are the noise.
    let n = scene.observations.len();
    let dof = 2 * n - report.unknowns;
    let chi2 = 2.0 * report.final_cost / dof as f64;
    assert!((0.85..1.15).contains(&chi2), "chi2 per dof {chi2}");
    let points = landmark_rms(&graph, &scene.points);
    let (t, r) = worst_pose_error(&graph, &scene.poses);
    assert!(
        points < 0.02 && points < initial_points / 10.0,
        "{initial_points} -> {points}"
    );
    assert!(t < 0.005 && r < 0.001, "worst pose error {t} m {r} rad");
}

#[test]
fn schur_complement_dense_and_sparse_agree() {
    let mut rng = Rng::new(77);
    let scene = scene(&mut rng, 8, 120, stereo_rig());
    let graph = build(&mut rng, &scene, 0.5, RobustLoss::L2);
    let mut solver = Solver::new();
    let mut results = Vec::new();
    for (eliminate, linear_solver) in [
        (true, LinearSolver::Sparse),
        (true, LinearSolver::Dense),
        (false, LinearSolver::Sparse),
        (false, LinearSolver::Dense),
    ] {
        let mut g = graph.clone();
        let config = SolverConfig {
            eliminate_landmarks: eliminate,
            linear_solver,
            ..tight()
        };
        let report = solver.solve(&mut g, &config);
        assert!(report.converged(), "{report:?}");
        assert_eq!(report.landmarks_eliminated, eliminate);
        results.push(g);
    }
    let reference = &results[0];
    for g in &results[1..] {
        for (a, b) in reference.poses().iter().zip(g.poses()) {
            let (t, r) = pose_error(a, b);
            assert!(t < 1e-8 && r < 1e-9, "{t} {r}");
        }
        for l in 0..scene.points.len() {
            let (a, b) = (
                reference.landmark(LandmarkId(l)).unwrap(),
                g.landmark(LandmarkId(l)).unwrap(),
            );
            assert!((a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs() < 1e-7);
        }
    }
}

#[test]
fn schur_slot_table_matches_the_slot_search_bit_for_bit() {
    let mut rng = Rng::new(78);
    let scene = scene(&mut rng, 12, 150, mixed_rig());
    let graph = build(&mut rng, &scene, 0.5, RobustLoss::Huber { delta: 1.0 });
    let mut solved = Vec::new();
    for without_table in [false, true] {
        crate::solver::NO_SLOT_TABLE.with(|off| off.set(without_table));
        let mut g = graph.clone();
        let report = Solver::new().solve(&mut g, &tight());
        crate::solver::NO_SLOT_TABLE.with(|off| off.set(false));
        assert!(report.converged(), "{report:?}");
        solved.push((g, report));
    }
    let ((a, ra), (b, rb)) = (&solved[0], &solved[1]);
    assert_eq!(ra.final_cost.to_bits(), rb.final_cost.to_bits());
    assert_eq!(ra.iterations, rb.iterations);
    for (p, q) in a.poses().iter().zip(b.poses()) {
        assert_eq!(p, q);
    }
    for l in 0..scene.points.len() {
        assert_eq!(a.landmark(LandmarkId(l)), b.landmark(LandmarkId(l)));
    }
}

#[test]
fn pinhole_and_fisheye_rig_bundle_adjustment() {
    let mut rng = Rng::new(31);
    let scene = scene(&mut rng, 12, 250, mixed_rig());
    // Both cameras see landmarks.
    assert!(scene.observations.iter().any(|o| o.1 == 1));
    let mut graph = build(&mut rng, &scene, 0.5, RobustLoss::L2);
    let report = Solver::new().solve(&mut graph, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    let points = landmark_rms(&graph, &scene.points);
    let (t, r) = worst_pose_error(&graph, &scene.poses);
    assert!(points < 0.03, "landmark rms {points}");
    assert!(t < 0.01 && r < 0.002, "worst pose error {t} m {r} rad");
}

#[test]
fn robust_losses_reject_outlier_observations() {
    let mut rng = Rng::new(8);
    let scene = scene(&mut rng, 10, 200, stereo_rig());
    let sigma = 0.5;
    let clean = {
        let mut rng = Rng::new(1);
        let mut g = build(&mut rng, &scene, sigma, RobustLoss::L2);
        Solver::new().solve(&mut g, &SolverConfig::default());
        g
    };
    let clean_points = landmark_rms(&clean, &scene.points);
    // Same noise, then one observation in twenty moved 20-60 px.
    let corrupt = |loss: RobustLoss| {
        let mut rng = Rng::new(1);
        let mut g = build(&mut rng, &scene, sigma, loss);
        let mut rng = Rng::new(99);
        let mut outliers = Vec::new();
        for f in (0..g.factors.len()).step_by(20) {
            if let crate::graph::FactorKind::Reprojection { observation, .. } =
                &mut g.factors[f].kind
            {
                let (a, d) = (
                    rng.range(0.0, core::f64::consts::TAU),
                    rng.range(20.0, 60.0),
                );
                observation.pixel.u += d * a.cos();
                observation.pixel.v += d * a.sin();
                outliers.push(f);
            }
        }
        (g, outliers)
    };
    let mut solver = Solver::new();
    let (mut plain, _) = corrupt(RobustLoss::L2);
    solver.solve(&mut plain, &SolverConfig::default());
    let plain_points = landmark_rms(&plain, &scene.points);
    assert!(
        plain_points > 3.0 * clean_points,
        "L2 {plain_points} clean {clean_points}"
    );
    for loss in [
        RobustLoss::Huber { delta: 2.0 },
        RobustLoss::Cauchy { c: 2.0 },
    ] {
        let (mut g, outliers) = corrupt(loss);
        let report = solver.solve(&mut g, &SolverConfig::default());
        assert!(report.converged(), "{loss:?} {report:?}");
        let points = landmark_rms(&g, &scene.points);
        assert!(
            points < 1.5 * clean_points,
            "{loss:?}: {points} vs clean {clean_points}"
        );
        // Every outlier stands out by its error.
        for &f in &outliers {
            assert!(g.factor_error(crate::FactorId(f)).unwrap() > 100.0);
        }
    }
}

#[test]
fn rig_localization_against_a_known_map() {
    // Landmarks with surveyed positions (priors, 5 mm): only the rig pose is
    // estimated, as multi-camera PnP refinement.
    let mut rng = Rng::new(4);
    let scene = scene(&mut rng, 2, 80, mixed_rig());
    let mut graph = FactorGraph::new();
    let cameras: Vec<_> = scene.cameras.iter().map(|c| graph.add_camera(*c)).collect();
    let truth = scene.poses[1];
    let p = graph.add_pose(perturb(truth, [0.3, -0.2, 0.2, 0.1, -0.1, 0.05]));
    for point in &scene.points {
        let position = Point3 {
            x: point[0],
            y: point[1],
            z: point[2],
        };
        let l = graph.add_landmark(position);
        graph
            .add_landmark_prior(
                l,
                LandmarkPrior::isotropic(Timestamp(0), position, 0.005),
                RobustLoss::L2,
            )
            .unwrap();
    }
    for &(pose, c, l, pixel) in scene.observations.iter().filter(|o| o.0 == 1) {
        let noisy = PixelCoordinate {
            u: pixel.u + 0.3 * rng.normal(),
            v: pixel.v + 0.3 * rng.normal(),
        };
        graph
            .add_reprojection(
                p,
                cameras[c],
                LandmarkId(l),
                PixelObservation::isotropic(Timestamp(pose as i64), noisy, 0.3),
                RobustLoss::L2,
            )
            .unwrap();
    }
    let report = Solver::new().solve(&mut graph, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    let (t, r) = pose_error(&graph.pose(p).unwrap(), &truth);
    assert!(t < 0.01 && r < 0.002, "{t} m {r} rad");
}

#[test]
fn repeated_solves_reuse_the_analysis() {
    let mut rng = Rng::new(12);
    let scene = scene(&mut rng, 6, 60, stereo_rig());
    let mut graph = build(&mut rng, &scene, 0.5, RobustLoss::L2);
    let start = graph.clone();
    let mut solver = Solver::new();
    let first = solver.solve(&mut graph, &SolverConfig::default());
    assert!(!first.reused_analysis);
    let mut again = start.clone();
    let second = solver.solve(&mut again, &SolverConfig::default());
    assert!(second.reused_analysis);
    assert_eq!(first.final_cost.to_bits(), second.final_cost.to_bits());
    // A structural change is noticed.
    again.set_factor_enabled(crate::FactorId(0), false).unwrap();
    assert!(
        !solver
            .solve(&mut again, &SolverConfig::default())
            .reused_analysis
    );
    again.set_factor_enabled(crate::FactorId(0), true).unwrap();
    again.set_landmark_fixed(LandmarkId(3), true).unwrap();
    assert!(
        !solver
            .solve(&mut again, &SolverConfig::default())
            .reused_analysis
    );
}

#[test]
fn a_sliced_solve_matches_the_one_shot_solve() {
    let mut rng = Rng::new(31);
    let scene = scene(&mut rng, 8, 120, stereo_rig());
    let graph = build(&mut rng, &scene, 0.5, RobustLoss::L2);
    let config = SolverConfig {
        max_iterations: 60,
        ..tight()
    };
    let mut whole_graph = graph.clone();
    let mut whole_solver = Solver::new();
    let whole = whole_solver.solve(&mut whole_graph, &config);
    assert!(whole.converged() && whole.accepted_steps > 2, "{whole:?}");
    for slice in [1, 2, 3, 7] {
        let mut sliced = graph.clone();
        let mut solver = Solver::new();
        solver.begin(&sliced, &config);
        assert!(!solver.finished());
        let mut report;
        loop {
            report = solver.resume(&mut sliced, &config, slice);
            if solver.finished() {
                break;
            }
            assert_eq!(report.termination, Termination::MaxIterations);
        }
        assert_eq!(report, whole, "slice {slice}");
        assert_eq!(sliced.poses(), whole_graph.poses(), "slice {slice}");
        assert_eq!(solver.history(), whole_solver.history(), "slice {slice}");
        // A finished solve stays finished, whatever the slices ask for.
        assert_eq!(solver.resume(&mut sliced, &config, slice), whole);
    }
}

/// `scene`'s graph with Huber losses, one observation in twenty moved 20-60
/// px, and loose priors on every tenth landmark (general factors among the
/// reprojections).
fn kept_problem(seed: u64, cameras: Vec<RigCamera>) -> (Scene, FactorGraph) {
    let mut rng = Rng::new(seed);
    let scene = scene(&mut rng, 10, 200, cameras);
    let mut graph = build(&mut rng, &scene, 0.5, RobustLoss::Huber { delta: 2.0 });
    for f in (0..graph.factors.len()).step_by(20) {
        if let crate::graph::FactorKind::Reprojection { observation, .. } =
            &mut graph.factors[f].kind
        {
            let (a, d) = (
                rng.range(0.0, core::f64::consts::TAU),
                rng.range(20.0, 60.0),
            );
            observation.pixel.u += d * a.cos();
            observation.pixel.v += d * a.sin();
        }
    }
    for (l, point) in scene.points.iter().enumerate().step_by(10) {
        let position = Point3 {
            x: point[0],
            y: point[1],
            z: point[2],
        };
        graph
            .add_landmark_prior(
                LandmarkId(l),
                LandmarkPrior::isotropic(Timestamp(0), position, 0.5),
                RobustLoss::Huber { delta: 2.0 },
            )
            .unwrap();
    }
    (scene, graph)
}

#[test]
fn kept_jacobians_reach_the_same_minimum() {
    for (seed, cameras) in [(5, stereo_rig()), (6, mixed_rig())] {
        let (scene, graph) = kept_problem(seed, cameras);
        let mut plain = graph.clone();
        let full = Solver::new().solve(&mut plain, &tight());
        assert!(full.converged(), "{full:?}");
        let before = crate::solver::KEPT_STEPS.with(|n| n.get());
        let mut kept = graph.clone();
        let config = SolverConfig {
            relinearize_above: 1e-3,
            ..tight()
        };
        let report = Solver::new().solve(&mut kept, &config);
        let steps = crate::solver::KEPT_STEPS.with(|n| n.get()) - before;
        assert!(report.converged(), "{report:?}");
        assert!(steps >= 3, "seed {seed}: {steps} kept steps");
        let relative = (report.final_cost - full.final_cost) / full.final_cost;
        assert!(relative.abs() < 1e-6, "seed {seed}: cost {relative:e}");
        for (a, b) in plain.poses().iter().zip(kept.poses()) {
            let (t, r) = pose_error(a, b);
            assert!(t < 1e-5 && r < 1e-6, "seed {seed}: {t} m {r} rad");
        }
        assert!(
            (landmark_rms(&kept, &scene.points) - landmark_rms(&plain, &scene.points)).abs() < 1e-5
        );
    }
}

#[test]
fn kept_jacobians_stay_off_without_elimination_or_a_threshold() {
    let (_, graph) = kept_problem(7, stereo_rig());
    let mut plain = graph.clone();
    let reference = Solver::new().solve(&mut plain, &SolverConfig::default());
    let before = crate::solver::KEPT_STEPS.with(|n| n.get());
    // Without eliminated landmarks the threshold does nothing.
    let mut g = graph.clone();
    let config = SolverConfig {
        eliminate_landmarks: false,
        relinearize_above: 1e-3,
        ..SolverConfig::default()
    };
    let other = Solver::new().solve(&mut g, &config);
    assert!(other.converged(), "{other:?}");
    assert_eq!(crate::solver::KEPT_STEPS.with(|n| n.get()), before);
    // A zero threshold is the plain solve, bit for bit.
    let mut again = graph.clone();
    let config = SolverConfig {
        relinearize_above: 0.0,
        ..SolverConfig::default()
    };
    assert_eq!(Solver::new().solve(&mut again, &config), reference);
    assert_eq!(again.poses(), plain.poses());
}

#[test]
fn a_sliced_kept_solve_matches_the_one_shot_solve() {
    let (_, graph) = kept_problem(9, mixed_rig());
    let config = SolverConfig {
        max_iterations: 40,
        relinearize_above: 1e-3,
        ..tight()
    };
    let mut whole_graph = graph.clone();
    let mut whole_solver = Solver::new();
    let whole = whole_solver.solve(&mut whole_graph, &config);
    assert!(whole.accepted_steps > 3, "{whole:?}");
    for slice in [1, 2, 5] {
        let mut sliced = graph.clone();
        let mut solver = Solver::new();
        solver.begin(&sliced, &config);
        let mut report;
        loop {
            report = solver.resume(&mut sliced, &config, slice);
            if solver.finished() {
                break;
            }
        }
        assert_eq!(report, whole, "slice {slice}");
        assert_eq!(sliced.poses(), whole_graph.poses(), "slice {slice}");
        assert_eq!(solver.history(), whole_solver.history(), "slice {slice}");
    }
}
