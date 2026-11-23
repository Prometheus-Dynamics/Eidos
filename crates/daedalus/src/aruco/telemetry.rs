//! Stage records of the ArUco nodes as Daedalus node telemetry, with the
//! `stage-timing` feature.
//!
//! Each node records, through `ExecutionContext::record_metric` (custom
//! node metrics, kept by the executor at every `MetricsLevel` but `Off`;
//! run at `MetricsLevel::Detailed` to get the node's `handler_duration`
//! next to them):
//!
//! - `eidos.stage` (`Json`): the node's [`eidos_aruco::StageEntry`] as in
//!   the bench JSONL, plus `seq`/`ts_ns`/`ts_clock` for nodes with a frame
//!   input (the frame's `FrameLease` metadata);
//! - `eidos.<stage>.total` and `eidos.<stage>.<sub-step>` (`Duration`);
//! - `eidos.<stage>.read_bytes`, `written_bytes`, `scratch_bytes`,
//!   `scratch_capacity` (`Bytes`) and `eidos.<stage>.scratch_growths`
//!   (`Counter`, 1 when this call grew the node's scratch);
//! - `eidos.copies` (`Counter`), `eidos.copy_bytes` (`Bytes`) and
//!   `eidos.copy` (`Duration`) when the node made a frame or plane copy (a
//!   pyramid level it downscaled because the frame had no companion).
//!
//! The values are per call, so a tick's `ExecutionTelemetry` holds one
//! frame's. Without the feature every call here compiles to nothing and the
//! nodes record nothing (and allocate nothing for it).

use daedalus_cpu_author::Ctx;
use eidos_aruco::{StageBytes, StageSub};
use eidos_core::FrameLease;
use eidos_core::stage_timing::CopyStats;

/// What a node's stage did in one call, built only with `stage-timing`.
#[cfg_attr(not(feature = "stage-timing"), allow(dead_code))]
pub(crate) struct StageReport {
    pub(crate) sub: StageSub,
    pub(crate) bytes: StageBytes,
    pub(crate) scratch_capacity: usize,
    pub(crate) copies: CopyStats,
}

impl StageReport {
    pub(crate) fn new(sub: StageSub, bytes: StageBytes, scratch_capacity: usize) -> Self {
        Self {
            sub,
            bytes,
            scratch_capacity,
            copies: CopyStats::default(),
        }
    }
}

/// Per-node telemetry state: scratch reuse across calls. Zero-sized
/// without `stage-timing`.
#[derive(Default)]
pub struct NodeTelemetry {
    #[cfg(feature = "stage-timing")]
    scratch: eidos_core::stage_timing::ScratchUse,
}

/// Start of a timed call: an instant with `stage-timing`, nothing without.
#[cfg(feature = "stage-timing")]
pub(crate) type CallStart = eidos_core::time::Instant;
/// Nothing to remember without `stage-timing`.
#[cfg(not(feature = "stage-timing"))]
#[derive(Clone, Copy)]
pub(crate) struct CallStart;

impl NodeTelemetry {
    #[inline(always)]
    pub(crate) fn start(&self) -> CallStart {
        #[cfg(feature = "stage-timing")]
        {
            eidos_core::time::Instant::now()
        }
        #[cfg(not(feature = "stage-timing"))]
        CallStart
    }

    /// Records the call that began at `start` as stage `name`; `report`
    /// runs only with `stage-timing`. Custom node metrics are pending B10 on
    /// Daedalus `next`, so this is currently a no-op sink.
    #[inline(always)]
    pub(crate) fn record(
        &mut self,
        ctx: &Ctx,
        start: CallStart,
        name: &'static str,
        frame: Option<&FrameLease>,
        report: impl FnOnce() -> StageReport,
    ) {
        #[cfg(feature = "stage-timing")]
        self.record_timed(ctx, start, name, frame, report());
        #[cfg(not(feature = "stage-timing"))]
        {
            let _ = (ctx, start, name, frame, report);
        }
    }

    #[cfg(feature = "stage-timing")]
    fn record_timed(
        &mut self,
        ctx: &Ctx,
        start: CallStart,
        name: &'static str,
        frame: Option<&FrameLease>,
        report: StageReport,
    ) {
        // Custom per-node metrics (`record_metric`) are not yet available on
        // Daedalus `next` (pending B10/G7); observe scratch reuse and drop.
        self.scratch.observe(report.scratch_capacity);
        let _ = (ctx, start, name, frame, report);
    }
}

/// Pixels of `frame`'s visible plane (one byte each for luma).
#[cfg_attr(not(feature = "stage-timing"), allow(dead_code))]
pub(crate) fn plane_pixels(frame: &FrameLease) -> u64 {
    let (width, height) = crate::support::frame_size(frame);
    u64::from(width) * u64::from(height)
}

/// Plane bytes a 3x3-mean bit-grid sample of a marker of `marker_size`
/// bits (plus a one-cell border) loads.
#[cfg_attr(not(feature = "stage-timing"), allow(dead_code))]
pub(crate) fn grid_loads(marker_size: u8) -> u64 {
    let cells = u64::from(marker_size) + 2;
    cells * cells * 9
}
