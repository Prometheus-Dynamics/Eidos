use crate::ArucoQuads;
use crate::runtime_env::{
    current_component_boundary_trace_config, current_subcomponent_boundary_trace_config,
};

use crate::roi_frontend_env::{RoiBox, Scratch};

pub(crate) fn append_current_labeled_component_boundary_extrema_quads(
    scratch: &mut Scratch,
    frame_width: usize,
    frame_height: usize,
    rois: &[RoiBox],
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    const MIN_COMPONENT_BBOX_AREA: usize = 1024;

    if rois.is_empty() {
        return Ok(());
    }
    let labels = scratch.cc_parent.len();
    let has_run_source = !scratch.cc_runs.is_empty()
        || (scratch.trace_current_geom_ready && scratch.trace_current_extrema_ready);
    if labels == 0
        || !has_run_source
        || scratch.cc_x0.len() < labels
        || scratch.cc_y0.len() < labels
        || scratch.cc_x1.len() < labels
        || scratch.cc_y1.len() < labels
        || scratch.cc_pixels.len() < labels
    {
        return Ok(());
    }
    let rois_full_frame =
        eidos_geometry::half_open_boxes_cover_full_frame(rois, frame_width, frame_height);
    let boundary_env = current_component_boundary_trace_config();
    eidos_contour::ComponentBoundaryExtremaWorkspacePrepareCleaner::default().prepare(
        eidos_contour::ComponentBoundaryExtremaWorkspacePrepareArgs {
            labels,
            split_active: &mut scratch.split_active,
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
        &mut scratch.component_boundary_extrema_workspace_prepare,
    );
    let use_prebuilt_extrema = eidos_contour::ComponentBoundaryExtremaReadyResetCleaner::default()
        .reset(
            eidos_contour::ComponentBoundaryExtremaReadyResetArgs {
                labels,
                current_extrema_ready: scratch.trace_current_extrema_ready,
                min_sum: &mut scratch.trace_min_sum,
                max_sum: &mut scratch.trace_max_sum,
                min_diff: &mut scratch.trace_min_diff,
                max_diff: &mut scratch.trace_max_diff,
                points_seen: &mut scratch.trace_points_seen,
            },
            &mut scratch.component_boundary_extrema_ready_reset,
        )
        .use_prebuilt_extrema;

    let use_touched_roots = !scratch.trace_touched_roots.is_empty();
    let root_list = if use_touched_roots {
        Some(scratch.trace_touched_roots.as_slice())
    } else {
        None
    };
    let active_report = eidos_contour::ComponentBoundaryActiveRootSelectCleaner::new(
        eidos_contour::ComponentBoundaryActiveRootSelectCleanConfig {
            select: eidos_contour::ComponentBoundaryRootSelectCleanConfig {
                min_bbox_area: MIN_COMPONENT_BBOX_AREA,
                min_side: boundary_env.min_side,
                require_roi_intersection: !rois_full_frame,
                prefilter: None,
                hull_gate: None,
            },
            clear_flags: false,
        },
    )
    .select_into(
        eidos_contour::ComponentBoundaryActiveRootSelectCleanArgs {
            parent: scratch.cc_parent.as_slice(),
            x0: scratch.cc_x0.as_slice(),
            y0: scratch.cc_y0.as_slice(),
            x1: scratch.cc_x1.as_slice(),
            y1: scratch.cc_y1.as_slice(),
            pixels: scratch.cc_pixels.as_slice(),
            roots: root_list,
            required_roots: None,
            rois,
            frame_width,
            frame_height,
            label_count: labels,
            active_flags: scratch.split_active.as_mut_slice(),
        },
        &mut scratch.component_boundary_active_root_select,
        &mut scratch.component_boundary_roots,
        &mut scratch.component_boundary_active_roots,
    );
    let active_count = active_report.active_list.active_roots;
    if active_count == 0 {
        return Ok(());
    }

    if boundary_env.subcomponents {
        return append_current_run_subcomponent_boundary_extrema_quads(
            scratch,
            frame_width,
            frame_height,
            rois,
            dst,
        );
    }

    if boundary_env.hybrid_subcomponents && use_prebuilt_extrema {
        scratch.boundary_extrema_slot_roots.clear();
        scratch.boundary_extrema_slot_roots.reserve(active_count);
        dst.items.reserve(active_count);

        let partition_report =
            eidos_contour::ComponentBoundaryHybridSubcomponentPartitionCleaner::new(
                eidos_contour::ComponentBoundaryHybridSubcomponentPartitionCleanConfig {
                    min_bbox_area: boundary_env.hybrid_min_bbox_area,
                    min_side: boundary_env.hybrid_min_side,
                    max_density_x1000: boundary_env.hybrid_max_density_x1000,
                },
            )
            .partition_into(
                eidos_contour::ComponentBoundaryHybridSubcomponentPartitionCleanArgs {
                    roots: scratch.component_boundary_active_roots.as_slice(),
                    active_roots: scratch.split_active.as_mut_slice(),
                    x0: scratch.cc_x0.as_slice(),
                    y0: scratch.cc_y0.as_slice(),
                    x1: scratch.cc_x1.as_slice(),
                    y1: scratch.cc_y1.as_slice(),
                    pixels: scratch.cc_pixels.as_slice(),
                },
                &mut scratch.component_boundary_hybrid_subcomponent_partition,
                &mut scratch.boundary_extrema_slot_roots,
            );

        eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleaner::new(
            eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanConfig {
                target_quad_count: 0,
                clear_quads: true,
                reserve_quads_for_target: false,
                filter_basic: true,
                reserve_items_for_source: true,
            },
        )
        .append(
            eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanArgs {
                roots: scratch.boundary_extrema_slot_roots.as_slice(),
                active_roots: None,
                skip_roots: None,
                min_sum_point: scratch.trace_min_sum_point.as_slice(),
                max_sum_point: scratch.trace_max_sum_point.as_slice(),
                min_diff_point: scratch.trace_min_diff_point.as_slice(),
                max_diff_point: scratch.trace_max_diff_point.as_slice(),
                points_seen: scratch.trace_points_seen.as_slice(),
                quads: &mut scratch.boundary_extrema_slot_quads,
                items: &mut dst.items,
            },
            &mut scratch.boundary_extrema_slot_quad_batch_append,
        );

        if partition_report.subcomponent_roots != 0 {
            append_current_run_subcomponent_boundary_extrema_quads(
                scratch,
                frame_width,
                frame_height,
                rois,
                dst,
            )?;
        }
        return Ok(());
    }

    if boundary_env.per_roi_spans
        && scratch.trace_current_geom_ready
        && scratch.trace_hull_run_heads.len() >= labels
        && scratch.trace_hull_run_next.len() >= scratch.trace_hull_row_spans.len()
    {
        dst.items.reserve(active_count.saturating_mul(2));
        eidos_contour::ComponentBoundaryHullSpanRoiExtremaBatchAppendCleaner::new(
            eidos_contour::ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanConfig {
                batch: eidos_contour::ComponentBoundaryHullSpanRoiExtremaBatchCleanConfig::default(
                ),
                append: eidos_contour::ComponentBoundaryContourExtremaBatchAppendConfig {
                    target_quad_count: 0,
                    clear_quads: true,
                    reserve_quads_for_target: false,
                    filter_basic: true,
                    reserve_items_for_source: true,
                },
            },
        )
        .append(
            eidos_contour::ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanArgs {
                batch: eidos_contour::ComponentBoundaryHullSpanRoiExtremaBatchCleanArgs {
                    roots: scratch.component_boundary_active_roots.as_slice(),
                    active_roots: scratch.split_active.as_slice(),
                    x0: scratch.cc_x0.as_slice(),
                    y0: scratch.cc_y0.as_slice(),
                    x1: scratch.cc_x1.as_slice(),
                    y1: scratch.cc_y1.as_slice(),
                    run_heads: scratch.trace_hull_run_heads.as_slice(),
                    no_span: usize::MAX,
                    run_next: scratch.trace_hull_run_next.as_slice(),
                    row_spans: scratch.trace_hull_row_spans.as_slice(),
                    rois,
                    frame_width,
                    frame_height,
                },
                quads: &mut scratch.component_boundary_contour_quads,
                items: &mut dst.items,
            },
            &mut scratch.component_boundary_hull_span_roi_extrema_batch_append,
        );
    }

    if boundary_env.bbox_all_runs {
        dst.items.reserve(active_count);
        eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleaner::new(
            eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanConfig {
                target_quad_count: 0,
                clear_quads: true,
                reserve_quads_for_target: false,
                filter_basic: true,
                reserve_items_for_source: true,
            },
        )
        .append(
            eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanArgs {
                batch: eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchCleanArgs {
                    roots: scratch.component_boundary_active_roots.as_slice(),
                    active_roots: Some(scratch.split_active.as_slice()),
                    runs: scratch.cc_runs.as_slice(),
                    row_offsets: scratch.cc_row_offsets.as_slice(),
                    x0: scratch.cc_x0.as_slice(),
                    y0: scratch.cc_y0.as_slice(),
                    x1: scratch.cc_x1.as_slice(),
                    y1: scratch.cc_y1.as_slice(),
                    frame_width,
                    frame_height,
                },
                quads: &mut scratch.component_boundary_contour_quads,
                items: &mut dst.items,
            },
            &mut scratch.component_boundary_run_entry_bbox_extrema_batch_append,
        );
        return Ok(());
    }

    let supplement_bbox_all_runs = boundary_env.supplement_bbox_all_runs;
    let selective_bbox_supplement = boundary_env.selective_bbox_supplement;
    let selective_max_bbox_area = boundary_env.selective_max_bbox_area;
    let selective_min_coverage_x100 = boundary_env.selective_min_coverage_x100;
    let selective_max_coverage_x100 = boundary_env.selective_max_coverage_x100;
    let selective_max_density_x1000 = boundary_env.selective_max_density_x1000;

    if boundary_env.per_roi {
        dst.items
            .reserve(active_count.saturating_mul(rois.len().min(4)));
        eidos_contour::ComponentBoundaryRunEntryRoiExtremaBatchAppendCleaner::new(
            eidos_contour::ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanConfig {
                target_quad_count: 0,
                clear_quads: true,
                reserve_quads_for_target: false,
                filter_basic: true,
                reserve_items_for_source: true,
            },
        )
        .append(
            eidos_contour::ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanArgs {
                batch: eidos_contour::ComponentBoundaryRunEntryRoiExtremaBatchCleanArgs {
                    roots: scratch.component_boundary_active_roots.as_slice(),
                    active_roots: scratch.split_active.as_slice(),
                    runs: scratch.cc_runs.as_slice(),
                    parent: Some(scratch.cc_parent.as_slice()),
                    labels_rooted: scratch.mask_cc_run_labels_rooted,
                    x0: scratch.cc_x0.as_slice(),
                    y0: scratch.cc_y0.as_slice(),
                    x1: scratch.cc_x1.as_slice(),
                    y1: scratch.cc_y1.as_slice(),
                    rois,
                    frame_width,
                    frame_height,
                },
                quads: &mut scratch.component_boundary_contour_quads,
                items: &mut dst.items,
            },
            &mut scratch.component_boundary_run_entry_roi_extrema_batch_append,
        );
        return Ok(());
    }

    eidos_contour::ComponentBoundaryExtremaRebuildMaybeCleaner::default().rebuild(
        eidos_contour::ComponentBoundaryExtremaRebuildMaybeCleanArgs {
            rebuild: !use_prebuilt_extrema,
            labels,
            geometry_ready: scratch.trace_current_geom_ready,
            roots: scratch.component_boundary_active_roots.as_slice(),
            no_span: usize::MAX,
            run_heads: &scratch.trace_hull_run_heads,
            run_next: &scratch.trace_hull_run_next,
            row_spans: &scratch.trace_hull_row_spans,
            runs: scratch.cc_runs.as_slice(),
            parent: scratch.cc_parent.as_slice(),
            labels_rooted: scratch.mask_cc_run_labels_rooted,
            active_roots: scratch.split_active.as_slice(),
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
        &mut scratch.component_boundary_extrema_rebuild_maybe,
    );

    eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleaner::new(
        eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanConfig {
            target_quad_count: active_count,
            clear_quads: true,
            reserve_quads_for_target: true,
            filter_basic: true,
            reserve_items_for_source: true,
        },
    )
    .append(
        eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanArgs {
            roots: scratch.component_boundary_active_roots.as_slice(),
            active_roots: Some(scratch.split_active.as_slice()),
            skip_roots: None,
            min_sum_point: scratch.trace_min_sum_point.as_slice(),
            max_sum_point: scratch.trace_max_sum_point.as_slice(),
            min_diff_point: scratch.trace_min_diff_point.as_slice(),
            max_diff_point: scratch.trace_max_diff_point.as_slice(),
            points_seen: scratch.trace_points_seen.as_slice(),
            quads: &mut scratch.boundary_extrema_slot_quads,
            items: &mut dst.items,
        },
        &mut scratch.boundary_extrema_slot_quad_batch_append,
    );
    for component_quad in scratch.boundary_extrema_slot_quads.iter().copied() {
        eidos_contour::ComponentBoundaryBboxSupplementAppendItemsCleaner::new(
            eidos_contour::ComponentBoundaryBboxSupplementAppendItemsCleanConfig {
                supplement: eidos_contour::ComponentBoundaryBboxSupplementAppendConfig,
                append: eidos_contour::ComponentBoundaryContourExtremaBatchAppendConfig {
                    target_quad_count: 0,
                    clear_quads: true,
                    reserve_quads_for_target: false,
                    filter_basic: true,
                    reserve_items_for_source: true,
                },
            },
        )
        .append(
            eidos_contour::ComponentBoundaryBboxSupplementAppendItemsCleanArgs {
                supplement: eidos_contour::ComponentBoundaryBboxSupplementAppendCleanArgs {
                    component_quad,
                    supplement_all: supplement_bbox_all_runs,
                    selective_gate: selective_bbox_supplement.then_some(
                        eidos_contour::ComponentBoundaryBboxSupplementGateCleanConfig {
                            max_bbox_area: selective_max_bbox_area,
                            min_coverage_x100: selective_min_coverage_x100,
                            max_coverage_x100: selective_max_coverage_x100,
                            max_density_x1000: selective_max_density_x1000,
                        },
                    ),
                    runs: scratch.cc_runs.as_slice(),
                    row_offsets: scratch.cc_row_offsets.as_slice(),
                    x0: scratch.cc_x0.as_slice(),
                    y0: scratch.cc_y0.as_slice(),
                    x1: scratch.cc_x1.as_slice(),
                    y1: scratch.cc_y1.as_slice(),
                    pixels: scratch.cc_pixels.as_slice(),
                    frame_width,
                    frame_height,
                },
                quads: &mut scratch.component_boundary_contour_quads,
                items: &mut dst.items,
            },
            &mut scratch.component_boundary_bbox_supplement_append_items,
        );
    }
    Ok(())
}

pub(crate) fn append_current_run_subcomponent_boundary_extrema_quads(
    scratch: &mut Scratch,
    frame_width: usize,
    frame_height: usize,
    rois: &[RoiBox],
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    const MIN_COMPONENT_BBOX_AREA: usize = 1024;
    const MIN_COMPONENT_SIDE: usize = 4;

    let labels = scratch.cc_parent.len();
    if labels == 0 || scratch.cc_runs.is_empty() || scratch.cc_row_offsets.len() < frame_height + 1
    {
        return Ok(());
    }

    let subcomponent_env = current_subcomponent_boundary_trace_config();
    eidos_contour::ComponentRunSubcomponentBoundaryExtremaBuildCleaner::new(
        eidos_contour::ComponentRunSubcomponentBoundaryExtremaBuildCleanConfig {
            touching_merges: subcomponent_env.touching_merges,
        },
    )
    .build(
        eidos_contour::ComponentRunSubcomponentBoundaryExtremaBuildCleanArgs {
            runs: scratch.cc_runs.as_slice(),
            row_offsets: scratch.cc_row_offsets.as_slice(),
            source_parent: scratch.cc_parent.as_slice(),
            source_labels_rooted: scratch.mask_cc_run_labels_rooted,
            active_source_roots: scratch.split_active.as_slice(),
            frame_width,
            frame_height,
            parent: &mut scratch.seed_parent,
            x0: &mut scratch.seed_x0,
            y0: &mut scratch.seed_y0,
            x1: &mut scratch.seed_x1,
            y1: &mut scratch.seed_y1,
            pixels: &mut scratch.seed_pixels,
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
        &mut scratch.component_run_subcomponent_boundary_extrema_build,
    )?;

    if subcomponent_env.bbox_all_runs_row_sweep {
        let mut sweep_scratch =
            eidos_contour::ComponentRunSubcomponentBboxSweepCleanScratch::default();
        let mut component_quads = Vec::new();
        eidos_contour::ComponentRunSubcomponentBboxSweepCleaner::default().find_into(
            eidos_contour::ComponentRunSubcomponentBboxSweepCleanArgs {
                runs: scratch.cc_runs.as_slice(),
                row_offsets: scratch.cc_row_offsets.as_slice(),
                parent: scratch.seed_parent.as_slice(),
                x0: scratch.seed_x0.as_slice(),
                y0: scratch.seed_y0.as_slice(),
                x1: scratch.seed_x1.as_slice(),
                y1: scratch.seed_y1.as_slice(),
                pixels: scratch.seed_pixels.as_slice(),
                rois,
                frame_width,
                frame_height,
            },
            &mut sweep_scratch,
            &mut component_quads,
        )?;
        eidos_contour::ComponentBoundaryExtremaQuadItemsAppendCleaner::new(
            eidos_contour::ComponentBoundaryExtremaQuadItemsAppendCleanConfig {
                filter_basic: true,
                reserve_for_source: true,
            },
        )
        .append(
            eidos_contour::ComponentBoundaryExtremaQuadItemsAppendCleanArgs {
                quads: component_quads.as_slice(),
                items: &mut dst.items,
            },
            &mut eidos_contour::ComponentBoundaryExtremaQuadItemsAppendScratch,
        );
        return Ok(());
    }

    scratch.boundary_extrema_slot_roots.clear();
    dst.items.reserve(scratch.seed_parent.len().min(128));
    eidos_contour::ComponentBoundaryExtremaRootFilterCleaner::new(
        eidos_contour::ComponentBoundaryExtremaRootFilterCleanConfig {
            min_bbox_area: MIN_COMPONENT_BBOX_AREA,
            min_side: MIN_COMPONENT_SIDE,
            min_points_seen: 4,
            require_roi_intersection: true,
        },
    )
    .select_into(
        eidos_contour::ComponentBoundaryExtremaRootFilterCleanArgs {
            parent: scratch.seed_parent.as_slice(),
            x0: scratch.seed_x0.as_slice(),
            y0: scratch.seed_y0.as_slice(),
            x1: scratch.seed_x1.as_slice(),
            y1: scratch.seed_y1.as_slice(),
            pixels: scratch.seed_pixels.as_slice(),
            points_seen: scratch.trace_points_seen.as_slice(),
            rois,
        },
        &mut scratch.component_boundary_extrema_root_filter,
        &mut scratch.boundary_extrema_slot_roots,
    );

    if subcomponent_env.bbox_all_runs {
        eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleaner::new(
            eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanConfig {
                target_quad_count: 0,
                clear_quads: true,
                reserve_quads_for_target: false,
                filter_basic: true,
                reserve_items_for_source: true,
            },
        )
        .append(
            eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanArgs {
                batch: eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchCleanArgs {
                    roots: scratch.boundary_extrema_slot_roots.as_slice(),
                    active_roots: None,
                    runs: scratch.cc_runs.as_slice(),
                    row_offsets: scratch.cc_row_offsets.as_slice(),
                    x0: scratch.seed_x0.as_slice(),
                    y0: scratch.seed_y0.as_slice(),
                    x1: scratch.seed_x1.as_slice(),
                    y1: scratch.seed_y1.as_slice(),
                    frame_width,
                    frame_height,
                },
                quads: &mut scratch.component_boundary_contour_quads,
                items: &mut dst.items,
            },
            &mut scratch.component_boundary_run_entry_bbox_extrema_batch_append,
        );
    } else {
        eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleaner::new(
            eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanConfig {
                target_quad_count: 0,
                clear_quads: true,
                reserve_quads_for_target: false,
                filter_basic: true,
                reserve_items_for_source: true,
            },
        )
        .append(
            eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanArgs {
                roots: scratch.boundary_extrema_slot_roots.as_slice(),
                active_roots: None,
                skip_roots: None,
                min_sum_point: scratch.trace_min_sum_point.as_slice(),
                max_sum_point: scratch.trace_max_sum_point.as_slice(),
                min_diff_point: scratch.trace_min_diff_point.as_slice(),
                max_diff_point: scratch.trace_max_diff_point.as_slice(),
                points_seen: scratch.trace_points_seen.as_slice(),
                quads: &mut scratch.boundary_extrema_slot_quads,
                items: &mut dst.items,
            },
            &mut scratch.boundary_extrema_slot_quad_batch_append,
        );
    }

    Ok(())
}
