#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::run_label::{
    ComponentRunLabelEventSink, ComponentRunLabelRunEvent, component_label_find_compress,
    component_label_find_readonly, component_run_label_geometry_events_enabled,
};
use crate::{
    ComponentRunEntrySplitBoundaryMergeArgs, ComponentRunEntrySplitBoundaryMerger,
    ComponentRunRecord, ComponentRunSpanEntry, EidosResult, TraceComponentLabelCompressAllArgs,
    TraceComponentLabelResolveScratch, TraceComponentLabelResolver,
    TraceComponentRunSplitBoundaryMergeArgs, TraceComponentRunSplitBoundaryMergeConfig,
    TraceComponentRunSplitBoundaryMergeScratch, TraceComponentRunSplitBoundaryMerger,
};

pub struct TraceLabeledRowrunTwoRangeJoinArgs<'a> {
    pub split_y: usize,
    pub height: usize,
    pub defer_bottom_label_offset: bool,
    pub build_bounds: bool,
    pub compress_labels: bool,
    pub top_runs: &'a mut Vec<ComponentRunRecord>,
    pub top_parent: &'a mut Vec<usize>,
    pub top_row_offsets: &'a mut Vec<usize>,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub bottom_runs: &'a mut Vec<ComponentRunRecord>,
    pub bottom_parent: &'a mut Vec<usize>,
    pub bottom_row_offsets: &'a [usize],
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
}

pub type TraceLabeledRowrunTwoRangeJoinCleanArgs<'a> = TraceLabeledRowrunTwoRangeJoinArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangeJoinConfig;

pub type TraceLabeledRowrunTwoRangeJoinCleanConfig = TraceLabeledRowrunTwoRangeJoinConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangeJoinReport {
    pub top_run_len_before_join: usize,
    pub top_label_len_before_join: usize,
    pub run_count: usize,
    pub label_count: usize,
    pub bottom_run_count: usize,
    pub bottom_label_count: usize,
    pub boundary_union_count: usize,
    pub compressed_label_count: usize,
}

pub type TraceLabeledRowrunTwoRangeJoinCleanReport = TraceLabeledRowrunTwoRangeJoinReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangeJoinScratch {
    boundary_merge: TraceComponentRunSplitBoundaryMergeScratch,
    label_resolve: TraceComponentLabelResolveScratch,
}

pub type TraceLabeledRowrunTwoRangeJoinCleanScratch = TraceLabeledRowrunTwoRangeJoinScratch;

pub struct TraceLabeledRowrunTwoRangeJoiner {
    config: TraceLabeledRowrunTwoRangeJoinConfig,
}

pub struct TraceLabeledRowrunTwoRangeJoinCleaner {
    joiner: TraceLabeledRowrunTwoRangeJoiner,
}

impl TraceLabeledRowrunTwoRangeJoiner {
    pub fn new(config: TraceLabeledRowrunTwoRangeJoinConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunTwoRangeJoinConfig {
        self.config
    }

    pub fn join(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinReport> {
        let _ = self.config;
        let top_run_len = args.top_runs.len();
        let top_label_len = args.top_parent.len();
        let bottom_run_count = args.bottom_runs.len();
        let bottom_label_count = args.bottom_parent.len();

        if !args.defer_bottom_label_offset {
            for run in args.bottom_runs.iter_mut() {
                run.label = (run.label as usize).saturating_add(top_label_len) as u16;
            }
        }

        args.top_runs.reserve(args.bottom_runs.len());
        args.top_runs.append(args.bottom_runs);
        append_joined_bottom_row_offsets(
            args.top_row_offsets,
            args.split_y,
            args.height,
            top_run_len,
            bottom_run_count,
            args.bottom_row_offsets,
        );

        args.top_parent.reserve(args.bottom_parent.len());
        for parent in args.bottom_parent.iter().copied() {
            args.top_parent.push(parent.saturating_add(top_label_len));
        }

        if args.build_bounds {
            args.top_x0.append(args.bottom_x0);
            args.top_y0.append(args.bottom_y0);
            args.top_x1.append(args.bottom_x1);
            args.top_y1.append(args.bottom_y1);
            args.top_pixels.append(args.bottom_pixels);
        }

        let boundary_report =
            TraceComponentRunSplitBoundaryMerger::new(TraceComponentRunSplitBoundaryMergeConfig {
                merge_bounds: args.build_bounds,
            })
            .merge(
                TraceComponentRunSplitBoundaryMergeArgs {
                    split_y: args.split_y,
                    current_label_offset: if args.defer_bottom_label_offset {
                        top_label_len
                    } else {
                        0
                    },
                    runs: args.top_runs.as_slice(),
                    row_offsets: args.top_row_offsets.as_slice(),
                    parent: args.top_parent,
                    x0: args.build_bounds.then_some(args.top_x0),
                    y0: args.build_bounds.then_some(args.top_y0),
                    x1: args.build_bounds.then_some(args.top_x1),
                    y1: args.build_bounds.then_some(args.top_y1),
                    pixels: args.build_bounds.then_some(args.top_pixels),
                },
                &mut scratch.boundary_merge,
            )?;

        let mut compressed_label_count = 0usize;
        if args.compress_labels {
            compressed_label_count = compress_flat_two_range_boundary_parents(
                args.top_runs.as_slice(),
                args.top_row_offsets.as_slice(),
                args.split_y,
                if args.defer_bottom_label_offset {
                    top_label_len
                } else {
                    0
                },
                args.top_parent,
            );
        }

        Ok(TraceLabeledRowrunTwoRangeJoinReport {
            top_run_len_before_join: top_run_len,
            top_label_len_before_join: top_label_len,
            run_count: args.top_runs.len(),
            label_count: args.top_parent.len(),
            bottom_run_count,
            bottom_label_count,
            boundary_union_count: boundary_report.union_count,
            compressed_label_count,
        })
    }

    pub fn join_with_root_areas(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinArgs<'_>,
        top_root_areas: &mut Vec<usize>,
        bottom_root_areas: &mut Vec<usize>,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinReport> {
        let _ = self.config;
        let top_run_len = args.top_runs.len();
        let top_label_len = args.top_parent.len();
        let bottom_run_count = args.bottom_runs.len();
        let bottom_label_count = args.bottom_parent.len();
        if args.build_bounds {
            return Err(crate::EidosError::InvalidFrameDescriptor {
                reason: "fused root-area range join does not build component bounds",
            });
        }
        if top_root_areas.len() != top_label_len || bottom_root_areas.len() != bottom_label_count {
            return Err(crate::EidosError::InvalidFrameDescriptor {
                reason: "fused root-area range join areas do not match parent labels",
            });
        }

        if !args.defer_bottom_label_offset {
            for run in args.bottom_runs.iter_mut() {
                run.label = (run.label as usize).saturating_add(top_label_len) as u16;
            }
        }
        args.top_runs.reserve(args.bottom_runs.len());
        args.top_runs.append(args.bottom_runs);
        append_joined_bottom_row_offsets(
            args.top_row_offsets,
            args.split_y,
            args.height,
            top_run_len,
            bottom_run_count,
            args.bottom_row_offsets,
        );

        args.top_parent.reserve(bottom_label_count);
        for parent in args.bottom_parent.iter().copied() {
            args.top_parent.push(parent.saturating_add(top_label_len));
        }
        top_root_areas.reserve(bottom_label_count);
        top_root_areas.append(bottom_root_areas);

        let current_label_offset = if args.defer_bottom_label_offset {
            top_label_len
        } else {
            0
        };
        let boundary_report = ComponentRunEntrySplitBoundaryMerger::default().merge_root_areas(
            ComponentRunEntrySplitBoundaryMergeArgs {
                split_y: args.split_y,
                current_label_offset,
                runs: args.top_runs.as_slice(),
                row_offsets: args.top_row_offsets.as_slice(),
                parent: args.top_parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
            },
            top_root_areas,
        )?;

        let mut compressed_label_count = 0usize;
        if args.compress_labels {
            compressed_label_count = compress_flat_two_range_boundary_parents(
                args.top_runs.as_slice(),
                args.top_row_offsets.as_slice(),
                args.split_y,
                current_label_offset,
                args.top_parent,
            );
        }

        Ok(TraceLabeledRowrunTwoRangeJoinReport {
            top_run_len_before_join: top_run_len,
            top_label_len_before_join: top_label_len,
            run_count: args.top_runs.len(),
            label_count: args.top_parent.len(),
            bottom_run_count,
            bottom_label_count,
            boundary_union_count: boundary_report.union_count,
            compressed_label_count,
        })
    }

    pub fn join_with_events<S>(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinReport>
    where
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.join(args, scratch);
        }

        let _ = self.config;
        let top_run_len = args.top_runs.len();
        let top_label_len = args.top_parent.len();
        let bottom_run_count = args.bottom_runs.len();
        let bottom_label_count = args.bottom_parent.len();
        let current_label_offset = if args.defer_bottom_label_offset {
            top_label_len
        } else {
            0
        };

        if !args.defer_bottom_label_offset {
            for run in args.bottom_runs.iter_mut() {
                run.label = (run.label as usize).saturating_add(top_label_len) as u16;
            }
        }

        args.top_runs.reserve(args.bottom_runs.len());
        args.top_runs.append(args.bottom_runs);
        append_joined_bottom_row_offsets(
            args.top_row_offsets,
            args.split_y,
            args.height,
            top_run_len,
            bottom_run_count,
            args.bottom_row_offsets,
        );

        args.top_parent.reserve(args.bottom_parent.len());
        for parent in args.bottom_parent.iter().copied() {
            args.top_parent.push(parent.saturating_add(top_label_len));
        }

        if args.build_bounds {
            args.top_x0.append(args.bottom_x0);
            args.top_y0.append(args.bottom_y0);
            args.top_x1.append(args.bottom_x1);
            args.top_y1.append(args.bottom_y1);
            args.top_pixels.append(args.bottom_pixels);
        }

        for (offset, run) in args.top_runs[top_run_len..].iter().copied().enumerate() {
            let label = run.component_label().saturating_add(current_label_offset);
            sink.run(ComponentRunLabelRunEvent {
                run_index: top_run_len + offset,
                y: run.component_y(),
                x0: run.component_x0(),
                x1: run.component_x1(),
                label,
                root: component_label_find_readonly(args.top_parent.as_slice(), label),
            });
        }

        let boundary_report =
            TraceComponentRunSplitBoundaryMerger::new(TraceComponentRunSplitBoundaryMergeConfig {
                merge_bounds: args.build_bounds,
            })
            .merge_with_events(
                TraceComponentRunSplitBoundaryMergeArgs {
                    split_y: args.split_y,
                    current_label_offset,
                    runs: args.top_runs.as_slice(),
                    row_offsets: args.top_row_offsets.as_slice(),
                    parent: args.top_parent,
                    x0: args.build_bounds.then_some(args.top_x0),
                    y0: args.build_bounds.then_some(args.top_y0),
                    x1: args.build_bounds.then_some(args.top_x1),
                    y1: args.build_bounds.then_some(args.top_y1),
                    pixels: args.build_bounds.then_some(args.top_pixels),
                },
                &mut scratch.boundary_merge,
                sink,
            )?;

        let mut compressed_label_count = 0usize;
        if args.compress_labels {
            let label_count = args.top_parent.len();
            compressed_label_count = TraceComponentLabelResolver::default()
                .compress_all(
                    TraceComponentLabelCompressAllArgs {
                        parent: args.top_parent,
                        label_count,
                    },
                    &mut scratch.label_resolve,
                )
                .label_count;
        }

        Ok(TraceLabeledRowrunTwoRangeJoinReport {
            top_run_len_before_join: top_run_len,
            top_label_len_before_join: top_label_len,
            run_count: args.top_runs.len(),
            label_count: args.top_parent.len(),
            bottom_run_count,
            bottom_label_count,
            boundary_union_count: boundary_report.union_count,
            compressed_label_count,
        })
    }
}

fn compress_flat_two_range_boundary_parents<R: ComponentRunSpanEntry>(
    runs: &[R],
    row_offsets: &[usize],
    split_y: usize,
    current_label_offset: usize,
    parent: &mut [usize],
) -> usize {
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    for run in runs[prev_start..prev_end].iter().copied() {
        component_label_find_compress(parent, run.component_label());
    }
    for run in runs[prev_end..curr_end].iter().copied() {
        component_label_find_compress(
            parent,
            run.component_label().saturating_add(current_label_offset),
        );
    }
    for label in 0..parent.len() {
        let immediate = parent[label];
        parent[label] = parent[immediate];
    }
    parent.len()
}

fn append_joined_bottom_row_offsets(
    top_row_offsets: &mut Vec<usize>,
    split_y: usize,
    height: usize,
    top_run_len: usize,
    bottom_run_count: usize,
    bottom_row_offsets: &[usize],
) {
    let target_len = height.saturating_add(1);
    let split_len = split_y.saturating_add(1).min(target_len);
    top_row_offsets.resize(split_len, top_run_len);
    if let Some(split_offset) = top_row_offsets.last_mut() {
        *split_offset = top_run_len;
    }

    let remaining = target_len.saturating_sub(top_row_offsets.len());
    top_row_offsets.reserve(remaining);
    for offset in bottom_row_offsets.iter().copied().skip(1).take(remaining) {
        top_row_offsets.push(top_run_len.saturating_add(offset));
    }
    if top_row_offsets.len() < target_len {
        top_row_offsets.resize(target_len, top_run_len.saturating_add(bottom_run_count));
    }
}

fn compact_component_runs_by_root_area_rows(
    runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut [usize],
    parent: &[usize],
    root_areas: &[usize],
    min_area: usize,
) -> usize {
    let original_len = runs.len();
    let mut write = 0usize;
    for row in 0..row_offsets.len().saturating_sub(1) {
        let row_start = row_offsets[row].min(original_len);
        let row_end = row_offsets[row + 1].min(original_len);
        row_offsets[row] = write;
        for read in row_start..row_end {
            let run = runs[read];
            let root = parent
                .get(run.label as usize)
                .copied()
                .unwrap_or(usize::MAX);
            if root_areas.get(root).copied().unwrap_or(0) >= min_area {
                runs[write] = run;
                write += 1;
            }
        }
    }
    if let Some(last) = row_offsets.last_mut() {
        *last = write;
    }
    runs.truncate(write);
    original_len.saturating_sub(write)
}

fn compact_component_runs_by_survivor_dispatch_rows(
    runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut [usize],
    parent: &[usize],
    root_areas: &[usize],
    min_area: usize,
    survivor_roots: &mut Vec<u16>,
) -> usize {
    survivor_roots.clear();
    survivor_roots.reserve(parent.len());
    survivor_roots.extend(parent.iter().copied().map(|root| {
        if root_areas.get(root).copied().unwrap_or(0) >= min_area {
            u16::try_from(root).unwrap_or(u16::MAX - 1)
        } else {
            u16::MAX
        }
    }));

    let original_len = runs.len();
    let mut write = 0usize;
    for row in 0..row_offsets.len().saturating_sub(1) {
        let row_start = row_offsets[row].min(original_len);
        let row_end = row_offsets[row + 1].min(original_len);
        row_offsets[row] = write;
        for read in row_start..row_end {
            let run = runs[read];
            if survivor_roots[run.label as usize] != u16::MAX {
                runs[write] = run;
                write += 1;
            }
        }
    }
    if let Some(last) = row_offsets.last_mut() {
        *last = write;
    }
    runs.truncate(write);
    original_len.saturating_sub(write)
}

impl Default for TraceLabeledRowrunTwoRangeJoiner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunTwoRangeJoinConfig)
    }
}

impl TraceLabeledRowrunTwoRangeJoinCleaner {
    pub fn new(config: TraceLabeledRowrunTwoRangeJoinCleanConfig) -> Self {
        Self {
            joiner: TraceLabeledRowrunTwoRangeJoiner::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunTwoRangeJoinCleanConfig {
        self.joiner.config()
    }

    pub fn join(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinCleanReport> {
        self.joiner.join(args, scratch)
    }

    pub fn join_with_root_areas(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinCleanArgs<'_>,
        top_root_areas: &mut Vec<usize>,
        bottom_root_areas: &mut Vec<usize>,
        _scratch: &mut TraceLabeledRowrunTwoRangeJoinCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinCleanReport> {
        self.joiner
            .join_with_root_areas(args, top_root_areas, bottom_root_areas)
    }

    pub fn compact_runs_by_root_area_rows(
        runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut [usize],
        parent: &[usize],
        root_areas: &[usize],
        min_area: usize,
    ) -> usize {
        compact_component_runs_by_root_area_rows(runs, row_offsets, parent, root_areas, min_area)
    }

    pub fn compact_runs_by_survivor_dispatch_rows(
        runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut [usize],
        parent: &[usize],
        root_areas: &[usize],
        min_area: usize,
        survivor_roots: &mut Vec<u16>,
    ) -> usize {
        compact_component_runs_by_survivor_dispatch_rows(
            runs,
            row_offsets,
            parent,
            root_areas,
            min_area,
            survivor_roots,
        )
    }

    pub fn join_with_events<S>(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinCleanScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinCleanReport>
    where
        S: ComponentRunLabelEventSink,
    {
        self.joiner.join_with_events(args, scratch, sink)
    }
}

impl Default for TraceLabeledRowrunTwoRangeJoinCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunTwoRangeJoinConfig)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_boundary_parent_compress_matches_generic_forest_compress() {
        let runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 0,
                x1: 4,
                label: 2,
            },
            ComponentRunRecord {
                y: 1,
                x0: 5,
                x1: 9,
                label: 4,
            },
            ComponentRunRecord {
                y: 2,
                x0: 0,
                x1: 9,
                label: 6,
            },
        ];
        let row_offsets = [0usize, 0, 2, 3];
        // Labels 3/5/7 still point at their formerly canonical local roots.
        let mut generic = vec![0usize, 1, 1, 2, 2, 4, 4, 6, 8];
        let mut specialized = generic.clone();
        let label_count = generic.len();
        TraceComponentLabelResolver::default().compress_all(
            TraceComponentLabelCompressAllArgs {
                parent: generic.as_mut_slice(),
                label_count,
            },
            &mut TraceComponentLabelResolveScratch,
        );

        let compressed = compress_flat_two_range_boundary_parents(
            runs.as_slice(),
            row_offsets.as_slice(),
            2,
            0,
            specialized.as_mut_slice(),
        );

        assert_eq!(compressed, label_count);
        assert_eq!(specialized, generic);
    }

    #[test]
    fn trace_labeled_rowrun_two_range_joiner_offsets_bottom_runs_and_labels() {
        let mut top_runs = vec![ComponentRunRecord {
            y: 0,
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let mut top_parent = vec![0usize];
        let mut top_offsets = vec![0, 1, 1];
        let mut top_x0 = Vec::new();
        let mut top_y0 = Vec::new();
        let mut top_x1 = Vec::new();
        let mut top_y1 = Vec::new();
        let mut top_pixels = Vec::new();
        let mut bottom_runs = vec![ComponentRunRecord {
            y: 2,
            x0: 2,
            x1: 5,
            label: 0,
        }];
        let mut bottom_parent = vec![0usize];
        let bottom_offsets = vec![0, 1, 1];
        let mut bottom_x0 = Vec::new();
        let mut bottom_y0 = Vec::new();
        let mut bottom_x1 = Vec::new();
        let mut bottom_y1 = Vec::new();
        let mut bottom_pixels = Vec::new();
        let mut scratch = TraceLabeledRowrunTwoRangeJoinScratch::default();

        let report = TraceLabeledRowrunTwoRangeJoiner::default()
            .join(
                TraceLabeledRowrunTwoRangeJoinArgs {
                    split_y: 2,
                    height: 4,
                    defer_bottom_label_offset: false,
                    build_bounds: false,
                    compress_labels: false,
                    top_runs: &mut top_runs,
                    top_parent: &mut top_parent,
                    top_row_offsets: &mut top_offsets,
                    top_x0: &mut top_x0,
                    top_y0: &mut top_y0,
                    top_x1: &mut top_x1,
                    top_y1: &mut top_y1,
                    top_pixels: &mut top_pixels,
                    bottom_runs: &mut bottom_runs,
                    bottom_parent: &mut bottom_parent,
                    bottom_row_offsets: &bottom_offsets,
                    bottom_x0: &mut bottom_x0,
                    bottom_y0: &mut bottom_y0,
                    bottom_x1: &mut bottom_x1,
                    bottom_y1: &mut bottom_y1,
                    bottom_pixels: &mut bottom_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.top_run_len_before_join, 1);
        assert_eq!(report.top_label_len_before_join, 1);
        assert_eq!(report.run_count, 2);
        assert_eq!(report.label_count, 2);
        assert!(bottom_runs.is_empty());
        let joined_label = top_runs[1].label;
        assert_eq!(joined_label, 1);
        assert_eq!(top_parent, vec![0, 1]);
        assert_eq!(top_offsets, vec![0, 1, 1, 2, 2]);
    }

    #[test]
    fn fused_root_area_join_keeps_component_only_large_after_boundary_union() {
        let mut top_runs = vec![ComponentRunRecord {
            y: 0,
            x0: 0,
            x1: 300,
            label: 0,
        }];
        let mut top_parent = vec![0];
        let mut top_offsets = vec![0, 1];
        let mut top_root_areas = vec![300];
        let mut bottom_runs = vec![ComponentRunRecord {
            y: 1,
            x0: 0,
            x1: 300,
            label: 0,
        }];
        let mut bottom_parent = vec![0];
        let bottom_offsets = vec![0, 1];
        let mut bottom_root_areas = vec![300];
        let mut empty = Vec::new();

        TraceLabeledRowrunTwoRangeJoiner::default()
            .join_with_root_areas(
                TraceLabeledRowrunTwoRangeJoinArgs {
                    split_y: 1,
                    height: 2,
                    defer_bottom_label_offset: false,
                    build_bounds: false,
                    compress_labels: true,
                    top_runs: &mut top_runs,
                    top_parent: &mut top_parent,
                    top_row_offsets: &mut top_offsets,
                    top_x0: &mut empty,
                    top_y0: &mut Vec::new(),
                    top_x1: &mut Vec::new(),
                    top_y1: &mut Vec::new(),
                    top_pixels: &mut Vec::new(),
                    bottom_runs: &mut bottom_runs,
                    bottom_parent: &mut bottom_parent,
                    bottom_row_offsets: &bottom_offsets,
                    bottom_x0: &mut Vec::new(),
                    bottom_y0: &mut Vec::new(),
                    bottom_x1: &mut Vec::new(),
                    bottom_y1: &mut Vec::new(),
                    bottom_pixels: &mut Vec::new(),
                },
                &mut top_root_areas,
                &mut bottom_root_areas,
            )
            .unwrap();

        assert_eq!(top_root_areas, [600, 0]);
        compact_component_runs_by_root_area_rows(
            &mut top_runs,
            &mut top_offsets,
            &top_parent,
            &top_root_areas,
            432,
        );
        assert_eq!(top_runs.len(), 2);
        assert_eq!(top_offsets, [0, 1, 2]);
    }

    #[test]
    fn root_area_compaction_rewrites_empty_row_offsets_in_one_pass() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 0,
                x0: 0,
                x1: 3,
                label: 0,
            },
            ComponentRunRecord {
                y: 2,
                x0: 5,
                x1: 9,
                label: 1,
            },
            ComponentRunRecord {
                y: 3,
                x0: 1,
                x1: 6,
                label: 2,
            },
        ];
        let mut offsets = vec![0, 1, 1, 2, 3];
        let parent = vec![0, 1, 2];
        let root_areas = vec![3, 4, 5];

        let removed = compact_component_runs_by_root_area_rows(
            &mut runs,
            &mut offsets,
            &parent,
            &root_areas,
            5,
        );

        assert_eq!(removed, 2);
        assert_eq!(runs.iter().map(|run| run.y).collect::<Vec<_>>(), [3]);
        assert_eq!(offsets, [0, 0, 0, 0, 1]);

        let removed = compact_component_runs_by_root_area_rows(
            &mut runs,
            &mut offsets,
            &parent,
            &root_areas,
            0,
        );
        assert_eq!(removed, 0);
        assert_eq!(offsets, [0, 0, 0, 0, 1]);
    }
}
