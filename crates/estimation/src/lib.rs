//! Estimation from observations for Eidos: sparse nonlinear least squares
//! over rig poses and landmarks, for bundle adjustment, pose graphs and the
//! localization problems between them.
//!
//! Everything here is geometry (`docs/scope.md`): the solver knows rig
//! poses, landmarks, cameras and constraints with uncertainties, never what
//! produced them.
//!
//! - **Variables.** Rig poses (`reference_T_body`, SE(3), 6 degrees of
//!   freedom, moved on the manifold by `T exp(d)`) and landmarks (points in
//!   the reference frame). Either can be held fixed.
//! - **Factors.** A [`PixelObservation`] of a landmark by one [`RigCamera`]
//!   of the rig (pinhole Brown-Conrady or equidistant fisheye, with the
//!   camera's extrinsics in the body); a [`RelativePoseConstraint`] between
//!   two poses; a [`PosePrior`]; a [`LandmarkPrior`]. Each has an
//!   information matrix, a timestamp, and a robust loss
//!   ([`RobustLoss::L2`], `Huber`, `Cauchy` or `Tukey`).
//! - **Solver.** [`Solver`] runs Gauss-Newton or Levenberg-Marquardt over a
//!   [`FactorGraph`], with block-sparse normal equations, a minimum-degree
//!   ordering, sparse or dense Cholesky, and the Schur complement that
//!   eliminates landmarks in bundle adjustment. It reports why it stopped
//!   ([`SolveReport`], [`Solver::history`]).
//! - **Pose graphs.** [`PoseGraph`] wraps a graph of poses and relative
//!   constraints with timestamps, seeds poses from the constraints, and
//!   fixes the gauge.
//!
//! The caller owns the graph and the solver: the graph holds the problem and
//! its current values, the solver holds reusable scratch and the analysis of
//! the last structure it saw. Nothing runs in the background and nothing is
//! global; a solve of a problem with an unchanged structure allocates
//! nothing.
//!
//! The SO(3) and SE(3) maps (`exp`, `log`, adjoints, Jacobians) live in
//! `eidos-calibration` with the rotation and pose types, and are re-exported
//! here.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

mod constraints;
mod factors;
mod graph;
mod linalg;
mod pose_graph;
mod solver;

pub use constraints::{
    LandmarkPrior, PixelObservation, PosePrior, RelativePoseConstraint, Timestamp,
    diagonal_information, information_from_covariance, pose_information,
};
pub use eidos_calibration::{
    Matrix3, Matrix6, RobustLoss, Se3Transform, Vector3, Vector6, se3_act, se3_adjoint,
    se3_compose, se3_exp, se3_identity, se3_inverse, se3_left_jacobian, se3_left_jacobian_inverse,
    se3_log, se3_retract, se3_right_jacobian, se3_right_jacobian_inverse, so3_exp, so3_hat,
    so3_left_jacobian, so3_left_jacobian_inverse, so3_log, so3_right_jacobian,
    so3_right_jacobian_inverse, so3_vee,
};
pub use graph::{CameraId, FactorGraph, FactorId, GraphError, LandmarkId, PoseId, RigCamera};
pub use linalg::Ordering;
pub use pose_graph::PoseGraph;
pub use solver::{
    IterationRecord, LinearSolver, Method, SolveReport, Solver, SolverConfig, Termination,
};

#[cfg(test)]
mod tests;
