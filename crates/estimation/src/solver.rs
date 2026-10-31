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
//! The solver owns only scratch: the analysis (variable layout, ordering,
//! factor pattern) is kept while the graph's structure is unchanged, and
//! every buffer is reused, so repeated solves of a problem of the same
//! shape allocate nothing.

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
            if !self.solve_step(lambda) {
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
            let predicted = self.predicted_decrease(lambda);
            let (step_norm, state_norm) = self.retract(graph);
            record.step_norm = step_norm;
            // The solve's last step needs only the cost at the trial: no
            // linearization follows it.
            let (trial_cost, trial_invalid) = linearize_into(
                &graph.factors,
                &self.trial_poses,
                &self.trial_landmarks,
                &graph.cameras,
                report.iterations < config.max_iterations,
                &mut self.trial_lin,
            );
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
                if lambda > 1e32 {
                    report.termination = Termination::NoProgress;
                    break;
                }
                continue;
            }
            core::mem::swap(&mut graph.poses, &mut self.trial_poses);
            core::mem::swap(&mut graph.landmarks, &mut self.trial_landmarks);
            core::mem::swap(&mut self.lin, &mut self.trial_lin);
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
            if decrease <= config.function_tolerance * previous {
                report.termination = Termination::FunctionTolerance;
                break;
            }
            if step_norm <= config.parameter_tolerance * (state_norm + config.parameter_tolerance) {
                report.termination = Termination::ParameterTolerance;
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
        false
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
                }
            } else {
                let lin = &lins.general[k];
                let w = factor.loss.evaluate(lin.squared_norm())[1];
                if w > 0.0 {
                    let vars = factor.variables();
                    let [ja, jb] = &lin.jacobians;
                    self.accumulate(f, vars, lin.dim, w, &lin.residual, ja, jb);
                }
            }
        }
        self.lin = lins;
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
        let slots = self.slots[f];
        for v in 0..2 {
            let Some(var) = vars[v] else { continue };
            let d = var.dim();
            match slots.diag[v] {
                Dest::None | Dest::Edge(_) => {}
                Dest::System(slot, offset) => {
                    let gradient = &mut self.gradient[offset..];
                    // The factorization reads a diagonal block's lower
                    // triangle only.
                    let values = &mut self.system.values_mut()[slot.offset..];
                    if v == 0 {
                        add_jtr(rows, d, w, ja, residual, gradient);
                        add_jtj_lower(rows, d, w, ja, values);
                    } else {
                        add_jtr(rows, d, w, jb, residual, gradient);
                        add_jtj_lower(rows, d, w, jb, values);
                    }
                }
                Dest::Landmark(l) => {
                    let (g, h) = (&mut self.lm_g[l], &mut self.lm_h[l]);
                    if v == 0 {
                        add_jtr(rows, 3, w, ja, residual, g);
                        add_jtj(rows, 3, 3, w, ja, ja, h, false);
                    } else {
                        add_jtr(rows, 3, w, jb, residual, g);
                        add_jtj(rows, 3, 3, w, jb, jb, h, false);
                    }
                }
            }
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
                    for x in 0..6 {
                        self.rhs[offset + x] +=
                            y[x * 3] * g[0] + y[x * 3 + 1] * g[1] + y[x * 3 + 2] * g[2];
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
                        let t = &mut self.system.values_mut()[slot.offset..slot.offset + 36];
                        if ea == eb {
                            // A diagonal block: its lower triangle, which is
                            // all the factorization reads.
                            let (ya, hbt) =
                                (&self.landmark_y[ea - start], &self.landmark_ht[eb - start]);
                            for x in 0..6 {
                                let (y0, y1, y2) = (ya[x * 3], ya[x * 3 + 1], ya[x * 3 + 2]);
                                let row = &mut t[x * 6..x * 6 + 6];
                                for c in 0..=x {
                                    row[c] -= y0 * hbt[c] + y1 * hbt[6 + c] + y2 * hbt[12 + c];
                                }
                            }
                        } else if slot.transposed {
                            // t[c][x] -= (Y_a H_b^T)[x][c]: rows of Y_a^T.
                            let (yat, hb) = (&self.landmark_yt[ea - start], &self.edge_h[eb]);
                            for c in 0..6 {
                                let (h0, h1, h2) = (hb[c * 3], hb[c * 3 + 1], hb[c * 3 + 2]);
                                let row = &mut t[c * 6..c * 6 + 6];
                                for x in 0..6 {
                                    row[x] -= yat[x] * h0 + yat[6 + x] * h1 + yat[12 + x] * h2;
                                }
                            }
                        } else {
                            // t[x][c] -= (Y_a H_b^T)[x][c]: rows of H_b^T.
                            let (ya, hbt) =
                                (&self.landmark_y[ea - start], &self.landmark_ht[eb - start]);
                            for x in 0..6 {
                                let (y0, y1, y2) = (ya[x * 3], ya[x * 3 + 1], ya[x * 3 + 2]);
                                let row = &mut t[x * 6..x * 6 + 6];
                                for c in 0..6 {
                                    row[c] -= y0 * hbt[c] + y1 * hbt[6 + c] + y2 * hbt[12 + c];
                                }
                            }
                        }
                    }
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
        if self.schur {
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
        }
        true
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
