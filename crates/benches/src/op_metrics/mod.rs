//! Per-op work metrics (`docs/op-metrics.md`): one case per registry op,
//! run through the support-matrix runners at a given size, with region
//! markers that the counting tools key on.
//!
//! A measurement runs a case three times in one process: once with one
//! iteration to warm it (lazy tables, scratch growth, CPU detection), then
//! inside [`region_a`] with one iteration and inside [`region_b`] with two.
//! Region B minus region A is exactly one steady-state iteration: the setup
//! (frame fixtures, destinations, op construction) and the op instance's
//! first call (its scratch growth) are the same in both and cancel. The host bench reads
//! its hardware counters and the counting allocator around the regions;
//! callgrind collects only inside them (`--toggle-collect`), and the qemu
//! trace counter (`qemu_icount`) counts the guest instructions between
//! [`op_metrics_mark_begin`] and [`op_metrics_mark_end`].
//!
//! The analytic floor of a case is the bytes a single pass over the frame
//! must move: the input bytes the path reads per pixel plus the output bytes
//! it writes per pixel, as the op's own path declaration states them
//! (`CvPathDeclaration::io_shape`).

use std::hint::black_box;

use eidos_core::{CvPathKind, FourCc};

use crate::{
    BenchFrameSize, BenchInputFixture, SupportMatrixRow, run_support_row, support_matrix_rows,
    with_input_fixture,
};

/// The standard sizes of the op tables.
pub const STANDARD_SIZES: [BenchFrameSize; 3] = [
    BenchFrameSize {
        width: 1280,
        height: 800,
    },
    BenchFrameSize {
        width: 1920,
        height: 1080,
    },
    BenchFrameSize {
        width: 3840,
        height: 2160,
    },
];

mod custom;
pub use custom::{CustomCase, CustomRun, custom_cases};

/// What runs a case: a support-matrix row (the op's native path) or a
/// custom runner.
#[derive(Clone, Debug)]
pub enum CaseKind {
    Support(SupportMatrixRow),
    Custom(CustomRun),
}

/// One op to measure.
#[derive(Clone, Debug)]
pub struct OpCase {
    /// `crate.operation`, the registry id without its `eidos.` prefix.
    pub id: String,
    pub input: String,
    pub output: String,
    /// Input bytes read per pixel by one pass (the path's declared shape).
    pub reads_per_px: u8,
    /// Output bytes written per pixel by one pass.
    pub writes_per_px: u8,
    pub kind: CaseKind,
}

impl OpCase {
    /// The analytic floor in bytes for one pass at `size`: input bytes read
    /// plus output bytes written, per the path's declared I/O shape.
    pub fn floor_bytes(&self, size: BenchFrameSize) -> u64 {
        size.pixels() as u64 * (u64::from(self.reads_per_px) + u64::from(self.writes_per_px))
    }

    /// Runs the case with `iterations` iterations (setup included), on the
    /// gradient fixture for support rows. Returns a checksum.
    pub fn run(&self, size: BenchFrameSize, iterations: u64) -> Result<u64, String> {
        match &self.kind {
            CaseKind::Support(row) => with_input_fixture(BenchInputFixture::Gradient, || {
                run_support_row(row, size, iterations)
            })
            .map(|report| report.measurement.iterations)
            .map_err(|e| format!("{e:?}")),
            CaseKind::Custom(run) => run(size, iterations),
        }
    }
}

fn fourcc_text(fourcc: FourCc) -> String {
    fourcc.to_string().trim_end().to_owned()
}

/// Input formats in order of preference for an op's representative row:
/// the luma plane first (the detector path's input), then packed colour.
const FORMAT_PREFERENCE: [FourCc; 6] = [
    FourCc::GREY,
    FourCc::R8,
    FourCc::RG24,
    FourCc::RGBA,
    FourCc::YUYV,
    FourCc::RGGB,
];

fn format_rank(fourcc: FourCc) -> usize {
    FORMAT_PREFERENCE
        .iter()
        .position(|f| *f == fourcc)
        .unwrap_or(FORMAT_PREFERENCE.len())
}

/// Catalogue rows the support matrix does not benchmark but whose runner
/// works: the contour analysis ops (on the runner's synthetic contours),
/// which carry the polygon, perimeter and hull kernels.
const EXTRA_ROWS: [(&str, &str); 11] = [
    ("contour", "measure_contours"),
    ("contour", "filter_contours"),
    ("contour", "select_largest_contour"),
    ("contour", "rank_contours"),
    ("contour", "analyze_contours"),
    ("contour", "convex_hull"),
    ("contour", "convexity_defects"),
    ("contour", "enclosing_circle"),
    ("contour", "simplify_contours"),
    ("contour", "extract_quads"),
    ("contour", "shape_matching"),
];

/// One case per benchmarkable support-matrix op (its native path, on the
/// preferred input format; ties keep the catalogue order), then the custom
/// cases.
pub fn op_cases() -> Vec<OpCase> {
    let mut rows: Vec<(String, SupportMatrixRow)> = Vec::new();
    for row in support_matrix_rows() {
        if !row.benchmarkable && !EXTRA_ROWS.contains(&(row.crate_name, row.operation)) {
            continue;
        }
        let id = format!("{}.{}", row.crate_name, row.operation);
        let rank = |r: &SupportMatrixRow| {
            (
                r.path_kind != CvPathKind::Native,
                format_rank(r.input_format),
                r.output_format != r.input_format,
            )
        };
        match rows.iter_mut().find(|(i, _)| *i == id) {
            Some((_, old)) if rank(&row) < rank(old) => *old = row,
            Some(_) => {}
            None => rows.push((id, row)),
        }
    }
    let mut cases: Vec<OpCase> = rows
        .into_iter()
        .map(|(id, row)| OpCase {
            id,
            input: fourcc_text(row.input_format),
            output: fourcc_text(row.output_format),
            reads_per_px: row.input_reads_per_pixel,
            writes_per_px: row.output_writes_per_pixel,
            kind: CaseKind::Support(row),
        })
        .collect();
    for custom in custom_cases() {
        cases.push(OpCase {
            id: custom.id.to_owned(),
            input: custom.input.to_owned(),
            output: custom.output.to_owned(),
            reads_per_px: custom.reads_per_px,
            writes_per_px: custom.writes_per_px,
            kind: CaseKind::Custom(custom.run),
        });
    }
    cases
}

/// Start marker of a counted region (the qemu trace counter keys on its
/// symbol). Never inlined, and different from [`op_metrics_mark_end`] so the
/// linker cannot fold the two.
#[inline(never)]
pub fn op_metrics_mark_begin(region: u32) {
    black_box(region ^ 0xB0B0);
}

/// End marker of a counted region.
#[inline(never)]
pub fn op_metrics_mark_end(region: u32) {
    black_box(region.wrapping_mul(0xE0E1));
}

/// Region A (the setup and one iteration): the baseline the counting tools
/// subtract.
#[inline(never)]
pub fn region_a(f: &mut dyn FnMut()) {
    op_metrics_mark_begin(1);
    f();
    op_metrics_mark_end(1);
}

/// Region B (the setup and two iterations).
#[inline(never)]
pub fn region_b(f: &mut dyn FnMut()) {
    op_metrics_mark_begin(2);
    f();
    op_metrics_mark_end(2);
}

/// Parses `WxH`.
pub fn parse_size(text: &str) -> Option<BenchFrameSize> {
    let (w, h) = text.split_once('x')?;
    Some(BenchFrameSize {
        width: w.trim().parse().ok()?,
        height: h.trim().parse().ok()?,
    })
}
