//! Pose-graph optimisation: rig poses tied by relative-pose constraints
//! (odometry, loop closures) and optional pose priors.
//!
//! [`PoseGraph`] is a [`FactorGraph`] with a timestamp per pose. It can
//! seed the poses by composing constraints outward from an anchor
//! ([`PoseGraph::initialize_from_constraints`]), and [`PoseGraph::optimize`]
//! holds the first pose fixed when nothing else ties the graph to the
//! reference frame, since relative constraints alone leave it free.

use crate::constraints::{PosePrior, RelativePoseConstraint, Timestamp};
use crate::graph::{FactorGraph, FactorId, FactorKind, GraphError, PoseId};
use crate::solver::{SolveReport, Solver, SolverConfig};
use eidos_calibration::{RobustLoss, Se3Transform, se3_compose, se3_inverse};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Rig poses with relative-pose constraints and priors (see the module
/// docs). The caller owns it; nothing runs in the background.
#[derive(Clone, Debug, Default)]
pub struct PoseGraph {
    graph: FactorGraph,
    times: Vec<Timestamp>,
    queue: Vec<usize>,
    seeded: Vec<bool>,
    /// Each pose's relative-pose factors, in the order they were added.
    incident_ptr: Vec<usize>,
    incident: Vec<usize>,
}

impl PoseGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Empties the graph, keeping its allocations.
    pub fn clear(&mut self) {
        self.graph.clear();
        self.times.clear();
    }

    /// Adds the rig's pose at `time`, with its initial value.
    pub fn add_pose(&mut self, time: Timestamp, initial: Se3Transform) -> PoseId {
        self.times.push(time);
        self.graph.add_pose(initial)
    }

    /// The pose stamped `time`, if any (the first one added at that time).
    pub fn pose_at(&self, time: Timestamp) -> Option<PoseId> {
        self.times.iter().position(|&t| t == time).map(PoseId)
    }

    pub fn time(&self, id: PoseId) -> Option<Timestamp> {
        self.times.get(id.0).copied()
    }

    pub fn pose(&self, id: PoseId) -> Option<Se3Transform> {
        self.graph.pose(id)
    }

    pub fn poses(&self) -> &[Se3Transform] {
        self.graph.poses()
    }

    pub fn len(&self) -> usize {
        self.times.len()
    }

    pub fn is_empty(&self) -> bool {
        self.times.is_empty()
    }

    /// Adds a relative-pose constraint between the poses stamped with its
    /// `from_time` and `to_time`.
    pub fn add_constraint(
        &mut self,
        constraint: RelativePoseConstraint,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        let from = self
            .pose_at(constraint.from_time)
            .ok_or(GraphError::NoPoseAt(constraint.from_time))?;
        let to = self
            .pose_at(constraint.to_time)
            .ok_or(GraphError::NoPoseAt(constraint.to_time))?;
        self.graph.add_relative_pose(from, to, constraint, loss)
    }

    /// Adds a relative-pose constraint between two given poses.
    pub fn add_constraint_between(
        &mut self,
        from: PoseId,
        to: PoseId,
        constraint: RelativePoseConstraint,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        self.graph.add_relative_pose(from, to, constraint, loss)
    }

    pub fn add_prior(
        &mut self,
        pose: PoseId,
        prior: PosePrior,
        loss: RobustLoss,
    ) -> Result<FactorId, GraphError> {
        self.graph.add_pose_prior(pose, prior, loss)
    }

    pub fn set_fixed(&mut self, pose: PoseId, fixed: bool) -> Result<(), GraphError> {
        self.graph.set_pose_fixed(pose, fixed)
    }

    pub fn graph(&self) -> &FactorGraph {
        &self.graph
    }

    /// The underlying graph, for factor errors, switching factors off, or
    /// adding landmarks and observations alongside the poses.
    pub fn graph_mut(&mut self) -> &mut FactorGraph {
        &mut self.graph
    }

    /// Seeds every pose reachable from `anchor` by composing constraint
    /// measurements breadth-first from it (in either direction), in the
    /// order constraints were added; `anchor` and unreachable poses keep
    /// their values. Returns how many poses were seeded.
    pub fn initialize_from_constraints(&mut self, anchor: PoseId) -> usize {
        let n = self.graph.pose_count();
        if anchor.0 >= n {
            return 0;
        }
        // Incidence lists (counting sort keeps the factors' order).
        self.incident_ptr.clear();
        self.incident_ptr.resize(n + 1, 0);
        for factor in self.graph.factors.iter().filter(|f| f.enabled) {
            if let FactorKind::RelativePose { from, to, .. } = factor.kind {
                self.incident_ptr[from + 1] += 1;
                self.incident_ptr[to + 1] += 1;
            }
        }
        for i in 0..n {
            self.incident_ptr[i + 1] += self.incident_ptr[i];
        }
        self.incident.clear();
        self.incident.resize(self.incident_ptr[n], 0);
        self.queue.clear();
        self.queue.extend_from_slice(&self.incident_ptr[..n]);
        for (f, factor) in self.graph.factors.iter().enumerate() {
            if !factor.enabled {
                continue;
            }
            if let FactorKind::RelativePose { from, to, .. } = factor.kind {
                for pose in [from, to] {
                    self.incident[self.queue[pose]] = f;
                    self.queue[pose] += 1;
                }
            }
        }

        self.seeded.clear();
        self.seeded.resize(n, false);
        self.seeded[anchor.0] = true;
        self.queue.clear();
        self.queue.push(anchor.0);
        let mut head = 0;
        let mut count = 0;
        while head < self.queue.len() {
            let current = self.queue[head];
            head += 1;
            for k in self.incident_ptr[current]..self.incident_ptr[current + 1] {
                let FactorKind::RelativePose {
                    from,
                    to,
                    constraint,
                } = self.graph.factors[self.incident[k]].kind
                else {
                    continue;
                };
                let (next, value) = if from == current && !self.seeded[to] {
                    (
                        to,
                        se3_compose(self.graph.poses[from], constraint.measurement),
                    )
                } else if to == current && !self.seeded[from] {
                    (
                        from,
                        se3_compose(self.graph.poses[to], se3_inverse(constraint.measurement)),
                    )
                } else {
                    continue;
                };
                self.graph.poses[next] = value;
                self.seeded[next] = true;
                self.queue.push(next);
                count += 1;
            }
        }
        count
    }

    /// Optimises the poses. When no pose is fixed and no prior is present,
    /// the first pose is held for this solve (the gauge).
    pub fn optimize(&mut self, solver: &mut Solver, config: &SolverConfig) -> SolveReport {
        let anchored = self.graph.pose_fixed.iter().any(|&f| f)
            || self
                .graph
                .factors
                .iter()
                .any(|f| f.enabled && matches!(f.kind, FactorKind::PosePrior { .. }));
        let hold = !anchored && !self.graph.poses.is_empty();
        if hold {
            self.graph.pose_fixed[0] = true;
        }
        let report = solver.solve(&mut self.graph, config);
        if hold {
            self.graph.pose_fixed[0] = false;
        }
        report
    }
}
