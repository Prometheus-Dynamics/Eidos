use crate::{ComponentRunSpan, EidosResult};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub trait ComponentRunSpanEntry: Copy {
    fn component_y(self) -> usize;
    fn component_x0(self) -> usize;
    fn component_x1(self) -> usize;
    fn component_label(self) -> usize;

    fn to_component_run_span(self) -> ComponentRunSpan {
        ComponentRunSpan {
            y: self.component_y() as u32,
            start_x: self.component_x0() as u32,
            end_x: self.component_x1() as u32,
            label: self.component_label() as u32,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRootRunSpan {
    pub run_index: usize,
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsRunCollectScratch {
    pub root_runs: Vec<ComponentRootRunSpan>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsSpanCollectScratch {
    pub collect: TraceComponentRunRelabelBoundsRunCollectScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsSpanCleanScratch {
    collect: TraceComponentRunRelabelBoundsSpanCollectScratch,
}

#[derive(Debug)]
pub struct TraceComponentRunRootRelabelBoundsArgs<'a> {
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

pub type TraceComponentRunRootRelabelBoundsCleanArgs<'a> =
    TraceComponentRunRootRelabelBoundsArgs<'a>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootRelabelScratch {
    pub collect: TraceComponentRunRelabelBoundsRunCollectScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootRelabelCleanScratch {
    relabel: TraceComponentRunRootRelabelScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainBuildScratch {
    touched_roots: Vec<usize>,
    seen_roots: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainAppendScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootChainBuildCleanScratch {
    build: ComponentRunRootChainBuildScratch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootScanSpan {
    pub root: u32,
    pub y: u16,
    pub x0: u16,
    pub x1: u16,
    pub include_hull: bool,
}

impl TraceComponentRunRootScanSpan {
    #[inline]
    pub fn new(root: usize, y: usize, x0: usize, x1: usize, include_hull: bool) -> Self {
        Self {
            root: root as u32,
            y: y as u16,
            x0: x0 as u16,
            x1: x1 as u16,
            include_hull,
        }
    }

    #[inline]
    pub fn root(self) -> usize {
        self.root as usize
    }

    #[inline]
    pub fn y(self) -> usize {
        self.y as usize
    }

    #[inline]
    pub fn x0(self) -> usize {
        self.x0 as usize
    }

    #[inline]
    pub fn x1(self) -> usize {
        self.x1 as usize
    }

    #[inline]
    pub fn set_root(&mut self, root: usize) {
        self.root = root as u32;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRootRunSpanChainAppendScratch {
    append: ComponentRunRootChainAppendScratch,
}

pub type TraceComponentRootRunSpanChainAppendCleanScratch =
    TraceComponentRootRunSpanChainAppendScratch;

#[derive(Debug)]
pub struct ComponentRunEntrySplitBoundaryMergeArgs<'a, R> {
    pub split_y: usize,
    pub current_label_offset: usize,
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub parent: &'a mut [usize],
    pub x0: Option<&'a mut [usize]>,
    pub y0: Option<&'a mut [usize]>,
    pub x1: Option<&'a mut [usize]>,
    pub y1: Option<&'a mut [usize]>,
    pub pixels: Option<&'a mut [usize]>,
}

pub type ComponentRunEntrySplitBoundaryMergeConfig = ComponentRunSplitBoundaryMergeConfig;
pub type ComponentRunEntrySplitBoundaryMergeReport = ComponentRunSplitBoundaryMergeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntrySplitBoundaryMergeScratch {
    runs: Vec<ComponentRunSpan>,
    merge: ComponentRunSplitBoundaryMergeScratch,
}

pub struct ComponentRunEntrySplitBoundaryMerger {
    config: ComponentRunEntrySplitBoundaryMergeConfig,
}

pub type TraceComponentRunSplitBoundaryMergeArgs<'a, R> =
    ComponentRunEntrySplitBoundaryMergeArgs<'a, R>;
pub type TraceComponentRunSplitBoundaryMergeConfig = ComponentRunEntrySplitBoundaryMergeConfig;
pub type TraceComponentRunSplitBoundaryMergeReport = ComponentRunEntrySplitBoundaryMergeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunSplitBoundaryMergeScratch {
    merge: ComponentRunEntrySplitBoundaryMergeScratch,
}

pub struct TraceComponentRunSplitBoundaryMerger {
    config: TraceComponentRunSplitBoundaryMergeConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSplitBoundaryMergeConfig {
    pub merge_bounds: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSplitBoundaryMergeReport {
    pub current_run_count: usize,
    pub previous_scan_count: usize,
    pub union_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootBounds {
    pub root: usize,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSplitBoundaryMergeScratch;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentBoundsPrepareMode {
    Full { width: usize, height: usize },
    Zeroed,
    LazyResetTouched,
}

impl ComponentRunEntrySplitBoundaryMerger {
    pub fn config(&self) -> ComponentRunEntrySplitBoundaryMergeConfig {
        self.config
    }

    pub fn new(config: ComponentRunEntrySplitBoundaryMergeConfig) -> Self {
        Self { config }
    }

    pub fn merge<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntrySplitBoundaryMergeArgs<'_, R>,
        _scratch: &mut ComponentRunEntrySplitBoundaryMergeScratch,
    ) -> EidosResult<ComponentRunEntrySplitBoundaryMergeReport> {
        if self.config.merge_bounds {
            let (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)) =
                (args.x0, args.y0, args.x1, args.y1, args.pixels)
            else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry split boundary bounds merge requires bounds arrays",
                });
            };
            merge_component_run_entry_split_boundary_impl(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                Some((x0, y0, x1, y1, pixels)),
            )
        } else {
            merge_component_run_entry_split_boundary_impl(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                None,
            )
        }
    }

    pub fn merge_root_areas<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntrySplitBoundaryMergeArgs<'_, R>,
        root_areas: &mut [usize],
    ) -> EidosResult<ComponentRunEntrySplitBoundaryMergeReport> {
        let _ = self.config;
        merge_component_run_entry_split_boundary_root_areas_impl(
            args.split_y,
            args.current_label_offset,
            args.runs,
            args.row_offsets,
            args.parent,
            root_areas,
        )
    }
}

impl Default for ComponentRunEntrySplitBoundaryMerger {
    fn default() -> Self {
        Self::new(ComponentRunEntrySplitBoundaryMergeConfig::default())
    }
}

impl TraceComponentRunSplitBoundaryMerger {
    pub fn config(&self) -> TraceComponentRunSplitBoundaryMergeConfig {
        self.config
    }

    pub fn new(config: TraceComponentRunSplitBoundaryMergeConfig) -> Self {
        Self { config }
    }

    pub fn merge<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunSplitBoundaryMergeArgs<'_, R>,
        scratch: &mut TraceComponentRunSplitBoundaryMergeScratch,
    ) -> EidosResult<TraceComponentRunSplitBoundaryMergeReport> {
        ComponentRunEntrySplitBoundaryMerger::new(self.config).merge(args, &mut scratch.merge)
    }
}

impl Default for TraceComponentRunSplitBoundaryMerger {
    fn default() -> Self {
        Self::new(TraceComponentRunSplitBoundaryMergeConfig::default())
    }
}

type ComponentBoundsSlices<'a> = (
    &'a mut [usize],
    &'a mut [usize],
    &'a mut [usize],
    &'a mut [usize],
    &'a mut [usize],
);

fn merge_component_run_entry_split_boundary_impl<R: ComponentRunSpanEntry>(
    split_y: usize,
    current_label_offset: usize,
    runs: &[R],
    row_offsets: &[usize],
    parent: &mut [usize],
    mut bounds: Option<ComponentBoundsSlices<'_>>,
) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_start = prev_end;
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    if prev_start > prev_end || curr_start > curr_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary row offsets are not monotonic",
        });
    }

    let mut report = ComponentRunSplitBoundaryMergeReport {
        current_run_count: curr_end.saturating_sub(curr_start),
        ..ComponentRunSplitBoundaryMergeReport::default()
    };
    let mut prev_start_index = prev_start;
    for run in runs[curr_start..curr_end].iter().copied() {
        while prev_start_index < prev_end
            && runs[prev_start_index].component_x1() < run.component_x0()
        {
            prev_start_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
        let mut prev_index = prev_start_index;
        let current_label = run.component_label().saturating_add(current_label_offset);
        while prev_index < prev_end && runs[prev_index].component_x0() <= run.component_x1() {
            let prev = runs[prev_index];
            if let Some((ref mut x0, ref mut y0, ref mut x1, ref mut y1, ref mut pixels)) = bounds {
                component_label_union_min_root_with_stats(
                    parent,
                    x0,
                    y0,
                    x1,
                    y1,
                    pixels,
                    current_label,
                    prev.component_label(),
                );
            } else {
                component_label_union_min_root(parent, current_label, prev.component_label());
            }
            report.union_count = report.union_count.saturating_add(1);
            prev_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
    }
    Ok(report)
}

fn merge_component_run_entry_split_boundary_root_areas_impl<R: ComponentRunSpanEntry>(
    split_y: usize,
    current_label_offset: usize,
    runs: &[R],
    row_offsets: &[usize],
    parent: &mut [usize],
    root_areas: &mut [usize],
) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
    if root_areas.len() < parent.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary root areas are shorter than parent labels",
        });
    }
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_start = prev_end;
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    if prev_start > prev_end || curr_start > curr_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary row offsets are not monotonic",
        });
    }

    let mut report = ComponentRunSplitBoundaryMergeReport {
        current_run_count: curr_end.saturating_sub(curr_start),
        ..ComponentRunSplitBoundaryMergeReport::default()
    };
    let mut prev_start_index = prev_start;
    for run in runs[curr_start..curr_end].iter().copied() {
        while prev_start_index < prev_end
            && runs[prev_start_index].component_x1() < run.component_x0()
        {
            prev_start_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
        let mut prev_index = prev_start_index;
        let current_label = run.component_label().saturating_add(current_label_offset);
        while prev_index < prev_end && runs[prev_index].component_x0() <= run.component_x1() {
            let current_root = cc_find(parent, current_label);
            let previous_root = cc_find(parent, runs[prev_index].component_label());
            if current_root != previous_root {
                let (keep, drop) = if current_root < previous_root {
                    (current_root, previous_root)
                } else {
                    (previous_root, current_root)
                };
                parent[drop] = keep;
                let dropped_area = core::mem::take(&mut root_areas[drop]);
                root_areas[keep] = root_areas[keep].saturating_add(dropped_area);
            }
            report.union_count = report.union_count.saturating_add(1);
            prev_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
    }
    Ok(report)
}

#[inline]
pub fn component_label_find_compress(parent: &mut [usize], index: usize) -> usize {
    cc_find(parent, index)
}

#[inline]
pub fn component_label_union_min_root(parent: &mut [usize], a: usize, b: usize) {
    let root_a = cc_find(parent, a);
    let root_b = cc_find(parent, b);
    component_label_union_min_root_from_roots(parent, root_a, root_b);
}

#[inline]
fn component_label_union_min_root_from_roots(parent: &mut [usize], root_a: usize, root_b: usize) {
    if root_a < root_b {
        parent[root_b] = root_a;
    } else if root_b < root_a {
        parent[root_a] = root_b;
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
pub fn component_label_union_min_root_with_stats(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    a: usize,
    b: usize,
) {
    let root_a = cc_find(parent, a);
    let root_b = cc_find(parent, b);
    component_label_union_min_root_with_stats_from_roots(
        parent, x0, y0, x1, y1, pixels, root_a, root_b,
    );
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn component_label_union_min_root_with_stats_from_roots(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    root_a: usize,
    root_b: usize,
) {
    if root_a == root_b {
        return;
    }
    let (keep, drop) = if root_a < root_b {
        (root_a, root_b)
    } else {
        (root_b, root_a)
    };
    parent[drop] = keep;
    x0[keep] = x0[keep].min(x0[drop]);
    y0[keep] = y0[keep].min(y0[drop]);
    x1[keep] = x1[keep].max(x1[drop]);
    y1[keep] = y1[keep].max(y1[drop]);
    pixels[keep] = pixels[keep].saturating_add(pixels[drop]);
    pixels[drop] = 0;
}

fn cc_find(parent: &mut [usize], mut index: usize) -> usize {
    let mut root = index;
    while parent[root] != root {
        root = parent[root];
    }
    while parent[index] != index {
        let next = parent[index];
        parent[index] = root;
        index = next;
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_boundary_merger_combines_root_areas_once() {
        let runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 5,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 6,
                label: 1,
            },
        ];
        let row_offsets = [0, 1, 2];
        let mut parent = vec![0, 1];
        let mut root_areas = vec![300, 300];

        let report = ComponentRunEntrySplitBoundaryMerger::default()
            .merge_root_areas(
                ComponentRunEntrySplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut root_areas,
            )
            .unwrap();

        assert_eq!(report.union_count, 1);
        assert_eq!(parent, [0, 0]);
        assert_eq!(root_areas, [600, 0]);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExternalRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl ComponentRunSpanEntry for ExternalRun {
        fn component_y(self) -> usize {
            self.y
        }

        fn component_x0(self) -> usize {
            self.x0
        }

        fn component_x1(self) -> usize {
            self.x1
        }

        fn component_label(self) -> usize {
            self.label
        }
    }

    #[test]
    fn split_boundary_merges_external_run_entries() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 0,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 2, 3];
        let mut parent = vec![0, 1, 2];
        let mut scratch = ComponentRunEntrySplitBoundaryMergeScratch::default();

        let report = ComponentRunEntrySplitBoundaryMerger::default()
            .merge(
                ComponentRunEntrySplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(parent[2], 0);
        assert_eq!(parent[1], 1);
        assert_eq!(report.union_count, 1);
    }

    #[test]
    fn trace_split_boundary_merges_external_run_entries() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 0,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 2, 3];
        let mut parent = vec![0, 1, 2];
        let mut scratch = TraceComponentRunSplitBoundaryMergeScratch::default();

        let report = TraceComponentRunSplitBoundaryMerger::default()
            .merge(
                TraceComponentRunSplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(parent[2], 0);
        assert_eq!(parent[1], 1);
        assert_eq!(report.union_count, 1);
    }
}
