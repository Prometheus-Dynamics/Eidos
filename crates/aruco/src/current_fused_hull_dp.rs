use std::time::Instant;

use crate::{
    ArucoQuad, ArucoQuads, apriltag16h5_predecode_tables, predecode_quad_grid_pregate_passes,
    predecode_variants::push_unique_quad_variant,
};
use eidos_geometry::{point_quad_i_from_bounds, point_quad_i_passes_basic_filters};
use eidos_mask::ComponentGateMode;

use crate::runtime_env::{
    elapsed_us, sliver_diagonal_completion_config, trace_current_labeled_config,
};

use crate::roi_frontend_env::{RoiBox, Scratch};

fn append_sliver_diagonal_completion_variants(
    quad: ArucoQuad,
    frame_width: usize,
    frame_height: usize,
    dst: &mut ArucoQuads,
) {
    let config = sliver_diagonal_completion_config();

    let mut candidates = Vec::with_capacity(2);
    let mut scratch = eidos_contour::SliverDiagonalCompletionCleanScratch::default();
    eidos_contour::SliverDiagonalCompletionCleaner::new(
        eidos_contour::SliverDiagonalCompletionCleanConfig {
            min_major_len: config.min_major_len,
            min_aspect: config.min_aspect,
            ratio: config.ratio,
        },
    )
    .append_into(
        eidos_contour::SliverDiagonalCompletionCleanArgs {
            corners: quad.corners,
        },
        &mut scratch,
        &mut candidates,
    );
    for candidate in candidates {
        push_unique_quad_variant(
            dst,
            ArucoQuad {
                corners: candidate.corners,
            },
            frame_width,
            frame_height,
            usize::MAX,
        );
    }
}

pub(crate) struct CurrentHullDpResult {
    pub(crate) quads: Vec<ArucoQuad>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_current_hull_dp_quads_for_roots(
    scratch: &Scratch,
    roots: &[usize],
    no_span: usize,
    frame_width: usize,
    frame_height: usize,
    hull_dp_row_points: usize,
    hull_dp_row4_max_rows: usize,
    hull_dp_max_sampled_rows: usize,
    hull_large_area: usize,
    hull_large_max_rows: usize,
) -> CurrentHullDpResult {
    let mut quads = Vec::with_capacity(roots.len());
    collect_current_hull_dp_quads_for_roots_into(
        scratch,
        roots,
        no_span,
        frame_width,
        frame_height,
        hull_dp_row_points,
        hull_dp_row4_max_rows,
        hull_dp_max_sampled_rows,
        hull_large_area,
        hull_large_max_rows,
        &mut quads,
    );
    CurrentHullDpResult { quads }
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub(crate) fn collect_current_hull_dp_quads_for_roots_into(
    scratch: &Scratch,
    roots: &[usize],
    no_span: usize,
    frame_width: usize,
    frame_height: usize,
    hull_dp_row_points: usize,
    hull_dp_row4_max_rows: usize,
    hull_dp_max_sampled_rows: usize,
    hull_large_area: usize,
    hull_large_max_rows: usize,
    dst: &mut Vec<ArucoQuad>,
) -> usize {
    collect_current_hull_dp_quads_for_roots_into_with_active(
        scratch,
        roots,
        Some(&scratch.split_seen),
        no_span,
        frame_width,
        frame_height,
        hull_dp_row_points,
        hull_dp_row4_max_rows,
        hull_dp_max_sampled_rows,
        hull_large_area,
        hull_large_max_rows,
        dst,
    )
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn collect_current_hull_dp_quads_for_roots_into_with_active(
    scratch: &Scratch,
    roots: &[usize],
    active_roots: Option<&[u8]>,
    no_span: usize,
    frame_width: usize,
    frame_height: usize,
    hull_dp_row_points: usize,
    hull_dp_row4_max_rows: usize,
    hull_dp_max_sampled_rows: usize,
    hull_large_area: usize,
    hull_large_max_rows: usize,
    dst: &mut Vec<ArucoQuad>,
) -> usize {
    let config = trace_current_labeled_config();
    let hull_span_extrema = config.hull_span_extrema;
    let hull_span_extrema_only = hull_span_extrema && config.skip_hull_dp;
    let mut contour_scratch = eidos_contour::HullRowSpanChainHullDpQuadGateCleanScratch::default();
    let mut contour_quads = Vec::with_capacity(roots.len());
    let report = eidos_contour::HullRowSpanChainHullDpQuadGateCleaner::new(
        eidos_contour::HullRowSpanChainHullDpQuadGateCleanConfig {
            collect: eidos_contour::HullRowSpanChainHullDpQuadCollectCleanConfig {
                row_points: hull_dp_row_points,
                row4_max_rows: hull_dp_row4_max_rows,
                max_sampled_rows: hull_dp_max_sampled_rows,
                large_area: hull_large_area,
                large_max_rows: hull_large_max_rows,
                include_extrema_quad: hull_span_extrema,
                skip_hull_dp: hull_span_extrema_only,
            },
            union_gate: eidos_contour::HullDpUnionQuadGateCleanConfig::default(),
        },
    )
    .collect_into(
        eidos_contour::HullRowSpanChainHullDpQuadGateCleanArgs {
            collect: eidos_contour::HullRowSpanChainHullDpQuadCollectCleanArgs {
                roots,
                active_roots,
                no_span,
                row_spans: &scratch.trace_hull_row_spans,
                run_next: &scratch.trace_hull_run_next,
                run_heads: &scratch.trace_hull_run_heads,
                span_counts: &scratch.trace_hull_span_counts,
                component_x0: &scratch.cc_x0,
                component_y0: &scratch.cc_y0,
                component_x1: &scratch.cc_x1,
                component_y1: &scratch.cc_y1,
                frame_height,
            },
            frame_width,
        },
        &mut contour_scratch,
        &mut contour_quads,
    );

    eidos_contour::ContourExtremaQuadItemsAppendCleaner::new(
        eidos_contour::ContourExtremaQuadItemsAppendCleanConfig {
            filter_basic: true,
            reserve_for_source: true,
        },
    )
    .append(
        eidos_contour::ContourExtremaQuadItemsAppendCleanArgs {
            quads: contour_quads.as_slice(),
            items: dst,
        },
        &mut eidos_contour::ContourExtremaQuadItemsAppendScratch,
    );

    report.components
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_current_labeled_fused_runs_component_hull_dp_quads(
    scratch: &mut Scratch,
    frame_width: usize,
    frame_height: usize,
    frame_gray: Option<&[u8]>,
    rois: &[RoiBox],
    allow_sliver_variants: bool,
    component_gate_mode: ComponentGateMode,
    hull_dp_min_bbox_area: usize,
    hull_dp_row_points: usize,
    hull_dp_row4_max_rows: usize,
    hull_dp_max_sampled_rows: usize,
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    let no_span = usize::MAX;
    let labels = scratch.cc_parent.len();
    dst.items.clear();
    if labels == 0 {
        return Ok(());
    }
    let config = *trace_current_labeled_config();
    let skip_hull_dp = config.skip_hull_dp;
    let hull_gate_min_area = config.hull_gate_min_area;
    let hull_gate_max_area = config.hull_gate_max_area;
    let hull_gate_min_width = config.hull_gate_min_width;
    let hull_gate_min_height = config.hull_gate_min_height;
    let hull_gate_min_side = config.hull_gate_min_side;
    let hull_gate_min_aspect_x100 = config.hull_gate_min_aspect_x100;
    let hull_gate_max_density_x1000 = config.hull_gate_max_density_x1000;
    let hull_gate_min_density_x1000 = config.hull_gate_min_density_x1000;
    let hull_large_area = config.hull_large_area;
    let hull_large_max_rows = config.hull_large_max_rows;
    let early_sample_hull_spans = config.early_sample_hull_spans;
    let early_sample_min_bbox_height = config.early_sample_min_bbox_height;
    let active_early_sample = config.active_early_sample;
    let active_early_sample_min_bbox_height = config.active_early_sample_min_bbox_height;
    let hull_only = config.hull_only;
    let hull_extrema = config.hull_extrema;
    let hull_span_extrema = config.hull_span_extrema;
    let append_active_geom_alternates = config.append_active_geom_alternates;
    let active_min_area = config.active_min_area;
    let active_max_area = config.active_max_area;
    let active_bbox_only = config.active_bbox_only;
    let skip_hull_when_active = config.skip_hull_when_active;
    let skip_hull_when_active_max_area = config.skip_hull_when_active_max_area;
    let force_bbox_active_extrema = config.force_bbox_active_extrema;
    let bbox_active_extrema = config.bbox_active_extrema;
    let bbox_active_extrema_active_min_area = config.bbox_active_extrema_active_min_area;
    let bbox_active_extrema_active_max_area = config.bbox_active_extrema_active_max_area;
    let bbox_active_extrema_gate =
        eidos_contour::ComponentBoundaryBboxActiveExtremaGateCleaner::new(
            eidos_contour::ComponentBoundaryBboxActiveExtremaGateCleanConfig {
                force_bbox_active_extrema,
                active_min_area: bbox_active_extrema_active_min_area,
                active_max_area: bbox_active_extrema_active_max_area,
            },
        );
    let active_pregate_min_delta = config.active_pregate_min_delta;
    let active_pregate_min_range = config.active_pregate_min_range;
    let active_pregate_point_exact = config.active_pregate_point_exact;
    let active_pregate_point_max_hamming = config.active_pregate_point_max_hamming;
    let active_pregate_enabled = config.active_pregate_enabled;
    let active_pregate_frame = if active_pregate_enabled
        && frame_gray
            .map(|data| data.len() >= frame_width.saturating_mul(frame_height))
            .unwrap_or(false)
    {
        frame_gray
    } else {
        None
    };
    let profile_enabled = config.profile_enabled;
    let _profile_total_start = if profile_enabled {
        Some(Instant::now())
    } else {
        None
    };

    eidos_mask::ComponentBoundsEnsureCleaner::default().ensure(
        eidos_mask::ComponentBoundsEnsureArgs {
            label_count: labels,
            width: frame_width,
            height: frame_height,
            x0: &mut scratch.cc_x0,
            y0: &mut scratch.cc_y0,
            x1: &mut scratch.cc_x1,
            y1: &mut scratch.cc_y1,
            pixels: &mut scratch.cc_pixels,
        },
        &mut scratch.component_bounds_ensure,
    );
    let use_post_compact_runs = config.use_post_compact_runs
        && scratch.mask_cc_bounds_ready
        && !scratch.trace_fused_runs.is_empty();
    let chain_runs = config.chain_runs && !use_post_compact_runs;
    let onepass_geom = config.onepass_geom && !use_post_compact_runs && !chain_runs;
    let scan_cc_runs =
        config.scan_cc_runs && !use_post_compact_runs && !chain_runs && !onepass_geom;
    let scan_cc_run_count = scratch.cc_runs.len();
    let firstpass_extrema = config.firstpass_extrema && !use_post_compact_runs;
    let mut lazy_candidate_reset_enabled =
        config.lazy_candidate_reset_enabled && !chain_runs && !onepass_geom && !firstpass_extrema;
    let rois_full_frame =
        eidos_geometry::half_open_boxes_cover_full_frame(rois, frame_width, frame_height);
    let bounds_ready = !use_post_compact_runs
        && scratch.mask_cc_bounds_ready
        && scratch.cc_x0.len() >= labels
        && scratch.cc_y0.len() >= labels
        && scratch.cc_x1.len() >= labels
        && scratch.cc_y1.len() >= labels
        && scratch.cc_pixels.len() >= labels;
    let run_labels_rooted = scratch.mask_cc_run_labels_rooted;
    let parent_labels_compressed = config.parent_labels_compressed && !run_labels_rooted;
    let prebuilt_current_geom = config.use_prebuilt_current_geom
        && scratch.trace_current_geom_ready
        && bounds_ready
        && scratch.trace_min_sum.len() >= labels
        && scratch.trace_points_seen.len() >= labels
        && scratch.trace_hull_run_heads.len() >= labels;
    let prebuilt_current_chains = config.use_prebuilt_current_chains
        && scratch.trace_current_chains_ready
        && bounds_ready
        && scratch.trace_root_run_heads.len() >= labels
        && scratch.trace_root_run_tails.len() >= labels
        && scratch.trace_root_run_next.len() >= scratch.cc_runs.len();
    let prebuilt_current_extrema = (prebuilt_current_geom && scratch.trace_current_extrema_ready)
        || (config.use_prebuilt_current_extrema
            && (bounds_ready || prebuilt_current_chains)
            && scratch.trace_current_extrema_ready
            && scratch.trace_min_sum.len() >= labels
            && scratch.trace_points_seen.len() >= labels);
    let trust_current_run_bounds = config.trust_current_run_bounds
        && scratch.mask_cc_labels_ready
        && frame_width <= u16::MAX as usize
        && frame_height <= u16::MAX as usize;
    let use_prepared_candidate_roots = config.use_prepared_candidate_roots
        && hull_only
        && !skip_hull_dp
        && !active_pregate_enabled
        && !skip_hull_when_active
        && !config.build_candidate_roots
        && !config.retain_candidate_roots
        && !scratch.trace_candidate_roots.is_empty();
    if prebuilt_current_extrema {
        lazy_candidate_reset_enabled = false;
    }
    if !skip_hull_dp && !prebuilt_current_geom {
        lazy_candidate_reset_enabled = false;
    }
    if config.prepared_hull_fast
        && use_prepared_candidate_roots
        && prebuilt_current_geom
        && prebuilt_current_extrema
        && !hull_extrema
        && !hull_span_extrema
        && !append_active_geom_alternates
        && hull_gate_min_width == 0
        && hull_gate_min_height == 0
        && !allow_sliver_variants
    {
        let hull_dp_row4_max_rows = if hull_dp_row4_max_rows == 0 {
            usize::MAX
        } else {
            hull_dp_row4_max_rows
        };
        collect_current_hull_dp_quads_for_roots_into_with_active(
            scratch,
            scratch.trace_candidate_roots.as_slice(),
            None,
            no_span,
            frame_width,
            frame_height,
            hull_dp_row_points,
            hull_dp_row4_max_rows,
            hull_dp_max_sampled_rows,
            hull_large_area,
            hull_large_max_rows,
            &mut dst.items,
        );
        return Ok(());
    }
    eidos_contour::ComponentBoundaryTraceWorkspacePrepareCleaner::default().prepare(
        eidos_contour::ComponentBoundaryTraceWorkspacePrepareCleanArgs {
            labels,
            run_count: scratch.cc_runs.len(),
            scan_run_count: scan_cc_run_count,
            no_span,
            skip_hull_dp,
            chain_runs,
            prebuilt_current_geom,
            split_active: &mut scratch.split_active,
            split_seen: &mut scratch.split_seen,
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
        &mut scratch.component_boundary_trace_workspace_prepare,
    );

    let active_hull_rooted_span_config =
        eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanConfig {
            chain_by_root: false,
            build_hull_spans: true,
            skip_extrema_for_hull: false,
            no_run: no_span,
            hull_row_sample: eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig {
                enabled: early_sample_hull_spans,
                min_bbox_height: early_sample_min_bbox_height,
                max_sampled_rows: hull_dp_max_sampled_rows,
                large_area: hull_large_area,
                large_max_rows: hull_large_max_rows,
            },
            active_row_sample: eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig {
                enabled: active_early_sample,
                min_bbox_height: active_early_sample_min_bbox_height,
                max_sampled_rows: hull_dp_max_sampled_rows,
                large_area: hull_large_area,
                large_max_rows: hull_large_max_rows,
            },
        };
    let active_hull_rooted_span_frame_width = if trust_current_run_bounds {
        usize::MAX
    } else {
        frame_width
    };
    let active_hull_rooted_span_frame_height = if trust_current_run_bounds {
        usize::MAX
    } else {
        frame_height
    };

    let profile_first_start = if profile_enabled {
        Some(Instant::now())
    } else {
        None
    };
    if prebuilt_current_geom || prebuilt_current_chains {
        // Geometry or root run chains were built while preparing current labeled runs.
        if prebuilt_current_chains {
            eidos_contour::ComponentBoundaryRootWorkspaceResetCleaner::new(
                eidos_contour::ComponentBoundaryRootWorkspaceResetCleanConfig {
                    reset_extrema: !prebuilt_current_extrema,
                    reset_hull: !skip_hull_dp,
                    reset_chains: false,
                },
            )
            .reset(
                eidos_contour::ComponentBoundaryRootWorkspaceResetCleanArgs {
                    roots: scratch.trace_touched_roots.as_slice(),
                    no_span,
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
                    root_run_heads: &mut scratch.trace_root_run_heads,
                    root_run_tails: &mut scratch.trace_root_run_tails,
                },
                &mut scratch.component_boundary_root_workspace_reset,
            );
            eidos_contour::ComponentBoundaryHullChainBufferReserveCleaner::new(
                eidos_contour::ComponentBoundaryHullChainBufferReserveCleanConfig {
                    enabled: !skip_hull_dp,
                },
            )
            .reserve(
                eidos_contour::ComponentBoundaryHullChainBufferReserveCleanArgs {
                    target_run_count: scratch.cc_runs.len(),
                    hull_run_next: &mut scratch.trace_hull_run_next,
                    hull_row_spans: &mut scratch.trace_hull_row_spans,
                },
                &mut scratch.component_boundary_hull_chain_buffer_reserve,
            );
        }
    } else if use_post_compact_runs {
        eidos_contour::ComponentBoundaryRootWorkspaceResetCleaner::new(
            eidos_contour::ComponentBoundaryRootWorkspaceResetCleanConfig {
                reset_extrema: true,
                reset_hull: !skip_hull_dp,
                reset_chains: false,
            },
        )
        .reset(
            eidos_contour::ComponentBoundaryRootWorkspaceResetCleanArgs {
                roots: scratch.trace_touched_roots.as_slice(),
                no_span,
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
                root_run_heads: &mut scratch.trace_root_run_heads,
                root_run_tails: &mut scratch.trace_root_run_tails,
            },
            &mut scratch.component_boundary_root_workspace_reset,
        );
        eidos_contour::ComponentBoundaryHullChainBufferReserveCleaner::new(
            eidos_contour::ComponentBoundaryHullChainBufferReserveCleanConfig {
                enabled: !skip_hull_dp,
            },
        )
        .reserve(
            eidos_contour::ComponentBoundaryHullChainBufferReserveCleanArgs {
                target_run_count: scratch.trace_fused_runs.len(),
                hull_run_next: &mut scratch.trace_hull_run_next,
                hull_row_spans: &mut scratch.trace_hull_row_spans,
            },
            &mut scratch.component_boundary_hull_chain_buffer_reserve,
        );
    } else {
        eidos_mask::TraceComponentRunPackedWorkspacePrepareCleaner::new(
            eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanConfig {
                refresh_touched_roots: true,
                refresh_build_from_bounds: bounds_ready,
                refresh_reuse_existing: run_labels_rooted && config.reuse_bounds_touched_roots,
                reserve_for_target: !scan_cc_runs,
                clear_when_not_reserving: false,
            },
        )
        .prepare(
            eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanArgs {
                parent: scratch.cc_parent.as_slice(),
                pixels: scratch.cc_pixels.as_slice(),
                touched_roots: &mut scratch.trace_touched_roots,
                target_run_count: scratch.cc_runs.len(),
                packed_runs: &mut scratch.trace_fused_runs,
            },
            &mut scratch.trace_component_run_packed_workspace_prepare,
        );
        if bounds_ready {
            eidos_contour::ComponentBoundaryRootWorkspaceResetMaybeCleaner::default().reset(
                eidos_contour::ComponentBoundaryRootWorkspaceResetMaybeCleanArgs {
                    roots: scratch.trace_touched_roots.as_slice(),
                    no_span,
                    prebuilt_extrema: prebuilt_current_extrema,
                    skip_hull: skip_hull_dp,
                    chain_runs,
                    lazy_candidate_reset: lazy_candidate_reset_enabled,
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
                    root_run_heads: &mut scratch.trace_root_run_heads,
                    root_run_tails: &mut scratch.trace_root_run_tails,
                },
                &mut scratch.component_boundary_root_workspace_reset_maybe,
            );
            let needs_bounds_ready_run_scan = chain_runs
                || onepass_geom
                || !scan_cc_runs
                || firstpass_extrema
                || !run_labels_rooted;
            if needs_bounds_ready_run_scan {
                eidos_mask::TraceComponentRunRootScanCleaner::new(
                    eidos_mask::TraceComponentRunRootScanCleanConfig {
                        run_labels_rooted,
                        parent_labels_compressed,
                        normalize_run_label: scan_cc_runs,
                        chain_runs,
                        onepass_geom,
                        scan_runs_only: scan_cc_runs,
                        firstpass_extrema,
                        onepass_include_hull: !skip_hull_dp,
                    },
                )
                .scan(
                    eidos_mask::TraceComponentRunRootScanCleanArgs {
                        runs: &mut scratch.cc_runs,
                        parent: &scratch.cc_parent,
                        label_count: labels,
                        no_run: no_span,
                        run_heads: &mut scratch.trace_root_run_heads,
                        run_tails: &mut scratch.trace_root_run_tails,
                        run_next: &mut scratch.trace_root_run_next,
                        packed_runs: &mut scratch.trace_fused_runs,
                        spans: &mut scratch.trace_component_run_root_scan_spans,
                    },
                    &mut scratch.trace_component_run_root_scan,
                );
                eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleaner::new(
                    active_hull_rooted_span_config,
                )
                .process(
                    eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanArgs {
                        spans: scratch.trace_component_run_root_scan_spans.as_slice(),
                        active: true,
                        component_x0: scratch.cc_x0.as_slice(),
                        component_y0: scratch.cc_y0.as_slice(),
                        component_x1: scratch.cc_x1.as_slice(),
                        component_y1: scratch.cc_y1.as_slice(),
                        frame_width: active_hull_rooted_span_frame_width,
                        frame_height: active_hull_rooted_span_frame_height,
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
                    &mut scratch.active_hull_rooted_run_span_boundary_extrema,
                );
            }
        } else {
            eidos_mask::TraceComponentRunRootBoundsScanCleaner::new(
                eidos_mask::TraceComponentRunRootBoundsScanCleanConfig {
                    run_labels_rooted,
                    parent_labels_compressed,
                    normalize_run_label: scan_cc_runs,
                    chain_runs,
                    onepass_geom,
                    scan_runs_only: scan_cc_runs,
                    firstpass_extrema,
                    onepass_include_hull: !skip_hull_dp,
                },
            )
            .scan(
                eidos_mask::TraceComponentRunRootBoundsScanCleanArgs {
                    runs: &mut scratch.cc_runs,
                    parent: &scratch.cc_parent,
                    label_count: labels,
                    no_run: no_span,
                    active_roots: &mut scratch.split_seen,
                    touched_roots: &mut scratch.trace_touched_roots,
                    x0: &mut scratch.cc_x0,
                    y0: &mut scratch.cc_y0,
                    x1: &mut scratch.cc_x1,
                    y1: &mut scratch.cc_y1,
                    pixels: &mut scratch.cc_pixels,
                    run_heads: &mut scratch.trace_root_run_heads,
                    run_tails: &mut scratch.trace_root_run_tails,
                    run_next: &mut scratch.trace_root_run_next,
                    packed_runs: &mut scratch.trace_fused_runs,
                    new_roots: &mut scratch.trace_component_run_root_bounds_scan_new_roots,
                    spans: &mut scratch.trace_component_run_root_bounds_scan_spans,
                },
                &mut scratch.trace_component_run_root_bounds_scan,
            );
            if !scratch
                .trace_component_run_root_bounds_scan_new_roots
                .is_empty()
            {
                eidos_contour::ComponentBoundaryRootWorkspaceResetCleaner::new(
                    eidos_contour::ComponentBoundaryRootWorkspaceResetCleanConfig {
                        reset_extrema: true,
                        reset_hull: !skip_hull_dp,
                        reset_chains: chain_runs,
                    },
                )
                .reset(
                    eidos_contour::ComponentBoundaryRootWorkspaceResetCleanArgs {
                        roots: scratch
                            .trace_component_run_root_bounds_scan_new_roots
                            .as_slice(),
                        no_span,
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
                        root_run_heads: &mut scratch.trace_root_run_heads,
                        root_run_tails: &mut scratch.trace_root_run_tails,
                    },
                    &mut scratch.component_boundary_root_workspace_reset,
                );
            }
            eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleaner::new(
                active_hull_rooted_span_config,
            )
            .process(
                eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanArgs {
                    spans: scratch
                        .trace_component_run_root_bounds_scan_spans
                        .as_slice(),
                    active: true,
                    component_x0: scratch.cc_x0.as_slice(),
                    component_y0: scratch.cc_y0.as_slice(),
                    component_x1: scratch.cc_x1.as_slice(),
                    component_y1: scratch.cc_y1.as_slice(),
                    frame_width: active_hull_rooted_span_frame_width,
                    frame_height: active_hull_rooted_span_frame_height,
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
                &mut scratch.active_hull_rooted_run_span_boundary_extrema,
            );
        }
    }
    let _profile_first_us = profile_first_start.map(elapsed_us).unwrap_or(0.0);

    let profile_gate_start = if profile_enabled {
        Some(Instant::now())
    } else {
        None
    };
    if use_prepared_candidate_roots {
        eidos_contour::ComponentBoundaryPreparedCandidateRootFlagsCleaner::new(
            eidos_contour::ComponentBoundaryPreparedCandidateRootFlagsCleanConfig {
                min_width: hull_gate_min_width,
                min_height: hull_gate_min_height,
            },
        )
        .mark(
            eidos_contour::ComponentBoundaryPreparedCandidateRootFlagsCleanArgs {
                roots: scratch.trace_candidate_roots.as_slice(),
                x0: scratch.cc_x0.as_slice(),
                y0: scratch.cc_y0.as_slice(),
                x1: scratch.cc_x1.as_slice(),
                y1: scratch.cc_y1.as_slice(),
                active_roots: &mut scratch.split_active,
                hull_roots: &mut scratch.split_seen,
            },
            &mut scratch.component_boundary_prepared_candidate_root_flags,
        );
    } else {
        eidos_contour::ComponentBoundaryRootRoleClassifyCleaner::new(
            eidos_contour::ComponentBoundaryRootRoleClassifyCleanConfig {
                require_roi_intersection: !rois_full_frame
                    && !config.ignore_roi_gate
                    && !config.trace_rois_from_current_components,
                active_enabled: !hull_only,
                active_min_bbox_area: active_min_area,
                active_max_bbox_area: active_max_area,
                active_prefilter: component_gate_mode.prefilter_config(),
                hull_enabled: !skip_hull_dp,
                hull_role_gate: eidos_contour::ComponentBoundaryRootRoleGateCleanConfig {
                    min_bbox_area: hull_gate_min_area,
                    max_bbox_area: hull_gate_max_area,
                    min_width: hull_gate_min_width,
                    min_height: hull_gate_min_height,
                    min_side: hull_gate_min_side,
                    min_aspect_x100: hull_gate_min_aspect_x100,
                    min_density_x1000: hull_gate_min_density_x1000,
                    max_density_x1000: hull_gate_max_density_x1000,
                },
                hull_gate: Some(eidos_contour::HullDpUnionBboxGateCleanConfig {
                    min_bbox_area: hull_dp_min_bbox_area,
                    ..eidos_contour::HullDpUnionBboxGateCleanConfig::default()
                }),
            },
        )
        .classify_into(
            eidos_contour::ComponentBoundaryRootRoleClassifyCleanArgs {
                parent: scratch.cc_parent.as_slice(),
                x0: scratch.cc_x0.as_slice(),
                y0: scratch.cc_y0.as_slice(),
                x1: scratch.cc_x1.as_slice(),
                y1: scratch.cc_y1.as_slice(),
                pixels: scratch.cc_pixels.as_slice(),
                roots: Some(scratch.trace_touched_roots.as_slice()),
                required_roots: None,
                rois,
                frame_width,
                frame_height,
            },
            &mut scratch.component_boundary_root_role_classify,
            &mut scratch.split_active,
            &mut scratch.split_seen,
            &mut scratch.component_boundary_roots,
        );
        let touched_roots = scratch.trace_touched_roots.clone();
        for root in touched_roots {
            let bbox = RoiBox {
                x0: scratch.cc_x0[root].min(frame_width),
                y0: scratch.cc_y0[root].min(frame_height),
                x1: scratch.cc_x1[root].min(frame_width),
                y1: scratch.cc_y1[root].min(frame_height),
            };
            let bbox_area = bbox
                .x1
                .saturating_sub(bbox.x0)
                .saturating_mul(bbox.y1.saturating_sub(bbox.y0));
            if skip_hull_when_active
                && scratch.split_seen[root] != 0
                && scratch.split_active[root] != 0
                && (skip_hull_when_active_max_area == 0
                    || bbox_area <= skip_hull_when_active_max_area)
                && bbox_active_extrema_gate
                    .evaluate(
                        eidos_contour::ComponentBoundaryBboxActiveExtremaGateCleanArgs {
                            x0: scratch.cc_x0[root],
                            y0: scratch.cc_y0[root],
                            x1: scratch.cc_x1[root],
                            y1: scratch.cc_y1[root],
                        },
                        &mut scratch.component_boundary_bbox_active_extrema_gate,
                    )
                    .passed
            {
                scratch.split_seen[root] = 0;
            }
            if active_pregate_enabled
                && scratch.split_seen[root] != 0
                && scratch.split_active[root] != 0
                && let Some(data) = active_pregate_frame
            {
                let active_extrema_allowed = !active_bbox_only
                    && bbox_active_extrema_gate
                        .evaluate(
                            eidos_contour::ComponentBoundaryBboxActiveExtremaGateCleanArgs {
                                x0: scratch.cc_x0[root],
                                y0: scratch.cc_y0[root],
                                x1: scratch.cc_x1[root],
                                y1: scratch.cc_y1[root],
                            },
                            &mut scratch.component_boundary_bbox_active_extrema_gate,
                        )
                        .passed;
                let quad = if active_extrema_allowed {
                    eidos_contour::boundary_extrema_quad_from_slots(
                        i32::MAX,
                        i32::MIN,
                        i32::MAX,
                        i32::MIN,
                        scratch.trace_min_sum_point[root],
                        scratch.trace_max_sum_point[root],
                        scratch.trace_min_diff_point[root],
                        scratch.trace_max_diff_point[root],
                        scratch.trace_points_seen[root],
                    )
                    .map(|quad| ArucoQuad::from(quad.corners))
                } else if bbox_active_extrema {
                    Some(ArucoQuad::from(point_quad_i_from_bounds(
                        bbox.x0 as i32,
                        bbox.y0 as i32,
                        bbox.x1 as i32,
                        bbox.y1 as i32,
                    )))
                } else {
                    None
                };
                if let Some(quad) = quad {
                    let tables = apriltag16h5_predecode_tables();
                    if point_quad_i_passes_basic_filters(quad.corners)
                        && predecode_quad_grid_pregate_passes(
                            data,
                            frame_width,
                            frame_height,
                            quad,
                            active_pregate_min_delta,
                            active_pregate_min_range,
                            active_pregate_point_exact,
                            active_pregate_point_max_hamming,
                            &tables.0,
                            &tables.1,
                        )
                    {
                        scratch.split_seen[root] = 0;
                    }
                }
            }
            let root_is_candidate =
                scratch.split_seen[root] != 0 || scratch.split_active[root] != 0;
            if lazy_candidate_reset_enabled && root_is_candidate {
                eidos_contour::ComponentBoundaryRootWorkspaceResetCleaner::new(
                    eidos_contour::ComponentBoundaryRootWorkspaceResetCleanConfig {
                        reset_extrema: true,
                        reset_hull: !skip_hull_dp,
                        reset_chains: false,
                    },
                )
                .reset(
                    eidos_contour::ComponentBoundaryRootWorkspaceResetCleanArgs {
                        roots: std::slice::from_ref(&root),
                        no_span,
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
                        root_run_heads: &mut scratch.trace_root_run_heads,
                        root_run_tails: &mut scratch.trace_root_run_tails,
                    },
                    &mut scratch.component_boundary_root_workspace_reset,
                );
            }
        }
        if config.build_candidate_roots {
            eidos_contour::ComponentBoundaryCandidateRootListCleaner::new(
                eidos_contour::ComponentBoundaryCandidateRootListCleanConfig {
                    clear_dst: true,
                    reserve_for_roots: true,
                },
            )
            .build(
                eidos_contour::ComponentBoundaryCandidateRootListCleanArgs {
                    roots: scratch.trace_touched_roots.as_slice(),
                    active_roots: scratch.split_active.as_slice(),
                    hull_roots: scratch.split_seen.as_slice(),
                    dst: &mut scratch.trace_candidate_roots,
                },
                &mut scratch.component_boundary_candidate_root_list,
            );
        }
    }
    if config.retain_candidate_roots {
        eidos_contour::ComponentBoundaryCandidateRootRetainCleaner::default().retain(
            eidos_contour::ComponentBoundaryCandidateRootRetainCleanArgs {
                roots: &mut scratch.trace_touched_roots,
                active_roots: scratch.split_active.as_slice(),
                hull_roots: scratch.split_seen.as_slice(),
            },
            &mut scratch.component_boundary_candidate_root_retain,
        );
    }
    let trace_candidate_roots_enabled =
        config.build_candidate_roots || use_prepared_candidate_roots;
    let trace_root_count = if trace_candidate_roots_enabled {
        scratch.trace_candidate_roots.len()
    } else {
        scratch.trace_touched_roots.len()
    };
    let _profile_gate_us = profile_gate_start.map(elapsed_us).unwrap_or(0.0);

    let _profile_process_us = {
        let process_by_bbox_rows = config.process_by_bbox_rows
            && scan_cc_runs
            && bounds_ready
            && run_labels_rooted
            && scratch.cc_row_offsets.len() >= frame_height.saturating_add(1);
        let packed_run_flags = !process_by_bbox_rows
            && config.packed_run_flags
            && (scan_cc_runs || use_post_compact_runs)
            && !component_gate_mode.uses_support_gate();
        let trace_roots = if trace_candidate_roots_enabled {
            scratch.trace_candidate_roots.as_slice()
        } else {
            scratch.trace_touched_roots.as_slice()
        };
        eidos_contour::ComponentBoundaryRootTraceFlagsCleaner::new(
            eidos_contour::ComponentBoundaryRootTraceFlagsCleanConfig {
                active_bbox_only,
                firstpass_extrema,
                prebuilt_extrema: prebuilt_current_extrema,
                hull_extrema,
                append_active_geom_alternates,
                force_bbox_active_extrema,
                bbox_active_min_area: bbox_active_extrema_active_min_area,
                bbox_active_max_area: bbox_active_extrema_active_max_area,
                packed_run_flags,
            },
        )
        .prepare(
            eidos_contour::ComponentBoundaryRootTraceFlagsCleanArgs {
                roots: trace_roots,
                label_count: labels,
                hull_roots: scratch.split_seen.as_slice(),
                active_roots: scratch.split_active.as_slice(),
                x0: scratch.cc_x0.as_slice(),
                y0: scratch.cc_y0.as_slice(),
                x1: scratch.cc_x1.as_slice(),
                y1: scratch.cc_y1.as_slice(),
                active_extrema_bits: &mut scratch.trace_active_extrema_bits,
                support_bits: &mut scratch.trace_support_bits,
            },
            &mut scratch.component_boundary_root_trace_flags,
        );

        let profile_process_start = if profile_enabled {
            Some(Instant::now())
        } else {
            None
        };
        let run_frame_width = if trust_current_run_bounds {
            usize::MAX
        } else {
            frame_width
        };
        let run_frame_height = if trust_current_run_bounds {
            usize::MAX
        } else {
            frame_height
        };
        let hull_row_sample = eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig {
            enabled: early_sample_hull_spans,
            min_bbox_height: early_sample_min_bbox_height,
            max_sampled_rows: hull_dp_max_sampled_rows,
            large_area: hull_large_area,
            large_max_rows: hull_large_max_rows,
        };
        let active_row_sample = eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig {
            enabled: active_early_sample,
            min_bbox_height: active_early_sample_min_bbox_height,
            max_sampled_rows: hull_dp_max_sampled_rows,
            large_area: hull_large_area,
            large_max_rows: hull_large_max_rows,
        };
        let active_extrema_roots = if trace_candidate_roots_enabled {
            scratch.trace_candidate_roots.as_slice()
        } else {
            scratch.trace_touched_roots.as_slice()
        };
        eidos_contour::ActiveHullRunBoundaryExtremaProcessSelectCleaner::new(
            eidos_contour::ActiveHullRunBoundaryExtremaProcessSelectCleanConfig {
                prebuilt_current_geom,
                process_by_bbox_rows,
                chain_runs,
                prebuilt_current_chains,
                scan_cc_runs,
                onepass_geom,
                no_run: no_span,
                hull_row_sample,
                active_row_sample,
            },
        )
        .process(
            eidos_contour::ActiveHullRunBoundaryExtremaProcessSelectCleanArgs {
                roots: active_extrema_roots,
                cc_runs: scratch.cc_runs.as_slice(),
                fused_runs: scratch.trace_fused_runs.as_slice(),
                row_offsets: scratch.cc_row_offsets.as_slice(),
                active_roots: scratch.trace_active_extrema_bits.as_slice(),
                hull_roots: scratch.split_seen.as_slice(),
                root_run_heads: scratch.trace_root_run_heads.as_slice(),
                root_run_next: scratch.trace_root_run_next.as_slice(),
                component_x0: scratch.cc_x0.as_slice(),
                component_y0: scratch.cc_y0.as_slice(),
                component_x1: scratch.cc_x1.as_slice(),
                component_y1: scratch.cc_y1.as_slice(),
                frame_width: run_frame_width,
                frame_height: run_frame_height,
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
            &mut scratch.active_hull_run_boundary_extrema_process_select,
        );
        profile_process_start.map(elapsed_us).unwrap_or(0.0)
    };

    let profile_emit_start = if profile_enabled {
        Some(Instant::now())
    } else {
        None
    };
    let active_extrema_roots = if trace_candidate_roots_enabled {
        scratch.trace_candidate_roots.as_slice()
    } else {
        scratch.trace_touched_roots.as_slice()
    };
    scratch.boundary_extrema_slot_quads.clear();
    scratch
        .boundary_extrema_slot_quads
        .reserve(active_extrema_roots.len());
    eidos_contour::BoundaryExtremaSlotQuadBatchCleaner::default().find_into(
        eidos_contour::BoundaryExtremaSlotQuadBatchCleanArgs {
            roots: active_extrema_roots,
            active_roots: None,
            skip_roots: None,
            min_sum_point: &scratch.trace_min_sum_point,
            max_sum_point: &scratch.trace_max_sum_point,
            min_diff_point: &scratch.trace_min_diff_point,
            max_diff_point: &scratch.trace_max_diff_point,
            points_seen: &scratch.trace_points_seen,
        },
        &mut scratch.boundary_extrema_slot_quad_batch,
        &mut scratch.boundary_extrema_slot_quads,
    );
    eidos_contour::ComponentBoundaryActiveExtremaQuadEmitCleaner::new(
        eidos_contour::ComponentBoundaryActiveExtremaQuadEmitCleanConfig {
            active_bbox_only,
            bbox_active_extrema,
            hull_extrema,
            append_active_geom_alternates,
            filter_basic: true,
            bbox_gate: eidos_contour::ComponentBoundaryBboxActiveExtremaGateCleanConfig {
                force_bbox_active_extrema,
                active_min_area: bbox_active_extrema_active_min_area,
                active_max_area: bbox_active_extrema_active_max_area,
            },
        },
    )
    .emit(
        eidos_contour::ComponentBoundaryActiveExtremaQuadEmitCleanArgs {
            roots: active_extrema_roots,
            active_roots: scratch.split_active.as_slice(),
            hull_roots: scratch.split_seen.as_slice(),
            x0: scratch.cc_x0.as_slice(),
            y0: scratch.cc_y0.as_slice(),
            x1: scratch.cc_x1.as_slice(),
            y1: scratch.cc_y1.as_slice(),
            frame_width,
            frame_height,
            active_extrema_quads: scratch.boundary_extrema_slot_quads.as_slice(),
            dst: &mut scratch.component_boundary_active_extrema_quad_candidates,
        },
        &mut scratch.component_boundary_active_extrema_quad_emit,
    );
    dst.items.reserve(
        dst.items.len().saturating_add(
            scratch
                .component_boundary_active_extrema_quad_candidates
                .len(),
        ),
    );
    for candidate in scratch
        .component_boundary_active_extrema_quad_candidates
        .iter()
        .copied()
    {
        let quad = ArucoQuad::from(candidate.quad.corners);
        dst.items.push(quad);
        if allow_sliver_variants && candidate.append_sliver_variants {
            append_sliver_diagonal_completion_variants(quad, frame_width, frame_height, dst);
        }
    }
    let _profile_emit_us = profile_emit_start.map(elapsed_us).unwrap_or(0.0);

    if skip_hull_dp && !hull_span_extrema {
        return Ok(());
    }

    let profile_hull_start = if profile_enabled {
        Some(Instant::now())
    } else {
        None
    };
    let hull_dp_row4_max_rows = if hull_dp_row4_max_rows == 0 {
        usize::MAX
    } else {
        hull_dp_row4_max_rows
    };
    let parallel_hull = config.parallel_hull && trace_root_count >= config.parallel_hull_min_roots;
    let hull_roots = if trace_candidate_roots_enabled {
        scratch.trace_candidate_roots.as_slice()
    } else {
        scratch.trace_touched_roots.as_slice()
    };
    if parallel_hull {
        let mid = hull_roots.len() / 2;
        let (left_roots, right_roots) = hull_roots.split_at(mid);
        let (mut left, mut right) = crate::parallel::join(
            || {
                collect_current_hull_dp_quads_for_roots(
                    scratch,
                    left_roots,
                    no_span,
                    frame_width,
                    frame_height,
                    hull_dp_row_points,
                    hull_dp_row4_max_rows,
                    hull_dp_max_sampled_rows,
                    hull_large_area,
                    hull_large_max_rows,
                )
            },
            || {
                collect_current_hull_dp_quads_for_roots(
                    scratch,
                    right_roots,
                    no_span,
                    frame_width,
                    frame_height,
                    hull_dp_row_points,
                    hull_dp_row4_max_rows,
                    hull_dp_max_sampled_rows,
                    hull_large_area,
                    hull_large_max_rows,
                )
            },
        );
        dst.items.append(&mut left.quads);
        dst.items.append(&mut right.quads);
    } else {
        collect_current_hull_dp_quads_for_roots_into(
            scratch,
            hull_roots,
            no_span,
            frame_width,
            frame_height,
            hull_dp_row_points,
            hull_dp_row4_max_rows,
            hull_dp_max_sampled_rows,
            hull_large_area,
            hull_large_max_rows,
            &mut dst.items,
        );
    }
    let _profile_hull_us = profile_hull_start.map(elapsed_us).unwrap_or(0.0);
    Ok(())
}
