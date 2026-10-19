//! Every factor's analytic Jacobian against central differences of its
//! whitened residual, under the solver's own retractions.

use super::{Rng, fisheye, perturb, pinhole, pose, relative};
use crate::factors::linearize;
use crate::graph::{FactorGraph, RigCamera, Variable};
use crate::{
    LandmarkPrior, PixelObservation, PosePrior, RelativePoseConstraint, Timestamp,
    information_from_covariance,
};
use eidos_calibration::{PixelCoordinate, Point3, RobustLoss};

/// Compares the Jacobians of the graph's factor 0 with differences.
fn check_factor(graph: &FactorGraph) {
    let factor = &graph.factors[0];
    let lin = linearize(factor, &graph.poses, &graph.landmarks, &graph.cameras, true)
        .expect("factor evaluates");
    let h = 1e-6;
    for (v, var) in factor.variables().iter().enumerate() {
        let Some(var) = var else { continue };
        for k in 0..var.dim() {
            let mut plus = graph.clone();
            let mut minus = graph.clone();
            match *var {
                Variable::Pose(p) => {
                    let mut d = [0.0; 6];
                    d[k] = h;
                    plus.poses[p] = perturb(graph.poses[p], d);
                    d[k] = -h;
                    minus.poses[p] = perturb(graph.poses[p], d);
                }
                Variable::Landmark(l) => {
                    plus.landmarks[l][k] += h;
                    minus.landmarks[l][k] -= h;
                }
            }
            let eval = |g: &FactorGraph| {
                linearize(&g.factors[0], &g.poses, &g.landmarks, &g.cameras, false).unwrap()
            };
            let (rp, rm) = (eval(&plus), eval(&minus));
            for row in 0..lin.dim {
                let numeric = (rp.residual[row] - rm.residual[row]) / (2.0 * h);
                let analytic = lin.jacobians[v][row][k];
                let scale = 1.0 + analytic.abs();
                assert!(
                    (numeric - analytic).abs() < 2e-5 * scale,
                    "{var:?} col {k} row {row}: numeric {numeric} analytic {analytic}"
                );
            }
        }
    }
}

fn correlated_pose_information() -> [[f64; 6]; 6] {
    let mut cov = [[0.0; 6]; 6];
    for i in 0..6 {
        cov[i][i] = if i < 3 { 0.01 } else { 0.0004 };
    }
    cov[0][4] = 0.0008;
    cov[4][0] = 0.0008;
    cov[1][2] = -0.003;
    cov[2][1] = -0.003;
    information_from_covariance(cov).unwrap()
}

#[test]
fn reprojection_jacobians_pinhole_and_fisheye_rig_cameras() {
    let mut rng = Rng::new(3);
    for calibration in [pinhole(), fisheye()] {
        for trial in 0..20 {
            let mut graph = FactorGraph::new();
            let body_from_camera = pose([
                0.1 * rng.normal(),
                0.05,
                0.02,
                0.05 * rng.normal(),
                0.1 * rng.normal(),
                0.02,
            ]);
            let camera = graph.add_camera(RigCamera {
                calibration,
                body_from_camera,
            });
            let world_from_body = pose([
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-0.5, 0.5),
                rng.range(-0.5, 0.5),
                rng.range(-3.0, 3.0),
            ]);
            let p = graph.add_pose(world_from_body);
            // A point in front of the camera, well inside the image.
            let world_from_camera =
                eidos_calibration::se3_compose(world_from_body, body_from_camera);
            let local = [
                rng.range(-1.0, 1.0),
                rng.range(-0.7, 0.7),
                rng.range(2.0, 6.0),
            ];
            let w = eidos_calibration::se3_act(&world_from_camera, local);
            let l = graph.add_landmark(Point3 {
                x: w[0],
                y: w[1],
                z: w[2],
            });
            let observation = PixelObservation::new(
                Timestamp(trial),
                PixelCoordinate { u: 600.0, v: 410.0 },
                [[2.0, 0.3], [0.3, 1.0]],
            );
            graph
                .add_reprojection(p, camera, l, observation, RobustLoss::L2)
                .unwrap();
            check_factor(&graph);
        }
    }
}

#[test]
fn relative_pose_and_prior_jacobians() {
    let mut rng = Rng::new(11);
    for _ in 0..30 {
        let mut graph = FactorGraph::new();
        let a = pose(rng.normal6(2.0, 1.0));
        let b = pose(rng.normal6(2.0, 1.0));
        let pa = graph.add_pose(a);
        let pb = graph.add_pose(b);
        // A measurement near the truth, so the residual is small but not 0.
        let z = perturb(relative(&a, &b), rng.normal6(0.1, 0.1));
        let constraint = RelativePoseConstraint::new(
            Timestamp(0),
            Timestamp(1),
            z,
            correlated_pose_information(),
        );
        graph
            .add_relative_pose(pa, pb, constraint, RobustLoss::L2)
            .unwrap();
        check_factor(&graph);

        let mut graph = FactorGraph::new();
        let p = graph.add_pose(a);
        let prior = PosePrior::new(
            Timestamp(0),
            perturb(a, rng.normal6(0.2, 0.3)),
            correlated_pose_information(),
        );
        graph.add_pose_prior(p, prior, RobustLoss::L2).unwrap();
        check_factor(&graph);
    }
}

#[test]
fn relative_pose_jacobian_with_a_large_residual() {
    let mut graph = FactorGraph::new();
    let a = pose([0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let b = pose([1.0, 0.0, 0.0, 0.0, 0.0, 2.5]);
    let pa = graph.add_pose(a);
    let pb = graph.add_pose(b);
    let constraint = RelativePoseConstraint::isotropic(
        Timestamp(0),
        Timestamp(1),
        pose([0.0, 1.0, 0.0, 0.3, 0.0, 0.0]),
        0.1,
        0.05,
    );
    graph
        .add_relative_pose(pa, pb, constraint, RobustLoss::L2)
        .unwrap();
    check_factor(&graph);
}

#[test]
fn landmark_prior_jacobian() {
    let mut graph = FactorGraph::new();
    let l = graph.add_landmark(Point3 {
        x: 1.0,
        y: -2.0,
        z: 3.0,
    });
    let cov = [[0.04, 0.01, 0.0], [0.01, 0.09, -0.02], [0.0, -0.02, 0.01]];
    let prior = LandmarkPrior::from_covariance(
        Timestamp(0),
        Point3 {
            x: 1.1,
            y: -2.2,
            z: 2.9,
        },
        cov,
    )
    .unwrap();
    graph.add_landmark_prior(l, prior, RobustLoss::L2).unwrap();
    check_factor(&graph);
    // The whitened error is the Mahalanobis distance.
    let r = [-0.1, 0.2, 0.1];
    let info = prior.information;
    let mut expected = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            expected += r[i] * info[i][j] * r[j];
        }
    }
    let got = graph.factor_error(crate::FactorId(0)).unwrap();
    assert!((got - expected).abs() < 1e-9 * expected);
}
