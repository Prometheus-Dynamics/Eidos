//! Degenerate and ill-conditioned problems: free gauges, unobservable
//! variables, landmarks behind cameras, extreme information matrices and
//! invalid input.

use super::bundle::{build, landmark_rms, scene, stereo_rig};
use super::pose_graph::{loop_constraints, loop_truth};
use super::{Rng, perturb, pinhole, pose, pose_error, relative, translation};
use crate::{
    FactorGraph, GraphError, LandmarkId, LandmarkPrior, Method, PixelObservation, PoseGraph,
    PoseId, PosePrior, RelativePoseConstraint, RigCamera, Solver, SolverConfig, Termination,
    Timestamp, information_from_covariance,
};
use eidos_calibration::{PixelCoordinate, Point3, RobustLoss, se3_identity};

fn gauss_newton() -> SolverConfig {
    SolverConfig {
        method: Method::GaussNewton,
        ..SolverConfig::default()
    }
}

#[test]
fn empty_and_fully_fixed_graphs() {
    let mut solver = Solver::new();
    let mut graph = FactorGraph::new();
    let report = solver.solve(&mut graph, &SolverConfig::default());
    assert_eq!(report.termination, Termination::NoVariables);
    assert!(report.converged());

    let p = graph.add_pose(se3_identity());
    graph
        .add_pose_prior(
            p,
            PosePrior::isotropic(Timestamp(0), translation(1.0, 0.0, 0.0), 0.1, 0.1),
            RobustLoss::L2,
        )
        .unwrap();
    graph.set_pose_fixed(p, true).unwrap();
    let report = solver.solve(&mut graph, &SolverConfig::default());
    assert_eq!(report.termination, Termination::NoVariables);
    assert_eq!(graph.pose(p), Some(se3_identity()));
    // Freed, it moves to its prior.
    graph.set_pose_fixed(p, false).unwrap();
    let report = solver.solve(&mut graph, &SolverConfig::default());
    assert!(report.converged());
    let (t, _) = pose_error(&graph.pose(p).unwrap(), &translation(1.0, 0.0, 0.0));
    assert!(t < 1e-9);
}

#[test]
fn a_free_gauge_fails_gauss_newton_and_is_damped_by_levenberg_marquardt() {
    let mut rng = Rng::new(17);
    let truth = loop_truth(20);
    let constraints = loop_constraints(&mut rng, &truth);
    let mut graph = FactorGraph::new();
    for t in &truth {
        graph.add_pose(perturb(*t, rng.normal6(0.05, 0.02)));
    }
    for c in &constraints {
        let (a, b) = (c.from_time.0 as usize, c.to_time.0 as usize);
        graph
            .add_relative_pose(PoseId(a), PoseId(b), *c, RobustLoss::L2)
            .unwrap();
    }
    // Nothing fixes the frame: H has a six-dimensional null space.
    let mut gn = graph.clone();
    let report = Solver::new().solve(&mut gn, &gauss_newton());
    assert_eq!(report.termination, Termination::LinearSolverFailed);
    assert_eq!(gn.poses(), graph.poses());

    let report = Solver::new().solve(&mut graph, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    // The relative poses are right whatever frame the solve drifted to.
    let mut anchored = PoseGraph::new();
    for (i, t) in truth.iter().enumerate() {
        anchored.add_pose(Timestamp(i as i64), *t);
    }
    for c in &constraints {
        anchored.add_constraint(*c, RobustLoss::L2).unwrap();
    }
    anchored.optimize(&mut Solver::new(), &SolverConfig::default());
    for i in 1..truth.len() {
        let free = relative(&graph.poses()[0], &graph.poses()[i]);
        let fixed = relative(&anchored.poses()[0], &anchored.poses()[i]);
        let (t, r) = pose_error(&free, &fixed);
        assert!(t < 1e-3 && r < 1e-4, "pose {i}: {t} {r}");
    }
}

#[test]
fn an_unobservable_landmark_is_damped_and_the_rest_still_solves() {
    let mut rng = Rng::new(23);
    let scene = scene(&mut rng, 6, 60, stereo_rig());
    let mut graph = build(&mut rng, &scene, 0.5, RobustLoss::L2);
    // A landmark seen once by one camera: its depth is free.
    let lonely = graph.add_landmark(Point3 {
        x: 0.0,
        y: 0.0,
        z: 8.0,
    });
    graph
        .add_reprojection(
            PoseId(0),
            crate::CameraId(0),
            lonely,
            PixelObservation::isotropic(Timestamp(0), PixelCoordinate { u: 650.0, v: 400.0 }, 0.5),
            RobustLoss::L2,
        )
        .unwrap();
    let mut gn = graph.clone();
    assert_eq!(
        Solver::new().solve(&mut gn, &gauss_newton()).termination,
        Termination::LinearSolverFailed
    );
    for eliminate in [true, false] {
        let mut g = graph.clone();
        let config = SolverConfig {
            eliminate_landmarks: eliminate,
            ..SolverConfig::default()
        };
        let report = Solver::new().solve(&mut g, &config);
        assert!(report.final_cost < 1e-3 * report.initial_cost, "{report:?}");
        assert!(landmark_rms(&g, &scene.points) < 0.05);
        // The lonely landmark still projects onto its pixel.
        assert!(
            g.factor_error(crate::FactorId(g.factor_count() - 1))
                .unwrap()
                < 1e-6
        );
    }
}

#[test]
fn landmarks_behind_the_camera_are_reported_and_skipped() {
    let mut rng = Rng::new(29);
    let scene = scene(&mut rng, 5, 50, stereo_rig());
    let mut graph = build(&mut rng, &scene, 0.5, RobustLoss::L2);
    // Start one landmark behind every camera.
    graph
        .set_landmark(
            LandmarkId(0),
            Point3 {
                x: 0.0,
                y: 0.0,
                z: -5.0,
            },
        )
        .unwrap();
    let behind = (0..graph.factor_count())
        .filter(|&f| graph.factor_error(crate::FactorId(f)).is_none())
        .count();
    assert!(behind > 0);
    assert_eq!(graph.cost().1, behind);
    let report = Solver::new().solve(&mut graph, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    // The step never pushes more factors behind their cameras, and the
    // landmarks that were seen are recovered.
    assert!(report.invalid_factors <= behind);
    let rest: Vec<[f64; 3]> = scene.points[1..].to_vec();
    let mut tail = FactorGraph::new();
    for l in 1..scene.points.len() {
        tail.add_landmark(graph.landmark(LandmarkId(l)).unwrap());
    }
    assert!(landmark_rms(&tail, &rest) < 0.05);
}

#[test]
fn extreme_and_correlated_information_matrices() {
    // A pose prior certain to 0.1 mm on one axis and 100 m on another,
    // with a correlation, chained to a second pose: the information spans
    // twelve orders of magnitude (the normal equations' conditioning; much
    // past that double precision cannot factor them).
    let mut cov = [[0.0; 6]; 6];
    let sigmas = [1e-4, 1e2, 0.1, 1e-4, 1.0, 0.01];
    for i in 0..6 {
        cov[i][i] = sigmas[i] * sigmas[i];
    }
    cov[2][5] = 0.5 * sigmas[2] * sigmas[5];
    cov[5][2] = cov[2][5];
    let target = pose([0.3, -1.0, 2.0, 0.1, 0.2, -0.3]);
    let mut graph = FactorGraph::new();
    let a = graph.add_pose(se3_identity());
    let b = graph.add_pose(se3_identity());
    graph
        .add_pose_prior(
            a,
            PosePrior::from_covariance(Timestamp(0), target, cov).unwrap(),
            RobustLoss::L2,
        )
        .unwrap();
    let step = pose([1.0, 0.0, 0.0, 0.0, 0.0, 0.5]);
    graph
        .add_relative_pose(
            a,
            b,
            RelativePoseConstraint::isotropic(Timestamp(0), Timestamp(1), step, 1e-3, 1e-4),
            RobustLoss::L2,
        )
        .unwrap();
    let mut solver = Solver::new();
    let report = solver.solve(&mut graph, &SolverConfig::default());
    assert!(report.converged(), "{report:?}");
    assert!(report.iterations < 30, "{report:?}");
    assert!(report.final_cost < 1e-12, "{report:?}");
    let (t, r) = pose_error(&graph.pose(a).unwrap(), &target);
    assert!(t < 1e-6 && r < 1e-8, "{t} {r}");
    let (t, r) = pose_error(
        &graph.pose(b).unwrap(),
        &eidos_calibration::se3_compose(target, step),
    );
    assert!(t < 1e-6 && r < 1e-8, "{t} {r}");
}

#[test]
fn invalid_input_is_refused() {
    let mut graph = FactorGraph::new();
    let a = graph.add_pose(se3_identity());
    let b = graph.add_pose(se3_identity());
    let camera = graph.add_camera(RigCamera::at_body_origin(pinhole()));
    let l = graph.add_landmark(Point3::default());
    let mut constraint =
        RelativePoseConstraint::isotropic(Timestamp(0), Timestamp(1), se3_identity(), 0.1, 0.1);
    assert_eq!(
        graph.add_relative_pose(a, a, constraint, RobustLoss::L2),
        Err(GraphError::SamePose(a))
    );
    assert_eq!(
        graph.add_relative_pose(a, PoseId(9), constraint, RobustLoss::L2),
        Err(GraphError::UnknownPose(PoseId(9)))
    );
    constraint.information[3][3] = -1.0;
    assert_eq!(
        graph.add_relative_pose(a, b, constraint, RobustLoss::L2),
        Err(GraphError::InvalidInformation)
    );
    let observation =
        PixelObservation::isotropic(Timestamp(0), PixelCoordinate { u: 1.0, v: 1.0 }, 1.0);
    assert_eq!(
        graph.add_reprojection(a, crate::CameraId(3), l, observation, RobustLoss::L2),
        Err(GraphError::UnknownCamera(crate::CameraId(3)))
    );
    assert_eq!(
        graph.add_reprojection(a, camera, LandmarkId(5), observation, RobustLoss::L2),
        Err(GraphError::UnknownLandmark(LandmarkId(5)))
    );
    let singular = LandmarkPrior::new(
        Timestamp(0),
        Point3::default(),
        [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
    );
    assert_eq!(
        graph.add_landmark_prior(l, singular, RobustLoss::L2),
        Err(GraphError::InvalidInformation)
    );
    assert_eq!(graph.factor_count(), 0);
    // Covariances must be symmetric positive definite.
    assert!(information_from_covariance([[1.0, 0.5], [0.4, 1.0]]).is_none());
    assert!(information_from_covariance([[1.0, 2.0], [2.0, 1.0]]).is_none());
    let info = information_from_covariance([[4.0, 1.0], [1.0, 2.0]]).unwrap();
    assert!((info[0][0] - 2.0 / 7.0).abs() < 1e-15 && (info[0][1] + 1.0 / 7.0).abs() < 1e-15);
}
