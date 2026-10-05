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

use crate::find_contours::push_frame_boundary_points;
use crate::{Contour, ContourMeasurement, PointI, RectI, RunQuadsSubstageNs};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_mask::{CompactRunImage, RowRun};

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
const EAST: usize = 0;
const WEST: usize = 4;
const NO_DIRECTION: usize = usize::MAX;

/// Bounding-box size gate applied before a component is traced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RunComponentGate {
    pub(crate) min_width: u32,
    pub(crate) min_height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RunBounds {
    min_x: u32,
    max_x: u32,
    min_y: u32,
    max_y: u32,
}

/// Reusable scratch for [`trace_run_outer_contours`]; steady state makes no
/// heap allocations once it has seen the largest frame, run count and
/// contour.
#[derive(Clone, Debug, Default)]
pub(crate) struct RunOuterContourScratch {
    parent: Vec<u32>,
    bounds: Vec<RunBounds>,
    keep: Vec<bool>,
    planes: BitPlanes,
    contour: Contour,
}

impl RunOuterContourScratch {
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.parent.capacity() * size_of::<u32>()
            + self.bounds.capacity() * size_of::<RunBounds>()
            + self.keep.capacity()
            + (self.planes.foreground.capacity() + self.planes.visited.capacity())
                * size_of::<u64>()
            + self.contour.points.capacity() * size_of::<PointI>()
    }
}

/// Counts from one [`trace_run_outer_contours`] call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RunOuterContourReport {
    pub(crate) components: usize,
    pub(crate) kept_components: usize,
    pub(crate) contours: usize,
    pub(crate) substage_ns: RunQuadsSubstageNs,
}

/// Phase clock of the `run-quads-substage-timing` feature; a no-op without
/// it.
struct PhaseClock {
    #[cfg(feature = "run-quads-substage-timing")]
    last: std::time::Instant,
}

impl PhaseClock {
    #[inline(always)]
    fn start() -> Self {
        Self {
            #[cfg(feature = "run-quads-substage-timing")]
            last: std::time::Instant::now(),
        }
    }

    /// Adds the time since the last lap to `slot`.
    #[inline(always)]
    fn lap(&mut self, slot: &mut u64) {
        #[cfg(feature = "run-quads-substage-timing")]
        {
            let now = std::time::Instant::now();
            *slot = slot.saturating_add((now - self.last).as_nanos() as u64);
            self.last = now;
        }
        #[cfg(not(feature = "run-quads-substage-timing"))]
        let _ = slot;
    }
}

/// Calls `visit` with every contour the Suzuki-Abe `external_only`
/// byte-mask path emits for the same foreground, in the same order, except
/// those of components whose bounding box fails `gate` (their contours lie
/// inside that box, so the quad extractor's size gate rejects them anyway).
///
/// The byte-mask path is not plain Suzuki-Abe: it marks a border pixel as
/// "right of a border" whenever its right neighbour is background, not only
/// when the search examined it. A hole whose left edge pixel already lies on
/// a traced border is then never started as a hole, and the first unvisited
/// run start to its right starts an outer trace around it instead. This
/// replays that scan per run: a run start not yet visited starts an emitted
/// trace from the west, and a run end not yet visited starts a hole trace
/// from the east that only marks pixels.
pub(crate) fn trace_run_outer_contours<F>(
    runs: &CompactRunImage,
    gate: RunComponentGate,
    chain_approx_simple: bool,
    scratch: &mut RunOuterContourScratch,
    mut visit: F,
) -> RunOuterContourReport
where
    F: FnMut(&Contour, ContourMeasurement),
{
    let width = runs.width() as usize;
    let height = runs.height() as usize;
    let all_runs = runs.runs();
    let offsets = runs.row_offsets();
    let mut report = RunOuterContourReport::default();
    if all_runs.is_empty() || offsets.len() != height + 1 {
        return report;
    }
    if is_all_foreground(all_runs, width, height) {
        // The byte-mask path emits every frame-border pixel for a full mask.
        report.components = 1;
        if width as u32 >= gate.min_width && height as u32 >= gate.min_height {
            report.kept_components = 1;
            scratch.contour.points.clear();
            push_frame_boundary_points(
                &mut scratch.contour.points,
                PointI { x: 0, y: 0 },
                width,
                height,
            );
            report.contours = 1;
            let measurement = measure_points(&scratch.contour.points);
            visit(&scratch.contour, measurement);
        }
        return report;
    }

    let RunOuterContourScratch {
        parent,
        bounds,
        keep,
        planes,
        contour,
    } = scratch;
    let mut clock = PhaseClock::start();
    join_components(all_runs, offsets, height, parent);
    clock.lap(&mut report.substage_ns.join);
    resolve_roots_and_bounds(all_runs, offsets, height, parent, bounds);
    keep.clear();
    keep.resize(all_runs.len(), false);
    for (root, bounds) in bounds.iter().enumerate() {
        if parent[root] != root as u32 {
            continue;
        }
        report.components += 1;
        if bounds.max_x - bounds.min_x + 1 >= gate.min_width
            && bounds.max_y - bounds.min_y + 1 >= gate.min_height
        {
            keep[root] = true;
            report.kept_components += 1;
        }
    }
    clock.lap(&mut report.substage_ns.bounds);
    if report.kept_components == 0 {
        return report;
    }

    planes.reset(width, height);
    for y in 0..height {
        for index in offsets[y]..offsets[y + 1] {
            if keep[parent[index] as usize] {
                planes.paint(all_runs[index], y);
            }
        }
    }
    clock.lap(&mut report.substage_ns.paint);
    for y in 0..height {
        for index in offsets[y]..offsets[y + 1] {
            if !keep[parent[index] as usize] {
                continue;
            }
            let run = all_runs[index];
            let start = (i32::from(run.start_x), y as i32);
            if !planes.is_visited(start) {
                contour.points.clear();
                if chain_approx_simple {
                    planes.trace::<true, true>(start, WEST, &mut contour.points);
                } else {
                    planes.trace::<true, false>(start, WEST, &mut contour.points);
                }
                report.contours += 1;
                let measurement = measure_points(&contour.points);
                clock.lap(&mut report.substage_ns.trace);
                visit(contour, measurement);
                clock.lap(&mut report.substage_ns.extract);
            }
            let end = (i32::from(run.end_x) - 1, y as i32);
            if !planes.is_visited(end) {
                planes.trace::<false, false>(end, EAST, &mut contour.points);
            }
        }
    }
    clock.lap(&mut report.substage_ns.trace);
    report
}

fn is_all_foreground(runs: &[RowRun], width: usize, height: usize) -> bool {
    runs.len() == height
        && runs
            .iter()
            .all(|run| run.start_x == 0 && run.end_x as usize == width)
}

/// Union-find over runs with 8-connectivity: a run joins every run of the
/// row above that overlaps `[start - 1, end + 1)`. The root of a set is its
/// lowest run index, its component's first run in scan order.
fn join_components(runs: &[RowRun], offsets: &[usize], height: usize, parent: &mut Vec<u32>) {
    parent.clear();
    parent.extend(0..runs.len() as u32);
    for y in 1..height {
        let (above_start, above_end) = (offsets[y - 1], offsets[y]);
        let mut first_above = above_start;
        for current in offsets[y]..offsets[y + 1] {
            let run = runs[current];
            while first_above < above_end && runs[first_above].end_x < run.start_x {
                first_above += 1;
            }
            // `current` starts as its own singleton root; only runs of the
            // row above join it, so its root is tracked here.
            let mut root = current as u32;
            let mut above = first_above;
            while above < above_end && runs[above].start_x <= run.end_x {
                let above_root = find(parent, above as u32);
                if root == current as u32 {
                    root = above_root;
                    parent[current] = root;
                } else if above_root != root {
                    let (low, high) = (root.min(above_root), root.max(above_root));
                    parent[high as usize] = low;
                    root = low;
                    parent[current] = root;
                }
                above += 1;
            }
        }
    }
}

#[inline]
fn find(parent: &mut [u32], mut node: u32) -> u32 {
    while parent[node as usize] != node {
        let grandparent = parent[parent[node as usize] as usize];
        parent[node as usize] = grandparent;
        node = grandparent;
    }
    node
}

/// Points every run straight at its component's root and builds each
/// root's bounding box. Parents only ever point to lower indices, so in index
/// order each parent is already final when its children are reached.
fn resolve_roots_and_bounds(
    runs: &[RowRun],
    offsets: &[usize],
    height: usize,
    parent: &mut [u32],
    bounds: &mut Vec<RunBounds>,
) {
    bounds.clear();
    bounds.resize(runs.len(), RunBounds::default());
    for y in 0..height {
        for index in offsets[y]..offsets[y + 1] {
            let run = runs[index];
            let (min_x, max_x) = (u32::from(run.start_x), u32::from(run.end_x) - 1);
            let root = parent[parent[index] as usize] as usize;
            parent[index] = root as u32;
            if root == index {
                bounds[index] = RunBounds {
                    min_x,
                    max_x,
                    min_y: y as u32,
                    max_y: y as u32,
                };
            } else {
                let bounds = &mut bounds[root];
                bounds.min_x = bounds.min_x.min(min_x);
                bounds.max_x = bounds.max_x.max(max_x);
                bounds.max_y = y as u32;
            }
        }
    }
}

/// Three bits of `plane` from bit `shift` of word `word` on.
#[inline]
fn window_bits(plane: &[u64], word: usize, shift: u32) -> usize {
    let mut bits = plane[word] >> shift;
    if shift > 61 {
        bits |= plane[word + 1] << (64 - shift);
    }
    (bits & 0b111) as usize
}

/// Neighbour bits in [`DIRECTIONS`] order for a 3x3 window packed as
/// `above | middle << 3 | below << 6`, each row's bits being `x - 1 ..= x + 1`.
const NEIGHBOUR_BITS: [u8; 512] = neighbour_bits_table();

const fn neighbour_bits_table() -> [u8; 512] {
    let mut table = [0u8; 512];
    let mut window = 0usize;
    while window < 512 {
        let above = window & 7;
        let middle = (window >> 3) & 7;
        let below = (window >> 6) & 7;
        table[window] = (((middle >> 2) & 1)
            | (((below >> 2) & 1) << 1)
            | (((below >> 1) & 1) << 2)
            | ((below & 1) << 3)
            | ((middle & 1) << 4)
            | ((above & 1) << 5)
            | (((above >> 1) & 1) << 6)
            | (((above >> 2) & 1) << 7)) as u8;
        window += 1;
    }
    table
}

/// One bit per pixel, with a one-pixel background border so neighbour reads
/// never leave the plane: `foreground` holds the surviving components and
/// `visited` the pixels already walked by a border trace.
#[derive(Clone, Debug, Default)]
struct BitPlanes {
    words_per_row: usize,
    foreground: Vec<u64>,
    visited: Vec<u64>,
}

impl BitPlanes {
    fn reset(&mut self, width: usize, height: usize) {
        // Two border columns plus spare bits, so a three-pixel window that
        // starts in a row's last bits can always read the next word.
        self.words_per_row = (width + 3).div_ceil(64);
        let words = self.words_per_row * (height + 2);
        self.foreground.clear();
        self.foreground.resize(words, 0);
        self.visited.clear();
        self.visited.resize(words, 0);
    }

    /// Sets the bits of `run` on image row `y`.
    fn paint(&mut self, run: RowRun, y: usize) {
        let row = (y + 1) * self.words_per_row;
        let (start, end) = (usize::from(run.start_x) + 1, usize::from(run.end_x) + 1);
        let (first_word, last_word) = (start / 64, (end - 1) / 64);
        let low_mask = u64::MAX << (start % 64);
        let high_mask = u64::MAX >> (63 - (end - 1) % 64);
        if first_word == last_word {
            self.foreground[row + first_word] |= low_mask & high_mask;
            return;
        }
        self.foreground[row + first_word] |= low_mask;
        self.foreground[row + first_word + 1..row + last_word].fill(u64::MAX);
        self.foreground[row + last_word] |= high_mask;
    }

    #[inline]
    fn bit_index(&self, (x, y): (i32, i32)) -> (usize, u32) {
        let column = x as usize + 1;
        (
            (y as usize + 1) * self.words_per_row + column / 64,
            (column % 64) as u32,
        )
    }

    #[inline]
    fn is_visited(&self, point: (i32, i32)) -> bool {
        let (word, bit) = self.bit_index(point);
        (self.visited[word] >> bit) & 1 != 0
    }

    #[inline]
    fn mark(&mut self, point: (i32, i32)) {
        let (word, bit) = self.bit_index(point);
        self.visited[word] |= 1 << bit;
    }

    /// Foreground bits of the 8 neighbours of `(x, y)`, bit `d` for
    /// direction `d` of [`DIRECTIONS`].
    #[inline]
    fn neighbours(&self, (x, y): (i32, i32)) -> u8 {
        // Pixels `x - 1 ..= x + 1` sit at padded columns `x ..= x + 2`, in the
        // same word (and bit offset) on all three rows.
        let column = x as usize;
        let middle_word = (y as usize + 1) * self.words_per_row + column / 64;
        let shift = (column % 64) as u32;
        let above = window_bits(&self.foreground, middle_word - self.words_per_row, shift);
        let middle = window_bits(&self.foreground, middle_word, shift);
        let below = window_bits(&self.foreground, middle_word + self.words_per_row, shift);
        NEIGHBOUR_BITS[above | (middle << 3) | (below << 6)]
    }

    /// Suzuki-Abe border following from `start`, whose neighbour in
    /// direction `from` is background: find the first foreground neighbour
    /// clockwise from `from`, then repeatedly search counter-clockwise from
    /// the previous pixel until the walk returns to `start` from that first
    /// neighbour. Every pixel on the walk is marked visited; with `EMIT` the
    /// walk is also pushed to `points`.
    fn trace<const EMIT: bool, const CHAIN_APPROX_SIMPLE: bool>(
        &mut self,
        start: (i32, i32),
        from: usize,
        points: &mut Vec<PointI>,
    ) {
        let mut around = self.neighbours(start);
        self.mark(start);
        let Some(first_direction) = (0..8)
            .map(|step| (from + 8 - step) & 7)
            .find(|&direction| around & (1 << direction) != 0)
        else {
            if EMIT {
                points.push(point_i(start));
            }
            return;
        };
        let first = step(start, first_direction);
        let mut current = start;
        // Direction from `current` to the previous border pixel.
        let mut back = first_direction;
        // Direction of the step that reached `current`, and of the last
        // emitted segment, for chain compression.
        let mut incoming = NO_DIRECTION;
        let mut segment = NO_DIRECTION;
        loop {
            let search = (back + 1) & 7;
            let rotated = around.rotate_right(search as u32);
            // `back` itself is foreground, so the search always succeeds.
            let direction = (search + rotated.trailing_zeros() as usize) & 7;
            let next = step(current, direction);
            if EMIT {
                if CHAIN_APPROX_SIMPLE {
                    push_chain_point(points, point_i(current), incoming, &mut segment);
                } else {
                    points.push(point_i(current));
                }
            }
            if next == start && current == first {
                break;
            }
            back = (direction + 4) & 7;
            incoming = direction;
            current = next;
            around = self.neighbours(current);
            self.mark(current);
        }
    }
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

/// The byte-mask tracer's chain compression with the step direction known:
/// a point reached in the direction of the last emitted segment replaces
/// that segment's end.
#[inline]
fn push_chain_point(points: &mut Vec<PointI>, point: PointI, incoming: usize, segment: &mut usize) {
    if points.len() >= 2 && incoming != NO_DIRECTION && *segment == incoming {
        let last = points.len() - 1;
        points[last] = point;
        return;
    }
    if !points.is_empty() {
        *segment = incoming;
    }
    points.push(point);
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
