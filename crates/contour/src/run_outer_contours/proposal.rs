//! Quad proposals from runs: each traced component large enough for one gets
//! its row profile (the first run start and the last run end of every row)
//! and the convex hull of those extremes, built from its runs as they are
//! gathered, so the component can be judged before its border is walked.

use super::{PhaseClock, RowRun};
use crate::{Contour, ContourMeasurement, PointI, QuadCandidate, RunQuadsSubstageNs};
use alloc::vec::Vec;

/// What happens to a traced component once its proposal is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Decision {
    /// Walk its border as before.
    Walk,
    /// Drop it: no candidate, no walk.
    Skip,
    /// Emit this candidate instead of walking.
    Accept(QuadCandidate),
}

/// One traced component as its runs give it: its rows as
/// `[y, first x, last x]` (inclusive pixel columns), top to bottom, every
/// row of its box, and the convex hull of those extremes, in the traced
/// contours' winding, starting at the top row's first pixel (where the
/// contour starts).
pub(crate) struct RunComponent<'a> {
    pub(crate) rows: &'a [[i32; 3]],
    pub(crate) hull: &'a [PointI],
}

/// The receiver of the trace: proposals first, then walked contours and
/// accepted candidates, each keyed by the component's first run (the
/// whole-frame call hands them over in that order).
pub(crate) trait ComponentSink {
    /// Components whose larger box side is below this are walked without a
    /// proposal; `u32::MAX` (the default) makes none.
    fn proposal_min_side(&self) -> u32 {
        u32::MAX
    }
    fn propose(&mut self, component: &RunComponent<'_>) -> Decision;
    fn contour(
        &mut self,
        key: u32,
        contour: &Contour,
        measurement: ContourMeasurement,
        clock: &mut PhaseClock,
        phases: &mut RunQuadsSubstageNs,
    );
    fn accepted(&mut self, key: u32, candidate: QuadCandidate);
}

/// A sink that walks every component and hands each contour to `F` (the
/// trace without proposals).
#[cfg(test)]
pub(crate) struct WalkAll<F>(pub(crate) F);

#[cfg(test)]
impl<F> ComponentSink for WalkAll<F>
where
    F: FnMut(u32, &Contour, ContourMeasurement, &mut PhaseClock, &mut RunQuadsSubstageNs),
{
    #[inline(always)]
    fn propose(&mut self, _: &RunComponent<'_>) -> Decision {
        Decision::Walk
    }
    #[inline(always)]
    fn contour(
        &mut self,
        key: u32,
        contour: &Contour,
        measurement: ContourMeasurement,
        clock: &mut PhaseClock,
        phases: &mut RunQuadsSubstageNs,
    ) {
        (self.0)(key, contour, measurement, clock, phases)
    }
    #[inline(always)]
    fn accepted(&mut self, _: u32, _: QuadCandidate) {}
}

/// The offset of a component without row slots: its runs go to slot 0.
/// Real offsets (`slot - first row`) stay well above `i32::MIN`, so they
/// never meet it.
const NO_SLOTS: i32 = i32::MIN;

type ProposalDecision = (u32, u8, Option<(u32, QuadCandidate)>);

/// Persistent per-worker scratch for [`ProposalScratch::classify_quads_with_executor`],
/// eliminating per-frame `ContourQuadExtractor` / `hull` / output `Vec`
/// allocations and heap spinlock contention across multi-core workers.
#[derive(Default)]
struct ProposalWorkerScratch {
    extractor: Option<crate::ContourQuadExtractor>,
    config: crate::ContourQuadExtractionConfig,
    hull: Vec<PointI>,
    out: Vec<ProposalDecision>,
    active: bool,
}

#[derive(Default)]
struct ProposalWorkerPool(Vec<eidos_core::sync::Mutex<ProposalWorkerScratch>>);

impl core::fmt::Debug for ProposalWorkerPool {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ProposalWorkerPool")
            .field("workers", &self.0.len())
            .finish()
    }
}

impl Clone for ProposalWorkerPool {
    fn clone(&self) -> Self {
        Self(Vec::new())
    }
}

/// Scratch of the proposals. A traced component that gets one reserves a
/// slot per row of its box when it passes the gate; its runs fill the slots
/// as they are gathered (each kept run's root comes with it from the
/// gather), so there is no sort and no second root lookup.
#[derive(Clone, Debug, Default)]
pub(crate) struct ProposalScratch {
    /// Per kept run: its component's root (the first kept-run-count
    /// entries are this call's; the table only grows).
    pub(crate) roots: Vec<u32>,
    /// Per set (whole-frame route): its component's root when the
    /// component is traced, `u32::MAX` when it is not.
    pub(crate) root_of_set: Vec<u32>,
    /// Per traced root: its first row slot less its first row, or
    /// [`NO_SLOTS`]; a run on row `y` lands in slot `offset + y`.
    offset: Vec<i32>,
    /// Per traced root: 0 walk, 1 dropped, 2 accepted. Only traced roots'
    /// entries are read.
    decision: Vec<u8>,
    /// The roots with slots, in order of their first run.
    pub(crate) proposed: Vec<u32>,
    /// Slot 0 (the runs of components without slots), then the row slots
    /// `[y, first x, last x]` of `proposed` in order.
    slots: Vec<[i32; 3]>,
    /// Accepted candidates keyed by their component's first run, in that
    /// order.
    pub(crate) accepted: Vec<(u32, QuadCandidate)>,
    hull: Vec<PointI>,
    /// The walked components' runs in scan order, when some component was
    /// dropped or accepted.
    walk: Vec<(u32, u32)>,
    /// Component roots parallel to `walk`, when some component was dropped or
    /// accepted.
    walk_roots: Vec<u32>,
    /// Reusable per-proposed `(root, slot_start, rows_len)` ranges for parallel
    /// classification.
    ranges: Vec<(u32, usize, usize)>,
    /// Persistent per-worker scratch for parallel proposal classification.
    workers: ProposalWorkerPool,
    /// Smallest larger box side with a proposal.
    min_side: u32,
    /// No component was dropped or accepted: the walk is every kept run.
    all_walk: bool,
}

impl ProposalScratch {
    pub(crate) fn capacity_bytes(&self) -> usize {
        (self.roots.capacity()
            + self.root_of_set.capacity()
            + self.proposed.capacity()
            + self.offset.capacity()
            + self.walk_roots.capacity())
            * 4
            + self.decision.capacity()
            + self.accepted.capacity() * size_of::<(u32, QuadCandidate)>()
            + self.slots.capacity() * size_of::<[i32; 3]>()
            + self.hull.capacity() * size_of::<PointI>()
            + self.walk.capacity() * size_of::<(u32, u32)>()
    }

    /// Starts a call whose sets are numbered below `root_count`; components
    /// whose larger box side is below `min_side` get no proposal.
    #[inline]
    pub(crate) fn begin(&mut self, root_count: usize, min_side: u32) {
        if self.offset.len() < root_count {
            self.offset.resize(root_count, NO_SLOTS);
            self.decision.resize(root_count, 0);
        }
        self.min_side = min_side;
        self.proposed.clear();
        self.slots.clear();
        self.slots.push([0, i32::MAX, i32::MIN]);
        self.accepted.clear();
        self.all_walk = true;
    }

    /// Traced root `root`, box rows `min_y..=max_y` and size `size`:
    /// reserves its row slots when it gets a proposal.
    #[inline]
    pub(crate) fn add_root(&mut self, root: u32, min_y: u32, max_y: u32, size: (u32, u32)) {
        let r = root as usize;
        self.decision[r] = 0;
        if size.0.max(size.1) < self.min_side {
            self.offset[r] = NO_SLOTS;
            return;
        }
        self.offset[r] = self.slots.len() as i32 - min_y as i32;
        self.proposed.push(root);
        self.slots
            .extend((min_y..=max_y).map(|y| [y as i32, i32::MAX, i32::MIN]));
    }

    /// Adds every kept run (`kept[k]` of root `self.roots[k]`) to its row
    /// slot: its start lowers the first x, its end raises the last x.
    #[inline]
    pub(crate) fn fill(&mut self, all_runs: &[RowRun], kept: &[(u32, u32)]) {
        if self.proposed.is_empty() {
            return;
        }
        let Self {
            roots,
            offset,
            slots,
            ..
        } = self;
        for (&(index, y), &root) in kept.iter().zip(&roots[..kept.len()]) {
            let Some(&run) = all_runs.get(index as usize) else {
                continue;
            };
            let Some(&base) = offset.get(root as usize) else {
                continue;
            };
            let at = if base == NO_SLOTS { 0 } else { base + y as i32 };
            let Some(slot) = slots.get_mut(at as usize) else {
                continue;
            };
            slot[1] = slot[1].min(i32::from(run.start_x));
            slot[2] = slot[2].max(i32::from(run.end_x) - 1);
        }
    }

    /// Judges every component with slots through `sink` (`size_of_root`
    /// gives its box) and gathers the runs of the components to walk.
    /// `offsets` are the run image's row offsets: an accepted candidate is
    /// keyed by its component's first run.
    pub(crate) fn classify<S: ComponentSink>(
        &mut self,
        all_runs: &[RowRun],
        offsets: &[usize],
        kept: &[(u32, u32)],
        size_of_root: impl Fn(u32) -> (u32, u32),
        sink: &mut S,
    ) {
        let Self {
            roots,
            decision,
            proposed,
            slots,
            accepted,
            hull,
            walk,
            walk_roots,
            all_walk,
            ..
        } = self;
        let mut from = 1usize;
        for &root in proposed.iter() {
            let rows_len = size_of_root(root).1 as usize;
            let rows = &slots[from..from + rows_len];
            from += rows_len;
            hull_of_rows(rows, hull);
            let code = match sink.propose(&RunComponent { rows, hull }) {
                Decision::Walk => 0,
                Decision::Skip => 1,
                Decision::Accept(candidate) => {
                    // The first run: the top row's run that starts at its
                    // first pixel.
                    let y = rows[0][0] as usize;
                    let row = &all_runs[offsets[y]..offsets[y + 1]];
                    let at = row.partition_point(|run| i32::from(run.start_x) < rows[0][1]);
                    debug_assert_eq!(i32::from(row[at].start_x), rows[0][1]);
                    accepted.push(((offsets[y] + at) as u32, candidate));
                    2
                }
            };
            decision[root as usize] = code;
            *all_walk &= code == 0;
        }
        walk.clear();
        walk_roots.clear();
        if *all_walk {
            return;
        }
        // Every run is written, the count moves for walked ones.
        walk.resize(kept.len(), (0, 0));
        walk_roots.resize(kept.len(), 0);
        let mut walked = 0usize;
        for (&entry, &root) in kept.iter().zip(&roots[..kept.len()]) {
            walk[walked] = entry;
            walk_roots[walked] = root;
            walked += usize::from(decision[root as usize] == 0);
        }
        walk.truncate(walked);
        walk_roots.truncate(walked);
    }

    /// Parallel [`Self::classify`] dispatching proposal classification across
    /// `exec` using persistent per-worker scratch (zero steady-state heap
    /// allocations), merging decisions in exact scan order for bit-for-bit
    /// determinism with serial.
    pub(crate) fn classify_quads_with_executor(
        &mut self,
        all_runs: &[RowRun],
        offsets: &[usize],
        kept: &[(u32, u32)],
        size_of_root: impl Fn(u32) -> (u32, u32),
        extractor_config: crate::ContourQuadExtractionConfig,
        exec: &impl eidos_core::BandExecutor,
    ) {
        let Self {
            roots,
            decision,
            proposed,
            slots,
            accepted,
            walk,
            walk_roots,
            ranges,
            workers,
            all_walk,
            ..
        } = self;
        ranges.clear();
        ranges.reserve(proposed.len());
        let mut from = 1usize;
        for &root in proposed.iter() {
            let rows_len = size_of_root(root).1 as usize;
            ranges.push((root, from, rows_len));
            from += rows_len;
        }
        let needed_workers = exec.worker_count();
        if workers.0.len() < needed_workers {
            workers.0.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(ProposalWorkerScratch::default())
            });
        }
        for slot in &mut workers.0 {
            let w = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            w.active = false;
            w.out.clear();
        }
        let overflow = eidos_core::sync::Mutex::new(Vec::<(usize, Vec<ProposalDecision>)>::new());
        let slots_ref: &[[i32; 3]] = slots;
        let ranges_ref: &[(u32, usize, usize)] = ranges;
        let workers_ref = &workers.0;
        let run_range = |worker_ext: &mut crate::ContourQuadExtractor,
                         worker_hull: &mut Vec<PointI>,
                         worker_out: &mut Vec<ProposalDecision>,
                         sub: &[(u32, usize, usize)]| {
            for &(root, start, rows_len) in sub {
                let rows = &slots_ref[start..start + rows_len];
                hull_of_rows(rows, worker_hull);
                let (code, opt_cand) = match crate::candidate_quads::propose_quad_component(
                    worker_ext,
                    &RunComponent {
                        rows,
                        hull: worker_hull,
                    },
                ) {
                    Decision::Walk => (0u8, None),
                    Decision::Skip => (1u8, None),
                    Decision::Accept(candidate) => {
                        let y = rows[0][0] as usize;
                        let row = &all_runs[offsets[y]..offsets[y + 1]];
                        let at = row.partition_point(|run| i32::from(run.start_x) < rows[0][1]);
                        debug_assert_eq!(i32::from(row[at].start_x), rows[0][1]);
                        (2u8, Some(((offsets[y] + at) as u32, candidate)))
                    }
                };
                worker_out.push((root, code, opt_cand));
            }
        };
        exec.run_bands(ranges_ref.len(), |band_idx, range| {
            if let Some(slot) = workers_ref.get(band_idx) {
                let mut w = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                if w.extractor.is_none() || w.config != extractor_config {
                    w.extractor = Some(crate::ContourQuadExtractor::new(extractor_config));
                    w.config = extractor_config;
                }
                let ProposalWorkerScratch {
                    extractor,
                    hull,
                    out,
                    active,
                    ..
                } = &mut *w;
                let ext = extractor.as_mut().expect("extractor initialized");
                run_range(ext, hull, out, &ranges_ref[range]);
                *active = true;
            } else {
                let mut local_ext = crate::ContourQuadExtractor::new(extractor_config);
                let mut local_hull = Vec::new();
                let mut local_out = Vec::with_capacity(range.len());
                run_range(
                    &mut local_ext,
                    &mut local_hull,
                    &mut local_out,
                    &ranges_ref[range],
                );
                let mut guard = match overflow.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                guard.push((band_idx, local_out));
            }
        });
        for slot in &mut workers.0 {
            let w = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if !w.active {
                continue;
            }
            for &(root, code, opt_cand) in &w.out {
                decision[root as usize] = code;
                *all_walk &= code == 0;
                if let Some((first_run_key, candidate)) = opt_cand {
                    accepted.push((first_run_key, candidate));
                }
            }
        }
        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, _)| *idx);
            for (_, items) in extra {
                for (root, code, opt_cand) in items {
                    decision[root as usize] = code;
                    *all_walk &= code == 0;
                    if let Some((first_run_key, candidate)) = opt_cand {
                        accepted.push((first_run_key, candidate));
                    }
                }
            }
        }
        walk.clear();
        walk_roots.clear();
        if *all_walk {
            return;
        }
        walk.resize(kept.len(), (0, 0));
        walk_roots.resize(kept.len(), 0);
        let mut walked = 0usize;
        for (&entry, &root) in kept.iter().zip(&roots[..kept.len()]) {
            walk[walked] = entry;
            walk_roots[walked] = root;
            walked += usize::from(decision[root as usize] == 0);
        }
        walk.truncate(walked);
        walk_roots.truncate(walked);
    }

    /// The accepted proposals and the runs to walk (in scan order) with their
    /// component roots and mutable `decision` flags (0 = untraced walk, 3 =
    /// already traced).
    #[inline]
    pub(crate) fn walk_parts<'a>(&'a mut self, kept: &'a [(u32, u32)]) -> WalkParts<'a> {
        if self.all_walk {
            (
                &self.accepted,
                kept,
                &self.roots[..kept.len()],
                &mut self.decision,
            )
        } else {
            (
                &self.accepted,
                &self.walk,
                &self.walk_roots,
                &mut self.decision,
            )
        }
    }
}

/// Borrowed slices returned by [`Proposals::walk_parts`]: accepted proposals,
/// scan-order runs to walk, parallel component roots, and mutable `decision`
/// flags.
pub(crate) type WalkParts<'a> = (
    &'a [(u32, QuadCandidate)],
    &'a [(u32, u32)],
    &'a [u32],
    &'a mut [u8],
);

/// The convex hull of the rows' extreme pixels, in the traced contours'
/// winding, starting at the first row's first pixel; collinear points are
/// dropped. The rows are y-monotone with first x <= last x, so the hull is
/// the convex chain of the first pixels top to bottom followed by the
/// convex chain of the last pixels bottom to top: each point is pushed
/// once (the same hull as a monotone chain over all the extremes).
#[inline(always)]
fn hull_of_rows_with(
    rows: &[[i32; 3]],
    first: &[i32; 3],
    last: &[i32; 3],
    hull: &mut Vec<PointI>,
    cross_nonneg: impl Fn(PointI, PointI, PointI) -> bool,
) {
    for row in rows {
        let p = PointI {
            x: row[1],
            y: row[0],
        };
        while hull.len() >= 2 && cross_nonneg(hull[hull.len() - 2], hull[hull.len() - 1], p) {
            hull.pop();
        }
        hull.push(p);
    }
    let left = hull.len();
    if last[2] != last[1] {
        hull.push(PointI {
            x: last[2],
            y: last[0],
        });
    }
    for row in rows.iter().rev().skip(1) {
        let p = PointI {
            x: row[2],
            y: row[0],
        };
        while hull.len() > left && cross_nonneg(hull[hull.len() - 2], hull[hull.len() - 1], p) {
            hull.pop();
        }
        hull.push(p);
    }
    if first[2] == first[1] {
        // The top row's last pixel is its first, already the hull's start.
        hull.pop();
    }
    // A closing vertex collinear with its neighbours (the wrap at the
    // start) goes, as in a monotone chain.
    while hull.len() >= 3 && cross_nonneg(hull[hull.len() - 2], hull[hull.len() - 1], hull[0]) {
        hull.pop();
    }
    // Down the first pixels and up the last ones has negative doubled area
    // (sum of x_i y_(i+1) - x_(i+1) y_i, y down) whenever there are three
    // vertices or more; the traced contours wind the other way from the
    // same first point.
    if hull.len() >= 3 {
        hull[1..].reverse();
    }
}

pub(crate) fn hull_of_rows(rows: &[[i32; 3]], hull: &mut Vec<PointI>) {
    hull.clear();
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
        return;
    };
    if rows.len() == 1 {
        hull.push(PointI {
            x: first[1],
            y: first[0],
        });
        if first[2] != first[1] {
            hull.push(PointI {
                x: first[2],
                y: first[0],
            });
        }
        return;
    }
    let y_span = last[0].saturating_sub(first[0]);
    if y_span < 16_384
        && rows
            .iter()
            .all(|r| (0..16_384).contains(&r[1]) && (0..16_384).contains(&r[2]))
    {
        hull_of_rows_with(rows, first, last, hull, |o, a, b| {
            (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x) >= 0
        });
    } else {
        hull_of_rows_with(rows, first, last, hull, |o, a, b| {
            i64::from(a.x - o.x) * i64::from(b.y - o.y)
                - i64::from(a.y - o.y) * i64::from(b.x - o.x)
                >= 0
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Andrew's monotone chain over all the row extremes in (y, x) order,
    /// turned to the traced contours' winding: the reference hull.
    fn monotone_chain(rows: &[[i32; 3]]) -> Vec<PointI> {
        let mut points = Vec::new();
        for row in rows {
            points.push(PointI {
                x: row[1],
                y: row[0],
            });
            if row[2] != row[1] {
                points.push(PointI {
                    x: row[2],
                    y: row[0],
                });
            }
        }
        if points.len() < 3 {
            return points;
        }
        let cross = |o: PointI, a: PointI, b: PointI| -> i64 {
            i64::from(a.x - o.x) * i64::from(b.y - o.y)
                - i64::from(a.y - o.y) * i64::from(b.x - o.x)
        };
        let mut hull: Vec<PointI> = Vec::new();
        for &p in &points {
            while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0 {
                hull.pop();
            }
            hull.push(p);
        }
        let lower = hull.len() + 1;
        for &p in points.iter().rev().skip(1) {
            while hull.len() >= lower && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
        let mut area2 = 0i64;
        for i in 0..hull.len() {
            let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
            area2 += i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y);
        }
        if area2 < 0 {
            hull[1..].reverse();
        }
        hull
    }

    #[test]
    fn two_chain_hull_matches_the_monotone_chain() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = |m: i32| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % m as u64) as i32
        };
        let mut hull = Vec::new();
        for _ in 0..200_000 {
            let n = 1 + next(12) as usize;
            let w = 1 + next(12);
            let rows: Vec<[i32; 3]> = (0..n)
                .map(|y| {
                    let l = next(w);
                    [y as i32 + 5, l, l + next(w - l)]
                })
                .collect();
            hull_of_rows(&rows, &mut hull);
            assert_eq!(hull, monotone_chain(&rows), "rows {rows:?}");
        }
    }

    /// A component whose slot offset (slot count less its first row) is
    /// `u32::MAX` read as `u32` (an earlier "no slots" marker) keeps its
    /// slots: its rows are its own, not slot 0's.
    #[test]
    fn a_slot_offset_of_u32_max_is_still_a_real_offset() {
        // Slot 0 is taken, so a component starting on row 2 has offset
        // 1 - 2, u32::MAX as u32.
        let all_runs = [
            RowRun {
                start_x: 3,
                end_x: 7,
            },
            RowRun {
                start_x: 2,
                end_x: 9,
            },
        ];
        let kept = [(0u32, 2u32), (1, 3)];
        let mut scratch = ProposalScratch::default();
        scratch.begin(1, 0);
        scratch.add_root(0, 2, 3, (8, 2));
        assert_eq!((scratch.offset[0] as u32), u32::MAX);
        scratch.roots.extend([0, 0]);
        scratch.fill(&all_runs, &kept);
        assert_eq!(&scratch.slots[1..], &[[2, 3, 6], [3, 2, 8]]);
        assert_eq!(scratch.slots[0], [0, i32::MAX, i32::MIN]);
    }
}
