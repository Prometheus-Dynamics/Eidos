//! Similarity pose graphs: keyframes with a scale each, tied by relative
//! similarities, for loop correction of a monocular map.
//!
//! A monocular map's keyframe poses drift in scale as well as in rotation
//! and translation. Each node here carries a [`Sim3Transform`] `S` that maps
//! the keyframe's own frame to the reference frame (`reference_from_frame`,
//! scale included). Relative constraints (consecutive keyframes, or a loop
//! found between two keyframes) say how `S_i^-1 S_j` should look; the solver
//! moves every node so that they hold in the least-squares sense.
//!
//! The residual of a relative constraint `Z` at `D = Z^-1 S_i^-1 S_j` is
//! `(t_D, phi_D, ln s_D)`: the translation, the rotation's axis-angle and the
//! log-scale of `D`. The Sim(3) logarithm would use `W^-1 t_D` for the
//! translation instead of `t_D`; the two agree at zero and differ by terms
//! of the size of `|phi_D| |t_D|` (the SE(3) case is `J_l^-1 t - t`), so a
//! noisy measurement gives a slightly different optimum than the logarithm
//! would. The Jacobians are closed form: with `Ad` the adjoint, a right step
//! of `S_j` moves the residual by `blockdiag(s_D R_D, J_r^-1(phi_D), 1)` and
//! a right step of `S_i` by the negative of that times `Ad(S_j^-1 S_i)`.
//!
//! The solver is Levenberg-Marquardt on the block-sparse normal equations
//! (7x7 blocks, minimum-degree ordering), so a chain of `n` keyframes with a
//! few loops factors in near-linear time. Robust losses enter as IRLS
//! weights. Nodes and components can be held fixed; with nothing fixed and
//! no prior, the first node is held entirely (the gauge). The caller owns
//! the graph; the solver's scratch lives in it and a solve of an unchanged
//! structure allocates nothing.

use crate::constraints::{Sim3Constraint, Sim3Prior};
use crate::linalg::block::{BlockCholesky, Ordering, Slot};
use crate::linalg::small::sqrt_information;
use crate::solver::Termination;
use eidos_calibration::{
    Matrix7, RobustLoss, Sim3Transform, Vector3, Vector7, sim3_adjoint, sim3_compose, sim3_inverse,
    sim3_retract, so3_log, so3_right_jacobian_inverse,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A node of a [`Sim3PoseGraph`], in the order nodes were added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sim3NodeId(pub usize);

/// Why a similarity factor or node was not accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sim3Error {
    UnknownNode(Sim3NodeId),
    /// A relative constraint between a node and itself.
    SameNode(Sim3NodeId),
    /// The information matrix is not symmetric positive definite.
    InvalidInformation,
    /// A measurement or prior with a scale that is not positive and finite.
    InvalidScale,
    /// A chain of keyframe steps that does not have one step per pair.
    ChainLength {
        expected: usize,
        found: usize,
    },
}

impl core::fmt::Display for Sim3Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownNode(id) => write!(f, "unknown node {}", id.0),
            Self::SameNode(id) => write!(f, "relative similarity from node {} to itself", id.0),
            Self::InvalidInformation => f.write_str("information matrix is not positive definite"),
            Self::InvalidScale => f.write_str("similarity scale is not positive and finite"),
            Self::ChainLength { expected, found } => {
                write!(f, "chain has {found} steps, expected {expected}")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Sim3Error {}

/// Settings for [`Sim3PoseGraph::optimize`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sim3Config {
    /// Upper bound on steps tried (accepted or not).
    pub max_iterations: u32,
    /// Stop when an accepted step lowers the cost by less than this fraction.
    pub function_tolerance: f64,
    /// Stop when no gradient component exceeds this.
    pub gradient_tolerance: f64,
    /// Stop when the largest step component is below this, relative to the
    /// largest state component.
    pub parameter_tolerance: f64,
    /// Levenberg-Marquardt's first damping.
    pub initial_lambda: f64,
}

impl Default for Sim3Config {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            function_tolerance: 1e-10,
            gradient_tolerance: 1e-10,
            parameter_tolerance: 1e-10,
            initial_lambda: 1e-4,
        }
    }
}

/// What a [`Sim3PoseGraph::optimize`] call did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sim3Report {
    pub termination: Termination,
    /// Steps tried, accepted or not.
    pub iterations: u32,
    pub accepted_steps: u32,
    pub initial_cost: f64,
    pub final_cost: f64,
    /// Free scalar unknowns (7 per node, fewer where components are fixed).
    pub unknowns: usize,
    /// Blocks stored in the factor, fill-in included.
    pub factor_blocks: usize,
    /// Whether this solve reused the previous solve's analysis.
    pub reused_analysis: bool,
}

impl Sim3Report {
    pub fn converged(&self) -> bool {
        self.termination.is_converged()
    }
}

/// Node flags: the whole similarity is fixed, or only its scale.
const FIX_POSE: u8 = 1;
const FIX_SCALE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Relative {
        from: usize,
        to: usize,
        measurement: Sim3Transform,
    },
    Prior {
        node: usize,
        prior: Sim3Transform,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Factor {
    kind: Kind,
    loss: RobustLoss,
    /// Upper-triangular square root of the information.
    sqrt_information: Matrix7,
}

/// Keyframe similarities with relative and prior constraints (see the module
/// docs). The caller owns it; nothing runs in the background.
#[derive(Clone, Debug, Default)]
pub struct Sim3PoseGraph {
    poses: Vec<Sim3Transform>,
    fixed: Vec<u8>,
    factors: Vec<Factor>,
    mixtures: Vec<Mixture>,
    scratch: Scratch,
}

/// A relative constraint that may be wrong: its own Gaussian (the real
/// component) mixed with a broad null one, of the same mean and a much
/// smaller information. See [`Sim3PoseGraph::optimize_max_mixture`].
#[derive(Clone, Debug, PartialEq)]
struct Mixture {
    factor: usize,
    /// Upper-triangular square roots of the two components' information.
    real: Matrix7,
    null: Matrix7,
    /// Log prior of each component (real, null).
    log_prior: [f64; 2],
    /// Whether the real component is the one in the graph now.
    real_in_graph: bool,
}

/// What [`Sim3PoseGraph::optimize_max_mixture`] decided about one mixture
/// constraint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixtureChoice {
    /// The constraint's real component won the last selection.
    pub accepted: bool,
    /// Posterior probability of the real component, from the two
    /// component likelihoods at the final values.
    pub probability: f64,
}

/// Solver buffers, kept between calls.
#[derive(Clone, Debug, Default)]
struct Scratch {
    active: Vec<u8>,
    dims: Vec<usize>,
    analysis: BlockCholesky,
    analysis_key: Option<u64>,
    rhs: Vec<f64>,
    step: Vec<f64>,
    damping: Vec<f64>,
    trial: Vec<Sim3Transform>,
}

impl Sim3PoseGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Empties the graph, keeping its allocations.
    pub fn clear(&mut self) {
        self.poses.clear();
        self.fixed.clear();
        self.factors.clear();
        self.mixtures.clear();
        self.scratch.analysis_key = None;
    }

    /// Adds a node with its initial similarity.
    pub fn add_node(&mut self, initial: Sim3Transform) -> Sim3NodeId {
        self.poses.push(initial);
        self.fixed.push(0);
        Sim3NodeId(self.poses.len() - 1)
    }

    pub fn len(&self) -> usize {
        self.poses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.poses.is_empty()
    }

    pub fn node(&self, id: Sim3NodeId) -> Option<Sim3Transform> {
        self.poses.get(id.0).copied()
    }

    pub fn nodes(&self) -> &[Sim3Transform] {
        &self.poses
    }

    /// Replaces a node's similarity (its starting value for the next solve).
    pub fn set_node(&mut self, id: Sim3NodeId, value: Sim3Transform) -> Result<(), Sim3Error> {
        *self.poses.get_mut(id.0).ok_or(Sim3Error::UnknownNode(id))? = value;
        Ok(())
    }

    /// Holds a node's whole similarity at its current value, or frees it.
    pub fn set_fixed(&mut self, id: Sim3NodeId, fixed: bool) -> Result<(), Sim3Error> {
        self.set_flag(id, FIX_POSE, fixed)
    }

    /// Holds a node's scale at its current value (its rotation and
    /// translation stay free), or frees it. A scale fixed to 1 at an anchor
    /// is what keeps a loop's scale in the map's own units.
    pub fn set_scale_fixed(&mut self, id: Sim3NodeId, fixed: bool) -> Result<(), Sim3Error> {
        self.set_flag(id, FIX_SCALE, fixed)
    }

    fn set_flag(&mut self, id: Sim3NodeId, flag: u8, on: bool) -> Result<(), Sim3Error> {
        let slot = self.fixed.get_mut(id.0).ok_or(Sim3Error::UnknownNode(id))?;
        if on {
            *slot |= flag;
        } else {
            *slot &= !flag;
        }
        Ok(())
    }

    /// Adds the relative similarity `from -> to` with its information.
    pub fn add_constraint(
        &mut self,
        from: Sim3NodeId,
        to: Sim3NodeId,
        constraint: Sim3Constraint,
        loss: RobustLoss,
    ) -> Result<(), Sim3Error> {
        self.check_node(from)?;
        self.check_node(to)?;
        if from == to {
            return Err(Sim3Error::SameNode(from));
        }
        check_scale(constraint.measurement.scale)?;
        let w = sqrt_information(constraint.information).ok_or(Sim3Error::InvalidInformation)?;
        self.factors.push(Factor {
            kind: Kind::Relative {
                from: from.0,
                to: to.0,
                measurement: constraint.measurement,
            },
            loss,
            sqrt_information: w,
        });
        Ok(())
    }

    /// Adds a prior on a node's similarity in the reference frame.
    pub fn add_prior(
        &mut self,
        node: Sim3NodeId,
        prior: Sim3Prior,
        loss: RobustLoss,
    ) -> Result<(), Sim3Error> {
        self.check_node(node)?;
        check_scale(prior.pose.scale)?;
        let w = sqrt_information(prior.information).ok_or(Sim3Error::InvalidInformation)?;
        self.factors.push(Factor {
            kind: Kind::Prior {
                node: node.0,
                prior: prior.pose,
            },
            loss,
            sqrt_information: w,
        });
        Ok(())
    }

    /// Adds a relative constraint that may be wrong (a loop closure). It is a
    /// mixture of `constraint` (the real component, weight `prior_real`) and
    /// a null component: the same mean with the information scaled by
    /// `null_scale` (broad, say `1e-4`), weight `1 - prior_real`. Returns the
    /// mixture's index for [`Sim3PoseGraph::optimize_max_mixture`].
    pub fn add_mixture_constraint(
        &mut self,
        from: Sim3NodeId,
        to: Sim3NodeId,
        constraint: Sim3Constraint,
        loss: RobustLoss,
        null_scale: f64,
        prior_real: f64,
    ) -> Result<usize, Sim3Error> {
        let factor = self.factors.len();
        self.add_constraint(from, to, constraint, loss)?;
        let real = self.factors[factor].sqrt_information;
        let mut null = real;
        let scale = null_scale.max(f64::MIN_POSITIVE).sqrt();
        for row in null.iter_mut() {
            for v in row.iter_mut() {
                *v *= scale;
            }
        }
        let prior_real = prior_real.clamp(1e-6, 1.0 - 1e-6);
        self.mixtures.push(Mixture {
            factor,
            real,
            null,
            log_prior: [prior_real.ln(), (1.0 - prior_real).ln()],
            real_in_graph: true,
        });
        Ok(self.mixtures.len() - 1)
    }

    /// Optimises with the mixture constraints in the max-mixture manner
    /// (Olson and Agarwal): first with every mixture real, then each round
    /// every mixture takes the component that explains its residual at the
    /// current values better, the graph is re-weighted to that choice, and the
    /// nodes are optimised again. Stops when no choice changes or after
    /// `max_rounds` optimisations. A wrong loop
    /// lands in its null component and stops pulling the chain; a right one
    /// is kept. Returns one choice per mixture, in the order added.
    pub fn optimize_max_mixture(
        &mut self,
        config: &Sim3Config,
        max_rounds: u32,
    ) -> Vec<MixtureChoice> {
        // Every mixture starts real: a loop that is right but far from where
        // the chain has drifted must not start in its null component, which
        // the uncorrected chain would then never leave.
        self.optimize(config);
        let mut rounds = 1;
        while rounds < max_rounds {
            let changed = self.select_mixture_components();
            if !changed {
                break;
            }
            self.optimize(config);
            rounds += 1;
        }
        // The final values decide the reported choices.
        self.select_mixture_components();
        self.mixtures
            .iter()
            .map(|m| {
                let [real, null] = self.mixture_log_likelihoods(m);
                MixtureChoice {
                    accepted: m.real_in_graph,
                    probability: 1.0 / (1.0 + (null - real).exp()),
                }
            })
            .collect()
    }

    /// The log-likelihood of each component of `m` at the current values:
    /// `-|W r|^2 / 2 + sum ln W_ii + ln prior`, real first.
    fn mixture_log_likelihoods(&self, m: &Mixture) -> [f64; 2] {
        let Factor {
            kind:
                Kind::Relative {
                    from,
                    to,
                    measurement,
                },
            ..
        } = self.factors[m.factor]
        else {
            return [f64::NEG_INFINITY; 2];
        };
        let (residual, _) = relative_terms(self.poses[from], self.poses[to], measurement, false);
        let score = |w: &Matrix7, log_prior: f64| {
            let r = mat7_vec(w, &residual);
            let chi: f64 = r.iter().map(|x| x * x).sum();
            let log_det: f64 = (0..7).map(|i| w[i][i].max(f64::MIN_POSITIVE).ln()).sum();
            -0.5 * chi + log_det + log_prior
        };
        [
            score(&m.real, m.log_prior[0]),
            score(&m.null, m.log_prior[1]),
        ]
    }

    /// Picks each mixture's component at the current values and sets its
    /// factor to it. Returns whether any choice changed.
    fn select_mixture_components(&mut self) -> bool {
        let mut changed = false;
        for k in 0..self.mixtures.len() {
            let [real, null] = self.mixture_log_likelihoods(&self.mixtures[k]);
            let want_real = real >= null;
            let m = &mut self.mixtures[k];
            if want_real != m.real_in_graph {
                changed = true;
                m.real_in_graph = want_real;
                self.factors[m.factor].sqrt_information = if want_real { m.real } else { m.null };
            }
        }
        changed
    }

    /// The total cost `1/2 sum rho(|W r|^2)` at the current values.
    pub fn cost(&self) -> f64 {
        accumulate(&self.factors, &self.poses, None)
    }

    /// Optimises the nodes. With nothing fixed and no prior, the first node
    /// is held for this solve (the gauge).
    pub fn optimize(&mut self, config: &Sim3Config) -> Sim3Report {
        let n = self.poses.len();
        let anchored = self.fixed.iter().any(|&f| f != 0)
            || self
                .factors
                .iter()
                .any(|f| matches!(f.kind, Kind::Prior { .. }));
        let scratch = &mut self.scratch;
        scratch.active.clear();
        scratch.active.extend_from_slice(&self.fixed);
        if !anchored && n > 0 {
            scratch.active[0] = FIX_POSE | FIX_SCALE;
        }
        let unknowns: usize = scratch.active.iter().map(|&f| free_components(f)).sum();
        let mut report = Sim3Report {
            termination: Termination::NoVariables,
            iterations: 0,
            accepted_steps: 0,
            initial_cost: 0.0,
            final_cost: 0.0,
            unknowns,
            factor_blocks: 0,
            reused_analysis: false,
        };
        if unknowns == 0 {
            return report;
        }

        let key = structure_key(n, &scratch.active, &self.factors);
        report.reused_analysis = scratch.analysis_key == Some(key);
        if !report.reused_analysis {
            scratch.dims.clear();
            scratch.dims.resize(n, 7);
            let edges: Vec<(usize, usize)> = self
                .factors
                .iter()
                .filter_map(|f| match f.kind {
                    Kind::Relative { from, to, .. } => Some((from, to)),
                    Kind::Prior { .. } => None,
                })
                .collect();
            scratch
                .analysis
                .analyze(&scratch.dims, &edges, Ordering::MinimumDegree, false);
            scratch.analysis_key = Some(key);
        }
        report.factor_blocks = scratch.analysis.stored_blocks();
        scratch.rhs.clear();
        scratch.rhs.resize(7 * n, 0.0);
        scratch.step.clear();
        scratch.step.resize(7 * n, 0.0);
        scratch.damping.clear();
        scratch.damping.resize(7 * n, 0.0);
        scratch.trial.clear();
        scratch.trial.extend_from_slice(&self.poses);

        let mut cost = linearize(
            &self.factors,
            &self.poses,
            &scratch.active,
            &mut scratch.analysis,
            &mut scratch.rhs,
        );
        report.initial_cost = cost;
        report.final_cost = cost;
        if !cost.is_finite() {
            report.termination = Termination::NonFiniteCost;
            return report;
        }
        scratch.analysis.save();

        let mut lambda = config.initial_lambda;
        let mut nu = 2.0;
        let mut termination = Termination::MaxIterations;
        while report.iterations < config.max_iterations {
            let max_gradient = scratch.rhs.iter().fold(0.0f64, |m, g| m.max(g.abs()));
            if max_gradient <= config.gradient_tolerance {
                termination = Termination::GradientTolerance;
                break;
            }
            report.iterations += 1;

            // (H + lambda D) dx = -g with D the clamped diagonal of H.
            scratch.analysis.restore();
            for v in 0..n {
                for k in 0..7 {
                    if component_fixed(scratch.active[v], k) {
                        continue;
                    }
                    let d = scratch.analysis.diagonal(v, k).clamp(1e-6, 1e32);
                    scratch.damping[7 * v + k] = d;
                    scratch.analysis.add_diagonal(v, k, lambda * d);
                }
            }
            if !scratch.analysis.factor() {
                lambda *= nu;
                nu *= 2.0;
                if lambda > 1e32 {
                    termination = Termination::NoProgress;
                    break;
                }
                continue;
            }
            scratch.analysis.solve(&scratch.rhs, &mut scratch.step);
            let mut gd = 0.0;
            let mut dd = 0.0;
            let mut step_inf = 0.0f64;
            for i in 0..7 * n {
                gd += scratch.rhs[i] * scratch.step[i];
                dd += scratch.damping[i] * scratch.step[i] * scratch.step[i];
                step_inf = step_inf.max(scratch.step[i].abs());
            }
            let predicted = 0.5 * (gd + lambda * dd);

            for v in 0..n {
                let delta = [
                    scratch.step[7 * v],
                    scratch.step[7 * v + 1],
                    scratch.step[7 * v + 2],
                    scratch.step[7 * v + 3],
                    scratch.step[7 * v + 4],
                    scratch.step[7 * v + 5],
                    scratch.step[7 * v + 6],
                ];
                scratch.trial[v] = sim3_retract(self.poses[v], delta);
            }
            let trial_cost = accumulate(&self.factors, &scratch.trial, None);
            let decrease = cost - trial_cost;
            let ratio = if predicted > 0.0 {
                decrease / predicted
            } else {
                0.0
            };
            let accepted = trial_cost.is_finite() && decrease > 0.0 && ratio > 0.0;
            if !accepted {
                let state_inf = self.poses.iter().fold(0.0f64, |m, p| {
                    m.max(p.translation.x.abs()).max(p.scale.abs())
                });
                let tiny = config.function_tolerance.max(1e-12) * cost;
                if trial_cost.is_finite() && decrease.abs() <= tiny && predicted.abs() <= tiny {
                    termination = Termination::FunctionTolerance;
                    break;
                }
                if step_inf <= config.parameter_tolerance * (1.0 + state_inf) {
                    termination = Termination::ParameterTolerance;
                    break;
                }
                lambda *= nu;
                nu *= 2.0;
                if lambda > 1e32 {
                    termination = Termination::NoProgress;
                    break;
                }
                continue;
            }

            core::mem::swap(&mut self.poses, &mut scratch.trial);
            report.accepted_steps += 1;
            let previous = cost;
            cost = trial_cost;
            let t = 2.0 * ratio - 1.0;
            lambda *= (1.0 - t * t * t).max(1.0 / 3.0);
            lambda = lambda.max(1e-15);
            nu = 2.0;
            if decrease <= config.function_tolerance * previous {
                termination = Termination::FunctionTolerance;
                break;
            }
            cost = linearize(
                &self.factors,
                &self.poses,
                &scratch.active,
                &mut scratch.analysis,
                &mut scratch.rhs,
            );
            scratch.analysis.save();
        }
        report.termination = termination;
        report.final_cost = cost;
        report
    }

    fn check_node(&self, id: Sim3NodeId) -> Result<(), Sim3Error> {
        if id.0 < self.poses.len() {
            Ok(())
        } else {
            Err(Sim3Error::UnknownNode(id))
        }
    }
}

fn check_scale(scale: f64) -> Result<(), Sim3Error> {
    if scale.is_finite() && scale > 0.0 {
        Ok(())
    } else {
        Err(Sim3Error::InvalidScale)
    }
}

fn component_fixed(flags: u8, k: usize) -> bool {
    flags & FIX_POSE != 0 || (k == 6 && flags & FIX_SCALE != 0)
}

fn free_components(flags: u8) -> usize {
    (0..7).filter(|&k| !component_fixed(flags, k)).count()
}

/// A hash of what the analysis depends on: node count, flags, and each
/// relative factor's endpoints.
fn structure_key(n: usize, active: &[u8], factors: &[Factor]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut write = |value: u64| {
        for byte in value.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    };
    write(n as u64);
    for &flags in active {
        write(u64::from(flags));
    }
    write(u64::MAX);
    for factor in factors {
        if let Kind::Relative { from, to, .. } = factor.kind {
            write(from as u64);
            write(to as u64);
        }
    }
    hash
}

/// The cost at `poses`; with a system, also the normal equations at `poses`
/// (`analysis` and `rhs` overwritten: `rhs` holds `-g`).
fn linearize(
    factors: &[Factor],
    poses: &[Sim3Transform],
    active: &[u8],
    analysis: &mut BlockCholesky,
    rhs: &mut [f64],
) -> f64 {
    analysis.zero();
    rhs.fill(0.0);
    let cost = accumulate(factors, poses, Some((analysis, rhs, active)));
    // Fixed components keep an identity row and column.
    for (v, &flags) in active.iter().enumerate() {
        for k in 0..7 {
            if component_fixed(flags, k) {
                analysis.add_diagonal(v, k, 1.0);
            }
        }
    }
    analysis.save();
    cost
}

/// The sum of the robust costs at `poses`. With a system, it adds each
/// factor's contribution to `analysis` and `-g` to `rhs`.
fn accumulate(
    factors: &[Factor],
    poses: &[Sim3Transform],
    mut system: Option<(&mut BlockCholesky, &mut [f64], &[u8])>,
) -> f64 {
    let mut cost = 0.0;
    for factor in factors {
        let jacobians = system.is_some();
        let (residual, ji, jj, from, to) = match factor.kind {
            Kind::Relative {
                from,
                to,
                measurement,
            } => {
                let (residual, jac) =
                    relative_terms(poses[from], poses[to], measurement, jacobians);
                let (ji, jj) = jac.map_or((None, None), |(a, b)| (Some(a), Some(b)));
                (residual, ji, jj, from, to)
            }
            Kind::Prior { node, prior } => {
                let (residual, jac) = prior_terms(poses[node], prior, jacobians);
                (residual, jac, None, node, node)
            }
        };
        let w = &factor.sqrt_information;
        let r = mat7_vec(w, &residual);
        let s: f64 = r.iter().map(|x| x * x).sum();
        let rho = factor.loss.evaluate(s);
        cost += 0.5 * rho[0];
        let Some((analysis, rhs, active)) = system.as_mut() else {
            continue;
        };
        let weight = rho[1];
        let Some(ji) = ji else { continue };
        // Whitened Jacobians, with the fixed components' columns removed.
        let mut wi = mat7_mul(w, &ji);
        zero_fixed_columns(&mut wi, active[from]);
        let di = analysis.diag_slot(from).offset;
        add_atb(analysis.values_mut(), di, false, &wi, &wi, weight);
        add_atb_rhs(rhs, from, &wi, &r, weight);
        if let Some(jj) = jj {
            let mut wj = mat7_mul(w, &jj);
            zero_fixed_columns(&mut wj, active[to]);
            let dj = analysis.diag_slot(to).offset;
            add_atb(analysis.values_mut(), dj, false, &wj, &wj, weight);
            add_atb_rhs(rhs, to, &wj, &r, weight);
            let slot: Slot = analysis.slot(from, to);
            add_atb(
                analysis.values_mut(),
                slot.offset,
                slot.transposed,
                &wi,
                &wj,
                weight,
            );
        }
    }
    cost
}

/// The residual of `measurement` between `from` and `to`, and (when asked)
/// its Jacobians with respect to a right step of `from` and of `to`.
pub(crate) fn relative_terms(
    from: Sim3Transform,
    to: Sim3Transform,
    measurement: Sim3Transform,
    jacobians: bool,
) -> (Vector7, Option<(Matrix7, Matrix7)>) {
    let delta = sim3_compose(
        sim3_inverse(measurement),
        sim3_compose(sim3_inverse(from), to),
    );
    let phi = so3_log(delta.rotation);
    let residual = pseudo_error(delta, phi);
    if !jacobians {
        return (residual, None);
    }
    // Stepping `from` by exp(eta) steps the residual by -Ad_{S_j^-1 S_i} eta
    // (through the right Jacobian of `to`'s step).
    let jt = delta_jacobian(delta, phi);
    let ad = sim3_adjoint(sim3_compose(sim3_inverse(to), from));
    let ji = scale_matrix(&mat7_mul(&jt, &ad), -1.0);
    (residual, Some((ji, jt)))
}

/// The residual of a prior on `pose`, and its Jacobian when asked.
pub(crate) fn prior_terms(
    pose: Sim3Transform,
    prior: Sim3Transform,
    jacobians: bool,
) -> (Vector7, Option<Matrix7>) {
    let delta = sim3_compose(sim3_inverse(prior), pose);
    let phi = so3_log(delta.rotation);
    let residual = pseudo_error(delta, phi);
    (residual, jacobians.then(|| delta_jacobian(delta, phi)))
}

/// `(t, phi, ln s)` of a similarity `D` whose rotation's axis-angle is
/// `phi`: the relative similarity's residual.
fn pseudo_error(d: Sim3Transform, phi: Vector3) -> Vector7 {
    [
        d.translation.x,
        d.translation.y,
        d.translation.z,
        phi[0],
        phi[1],
        phi[2],
        d.scale.ln(),
    ]
}

/// The derivative of [`pseudo_error`] with respect to a right step of `D`,
/// `D exp(eta)`: `blockdiag(s R, J_r^-1(phi), 1)`.
fn delta_jacobian(d: Sim3Transform, phi: Vector3) -> Matrix7 {
    let jr = so3_right_jacobian_inverse(phi);
    let r = d.rotation.m;
    let mut out = [[0.0; 7]; 7];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = d.scale * r[i][j];
            out[i + 3][j + 3] = jr[i][j];
        }
    }
    out[6][6] = 1.0;
    out
}

fn mat7_mul(a: &Matrix7, b: &Matrix7) -> Matrix7 {
    let mut out = [[0.0; 7]; 7];
    for i in 0..7 {
        for k in 0..7 {
            let aik = a[i][k];
            if aik == 0.0 {
                continue;
            }
            for j in 0..7 {
                out[i][j] += aik * b[k][j];
            }
        }
    }
    out
}

fn mat7_vec(m: &Matrix7, v: &Vector7) -> Vector7 {
    let mut out = [0.0; 7];
    for i in 0..7 {
        for j in 0..7 {
            out[i] += m[i][j] * v[j];
        }
    }
    out
}

fn scale_matrix(m: &Matrix7, s: f64) -> Matrix7 {
    let mut out = *m;
    for row in &mut out {
        for x in row {
            *x *= s;
        }
    }
    out
}

fn zero_fixed_columns(m: &mut Matrix7, flags: u8) {
    for k in 0..7 {
        if component_fixed(flags, k) {
            for row in m.iter_mut() {
                row[k] = 0.0;
            }
        }
    }
}

/// `values[block] += weight * a^T b` (7x7 row-major), into the stored block
/// at `offset`, transposed when the slot says the stored block is `b^T a`.
fn add_atb(
    values: &mut [f64],
    offset: usize,
    transposed: bool,
    a: &Matrix7,
    b: &Matrix7,
    weight: f64,
) {
    // Blocks are mostly zero (a Jacobian's columns are its variable's
    // rows), so the zero entries of `a` are skipped.
    let mut acc = [[0.0f64; 7]; 7];
    for r in 0..7 {
        for p in 0..7 {
            let x = a[r][p];
            if x == 0.0 {
                continue;
            }
            for q in 0..7 {
                acc[p][q] += x * b[r][q];
            }
        }
    }
    for p in 0..7 {
        for q in 0..7 {
            let at = if transposed {
                offset + q * 7 + p
            } else {
                offset + p * 7 + q
            };
            values[at] += weight * acc[p][q];
        }
    }
}

/// `rhs[node] -= weight * J^T r` (the right-hand side is `-g`).
fn add_atb_rhs(rhs: &mut [f64], node: usize, j: &Matrix7, r: &Vector7, weight: f64) {
    for p in 0..7 {
        let mut s = 0.0;
        for k in 0..7 {
            s += j[k][p] * r[k];
        }
        rhs[7 * node + p] -= weight * s;
    }
}
