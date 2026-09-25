use std::time::Instant;

use crate::runtime_env::{
    current_component_boundary_trace_config, direct_mask_run_tuning, elapsed_us,
    fastedge_direct_explicit_band_splits_y, fastedge_direct_rowrun_config,
    labeled_rowrun_range_config, trace_current_labeled_config,
};
use eidos_mask::{
    ComponentRunLabelEventSink, ComponentRunLabelRunEvent, ComponentRunLabelUnionEvent,
    ComponentRunRecord,
};

#[cfg(feature = "rayon")]
#[cfg(all(test, feature = "rayon"))]
use super::roi_frontend_env::BandLocalGridWorkspace;
use super::roi_frontend_env::{
    Frame, MASK_TILE, Scratch, direct_ccl_birth_area_slots_enabled,
    direct_early_ccl_retire_enabled, direct_full_word_fused_min_area_enabled,
    direct_full_word_fused_survivor_geometry_enabled, direct_full_word_union_aware_area_enabled,
};

fn skip_geom_run_label_rewrite_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_SKIP_GEOM_RUN_LABEL_REWRITE").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn candidate_geom_profile_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_CANDIDATE_GEOM_PROFILE").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn candidate_geom_preflight_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_CANDIDATE_GEOM_PREFLIGHT").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn two_range_online_geom_sidecar_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_SIDECAR").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn two_range_online_geom_profile_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_PROFILE").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn two_range_online_geom_trust_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_TWO_RANGE_ONLINE_GEOM_TRUST").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct CandidateGeometryReuseStats {
    broad_geom_runs_avoided: usize,
    bounds_runs_scanned: usize,
    touched_roots: usize,
    considered_roots: usize,
    candidate_roots: usize,
    input_root_runs: usize,
    reused_root_runs: usize,
    skipped_root_runs: usize,
    fallback_prebuild_skipped: bool,
    ready: bool,
}

struct TwoRangeOnlineGeomSidecarSink<'a> {
    frame_width: usize,
    frame_height: usize,
    no_span: usize,
    cleaner: &'a eidos_contour::ComponentRunRootGeometrySidecarCleaner,
    min_sum: &'a mut Vec<i32>,
    max_sum: &'a mut Vec<i32>,
    min_diff: &'a mut Vec<i32>,
    max_diff: &'a mut Vec<i32>,
    min_sum_point: &'a mut Vec<eidos_contour::PointI>,
    max_sum_point: &'a mut Vec<eidos_contour::PointI>,
    min_diff_point: &'a mut Vec<eidos_contour::PointI>,
    max_diff_point: &'a mut Vec<eidos_contour::PointI>,
    points_seen: &'a mut Vec<usize>,
    run_heads: &'a mut Vec<usize>,
    run_tails: &'a mut Vec<usize>,
    span_counts: &'a mut Vec<usize>,
    run_next: &'a mut Vec<usize>,
    row_spans: &'a mut Vec<eidos_contour::HullRowSpanRecord>,
    scratch: &'a mut eidos_contour::ComponentRunRootGeometrySidecarCleanScratch,
}

impl TwoRangeOnlineGeomSidecarSink<'_> {
    fn ensure_slots(&mut self, labels: usize) {
        self.min_sum.resize(labels, i32::MAX);
        self.max_sum.resize(labels, i32::MIN);
        self.min_diff.resize(labels, i32::MAX);
        self.max_diff.resize(labels, i32::MIN);
        self.min_sum_point
            .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
        self.max_sum_point
            .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
        self.min_diff_point
            .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
        self.max_diff_point
            .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
        self.points_seen.resize(labels, 0);
        self.run_heads.resize(labels, self.no_span);
        self.run_tails.resize(labels, self.no_span);
        self.span_counts.resize(labels, 0);
    }
}

impl ComponentRunLabelEventSink for TwoRangeOnlineGeomSidecarSink<'_> {
    fn run(&mut self, event: ComponentRunLabelRunEvent) {
        self.ensure_slots(event.root.saturating_add(1));
        self.cleaner.append_run(
            eidos_contour::ComponentRunRootGeometrySidecarAppendCleanArgs {
                root: event.root,
                y: event.y,
                x0: event.x0,
                x1: event.x1,
                frame_width: self.frame_width,
                frame_height: self.frame_height,
                no_span: self.no_span,
                min_sum: self.min_sum.as_mut_slice(),
                max_sum: self.max_sum.as_mut_slice(),
                min_diff: self.min_diff.as_mut_slice(),
                max_diff: self.max_diff.as_mut_slice(),
                min_sum_point: self.min_sum_point.as_mut_slice(),
                max_sum_point: self.max_sum_point.as_mut_slice(),
                min_diff_point: self.min_diff_point.as_mut_slice(),
                max_diff_point: self.max_diff_point.as_mut_slice(),
                points_seen: self.points_seen.as_mut_slice(),
                run_heads: self.run_heads.as_mut_slice(),
                run_tails: self.run_tails.as_mut_slice(),
                span_counts: self.span_counts.as_mut_slice(),
                run_next: &mut *self.run_next,
                row_spans: &mut *self.row_spans,
            },
            self.scratch,
        );
    }

    fn union(&mut self, event: ComponentRunLabelUnionEvent) {
        self.ensure_slots(event.keep.max(event.drop).saturating_add(1));
        self.cleaner.merge_roots(
            eidos_contour::ComponentRunRootGeometrySidecarMergeCleanArgs {
                keep: event.keep,
                drop: event.drop,
                no_span: self.no_span,
                min_sum: self.min_sum.as_mut_slice(),
                max_sum: self.max_sum.as_mut_slice(),
                min_diff: self.min_diff.as_mut_slice(),
                max_diff: self.max_diff.as_mut_slice(),
                min_sum_point: self.min_sum_point.as_mut_slice(),
                max_sum_point: self.max_sum_point.as_mut_slice(),
                min_diff_point: self.min_diff_point.as_mut_slice(),
                max_diff_point: self.max_diff_point.as_mut_slice(),
                points_seen: self.points_seen.as_mut_slice(),
                run_heads: self.run_heads.as_mut_slice(),
                run_tails: self.run_tails.as_mut_slice(),
                span_counts: self.span_counts.as_mut_slice(),
                run_next: &mut *self.run_next,
                row_spans: &mut *self.row_spans,
            },
            self.scratch,
        );
    }
}

fn reset_two_range_online_geom_sidecar(scratch: &mut Scratch) {
    scratch.trace_min_sum.clear();
    scratch.trace_max_sum.clear();
    scratch.trace_min_diff.clear();
    scratch.trace_max_diff.clear();
    scratch.trace_min_sum_point.clear();
    scratch.trace_max_sum_point.clear();
    scratch.trace_min_diff_point.clear();
    scratch.trace_max_diff_point.clear();
    scratch.trace_points_seen.clear();
    scratch.trace_hull_run_heads.clear();
    scratch.trace_hull_run_tails.clear();
    scratch.trace_hull_span_counts.clear();
    scratch.trace_hull_run_next.clear();
    scratch.trace_hull_row_spans.clear();
}

fn append_top_runs_to_two_range_online_geom_sidecar(
    width: usize,
    height: usize,
    runs: &[ComponentRunRecord],
    parent: &[usize],
    scratch: &mut Scratch,
) {
    let cleaner = eidos_contour::ComponentRunRootGeometrySidecarCleaner::default();
    let mut sidecar_scratch = eidos_contour::ComponentRunRootGeometrySidecarCleanScratch::default();
    let mut sink = TwoRangeOnlineGeomSidecarSink {
        frame_width: width,
        frame_height: height,
        no_span: usize::MAX,
        cleaner: &cleaner,
        min_sum: &mut scratch.trace_min_sum,
        max_sum: &mut scratch.trace_max_sum,
        min_diff: &mut scratch.trace_min_diff,
        max_diff: &mut scratch.trace_max_diff,
        min_sum_point: &mut scratch.trace_min_sum_point,
        max_sum_point: &mut scratch.trace_max_sum_point,
        min_diff_point: &mut scratch.trace_min_diff_point,
        max_diff_point: &mut scratch.trace_max_diff_point,
        points_seen: &mut scratch.trace_points_seen,
        run_heads: &mut scratch.trace_hull_run_heads,
        run_tails: &mut scratch.trace_hull_run_tails,
        span_counts: &mut scratch.trace_hull_span_counts,
        run_next: &mut scratch.trace_hull_run_next,
        row_spans: &mut scratch.trace_hull_row_spans,
        scratch: &mut sidecar_scratch,
    };
    for (run_index, run) in runs.iter().copied().enumerate() {
        let label = run.label as usize;
        if label >= parent.len() {
            continue;
        }
        let root = eidos_mask::component_label_find_readonly(parent, label);
        sink.run(ComponentRunLabelRunEvent {
            run_index,
            y: run.y as usize,
            x0: run.x0 as usize,
            x1: run.x1 as usize,
            label,
            root,
        });
    }
}

#[allow(clippy::print_stderr)] // env-gated profiling output
fn finish_two_range_online_geom_sidecar(
    width: usize,
    height: usize,
    parent: &[usize],
    scratch: &mut Scratch,
    touched_roots: &mut Vec<usize>,
) {
    let labels = parent.len();
    let point_slots_before = scratch
        .trace_points_seen
        .iter()
        .filter(|points_seen| **points_seen != 0)
        .count();
    let span_slots_before = scratch
        .trace_hull_span_counts
        .iter()
        .filter(|span_count| **span_count != 0)
        .count();

    let old_points_seen = std::mem::take(&mut scratch.trace_points_seen);
    let old_run_heads = std::mem::take(&mut scratch.trace_hull_run_heads);
    let old_run_next = std::mem::take(&mut scratch.trace_hull_run_next);
    let old_row_spans = std::mem::take(&mut scratch.trace_hull_row_spans);

    scratch.trace_min_sum.clear();
    scratch.trace_max_sum.clear();
    scratch.trace_min_diff.clear();
    scratch.trace_max_diff.clear();
    scratch.trace_min_sum_point.clear();
    scratch.trace_max_sum_point.clear();
    scratch.trace_min_diff_point.clear();
    scratch.trace_max_diff_point.clear();
    scratch.trace_points_seen.clear();
    scratch.trace_hull_run_heads.clear();
    scratch.trace_hull_run_tails.clear();
    scratch.trace_hull_span_counts.clear();
    scratch.trace_hull_run_next.clear();
    scratch.trace_hull_row_spans.clear();

    scratch.trace_min_sum.resize(labels, i32::MAX);
    scratch.trace_max_sum.resize(labels, i32::MIN);
    scratch.trace_min_diff.resize(labels, i32::MAX);
    scratch.trace_max_diff.resize(labels, i32::MIN);
    scratch
        .trace_min_sum_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch
        .trace_max_sum_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch
        .trace_min_diff_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch
        .trace_max_diff_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch.trace_points_seen.resize(labels, 0);
    scratch.trace_hull_run_heads.resize(labels, usize::MAX);
    scratch.trace_hull_run_tails.resize(labels, usize::MAX);
    scratch.trace_hull_span_counts.resize(labels, 0);

    let cleaner = eidos_contour::ComponentRunRootGeometrySidecarCleaner::default();
    let mut sidecar_scratch = eidos_contour::ComponentRunRootGeometrySidecarCleanScratch::default();
    let mut sink = TwoRangeOnlineGeomSidecarSink {
        frame_width: width,
        frame_height: height,
        no_span: usize::MAX,
        cleaner: &cleaner,
        min_sum: &mut scratch.trace_min_sum,
        max_sum: &mut scratch.trace_max_sum,
        min_diff: &mut scratch.trace_min_diff,
        max_diff: &mut scratch.trace_max_diff,
        min_sum_point: &mut scratch.trace_min_sum_point,
        max_sum_point: &mut scratch.trace_max_sum_point,
        min_diff_point: &mut scratch.trace_min_diff_point,
        max_diff_point: &mut scratch.trace_max_diff_point,
        points_seen: &mut scratch.trace_points_seen,
        run_heads: &mut scratch.trace_hull_run_heads,
        run_tails: &mut scratch.trace_hull_run_tails,
        span_counts: &mut scratch.trace_hull_span_counts,
        run_next: &mut scratch.trace_hull_run_next,
        row_spans: &mut scratch.trace_hull_row_spans,
        scratch: &mut sidecar_scratch,
    };
    for old_root in 0..labels {
        if old_points_seen.get(old_root).copied().unwrap_or(0) == 0 {
            continue;
        }
        let canonical = eidos_mask::component_label_find_readonly(parent, old_root);
        if canonical >= labels {
            continue;
        }
        let mut span_index = old_run_heads.get(old_root).copied().unwrap_or(usize::MAX);
        while span_index != usize::MAX && span_index < old_row_spans.len() {
            let span = old_row_spans[span_index];
            sink.run(ComponentRunLabelRunEvent {
                run_index: span_index,
                y: span.y,
                x0: span.min_x.max(0) as usize,
                x1: span.max_x.max(0) as usize,
                label: canonical,
                root: canonical,
            });
            span_index = old_run_next.get(span_index).copied().unwrap_or(usize::MAX);
        }
    }

    touched_roots.clear();
    scratch.direct_active_indices.clear();
    scratch.direct_active_indices.resize(labels, 0);
    for root in 0..labels {
        if scratch.trace_points_seen.get(root).copied().unwrap_or(0) != 0
            && scratch.direct_active_indices[root] == 0
        {
            scratch.direct_active_indices[root] = 1;
            touched_roots.push(root);
        }
    }
    if two_range_online_geom_profile_enabled() {
        eprintln!(
            "two_range_online_geom_sidecar_finish labels={} point_slots={} span_slots={} touched_roots={} row_spans={} hull_next={}",
            labels,
            point_slots_before,
            span_slots_before,
            touched_roots.len(),
            scratch.trace_hull_row_spans.len(),
            scratch.trace_hull_run_next.len(),
        );
    }
}

#[allow(clippy::print_stderr)] // env-gated profiling output
fn log_candidate_geometry_reuse_stats(stats: CandidateGeometryReuseStats) {
    if candidate_geom_profile_enabled() {
        eprintln!(
            "fastedge_candidate_geom_after_bounds ready={} broad_geom_runs_avoided={} bounds_runs_scanned={} touched_roots={} considered_roots={} candidate_roots={} input_root_runs={} reused_root_runs={} skipped_root_runs={} fallback_prebuild_skipped={}",
            stats.ready as u8,
            stats.broad_geom_runs_avoided,
            stats.bounds_runs_scanned,
            stats.touched_roots,
            stats.considered_roots,
            stats.candidate_roots,
            stats.input_root_runs,
            stats.reused_root_runs,
            stats.skipped_root_runs,
            stats.fallback_prebuild_skipped as u8,
        );
    }
}

pub(super) fn rebuild_current_extrema_from_hull_spans(
    roots: &[usize],
    frame_width: usize,
    frame_height: usize,
    scratch: &mut Scratch,
) {
    eidos_contour::HullRowSpanChainBoundaryExtremaRebuildCleaner::default().rebuild(
        eidos_contour::HullRowSpanChainBoundaryExtremaRebuildCleanArgs {
            roots,
            no_span: usize::MAX,
            run_heads: &scratch.trace_hull_run_heads,
            run_next: &scratch.trace_hull_run_next,
            row_spans: &scratch.trace_hull_row_spans,
            frame_width,
            frame_height,
            min_sum: &mut scratch.trace_min_sum,
            max_sum: &mut scratch.trace_max_sum,
            min_diff: &mut scratch.trace_min_diff,
            max_diff: &mut scratch.trace_max_diff,
            min_sum_point: &mut scratch.trace_min_sum_point,
            max_sum_point: &mut scratch.trace_max_sum_point,
            min_diff_point: &mut scratch.trace_min_diff_point,
            max_diff_point: &mut scratch.trace_max_diff_point,
            points_seen: &mut scratch.trace_points_seen,
        },
        &mut scratch.hull_row_span_chain_boundary_extrema_rebuild,
    );
}

fn component_root_run_span_at<'a>(
    root_run_index: usize,
    top_root_runs: &'a [eidos_mask::ComponentRootRunSpan],
    bottom_root_runs: &'a [eidos_mask::ComponentRootRunSpan],
) -> Option<&'a eidos_mask::ComponentRootRunSpan> {
    if root_run_index < top_root_runs.len() {
        top_root_runs.get(root_run_index)
    } else {
        bottom_root_runs.get(root_run_index.saturating_sub(top_root_runs.len()))
    }
}

fn build_candidate_geometry_after_bounds(
    width: usize,
    height: usize,
    top_root_runs: &[eidos_mask::ComponentRootRunSpan],
    bottom_root_runs: &[eidos_mask::ComponentRootRunSpan],
    root_run_heads: &[usize],
    root_run_next: &[usize],
    parent: &[usize],
    x0: &[usize],
    y0: &[usize],
    x1: &[usize],
    y1: &[usize],
    pixels: &[usize],
    touched_roots: &[usize],
    scratch: &mut Scratch,
    stats: &mut CandidateGeometryReuseStats,
) -> bool {
    let config = trace_current_labeled_config();
    let boundary_config = current_component_boundary_trace_config();
    if !candidate_geometry_after_bounds_can_build(config) {
        return false;
    }

    let labels = parent.len();
    if labels == 0
        || x0.len() < labels
        || y0.len() < labels
        || x1.len() < labels
        || y1.len() < labels
        || pixels.len() < labels
    {
        return false;
    }

    scratch.trace_candidate_roots.clear();
    scratch.split_seen.resize(labels, 0);
    scratch.split_seen[..labels].fill(0);
    stats.touched_roots = touched_roots.len();
    stats.input_root_runs = top_root_runs.len().saturating_add(bottom_root_runs.len());
    let root_count = if touched_roots.is_empty() {
        labels
    } else {
        touched_roots.len()
    };
    stats.considered_roots = root_count;
    let mut gate_scratch = eidos_contour::HullDpUnionBboxGateScratch;
    for root_index in 0..root_count {
        let root = if touched_roots.is_empty() {
            root_index
        } else {
            touched_roots[root_index]
        };
        if root >= labels || parent[root] != root {
            continue;
        }
        let root_pixels = pixels[root];
        if root_pixels == 0 {
            continue;
        }
        let bbox = super::roi_frontend_env::RoiBox {
            x0: x0[root].min(width),
            y0: y0[root].min(height),
            x1: x1[root].min(width),
            y1: y1[root].min(height),
        };
        let bbox_width = bbox.x1.saturating_sub(bbox.x0);
        let bbox_height = bbox.y1.saturating_sub(bbox.y0);
        if bbox_width == 0 || bbox_height == 0 {
            continue;
        }
        let bbox_area = bbox_width.saturating_mul(bbox_height);
        let min_side = bbox_width.min(bbox_height).max(1);
        let aspect_x100 = bbox_width.max(bbox_height).saturating_mul(100) / min_side;
        let density_x1000 = root_pixels
            .saturating_mul(1000)
            .checked_div(bbox_area)
            .unwrap_or(0);
        let hull_gate_passes = (config.hull_gate_min_area == 0
            || bbox_area >= config.hull_gate_min_area)
            && (config.hull_gate_max_area == 0 || bbox_area <= config.hull_gate_max_area)
            && (config.hull_gate_min_aspect_x100 == 0
                || aspect_x100 >= config.hull_gate_min_aspect_x100)
            && (config.hull_gate_max_density_x1000 == 0
                || density_x1000 <= config.hull_gate_max_density_x1000)
            && (config.hull_gate_min_density_x1000 == 0
                || density_x1000 >= config.hull_gate_min_density_x1000);
        let boundary_active_passes = bbox_area >= 1024
            && (boundary_config.min_side == 0
                || bbox_width.min(bbox_height) >= boundary_config.min_side);
        let hull_candidate = hull_gate_passes
            && eidos_contour::HullDpUnionBboxGateCleaner::default()
                .evaluate(
                    eidos_contour::HullDpUnionBboxGateCleanArgs {
                        bbox,
                        bbox_area,
                        frame_width: width,
                        frame_height: height,
                    },
                    &mut gate_scratch,
                )
                .passes;
        if !hull_candidate && !boundary_active_passes {
            continue;
        }
        scratch.split_seen[root] = 1;
        scratch.trace_candidate_roots.push(root);
    }
    stats.candidate_roots = scratch.trace_candidate_roots.len();
    if scratch.trace_candidate_roots.is_empty() {
        return false;
    }
    if root_run_heads.len() < labels || root_run_next.len() < stats.input_root_runs {
        return false;
    }

    let no_span = usize::MAX;
    scratch.trace_min_sum.resize(labels, i32::MAX);
    scratch.trace_max_sum.resize(labels, i32::MIN);
    scratch.trace_min_diff.resize(labels, i32::MAX);
    scratch.trace_max_diff.resize(labels, i32::MIN);
    scratch
        .trace_min_sum_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch
        .trace_max_sum_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch
        .trace_min_diff_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch
        .trace_max_diff_point
        .resize(labels, eidos_contour::PointI { x: 0, y: 0 });
    scratch.trace_points_seen.resize(labels, 0);
    scratch.trace_hull_run_heads.resize(labels, no_span);
    scratch.trace_hull_run_tails.resize(labels, no_span);
    scratch.trace_hull_span_counts.resize(labels, 0);
    scratch.trace_hull_run_next.clear();
    scratch.trace_hull_row_spans.clear();

    for root in scratch.trace_candidate_roots.iter().copied() {
        scratch.trace_min_sum[root] = i32::MAX;
        scratch.trace_max_sum[root] = i32::MIN;
        scratch.trace_min_diff[root] = i32::MAX;
        scratch.trace_max_diff[root] = i32::MIN;
        scratch.trace_min_sum_point[root] = eidos_contour::PointI { x: 0, y: 0 };
        scratch.trace_max_sum_point[root] = eidos_contour::PointI { x: 0, y: 0 };
        scratch.trace_min_diff_point[root] = eidos_contour::PointI { x: 0, y: 0 };
        scratch.trace_max_diff_point[root] = eidos_contour::PointI { x: 0, y: 0 };
        scratch.trace_points_seen[root] = 0;
        scratch.trace_hull_run_heads[root] = no_span;
        scratch.trace_hull_run_tails[root] = no_span;
        scratch.trace_hull_span_counts[root] = 0;
    }

    for root in scratch.trace_candidate_roots.iter().copied() {
        let mut root_run_index = root_run_heads[root];
        if root_run_index == no_span {
            return false;
        }
        let mut visited_root_runs = 0usize;
        while root_run_index != no_span {
            visited_root_runs = visited_root_runs.saturating_add(1);
            if visited_root_runs > stats.input_root_runs {
                return false;
            }
            let Some(run) =
                component_root_run_span_at(root_run_index, top_root_runs, bottom_root_runs)
            else {
                return false;
            };
            if run.root != root {
                return false;
            }
            let y = run.y;
            let run_x0 = run.x0;
            let run_x1 = run.x1;
            if run_x0 < run_x1 && y < height {
                stats.reused_root_runs = stats.reused_root_runs.saturating_add(1);
                eidos_contour::update_boundary_extrema_run_slots(
                    y,
                    run_x0,
                    run_x1,
                    height,
                    &mut scratch.trace_min_sum[root],
                    &mut scratch.trace_max_sum[root],
                    &mut scratch.trace_min_diff[root],
                    &mut scratch.trace_max_diff[root],
                    &mut scratch.trace_min_sum_point[root],
                    &mut scratch.trace_max_sum_point[root],
                    &mut scratch.trace_min_diff_point[root],
                    &mut scratch.trace_max_diff_point[root],
                    &mut scratch.trace_points_seen[root],
                );

                let min_x = run_x0 as i32;
                let max_x = run_x1 as i32;
                let tail = scratch.trace_hull_run_tails[root];
                if tail != no_span
                    && tail < scratch.trace_hull_row_spans.len()
                    && scratch.trace_hull_row_spans[tail].y == y
                {
                    let span = &mut scratch.trace_hull_row_spans[tail];
                    span.min_x = span.min_x.min(min_x);
                    span.max_x = span.max_x.max(max_x);
                } else {
                    let span_index = scratch.trace_hull_row_spans.len();
                    scratch
                        .trace_hull_row_spans
                        .push(eidos_contour::HullRowSpanRecord {
                            y,
                            min_x: min_x.min(max_x),
                            max_x: max_x.max(min_x),
                        });
                    scratch.trace_hull_run_next.push(no_span);
                    if scratch.trace_hull_run_heads[root] == no_span {
                        scratch.trace_hull_run_heads[root] = span_index;
                    } else {
                        let previous_tail = scratch.trace_hull_run_tails[root];
                        if previous_tail < scratch.trace_hull_run_next.len() {
                            scratch.trace_hull_run_next[previous_tail] = span_index;
                        }
                    }
                    scratch.trace_hull_run_tails[root] = span_index;
                    scratch.trace_hull_span_counts[root] =
                        scratch.trace_hull_span_counts[root].saturating_add(1);
                }
            }
            if root_run_index >= root_run_next.len() {
                return false;
            }
            root_run_index = root_run_next[root_run_index];
        }
    }
    stats.skipped_root_runs = stats.input_root_runs.saturating_sub(stats.reused_root_runs);
    stats.ready = true;
    true
}

fn candidate_geometry_after_bounds_can_build(
    config: &crate::runtime_env::TraceCurrentLabeledConfig,
) -> bool {
    config.use_prepared_candidate_roots
        && config.hull_only
        && !config.skip_hull_dp
        && !config.active_pregate_enabled
        && !config.skip_hull_when_active
        && !config.build_candidate_roots
        && !config.retain_candidate_roots
}

pub(super) fn prebuild_current_labeled_run_geometry(
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) {
    let labels = scratch.cc_parent.len();
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_extrema_ready = false;
    scratch.mask_cc_bounds_ready = false;
    if labels == 0 {
        eidos_contour::ComponentRunPrebuildEmptyWorkspaceClearCleaner::default().clear(
            eidos_contour::ComponentRunPrebuildEmptyWorkspaceClearCleanArgs {
                touched_roots: &mut scratch.trace_touched_roots,
                hull_run_next: Some(&mut scratch.trace_hull_run_next),
                hull_row_spans: Some(&mut scratch.trace_hull_row_spans),
                root_run_heads: None,
                root_run_tails: None,
                root_run_next: None,
            },
            &mut scratch.component_run_prebuild_empty_workspace_clear,
        );
        return;
    }

    let config = fastedge_direct_rowrun_config();
    let labels_compressed = config.compress_labels;
    eidos_contour::ComponentRunRootRelabelHullGeometryPrebuildCleaner
        .prebuild_with_parts(
            eidos_contour::ComponentRunRootRelabelHullGeometryPrebuildCleanArgs {
                runs: &mut scratch.cc_runs,
                parent: &mut scratch.cc_parent,
                compress_parent: labels_compressed,
                labels_compressed,
                frame_width: width,
                frame_height: height,
                x0: &mut scratch.cc_x0,
                y0: &mut scratch.cc_y0,
                x1: &mut scratch.cc_x1,
                y1: &mut scratch.cc_y1,
                pixels: &mut scratch.cc_pixels,
                touched_roots: &mut scratch.trace_touched_roots,
                min_sum: &mut scratch.trace_min_sum,
                max_sum: &mut scratch.trace_max_sum,
                min_diff: &mut scratch.trace_min_diff,
                max_diff: &mut scratch.trace_max_diff,
                min_sum_point: &mut scratch.trace_min_sum_point,
                max_sum_point: &mut scratch.trace_max_sum_point,
                min_diff_point: &mut scratch.trace_min_diff_point,
                max_diff_point: &mut scratch.trace_max_diff_point,
                points_seen: &mut scratch.trace_points_seen,
                run_heads: &mut scratch.trace_hull_run_heads,
                run_tails: &mut scratch.trace_hull_run_tails,
                span_counts: &mut scratch.trace_hull_span_counts,
                run_next: &mut scratch.trace_hull_run_next,
                row_spans: &mut scratch.trace_hull_row_spans,
            },
            &mut scratch.trace_component_run_root_relabel,
            &mut scratch.boundary_extrema_hull_row_span_run_append,
        )
        .expect("contour root relabel geometry prebuild should accept current fastedge runs");

    scratch.mask_cc_bounds_ready = true;
    scratch.trace_current_geom_ready = true;
    scratch.trace_current_extrema_ready = true;
}

pub(super) fn prebuild_current_labeled_run_chains(
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) {
    let labels = scratch.cc_parent.len();
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_chains_ready = false;
    scratch.trace_current_extrema_ready = false;
    scratch.mask_cc_bounds_ready = false;
    if labels == 0 {
        eidos_contour::ComponentRunPrebuildEmptyWorkspaceClearCleaner::default().clear(
            eidos_contour::ComponentRunPrebuildEmptyWorkspaceClearCleanArgs {
                touched_roots: &mut scratch.trace_touched_roots,
                hull_run_next: None,
                hull_row_spans: None,
                root_run_heads: Some(&mut scratch.trace_root_run_heads),
                root_run_tails: Some(&mut scratch.trace_root_run_tails),
                root_run_next: Some(&mut scratch.trace_root_run_next),
            },
            &mut scratch.component_run_prebuild_empty_workspace_clear,
        );
        return;
    }

    let config = fastedge_direct_rowrun_config();
    let labels_compressed = config.compress_labels;
    let prebuild_extrema = config.prebuild_chain_extrema;
    eidos_contour::ComponentRunRootRelabelChainPrebuildCleaner
        .prebuild_with_parts(
            eidos_contour::ComponentRunRootRelabelChainPrebuildCleanArgs {
                runs: &mut scratch.cc_runs,
                parent: &mut scratch.cc_parent,
                compress_parent: labels_compressed,
                labels_compressed,
                frame_width: width,
                frame_height: height,
                prebuild_extrema,
                x0: &mut scratch.cc_x0,
                y0: &mut scratch.cc_y0,
                x1: &mut scratch.cc_x1,
                y1: &mut scratch.cc_y1,
                pixels: &mut scratch.cc_pixels,
                touched_roots: &mut scratch.trace_touched_roots,
                root_run_heads: &mut scratch.trace_root_run_heads,
                root_run_tails: &mut scratch.trace_root_run_tails,
                root_run_next: &mut scratch.trace_root_run_next,
                min_sum: &mut scratch.trace_min_sum,
                max_sum: &mut scratch.trace_max_sum,
                min_diff: &mut scratch.trace_min_diff,
                max_diff: &mut scratch.trace_max_diff,
                min_sum_point: &mut scratch.trace_min_sum_point,
                max_sum_point: &mut scratch.trace_max_sum_point,
                min_diff_point: &mut scratch.trace_min_diff_point,
                max_diff_point: &mut scratch.trace_max_diff_point,
                points_seen: &mut scratch.trace_points_seen,
                hull_run_heads: &mut scratch.trace_hull_run_heads,
                hull_run_tails: &mut scratch.trace_hull_run_tails,
                hull_span_counts: &mut scratch.trace_hull_span_counts,
                hull_run_next: &mut scratch.trace_hull_run_next,
                hull_row_spans: &mut scratch.trace_hull_row_spans,
            },
            &mut scratch.trace_component_run_root_relabel,
            &mut scratch.boundary_extrema_hull_row_span_run_append,
            &mut scratch.component_run_root_chain_build,
        )
        .expect("contour root relabel chain prebuild should accept current fastedge runs");

    scratch.mask_cc_bounds_ready = true;
    scratch.trace_current_chains_ready = true;
    scratch.mask_cc_run_labels_rooted = true;
    scratch.trace_current_extrema_ready = prebuild_extrema;
}

pub(super) fn fastedge_direct_equal_band_splits_y(
    height: usize,
    scratch: &mut Scratch,
) -> Option<[usize; 3]> {
    let explicit_splits = fastedge_direct_explicit_band_splits_y(height);
    eidos_mask::TraceDualGridDirectCellEqualBandSplitCleaner::<3>::default()
        .split(
            eidos_mask::TraceDualGridDirectCellEqualBandSplitCleanArgs {
                height,
                tile_size: MASK_TILE,
                explicit_splits,
            },
            &mut scratch.trace_dual_grid_direct_cell_equal_split_3,
        )
        .ok()
        .and_then(|report| report.splits)
}

pub(super) fn fastedge_direct_equal_eight_band_splits_y(
    height: usize,
    scratch: &mut Scratch,
) -> Option<[usize; 7]> {
    eidos_mask::TraceDualGridDirectCellEqualBandSplitCleaner::<7>::default()
        .split(
            eidos_mask::TraceDualGridDirectCellEqualBandSplitCleanArgs {
                height,
                tile_size: MASK_TILE,
                explicit_splits: None,
            },
            &mut scratch.trace_dual_grid_direct_cell_equal_split_7,
        )
        .ok()
        .and_then(|report| report.splits)
}

pub(super) fn choose_fastedge_direct_auto_band_splits_y(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    min_dark_pixels: usize,
    min_mixed_cell_range: u8,
) -> Option<[usize; 3]> {
    let width = frame.width;
    let height = frame.height;
    if width == 0 || height == 0 {
        return None;
    }
    let config = fastedge_direct_rowrun_config();
    let base_weight = config.auto_split_base_weight;
    let active_weight = config.auto_split_active_weight;
    let explicit_splits = fastedge_direct_equal_band_splits_y(height, scratch);
    eidos_mask::TraceDualGridDirectCellBandSplitPlanCleaner::<3>::new(
        eidos_mask::TraceDualGridDirectCellBandSplitPlanCleanConfig {
            auto_split: true,
            equal_fallback: true,
            base_weight,
            active_weight,
        },
    )
    .plan(
        eidos_mask::TraceDualGridDirectCellBandSplitPlanCleanArgs {
            gray: frame.gray.as_ref(),
            width,
            height,
            tile_size: MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels,
            min_mixed_cell_range,
            explicit_splits,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
            cell_mins: scratch.cell_mins.as_slice(),
            cell_maxs: scratch.cell_maxs.as_slice(),
        },
        &mut scratch.trace_dual_grid_direct_cell_split_plan_3,
    )
    .ok()
    .and_then(|report| report.splits)
}

pub(super) fn choose_fastedge_direct_auto_split_y(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    min_dark_pixels: usize,
    min_mixed_cell_range: u8,
) -> Option<usize> {
    let width = frame.width;
    let height = frame.height;
    if width == 0 || height == 0 {
        return None;
    }
    let config = fastedge_direct_rowrun_config();
    let base_weight = config.auto_split_base_weight;
    let active_weight = config.auto_split_active_weight;
    eidos_mask::TraceDualGridDirectCellBandSplitPlanCleaner::<1>::new(
        eidos_mask::TraceDualGridDirectCellBandSplitPlanCleanConfig {
            auto_split: true,
            equal_fallback: false,
            base_weight,
            active_weight,
        },
    )
    .plan(
        eidos_mask::TraceDualGridDirectCellBandSplitPlanCleanArgs {
            gray: frame.gray.as_ref(),
            width,
            height,
            tile_size: MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels,
            min_mixed_cell_range,
            explicit_splits: None,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
            cell_mins: scratch.cell_mins.as_slice(),
            cell_maxs: scratch.cell_maxs.as_slice(),
        },
        &mut scratch.trace_dual_grid_direct_cell_split_plan_1,
    )
    .ok()
    .and_then(|report| report.splits.map(|splits| splits[0]))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_fastedge_mask_only_labeled_rowruns_nomask_eight_bands_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    split_ys: [usize; 7],
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let starts = [
        0usize,
        split_ys[0],
        split_ys[1],
        split_ys[2],
        split_ys[3],
        split_ys[4],
        split_ys[5],
        split_ys[6],
    ];
    let ends = [
        split_ys[0],
        split_ys[1],
        split_ys[2],
        split_ys[3],
        split_ys[4],
        split_ys[5],
        split_ys[6],
        height,
    ];
    if starts
        .iter()
        .copied()
        .zip(ends.iter().copied())
        .any(|(start, end)| start >= end || end > height)
    {
        let tuning = direct_mask_run_tuning(MASK_TILE, threshold, min_range);
        return eidos_mask::TraceDualGridThresholdFullLabelCleaner::new(
            eidos_mask::TraceDualGridThresholdFullLabelCleanConfig {
                tile_size: MASK_TILE,
                threshold,
                min_range,
                merge_gap: tuning.run_merge_gap,
                min_dark_pixels: tuning.min_dark_pixels,
                min_mixed_cell_range: tuning.min_mixed_cell_range,
                count_pixels: tuning.count_pixels,
            },
        )
        .apply(
            eidos_mask::TraceDualGridThresholdFullLabelCleanArgs {
                gray: frame.gray.as_ref(),
                width,
                height,
                active_cells: None,
                tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                tile_ranges: scratch.tile_ranges.as_slice(),
                tile_mins: scratch.tile_mins.as_slice(),
                shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                shifted_ranges: scratch.shifted_ranges.as_slice(),
                shifted_mins: scratch.shifted_mins.as_slice(),
                cell_mins: scratch.cell_mins.as_slice(),
                cell_maxs: scratch.cell_maxs.as_slice(),
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                parent: &mut scratch.cc_parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
                runs_ready: &mut scratch.mask_cc_runs_ready,
                labels_ready: &mut scratch.mask_cc_labels_ready,
                labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                bounds_ready: &mut scratch.mask_cc_bounds_ready,
                geom_ready: Some(&mut scratch.trace_current_geom_ready),
                chains_ready: Some(&mut scratch.trace_current_chains_ready),
                extrema_ready: Some(&mut scratch.trace_current_extrema_ready),
            },
            &mut scratch.trace_dual_grid_threshold_full_label_cleanup,
        )
        .expect("dual-grid fast-bounds full labeler should accept cached grids")
        .mask_pixels;
    }

    scratch.mask_cc_run_labels_rooted = false;
    let config = fastedge_direct_rowrun_config();
    let root_run_labels = config.relabel_roots;
    let mut spill_bands: [eidos_mask::TraceLabeledRowrunCleanBand; 7] =
        std::array::from_fn(|_| eidos_mask::TraceLabeledRowrunCleanBand::default());
    let report = eidos_mask::TraceLabeledRowrunEightBandPublishCleaner::default()
        .publish(
            eidos_mask::TraceLabeledRowrunEightBandPublishCleanArgs {
                gray: frame.gray.as_ref(),
                width,
                height,
                split_ys,
                tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                tile_ranges: scratch.tile_ranges.as_slice(),
                tile_mins: scratch.tile_mins.as_slice(),
                shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                shifted_ranges: scratch.shifted_ranges.as_slice(),
                shifted_mins: scratch.shifted_mins.as_slice(),
                cell_mins: scratch.cell_mins.as_slice(),
                cell_maxs: scratch.cell_maxs.as_slice(),
                config: labeled_rowrun_range_config(MASK_TILE, threshold, min_range, false, false),
                compress_labels: config.compress_labels,
                relabel_runs_to_roots: root_run_labels,
                runs: &mut scratch.cc_runs,
                parent: &mut scratch.cc_parent,
                row_offsets: &mut scratch.cc_row_offsets,
                prev_runs: &mut scratch.cc_prev_runs,
                curr_runs: &mut scratch.cc_curr_runs,
                active_cells: &mut scratch.direct_active_cells,
                spill_bands: &mut spill_bands,
            },
            &mut scratch.trace_labeled_rowrun_eight_band_publish,
        )
        .expect("mask eight-band labeled rowrun publisher should accept cached grids");
    let drained_bands = eidos_mask::TraceLabeledRowrunBandSetDrainCleaner::default()
        .drain(
            eidos_mask::TraceLabeledRowrunBandSetDrainCleanArgs {
                bands: &mut spill_bands[..3],
            },
            &mut scratch.trace_labeled_rowrun_band_set_drain,
        )
        .bands;
    let mut drained_bands = drained_bands.into_iter();
    let band_restore = eidos_mask::TraceLabeledRowrunBandRestoreCleaner::default();
    band_restore.restore(
        eidos_mask::TraceLabeledRowrunBandRestoreCleanArgs {
            band: drained_bands
                .next()
                .expect("eight-band publisher should drain first spill band"),
            runs: &mut scratch.trace_runs,
            parent: &mut scratch.seed_parent,
            row_offsets: &mut scratch.trace_row_offsets,
            prev_runs: &mut scratch.cc_fg_prev_runs,
            curr_runs: &mut scratch.cc_fg_curr_runs,
            active_cells: &mut scratch.direct_active_cells_b,
        },
        &mut scratch.trace_labeled_rowrun_band_restore,
    );
    band_restore.restore(
        eidos_mask::TraceLabeledRowrunBandRestoreCleanArgs {
            band: drained_bands
                .next()
                .expect("eight-band publisher should drain second spill band"),
            runs: &mut scratch.direct_band_c_runs,
            parent: &mut scratch.direct_band_c_parent,
            row_offsets: &mut scratch.direct_band_c_row_offsets,
            prev_runs: &mut scratch.direct_band_c_prev_runs,
            curr_runs: &mut scratch.direct_band_c_curr_runs,
            active_cells: &mut scratch.direct_active_cells_c,
        },
        &mut scratch.trace_labeled_rowrun_band_restore,
    );
    band_restore.restore(
        eidos_mask::TraceLabeledRowrunBandRestoreCleanArgs {
            band: drained_bands
                .next()
                .expect("eight-band publisher should drain third spill band"),
            runs: &mut scratch.direct_band_d_runs,
            parent: &mut scratch.direct_band_d_parent,
            row_offsets: &mut scratch.direct_band_d_row_offsets,
            prev_runs: &mut scratch.direct_band_d_prev_runs,
            curr_runs: &mut scratch.direct_band_d_curr_runs,
            active_cells: &mut scratch.direct_active_cells_d,
        },
        &mut scratch.trace_labeled_rowrun_band_restore,
    );
    scratch.mask_cc_run_labels_rooted = root_run_labels;
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_chains_ready = false;
    scratch.trace_current_extrema_ready = false;
    report.mask_pixels
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_fastedge_mask_only_labeled_rowruns_nomask_four_bands_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    split_ys: [usize; 3],
) -> usize {
    let width = frame.width;
    let height = frame.height;
    if !(0 < split_ys[0]
        && split_ys[0] < split_ys[1]
        && split_ys[1] < split_ys[2]
        && split_ys[2] < height)
    {
        let tuning = direct_mask_run_tuning(MASK_TILE, threshold, min_range);
        let mut label_scratch = eidos_mask::TraceDualGridThresholdFullLabelCleanScratch::<
            ComponentRunRecord,
        >::default();
        return eidos_mask::TraceDualGridThresholdFullLabelCleaner::new(
            eidos_mask::TraceDualGridThresholdFullLabelCleanConfig {
                tile_size: MASK_TILE,
                threshold,
                min_range,
                merge_gap: tuning.run_merge_gap,
                min_dark_pixels: tuning.min_dark_pixels,
                min_mixed_cell_range: tuning.min_mixed_cell_range,
                count_pixels: tuning.count_pixels,
            },
        )
        .apply(
            eidos_mask::TraceDualGridThresholdFullLabelCleanArgs {
                gray: frame.gray.as_ref(),
                width,
                height,
                active_cells: None,
                tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                tile_ranges: scratch.tile_ranges.as_slice(),
                tile_mins: scratch.tile_mins.as_slice(),
                shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                shifted_ranges: scratch.shifted_ranges.as_slice(),
                shifted_mins: scratch.shifted_mins.as_slice(),
                cell_mins: scratch.cell_mins.as_slice(),
                cell_maxs: scratch.cell_maxs.as_slice(),
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                parent: &mut scratch.cc_parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
                runs_ready: &mut scratch.mask_cc_runs_ready,
                labels_ready: &mut scratch.mask_cc_labels_ready,
                labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                bounds_ready: &mut scratch.mask_cc_bounds_ready,
                geom_ready: Some(&mut scratch.trace_current_geom_ready),
                chains_ready: Some(&mut scratch.trace_current_chains_ready),
                extrema_ready: Some(&mut scratch.trace_current_extrema_ready),
            },
            &mut label_scratch,
        )
        .expect("dual-grid fast-bounds full labeler should accept cached grids")
        .mask_pixels;
    }

    scratch.mask_cc_run_labels_rooted = false;
    let drained = eidos_mask::TraceLabeledRowrunSideWorkspaceDrainCleaner::default().drain(
        eidos_mask::TraceLabeledRowrunSideWorkspaceDrainCleanArgs {
            side: eidos_mask::TraceLabeledRowrunSideDrainCleanArgs {
                runs: &mut scratch.cc_runs,
                parent: &mut scratch.cc_parent,
                row_offsets: &mut scratch.cc_row_offsets,
                prev_runs: &mut scratch.cc_prev_runs,
                curr_runs: &mut scratch.cc_curr_runs,
                active_cells: &mut scratch.direct_active_cells,
                x0: &mut scratch.cc_x0,
                y0: &mut scratch.cc_y0,
                x1: &mut scratch.cc_x1,
                y1: &mut scratch.cc_y1,
                pixels: &mut scratch.cc_pixels,
            },
            workspace: eidos_mask::TraceComponentRunWorkspaceDrainCleanArgs {
                packed_runs: &mut scratch.trace_fused_runs,
                touched_roots: &mut scratch.trace_touched_roots,
                root_run_heads: &mut scratch.trace_root_run_heads,
                root_run_tails: &mut scratch.trace_root_run_tails,
                root_run_next: &mut scratch.trace_root_run_next,
            },
        },
        &mut scratch.trace_labeled_rowrun_side_workspace_drain,
    );
    let band0 = drained.side;
    let mut band0_runs = band0.runs;
    let mut band0_parent = band0.parent;
    let mut band0_offsets = band0.row_offsets;
    let mut band0_prev = band0.prev_runs;
    let mut band0_curr = band0.curr_runs;
    let mut band0_active = band0.active_cells;
    let mut top_x0 = band0.x0;
    let mut top_y0 = band0.y0;
    let mut top_x1 = band0.x1;
    let mut top_y1 = band0.y1;
    let mut top_pixels = band0.pixels;
    let component_workspace = drained.workspace;
    let mut fused_runs = component_workspace.packed_runs;
    let mut touched_roots = component_workspace.touched_roots;
    let mut root_run_heads = component_workspace.root_run_heads;
    let mut root_run_tails = component_workspace.root_run_tails;
    let mut root_run_next = component_workspace.root_run_next;
    let config = fastedge_direct_rowrun_config();
    let compressed_labels = config.compress_labels;
    let root_run_labels = config.relabel_roots;
    let relabel_bounds = root_run_labels && config.relabel_bounds && !config.post_compact;
    let relabel_chains = relabel_bounds && config.relabel_chains;
    let relabel_geom = relabel_bounds && !relabel_chains && config.relabel_geom;
    let mut spill_bands: [eidos_mask::TraceLabeledRowrunCleanBand; 3] =
        std::array::from_fn(|_| eidos_mask::TraceLabeledRowrunCleanBand::default());
    let publish_report = eidos_mask::TraceLabeledRowrunFourBandPublishCleaner::default()
        .publish(
            eidos_mask::TraceLabeledRowrunFourBandPublishCleanArgs {
                gray: frame.gray.as_ref(),
                width,
                height,
                split_ys,
                tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                tile_ranges: scratch.tile_ranges.as_slice(),
                tile_mins: scratch.tile_mins.as_slice(),
                shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                shifted_ranges: scratch.shifted_ranges.as_slice(),
                shifted_mins: scratch.shifted_mins.as_slice(),
                cell_mins: scratch.cell_mins.as_slice(),
                cell_maxs: scratch.cell_maxs.as_slice(),
                config: labeled_rowrun_range_config(MASK_TILE, threshold, min_range, false, false),
                compress_labels: compressed_labels,
                relabel_runs_to_roots: root_run_labels && !relabel_bounds,
                runs: &mut band0_runs,
                parent: &mut band0_parent,
                row_offsets: &mut band0_offsets,
                prev_runs: &mut band0_prev,
                curr_runs: &mut band0_curr,
                active_cells: &mut band0_active,
                spill_bands: &mut spill_bands,
            },
            &mut scratch.trace_labeled_rowrun_four_band_publish,
        )
        .expect("mask four-band labeled rowrun publisher should accept cached grids");
    let drained_bands = eidos_mask::TraceLabeledRowrunBandSetDrainCleaner::default()
        .drain(
            eidos_mask::TraceLabeledRowrunBandSetDrainCleanArgs {
                bands: &mut spill_bands,
            },
            &mut scratch.trace_labeled_rowrun_band_set_drain,
        )
        .bands;
    let mut drained_bands = drained_bands.into_iter();
    let band1 = drained_bands
        .next()
        .expect("four-band publisher should drain first spill band");
    let band2 = drained_bands
        .next()
        .expect("four-band publisher should drain second spill band");
    let band3 = drained_bands
        .next()
        .expect("four-band publisher should drain third spill band");

    if relabel_bounds {
        let labels = band0_parent.len();
        let bounds_mode = if config.relabel_lazy_bounds {
            eidos_mask::ComponentBoundsPrepareMode::LazyResetTouched
        } else {
            eidos_mask::ComponentBoundsPrepareMode::Full { width, height }
        };
        eidos_contour::ComponentRunRelabelWorkspacePrepareCleaner::new(
            eidos_contour::ComponentRunRelabelWorkspacePrepareCleanConfig {
                prepare_geom: relabel_geom,
                prepare_extrema: false,
                prepare_chains: relabel_chains,
            },
        )
        .prepare(
            eidos_contour::ComponentRunRelabelWorkspacePrepareCleanArgs {
                labels,
                run_capacity: band0_runs.len(),
                bounds_mode: Some(bounds_mode),
                x0: &mut top_x0,
                y0: &mut top_y0,
                x1: &mut top_x1,
                y1: &mut top_y1,
                pixels: &mut top_pixels,
                touched_roots: &mut touched_roots,
                min_sum: &mut scratch.trace_min_sum,
                max_sum: &mut scratch.trace_max_sum,
                min_diff: &mut scratch.trace_min_diff,
                max_diff: &mut scratch.trace_max_diff,
                min_sum_point: &mut scratch.trace_min_sum_point,
                max_sum_point: &mut scratch.trace_max_sum_point,
                min_diff_point: &mut scratch.trace_min_diff_point,
                max_diff_point: &mut scratch.trace_max_diff_point,
                points_seen: &mut scratch.trace_points_seen,
                hull_run_heads: &mut scratch.trace_hull_run_heads,
                hull_run_tails: &mut scratch.trace_hull_run_tails,
                hull_span_counts: &mut scratch.trace_hull_span_counts,
                hull_run_next: &mut scratch.trace_hull_run_next,
                hull_row_spans: &mut scratch.trace_hull_row_spans,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
                root_run_next: &mut root_run_next,
            },
            &mut scratch.component_run_relabel_workspace_prepare,
        );
    }
    if root_run_labels && relabel_bounds {
        if relabel_geom {
            eidos_contour::ComponentRunRelabelBoundsHullSpanCleaner::default()
                .apply_with_parts(
                    eidos_contour::ComponentRunRelabelBoundsHullSpanCleanArgs {
                        runs: &mut band0_runs,
                        label_offset: 0,
                        parent: &band0_parent,
                        labels_compressed: compressed_labels,
                        frame_height: height,
                        x0: &mut top_x0,
                        y0: &mut top_y0,
                        x1: &mut top_x1,
                        y1: &mut top_y1,
                        pixels: &mut top_pixels,
                        touched_roots: &mut touched_roots,
                        min_sum: &mut scratch.trace_min_sum,
                        max_sum: &mut scratch.trace_max_sum,
                        min_diff: &mut scratch.trace_min_diff,
                        max_diff: &mut scratch.trace_max_diff,
                        min_sum_point: &mut scratch.trace_min_sum_point,
                        max_sum_point: &mut scratch.trace_max_sum_point,
                        min_diff_point: &mut scratch.trace_min_diff_point,
                        max_diff_point: &mut scratch.trace_max_diff_point,
                        points_seen: &mut scratch.trace_points_seen,
                        run_heads: &mut scratch.trace_hull_run_heads,
                        run_tails: &mut scratch.trace_hull_run_tails,
                        span_counts: &mut scratch.trace_hull_span_counts,
                        run_next: &mut scratch.trace_hull_run_next,
                        row_spans: &mut scratch.trace_hull_row_spans,
                    },
                    &mut scratch.trace_component_run_relabel_bounds_span_collect,
                    &mut scratch.boundary_extrema_hull_row_span_run_append,
                )
                .expect("component run relabel bounds hull span cleaner should accept band runs");
        } else if relabel_chains {
            eidos_contour::ComponentRunRelabelBoundsHullChainCleaner
                .apply_with_parts(
                    eidos_contour::ComponentRunRelabelBoundsHullChainCleanArgs {
                        runs: &mut band0_runs,
                        label_offset: 0,
                        parent: &band0_parent,
                        labels_compressed: compressed_labels,
                        frame_height: height,
                        x0: &mut top_x0,
                        y0: &mut top_y0,
                        x1: &mut top_x1,
                        y1: &mut top_y1,
                        pixels: &mut top_pixels,
                        touched_roots: &mut touched_roots,
                        run_heads: &mut root_run_heads,
                        run_tails: &mut root_run_tails,
                        span_counts: &mut scratch.trace_hull_span_counts,
                        run_next: &mut root_run_next,
                        row_spans: &mut scratch.trace_hull_row_spans,
                    },
                    &mut scratch.trace_component_run_relabel_bounds_span_collect,
                    &mut scratch.hull_row_span_chain_append_many,
                )
                .expect("component run relabel bounds hull chain cleaner should accept band runs");
        } else {
            eidos_mask::TraceComponentRunRelabelBoundsSpanCleanCollector::default()
                .collect(
                    eidos_mask::TraceComponentRunRelabelBoundsSpanCleanArgs {
                        runs: &mut band0_runs,
                        label_offset: 0,
                        parent: &band0_parent,
                        labels_compressed: compressed_labels,
                        frame_height: height,
                        x0: &mut top_x0,
                        y0: &mut top_y0,
                        x1: &mut top_x1,
                        y1: &mut top_y1,
                        pixels: &mut top_pixels,
                        touched_roots: &mut touched_roots,
                    },
                    &mut scratch.trace_component_run_relabel_bounds_span_collect,
                )
                .expect("component run relabel bounds span collector should accept band runs");
        }
    }
    eidos_mask::TraceComponentRunPostCompactMaybeCleaner::new(
        eidos_mask::TraceComponentRunPostCompactMaybeCleanConfig {
            enabled: config.post_compact,
        },
    )
    .compact(
        eidos_mask::TraceComponentRunPostCompactMaybeCleanArgs {
            runs: &mut band0_runs,
            parent: &band0_parent,
            width,
            height,
            x0: &mut top_x0,
            y0: &mut top_y0,
            x1: &mut top_x1,
            y1: &mut top_y1,
            pixels: &mut top_pixels,
            touched_roots: &mut touched_roots,
            packed_runs: &mut fused_runs,
        },
        &mut scratch.trace_component_run_post_compact_maybe,
    )
    .expect("mask post-compact maybe cleaner should accept band runs");
    scratch.cc_runs = band0_runs;
    scratch.cc_parent = band0_parent;
    scratch.cc_row_offsets = band0_offsets;
    scratch.cc_prev_runs = band0_prev;
    scratch.cc_curr_runs = band0_curr;
    scratch.direct_active_cells = band0_active;
    scratch.cc_x0 = top_x0;
    scratch.cc_y0 = top_y0;
    scratch.cc_x1 = top_x1;
    scratch.cc_y1 = top_y1;
    scratch.cc_pixels = top_pixels;
    let band_restore = eidos_mask::TraceLabeledRowrunBandRestoreCleaner::default();
    band_restore.restore(
        eidos_mask::TraceLabeledRowrunBandRestoreCleanArgs {
            band: band1,
            runs: &mut scratch.trace_runs,
            parent: &mut scratch.seed_parent,
            row_offsets: &mut scratch.trace_row_offsets,
            prev_runs: &mut scratch.cc_fg_prev_runs,
            curr_runs: &mut scratch.cc_fg_curr_runs,
            active_cells: &mut scratch.direct_active_cells_b,
        },
        &mut scratch.trace_labeled_rowrun_band_restore,
    );
    band_restore.restore(
        eidos_mask::TraceLabeledRowrunBandRestoreCleanArgs {
            band: band2,
            runs: &mut scratch.direct_band_c_runs,
            parent: &mut scratch.direct_band_c_parent,
            row_offsets: &mut scratch.direct_band_c_row_offsets,
            prev_runs: &mut scratch.direct_band_c_prev_runs,
            curr_runs: &mut scratch.direct_band_c_curr_runs,
            active_cells: &mut scratch.direct_active_cells_c,
        },
        &mut scratch.trace_labeled_rowrun_band_restore,
    );
    band_restore.restore(
        eidos_mask::TraceLabeledRowrunBandRestoreCleanArgs {
            band: band3,
            runs: &mut scratch.direct_band_d_runs,
            parent: &mut scratch.direct_band_d_parent,
            row_offsets: &mut scratch.direct_band_d_row_offsets,
            prev_runs: &mut scratch.direct_band_d_prev_runs,
            curr_runs: &mut scratch.direct_band_d_curr_runs,
            active_cells: &mut scratch.direct_active_cells_d,
        },
        &mut scratch.trace_labeled_rowrun_band_restore,
    );
    scratch.mask_cc_run_labels_rooted = root_run_labels;
    scratch.trace_fused_runs = fused_runs;
    scratch.trace_touched_roots = touched_roots;
    scratch.trace_root_run_heads = root_run_heads;
    scratch.trace_root_run_tails = root_run_tails;
    scratch.trace_root_run_next = root_run_next;
    let ready_report = eidos_mask::TraceComponentRunReadyStateFinalizeCleaner::new(
        eidos_mask::TraceComponentRunReadyStateFinalizeCleanConfig {
            relabel_geom,
            relabel_extrema: false,
            relabel_chains,
            built_fast_chains: false,
            prebuild_geom: config.prebuild_geom,
            prebuild_chains: config.prebuild_chains,
            skip_geom_extrema_ready: config.geom_skip_extrema_rebuild,
            mark_bounds_ready: relabel_bounds,
        },
    )
    .finalize(
        eidos_mask::TraceComponentRunReadyStateFinalizeCleanArgs {
            geom_ready: &mut scratch.trace_current_geom_ready,
            chains_ready: &mut scratch.trace_current_chains_ready,
            extrema_ready: &mut scratch.trace_current_extrema_ready,
            bounds_ready: &mut scratch.mask_cc_bounds_ready,
        },
        &mut scratch.component_run_ready_state_finalize,
    );
    match ready_report.resolve.prebuild {
        eidos_mask::TraceComponentRunReadyStatePrebuild::Geometry => {
            prebuild_current_labeled_run_geometry(width, height, scratch);
        }
        eidos_mask::TraceComponentRunReadyStatePrebuild::Chains => {
            prebuild_current_labeled_run_chains(width, height, scratch);
        }
        eidos_mask::TraceComponentRunReadyStatePrebuild::None => {}
    }
    publish_report.mask_pixels
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_fastedge_mask_only_labeled_rowruns_nomask_parallel_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    build_bounds: bool,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    scratch.trace_profile_publish_us = 0.0;
    scratch.trace_profile_publish_select_us = 0.0;
    scratch.trace_profile_publish_row_emit_us = 0.0;
    scratch.trace_profile_publish_row_label_us = 0.0;
    scratch.trace_profile_publish_top_us = 0.0;
    scratch.trace_profile_publish_bottom_us = 0.0;
    scratch.trace_profile_publish_top_select_us = 0.0;
    scratch.trace_profile_publish_bottom_select_us = 0.0;
    scratch.trace_profile_publish_top_row_emit_us = 0.0;
    scratch.trace_profile_publish_bottom_row_emit_us = 0.0;
    scratch.trace_profile_publish_top_row_label_us = 0.0;
    scratch.trace_profile_publish_bottom_row_label_us = 0.0;
    scratch.trace_profile_slab_clear_us = 0.0;
    scratch.trace_profile_slab_cell_fill_us = 0.0;
    scratch.trace_profile_slab_bit_read_us = 0.0;
    scratch.trace_profile_slab_run_push_us = 0.0;
    scratch.trace_profile_slab_profile_us = 0.0;
    scratch.trace_profile_slab_cell_fill_unaccounted_us = 0.0;
    scratch.trace_profile_slab_scan_us = 0.0;
    scratch.trace_profile_top_slab_clear_us = 0.0;
    scratch.trace_profile_bottom_slab_clear_us = 0.0;
    scratch.trace_profile_top_slab_cell_fill_us = 0.0;
    scratch.trace_profile_bottom_slab_cell_fill_us = 0.0;
    scratch.trace_profile_top_slab_bit_read_us = 0.0;
    scratch.trace_profile_bottom_slab_bit_read_us = 0.0;
    scratch.trace_profile_top_slab_run_push_us = 0.0;
    scratch.trace_profile_bottom_slab_run_push_us = 0.0;
    scratch.trace_profile_top_slab_profile_us = 0.0;
    scratch.trace_profile_bottom_slab_profile_us = 0.0;
    scratch.trace_profile_top_slab_cell_fill_unaccounted_us = 0.0;
    scratch.trace_profile_bottom_slab_cell_fill_unaccounted_us = 0.0;
    scratch.trace_profile_top_slab_scan_us = 0.0;
    scratch.trace_profile_bottom_slab_scan_us = 0.0;
    scratch.trace_emit_profile = Default::default();
    scratch.trace_profile_join_us = 0.0;
    scratch.trace_profile_workspace_prepare_us = 0.0;
    scratch.trace_profile_relabel_us = 0.0;
    scratch.trace_profile_root_chain_us = 0.0;
    scratch.trace_profile_post_compact_us = 0.0;
    scratch.trace_profile_ready_finalize_us = 0.0;
    scratch.trace_profile_prebuild_us = 0.0;
    scratch.trace_pre_filter_run_count = 0;
    scratch.trace_post_filter_run_count = 0;
    scratch.trace_support_filter_dropped_runs = 0;
    scratch.trace_support_filter_dropped_pixels = 0;
    scratch.trace_same_candidate_rows = 0;
    scratch.trace_same_hit_rows = 0;
    scratch.trace_same_hit_runs = 0;
    scratch.trace_label_new_count = 0;
    scratch.trace_label_union_count = 0;
    scratch.trace_label_find_count = 0;
    scratch.trace_label_root_canonical_hit_count = 0;
    scratch.trace_label_root_full_walk_count = 0;
    scratch.trace_label_previous_scan_count = 0;
    scratch.trace_label_overlap_count = 0;
    scratch.trace_label_bound_update_count = 0;
    scratch.trace_empty_active_band_skip_count = 0;
    scratch.trace_empty_active_row_skip_count = 0;
    scratch.trace_label_event_run_count = 0;
    scratch.trace_label_event_union_count = 0;
    scratch.trace_candidate_geom_broad_runs_avoided = 0;
    scratch.trace_candidate_geom_bounds_runs_scanned = 0;
    scratch.trace_candidate_geom_touched_roots = 0;
    scratch.trace_candidate_geom_considered_roots = 0;
    scratch.trace_candidate_geom_candidate_roots = 0;
    scratch.trace_candidate_geom_input_root_runs = 0;
    scratch.trace_candidate_geom_reused_root_runs = 0;
    scratch.trace_candidate_geom_skipped_root_runs = 0;
    scratch.trace_candidate_geom_fallback_prebuild_skipped = 0;
    scratch.trace_candidate_geom_ready = 0;
    let shift = MASK_TILE / 2;
    let config = fastedge_direct_rowrun_config();
    if full_packed_word_frontend_enabled() && full_packed_word_split_y(frame.height).is_some() {
        return emit_full_packed_word_frontend(frame, scratch, threshold, min_range);
    }
    #[cfg(feature = "threshold-substage-timing")]
    probe_full_packed_word_frontend(frame, scratch, threshold, min_range);
    let profile_candidate_geom = candidate_geom_profile_enabled();
    scratch.mask_cc_run_labels_rooted = false;
    let lean_bounds = !build_bounds && config.lean_bounds;
    let effective_build_bounds = build_bounds || lean_bounds;
    let min_dark_pixels = config.cell_min_dark;
    let min_mixed_cell_range = config.mixed_cell_min_range;
    let split_den = config.split_den;
    let split_num = config.split_num.min(split_den);
    let requested_split = height.saturating_mul(split_num) / split_den;
    let fixed_split_y = (requested_split / shift) * shift;
    let split_y = if config.auto_split && min_dark_pixels == 0 {
        choose_fastedge_direct_auto_split_y(
            frame,
            scratch,
            threshold,
            min_range,
            min_dark_pixels,
            min_mixed_cell_range,
        )
        .unwrap_or(fixed_split_y)
    } else {
        fixed_split_y
    };
    if split_y == 0 || split_y >= height {
        let workspace = eidos_mask::TraceFullLabelFallbackWorkspacePrepareCleaner::default()
            .prepare(
                eidos_mask::TraceFullLabelFallbackWorkspacePrepareCleanArgs {
                    post_compact: config.post_compact,
                    inline_fused_runs: config.inline_fused_runs,
                    trace_use_post_compact_runs: config.trace_use_post_compact_runs,
                    frame_width: width,
                    frame_height: height,
                    run_count: scratch.cc_runs.len(),
                    parent: scratch.cc_parent.as_slice(),
                    pixels: scratch.cc_pixels.as_slice(),
                    touched_roots: &mut scratch.trace_touched_roots,
                    packed_runs: &mut scratch.trace_fused_runs,
                },
                &mut scratch.trace_full_label_fallback_workspace_prepare,
            );
        let relabel_roots = config.relabel_roots;
        let relabel_bounds = relabel_roots
            && config.relabel_bounds
            && !effective_build_bounds
            && !config.post_compact;
        let pixels = eidos_mask::TraceFullLabelRootRelabelCleaner::new(
            eidos_mask::TraceFullLabelRootRelabelCleanConfig {
                threshold: direct_mask_run_tuning(MASK_TILE, threshold, min_range)
                    .direct_run_params(),
                build_bounds: effective_build_bounds,
                relabel_roots,
                relabel_bounds,
                post_compact: config.post_compact,
            },
        )
        .emit(
            eidos_mask::TraceFullLabelRootRelabelCleanArgs {
                gray: frame.gray.as_ref(),
                width,
                height,
                tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                tile_ranges: scratch.tile_ranges.as_slice(),
                tile_mins: scratch.tile_mins.as_slice(),
                shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                shifted_ranges: scratch.shifted_ranges.as_slice(),
                shifted_mins: scratch.shifted_mins.as_slice(),
                cell_mins: scratch.cell_mins.as_slice(),
                cell_maxs: scratch.cell_maxs.as_slice(),
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                parent: &mut scratch.cc_parent,
                x0: &mut scratch.cc_x0,
                y0: &mut scratch.cc_y0,
                x1: &mut scratch.cc_x1,
                y1: &mut scratch.cc_y1,
                pixels: &mut scratch.cc_pixels,
                touched_roots: &mut scratch.trace_touched_roots,
                packed_runs: workspace
                    .inline_fused_runs
                    .then_some(&mut scratch.trace_fused_runs),
                runs_ready: &mut scratch.mask_cc_runs_ready,
                labels_ready: &mut scratch.mask_cc_labels_ready,
                labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                bounds_ready: &mut scratch.mask_cc_bounds_ready,
                geom_ready: Some(&mut scratch.trace_current_geom_ready),
                chains_ready: Some(&mut scratch.trace_current_chains_ready),
                extrema_ready: Some(&mut scratch.trace_current_extrema_ready),
            },
            &mut scratch.trace_full_label_root_relabel,
        )
        .expect("dual-grid fast-bounds full labeler should accept cached grids")
        .mask_pixels;
        if config.prebuild_geom {
            prebuild_current_labeled_run_geometry(width, height, scratch);
        } else if config.prebuild_chains {
            prebuild_current_labeled_run_chains(width, height, scratch);
        } else {
            scratch.trace_current_geom_ready = false;
            scratch.trace_current_chains_ready = false;
            scratch.trace_current_extrema_ready = false;
        }
        return pixels;
    }

    let cell_keep = if config.cell_gate {
        let _ = eidos_mask::TraceDualGridDirectCellGateCleaner::new(
            eidos_mask::TraceDualGridDirectCellGateCleanConfig {
                min_box_area: config.cell_gate_min_bbox_area,
                min_component_cells: config.cell_gate_min_component_cells,
                min_fill_x1000: config.cell_gate_min_fill_x1000,
                max_aspect_x100: config.cell_gate_max_aspect_x100,
                halo_cells: config.cell_gate_halo_cells,
                min_dark_pixels,
                min_mixed_cell_range,
            },
        )
        .apply(
            eidos_mask::TraceDualGridDirectCellGateCleanArgs {
                gray: frame.gray.as_ref(),
                keep_cells: &mut scratch.tree_seed,
                width,
                height,
                tile_size: MASK_TILE,
                threshold,
                min_range,
                tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                tile_ranges: scratch.tile_ranges.as_slice(),
                tile_mins: scratch.tile_mins.as_slice(),
                shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                shifted_ranges: scratch.shifted_ranges.as_slice(),
                shifted_mins: scratch.shifted_mins.as_slice(),
                cell_mins: scratch.cell_mins.as_slice(),
                cell_maxs: scratch.cell_maxs.as_slice(),
            },
            &mut scratch.trace_dual_grid_direct_cell_gate_cleanup,
        )
        .expect("dual-grid direct cell gate should accept fastedge cached grids");
        eidos_mask::TraceDualGridCellKeepDrainCleaner::default()
            .drain(
                eidos_mask::TraceDualGridCellKeepDrainCleanArgs {
                    keep_cells: &mut scratch.tree_seed,
                },
                &mut eidos_mask::TraceDualGridCellKeepDrainScratch,
            )
            .keep_cells
    } else {
        Vec::new()
    };
    let cell_keep_slice = if cell_keep.is_empty() {
        None
    } else {
        Some(cell_keep.as_slice())
    };
    if config.split_bands >= 8
        && !build_bounds
        && cell_keep_slice.is_none()
        && let Some(split_ys) = fastedge_direct_equal_eight_band_splits_y(height, scratch)
    {
        scratch.tree_seed = cell_keep;
        return emit_fastedge_mask_only_labeled_rowruns_nomask_eight_bands_from_cached_grids(
            frame, scratch, threshold, min_range, split_ys,
        );
    }
    if config.split_bands >= 4 && !build_bounds && cell_keep_slice.is_none() {
        let split_ys = if config.auto_split && min_dark_pixels == 0 {
            choose_fastedge_direct_auto_band_splits_y(
                frame,
                scratch,
                threshold,
                min_range,
                min_dark_pixels,
                min_mixed_cell_range,
            )
        } else {
            fastedge_direct_equal_band_splits_y(height, scratch)
        };
        if let Some(split_ys) = split_ys {
            scratch.tree_seed = cell_keep;
            return emit_fastedge_mask_only_labeled_rowruns_nomask_four_bands_from_cached_grids(
                frame, scratch, threshold, min_range, split_ys,
            );
        }
    }

    let drained = eidos_mask::TraceLabeledRowrunSidePairWorkspaceDrainCleaner::default().drain(
        eidos_mask::TraceLabeledRowrunSidePairWorkspaceDrainCleanArgs {
            sides: eidos_mask::TraceLabeledRowrunSidePairDrainCleanArgs {
                top: eidos_mask::TraceLabeledRowrunSideDrainCleanArgs {
                    runs: &mut scratch.cc_runs,
                    parent: &mut scratch.cc_parent,
                    row_offsets: &mut scratch.cc_row_offsets,
                    prev_runs: &mut scratch.cc_prev_runs,
                    curr_runs: &mut scratch.cc_curr_runs,
                    active_cells: &mut scratch.direct_active_cells,
                    x0: &mut scratch.cc_x0,
                    y0: &mut scratch.cc_y0,
                    x1: &mut scratch.cc_x1,
                    y1: &mut scratch.cc_y1,
                    pixels: &mut scratch.cc_pixels,
                },
                bottom: eidos_mask::TraceLabeledRowrunSideDrainCleanArgs {
                    runs: &mut scratch.trace_runs,
                    parent: &mut scratch.seed_parent,
                    row_offsets: &mut scratch.trace_row_offsets,
                    prev_runs: &mut scratch.cc_fg_prev_runs,
                    curr_runs: &mut scratch.cc_fg_curr_runs,
                    active_cells: &mut scratch.direct_active_cells_b,
                    x0: &mut scratch.seed_x0,
                    y0: &mut scratch.seed_y0,
                    x1: &mut scratch.seed_x1,
                    y1: &mut scratch.seed_y1,
                    pixels: &mut scratch.seed_pixels,
                },
            },
            workspace: eidos_mask::TraceComponentRunWorkspaceDrainCleanArgs {
                packed_runs: &mut scratch.trace_fused_runs,
                touched_roots: &mut scratch.trace_touched_roots,
                root_run_heads: &mut scratch.trace_root_run_heads,
                root_run_tails: &mut scratch.trace_root_run_tails,
                root_run_next: &mut scratch.trace_root_run_next,
            },
        },
        &mut scratch.trace_labeled_rowrun_side_pair_workspace_drain,
    );
    let top = drained.sides.top;
    let bottom = drained.sides.bottom;
    let mut top_runs = top.runs;
    let mut bottom_runs = bottom.runs;
    let mut top_parent = top.parent;
    let mut bottom_parent = bottom.parent;
    let mut top_offsets = top.row_offsets;
    let mut bottom_offsets = bottom.row_offsets;
    let mut top_prev = top.prev_runs;
    let mut top_curr = top.curr_runs;
    let mut bottom_prev = bottom.prev_runs;
    let mut bottom_curr = bottom.curr_runs;
    let mut top_active_cells = top.active_cells;
    let mut bottom_active_cells = bottom.active_cells;
    let mut top_x0 = top.x0;
    let mut top_y0 = top.y0;
    let mut top_x1 = top.x1;
    let mut top_y1 = top.y1;
    let mut top_pixels = top.pixels;
    let mut bottom_x0 = bottom.x0;
    let mut bottom_y0 = bottom.y0;
    let mut bottom_x1 = bottom.x1;
    let mut bottom_y1 = bottom.y1;
    let mut bottom_pixels = bottom.pixels;
    let component_workspace = drained.workspace;
    let mut fused_runs = component_workspace.packed_runs;
    let mut touched_roots = component_workspace.touched_roots;
    let mut root_run_heads = component_workspace.root_run_heads;
    let mut root_run_tails = component_workspace.root_run_tails;
    let mut root_run_next = component_workspace.root_run_next;
    let tile_backgrounds = scratch.tile_backgrounds.as_slice();
    let tile_ranges = scratch.tile_ranges.as_slice();
    let tile_mins = scratch.tile_mins.as_slice();
    let shifted_backgrounds = scratch.shifted_backgrounds.as_slice();
    let shifted_ranges = scratch.shifted_ranges.as_slice();
    let shifted_mins = scratch.shifted_mins.as_slice();
    let cell_mins = scratch.cell_mins.as_slice();
    let cell_maxs = scratch.cell_maxs.as_slice();

    let trace_publish_start = Instant::now();
    let range_report = eidos_mask::TraceLabeledRowrunTwoRangePublishCleaner::default()
        .publish(
            eidos_mask::TraceLabeledRowrunTwoRangePublishCleanArgs {
                gray: frame.gray.as_ref(),
                width,
                height,
                split_y,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                cell_mins,
                cell_maxs,
                cell_keep: cell_keep_slice,
                config: labeled_rowrun_range_config(
                    MASK_TILE,
                    threshold,
                    min_range,
                    effective_build_bounds,
                    cell_keep_slice.is_some(),
                ),
                top_runs: &mut top_runs,
                top_parent: &mut top_parent,
                top_x0: &mut top_x0,
                top_y0: &mut top_y0,
                top_x1: &mut top_x1,
                top_y1: &mut top_y1,
                top_pixels: &mut top_pixels,
                top_row_offsets: &mut top_offsets,
                top_prev_runs: &mut top_prev,
                top_curr_runs: &mut top_curr,
                top_active_cells: &mut top_active_cells,
                bottom_runs: &mut bottom_runs,
                bottom_parent: &mut bottom_parent,
                bottom_x0: &mut bottom_x0,
                bottom_y0: &mut bottom_y0,
                bottom_x1: &mut bottom_x1,
                bottom_y1: &mut bottom_y1,
                bottom_pixels: &mut bottom_pixels,
                bottom_row_offsets: &mut bottom_offsets,
                bottom_prev_runs: &mut bottom_prev,
                bottom_curr_runs: &mut bottom_curr,
                bottom_active_cells: &mut bottom_active_cells,
            },
            &mut scratch.trace_labeled_rowrun_two_range_publish,
        )
        .expect("mask labeled rowrun two-range publisher should accept split inputs");
    scratch.trace_profile_publish_us = elapsed_us(trace_publish_start);
    scratch.trace_profile_publish_select_us = range_report.select_us;
    scratch.trace_profile_publish_row_emit_us = range_report.row_emit_us;
    scratch.trace_profile_publish_row_label_us = range_report.row_label_us;
    scratch.trace_profile_publish_top_us = range_report.top_publish_us;
    scratch.trace_profile_publish_bottom_us = range_report.bottom_publish_us;
    scratch.trace_profile_publish_top_select_us = range_report.top_select_us;
    scratch.trace_profile_publish_bottom_select_us = range_report.bottom_select_us;
    scratch.trace_profile_publish_top_row_emit_us = range_report.top_row_emit_us;
    scratch.trace_profile_publish_bottom_row_emit_us = range_report.bottom_row_emit_us;
    scratch.trace_profile_publish_top_row_label_us = range_report.top_row_label_us;
    scratch.trace_profile_publish_bottom_row_label_us = range_report.bottom_row_label_us;
    scratch.trace_profile_slab_clear_us = range_report.slab_clear_us;
    scratch.trace_profile_slab_cell_fill_us = range_report.slab_cell_fill_us;
    scratch.trace_profile_slab_bit_read_us = range_report.slab_bit_read_us;
    scratch.trace_profile_slab_run_push_us = range_report.slab_run_push_us;
    scratch.trace_profile_slab_profile_us = range_report.slab_profile_us;
    scratch.trace_profile_slab_cell_fill_unaccounted_us =
        range_report.slab_cell_fill_unaccounted_us;
    scratch.trace_profile_slab_scan_us = range_report.slab_scan_us;
    scratch.trace_profile_top_slab_clear_us = range_report.top_slab_clear_us;
    scratch.trace_profile_bottom_slab_clear_us = range_report.bottom_slab_clear_us;
    scratch.trace_profile_top_slab_cell_fill_us = range_report.top_slab_cell_fill_us;
    scratch.trace_profile_bottom_slab_cell_fill_us = range_report.bottom_slab_cell_fill_us;
    scratch.trace_profile_top_slab_bit_read_us = range_report.top_slab_bit_read_us;
    scratch.trace_profile_bottom_slab_bit_read_us = range_report.bottom_slab_bit_read_us;
    scratch.trace_profile_top_slab_run_push_us = range_report.top_slab_run_push_us;
    scratch.trace_profile_bottom_slab_run_push_us = range_report.bottom_slab_run_push_us;
    scratch.trace_profile_top_slab_profile_us = range_report.top_slab_profile_us;
    scratch.trace_profile_bottom_slab_profile_us = range_report.bottom_slab_profile_us;
    scratch.trace_profile_top_slab_cell_fill_unaccounted_us =
        range_report.top_slab_cell_fill_unaccounted_us;
    scratch.trace_profile_bottom_slab_cell_fill_unaccounted_us =
        range_report.bottom_slab_cell_fill_unaccounted_us;
    scratch.trace_profile_top_slab_scan_us = range_report.top_slab_scan_us;
    scratch.trace_profile_bottom_slab_scan_us = range_report.bottom_slab_scan_us;
    scratch.trace_emit_profile = range_report.emit_profile;
    if scratch.trace_emit_profile.active_cells == 0 && range_report.active_cell_count > 0 {
        scratch.trace_emit_profile.active_cells = range_report.active_cell_count;
        scratch.trace_emit_profile.full_cells = range_report.full_cell_count;
        scratch.trace_emit_profile.partial_cells = range_report.partial_cell_count;
    }
    scratch.trace_label_event_run_count = 0;
    scratch.trace_label_event_union_count = 0;
    let top_mask_pixels = range_report.top_mask_pixels;
    let bottom_mask_pixels = range_report.bottom_mask_pixels;
    scratch.trace_pre_filter_run_count = range_report
        .top_pre_filter_run_count
        .saturating_add(range_report.bottom_pre_filter_run_count);
    scratch.trace_post_filter_run_count = range_report
        .top_post_filter_run_count
        .saturating_add(range_report.bottom_post_filter_run_count);
    scratch.trace_support_filter_dropped_runs = range_report.support_filter_dropped_runs;
    scratch.trace_support_filter_dropped_pixels = range_report.support_filter_dropped_pixels;
    scratch.trace_same_candidate_rows = range_report.same_candidate_rows;
    scratch.trace_same_hit_rows = range_report.same_hit_rows;
    scratch.trace_same_hit_runs = range_report.same_hit_runs;
    scratch.trace_label_new_count = range_report.label_new_count;
    scratch.trace_label_union_count = range_report.label_union_count;
    scratch.trace_label_find_count = range_report.label_find_count;
    scratch.trace_label_previous_scan_count = range_report.label_previous_scan_count;
    scratch.trace_label_overlap_count = range_report.label_overlap_count;
    scratch.trace_label_bound_update_count = range_report.label_bound_update_count;
    scratch.trace_empty_active_band_skip_count = range_report.empty_active_band_skip_count;
    scratch.trace_empty_active_row_skip_count = range_report.empty_active_row_skip_count;
    let root_run_labels = config.relabel_roots;
    let compressed_labels = config.compress_labels;
    let relabel_bounds =
        root_run_labels && config.relabel_bounds && !effective_build_bounds && !config.post_compact;
    let relabel_chains = relabel_bounds && config.relabel_chains;
    let candidate_geom_after_bounds =
        relabel_bounds && !relabel_chains && config.candidate_geom_after_bounds;
    let relabel_geom = relabel_bounds && !relabel_chains && config.relabel_geom;
    let relabel_extrema =
        relabel_bounds && !relabel_chains && !relabel_geom && config.relabel_extrema;
    let defer_bottom_label_offset = config.defer_bottom_label_offset
        && root_run_labels
        && relabel_bounds
        && compressed_labels
        && !relabel_chains
        && !relabel_geom
        && !relabel_extrema;
    let two_range_online_geom_sidecar = two_range_online_geom_sidecar_enabled()
        && root_run_labels
        && relabel_bounds
        && relabel_geom
        && !relabel_chains
        && compressed_labels
        && config.relabel_fast_bounds
        && config.defer_bottom_label_offset;
    let two_range_online_geom_ready =
        two_range_online_geom_sidecar && two_range_online_geom_trust_enabled();
    let join_defer_bottom_label_offset = defer_bottom_label_offset || two_range_online_geom_ready;

    let trace_join_start = Instant::now();
    if two_range_online_geom_sidecar {
        reset_two_range_online_geom_sidecar(scratch);
        append_top_runs_to_two_range_online_geom_sidecar(
            width,
            height,
            top_runs.as_slice(),
            top_parent.as_slice(),
            scratch,
        );
    }
    let join_args = eidos_mask::TraceLabeledRowrunTwoRangeJoinCleanArgs {
        split_y,
        height,
        defer_bottom_label_offset: join_defer_bottom_label_offset,
        build_bounds: effective_build_bounds,
        compress_labels: compressed_labels,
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
    };
    let join_report = if two_range_online_geom_sidecar {
        let cleaner = eidos_contour::ComponentRunRootGeometrySidecarCleaner::default();
        let mut sidecar_scratch =
            eidos_contour::ComponentRunRootGeometrySidecarCleanScratch::default();
        let mut sidecar = TwoRangeOnlineGeomSidecarSink {
            frame_width: width,
            frame_height: height,
            no_span: usize::MAX,
            cleaner: &cleaner,
            min_sum: &mut scratch.trace_min_sum,
            max_sum: &mut scratch.trace_max_sum,
            min_diff: &mut scratch.trace_min_diff,
            max_diff: &mut scratch.trace_max_diff,
            min_sum_point: &mut scratch.trace_min_sum_point,
            max_sum_point: &mut scratch.trace_max_sum_point,
            min_diff_point: &mut scratch.trace_min_diff_point,
            max_diff_point: &mut scratch.trace_max_diff_point,
            points_seen: &mut scratch.trace_points_seen,
            run_heads: &mut scratch.trace_hull_run_heads,
            run_tails: &mut scratch.trace_hull_run_tails,
            span_counts: &mut scratch.trace_hull_span_counts,
            run_next: &mut scratch.trace_hull_run_next,
            row_spans: &mut scratch.trace_hull_row_spans,
            scratch: &mut sidecar_scratch,
        };
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::default().join_with_events(
            join_args,
            &mut scratch.trace_labeled_rowrun_two_range_join,
            &mut sidecar,
        )
    } else {
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::default()
            .join(join_args, &mut scratch.trace_labeled_rowrun_two_range_join)
    }
    .expect("mask two-range labeled rowrun joiner should accept split run sets");
    scratch.trace_profile_join_us = elapsed_us(trace_join_start);
    let top_run_len = join_report.top_run_len_before_join;
    let top_label_len = join_report.top_label_len_before_join;
    let mut candidate_geom_ready = false;
    let mut candidate_geom_stats = CandidateGeometryReuseStats::default();
    {
        let inline_fused_runs = config.inline_fused_runs
            && config.trace_use_post_compact_runs
            && root_run_labels
            && relabel_bounds
            && !relabel_chains
            && !relabel_geom
            && !relabel_extrema
            && width <= u16::MAX as usize
            && height <= u16::MAX as usize;
        let relabel_run_len = top_runs.len();
        let skip_bounds_prefill = config.relabel_skip_bounds_prefill
            && root_run_labels
            && compressed_labels
            && config.relabel_fast_bounds
            && !relabel_chains
            && !relabel_geom
            && !relabel_extrema;
        let trace_workspace_prepare_start = Instant::now();
        eidos_mask::TraceComponentRunPackedWorkspacePrepareCleaner::new(
            eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanConfig {
                refresh_touched_roots: false,
                refresh_build_from_bounds: false,
                refresh_reuse_existing: false,
                reserve_for_target: inline_fused_runs,
                clear_when_not_reserving: config.inline_fused_runs,
            },
        )
        .prepare(
            eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanArgs {
                parent: &[],
                pixels: &[],
                touched_roots: &mut scratch.trace_touched_roots,
                target_run_count: relabel_run_len,
                packed_runs: &mut fused_runs,
            },
            &mut scratch.trace_component_run_packed_workspace_prepare,
        );
        scratch.trace_profile_workspace_prepare_us = elapsed_us(trace_workspace_prepare_start);
        let trace_relabel_start = Instant::now();
        if relabel_bounds {
            let labels = top_parent.len();
            let bounds_prepare_mode = if config.relabel_lazy_bounds {
                eidos_mask::ComponentBoundsPrepareMode::LazyResetTouched
            } else if skip_bounds_prefill {
                eidos_mask::ComponentBoundsPrepareMode::Zeroed
            } else {
                eidos_mask::ComponentBoundsPrepareMode::Full { width, height }
            };
            eidos_contour::ComponentRunRelabelWorkspacePrepareCleaner::new(
                eidos_contour::ComponentRunRelabelWorkspacePrepareCleanConfig {
                    prepare_geom: relabel_geom && !two_range_online_geom_ready,
                    prepare_extrema: relabel_extrema && !two_range_online_geom_ready,
                    prepare_chains: relabel_chains,
                },
            )
            .prepare(
                eidos_contour::ComponentRunRelabelWorkspacePrepareCleanArgs {
                    labels,
                    run_capacity: top_runs.len(),
                    bounds_mode: Some(bounds_prepare_mode),
                    x0: &mut top_x0,
                    y0: &mut top_y0,
                    x1: &mut top_x1,
                    y1: &mut top_y1,
                    pixels: &mut top_pixels,
                    touched_roots: &mut touched_roots,
                    min_sum: &mut scratch.trace_min_sum,
                    max_sum: &mut scratch.trace_max_sum,
                    min_diff: &mut scratch.trace_min_diff,
                    max_diff: &mut scratch.trace_max_diff,
                    min_sum_point: &mut scratch.trace_min_sum_point,
                    max_sum_point: &mut scratch.trace_max_sum_point,
                    min_diff_point: &mut scratch.trace_min_diff_point,
                    max_diff_point: &mut scratch.trace_max_diff_point,
                    points_seen: &mut scratch.trace_points_seen,
                    hull_run_heads: &mut scratch.trace_hull_run_heads,
                    hull_run_tails: &mut scratch.trace_hull_run_tails,
                    hull_span_counts: &mut scratch.trace_hull_span_counts,
                    hull_run_next: &mut scratch.trace_hull_run_next,
                    hull_row_spans: &mut scratch.trace_hull_row_spans,
                    root_run_heads: &mut root_run_heads,
                    root_run_tails: &mut root_run_tails,
                    root_run_next: &mut root_run_next,
                },
                &mut scratch.component_run_relabel_workspace_prepare,
            );
        }
        if root_run_labels
            && relabel_bounds
            && compressed_labels
            && !relabel_chains
            && config.relabel_fast_bounds
        {
            let specialized_relabel_geom = relabel_geom && config.relabel_geom_specialized;
            let defer_relabel_extrema =
                specialized_relabel_geom && config.relabel_geom_defer_extrema;
            if two_range_online_geom_ready {
                eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleaner::new(
                    eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig {
                        skip_bottom_bounds_prefill: skip_bounds_prefill,
                    },
                )
                .relabel(
                    eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleanArgs {
                        runs: top_runs.as_mut_slice(),
                        top_run_len,
                        top_label_len,
                        parent: top_parent.as_slice(),
                        width,
                        height,
                        top_x0: &mut top_x0,
                        top_y0: &mut top_y0,
                        top_x1: &mut top_x1,
                        top_y1: &mut top_y1,
                        top_pixels: &mut top_pixels,
                        top_touched_roots: &mut touched_roots,
                        bottom_x0: &mut bottom_x0,
                        bottom_y0: &mut bottom_y0,
                        bottom_x1: &mut bottom_x1,
                        bottom_y1: &mut bottom_y1,
                        bottom_pixels: &mut bottom_pixels,
                        bottom_touched_roots: &mut scratch.direct_active_indices_b,
                    },
                    &mut scratch.trace_two_range_fast_bounds_relabel_bottom_drain,
                )
                .expect("two-range sidecar fast bounds relabel should accept fastedge runs");
                finish_two_range_online_geom_sidecar(
                    width,
                    height,
                    top_parent.as_slice(),
                    scratch,
                    &mut touched_roots,
                );
            } else if candidate_geom_after_bounds
                && (!candidate_geom_preflight_enabled()
                    || candidate_geometry_after_bounds_can_build(trace_current_labeled_config()))
            {
                candidate_geom_stats.bounds_runs_scanned = top_runs.len();
                scratch.trace_candidate_geom_top_root_runs.clear();
                scratch.trace_candidate_geom_bottom_root_runs.clear();
                let mut root_run_relabel_scratch =
                    eidos_mask::TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanScratch::default(
                    );
                eidos_mask::TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleaner::new(
                    eidos_mask::TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanConfig {
                        skip_bottom_bounds_prefill: skip_bounds_prefill,
                    },
                )
                .relabel(
                    eidos_mask::TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanArgs {
                        runs: top_runs.as_mut_slice(),
                        top_run_len,
                        bottom_label_offset: if defer_bottom_label_offset {
                            top_label_len
                        } else {
                            0
                        },
                        parent: top_parent.as_slice(),
                        width,
                        height,
                        top_x0: &mut top_x0,
                        top_y0: &mut top_y0,
                        top_x1: &mut top_x1,
                        top_y1: &mut top_y1,
                        top_pixels: &mut top_pixels,
                        top_touched_roots: &mut touched_roots,
                        top_root_runs: &mut scratch.trace_candidate_geom_top_root_runs,
                        bottom_x0: &mut bottom_x0,
                        bottom_y0: &mut bottom_y0,
                        bottom_x1: &mut bottom_x1,
                        bottom_y1: &mut bottom_y1,
                        bottom_pixels: &mut bottom_pixels,
                        bottom_touched_roots: &mut scratch.direct_active_indices_b,
                        bottom_root_runs: &mut scratch.trace_candidate_geom_bottom_root_runs,
                        root_run_heads: &mut root_run_heads,
                        root_run_tails: &mut root_run_tails,
                        root_run_next: &mut root_run_next,
                    },
                    &mut root_run_relabel_scratch,
                )
                .expect("candidate fast bounds root-run relabel should accept fastedge runs");
                let candidate_top_root_runs =
                    std::mem::take(&mut scratch.trace_candidate_geom_top_root_runs);
                let candidate_bottom_root_runs =
                    std::mem::take(&mut scratch.trace_candidate_geom_bottom_root_runs);
                candidate_geom_ready = build_candidate_geometry_after_bounds(
                    width,
                    height,
                    candidate_top_root_runs.as_slice(),
                    candidate_bottom_root_runs.as_slice(),
                    root_run_heads.as_slice(),
                    root_run_next.as_slice(),
                    top_parent.as_slice(),
                    top_x0.as_slice(),
                    top_y0.as_slice(),
                    top_x1.as_slice(),
                    top_y1.as_slice(),
                    top_pixels.as_slice(),
                    touched_roots.as_slice(),
                    scratch,
                    &mut candidate_geom_stats,
                );
                if candidate_geom_ready {
                    candidate_geom_stats.broad_geom_runs_avoided = relabel_run_len;
                }
                scratch.trace_candidate_geom_top_root_runs = candidate_top_root_runs;
                scratch.trace_candidate_geom_bottom_root_runs = candidate_bottom_root_runs;
                root_run_heads.clear();
                root_run_tails.clear();
                root_run_next.clear();
            }
            if !candidate_geom_ready && !two_range_online_geom_ready {
                if defer_bottom_label_offset
                    && !inline_fused_runs
                    && !relabel_geom
                    && !relabel_extrema
                    && config.par_relabel_fast_bounds
                {
                    eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleaner::new(
                        eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig {
                            skip_bottom_bounds_prefill: skip_bounds_prefill,
                        },
                    )
                    .relabel(
                        eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleanArgs {
                            runs: top_runs.as_mut_slice(),
                            top_run_len,
                            top_label_len,
                            parent: top_parent.as_slice(),
                            width,
                            height,
                            top_x0: &mut top_x0,
                            top_y0: &mut top_y0,
                            top_x1: &mut top_x1,
                            top_y1: &mut top_y1,
                            top_pixels: &mut top_pixels,
                            top_touched_roots: &mut touched_roots,
                            bottom_x0: &mut bottom_x0,
                            bottom_y0: &mut bottom_y0,
                            bottom_x1: &mut bottom_x1,
                            bottom_y1: &mut bottom_y1,
                            bottom_pixels: &mut bottom_pixels,
                            bottom_touched_roots: &mut scratch.direct_active_indices_b,
                        },
                        &mut scratch.trace_two_range_fast_bounds_relabel_bottom_drain,
                    )
                    .expect(
                        "two-range fast bounds relabel bottom-drain should accept fastedge runs",
                    );
                } else if specialized_relabel_geom {
                    if defer_relabel_extrema
                        && config.relabel_geom_unchecked
                        && config.par_relabel_geom
                        && top_run_len > 0
                        && top_run_len < top_runs.len()
                    {
                        eidos_contour::TwoRangeRelabelBoundsHullChainBottomDrainCleaner::default()
                            .relabel(
                                eidos_contour::TwoRangeRelabelBoundsHullChainBottomDrainCleanArgs {
                                    runs: top_runs.as_mut_slice(),
                                    top_run_len,
                                    parent: top_parent.as_slice(),
                                    labels: top_parent.len(),
                                    frame_width: width,
                                    frame_height: height,
                                    skip_bottom_bounds_prefill: skip_bounds_prefill,
                                    top_x0: &mut top_x0,
                                    top_y0: &mut top_y0,
                                    top_x1: &mut top_x1,
                                    top_y1: &mut top_y1,
                                    top_pixels: &mut top_pixels,
                                    top_touched_roots: &mut touched_roots,
                                    top_min_sum: &mut scratch.trace_min_sum,
                                    top_max_sum: &mut scratch.trace_max_sum,
                                    top_min_diff: &mut scratch.trace_min_diff,
                                    top_max_diff: &mut scratch.trace_max_diff,
                                    top_min_sum_point: &mut scratch.trace_min_sum_point,
                                    top_max_sum_point: &mut scratch.trace_max_sum_point,
                                    top_min_diff_point: &mut scratch.trace_min_diff_point,
                                    top_max_diff_point: &mut scratch.trace_max_diff_point,
                                    top_points_seen: &mut scratch.trace_points_seen,
                                    top_hull_run_heads: &mut scratch.trace_hull_run_heads,
                                    top_hull_run_tails: &mut scratch.trace_hull_run_tails,
                                    top_hull_span_counts: &mut scratch.trace_hull_span_counts,
                                    top_hull_run_next: &mut scratch.trace_hull_run_next,
                                    top_hull_row_spans: &mut scratch.trace_hull_row_spans,
                                    top_root_run_heads: &mut root_run_heads,
                                    top_root_run_tails: &mut root_run_tails,
                                    top_root_run_next: &mut root_run_next,
                                    bottom_x0: &mut bottom_x0,
                                    bottom_y0: &mut bottom_y0,
                                    bottom_x1: &mut bottom_x1,
                                    bottom_y1: &mut bottom_y1,
                                    bottom_pixels: &mut bottom_pixels,
                                    bottom_touched_roots: &mut scratch.direct_active_indices_b,
                                },
                                &mut scratch.two_range_relabel_bounds_hull_chain_bottom_drain,
                            )
                            .expect("two-range relabel bounds hull chain bottom-drain cleaner should accept fastedge runs");
                    } else {
                        eidos_contour::ComponentRunRelabelBoundsHullSpanCleaner::new(
                            eidos_contour::ComponentRunRelabelBoundsHullSpanCleanConfig {
                                build_extrema: !config.relabel_geom_unchecked
                                    || !defer_relabel_extrema,
                                build_hull_spans: true,
                                validate_runs: !config.relabel_geom_unchecked,
                                rewrite_run_labels: !skip_geom_run_label_rewrite_enabled(),
                            },
                        )
                        .apply_with_parts(
                            eidos_contour::ComponentRunRelabelBoundsHullSpanCleanArgs {
                                runs: &mut top_runs,
                                label_offset: 0usize,
                                parent: &top_parent,
                                labels_compressed: true,
                                frame_height: height,
                                x0: &mut top_x0,
                                y0: &mut top_y0,
                                x1: &mut top_x1,
                                y1: &mut top_y1,
                                pixels: &mut top_pixels,
                                touched_roots: &mut touched_roots,
                                min_sum: &mut scratch.trace_min_sum,
                                max_sum: &mut scratch.trace_max_sum,
                                min_diff: &mut scratch.trace_min_diff,
                                max_diff: &mut scratch.trace_max_diff,
                                min_sum_point: &mut scratch.trace_min_sum_point,
                                max_sum_point: &mut scratch.trace_max_sum_point,
                                min_diff_point: &mut scratch.trace_min_diff_point,
                                max_diff_point: &mut scratch.trace_max_diff_point,
                                points_seen: &mut scratch.trace_points_seen,
                                run_heads: &mut scratch.trace_hull_run_heads,
                                run_tails: &mut scratch.trace_hull_run_tails,
                                span_counts: &mut scratch.trace_hull_span_counts,
                                run_next: &mut scratch.trace_hull_run_next,
                                row_spans: &mut scratch.trace_hull_row_spans,
                            },
                            &mut scratch.trace_component_run_relabel_bounds_span_collect,
                            &mut scratch.boundary_extrema_hull_row_span_run_append,
                        )
                        .expect(
                            "component run relabel bounds hull span cleaner should accept fastedge runs",
                        );
                    }
                } else {
                    eidos_contour::TwoRangeComponentRunRootRelabelContourCleaner::new(
                        eidos_contour::TwoRangeComponentRunRootRelabelContourCleanConfig {
                            split_at_top_run_len: defer_bottom_label_offset,
                            build_extrema: relabel_geom || relabel_extrema,
                            build_hull_spans: relabel_geom,
                            append_root_chains: false,
                            reset_root_chains: false,
                        },
                    )
                    .apply(
                        eidos_contour::TwoRangeComponentRunRootRelabelContourCleanArgs {
                            runs: top_runs.as_mut_slice(),
                            top_run_len,
                            top_label_len,
                            parent: &mut top_parent,
                            labels_compressed: true,
                            frame_height: height,
                            bounds: Some(
                                eidos_contour::TwoRangeComponentRunRootRelabelContourBoundsCleanArgs {
                                    x0: &mut top_x0,
                                    y0: &mut top_y0,
                                    x1: &mut top_x1,
                                    y1: &mut top_y1,
                                    pixels: &mut top_pixels,
                                    touched_roots: &mut touched_roots,
                                },
                            ),
                            packed_runs: inline_fused_runs.then_some(&mut fused_runs),
                            min_sum: &mut scratch.trace_min_sum,
                            max_sum: &mut scratch.trace_max_sum,
                            min_diff: &mut scratch.trace_min_diff,
                            max_diff: &mut scratch.trace_max_diff,
                            min_sum_point: &mut scratch.trace_min_sum_point,
                            max_sum_point: &mut scratch.trace_max_sum_point,
                            min_diff_point: &mut scratch.trace_min_diff_point,
                            max_diff_point: &mut scratch.trace_max_diff_point,
                            points_seen: &mut scratch.trace_points_seen,
                            hull_run_heads: &mut scratch.trace_hull_run_heads,
                            hull_run_tails: &mut scratch.trace_hull_run_tails,
                            hull_span_counts: &mut scratch.trace_hull_span_counts,
                            hull_run_next: &mut scratch.trace_hull_run_next,
                            hull_row_spans: &mut scratch.trace_hull_row_spans,
                            root_run_heads: &mut root_run_heads,
                            root_run_tails: &mut root_run_tails,
                            root_run_next: &mut root_run_next,
                        },
                        &mut scratch.two_range_component_run_root_relabel_contour,
                    )
                    .expect("two-range root relabel contour cleaner should accept fast bounds runs");
                }
            }
            let skip_deferred_extrema_rebuild =
                defer_relabel_extrema && config.geom_skip_extrema_rebuild;
            if defer_relabel_extrema
                && !skip_deferred_extrema_rebuild
                && !two_range_online_geom_ready
            {
                rebuild_current_extrema_from_hull_spans(
                    touched_roots.as_slice(),
                    width,
                    height,
                    scratch,
                );
            }
        } else if root_run_labels {
            eidos_contour::TwoRangeComponentRunRootRelabelContourCleaner::new(
                eidos_contour::TwoRangeComponentRunRootRelabelContourCleanConfig {
                    split_at_top_run_len: defer_bottom_label_offset,
                    build_extrema: relabel_bounds && (relabel_geom || relabel_extrema),
                    build_hull_spans: relabel_bounds && relabel_geom,
                    append_root_chains: relabel_bounds && relabel_chains,
                    reset_root_chains: relabel_bounds && relabel_chains,
                },
            )
            .apply(
                eidos_contour::TwoRangeComponentRunRootRelabelContourCleanArgs {
                    runs: top_runs.as_mut_slice(),
                    top_run_len,
                    top_label_len,
                    parent: &mut top_parent,
                    labels_compressed: compressed_labels,
                    frame_height: height,
                    bounds: relabel_bounds.then_some(
                        eidos_contour::TwoRangeComponentRunRootRelabelContourBoundsCleanArgs {
                            x0: &mut top_x0,
                            y0: &mut top_y0,
                            x1: &mut top_x1,
                            y1: &mut top_y1,
                            pixels: &mut top_pixels,
                            touched_roots: &mut touched_roots,
                        },
                    ),
                    packed_runs: inline_fused_runs.then_some(&mut fused_runs),
                    min_sum: &mut scratch.trace_min_sum,
                    max_sum: &mut scratch.trace_max_sum,
                    min_diff: &mut scratch.trace_min_diff,
                    max_diff: &mut scratch.trace_max_diff,
                    min_sum_point: &mut scratch.trace_min_sum_point,
                    max_sum_point: &mut scratch.trace_max_sum_point,
                    min_diff_point: &mut scratch.trace_min_diff_point,
                    max_diff_point: &mut scratch.trace_max_diff_point,
                    points_seen: &mut scratch.trace_points_seen,
                    hull_run_heads: &mut scratch.trace_hull_run_heads,
                    hull_run_tails: &mut scratch.trace_hull_run_tails,
                    hull_span_counts: &mut scratch.trace_hull_span_counts,
                    hull_run_next: &mut scratch.trace_hull_run_next,
                    hull_row_spans: &mut scratch.trace_hull_row_spans,
                    root_run_heads: &mut root_run_heads,
                    root_run_tails: &mut root_run_tails,
                    root_run_next: &mut root_run_next,
                },
                &mut scratch.two_range_component_run_root_relabel_contour,
            )
            .expect("two-range root relabel contour cleaner should accept relabel runs");
        }
        if effective_build_bounds && config.lean_bounds_roots {
            eidos_mask::ComponentTouchedRootListBuildCleaner::new(
                eidos_mask::ComponentTouchedRootListBuildCleanConfig {
                    clear_touched_roots: true,
                },
            )
            .build(
                eidos_mask::ComponentTouchedRootListBuildCleanArgs {
                    parent: top_parent.as_slice(),
                    pixels: top_pixels.as_slice(),
                    touched_roots: &mut touched_roots,
                },
                &mut scratch.component_touched_root_list_build,
            );
        }
        scratch.trace_profile_relabel_us = elapsed_us(trace_relabel_start);
    };
    let trace_root_chain_start = Instant::now();
    let build_fast_chains = eidos_mask::TraceComponentRunRootChainBuildMaybeCleaner::new(
        eidos_mask::TraceComponentRunRootChainBuildMaybeConfig {
            root_run_labels,
            relabel_bounds,
            relabel_chains,
            relabel_geom,
            relabel_extrema,
            post_compact: config.post_compact,
            build_fast_chains: config.build_fast_chains,
        },
    )
    .build(
        eidos_mask::TraceComponentRunRootChainBuildMaybeArgs {
            runs: &top_runs,
            label_count: top_parent.len(),
            no_run: usize::MAX,
            run_heads: &mut root_run_heads,
            run_tails: &mut root_run_tails,
            run_next: &mut root_run_next,
        },
        &mut scratch.component_run_root_chain_build_maybe,
    )
    .built;
    scratch.trace_profile_root_chain_us = elapsed_us(trace_root_chain_start);

    let trace_post_compact_start = Instant::now();
    eidos_mask::TraceComponentRunPostCompactMaybeCleaner::new(
        eidos_mask::TraceComponentRunPostCompactMaybeCleanConfig {
            enabled: config.post_compact,
        },
    )
    .compact(
        eidos_mask::TraceComponentRunPostCompactMaybeCleanArgs {
            runs: &mut top_runs,
            parent: &top_parent,
            width,
            height,
            x0: &mut top_x0,
            y0: &mut top_y0,
            x1: &mut top_x1,
            y1: &mut top_y1,
            pixels: &mut top_pixels,
            touched_roots: &mut touched_roots,
            packed_runs: &mut fused_runs,
        },
        &mut scratch.trace_component_run_post_compact_maybe,
    )
    .expect("mask post-compact maybe cleaner should accept joined runs");
    scratch.trace_profile_post_compact_us = elapsed_us(trace_post_compact_start);

    #[cfg(feature = "threshold-substage-timing")]
    verify_full_packed_word_components(
        top_runs.as_slice(),
        top_offsets.as_slice(),
        top_parent.as_slice(),
        top_x0.as_slice(),
        top_y0.as_slice(),
        top_x1.as_slice(),
        top_y1.as_slice(),
        top_pixels.as_slice(),
        scratch,
    );

    if config.clear_bottom_workspace_after_join {
        bottom_runs.clear();
        bottom_parent.clear();
        bottom_offsets.clear();
        bottom_prev.clear();
        bottom_curr.clear();
        bottom_active_cells.clear();
        bottom_x0.clear();
        bottom_y0.clear();
        bottom_x1.clear();
        bottom_y1.clear();
        bottom_pixels.clear();
    }

    scratch.cc_runs = top_runs;
    scratch.trace_runs = bottom_runs;
    scratch.cc_parent = top_parent;
    scratch.seed_parent = bottom_parent;
    scratch.cc_row_offsets = top_offsets;
    scratch.trace_row_offsets = bottom_offsets;
    scratch.cc_prev_runs = top_prev;
    scratch.cc_curr_runs = top_curr;
    scratch.cc_fg_prev_runs = bottom_prev;
    scratch.cc_fg_curr_runs = bottom_curr;
    scratch.direct_active_cells = top_active_cells;
    scratch.direct_active_cells_b = bottom_active_cells;
    scratch.cc_x0 = top_x0;
    scratch.cc_y0 = top_y0;
    scratch.cc_x1 = top_x1;
    scratch.cc_y1 = top_y1;
    scratch.cc_pixels = top_pixels;
    scratch.mask_cc_run_labels_rooted = root_run_labels;
    scratch.seed_x0 = bottom_x0;
    scratch.seed_y0 = bottom_y0;
    scratch.seed_x1 = bottom_x1;
    scratch.seed_y1 = bottom_y1;
    scratch.seed_pixels = bottom_pixels;
    scratch.trace_fused_runs = fused_runs;
    scratch.trace_touched_roots = touched_roots;
    scratch.trace_root_run_heads = root_run_heads;
    scratch.trace_root_run_tails = root_run_tails;
    scratch.trace_root_run_next = root_run_next;
    scratch.tree_seed = cell_keep;
    let trace_ready_finalize_start = Instant::now();
    let ready_report = eidos_mask::TraceComponentRunReadyStateFinalizeCleaner::new(
        eidos_mask::TraceComponentRunReadyStateFinalizeCleanConfig {
            relabel_geom,
            relabel_extrema,
            relabel_chains,
            built_fast_chains: build_fast_chains,
            prebuild_geom: config.prebuild_geom,
            prebuild_chains: config.prebuild_chains,
            skip_geom_extrema_ready: config.geom_skip_extrema_rebuild,
            mark_bounds_ready: lean_bounds || relabel_bounds,
        },
    )
    .finalize(
        eidos_mask::TraceComponentRunReadyStateFinalizeCleanArgs {
            geom_ready: &mut scratch.trace_current_geom_ready,
            chains_ready: &mut scratch.trace_current_chains_ready,
            extrema_ready: &mut scratch.trace_current_extrema_ready,
            bounds_ready: &mut scratch.mask_cc_bounds_ready,
        },
        &mut scratch.component_run_ready_state_finalize,
    );
    scratch.trace_profile_ready_finalize_us = elapsed_us(trace_ready_finalize_start);
    if candidate_geom_ready || two_range_online_geom_ready {
        scratch.trace_current_geom_ready = true;
        scratch.trace_current_extrema_ready = true;
        scratch.mask_cc_bounds_ready = true;
    }
    let trace_prebuild_start = Instant::now();
    match ready_report.resolve.prebuild {
        eidos_mask::TraceComponentRunReadyStatePrebuild::Geometry
            if candidate_geom_ready || two_range_online_geom_ready =>
        {
            candidate_geom_stats.fallback_prebuild_skipped = true;
        }
        eidos_mask::TraceComponentRunReadyStatePrebuild::Geometry => {
            prebuild_current_labeled_run_geometry(width, height, scratch);
        }
        eidos_mask::TraceComponentRunReadyStatePrebuild::Chains => {
            prebuild_current_labeled_run_chains(width, height, scratch);
        }
        eidos_mask::TraceComponentRunReadyStatePrebuild::None => {}
    }
    scratch.trace_profile_prebuild_us = elapsed_us(trace_prebuild_start);
    scratch.trace_candidate_geom_broad_runs_avoided = candidate_geom_stats.broad_geom_runs_avoided;
    scratch.trace_candidate_geom_bounds_runs_scanned = candidate_geom_stats.bounds_runs_scanned;
    scratch.trace_candidate_geom_touched_roots = candidate_geom_stats.touched_roots;
    scratch.trace_candidate_geom_considered_roots = candidate_geom_stats.considered_roots;
    scratch.trace_candidate_geom_candidate_roots = candidate_geom_stats.candidate_roots;
    scratch.trace_candidate_geom_input_root_runs = candidate_geom_stats.input_root_runs;
    scratch.trace_candidate_geom_reused_root_runs = candidate_geom_stats.reused_root_runs;
    scratch.trace_candidate_geom_skipped_root_runs = candidate_geom_stats.skipped_root_runs;
    scratch.trace_candidate_geom_fallback_prebuild_skipped =
        usize::from(candidate_geom_stats.fallback_prebuild_skipped);
    scratch.trace_candidate_geom_ready = usize::from(candidate_geom_stats.ready);
    if profile_candidate_geom && candidate_geom_after_bounds {
        log_candidate_geometry_reuse_stats(candidate_geom_stats);
    }
    top_mask_pixels + bottom_mask_pixels
}

#[cfg(feature = "threshold-substage-timing")]
fn packed_word_frontend_probe_iters(name: &str) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0)
        .min(10_000)
}

fn full_packed_word_frontend_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_FRONTEND").is_some_and(|value| value != "0")
    })
}

fn full_packed_word_split_y(height: usize) -> Option<usize> {
    if height < 2 {
        return None;
    }
    let half_tile = MASK_TILE / 2;
    if height < MASK_TILE {
        return Some(height / 2);
    }
    Some(
        (((height / 2) / half_tile) * half_tile).clamp(half_tile, height.saturating_sub(half_tile)),
    )
}

#[cfg(test)]
mod packed_word_split_tests {
    use super::*;

    #[test]
    fn full_packed_word_split_is_valid_at_small_frame_boundaries() {
        for height in 0..=96 {
            let split = full_packed_word_split_y(height);
            if height < 2 {
                assert_eq!(split, None, "height {height}");
            } else {
                let split = split.expect("height supports two non-empty ranges");
                assert!(
                    split > 0 && split < height,
                    "height {height}, split {split}"
                );
                if height >= MASK_TILE {
                    assert_eq!(split % (MASK_TILE / 2), 0, "height {height}");
                }
            }
        }
    }
}

#[cfg(all(test, feature = "rayon"))]
fn prepare_band_local_grids(
    frame: &Frame,
    y_start: usize,
    y_end: usize,
    grids: &mut BandLocalGridWorkspace,
) -> Result<(), &'static str> {
    const CELL_SIZE: usize = 16;
    const PREP_HALO: usize = 64;

    let prep_y_start = y_start.saturating_sub(PREP_HALO).div_euclid(CELL_SIZE) * CELL_SIZE;
    let prep_y_end = y_end
        .saturating_add(PREP_HALO)
        .min(frame.height)
        .div_ceil(CELL_SIZE)
        .saturating_mul(CELL_SIZE)
        .min(frame.height);
    let cell_report =
        eidos_mask::ImageCellGridStatsBuilder::new(eidos_mask::ImageCellGridStatsBuildConfig {
            cell_size: CELL_SIZE,
        })
        .build_row_range(
            eidos_mask::ImageCellGridStatsBuildArgs {
                src: frame.gray.as_ref(),
                width: frame.width,
                height: frame.height,
                sums: &mut grids.cell_sums,
                mins: &mut grids.cell_mins,
                maxs: &mut grids.cell_maxs,
            },
            prep_y_start,
            prep_y_end,
            &mut grids.cell_stats,
        )
        .map_err(|_| "band-local cell stats preparation failed")?;

    let regular_rows = frame.height.div_ceil(MASK_TILE);
    let regular_row_start = (y_start / MASK_TILE).min(regular_rows);
    let regular_row_end = y_end.div_ceil(MASK_TILE).min(regular_rows);
    eidos_mask::CellStatsTileGridBuilder::new(eidos_mask::CellStatsTileGridBuildConfig {
        tile_size: MASK_TILE,
        cell_size: CELL_SIZE,
        x_shift: 0,
        y_shift: 0,
        smooth_radius: 1,
    })
    .build_row_range(
        eidos_mask::CellStatsTileGridBuildArgs {
            cell_sums: &grids.cell_sums,
            cell_mins: &grids.cell_mins,
            cell_maxs: &grids.cell_maxs,
            cell_cols: cell_report.cols,
            width: frame.width,
            height: frame.height,
            means: &mut grids.regular_means,
            backgrounds: &mut grids.regular_backgrounds,
            ranges: &mut grids.regular_ranges,
            mins: &mut grids.regular_mins,
        },
        regular_row_start,
        regular_row_end,
        &mut grids.regular_grid,
    )
    .map_err(|_| "band-local regular grid preparation failed")?;

    let shift = MASK_TILE / 2;
    let shifted_rows = (frame.height + shift).div_ceil(MASK_TILE);
    let shifted_row_start = ((y_start + shift) / MASK_TILE).min(shifted_rows);
    let shifted_row_end = y_end
        .saturating_sub(1)
        .saturating_add(shift)
        .checked_div(MASK_TILE)
        .unwrap_or(0)
        .saturating_add(usize::from(y_start < y_end))
        .min(shifted_rows);
    eidos_mask::CellStatsTileGridBuilder::new(eidos_mask::CellStatsTileGridBuildConfig {
        tile_size: MASK_TILE,
        cell_size: CELL_SIZE,
        x_shift: shift,
        y_shift: shift,
        smooth_radius: 1,
    })
    .build_row_range(
        eidos_mask::CellStatsTileGridBuildArgs {
            cell_sums: &grids.cell_sums,
            cell_mins: &grids.cell_mins,
            cell_maxs: &grids.cell_maxs,
            cell_cols: cell_report.cols,
            width: frame.width,
            height: frame.height,
            means: &mut grids.shifted_means,
            backgrounds: &mut grids.shifted_backgrounds,
            ranges: &mut grids.shifted_ranges,
            mins: &mut grids.shifted_mins,
        },
        shifted_row_start,
        shifted_row_end,
        &mut grids.shifted_grid,
    )
    .map_err(|_| "band-local shifted grid preparation failed")?;
    Ok(())
}

#[cfg(feature = "rayon")]
#[cfg(all(test, feature = "rayon"))]
fn band_local_build_args<'a>(
    frame: &'a Frame,
    y_start: usize,
    y_end: usize,
    grids: &'a BandLocalGridWorkspace,
) -> eidos_mask::ThresholdActiveCellBandRunBuildArgs<'a> {
    eidos_mask::ThresholdActiveCellBandRunBuildArgs {
        gray: frame.gray.as_ref(),
        width: frame.width,
        height: frame.height,
        y_start,
        y_end,
        active_cells: None,
        tile_backgrounds: &grids.regular_backgrounds,
        tile_ranges: &grids.regular_ranges,
        tile_mins: &grids.regular_mins,
        shifted_backgrounds: &grids.shifted_backgrounds,
        shifted_ranges: &grids.shifted_ranges,
        shifted_mins: &grids.shifted_mins,
        cell_mins: &grids.cell_mins,
        cell_maxs: &grids.cell_maxs,
    }
}

#[cfg(all(test, feature = "rayon"))]
mod band_local_prep_tests {
    use super::*;
    use std::sync::Arc;

    fn prepare_full_grids(frame: &Frame) -> BandLocalGridWorkspace {
        let mut grids = BandLocalGridWorkspace::default();
        let cells =
            eidos_mask::ImageCellGridStatsBuilder::new(eidos_mask::ImageCellGridStatsBuildConfig {
                cell_size: 16,
            })
            .build(
                eidos_mask::ImageCellGridStatsBuildArgs {
                    src: frame.gray.as_ref(),
                    width: frame.width,
                    height: frame.height,
                    sums: &mut grids.cell_sums,
                    mins: &mut grids.cell_mins,
                    maxs: &mut grids.cell_maxs,
                },
                &mut grids.cell_stats,
            )
            .unwrap();
        for (shift, means, backgrounds, ranges, mins, scratch) in [
            (
                0,
                &mut grids.regular_means,
                &mut grids.regular_backgrounds,
                &mut grids.regular_ranges,
                &mut grids.regular_mins,
                &mut grids.regular_grid,
            ),
            (
                MASK_TILE / 2,
                &mut grids.shifted_means,
                &mut grids.shifted_backgrounds,
                &mut grids.shifted_ranges,
                &mut grids.shifted_mins,
                &mut grids.shifted_grid,
            ),
        ] {
            eidos_mask::CellStatsTileGridBuilder::new(eidos_mask::CellStatsTileGridBuildConfig {
                tile_size: MASK_TILE,
                cell_size: 16,
                x_shift: shift,
                y_shift: shift,
                smooth_radius: 1,
            })
            .build(
                eidos_mask::CellStatsTileGridBuildArgs {
                    cell_sums: &grids.cell_sums,
                    cell_mins: &grids.cell_mins,
                    cell_maxs: &grids.cell_maxs,
                    cell_cols: cells.cols,
                    width: frame.width,
                    height: frame.height,
                    means,
                    backgrounds,
                    ranges,
                    mins,
                },
                scratch,
            )
            .unwrap();
        }
        grids
    }

    fn assert_band_mask_matches_full(frame: &Frame, y_start: usize, y_end: usize) {
        let full = prepare_full_grids(frame);
        let mut local = BandLocalGridWorkspace::default();
        prepare_band_local_grids(frame, y_start, y_end, &mut local).unwrap();
        let config = labeled_rowrun_range_config(MASK_TILE, 6, 11, false, false)
            .packed_word_build_config(frame.width);
        let builder = eidos_mask::ThresholdActiveCellPackedWordMaskBuilder::new(config);
        let mut expected = eidos_mask::BitMaskImage::default();
        let mut actual = eidos_mask::BitMaskImage::default();
        let mut expected_scratch = eidos_mask::ThresholdActiveCellPackedWordMaskScratch::default();
        let mut actual_scratch = eidos_mask::ThresholdActiveCellPackedWordMaskScratch::default();
        builder
            .build_local_band_for_ccl(
                band_local_build_args(frame, y_start, y_end, &full),
                &mut expected,
                &mut expected_scratch,
            )
            .unwrap();
        builder
            .build_local_band_for_ccl(
                band_local_build_args(frame, y_start, y_end, &local),
                &mut actual,
                &mut actual_scratch,
            )
            .unwrap();
        assert_eq!(actual, expected, "band {y_start}..{y_end}");
    }

    #[test]
    fn band_local_halo_matches_full_grid_packed_masks() {
        for (width, height, split) in [(63, 95, 48), (65, 97, 48), (129, 161, 80)] {
            let gray: Arc<[u8]> = (0..width * height)
                .map(|index| {
                    let x = index % width;
                    let y = index / width;
                    ((x * 37 + y * 19 + x * y * 3) & 0xff) as u8
                })
                .collect::<Vec<_>>()
                .into();
            let frame = Frame {
                width,
                height,
                gray,
            };
            assert_band_mask_matches_full(&frame, 0, split);
            assert_band_mask_matches_full(&frame, split, height);
        }
    }
}

fn emit_full_packed_word_frontend(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> usize {
    let range_config = labeled_rowrun_range_config(MASK_TILE, threshold, min_range, false, false);
    let build_config = range_config.packed_word_build_config(frame.width);
    let early_retire = direct_early_ccl_retire_enabled();
    let local_bands = true;
    let fused_survivor_geometry = direct_full_word_fused_survivor_geometry_enabled();
    let fused_min_area =
        direct_full_word_fused_min_area_enabled() || fused_survivor_geometry || early_retire;
    let min_area = crate::live_detector_impl::trace_root_min_area();
    let union_aware_area = fused_min_area && direct_full_word_union_aware_area_enabled();
    let birth_area_slots =
        fused_min_area && !union_aware_area && direct_ccl_birth_area_slots_enabled();
    let survivor_dispatch = fused_min_area
        && std::env::var_os("FASTEDGE_DIRECT_SURVIVOR_DISPATCH").is_some_and(|value| value == "1");
    let split_y = full_packed_word_split_y(frame.height)
        .expect("full packed-word frontend requires two non-empty row ranges");
    #[cfg(feature = "rayon")]
    let mut isolated_bottom = scratch
        .isolated_packed_bottom_workspace
        .take()
        .expect("packed bottom workspace should be initialized");
    let build_start = Instant::now();
    let build_args = |y_start, y_end| eidos_mask::ThresholdActiveCellBandRunBuildArgs {
        gray: frame.gray.as_ref(),
        width: frame.width,
        height: frame.height,
        y_start,
        y_end,
        active_cells: None,
        tile_backgrounds: scratch.tile_backgrounds.as_slice(),
        tile_ranges: scratch.tile_ranges.as_slice(),
        tile_mins: scratch.tile_mins.as_slice(),
        shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
        shifted_ranges: scratch.shifted_ranges.as_slice(),
        shifted_mins: scratch.shifted_mins.as_slice(),
        cell_mins: scratch.cell_mins.as_slice(),
        cell_maxs: scratch.cell_maxs.as_slice(),
    };
    let top_builder = eidos_mask::ThresholdActiveCellPackedWordMaskBuilder::new(build_config);
    let bottom_builder = eidos_mask::ThresholdActiveCellPackedWordMaskBuilder::new(build_config);
    scratch
        .packed_word_probe_ccl
        .set_connectivity(eidos_mask::Connectivity::Eight);
    #[cfg(not(feature = "rayon"))]
    scratch
        .packed_word_probe_ccl_b
        .set_connectivity(eidos_mask::Connectivity::Eight);
    #[cfg(feature = "rayon")]
    let top_job = || {
        #[cfg(feature = "threshold-substage-timing")]
        let frontend_start = Instant::now();
        #[cfg(feature = "threshold-substage-timing")]
        let prepare_start = Instant::now();
        let args = build_args(0, split_y);
        #[cfg(feature = "threshold-substage-timing")]
        {
            scratch.trace_profile_publish_top_select_us = elapsed_us(prepare_start);
        }
        #[cfg(feature = "threshold-substage-timing")]
        let packed_build_start = Instant::now();
        let build = top_builder.build_rolling_local_band_for_ccl_reportless(
            args,
            &mut scratch.packed_word_probe_mask,
            &mut scratch.packed_word_probe_build,
        );
        #[cfg(feature = "threshold-substage-timing")]
        {
            scratch.trace_profile_publish_top_row_emit_us = elapsed_us(packed_build_start);
        }
        #[cfg(feature = "threshold-substage-timing")]
        let ccl_start = Instant::now();
        let result = build.and_then(|_| {
                if early_retire {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
                            &scratch.packed_word_probe_mask,
                            0,
                            build_config.merge_gap,
                            min_area,
                            eidos_mask::BitmaskCclRetireBoundary::LastRow,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if birth_area_slots && local_bands {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
                            &scratch.packed_word_probe_mask,
                            0,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if birth_area_slots {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if union_aware_area && local_bands {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                            &scratch.packed_word_probe_mask,
                            0,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if union_aware_area {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if fused_min_area && local_bands {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &scratch.packed_word_probe_mask,
                            0,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if fused_min_area {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if local_bands {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only(
                            &scratch.packed_word_probe_mask,
                            0,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                        )
                        .map(|_| ())
                } else {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                        )
                        .map(|_| ())
                }
            });
        #[cfg(feature = "threshold-substage-timing")]
        {
            scratch.trace_profile_publish_top_row_label_us = elapsed_us(ccl_start);
            scratch.trace_profile_publish_top_us = elapsed_us(frontend_start);
        }
        result
    };
    #[cfg(feature = "rayon")]
    let bottom_job = || {
        let workspace = &mut *isolated_bottom;
        #[cfg(feature = "threshold-substage-timing")]
        let frontend_start = Instant::now();
        #[cfg(feature = "threshold-substage-timing")]
        let prepare_start = Instant::now();
        let args = build_args(split_y, frame.height);
        #[cfg(feature = "threshold-substage-timing")]
        {
            workspace.profile_prepare_us = elapsed_us(prepare_start);
        }
        #[cfg(feature = "threshold-substage-timing")]
        let packed_build_start = Instant::now();
        let build = bottom_builder.build_rolling_local_band_for_ccl_reportless(
            args,
            &mut workspace.mask,
            &mut workspace.build,
        );
        #[cfg(feature = "threshold-substage-timing")]
        {
            workspace.profile_build_us = elapsed_us(packed_build_start);
        }
        #[cfg(feature = "threshold-substage-timing")]
        let ccl_start = Instant::now();
        let result = build.and_then(|_| {
                if early_retire {
                    workspace
                        .ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
                            &workspace.mask,
                            split_y,
                            build_config.merge_gap,
                            min_area,
                            eidos_mask::BitmaskCclRetireBoundary::FirstRow,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if birth_area_slots && local_bands {
                    workspace
                        .ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
                            &workspace.mask,
                            split_y,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if birth_area_slots {
                    workspace
                        .ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
                            &workspace.mask,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if union_aware_area && local_bands {
                    workspace
                        .ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                            &workspace.mask,
                            split_y,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if union_aware_area {
                    workspace
                        .ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                            &workspace.mask,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if fused_min_area && local_bands {
                    workspace
                        .ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &workspace.mask,
                            split_y,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if fused_min_area {
                    workspace
                        .ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &workspace.mask,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                            &mut workspace.root_areas,
                        )
                        .map(|_| ())
                } else if local_bands {
                    workspace
                        .ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only(
                            &workspace.mask,
                            split_y,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                        )
                        .map(|_| ())
                } else {
                    workspace
                        .ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only(
                            &workspace.mask,
                            build_config.merge_gap,
                            &mut workspace.runs,
                            &mut workspace.row_offsets,
                            &mut workspace.parent,
                        )
                        .map(|_| ())
                }
            });
        #[cfg(feature = "threshold-substage-timing")]
        {
            workspace.profile_ccl_us = elapsed_us(ccl_start);
            workspace.profile_frontend_us = elapsed_us(frontend_start);
        }
        result
    };
    #[cfg(feature = "rayon")]
    let (top_frontend, bottom_frontend) = rayon::join(top_job, bottom_job);
    #[cfg(not(feature = "rayon"))]
    let (top_frontend, bottom_frontend) = (
        (if local_bands {
            top_builder.build_local_band_for_ccl(
                build_args(0, split_y),
                &mut scratch.packed_word_probe_mask,
                &mut scratch.packed_word_probe_build,
            )
        } else {
            top_builder.build(
                build_args(0, split_y),
                &mut scratch.packed_word_probe_mask,
                &mut scratch.packed_word_probe_build,
            )
        })
            .and_then(|_| {
                if early_retire {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
                            &scratch.packed_word_probe_mask,
                            0,
                            build_config.merge_gap,
                            min_area,
                            eidos_mask::BitmaskCclRetireBoundary::LastRow,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if birth_area_slots {
                    scratch
                        .packed_word_probe_ccl_b
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
                            &scratch.packed_word_probe_mask_b,
                            build_config.merge_gap,
                            &mut scratch.packed_word_probe_runs,
                            &mut scratch.packed_word_probe_row_offsets,
                            &mut scratch.packed_word_probe_parent,
                            &mut scratch.packed_word_root_areas_b,
                        )
                        .map(|_| ())
                } else if union_aware_area {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else if fused_min_area {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                            &mut scratch.packed_word_root_areas,
                        )
                        .map(|_| ())
                } else {
                    scratch
                        .packed_word_probe_ccl
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only(
                            &scratch.packed_word_probe_mask,
                            build_config.merge_gap,
                            &mut scratch.cc_runs,
                            &mut scratch.cc_row_offsets,
                            &mut scratch.cc_parent,
                        )
                        .map(|_| ())
                }
            }),
        (if local_bands {
            bottom_builder.build_local_band_for_ccl(
                build_args(split_y, frame.height),
                &mut scratch.packed_word_probe_mask_b,
                &mut scratch.packed_word_probe_build_b,
            )
        } else {
            bottom_builder.build(
                build_args(split_y, frame.height),
                &mut scratch.packed_word_probe_mask_b,
                &mut scratch.packed_word_probe_build_b,
            )
        })
            .and_then(|_| {
                if early_retire {
                    scratch
                        .packed_word_probe_ccl_b
                        .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
                            &scratch.packed_word_probe_mask_b,
                            split_y,
                            build_config.merge_gap,
                            min_area,
                            eidos_mask::BitmaskCclRetireBoundary::FirstRow,
                            &mut scratch.packed_word_probe_runs,
                            &mut scratch.packed_word_probe_row_offsets,
                            &mut scratch.packed_word_probe_parent,
                            &mut scratch.packed_word_root_areas_b,
                        )
                        .map(|_| ())
                } else if union_aware_area {
                    scratch
                        .packed_word_probe_ccl_b
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                            &scratch.packed_word_probe_mask_b,
                            build_config.merge_gap,
                            &mut scratch.packed_word_probe_runs,
                            &mut scratch.packed_word_probe_row_offsets,
                            &mut scratch.packed_word_probe_parent,
                            &mut scratch.packed_word_root_areas_b,
                        )
                        .map(|_| ())
                } else if fused_min_area {
                    scratch
                        .packed_word_probe_ccl_b
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &scratch.packed_word_probe_mask_b,
                            build_config.merge_gap,
                            &mut scratch.packed_word_probe_runs,
                            &mut scratch.packed_word_probe_row_offsets,
                            &mut scratch.packed_word_probe_parent,
                            &mut scratch.packed_word_root_areas_b,
                        )
                        .map(|_| ())
                } else {
                    scratch
                        .packed_word_probe_ccl_b
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only(
                            &scratch.packed_word_probe_mask_b,
                            build_config.merge_gap,
                            &mut scratch.packed_word_probe_runs,
                            &mut scratch.packed_word_probe_row_offsets,
                            &mut scratch.packed_word_probe_parent,
                        )
                        .map(|_| ())
                }
            }),
    );
    top_frontend.expect("packed word top frontend should build and label cached grids");
    bottom_frontend.expect("packed word bottom frontend should build and label cached grids");
    #[cfg(all(feature = "rayon", feature = "threshold-substage-timing"))]
    {
        scratch.trace_profile_publish_bottom_us = isolated_bottom.profile_frontend_us;
        scratch.trace_profile_publish_bottom_select_us = isolated_bottom.profile_prepare_us;
        scratch.trace_profile_publish_bottom_row_emit_us = isolated_bottom.profile_build_us;
        scratch.trace_profile_publish_bottom_row_label_us = isolated_bottom.profile_ccl_us;
        scratch.trace_profile_publish_select_us = scratch
            .trace_profile_publish_top_select_us
            .max(scratch.trace_profile_publish_bottom_select_us);
        scratch.trace_profile_publish_row_emit_us = scratch
            .trace_profile_publish_top_row_emit_us
            .max(scratch.trace_profile_publish_bottom_row_emit_us);
        scratch.trace_profile_publish_row_label_us = scratch
            .trace_profile_publish_top_row_label_us
            .max(scratch.trace_profile_publish_bottom_row_label_us);
    }
    let top_ccl_diagnostics = scratch.packed_word_probe_ccl.diagnostics();
    #[cfg(feature = "rayon")]
    let bottom_ccl_diagnostics = isolated_bottom.ccl.diagnostics();
    #[cfg(not(feature = "rayon"))]
    let bottom_ccl_diagnostics = scratch.packed_word_probe_ccl_b.diagnostics();
    scratch.trace_same_hit_rows = top_ccl_diagnostics
        .identical_row_count
        .saturating_add(bottom_ccl_diagnostics.identical_row_count);
    scratch.trace_same_hit_runs = top_ccl_diagnostics
        .identical_row_run_count
        .saturating_add(bottom_ccl_diagnostics.identical_row_run_count);
    scratch.trace_label_new_count = top_ccl_diagnostics
        .zero_overlap_run_count
        .saturating_add(bottom_ccl_diagnostics.zero_overlap_run_count);
    scratch.trace_label_union_count = top_ccl_diagnostics
        .parent_rewrite_count
        .saturating_add(bottom_ccl_diagnostics.parent_rewrite_count);
    scratch.trace_label_find_count = top_ccl_diagnostics
        .root_find_count
        .saturating_add(bottom_ccl_diagnostics.root_find_count);
    scratch.trace_label_root_canonical_hit_count = top_ccl_diagnostics
        .root_canonical_hit_count
        .saturating_add(bottom_ccl_diagnostics.root_canonical_hit_count);
    scratch.trace_label_root_full_walk_count = top_ccl_diagnostics
        .root_full_walk_count
        .saturating_add(bottom_ccl_diagnostics.root_full_walk_count);
    scratch.trace_label_previous_scan_count = top_ccl_diagnostics
        .previous_index_advance_count
        .saturating_add(bottom_ccl_diagnostics.previous_index_advance_count);
    scratch.trace_label_overlap_count = top_ccl_diagnostics
        .overlap_scan_iteration_count
        .saturating_add(bottom_ccl_diagnostics.overlap_scan_iteration_count);
    scratch.trace_label_event_run_count = top_ccl_diagnostics
        .run_count
        .saturating_add(bottom_ccl_diagnostics.run_count);
    scratch.trace_label_event_union_count = top_ccl_diagnostics
        .union_attempt_count
        .saturating_add(bottom_ccl_diagnostics.union_attempt_count);
    #[cfg(feature = "rayon")]
    let (bottom_runs, bottom_row_offsets, bottom_parent, bottom_root_areas) = (
        &mut isolated_bottom.runs,
        &mut isolated_bottom.row_offsets,
        &mut isolated_bottom.parent,
        &mut isolated_bottom.root_areas,
    );
    #[cfg(not(feature = "rayon"))]
    let (bottom_runs, bottom_row_offsets, bottom_parent, bottom_root_areas) = (
        &mut scratch.packed_word_probe_runs,
        &mut scratch.packed_word_probe_row_offsets,
        &mut scratch.packed_word_probe_parent,
        &mut scratch.packed_word_root_areas_b,
    );
    scratch.trace_profile_publish_us = elapsed_us(build_start);

    let ccl_start = Instant::now();
    scratch.cc_row_offsets.truncate(split_y.saturating_add(1));
    if !local_bands {
        bottom_row_offsets.copy_within(split_y..=frame.height, 0);
    }
    bottom_row_offsets.truncate(frame.height.saturating_sub(split_y).saturating_add(1));
    let joiner = eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::default();
    let join_result = if fused_min_area {
        joiner.join_with_root_areas(
            eidos_mask::TraceLabeledRowrunTwoRangeJoinCleanArgs {
                split_y,
                height: frame.height,
                defer_bottom_label_offset: false,
                build_bounds: false,
                compress_labels: true,
                top_runs: &mut scratch.cc_runs,
                top_parent: &mut scratch.cc_parent,
                top_row_offsets: &mut scratch.cc_row_offsets,
                top_x0: &mut scratch.cc_x0,
                top_y0: &mut scratch.cc_y0,
                top_x1: &mut scratch.cc_x1,
                top_y1: &mut scratch.cc_y1,
                top_pixels: &mut scratch.cc_pixels,
                bottom_runs,
                bottom_parent,
                bottom_row_offsets,
                bottom_x0: &mut scratch.seed_x0,
                bottom_y0: &mut scratch.seed_y0,
                bottom_x1: &mut scratch.seed_x1,
                bottom_y1: &mut scratch.seed_y1,
                bottom_pixels: &mut scratch.seed_pixels,
            },
            &mut scratch.packed_word_root_areas,
            bottom_root_areas,
            &mut scratch.trace_labeled_rowrun_two_range_join,
        )
    } else {
        joiner.join(
            eidos_mask::TraceLabeledRowrunTwoRangeJoinCleanArgs {
                split_y,
                height: frame.height,
                defer_bottom_label_offset: false,
                build_bounds: false,
                compress_labels: true,
                top_runs: &mut scratch.cc_runs,
                top_parent: &mut scratch.cc_parent,
                top_row_offsets: &mut scratch.cc_row_offsets,
                top_x0: &mut scratch.cc_x0,
                top_y0: &mut scratch.cc_y0,
                top_x1: &mut scratch.cc_x1,
                top_y1: &mut scratch.cc_y1,
                top_pixels: &mut scratch.cc_pixels,
                bottom_runs,
                bottom_parent,
                bottom_row_offsets,
                bottom_x0: &mut scratch.seed_x0,
                bottom_y0: &mut scratch.seed_y0,
                bottom_x1: &mut scratch.seed_x1,
                bottom_y1: &mut scratch.seed_y1,
                bottom_pixels: &mut scratch.seed_pixels,
            },
            &mut scratch.trace_labeled_rowrun_two_range_join,
        )
    };
    join_result.expect("packed word CCL ranges should join at their split boundary");
    scratch.trace_profile_join_us = elapsed_us(ccl_start);

    let mask_pixels = if fused_min_area {
        scratch.packed_word_root_areas.iter().copied().sum()
    } else {
        0
    };
    let pre_filter_run_count = scratch.cc_runs.len();
    let survivor_min_area = crate::live_detector_impl::trace_root_min_area();
    if fused_min_area && !fused_survivor_geometry && survivor_dispatch {
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::compact_runs_by_survivor_dispatch_rows(
            &mut scratch.cc_runs,
            &mut scratch.cc_row_offsets,
            &scratch.cc_parent,
            &scratch.packed_word_root_areas,
            survivor_min_area,
            &mut scratch.packed_word_survivor_roots,
        );
    } else if fused_min_area && !fused_survivor_geometry {
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::compact_runs_by_root_area_rows(
            &mut scratch.cc_runs,
            &mut scratch.cc_row_offsets,
            &scratch.cc_parent,
            &scratch.packed_word_root_areas,
            survivor_min_area,
        );
    }

    scratch.trace_runs.clear();
    scratch.seed_parent.clear();
    scratch.cc_prev_runs.clear();
    scratch.cc_curr_runs.clear();
    scratch.cc_fg_prev_runs.clear();
    scratch.cc_fg_curr_runs.clear();
    scratch.direct_active_cells.clear();
    scratch.direct_active_cells_b.clear();
    scratch.cc_x0.clear();
    scratch.cc_y0.clear();
    scratch.cc_x1.clear();
    scratch.cc_y1.clear();
    scratch.cc_pixels.clear();
    scratch.trace_pre_filter_run_count = pre_filter_run_count;
    scratch.trace_profile_post_compact_us = 0.0;
    scratch.mask_cc_runs_ready = true;
    scratch.mask_cc_labels_ready = true;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.trace_current_chains_ready = false;
    let geometry_start = Instant::now();
    let labels = scratch.cc_parent.len();
    eidos_contour::ComponentRunRelabelWorkspacePrepareCleaner::new(
        eidos_contour::ComponentRunRelabelWorkspacePrepareCleanConfig {
            prepare_geom: true,
            prepare_extrema: false,
            prepare_chains: false,
        },
    )
    .prepare(
        eidos_contour::ComponentRunRelabelWorkspacePrepareCleanArgs {
            labels,
            run_capacity: scratch.cc_runs.len(),
            bounds_mode: Some(eidos_mask::ComponentBoundsPrepareMode::Full {
                width: frame.width,
                height: frame.height,
            }),
            x0: &mut scratch.cc_x0,
            y0: &mut scratch.cc_y0,
            x1: &mut scratch.cc_x1,
            y1: &mut scratch.cc_y1,
            pixels: &mut scratch.cc_pixels,
            touched_roots: &mut scratch.trace_touched_roots,
            min_sum: &mut scratch.trace_min_sum,
            max_sum: &mut scratch.trace_max_sum,
            min_diff: &mut scratch.trace_min_diff,
            max_diff: &mut scratch.trace_max_diff,
            min_sum_point: &mut scratch.trace_min_sum_point,
            max_sum_point: &mut scratch.trace_max_sum_point,
            min_diff_point: &mut scratch.trace_min_diff_point,
            max_diff_point: &mut scratch.trace_max_diff_point,
            points_seen: &mut scratch.trace_points_seen,
            hull_run_heads: &mut scratch.trace_hull_run_heads,
            hull_run_tails: &mut scratch.trace_hull_run_tails,
            hull_span_counts: &mut scratch.trace_hull_span_counts,
            hull_run_next: &mut scratch.trace_hull_run_next,
            hull_row_spans: &mut scratch.trace_hull_row_spans,
            root_run_heads: &mut scratch.trace_root_run_heads,
            root_run_tails: &mut scratch.trace_root_run_tails,
            root_run_next: &mut scratch.trace_root_run_next,
        },
        &mut scratch.component_run_relabel_workspace_prepare,
    );
    let geometry_report = if fused_survivor_geometry {
        eidos_contour::ComponentRunFusedSurvivorBoundsHullSpanCleaner.apply(
            eidos_contour::ComponentRunFusedSurvivorBoundsHullSpanCleanArgs {
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                parent: &scratch.cc_parent,
                root_areas: &scratch.packed_word_root_areas,
                min_area: survivor_min_area,
                frame_width: frame.width,
                frame_height: frame.height,
                x0: &mut scratch.cc_x0,
                y0: &mut scratch.cc_y0,
                x1: &mut scratch.cc_x1,
                y1: &mut scratch.cc_y1,
                pixels: &mut scratch.cc_pixels,
                touched_roots: &mut scratch.trace_touched_roots,
                run_heads: &mut scratch.trace_hull_run_heads,
                run_tails: &mut scratch.trace_hull_run_tails,
                span_counts: &mut scratch.trace_hull_span_counts,
                run_next: &mut scratch.trace_hull_run_next,
                row_spans: &mut scratch.trace_hull_row_spans,
            },
        )
    } else {
        let cleaner = eidos_contour::ComponentRunRelabelBoundsHullSpanCleaner::new(
            eidos_contour::ComponentRunRelabelBoundsHullSpanCleanConfig {
                build_extrema: false,
                build_hull_spans: true,
                validate_runs: false,
                rewrite_run_labels: false,
            },
        );
        let args = eidos_contour::ComponentRunRelabelBoundsHullSpanCleanArgs {
            runs: &mut scratch.cc_runs,
            label_offset: 0,
            parent: &scratch.cc_parent,
            labels_compressed: true,
            frame_height: frame.height,
            x0: &mut scratch.cc_x0,
            y0: &mut scratch.cc_y0,
            x1: &mut scratch.cc_x1,
            y1: &mut scratch.cc_y1,
            pixels: &mut scratch.cc_pixels,
            touched_roots: &mut scratch.trace_touched_roots,
            min_sum: &mut scratch.trace_min_sum,
            max_sum: &mut scratch.trace_max_sum,
            min_diff: &mut scratch.trace_min_diff,
            max_diff: &mut scratch.trace_max_diff,
            min_sum_point: &mut scratch.trace_min_sum_point,
            max_sum_point: &mut scratch.trace_max_sum_point,
            min_diff_point: &mut scratch.trace_min_diff_point,
            max_diff_point: &mut scratch.trace_max_diff_point,
            points_seen: &mut scratch.trace_points_seen,
            run_heads: &mut scratch.trace_hull_run_heads,
            run_tails: &mut scratch.trace_hull_run_tails,
            span_counts: &mut scratch.trace_hull_span_counts,
            run_next: &mut scratch.trace_hull_run_next,
            row_spans: &mut scratch.trace_hull_row_spans,
        };
        cleaner.apply_with_parts(
            args,
            &mut scratch.trace_component_run_relabel_bounds_span_collect,
            &mut scratch.boundary_extrema_hull_row_span_run_append,
        )
    };
    let geometry_report = geometry_report
        .expect("packed word component runs should accept specialized geometry relabel");
    scratch.trace_post_filter_run_count = scratch.cc_runs.len();
    let mut touched_roots = std::mem::take(&mut scratch.trace_touched_roots);
    if !fused_survivor_geometry && survivor_min_area != 0 {
        touched_roots
            .retain(|root| scratch.cc_pixels.get(*root).copied().unwrap_or(0) >= survivor_min_area);
    }
    rebuild_current_extrema_from_hull_spans(
        touched_roots.as_slice(),
        frame.width,
        frame.height,
        scratch,
    );
    scratch.trace_touched_roots = touched_roots;
    scratch.trace_profile_relabel_us = elapsed_us(geometry_start);
    scratch.mask_cc_bounds_ready = true;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.trace_current_geom_ready = true;
    scratch.trace_current_extrema_ready = true;
    let mask_pixels = if fused_min_area {
        mask_pixels
    } else {
        geometry_report.pixels
    };
    #[cfg(feature = "rayon")]
    {
        scratch.isolated_packed_bottom_workspace = Some(isolated_bottom);
    }
    mask_pixels
}

#[cfg(feature = "threshold-substage-timing")]
fn verify_full_packed_word_components(
    runs: &[eidos_mask::ComponentRunRecord],
    row_offsets: &[usize],
    parent: &[usize],
    x0: &[usize],
    y0: &[usize],
    x1: &[usize],
    y1: &[usize],
    pixels: &[usize],
    scratch: &Scratch,
) {
    static VERIFY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*VERIFY.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_VERIFY").is_some_and(|value| value != "0")
    }) {
        return;
    }

    let production_runs: Vec<_> = runs.iter().map(|run| (run.y, run.x0, run.x1)).collect();
    let packed_runs: Vec<_> = scratch
        .packed_word_probe_runs
        .iter()
        .map(|run| (run.y, run.x0, run.x1))
        .collect();
    assert_eq!(
        packed_runs, production_runs,
        "direct packed-word CCL runs differ from production runs"
    );
    assert_eq!(
        scratch.packed_word_probe_row_offsets, row_offsets,
        "direct packed-word CCL row offsets differ from production offsets"
    );

    let mut production = Vec::with_capacity(scratch.packed_word_probe_components.len());
    for root in 0..parent.len() {
        if parent[root] != root || pixels.get(root).copied().unwrap_or(0) == 0 {
            continue;
        }
        let (Some(&min_x), Some(&min_y), Some(&end_x), Some(&end_y), Some(&area)) = (
            x0.get(root),
            y0.get(root),
            x1.get(root),
            y1.get(root),
            pixels.get(root),
        ) else {
            panic!("packed-word verifier found incomplete production component geometry");
        };
        production.push((
            area as u32,
            min_x as u32,
            min_y as u32,
            end_x.saturating_sub(1) as u32,
            end_y.saturating_sub(1) as u32,
        ));
    }
    production.sort_unstable();

    let mut packed: Vec<_> = scratch
        .packed_word_probe_components
        .iter()
        .map(|component| {
            (
                component.area,
                component.min_x,
                component.min_y,
                component.max_x,
                component.max_y,
            )
        })
        .collect();
    packed.sort_unstable();

    assert_eq!(
        packed, production,
        "direct packed-word CCL components differ from production run components"
    );
}

#[cfg(feature = "threshold-substage-timing")]
fn probe_full_packed_word_frontend(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) {
    static BUILD_ITERS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    static CCL_ITERS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    static RUN_CCL_ITERS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    static VERIFY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let build_iters = *BUILD_ITERS
        .get_or_init(|| packed_word_frontend_probe_iters("FASTEDGE_DIRECT_FULL_WORD_PROBE_ITERS"));
    let ccl_iters = *CCL_ITERS.get_or_init(|| {
        packed_word_frontend_probe_iters("FASTEDGE_DIRECT_FULL_WORD_CCL_PROBE_ITERS")
    });
    let run_ccl_iters = *RUN_CCL_ITERS.get_or_init(|| {
        packed_word_frontend_probe_iters("FASTEDGE_DIRECT_FULL_WORD_RUN_CCL_PROBE_ITERS")
    });
    let verify = *VERIFY.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_VERIFY").is_some_and(|value| value != "0")
    });
    if build_iters == 0 && ccl_iters == 0 && run_ccl_iters == 0 && !verify {
        return;
    }

    let range_config = labeled_rowrun_range_config(MASK_TILE, threshold, min_range, false, false);
    let build_config = range_config.packed_word_build_config(frame.width);
    if build_config.merge_gap > 2 {
        return;
    }
    let args = || eidos_mask::ThresholdActiveCellBandRunBuildArgs {
        gray: frame.gray.as_ref(),
        width: frame.width,
        height: frame.height,
        y_start: 0,
        y_end: frame.height,
        active_cells: None,
        tile_backgrounds: scratch.tile_backgrounds.as_slice(),
        tile_ranges: scratch.tile_ranges.as_slice(),
        tile_mins: scratch.tile_mins.as_slice(),
        shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
        shifted_ranges: scratch.shifted_ranges.as_slice(),
        shifted_mins: scratch.shifted_mins.as_slice(),
        cell_mins: scratch.cell_mins.as_slice(),
        cell_maxs: scratch.cell_maxs.as_slice(),
    };
    let builder = eidos_mask::ThresholdActiveCellPackedWordMaskBuilder::new(build_config);
    let mut checksum = 0usize;
    for _ in 0..build_iters {
        let report = builder
            .build(
                args(),
                &mut scratch.packed_word_probe_mask,
                &mut scratch.packed_word_probe_build,
            )
            .expect("packed word frontend probe should accept cached grids");
        checksum = checksum
            .wrapping_add(report.active_cell_count)
            .wrapping_add(report.plan_op_count);
    }

    scratch
        .packed_word_probe_ccl
        .set_connectivity(eidos_mask::Connectivity::Eight);
    for _ in 0..ccl_iters {
        let report = builder
            .build(
                args(),
                &mut scratch.packed_word_probe_mask,
                &mut scratch.packed_word_probe_build,
            )
            .expect("packed word CCL probe should accept cached grids");
        let components = scratch
            .packed_word_probe_ccl
            .apply_bitmask_without_label_image_with_component_filter_and_run_merge_gap(
                &scratch.packed_word_probe_mask,
                eidos_mask::ComponentFilterConfig {
                    min_area: Some(432),
                    ..eidos_mask::ComponentFilterConfig::default()
                },
                build_config.merge_gap,
            )
            .expect("packed word CCL probe should accept direct word mask");
        checksum = checksum
            .wrapping_add(report.plan_op_count)
            .wrapping_add(components.items.len());
    }
    for _ in 0..run_ccl_iters {
        let report = builder
            .build(
                args(),
                &mut scratch.packed_word_probe_mask,
                &mut scratch.packed_word_probe_build,
            )
            .expect("packed word retained-run CCL probe should accept cached grids");
        let components = scratch
            .packed_word_probe_ccl
            .apply_bitmask_without_label_image_with_component_filter_run_merge_gap_and_runs(
                &scratch.packed_word_probe_mask,
                eidos_mask::ComponentFilterConfig {
                    min_area: Some(432),
                    ..eidos_mask::ComponentFilterConfig::default()
                },
                build_config.merge_gap,
                &mut scratch.packed_word_probe_runs,
                &mut scratch.packed_word_probe_row_offsets,
                &mut scratch.packed_word_probe_parent,
            )
            .expect("packed word retained-run CCL probe should accept direct word mask");
        checksum = checksum
            .wrapping_add(report.plan_op_count)
            .wrapping_add(components.items.len())
            .wrapping_add(scratch.packed_word_probe_runs.len());
    }
    if verify {
        builder
            .build(
                args(),
                &mut scratch.packed_word_probe_mask,
                &mut scratch.packed_word_probe_build,
            )
            .expect("packed word verifier should accept cached grids");
        let components = scratch
            .packed_word_probe_ccl
            .apply_bitmask_without_label_image_with_component_filter_run_merge_gap_and_runs(
                &scratch.packed_word_probe_mask,
                eidos_mask::ComponentFilterConfig::default(),
                build_config.merge_gap,
                &mut scratch.packed_word_probe_runs,
                &mut scratch.packed_word_probe_row_offsets,
                &mut scratch.packed_word_probe_parent,
            )
            .expect("packed word verifier should accept direct word mask");
        scratch.packed_word_probe_components.clear();
        scratch
            .packed_word_probe_components
            .extend_from_slice(components.items.as_slice());
    }
    std::hint::black_box(checksum);
}
