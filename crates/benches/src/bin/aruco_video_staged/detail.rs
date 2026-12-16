//! `--stage-detail`: per-frame stage records (sub-steps, bytes, scratch,
//! copies) written as JSONL and summarised as p50/p99.
//!
//! The sub-step times need the `stage-timing` feature; without it the
//! records carry the stage totals, bytes, scratch and copies only.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufWriter, Write};

use eidos_aruco::{FrameStageRecord, STAGE_TIMING, StageEntry};

/// Sample values of one series, in nanoseconds or bytes.
#[derive(Default)]
struct Series(Vec<u64>);

impl Series {
    fn push(&mut self, value: u64) {
        self.0.push(value);
    }

    /// `(p50, p99, mean)` after sorting.
    fn summary(&mut self) -> (u64, u64, f64) {
        if self.0.is_empty() {
            return (0, 0, 0.0);
        }
        self.0.sort_unstable();
        let at = |q: f64| self.0[((self.0.len() - 1) as f64 * q).round() as usize];
        let mean = self.0.iter().map(|v| *v as f64).sum::<f64>() / self.0.len() as f64;
        (at(0.5), at(0.99), mean)
    }
}

#[derive(Default)]
struct StageStats {
    ns: Series,
    sub: BTreeMap<&'static str, (usize, Series)>,
    read: Series,
    written: Series,
    scratch_in_use: Series,
    scratch_capacity: usize,
    scratch_growths: u64,
    /// Growths after the first frame (steady-state reuse misses).
    late_growths: u64,
    copies: u64,
    copy_bytes: u64,
    copy_ns: Series,
    corners: u64,
}

/// Stage records of every frame: written to JSONL (first run) and
/// summarised (every run).
pub(crate) struct StageDetail {
    out: BufWriter<fs::File>,
    line: String,
    order: Vec<&'static str>,
    stages: BTreeMap<&'static str, StageStats>,
    frame_ns: Series,
    frame_copies: Series,
    frames: usize,
}

impl StageDetail {
    pub fn create(path: &std::path::Path) -> std::io::Result<Self> {
        Ok(Self {
            out: BufWriter::new(fs::File::create(path)?),
            line: String::with_capacity(4096),
            order: Vec::new(),
            stages: BTreeMap::new(),
            frame_ns: Series::default(),
            frame_copies: Series::default(),
            frames: 0,
        })
    }

    /// Adds one frame; `write` puts it in the JSONL file.
    pub fn push(&mut self, record: &FrameStageRecord, write: bool) -> std::io::Result<()> {
        if write {
            self.line.clear();
            record.write_json(&mut self.line);
            self.line.push('\n');
            self.out.write_all(self.line.as_bytes())?;
        }
        let first = self.frames == 0;
        self.frames += 1;
        self.frame_ns
            .push(record.end_ns.saturating_sub(record.start_ns));
        self.frame_copies.push(record.copies().count);
        for stage in &record.stages {
            self.push_stage(stage, first);
        }
        Ok(())
    }

    fn push_stage(&mut self, stage: &StageEntry, first: bool) {
        if !self.order.contains(&stage.name) {
            self.order.push(stage.name);
        }
        let stats = self.stages.entry(stage.name).or_default();
        stats.ns.push(stage.ns);
        let parts = if STAGE_TIMING {
            stage.sub.parts()
        } else {
            Vec::new()
        };
        for (k, (name, ns)) in parts.into_iter().enumerate() {
            let entry = stats
                .sub
                .entry(name)
                .or_insert_with(|| (k, Series::default()));
            entry.1.push(ns);
        }
        stats.read.push(stage.bytes.read);
        stats.written.push(stage.bytes.written);
        stats.scratch_in_use.push(stage.bytes.scratch_in_use);
        stats.scratch_capacity = stage.scratch.capacity_bytes;
        stats.scratch_growths = stage.scratch.growths;
        if stage.scratch.grew && !first {
            stats.late_growths += 1;
        }
        stats.copies += stage.copies.count;
        stats.copy_bytes += stage.copies.bytes;
        if stage.copies.count > 0 {
            stats.copy_ns.push(stage.copies.ns);
        }
        if let eidos_aruco::StageSub::Refine(refine) = stage.sub {
            stats.corners += refine.corners;
        }
    }

    pub fn finish(mut self, path: &std::path::Path) -> std::io::Result<()> {
        self.out.flush()?;
        let us = |ns: u64| ns as f64 / 1e3;
        println!(
            "stage_detail: {} frames, records in {}{}",
            self.frames,
            path.display(),
            if STAGE_TIMING {
                ""
            } else {
                " (built without stage-timing: no sub-steps)"
            }
        );
        println!(
            "  {:<22} {:>9} {:>9} {:>9}   {:>10} {:>10} {:>10} {:>11} {:>7}",
            "us per frame",
            "p50",
            "p99",
            "mean",
            "read B",
            "written B",
            "scratch B",
            "capacity B",
            "growths"
        );
        let (p50, p99, mean) = self.frame_ns.summary();
        println!(
            "  {:<22} {:>9.1} {:>9.1} {:>9.1}",
            "frame (stages)",
            us(p50),
            us(p99),
            mean / 1e3
        );
        for name in self.order.clone() {
            let Some(stats) = self.stages.get_mut(name) else {
                continue;
            };
            let (p50, p99, mean) = stats.ns.summary();
            let (_, _, read) = stats.read.summary();
            let (_, _, written) = stats.written.summary();
            let (_, _, scratch) = stats.scratch_in_use.summary();
            println!(
                "  {:<22} {:>9.1} {:>9.1} {:>9.1}   {:>10.0} {:>10.0} {:>10.0} {:>11} {:>7}",
                name,
                us(p50),
                us(p99),
                mean / 1e3,
                read,
                written,
                scratch,
                stats.scratch_capacity,
                format!("{}/{}", stats.scratch_growths, stats.late_growths)
            );
            let mut sub: Vec<_> = stats.sub.iter_mut().collect();
            sub.sort_by_key(|(_, (k, _))| *k);
            for (sub_name, (_, series)) in sub {
                let (p50, p99, mean) = series.summary();
                println!(
                    "    {:<20} {:>9.1} {:>9.1} {:>9.1}",
                    sub_name,
                    us(p50),
                    us(p99),
                    mean / 1e3
                );
            }
            if stats.corners > 0 {
                let total: f64 = stats.ns.0.iter().map(|v| *v as f64).sum();
                println!(
                    "    {:<20} {:>9.3} us per corner ({} corners)",
                    "per_corner",
                    total / stats.corners as f64 / 1e3,
                    stats.corners
                );
            }
            if stats.copies > 0 {
                let (p50, p99, _) = stats.copy_ns.summary();
                println!(
                    "    {:<20} {} copies, {} bytes, p50 {:.1} p99 {:.1} us",
                    "copies",
                    stats.copies,
                    stats.copy_bytes,
                    us(p50),
                    us(p99)
                );
            }
        }
        let (copies_p50, copies_p99, copies_mean) = self.frame_copies.summary();
        println!(
            "  copies per frame: p50 {copies_p50} p99 {copies_p99} mean {copies_mean:.2} (growths: total/after the first frame)"
        );
        Ok(())
    }
}
