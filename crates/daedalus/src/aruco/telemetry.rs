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

use daedalus::runtime::ExecutionContext;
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
    /// runs only with `stage-timing`.
    #[inline(always)]
    pub(crate) fn record(
        &mut self,
        ctx: &ExecutionContext,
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
        ctx: &ExecutionContext,
        start: CallStart,
        name: &'static str,
        frame: Option<&FrameLease>,
        report: StageReport,
    ) {
        use core::time::Duration;
        use daedalus::runtime::CustomMetricValue;
        use eidos_aruco::StageEntry;
        use eidos_core::stage_timing::{FrameKey, instant_ns};

        let elapsed = start.elapsed();
        self.scratch.observe(report.scratch_capacity);
        let entry = StageEntry {
            name,
            start_ns: instant_ns(start),
            ns: elapsed.as_nanos().min(u128::from(u64::MAX)) as u64,
            sub: report.sub,
            bytes: report.bytes,
            scratch: self.scratch,
            copies: report.copies,
        };
        let mut json = String::with_capacity(512);
        json.push('{');
        if let Some(frame) = frame {
            eidos_aruco::stage_record::write_key_json(&FrameKey::of(frame), &mut json);
            json.push(',');
        }
        json.push_str("\"stage\":");
        entry.write_json(&mut json);
        json.push('}');
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) {
            ctx.record_metric("eidos.stage", CustomMetricValue::Json(value));
        }
        ctx.duration_metric(format!("eidos.{name}.total"), elapsed);
        for (sub, ns) in entry.sub.parts() {
            ctx.duration_metric(format!("eidos.{name}.{sub}"), Duration::from_nanos(ns));
        }
        ctx.bytes_metric(format!("eidos.{name}.read_bytes"), entry.bytes.read);
        ctx.bytes_metric(format!("eidos.{name}.written_bytes"), entry.bytes.written);
        ctx.bytes_metric(
            format!("eidos.{name}.scratch_bytes"),
            entry.bytes.scratch_in_use,
        );
        ctx.bytes_metric(
            format!("eidos.{name}.scratch_capacity"),
            entry.scratch.capacity_bytes as u64,
        );
        ctx.increment_metric(
            format!("eidos.{name}.scratch_growths"),
            u64::from(entry.scratch.grew),
        );
        if entry.copies.count > 0 {
            ctx.increment_metric("eidos.copies", entry.copies.count);
            ctx.bytes_metric("eidos.copy_bytes", entry.copies.bytes);
            ctx.duration_metric("eidos.copy", Duration::from_nanos(entry.copies.ns));
        }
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
