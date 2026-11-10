//! The nonlinear least-squares solver.
//!
//! [`Solver::solve`] minimises `1/2 sum_i rho_i(|W_i r_i(x)|^2)` over the
//! graph's free variables by Gauss-Newton or Levenberg-Marquardt:
//!
//! 1. Linearize every factor; robust losses enter as IRLS weights
//!    `rho'(s)` on `J^T J` and `J^T r`.
//! 2. Solve `(H + lambda D) dx = -g`, `D` the diagonal of `H` clamped to
//!    `[1e-6, 1e32]` (Marquardt's scaling; `lambda = 0` for Gauss-Newton).
//!    With [`SolverConfig::eliminate_landmarks`] the landmarks are first
//!    eliminated: each landmark block is 3x3, so the Schur complement
//!    `S = H_pp - H_pl H_ll^-1 H_lp` over the poses is built landmark by
//!    landmark, factored, and the landmark steps recovered by back
//!    substitution. The pose system (or the whole system) goes through the
//!    block-sparse Cholesky, or the dense one for small systems.
//! 3. Retract: poses as `T exp(dx)`, landmarks by addition. Levenberg-
//!    Marquardt accepts the step when the cost falls and updates `lambda`
//!    from the gain ratio (Nielsen's rule); Gauss-Newton stops when a full
//!    step does not reduce the cost.
//!
//! With [`SolverConfig::relinearize_above`] (eliminated landmarks only), the
//! steps after the first move few variables far, so they keep most
//! reprojections' Jacobians: the Schur terms are kept summed (`sum_l Y_l
//! H_lp`), and a step relinearizes only the reprojections whose Jacobian has
//! moved by that fraction, replacing their terms in `H` and their landmarks'
//! in the sum. The others take their residuals at the trial values from
//! `r + J dx` when that change is small, else from a projection, and the
//! gradient is summed again from every residual. The kept landmarks keep the
//! damping of their last elimination until a rejected step rebuilds the sum.
//!
//! The solver owns only scratch: the analysis (variable layout, ordering,
//! factor pattern) is kept while the graph's structure is unchanged, and
//! every buffer is reused, so repeated solves of a problem of the same
//! shape allocate nothing.

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

use crate::factors::{Linearization, Reprojected, linearize, linearize_reprojection};
use crate::graph::{FactorGraph, FactorKind, Variable};
use crate::linalg::Ordering;
use crate::linalg::block::{BlockCholesky, Slot};
use crate::linalg::kernels::{add_jtj, add_jtj_lower, add_jtr};
use crate::linalg::small::cholesky_lower;
use eidos_calibration::se3_retract;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The iteration that turns each linearization into a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Method {
    /// Full Gauss-Newton steps; needs a well-constrained problem.
    GaussNewton,
    /// Damped Gauss-Newton with Marquardt scaling.
    #[default]
    LevenbergMarquardt,
}

/// How the (reduced) normal equations are factored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinearSolver {
    /// Dense for systems of up to 48 unknowns, block-sparse above.
    #[default]
    Auto,
    /// Block-sparse Cholesky in the configured [`Ordering`].
    Sparse,
    /// Dense Cholesky (the block factorization with every block present).
    Dense,
}

/// Settings for [`Solver::solve`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolverConfig {
    pub method: Method,
    pub linear_solver: LinearSolver,
    pub ordering: Ordering,
    /// Eliminate the landmarks by Schur complement before factoring (the
    /// usual choice for bundle adjustment). Results are the same either
    /// way up to rounding; elimination is faster when landmarks outnumber
    /// poses.
    pub eliminate_landmarks: bool,
    /// Upper bound on steps tried (accepted or not).
    pub max_iterations: u32,
    /// Stop when an accepted step lowers the cost by less than this
    /// fraction of it.
    pub function_tolerance: f64,
    /// Stop when no gradient component exceeds this.
    pub gradient_tolerance: f64,
    /// Stop when the step is shorter than this fraction of the state.
    pub parameter_tolerance: f64,
    /// Levenberg-Marquardt's first damping.
    pub initial_lambda: f64,
    /// With eliminated landmarks: a reprojection keeps its Jacobian, and its
    /// terms in `H` and the Schur complement, until the steps since its
    /// linearization have changed the Jacobian by about this fraction (its
    /// point's move in the camera over the point's depth, plus the camera's
    /// rotation, summed over the steps). The cost is evaluated at every
    /// step and the gradient summed again with the kept Jacobians, so the
    /// solve converges to the same minimum up to that fraction. A step that
    /// would linearize more than a quarter of the factors again takes the
    /// whole linearization. `0` linearizes every factor at every step.
    pub relinearize_above: f64,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            method: Method::LevenbergMarquardt,
            linear_solver: LinearSolver::Auto,
            ordering: Ordering::MinimumDegree,
            eliminate_landmarks: true,
            max_iterations: 50,
            function_tolerance: 1e-6,
            gradient_tolerance: 1e-10,
            parameter_tolerance: 1e-8,
            initial_lambda: 1e-4,
            relinearize_above: 0.0,
        }
    }
}

/// Why the solver stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Termination {
    /// The relative cost decrease fell below the function tolerance.
    FunctionTolerance,
    /// The gradient fell below the gradient tolerance.
    GradientTolerance,
    /// The step fell below the parameter tolerance.
    ParameterTolerance,
    /// The iteration limit was reached first.
    MaxIterations,
    /// No step lowered the cost: Gauss-Newton's full step, or Levenberg-
    /// Marquardt's at every damping up to its limit. The values are the
    /// best found, usually a minimum to working precision.
    NoProgress,
    /// Gauss-Newton's normal equations were singular (a free gauge, an
    /// unobserved variable); Levenberg-Marquardt damps instead.
    LinearSolverFailed,
    /// Every variable is fixed (or there are none).
    NoVariables,
    /// The cost at the initial values is not finite.
    NonFiniteCost,
}

impl Termination {
    /// Whether the solve met one of its tolerances.
    pub fn is_converged(self) -> bool {
        matches!(
            self,
            Self::FunctionTolerance
                | Self::GradientTolerance
                | Self::ParameterTolerance
                | Self::NoVariables
        )
    }
}

/// One step tried by the solver.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IterationRecord {
    /// The cost before the step.
    pub cost: f64,
    /// The cost at the step (infinite when it could not be evaluated).
    pub trial_cost: f64,
    pub max_gradient: f64,
    pub step_norm: f64,
    /// The damping used (0 for Gauss-Newton).
    pub lambda: f64,
    /// Actual over predicted cost decrease.
    pub gain_ratio: f64,
    pub accepted: bool,
}

/// What a solve did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolveReport {
    pub termination: Termination,
    /// Steps tried, accepted or not.
    pub iterations: u32,
    pub accepted_steps: u32,
    pub initial_cost: f64,
    pub final_cost: f64,
    /// Free scalar unknowns: 6 per free pose, 3 per free landmark.
    pub unknowns: usize,
    /// Unknowns of the system actually factored (the poses' alone when
    /// landmarks are eliminated).
    pub factored_unknowns: usize,
    /// Blocks stored in the factor, fill-in included.
    pub factor_blocks: usize,
    pub landmarks_eliminated: bool,
    pub dense: bool,
    /// Enabled factors that could not be evaluated at the final values
    /// (landmarks behind their cameras); they contribute nothing.
    pub invalid_factors: usize,
    /// Whether this solve reused the previous solve's analysis.
    pub reused_analysis: bool,
}

impl SolveReport {
    pub fn converged(&self) -> bool {
        self.termination.is_converged()
    }
}

const NONE: usize = usize::MAX;

/// With kept Jacobians: a reprojection whose step changes its residual by
/// less than this (whitened) takes the residual's linear prediction `r + J dx`
/// at the trial instead of being projected there; the prediction's error is
/// second order in the step, far below the cost's rounding at this size.
const PREDICT_BELOW: f64 = 0.025;

/// Most system blocks the Schur complement's slot table is kept for (the
/// table has the square of it entries, 4 bytes each).
const SLOT_TABLE_BLOCKS: usize = 1024;

#[cfg(test)]
std::thread_local! {
    /// Makes this thread's solver find the Schur complement's blocks by
    /// search, without the slot table (the tests compare the two).
    pub(crate) static NO_SLOT_TABLE: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// The top bit of a packed slot: the stored block is transposed.
const SLOT_TRANSPOSED: u32 = 1 << 31;

#[cfg(test)]
std::thread_local! {
    /// The kept-Jacobian steps this thread's solvers took (the tests check
    /// that a solve took them).
    pub(crate) static KEPT_STEPS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Where a factor's blocks go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Dest {
    #[default]
    None,
    /// A block of the factored system (gradient: its scalar offset).
    System(Slot, usize),
    /// An eliminated landmark's 3x3 block and gradient.
    Landmark(usize),
    /// A pose-landmark block `H_pl`.
    Edge(usize),
}

#[derive(Clone, Copy, Debug, Default)]
struct FactorSlots {
    diag: [Dest; 2],
    off: Dest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AnalysisKey {
    signature: u64,
    schur: bool,
    linear_solver: LinearSolver,
    ordering: Ordering,
}

/// Caller-owned solver scratch (see the module docs). One solver serves any
/// number of graphs; it re-analyses when the structure it is given changes.
#[derive(Clone, Debug, Default)]
pub struct Solver {
    key: Option<AnalysisKey>,
    dense: bool,
    schur: bool,
    /// Pose to system block, landmark to system block or eliminated
    /// landmark index; NONE when fixed.
    pose_block: Vec<usize>,
    landmark_block: Vec<usize>,
    system: BlockCholesky,
    dims: Vec<usize>,
    edges: Vec<(usize, usize)>,
    slots: Vec<FactorSlots>,
    // Eliminated landmarks: H_ll, g_l, H_ll^-1 and the pose-landmark
    // blocks (6x3, row-major).
    landmarks: usize,
    lm_h: Vec<[f64; 9]>,
    lm_g: Vec<[f64; 3]>,
    lm_inv: Vec<[f64; 9]>,
    lm_step: Vec<[f64; 3]>,
    lm_edge_ptr: Vec<usize>,
    edge_pose: Vec<usize>,
    edge_h: Vec<[f64; 18]>,
    /// One landmark's `H_pl H_ll^-1` blocks, and those and its `H_pl`
    /// transposed (3x6, row-major) so the Schur products run along
    /// contiguous rows: scratch for the landmark being eliminated, sized
    /// for the landmark with the most poses.
    landmark_y: Vec<[f64; 18]>,
    landmark_yt: Vec<[f64; 18]>,
    landmark_ht: Vec<[f64; 18]>,
    pairs: Vec<(usize, usize)>,
    /// With eliminated landmarks and at most [`SLOT_TABLE_BLOCKS`] system
    /// blocks: `slot(a, b)` of every block pair (`a * n + b`), packed as the
    /// offset with the top bit set when transposed (`u32::MAX` when absent),
    /// so the Schur complement finds its target blocks without searching.
    slot_table: Vec<u32>,
    gradient: Vec<f64>,
    scale: Vec<f64>,
    rhs: Vec<f64>,
    step: Vec<f64>,
    trial_poses: Vec<eidos_calibration::Se3Transform>,
    trial_landmarks: Vec<[f64; 3]>,
    /// Each factor's linearization (with Jacobians) at the accepted values,
    /// and at the trial values of the step being tried, with whether it is
    /// valid (enabled and evaluated).
    lin: Linearizations,
    trial_lin: Linearizations,
    history: Vec<IterationRecord>,
    /// The solve begun and not yet finished or dropped (see `resume`).
    run: Option<Run>,
    /// Each factor's pool (compact reprojection or general) and index in it.
    pool: Vec<(bool, usize)>,
    enabled_factors: usize,
    /// Kept Jacobians (`SolverConfig::relinearize_above`): the eliminated
    /// landmarks' Schur terms summed, negated (`-sum Y H^T` in the system's
    /// layout), whether they are current, and `sum Y g`.
    schur_c: Vec<f64>,
    schur_rhs: Vec<f64>,
    schur_current: bool,
    /// Whether this solve keeps Jacobians, and whether the tables below are
    /// built for the analysed structure.
    keep: bool,
    kept_ready: bool,
    /// The enabled reprojections and the other enabled factors.
    kept_reps: Vec<KeptReprojection>,
    kept_general: Vec<usize>,
    /// Per factor: the robust weight its terms in `H` were taken with.
    kept_weight: Vec<f64>,
    /// Per kept reprojection: its Jacobian's relative change since its
    /// linearization and in this step, and its residual at the trial.
    kept_motion: Vec<f64>,
    step_motion: Vec<f64>,
    /// Per kept reprojection: its point's depth in the camera at its
    /// linearization; per pose block and landmark: the step's translation
    /// and rotation, and displacement.
    kept_depth: Vec<f64>,
    step_translation: Vec<f64>,
    step_rotation: Vec<f64>,
    step_displacement: Vec<f64>,
    /// The kept reprojections the trial evaluates.
    exact: Vec<u32>,
    trial_residuals: Vec<[f64; 2]>,
    /// The factors linearized again after a step, and their eliminated
    /// landmarks (marked).
    refresh: Vec<usize>,
    touched: Vec<usize>,
    touched_mark: Vec<bool>,
}

/// An enabled reprojection as the kept steps walk it: its factor, its
/// compact linearization, its pose's scalar offset in the system and its
/// eliminated landmark (`u32::MAX` when fixed).
#[derive(Clone, Copy, Debug, Default)]
struct KeptReprojection {
    factor: u32,
    index: u32,
    pose: u32,
    landmark: u32,
}

/// A solve in progress: what [`Solver::resume`] carries between calls.
#[derive(Clone, Debug)]
struct Run {
    report: SolveReport,
    lm: bool,
    done: bool,
    lambda: f64,
    nu: f64,
    cost: f64,
    invalid: usize,
    linearized: bool,
    max_gradient: f64,
}

impl Solver {
    pub fn new() -> Self {
        Self::default()
    }

    /// The steps of the last solve.
    pub fn history(&self) -> &[IterationRecord] {
        &self.history
    }

    /// Whether the solve begun has stopped (or none is in progress).
    pub fn finished(&self) -> bool {
        self.run.as_ref().is_none_or(|run| run.done)
    }

    /// Optimises the graph's free variables in place.
    pub fn solve(&mut self, graph: &mut FactorGraph, config: &SolverConfig) -> SolveReport {
        self.begin(graph, config);
        self.resume(graph, config, config.max_iterations)
    }

    /// Starts a solve that [`Self::resume`] continues, replacing any solve in
    /// progress. Until it finishes the graph must keep its structure, and
    /// the config its method, damping and tolerances.
    pub fn begin(&mut self, graph: &FactorGraph, config: &SolverConfig) {
        self.history.clear();
        let reused = self.prepare(graph, config);
        let unknowns = self.system.scalar_dim() + 3 * self.landmarks;
        let (initial_cost, initial_invalid) = linearize_into(
            &graph.factors,
            &graph.poses,
            &graph.landmarks,
            &graph.cameras,
            true,
            &mut self.lin,
        );
        self.schur_current = false;
        self.keep = config.relinearize_above > 0.0 && self.schur;
        if self.keep && !self.kept_ready {
            self.prepare_kept(graph);
        }
        if self.keep {
            // Kept steps evaluate into the trial pools by index.
            let (lin, trial) = (&self.lin, &mut self.trial_lin);
            trial
                .reprojections
                .resize(lin.reprojections.len(), Reprojected::default());
            trial
                .general
                .resize(lin.general.len(), Linearization::new(0));
            trial.valid.resize(lin.valid.len(), false);
        }
        let lm = config.method == Method::LevenbergMarquardt;
        let mut run = Run {
            report: SolveReport {
                termination: Termination::MaxIterations,
                iterations: 0,
                accepted_steps: 0,
                initial_cost,
                final_cost: initial_cost,
                unknowns,
                factored_unknowns: self.system.scalar_dim(),
                factor_blocks: self.system.stored_blocks(),
                landmarks_eliminated: self.schur,
                dense: self.dense,
                invalid_factors: initial_invalid,
                reused_analysis: reused,
            },
            lm,
            done: false,
            lambda: if lm { config.initial_lambda } else { 0.0 },
            nu: 2.0,
            cost: initial_cost,
            invalid: initial_invalid,
            linearized: false,
            max_gradient: 0.0,
        };
        if !initial_cost.is_finite() {
            run.report.termination = Termination::NonFiniteCost;
            run.done = true;
        } else if unknowns == 0 {
            run.report.termination = Termination::NoVariables;
            run.done = true;
        }
        self.run = Some(run);
    }

    /// Runs at most `steps` more iterations of the solve begun by
    /// [`Self::begin`] (begins one when none is in progress) and returns its
    /// report so far. The iterations are the ones [`Self::solve`] runs, so
    /// slicing a solve does not change its result: the damping,
    /// linearization and buffers carry over between calls. The solve is
    /// finished when [`Self::finished`] holds; until then the termination is
    /// [`Termination::MaxIterations`].
    pub fn resume(
        &mut self,
        graph: &mut FactorGraph,
        config: &SolverConfig,
        steps: u32,
    ) -> SolveReport {
        if self.run.is_none() {
            self.begin(graph, config);
        }
        let Some(mut run) = self.run.take() else {
            unreachable!("begin stores a run");
        };
        if run.done {
            let report = run.report;
            self.run = Some(run);
            return report;
        }
        let limit = run
            .report
            .iterations
            .saturating_add(steps)
            .min(config.max_iterations);
        let lm = run.lm;
        let mut lambda = run.lambda;
        let mut nu = run.nu;
        let mut cost = run.cost;
        let mut invalid = run.invalid;
        let mut linearized = run.linearized;
        let mut max_gradient = run.max_gradient;
        let report = &mut run.report;
        let keep = config.relinearize_above > 0.0 && self.schur;
        while report.iterations < limit {
            if !linearized {
                self.linearize_all(graph);
                linearized = true;
                max_gradient = self.max_gradient();
                if max_gradient <= config.gradient_tolerance {
                    report.termination = Termination::GradientTolerance;
                    break;
                }
            }
            report.iterations += 1;
            let mut record = IterationRecord {
                cost,
                trial_cost: f64::INFINITY,
                max_gradient,
                lambda,
                ..IterationRecord::default()
            };
            let solved = if keep {
                self.solve_step_kept(lambda)
            } else {
                self.solve_step(lambda)
            };
            if !solved {
                // The sums are redone at the next damping.
                self.schur_current = false;
                self.history.push(record);
                if !lm {
                    report.termination = Termination::LinearSolverFailed;
                    break;
                }
                lambda *= nu;
                nu *= 2.0;
                if lambda > 1e32 {
                    report.termination = Termination::NoProgress;
                    break;
                }
                continue;
            }
            // A step that moves few factors by `relinearize_above` keeps the
            // others' Jacobians.
            let mut predicted_cost = 0.0;
            let partial = keep && {
                let (refresh, cost) = self.kept_motions(graph, config.relinearize_above);
                predicted_cost = cost;
                refresh * 4 <= self.enabled_factors
            };
            let predicted = self.predicted_decrease(lambda);
            let (step_norm, state_norm) = self.retract(graph);
            record.step_norm = step_norm;
            // The solve's last step needs only the cost at the trial: no
            // linearization follows it.
            let (trial_cost, trial_invalid) = if partial {
                self.kept_trial(graph, predicted_cost)
            } else {
                linearize_into(
                    &graph.factors,
                    &self.trial_poses,
                    &self.trial_landmarks,
                    &graph.cameras,
                    report.iterations < config.max_iterations,
                    &mut self.trial_lin,
                )
            };
            record.trial_cost = trial_cost;
            let decrease = cost - trial_cost;
            let ratio = if predicted > 0.0 {
                decrease / predicted
            } else {
                0.0
            };
            record.gain_ratio = ratio;
            let accepted = trial_cost.is_finite()
                && trial_invalid <= invalid
                && decrease > 0.0
                && (!lm || ratio > 0.0);
            record.accepted = accepted;
            self.history.push(record);
            if !accepted {
                // At a minimum the step changes the cost only by rounding
                // (the floor: a few ulps per summed factor).
                let tiny = config.function_tolerance.max(1e-12) * cost;
                if trial_cost.is_finite() && trial_invalid <= invalid {
                    if decrease.abs() <= tiny && predicted <= tiny {
                        report.termination = Termination::FunctionTolerance;
                        break;
                    }
                    if step_norm
                        <= config.parameter_tolerance * (state_norm + config.parameter_tolerance)
                    {
                        report.termination = Termination::ParameterTolerance;
                        break;
                    }
                }
                if !lm {
                    report.termination = Termination::NoProgress;
                    break;
                }
                lambda *= nu;
                nu *= 2.0;
                self.schur_current = false;
                if lambda > 1e32 {
                    report.termination = Termination::NoProgress;
                    break;
                }
                continue;
            }
            core::mem::swap(&mut graph.poses, &mut self.trial_poses);
            core::mem::swap(&mut graph.landmarks, &mut self.trial_landmarks);
            if !partial {
                core::mem::swap(&mut self.lin, &mut self.trial_lin);
            }
            report.accepted_steps += 1;
            let previous = cost;
            cost = trial_cost;
            invalid = trial_invalid;
            linearized = false;
            if lm {
                let t = 2.0 * ratio - 1.0;
                lambda *= (1.0 - t * t * t).max(1.0 / 3.0);
                lambda = lambda.max(1e-15);
                nu = 2.0;
            }
            if partial {
                self.apply_kept(graph, lambda, config.relinearize_above);
                linearized = true;
                max_gradient = self.max_gradient();
            }
            if decrease <= config.function_tolerance * previous {
                report.termination = Termination::FunctionTolerance;
                break;
            }
            if step_norm <= config.parameter_tolerance * (state_norm + config.parameter_tolerance) {
                report.termination = Termination::ParameterTolerance;
                break;
            }
            if partial && max_gradient <= config.gradient_tolerance {
                report.termination = Termination::GradientTolerance;
                break;
            }
        }
        run.lambda = lambda;
        run.nu = nu;
        run.cost = cost;
        run.invalid = invalid;
        run.linearized = linearized;
        run.max_gradient = max_gradient;
        report.final_cost = cost;
        report.invalid_factors = invalid;
        run.done = run.report.termination != Termination::MaxIterations
            || run.report.iterations >= config.max_iterations;
        let report = run.report;
        self.run = Some(run);
        report
    }

    /// Lays out the problem unless the graph's structure is the one already
    /// analysed; returns whether the analysis was reused.
    fn prepare(&mut self, graph: &FactorGraph, config: &SolverConfig) -> bool {
        let free_landmarks = graph.landmark_fixed.iter().any(|fixed| !fixed);
        let key = AnalysisKey {
            signature: graph.structure_signature(),
            schur: config.eliminate_landmarks && free_landmarks,
            linear_solver: config.linear_solver,
            ordering: config.ordering,
        };
        if self.key == Some(key) {
            return true;
        }
        self.key = Some(key);
        self.schur = key.schur;

        self.dims.clear();
        self.pose_block.clear();
        for &fixed in &graph.pose_fixed {
            if fixed {
                self.pose_block.push(NONE);
            } else {
                self.pose_block.push(self.dims.len());
                self.dims.push(6);
            }
        }
        self.landmark_block.clear();
        self.landmarks = 0;
        for &fixed in &graph.landmark_fixed {
            if fixed {
                self.landmark_block.push(NONE);
            } else if self.schur {
                self.landmark_block.push(self.landmarks);
                self.landmarks += 1;
            } else {
                self.landmark_block.push(self.dims.len());
                self.dims.push(3);
            }
        }

        // Pose-landmark edges of the eliminated landmarks.
        self.pairs.clear();
        if self.schur {
            for factor in graph.factors.iter().filter(|f| f.enabled) {
                if let FactorKind::Reprojection { pose, landmark, .. } = factor.kind {
                    let (p, l) = (self.pose_block[pose], self.landmark_block[landmark]);
                    if p != NONE && l != NONE {
                        self.pairs.push((l, p));
                    }
                }
            }
            self.pairs.sort_unstable();
            self.pairs.dedup();
        }
        self.lm_edge_ptr.clear();
        self.edge_pose.clear();
        let mut cursor = 0;
        for l in 0..self.landmarks {
            self.lm_edge_ptr.push(self.edge_pose.len());
            while cursor < self.pairs.len() && self.pairs[cursor].0 == l {
                self.edge_pose.push(self.pairs[cursor].1);
                cursor += 1;
            }
        }
        self.lm_edge_ptr.push(self.edge_pose.len());

        self.edges.clear();
        for factor in graph.factors.iter().filter(|f| f.enabled) {
            let [a, b] = factor.variables();
            if let (Some(a), Some(b)) = (a, b) {
                let (a, b) = (self.block_of(a), self.block_of(b));
                if a != NONE && b != NONE {
                    self.edges.push((a, b));
                }
            }
        }
        for l in 0..self.landmarks {
            let poses = &self.edge_pose[self.lm_edge_ptr[l]..self.lm_edge_ptr[l + 1]];
            for (i, &a) in poses.iter().enumerate() {
                for &b in &poses[i + 1..] {
                    self.edges.push((a, b));
                }
            }
        }
        let scalar: usize = self.dims.iter().sum();
        self.dense = match config.linear_solver {
            LinearSolver::Dense => true,
            LinearSolver::Sparse => false,
            LinearSolver::Auto => scalar <= 48,
        };
        self.system
            .analyze(&self.dims, &self.edges, config.ordering, self.dense);
        self.slot_table.clear();
        let blocks = self.dims.len();
        #[cfg(test)]
        let table = !NO_SLOT_TABLE.with(|off| off.get());
        #[cfg(not(test))]
        let table = true;
        if table
            && self.schur
            && blocks <= SLOT_TABLE_BLOCKS
            && self.system.values_mut().len() < SLOT_TRANSPOSED as usize
        {
            self.slot_table.resize(blocks * blocks, u32::MAX);
            let table = &mut self.slot_table;
            self.system.for_each_slot(|a, b, slot| {
                table[a * blocks + b] =
                    slot.offset as u32 | if slot.transposed { SLOT_TRANSPOSED } else { 0 };
            });
        }

        self.slots.clear();
        for factor in &graph.factors {
            let mut slots = FactorSlots::default();
            if factor.enabled {
                let vars = factor.variables();
                for (v, var) in vars.iter().enumerate() {
                    if let Some(var) = var {
                        slots.diag[v] = self.diag_dest(*var);
                    }
                }
                if let [Some(a), Some(b)] = vars {
                    slots.off = self.off_dest(a, b);
                }
            }
            self.slots.push(slots);
        }

        let n = self.system.scalar_dim();
        self.gradient.clear();
        self.gradient.resize(n, 0.0);
        self.scale.clear();
        self.scale.resize(n, 0.0);
        self.rhs.clear();
        self.rhs.resize(n, 0.0);
        self.step.clear();
        self.step.resize(n, 0.0);
        let (l, e) = (self.landmarks, self.edge_pose.len());
        self.lm_h.clear();
        self.lm_h.resize(l, [0.0; 9]);
        self.lm_g.clear();
        self.lm_g.resize(l, [0.0; 3]);
        self.lm_inv.clear();
        self.lm_inv.resize(l, [0.0; 9]);
        self.lm_step.clear();
        self.lm_step.resize(l, [0.0; 3]);
        self.edge_h.clear();
        self.edge_h.resize(e, [0.0; 18]);
        let most = (0..l)
            .map(|l| self.lm_edge_ptr[l + 1] - self.lm_edge_ptr[l])
            .max()
            .unwrap_or(0);
        for scratch in [
            &mut self.landmark_y,
            &mut self.landmark_yt,
            &mut self.landmark_ht,
        ] {
            scratch.clear();
            scratch.resize(most, [0.0; 18]);
        }
        self.kept_ready = false;
        false
    }

    /// The kept steps' tables for the analysed structure (see
    /// `SolverConfig::relinearize_above`): the factors' pools, the enabled
    /// reprojections with their blocks, and the per-factor and per-landmark
    /// scratch.
    fn prepare_kept(&mut self, graph: &FactorGraph) {
        self.pool.clear();
        let (mut reprojection, mut general) = (0, 0);
        for factor in &graph.factors {
            if matches!(factor.kind, FactorKind::Reprojection { .. }) {
                self.pool.push((true, reprojection));
                reprojection += 1;
            } else {
                self.pool.push((false, general));
                general += 1;
            }
        }
        self.enabled_factors = graph.factors.iter().filter(|f| f.enabled).count();
        self.schur_c.clear();
        self.schur_c.resize(self.system.values_mut().len(), 0.0);
        self.schur_rhs.clear();
        self.schur_rhs.resize(self.system.scalar_dim(), 0.0);
        self.kept_reps.clear();
        self.kept_general.clear();
        for (f, factor) in graph.factors.iter().enumerate() {
            if !factor.enabled {
                continue;
            }
            let FactorKind::Reprojection { pose, landmark, .. } = factor.kind else {
                self.kept_general.push(f);
                continue;
            };
            let b = self.pose_block[pose];
            self.kept_reps.push(KeptReprojection {
                factor: f as u32,
                index: self.pool[f].1 as u32,
                pose: if b == NONE {
                    u32::MAX
                } else {
                    self.system.offset(b) as u32
                },
                landmark: match self.landmark_block[landmark] {
                    NONE => u32::MAX,
                    l => l as u32,
                },
            });
        }
        self.kept_weight.clear();
        self.kept_weight.resize(graph.factors.len(), 0.0);
        let kept = self.kept_reps.len();
        for buffer in [&mut self.kept_motion, &mut self.step_motion] {
            buffer.clear();
            buffer.resize(kept, 0.0);
        }
        self.trial_residuals.clear();
        self.trial_residuals.resize(kept, [0.0; 2]);
        self.kept_depth.clear();
        self.kept_depth.resize(kept, 1.0);
        let poses = self.system.scalar_dim() / 6;
        self.step_translation.clear();
        self.step_translation.resize(poses + 1, 0.0);
        self.step_rotation.clear();
        self.step_rotation.resize(poses + 1, 0.0);
        self.step_displacement.clear();
        self.step_displacement.resize(self.landmarks, 0.0);
        self.touched_mark.clear();
        self.touched_mark.resize(self.landmarks, false);
        self.kept_ready = true;
    }

    /// The system block of a variable that is not eliminated, else NONE.
    fn block_of(&self, var: Variable) -> usize {
        match var {
            Variable::Pose(p) => self.pose_block[p],
            Variable::Landmark(l) if !self.schur => self.landmark_block[l],
            Variable::Landmark(_) => NONE,
        }
    }

    fn diag_dest(&self, var: Variable) -> Dest {
        match var {
            Variable::Landmark(l) if self.schur => match self.landmark_block[l] {
                NONE => Dest::None,
                index => Dest::Landmark(index),
            },
            _ => match self.block_of(var) {
                NONE => Dest::None,
                b => Dest::System(self.system.diag_slot(b), self.system.offset(b)),
            },
        }
    }

    fn off_dest(&self, a: Variable, b: Variable) -> Dest {
        if self.schur
            && let (Variable::Pose(p), Variable::Landmark(l)) = (a, b)
        {
            let (p, l) = (self.pose_block[p], self.landmark_block[l]);
            if p == NONE || l == NONE {
                return Dest::None;
            }
            let start = self.lm_edge_ptr[l];
            let poses = &self.edge_pose[start..self.lm_edge_ptr[l + 1]];
            let e = poses
                .binary_search(&p)
                .expect("edge of an eliminated landmark");
            return Dest::Edge(start + e);
        }
        let (i, j) = (self.block_of(a), self.block_of(b));
        if i == NONE || j == NONE {
            return Dest::None;
        }
        Dest::System(self.system.slot(i, j), 0)
    }

    /// Builds `H` and `g` at the graph's values.
    fn linearize_all(&mut self, graph: &FactorGraph) {
        self.schur_current = false;
        if self.keep {
            self.kept_weight.fill(0.0);
            self.kept_motion.fill(0.0);
        }
        self.system.zero();
        self.gradient.fill(0.0);
        self.lm_h.fill([0.0; 9]);
        self.lm_g.fill([0.0; 3]);
        self.edge_h.fill([0.0; 18]);
        let lins = core::mem::take(&mut self.lin);
        let (mut reprojection, mut general) = (0, 0);
        for (f, factor) in graph.factors.iter().enumerate() {
            // The pools are walked in factor order, as `linearize_into`
            // fills them.
            let compact = matches!(factor.kind, FactorKind::Reprojection { .. });
            let at = if compact {
                &mut reprojection
            } else {
                &mut general
            };
            let k = *at;
            *at += 1;
            if !lins.valid[f] {
                continue;
            }
            if compact {
                let lin = &lins.reprojections[k];
                let w = factor.loss.evaluate(lin.squared_norm())[1];
                if w > 0.0 {
                    let vars = factor.variables();
                    self.accumulate(f, vars, 2, w, &lin.residual, &lin.pose, &lin.point);
                    if self.keep {
                        self.kept_weight[f] = w;
                    }
                }
            } else {
                let lin = &lins.general[k];
                let w = factor.loss.evaluate(lin.squared_norm())[1];
                if w > 0.0 {
                    let vars = factor.variables();
                    let [ja, jb] = &lin.jacobians;
                    self.accumulate(f, vars, lin.dim, w, &lin.residual, ja, jb);
                    if self.keep {
                        self.kept_weight[f] = w;
                    }
                }
            }
        }
        self.lin = lins;
        if self.keep {
            for i in 0..self.kept_reps.len() {
                self.kept_depth[i] = self.camera_depth(graph, i);
            }
        }
        // Marquardt's scaling from the undamped diagonal.
        for b in 0..self.dims.len() {
            let offset = self.system.offset(b);
            for k in 0..self.dims[b] {
                self.scale[offset + k] = self.system.diagonal(b, k).clamp(1e-6, 1e32);
            }
        }
        self.system.save();
    }

    /// Adds factor `f`'s `w J^T J` and `w J^T r` to the system, from its
    /// residual of `rows` rows and its Jacobian blocks for each variable.
    fn accumulate<const CA: usize, const CB: usize>(
        &mut self,
        f: usize,
        vars: [Option<Variable>; 2],
        rows: usize,
        w: f64,
        residual: &[f64],
        ja: &[[f64; CA]],
        jb: &[[f64; CB]],
    ) {
        self.accumulate_parts::<true, true, CA, CB>(f, vars, rows, w, residual, ja, jb);
    }

    /// [`Self::accumulate`]'s `H` terms (`H`) and gradient terms (`G`).
    #[allow(clippy::too_many_arguments)]
    fn accumulate_parts<const H: bool, const G: bool, const CA: usize, const CB: usize>(
        &mut self,
        f: usize,
        vars: [Option<Variable>; 2],
        rows: usize,
        w: f64,
        residual: &[f64],
        ja: &[[f64; CA]],
        jb: &[[f64; CB]],
    ) {
        let slots = self.slots[f];
        for v in 0..2 {
            let Some(var) = vars[v] else { continue };
            let d = var.dim();
            match slots.diag[v] {
                Dest::None | Dest::Edge(_) => {}
                Dest::System(slot, offset) => {
                    if G {
                        let gradient = &mut self.gradient[offset..];
                        if v == 0 {
                            add_jtr(rows, d, w, ja, residual, gradient);
                        } else {
                            add_jtr(rows, d, w, jb, residual, gradient);
                        }
                    }
                    if H {
                        // The factorization reads a diagonal block's lower
                        // triangle only.
                        let values = &mut self.system.values_mut()[slot.offset..];
                        if v == 0 {
                            add_jtj_lower(rows, d, w, ja, values);
                        } else {
                            add_jtj_lower(rows, d, w, jb, values);
                        }
                    }
                }
                Dest::Landmark(l) => {
                    if G {
                        let g = &mut self.lm_g[l];
                        if v == 0 {
                            add_jtr(rows, 3, w, ja, residual, g);
                        } else {
                            add_jtr(rows, 3, w, jb, residual, g);
                        }
                    }
                    if H {
                        let h = &mut self.lm_h[l];
                        if v == 0 {
                            add_jtj(rows, 3, 3, w, ja, ja, h, false);
                        } else {
                            add_jtj(rows, 3, 3, w, jb, jb, h, false);
                        }
                    }
                }
            }
        }
        if !H {
            return;
        }
        if let [Some(a), Some(b)] = vars {
            let (da, db) = (a.dim(), b.dim());
            match slots.off {
                Dest::None | Dest::Landmark(_) => {}
                Dest::System(slot, _) => {
                    let values = &mut self.system.values_mut()[slot.offset..];
                    add_jtj(rows, da, db, w, ja, jb, values, slot.transposed);
                }
                Dest::Edge(e) => {
                    add_jtj(rows, 6, 3, w, ja, jb, &mut self.edge_h[e], false);
                }
            }
        }
    }

    fn max_gradient(&self) -> f64 {
        let mut max = self.gradient.iter().fold(0.0f64, |m, g| m.max(g.abs()));
        for g in &self.lm_g {
            for value in g {
                max = max.max(value.abs());
            }
        }
        max
    }

    /// Solves `(H + lambda D) dx = -g` into `step` and `lm_step`; `false`
    /// when the damped system is not positive definite.
    fn solve_step(&mut self, lambda: f64) -> bool {
        self.system.restore();
        if lambda > 0.0 {
            for b in 0..self.dims.len() {
                let offset = self.system.offset(b);
                for k in 0..self.dims[b] {
                    self.system
                        .add_diagonal(b, k, lambda * self.scale[offset + k]);
                }
            }
        }
        for (r, g) in self.rhs.iter_mut().zip(&self.gradient) {
            *r = -g;
        }
        if self.schur {
            for l in 0..self.landmarks {
                if !self.eliminate(l, lambda, true, 1.0, false) {
                    return false;
                }
            }
        }
        if !self.system.factor() {
            return false;
        }
        self.system.solve(&self.rhs, &mut self.step);
        if !self.step.iter().all(|s| s.is_finite()) {
            return false;
        }
        if self.schur && !self.back_substitute() {
            return false;
        }
        true
    }

    /// The eliminated landmarks' steps from the poses': `dl = H_ll^-1 (-g_l -
    /// H_lp dx)` into `lm_step`; `false` when one is not finite.
    fn back_substitute(&mut self) -> bool {
        for l in 0..self.landmarks {
            let mut b = [-self.lm_g[l][0], -self.lm_g[l][1], -self.lm_g[l][2]];
            for e in self.lm_edge_ptr[l]..self.lm_edge_ptr[l + 1] {
                let offset = self.system.offset(self.edge_pose[e]);
                let hp = &self.edge_h[e];
                for x in 0..6 {
                    let dx = self.step[offset + x];
                    for c in 0..3 {
                        b[c] -= hp[x * 3 + c] * dx;
                    }
                }
            }
            let inv = &self.lm_inv[l];
            let mut out = [0.0; 3];
            for x in 0..3 {
                out[x] = inv[x * 3] * b[0] + inv[x * 3 + 1] * b[1] + inv[x * 3 + 2] * b[2];
            }
            if !out.iter().all(|v| v.is_finite()) {
                return false;
            }
            self.lm_step[l] = out;
        }
        true
    }

    /// [`Self::solve_step`] with kept Jacobians: the reduced system from the
    /// summed Schur terms (redone at `lambda` unless current) and the
    /// landmark gradients of this step.
    fn solve_step_kept(&mut self, lambda: f64) -> bool {
        if !self.schur_current {
            self.schur_c.fill(0.0);
            for l in 0..self.landmarks {
                if !self.eliminate(l, lambda, true, 1.0, true) {
                    return false;
                }
            }
            self.schur_current = true;
        }
        // rhs_p = -g_p + sum Y g_l, Y = H_pl H_ll^-1.
        self.schur_rhs.fill(0.0);
        for l in 0..self.landmarks {
            let inv = &self.lm_inv[l];
            let g = self.lm_g[l];
            let ig = [
                inv[0] * g[0] + inv[1] * g[1] + inv[2] * g[2],
                inv[3] * g[0] + inv[4] * g[1] + inv[5] * g[2],
                inv[6] * g[0] + inv[7] * g[1] + inv[8] * g[2],
            ];
            for e in self.lm_edge_ptr[l]..self.lm_edge_ptr[l + 1] {
                let offset = self.system.offset(self.edge_pose[e]);
                let hp = &self.edge_h[e];
                for x in 0..6 {
                    self.schur_rhs[offset + x] +=
                        hp[x * 3] * ig[0] + hp[x * 3 + 1] * ig[1] + hp[x * 3 + 2] * ig[2];
                }
            }
        }
        self.system.restore();
        if lambda > 0.0 {
            for b in 0..self.dims.len() {
                let offset = self.system.offset(b);
                for k in 0..self.dims[b] {
                    self.system
                        .add_diagonal(b, k, lambda * self.scale[offset + k]);
                }
            }
        }
        for (v, c) in self.system.values_mut().iter_mut().zip(&self.schur_c) {
            *v += c;
        }
        for ((r, g), c) in self.rhs.iter_mut().zip(&self.gradient).zip(&self.schur_rhs) {
            *r = c - g;
        }
        if !self.system.factor() {
            return false;
        }
        self.system.solve(&self.rhs, &mut self.step);
        if !self.step.iter().all(|s| s.is_finite()) {
            return false;
        }
        self.back_substitute()
    }

    /// The kept step's first pass over the reprojections: each one's
    /// Jacobian change under the step (see `relinearize_above`) and predicted
    /// residual change `J dx` (kept Jacobian); a residual change under
    /// [`PREDICT_BELOW`] gives the trial residual `r + J dx` and its cost
    /// term, the others are listed for evaluation at the trial values.
    /// Returns how many factors would be linearized again (the Jacobian
    /// change since their linearization above `above`) and the predicted
    /// cost terms' sum.
    fn kept_motions(&mut self, graph: &FactorGraph, above: f64) -> (usize, f64) {
        // The step's size per pose and landmark.
        for b in 0..self.step_translation.len().saturating_sub(1) {
            let d = &self.step[b * 6..b * 6 + 6];
            self.step_translation[b] = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            self.step_rotation[b] = (d[3] * d[3] + d[4] * d[4] + d[5] * d[5]).sqrt();
        }
        for (out, d) in self.step_displacement.iter_mut().zip(&self.lm_step) {
            *out = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        }
        let mut refresh = self.kept_general.len();
        let mut cost = 0.0;
        self.exact.clear();
        for (i, rep) in self.kept_reps.iter().enumerate() {
            let f = rep.factor as usize;
            if !self.lin.valid[f] {
                self.step_motion[i] = 0.0;
                self.exact.push(i as u32);
                refresh += 1;
                continue;
            }
            let lin = &self.lin.reprojections[rep.index as usize];
            let mut r = [0.0; 2];
            // The Jacobian's relative change: the point's move in the camera
            // over its depth, and the rotation.
            let mut moved = 0.0;
            let mut turned = 0.0;
            if rep.pose != u32::MAX {
                let o = rep.pose as usize;
                let dx = &self.step[o..o + 6];
                for (out, j) in r.iter_mut().zip(&lin.pose) {
                    *out = j[0] * dx[0]
                        + j[1] * dx[1]
                        + j[2] * dx[2]
                        + j[3] * dx[3]
                        + j[4] * dx[4]
                        + j[5] * dx[5];
                }
                moved += self.step_translation[o / 6];
                turned = self.step_rotation[o / 6];
            }
            if rep.landmark != u32::MAX {
                let l = rep.landmark as usize;
                let dl = &self.lm_step[l];
                for (out, j) in r.iter_mut().zip(&lin.point) {
                    *out += j[0] * dl[0] + j[1] * dl[1] + j[2] * dl[2];
                }
                moved += self.step_displacement[l];
            }
            let change = moved / self.kept_depth[i] + turned;
            self.step_motion[i] = change;
            if self.kept_motion[i] + change > above {
                refresh += 1;
            }
            let m = r[0] * r[0] + r[1] * r[1];
            if m < PREDICT_BELOW * PREDICT_BELOW {
                let p = [lin.residual[0] + r[0], lin.residual[1] + r[1]];
                self.trial_residuals[i] = p;
                cost += 0.5 * graph.factors[f].loss.evaluate(p[0] * p[0] + p[1] * p[1])[0];
            } else {
                self.exact.push(i as u32);
            }
        }
        (refresh, cost)
    }

    /// Kept reprojection `i`'s point depth in its camera at the graph's values.
    fn camera_depth(&self, graph: &FactorGraph, i: usize) -> f64 {
        let f = self.kept_reps[i].factor as usize;
        let FactorKind::Reprojection {
            pose,
            camera,
            landmark,
            ..
        } = graph.factors[f].kind
        else {
            return 1.0;
        };
        let (pose, point) = (&graph.poses[pose], graph.landmarks[landmark]);
        let (r_wb, t_wb) = (pose.rotation.m, pose.translation);
        let d = [point[0] - t_wb.x, point[1] - t_wb.y, point[2] - t_wb.z];
        let mut p_b = [0.0; 3];
        for (k, value) in p_b.iter_mut().enumerate() {
            *value = r_wb[0][k] * d[0] + r_wb[1][k] * d[1] + r_wb[2][k] * d[2];
        }
        let body = &graph.cameras[camera].body_from_camera;
        let (r_bc, t_bc) = (body.rotation.m, body.translation);
        let e = [p_b[0] - t_bc.x, p_b[1] - t_bc.y, p_b[2] - t_bc.z];
        let z = r_bc[0][2] * e[0] + r_bc[1][2] * e[1] + r_bc[2][2] * e[2];
        // Behind or at the camera: refreshed at any move.
        z.max(1e-6)
    }

    /// The cost and invalid count at the trial values of a kept step: the
    /// predicted terms plus the listed reprojections' (evaluated, no
    /// Jacobians) and the general factors' (linearized in full).
    fn kept_trial(&mut self, graph: &FactorGraph, predicted: f64) -> (f64, usize) {
        let mut cost = predicted;
        let mut invalid = 0;
        for rep in &self.kept_reps {
            self.trial_lin.valid[rep.factor as usize] = true;
        }
        let mut scratch = Reprojected::default();
        for &i in &self.exact {
            let rep = self.kept_reps[i as usize];
            let f = rep.factor as usize;
            let factor = &graph.factors[f];
            if linearize_reprojection(
                factor,
                &self.trial_poses,
                &self.trial_landmarks,
                &graph.cameras,
                false,
                &mut scratch,
            ) {
                self.trial_residuals[i as usize] = scratch.residual;
                cost += 0.5 * factor.loss.evaluate(scratch.squared_norm())[0];
            } else {
                self.trial_lin.valid[f] = false;
                invalid += 1;
            }
        }
        for &f in &self.kept_general {
            let factor = &graph.factors[f];
            let (_, k) = self.pool[f];
            match linearize(
                factor,
                &self.trial_poses,
                &self.trial_landmarks,
                &graph.cameras,
                true,
            ) {
                Some(l) => {
                    self.trial_lin.general[k] = l;
                    self.trial_lin.valid[f] = true;
                    cost += 0.5 * factor.loss.evaluate(l.squared_norm())[0];
                }
                None => {
                    self.trial_lin.valid[f] = false;
                    invalid += 1;
                }
            }
        }
        (cost, invalid)
    }

    /// Takes an accepted kept step: every reprojection takes its trial
    /// residual and the gradient is summed again with the kept Jacobians and
    /// the current robust weights; then the factors that moved by `above`
    /// since their linearization (or changed validity), and the general
    /// ones, are linearized again at the graph's (new) values, their terms in
    /// `H` and the gradient replaced and their landmarks' Schur terms redone
    /// at `lambda`.
    fn apply_kept(&mut self, graph: &FactorGraph, lambda: f64, above: f64) {
        #[cfg(test)]
        KEPT_STEPS.with(|n| n.set(n.get() + 1));
        self.gradient.fill(0.0);
        self.lm_g.fill([0.0; 3]);
        self.refresh.clear();
        self.touched.clear();
        for (i, rep) in self.kept_reps.iter().enumerate() {
            let f = rep.factor as usize;
            let trial_valid = self.trial_lin.valid[f];
            if self.lin.valid[f] != trial_valid || self.kept_motion[i] + self.step_motion[i] > above
            {
                self.refresh.push(i);
                if rep.landmark != u32::MAX && !self.touched_mark[rep.landmark as usize] {
                    self.touched_mark[rep.landmark as usize] = true;
                    self.touched.push(rep.landmark as usize);
                }
            }
            if !trial_valid {
                continue;
            }
            self.kept_motion[i] += self.step_motion[i];
            let lin = &mut self.lin.reprojections[rep.index as usize];
            let r = self.trial_residuals[i];
            lin.residual = r;
            if !self.lin.valid[f] {
                // Invalid until now: linearized below.
                continue;
            }
            let w = graph.factors[f].loss.evaluate(r[0] * r[0] + r[1] * r[1])[1];
            if w <= 0.0 {
                continue;
            }
            let (r0, r1) = (w * r[0], w * r[1]);
            if rep.pose != u32::MAX {
                let g = &mut self.gradient[rep.pose as usize..rep.pose as usize + 6];
                for (c, g) in g.iter_mut().enumerate() {
                    *g += lin.pose[0][c] * r0 + lin.pose[1][c] * r1;
                }
            }
            if rep.landmark != u32::MAX {
                let g = &mut self.lm_g[rep.landmark as usize];
                for (c, g) in g.iter_mut().enumerate() {
                    *g += lin.point[0][c] * r0 + lin.point[1][c] * r1;
                }
            }
        }
        for &f in &self.kept_general {
            for var in graph.factors[f].variables().iter().flatten() {
                if let Variable::Landmark(l) = *var {
                    let b = self.landmark_block[l];
                    if b != NONE && !self.touched_mark[b] {
                        self.touched_mark[b] = true;
                        self.touched.push(b);
                    }
                }
            }
        }
        let touched = core::mem::take(&mut self.touched);
        let refresh = core::mem::take(&mut self.refresh);
        if self.schur_current {
            for &l in &touched {
                self.eliminate(l, lambda, false, -1.0, true);
            }
        }
        self.system.restore();
        let mut lins = core::mem::take(&mut self.lin);
        for &i in &refresh {
            let rep = self.kept_reps[i];
            let (f, k) = (rep.factor as usize, rep.index as usize);
            let factor = &graph.factors[f];
            let vars = factor.variables();
            // Out with the kept terms: H's at the kept weight, the gradient's
            // at the current one.
            if lins.valid[f] {
                let r = &lins.reprojections[k];
                let w = self.kept_weight[f];
                if w > 0.0 {
                    self.accumulate_parts::<true, false, 6, 3>(
                        f,
                        vars,
                        2,
                        -w,
                        &r.residual,
                        &r.pose,
                        &r.point,
                    );
                }
                if self.trial_lin.valid[f] {
                    let w = factor.loss.evaluate(r.squared_norm())[1];
                    if w > 0.0 {
                        self.accumulate_parts::<false, true, 6, 3>(
                            f,
                            vars,
                            2,
                            -w,
                            &r.residual,
                            &r.pose,
                            &r.point,
                        );
                    }
                }
            }
            self.kept_weight[f] = 0.0;
            self.kept_motion[i] = 0.0;
            self.kept_depth[i] = self.camera_depth(graph, i);
            let valid = linearize_reprojection(
                factor,
                &graph.poses,
                &graph.landmarks,
                &graph.cameras,
                true,
                &mut lins.reprojections[k],
            );
            lins.valid[f] = valid;
            if !valid {
                continue;
            }
            let r = &lins.reprojections[k];
            let w = factor.loss.evaluate(r.squared_norm())[1];
            if w > 0.0 {
                self.accumulate(f, vars, 2, w, &r.residual, &r.pose, &r.point);
                self.kept_weight[f] = w;
            }
        }
        let general = core::mem::take(&mut self.kept_general);
        for &f in &general {
            let factor = &graph.factors[f];
            let vars = factor.variables();
            let (_, k) = self.pool[f];
            if lins.valid[f] {
                let r = &lins.general[k];
                let w = self.kept_weight[f];
                if w > 0.0 {
                    let [ja, jb] = &r.jacobians;
                    self.accumulate_parts::<true, false, 6, 6>(
                        f,
                        vars,
                        r.dim,
                        -w,
                        &r.residual,
                        ja,
                        jb,
                    );
                }
            }
            self.kept_weight[f] = 0.0;
            lins.valid[f] = self.trial_lin.valid[f];
            if !lins.valid[f] {
                continue;
            }
            lins.general[k] = self.trial_lin.general[k];
            let r = &lins.general[k];
            let w = factor.loss.evaluate(r.squared_norm())[1];
            if w > 0.0 {
                let [ja, jb] = &r.jacobians;
                self.accumulate(f, vars, r.dim, w, &r.residual, ja, jb);
                self.kept_weight[f] = w;
            }
        }
        self.kept_general = general;
        self.lin = lins;
        for b in 0..self.dims.len() {
            let offset = self.system.offset(b);
            for k in 0..self.dims[b] {
                self.scale[offset + k] = self.system.diagonal(b, k).clamp(1e-6, 1e32);
            }
        }
        self.system.save();
        for &l in &touched {
            self.touched_mark[l] = false;
            if self.schur_current && !self.eliminate(l, lambda, true, 1.0, true) {
                self.schur_current = false;
            }
        }
        self.touched = touched;
        self.refresh = refresh;
    }

    /// Eliminates landmark `l`: its damped `H_ll^-1` into `lm_inv` when
    /// `invert` (else the stored one is used), then its Schur terms, `sign`
    /// times: `S -= Y H^T` on the system and `rhs += Y g`, or with `sum` into
    /// `schur_c` and `schur_rhs`. `false` when the damped block is not
    /// positive definite.
    fn eliminate(&mut self, l: usize, lambda: f64, invert: bool, sign: f64, sum: bool) -> bool {
        if invert {
            let mut h = [[0.0; 3]; 3];
            for x in 0..3 {
                for y in 0..3 {
                    h[x][y] = self.lm_h[l][x * 3 + y];
                }
                h[x][x] += lambda * self.lm_h[l][x * 4].clamp(1e-6, 1e32);
            }
            let Some(lower) = cholesky_lower(h) else {
                return false;
            };
            let inv = crate::linalg::small::inverse_from_cholesky(&lower);
            for x in 0..3 {
                for y in 0..3 {
                    self.lm_inv[l][x * 3 + y] = inv[x][y];
                }
            }
        }
        let stored = self.lm_inv[l];
        let inv: [[f64; 3]; 3] =
            core::array::from_fn(|x| [stored[x * 3], stored[x * 3 + 1], stored[x * 3 + 2]]);
        let (start, end) = (self.lm_edge_ptr[l], self.lm_edge_ptr[l + 1]);
        for e in start..end {
            // Y = H_pl H_ll^-1; rhs_p += Y g_l.
            let hp = &self.edge_h[e];
            let mut y = [0.0; 18];
            for x in 0..6 {
                for c in 0..3 {
                    y[x * 3 + c] = hp[x * 3] * inv[0][c]
                        + hp[x * 3 + 1] * inv[1][c]
                        + hp[x * 3 + 2] * inv[2][c];
                }
            }
            self.landmark_y[e - start] = y;
            self.landmark_yt[e - start] = transpose_6x3(&y);
            self.landmark_ht[e - start] = transpose_6x3(hp);
            let offset = self.system.offset(self.edge_pose[e]);
            let g = self.lm_g[l];
            let rhs = if sum {
                &mut self.schur_rhs
            } else {
                &mut self.rhs
            };
            for x in 0..6 {
                rhs[offset + x] +=
                    sign * (y[x * 3] * g[0] + y[x * 3 + 1] * g[1] + y[x * 3 + 2] * g[2]);
            }
        }
        // S_ab -= Y_a H_bl^T.
        for ea in start..end {
            let a = self.edge_pose[ea];
            for eb in ea..end {
                let b = self.edge_pose[eb];
                let slot = if !self.slot_table.is_empty() {
                    let packed = self.slot_table[a * self.dims.len() + b];
                    Slot {
                        offset: (packed & !SLOT_TRANSPOSED) as usize,
                        transposed: packed & SLOT_TRANSPOSED != 0,
                    }
                } else if ea == eb {
                    self.system.diag_slot(a)
                } else {
                    self.system.slot(a, b)
                };
                // S_ab -= Y_a H_b^T, each entry `(ya0 hb0 + ya1 hb1)
                // + ya2 hb2` as written out, along contiguous rows
                // of the transposed blocks.
                let values = if sum {
                    &mut self.schur_c[..]
                } else {
                    self.system.values_mut()
                };
                let t = &mut values[slot.offset..slot.offset + 36];
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                if neon::available() {
                    // The same rows in lanes (see `neon`).
                    if slot.transposed && ea != eb {
                        let (yat, hb) = (&self.landmark_yt[ea - start], &self.edge_h[eb]);
                        neon::rank3_block(t, yat, hb, sign, false);
                    } else {
                        let (ya, hbt) =
                            (&self.landmark_y[ea - start], &self.landmark_ht[eb - start]);
                        neon::rank3_block(t, hbt, ya, sign, ea == eb);
                    }
                    continue;
                }
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                if rvv::available() {
                    // The same rows in lanes (see `rvv`).
                    if slot.transposed && ea != eb {
                        let (yat, hb) = (&self.landmark_yt[ea - start], &self.edge_h[eb]);
                        rvv::rank3_block(t, yat, hb, sign, false);
                    } else {
                        let (ya, hbt) =
                            (&self.landmark_y[ea - start], &self.landmark_ht[eb - start]);
                        rvv::rank3_block(t, hbt, ya, sign, ea == eb);
                    }
                    continue;
                }
                if ea == eb {
                    // A diagonal block: its lower triangle, which is
                    // all the factorization reads.
                    let (ya, hbt) = (&self.landmark_y[ea - start], &self.landmark_ht[eb - start]);
                    for x in 0..6 {
                        let (y0, y1, y2) = (ya[x * 3], ya[x * 3 + 1], ya[x * 3 + 2]);
                        let row = &mut t[x * 6..x * 6 + 6];
                        for c in 0..=x {
                            row[c] -= sign * (y0 * hbt[c] + y1 * hbt[6 + c] + y2 * hbt[12 + c]);
                        }
                    }
                } else if slot.transposed {
                    // t[c][x] -= (Y_a H_b^T)[x][c]: rows of Y_a^T.
                    let (yat, hb) = (&self.landmark_yt[ea - start], &self.edge_h[eb]);
                    for c in 0..6 {
                        let (h0, h1, h2) = (hb[c * 3], hb[c * 3 + 1], hb[c * 3 + 2]);
                        let row = &mut t[c * 6..c * 6 + 6];
                        for x in 0..6 {
                            row[x] -= sign * (yat[x] * h0 + yat[6 + x] * h1 + yat[12 + x] * h2);
                        }
                    }
                } else {
                    // t[x][c] -= (Y_a H_b^T)[x][c]: rows of H_b^T.
                    let (ya, hbt) = (&self.landmark_y[ea - start], &self.landmark_ht[eb - start]);
                    for x in 0..6 {
                        let (y0, y1, y2) = (ya[x * 3], ya[x * 3 + 1], ya[x * 3 + 2]);
                        let row = &mut t[x * 6..x * 6 + 6];
                        for c in 0..6 {
                            row[c] -= sign * (y0 * hbt[c] + y1 * hbt[6 + c] + y2 * hbt[12 + c]);
                        }
                    }
                }
            }
        }
        true
    }

    /// One step's Schur elimination at damping `lambda` (the
    /// `estimation.solver` op the backends are held to; the GPU kernel's
    /// conformance case calls it): from `graph` linearized at its values,
    /// the damped system and right-hand side as [`Self::solve`] builds them
    /// for the step, the parts the elimination reads, and what it leaves:
    /// the system and right-hand side with every landmark eliminated in
    /// order and each landmark's damped `H_ll^-1`, or `None` when a damped
    /// landmark block is not positive definite. `None` overall when the
    /// solve eliminates no landmarks.
    #[doc(hidden)]
    pub fn schur_conformance(
        &mut self,
        graph: &FactorGraph,
        config: &SolverConfig,
        lambda: f64,
    ) -> Option<(SchurParts, Option<SchurOutput>)> {
        self.begin(graph, config);
        self.run = None;
        if !self.schur {
            return None;
        }
        self.linearize_all(graph);
        self.system.restore();
        if lambda > 0.0 {
            for b in 0..self.dims.len() {
                let offset = self.system.offset(b);
                for k in 0..self.dims[b] {
                    self.system
                        .add_diagonal(b, k, lambda * self.scale[offset + k]);
                }
            }
        }
        for (r, g) in self.rhs.iter_mut().zip(&self.gradient) {
            *r = -g;
        }
        let mut pair_slots = Vec::new();
        for l in 0..self.landmarks {
            let (start, end) = (self.lm_edge_ptr[l], self.lm_edge_ptr[l + 1]);
            for ea in start..end {
                let a = self.edge_pose[ea];
                for eb in ea..end {
                    let b = self.edge_pose[eb];
                    // The target block as `eliminate` finds it.
                    let slot = if !self.slot_table.is_empty() {
                        let packed = self.slot_table[a * self.dims.len() + b];
                        Slot {
                            offset: (packed & !SLOT_TRANSPOSED) as usize,
                            transposed: packed & SLOT_TRANSPOSED != 0,
                        }
                    } else if ea == eb {
                        self.system.diag_slot(a)
                    } else {
                        self.system.slot(a, b)
                    };
                    pair_slots.push((slot.offset, slot.transposed));
                }
            }
        }
        let parts = SchurParts {
            landmark_h: self.lm_h[..self.landmarks].to_vec(),
            landmark_g: self.lm_g[..self.landmarks].to_vec(),
            edge_ptr: self.lm_edge_ptr[..=self.landmarks].to_vec(),
            edge_pose: self.edge_pose.clone(),
            edge_h: self.edge_h.clone(),
            block_offset: (0..self.dims.len())
                .map(|b| self.system.offset(b))
                .collect(),
            pair_slots,
            values: self.system.values_mut().to_vec(),
            rhs: self.rhs.clone(),
            lambda,
        };
        for l in 0..self.landmarks {
            if !self.eliminate(l, lambda, true, 1.0, false) {
                return Some((parts, None));
            }
        }
        let output = SchurOutput {
            values: self.system.values_mut().to_vec(),
            rhs: self.rhs.clone(),
            landmark_inverse: self.lm_inv[..self.landmarks].to_vec(),
        };
        Some((parts, Some(output)))
    }

    /// The model's cost decrease `-g^T dx - 1/2 dx^T H dx`, which with
    /// `(H + lambda D) dx = -g` is `1/2 (-g^T dx + lambda dx^T D dx)`.
    fn predicted_decrease(&self, lambda: f64) -> f64 {
        let mut gd = 0.0;
        let mut dd = 0.0;
        for k in 0..self.step.len() {
            gd += self.gradient[k] * self.step[k];
            dd += self.scale[k] * self.step[k] * self.step[k];
        }
        for l in 0..self.landmarks {
            for x in 0..3 {
                let s = self.lm_step[l][x];
                gd += self.lm_g[l][x] * s;
                dd += self.lm_h[l][x * 4].clamp(1e-6, 1e32) * s * s;
            }
        }
        0.5 * (-gd + lambda * dd)
    }

    /// Writes the stepped values into the trial buffers; returns the step's
    /// norm and the state's.
    fn retract(&mut self, graph: &FactorGraph) -> (f64, f64) {
        self.trial_poses.clear();
        self.trial_poses.extend_from_slice(&graph.poses);
        self.trial_landmarks.clear();
        self.trial_landmarks.extend_from_slice(&graph.landmarks);
        let mut step2 = 0.0;
        let mut state2 = 0.0;
        for (p, &b) in self.pose_block.iter().enumerate() {
            if b == NONE {
                continue;
            }
            let o = self.system.offset(b);
            let mut delta = [0.0; 6];
            delta.copy_from_slice(&self.step[o..o + 6]);
            step2 += delta.iter().map(|d| d * d).sum::<f64>();
            let t = graph.poses[p].translation;
            state2 += t.x * t.x + t.y * t.y + t.z * t.z;
            self.trial_poses[p] = se3_retract(graph.poses[p], delta);
        }
        for (l, &b) in self.landmark_block.iter().enumerate() {
            if b == NONE {
                continue;
            }
            let delta = if self.schur {
                self.lm_step[b]
            } else {
                let o = self.system.offset(b);
                [self.step[o], self.step[o + 1], self.step[o + 2]]
            };
            let p = &mut self.trial_landmarks[l];
            for k in 0..3 {
                step2 += delta[k] * delta[k];
                state2 += p[k] * p[k];
                p[k] += delta[k];
            }
        }
        (step2.sqrt(), state2.sqrt())
    }
}

/// What one step's Schur elimination reads ([`Solver::schur_conformance`]):
/// every landmark's `H_ll` (3x3, row-major) and `g_l`; its edges
/// `edge_ptr[l]..edge_ptr[l + 1]`, each a pose's system block and `H_pl`
/// (6x3, row-major); each system block's scalar offset; for every edge pair
/// `ea <= eb` of a landmark, in the elimination's order, the value offset of
/// its target block `S_ab` and whether it is stored transposed; the damped
/// system's values and the right-hand side; and the damping.
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SchurParts {
    pub landmark_h: Vec<[f64; 9]>,
    pub landmark_g: Vec<[f64; 3]>,
    pub edge_ptr: Vec<usize>,
    pub edge_pose: Vec<usize>,
    pub edge_h: Vec<[f64; 18]>,
    pub block_offset: Vec<usize>,
    pub pair_slots: Vec<(usize, bool)>,
    pub values: Vec<f64>,
    pub rhs: Vec<f64>,
    pub lambda: f64,
}

/// What the elimination leaves ([`Solver::schur_conformance`]): the system
/// values, the right-hand side and each landmark's damped `H_ll^-1` (3x3,
/// row-major).
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SchurOutput {
    pub values: Vec<f64>,
    pub rhs: Vec<f64>,
    pub landmark_inverse: Vec<[f64; 9]>,
}

/// A 6x3 row-major block as 3x6 row-major.
fn transpose_6x3(m: &[f64; 18]) -> [f64; 18] {
    core::array::from_fn(|i| m[(i % 6) * 3 + i / 6])
}

/// Every factor's linearization, written in place step after step: the
/// reprojections' compactly, the other factors' in full, each pool in
/// factor order; and whether a factor holds one (it is enabled and could
/// be evaluated).
#[derive(Clone, Debug, Default)]
struct Linearizations {
    reprojections: Vec<Reprojected>,
    general: Vec<Linearization>,
    valid: Vec<bool>,
}

/// The cost and invalid count at the given values, as [`evaluate_cost`]
/// gives them, and each enabled factor's linearization into `out` (not
/// valid for a factor that cannot be evaluated or is disabled), with its
/// Jacobians when `jacobians` is set. The summation order is the factors'
/// order, so the cost is the same bits.
fn linearize_into(
    factors: &[crate::graph::Factor],
    poses: &[eidos_calibration::Se3Transform],
    landmarks: &[[f64; 3]],
    cameras: &[crate::graph::RigCamera],
    jacobians: bool,
    out: &mut Linearizations,
) -> (f64, usize) {
    out.valid.clear();
    out.valid.resize(factors.len(), false);
    let (mut reprojection, mut general) = (0, 0);
    let mut cost = 0.0;
    let mut invalid = 0;
    for (factor, valid) in factors.iter().zip(&mut out.valid) {
        // Each pool grows once per problem size; its entries are
        // overwritten, not cleared.
        let squared = if matches!(factor.kind, FactorKind::Reprojection { .. }) {
            if reprojection == out.reprojections.len() {
                out.reprojections.push(Reprojected::default());
            }
            let lin = &mut out.reprojections[reprojection];
            reprojection += 1;
            if !factor.enabled {
                continue;
            }
            linearize_reprojection(factor, poses, landmarks, cameras, jacobians, lin)
                .then(|| lin.squared_norm())
        } else {
            if general == out.general.len() {
                out.general.push(Linearization::new(0));
            }
            let lin = &mut out.general[general];
            general += 1;
            if !factor.enabled {
                continue;
            }
            linearize(factor, poses, landmarks, cameras, jacobians).map(|l| {
                *lin = l;
                lin.squared_norm()
            })
        };
        match squared {
            Some(squared) => {
                cost += 0.5 * factor.loss.evaluate(squared)[0];
                *valid = true;
            }
            None => invalid += 1,
        }
    }
    (cost, invalid)
}
