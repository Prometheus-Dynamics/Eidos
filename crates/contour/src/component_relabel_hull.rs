#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_mask::{
    ComponentBoundsFilteredMergeCleanScratch, ComponentRunRecord, PackedComponentRun,
};

use crate::{
    BoundaryExtremaHullRowSpanRunAppendCleanArgs, BoundaryExtremaHullRowSpanRunAppendCleanConfig,
    BoundaryExtremaHullRowSpanRunAppendCleanReport,
    BoundaryExtremaHullRowSpanRunAppendCleanScratch, BoundaryExtremaHullRowSpanRunAppendCleaner,
    ClippedBoundaryExtremaRunUpdateArgs, ClippedBoundaryExtremaRunUpdateScratch,
    ClippedBoundaryExtremaRunUpdater, HullRowSpanChainAppendArgs,
    HullRowSpanChainAppendManyCleanArgs, HullRowSpanChainAppendManyCleanScratch,
    HullRowSpanChainAppendManyCleaner, HullRowSpanChainAppendScratch, HullRowSpanChainAppender,
    HullRowSpanChainResetMergeCleanArgs, HullRowSpanChainResetMergeCleanScratch,
    HullRowSpanChainResetMergeCleaner, HullRowSpanRecord,
};

#[derive(Debug)]
pub struct ComponentRunPrebuildEmptyWorkspaceClearCleanArgs<'a> {
    pub touched_roots: &'a mut Vec<usize>,
    pub hull_run_next: Option<&'a mut Vec<usize>>,
    pub hull_row_spans: Option<&'a mut Vec<HullRowSpanRecord>>,
    pub root_run_heads: Option<&'a mut Vec<usize>>,
    pub root_run_tails: Option<&'a mut Vec<usize>>,
    pub root_run_next: Option<&'a mut Vec<usize>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPrebuildEmptyWorkspaceClearCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPrebuildEmptyWorkspaceClearCleanReport {
    pub cleared_touched_roots: bool,
    pub cleared_hull_run_next: bool,
    pub cleared_hull_row_spans: bool,
    pub cleared_root_run_heads: bool,
    pub cleared_root_run_tails: bool,
    pub cleared_root_run_next: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPrebuildEmptyWorkspaceClearCleanScratch;

pub struct ComponentRunPrebuildEmptyWorkspaceClearCleaner {
    config: ComponentRunPrebuildEmptyWorkspaceClearCleanConfig,
}

pub struct ComponentRunRelabelWorkspacePrepareCleanArgs<'a> {
    pub labels: usize,
    pub run_capacity: usize,
    pub bounds_mode: Option<eidos_mask::ComponentBoundsPrepareMode>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<crate::PointI>,
    pub max_sum_point: &'a mut Vec<crate::PointI>,
    pub min_diff_point: &'a mut Vec<crate::PointI>,
    pub max_diff_point: &'a mut Vec<crate::PointI>,
    pub points_seen: &'a mut Vec<usize>,
    pub hull_run_heads: &'a mut Vec<usize>,
    pub hull_run_tails: &'a mut Vec<usize>,
    pub hull_span_counts: &'a mut Vec<usize>,
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
    pub root_run_heads: &'a mut Vec<usize>,
    pub root_run_tails: &'a mut Vec<usize>,
    pub root_run_next: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelWorkspacePrepareCleanConfig {
    pub prepare_geom: bool,
    pub prepare_extrema: bool,
    pub prepare_chains: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelWorkspacePrepareCleanReport {
    pub labels: usize,
    pub bounds_prepared: bool,
    pub geom_prepared: bool,
    pub extrema_prepared: bool,
    pub chains_prepared: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelWorkspacePrepareCleanScratch {
    bounds_prepare: eidos_mask::ComponentBoundsPrepareScratch,
    geom_prepare: ComponentRunRelabelHullGeometryPrepareCleanScratch,
}

pub struct ComponentRunRelabelWorkspacePrepareCleaner {
    config: ComponentRunRelabelWorkspacePrepareCleanConfig,
}

impl ComponentRunPrebuildEmptyWorkspaceClearCleaner {
    pub fn new(config: ComponentRunPrebuildEmptyWorkspaceClearCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunPrebuildEmptyWorkspaceClearCleanConfig {
        self.config
    }

    pub fn clear(
        &self,
        args: ComponentRunPrebuildEmptyWorkspaceClearCleanArgs<'_>,
        _scratch: &mut ComponentRunPrebuildEmptyWorkspaceClearCleanScratch,
    ) -> ComponentRunPrebuildEmptyWorkspaceClearCleanReport {
        let _ = self.config;
        let cleared_touched_roots = !args.touched_roots.is_empty();
        args.touched_roots.clear();

        let mut report = ComponentRunPrebuildEmptyWorkspaceClearCleanReport {
            cleared_touched_roots,
            ..ComponentRunPrebuildEmptyWorkspaceClearCleanReport::default()
        };

        if let Some(hull_run_next) = args.hull_run_next {
            report.cleared_hull_run_next = !hull_run_next.is_empty();
            hull_run_next.clear();
        }
        if let Some(hull_row_spans) = args.hull_row_spans {
            report.cleared_hull_row_spans = !hull_row_spans.is_empty();
            hull_row_spans.clear();
        }
        if let Some(root_run_heads) = args.root_run_heads {
            report.cleared_root_run_heads = !root_run_heads.is_empty();
            root_run_heads.clear();
        }
        if let Some(root_run_tails) = args.root_run_tails {
            report.cleared_root_run_tails = !root_run_tails.is_empty();
            root_run_tails.clear();
        }
        if let Some(root_run_next) = args.root_run_next {
            report.cleared_root_run_next = !root_run_next.is_empty();
            root_run_next.clear();
        }

        report
    }
}

impl Default for ComponentRunPrebuildEmptyWorkspaceClearCleaner {
    fn default() -> Self {
        Self::new(ComponentRunPrebuildEmptyWorkspaceClearCleanConfig)
    }
}

impl ComponentRunRelabelWorkspacePrepareCleaner {
    pub fn new(config: ComponentRunRelabelWorkspacePrepareCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRelabelWorkspacePrepareCleanConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: ComponentRunRelabelWorkspacePrepareCleanArgs<'_>,
        scratch: &mut ComponentRunRelabelWorkspacePrepareCleanScratch,
    ) -> ComponentRunRelabelWorkspacePrepareCleanReport {
        let bounds_prepared = if let Some(bounds_mode) = args.bounds_mode {
            eidos_mask::ComponentBoundsPrepareCleaner::new(
                eidos_mask::ComponentBoundsPrepareConfig {
                    clear_touched_roots: true,
                },
            )
            .prepare(
                eidos_mask::ComponentBoundsPrepareCleanArgs {
                    label_count: args.labels,
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                    touched_roots: args.touched_roots,
                },
                bounds_mode,
                &mut scratch.bounds_prepare,
            );
            true
        } else {
            false
        };

        if self.config.prepare_geom {
            ComponentRunRelabelHullGeometryPrepareCleaner::default().prepare(
                ComponentRunRelabelHullGeometryPrepareCleanArgs {
                    labels: args.labels,
                    run_capacity: args.run_capacity,
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                    run_heads: args.hull_run_heads,
                    run_tails: args.hull_run_tails,
                    span_counts: args.hull_span_counts,
                    run_next: args.hull_run_next,
                    row_spans: args.hull_row_spans,
                },
                &mut scratch.geom_prepare,
            );
        } else if self.config.prepare_extrema {
            crate::resize_boundary_extrema_slot_vectors(
                args.labels,
                args.min_sum,
                args.max_sum,
                args.min_diff,
                args.max_diff,
                args.min_sum_point,
                args.max_sum_point,
                args.min_diff_point,
                args.max_diff_point,
                args.points_seen,
            );
        }

        if self.config.prepare_chains {
            if args.root_run_heads.len() < args.labels {
                args.root_run_heads.resize(args.labels, usize::MAX);
                args.root_run_tails.resize(args.labels, usize::MAX);
            }
            if args.root_run_next.len() < args.run_capacity {
                args.root_run_next.resize(args.run_capacity, usize::MAX);
            }
        }

        ComponentRunRelabelWorkspacePrepareCleanReport {
            labels: args.labels,
            bounds_prepared,
            geom_prepared: self.config.prepare_geom,
            extrema_prepared: self.config.prepare_extrema && !self.config.prepare_geom,
            chains_prepared: self.config.prepare_chains,
        }
    }
}

impl Default for ComponentRunRelabelWorkspacePrepareCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRelabelWorkspacePrepareCleanConfig::default())
    }
}

pub struct ComponentRunRelabelHullGeometryPrepareCleanArgs<'a> {
    pub labels: usize,
    pub run_capacity: usize,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<crate::PointI>,
    pub max_sum_point: &'a mut Vec<crate::PointI>,
    pub min_diff_point: &'a mut Vec<crate::PointI>,
    pub max_diff_point: &'a mut Vec<crate::PointI>,
    pub points_seen: &'a mut Vec<usize>,
    pub run_heads: &'a mut Vec<usize>,
    pub run_tails: &'a mut Vec<usize>,
    pub span_counts: &'a mut Vec<usize>,
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

pub struct ComponentRunRelabelHullGeometryEnsureCleanArgs<'a> {
    pub labels: usize,
    pub include_hull_slots: bool,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<crate::PointI>,
    pub max_sum_point: &'a mut Vec<crate::PointI>,
    pub min_diff_point: &'a mut Vec<crate::PointI>,
    pub max_diff_point: &'a mut Vec<crate::PointI>,
    pub points_seen: &'a mut Vec<usize>,
    pub run_heads: &'a mut Vec<usize>,
    pub run_tails: &'a mut Vec<usize>,
    pub span_counts: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelHullGeometryPrepareCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelHullGeometryEnsureCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelHullGeometryPrepareCleanReport {
    pub labels: usize,
    pub run_capacity: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelHullGeometryEnsureCleanReport {
    pub labels: usize,
    pub hull_slots_included: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelHullGeometryPrepareCleanScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelHullGeometryEnsureCleanScratch;

#[derive(Clone, Debug, Default)]
pub struct ComponentRunRelabelHullGeometryPrepareCleaner {
    config: ComponentRunRelabelHullGeometryPrepareCleanConfig,
}

#[derive(Clone, Debug, Default)]
pub struct ComponentRunRelabelHullGeometryEnsureCleaner {
    config: ComponentRunRelabelHullGeometryEnsureCleanConfig,
}

pub struct ComponentRunRootGeometrySidecarAppendCleanArgs<'a> {
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub no_span: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [crate::PointI],
    pub max_sum_point: &'a mut [crate::PointI],
    pub min_diff_point: &'a mut [crate::PointI],
    pub max_diff_point: &'a mut [crate::PointI],
    pub points_seen: &'a mut [usize],
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

pub struct ComponentRunRootGeometrySidecarMergeCleanArgs<'a> {
    pub keep: usize,
    pub drop: usize,
    pub no_span: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [crate::PointI],
    pub max_sum_point: &'a mut [crate::PointI],
    pub min_diff_point: &'a mut [crate::PointI],
    pub max_diff_point: &'a mut [crate::PointI],
    pub points_seen: &'a mut [usize],
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunRootGeometrySidecarCleanConfig {
    pub build_extrema: bool,
    pub build_hull_spans: bool,
}

impl Default for ComponentRunRootGeometrySidecarCleanConfig {
    fn default() -> Self {
        Self {
            build_extrema: true,
            build_hull_spans: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootGeometrySidecarAppendCleanReport {
    pub appended: bool,
    pub extrema_updated: bool,
    pub hull_span_appended: bool,
    pub hull_tail_merged: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootGeometrySidecarMergeCleanReport {
    pub merged: bool,
    pub extrema_merged: bool,
    pub hull_merged: bool,
    pub hull_rebuilt: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootGeometrySidecarCleanScratch {
    append: BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    extrema_update: ClippedBoundaryExtremaRunUpdateScratch,
    hull_append: HullRowSpanChainAppendScratch,
    rebuild_spans: Vec<HullRowSpanRecord>,
}

pub struct ComponentRunRootGeometrySidecarCleaner {
    config: ComponentRunRootGeometrySidecarCleanConfig,
}

impl ComponentRunRootGeometrySidecarCleaner {
    pub fn new(config: ComponentRunRootGeometrySidecarCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRootGeometrySidecarCleanConfig {
        self.config
    }

    pub fn append_run(
        &self,
        args: ComponentRunRootGeometrySidecarAppendCleanArgs<'_>,
        scratch: &mut ComponentRunRootGeometrySidecarCleanScratch,
    ) -> ComponentRunRootGeometrySidecarAppendCleanReport {
        let mut extrema_updated = false;
        let mut hull_span_appended = false;
        let mut hull_tail_merged = false;

        if self.config.build_extrema {
            let update = ClippedBoundaryExtremaRunUpdater::default().update(
                ClippedBoundaryExtremaRunUpdateArgs {
                    root: args.root,
                    y: args.y,
                    x0: args.x0,
                    x1: args.x1,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                },
                &mut scratch.extrema_update,
            );
            extrema_updated = update.updated;
        }

        if self.config.build_hull_spans {
            let append = HullRowSpanChainAppender::default().append(
                HullRowSpanChainAppendArgs {
                    root: args.root,
                    y: args.y,
                    x0: args.x0,
                    x1: args.x1,
                    frame_height: args.frame_height,
                    run_heads: args.run_heads,
                    run_tails: args.run_tails,
                    span_counts: args.span_counts,
                    run_next: args.run_next,
                    row_spans: args.row_spans,
                },
                &mut scratch.hull_append,
            );
            hull_span_appended = append.appended;
            hull_tail_merged = append.merged_tail;
        }

        ComponentRunRootGeometrySidecarAppendCleanReport {
            appended: true,
            extrema_updated,
            hull_span_appended,
            hull_tail_merged,
        }
    }

    pub fn merge_roots(
        &self,
        mut args: ComponentRunRootGeometrySidecarMergeCleanArgs<'_>,
        scratch: &mut ComponentRunRootGeometrySidecarCleanScratch,
    ) -> ComponentRunRootGeometrySidecarMergeCleanReport {
        if args.keep == args.drop {
            return ComponentRunRootGeometrySidecarMergeCleanReport::default();
        }

        let extrema_merged = self.config.build_extrema && merge_sidecar_extrema_slots(&mut args);
        let (hull_merged, hull_rebuilt) = if self.config.build_hull_spans {
            merge_sidecar_hull_slots(args, scratch)
        } else {
            (false, false)
        };

        ComponentRunRootGeometrySidecarMergeCleanReport {
            merged: extrema_merged || hull_merged,
            extrema_merged,
            hull_merged,
            hull_rebuilt,
        }
    }
}

impl Default for ComponentRunRootGeometrySidecarCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRootGeometrySidecarCleanConfig::default())
    }
}

fn merge_sidecar_extrema_slots(
    args: &mut ComponentRunRootGeometrySidecarMergeCleanArgs<'_>,
) -> bool {
    let keep = args.keep;
    let drop = args.drop;
    let index = keep.max(drop);
    if index >= args.min_sum.len()
        || index >= args.max_sum.len()
        || index >= args.min_diff.len()
        || index >= args.max_diff.len()
        || index >= args.min_sum_point.len()
        || index >= args.max_sum_point.len()
        || index >= args.min_diff_point.len()
        || index >= args.max_diff_point.len()
        || index >= args.points_seen.len()
    {
        return false;
    }
    if args.points_seen[drop] == 0 {
        return false;
    }
    if args.points_seen[keep] == 0 {
        args.min_sum[keep] = args.min_sum[drop];
        args.max_sum[keep] = args.max_sum[drop];
        args.min_diff[keep] = args.min_diff[drop];
        args.max_diff[keep] = args.max_diff[drop];
        args.min_sum_point[keep] = args.min_sum_point[drop];
        args.max_sum_point[keep] = args.max_sum_point[drop];
        args.min_diff_point[keep] = args.min_diff_point[drop];
        args.max_diff_point[keep] = args.max_diff_point[drop];
        args.points_seen[keep] = args.points_seen[drop];
    } else {
        if args.min_sum[drop] < args.min_sum[keep] {
            args.min_sum[keep] = args.min_sum[drop];
            args.min_sum_point[keep] = args.min_sum_point[drop];
        }
        if args.max_sum[drop] > args.max_sum[keep] {
            args.max_sum[keep] = args.max_sum[drop];
            args.max_sum_point[keep] = args.max_sum_point[drop];
        }
        if args.min_diff[drop] < args.min_diff[keep] {
            args.min_diff[keep] = args.min_diff[drop];
            args.min_diff_point[keep] = args.min_diff_point[drop];
        }
        if args.max_diff[drop] > args.max_diff[keep] {
            args.max_diff[keep] = args.max_diff[drop];
            args.max_diff_point[keep] = args.max_diff_point[drop];
        }
        args.points_seen[keep] = args.points_seen[keep].saturating_add(args.points_seen[drop]);
    }

    args.min_sum[drop] = i32::MAX;
    args.max_sum[drop] = i32::MIN;
    args.min_diff[drop] = i32::MAX;
    args.max_diff[drop] = i32::MIN;
    args.min_sum_point[drop] = crate::PointI { x: 0, y: 0 };
    args.max_sum_point[drop] = crate::PointI { x: 0, y: 0 };
    args.min_diff_point[drop] = crate::PointI { x: 0, y: 0 };
    args.max_diff_point[drop] = crate::PointI { x: 0, y: 0 };
    args.points_seen[drop] = 0;
    true
}

fn merge_sidecar_hull_slots(
    args: ComponentRunRootGeometrySidecarMergeCleanArgs<'_>,
    scratch: &mut ComponentRunRootGeometrySidecarCleanScratch,
) -> (bool, bool) {
    let keep = args.keep;
    let drop = args.drop;
    if keep >= args.run_heads.len()
        || drop >= args.run_heads.len()
        || keep >= args.run_tails.len()
        || drop >= args.run_tails.len()
        || keep >= args.span_counts.len()
        || drop >= args.span_counts.len()
    {
        return (false, false);
    }
    let drop_head = args.run_heads[drop];
    if drop_head == args.no_span {
        reset_sidecar_hull_slot(
            drop,
            args.no_span,
            args.run_heads,
            args.run_tails,
            args.span_counts,
        );
        return (false, false);
    }
    let keep_head = args.run_heads[keep];
    if keep_head == args.no_span {
        args.run_heads[keep] = drop_head;
        args.run_tails[keep] = args.run_tails[drop];
        args.span_counts[keep] = args.span_counts[drop];
        reset_sidecar_hull_slot(
            drop,
            args.no_span,
            args.run_heads,
            args.run_tails,
            args.span_counts,
        );
        return (true, false);
    }

    let keep_tail = args.run_tails[keep];
    let drop_tail = args.run_tails[drop];
    if keep_tail >= args.row_spans.len()
        || keep_head >= args.row_spans.len()
        || drop_tail >= args.row_spans.len()
        || drop_head >= args.row_spans.len()
    {
        return (false, false);
    }

    let keep_tail_y = args.row_spans[keep_tail].y;
    let keep_head_y = args.row_spans[keep_head].y;
    let drop_tail_y = args.row_spans[drop_tail].y;
    let drop_head_y = args.row_spans[drop_head].y;

    if keep_tail_y <= drop_head_y {
        append_hull_chain_after_keep(keep, drop, args, keep_tail_y == drop_head_y);
        (true, false)
    } else if drop_tail_y <= keep_head_y {
        prepend_hull_chain_before_keep(keep, drop, args, drop_tail_y == keep_head_y);
        (true, false)
    } else {
        rebuild_interleaved_hull_chain(keep, drop, args, scratch);
        (true, true)
    }
}

fn reset_sidecar_hull_slot(
    root: usize,
    no_span: usize,
    run_heads: &mut [usize],
    run_tails: &mut [usize],
    span_counts: &mut [usize],
) {
    run_heads[root] = no_span;
    run_tails[root] = no_span;
    span_counts[root] = 0;
}

fn append_hull_chain_after_keep(
    keep: usize,
    drop: usize,
    args: ComponentRunRootGeometrySidecarMergeCleanArgs<'_>,
    coalesce: bool,
) {
    let keep_tail = args.run_tails[keep];
    let drop_head = args.run_heads[drop];
    let drop_tail = args.run_tails[drop];
    let drop_count = args.span_counts[drop];

    if coalesce {
        let next_after_drop_head = args
            .run_next
            .get(drop_head)
            .copied()
            .unwrap_or(args.no_span);
        let drop_span = args.row_spans[drop_head];
        let keep_span = &mut args.row_spans[keep_tail];
        keep_span.min_x = keep_span.min_x.min(drop_span.min_x);
        keep_span.max_x = keep_span.max_x.max(drop_span.max_x);
        if keep_tail < args.run_next.len() {
            args.run_next[keep_tail] = next_after_drop_head;
        }
        if drop_head == drop_tail {
            args.run_tails[keep] = keep_tail;
        } else {
            args.run_tails[keep] = drop_tail;
        }
        args.span_counts[keep] =
            args.span_counts[keep].saturating_add(drop_count.saturating_sub(1));
    } else {
        if keep_tail < args.run_next.len() {
            args.run_next[keep_tail] = drop_head;
        }
        args.run_tails[keep] = drop_tail;
        args.span_counts[keep] = args.span_counts[keep].saturating_add(drop_count);
    }
    reset_sidecar_hull_slot(
        drop,
        args.no_span,
        args.run_heads,
        args.run_tails,
        args.span_counts,
    );
}

fn prepend_hull_chain_before_keep(
    keep: usize,
    drop: usize,
    args: ComponentRunRootGeometrySidecarMergeCleanArgs<'_>,
    coalesce: bool,
) {
    let keep_head = args.run_heads[keep];
    let keep_tail = args.run_tails[keep];
    let drop_head = args.run_heads[drop];
    let drop_tail = args.run_tails[drop];
    let drop_count = args.span_counts[drop];

    if coalesce {
        let next_after_keep_head = args
            .run_next
            .get(keep_head)
            .copied()
            .unwrap_or(args.no_span);
        let keep_span = args.row_spans[keep_head];
        let drop_span = &mut args.row_spans[drop_tail];
        drop_span.min_x = drop_span.min_x.min(keep_span.min_x);
        drop_span.max_x = drop_span.max_x.max(keep_span.max_x);
        if drop_tail < args.run_next.len() {
            args.run_next[drop_tail] = next_after_keep_head;
        }
        args.run_heads[keep] = drop_head;
        args.run_tails[keep] = if keep_head == keep_tail {
            drop_tail
        } else {
            keep_tail
        };
        args.span_counts[keep] =
            args.span_counts[keep].saturating_add(drop_count.saturating_sub(1));
    } else {
        if drop_tail < args.run_next.len() {
            args.run_next[drop_tail] = keep_head;
        }
        args.run_heads[keep] = drop_head;
        args.run_tails[keep] = keep_tail;
        args.span_counts[keep] = args.span_counts[keep].saturating_add(drop_count);
    }
    reset_sidecar_hull_slot(
        drop,
        args.no_span,
        args.run_heads,
        args.run_tails,
        args.span_counts,
    );
}

fn rebuild_interleaved_hull_chain(
    keep: usize,
    drop: usize,
    args: ComponentRunRootGeometrySidecarMergeCleanArgs<'_>,
    scratch: &mut ComponentRunRootGeometrySidecarCleanScratch,
) {
    scratch.rebuild_spans.clear();
    collect_sidecar_hull_chain(
        args.run_heads[keep],
        args.no_span,
        args.run_next,
        args.row_spans,
        &mut scratch.rebuild_spans,
    );
    collect_sidecar_hull_chain(
        args.run_heads[drop],
        args.no_span,
        args.run_next,
        args.row_spans,
        &mut scratch.rebuild_spans,
    );
    scratch.rebuild_spans.sort_by_key(|span| span.y);
    reset_sidecar_hull_slot(
        keep,
        args.no_span,
        args.run_heads,
        args.run_tails,
        args.span_counts,
    );
    reset_sidecar_hull_slot(
        drop,
        args.no_span,
        args.run_heads,
        args.run_tails,
        args.span_counts,
    );
    for span in scratch.rebuild_spans.iter().copied() {
        HullRowSpanChainAppender::default().append(
            HullRowSpanChainAppendArgs {
                root: keep,
                y: span.y,
                x0: span.min_x.max(0) as usize,
                x1: span.max_x.max(0) as usize,
                frame_height: usize::MAX,
                run_heads: args.run_heads,
                run_tails: args.run_tails,
                span_counts: args.span_counts,
                run_next: args.run_next,
                row_spans: args.row_spans,
            },
            &mut scratch.hull_append,
        );
    }
}

fn collect_sidecar_hull_chain(
    mut index: usize,
    no_span: usize,
    run_next: &[usize],
    row_spans: &[HullRowSpanRecord],
    out: &mut Vec<HullRowSpanRecord>,
) {
    while index != no_span && index < row_spans.len() {
        out.push(row_spans[index]);
        let Some(next) = run_next.get(index).copied() else {
            break;
        };
        if next == index {
            break;
        }
        index = next;
    }
}

impl ComponentRunRelabelHullGeometryEnsureCleaner {
    pub fn new(config: ComponentRunRelabelHullGeometryEnsureCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRelabelHullGeometryEnsureCleanConfig {
        self.config
    }

    pub fn ensure(
        &self,
        args: ComponentRunRelabelHullGeometryEnsureCleanArgs<'_>,
        _scratch: &mut ComponentRunRelabelHullGeometryEnsureCleanScratch,
    ) -> ComponentRunRelabelHullGeometryEnsureCleanReport {
        let no_span = usize::MAX;
        args.min_sum.resize(args.labels, i32::MAX);
        args.max_sum.resize(args.labels, i32::MIN);
        args.min_diff.resize(args.labels, i32::MAX);
        args.max_diff.resize(args.labels, i32::MIN);
        args.min_sum_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.max_sum_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.min_diff_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.max_diff_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.points_seen.resize(args.labels, 0);
        if args.include_hull_slots {
            args.run_heads.resize(args.labels, no_span);
            args.run_tails.resize(args.labels, no_span);
            args.span_counts.resize(args.labels, 0);
        }
        ComponentRunRelabelHullGeometryEnsureCleanReport {
            labels: args.labels,
            hull_slots_included: args.include_hull_slots,
        }
    }
}

impl ComponentRunRelabelHullGeometryPrepareCleaner {
    pub fn new(config: ComponentRunRelabelHullGeometryPrepareCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRelabelHullGeometryPrepareCleanConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: ComponentRunRelabelHullGeometryPrepareCleanArgs<'_>,
        _scratch: &mut ComponentRunRelabelHullGeometryPrepareCleanScratch,
    ) -> ComponentRunRelabelHullGeometryPrepareCleanReport {
        let no_span = usize::MAX;
        args.min_sum.resize(args.labels, i32::MAX);
        args.max_sum.resize(args.labels, i32::MIN);
        args.min_diff.resize(args.labels, i32::MAX);
        args.max_diff.resize(args.labels, i32::MIN);
        args.min_sum_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.max_sum_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.min_diff_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.max_diff_point
            .resize(args.labels, crate::PointI { x: 0, y: 0 });
        args.points_seen.resize(args.labels, 0);
        args.min_sum[..args.labels].fill(i32::MAX);
        args.max_sum[..args.labels].fill(i32::MIN);
        args.min_diff[..args.labels].fill(i32::MAX);
        args.max_diff[..args.labels].fill(i32::MIN);
        args.min_sum_point[..args.labels].fill(crate::PointI { x: 0, y: 0 });
        args.max_sum_point[..args.labels].fill(crate::PointI { x: 0, y: 0 });
        args.min_diff_point[..args.labels].fill(crate::PointI { x: 0, y: 0 });
        args.max_diff_point[..args.labels].fill(crate::PointI { x: 0, y: 0 });
        args.points_seen[..args.labels].fill(0);
        args.run_heads.resize(args.labels, no_span);
        args.run_tails.resize(args.labels, no_span);
        args.span_counts.resize(args.labels, 0);
        args.run_heads[..args.labels].fill(no_span);
        args.run_tails[..args.labels].fill(no_span);
        args.span_counts[..args.labels].fill(0);
        args.run_next.clear();
        args.row_spans.clear();
        if args.run_next.capacity() < args.run_capacity {
            args.run_next.reserve(args.run_capacity);
        }
        if args.row_spans.capacity() < args.run_capacity {
            args.row_spans.reserve(args.run_capacity);
        }
        ComponentRunRelabelHullGeometryPrepareCleanReport {
            labels: args.labels,
            run_capacity: args.run_capacity,
        }
    }
}

pub struct ComponentRunRootRelabelHullGeometryPrebuildCleanArgs<'a> {
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub compress_parent: bool,
    pub labels_compressed: bool,
    pub frame_width: usize,
    pub frame_height: usize,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<crate::PointI>,
    pub max_sum_point: &'a mut Vec<crate::PointI>,
    pub min_diff_point: &'a mut Vec<crate::PointI>,
    pub max_diff_point: &'a mut Vec<crate::PointI>,
    pub points_seen: &'a mut Vec<usize>,
    pub run_heads: &'a mut Vec<usize>,
    pub run_tails: &'a mut Vec<usize>,
    pub span_counts: &'a mut Vec<usize>,
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootRelabelHullGeometryPrebuildCleanReport {
    pub labels: usize,
    pub runs: usize,
}

#[derive(Default)]
pub struct ComponentRunRootRelabelHullGeometryPrebuildCleaner;

impl ComponentRunRootRelabelHullGeometryPrebuildCleaner {
    pub fn prebuild_with_parts(
        &self,
        args: ComponentRunRootRelabelHullGeometryPrebuildCleanArgs<'_>,
        relabel_scratch: &mut eidos_mask::TraceComponentRunRootRelabelCleanScratch,
        hull_append_scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    ) -> eidos_mask::EidosResult<ComponentRunRootRelabelHullGeometryPrebuildCleanReport> {
        let labels = args.parent.len();
        let run_count = args.runs.len();
        let no_span = usize::MAX;
        args.x0.resize(labels, args.frame_width);
        args.y0.resize(labels, args.frame_height);
        args.x1.resize(labels, 0);
        args.y1.resize(labels, 0);
        args.pixels.resize(labels, 0);
        args.x0[..labels].fill(args.frame_width);
        args.y0[..labels].fill(args.frame_height);
        args.x1[..labels].fill(0);
        args.y1[..labels].fill(0);
        args.pixels[..labels].fill(0);

        args.min_sum.resize(labels, i32::MAX);
        args.max_sum.resize(labels, i32::MIN);
        args.min_diff.resize(labels, i32::MAX);
        args.max_diff.resize(labels, i32::MIN);
        args.min_sum_point
            .resize(labels, crate::PointI { x: 0, y: 0 });
        args.max_sum_point
            .resize(labels, crate::PointI { x: 0, y: 0 });
        args.min_diff_point
            .resize(labels, crate::PointI { x: 0, y: 0 });
        args.max_diff_point
            .resize(labels, crate::PointI { x: 0, y: 0 });
        args.points_seen.resize(labels, 0);
        args.min_sum[..labels].fill(i32::MAX);
        args.max_sum[..labels].fill(i32::MIN);
        args.min_diff[..labels].fill(i32::MAX);
        args.max_diff[..labels].fill(i32::MIN);
        args.points_seen[..labels].fill(0);

        args.touched_roots.clear();
        args.run_heads.resize(labels, no_span);
        args.run_tails.resize(labels, no_span);
        args.span_counts.resize(labels, 0);
        args.run_heads[..labels].fill(no_span);
        args.run_tails[..labels].fill(no_span);
        args.span_counts[..labels].fill(0);
        args.run_next.clear();
        args.row_spans.clear();
        if args.run_next.capacity() < run_count {
            args.run_next.reserve(run_count);
        }
        if args.row_spans.capacity() < run_count {
            args.row_spans.reserve(run_count);
        }

        eidos_mask::TraceComponentRunRootRelabelCleanRelabeler::default().apply_with_root_runs(
            eidos_mask::TraceComponentRunRootRelabelCleanArgs {
                runs: args.runs.as_mut_slice(),
                label_offset: 0,
                parent: args.parent.as_mut_slice(),
                compress_parent: args.compress_parent,
                labels_compressed: args.labels_compressed,
                frame_height: args.frame_height,
                bounds: Some(eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs {
                    x0: args.x0.as_mut_slice(),
                    y0: args.y0.as_mut_slice(),
                    x1: args.x1.as_mut_slice(),
                    y1: args.y1.as_mut_slice(),
                    pixels: args.pixels.as_mut_slice(),
                    touched_roots: args.touched_roots,
                }),
                packed_runs: None,
            },
            relabel_scratch,
            |_report, root_runs, reset_roots| {
                BoundaryExtremaHullRowSpanRunAppendCleaner::default().append(
                    BoundaryExtremaHullRowSpanRunAppendCleanArgs {
                        spans: root_runs
                            .iter()
                            .map(|span| (span.root, span.y, span.x0, span.x1)),
                        reset_roots,
                        frame_width: usize::MAX,
                        frame_height: args.frame_height,
                        no_span,
                        min_sum: args.min_sum,
                        max_sum: args.max_sum,
                        min_diff: args.min_diff,
                        max_diff: args.max_diff,
                        min_sum_point: args.min_sum_point,
                        max_sum_point: args.max_sum_point,
                        min_diff_point: args.min_diff_point,
                        max_diff_point: args.max_diff_point,
                        points_seen: args.points_seen,
                        run_heads: args.run_heads,
                        run_tails: args.run_tails,
                        span_counts: args.span_counts,
                        run_next: args.run_next,
                        row_spans: args.row_spans,
                    },
                    hull_append_scratch,
                );
            },
        )?;

        Ok(ComponentRunRootRelabelHullGeometryPrebuildCleanReport {
            labels,
            runs: run_count,
        })
    }
}

pub struct ComponentRunRootRelabelChainPrebuildCleanArgs<'a> {
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub compress_parent: bool,
    pub labels_compressed: bool,
    pub frame_width: usize,
    pub frame_height: usize,
    pub prebuild_extrema: bool,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
    pub root_run_heads: &'a mut Vec<usize>,
    pub root_run_tails: &'a mut Vec<usize>,
    pub root_run_next: &'a mut Vec<usize>,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<crate::PointI>,
    pub max_sum_point: &'a mut Vec<crate::PointI>,
    pub min_diff_point: &'a mut Vec<crate::PointI>,
    pub max_diff_point: &'a mut Vec<crate::PointI>,
    pub points_seen: &'a mut Vec<usize>,
    pub hull_run_heads: &'a mut Vec<usize>,
    pub hull_run_tails: &'a mut Vec<usize>,
    pub hull_span_counts: &'a mut Vec<usize>,
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootRelabelChainPrebuildCleanReport {
    pub labels: usize,
    pub runs: usize,
}

#[derive(Default)]
pub struct ComponentRunRootRelabelChainPrebuildCleaner;

impl ComponentRunRootRelabelChainPrebuildCleaner {
    pub fn prebuild_with_parts(
        &self,
        args: ComponentRunRootRelabelChainPrebuildCleanArgs<'_>,
        relabel_scratch: &mut eidos_mask::TraceComponentRunRootRelabelCleanScratch,
        hull_append_scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
        chain_scratch: &mut eidos_mask::TraceComponentRunRootChainBuildCleanScratch,
    ) -> eidos_mask::EidosResult<ComponentRunRootRelabelChainPrebuildCleanReport> {
        let labels = args.parent.len();
        let run_count = args.runs.len();
        let no_span = usize::MAX;
        args.x0.resize(labels, args.frame_width);
        args.y0.resize(labels, args.frame_height);
        args.x1.resize(labels, 0);
        args.y1.resize(labels, 0);
        args.pixels.resize(labels, 0);
        args.x0[..labels].fill(args.frame_width);
        args.y0[..labels].fill(args.frame_height);
        args.x1[..labels].fill(0);
        args.y1[..labels].fill(0);
        args.pixels[..labels].fill(0);

        if args.prebuild_extrema {
            args.min_sum.resize(labels, i32::MAX);
            args.max_sum.resize(labels, i32::MIN);
            args.min_diff.resize(labels, i32::MAX);
            args.max_diff.resize(labels, i32::MIN);
            args.min_sum_point
                .resize(labels, crate::PointI { x: 0, y: 0 });
            args.max_sum_point
                .resize(labels, crate::PointI { x: 0, y: 0 });
            args.min_diff_point
                .resize(labels, crate::PointI { x: 0, y: 0 });
            args.max_diff_point
                .resize(labels, crate::PointI { x: 0, y: 0 });
            args.points_seen.resize(labels, 0);
        }

        args.touched_roots.clear();
        args.root_run_heads.resize(labels, no_span);
        args.root_run_tails.resize(labels, no_span);
        args.root_run_heads[..labels].fill(no_span);
        args.root_run_tails[..labels].fill(no_span);
        args.root_run_next.resize(run_count, no_span);

        eidos_mask::TraceComponentRunRootRelabelCleanRelabeler::default().apply_with_root_runs(
            eidos_mask::TraceComponentRunRootRelabelCleanArgs {
                runs: args.runs.as_mut_slice(),
                label_offset: 0,
                parent: args.parent.as_mut_slice(),
                compress_parent: args.compress_parent,
                labels_compressed: args.labels_compressed,
                frame_height: args.frame_height,
                bounds: Some(eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs {
                    x0: args.x0.as_mut_slice(),
                    y0: args.y0.as_mut_slice(),
                    x1: args.x1.as_mut_slice(),
                    y1: args.y1.as_mut_slice(),
                    pixels: args.pixels.as_mut_slice(),
                    touched_roots: args.touched_roots,
                }),
                packed_runs: None,
            },
            relabel_scratch,
            |_report, root_runs, reset_roots| {
                if args.prebuild_extrema {
                    BoundaryExtremaHullRowSpanRunAppendCleaner::new(
                        BoundaryExtremaHullRowSpanRunAppendCleanConfig {
                            build_extrema: true,
                            build_hull_spans: false,
                        },
                    )
                    .append(
                        BoundaryExtremaHullRowSpanRunAppendCleanArgs {
                            spans: root_runs
                                .iter()
                                .map(|span| (span.root, span.y, span.x0, span.x1)),
                            reset_roots,
                            frame_width: usize::MAX,
                            frame_height: args.frame_height,
                            no_span,
                            min_sum: args.min_sum,
                            max_sum: args.max_sum,
                            min_diff: args.min_diff,
                            max_diff: args.max_diff,
                            min_sum_point: args.min_sum_point,
                            max_sum_point: args.max_sum_point,
                            min_diff_point: args.min_diff_point,
                            max_diff_point: args.max_diff_point,
                            points_seen: args.points_seen,
                            run_heads: args.hull_run_heads,
                            run_tails: args.hull_run_tails,
                            span_counts: args.hull_span_counts,
                            run_next: args.hull_run_next,
                            row_spans: args.hull_row_spans,
                        },
                        hull_append_scratch,
                    );
                }
            },
        )?;

        eidos_mask::TraceComponentRunRootChainBuildCleaner::default().build(
            eidos_mask::TraceComponentRunRootChainBuildCleanArgs {
                runs: args.runs.as_slice(),
                label_count: labels,
                no_run: no_span,
                run_heads: args.root_run_heads,
                run_tails: args.root_run_tails,
                run_next: args.root_run_next,
            },
            chain_scratch,
        );

        Ok(ComponentRunRootRelabelChainPrebuildCleanReport {
            labels,
            runs: run_count,
        })
    }
}

pub struct ComponentRunRootRelabelContourCleanArgs<'a> {
    pub runs: &'a mut [ComponentRunRecord],
    pub label_offset: usize,
    pub parent: &'a mut [usize],
    pub compress_parent: bool,
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub bounds: Option<eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs<'a>>,
    pub packed_runs: Option<&'a mut Vec<PackedComponentRun>>,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [crate::PointI],
    pub max_sum_point: &'a mut [crate::PointI],
    pub min_diff_point: &'a mut [crate::PointI],
    pub max_diff_point: &'a mut [crate::PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
    pub root_run_heads: &'a mut [usize],
    pub root_run_tails: &'a mut [usize],
    pub root_run_next: &'a mut [usize],
    pub root_run_index_offset: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootRelabelContourCleanConfig {
    pub build_extrema: bool,
    pub build_hull_spans: bool,
    pub append_root_chains: bool,
    pub reset_root_chains: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootRelabelContourCleanReport {
    pub relabel: eidos_mask::TraceComponentRunRootRelabelCleanReport,
    pub hull_append: Option<BoundaryExtremaHullRowSpanRunAppendCleanReport>,
    pub root_chain_append: Option<eidos_mask::TraceComponentRootRunSpanChainAppendCleanReport>,
}

#[derive(Default)]
pub struct ComponentRunRootRelabelContourCleanScratch {
    pub root_relabel: eidos_mask::TraceComponentRunRootRelabelCleanScratch,
    pub hull_append: BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    pub root_chain_append: eidos_mask::TraceComponentRootRunSpanChainAppendCleanScratch,
}

pub struct ComponentRunRootRelabelContourCleaner {
    config: ComponentRunRootRelabelContourCleanConfig,
}

impl ComponentRunRootRelabelContourCleaner {
    pub fn new(config: ComponentRunRootRelabelContourCleanConfig) -> Self {
        Self { config }
    }

    pub fn apply(
        &self,
        args: ComponentRunRootRelabelContourCleanArgs<'_>,
        scratch: &mut ComponentRunRootRelabelContourCleanScratch,
    ) -> eidos_mask::EidosResult<ComponentRunRootRelabelContourCleanReport> {
        self.apply_with_parts(
            args,
            &mut scratch.root_relabel,
            &mut scratch.hull_append,
            &mut scratch.root_chain_append,
        )
    }

    pub fn apply_with_parts(
        &self,
        args: ComponentRunRootRelabelContourCleanArgs<'_>,
        relabel_scratch: &mut eidos_mask::TraceComponentRunRootRelabelCleanScratch,
        hull_append_scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
        chain_append_scratch: &mut eidos_mask::TraceComponentRootRunSpanChainAppendCleanScratch,
    ) -> eidos_mask::EidosResult<ComponentRunRootRelabelContourCleanReport> {
        let mut hull_append = None;
        let mut root_chain_append = None;
        let relabel = eidos_mask::TraceComponentRunRootRelabelCleanRelabeler::default()
            .apply_with_root_runs(
                eidos_mask::TraceComponentRunRootRelabelCleanArgs {
                    runs: args.runs,
                    label_offset: args.label_offset,
                    parent: args.parent,
                    compress_parent: args.compress_parent,
                    labels_compressed: args.labels_compressed,
                    frame_height: args.frame_height,
                    bounds: args.bounds,
                    packed_runs: args.packed_runs,
                },
                relabel_scratch,
                |_report, root_runs, reset_roots| {
                    if self.config.reset_root_chains {
                        for root in reset_roots.iter().copied() {
                            args.root_run_heads[root] = usize::MAX;
                            args.root_run_tails[root] = usize::MAX;
                        }
                    }
                    if self.config.build_extrema || self.config.build_hull_spans {
                        hull_append = Some(
                            BoundaryExtremaHullRowSpanRunAppendCleaner::new(
                                BoundaryExtremaHullRowSpanRunAppendCleanConfig {
                                    build_extrema: self.config.build_extrema,
                                    build_hull_spans: self.config.build_hull_spans,
                                },
                            )
                            .append(
                                BoundaryExtremaHullRowSpanRunAppendCleanArgs {
                                    spans: root_runs
                                        .iter()
                                        .map(|span| (span.root, span.y, span.x0, span.x1)),
                                    reset_roots,
                                    frame_width: usize::MAX,
                                    frame_height: args.frame_height,
                                    no_span: usize::MAX,
                                    min_sum: args.min_sum,
                                    max_sum: args.max_sum,
                                    min_diff: args.min_diff,
                                    max_diff: args.max_diff,
                                    min_sum_point: args.min_sum_point,
                                    max_sum_point: args.max_sum_point,
                                    min_diff_point: args.min_diff_point,
                                    max_diff_point: args.max_diff_point,
                                    points_seen: args.points_seen,
                                    run_heads: args.hull_run_heads,
                                    run_tails: args.hull_run_tails,
                                    span_counts: args.hull_span_counts,
                                    run_next: args.hull_run_next,
                                    row_spans: args.hull_row_spans,
                                },
                                hull_append_scratch,
                            ),
                        );
                    }
                    if self.config.append_root_chains {
                        root_chain_append = Some(
                            eidos_mask::TraceComponentRootRunSpanChainAppendCleaner::default()
                                .append(
                                    eidos_mask::TraceComponentRootRunSpanChainAppendCleanArgs {
                                        root_runs,
                                        run_index_offset: args.root_run_index_offset,
                                        no_run: usize::MAX,
                                        run_heads: args.root_run_heads,
                                        run_tails: args.root_run_tails,
                                        run_next: args.root_run_next,
                                    },
                                    chain_append_scratch,
                                ),
                        );
                    }
                },
            )?;

        Ok(ComponentRunRootRelabelContourCleanReport {
            relabel,
            hull_append,
            root_chain_append,
        })
    }
}

impl Default for ComponentRunRootRelabelContourCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRootRelabelContourCleanConfig::default())
    }
}

pub struct TwoRangeComponentRunRootRelabelContourCleanArgs<'a> {
    pub runs: &'a mut [ComponentRunRecord],
    pub top_run_len: usize,
    pub top_label_len: usize,
    pub parent: &'a mut [usize],
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub bounds: Option<TwoRangeComponentRunRootRelabelContourBoundsCleanArgs<'a>>,
    pub packed_runs: Option<&'a mut Vec<PackedComponentRun>>,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [crate::PointI],
    pub max_sum_point: &'a mut [crate::PointI],
    pub min_diff_point: &'a mut [crate::PointI],
    pub max_diff_point: &'a mut [crate::PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
    pub root_run_heads: &'a mut [usize],
    pub root_run_tails: &'a mut [usize],
    pub root_run_next: &'a mut [usize],
}

pub struct TwoRangeComponentRunRootRelabelContourBoundsCleanArgs<'a> {
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoRangeComponentRunRootRelabelContourCleanConfig {
    pub split_at_top_run_len: bool,
    pub build_extrema: bool,
    pub build_hull_spans: bool,
    pub append_root_chains: bool,
    pub reset_root_chains: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TwoRangeComponentRunRootRelabelContourCleanReport {
    pub top: ComponentRunRootRelabelContourCleanReport,
    pub bottom: Option<ComponentRunRootRelabelContourCleanReport>,
}

#[derive(Default)]
pub struct TwoRangeComponentRunRootRelabelContourCleanScratch {
    pub root_relabel: eidos_mask::TraceComponentRunRootRelabelCleanScratch,
    pub hull_append: BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    pub root_chain_append: eidos_mask::TraceComponentRootRunSpanChainAppendCleanScratch,
}

pub struct TwoRangeComponentRunRootRelabelContourCleaner {
    config: TwoRangeComponentRunRootRelabelContourCleanConfig,
}

impl TwoRangeComponentRunRootRelabelContourCleaner {
    pub fn new(config: TwoRangeComponentRunRootRelabelContourCleanConfig) -> Self {
        Self { config }
    }

    pub fn apply(
        &self,
        args: TwoRangeComponentRunRootRelabelContourCleanArgs<'_>,
        scratch: &mut TwoRangeComponentRunRootRelabelContourCleanScratch,
    ) -> eidos_mask::EidosResult<TwoRangeComponentRunRootRelabelContourCleanReport> {
        self.apply_with_parts(
            args,
            &mut scratch.root_relabel,
            &mut scratch.hull_append,
            &mut scratch.root_chain_append,
        )
    }

    pub fn apply_with_parts(
        &self,
        mut args: TwoRangeComponentRunRootRelabelContourCleanArgs<'_>,
        relabel_scratch: &mut eidos_mask::TraceComponentRunRootRelabelCleanScratch,
        hull_append_scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
        chain_append_scratch: &mut eidos_mask::TraceComponentRootRunSpanChainAppendCleanScratch,
    ) -> eidos_mask::EidosResult<TwoRangeComponentRunRootRelabelContourCleanReport> {
        let cleaner =
            ComponentRunRootRelabelContourCleaner::new(ComponentRunRootRelabelContourCleanConfig {
                build_extrema: self.config.build_extrema,
                build_hull_spans: self.config.build_hull_spans,
                append_root_chains: self.config.append_root_chains,
                reset_root_chains: self.config.reset_root_chains,
            });
        let mut packed_runs = args.packed_runs;

        if self.config.split_at_top_run_len {
            let top_run_len = args.top_run_len.min(args.runs.len());
            let (top_slice, bottom_slice) = args.runs.split_at_mut(top_run_len);
            let top = cleaner.apply_with_parts(
                ComponentRunRootRelabelContourCleanArgs {
                    runs: top_slice,
                    label_offset: 0,
                    parent: args.parent,
                    compress_parent: false,
                    labels_compressed: args.labels_compressed,
                    frame_height: args.frame_height,
                    bounds: args.bounds.as_mut().map(|bounds| {
                        eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs {
                            x0: bounds.x0,
                            y0: bounds.y0,
                            x1: bounds.x1,
                            y1: bounds.y1,
                            pixels: bounds.pixels,
                            touched_roots: bounds.touched_roots,
                        }
                    }),
                    packed_runs: packed_runs.as_deref_mut(),
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                    hull_run_heads: args.hull_run_heads,
                    hull_run_tails: args.hull_run_tails,
                    hull_span_counts: args.hull_span_counts,
                    hull_run_next: args.hull_run_next,
                    hull_row_spans: args.hull_row_spans,
                    root_run_heads: args.root_run_heads,
                    root_run_tails: args.root_run_tails,
                    root_run_next: args.root_run_next,
                    root_run_index_offset: 0,
                },
                relabel_scratch,
                hull_append_scratch,
                chain_append_scratch,
            )?;
            let bottom = cleaner.apply_with_parts(
                ComponentRunRootRelabelContourCleanArgs {
                    runs: bottom_slice,
                    label_offset: args.top_label_len,
                    parent: args.parent,
                    compress_parent: false,
                    labels_compressed: args.labels_compressed,
                    frame_height: args.frame_height,
                    bounds: args.bounds.as_mut().map(|bounds| {
                        eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs {
                            x0: bounds.x0,
                            y0: bounds.y0,
                            x1: bounds.x1,
                            y1: bounds.y1,
                            pixels: bounds.pixels,
                            touched_roots: bounds.touched_roots,
                        }
                    }),
                    packed_runs: packed_runs.as_deref_mut(),
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                    hull_run_heads: args.hull_run_heads,
                    hull_run_tails: args.hull_run_tails,
                    hull_span_counts: args.hull_span_counts,
                    hull_run_next: args.hull_run_next,
                    hull_row_spans: args.hull_row_spans,
                    root_run_heads: args.root_run_heads,
                    root_run_tails: args.root_run_tails,
                    root_run_next: args.root_run_next,
                    root_run_index_offset: top_run_len,
                },
                relabel_scratch,
                hull_append_scratch,
                chain_append_scratch,
            )?;
            return Ok(TwoRangeComponentRunRootRelabelContourCleanReport {
                top,
                bottom: Some(bottom),
            });
        }

        let top = cleaner.apply_with_parts(
            ComponentRunRootRelabelContourCleanArgs {
                runs: args.runs,
                label_offset: 0,
                parent: args.parent,
                compress_parent: false,
                labels_compressed: args.labels_compressed,
                frame_height: args.frame_height,
                bounds: args.bounds.map(|bounds| {
                    eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs {
                        x0: bounds.x0,
                        y0: bounds.y0,
                        x1: bounds.x1,
                        y1: bounds.y1,
                        pixels: bounds.pixels,
                        touched_roots: bounds.touched_roots,
                    }
                }),
                packed_runs,
                min_sum: args.min_sum,
                max_sum: args.max_sum,
                min_diff: args.min_diff,
                max_diff: args.max_diff,
                min_sum_point: args.min_sum_point,
                max_sum_point: args.max_sum_point,
                min_diff_point: args.min_diff_point,
                max_diff_point: args.max_diff_point,
                points_seen: args.points_seen,
                hull_run_heads: args.hull_run_heads,
                hull_run_tails: args.hull_run_tails,
                hull_span_counts: args.hull_span_counts,
                hull_run_next: args.hull_run_next,
                hull_row_spans: args.hull_row_spans,
                root_run_heads: args.root_run_heads,
                root_run_tails: args.root_run_tails,
                root_run_next: args.root_run_next,
                root_run_index_offset: 0,
            },
            relabel_scratch,
            hull_append_scratch,
            chain_append_scratch,
        )?;
        Ok(TwoRangeComponentRunRootRelabelContourCleanReport { top, bottom: None })
    }
}

impl Default for TwoRangeComponentRunRootRelabelContourCleaner {
    fn default() -> Self {
        Self::new(TwoRangeComponentRunRootRelabelContourCleanConfig::default())
    }
}

pub struct ComponentRunRelabelBoundsHullSpanCleanArgs<'a> {
    pub runs: &'a mut [ComponentRunRecord],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [crate::PointI],
    pub max_sum_point: &'a mut [crate::PointI],
    pub min_diff_point: &'a mut [crate::PointI],
    pub max_diff_point: &'a mut [crate::PointI],
    pub points_seen: &'a mut [usize],
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunRelabelBoundsHullSpanCleanConfig {
    pub build_extrema: bool,
    pub build_hull_spans: bool,
    pub validate_runs: bool,
    pub rewrite_run_labels: bool,
}

impl Default for ComponentRunRelabelBoundsHullSpanCleanConfig {
    fn default() -> Self {
        Self {
            build_extrema: true,
            build_hull_spans: true,
            validate_runs: true,
            rewrite_run_labels: true,
        }
    }
}

#[derive(Default)]
pub struct ComponentRunRelabelBoundsHullSpanCleanScratch {
    pub relabel_bounds_span: eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
    pub hull_span_append: BoundaryExtremaHullRowSpanRunAppendCleanScratch,
}

pub struct ComponentRunRelabelBoundsHullSpanCleaner {
    config: ComponentRunRelabelBoundsHullSpanCleanConfig,
}

pub struct ComponentRunFusedSurvivorBoundsHullSpanCleanArgs<'a> {
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub row_offsets: &'a mut [usize],
    pub parent: &'a [usize],
    pub root_areas: &'a [usize],
    pub min_area: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunFusedSurvivorBoundsHullSpanCleaner;

impl ComponentRunFusedSurvivorBoundsHullSpanCleaner {
    pub fn apply(
        &self,
        args: ComponentRunFusedSurvivorBoundsHullSpanCleanArgs<'_>,
    ) -> eidos_mask::EidosResult<eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport> {
        let original_len = args.runs.len();
        let touched_start = args.touched_roots.len();
        let no_span = usize::MAX;
        let mut write = 0usize;
        let mut emitted_run_count = 0usize;
        let mut skipped_run_count = 0usize;
        let mut pixels_total = 0usize;
        let _ = args.frame_width;

        for row in 0..args.row_offsets.len().saturating_sub(1) {
            let row_start = args.row_offsets[row].min(original_len);
            let row_end = args.row_offsets[row + 1].min(original_len);
            args.row_offsets[row] = write;

            for read in row_start..row_end {
                let mut run = args.runs[read];
                let root = args.parent[run.label as usize];
                let root_area = args.root_areas[root];
                if root_area < args.min_area {
                    continue;
                }

                run.label = root as u16;
                args.runs[write] = run;
                write = write.saturating_add(1);

                let y = run.y as usize;
                let x0 = run.x0 as usize;
                let x1 = run.x1 as usize;
                if args.pixels[root] == 0 {
                    args.touched_roots.push(root);
                    args.x0[root] = x0;
                    args.y0[root] = y;
                    args.x1[root] = x1;
                    args.y1[root] = y.saturating_add(1);
                    args.pixels[root] = root_area;
                    pixels_total = pixels_total.saturating_add(root_area);
                    args.run_heads[root] = no_span;
                    args.run_tails[root] = no_span;
                    args.span_counts[root] = 0;
                } else {
                    args.x0[root] = args.x0[root].min(x0);
                    args.x1[root] = args.x1[root].max(x1);
                }

                if x0 >= x1 || y >= args.frame_height {
                    args.y1[root] = args.y1[root].max(y.saturating_add(1));
                    skipped_run_count = skipped_run_count.saturating_add(1);
                    continue;
                }
                emitted_run_count = emitted_run_count.saturating_add(1);

                let tail = args.run_tails[root];
                if tail != no_span && tail < args.row_spans.len() && args.row_spans[tail].y == y {
                    let span = &mut args.row_spans[tail];
                    span.min_x = span.min_x.min(x0 as i32);
                    span.max_x = span.max_x.max(x1 as i32);
                } else {
                    args.y1[root] = y.saturating_add(1);
                    let span_index = args.row_spans.len();
                    args.row_spans.push(HullRowSpanRecord {
                        y,
                        min_x: x0 as i32,
                        max_x: x1 as i32,
                    });
                    if span_index < args.run_next.len() {
                        args.run_next[span_index] = no_span;
                    } else {
                        args.run_next.push(no_span);
                    }
                    if args.run_heads[root] == no_span {
                        args.run_heads[root] = span_index;
                    } else {
                        let previous_tail = args.run_tails[root];
                        if previous_tail < args.run_next.len() {
                            args.run_next[previous_tail] = span_index;
                        }
                    }
                    args.run_tails[root] = span_index;
                    args.span_counts[root] = args.span_counts[root].saturating_add(1);
                }
            }
        }

        if let Some(last) = args.row_offsets.last_mut() {
            *last = write;
        }
        args.runs.truncate(write);
        let touched_end = args.touched_roots.len();
        Ok(eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport {
            run_count: write,
            touched_start,
            touched_end,
            touched_root_count: touched_end.saturating_sub(touched_start),
            emitted_run_count,
            skipped_run_count,
            pixels: pixels_total,
            root_run_count: emitted_run_count,
        })
    }
}

impl ComponentRunRelabelBoundsHullSpanCleaner {
    pub fn new(config: ComponentRunRelabelBoundsHullSpanCleanConfig) -> Self {
        Self { config }
    }

    pub fn apply(
        &self,
        args: ComponentRunRelabelBoundsHullSpanCleanArgs<'_>,
        scratch: &mut ComponentRunRelabelBoundsHullSpanCleanScratch,
    ) -> eidos_mask::EidosResult<eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport> {
        self.apply_with_parts(
            args,
            &mut scratch.relabel_bounds_span,
            &mut scratch.hull_span_append,
        )
    }

    pub fn apply_with_parts(
        &self,
        args: ComponentRunRelabelBoundsHullSpanCleanArgs<'_>,
        relabel_scratch: &mut eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
        hull_append_scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    ) -> eidos_mask::EidosResult<eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport> {
        if !self.config.validate_runs
            && args.labels_compressed
            && !self.config.build_extrema
            && self.config.build_hull_spans
        {
            let touched_start = args.touched_roots.len();
            let mut pixels_total = 0usize;
            let mut emitted_run_count = 0usize;
            let mut skipped_run_count = 0usize;
            let no_span = usize::MAX;
            #[cfg(debug_assertions)]
            let mut previous_y = None;

            for run in args.runs.iter_mut() {
                let root = args.parent[(run.label as usize).saturating_add(args.label_offset)];
                if self.config.rewrite_run_labels {
                    run.label = root as u16;
                }
                let y = run.y as usize;
                #[cfg(debug_assertions)]
                {
                    debug_assert!(previous_y.is_none_or(|previous| previous <= y));
                    previous_y = Some(y);
                }
                let x0 = run.x0 as usize;
                let x1 = run.x1 as usize;
                let run_pixels = x1.saturating_sub(x0);
                pixels_total = pixels_total.saturating_add(run_pixels);

                if args.pixels[root] == 0 {
                    args.touched_roots.push(root);
                    args.x0[root] = x0;
                    args.y0[root] = y;
                    args.x1[root] = x1;
                    args.y1[root] = y.saturating_add(1);
                    args.pixels[root] = run_pixels;
                    args.run_heads[root] = no_span;
                    args.run_tails[root] = no_span;
                    args.span_counts[root] = 0;
                } else {
                    args.x0[root] = args.x0[root].min(x0);
                    args.x1[root] = args.x1[root].max(x1);
                    args.pixels[root] = args.pixels[root].saturating_add(run_pixels);
                }

                if x0 >= x1 || y >= args.frame_height {
                    args.y1[root] = args.y1[root].max(y.saturating_add(1));
                    skipped_run_count = skipped_run_count.saturating_add(1);
                    continue;
                }
                emitted_run_count = emitted_run_count.saturating_add(1);

                let tail = args.run_tails[root];
                if tail != no_span && tail < args.row_spans.len() && args.row_spans[tail].y == y {
                    let span = &mut args.row_spans[tail];
                    span.min_x = span.min_x.min(x0 as i32);
                    span.max_x = span.max_x.max(x1 as i32);
                } else {
                    args.y1[root] = y.saturating_add(1);
                    let span_index = args.row_spans.len();
                    args.row_spans.push(HullRowSpanRecord {
                        y,
                        min_x: x0 as i32,
                        max_x: x1 as i32,
                    });
                    if span_index < args.run_next.len() {
                        args.run_next[span_index] = no_span;
                    } else {
                        args.run_next.push(no_span);
                    }
                    if args.run_heads[root] == no_span {
                        args.run_heads[root] = span_index;
                    } else {
                        let previous_tail = args.run_tails[root];
                        if previous_tail < args.run_next.len() {
                            args.run_next[previous_tail] = span_index;
                        }
                    }
                    args.run_tails[root] = span_index;
                    args.span_counts[root] = args.span_counts[root].saturating_add(1);
                }
            }

            let touched_end = args.touched_roots.len();
            let run_count = args.runs.len();
            let _ = relabel_scratch;
            let _ = hull_append_scratch;
            return Ok(eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport {
                run_count,
                touched_start,
                touched_end,
                touched_root_count: touched_end.saturating_sub(touched_start),
                emitted_run_count,
                skipped_run_count,
                pixels: pixels_total,
                root_run_count: emitted_run_count,
            });
        }

        if !self.config.validate_runs && args.labels_compressed {
            let touched_start = args.touched_roots.len();
            let mut pixels_total = 0usize;
            let mut emitted_run_count = 0usize;
            let mut skipped_run_count = 0usize;
            let no_span = usize::MAX;

            for run in args.runs.iter_mut() {
                let root = args.parent[(run.label as usize).saturating_add(args.label_offset)];
                if self.config.rewrite_run_labels {
                    run.label = root as u16;
                }
                let y = run.y as usize;
                let x0 = run.x0 as usize;
                let x1 = run.x1 as usize;
                let run_pixels = x1.saturating_sub(x0);
                pixels_total = pixels_total.saturating_add(run_pixels);

                if args.pixels[root] == 0 {
                    args.touched_roots.push(root);
                    args.x0[root] = x0;
                    args.y0[root] = y;
                    args.x1[root] = x1;
                    args.y1[root] = y.saturating_add(1);
                    args.pixels[root] = run_pixels;

                    if self.config.build_extrema {
                        args.min_sum[root] = i32::MAX;
                        args.max_sum[root] = i32::MIN;
                        args.min_diff[root] = i32::MAX;
                        args.max_diff[root] = i32::MIN;
                        args.min_sum_point[root] = crate::PointI { x: 0, y: 0 };
                        args.max_sum_point[root] = crate::PointI { x: 0, y: 0 };
                        args.min_diff_point[root] = crate::PointI { x: 0, y: 0 };
                        args.max_diff_point[root] = crate::PointI { x: 0, y: 0 };
                        args.points_seen[root] = 0;
                    }
                    if self.config.build_hull_spans {
                        args.run_heads[root] = no_span;
                        args.run_tails[root] = no_span;
                        args.span_counts[root] = 0;
                    }
                } else {
                    args.x0[root] = args.x0[root].min(x0);
                    args.y0[root] = args.y0[root].min(y);
                    args.x1[root] = args.x1[root].max(x1);
                    args.y1[root] = args.y1[root].max(y.saturating_add(1));
                    args.pixels[root] = args.pixels[root].saturating_add(run_pixels);
                }

                if x0 >= x1 || y >= args.frame_height {
                    skipped_run_count = skipped_run_count.saturating_add(1);
                    continue;
                }
                emitted_run_count = emitted_run_count.saturating_add(1);

                if self.config.build_extrema {
                    crate::update_boundary_extrema_run_slots(
                        y,
                        x0,
                        x1,
                        args.frame_height,
                        &mut args.min_sum[root],
                        &mut args.max_sum[root],
                        &mut args.min_diff[root],
                        &mut args.max_diff[root],
                        &mut args.min_sum_point[root],
                        &mut args.max_sum_point[root],
                        &mut args.min_diff_point[root],
                        &mut args.max_diff_point[root],
                        &mut args.points_seen[root],
                    );
                }

                if self.config.build_hull_spans {
                    let min_x = x0 as i32;
                    let max_x = x1 as i32;
                    let tail = args.run_tails[root];
                    if tail != no_span && tail < args.row_spans.len() && args.row_spans[tail].y == y
                    {
                        let span = &mut args.row_spans[tail];
                        span.min_x = span.min_x.min(min_x);
                        span.max_x = span.max_x.max(max_x);
                    } else {
                        let span_index = args.row_spans.len();
                        args.row_spans.push(HullRowSpanRecord {
                            y,
                            min_x: min_x.min(max_x),
                            max_x: max_x.max(min_x),
                        });
                        if span_index < args.run_next.len() {
                            args.run_next[span_index] = no_span;
                        } else {
                            args.run_next.push(no_span);
                        }
                        if args.run_heads[root] == no_span {
                            args.run_heads[root] = span_index;
                        } else {
                            let previous_tail = args.run_tails[root];
                            if previous_tail < args.run_next.len() {
                                args.run_next[previous_tail] = span_index;
                            }
                        }
                        args.run_tails[root] = span_index;
                        args.span_counts[root] = args.span_counts[root].saturating_add(1);
                    }
                }
            }

            let touched_end = args.touched_roots.len();
            let run_count = args.runs.len();
            let _ = relabel_scratch;
            let _ = hull_append_scratch;
            return Ok(eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport {
                run_count,
                touched_start,
                touched_end,
                touched_root_count: touched_end.saturating_sub(touched_start),
                emitted_run_count,
                skipped_run_count,
                pixels: pixels_total,
                root_run_count: emitted_run_count,
            });
        }

        eidos_mask::TraceComponentRunRelabelBoundsSpanCleanCollector::new(
            eidos_mask::TraceComponentRunRelabelBoundsSpanCleanConfig {
                validate_runs: self.config.validate_runs,
            },
        )
        .collect_with_root_runs(
            eidos_mask::TraceComponentRunRelabelBoundsSpanCleanArgs {
                runs: args.runs,
                label_offset: args.label_offset,
                parent: args.parent,
                labels_compressed: args.labels_compressed,
                frame_height: args.frame_height,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                touched_roots: args.touched_roots,
            },
            relabel_scratch,
            |_report, root_runs, reset_roots| {
                BoundaryExtremaHullRowSpanRunAppendCleaner::new(
                    BoundaryExtremaHullRowSpanRunAppendCleanConfig {
                        build_extrema: self.config.build_extrema,
                        build_hull_spans: self.config.build_hull_spans,
                    },
                )
                .append(
                    BoundaryExtremaHullRowSpanRunAppendCleanArgs {
                        spans: root_runs
                            .iter()
                            .map(|span| (span.root, span.y, span.x0, span.x1)),
                        reset_roots,
                        frame_width: usize::MAX,
                        frame_height: args.frame_height,
                        no_span: usize::MAX,
                        min_sum: args.min_sum,
                        max_sum: args.max_sum,
                        min_diff: args.min_diff,
                        max_diff: args.max_diff,
                        min_sum_point: args.min_sum_point,
                        max_sum_point: args.max_sum_point,
                        min_diff_point: args.min_diff_point,
                        max_diff_point: args.max_diff_point,
                        points_seen: args.points_seen,
                        run_heads: args.run_heads,
                        run_tails: args.run_tails,
                        span_counts: args.span_counts,
                        run_next: args.run_next,
                        row_spans: args.row_spans,
                    },
                    hull_append_scratch,
                );
            },
        )
    }
}

impl Default for ComponentRunRelabelBoundsHullSpanCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRelabelBoundsHullSpanCleanConfig::default())
    }
}

pub struct ComponentRunRelabelBoundsHullChainCleanArgs<'a> {
    pub runs: &'a mut [ComponentRunRecord],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Default)]
pub struct ComponentRunRelabelBoundsHullChainCleanScratch {
    pub relabel_bounds_span: eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
    pub hull_chain_append: HullRowSpanChainAppendManyCleanScratch,
}

#[derive(Default)]
pub struct ComponentRunRelabelBoundsHullChainCleaner;

impl ComponentRunRelabelBoundsHullChainCleaner {
    pub fn apply(
        &self,
        args: ComponentRunRelabelBoundsHullChainCleanArgs<'_>,
        scratch: &mut ComponentRunRelabelBoundsHullChainCleanScratch,
    ) -> eidos_mask::EidosResult<eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport> {
        self.apply_with_parts(
            args,
            &mut scratch.relabel_bounds_span,
            &mut scratch.hull_chain_append,
        )
    }

    pub fn apply_with_parts(
        &self,
        args: ComponentRunRelabelBoundsHullChainCleanArgs<'_>,
        relabel_scratch: &mut eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
        hull_append_scratch: &mut HullRowSpanChainAppendManyCleanScratch,
    ) -> eidos_mask::EidosResult<eidos_mask::TraceComponentRunRelabelBoundsSpanCleanReport> {
        eidos_mask::TraceComponentRunRelabelBoundsSpanCleanCollector::default()
            .collect_with_root_runs(
                eidos_mask::TraceComponentRunRelabelBoundsSpanCleanArgs {
                    runs: args.runs,
                    label_offset: args.label_offset,
                    parent: args.parent,
                    labels_compressed: args.labels_compressed,
                    frame_height: args.frame_height,
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                    touched_roots: args.touched_roots,
                },
                relabel_scratch,
                |_report, root_runs, reset_roots| {
                    HullRowSpanChainAppendManyCleaner::default().append(
                        HullRowSpanChainAppendManyCleanArgs {
                            spans: root_runs
                                .iter()
                                .map(|span| (span.root, span.y, span.x0, span.x1)),
                            reset_roots,
                            no_span: usize::MAX,
                            frame_height: args.frame_height,
                            run_heads: args.run_heads,
                            run_tails: args.run_tails,
                            span_counts: args.span_counts,
                            run_next: args.run_next,
                            row_spans: args.row_spans,
                        },
                        hull_append_scratch,
                    );
                },
            )
    }
}

pub struct ComponentBoundsHullChainMergeCleanArgs<'a> {
    pub src_touched_roots: &'a [usize],
    pub src_x0: &'a [usize],
    pub src_y0: &'a [usize],
    pub src_x1: &'a [usize],
    pub src_y1: &'a [usize],
    pub src_pixels: &'a [usize],
    pub src_hull_run_heads: &'a [usize],
    pub src_hull_run_tails: &'a [usize],
    pub src_hull_span_counts: &'a [usize],
    pub src_hull_run_next: &'a [usize],
    pub src_hull_row_spans: &'a [HullRowSpanRecord],
    pub dst_x0: &'a mut [usize],
    pub dst_y0: &'a mut [usize],
    pub dst_x1: &'a mut [usize],
    pub dst_y1: &'a mut [usize],
    pub dst_pixels: &'a mut [usize],
    pub dst_touched_roots: &'a mut Vec<usize>,
    pub dst_hull_run_heads: &'a mut [usize],
    pub dst_hull_run_tails: &'a mut [usize],
    pub dst_hull_span_counts: &'a mut [usize],
    pub dst_hull_run_next: &'a mut Vec<usize>,
    pub dst_hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Default)]
pub struct ComponentBoundsHullChainMergeCleanScratch {
    pub bounds_merge: ComponentBoundsFilteredMergeCleanScratch,
    pub hull_merge: HullRowSpanChainResetMergeCleanScratch,
}

#[derive(Default)]
pub struct ComponentBoundsHullChainMergeCleaner;

impl ComponentBoundsHullChainMergeCleaner {
    pub fn merge(
        &self,
        args: ComponentBoundsHullChainMergeCleanArgs<'_>,
        scratch: &mut ComponentBoundsHullChainMergeCleanScratch,
    ) -> eidos_mask::EidosResult<eidos_mask::ComponentBoundsFilteredMergeCleanReport> {
        self.merge_with_parts(args, &mut scratch.bounds_merge, &mut scratch.hull_merge)
    }

    pub fn merge_with_parts(
        &self,
        args: ComponentBoundsHullChainMergeCleanArgs<'_>,
        bounds_merge_scratch: &mut ComponentBoundsFilteredMergeCleanScratch,
        hull_merge_scratch: &mut HullRowSpanChainResetMergeCleanScratch,
    ) -> eidos_mask::EidosResult<eidos_mask::ComponentBoundsFilteredMergeCleanReport> {
        let merge_report = eidos_mask::ComponentBoundsFilteredMergeCleaner::default().apply(
            eidos_mask::ComponentBoundsFilteredMergeCleanArgs {
                src_touched_roots: args.src_touched_roots,
                src_root_limit: args.src_hull_run_heads.len(),
                src_x0: args.src_x0,
                src_y0: args.src_y0,
                src_x1: args.src_x1,
                src_y1: args.src_y1,
                src_pixels: args.src_pixels,
                dst_x0: args.dst_x0,
                dst_y0: args.dst_y0,
                dst_x1: args.dst_x1,
                dst_y1: args.dst_y1,
                dst_pixels: args.dst_pixels,
                dst_touched_roots: args.dst_touched_roots,
            },
            bounds_merge_scratch,
        )?;
        HullRowSpanChainResetMergeCleaner::default().merge(
            HullRowSpanChainResetMergeCleanArgs {
                reset_roots: &args.dst_touched_roots
                    [merge_report.touched_start..merge_report.touched_end],
                merge_roots: &bounds_merge_scratch.merge_roots,
                no_span: usize::MAX,
                src_run_heads: args.src_hull_run_heads,
                src_run_tails: args.src_hull_run_tails,
                src_span_counts: args.src_hull_span_counts,
                src_run_next: args.src_hull_run_next,
                src_row_spans: args.src_hull_row_spans,
                dst_run_heads: args.dst_hull_run_heads,
                dst_run_tails: args.dst_hull_run_tails,
                dst_span_counts: args.dst_hull_span_counts,
                dst_run_next: args.dst_hull_run_next,
                dst_row_spans: args.dst_hull_row_spans,
            },
            hull_merge_scratch,
        );
        Ok(merge_report)
    }
}

pub struct TwoRangeRelabelBoundsHullChainCleanArgs<'a> {
    pub runs: &'a mut [ComponentRunRecord],
    pub top_run_len: usize,
    pub parent: &'a [usize],
    pub labels: usize,
    pub frame_height: usize,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_touched_roots: &'a mut Vec<usize>,
    pub top_min_sum: &'a mut Vec<i32>,
    pub top_max_sum: &'a mut Vec<i32>,
    pub top_min_diff: &'a mut Vec<i32>,
    pub top_max_diff: &'a mut Vec<i32>,
    pub top_min_sum_point: &'a mut Vec<crate::PointI>,
    pub top_max_sum_point: &'a mut Vec<crate::PointI>,
    pub top_min_diff_point: &'a mut Vec<crate::PointI>,
    pub top_max_diff_point: &'a mut Vec<crate::PointI>,
    pub top_points_seen: &'a mut Vec<usize>,
    pub top_hull_run_heads: &'a mut Vec<usize>,
    pub top_hull_run_tails: &'a mut Vec<usize>,
    pub top_hull_span_counts: &'a mut Vec<usize>,
    pub top_hull_run_next: &'a mut Vec<usize>,
    pub top_hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_touched_roots: &'a mut Vec<usize>,
}

pub struct TwoRangeRelabelBoundsHullChainBottomDrainCleanArgs<'a> {
    pub runs: &'a mut [ComponentRunRecord],
    pub top_run_len: usize,
    pub parent: &'a [usize],
    pub labels: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub skip_bottom_bounds_prefill: bool,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_touched_roots: &'a mut Vec<usize>,
    pub top_min_sum: &'a mut Vec<i32>,
    pub top_max_sum: &'a mut Vec<i32>,
    pub top_min_diff: &'a mut Vec<i32>,
    pub top_max_diff: &'a mut Vec<i32>,
    pub top_min_sum_point: &'a mut Vec<crate::PointI>,
    pub top_max_sum_point: &'a mut Vec<crate::PointI>,
    pub top_min_diff_point: &'a mut Vec<crate::PointI>,
    pub top_max_diff_point: &'a mut Vec<crate::PointI>,
    pub top_points_seen: &'a mut Vec<usize>,
    pub top_hull_run_heads: &'a mut Vec<usize>,
    pub top_hull_run_tails: &'a mut Vec<usize>,
    pub top_hull_span_counts: &'a mut Vec<usize>,
    pub top_hull_run_next: &'a mut Vec<usize>,
    pub top_hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
    pub top_root_run_heads: &'a mut Vec<usize>,
    pub top_root_run_tails: &'a mut Vec<usize>,
    pub top_root_run_next: &'a mut Vec<usize>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoRangeRelabelBoundsHullChainCleanConfig;

pub type TwoRangeRelabelBoundsHullChainBottomDrainCleanConfig =
    TwoRangeRelabelBoundsHullChainCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoRangeRelabelBoundsHullChainCleanReport {
    pub top_run_count: usize,
    pub bottom_run_count: usize,
    pub touched_root_count: usize,
    pub hull_span_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoRangeRelabelBoundsHullChainBottomDrainCleanReport {
    pub relabel: TwoRangeRelabelBoundsHullChainCleanReport,
    pub bottom_touched_root_count: usize,
    pub bottom_workspace_prepared: bool,
}

#[derive(Default)]
pub struct TwoRangeRelabelBoundsHullChainCleanScratch {
    bottom_hull_run_heads: Vec<usize>,
    bottom_hull_run_tails: Vec<usize>,
    bottom_hull_span_counts: Vec<usize>,
    bottom_hull_run_next: Vec<usize>,
    bottom_hull_row_spans: Vec<HullRowSpanRecord>,
    bottom_relabel: eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
    bottom_hull_append: HullRowSpanChainAppendManyCleanScratch,
    merge: ComponentBoundsHullChainMergeCleanScratch,
}

#[derive(Default)]
pub struct TwoRangeRelabelBoundsHullChainBottomDrainCleanScratch {
    drain: eidos_mask::ComponentTouchedRootListDrainScratch,
    bottom_workspace_prepare: ComponentRunRelabelWorkspacePrepareCleanScratch,
    relabel: TwoRangeRelabelBoundsHullChainCleanScratch,
    top_relabel: eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
    top_hull_append: BoundaryExtremaHullRowSpanRunAppendCleanScratch,
}

#[derive(Clone, Debug, Default)]
pub struct TwoRangeRelabelBoundsHullChainCleaner {
    config: TwoRangeRelabelBoundsHullChainCleanConfig,
}

#[derive(Clone, Debug, Default)]
pub struct TwoRangeRelabelBoundsHullChainBottomDrainCleaner {
    config: TwoRangeRelabelBoundsHullChainBottomDrainCleanConfig,
}

impl TwoRangeRelabelBoundsHullChainCleaner {
    pub fn new(config: TwoRangeRelabelBoundsHullChainCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TwoRangeRelabelBoundsHullChainCleanConfig {
        self.config
    }

    pub fn relabel(
        &self,
        args: TwoRangeRelabelBoundsHullChainCleanArgs<'_>,
        scratch: &mut TwoRangeRelabelBoundsHullChainCleanScratch,
        top_relabel_scratch: &mut eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
        top_hull_append_scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    ) -> eidos_mask::EidosResult<TwoRangeRelabelBoundsHullChainCleanReport> {
        scratch
            .bottom_hull_run_heads
            .resize(args.labels, usize::MAX);
        scratch.bottom_hull_run_heads[..args.labels].fill(usize::MAX);
        scratch
            .bottom_hull_run_tails
            .resize(args.labels, usize::MAX);
        scratch.bottom_hull_run_tails[..args.labels].fill(usize::MAX);
        scratch.bottom_hull_span_counts.resize(args.labels, 0);
        scratch.bottom_hull_span_counts[..args.labels].fill(0);
        scratch.bottom_hull_run_next.clear();
        scratch.bottom_hull_row_spans.clear();

        let top_run_len = args.top_run_len.min(args.runs.len());
        let bottom_run_len = args.runs.len().saturating_sub(top_run_len);
        if scratch.bottom_hull_run_next.capacity() < bottom_run_len {
            scratch.bottom_hull_run_next.reserve(bottom_run_len);
        }
        if scratch.bottom_hull_row_spans.capacity() < bottom_run_len {
            scratch.bottom_hull_row_spans.reserve(bottom_run_len);
        }

        let (top_slice, bottom_slice) = args.runs.split_at_mut(top_run_len);
        ComponentRunRelabelBoundsHullSpanCleaner::new(
            ComponentRunRelabelBoundsHullSpanCleanConfig {
                build_extrema: false,
                build_hull_spans: true,
                validate_runs: true,
                rewrite_run_labels: true,
            },
        )
        .apply_with_parts(
            ComponentRunRelabelBoundsHullSpanCleanArgs {
                runs: top_slice,
                label_offset: 0,
                parent: args.parent,
                labels_compressed: true,
                frame_height: args.frame_height,
                x0: args.top_x0,
                y0: args.top_y0,
                x1: args.top_x1,
                y1: args.top_y1,
                pixels: args.top_pixels,
                touched_roots: args.top_touched_roots,
                min_sum: args.top_min_sum,
                max_sum: args.top_max_sum,
                min_diff: args.top_min_diff,
                max_diff: args.top_max_diff,
                min_sum_point: args.top_min_sum_point,
                max_sum_point: args.top_max_sum_point,
                min_diff_point: args.top_min_diff_point,
                max_diff_point: args.top_max_diff_point,
                points_seen: args.top_points_seen,
                run_heads: args.top_hull_run_heads,
                run_tails: args.top_hull_run_tails,
                span_counts: args.top_hull_span_counts,
                run_next: args.top_hull_run_next,
                row_spans: args.top_hull_row_spans,
            },
            top_relabel_scratch,
            top_hull_append_scratch,
        )?;

        ComponentRunRelabelBoundsHullChainCleaner.apply_with_parts(
            ComponentRunRelabelBoundsHullChainCleanArgs {
                runs: bottom_slice,
                label_offset: 0,
                parent: args.parent,
                labels_compressed: true,
                frame_height: args.frame_height,
                x0: args.bottom_x0,
                y0: args.bottom_y0,
                x1: args.bottom_x1,
                y1: args.bottom_y1,
                pixels: args.bottom_pixels,
                touched_roots: args.bottom_touched_roots,
                run_heads: &mut scratch.bottom_hull_run_heads,
                run_tails: &mut scratch.bottom_hull_run_tails,
                span_counts: &mut scratch.bottom_hull_span_counts,
                run_next: &mut scratch.bottom_hull_run_next,
                row_spans: &mut scratch.bottom_hull_row_spans,
            },
            &mut scratch.bottom_relabel,
            &mut scratch.bottom_hull_append,
        )?;

        ComponentBoundsHullChainMergeCleaner.merge(
            ComponentBoundsHullChainMergeCleanArgs {
                src_touched_roots: args.bottom_touched_roots.as_slice(),
                src_x0: args.bottom_x0,
                src_y0: args.bottom_y0,
                src_x1: args.bottom_x1,
                src_y1: args.bottom_y1,
                src_pixels: args.bottom_pixels,
                src_hull_run_heads: &scratch.bottom_hull_run_heads,
                src_hull_run_tails: &scratch.bottom_hull_run_tails,
                src_hull_span_counts: &scratch.bottom_hull_span_counts,
                src_hull_run_next: &scratch.bottom_hull_run_next,
                src_hull_row_spans: &scratch.bottom_hull_row_spans,
                dst_x0: args.top_x0,
                dst_y0: args.top_y0,
                dst_x1: args.top_x1,
                dst_y1: args.top_y1,
                dst_pixels: args.top_pixels,
                dst_touched_roots: args.top_touched_roots,
                dst_hull_run_heads: args.top_hull_run_heads,
                dst_hull_run_tails: args.top_hull_run_tails,
                dst_hull_span_counts: args.top_hull_span_counts,
                dst_hull_run_next: args.top_hull_run_next,
                dst_hull_row_spans: args.top_hull_row_spans,
            },
            &mut scratch.merge,
        )?;

        Ok(TwoRangeRelabelBoundsHullChainCleanReport {
            top_run_count: top_run_len,
            bottom_run_count: bottom_run_len,
            touched_root_count: args.top_touched_roots.len(),
            hull_span_count: args.top_hull_row_spans.len(),
        })
    }
}

impl TwoRangeRelabelBoundsHullChainBottomDrainCleaner {
    pub fn new(config: TwoRangeRelabelBoundsHullChainBottomDrainCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TwoRangeRelabelBoundsHullChainBottomDrainCleanConfig {
        self.config
    }

    pub fn relabel(
        &self,
        args: TwoRangeRelabelBoundsHullChainBottomDrainCleanArgs<'_>,
        scratch: &mut TwoRangeRelabelBoundsHullChainBottomDrainCleanScratch,
    ) -> eidos_mask::EidosResult<TwoRangeRelabelBoundsHullChainBottomDrainCleanReport> {
        let mut bottom_touched_roots = eidos_mask::ComponentTouchedRootListDrainer::default()
            .drain(
                eidos_mask::ComponentTouchedRootListDrainArgs {
                    touched_roots: args.bottom_touched_roots,
                },
                &mut scratch.drain,
            )
            .touched_roots;
        let bottom_bounds_mode = if args.skip_bottom_bounds_prefill {
            eidos_mask::ComponentBoundsPrepareMode::Zeroed
        } else {
            eidos_mask::ComponentBoundsPrepareMode::Full {
                width: args.frame_width,
                height: args.frame_height,
            }
        };
        let workspace = ComponentRunRelabelWorkspacePrepareCleaner::new(
            ComponentRunRelabelWorkspacePrepareCleanConfig {
                prepare_geom: false,
                prepare_extrema: false,
                prepare_chains: false,
            },
        )
        .prepare(
            ComponentRunRelabelWorkspacePrepareCleanArgs {
                labels: args.labels,
                run_capacity: args.runs.len(),
                bounds_mode: Some(bottom_bounds_mode),
                x0: args.bottom_x0,
                y0: args.bottom_y0,
                x1: args.bottom_x1,
                y1: args.bottom_y1,
                pixels: args.bottom_pixels,
                touched_roots: &mut bottom_touched_roots,
                min_sum: args.top_min_sum,
                max_sum: args.top_max_sum,
                min_diff: args.top_min_diff,
                max_diff: args.top_max_diff,
                min_sum_point: args.top_min_sum_point,
                max_sum_point: args.top_max_sum_point,
                min_diff_point: args.top_min_diff_point,
                max_diff_point: args.top_max_diff_point,
                points_seen: args.top_points_seen,
                hull_run_heads: args.top_hull_run_heads,
                hull_run_tails: args.top_hull_run_tails,
                hull_span_counts: args.top_hull_span_counts,
                hull_run_next: args.top_hull_run_next,
                hull_row_spans: args.top_hull_row_spans,
                root_run_heads: args.top_root_run_heads,
                root_run_tails: args.top_root_run_tails,
                root_run_next: args.top_root_run_next,
            },
            &mut scratch.bottom_workspace_prepare,
        );

        let relabel = TwoRangeRelabelBoundsHullChainCleaner::new(self.config).relabel(
            TwoRangeRelabelBoundsHullChainCleanArgs {
                runs: args.runs,
                top_run_len: args.top_run_len,
                parent: args.parent,
                labels: args.labels,
                frame_height: args.frame_height,
                top_x0: args.top_x0,
                top_y0: args.top_y0,
                top_x1: args.top_x1,
                top_y1: args.top_y1,
                top_pixels: args.top_pixels,
                top_touched_roots: args.top_touched_roots,
                top_min_sum: args.top_min_sum,
                top_max_sum: args.top_max_sum,
                top_min_diff: args.top_min_diff,
                top_max_diff: args.top_max_diff,
                top_min_sum_point: args.top_min_sum_point,
                top_max_sum_point: args.top_max_sum_point,
                top_min_diff_point: args.top_min_diff_point,
                top_max_diff_point: args.top_max_diff_point,
                top_points_seen: args.top_points_seen,
                top_hull_run_heads: args.top_hull_run_heads,
                top_hull_run_tails: args.top_hull_run_tails,
                top_hull_span_counts: args.top_hull_span_counts,
                top_hull_run_next: args.top_hull_run_next,
                top_hull_row_spans: args.top_hull_row_spans,
                bottom_x0: args.bottom_x0,
                bottom_y0: args.bottom_y0,
                bottom_x1: args.bottom_x1,
                bottom_y1: args.bottom_y1,
                bottom_pixels: args.bottom_pixels,
                bottom_touched_roots: &mut bottom_touched_roots,
            },
            &mut scratch.relabel,
            &mut scratch.top_relabel,
            &mut scratch.top_hull_append,
        )?;
        let bottom_touched_root_count = bottom_touched_roots.len();
        *args.bottom_touched_roots = bottom_touched_roots;
        Ok(TwoRangeRelabelBoundsHullChainBottomDrainCleanReport {
            relabel,
            bottom_touched_root_count,
            bottom_workspace_prepared: workspace.bounds_prepared,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct SurvivorGeometryOutput {
        runs: Vec<ComponentRunRecord>,
        row_offsets: Vec<usize>,
        x0: Vec<usize>,
        y0: Vec<usize>,
        x1: Vec<usize>,
        y1: Vec<usize>,
        pixels: Vec<usize>,
        touched_roots: Vec<usize>,
        run_heads: Vec<usize>,
        run_tails: Vec<usize>,
        span_counts: Vec<usize>,
        run_next: Vec<usize>,
        row_spans: Vec<HullRowSpanRecord>,
    }

    fn survivor_geometry_fixture() -> (Vec<ComponentRunRecord>, Vec<usize>, Vec<usize>, Vec<usize>)
    {
        (
            vec![
                ComponentRunRecord {
                    y: 1,
                    x0: 1,
                    x1: 3,
                    label: 2,
                },
                ComponentRunRecord {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 4,
                },
                ComponentRunRecord {
                    y: 1,
                    x0: 8,
                    x1: 10,
                    label: 1,
                },
                ComponentRunRecord {
                    y: 3,
                    x0: 0,
                    x1: 2,
                    label: 3,
                },
                ComponentRunRecord {
                    y: 3,
                    x0: 3,
                    x1: 5,
                    label: 5,
                },
                ComponentRunRecord {
                    y: 3,
                    x0: 6,
                    x1: 9,
                    label: 2,
                },
                ComponentRunRecord {
                    y: 4,
                    x0: 1,
                    x1: 5,
                    label: 0,
                },
                ComponentRunRecord {
                    y: 4,
                    x0: 6,
                    x1: 8,
                    label: 4,
                },
                ComponentRunRecord {
                    y: 4,
                    x0: 9,
                    x1: 12,
                    label: 3,
                },
            ],
            vec![0, 0, 3, 3, 6, 9, 9],
            vec![0, 0, 0, 3, 3, 5],
            vec![11, 0, 0, 10, 0, 2],
        )
    }

    fn empty_survivor_geometry_output(
        runs: Vec<ComponentRunRecord>,
        row_offsets: Vec<usize>,
    ) -> SurvivorGeometryOutput {
        let labels = 6;
        SurvivorGeometryOutput {
            runs,
            row_offsets,
            x0: vec![16; labels],
            y0: vec![6; labels],
            x1: vec![0; labels],
            y1: vec![0; labels],
            pixels: vec![0; labels],
            touched_roots: Vec::new(),
            run_heads: vec![usize::MAX; labels],
            run_tails: vec![usize::MAX; labels],
            span_counts: vec![0; labels],
            run_next: Vec::new(),
            row_spans: Vec::new(),
        }
    }

    #[test]
    fn fused_survivor_geometry_matches_compaction_then_relabel_bounds_spans() {
        let (runs, row_offsets, parent, root_areas) = survivor_geometry_fixture();
        let mut old = empty_survivor_geometry_output(runs.clone(), row_offsets.clone());
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::compact_runs_by_root_area_rows(
            &mut old.runs,
            &mut old.row_offsets,
            &parent,
            &root_areas,
            3,
        );
        let mut relabel_scratch =
            eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch::default();
        let mut hull_scratch = BoundaryExtremaHullRowSpanRunAppendCleanScratch::default();
        let mut unused_i32 = vec![0; parent.len()];
        let mut unused_points = vec![crate::PointI { x: 0, y: 0 }; parent.len()];
        let mut unused_seen = vec![0; parent.len()];
        ComponentRunRelabelBoundsHullSpanCleaner::new(
            ComponentRunRelabelBoundsHullSpanCleanConfig {
                build_extrema: false,
                build_hull_spans: true,
                validate_runs: false,
                rewrite_run_labels: true,
            },
        )
        .apply_with_parts(
            ComponentRunRelabelBoundsHullSpanCleanArgs {
                runs: &mut old.runs,
                label_offset: 0,
                parent: &parent,
                labels_compressed: true,
                frame_height: 6,
                x0: &mut old.x0,
                y0: &mut old.y0,
                x1: &mut old.x1,
                y1: &mut old.y1,
                pixels: &mut old.pixels,
                touched_roots: &mut old.touched_roots,
                min_sum: &mut unused_i32,
                max_sum: &mut [],
                min_diff: &mut [],
                max_diff: &mut [],
                min_sum_point: &mut unused_points,
                max_sum_point: &mut [],
                min_diff_point: &mut [],
                max_diff_point: &mut [],
                points_seen: &mut unused_seen,
                run_heads: &mut old.run_heads,
                run_tails: &mut old.run_tails,
                span_counts: &mut old.span_counts,
                run_next: &mut old.run_next,
                row_spans: &mut old.row_spans,
            },
            &mut relabel_scratch,
            &mut hull_scratch,
        )
        .unwrap();

        let mut fused = empty_survivor_geometry_output(runs, row_offsets);
        ComponentRunFusedSurvivorBoundsHullSpanCleaner
            .apply(ComponentRunFusedSurvivorBoundsHullSpanCleanArgs {
                runs: &mut fused.runs,
                row_offsets: &mut fused.row_offsets,
                parent: &parent,
                root_areas: &root_areas,
                min_area: 3,
                frame_width: 16,
                frame_height: 6,
                x0: &mut fused.x0,
                y0: &mut fused.y0,
                x1: &mut fused.x1,
                y1: &mut fused.y1,
                pixels: &mut fused.pixels,
                touched_roots: &mut fused.touched_roots,
                run_heads: &mut fused.run_heads,
                run_tails: &mut fused.run_tails,
                span_counts: &mut fused.span_counts,
                run_next: &mut fused.run_next,
                row_spans: &mut fused.row_spans,
            })
            .unwrap();

        assert_eq!(fused, old);
        assert_eq!(fused.row_offsets, vec![0, 0, 3, 3, 5, 8, 8]);
        assert_eq!(fused.touched_roots, vec![0, 3]);
        assert_eq!(fused.pixels, vec![11, 0, 0, 10, 0, 0]);
        assert_eq!(fused.span_counts, vec![3, 0, 0, 3, 0, 0]);
        assert_eq!(fused.run_next, vec![3, 2, 5, 4, usize::MAX, usize::MAX]);
        assert_eq!(
            fused.row_spans,
            vec![
                HullRowSpanRecord {
                    y: 1,
                    min_x: 1,
                    max_x: 10,
                },
                HullRowSpanRecord {
                    y: 1,
                    min_x: 4,
                    max_x: 7,
                },
                HullRowSpanRecord {
                    y: 3,
                    min_x: 0,
                    max_x: 2,
                },
                HullRowSpanRecord {
                    y: 3,
                    min_x: 6,
                    max_x: 9,
                },
                HullRowSpanRecord {
                    y: 4,
                    min_x: 1,
                    max_x: 5,
                },
                HullRowSpanRecord {
                    y: 4,
                    min_x: 6,
                    max_x: 12,
                },
            ]
        );
    }

    #[test]
    fn root_geometry_sidecar_appends_and_merges_root_slots() {
        let no_span = usize::MAX;
        let mut min_sum = vec![i32::MAX; 2];
        let mut max_sum = vec![i32::MIN; 2];
        let mut min_diff = vec![i32::MAX; 2];
        let mut max_diff = vec![i32::MIN; 2];
        let mut min_sum_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut max_sum_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut min_diff_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut max_diff_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut points_seen = vec![0usize; 2];
        let mut run_heads = vec![no_span; 2];
        let mut run_tails = vec![no_span; 2];
        let mut span_counts = vec![0usize; 2];
        let mut run_next = Vec::new();
        let mut row_spans = Vec::new();
        let mut scratch = ComponentRunRootGeometrySidecarCleanScratch::default();
        let sidecar = ComponentRunRootGeometrySidecarCleaner::default();

        let first = sidecar.append_run(
            ComponentRunRootGeometrySidecarAppendCleanArgs {
                root: 0,
                y: 1,
                x0: 2,
                x1: 5,
                frame_width: 16,
                frame_height: 8,
                no_span,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                span_counts: &mut span_counts,
                run_next: &mut run_next,
                row_spans: &mut row_spans,
            },
            &mut scratch,
        );
        let second = sidecar.append_run(
            ComponentRunRootGeometrySidecarAppendCleanArgs {
                root: 1,
                y: 2,
                x0: 4,
                x1: 7,
                frame_width: 16,
                frame_height: 8,
                no_span,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                span_counts: &mut span_counts,
                run_next: &mut run_next,
                row_spans: &mut row_spans,
            },
            &mut scratch,
        );

        assert!(first.extrema_updated && first.hull_span_appended);
        assert!(second.extrema_updated && second.hull_span_appended);

        let merge = sidecar.merge_roots(
            ComponentRunRootGeometrySidecarMergeCleanArgs {
                keep: 0,
                drop: 1,
                no_span,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                span_counts: &mut span_counts,
                run_next: &mut run_next,
                row_spans: &mut row_spans,
            },
            &mut scratch,
        );

        assert_eq!(
            merge,
            ComponentRunRootGeometrySidecarMergeCleanReport {
                merged: true,
                extrema_merged: true,
                hull_merged: true,
                hull_rebuilt: false
            }
        );
        assert_eq!(points_seen[1], 0);
        assert_eq!(run_heads[1], no_span);
        assert_eq!(span_counts, vec![2, 0]);
        assert_eq!(run_next[run_heads[0]], run_tails[0]);
    }

    #[test]
    fn root_geometry_sidecar_coalesces_split_seam_same_row_union() {
        let no_span = usize::MAX;
        let mut min_sum = vec![i32::MAX; 2];
        let mut max_sum = vec![i32::MIN; 2];
        let mut min_diff = vec![i32::MAX; 2];
        let mut max_diff = vec![i32::MIN; 2];
        let mut min_sum_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut max_sum_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut min_diff_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut max_diff_point = vec![crate::PointI { x: 0, y: 0 }; 2];
        let mut points_seen = vec![0usize; 2];
        let mut run_heads = vec![no_span; 2];
        let mut run_tails = vec![no_span; 2];
        let mut span_counts = vec![0usize; 2];
        let mut run_next = Vec::new();
        let mut row_spans = Vec::new();
        let mut scratch = ComponentRunRootGeometrySidecarCleanScratch::default();
        let sidecar = ComponentRunRootGeometrySidecarCleaner::default();

        for (root, x0, x1) in [(0, 2, 5), (1, 4, 8)] {
            sidecar.append_run(
                ComponentRunRootGeometrySidecarAppendCleanArgs {
                    root,
                    y: 3,
                    x0,
                    x1,
                    frame_width: 16,
                    frame_height: 8,
                    no_span,
                    min_sum: &mut min_sum,
                    max_sum: &mut max_sum,
                    min_diff: &mut min_diff,
                    max_diff: &mut max_diff,
                    min_sum_point: &mut min_sum_point,
                    max_sum_point: &mut max_sum_point,
                    min_diff_point: &mut min_diff_point,
                    max_diff_point: &mut max_diff_point,
                    points_seen: &mut points_seen,
                    run_heads: &mut run_heads,
                    run_tails: &mut run_tails,
                    span_counts: &mut span_counts,
                    run_next: &mut run_next,
                    row_spans: &mut row_spans,
                },
                &mut scratch,
            );
        }

        let merge = sidecar.merge_roots(
            ComponentRunRootGeometrySidecarMergeCleanArgs {
                keep: 0,
                drop: 1,
                no_span,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                span_counts: &mut span_counts,
                run_next: &mut run_next,
                row_spans: &mut row_spans,
            },
            &mut scratch,
        );

        assert!(merge.hull_merged);
        assert!(!merge.hull_rebuilt);
        assert_eq!(span_counts, vec![1, 0]);
        assert_eq!(run_heads[0], run_tails[0]);
        let span = row_spans[run_heads[0]];
        assert_eq!(
            span,
            HullRowSpanRecord {
                y: 3,
                min_x: 2,
                max_x: 8
            }
        );
    }

    #[test]
    fn prebuild_empty_workspace_clear_clears_selected_workspaces() {
        let mut touched_roots = vec![1, 2];
        let mut hull_run_next = vec![3, 4];
        let mut hull_row_spans = vec![HullRowSpanRecord {
            y: 1,
            min_x: 2,
            max_x: 5,
        }];
        let mut root_run_heads = vec![6];
        let mut root_run_tails = vec![7];
        let mut root_run_next = vec![8];
        let mut scratch = ComponentRunPrebuildEmptyWorkspaceClearCleanScratch;

        let report = ComponentRunPrebuildEmptyWorkspaceClearCleaner::default().clear(
            ComponentRunPrebuildEmptyWorkspaceClearCleanArgs {
                touched_roots: &mut touched_roots,
                hull_run_next: Some(&mut hull_run_next),
                hull_row_spans: Some(&mut hull_row_spans),
                root_run_heads: Some(&mut root_run_heads),
                root_run_tails: Some(&mut root_run_tails),
                root_run_next: Some(&mut root_run_next),
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunPrebuildEmptyWorkspaceClearCleanReport {
                cleared_touched_roots: true,
                cleared_hull_run_next: true,
                cleared_hull_row_spans: true,
                cleared_root_run_heads: true,
                cleared_root_run_tails: true,
                cleared_root_run_next: true,
            }
        );
        assert!(touched_roots.is_empty());
        assert!(hull_run_next.is_empty());
        assert!(hull_row_spans.is_empty());
        assert!(root_run_heads.is_empty());
        assert!(root_run_tails.is_empty());
        assert!(root_run_next.is_empty());
    }

    #[test]
    fn root_relabel_contour_cleaner_updates_bounds_hull_and_chains() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ComponentRunRecord {
                y: 2,
                x0: 3,
                x1: 6,
                label: 0,
            },
        ];
        let mut parent = vec![0usize];
        let mut x0 = vec![10usize];
        let mut y0 = vec![8usize];
        let mut x1 = vec![0usize];
        let mut y1 = vec![0usize];
        let mut pixels = vec![0usize];
        let mut touched_roots = Vec::new();
        let mut min_sum = vec![i32::MAX];
        let mut max_sum = vec![i32::MIN];
        let mut min_diff = vec![i32::MAX];
        let mut max_diff = vec![i32::MIN];
        let mut min_sum_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut max_sum_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut min_diff_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut max_diff_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut points_seen = vec![0usize];
        let mut hull_run_heads = vec![usize::MAX];
        let mut hull_run_tails = vec![usize::MAX];
        let mut hull_span_counts = vec![0usize];
        let mut hull_run_next = Vec::new();
        let mut hull_row_spans = Vec::new();
        let mut root_run_heads = vec![usize::MAX];
        let mut root_run_tails = vec![usize::MAX];
        let mut root_run_next = vec![usize::MAX; runs.len()];
        let mut relabel_scratch = eidos_mask::TraceComponentRunRootRelabelCleanScratch::default();
        let mut hull_scratch = BoundaryExtremaHullRowSpanRunAppendCleanScratch::default();
        let mut chain_scratch =
            eidos_mask::TraceComponentRootRunSpanChainAppendCleanScratch::default();

        let report =
            ComponentRunRootRelabelContourCleaner::new(ComponentRunRootRelabelContourCleanConfig {
                build_extrema: true,
                build_hull_spans: true,
                append_root_chains: true,
                reset_root_chains: true,
            })
            .apply_with_parts(
                ComponentRunRootRelabelContourCleanArgs {
                    runs: runs.as_mut_slice(),
                    label_offset: 0,
                    parent: parent.as_mut_slice(),
                    compress_parent: false,
                    labels_compressed: true,
                    frame_height: 8,
                    bounds: Some(eidos_mask::TraceComponentRunRootRelabelBoundsCleanArgs {
                        x0: x0.as_mut_slice(),
                        y0: y0.as_mut_slice(),
                        x1: x1.as_mut_slice(),
                        y1: y1.as_mut_slice(),
                        pixels: pixels.as_mut_slice(),
                        touched_roots: &mut touched_roots,
                    }),
                    packed_runs: None,
                    min_sum: min_sum.as_mut_slice(),
                    max_sum: max_sum.as_mut_slice(),
                    min_diff: min_diff.as_mut_slice(),
                    max_diff: max_diff.as_mut_slice(),
                    min_sum_point: min_sum_point.as_mut_slice(),
                    max_sum_point: max_sum_point.as_mut_slice(),
                    min_diff_point: min_diff_point.as_mut_slice(),
                    max_diff_point: max_diff_point.as_mut_slice(),
                    points_seen: points_seen.as_mut_slice(),
                    hull_run_heads: hull_run_heads.as_mut_slice(),
                    hull_run_tails: hull_run_tails.as_mut_slice(),
                    hull_span_counts: hull_span_counts.as_mut_slice(),
                    hull_run_next: &mut hull_run_next,
                    hull_row_spans: &mut hull_row_spans,
                    root_run_heads: root_run_heads.as_mut_slice(),
                    root_run_tails: root_run_tails.as_mut_slice(),
                    root_run_next: root_run_next.as_mut_slice(),
                    root_run_index_offset: 0,
                },
                &mut relabel_scratch,
                &mut hull_scratch,
                &mut chain_scratch,
            )
            .expect("root relabel contour cleaner should accept simple runs");

        assert_eq!(report.relabel.run_count, 2);
        assert!(report.hull_append.is_some());
        assert!(report.root_chain_append.is_some());
        assert_eq!(touched_roots, vec![0]);
        assert_eq!((x0[0], y0[0], x1[0], y1[0], pixels[0]), (2, 1, 6, 3, 6));
        assert_eq!(hull_span_counts[0], 2);
        assert_eq!(hull_row_spans.len(), 2);
        assert_eq!(root_run_heads[0], 0);
        assert_eq!(root_run_tails[0], 1);
        assert_eq!(root_run_next[0], 1);
        assert_eq!(root_run_next[1], usize::MAX);
    }

    #[test]
    fn two_range_relabel_bounds_hull_chain_merges_bottom_chain_into_top() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ComponentRunRecord {
                y: 2,
                x0: 3,
                x1: 7,
                label: 0,
            },
        ];
        let parent = vec![0usize];
        let mut top_x0 = vec![10usize];
        let mut top_y0 = vec![8usize];
        let mut top_x1 = vec![0usize];
        let mut top_y1 = vec![0usize];
        let mut top_pixels = vec![0usize];
        let mut top_touched_roots = Vec::new();
        let mut min_sum = vec![i32::MAX];
        let mut max_sum = vec![i32::MIN];
        let mut min_diff = vec![i32::MAX];
        let mut max_diff = vec![i32::MIN];
        let mut min_sum_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut max_sum_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut min_diff_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut max_diff_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut points_seen = vec![0usize];
        let mut top_hull_run_heads = vec![usize::MAX];
        let mut top_hull_run_tails = vec![usize::MAX];
        let mut top_hull_span_counts = vec![0usize];
        let mut top_hull_run_next = Vec::new();
        let mut top_hull_row_spans = Vec::new();
        let mut bottom_x0 = vec![10usize];
        let mut bottom_y0 = vec![8usize];
        let mut bottom_x1 = vec![0usize];
        let mut bottom_y1 = vec![0usize];
        let mut bottom_pixels = vec![0usize];
        let mut bottom_touched_roots = Vec::new();
        let mut scratch = TwoRangeRelabelBoundsHullChainCleanScratch::default();
        let mut top_relabel_scratch =
            eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch::default();
        let mut top_hull_append_scratch =
            BoundaryExtremaHullRowSpanRunAppendCleanScratch::default();

        let report = TwoRangeRelabelBoundsHullChainCleaner::default()
            .relabel(
                TwoRangeRelabelBoundsHullChainCleanArgs {
                    runs: runs.as_mut_slice(),
                    top_run_len: 1,
                    parent: parent.as_slice(),
                    labels: 1,
                    frame_height: 8,
                    top_x0: &mut top_x0,
                    top_y0: &mut top_y0,
                    top_x1: &mut top_x1,
                    top_y1: &mut top_y1,
                    top_pixels: &mut top_pixels,
                    top_touched_roots: &mut top_touched_roots,
                    top_min_sum: &mut min_sum,
                    top_max_sum: &mut max_sum,
                    top_min_diff: &mut min_diff,
                    top_max_diff: &mut max_diff,
                    top_min_sum_point: &mut min_sum_point,
                    top_max_sum_point: &mut max_sum_point,
                    top_min_diff_point: &mut min_diff_point,
                    top_max_diff_point: &mut max_diff_point,
                    top_points_seen: &mut points_seen,
                    top_hull_run_heads: &mut top_hull_run_heads,
                    top_hull_run_tails: &mut top_hull_run_tails,
                    top_hull_span_counts: &mut top_hull_span_counts,
                    top_hull_run_next: &mut top_hull_run_next,
                    top_hull_row_spans: &mut top_hull_row_spans,
                    bottom_x0: &mut bottom_x0,
                    bottom_y0: &mut bottom_y0,
                    bottom_x1: &mut bottom_x1,
                    bottom_y1: &mut bottom_y1,
                    bottom_pixels: &mut bottom_pixels,
                    bottom_touched_roots: &mut bottom_touched_roots,
                },
                &mut scratch,
                &mut top_relabel_scratch,
                &mut top_hull_append_scratch,
            )
            .expect("two-range relabel hull chain cleaner should accept simple split runs");

        assert_eq!(report.top_run_count, 1);
        assert_eq!(report.bottom_run_count, 1);
        assert_eq!(top_touched_roots, vec![0]);
        assert_eq!((top_x0[0], top_y0[0], top_x1[0], top_y1[0]), (2, 1, 7, 3));
        assert_eq!(top_pixels[0], 7);
        assert_eq!(top_hull_span_counts[0], 2);
        assert_eq!(top_hull_row_spans.len(), 2);
        assert_eq!(top_hull_run_next[0], 1);
        assert_eq!(top_hull_run_next[1], usize::MAX);
    }

    #[test]
    fn two_range_relabel_bounds_hull_chain_bottom_drain_prepares_and_restores_bottom_roots() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ComponentRunRecord {
                y: 2,
                x0: 3,
                x1: 7,
                label: 0,
            },
        ];
        let parent = vec![0usize];
        let mut top_x0 = vec![10usize];
        let mut top_y0 = vec![8usize];
        let mut top_x1 = vec![0usize];
        let mut top_y1 = vec![0usize];
        let mut top_pixels = vec![0usize];
        let mut top_touched_roots = Vec::new();
        let mut min_sum = vec![i32::MAX];
        let mut max_sum = vec![i32::MIN];
        let mut min_diff = vec![i32::MAX];
        let mut max_diff = vec![i32::MIN];
        let mut min_sum_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut max_sum_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut min_diff_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut max_diff_point = vec![crate::PointI { x: 0, y: 0 }];
        let mut points_seen = vec![0usize];
        let mut top_hull_run_heads = vec![usize::MAX];
        let mut top_hull_run_tails = vec![usize::MAX];
        let mut top_hull_span_counts = vec![0usize];
        let mut top_hull_run_next = Vec::new();
        let mut top_hull_row_spans = Vec::new();
        let mut root_run_heads = Vec::new();
        let mut root_run_tails = Vec::new();
        let mut root_run_next = Vec::new();
        let mut bottom_x0 = Vec::new();
        let mut bottom_y0 = Vec::new();
        let mut bottom_x1 = Vec::new();
        let mut bottom_y1 = Vec::new();
        let mut bottom_pixels = Vec::new();
        let mut bottom_touched_roots = vec![42];
        let mut scratch = TwoRangeRelabelBoundsHullChainBottomDrainCleanScratch::default();

        let report = TwoRangeRelabelBoundsHullChainBottomDrainCleaner::default()
            .relabel(
                TwoRangeRelabelBoundsHullChainBottomDrainCleanArgs {
                    runs: runs.as_mut_slice(),
                    top_run_len: 1,
                    parent: parent.as_slice(),
                    labels: 1,
                    frame_width: 10,
                    frame_height: 8,
                    skip_bottom_bounds_prefill: false,
                    top_x0: &mut top_x0,
                    top_y0: &mut top_y0,
                    top_x1: &mut top_x1,
                    top_y1: &mut top_y1,
                    top_pixels: &mut top_pixels,
                    top_touched_roots: &mut top_touched_roots,
                    top_min_sum: &mut min_sum,
                    top_max_sum: &mut max_sum,
                    top_min_diff: &mut min_diff,
                    top_max_diff: &mut max_diff,
                    top_min_sum_point: &mut min_sum_point,
                    top_max_sum_point: &mut max_sum_point,
                    top_min_diff_point: &mut min_diff_point,
                    top_max_diff_point: &mut max_diff_point,
                    top_points_seen: &mut points_seen,
                    top_hull_run_heads: &mut top_hull_run_heads,
                    top_hull_run_tails: &mut top_hull_run_tails,
                    top_hull_span_counts: &mut top_hull_span_counts,
                    top_hull_run_next: &mut top_hull_run_next,
                    top_hull_row_spans: &mut top_hull_row_spans,
                    top_root_run_heads: &mut root_run_heads,
                    top_root_run_tails: &mut root_run_tails,
                    top_root_run_next: &mut root_run_next,
                    bottom_x0: &mut bottom_x0,
                    bottom_y0: &mut bottom_y0,
                    bottom_x1: &mut bottom_x1,
                    bottom_y1: &mut bottom_y1,
                    bottom_pixels: &mut bottom_pixels,
                    bottom_touched_roots: &mut bottom_touched_roots,
                },
                &mut scratch,
            )
            .expect("bottom-drain two-range relabel should accept simple split runs");

        assert!(report.bottom_workspace_prepared);
        assert_eq!(report.relabel.top_run_count, 1);
        assert_eq!(report.relabel.bottom_run_count, 1);
        assert_eq!(report.bottom_touched_root_count, bottom_touched_roots.len());
        assert_eq!(bottom_touched_roots, vec![0]);
        assert_eq!((top_x0[0], top_y0[0], top_x1[0], top_y1[0]), (2, 1, 7, 3));
        assert_eq!(top_hull_span_counts[0], 2);
        assert_eq!(top_hull_row_spans.len(), 2);
    }

    #[test]
    fn relabel_hull_geometry_prepare_resets_extrema_and_hull_buffers() {
        let mut min_sum = vec![1];
        let mut max_sum = vec![2];
        let mut min_diff = vec![3];
        let mut max_diff = vec![4];
        let mut min_sum_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut max_sum_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut min_diff_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut max_diff_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut points_seen = vec![7];
        let mut run_heads = vec![0];
        let mut run_tails = vec![0];
        let mut span_counts = vec![2];
        let mut run_next = vec![0, 1];
        let mut row_spans = vec![HullRowSpanRecord {
            y: 0,
            min_x: 1,
            max_x: 3,
        }];
        let mut scratch = ComponentRunRelabelHullGeometryPrepareCleanScratch;

        let report = ComponentRunRelabelHullGeometryPrepareCleaner::default().prepare(
            ComponentRunRelabelHullGeometryPrepareCleanArgs {
                labels: 3,
                run_capacity: 8,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                span_counts: &mut span_counts,
                run_next: &mut run_next,
                row_spans: &mut row_spans,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunRelabelHullGeometryPrepareCleanReport {
                labels: 3,
                run_capacity: 8
            }
        );
        assert_eq!(min_sum, vec![i32::MAX; 3]);
        assert_eq!(max_sum, vec![i32::MIN; 3]);
        assert_eq!(min_diff, vec![i32::MAX; 3]);
        assert_eq!(max_diff, vec![i32::MIN; 3]);
        assert_eq!(min_sum_point, vec![crate::PointI { x: 0, y: 0 }; 3]);
        assert_eq!(max_sum_point, vec![crate::PointI { x: 0, y: 0 }; 3]);
        assert_eq!(min_diff_point, vec![crate::PointI { x: 0, y: 0 }; 3]);
        assert_eq!(max_diff_point, vec![crate::PointI { x: 0, y: 0 }; 3]);
        assert_eq!(points_seen, vec![0; 3]);
        assert_eq!(run_heads, vec![usize::MAX; 3]);
        assert_eq!(run_tails, vec![usize::MAX; 3]);
        assert_eq!(span_counts, vec![0; 3]);
        assert!(run_next.is_empty());
        assert!(row_spans.is_empty());
        assert!(run_next.capacity() >= 8);
        assert!(row_spans.capacity() >= 8);
    }

    #[test]
    fn relabel_workspace_prepare_prepares_bounds_geom_and_chains() {
        let mut x0 = vec![99];
        let mut y0 = vec![99];
        let mut x1 = vec![99];
        let mut y1 = vec![99];
        let mut pixels = vec![7];
        let mut touched_roots = vec![42];
        let mut min_sum = vec![1];
        let mut max_sum = vec![2];
        let mut min_diff = vec![3];
        let mut max_diff = vec![4];
        let mut min_sum_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut max_sum_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut min_diff_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut max_diff_point = vec![crate::PointI { x: 9, y: 9 }];
        let mut points_seen = vec![7];
        let mut hull_run_heads = vec![0];
        let mut hull_run_tails = vec![0];
        let mut hull_span_counts = vec![2];
        let mut hull_run_next = vec![0];
        let mut hull_row_spans = vec![HullRowSpanRecord {
            y: 0,
            min_x: 1,
            max_x: 3,
        }];
        let mut root_run_heads = Vec::new();
        let mut root_run_tails = Vec::new();
        let mut root_run_next = Vec::new();
        let mut scratch = ComponentRunRelabelWorkspacePrepareCleanScratch::default();

        let report = ComponentRunRelabelWorkspacePrepareCleaner::new(
            ComponentRunRelabelWorkspacePrepareCleanConfig {
                prepare_geom: true,
                prepare_extrema: false,
                prepare_chains: true,
            },
        )
        .prepare(
            ComponentRunRelabelWorkspacePrepareCleanArgs {
                labels: 3,
                run_capacity: 5,
                bounds_mode: Some(eidos_mask::ComponentBoundsPrepareMode::Full {
                    width: 64,
                    height: 48,
                }),
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                touched_roots: &mut touched_roots,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
                root_run_next: &mut root_run_next,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunRelabelWorkspacePrepareCleanReport {
                labels: 3,
                bounds_prepared: true,
                geom_prepared: true,
                extrema_prepared: false,
                chains_prepared: true,
            }
        );
        assert_eq!(x0, vec![64; 3]);
        assert_eq!(y0, vec![48; 3]);
        assert_eq!(x1, vec![0; 3]);
        assert_eq!(y1, vec![0; 3]);
        assert_eq!(pixels, vec![0; 3]);
        assert!(touched_roots.is_empty());
        assert_eq!(min_sum, vec![i32::MAX; 3]);
        assert_eq!(hull_run_heads, vec![usize::MAX; 3]);
        assert!(hull_run_next.capacity() >= 5);
        assert_eq!(root_run_heads, vec![usize::MAX; 3]);
        assert_eq!(root_run_tails, vec![usize::MAX; 3]);
        assert_eq!(root_run_next, vec![usize::MAX; 5]);
    }

    #[test]
    fn relabel_hull_geometry_ensure_preserves_existing_slots() {
        let mut min_sum = vec![11];
        let mut max_sum = vec![22];
        let mut min_diff = vec![33];
        let mut max_diff = vec![44];
        let mut min_sum_point = vec![crate::PointI { x: 1, y: 2 }];
        let mut max_sum_point = vec![crate::PointI { x: 3, y: 4 }];
        let mut min_diff_point = vec![crate::PointI { x: 5, y: 6 }];
        let mut max_diff_point = vec![crate::PointI { x: 7, y: 8 }];
        let mut points_seen = vec![9];
        let mut run_heads = vec![10];
        let mut run_tails = vec![11];
        let mut span_counts = vec![12];
        let mut scratch = ComponentRunRelabelHullGeometryEnsureCleanScratch;

        let report = ComponentRunRelabelHullGeometryEnsureCleaner::default().ensure(
            ComponentRunRelabelHullGeometryEnsureCleanArgs {
                labels: 3,
                include_hull_slots: true,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                span_counts: &mut span_counts,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunRelabelHullGeometryEnsureCleanReport {
                labels: 3,
                hull_slots_included: true
            }
        );
        assert_eq!(&min_sum[..1], &[11]);
        assert_eq!(&max_sum[..1], &[22]);
        assert_eq!(&min_diff[..1], &[33]);
        assert_eq!(&max_diff[..1], &[44]);
        assert_eq!(min_sum_point[0], crate::PointI { x: 1, y: 2 });
        assert_eq!(max_sum_point[0], crate::PointI { x: 3, y: 4 });
        assert_eq!(min_diff_point[0], crate::PointI { x: 5, y: 6 });
        assert_eq!(max_diff_point[0], crate::PointI { x: 7, y: 8 });
        assert_eq!(points_seen[0], 9);
        assert_eq!(run_heads[0], 10);
        assert_eq!(run_tails[0], 11);
        assert_eq!(span_counts[0], 12);
        assert_eq!(&min_sum[1..], &[i32::MAX, i32::MAX]);
        assert_eq!(&run_heads[1..], &[usize::MAX, usize::MAX]);
        assert_eq!(&span_counts[1..], &[0, 0]);
    }

    #[test]
    fn root_relabel_hull_geometry_prebuilds_bounds_and_spans() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ComponentRunRecord {
                y: 2,
                x0: 3,
                x1: 6,
                label: 0,
            },
        ];
        let mut parent = vec![0usize];
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut touched_roots = Vec::new();
        let mut min_sum = Vec::new();
        let mut max_sum = Vec::new();
        let mut min_diff = Vec::new();
        let mut max_diff = Vec::new();
        let mut min_sum_point = Vec::new();
        let mut max_sum_point = Vec::new();
        let mut min_diff_point = Vec::new();
        let mut max_diff_point = Vec::new();
        let mut points_seen = Vec::new();
        let mut run_heads = Vec::new();
        let mut run_tails = Vec::new();
        let mut span_counts = Vec::new();
        let mut run_next = Vec::new();
        let mut row_spans = Vec::new();
        let mut relabel_scratch = eidos_mask::TraceComponentRunRootRelabelCleanScratch::default();
        let mut hull_scratch = BoundaryExtremaHullRowSpanRunAppendCleanScratch::default();

        let report = ComponentRunRootRelabelHullGeometryPrebuildCleaner
            .prebuild_with_parts(
                ComponentRunRootRelabelHullGeometryPrebuildCleanArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    compress_parent: true,
                    labels_compressed: true,
                    frame_width: 10,
                    frame_height: 8,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                    min_sum: &mut min_sum,
                    max_sum: &mut max_sum,
                    min_diff: &mut min_diff,
                    max_diff: &mut max_diff,
                    min_sum_point: &mut min_sum_point,
                    max_sum_point: &mut max_sum_point,
                    min_diff_point: &mut min_diff_point,
                    max_diff_point: &mut max_diff_point,
                    points_seen: &mut points_seen,
                    run_heads: &mut run_heads,
                    run_tails: &mut run_tails,
                    span_counts: &mut span_counts,
                    run_next: &mut run_next,
                    row_spans: &mut row_spans,
                },
                &mut relabel_scratch,
                &mut hull_scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunRootRelabelHullGeometryPrebuildCleanReport { labels: 1, runs: 2 }
        );
        assert_eq!(x0, vec![2]);
        assert_eq!(y0, vec![1]);
        assert_eq!(x1, vec![6]);
        assert_eq!(y1, vec![3]);
        assert_eq!(span_counts, vec![2]);
        assert_eq!(row_spans.len(), 2);
        assert_eq!(run_heads[0], 0);
        assert_eq!(run_tails[0], 1);
    }

    #[test]
    fn root_relabel_chain_prebuilds_run_chain() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ComponentRunRecord {
                y: 3,
                x0: 4,
                x1: 8,
                label: 0,
            },
        ];
        let mut parent = vec![0usize];
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut touched_roots = Vec::new();
        let mut root_run_heads = Vec::new();
        let mut root_run_tails = Vec::new();
        let mut root_run_next = Vec::new();
        let mut min_sum = Vec::new();
        let mut max_sum = Vec::new();
        let mut min_diff = Vec::new();
        let mut max_diff = Vec::new();
        let mut min_sum_point = Vec::new();
        let mut max_sum_point = Vec::new();
        let mut min_diff_point = Vec::new();
        let mut max_diff_point = Vec::new();
        let mut points_seen = Vec::new();
        let mut hull_run_heads = Vec::new();
        let mut hull_run_tails = Vec::new();
        let mut hull_span_counts = Vec::new();
        let mut hull_run_next = Vec::new();
        let mut hull_row_spans = Vec::new();
        let mut relabel_scratch = eidos_mask::TraceComponentRunRootRelabelCleanScratch::default();
        let mut hull_scratch = BoundaryExtremaHullRowSpanRunAppendCleanScratch::default();
        let mut chain_scratch = eidos_mask::TraceComponentRunRootChainBuildCleanScratch::default();

        let report = ComponentRunRootRelabelChainPrebuildCleaner
            .prebuild_with_parts(
                ComponentRunRootRelabelChainPrebuildCleanArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    compress_parent: true,
                    labels_compressed: true,
                    frame_width: 12,
                    frame_height: 8,
                    prebuild_extrema: true,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                    root_run_heads: &mut root_run_heads,
                    root_run_tails: &mut root_run_tails,
                    root_run_next: &mut root_run_next,
                    min_sum: &mut min_sum,
                    max_sum: &mut max_sum,
                    min_diff: &mut min_diff,
                    max_diff: &mut max_diff,
                    min_sum_point: &mut min_sum_point,
                    max_sum_point: &mut max_sum_point,
                    min_diff_point: &mut min_diff_point,
                    max_diff_point: &mut max_diff_point,
                    points_seen: &mut points_seen,
                    hull_run_heads: &mut hull_run_heads,
                    hull_run_tails: &mut hull_run_tails,
                    hull_span_counts: &mut hull_span_counts,
                    hull_run_next: &mut hull_run_next,
                    hull_row_spans: &mut hull_row_spans,
                },
                &mut relabel_scratch,
                &mut hull_scratch,
                &mut chain_scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunRootRelabelChainPrebuildCleanReport { labels: 1, runs: 2 }
        );
        assert_eq!(root_run_heads, vec![0]);
        assert_eq!(root_run_tails, vec![1]);
        assert_eq!(root_run_next[0], 1);
        assert!(hull_span_counts.is_empty());
        assert_eq!(points_seen, vec![8]);
    }
}
