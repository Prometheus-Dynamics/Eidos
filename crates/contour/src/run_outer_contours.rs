//! Candidate-source contours traced straight from foreground runs.
//!
//! The runs of a [`CompactRunImage`] are joined into 8-connected components
//! by union-find on runs, each component's bounding box is built from its
//! runs, and only the components whose box passes the size gate are traced.
//! Their runs are painted into a one-bit-per-pixel plane (no byte mask and no
//! label map), and the tracer follows the Suzuki-Abe rules of the byte-mask
//! path on that plane, so every traced contour has exactly the points that
//! path emits. Any foreground 8-neighbour of a traced pixel belongs to the
//! same component, so painting only the surviving components is enough.

use crate::find_contours::push_traced_frame_points;
use crate::{Contour, ContourMeasurement, PointI, RectI, RunQuadsSubstageNs};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_mask::{CompactRunImage, RowRun};

mod proposal;
#[cfg(test)]
use proposal::WalkAll;
pub(crate) use proposal::{ComponentSink, Decision, RunComponent};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

/// Suzuki-Abe neighbour order, y down: E, SE, S, SW, W, NW, N, NE.
const DIRECTIONS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
const WEST: usize = 4;

/// Gate applied before a component is traced: its bounding box (each side
/// and the larger one), and with `solid_max_side` its holes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RunComponentGate {
    pub(crate) min_width: u32,
    pub(crate) min_height: u32,
    /// When non-zero, a component without holes is traced only while its
    /// larger bounding-box side is below this.
    pub(crate) solid_max_side: u32,
    /// Smallest larger bounding-box side of a traced component.
    pub(crate) min_side: u32,
}

/// A component's bounding box and hole count as its runs join.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(align(8))]
struct RunBounds {
    /// The least column, the bit complement of the column past the greatest,
    /// the least row and the complement of the greatest: every side grows by
    /// a minimum, four lanes of one vector.
    sides: [u16; 4],
    /// Pairs of 8-adjacent runs in neighbouring rows less runs of the
    /// component: the component's union of closed pixel squares is
    /// homotopic to that run graph (runs of one row never touch, and runs
    /// two rows apart never meet), so it encloses `excess + 1` holes.
    excess: i32,
}

impl Default for RunBounds {
    /// The bounds of no run yet.
    fn default() -> Self {
        Self {
            sides: [u16::MAX; 4],
            excess: 0,
        }
    }
}

impl RunBounds {
    fn merge(&mut self, other: &Self) {
        self.include(other.sides);
        self.excess += other.excess;
    }

    /// Grows the box to hold the box `sides`.
    #[inline(always)]
    fn include(&mut self, sides: [u16; 4]) {
        for (side, other) in self.sides.iter_mut().zip(sides) {
            *side = (*side).min(other);
        }
    }

    #[inline(always)]
    fn min_x(&self) -> u16 {
        self.sides[0]
    }

    #[inline(always)]
    fn max_x(&self) -> u16 {
        (!self.sides[1]).wrapping_sub(1)
    }

    #[inline(always)]
    fn min_y(&self) -> u16 {
        self.sides[2]
    }

    #[inline(always)]
    fn max_y(&self) -> u16 {
        !self.sides[3]
    }

    fn has_hole(&self) -> bool {
        self.excess >= 0
    }

    /// The bounding box width and height.
    #[inline(always)]
    fn size(&self) -> (u32, u32) {
        (
            u32::from(self.max_x())
                .wrapping_sub(u32::from(self.min_x()))
                .wrapping_add(1),
            u32::from(self.max_y())
                .wrapping_sub(u32::from(self.min_y()))
                .wrapping_add(1),
        )
    }

    /// The bounding box as a `RectI`.
    #[inline(always)]
    fn rect(&self) -> RectI {
        let (width, height) = self.size();
        RectI {
            x: i32::from(self.min_x()),
            y: i32::from(self.min_y()),
            width,
            height,
        }
    }

    /// Adds a run of sides `sides` ([`SidesOfRow`]), `excess` links more than
    /// the one run joining it to the set.
    #[inline(always)]
    fn add_run(&mut self, sides: u64, excess: i32) {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        // One minimum of four lanes: as four `min`s the compiler takes the
        // word apart again and builds the vector lane by lane.
        #[allow(unsafe_code)]
        // SAFETY: NEON is baseline on aarch64, and the load and the store
        // are the four `u16`s of `self.sides`.
        unsafe {
            use core::arch::aarch64::{vcreate_u64, vld1_u16, vmin_u16, vreinterpret_u16_u64};
            let sides = vreinterpret_u16_u64(vcreate_u64(sides));
            let least = vmin_u16(vld1_u16(self.sides.as_ptr()), sides);
            core::arch::aarch64::vst1_u16(self.sides.as_mut_ptr(), least);
        }
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        #[allow(unsafe_code)]
        // SAFETY: a `u64` is four `u16`s, all of whose bits are free.
        self.include(unsafe { core::mem::transmute::<u64, [u16; 4]>(sides) });
        self.excess += excess;
    }
}

/// The [`RunBounds::sides`] of one row's runs: a run's two columns and what
/// is the same for the whole row, in one word.
#[derive(Clone, Copy)]
struct SidesOfRow(u64);

impl SidesOfRow {
    #[inline(always)]
    #[allow(unsafe_code)]
    fn new(y: usize) -> Self {
        let y = y as u16;
        // SAFETY: a `u64` is four `u16`s, all of whose bits are free.
        Self(unsafe { core::mem::transmute::<[u16; 4], u64>([0, u16::MAX, y, !y]) })
    }

    /// The sides of `run`.
    #[inline(always)]
    fn run(self, run: RunWord) -> u64 {
        let run = u64::from(run.0);
        // The first two lanes of a `u64` are its low half only in
        // little-endian order.
        self.0
            ^ if cfg!(target_endian = "big") {
                run.rotate_left(32)
            } else {
                run
            }
    }
}

/// A run read as one word.
#[derive(Clone, Copy)]
struct RunWord(u32);

impl RunWord {
    /// # Safety
    /// `run` points to a run.
    #[inline(always)]
    #[allow(unsafe_code)]
    unsafe fn read(run: *const RowRun) -> Self {
        const _: () = assert!(size_of::<RowRun>() == size_of::<u32>());
        // SAFETY: a run is `repr(C)`, two `u16`s, so as many bytes as a
        // `u32`, which has no invalid bits; read whatever their alignment.
        Self(unsafe { run.cast::<u32>().read_unaligned() })
    }

    /// The run's first column.
    #[inline(always)]
    fn start(self) -> u32 {
        if cfg!(target_endian = "big") {
            self.0 >> 16
        } else {
            self.0 & 0xffff
        }
    }

    /// The column past the run's last.
    #[inline(always)]
    fn end(self) -> u32 {
        if cfg!(target_endian = "big") {
            self.0 & 0xffff
        } else {
            self.0 >> 16
        }
    }
}

/// Persistent per-worker scratch for parallel contour tracing + DP quad
/// extraction inside [`trace_run_outer_contours_quads_with_executor`].
#[derive(Default)]
struct TraceWorkerScratch {
    contour: Contour,
    chain: Vec<PointI>,
    extractor: Option<crate::ContourQuadExtractor>,
    config: crate::ContourQuadExtractionConfig,
    out: Vec<(u32, crate::QuadCandidate)>,
    active: bool,
}

#[derive(Default)]
struct TraceWorkerPool(Vec<eidos_core::sync::Mutex<TraceWorkerScratch>>);

impl core::fmt::Debug for TraceWorkerPool {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TraceWorkerPool")
            .field("workers", &self.0.len())
            .finish()
    }
}

impl Clone for TraceWorkerPool {
    fn clone(&self) -> Self {
        Self(Vec::new())
    }
}

/// Optional per-call component pruning filter for incremental discovery passes:
/// skips connected components wholly contained inside already-tracked tag
/// bounding boxes and bounds total traced components to the `max_kept` largest
/// bounding boxes BEFORE `gather_kept_runs`, `BitPlanes` painting, proposal
/// classification, and Suzuki-Abe + Douglas-Peucker contour walking.
#[derive(Clone, Copy, Debug, Default)]
pub struct RunComponentFilter<'a> {
    /// Inclusive `[min_x, min_y, max_x, max_y]` boxes in run-image coordinates
    /// whose interior/border components are already tracked and can be skipped.
    pub skip_boxes: &'a [[u16; 4]],
    /// Hard cap on kept components passed to contour walking (`0` = unlimited).
    pub max_kept: usize,
    /// Optional tighter minimum bounding-box side (`max(width, height)`)
    /// enforced before run gathering and contour walking (`0` = use gate default).
    pub min_side_override: u32,
    /// Skip components whose bounding box touches row `0` (interior top band seam).
    pub clip_top: bool,
    /// Skip components whose bounding box touches row `height - 1` (interior bottom band seam).
    pub clip_bot: bool,
}

#[inline]
fn box_contained_in_any(b: RunBounds, skip_boxes: &[[u16; 4]]) -> bool {
    for &[x0, y0, x1, y1] in skip_boxes {
        if b.min_x() >= x0 && b.max_x() <= x1 && b.min_y() >= y0 && b.max_y() <= y1 {
            return true;
        }
    }
    false
}

/// Runs the component gate over every set of a join, root or not, and gives
/// each set its component's traced root in `proposal.root_of_set`. Returns
/// the components, the traced ones, and the first and last rows they reach.
#[allow(clippy::too_many_arguments)]
fn gate_components(
    tables: &join_tables::JoinTables,
    root_count: usize,
    height: usize,
    gate: RunComponentGate,
    filter: RunComponentFilter<'_>,
    prop_min_side: u32,
    proposal: &mut proposal::ProposalScratch,
    rank_buf: &mut Vec<(u32, u32)>,
) -> (usize, usize, usize, usize) {
    // Only one branch, which few sets pass: which of them are still roots
    // follows the image, so a branch on that alone mispredicts often. A merged set's `bounds` entry is stale but always
    // a valid box. Sets merge into lower ones, so in order each merged
    // set's parent is reached before it and already holds its component's
    // traced root (or none), which the set copies: the gather below then
    // reads one entry per run, not the run's root and then the root's flag.
    let (mut components, mut kept_components) = (0usize, 0usize);
    let mut first_kept_y = height;
    let mut last_kept_y = 0usize;
    let has_skip = !filter.skip_boxes.is_empty();
    let parent = &tables.parent()[..root_count];
    let bounds = &tables.bounds()[..root_count];
    proposal.begin(root_count, prop_min_side);
    if proposal.root_of_set.len() < root_count {
        proposal.root_of_set.resize(root_count, 0);
    }
    let min_side = gate.min_side.max(filter.min_side_override);
    let max_y_clip = height.saturating_sub(1) as u16;
    let mut root_of_set = core::mem::take(&mut proposal.root_of_set);
    for (set, (&bounds, &up)) in bounds.iter().zip(parent).enumerate() {
        let root = up == set as u32;
        let (box_width, box_height) = bounds.size();
        root_of_set[set] = u32::MAX;
        root_of_set[set] = root_of_set[up as usize];
        components += usize::from(root);
        // Nearly every set ends here, so this branch predicts well.
        if !root | (box_width.max(box_height) < min_side) {
            continue;
        }
        let solid_too_large =
            (gate.solid_max_side > 0) & (box_width.max(box_height) >= gate.solid_max_side);
        let needle_box = (gate.solid_max_side > 0)
            & ((box_width > box_height.saturating_mul(9))
                | (box_height > box_width.saturating_mul(9)));
        let seam_clipped = (filter.clip_top & (bounds.min_y() == 0))
            | (filter.clip_bot & (bounds.max_y() >= max_y_clip));
        let mut traced = !seam_clipped
            & !needle_box
            & (box_width >= gate.min_width)
            & (box_height >= gate.min_height)
            & !(solid_too_large & !bounds.has_hole());
        if traced && has_skip && box_contained_in_any(bounds, filter.skip_boxes) {
            traced = false;
        }
        if traced {
            root_of_set[set] = set as u32;
            first_kept_y = first_kept_y.min(usize::from(bounds.min_y()));
            last_kept_y = last_kept_y.max(usize::from(bounds.max_y()));
            proposal.add_root(
                set as u32,
                u32::from(bounds.min_y()),
                u32::from(bounds.max_y()),
                (box_width, box_height),
            );
            eidos_core::dataflow::push_box(
                u32::from(bounds.min_x()),
                u32::from(bounds.min_y()),
                u32::from(bounds.max_x()),
                u32::from(bounds.max_y()),
            );
        }
        kept_components += usize::from(traced);
    }
    proposal.root_of_set = root_of_set;
    if filter.max_kept > 0 && kept_components > filter.max_kept {
        kept_components = cap_kept_roots_by_area(
            root_count,
            parent,
            bounds,
            prop_min_side,
            filter.max_kept,
            proposal,
            rank_buf,
        );
        first_kept_y = 0;
        last_kept_y = height.saturating_sub(1);
    }
    (components, kept_components, first_kept_y, last_kept_y)
}

/// Applies `filter.max_kept` cap in place on `proposal.root_of_set` and
/// rebuilds `proposal`'s root list for the `max_kept` largest bounding-box
/// components (O(K) via `select_nth_unstable_by`, zero steady-state alloc).
#[cold]
#[inline(never)]
fn cap_kept_roots_by_area(
    root_count: usize,
    parent: &[u32],
    bounds: &[RunBounds],
    proposal_min_side: u32,
    max_kept: usize,
    proposal: &mut proposal::ProposalScratch,
    rank_buf: &mut Vec<(u32, u32)>,
) -> usize {
    rank_buf.clear();
    for set in 0..root_count {
        if proposal.root_of_set[set] == set as u32 {
            let (bw, bh) = bounds[set].size();
            rank_buf.push((bw.saturating_mul(bh), set as u32));
        }
    }
    if rank_buf.len() <= max_kept {
        return rank_buf.len();
    }
    rank_buf.select_nth_unstable_by(max_kept, |a, b| b.0.cmp(&a.0));
    for &(_, dropped) in &rank_buf[max_kept..] {
        proposal.root_of_set[dropped as usize] = u32::MAX;
    }
    proposal.begin(root_count, proposal_min_side);
    for set in 0..root_count {
        let up = parent[set];
        if up == set as u32 {
            if proposal.root_of_set[set] == set as u32 {
                let b = bounds[set];
                let (bw, bh) = b.size();
                proposal.add_root(
                    set as u32,
                    u32::from(b.min_y()),
                    u32::from(b.max_y()),
                    (bw, bh),
                );
            }
        } else {
            proposal.root_of_set[set] = proposal.root_of_set[up as usize];
        }
    }
    max_kept
}

/// Reusable scratch for [`trace_run_outer_contours_with`]; steady state makes no
/// heap allocations once it has seen the largest frame, run count and
/// contour.
#[derive(Clone, Debug, Default)]
pub(crate) struct RunOuterContourScratch {
    /// The join's per-run labels and per-set parents and bounds
    /// ([`join_tables::JoinTables`]).
    tables: join_tables::JoinTables,
    /// The runs of the traced components, as `(run index, row)` in scan
    /// order: the first `kept_runs` entries are this call's.
    kept: Vec<(u32, u32)>,
    planes: BitPlanes,
    contour: Contour,
    /// Where the join of the current image stands ([`join_run_rows`]).
    join: JoinCursor,
    /// Components traced as they close ([`trace_closed_components_with`]).
    slice: SliceTrace,
    /// Run proposals of the kept components.
    proposal: proposal::ProposalScratch,
    /// Unique untraced walk starts `(first_run_index, y, root)` for parallel
    /// contour tracing across a [`eidos_core::BandExecutor`].
    walk_starts: Vec<(u32, u32, u32)>,
    /// Perimeter-balanced reorder buffer for [`Self::walk_starts`].
    balanced_starts: Vec<(u32, u32, u32)>,
    /// Merged traced quad candidates keyed by `first_run_index` before scan-order
    /// merge with accepted proposals.
    traced_out: Vec<(u32, crate::QuadCandidate)>,
    /// Persistent per-worker scratch for parallel contour tracing.
    trace_workers: TraceWorkerPool,
    /// Reusable `(area, root_set)` scratch buffer for `RunComponentFilter::max_kept`.
    rank_buf: Vec<(u32, u32)>,
}

/// The state of [`trace_closed_components_with`] over one image: the roots not
/// yet closed, the components closed but not yet traced, whether the plane
/// was reset for the image, and the counts so far.
#[derive(Clone, Debug, Default)]
pub(crate) struct SliceTrace {
    /// Root sets not yet closed, oldest first.
    open: Vec<u32>,
    /// Sets already moved to `open`.
    roots_seen: usize,
    /// Per set: the root of a kept set closed in this call.
    closing: Vec<bool>,
    report: RunOuterContourReport,
}

/// Rows `0..rows` of the current image are joined, and `root_count` sets
/// were started; `ns` is the join time so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct JoinCursor {
    pub(crate) rows: usize,
    root_count: usize,
    ns: u64,
}

impl RunOuterContourScratch {
    /// Forgets the join of the previous image: the next [`join_run_rows`]
    /// starts at row 0.
    pub(crate) fn reset_join(&mut self) {
        self.join = JoinCursor::default();
        let slice = &mut self.slice;
        slice.open.clear();
        slice.roots_seen = 0;
        slice.report = RunOuterContourReport::default();
    }

    /// Turns the RVV or AVX2 lanes off (tests compare them with the scalar
    /// code).
    #[cfg(all(
        test,
        any(
            all(feature = "rvv", target_arch = "riscv64"),
            all(feature = "x86", target_arch = "x86_64"),
            all(feature = "neon", target_arch = "aarch64")
        )
    ))]
    pub(crate) fn set_lanes_off(&mut self, off: bool) {
        self.planes.lanes_off = off;
    }

    /// Rows of the current image joined so far.
    pub(crate) fn joined_rows(&self) -> usize {
        self.join.rows
    }
}

/// Joins rows `joined_rows..rows_done` of `runs` into the components of
/// [`trace_run_outer_contours_with`], where an earlier call stopped. Rows
/// `0..rows_done` of `runs` must be finished (their offsets written) and
/// unchanged since the earlier calls; later rows are not read. The sets
/// are those the whole-frame join builds for the whole image, so
/// [`trace_closed_components_with`], which joins whatever rows remain, traces
/// the whole-frame call's contours.
pub(crate) fn join_run_rows(
    runs: &CompactRunImage,
    rows_done: usize,
    scratch: &mut RunOuterContourScratch,
) {
    let height = runs.height() as usize;
    let rows_done = rows_done.min(height);
    let offsets = runs.row_offsets();
    if rows_done <= scratch.join.rows || offsets.len() != height + 1 {
        return;
    }
    let clock = PhaseClock::start();
    let RunOuterContourScratch { tables, join, .. } = scratch;
    let run_count = offsets[rows_done];
    join.root_count = tables.join_rows(
        &runs.runs()[..run_count],
        offsets,
        join.rows..rows_done,
        join.root_count,
    );
    join.rows = rows_done;
    let mut ns = 0;
    let mut clock = clock;
    clock.lap(&mut ns);
    join.ns += ns;
}

/// [`trace_closed_components_with`] with a sink that walks every
/// component and hands each contour to `visit`.
#[cfg(test)]
pub(crate) fn trace_closed_components<F>(
    runs: &CompactRunImage,
    rows_done: usize,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    visit: F,
) -> RunOuterContourReport
where
    F: FnMut(u32, &Contour, ContourMeasurement, &mut PhaseClock, &mut RunQuadsSubstageNs),
{
    trace_closed_components_with(
        runs,
        rows_done,
        gate,
        chain_approx_simple,
        scratch,
        &mut WalkAll(visit),
    )
}

/// Traces, as rows arrive, every component of `runs` that rows
/// `0..rows_done` close: a set with no run on row `rows_done - 1` can gain
/// no more runs, so its box, hole count and pixels are final. Joins the
/// rows first ([`join_run_rows`]). Each component is gated, judged, painted and
/// traced as [`trace_run_outer_contours_with`] does it, and `sink` gets
/// each emitted contour or accepted candidate with the index of the
/// component's first run: the whole-frame call emits them in that run
/// order, so sorting by it gives that order (components never touch, so tracing one never changes
/// another's contours). With `rows_done` at the height every component is
/// closed. Returns the counts of the image so far.
///
/// The empty and all-foreground images are the whole-frame call's special
/// cases: the caller handles them on the complete image (an all-foreground
/// image closes only at its last row, so nothing was emitted before).
pub(crate) fn trace_closed_components_with<S: ComponentSink>(
    runs: &CompactRunImage,
    rows_done: usize,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    sink: &mut S,
) -> RunOuterContourReport {
    let width = runs.width() as usize;
    let height = runs.height() as usize;
    let rows_done = rows_done.min(height);
    join_run_rows(runs, rows_done, scratch);
    let rows_done = scratch.join.rows;
    let RunOuterContourScratch {
        tables,
        kept,
        planes,
        contour,
        join,
        slice,
        proposal,
        ..
    } = scratch;
    let mut clock = PhaseClock::start();
    let report = &mut slice.report;
    if rows_done == 0 {
        return *report;
    }
    let all_runs = runs.runs();
    let offsets = runs.row_offsets();
    let run_count = offsets[rows_done];
    if slice.closing.len() < join.root_count {
        slice.closing.resize(join.root_count, false);
    }
    // New sets join the open list; sets merged away leave it, and sets
    // without a run on the last finished row close.
    slice
        .open
        .extend(slice.roots_seen as u32..join.root_count as u32);
    slice.roots_seen = join.root_count;
    let last_row = (rows_done - 1) as u32;
    let finished = rows_done == height;
    let (mut first_row, mut closed_kept) = (u32::MAX, 0usize);
    let closing = &mut slice.closing;
    let (parent, bounds) = (tables.parent(), tables.bounds());
    proposal.begin(join.root_count, sink.proposal_min_side());
    slice.open.retain(|&start| {
        let index = start as usize;
        if parent[index] != start {
            return false;
        }
        let bounds = bounds[index];
        if !finished && u32::from(bounds.max_y()) >= last_row {
            return true;
        }
        let (box_width, box_height) = bounds.size();
        let solid_too_large =
            (gate.solid_max_side > 0) & (box_width.max(box_height) >= gate.solid_max_side);
        let needle_box = (gate.solid_max_side > 0)
            & ((box_width > box_height.saturating_mul(9))
                | (box_height > box_width.saturating_mul(9)));
        let traced = !needle_box
            & (box_width.max(box_height) >= gate.min_side)
            & (box_width >= gate.min_width)
            & (box_height >= gate.min_height)
            & !(solid_too_large & !bounds.has_hole());
        report.components += 1;
        if traced {
            report.kept_components += 1;
            closing[index] = true;
            closed_kept += 1;
            first_row = first_row.min(u32::from(bounds.min_y()));
            proposal.add_root(
                start,
                u32::from(bounds.min_y()),
                u32::from(bounds.max_y()),
                (box_width, box_height),
            );
        }
        false
    });
    clock.lap(&mut report.substage_ns.bounds);
    if closed_kept == 0 {
        return *report;
    }
    // The closing components' runs in scan order, from the first row any
    // of them reaches.
    if kept.len() < run_count {
        kept.resize(run_count, (0, 0));
    }
    if proposal.roots.len() < run_count {
        proposal.roots.resize(run_count, 0);
    }
    let mut kept_runs = 0usize;
    for y in first_row as usize..rows_done {
        for index in offsets[y]..offsets[y + 1] {
            let root = tables.root_of_run(index);
            kept[kept_runs] = (index as u32, y as u32);
            proposal.roots[kept_runs] = root;
            kept_runs += usize::from(closing[root as usize]);
        }
    }
    let kept = &kept[..kept_runs];
    proposal.fill(all_runs, kept);
    let bounds = tables.bounds();
    proposal.classify(
        all_runs,
        offsets,
        kept,
        |root| bounds[root as usize].size(),
        sink,
    );
    let (accepted, walk, walk_roots, decision) = proposal.walk_parts(kept);
    if !walk.is_empty() {
        planes.ensure_size(width, height);
        planes.paint_runs(all_runs, walk);
        planes.refresh_codes_if_dense(first_row as usize..rows_done, walk.len(), width);
    }
    clock.lap(&mut report.substage_ns.paint);
    // Accepted candidates are keyed by their first run: the order is the
    // caller's sort.
    for &(key, candidate) in accepted {
        sink.accepted(key, candidate);
    }
    for (&(index, y), &root) in walk.iter().zip(walk_roots) {
        let slot = &mut decision[root as usize];
        if *slot != 0 {
            continue;
        }
        *slot = 3;
        let run = all_runs[index as usize];
        let start = (i32::from(run.start_x), y as i32);
        contour.points.clear();
        if chain_approx_simple {
            planes.trace::<true>(start, WEST, &mut contour.points);
        } else {
            planes.trace::<false>(start, WEST, &mut contour.points);
        }
        report.contours += 1;
        let measurement = ContourMeasurement {
            bounds: bounds[root as usize].rect(),
            point_count: contour.points.len(),
        };
        clock.lap(&mut report.substage_ns.trace);
        sink.contour(
            index,
            contour,
            measurement,
            &mut clock,
            &mut report.substage_ns,
        );
        clock.lap(&mut report.substage_ns.extract);
    }
    if !walk.is_empty() {
        planes.unpaint_runs(all_runs, walk);
    }
    clock.lap(&mut report.substage_ns.trace);
    for &root in &proposal.roots[..kept.len()] {
        closing[root as usize] = false;
    }
    *report
}

impl RunOuterContourScratch {
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.tables.capacity_bytes()
            + self.proposal.capacity_bytes()
            + self.kept.capacity() * size_of::<(u32, u32)>()
            + self.planes.capacity_bytes()
            + self.contour.points.capacity() * size_of::<PointI>()
    }
}

/// Counts from one [`trace_run_outer_contours_with`] call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RunOuterContourReport {
    pub(crate) components: usize,
    pub(crate) kept_components: usize,
    pub(crate) contours: usize,
    pub(crate) substage_ns: RunQuadsSubstageNs,
}

/// Phase clock of the `run-quads-substage-timing` feature (`stage-timing`
/// turns it on); zero-sized and a no-op without it.
#[cfg(feature = "run-quads-substage-timing")]
pub(crate) type PhaseClock = eidos_core::stage_timing::LapClock;
#[cfg(not(feature = "run-quads-substage-timing"))]
pub(crate) type PhaseClock = eidos_core::stage_timing::NoLapClock;

/// [`trace_run_outer_contours_with`] with a sink that walks every
/// component and hands each contour to `visit`.
#[cfg(test)]
pub(crate) fn trace_run_outer_contours<F>(
    runs: &CompactRunImage,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    mut visit: F,
) -> RunOuterContourReport
where
    F: FnMut(&Contour, ContourMeasurement, &mut PhaseClock, &mut RunQuadsSubstageNs),
{
    trace_run_outer_contours_with(
        runs,
        gate,
        chain_approx_simple,
        scratch,
        &mut WalkAll(
            |_: u32,
             c: &Contour,
             m: ContourMeasurement,
             k: &mut PhaseClock,
             p: &mut RunQuadsSubstageNs| visit(c, m, k, p),
        ),
    )
}

/// Hands `sink` every contour the Suzuki-Abe `external_only` byte-mask
/// path emits for the same foreground, in the same order, except those of
/// components whose bounding box fails `gate` (their contours lie inside
/// that box, so the quad extractor's size gate rejects them anyway) and
/// those of components `sink` judges from their runs first: a component
/// whose larger box side reaches [`ComponentSink::proposal_min_side`] is
/// shown to [`ComponentSink::propose`] as a [`RunComponent`] and is walked
/// only when that says so; a dropped one emits nothing, an accepted one its
/// candidate (through [`ComponentSink::accepted`]) where its contour would
/// have been. Contours and candidates are keyed by the component's first
/// run. `sink` also gets the phase clock and the phase times, to split its
/// own work into phases; whatever it does not lap is counted as `extract`.
///
/// The scan is the byte-mask path's per run: a run start not yet visited
/// starts an emitted trace from the west, and a run end not yet marked as
/// having its right neighbour examined by a trace (Suzuki-Abe's rule) starts
/// a hole trace from the east that only marks pixels.
pub(crate) fn trace_run_outer_contours_with<S: ComponentSink>(
    runs: &CompactRunImage,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    sink: &mut S,
) -> RunOuterContourReport {
    trace_run_outer_contours_filtered_with(
        runs,
        gate,
        RunComponentFilter::default(),
        chain_approx_simple,
        scratch,
        sink,
    )
}

#[cold]
#[inline(never)]
fn trace_all_foreground_frame<S: ComponentSink>(
    width: usize,
    height: usize,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    sink: &mut S,
) -> RunOuterContourReport {
    // The byte-mask path traces the frame border for a full mask.
    let mut report = RunOuterContourReport {
        components: 1,
        ..RunOuterContourReport::default()
    };
    if width as u32 >= gate.min_width && height as u32 >= gate.min_height {
        report.kept_components = 1;
        scratch.contour.points.clear();
        push_traced_frame_points(
            &mut scratch.contour.points,
            PointI { x: 0, y: 0 },
            width,
            height,
            true,
            chain_approx_simple,
        );
        report.contours = 1;
        let measurement = measure_points(&scratch.contour.points);
        let mut clock = PhaseClock::start();
        sink.contour(
            0,
            &scratch.contour,
            measurement,
            &mut clock,
            &mut report.substage_ns,
        );
    }
    report
}

#[inline(never)]
pub(crate) fn trace_run_outer_contours_filtered_with<S: ComponentSink>(
    runs: &CompactRunImage,
    gate: RunComponentGate,
    filter: RunComponentFilter<'_>,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    sink: &mut S,
) -> RunOuterContourReport {
    let width = runs.width() as usize;
    let height = runs.height() as usize;
    let all_runs = runs.runs();
    let offsets = runs.row_offsets();
    let mut report = RunOuterContourReport::default();
    {
        use eidos_core::dataflow as flow;
        flow::add(flow::CALLS, 1);
        flow::add(flow::PIX, (width * height) as u64);
        flow::add(flow::RUNS, all_runs.len() as u64);
        flow::add_with(flow::FG, || {
            all_runs
                .iter()
                .map(|r| u64::from(r.end_x - r.start_x))
                .sum()
        });
        // parent, bounds, root and kept, per run.
        flow::add(
            flow::JOIN_BYTES,
            (all_runs.len() * (size_of::<u32>() + size_of::<RunBounds>() + 4 + 8)) as u64,
        );
    }
    if all_runs.is_empty() || offsets.len() != height + 1 {
        return report;
    }
    if is_all_foreground(all_runs, width, height) {
        return trace_all_foreground_frame(width, height, gate, chain_approx_simple, scratch, sink);
    }

    let RunOuterContourScratch {
        tables,
        kept,
        planes,
        contour,
        proposal,
        rank_buf,
        ..
    } = scratch;
    let mut clock = PhaseClock::start();
    let root_count = tables.join_rows(all_runs, offsets, 0..height, 0);
    let (label, bounds) = (tables.label(), tables.bounds());
    clock.lap(&mut report.substage_ns.join);
    let run_count = all_runs.len();
    let (components, kept_components, first_kept_y, last_kept_y) = gate_components(
        tables,
        root_count,
        height,
        gate,
        filter,
        sink.proposal_min_side(),
        proposal,
        rank_buf,
    );
    report.components = components;
    report.kept_components = kept_components;
    eidos_core::dataflow::add(eidos_core::dataflow::COMPS, components as u64);
    eidos_core::dataflow::add(eidos_core::dataflow::KEPT, kept_components as u64);
    clock.lap(&mut report.substage_ns.bounds);
    if report.kept_components == 0 {
        return report;
    }

    // Gather only kept components' runs in scan order without touching
    // `all_runs` or `slots` for rejected clutter runs.
    let kept_runs = gather_kept_runs(
        offsets,
        height,
        first_kept_y,
        (last_kept_y + 1).min(height),
        &label[..run_count],
        &proposal.root_of_set[..root_count],
        kept,
        &mut proposal.roots,
    );
    let kept = &kept[..kept_runs];
    proposal.fill(all_runs, kept);
    proposal.classify(
        all_runs,
        offsets,
        kept,
        |root| bounds[root as usize].size(),
        sink,
    );
    let (accepted, walk, walk_roots, decision) = proposal.walk_parts(kept);
    if !walk.is_empty() {
        planes.ensure_size(width, height);
        {
            use eidos_core::dataflow as flow;
            flow::add(flow::KEPT_RUNS, kept_runs as u64);
            flow::add_with(flow::PAINT_PX, || {
                kept.iter()
                    .map(|&(i, _)| {
                        u64::from(all_runs[i as usize].end_x - all_runs[i as usize].start_x)
                    })
                    .sum()
            });
            flow::add(flow::PLANE_BYTES, planes.foreground_bytes() as u64);
        }
        planes.paint_runs(all_runs, walk);
        if let (Some(&(_, first)), Some(&(_, last))) = (walk.first(), walk.last()) {
            planes.refresh_codes_if_dense(first as usize..last as usize + 1, walk.len(), width);
        }
    }
    clock.lap(&mut report.substage_ns.paint);
    // Walked contours and accepted candidates merge in first-run order.
    let mut next_accepted = 0usize;
    let mut next_key = accepted.first().map_or(u32::MAX, |&(key, _)| key);
    for (&(index, y), &root) in walk.iter().zip(walk_roots) {
        let slot = &mut decision[root as usize];
        if *slot != 0 {
            continue;
        }
        *slot = 3;
        if index > next_key {
            while let Some(&(key, candidate)) = accepted.get(next_accepted) {
                if key > index {
                    break;
                }
                sink.accepted(key, candidate);
                next_accepted += 1;
            }
            next_key = accepted
                .get(next_accepted)
                .map_or(u32::MAX, |&(key, _)| key);
        }
        let run = all_runs[index as usize];
        let start = (i32::from(run.start_x), y as i32);
        contour.points.clear();
        if chain_approx_simple {
            planes.trace::<true>(start, WEST, &mut contour.points);
        } else {
            planes.trace::<false>(start, WEST, &mut contour.points);
        }
        report.contours += 1;
        eidos_core::dataflow::add(eidos_core::dataflow::CONTOURS, 1);
        eidos_core::dataflow::add(eidos_core::dataflow::POINTS, contour.points.len() as u64);
        let measurement = ContourMeasurement {
            bounds: bounds[root as usize].rect(),
            point_count: contour.points.len(),
        };
        clock.lap(&mut report.substage_ns.trace);
        sink.contour(
            index,
            contour,
            measurement,
            &mut clock,
            &mut report.substage_ns,
        );
        clock.lap(&mut report.substage_ns.extract);
    }
    if !walk.is_empty() {
        planes.unpaint_runs(all_runs, walk);
    }
    for &(key, candidate) in &accepted[next_accepted..] {
        sink.accepted(key, candidate);
    }
    clock.lap(&mut report.substage_ns.trace);
    report
}

/// Parallel version of [`trace_run_outer_contours_with`] for quad extraction:
/// dispatches run-proposal classification (when `>= 4` kept components) and
/// Suzuki-Abe outer-border tracing + Douglas-Peucker quad extraction (when
/// `>= 2` walked components) across `exec`, using the immutable painted
/// `BitPlanes` foreground plane, and merges accepted + walked candidates in
/// exact first-run order for bit-for-bit determinism with serial.
#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_run_outer_contours_quads_filtered_with_executor(
    runs: &CompactRunImage,
    gate: RunComponentGate,
    filter: RunComponentFilter<'_>,
    chain_approx_simple: bool,
    extractor_config: crate::ContourQuadExtractionConfig,
    scratch: &mut RunOuterContourScratch,
    dst: &mut Vec<crate::QuadCandidate>,
    exec: &impl eidos_core::BandExecutor,
) -> RunOuterContourReport {
    let width = runs.width() as usize;
    let height = runs.height() as usize;
    let all_runs = runs.runs();
    let offsets = runs.row_offsets();
    let mut report = RunOuterContourReport::default();
    if all_runs.is_empty() || offsets.len() != height + 1 {
        return report;
    }
    if is_all_foreground(all_runs, width, height) {
        let mut extractor = crate::ContourQuadExtractor::new(extractor_config);
        return trace_run_outer_contours_filtered_with(
            runs,
            gate,
            filter,
            chain_approx_simple,
            scratch,
            &mut crate::candidate_quads::VecQuadSink {
                extractor: &mut extractor,
                dst,
            },
        );
    }

    let RunOuterContourScratch {
        tables,
        kept,
        planes,
        contour,
        proposal,
        walk_starts,
        balanced_starts,
        traced_out,
        trace_workers,
        rank_buf,
        ..
    } = scratch;
    let mut clock = PhaseClock::start();
    let root_count = tables.join_rows_with_executor(all_runs, offsets, height, exec);
    let (label, bounds) = (tables.label(), tables.bounds());
    clock.lap(&mut report.substage_ns.join);
    let run_count = all_runs.len();

    let proposal_min_side = match extractor_config.hull_fallback_min_side {
        0 => u32::MAX,
        side => side,
    };
    let (components, kept_components, first_kept_y, last_kept_y) = gate_components(
        tables,
        root_count,
        height,
        gate,
        filter,
        proposal_min_side,
        proposal,
        rank_buf,
    );
    report.components = components;
    report.kept_components = kept_components;
    clock.lap(&mut report.substage_ns.bounds);
    if report.kept_components == 0 {
        return report;
    }

    let kept_runs = gather_kept_runs(
        offsets,
        height,
        first_kept_y,
        (last_kept_y + 1).min(height),
        &label[..run_count],
        &proposal.root_of_set[..root_count],
        kept,
        &mut proposal.roots,
    );
    let kept = &kept[..kept_runs];
    proposal.fill(all_runs, kept);
    if proposal.proposed.len() >= 4 {
        proposal.classify_quads_with_executor(
            all_runs,
            offsets,
            kept,
            |root| bounds[root as usize].size(),
            extractor_config,
            exec,
        );
    } else {
        let mut extractor = crate::ContourQuadExtractor::new(extractor_config);
        proposal.classify(
            all_runs,
            offsets,
            kept,
            |root| bounds[root as usize].size(),
            &mut crate::candidate_quads::VecQuadSink {
                extractor: &mut extractor,
                dst,
            },
        );
    }
    let (accepted, walk, walk_roots, decision) = proposal.walk_parts(kept);
    if !walk.is_empty() {
        planes.ensure_size(width, height);
        planes.paint_runs(all_runs, walk);
        if let (Some(&(_, first)), Some(&(_, last))) = (walk.first(), walk.last()) {
            planes.refresh_codes_if_dense(first as usize..last as usize + 1, walk.len(), width);
        }
    }
    clock.lap(&mut report.substage_ns.paint);

    walk_starts.clear();
    for (&(index, y), &root) in walk.iter().zip(walk_roots) {
        let slot = &mut decision[root as usize];
        if *slot == 0 {
            *slot = 3;
            walk_starts.push((index, y, root));
        }
    }
    report.contours = walk_starts.len();

    if walk_starts.len() >= 2 && exec.worker_count() > 1 {
        let planes_ref: &BitPlanes = planes;
        let bounds_ref = &bounds[..root_count];
        // Perimeter-balanced ordering: sort by approximate bounding-box
        // half-perimeter descending, then interleave across worker halves so
        // giant background border contours don't all pile onto worker 0.
        let starts_ref: &[(u32, u32, u32)] = if walk_starts.len() >= 4 {
            walk_starts.sort_unstable_by(|a, b| {
                let (wa, ha) = bounds_ref[a.2 as usize].size();
                let (wb, hb) = bounds_ref[b.2 as usize].size();
                (wb + hb).cmp(&(wa + ha))
            });
            balanced_starts.clear();
            balanced_starts.reserve(walk_starts.len());
            let w_count = exec.worker_count().max(2);
            for bucket in 0..w_count {
                let mut i = bucket;
                while i < walk_starts.len() {
                    balanced_starts.push(walk_starts[i]);
                    i += w_count;
                }
            }
            balanced_starts.as_slice()
        } else {
            walk_starts.as_slice()
        };

        let needed_workers = exec.worker_count();
        if trace_workers.0.len() < needed_workers {
            trace_workers.0.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(TraceWorkerScratch::default())
            });
        }
        for slot in &mut trace_workers.0 {
            let w = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            w.active = false;
            w.out.clear();
        }
        let workers_ref = &trace_workers.0;
        let overflow =
            eidos_core::sync::Mutex::new(Vec::<(usize, Vec<(u32, crate::QuadCandidate)>)>::new());

        let trace_range = |worker_contour: &mut Contour,
                           worker_chain: &mut Vec<PointI>,
                           worker_ext: &mut crate::ContourQuadExtractor,
                           worker_out: &mut Vec<(u32, crate::QuadCandidate)>,
                           sub: &[(u32, u32, u32)]| {
            let mut local_clock = PhaseClock::start();
            let mut local_ns = RunQuadsSubstageNs::default();
            for &(index, y, root) in sub {
                let run = all_runs[index as usize];
                let start = (i32::from(run.start_x), y as i32);
                worker_contour.points.clear();
                if chain_approx_simple {
                    planes_ref.trace_with_chain::<true>(
                        start,
                        WEST,
                        worker_chain,
                        &mut worker_contour.points,
                    );
                } else {
                    planes_ref.trace_with_chain::<false>(
                        start,
                        WEST,
                        worker_chain,
                        &mut worker_contour.points,
                    );
                }
                let measurement = ContourMeasurement {
                    bounds: bounds_ref[root as usize].rect(),
                    point_count: worker_contour.points.len(),
                };
                if let Some(candidate) = worker_ext.candidate_no_report_timed(
                    worker_contour,
                    measurement,
                    &mut local_clock,
                    &mut local_ns,
                ) {
                    worker_out.push((index, candidate));
                }
            }
        };

        exec.run_bands(starts_ref.len(), |band_idx, range| {
            if let Some(slot) = workers_ref.get(band_idx) {
                let mut w = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                if w.extractor.is_none() || w.config != extractor_config {
                    w.extractor = Some(crate::ContourQuadExtractor::new(extractor_config));
                    w.config = extractor_config;
                }
                let TraceWorkerScratch {
                    contour,
                    chain,
                    extractor,
                    out,
                    active,
                    ..
                } = &mut *w;
                let ext = extractor.as_mut().expect("extractor initialized");
                trace_range(contour, chain, ext, out, &starts_ref[range]);
                *active = true;
            } else {
                let mut local_contour = Contour::default();
                let mut local_chain = Vec::new();
                let mut local_ext = crate::ContourQuadExtractor::new(extractor_config);
                let mut local_out = Vec::new();
                trace_range(
                    &mut local_contour,
                    &mut local_chain,
                    &mut local_ext,
                    &mut local_out,
                    &starts_ref[range],
                );
                let mut guard = match overflow.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                guard.push((band_idx, local_out));
            }
        });

        traced_out.clear();
        for slot in &mut trace_workers.0 {
            let w = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if w.active {
                traced_out.extend_from_slice(&w.out);
            }
        }
        let extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        for (_, items) in extra {
            traced_out.extend_from_slice(&items);
        }
        // Restore exact scan order by unique `first_run_index` key.
        traced_out.sort_unstable_by_key(|&(idx, _)| idx);

        let mut next_accepted = 0usize;
        let mut next_key = accepted.first().map_or(u32::MAX, |&(key, _)| key);
        for &(index, candidate) in traced_out.iter() {
            if index > next_key {
                while let Some(&(key, acc)) = accepted.get(next_accepted) {
                    if key > index {
                        break;
                    }
                    dst.push(acc);
                    next_accepted += 1;
                }
                next_key = accepted
                    .get(next_accepted)
                    .map_or(u32::MAX, |&(key, _)| key);
            }
            dst.push(candidate);
        }
        for &(_, acc) in &accepted[next_accepted..] {
            dst.push(acc);
        }
    } else {
        let mut extractor = crate::ContourQuadExtractor::new(extractor_config);
        let mut next_accepted = 0usize;
        let mut next_key = accepted.first().map_or(u32::MAX, |&(key, _)| key);
        for &(index, y, root) in walk_starts.iter() {
            if index > next_key {
                while let Some(&(key, acc)) = accepted.get(next_accepted) {
                    if key > index {
                        break;
                    }
                    dst.push(acc);
                    next_accepted += 1;
                }
                next_key = accepted
                    .get(next_accepted)
                    .map_or(u32::MAX, |&(key, _)| key);
            }
            let run = all_runs[index as usize];
            let start = (i32::from(run.start_x), y as i32);
            contour.points.clear();
            if chain_approx_simple {
                planes.trace::<true>(start, WEST, &mut contour.points);
            } else {
                planes.trace::<false>(start, WEST, &mut contour.points);
            }
            let measurement = ContourMeasurement {
                bounds: bounds[root as usize].rect(),
                point_count: contour.points.len(),
            };
            if let Some(candidate) = extractor.candidate_no_report_timed(
                contour,
                measurement,
                &mut clock,
                &mut report.substage_ns,
            ) {
                dst.push(candidate);
            }
        }
        for &(_, acc) in &accepted[next_accepted..] {
            dst.push(acc);
        }
    }
    if !walk.is_empty() {
        planes.unpaint_runs(all_runs, walk);
    }
    clock.lap(&mut report.substage_ns.trace);
    report
}

/// The whole-frame call's kept runs as `(run index, row)` in scan order
/// into `kept`, and each one's traced root into `roots` at the same place,
/// gathered without a branch (every run is written, the count moves only
/// for kept ones); returns their count. `label` holds the labels of the
/// frame's runs from its join (rows `0..height`, started with no sets) and
/// `root_of_set` per set of that join its component's traced root, or
/// `u32::MAX` when the component is not traced.
///
/// The offsets are checked once, up front, to run from 0 to `label.len()`
/// without decreasing: the rows then tile `0..label.len()` once each, so
/// the write position, at most the run index, stays below `kept.len()` and
/// `roots.len()` (both `label.len()`), and every label read was written by
/// the frame's join, so is below its set count, `root_of_set.len()`. The
/// loop's reads and writes are unchecked on that argument.
/// Gathers only kept components' runs (`root_of_set[label[i]] != u32::MAX`)
/// in scan order into `kept` and `roots`, sizing both to the actual kept run
/// count instead of the total foreground run count.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn gather_kept_runs(
    offsets: &[usize],
    height: usize,
    y_start: usize,
    y_end: usize,
    label: &[u32],
    root_of_set: &[u32],
    kept: &mut Vec<(u32, u32)>,
    roots: &mut Vec<u32>,
) -> usize {
    let run_count = label.len();
    if offsets.len() != height + 1 || offsets[0] != 0 || offsets[height] != run_count {
        return 0;
    }
    kept.clear();
    roots.clear();
    let y0 = y_start.min(height);
    let y1 = y_end.min(height);
    if y0 >= y1 {
        return 0;
    }
    let span_runs = offsets[y1].saturating_sub(offsets[y0]);
    if span_runs == 0 {
        return 0;
    }
    #[cfg(not(target_pointer_width = "64"))]
    {
        // Keep `kept` and `roots` sized to kept runs only on 32-bit MCUs so
        // clutter-heavy frames never bloat allocations out of internal SRAM.
        for y in y0..y1 {
            let row_start = offsets[y];
            let row_end = offsets[y + 1];
            if row_start >= row_end {
                continue;
            }
            let row = &label[row_start..row_end];
            let y_u32 = y as u32;
            for (offset, &set) in row.iter().enumerate() {
                let root = root_of_set[set as usize];
                if root != u32::MAX {
                    kept.push(((row_start + offset) as u32, y_u32));
                    roots.push(root);
                }
            }
        }
        // Needed on 64-bit targets, where the pre-sized scan below follows.
        #[allow(clippy::needless_return)]
        return kept.len();
    }
    // Pre-size once to `span_runs` on 64-bit targets so the inner scan writes
    // branchlessly with zero per-run capacity checks and zero mispredicted
    // `root != u32::MAX` branches.
    #[cfg(target_pointer_width = "64")]
    {
        if kept.len() < span_runs {
            kept.resize(span_runs, (0, 0));
        }
        if roots.len() < span_runs {
            roots.resize(span_runs, 0);
        }
        let kept_ptr = kept.as_mut_ptr();
        let roots_ptr = roots.as_mut_ptr();
        let ros_ptr = root_of_set.as_ptr();
        let ros_len = root_of_set.len();
        let mut out = 0usize;
        for y in y0..y1 {
            let row_start = offsets[y];
            let row_end = offsets[y + 1];
            if row_start >= row_end {
                continue;
            }
            let row = &label[row_start..row_end];
            let y_u32 = y as u32;
            for (offset, &set) in row.iter().enumerate() {
                let s = set as usize;
                debug_assert!(s < ros_len);
                #[allow(unsafe_code)]
                // SAFETY: Every run label in `label` was created as a valid set
                // index `< root_count <= root_of_set.len()`, and `out < span_runs`
                // because at most `span_runs` runs exist across `y0..y1`.
                unsafe {
                    let root = if s < ros_len {
                        *ros_ptr.add(s)
                    } else {
                        u32::MAX
                    };
                    *kept_ptr.add(out) = ((row_start + offset) as u32, y_u32);
                    *roots_ptr.add(out) = root;
                    out += usize::from(root != u32::MAX);
                }
            }
        }
        kept.truncate(out);
        roots.truncate(out);
        out
    }
}

/// `runs` covers every pixel of its image (the whole-frame call's special
/// case).
pub(crate) fn is_all_foreground_image(runs: &CompactRunImage) -> bool {
    is_all_foreground(runs.runs(), runs.width() as usize, runs.height() as usize)
}

fn is_all_foreground(runs: &[RowRun], width: usize, height: usize) -> bool {
    runs.len() == height
        && runs
            .iter()
            .all(|run| run.start_x == 0 && run.end_x as usize == width)
}

/// The run join's tables, behind a type that keeps them in range.
mod join_tables {
    use super::{RowRun, RunBounds, RunWord, SidesOfRow};
    use alloc::vec::Vec;

    /// Union-find over runs with 8-connectivity: a run joins every run of
    /// the row above that overlaps `[start - 1, end + 1)`. The sets are
    /// numbered in the order they start, so in scan order of their first
    /// runs, and the root of a merged set is its lowest number, its
    /// component's first run in scan order. `label` gives each run's set,
    /// `parent` each set's parent, and each root's [`RunBounds`] are kept
    /// up to date as runs join and sets merge; `parent` and `bounds` are
    /// indexed by set number, so the per-set entries stay dense however
    /// many runs there are.
    ///
    /// # Invariant
    /// The three tables have one length, which never shrinks, and every
    /// value stored in `label` or `parent` is below it. The tables are
    /// private to this module and every write is one of: [`Self::grow`]
    /// (fills with 0, and only when the length becomes at least one),
    /// [`Sets::join_row`] (stores set `n` at index `n`, which it asserts is
    /// below the length), and stores of values read
    /// from `label` or `parent` (below the length by the invariant). So
    /// any label or parent value indexes `parent` and `bounds` in range,
    /// whatever the callers passed before: labels left by an earlier image
    /// give wrong sets, never an access outside the tables. The unchecked
    /// reads below rest on this alone.
    #[derive(Clone, Debug, Default)]
    struct JoinBandWorker {
        label: Vec<u32>,
        parent: Vec<u32>,
        bounds: Vec<RunBounds>,
        y_start: usize,
        y_end: usize,
        root_count: usize,
        active: bool,
    }

    #[derive(Debug, Default)]
    struct JoinWorkerPool(Vec<eidos_core::sync::Mutex<JoinBandWorker>>);

    impl Clone for JoinWorkerPool {
        fn clone(&self) -> Self {
            Self(Vec::new())
        }
    }

    #[derive(Clone, Debug, Default)]
    pub(crate) struct JoinTables {
        label: Vec<u32>,
        parent: Vec<u32>,
        bounds: Vec<RunBounds>,
        workers: JoinWorkerPool,
    }

    impl JoinTables {
        /// Per run, the set it joined (it may since have merged into a
        /// lower one).
        pub(crate) fn label(&self) -> &[u32] {
            &self.label
        }

        /// Per set: the set it merged into, or itself while it is a root.
        pub(crate) fn parent(&self) -> &[u32] {
            &self.parent
        }

        /// Per set: its bounds while it is a root.
        pub(crate) fn bounds(&self) -> &[RunBounds] {
            &self.bounds
        }

        pub(crate) fn capacity_bytes(&self) -> usize {
            self.label.capacity() * size_of::<u32>()
                + self.parent.capacity() * size_of::<u32>()
                + self.bounds.capacity() * size_of::<RunBounds>()
        }

        /// Grows `label` to at least `len` entries.
        #[inline(always)]
        fn grow_labels(&mut self, len: usize) {
            if self.label.len() < len {
                self.grow_labels_slow(len);
            }
        }

        #[cold]
        #[inline(never)]
        fn grow_labels_slow(&mut self, len: usize) {
            self.label.resize(len, 0);
        }

        /// Grows `parent` and `bounds` together to at least `set_cap` entries so
        /// `parent.len() == bounds.len()` holds and set storage tracks actual
        /// root count rather than total foreground run count.
        #[inline(always)]
        fn grow_sets(&mut self, set_cap: usize) {
            if self.parent.len() < set_cap {
                self.grow_sets_slow(set_cap);
            }
            debug_assert!(self.parent.len() == self.bounds.len());
        }

        #[cold]
        #[inline(never)]
        fn grow_sets_slow(&mut self, set_cap: usize) {
            self.parent.resize(set_cap, 0);
            self.bounds.resize(set_cap, RunBounds::default());
        }

        /// Joins rows `rows` of `runs` (row `y`'s runs are
        /// `runs[offsets[y]..offsets[y + 1]]`): sets started by earlier
        /// calls are numbered `0..root_count`, and the new count is
        /// returned (the sets still roots at the end are the components).
        /// The rows above `rows` were joined by earlier calls, so a frame
        /// can be joined as its rows arrive; the whole-frame join is the
        /// call with rows `0..height` and no sets.
        ///
        /// A run that touches no run above starts its own set; one that
        /// does takes the first touching run's root, merges the other
        /// touching runs' sets into it, and adds its box to the root's
        /// once. Each row and the row above are sliced once (the labels
        /// split at the row's start), so the loops read runs and labels
        /// without bounds checks, and the set tables are read unchecked
        /// (the type's invariant).
        ///
        /// The tables are only written where they are read later, so they
        /// are grown, never cleared. Parents always point to lower set
        /// numbers, so one pass in order (the caller's gate) points every
        /// set at its root.
        #[inline(never)]
        pub(crate) fn join_rows(
            &mut self,
            runs: &[RowRun],
            offsets: &[usize],
            rows: core::ops::Range<usize>,
            mut root_count: usize,
        ) -> usize {
            self.grow_labels(runs.len());
            let mut laid = root_count;
            for y in rows {
                root_count = self.join_row(runs, offsets, y, root_count, &mut laid);
            }
            root_count
        }

        /// Parallel row-band run-CCL across `exec`: each worker joins its row
        /// band independently in persistent worker scratch, band 0 is swapped
        /// zero-copy into `self`, subsequent bands are offset into place, and
        /// only the single seam row between adjacent bands is stitched on the
        /// calling thread (updating `RunBounds.excess` by exact seam link count
        /// so `has_hole()` and component roots match serial bit-for-bit).
        pub(crate) fn join_rows_with_executor(
            &mut self,
            runs: &[RowRun],
            offsets: &[usize],
            height: usize,
            exec: &impl eidos_core::BandExecutor,
        ) -> usize {
            if exec.worker_count() <= 1 || height < 32 || runs.len() < 128 {
                return self.join_rows(runs, offsets, 0..height, 0);
            }
            let needed = exec.worker_count();
            if self.workers.0.len() < needed {
                self.workers.0.resize_with(needed, || {
                    eidos_core::sync::Mutex::new(JoinBandWorker::default())
                });
            }
            for slot in &mut self.workers.0 {
                let w = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                w.active = false;
            }
            let workers_ref = &self.workers.0;
            let overflow = eidos_core::sync::Mutex::new(Vec::<(usize, JoinBandWorker)>::new());

            let run_band = |worker: &mut JoinBandWorker, y_range: core::ops::Range<usize>| {
                worker.y_start = y_range.start;
                worker.y_end = y_range.end;
                let run_base = offsets[y_range.start];
                let run_end = offsets[y_range.end];
                let band_runs = run_end - run_base;
                if worker.label.len() < band_runs {
                    worker.label.resize(band_runs, 0);
                }
                let (mut root_count, mut laid) = (0usize, 0usize);
                for y in y_range.clone() {
                    let row_start = offsets[y];
                    let row_end = offsets[y + 1];
                    if row_start >= row_end {
                        continue;
                    }
                    let above_start = if y == y_range.start {
                        row_start
                    } else {
                        offsets[y - 1]
                    };
                    let need_sets = root_count + (row_end - row_start);
                    if worker.parent.len() < need_sets {
                        worker.parent.resize(need_sets, 0);
                        worker.bounds.resize(need_sets, RunBounds::default());
                    }
                    let mut sets = Sets {
                        parent: &mut worker.parent,
                        bounds: &mut worker.bounds,
                    };
                    root_count = sets.join_row(
                        &runs[run_base..run_end],
                        &mut worker.label,
                        (
                            above_start - run_base,
                            row_start - run_base,
                            row_end - run_base,
                        ),
                        y,
                        root_count,
                        &mut laid,
                    );
                }
                worker.root_count = root_count;
                worker.active = true;
            };

            exec.run_bands(height, |band_idx, y_range| {
                if let Some(slot) = workers_ref.get(band_idx) {
                    let mut w = match slot.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    run_band(&mut w, y_range);
                } else {
                    let mut local = JoinBandWorker::default();
                    run_band(&mut local, y_range);
                    let mut guard = match overflow.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    guard.push((band_idx, local));
                }
            });

            let mut extra = match overflow.into_inner() {
                Ok(v) => v,
                Err(p) => p.into_inner(),
            };
            if !extra.is_empty() {
                extra.sort_unstable_by_key(|(idx, _)| *idx);
            }

            let mut total_roots = 0usize;
            for slot in &mut self.workers.0 {
                let w = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                if w.active {
                    total_roots += w.root_count;
                }
            }
            for (_, w) in &extra {
                total_roots += w.root_count;
            }

            let mut base_root = 0usize;
            let mut swapped_first = false;
            let mut seams = [0usize; 16];
            let mut seam_count = 0usize;
            let mut extra_seams = Vec::new();
            let mut push_seam = |y: usize| {
                if y > 0 {
                    if seam_count < seams.len() {
                        seams[seam_count] = y;
                        seam_count += 1;
                    } else {
                        extra_seams.push(y);
                    }
                }
            };

            let Self {
                label,
                parent,
                bounds,
                workers,
            } = self;
            for slot in &mut workers.0 {
                let w = match slot.get_mut() {
                    Ok(w) => w,
                    Err(p) => p.into_inner(),
                };
                if !w.active {
                    continue;
                }
                if !swapped_first {
                    core::mem::swap(label, &mut w.label);
                    core::mem::swap(parent, &mut w.parent);
                    core::mem::swap(bounds, &mut w.bounds);
                    if label.len() < runs.len() {
                        label.resize(runs.len(), 0);
                    }
                    if parent.len() < total_roots {
                        parent.resize(total_roots, 0);
                        bounds.resize(total_roots, RunBounds::default());
                    }
                    if w.label.capacity() < runs.len() {
                        w.label.reserve_exact(runs.len() - w.label.len());
                    }
                    if w.parent.capacity() < total_roots {
                        w.parent.reserve_exact(total_roots - w.parent.len());
                    }
                    if w.bounds.capacity() < total_roots {
                        w.bounds.reserve_exact(total_roots - w.bounds.len());
                    }
                    base_root = w.root_count;
                    swapped_first = true;
                } else {
                    push_seam(w.y_start);
                    let run_base = offsets[w.y_start];
                    let run_end = offsets[w.y_end];
                    let base_u32 = base_root as u32;
                    for (dst, &src) in label[run_base..run_end]
                        .iter_mut()
                        .zip(&w.label[..run_end - run_base])
                    {
                        *dst = src + base_u32;
                    }
                    let rc = w.root_count;
                    for (dst, &src) in parent[base_root..base_root + rc]
                        .iter_mut()
                        .zip(&w.parent[..rc])
                    {
                        *dst = src + base_u32;
                    }
                    bounds[base_root..base_root + rc].copy_from_slice(&w.bounds[..rc]);
                    base_root += rc;
                }
            }
            if !swapped_first {
                if label.len() < runs.len() {
                    label.resize(runs.len(), 0);
                }
                if parent.len() < total_roots {
                    parent.resize(total_roots, 0);
                    bounds.resize(total_roots, RunBounds::default());
                }
            }
            for (_, w) in &extra {
                push_seam(w.y_start);
                let run_base = offsets[w.y_start];
                let run_end = offsets[w.y_end];
                let base_u32 = base_root as u32;
                for (dst, &src) in label[run_base..run_end]
                    .iter_mut()
                    .zip(&w.label[..run_end - run_base])
                {
                    *dst = src + base_u32;
                }
                let rc = w.root_count;
                for (dst, &src) in parent[base_root..base_root + rc]
                    .iter_mut()
                    .zip(&w.parent[..rc])
                {
                    *dst = src + base_u32;
                }
                bounds[base_root..base_root + rc].copy_from_slice(&w.bounds[..rc]);
                base_root += rc;
            }

            // Stitch each inter-band seam row `y` against `y - 1`.
            let mut sets = Sets { parent, bounds };
            let stitch_seam = |sets: &mut Sets<'_>, seam_y: usize| {
                let above_start = offsets[seam_y - 1];
                let row_start = offsets[seam_y];
                let row_end = offsets[seam_y + 1];
                let above_runs = &runs[above_start..row_start];
                let row_runs = &runs[row_start..row_end];
                let mut first_above = 0usize;
                for (i, &run) in row_runs.iter().enumerate() {
                    while first_above < above_runs.len()
                        && above_runs[first_above].end_x < run.start_x
                    {
                        first_above += 1;
                    }
                    let mut above = first_above;
                    if above < above_runs.len() && above_runs[above].start_x <= run.end_x {
                        let mut root = sets.find_root(label[row_start + i]);
                        while above < above_runs.len() && above_runs[above].start_x <= run.end_x {
                            let other = sets.find_root(label[above_start + above]);
                            if other != root {
                                let (low, high) = (root.min(other), root.max(other));
                                sets.set_parent(high, low);
                                let merged = *sets.bounds_mut(high);
                                sets.bounds_mut(low).merge(&merged);
                                root = low;
                            }
                            above += 1;
                        }
                        let links = above - first_above;
                        sets.bounds_mut(root).excess += links as i32;
                    }
                }
            };
            for &seam_y in &seams[..seam_count] {
                stitch_seam(&mut sets, seam_y);
            }
            for &seam_y in &extra_seams {
                stitch_seam(&mut sets, seam_y);
            }
            total_roots
        }

        #[cfg(test)]
        #[allow(clippy::type_complexity)]
        pub(crate) fn debug_capacities(
            &mut self,
        ) -> ((usize, usize, usize), Vec<(usize, usize, usize)>) {
            let main = (
                self.label.capacity(),
                self.parent.capacity(),
                self.bounds.capacity(),
            );
            let workers = self
                .workers
                .0
                .iter_mut()
                .map(|s| {
                    let w = match s.get_mut() {
                        Ok(w) => w,
                        Err(p) => p.into_inner(),
                    };
                    (w.label.capacity(), w.parent.capacity(), w.bounds.capacity())
                })
                .collect();
            (main, workers)
        }

        #[inline(always)]
        fn join_row(
            &mut self,
            runs: &[RowRun],
            offsets: &[usize],
            y: usize,
            root_count: usize,
            laid: &mut usize,
        ) -> usize {
            let Some(&row_start) = offsets.get(y) else {
                return root_count;
            };
            let Some(&row_end) = offsets.get(y + 1) else {
                return root_count;
            };
            if row_start >= row_end {
                return root_count;
            }
            let above_start = match y {
                0 => row_start,
                _ => offsets.get(y - 1).copied().unwrap_or(row_start),
            };
            if row_end > runs.len().min(self.label.len()) {
                return root_count;
            }
            // A row can start at most as many new sets as it has runs.
            self.grow_sets(root_count + (row_end - row_start));
            Sets {
                parent: &mut self.parent,
                bounds: &mut self.bounds,
            }
            .join_row(
                runs,
                &mut self.label,
                (above_start, row_start, row_end),
                y,
                root_count,
                laid,
            )
        }

        /// The root of run `run`'s set (path halving on the way).
        pub(crate) fn root_of_run(&mut self, run: usize) -> u32 {
            let node = self.label[run];
            Sets {
                parent: &mut self.parent,
                bounds: &mut self.bounds,
            }
            .find_root(node)
        }
    }

    /// `parent` and `bounds` of a [`JoinTables`], borrowed for one row, and
    /// only ever given values read from the tables or stored by
    /// [`Self::join_row`]: the invariant's argument that every such value is
    /// below their common length is what the unchecked accesses use.
    struct Sets<'a> {
        parent: &'a mut [u32],
        bounds: &'a mut [RunBounds],
    }

    impl Sets<'_> {
        /// Joins row `y`'s runs, `row_start..row_end` of `runs`, to the runs
        /// `above_start..row_start` of the row above, writes their labels and
        /// returns the new set count.
        ///
        /// Whether a run starts a set or joins one is a coin toss to a
        /// branch predictor, so it is no branch: every run has an empty set
        /// waiting for it, a run that touches no run above joins that one,
        /// and only such a run uses it up. The sets `root_count..laid` are
        /// waiting from earlier rows; a row with more runs adds to them.
        ///
        /// # Panics
        /// When the rows are not inside `runs` and `labels`, or the tables
        /// do not hold a set more per run of the row.
        #[inline(always)]
        #[allow(unsafe_code)]
        fn join_row(
            &mut self,
            runs: &[RowRun],
            labels: &mut [u32],
            (above_start, row_start, row_end): (usize, usize, usize),
            y: usize,
            mut root_count: usize,
            laid: &mut usize,
        ) -> usize {
            assert!(above_start <= row_start && row_start <= row_end);
            assert!(row_end <= runs.len() && row_end <= labels.len());
            let sets = root_count + (row_end - row_start);
            if *laid < sets {
                for (parent, set) in self.parent[*laid..sets].iter_mut().zip(*laid as u32..) {
                    *parent = set;
                }
                self.bounds[*laid..sets].fill(RunBounds::default());
                *laid = sets;
            }
            assert!(sets <= self.parent.len() && sets <= self.bounds.len());
            let (runs, labels) = (runs.as_ptr(), labels.as_mut_ptr());
            let sides_of = SidesOfRow::new(y);
            // The first run above that reaches this run or a later one.
            let mut above = above_start;
            let mut index = row_start;
            // SAFETY, of every access below: `index < row_end` and
            // `above < row_start` (at the top, and where `above` moves on),
            // and `next` is read below `row_start`: all inside both slices.
            // `root_count` grows by at most one a run, so it is below
            // `sets`, inside the tables and laid out; every other label is
            // one of the row above.
            'reached: {
                if above >= row_start || index >= row_end {
                    break 'reached;
                }
                let mut over = unsafe { RunWord::read(runs.add(above)) };
                while index < row_end {
                    let run = unsafe { RunWord::read(runs.add(index)) };
                    let (start, end) = (run.start(), run.end());
                    while over.end() < start {
                        above += 1;
                        if above == row_start {
                            break 'reached;
                        }
                        over = unsafe { RunWord::read(runs.add(above)) };
                    }
                    let apart = over.start() > end;
                    let set = core::hint::select_unpredictable(apart, root_count as u32, unsafe {
                        *labels.add(above)
                    });
                    root_count += usize::from(apart);
                    let mut root = self.find_root(set);
                    let mut excess = -i32::from(apart);
                    loop {
                        let next = above + 1;
                        if next >= row_start {
                            break;
                        }
                        let after = unsafe { RunWord::read(runs.add(next)) };
                        if after.start() > end {
                            break;
                        }
                        (above, over) = (next, after);
                        excess += 1;
                        let other = self.find_root(unsafe { *labels.add(next) });
                        if other != root {
                            let (low, high) = (root.min(other), root.max(other));
                            self.set_parent(high, low);
                            let merged = *self.bounds_mut(high);
                            self.bounds_mut(low).merge(&merged);
                            root = low;
                        }
                    }
                    unsafe { *labels.add(index) = root };
                    self.bounds_mut(root).add_run(sides_of.run(run), excess);
                    index += 1;
                }
            }
            // No run above reaches the rest.
            for index in index..row_end {
                // SAFETY: as above.
                unsafe {
                    *labels.add(index) = root_count as u32;
                    let run = RunWord::read(runs.add(index));
                    self.bounds_mut(root_count as u32)
                        .add_run(sides_of.run(run), -1);
                }
                root_count += 1;
            }
            root_count
        }

        /// `parent[set]`, for `set` a label or parent value.
        #[inline(always)]
        #[allow(unsafe_code)]
        fn parent(&self, set: u32) -> u32 {
            debug_assert!(
                (set as usize) < self.parent.len(),
                "set {set} outside the tables"
            );
            // SAFETY: `set` is a value read from the tables or stored by
            // `join_row` (every caller in this module), so below the tables'
            // common length by `JoinTables`' invariant.
            unsafe { *self.parent.get_unchecked(set as usize) }
        }

        /// `parent[set] = to`, both label or parent values.
        #[inline(always)]
        #[allow(unsafe_code)]
        fn set_parent(&mut self, set: u32, to: u32) {
            debug_assert!(
                (set as usize) < self.parent.len(),
                "set {set} outside the tables"
            );
            debug_assert!(
                (to as usize) < self.parent.len(),
                "set {to} outside the tables"
            );
            // SAFETY: as `parent`; `to` is such a value too, so the store
            // keeps the invariant.
            unsafe { *self.parent.get_unchecked_mut(set as usize) = to }
        }

        /// `bounds[set]`, for `set` a label or parent value.
        #[inline(always)]
        #[allow(unsafe_code)]
        fn bounds_mut(&mut self, set: u32) -> &mut RunBounds {
            debug_assert!(
                (set as usize) < self.bounds.len(),
                "set {set} outside the tables"
            );
            // SAFETY: as `parent`; `bounds` has `parent`'s length (`grow`).
            unsafe { self.bounds.get_unchecked_mut(set as usize) }
        }

        /// The root of `node`'s set, `node` a label or parent value. Most
        /// runs already point directly at their root, so checking `up == node`
        /// avoids a second dependent load; one-hop children resolve on the
        /// second read without writing, and longer paths are halved as they
        /// are walked (storing parent values only).
        #[inline(always)]
        fn find_root(&mut self, node: u32) -> u32 {
            let up = self.parent(node);
            if up == node {
                return node;
            }
            let up2 = self.parent(up);
            if up2 == up {
                return up;
            }
            let mut node = up;
            while self.parent(node) != node {
                let grandparent = self.parent(self.parent(node));
                self.set_parent(node, grandparent);
                node = grandparent;
            }
            node
        }
    }
}

/// Neighbour bits in [`DIRECTIONS`] order for an 8-neighbour window packed as
/// `above | ((middle & 1) << 3) | ((middle & 4) << 2) | (below << 5)` (the
/// centre pixel of a traced border point is always foreground and is omitted).
const NEIGHBOUR_BITS: [u8; 256] = neighbour_bits_table();

const fn neighbour_bits_table() -> [u8; 256] {
    let mut table = [0u8; 256];
    let mut window = 0usize;
    while window < 256 {
        let above = window & 7;
        let mid_left = (window >> 3) & 1;
        let mid_right = (window >> 4) & 1;
        let below = (window >> 5) & 7;
        table[window] = (mid_right
            | (((below >> 2) & 1) << 1)
            | (((below >> 1) & 1) << 2)
            | ((below & 1) << 3)
            | (mid_left << 4)
            | ((above & 1) << 5)
            | (((above >> 1) & 1) << 6)
            | (((above >> 2) & 1) << 7)) as u8;
        window += 1;
    }
    table
}

/// Elements of a plane that clearing costs no more than clearing one run's
/// words: 64 bytes, at a store or two against a run's twenty instructions.
#[cfg(target_pointer_width = "32")]
const UNPAINT_LEN: usize = 16;
#[cfg(not(target_pointer_width = "32"))]
const UNPAINT_LEN: usize = 64;

/// One bit per pixel, with a one-pixel background border so neighbour reads
/// never leave the plane: `foreground` holds the surviving components being
/// walked, cleared back to zero after each batch via [`Self::unpaint_runs`] so
/// steady-state frames of the same size avoid full-plane zeroing. `foreground`
/// has a row pitch of a whole number of 64-bit words and is stored as bytes
/// (bit `k` of a row is bit `k % 8` of its byte `k / 8`), so a 3x3 window is
/// three two-byte loads at one shift.
#[derive(Clone, Debug, Default)]
struct BitPlanes {
    words_per_row: usize,
    last_size: (usize, usize),
    #[cfg(target_pointer_width = "32")]
    foreground: Vec<u32>,
    #[cfg(not(target_pointer_width = "32"))]
    foreground: Vec<u8>,
    /// [`NEXT_DIRECTION`] with the step baked in for this row pitch:
    /// `bit delta * 8 + direction`, rebuilt when the pitch changes.
    #[cfg(not(target_pointer_width = "32"))]
    steps: Vec<i32>,
    #[cfg(not(target_pointer_width = "32"))]
    steps_pitch: usize,
    /// With the SIMD lanes: one byte per plane pixel, its 8-neighbour
    /// occupancy in [`DIRECTIONS`] order (the [`NEIGHBOUR_BITS`] of its
    /// window), refreshed for the rows of every paint, and `steps` indexed
    /// by that byte (`code << 3 | back`), so a border step reads one byte.
    #[cfg(not(target_pointer_width = "32"))]
    codes: Vec<u8>,
    #[cfg(not(target_pointer_width = "32"))]
    code_bytes: Vec<u8>,
    #[cfg(not(target_pointer_width = "32"))]
    steps8: Vec<i32>,
    /// True when the neighbour-code SIMD lane is enabled and allocated.
    #[cfg(not(target_pointer_width = "32"))]
    codes_on: bool,
    /// True when `codes` was refreshed for the current painted `walk` batch
    /// (skipped on sparse frames where direct bitplane tracing avoids writing
    /// hundreds of KB of `codes`).
    #[cfg(not(target_pointer_width = "32"))]
    codes_ready: bool,
    /// Tests turn the lanes off to compare them with the scalar walk.
    #[cfg(all(test, not(target_pointer_width = "32")))]
    lanes_off: bool,
    /// Point buffer of the chain-compressed walk ([`Self::trace_chain_bits`]).
    chain: Vec<PointI>,
}

impl BitPlanes {
    #[inline]
    fn foreground_bytes(&self) -> usize {
        #[cfg(target_pointer_width = "32")]
        {
            self.foreground.len() * size_of::<u32>()
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            self.foreground.len()
        }
    }

    #[inline]
    fn capacity_bytes(&self) -> usize {
        #[cfg(target_pointer_width = "32")]
        {
            self.foreground.capacity() * size_of::<u32>()
                + self.chain.capacity() * size_of::<PointI>()
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            self.foreground.capacity()
                + self.steps.capacity() * size_of::<i32>()
                + self.steps8.capacity() * size_of::<i32>()
                + self.codes.capacity()
                + self.code_bytes.capacity()
                + self.chain.capacity() * size_of::<PointI>()
        }
    }

    #[inline(always)]
    fn pitch_bits(&self) -> usize {
        #[cfg(target_pointer_width = "32")]
        {
            self.words_per_row * 32
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            self.words_per_row * 64
        }
    }

    /// Ensures `foreground` and the step tables are sized for `width x height`.
    /// Because [`Self::unpaint_runs`] clears every painted run after each
    /// trace batch, steady-state frames of the same size skip full-plane
    /// zeroing completely.
    fn ensure_size(&mut self, width: usize, height: usize) {
        #[cfg(target_pointer_width = "32")]
        {
            if self.last_size == (width, height) {
                return;
            }
            // Two border columns plus spare bits so 3-pixel windows at row end
            // always have a following word in bounds.
            self.words_per_row = (width + 3).div_ceil(32);
            let words = self.words_per_row * (height + 2) + 1;
            self.foreground.clear();
            self.foreground.resize(words, 0);
            self.last_size = (width, height);
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            let codes_on = self.lanes();
            if self.last_size == (width, height) && self.codes_on == codes_on {
                return;
            }
            // Two border columns plus spare bits, so a three-pixel window that
            // starts in a row's last bits can always read the next word.
            self.words_per_row = (width + 3).div_ceil(64);
            let words = self.words_per_row * (height + 2);
            self.foreground.clear();
            // One spare byte, so a window read never leaves the plane.
            self.foreground.resize(words * 8 + 1, 0);
            let pitch = self.words_per_row * 64;
            self.codes_on = codes_on;
            // On `no_std` / 32-bit targets without SIMD neighbour-code lanes,
            // read `direction` directly from the static flash table
            // `NEXT_DIRECTION` with an 8-element stack delta array, avoiding all
            // 24 KiB of heap step tables (`steps` + `steps8`).
            let need_steps = self.codes_on || !COMPACT_FLASH_STEPS;
            if need_steps
                && (self.steps_pitch != pitch
                    || self.steps.len() != NEXT_DIRECTION.len()
                    || (self.codes_on && self.steps8.len() != STEP8_TABLE_LEN))
            {
                self.steps.clear();
                self.steps
                    .extend(NEXT_DIRECTION.iter().copied().map(|entry| {
                        let direction = usize::from(entry & 7);
                        let (dx, dy) = DIRECTIONS[direction];
                        (dx + dy * pitch as i32) * 8 + direction as i32
                    }));
                if self.codes_on {
                    self.steps8.clear();
                    self.steps8.extend(
                        (0..256usize)
                            .flat_map(|code| {
                                let window = window_of_code(code as u8);
                                (0..8).map(move |back| (window << 3) | back)
                            })
                            .map(|index| self.steps[index]),
                    );
                }
                self.steps_pitch = pitch;
            }
            if self.codes_on && self.codes.len() < pitch * (height + 2) {
                self.codes.resize(pitch * (height + 2), 0);
            }
            self.last_size = (width, height);
        }
    }

    /// The SIMD neighbour-code lanes run (and, in tests, are not turned off).
    #[cfg(not(target_pointer_width = "32"))]
    #[inline(always)]
    fn lanes(&self) -> bool {
        #[cfg(test)]
        if self.lanes_off {
            return false;
        }
        lanes_available()
    }

    /// Refreshes the neighbour codes only when the painted `walk` batch is
    /// dense enough to amortise scanning and writing `rows.len() * pitch`
    /// bytes of `self.codes`; otherwise leaves `codes_ready = false` so
    /// `trace_with_chain` reads directly from the 8x smaller `foreground`
    /// bitplane (bit-exact output, zero L2/L3 thrashing on sparse frames).
    #[inline]
    fn refresh_codes_if_dense(
        &mut self,
        rows: core::ops::Range<usize>,
        walk_runs: usize,
        width: usize,
    ) {
        #[cfg(target_pointer_width = "32")]
        {
            let _ = (rows, walk_runs, width);
        }
        #[cfg(not(target_pointer_width = "32"))]
        if self.codes_on
            && rows.start < rows.end
            && walk_runs.saturating_mul(16) >= rows.len().saturating_mul(width)
        {
            self.refresh_codes(rows);
            self.codes_ready = true;
        } else {
            self.codes_ready = false;
        }
    }

    /// Refreshes the neighbour codes of image rows `rows` after a paint
    /// (a no-op without the lanes). Only the painted rows' foreground
    /// pixels are walked, and components never touch, so the rows around
    /// them need no refresh.
    #[cfg(not(target_pointer_width = "32"))]
    #[inline]
    fn refresh_codes(&mut self, rows: core::ops::Range<usize>) {
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if self.codes_on && rows.start < rows.end {
            rvv::neighbour_codes(
                &self.foreground,
                self.words_per_row * 64,
                rows.start + 1..rows.end + 1,
                &mut self.codes,
                &mut self.code_bytes,
            );
        }
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        if self.codes_on && rows.start < rows.end {
            x86::neighbour_codes(
                &self.foreground,
                self.words_per_row * 64,
                rows.start + 1..rows.end + 1,
                &mut self.codes,
                &mut self.code_bytes,
            );
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if self.codes_on && rows.start < rows.end {
            neon::neighbour_codes(
                &self.foreground,
                self.words_per_row * 64,
                rows.start + 1..rows.end + 1,
                &mut self.codes,
                &mut self.code_bytes,
            );
        }
        #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
        let _ = rows;
    }

    /// Sets the bits of every run of `kept` (`(index into all_runs, image
    /// row)`).
    fn paint_runs(&mut self, all_runs: &[RowRun], kept: &[(u32, u32)]) {
        let words_per_row = self.words_per_row;
        let height = self.last_size.1;
        #[cfg(target_pointer_width = "32")]
        {
            let max_col = words_per_row * 32 - 1;
            let fg_ptr = self.foreground.as_mut_ptr();
            let fg_len = self.foreground.len();
            let runs_ptr = all_runs.as_ptr();
            let runs_len = all_runs.len();
            for &(index, y) in kept {
                let idx = index as usize;
                let y_usize = y as usize;
                if idx >= runs_len || y_usize >= height {
                    continue;
                }
                #[allow(unsafe_code)]
                // SAFETY: Checked `idx < runs_len`.
                let run = unsafe { *runs_ptr.add(idx) };
                let (start, last) = (usize::from(run.start_x) + 1, usize::from(run.end_x));
                if start > last || last >= max_col {
                    continue;
                }
                let row = (y_usize + 1) * words_per_row;
                let (first_word, last_word) = (row + (start >> 5), row + (last >> 5));
                if last_word >= fg_len {
                    continue;
                }
                let low_mask = u32::MAX << (start & 31);
                let high_mask = u32::MAX >> (31 - (last & 31));
                #[allow(unsafe_code)]
                // SAFETY: Checked `first_word <= last_word < fg_len`.
                unsafe {
                    if first_word == last_word {
                        *fg_ptr.add(first_word) |= low_mask & high_mask;
                    } else {
                        *fg_ptr.add(first_word) |= low_mask;
                        let mut cur = fg_ptr.add(first_word + 1);
                        let end = fg_ptr.add(last_word);
                        while cur < end {
                            *cur = u32::MAX;
                            cur = cur.add(1);
                        }
                        *end |= high_mask;
                    }
                }
            }
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            let max_col = words_per_row * 64 - 1;
            let foreground = self.foreground.as_mut_slice();
            #[cfg(target_pointer_width = "64")]
            #[allow(unsafe_code)]
            if (foreground.as_ptr() as usize) & 7 == 0 {
                let word_bytes = foreground.len() & !7;
                // SAFETY: `foreground` is verified 8-byte aligned, `word_bytes` is a
                // multiple of 8 within `foreground.len()`, and `u64` accepts all bit patterns.
                let (pre, fg64, _) = unsafe { foreground[..word_bytes].align_to_mut::<u64>() };
                debug_assert!(pre.is_empty());
                let fg_ptr = fg64.as_mut_ptr();
                let fg_len = fg64.len();
                let runs_ptr = all_runs.as_ptr();
                let runs_len = all_runs.len();
                for &(index, y) in kept {
                    let idx = index as usize;
                    let y_usize = y as usize;
                    if idx >= runs_len || y_usize >= height {
                        continue;
                    }
                    // SAFETY: Checked `idx < runs_len`.
                    let run = unsafe { *runs_ptr.add(idx) };
                    let (start, last) = (usize::from(run.start_x) + 1, usize::from(run.end_x));
                    if start > last || last >= max_col {
                        continue;
                    }
                    let row = (y_usize + 1) * words_per_row;
                    let (first_word, last_word) = (row + (start >> 6), row + (last >> 6));
                    if last_word >= fg_len {
                        continue;
                    }
                    let low_mask = u64::MAX << (start & 63);
                    let high_mask = u64::MAX >> (63 - (last & 63));
                    // SAFETY: Checked `first_word <= last_word < fg_len`.
                    unsafe {
                        if first_word == last_word {
                            let p = fg_ptr.add(first_word);
                            *p = (u64::from_le(*p) | (low_mask & high_mask)).to_le();
                        } else {
                            let p0 = fg_ptr.add(first_word);
                            *p0 = (u64::from_le(*p0) | low_mask).to_le();
                            let mut cur = fg_ptr.add(first_word + 1);
                            let end = fg_ptr.add(last_word);
                            while cur < end {
                                *cur = u64::MAX;
                                cur = cur.add(1);
                            }
                            *end = (u64::from_le(*end) | high_mask).to_le();
                        }
                    }
                }
                return;
            }
            let mut or_word = |word: usize, bits: u64| {
                let bytes: &mut [u8; 8] = (&mut foreground[word * 8..word * 8 + 8])
                    .try_into()
                    .expect("an eight-byte range is eight bytes");
                *bytes = (u64::from_le_bytes(*bytes) | bits).to_le_bytes();
            };
            for &(index, y) in kept {
                let y_usize = y as usize;
                let run = all_runs[index as usize];
                let (start, last) = (usize::from(run.start_x) + 1, usize::from(run.end_x));
                if y_usize >= height || start > last || last >= max_col {
                    continue;
                }
                let row = (y_usize + 1) * words_per_row;
                let (first_word, last_word) = (row + start / 64, row + last / 64);
                let low_mask = u64::MAX << (start % 64);
                let high_mask = u64::MAX >> (63 - last % 64);
                let one_word = first_word == last_word;
                let low = low_mask & if one_word { high_mask } else { u64::MAX };
                let high = high_mask & if one_word { low_mask } else { u64::MAX };
                for word in first_word + 1..last_word {
                    or_word(word, u64::MAX);
                }
                or_word(first_word, low);
                or_word(last_word, high);
            }
        }
    }

    /// Clears every word touched by `kept` (in scan order), restoring
    /// `foreground` to all-zero after tracing the batch: the rows they span
    /// at once where that is less work, else their own words.
    fn unpaint_runs(&mut self, all_runs: &[RowRun], kept: &[(u32, u32)]) {
        if let (Some(&(_, first)), Some(&(_, last))) = (kept.first(), kept.last()) {
            #[cfg(target_pointer_width = "32")]
            let row_len = self.words_per_row;
            #[cfg(not(target_pointer_width = "32"))]
            let row_len = self.words_per_row * 8;
            let rows = (first as usize + 1) * row_len..(last as usize + 2) * row_len;
            debug_assert!(kept.is_sorted_by_key(|&(_, y)| y));
            if rows.len() / UNPAINT_LEN <= kept.len()
                && let Some(rows) = self.foreground.get_mut(rows)
            {
                rows.fill(0);
                return;
            }
        }
        let words_per_row = self.words_per_row;
        #[cfg(target_pointer_width = "32")]
        {
            let fg_ptr = self.foreground.as_mut_ptr();
            let fg_len = self.foreground.len();
            let runs_ptr = all_runs.as_ptr();
            let runs_len = all_runs.len();
            for &(index, y) in kept {
                let idx = index as usize;
                if idx >= runs_len {
                    continue;
                }
                #[allow(unsafe_code)]
                // SAFETY: Checked `idx < runs_len`.
                let run = unsafe { *runs_ptr.add(idx) };
                let row = (y as usize + 1) * words_per_row;
                let (start, last) = (usize::from(run.start_x) + 1, usize::from(run.end_x));
                let (first_word, last_word) = (row + (start >> 5), row + (last >> 5));
                if first_word > last_word || last_word >= fg_len {
                    continue;
                }
                #[allow(unsafe_code)]
                // SAFETY: Checked `first_word <= last_word < fg_len`.
                unsafe {
                    let mut cur = fg_ptr.add(first_word);
                    let end = fg_ptr.add(last_word);
                    loop {
                        *cur = 0;
                        if cur == end {
                            break;
                        }
                        cur = cur.add(1);
                    }
                }
            }
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            let foreground = self.foreground.as_mut_slice();
            #[cfg(target_pointer_width = "64")]
            #[allow(unsafe_code)]
            if (foreground.as_ptr() as usize) & 7 == 0 {
                let word_bytes = foreground.len() & !7;
                // SAFETY: `foreground` is verified 8-byte aligned, `word_bytes` is a
                // multiple of 8 within `foreground.len()`, and `u64` accepts all bit patterns.
                let (pre, fg64, _) = unsafe { foreground[..word_bytes].align_to_mut::<u64>() };
                debug_assert!(pre.is_empty());
                let fg_ptr = fg64.as_mut_ptr();
                let fg_len = fg64.len();
                let runs_ptr = all_runs.as_ptr();
                let runs_len = all_runs.len();
                for &(index, y) in kept {
                    let idx = index as usize;
                    if idx >= runs_len {
                        continue;
                    }
                    // SAFETY: Checked `idx < runs_len`.
                    let run = unsafe { *runs_ptr.add(idx) };
                    let row = (y as usize + 1) * words_per_row;
                    let (start, last) = (usize::from(run.start_x) + 1, usize::from(run.end_x));
                    let (first_word, last_word) = (row + (start >> 6), row + (last >> 6));
                    if first_word > last_word || last_word >= fg_len {
                        continue;
                    }
                    // SAFETY: Checked `first_word <= last_word < fg_len`.
                    unsafe {
                        let mut cur = fg_ptr.add(first_word);
                        let end = fg_ptr.add(last_word);
                        loop {
                            *cur = 0;
                            if cur == end {
                                break;
                            }
                            cur = cur.add(1);
                        }
                    }
                }
                return;
            }
            for &(index, y) in kept {
                let run = all_runs[index as usize];
                let row = (y as usize + 1) * words_per_row;
                let (start, last) = (usize::from(run.start_x) + 1, usize::from(run.end_x));
                let (first_word, last_word) = (row + start / 64, row + last / 64);
                foreground[first_word * 8..(last_word + 1) * 8].fill(0);
            }
        }
    }

    /// Suzuki-Abe outer-border following from `start`, whose neighbour in
    /// direction `from` is background: find the first foreground neighbour
    /// clockwise from `from`, then repeatedly search counter-clockwise from
    /// the previous pixel until the walk returns to `start` from that first
    /// neighbour, pushing points to `points`.
    #[inline(never)]
    fn trace<const CHAIN_APPROX_SIMPLE: bool>(
        &mut self,
        start: (i32, i32),
        from: usize,
        points: &mut Vec<PointI>,
    ) {
        let mut chain = core::mem::take(&mut self.chain);
        self.trace_with_chain::<CHAIN_APPROX_SIMPLE>(start, from, &mut chain, points);
        self.chain = chain;
    }

    fn trace_with_chain<const CHAIN_APPROX_SIMPLE: bool>(
        &self,
        start: (i32, i32),
        from: usize,
        chain: &mut Vec<PointI>,
        points: &mut Vec<PointI>,
    ) {
        let pitch = self.pitch_bits();
        let start_bit = self.bit_position(start);
        let mut window = self.window(start_bit);
        let around = NEIGHBOUR_BITS[window];
        let Some(first_direction) = (0..8)
            .map(|step| (from + 8 - step) & 7)
            .find(|&direction| around & (1 << direction) != 0)
        else {
            points.push(point_i(start));
            return;
        };
        let (first_dx, first_dy) = DIRECTIONS[first_direction];
        let first_bit =
            start_bit.wrapping_add_signed(first_dx as isize + first_dy as isize * pitch as isize);
        if CHAIN_APPROX_SIMPLE {
            #[cfg(not(target_pointer_width = "32"))]
            if self.codes_ready {
                self.trace_chain_codes(
                    start_bit,
                    first_bit,
                    first_direction,
                    around.into(),
                    start,
                    chain,
                    points,
                );
                return;
            }
            self.trace_chain_bits(
                start_bit,
                first_bit,
                first_direction,
                window,
                start,
                chain,
                points,
            );
            return;
        }
        let mut current_bit = start_bit;
        let mut current = start;
        // Direction from `current` to the previous border pixel.
        let mut back = first_direction;
        let step_deltas = step_deltas_for_pitch(pitch as isize);
        loop {
            // `back` itself is foreground, so the search always succeeds.
            #[cfg(target_pointer_width = "32")]
            let (direction, next_bit) = {
                let dir =
                    usize::from(NEXT_DIRECTION[((window << 3) | back) & (STEP_TABLE_LEN - 1)] & 7);
                (
                    dir,
                    current_bit.wrapping_add_signed(step_deltas[dir].bit_delta),
                )
            };
            #[cfg(not(target_pointer_width = "32"))]
            let (direction, next_bit) = if COMPACT_FLASH_STEPS && !self.codes_on {
                let dir =
                    usize::from(NEXT_DIRECTION[((window << 3) | back) & (STEP_TABLE_LEN - 1)] & 7);
                (
                    dir,
                    current_bit.wrapping_add_signed(step_deltas[dir].bit_delta),
                )
            } else {
                let step_code = self.steps[(window << 3) | back];
                (
                    (step_code & 7) as usize,
                    current_bit.wrapping_add_signed((step_code >> 3) as isize),
                )
            };
            points.push(point_i(current));
            if next_bit == start_bit && current_bit == first_bit {
                break;
            }
            back = (direction + 4) & 7;
            current_bit = next_bit;
            current = step(current, direction);
            window = self.window(current_bit);
        }
    }

    /// Direct-bitplane chain-compressed border walk: keeps `pitch`, `fg_ptr`,
    /// `table`, `current_bit`, `back`, `(x, y)`, `prev_back`, and `len` in
    /// registers with zero neighbour-code state and zero `memset` zeroing.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn trace_chain_bits(
        &self,
        start_bit: usize,
        first_bit: usize,
        first_direction: usize,
        mut window: usize,
        start: (i32, i32),
        chain: &mut Vec<PointI>,
        points: &mut Vec<PointI>,
    ) {
        chain.clear();
        if chain.capacity() < 64 {
            chain.reserve(64);
        }
        let step_deltas = step_deltas_for_pitch(self.pitch_bits() as isize);
        #[cfg(target_pointer_width = "32")]
        let (fg_ptr, fg_len, pitch) = {
            let pitch = self.words_per_row;
            let fg_ptr = self.foreground.as_ptr();
            let fg_len = self.foreground.len();
            let start_word = start_bit.saturating_sub(1) >> 5;
            if start_bit == 0 || start_word < pitch || start_word + pitch + 1 >= fg_len {
                return;
            }
            (fg_ptr, fg_len, pitch)
        };
        #[cfg(not(target_pointer_width = "32"))]
        let (fg_ptr, fg_len, pitch, table) = {
            let pitch = self.words_per_row * 8;
            let foreground = self.foreground.as_slice();
            let fg_ptr = foreground.as_ptr();
            let fg_len = foreground.len();
            let start_byte = start_bit.saturating_sub(1) >> 3;
            if start_bit == 0 || start_byte < pitch || start_byte + pitch + 1 >= fg_len {
                return;
            }
            let table = if COMPACT_FLASH_STEPS {
                None
            } else {
                Some(step_table(&self.steps))
            };
            (fg_ptr, fg_len, pitch, table)
        };
        let _ = fg_len;
        let mut current_bit = start_bit;
        let (mut x, mut y) = start;
        let mut back = first_direction;
        // Peel iteration 0 so the hot loop tracks only `back` and `prev_back`
        // (eliminating a live `incoming` register): for step k >= 2,
        // `dir_{k-1} == dir_{k-2}` iff `back_k == back_{k-1}`.
        #[cfg(target_pointer_width = "32")]
        let (dir0, next_bit0, dx0, dy0) = {
            let dir =
                usize::from(NEXT_DIRECTION[((window << 3) | back) & (STEP_TABLE_LEN - 1)] & 7);
            let sd = step_deltas[dir];
            (
                dir,
                current_bit.wrapping_add_signed(sd.bit_delta),
                i32::from(sd.dx),
                i32::from(sd.dy),
            )
        };
        #[cfg(not(target_pointer_width = "32"))]
        let (dir0, next_bit0, dx0, dy0) = if let Some(table) = table {
            let step_code = table[((window << 3) | back) & (STEP_TABLE_LEN - 1)];
            let dir = (step_code & 7) as usize;
            let (dx, dy) = DIRECTIONS[dir];
            (
                dir,
                current_bit.wrapping_add_signed((step_code >> 3) as isize),
                dx,
                dy,
            )
        } else {
            let dir =
                usize::from(NEXT_DIRECTION[((window << 3) | back) & (STEP_TABLE_LEN - 1)] & 7);
            let sd = step_deltas[dir];
            (
                dir,
                current_bit.wrapping_add_signed(sd.bit_delta),
                i32::from(sd.dx),
                i32::from(sd.dy),
            )
        };
        if next_bit0 == start_bit && current_bit == first_bit {
            points.push(PointI { x, y });
            return;
        }
        #[allow(unsafe_code)]
        // SAFETY: `chain.capacity() >= 64` ensured above.
        unsafe {
            chain.as_mut_ptr().write(PointI { x, y });
        }
        back = (dir0 + 4) & 7;
        let mut prev_back = 8usize;
        current_bit = next_bit0;
        x += dx0;
        y += dy0;
        #[cfg(target_pointer_width = "32")]
        {
            debug_assert!(
                current_bit > 0
                    && ((current_bit - 1) >> 5) >= pitch
                    && ((current_bit - 1) >> 5) + pitch + 1 < fg_len
            );
            #[allow(unsafe_code)]
            // SAFETY: Same border-padding invariant as the loop body below.
            {
                window = unsafe { window_at_ptr32_unchecked(fg_ptr, pitch, current_bit) };
            }
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            debug_assert!(
                current_bit > 0
                    && ((current_bit - 1) >> 3) >= pitch
                    && ((current_bit - 1) >> 3) + pitch + 1 < fg_len
            );
            #[allow(unsafe_code)]
            // SAFETY: Same border-padding invariant as the loop body below.
            {
                window = unsafe { window_at_ptr_unchecked(fg_ptr, pitch, current_bit) };
            }
        }
        let mut len = 1usize;
        'walk: loop {
            let buf_ptr = chain.as_mut_ptr();
            let cap = chain.capacity();
            loop {
                #[cfg(target_pointer_width = "32")]
                let (direction, next_bit, dx, dy) = {
                    let dir = usize::from(
                        NEXT_DIRECTION[((window << 3) | back) & (STEP_TABLE_LEN - 1)] & 7,
                    );
                    let sd = step_deltas[dir];
                    (
                        dir,
                        current_bit.wrapping_add_signed(sd.bit_delta),
                        i32::from(sd.dx),
                        i32::from(sd.dy),
                    )
                };
                #[cfg(not(target_pointer_width = "32"))]
                let (direction, next_bit, dx, dy) = if let Some(table) = table {
                    let step_code = table[((window << 3) | back) & (STEP_TABLE_LEN - 1)];
                    let dir = (step_code & 7) as usize;
                    let (dx, dy) = DIRECTIONS[dir];
                    (
                        dir,
                        current_bit.wrapping_add_signed((step_code >> 3) as isize),
                        dx,
                        dy,
                    )
                } else {
                    let dir = usize::from(
                        NEXT_DIRECTION[((window << 3) | back) & (STEP_TABLE_LEN - 1)] & 7,
                    );
                    let sd = step_deltas[dir];
                    (
                        dir,
                        current_bit.wrapping_add_signed(sd.bit_delta),
                        i32::from(sd.dx),
                        i32::from(sd.dy),
                    )
                };
                let index = len - usize::from(back == prev_back);
                if index >= cap {
                    break;
                }
                #[allow(unsafe_code)]
                // SAFETY: `index < cap == chain.capacity()`, and `len` tracks the
                // exact initialized prefix `0..len`.
                unsafe {
                    buf_ptr.add(index).write(PointI { x, y });
                }
                len = index + 1;
                if next_bit == start_bit && current_bit == first_bit {
                    break 'walk;
                }
                prev_back = back;
                back = (direction + 4) & 7;
                current_bit = next_bit;
                x += dx;
                y += dy;
                #[cfg(target_pointer_width = "32")]
                {
                    debug_assert!(
                        current_bit > 0
                            && ((current_bit - 1) >> 5) >= pitch
                            && ((current_bit - 1) >> 5) + pitch + 1 < fg_len
                    );
                    #[allow(unsafe_code)]
                    // SAFETY: `paint_runs` only sets bits on interior rows
                    // `1..=height` and interior columns `1..=pitch*32 - 2`,
                    // leaving a 1-pixel zero border on all four sides and a
                    // spare trailing word in `foreground`. `start_bit` was
                    // validated above and every step advances strictly to a set
                    // foreground bit, so `word >= pitch` and
                    // `word + pitch + 1 < fg_len` hold at every step.
                    {
                        window = unsafe { window_at_ptr32_unchecked(fg_ptr, pitch, current_bit) };
                    }
                }
                #[cfg(not(target_pointer_width = "32"))]
                {
                    debug_assert!(
                        current_bit > 0
                            && ((current_bit - 1) >> 3) >= pitch
                            && ((current_bit - 1) >> 3) + pitch + 1 < fg_len
                    );
                    #[allow(unsafe_code)]
                    // SAFETY: `paint_runs` only sets bits on interior rows
                    // `1..=height` and interior columns `1..=pitch*8 - 2`,
                    // leaving a 1-pixel zero border on all four sides and a
                    // spare trailing byte in `foreground`. `start_bit` was
                    // validated above and every step advances strictly to a set
                    // foreground bit, so `byte >= pitch` and
                    // `byte + pitch + 1 < fg_len` hold at every step.
                    {
                        window = unsafe { window_at_ptr_unchecked(fg_ptr, pitch, current_bit) };
                    }
                }
            }
            #[allow(unsafe_code)]
            // SAFETY: Prefix `0..len` was initialized above before growing.
            unsafe {
                chain.set_len(len);
            }
            chain.reserve(cap);
        }
        #[allow(unsafe_code)]
        // SAFETY: Prefix `0..len` was initialized above (`len <= chain.capacity()`).
        unsafe {
            chain.set_len(len);
        }
        points.extend_from_slice(&chain[..len]);
    }

    /// Neighbour-code chain-compressed border walk (used when `refresh_codes`
    /// ran on dense batches).
    #[cfg(not(target_pointer_width = "32"))]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn trace_chain_codes(
        &self,
        start_bit: usize,
        first_bit: usize,
        first_direction: usize,
        mut window: usize,
        start: (i32, i32),
        chain: &mut Vec<PointI>,
        points: &mut Vec<PointI>,
    ) {
        if chain.len() < 64 {
            chain.resize(64, PointI { x: 0, y: 0 });
        }
        let codes = self.codes.as_slice();
        let steps8 = step8_table(&self.steps8, true);
        let mut current_bit = start_bit;
        let (mut x, mut y) = start;
        let mut back = first_direction;
        let mut incoming = 8usize;
        let mut previous = 9usize;
        let mut len = 0usize;
        'walk: loop {
            let buffer = chain.as_mut_slice();
            loop {
                let step_code = steps8[((window << 3) | back) & (STEP8_TABLE_LEN - 1)];
                let direction = (step_code & 7) as usize;
                let next_bit = current_bit.wrapping_add_signed((step_code >> 3) as isize);
                let index = len - usize::from(incoming == previous);
                let Some(slot) = buffer.get_mut(index) else {
                    break;
                };
                *slot = PointI { x, y };
                len = index + 1;
                if next_bit == start_bit && current_bit == first_bit {
                    break 'walk;
                }
                back = (direction + 4) & 7;
                previous = incoming;
                incoming = direction;
                current_bit = next_bit;
                let (dx, dy) = DIRECTIONS[direction];
                x += dx;
                y += dy;
                window = usize::from(codes[current_bit]);
            }
            let grown = chain.len() * 2;
            chain.resize(grown, PointI { x: 0, y: 0 });
        }
        points.extend_from_slice(&chain[..len]);
    }

    /// Linear bit index of pixel `(x, y)` in the padded plane.
    #[inline(always)]
    fn bit_position(&self, (x, y): (i32, i32)) -> usize {
        (y as usize + 1) * self.pitch_bits() + x as usize + 1
    }

    /// The 8-neighbour foreground window around linear bit `bit`, packed as
    /// `above | ((middle & 1) << 3) | ((middle & 4) << 2) | (below << 5)`.
    #[inline(always)]
    fn window(&self, bit: usize) -> usize {
        #[cfg(target_pointer_width = "32")]
        {
            let left = bit - 1;
            let word = left >> 5;
            let pitch = self.words_per_row;
            if word < pitch || word + pitch + 1 >= self.foreground.len() {
                return 0;
            }
            #[allow(unsafe_code)]
            // SAFETY: Verified `word >= pitch` and `word + pitch + 1 < foreground.len()`.
            unsafe {
                window_at_ptr32_unchecked(self.foreground.as_ptr(), pitch, bit)
            }
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
            window_at_ptr(
                self.foreground.as_ptr(),
                self.foreground.len(),
                self.words_per_row * 8,
                bit,
            )
        }
    }
}

/// Unchecked 8-neighbour foreground window read from aligned `u32` words
/// (used on 32-bit MCUs where 93.75% of pixels fit inside a single aligned
/// 32-bit `lw` per row, vs 75% for byte loads, with zero unaligned accesses).
///
/// # Safety
/// `bit >= 1`, `word = (bit - 1) >> 5` must satisfy `word >= pitch_words` and
/// `word + pitch_words + 1 < foreground_words.len()`.
#[cfg(any(target_pointer_width = "32", test))]
#[inline(always)]
#[allow(unsafe_code)]
unsafe fn window_at_ptr32_unchecked(ptr: *const u32, pitch_words: usize, bit: usize) -> usize {
    let left = bit - 1;
    let (word, shift) = (left >> 5, (left & 31) as u32);
    unsafe {
        let p = ptr.add(word);
        let p0 = p.sub(pitch_words);
        let p2 = p.add(pitch_words);
        if shift <= 29 {
            let r0 = ((*p0 >> shift) & 0b111) as usize;
            let r1 = ((*p >> shift) & 0b111) as usize;
            let r2 = ((*p2 >> shift) & 0b111) as usize;
            return r0 | ((r1 & 1) << 3) | ((r1 & 4) << 2) | (r2 << 5);
        }
        let rshift = 32 - shift;
        let r0 = (((*p0 >> shift) | (*p0.add(1) << rshift)) & 0b111) as usize;
        let r1 = (((*p >> shift) | (*p.add(1) << rshift)) & 0b111) as usize;
        let r2 = (((*p2 >> shift) | (*p2.add(1) << rshift)) & 0b111) as usize;
        r0 | ((r1 & 1) << 3) | ((r1 & 4) << 2) | (r2 << 5)
    }
}

/// The 8-neighbour foreground window around linear bit `bit` of a byte plane
/// with a pitch of `pitch` bytes, packed as
/// `above | ((middle & 1) << 3) | ((middle & 4) << 2) | (below << 5)` (the
/// centre pixel is always foreground during border tracing and is omitted).
#[cfg(not(target_pointer_width = "32"))]
#[inline(always)]
fn window_at_ptr(ptr: *const u8, fg_len: usize, pitch: usize, bit: usize) -> usize {
    let left = bit - 1;
    let byte = left >> 3;
    if byte < pitch || byte + pitch + 1 >= fg_len {
        return 0;
    }
    #[allow(unsafe_code)]
    // SAFETY: Verified `byte >= pitch` and `byte + pitch + 1 < fg_len`.
    unsafe {
        window_at_ptr_unchecked(ptr, pitch, bit)
    }
}

/// Unchecked 8-neighbour foreground window read.
///
/// # Safety
/// `bit >= 1`, `byte = (bit - 1) >> 3` must satisfy `byte >= pitch` and
/// `byte + pitch + 1 < foreground.len()`.
#[cfg(not(target_pointer_width = "32"))]
#[inline(always)]
#[allow(unsafe_code)]
unsafe fn window_at_ptr_unchecked(ptr: *const u8, pitch: usize, bit: usize) -> usize {
    let left = bit - 1;
    let (byte, shift) = (left >> 3, left & 7);
    unsafe {
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            // Branchless unaligned 16-bit loads from a single base pointer `p`
            // keep register pressure low and eliminate byte-boundary branches.
            let p = ptr.add(byte);
            let r0 = (usize::from(u16::from_le(p.sub(pitch).cast::<u16>().read_unaligned()))
                >> shift)
                & 0b111;
            let r1 = (usize::from(u16::from_le(p.cast::<u16>().read_unaligned())) >> shift) & 0b111;
            let r2 = (usize::from(u16::from_le(p.add(pitch).cast::<u16>().read_unaligned()))
                >> shift)
                & 0b111;
            r0 | ((r1 & 1) << 3) | ((r1 & 4) << 2) | (r2 << 5)
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            if shift <= 5 {
                let r0 = (usize::from(*ptr.add(byte - pitch)) >> shift) & 0b111;
                let r1 = (usize::from(*ptr.add(byte)) >> shift) & 0b111;
                let r2 = (usize::from(*ptr.add(byte + pitch)) >> shift) & 0b111;
                return r0 | ((r1 & 1) << 3) | ((r1 & 4) << 2) | (r2 << 5);
            }
            let load2 = |at: usize| {
                let p = ptr.add(at);
                let pair = [*p, *p.add(1)];
                (usize::from(u16::from_le_bytes(pair)) >> shift) & 0b111
            };
            let r0 = load2(byte - pitch);
            let r1 = load2(byte);
            let r2 = load2(byte + pitch);
            r0 | ((r1 & 1) << 3) | ((r1 & 4) << 2) | (r2 << 5)
        }
    }
}

/// Whether to read border-trace directions directly from flash `NEXT_DIRECTION`
/// with an 8-element stack delta array instead of allocating heap `steps` on
/// `no_std` / 32-bit MCU targets.
#[cfg(not(target_pointer_width = "32"))]
const COMPACT_FLASH_STEPS: bool = cfg!(not(feature = "std"));

/// Packed per-direction step delta (`bit_delta`, `dx`, `dy`) kept in a single
/// 64-byte stack cache line on 32-bit / `no_std` targets so `trace_chain_bits`
/// loads all three from one base register.
#[repr(C)]
#[derive(Clone, Copy)]
struct StepDelta {
    bit_delta: isize,
    dx: i16,
    dy: i16,
}

#[inline(always)]
fn step_deltas_for_pitch(pitch: isize) -> [StepDelta; 8] {
    [
        StepDelta {
            bit_delta: 1,
            dx: 1,
            dy: 0,
        },
        StepDelta {
            bit_delta: 1 + pitch,
            dx: 1,
            dy: 1,
        },
        StepDelta {
            bit_delta: pitch,
            dx: 0,
            dy: 1,
        },
        StepDelta {
            bit_delta: -1 + pitch,
            dx: -1,
            dy: 1,
        },
        StepDelta {
            bit_delta: -1,
            dx: -1,
            dy: 0,
        },
        StepDelta {
            bit_delta: -1 - pitch,
            dx: -1,
            dy: -1,
        },
        StepDelta {
            bit_delta: -pitch,
            dx: 0,
            dy: -1,
        },
        StepDelta {
            bit_delta: 1 - pitch,
            dx: 1,
            dy: -1,
        },
    ]
}

/// Entries of [`NEXT_DIRECTION`] and of the planes' step table.
const STEP_TABLE_LEN: usize = 256 * 8;

/// The planes' step table as a fixed-size array, so masked indices need no
/// bounds check.
#[cfg(not(target_pointer_width = "32"))]
#[inline(always)]
fn step_table(steps: &[i32]) -> &[i32; STEP_TABLE_LEN] {
    steps
        .try_into()
        .expect("the step table is rebuilt with every reset")
}

/// Entries of the planes' code-indexed step table.
#[cfg(not(target_pointer_width = "32"))]
const STEP8_TABLE_LEN: usize = 256 * 8;

/// The code-indexed step table as a fixed-size array (an empty one when
/// the codes are off, never read then).
#[cfg(not(target_pointer_width = "32"))]
#[inline(always)]
fn step8_table(steps8: &[i32], on: bool) -> &[i32; STEP8_TABLE_LEN] {
    static EMPTY: [i32; STEP8_TABLE_LEN] = [0; STEP8_TABLE_LEN];
    if on {
        steps8
            .try_into()
            .expect("the code step table is rebuilt with every reset")
    } else {
        &EMPTY
    }
}

/// The 8-neighbour window whose [`NEIGHBOUR_BITS`] are `code`.
#[cfg(not(target_pointer_width = "32"))]
fn window_of_code(code: u8) -> usize {
    let bit = |d: u32| ((code >> d) & 1) as usize;
    let above = bit(5) | (bit(6) << 1) | (bit(7) << 2);
    let mid_left = bit(4);
    let mid_right = bit(0);
    let below = bit(3) | (bit(2) << 1) | (bit(1) << 2);
    above | (mid_left << 3) | (mid_right << 4) | (below << 5)
}

/// The neighbour-code lanes run here: the feature is on and the CPU has V
/// (RVV), AVX2 (x86) or is an in-order Arm core (NEON).
#[cfg(not(target_pointer_width = "32"))]
#[inline(always)]
fn lanes_available() -> bool {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    {
        x86::available()
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        neon::available()
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        rvv::available()
    }
    #[cfg(not(any(
        all(feature = "x86", target_arch = "x86_64"),
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "rvv", target_arch = "riscv64"),
    )))]
    {
        false
    }
}

/// Next border direction (`bits 0..=2`) and `right_examined` flag (`bit 3`)
/// for a 3x3 window (as packed by [`BitPlanes::window`]) and the direction
/// `back` to the previous border pixel: the first foreground neighbour
/// counter-clockwise from `back + 1`. Entries whose window has no foreground
/// neighbour are never read.
const NEXT_DIRECTION: [u8; STEP_TABLE_LEN] = next_direction_table();

const fn next_direction_table() -> [u8; 256 * 8] {
    let mut table = [0u8; 256 * 8];
    let mut window = 0usize;
    while window < 256 {
        let around = NEIGHBOUR_BITS[window];
        let mut back = 0usize;
        while back < 8 {
            let search = (back + 1) & 7;
            let rotated = around.rotate_right(search as u32);
            if rotated != 0 {
                let dir = (search + rotated.trailing_zeros() as usize) & 7;
                let examined = right_examined(back, dir);
                table[(window << 3) | back] = ((examined as u8) << 3) | (dir as u8);
            }
            back += 1;
        }
        window += 1;
    }
    table
}

/// Whether the search from `back + 1` to `next` (exclusive) passed the
/// right neighbour: Suzuki-Abe's "examined zero pixel on the right"
/// (`suzuki_right_zero_examined`).
const fn right_examined(back: usize, next: usize) -> bool {
    let right_step = (7 + 8 - back) & 7;
    let next_step = (next + 7 + 8 - back) & 7;
    right_step < next_step
}

#[inline]
fn point_i(point: (i32, i32)) -> PointI {
    PointI {
        x: point.0,
        y: point.1,
    }
}

#[inline]
fn step(point: (i32, i32), direction: usize) -> (i32, i32) {
    let (dx, dy) = DIRECTIONS[direction];
    (point.0 + dx, point.1 + dy)
}

fn measure_points(points: &[PointI]) -> ContourMeasurement {
    if points.is_empty() {
        return ContourMeasurement {
            bounds: RectI {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
            point_count: 0,
        };
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for point in points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    ContourMeasurement {
        bounds: RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        },
        point_count: points.len(),
    }
}

#[cfg(test)]
mod capacity_tests {
    use super::join_tables::JoinTables;
    use super::*;

    struct TwoCoreExec;

    impl eidos_core::BandExecutor for TwoCoreExec {
        fn worker_count(&self) -> usize {
            2
        }

        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band(total_rows, &[1, 1], |idx, range| {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range));
                });
            });
        }

        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band_mut(
                    total_rows,
                    dst_stride,
                    dst,
                    &[1, 1],
                    |idx, range, slice| {
                        let f_ref = &f;
                        s.spawn(move || f_ref(idx, range, slice));
                    },
                );
            });
        }
    }

    #[test]
    fn repeated_parallel_join_rows_keep_capacities_strictly_flat() {
        let mut runs = CompactRunImage::default();
        let mut rows = Vec::new();
        for y in 0..96u32 {
            let shift = y & 1;
            for x in (0..120u32).step_by(8) {
                rows.push((y, x + shift, x + shift + 4));
            }
        }
        runs.rebuild_from_sorted_row_runs(128, 96, rows)
            .expect("rebuild");

        let mut join = JoinTables::default();
        let mut baseline_main = (0usize, 0usize, 0usize);
        let mut baseline_workers = Vec::new();
        for frame in 0..50 {
            let _ = join.join_rows_with_executor(
                runs.runs(),
                runs.row_offsets(),
                runs.height() as usize,
                &TwoCoreExec,
            );
            let (main_caps, worker_caps) = join.debug_capacities();
            if frame == 2 {
                baseline_main = main_caps;
                baseline_workers = worker_caps;
            } else if frame > 2 {
                assert_eq!(
                    main_caps, baseline_main,
                    "join main capacities grew on frame {frame}"
                );
                assert_eq!(
                    worker_caps, baseline_workers,
                    "join worker capacities grew on frame {frame}"
                );
            }
        }
    }

    #[cfg(all(target_endian = "little", not(target_pointer_width = "32")))]
    #[test]
    fn window_at_ptr32_matches_byte_window_for_all_offsets() {
        let pitch_words = 4usize; // 128 bits = 16 bytes per row
        let rows = 8usize;
        let mut words = vec![0u32; pitch_words * rows + 1];
        let mut state = 0x9E37_79B9_u32;
        for w in &mut words[pitch_words..pitch_words * (rows - 1)] {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *w = state;
        }
        let mut bytes = Vec::with_capacity(words.len() * 4 + 1);
        for &w in &words {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        bytes.push(0);

        let pitch_bits = pitch_words * 32;
        let pitch_bytes = pitch_words * 4;
        for row in 1..(rows - 1) {
            for col in 1..(pitch_bits - 1) {
                let bit = row * pitch_bits + col;
                #[allow(unsafe_code)]
                let got = unsafe { window_at_ptr32_unchecked(words.as_ptr(), pitch_words, bit) };
                #[allow(unsafe_code)]
                let expected = unsafe { window_at_ptr_unchecked(bytes.as_ptr(), pitch_bytes, bit) };
                assert_eq!(
                    got,
                    expected,
                    "window mismatch at row={row}, col={col} (shift={})",
                    (bit - 1) & 31
                );
            }
        }
    }
}
