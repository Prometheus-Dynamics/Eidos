//! Per-stage records of the ArUco/AprilTag stages: sub-step times, bytes
//! touched, scratch reuse and copies, keyed by the frame's sequence number
//! and sensor timestamp.
//!
//! The sub-step times come from the `stage-timing` feature (it turns on
//! `eidos-mask/stage-timing` and `eidos-contour/stage-timing` as well); a
//! build without it reports them as zero and its stage code carries no
//! timer. Everything else in a record (stage totals measured by the caller,
//! bytes, scratch, copies) is computed from the stages' outputs and
//! capacities after the call, in any build.
//!
//! Times are nanoseconds; instants are raw `CLOCK_MONOTONIC` nanoseconds
//! ([`eidos_core::stage_timing::monotonic_ns`]), the clock of Styx's hop
//! records. [`FrameStageRecord::write_json`] writes the JSONL line format
//! documented in `docs/stage-timing.md`.

use core::fmt::Write as _;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use eidos_contour::RunQuadsSubstageNs;
use eidos_core::stage_timing::{CopyStats, FrameKey, ScratchUse};
use eidos_mask::AdaptiveMeanThresholdDiagnostics;

/// Lap clock of this crate's sub-step timers (`stage-timing`).
#[cfg(feature = "stage-timing")]
pub(crate) type StageClock = eidos_core::stage_timing::LapClock;
#[cfg(not(feature = "stage-timing"))]
pub(crate) type StageClock = eidos_core::stage_timing::NoLapClock;

/// Whether this build has the ArUco sub-step timers (`stage-timing`).
pub const STAGE_TIMING: bool = cfg!(feature = "stage-timing");

/// Mask prep sub-steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskSubstageNs {
    /// Box filter, vertical part: column sums (first rows and sliding).
    pub box_columns: u64,
    /// Horizontal box sums and threshold of each row, plus run building
    /// when `fused`.
    pub threshold: u64,
    /// Run building as a pass of its own; zero when `fused`.
    pub runs: u64,
    /// The row kernel builds the runs while it thresholds.
    pub fused: bool,
}

impl MaskSubstageNs {
    pub fn from_diagnostics(diagnostics: AdaptiveMeanThresholdDiagnostics) -> Self {
        let ns = |value: u128| value.min(u128::from(u64::MAX)) as u64;
        Self {
            box_columns: ns(diagnostics
                .column_init_ns
                .saturating_add(diagnostics.column_update_ns)),
            threshold: ns(diagnostics.threshold_rows_ns),
            runs: ns(diagnostics.runs_ns),
            fused: diagnostics.threshold_runs_fused,
        }
    }
}

/// Decode sub-steps of [`crate::QuadDetectionDecoder`] (the default
/// `Mean3x3Otsu` sampler; other samplers report sampling and lookup
/// together in `sample`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecodeSubstageNs {
    /// Winding check and 3x3-mean grid sampling.
    pub sample: u64,
    /// Otsu level of the grid and the dark-border gate.
    pub otsu: u64,
    /// Payload key and dictionary lookup.
    pub bit_match: u64,
    /// Corner refinement, resampling and second decode of weak decodes.
    pub weak_refine: u64,
    /// Rejection bookkeeping, built-in validation (when on) and the output.
    pub emit: u64,
}

/// Corner refinement sub-steps of [`crate::CornerRefiner`], over both
/// passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefineSubstageNs {
    /// Edge profiles along the side normals: bilinear samples and the step
    /// search.
    pub edges: u64,
    /// Line fits through the edge points.
    pub fit: u64,
    /// Corner intersections and their distance checks.
    pub intersect: u64,
    /// Corners refined (four per quad whose first pass succeeded).
    pub corners: u64,
    /// Plane bytes loaded by the profile samples (four per bilinear sample).
    pub sample_loads: u64,
}

/// Sub-steps of one stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StageSub {
    #[default]
    None,
    Mask(MaskSubstageNs),
    Quads(RunQuadsSubstageNs),
    Decode(DecodeSubstageNs),
    Refine(RefineSubstageNs),
}

/// Bytes a stage touched in one call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageBytes {
    /// Plane bytes read: the whole plane for full passes, the bytes loaded
    /// by the samples for sparse ones (overlapping loads counted each time).
    pub read: u64,
    /// Output bytes written (runs, quads, detections, corners, planes).
    pub written: u64,
    /// Scratch bytes in use during the call.
    pub scratch_in_use: u64,
}

/// One stage of one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageEntry {
    pub name: &'static str,
    /// Start, raw `CLOCK_MONOTONIC` ns.
    pub start_ns: u64,
    /// Wall time of the call.
    pub ns: u64,
    pub sub: StageSub,
    pub bytes: StageBytes,
    pub scratch: ScratchUse,
    /// Frame or plane copies the stage made (a software pyramid level, ...).
    pub copies: CopyStats,
}

/// Every stage of one frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameStageRecord {
    /// Index of the frame in its source (video file, stream).
    pub frame: u64,
    pub key: FrameKey,
    pub start_ns: u64,
    pub end_ns: u64,
    pub stages: Vec<StageEntry>,
}

/// Version of the JSON record layout.
pub const STAGE_RECORD_VERSION: u32 = 1;

impl StageSub {
    /// `(name, ns)` of every sub-step, in pipeline order.
    pub fn parts(&self) -> Vec<(&'static str, u64)> {
        match *self {
            Self::None => Vec::new(),
            Self::Mask(m) => vec![
                ("box", m.box_columns),
                ("threshold", m.threshold),
                ("runs", m.runs),
            ],
            Self::Quads(q) => vec![
                ("join", q.join),
                ("bounds", q.bounds),
                ("paint", q.paint),
                ("trace", q.trace),
                ("dp", q.douglas_peucker),
                ("hull", q.hull_fallback),
                ("extract", q.extract),
            ],
            Self::Decode(d) => vec![
                ("sample", d.sample),
                ("otsu", d.otsu),
                ("match", d.bit_match),
                ("weak_refine", d.weak_refine),
                ("emit", d.emit),
            ],
            Self::Refine(r) => vec![
                ("edges", r.edges),
                ("fit", r.fit),
                ("intersect", r.intersect),
            ],
        }
    }
}

impl StageEntry {
    /// Appends this entry as a JSON object.
    pub fn write_json(&self, out: &mut String) {
        let _ = write!(
            out,
            "{{\"name\":\"{}\",\"t0_ns\":{},\"ns\":{}",
            self.name, self.start_ns, self.ns
        );
        // Without the timers the sub-steps are all zero: leave them out.
        let parts = if STAGE_TIMING {
            self.sub.parts()
        } else {
            Vec::new()
        };
        if !parts.is_empty() {
            out.push_str(",\"sub\":{");
            for (k, (name, ns)) in parts.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                let _ = write!(out, "\"{name}\":{ns}");
            }
            out.push('}');
        }
        match self.sub {
            StageSub::Mask(m) if STAGE_TIMING => {
                let _ = write!(out, ",\"fused_threshold_runs\":{}", m.fused);
            }
            StageSub::Refine(r) if STAGE_TIMING => {
                let _ = write!(out, ",\"corners\":{}", r.corners);
            }
            _ => {}
        }
        let _ = write!(
            out,
            ",\"read_bytes\":{},\"written_bytes\":{},\"scratch_bytes\":{},\"scratch_capacity\":{},\"scratch_growths\":{},\"scratch_grew\":{}",
            self.bytes.read,
            self.bytes.written,
            self.bytes.scratch_in_use,
            self.scratch.capacity_bytes,
            self.scratch.growths,
            self.scratch.grew
        );
        if self.copies.count > 0 {
            let _ = write!(
                out,
                ",\"copies\":{},\"copy_bytes\":{},\"copy_ns\":{}",
                self.copies.count, self.copies.bytes, self.copies.ns
            );
        }
        out.push('}');
    }
}

/// Appends the join key fields (`"seq":..,"ts_ns":..,"ts_clock":..`).
pub fn write_key_json(key: &FrameKey, out: &mut String) {
    match key.sequence {
        Some(seq) => {
            let _ = write!(out, "\"seq\":{seq}");
        }
        None => out.push_str("\"seq\":null"),
    }
    let _ = write!(out, ",\"ts_ns\":{}", key.timestamp_ns);
    match key.clock {
        Some(clock) => {
            let _ = write!(out, ",\"ts_clock\":\"{clock}\"");
        }
        None => out.push_str(",\"ts_clock\":null"),
    }
}

impl FrameStageRecord {
    /// Copies of every stage, summed.
    pub fn copies(&self) -> CopyStats {
        let mut total = CopyStats::default();
        for stage in &self.stages {
            total.merge(stage.copies);
        }
        total
    }

    /// Appends this record as one JSON line (no trailing newline).
    pub fn write_json(&self, out: &mut String) {
        let _ = write!(
            out,
            "{{\"v\":{STAGE_RECORD_VERSION},\"src\":\"eidos\",\"frame\":{},",
            self.frame
        );
        write_key_json(&self.key, out);
        let _ = write!(
            out,
            ",\"t0_ns\":{},\"t1_ns\":{},\"stage_timing\":{},\"stages\":[",
            self.start_ns, self.end_ns, STAGE_TIMING
        );
        for (k, stage) in self.stages.iter().enumerate() {
            if k > 0 {
                out.push(',');
            }
            stage.write_json(out);
        }
        let copies = self.copies();
        let _ = write!(
            out,
            "],\"copies\":{{\"count\":{},\"bytes\":{},\"ns\":{}}}}}",
            copies.count, copies.bytes, copies.ns
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_json_has_the_join_key_and_every_sub_step() {
        let record = FrameStageRecord {
            frame: 3,
            key: FrameKey {
                sequence: Some(41),
                timestamp_ns: 123,
                clock: Some("monotonic"),
            },
            start_ns: 10,
            end_ns: 20,
            stages: vec![
                StageEntry {
                    name: "mask",
                    ns: 5,
                    sub: StageSub::Mask(MaskSubstageNs {
                        box_columns: 1,
                        threshold: 4,
                        runs: 0,
                        fused: true,
                    }),
                    ..StageEntry::default()
                },
                StageEntry {
                    name: "pyramid",
                    copies: CopyStats {
                        count: 1,
                        bytes: 64,
                        ns: 2,
                    },
                    ..StageEntry::default()
                },
            ],
        };
        let mut line = String::new();
        record.write_json(&mut line);
        assert!(line.starts_with("{\"v\":1,\"src\":\"eidos\",\"frame\":3,\"seq\":41,\"ts_ns\":123,\"ts_clock\":\"monotonic\""));
        if STAGE_TIMING {
            assert!(line.contains("\"sub\":{\"box\":1,\"threshold\":4,\"runs\":0}"));
            assert!(line.contains("\"fused_threshold_runs\":true"));
        } else {
            assert!(!line.contains("\"sub\""));
        }
        assert!(line.ends_with("\"copies\":{\"count\":1,\"bytes\":64,\"ns\":2}}"));
        // Balanced braces and brackets: a well-formed object.
        let depth = line.chars().fold(0i32, |depth, c| match c {
            '{' | '[' => depth + 1,
            '}' | ']' => depth - 1,
            _ => depth,
        });
        assert_eq!(depth, 0);
    }
}
