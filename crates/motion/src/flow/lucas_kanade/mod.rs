//! Pyramidal Lucas-Kanade sparse optical flow with OpenCV
//! `calcOpticalFlowPyrLK` semantics.
//!
//! Each point is tracked coarse to fine. On every level the window of the
//! previous image around the point and its Scharr derivatives give the
//! spatial gradient matrix; Newton steps then move the point in the current
//! image until a step is shorter than the criteria's epsilon, the step count
//! reaches the criteria's maximum, or the steps start to oscillate (a step
//! that undoes the last one is halved and ends the level). The level's
//! result, doubled, starts the next finer level.
//!
//! The quantities follow OpenCV so its thresholds carry over:
//!
//! - the window is `2 * window_radius + 1` pixels square (`winSize`);
//! - `pyramid_levels` counts the levels including the full-size one, so it
//!   is OpenCV's `maxLevel + 1`. Levels whose side would be smaller than the
//!   window are dropped, as `buildOpticalFlowPyramid` drops them;
//! - `max_iterations` and `epsilon` are the termination criteria's
//!   `maxCount` and `epsilon` (a step stops the level when its length is at
//!   most `epsilon` pixels);
//! - `min_eigenvalue` is `minEigThreshold`: the smaller eigenvalue of the
//!   gradient matrix built from Scharr derivatives at OpenCV's scale (the
//!   `[3, 10, 3]` kernel, 32 times the per-pixel gradient), divided by
//!   `2^20` and by the window area. A point under it on the full-size level
//!   is [`SparseFlowStatus::LowTexture`];
//! - the error is OpenCV's default `err`: the mean absolute difference, in
//!   grey levels, between the previous window and the tracked window in the
//!   current image. It is zero for a point that was not tracked.
//!
//! [`SparseFlowStatus::Tracked`] is OpenCV's `status = 1`; every other
//! status is `status = 0`. A window that leaves the image by more than its
//! own size is [`SparseFlowStatus::OutOfBounds`], and a point whose solve
//! turns non-finite is [`SparseFlowStatus::NotConverged`]. Like OpenCV, a
//! point that reaches the step limit without meeting epsilon is still
//! tracked.
//!
//! The pyramid levels are 2x2 area reductions (rather than OpenCV's 5x5
//! Gaussian, so results agree with OpenCV to sub-pixel noise rather than bit
//! for bit). Pixels outside a
//! level read as the reflect-101 border and derivatives outside it as zero,
//! as OpenCV pads its pyramids. Interpolation is bilinear with 14-bit
//! integer weights, and the windows are integers too (values with five
//! fractional bits, Scharr derivatives), as OpenCV's `LKTrackerInvoker`
//! computes them; the gradient matrix and the Newton step are then `f32`.
//!
//! The window kernels live in `scalar.rs`. With the `neon` feature on
//! AArch64, `neon.rs` supplies the same kernels in NEON; every operation is
//! integer, so the two compute identical results.

use crate::{
    EidosResult, FlowVector, FrameGeneration, MotionPoint, SparseFlowObservation, SparseFlowStatus,
    SparseLucasKanade, SparseLucasKanadeArgs, SparseLucasKanadeConfig, SparseLucasKanadeFrames,
    SparseLucasKanadeStages,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvRun, EidosError, FourCc,
    FrameLease, FrameRef,
};
use eidos_frame::catalog::frame_size;
use eidos_frame::pyramid::FrameLevels;
use eidos_frame::{BorrowedLuma, LumaPolicy, luma_source_ref};

use super::planning::{
    SPARSE_LUCAS_KANADE_PATHS, validate_flow_points, validate_sparse_lucas_kanade_config,
};
use crate::luma_pair::{luma_pair_path, luma_pair_rows_ref};

/// OpenCV's `FLT_SCALE`: products of two Scharr-scale derivatives (the
/// kernel's output, 32 times the per-pixel gradient) are divided by `2^20`
/// to give the gradient matrix and the Newton right-hand side.
const GRADIENT_SCALE: f32 = 1.0 / 1_048_576.0;

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod avx2;
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
mod scalar;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;
/// The window kernels: NEON when built for it (AArch64 and ARMv7 Linux with
/// runtime NEON detection), SSE2/AVX2 on x86-64 with the `x86` feature, RVV
/// on riscv64 with the `rvv` feature (scalar per call without V), else scalar.
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
use self::neon as kernel;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
use self::rvv as kernel;
#[cfg(not(any(
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", target_arch = "x86_64"),
    all(feature = "rvv", target_arch = "riscv64")
)))]
use self::scalar as kernel;
#[cfg(all(
    feature = "x86",
    target_arch = "x86_64",
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
))]
use self::x86 as kernel;

/// Tracks `args.points` from `args.prev` into `args.current`, one
/// observation per point, in order.
pub fn track_sparse_lucas_kanade(
    args: SparseLucasKanadeArgs<'_>,
    config: SparseLucasKanadeConfig,
) -> EidosResult<Vec<SparseFlowObservation>> {
    let mut out = Vec::with_capacity(args.points.len());
    SparseLucasKanade::new(config).track_into(args, &mut out)?;
    Ok(out)
}

impl SparseLucasKanadeConfig {
    /// The configuration of an OpenCV `calcOpticalFlowPyrLK` call:
    /// `winSize` (an even size takes the next odd one), `maxLevel`, the
    /// termination criteria's `maxCount` and `epsilon`, and
    /// `minEigThreshold`.
    pub fn opencv(
        window_size: u32,
        max_level: u8,
        max_count: u16,
        epsilon: f32,
        min_eig_threshold: f32,
    ) -> Self {
        Self {
            window_radius: window_size / 2,
            pyramid_levels: max_level.saturating_add(1),
            max_iterations: max_count,
            epsilon,
            min_eigenvalue: min_eig_threshold,
            luma_policy: LumaPolicy::PreferNative,
        }
    }
}

/// One guess per point, all finite.
fn check_guesses(points: usize, guesses: &[MotionPoint]) -> EidosResult<()> {
    if guesses.len() != points {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade needs one guess per point",
        });
    }
    if guesses.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "sparse Lucas-Kanade guesses must be finite",
        });
    }
    Ok(())
}

impl SparseLucasKanade {
    pub fn new(config: SparseLucasKanadeConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::MotionSparseLucasKanade),
            workspace: LucasKanadeWorkspace::default(),
        }
    }

    pub fn config(&self) -> SparseLucasKanadeConfig {
        self.config
    }

    /// The levels a point started from a guess is refined on, from the
    /// full-size one up: a guess good to a few pixels needs fewer than the
    /// pyramid holds. 0 (the default) uses every level. Points without a
    /// guess always use every level, and the pyramids are built in full
    /// either way, so chained calls keep reusing them.
    pub fn set_guess_levels(&mut self, levels: u8) {
        self.workspace.guess_levels = usize::from(levels);
    }

    /// The work and time of the calls so far (see [`SparseLucasKanadeStages`]).
    pub fn stage_stats(&self) -> SparseLucasKanadeStages {
        self.workspace.stages
    }

    /// Clears the stage counters and timings.
    pub fn reset_stage_stats(&mut self) {
        self.workspace.stages = SparseLucasKanadeStages::default();
    }

    /// Tracks `args.points`, replacing `out` with one observation per point.
    pub fn track_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_impl(
            args.into(),
            None,
            Chain::Untracked,
            (None, None),
            None,
            false,
            out,
        )
    }

    /// [`track_into`](Self::track_into) for a sequence of frames. The frame
    /// passed as `args.current` with `current_generation` stays packed: a
    /// later call that passes it as `args.prev` with the same
    /// `prev_generation` reuses that pyramid instead of packing the frame
    /// again. The caller guarantees the identity: a generation names one set
    /// of pixels. Then `args.prev`'s pixels are not read. A `prev_generation`
    /// that is not the last call's `current_generation` (or a different size
    /// or pyramid) packs `args.prev` as `track_into` does, so an unknown
    /// generation is safe, only a wrong one is not.
    pub fn track_chained_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        prev_generation: FrameGeneration,
        current_generation: FrameGeneration,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_impl(
            args.into(),
            None,
            Chain::Chained {
                prev: prev_generation,
                current: current_generation,
            },
            (None, None),
            None,
            false,
            out,
        )
    }

    /// [`track_chained_into`](Self::track_chained_into) backwards, for a
    /// forward-backward check: `args.prev` is the frame the last chained call
    /// tracked into (generation `prev_generation`), whose packed pyramid and
    /// gradients are swapped in rather than built again, and `args.current`
    /// (the frame before it, not read while the chain holds) is the frame
    /// the points are tracked into. When the workspace does not hold
    /// `prev_generation`, both frames are packed as `track_into` does. The
    /// held state is the same afterwards, so the next chained call continues
    /// the chain. The caller guarantees the generation as above.
    pub fn track_reversed_chained_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        prev_generation: FrameGeneration,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_reversed_chained_frames_into(args.into(), prev_generation, out)
    }

    /// Borrowed-[`SparseLucasKanadeFrames`] version of
    /// [`track_reversed_chained_into`](Self::track_reversed_chained_into),
    /// reusing the already-built chained pyramids with zero pyramid rebuilds
    /// for forward-backward consistency gating.
    pub fn track_reversed_chained_frames_into(
        &mut self,
        args: SparseLucasKanadeFrames<'_>,
        prev_generation: FrameGeneration,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_impl(
            args,
            None,
            Chain::Reversed {
                prev: prev_generation,
            },
            (None, None),
            None,
            false,
            out,
        )
    }

    /// [`track_chained_into`](Self::track_chained_into) that takes each
    /// pyramid level from the caller's [`FrameLevels`] companions when one is
    /// provided at the level's size, and packs it from the level above only
    /// when none is. A frame's levels are then never built here when the
    /// producer already built them. Levels held as one byte of luma per pixel
    /// (the frame's own luma and such companions) are read in place, not
    /// copied.
    pub fn track_chained_pyramid_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        prev_levels: Option<&FrameLevels>,
        current_levels: Option<&FrameLevels>,
        prev_generation: FrameGeneration,
        current_generation: FrameGeneration,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_chained_pyramid_frames_into(
            args.into(),
            prev_levels,
            current_levels,
            prev_generation,
            current_generation,
            out,
        )
    }

    /// [`track_chained_pyramid_into`](Self::track_chained_pyramid_into) over
    /// borrowed frame views ([`SparseLucasKanadeFrames`]): frames of any pool,
    /// or read through their entry and bytes.
    pub fn track_chained_pyramid_frames_into(
        &mut self,
        args: SparseLucasKanadeFrames<'_>,
        prev_levels: Option<&FrameLevels>,
        current_levels: Option<&FrameLevels>,
        prev_generation: FrameGeneration,
        current_generation: FrameGeneration,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_impl(
            args,
            None,
            Chain::Chained {
                prev: prev_generation,
                current: current_generation,
            },
            (prev_levels, current_levels),
            None,
            true,
            out,
        )
    }

    /// [`track_into`](Self::track_into) starting each point from a guess of
    /// where it is in the current frame (OpenCV's
    /// `OPTFLOW_USE_INITIAL_FLOW`), such as a motion model's prediction.
    pub fn track_from_guesses_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        guesses: &[MotionPoint],
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        check_guesses(args.points.len(), guesses)?;
        self.track_impl(
            args.into(),
            Some(guesses),
            Chain::Untracked,
            (None, None),
            None,
            false,
            out,
        )
    }

    /// [`track_chained_pyramid_into`](Self::track_chained_pyramid_into) with
    /// each point started from its guess, as
    /// [`track_from_guesses_into`](Self::track_from_guesses_into) does. The
    /// pyramids are chained the same way.
    pub fn track_chained_pyramid_from_guesses_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        prev_levels: Option<&FrameLevels>,
        current_levels: Option<&FrameLevels>,
        prev_generation: FrameGeneration,
        current_generation: FrameGeneration,
        guesses: &[MotionPoint],
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        check_guesses(args.points.len(), guesses)?;
        self.track_impl(
            args.into(),
            Some(guesses),
            Chain::Chained {
                prev: prev_generation,
                current: current_generation,
            },
            (prev_levels, current_levels),
            None,
            true,
            out,
        )
    }

    /// [`track_chained_into`](Self::track_chained_into) with an optional
    /// pre-built half-size (`level 1`, 2×2 box-reduced) luma plane for the
    /// current frame, copied into the workspace instead of reducing level 0
    /// again. Holds no extra reference to `current_level1` after the call.
    pub fn track_chained_with_level1_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        current_level1: Option<FrameRef<'_>>,
        prev_generation: FrameGeneration,
        current_generation: FrameGeneration,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        self.track_impl(
            args.into(),
            None,
            Chain::Chained {
                prev: prev_generation,
                current: current_generation,
            },
            (None, None),
            current_level1,
            true,
            out,
        )
    }

    /// [`track_chained_with_level1_into`](Self::track_chained_with_level1_into)
    /// starting each point from `guesses`.
    #[allow(clippy::too_many_arguments)]
    pub fn track_chained_with_level1_from_guesses_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        current_level1: Option<FrameRef<'_>>,
        prev_generation: FrameGeneration,
        current_generation: FrameGeneration,
        guesses: &[MotionPoint],
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        check_guesses(args.points.len(), guesses)?;
        self.track_impl(
            args.into(),
            Some(guesses),
            Chain::Chained {
                prev: prev_generation,
                current: current_generation,
            },
            (None, None),
            current_level1,
            true,
            out,
        )
    }

    /// [`track_reversed_chained_into`](Self::track_reversed_chained_into)
    /// with each point started from its guess.
    pub fn track_reversed_chained_from_guesses_into(
        &mut self,
        args: SparseLucasKanadeArgs<'_>,
        prev_generation: FrameGeneration,
        guesses: &[MotionPoint],
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        check_guesses(args.points.len(), guesses)?;
        self.track_impl(
            args.into(),
            Some(guesses),
            Chain::Reversed {
                prev: prev_generation,
            },
            (None, None),
            None,
            false,
            out,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn track_impl(
        &mut self,
        args: SparseLucasKanadeFrames<'_>,
        guesses: Option<&[MotionPoint]>,
        chain: Chain,
        companion_levels: (Option<&FrameLevels>, Option<&FrameLevels>),
        current_level1: Option<FrameRef<'_>>,
        companions: bool,
        out: &mut Vec<SparseFlowObservation>,
    ) -> EidosResult<()> {
        let config = self.config;
        let workspace = &mut self.workspace;
        let format = args.prev.format();
        self.metrics
            .measure(format.code, FourCc::R8, CvDimensions::from(format), || {
                validate_sparse_lucas_kanade_config(config)?;
                let (prev_rows, current_rows) = luma_pair_rows_ref(
                    args.prev,
                    args.current,
                    config.luma_policy,
                    "sparse Lucas-Kanade luma source shapes differ",
                )?;
                let (width, height) = (prev_rows.width(), prev_rows.len());
                validate_flow_points(args.points, width, height)?;
                let path = luma_pair_path(prev_rows.kind(), current_rows.kind());
                let levels = pyramid_level_count(config, width, height);
                let (chain_prev, reversed) = match chain {
                    Chain::Chained { prev, .. } => (Some(prev), false),
                    Chain::Reversed { prev } => (Some(prev), true),
                    Chain::Untracked => (None, false),
                };
                let shape = |key: ChainKey| {
                    key.width == width && key.height == height && key.levels == levels
                };
                let reuse = match (chain_prev, workspace.chain) {
                    (Some(prev), Some(key)) => key.generation == prev && shape(key),
                    _ => false,
                };
                // A chained call on the pair the workspace already holds
                // (the same previous and current generations as the last
                // chained call) builds nothing.
                let same_pair = match (chain, workspace.chain) {
                    (Chain::Chained { prev, current }, Some(key)) => {
                        key.generation == current && key.prev == Some(prev) && shape(key)
                    }
                    _ => false,
                };
                let held = workspace.chain;
                workspace.chain = None;
                let mark = clock::mark();
                // A reversed call tracks the held frame: its levels are
                // swapped in and out again, so the chain is left as it was.
                let swapped = reuse && reversed;
                if swapped || same_pair {
                    if swapped {
                        workspace.swap_frames();
                    }
                    workspace.chain = held;
                } else {
                    let prev_for_build = if reuse { None } else { Some(args.prev) };
                    let chained = matches!(chain, Chain::Chained { .. });
                    workspace.build(
                        prev_for_build,
                        args.current,
                        companion_levels.0,
                        companion_levels.1,
                        current_level1,
                        levels,
                        companions,
                        chained,
                    )?;
                    workspace.chain = match chain {
                        Chain::Chained { prev, current } => Some(ChainKey {
                            generation: current,
                            prev: Some(prev),
                            width,
                            height,
                            levels,
                        }),
                        Chain::Reversed { .. } | Chain::Untracked => None,
                    };
                }
                workspace.stages.build_ns += clock::elapsed_ns(mark);
                workspace.stages.calls += 1;
                workspace.stages.points += args.points.len() as u64;
                let window = Window::new(config.window_radius as usize);
                {
                    let LucasKanadeWorkspace {
                        levels: built,
                        prev_companions,
                        current_companions,
                        patch,
                        gather,
                        #[cfg(feature = "rayon")]
                        worker_scratch,
                        stages,
                        guess_levels,
                        ..
                    } = &mut *workspace;
                    patch.resize(window.area());
                    // Each level of both frames as the points read it: in place
                    // where `build` left it so, else the packed copy.
                    let mut prev_lumas: [Option<BorrowedLuma<'_>>; MAX_LEVELS] =
                        core::array::from_fn(|_| None);
                    let mut current_lumas: [Option<BorrowedLuma<'_>>; MAX_LEVELS] =
                        core::array::from_fn(|_| None);
                    for (index, level) in built.iter().take(levels).enumerate() {
                        prev_lumas[index] = Some(side_source(
                            args.prev,
                            prev_companions,
                            index,
                            level.prev_in_place,
                            &level.prev,
                            level.width,
                            level.height,
                        )?);
                        current_lumas[index] = Some(side_source(
                            args.current,
                            current_companions,
                            index,
                            level.current_in_place,
                            &level.current,
                            level.width,
                            level.height,
                        )?);
                    }
                    let mut views = [LevelView::default(); MAX_LEVELS];
                    let views = &mut views[..levels];
                    for (index, (view, level)) in views.iter_mut().zip(built.iter()).enumerate() {
                        let prev_luma = prev_lumas[index].as_ref().expect("populated above");
                        let current_luma = current_lumas[index].as_ref().expect("populated above");
                        *view = LevelView {
                            width: level.width,
                            height: level.height,
                            prev: prev_luma.data(),
                            prev_stride: prev_luma.stride(),
                            current: current_luma.data(),
                            current_stride: current_luma.stride(),
                            lazy_derivatives: level.lazy_derivatives,
                            grad_x: &level.grad_x,
                            grad_y: &level.grad_y,
                        };
                    }
                    out.clear();
                    out.reserve(args.points.len());
                    #[cfg(feature = "rayon")]
                    let ran_parallel = {
                        let threads = rayon::current_num_threads();
                        let n = args.points.len();
                        if threads > 1 && n >= 32 {
                            use rayon::prelude::*;
                            let workers = threads.min(n / 16).max(1);
                            if workers > 1 {
                                let area = window.area();
                                if worker_scratch.len() < workers {
                                    worker_scratch.resize_with(workers, || {
                                        (
                                            Patch::default(),
                                            Gather::default(),
                                            SparseLucasKanadeStages::default(),
                                        )
                                    });
                                }
                                for (p, _, st) in &mut worker_scratch[..workers] {
                                    p.resize(area);
                                    *st = SparseLucasKanadeStages::default();
                                }
                                let chunk_size = n.div_ceil(workers);
                                let zero_obs = SparseFlowObservation {
                                    flow: FlowVector {
                                        start: MotionPoint { x: 0.0, y: 0.0 },
                                        end: MotionPoint { x: 0.0, y: 0.0 },
                                        dx: 0.0,
                                        dy: 0.0,
                                    },
                                    status: SparseFlowStatus::Pending,
                                    error: 0.0,
                                };
                                out.resize(n, zero_obs);
                                let views_ref: &[LevelView<'_>] = &*views;
                                let window_ref = &window;
                                let guess_lvls = *guess_levels;
                                out.par_chunks_mut(chunk_size)
                                    .zip(args.points.par_chunks(chunk_size))
                                    .zip(worker_scratch[..workers].par_iter_mut())
                                    .enumerate()
                                    .for_each(
                                        |(chunk_idx, ((out_chunk, pts_chunk), (p, g, st)))| {
                                            let base_idx = chunk_idx * chunk_size;
                                            if let Some(&first) = pts_chunk.first() {
                                                prefetch_point(views_ref, window_ref, first);
                                            }
                                            for (local_i, (&point, dst)) in pts_chunk
                                                .iter()
                                                .zip(out_chunk.iter_mut())
                                                .enumerate()
                                            {
                                                if let Some(&next) = pts_chunk.get(local_i + 1) {
                                                    prefetch_point(views_ref, window_ref, next);
                                                }
                                                let guess =
                                                    guesses.map(|gs| gs[base_idx + local_i]);
                                                *dst = track_point(
                                                    views_ref, p, g, st, guess_lvls, window_ref,
                                                    config, point, guess,
                                                );
                                            }
                                        },
                                    );
                                for (_, _, st) in &worker_scratch[..workers] {
                                    stages.prep_ns += st.prep_ns;
                                    stages.iterate_ns += st.iterate_ns;
                                    stages.error_ns += st.error_ns;
                                    for slot in 0..16 {
                                        stages.point_levels[slot] += st.point_levels[slot];
                                        stages.iterations[slot] += st.iterations[slot];
                                        stages.full_iterations[slot] += st.full_iterations[slot];
                                    }
                                }
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    };
                    #[cfg(not(feature = "rayon"))]
                    let ran_parallel = false;
                    if !ran_parallel {
                        if let Some(&first) = args.points.first() {
                            prefetch_point(views, &window, first);
                        }
                        for (index, &point) in args.points.iter().enumerate() {
                            if let Some(&next) = args.points.get(index + 1) {
                                prefetch_point(views, &window, next);
                            }
                            let guess = guesses.map(|guesses| guesses[index]);
                            out.push(track_point(
                                views,
                                patch,
                                gather,
                                stages,
                                *guess_levels,
                                &window,
                                config,
                                point,
                                guess,
                            ));
                        }
                    }
                }
                if swapped {
                    workspace.swap_frames();
                }
                let pixels = (width * height) as u64;
                let mut run = CvRun::new(path, CvBackendKind::Scalar);
                run.input_pixels = 2 * pixels;
                run.output_pixels = args.points.len() as u64;
                Ok(((), run))
            })
    }
}

/// Stage clocks: real under the `stage-timing` feature, zero otherwise.
#[cfg(feature = "stage-timing")]
mod clock {
    pub(super) type Mark = std::time::Instant;

    #[inline]
    pub(super) fn mark() -> Mark {
        std::time::Instant::now()
    }

    #[inline]
    pub(super) fn elapsed_ns(mark: Mark) -> u64 {
        mark.elapsed().as_nanos() as u64
    }
}

/// Stage clocks: real under the `stage-timing` feature, zero otherwise.
#[cfg(not(feature = "stage-timing"))]
mod clock {
    /// No time is kept: a zero-sized mark, so timed code reads the same in
    /// both builds.
    #[derive(Clone, Copy)]
    pub(super) struct Mark;

    #[inline]
    pub(super) fn mark() -> Mark {
        Mark
    }

    #[inline]
    pub(super) fn elapsed_ns(_mark: Mark) -> u64 {
        0
    }
}

/// OpenCV keeps a level only while both sides are at least the window size.
fn pyramid_level_count(config: SparseLucasKanadeConfig, width: usize, height: usize) -> usize {
    let window = 2 * config.window_radius as usize + 1;
    let mut levels = 1;
    let (mut w, mut h) = (width / 2, height / 2);
    while levels < (config.pyramid_levels as usize).min(MAX_LEVELS) && w >= window && h >= window {
        levels += 1;
        w /= 2;
        h /= 2;
    }
    levels
}

/// What a tracking call knows about its frames' pixels.
#[derive(Clone, Copy)]
enum Chain {
    Untracked,
    Chained {
        prev: FrameGeneration,
        current: FrameGeneration,
    },
    /// Tracks the frame the workspace holds as `current` back into the frame
    /// before it, swapping the held pyramids in place.
    Reversed {
        prev: FrameGeneration,
    },
}

/// The frame whose packed pyramid a workspace keeps as its current levels,
/// and the shape of that pyramid.
#[derive(Clone, Copy, PartialEq, Eq)]
struct ChainKey {
    generation: FrameGeneration,
    /// The generation the held previous levels were packed from, when a
    /// chained call named it.
    prev: Option<FrameGeneration>,
    width: usize,
    height: usize,
    levels: usize,
}

/// The packed pyramids of the previous and current frame and the previous
/// frame's Scharr derivatives, kept between calls.
#[derive(Default)]
pub(crate) struct LucasKanadeWorkspace {
    levels: Vec<Level>,
    prev_companions: Vec<FrameLease>,
    current_companions: Vec<FrameLease>,
    scharr: ScharrRows,
    patch: Patch,
    gather: Gather,
    #[cfg(feature = "rayon")]
    worker_scratch: Vec<(Patch, Gather, SparseLucasKanadeStages)>,
    stages: SparseLucasKanadeStages,
    /// The frame whose pyramid the current levels hold, when the caller named it.
    chain: Option<ChainKey>,
    /// See [`SparseLucasKanade::set_guess_levels`].
    guess_levels: usize,
}

/// One pyramid level, packed without row padding where the frame's own
/// level cannot be read in place.
#[derive(Default)]
struct Level {
    width: usize,
    height: usize,
    prev: Vec<u8>,
    current: Vec<u8>,
    /// The previous and current frame's level is read in place from the
    /// frame (level 0) or its pyramid companion, so `prev` / `current` hold
    /// nothing; see [`level_source`].
    prev_in_place: bool,
    current_in_place: bool,
    /// The Scharr derivatives are not stored for the level: each window's
    /// taps are computed from `prev` when it is sampled (the full-size level,
    /// where a frame's derivatives cost more than the windows that read them).
    lazy_derivatives: bool,
    /// Scharr `dx` and `dy` per pixel of `prev`, at the kernel's scale (empty
    /// when `lazy_derivatives`).
    grad_x: Vec<i16>,
    grad_y: Vec<i16>,
    /// The same for `current`, kept by a chained call so the frame needs no
    /// second Scharr pass when it becomes `prev` (or when it is tracked back
    /// by [`SparseLucasKanade::track_reversed_chained_into`]).
    cur_grad_x: Vec<i16>,
    cur_grad_y: Vec<i16>,
}

/// The previous window and its derivatives at one point and level, as
/// integers (values in [`VALUE_ONE`] units, derivatives at the Scharr scale),
/// and the residual of the current window against the values.
#[derive(Default)]
struct Patch {
    values: Vec<i16>,
    dx: Vec<i16>,
    dy: Vec<i16>,
    diff: Vec<i16>,
}

impl Patch {
    fn resize(&mut self, area: usize) {
        self.values.resize(area, 0);
        self.dx.resize(area, 0);
        self.dy.resize(area, 0);
        self.diff.resize(area, 0);
    }
}

impl LucasKanadeWorkspace {
    /// Exchanges each level's previous and current frame, pixels and
    /// gradients.
    fn swap_frames(&mut self) {
        for level in &mut self.levels {
            core::mem::swap(&mut level.prev, &mut level.current);
            core::mem::swap(&mut level.prev_in_place, &mut level.current_in_place);
            core::mem::swap(&mut level.grad_x, &mut level.cur_grad_x);
            core::mem::swap(&mut level.grad_y, &mut level.cur_grad_y);
        }
        core::mem::swap(&mut self.prev_companions, &mut self.current_companions);
    }

    /// Readies `levels` levels of both frames. Level zero is the frames'
    /// luma; each further level is the frame's pyramid companion when it has
    /// one of the right size (`companions` on), else the 2x2 area reduction
    /// of the one above (the `(a + b + c + d + 2) / 4` of
    /// `eidos_filter::ImagePyramid`, odd remainders dropped), and every
    /// level's previous-frame Scharr derivatives follow it. A level the frame
    /// holds as one byte of luma per pixel is read in place (see
    /// [`level_source`]); only the others are packed.
    #[allow(clippy::too_many_arguments)]
    fn build(
        &mut self,
        prev: Option<FrameRef<'_>>,
        current: FrameRef<'_>,
        prev_levels: Option<&FrameLevels>,
        current_levels: Option<&FrameLevels>,
        current_level1: Option<FrameRef<'_>>,
        levels: usize,
        companions: bool,
        chained: bool,
    ) -> EidosResult<()> {
        self.levels.resize_with(levels, Level::default);
        if prev.is_none() {
            // The last build's current levels are the previous frame.
            self.swap_frames();
        } else {
            self.prev_companions.clear();
            if let Some(prev_levels) = prev_levels {
                self.prev_companions
                    .extend(prev_levels.as_slice().iter().cloned());
            }
        }
        self.current_companions.clear();
        if let Some(current_levels) = current_levels {
            self.current_companions
                .extend(current_levels.as_slice().iter().cloned());
        }
        let LucasKanadeWorkspace {
            levels: packed,
            prev_companions,
            current_companions,
            scharr,
            ..
        } = self;
        for index in 0..levels {
            let (done, rest) = packed.split_at_mut(index);
            let level = &mut rest[0];
            let parent = done.last();
            match parent {
                Some(parent) => {
                    level.width = parent.width / 2;
                    level.height = parent.height / 2;
                }
                None => (level.width, level.height) = luma_size(current)?,
            }
            let size = (level.width, level.height);
            let parent_of = |side: fn(&Level) -> (&[u8], bool)| {
                parent.map(|p| {
                    let (buffer, in_place) = side(p);
                    (buffer, in_place, p.width, p.height)
                })
            };
            level.current_in_place = fill_level(
                current,
                current_companions,
                if index == 1 { current_level1 } else { None },
                index,
                companions,
                size,
                parent_of(|p| (&p.current, p.current_in_place)),
                &mut level.current,
            )?;
            if let Some(prev) = prev {
                level.prev_in_place = fill_level(
                    prev,
                    prev_companions,
                    None,
                    index,
                    companions,
                    size,
                    parent_of(|p| (&p.prev, p.prev_in_place)),
                    &mut level.prev,
                )?;
            }
            level.lazy_derivatives = true;
            if !level.lazy_derivatives {
                let Level {
                    width,
                    height,
                    prev: prev_packed,
                    current: current_packed,
                    prev_in_place,
                    current_in_place,
                    grad_x,
                    grad_y,
                    cur_grad_x,
                    cur_grad_y,
                    ..
                } = level;
                // A reused previous frame kept its gradients from the call
                // that packed it as current.
                if let Some(prev) = prev {
                    let src = side_source(
                        prev,
                        prev_companions,
                        index,
                        *prev_in_place,
                        prev_packed,
                        *width,
                        *height,
                    )?;
                    scharr_gradient(
                        src.data(),
                        src.stride(),
                        *width,
                        *height,
                        scharr,
                        grad_x,
                        grad_y,
                    );
                }
                if chained {
                    let src = side_source(
                        current,
                        current_companions,
                        index,
                        *current_in_place,
                        current_packed,
                        *width,
                        *height,
                    )?;
                    scharr_gradient(
                        src.data(),
                        src.stride(),
                        *width,
                        *height,
                        scharr,
                        cur_grad_x,
                        cur_grad_y,
                    );
                }
            }
        }
        Ok(())
    }
}

/// The most pyramid levels a call tracks on (16 levels need a frame over
/// 300,000 pixels wide at the smallest window).
const MAX_LEVELS: usize = 16;

/// One level of both frames as the tracker reads it: the pixels in place or
/// packed, and the previous frame's derivatives.
#[derive(Clone, Copy, Default)]
struct LevelView<'a> {
    width: usize,
    height: usize,
    prev: &'a [u8],
    prev_stride: usize,
    current: &'a [u8],
    current_stride: usize,
    lazy_derivatives: bool,
    grad_x: &'a [i16],
    grad_y: &'a [i16],
}

/// The frame's luma size: the rows [`pack_luma`] copies.
fn luma_size(frame: FrameRef<'_>) -> EidosResult<(usize, usize)> {
    let source = luma_source_ref(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    Ok((rows.width(), rows.len()))
}

/// Level `index` of `frame` read in place, with its stride: the frame's own
/// luma (level 0) or its pyramid companion of `width` x `height`
/// (`companions` on), when it holds one byte of luma per pixel. These are
/// the bytes [`pack_luma`] would copy.
fn level_source<'a>(
    frame: FrameRef<'a>,
    companion_levels: &'a [FrameLease],
    index: usize,
    companions: bool,
    width: usize,
    height: usize,
) -> Option<BorrowedLuma<'a>> {
    let level = if index == 0 {
        frame
    } else {
        companion_level(companion_levels, index, companions, width, height)?.into()
    };
    let luma = BorrowedLuma::from_frame_ref(level).ok()?;
    (luma.width() == width && luma.height() == height).then_some(luma)
}

/// Fills `dst` with level `index` of `frame` unless it is read in place
/// (with `companions` on, when it can be; returns whether it is): packed from
/// the frame or its companion, else reduced from `parent` (its buffer,
/// whether it is read in place, its size).
#[allow(clippy::too_many_arguments)]
fn fill_level(
    frame: FrameRef<'_>,
    companion_levels: &[FrameLease],
    provided_level1: Option<FrameRef<'_>>,
    index: usize,
    companions: bool,
    (width, height): (usize, usize),
    parent: Option<(&[u8], bool, usize, usize)>,
    dst: &mut Vec<u8>,
) -> EidosResult<bool> {
    // Only a caller that hands over the frame's own levels (`companions`)
    // promises to pass the frame again while the chain holds it.
    if companions
        && level_source(frame, companion_levels, index, companions, width, height).is_some()
    {
        return Ok(true);
    }
    if index == 1
        && let Some(half) = provided_level1
        && let Ok(luma) = BorrowedLuma::from_frame_ref(half)
        && luma.width() == width
        && luma.height() == height
    {
        dst.resize(width * height, 0);
        if luma.stride() == width {
            dst.copy_from_slice(&luma.data()[..width * height]);
        } else {
            for (y, chunk) in dst.chunks_exact_mut(width.max(1)).enumerate().take(height) {
                chunk.copy_from_slice(luma.line(y));
            }
        }
        return Ok(false);
    }
    match (
        companion_level(companion_levels, index, companions, width, height),
        parent,
    ) {
        (_, None) => {
            pack_luma(frame, dst)?;
        }
        (Some(companion), Some(_)) => {
            pack_luma(companion.into(), dst)?;
        }
        (None, Some((packed, in_place, parent_width, parent_height))) => {
            let src = side_source(
                frame,
                companion_levels,
                index - 1,
                in_place,
                packed,
                parent_width,
                parent_height,
            )?;
            reduce_2x2(src.data(), src.stride(), dst, width, height);
        }
    }
    Ok(false)
}

/// Level `index` of one frame as [`build`](LucasKanadeWorkspace::build)
/// left it: in place in `frame`, else `packed` (stride `width`).
fn side_source<'a>(
    frame: FrameRef<'a>,
    companion_levels: &'a [FrameLease],
    index: usize,
    in_place: bool,
    packed: &'a [u8],
    width: usize,
    height: usize,
) -> EidosResult<BorrowedLuma<'a>> {
    if !in_place {
        return BorrowedLuma::tight_grey(packed, width, height);
    }
    // A level read in place came from a companion, so it is looked up
    // with companions on, whatever this call's setting.
    level_source(frame, companion_levels, index, true, width, height).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "a pyramid level read in place is no longer attached to its frame",
        },
    )
}

/// Pyramid level `index` when the producer attached it at `width` x `height`
/// (`companions` on): a companion is read in place, with no reduction.
fn companion_level(
    companion_levels: &[FrameLease],
    index: usize,
    companions: bool,
    width: usize,
    height: usize,
) -> Option<&FrameLease> {
    if !companions {
        return None;
    }
    let companion = companion_levels.get(index.checked_sub(1)?)?;
    (frame_size(companion) == (width as u32, height as u32)).then_some(companion)
}

/// Copies a luma frame's visible pixels into `dst`, row after row.
fn pack_luma(frame: FrameRef<'_>, dst: &mut Vec<u8>) -> EidosResult<(usize, usize)> {
    let source = luma_source_ref(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let (width, height) = (rows.width(), rows.len());
    dst.resize(width * height, 0);
    for (y, chunk) in dst.chunks_exact_mut(width.max(1)).enumerate().take(height) {
        rows.row(y)?.copy_luma_to(chunk)?;
    }
    Ok((width, height))
}

/// The 2x2 area reduction of a level with rows `src_stride` apart into a
/// packed `dst_width` x `dst_height` one: `(a + b + c + d + 2) / 4` per output.
fn reduce_2x2(
    src: &[u8],
    src_stride: usize,
    dst: &mut Vec<u8>,
    dst_width: usize,
    dst_height: usize,
) {
    dst.resize(dst_width * dst_height, 0);
    #[cfg(feature = "rayon")]
    if dst_height >= 64 && dst_width > 0 && rayon::current_num_threads() > 1 {
        use rayon::prelude::*;
        dst[..dst_width * dst_height]
            .par_chunks_exact_mut(dst_width)
            .enumerate()
            .for_each(|(y, out)| {
                let top = &src[2 * y * src_stride..][..2 * dst_width];
                let bottom = &src[(2 * y + 1) * src_stride..][..2 * dst_width];
                kernel::reduce_row(top, bottom, out);
            });
        return;
    }
    for (y, out) in dst
        .chunks_exact_mut(dst_width.max(1))
        .enumerate()
        .take(dst_height)
    {
        let top = &src[2 * y * src_stride..][..2 * dst_width];
        let bottom = &src[(2 * y + 1) * src_stride..][..2 * dst_width];
        kernel::reduce_row(top, bottom, out);
    }
}

/// Reflect-101 index into `0..len` (`-1` reads 1, `len` reads `len - 2`).
#[inline]
fn reflect101(index: isize, len: usize) -> usize {
    let len = len as isize;
    if len == 1 {
        return 0;
    }
    let mut index = index;
    if index < 0 {
        index = -index;
    }
    if index >= len {
        index = 2 * len - 2 - index;
    }
    index.clamp(0, len - 1) as usize
}

/// OpenCV's `calcScharrDeriv`: `[3, 10, 3]` smoothing across the
/// `[-1, 0, 1]` difference, reflect-101 at the borders. `dx` and `dy` are
/// written as two planes.
fn scharr_gradient(
    src: &[u8],
    stride: usize,
    width: usize,
    height: usize,
    rows: &mut ScharrRows,
    dx_plane: &mut Vec<i16>,
    dy_plane: &mut Vec<i16>,
) {
    dx_plane.resize(width * height, 0);
    dy_plane.resize(width * height, 0);
    if width == 0 || height == 0 {
        return;
    }
    let ScharrRows { smooth, diff } = rows;
    smooth.resize(width, 0);
    diff.resize(width, 0);
    for y in 0..height {
        let above = &src[reflect101(y as isize - 1, height) * stride..][..width];
        let row = &src[y * stride..][..width];
        let below = &src[reflect101(y as isize + 1, height) * stride..][..width];
        kernel::scharr_vertical(above, row, below, smooth, diff);
        let out_x = &mut dx_plane[y * width..][..width];
        let out_y = &mut dy_plane[y * width..][..width];
        // The first and last columns mirror their neighbour; the interior
        // reads its two neighbours directly.
        let edge = |x: usize| -> (i16, i16) {
            let left = reflect101(x as isize - 1, width);
            let right = reflect101(x as isize + 1, width);
            let dx = smooth[right] - smooth[left];
            let dy = 3 * (diff[left] + diff[right]) + 10 * diff[x];
            (dx, dy)
        };
        if width < 3 {
            for x in 0..width {
                (out_x[x], out_y[x]) = edge(x);
            }
            continue;
        }
        (out_x[0], out_y[0]) = edge(0);
        (out_x[width - 1], out_y[width - 1]) = edge(width - 1);
        kernel::scharr_horizontal(smooth, diff, out_x, out_y);
    }
}

/// The rows of the Scharr pass: the vertical smoothing and difference of
/// one row of the level.
#[derive(Default)]
struct ScharrRows {
    smooth: Vec<i16>,
    diff: Vec<i16>,
}

/// A square window of `2 * radius + 1` pixels around a point.
struct Window {
    size: usize,
    half: f32,
}

impl Window {
    fn new(radius: usize) -> Self {
        Self {
            size: 2 * radius + 1,
            half: radius as f32,
        }
    }

    fn area(&self) -> usize {
        self.size * self.size
    }
}

/// Bilinear weights of a sub-pixel offset at 14 bits (OpenCV's `W_BITS`):
/// the four sum to [`WEIGHT_ONE`].
#[derive(Clone, Copy)]
struct Bilinear {
    w00: i32,
    w01: i32,
    w10: i32,
    w11: i32,
}

const WEIGHT_BITS: u32 = 14;
const WEIGHT_ONE: i32 = 1 << WEIGHT_BITS;
/// Patch values keep five fractional bits, so a weighted pixel sum shifts
/// right by `WEIGHT_BITS - 5` (a grey level is [`VALUE_ONE`] units).
const VALUE_SHIFT: u32 = WEIGHT_BITS - 5;
const VALUE_ONE: f32 = (1 << 5) as f32;

impl Bilinear {
    fn new(ax: f32, ay: f32) -> Self {
        let fx = ((ax * WEIGHT_ONE as f32).round() as i32).clamp(0, WEIGHT_ONE);
        let fy = ((ay * WEIGHT_ONE as f32).round() as i32).clamp(0, WEIGHT_ONE);
        let round = |v: i32| (v + (1 << (WEIGHT_BITS - 1))) >> WEIGHT_BITS;
        let w00 = round((WEIGHT_ONE - fx) * (WEIGHT_ONE - fy));
        let w01 = round(fx * (WEIGHT_ONE - fy));
        let w10 = round((WEIGHT_ONE - fx) * fy);
        Self {
            w00,
            w01,
            w10,
            w11: WEIGHT_ONE - w00 - w01 - w10,
        }
    }
}

/// Whether the window whose top-left pixel is `(x, y)` has its bilinear
/// neighbours inside a `width` x `height` level.
#[inline]
fn window_inside(x: isize, y: isize, size: usize, width: usize, height: usize) -> bool {
    x >= 0 && y >= 0 && x as usize + size < width && y as usize + size < height
}

/// OpenCV drops a window whose top-left pixel is more than a window
/// outside the level.
#[inline]
fn window_lost(x: isize, y: isize, size: usize, width: usize, height: usize) -> bool {
    x < -(size as isize) || y < -(size as isize) || x >= width as isize || y >= height as isize
}

/// A weighted sum of `WEIGHT_BITS`-scaled derivative taps, rounded to the
/// derivative scale.
#[inline]
fn round_weights(acc: i32) -> i32 {
    (acc + (1 << (WEIGHT_BITS - 1))) >> WEIGHT_BITS
}

/// A weighted sum of pixel taps, rounded to [`VALUE_ONE`] units.
#[inline]
fn round_values(acc: i32) -> i32 {
    (acc + (1 << (VALUE_SHIFT - 1))) >> VALUE_SHIFT
}

/// Index of a derivative tap outside its level: it reads zero.
const OUTSIDE: usize = usize::MAX;

/// Scratch for windows that reach outside their level. Their taps are
/// gathered once into contiguous rows (pixels reflected at the border,
/// derivatives zero outside, as OpenCV pads its pyramids), so the window
/// kernels read them exactly as they read windows inside the level.
#[derive(Default)]
struct Gather {
    pixel_cols: Vec<usize>,
    pixel_rows: Vec<usize>,
    deriv_cols: Vec<usize>,
    deriv_rows: Vec<usize>,
    prev_values: Vec<u8>,
    prev_dx: Vec<i16>,
    prev_dy: Vec<i16>,
    current_values: Vec<u8>,
    /// A window's Scharr taps and their row and column passes (see
    /// [`window_derivatives`]).
    patch_pixels: Vec<u8>,
    tile_smooth: Vec<i16>,
    tile_diff: Vec<i16>,
    tile_dx: Vec<i16>,
    tile_dy: Vec<i16>,
}

/// The reflect-101 source index of each of `count` taps from `start`.
fn pixel_axis(start: isize, count: usize, len: usize, out: &mut Vec<usize>) {
    out.clear();
    out.extend((0..count).map(|i| reflect101(start + i as isize, len)));
}

/// The source index of each of `count` derivative taps from `start`, or
/// [`OUTSIDE`].
fn derivative_axis(start: isize, count: usize, len: usize, out: &mut Vec<usize>) {
    out.clear();
    out.extend((0..count).map(|i| {
        let p = start + i as isize;
        if p < 0 || p as usize >= len {
            OUTSIDE
        } else {
            p as usize
        }
    }));
}

/// Gathers the pixel taps `rows` x `cols` of an image with rows `stride`
/// apart.
fn gather_pixels(src: &[u8], stride: usize, cols: &[usize], rows: &[usize], dst: &mut Vec<u8>) {
    let n = cols.len();
    dst.resize(n * rows.len(), 0);
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    neon::gather_rows_u8(src, stride, cols, rows, dst);
    #[cfg(not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )))]
    for (r, &y) in rows.iter().enumerate() {
        kernel::gather_row_u8(&src[y * stride..], cols, &mut dst[r * n..][..n]);
    }
}

/// Gathers the derivative taps `rows` x `cols`, zero where [`OUTSIDE`].
fn gather_derivatives(
    src: &[i16],
    width: usize,
    cols: &[usize],
    rows: &[usize],
    dst: &mut Vec<i16>,
) {
    let n = cols.len();
    dst.resize(n * rows.len(), 0);
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    neon::gather_rows_i16(src, width, cols, rows, dst);
    #[cfg(not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )))]
    for (r, &y) in rows.iter().enumerate() {
        let out = &mut dst[r * n..][..n];
        if y == OUTSIDE {
            out.fill(0);
            continue;
        }
        kernel::gather_row_i16(&src[y * width..][..width], cols, out);
    }
}

/// Samples the previous window and its derivatives with top-left at `x0`
/// (sub-pixel), returning the spatial gradient matrix `(a11, a12, a22)` at
/// OpenCV's scale.
fn sample_prev_patch(
    level: &LevelView<'_>,
    window: &Window,
    x0: isize,
    y0: isize,
    weights: Bilinear,
    gather: &mut Gather,
    patch: &mut Patch,
) -> (f32, f32, f32) {
    let (width, height, size) = (level.width, level.height, window.size);
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if size == 21
        && level.lazy_derivatives
        && x0 >= 1
        && y0 >= 1
        && (x0 as usize + 22) < width
        && (y0 as usize + 22) < height
        && let Some((xx, xy, yy)) = x86::prepare_window_21(
            level.prev,
            level.prev_stride,
            (y0 as usize - 1) * level.prev_stride + (x0 as usize - 1),
            weights,
            &mut patch.values,
            &mut patch.dx,
            &mut patch.dy,
        )
    {
        return (
            xx as f32 * GRADIENT_SCALE,
            xy as f32 * GRADIENT_SCALE,
            yy as f32 * GRADIENT_SCALE,
        );
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if size == 21
        && level.lazy_derivatives
        && x0 >= 1
        && y0 >= 1
        && (x0 as usize + 22) < width
        && (y0 as usize + 22) < height
    {
        let origin = (y0 as usize - 1) * level.prev_stride + (x0 as usize - 1);
        let (xx, xy, yy) = neon::prepare_window_21(
            level.prev,
            level.prev_stride,
            origin,
            weights,
            &mut patch.values,
            &mut patch.dx,
            &mut patch.dy,
        );
        return (
            xx as f32 * GRADIENT_SCALE,
            xy as f32 * GRADIENT_SCALE,
            yy as f32 * GRADIENT_SCALE,
        );
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if size == 15
        && level.lazy_derivatives
        && x0 >= 1
        && y0 >= 1
        && (x0 as usize + 16) < width
        && (y0 as usize + 16) < height
    {
        let origin = (y0 as usize - 1) * level.prev_stride + (x0 as usize - 1);
        let (xx, xy, yy) = neon::prepare_window_15(
            level.prev,
            level.prev_stride,
            origin,
            weights,
            &mut patch.values,
            &mut patch.dx,
            &mut patch.dy,
        );
        return (
            xx as f32 * GRADIENT_SCALE,
            xy as f32 * GRADIENT_SCALE,
            yy as f32 * GRADIENT_SCALE,
        );
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if size == 11
        && level.lazy_derivatives
        && x0 >= 1
        && y0 >= 1
        && (x0 as usize + 12) < width
        && (y0 as usize + 12) < height
    {
        let origin = (y0 as usize - 1) * level.prev_stride + (x0 as usize - 1);
        let (xx, xy, yy) = neon::prepare_window_11(
            level.prev,
            level.prev_stride,
            origin,
            weights,
            &mut patch.values,
            &mut patch.dx,
            &mut patch.dy,
        );
        return (
            xx as f32 * GRADIENT_SCALE,
            xy as f32 * GRADIENT_SCALE,
            yy as f32 * GRADIENT_SCALE,
        );
    }
    let taps = size + 1;
    let inside = window_inside(x0, y0, size, width, height);
    let (values, stride, origin) = if inside {
        let stride = level.prev_stride;
        (level.prev, stride, y0 as usize * stride + x0 as usize)
    } else {
        pixel_axis(x0, taps, width, &mut gather.pixel_cols);
        pixel_axis(y0, taps, height, &mut gather.pixel_rows);
        gather_pixels(
            level.prev,
            level.prev_stride,
            &gather.pixel_cols,
            &gather.pixel_rows,
            &mut gather.prev_values,
        );
        (&gather.prev_values[..], taps, 0)
    };
    kernel::interp_window_pixels(values, stride, origin, size, weights, &mut patch.values);
    if level.lazy_derivatives {
        window_derivatives(level, x0, y0, taps, gather);
        let tile_stride = taps + 2;
        kernel::interp_window_planes(
            &gather.tile_dx,
            tile_stride,
            1,
            size,
            weights,
            &mut patch.dx,
        );
        kernel::interp_window_planes(
            &gather.tile_dy,
            tile_stride,
            1,
            size,
            weights,
            &mut patch.dy,
        );
    } else {
        if inside {
            let origin = y0 as usize * width + x0 as usize;
            kernel::interp_window_planes(level.grad_x, width, origin, size, weights, &mut patch.dx);
            kernel::interp_window_planes(level.grad_y, width, origin, size, weights, &mut patch.dy);
        } else {
            derivative_axis(x0, taps, width, &mut gather.deriv_cols);
            derivative_axis(y0, taps, height, &mut gather.deriv_rows);
            gather_derivatives(
                level.grad_x,
                width,
                &gather.deriv_cols,
                &gather.deriv_rows,
                &mut gather.prev_dx,
            );
            gather_derivatives(
                level.grad_y,
                width,
                &gather.deriv_cols,
                &gather.deriv_rows,
                &mut gather.prev_dy,
            );
            kernel::interp_window_planes(&gather.prev_dx, taps, 0, size, weights, &mut patch.dx);
            kernel::interp_window_planes(&gather.prev_dy, taps, 0, size, weights, &mut patch.dy);
        }
    }
    let (xx, xy, yy) = kernel::gram(&patch.dx, &patch.dy);
    (
        xx as f32 * GRADIENT_SCALE,
        xy as f32 * GRADIENT_SCALE,
        yy as f32 * GRADIENT_SCALE,
    )
}

/// The Scharr derivatives of the `taps` x `taps` window taps with top-left
/// `(x0, y0)` in `level.prev`, into `gather.tile_dx` and `gather.tile_dy`
/// (row-major, stride `taps`). These are the values [`scharr_gradient`]
/// gives the level, computed for the window alone: the window's pixels with
/// one more row and column each side (reflected at the border, as the
/// level's pixels are), then the same two passes. A tap outside the level
/// reads zero, as [`derivative_axis`] has it.
fn window_derivatives(
    level: &LevelView<'_>,
    x0: isize,
    y0: isize,
    taps: usize,
    gather: &mut Gather,
) {
    let (width, height) = (level.width, level.height);
    let n = taps + 2;
    let inside =
        x0 >= 1 && y0 >= 1 && (x0 as usize + taps) < width && (y0 as usize + taps) < height;
    let Gather {
        pixel_cols,
        pixel_rows,
        patch_pixels,
        tile_smooth,
        tile_diff,
        tile_dx,
        tile_dy,
        ..
    } = gather;
    let (src, stride, origin) = if inside {
        let stride = level.prev_stride;
        (
            level.prev,
            stride,
            (y0 as usize - 1) * stride + x0 as usize - 1,
        )
    } else {
        pixel_axis(x0 - 1, n, width, pixel_cols);
        pixel_axis(y0 - 1, n, height, pixel_rows);
        gather_pixels(
            level.prev,
            level.prev_stride,
            pixel_cols,
            pixel_rows,
            patch_pixels,
        );
        (&patch_pixels[..], n, 0)
    };
    tile_smooth.resize(n, 0);
    tile_diff.resize(n, 0);
    tile_dx.resize(taps * n, 0);
    tile_dy.resize(taps * n, 0);
    for r in 0..taps {
        let above = &src[origin + r * stride..][..n];
        let row = &src[origin + (r + 1) * stride..][..n];
        let below = &src[origin + (r + 2) * stride..][..n];
        kernel::scharr_vertical(above, row, below, tile_smooth, tile_diff);
        let row_dx = &mut tile_dx[r * n..][..n];
        let row_dy = &mut tile_dy[r * n..][..n];
        kernel::scharr_horizontal(tile_smooth, tile_diff, row_dx, row_dy);
    }
    if !inside {
        for r in 0..taps {
            let y = y0 + r as isize;
            for c in 0..taps {
                let x = x0 + c as isize;
                if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                    tile_dx[r * n + c + 1] = 0;
                    tile_dy[r * n + c + 1] = 0;
                }
            }
        }
    }
}

/// Fused residual + `(diff . dx, diff . dy)` for the current window at `(x0, y0)`.
fn fill_difference_dot2(
    level: &LevelView<'_>,
    window: &Window,
    x0: isize,
    y0: isize,
    weights: Bilinear,
    gather: &mut Gather,
    patch: &mut Patch,
) -> (i64, i64) {
    let (width, height, size) = (level.width, level.height, window.size);
    let taps = size + 1;
    let (image, stride, origin) = if window_inside(x0, y0, size, width, height) {
        let stride = level.current_stride;
        (level.current, stride, y0 as usize * stride + x0 as usize)
    } else {
        pixel_axis(x0, taps, width, &mut gather.pixel_cols);
        pixel_axis(y0, taps, height, &mut gather.pixel_rows);
        gather_pixels(
            level.current,
            level.current_stride,
            &gather.pixel_cols,
            &gather.pixel_rows,
            &mut gather.current_values,
        );
        (&gather.current_values[..], taps, 0)
    };
    kernel::difference_dot2(
        image,
        stride,
        origin,
        size,
        weights,
        &patch.values,
        &patch.dx,
        &patch.dy,
        &mut patch.diff,
    )
}

/// Fused residual + sum of absolute values for the current window at `(x0, y0)`.
fn fill_difference_abs_sum(
    level: &LevelView<'_>,
    window: &Window,
    x0: isize,
    y0: isize,
    weights: Bilinear,
    gather: &mut Gather,
    patch: &mut Patch,
) -> i64 {
    let (width, height, size) = (level.width, level.height, window.size);
    let taps = size + 1;
    let (image, stride, origin) = if window_inside(x0, y0, size, width, height) {
        let stride = level.current_stride;
        (level.current, stride, y0 as usize * stride + x0 as usize)
    } else {
        pixel_axis(x0, taps, width, &mut gather.pixel_cols);
        pixel_axis(y0, taps, height, &mut gather.pixel_rows);
        gather_pixels(
            level.current,
            level.current_stride,
            &gather.pixel_cols,
            &gather.pixel_rows,
            &mut gather.current_values,
        );
        (&gather.current_values[..], taps, 0)
    };
    kernel::difference_abs_sum(
        image,
        stride,
        origin,
        size,
        weights,
        &patch.values,
        &mut patch.diff,
    )
}

/// Starts loading the cache line at `p`. A hint only: it never faults and
/// changes no result. On AArch64 it is a `prfm`, which does not hold up the
/// pipeline, so a point's window rows miss in parallel.
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[inline(always)]
#[allow(unsafe_code)]
fn prefetch(p: *const u8) {
    // SAFETY: `prfm` only hints the cache; it reads and writes no memory
    // architecturally and cannot fault.
    unsafe {
        core::arch::asm!(
            "prfm pldl1keep, [{0}]",
            in(reg) p,
            options(nostack, preserves_flags, readonly)
        );
    }
}

/// Starts loading the cache line at `p`: Zicbop's `prefetch.r` (encoded as
/// the `ori x0` hint it is, so a core without Zicbop runs it as a no-op).
/// A hint only: it never faults and changes no result. Written, untested on
/// board.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[inline(always)]
#[allow(unsafe_code)]
fn prefetch(p: *const u8) {
    // SAFETY: `ori x0, rs1, 1` writes no register (x0) and touches no
    // memory architecturally; with Zicbop it is `prefetch.r 0(rs1)`.
    unsafe {
        core::arch::asm!(
            "ori x0, {0}, 1",
            in(reg) p,
            options(nostack, preserves_flags, readonly)
        );
    }
}

/// No prefetch on this build.
#[cfg(not(any(
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "rvv", target_arch = "riscv64")
)))]
#[inline(always)]
fn prefetch(_p: *const u8) {}

/// Starts loading the windows of `point` on every level: each level's
/// previous and current taps, row by row (the first and last byte of each
/// row, so two cache lines per row and array), so that the point finds them
/// cached. The windows start where the point starts without a guess; a
/// prefetch that misses its window only costs a load.
fn prefetch_point(levels: &[LevelView<'_>], window: &Window, point: MotionPoint) {
    let (size, half) = (window.size, window.half);
    for (level_index, level) in levels.iter().enumerate() {
        if level.width == 0 || level.height == 0 {
            continue;
        }
        let scale = 1.0 / (1u32 << level_index) as f32;
        let x0 = (point.x * scale - half).floor() as isize;
        let y0 = (point.y * scale - half).floor() as isize;
        let x_first = x0.clamp(0, level.width as isize - 1) as usize;
        let x_last = (x0 + size as isize).clamp(0, level.width as isize - 1) as usize;
        for row in 0..=size {
            let y = (y0 + row as isize).clamp(0, level.height as isize - 1) as usize;
            for x in [x_first, x_last] {
                prefetch(level.prev[y * level.prev_stride + x..].as_ptr());
                prefetch(level.current[y * level.current_stride + x..].as_ptr());
                if !level.lazy_derivatives {
                    let index = y * level.width + x;
                    prefetch(level.grad_x[index..].as_ptr().cast());
                    prefetch(level.grad_y[index..].as_ptr().cast());
                }
            }
        }
    }
}

/// Integer top-left pixel and bilinear weights of a sub-pixel top-left.
#[inline]
fn split_point(x: f32, y: f32) -> (isize, isize, Bilinear) {
    let (fx, fy) = (x.floor(), y.floor());
    (fx as isize, fy as isize, Bilinear::new(x - fx, y - fy))
}

#[allow(clippy::too_many_arguments)]
fn track_point(
    levels: &[LevelView<'_>],
    patch: &mut Patch,
    gather: &mut Gather,
    stages: &mut SparseLucasKanadeStages,
    guess_levels: usize,
    window: &Window,
    config: SparseLucasKanadeConfig,
    point: MotionPoint,
    guess: Option<MotionPoint>,
) -> SparseFlowObservation {
    let half = window.half;
    let area = window.area() as f32;
    let epsilon_squared = config.epsilon * config.epsilon;
    let top = match (guess, guess_levels) {
        (Some(_), n) if n > 0 => (levels.len() - 1).min(n - 1),
        _ => levels.len() - 1,
    };
    let top_scale = 1.0 / (1u32 << top) as f32;
    let start = guess.unwrap_or(point);
    // The window centre in the current image, in the level's pixels.
    let (mut next_x, mut next_y) = (start.x * top_scale, start.y * top_scale);
    let mut status = SparseFlowStatus::Tracked;
    let mut error = 0.0;
    for level_index in (0..=top).rev() {
        let level = &levels[level_index];
        if level_index != top {
            next_x *= 2.0;
            next_y *= 2.0;
        }
        let scale = 1.0 / (1u32 << level_index) as f32;
        let (prev_x, prev_y) = (point.x * scale - half, point.y * scale - half);
        let (px, py, prev_weights) = split_point(prev_x, prev_y);
        if window_lost(px, py, window.size, level.width, level.height) {
            if level_index == 0 {
                status = SparseFlowStatus::OutOfBounds;
            }
            continue;
        }
        let mark = clock::mark();
        let (a11, a12, a22) = sample_prev_patch(level, window, px, py, prev_weights, gather, patch);
        stages.prep_ns += clock::elapsed_ns(mark);
        let determinant = a11 * a22 - a12 * a12;
        let min_eigenvalue =
            (a22 + a11 - ((a11 - a22) * (a11 - a22) + 4.0 * a12 * a12).sqrt()) / (2.0 * area);
        if min_eigenvalue < config.min_eigenvalue || determinant < f32::EPSILON {
            if level_index == 0 {
                status = SparseFlowStatus::LowTexture;
            }
            continue;
        }
        let inverse = 1.0 / determinant;
        let (mut x, mut y) = (next_x - half, next_y - half);
        let mut previous_step = (0.0f32, 0.0f32);
        let iterate_mark = clock::mark();
        let mut used = 0u64;
        for iteration in 0..config.max_iterations {
            used += 1;
            let (nx, ny, weights) = split_point(x, y);
            if window_lost(nx, ny, window.size, level.width, level.height) {
                if level_index == 0 {
                    status = SparseFlowStatus::OutOfBounds;
                }
                break;
            }
            let (d1, d2) = fill_difference_dot2(level, window, nx, ny, weights, gather, patch);
            let (b1, b2) = (d1 as f32 * GRADIENT_SCALE, d2 as f32 * GRADIENT_SCALE);
            let step = (
                (a12 * b2 - a22 * b1) * inverse,
                (a12 * b1 - a11 * b2) * inverse,
            );
            x += step.0;
            y += step.1;
            if step.0 * step.0 + step.1 * step.1 <= epsilon_squared {
                break;
            }
            if iteration > 0
                && (step.0 + previous_step.0).abs() < 0.01
                && (step.1 + previous_step.1).abs() < 0.01
            {
                x -= step.0 * 0.5;
                y -= step.1 * 0.5;
                break;
            }
            previous_step = step;
        }
        stages.iterate_ns += clock::elapsed_ns(iterate_mark);
        let slot = level_index.min(15);
        stages.point_levels[slot] += 1;
        stages.iterations[slot] += used;
        if used == u64::from(config.max_iterations) {
            stages.full_iterations[slot] += 1;
        }
        next_x = x + half;
        next_y = y + half;
        if level_index == 0 && status == SparseFlowStatus::Tracked {
            let (nx, ny, weights) = split_point(x, y);
            if window_lost(nx, ny, window.size, level.width, level.height) {
                status = SparseFlowStatus::OutOfBounds;
            } else {
                let mark = clock::mark();
                let abs_err =
                    fill_difference_abs_sum(level, window, nx, ny, weights, gather, patch);
                error = abs_err as f32 / VALUE_ONE / area;
                stages.error_ns += clock::elapsed_ns(mark);
            }
        }
    }
    if status == SparseFlowStatus::Tracked && !(next_x.is_finite() && next_y.is_finite()) {
        status = SparseFlowStatus::NotConverged;
    }
    if status != SparseFlowStatus::Tracked {
        error = 0.0;
    }
    let end = MotionPoint {
        x: next_x,
        y: next_y,
    };
    SparseFlowObservation {
        flow: FlowVector {
            start: point,
            end,
            dx: end.x - point.x,
            dy: end.y - point.y,
        },
        status,
        error,
    }
}

eidos_core::impl_cv_instrumented_op!(
    SparseLucasKanade,
    CvOperationId::MotionSparseLucasKanade,
    paths = SPARSE_LUCAS_KANADE_PATHS
);
