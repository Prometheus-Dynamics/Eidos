//! `estimation.sim3_pose_graph`: the least-squares correction of keyframe
//! similarities from relative similarities and anchors (`Sim3PoseGraph`).
//!
//! The node takes the whole graph as one value (`eidos:sim3_graph`) and
//! returns the corrected node poses with how the solve ended
//! (`eidos:sim3_solution`). The graph is rebuilt from its value on each call,
//! so the node keeps no history; the solver's buffers are reused.
//!
//! Constraints are isotropic (one sigma per translation, rotation and
//! log-scale component), and robust losses are not exposed: every constraint
//! is plain least squares. A node's index is its position in `nodes`.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_estimation::{RobustLoss, Sim3Config, Sim3Error, Sim3NodeId, Sim3PoseGraph};
use eidos_estimation::{Sim3Constraint, Sim3Prior};

use crate::support::OutputPool;
use crate::types::{Sim3Graph, Sim3Pose, Sim3Solution};

/// `estimation.sim3_pose_graph`: the solver's stopping rules
/// (`Sim3Config`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct Sim3SolveConfig {
    #[port(
        default = 100,
        min = 1,
        max = 100000,
        description = "Most steps tried, accepted or not."
    )]
    pub max_iterations: u32,
    #[port(
        default = 0.0000000001,
        min = 0.0,
        max = 1.0,
        description = "Stop when an accepted step lowers the cost by less than this fraction."
    )]
    pub function_tolerance: f64,
    #[port(
        default = 0.0000000001,
        min = 0.0,
        max = 1.0,
        description = "Stop when no gradient component exceeds this."
    )]
    pub gradient_tolerance: f64,
    #[port(
        default = 0.0000000001,
        min = 0.0,
        max = 1.0,
        description = "Stop when the largest step is below this, relative to the largest state component."
    )]
    pub parameter_tolerance: f64,
    #[port(
        default = 0.0001,
        min = 0.000000000001,
        max = 1000000000000.0,
        description = "Levenberg-Marquardt's first damping."
    )]
    pub initial_lambda: f64,
}

impl Default for Sim3SolveConfig {
    fn default() -> Self {
        let solver = Sim3Config::default();
        Self {
            max_iterations: solver.max_iterations,
            function_tolerance: solver.function_tolerance,
            gradient_tolerance: solver.gradient_tolerance,
            parameter_tolerance: solver.parameter_tolerance,
            initial_lambda: solver.initial_lambda,
        }
    }
}

impl Sim3SolveConfig {
    fn solver(&self) -> Sim3Config {
        Sim3Config {
            max_iterations: self.max_iterations,
            function_tolerance: self.function_tolerance,
            gradient_tolerance: self.gradient_tolerance,
            parameter_tolerance: self.parameter_tolerance,
            initial_lambda: self.initial_lambda,
        }
    }
}

#[derive(Default)]
pub struct Sim3State {
    graph: Sim3PoseGraph,
    ids: Vec<Sim3NodeId>,
    solution: OutputPool<Sim3Solution>,
}

fn graph_error(error: Sim3Error) -> NodeError {
    NodeError::Handler(format!("sim3 pose graph: {error}"))
}

fn node_id(ids: &[Sim3NodeId], index: u32) -> Result<Sim3NodeId, NodeError> {
    ids.get(index as usize).copied().ok_or_else(|| {
        NodeError::Handler(format!(
            "sim3 pose graph refers to node {index}, of {} nodes",
            ids.len()
        ))
    })
}

/// Builds `state.graph` from `input`, optimises it, and reports the corrected
/// poses. Errors (a node out of range, a sigma that is not positive, a
/// self-edge) are graph errors.
#[node(
    id = "estimation.sim3_pose_graph",
    summary = "Corrects keyframe similarities (scale, rotation, translation) from relative similarities and anchors (Levenberg-Marquardt pose graph)",
    inputs("graph", config = Sim3SolveConfig),
    outputs("solution"),
    state(Sim3State),
    shareable
)]
pub fn sim3_pose_graph(
    graph: &Sim3Graph,
    config: Sim3SolveConfig,
    state: &mut Sim3State,
) -> Result<Arc<Sim3Solution>, NodeError> {
    let Sim3State {
        graph: solver_graph,
        ids,
        solution,
    } = state;
    solver_graph.clear();
    ids.clear();
    for pose in &graph.nodes {
        ids.push(solver_graph.add_node(pose.to_transform()));
    }
    for edge in &graph.edges {
        let from = node_id(ids, edge.from)?;
        let to = node_id(ids, edge.to)?;
        let sigma = edge.sigma;
        solver_graph
            .add_constraint(
                from,
                to,
                Sim3Constraint::isotropic(
                    edge.measurement.to_transform(),
                    sigma.translation,
                    sigma.rotation,
                    sigma.scale,
                ),
                RobustLoss::L2,
            )
            .map_err(graph_error)?;
    }
    for anchor in &graph.anchors {
        let node = node_id(ids, anchor.node)?;
        let sigma = anchor.sigma;
        solver_graph
            .add_prior(
                node,
                Sim3Prior::isotropic(
                    anchor.pose.to_transform(),
                    sigma.translation,
                    sigma.rotation,
                    sigma.scale,
                ),
                RobustLoss::L2,
            )
            .map_err(graph_error)?;
    }
    let report = solver_graph.optimize(&config.solver());
    solution.fill(
        || Ok::<_, NodeError>(Sim3Solution::default()),
        |out| {
            out.converged = report.converged();
            out.iterations = report.iterations;
            out.accepted_steps = report.accepted_steps;
            out.initial_cost = report.initial_cost;
            out.final_cost = report.final_cost;
            out.poses.clear();
            out.poses
                .extend(solver_graph.nodes().iter().map(Sim3Pose::from_transform));
            Ok::<(), NodeError>(())
        },
    )
}
