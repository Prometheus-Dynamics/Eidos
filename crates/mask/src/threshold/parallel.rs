//! Rayon routes of the local-window thresholds.
//!
//! The serial window routes stream one set of column sums down the frame.
//! When the automatic scheduler prefers Rayon, derived luma is decoded once
//! into an op-owned plane and every row-executor task slides its own sums
//! down its band (see [`window_threshold_parallel`] and
//! [`ParallelWindowStats`]). Sums are exact integers, so the output is
//! the serial route's. Task buffers are op-owned and reused across calls.

use eidos_core::{EidosResult, FrameLease};
use eidos_frame::derived_luma::DerivedLumaPlane;
use eidos_frame::row_execution::RowExecutionWorkHint;
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::window_stats::{self, ParallelWindowStats};
use eidos_frame::worker_scratch::WorkerScratchPool;
use eidos_frame::{LumaRows, LumaSourceKind};
use eidos_scratch::ScratchDiagnostics;

use super::baseline::{WindowRule, window_threshold_parallel};

/// Op-owned state of the Rayon window-threshold routes.
#[derive(Default)]
pub(crate) struct ParallelWindow {
    luma: DerivedLumaPlane,
    planes: WorkerScratchPool<Vec<u8>>,
    stats: ParallelWindowStats,
}

impl ParallelWindow {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// `diagnostics` plus the decoded plane and the retained task buffers.
    pub(crate) fn add_to(&self, mut diagnostics: ScratchDiagnostics) -> ScratchDiagnostics {
        let bytes = self.capacity_bytes();
        diagnostics.live_bytes = diagnostics.live_bytes.saturating_add(bytes);
        diagnostics.capacity_bytes = diagnostics.capacity_bytes.saturating_add(bytes);
        diagnostics.peak_capacity_bytes = diagnostics.peak_capacity_bytes.saturating_add(bytes);
        diagnostics
    }

    /// Bytes of the decoded plane and the retained task buffers.
    fn capacity_bytes(&self) -> usize {
        self.luma.capacity_bytes()
            + self.planes.retained_bytes(Vec::capacity)
            + self.stats.capacity_bytes()
    }

    /// Whether the automatic scheduler runs `src` on Rayon.
    pub(crate) fn applies(src: LumaRows<'_>) -> bool {
        row_execution::auto_prefers_rayon(src.len(), src.width().saturating_mul(src.len()))
    }

    /// The box (`binomial` false) or radius-3 binomial window threshold, or
    /// `None` when the scheduler would stay serial.
    pub(crate) fn threshold<R: WindowRule + Sync>(
        &mut self,
        rule: R,
        radius: usize,
        binomial: bool,
        src: LumaRows<'_>,
        dst: &mut FrameLease,
    ) -> EidosResult<Option<ExecutionSummary>> {
        // The binomial rows rebuild their planes per row and gain less than
        // the decode pass costs on the CM5 (0.6x); derived sources keep the
        // serial rings there.
        let hint = if binomial {
            RowExecutionWorkHint::LightNative
        } else {
            RowExecutionWorkHint::Balanced
        };
        let derived = !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12);
        if !Self::applies(src) || (derived && !DerivedLumaPlane::applies(src, hint)) {
            return Ok(None);
        }
        let mut executor = self.luma.decode(src, hint)?;
        let rows = self.luma.rows_or(src)?;
        executor.merge(window_threshold_parallel(
            rule,
            radius,
            binomial,
            rows,
            dst,
            &self.planes,
        )?);
        Ok(Some(executor))
    }

    /// The window-statistics (sum and sum of squares) threshold over a box
    /// of `radius`, or `None` when the scheduler would stay serial or the
    /// sums do not fit.
    pub(crate) fn stats<R: window_stats::WindowRule + Sync>(
        &mut self,
        rule: R,
        radius: usize,
        src: LumaRows<'_>,
        dst: &mut FrameLease,
    ) -> EidosResult<Option<ExecutionSummary>> {
        self.stats.run(rule, radius, src, dst)
    }
}

/// Validates a full-frame threshold call as the serial routes do and, when
/// the automatic scheduler prefers Rayon, hands its luma rows and mask to
/// `route`. `None` leaves the call to the serial route.
pub(crate) fn try_parallel(
    args: &mut crate::ThresholdArgs<'_>,
    route: impl FnOnce(LumaRows<'_>, &mut FrameLease) -> EidosResult<Option<ExecutionSummary>>,
) -> EidosResult<Option<ExecutionSummary>> {
    let source = eidos_frame::luma_source(args.src, eidos_frame::LumaPolicy::PreferNative)?;
    eidos_frame::validate_same_dimensions(args.src, args.dst.as_frame())?;
    eidos_frame::validate_mask_dst(args.dst)?;
    eidos_frame::validate_no_alias_if_required(args.src, args.dst.as_frame())?;
    eidos_frame::validate_writable(args.dst.as_frame_mut())?;
    let rows = source.rows()?;
    let shape = args.dst.as_frame().plane_shape(0)?;
    if rows.len() != shape.height
        || rows.width() != shape.row_bytes
        || !ParallelWindow::applies(rows)
    {
        return Ok(None);
    }
    route(rows, args.dst.as_frame_mut())
}
