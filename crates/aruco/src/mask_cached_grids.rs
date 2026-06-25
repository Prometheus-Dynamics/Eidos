use std::time::Instant;

use crate::runtime_env::{
    direct_mask_run_tuning, elapsed_us, fastedge_cached_grid_config, fastedge_direct_rowrun_config,
};
use eidos_mask::{BinaryTraceRun, TraceInitialMaskCountsAction, TraceMaskMode};

use super::{
    labeled_rowrun_bands::{
        emit_fastedge_mask_only_labeled_rowruns_nomask_parallel_from_cached_grids,
        prebuild_current_labeled_run_chains, prebuild_current_labeled_run_geometry,
    },
    roi_frontend_env::{
        Frame, MASK_TILE, RoiBox, Scratch, TREE_TILE, build_fastedge_grids_from_cell16,
        build_fastedge_regular_grid_from_cell16,
    },
};

pub(super) fn emit_fastedge_mask_only_rowruns_nomask_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> usize {
    let cached_config = fastedge_cached_grid_config();
    let rowrun_config = fastedge_direct_rowrun_config();
    let threshold = cached_config.direct_threshold_override.unwrap_or(threshold);
    let min_range = cached_config.direct_min_range_override.unwrap_or(min_range);
    let width = frame.width;
    let height = frame.height;
    if width == 0 || height == 0 {
        eidos_mask::TraceCachedRowrunEmptyFrameResetCleaner::default().reset(
            eidos_mask::TraceCachedRowrunEmptyFrameResetCleanArgs {
                height,
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                runs_ready: &mut scratch.mask_cc_runs_ready,
            },
            &mut scratch.trace_cached_rowrun_empty_frame_reset,
        );
        return 0;
    }

    let parallel_direct = cached_config.direct_runs_nomask_parallel;
    let label_direct = cached_config.direct_label_runs;
    let bound_direct = cached_config.direct_bound_runs;
    if label_direct && parallel_direct {
        if cached_config.direct_inline_fused_runs {
            eidos_mask::TraceComponentRunPackedWorkspacePrepareCleaner::new(
                eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanConfig {
                    refresh_touched_roots: false,
                    refresh_build_from_bounds: false,
                    refresh_reuse_existing: false,
                    reserve_for_target: false,
                    clear_when_not_reserving: true,
                },
            )
            .prepare(
                eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanArgs {
                    parent: &[],
                    pixels: &[],
                    touched_roots: &mut scratch.trace_touched_roots,
                    target_run_count: 0,
                    packed_runs: &mut scratch.trace_fused_runs,
                },
                &mut scratch.trace_component_run_packed_workspace_prepare,
            );
        }
        let pixels = emit_fastedge_mask_only_labeled_rowruns_nomask_parallel_from_cached_grids(
            frame,
            scratch,
            threshold,
            min_range,
            bound_direct,
        );
        eidos_mask::TraceCachedRowrunReadyStateCleaner::new(
            eidos_mask::TraceCachedRowrunReadyStateCleanConfig,
        )
        .apply(
            eidos_mask::TraceCachedRowrunReadyStateApplyCleanArgs {
                state: eidos_mask::TraceCachedRowrunReadyStateCleanArgs {
                    labels_rooted: scratch.mask_cc_run_labels_rooted,
                    geom_ready: scratch.trace_current_geom_ready,
                    chains_ready: scratch.trace_current_chains_ready,
                    extrema_ready: scratch.trace_current_extrema_ready,
                    bounds_requested: bound_direct,
                    lean_bounds: rowrun_config.lean_bounds,
                    relabel_roots: rowrun_config.relabel_roots,
                    relabel_bounds: rowrun_config.relabel_bounds,
                    post_compact: rowrun_config.post_compact,
                    prebuild_geom: rowrun_config.prebuild_geom || rowrun_config.relabel_geom,
                    prebuild_chains: rowrun_config.prebuild_chains || rowrun_config.relabel_chains,
                    prebuild_chain_extrema: rowrun_config.prebuild_chain_extrema,
                },
                runs_ready: &mut scratch.mask_cc_runs_ready,
                labels_ready: &mut scratch.mask_cc_labels_ready,
                labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                bounds_ready: &mut scratch.mask_cc_bounds_ready,
                geom_ready: &mut scratch.trace_current_geom_ready,
                chains_ready: &mut scratch.trace_current_chains_ready,
                extrema_ready: &mut scratch.trace_current_extrema_ready,
            },
            &mut scratch.trace_cached_rowrun_ready_state,
        );
        return pixels;
    }
    let report = eidos_mask::TraceCachedGridRowrunEmitCleaner::new(
        eidos_mask::TraceCachedGridRowrunEmitCleanConfig {
            threshold: direct_mask_run_tuning(MASK_TILE, threshold, min_range).direct_run_params(),
            parallel_direct,
            label_direct,
            bound_direct,
            parallel_min_pixels: 640 * 720,
        },
    )
    .emit(
        eidos_mask::TraceCachedGridRowrunEmitCleanArgs {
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
            x0: Some(&mut scratch.cc_x0),
            y0: Some(&mut scratch.cc_y0),
            x1: Some(&mut scratch.cc_x1),
            y1: Some(&mut scratch.cc_y1),
            pixels: Some(&mut scratch.cc_pixels),
            active_cells: &mut scratch.direct_active_cells,
            spill_runs: &mut scratch.trace_runs,
            spill_row_offsets: &mut scratch.trace_row_offsets,
            spill_active_cells: &mut scratch.direct_active_cells_b,
            runs_ready: &mut scratch.mask_cc_runs_ready,
            labels_ready: &mut scratch.mask_cc_labels_ready,
            labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
            bounds_ready: &mut scratch.mask_cc_bounds_ready,
            geom_ready: Some(&mut scratch.trace_current_geom_ready),
            chains_ready: Some(&mut scratch.trace_current_chains_ready),
            extrema_ready: Some(&mut scratch.trace_current_extrema_ready),
        },
        &mut scratch.trace_cached_grid_rowrun_emit,
    )
    .expect("valid fastedge dual-grid threshold run inputs");
    debug_assert!(report.handled);
    report.mask_pixels
}

pub(super) fn emit_fastedge_mask_only_rowruns_nomask_from_cached_grids_in_rois(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    rois: &[RoiBox],
    pad: usize,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let cached_config = fastedge_cached_grid_config();
    let rowrun_config = fastedge_direct_rowrun_config();
    let label_runs = cached_config.direct_label_runs;
    let report = eidos_mask::TraceDualGridCachedRoiRowrunLabelCleaner::new(
        eidos_mask::TraceDualGridCachedRoiRowrunLabelCleanConfig {
            publish: direct_mask_run_tuning(MASK_TILE, threshold, min_range)
                .direct_run_params()
                .roi_cell_config(),
            label_runs,
        },
    )
    .publish(
        eidos_mask::TraceDualGridCachedRoiRowrunLabelCleanArgs {
            gray: &frame.gray,
            rois,
            width,
            height,
            pad,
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
            previous_runs: &mut scratch.cc_prev_runs,
            current_runs: &mut scratch.cc_curr_runs,
            cached_mask_pixels: &mut scratch.mask_pixels_cached,
            mask_ready: &mut scratch.mask_ready,
            runs_ready: &mut scratch.mask_cc_runs_ready,
            labels_ready: &mut scratch.mask_cc_labels_ready,
            labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
            bounds_ready: &mut scratch.mask_cc_bounds_ready,
            geom_ready: &mut scratch.trace_current_geom_ready,
            chains_ready: &mut scratch.trace_current_chains_ready,
            extrema_ready: &mut scratch.trace_current_extrema_ready,
        },
        &mut scratch.trace_dual_grid_cached_roi_rowrun_label,
    )
    .expect("valid fastedge dual-grid ROI cell threshold run inputs");
    let mask_pixels = report.publish.mask_pixels;
    if label_runs && report.label.is_some() {
        if rowrun_config.prebuild_geom || rowrun_config.relabel_geom {
            prebuild_current_labeled_run_geometry(width, height, scratch);
        } else if rowrun_config.prebuild_chains || rowrun_config.relabel_chains {
            prebuild_current_labeled_run_chains(width, height, scratch);
        }
    }
    mask_pixels
}

pub(super) fn run_initial_mask_counts(
    frame: &Frame,
    scratch: &mut Scratch,
    trace_mask_mode: TraceMaskMode,
) -> usize {
    scratch.mask_profile_cell_us = 0.0;
    scratch.mask_profile_grid_us = 0.0;
    scratch.mask_profile_emit_us = 0.0;
    let plan = eidos_mask::TraceInitialMaskCountsPlanCleaner::default().plan(
        eidos_mask::TraceInitialMaskCountsPlanCleanArgs {
            mode: trace_mask_mode,
        },
        &mut scratch.trace_initial_mask_counts_plan,
    );
    match plan.action {
        TraceInitialMaskCountsAction::FastCellBuildPublish => {
            let mut binary_runs = Vec::<BinaryTraceRun>::new();
            let mut row_offsets = Vec::<usize>::new();
            let report = eidos_mask::TraceFastCellGridMaskBuildPublishCleaner::new(
                eidos_mask::TraceFastCellGridMaskBuildPublishCleanConfig {
                    mask_tile: MASK_TILE,
                    count_tile: TREE_TILE,
                    threshold: plan.threshold,
                    min_range: plan.min_range,
                    background_radius: 1,
                    clear_cache_before_publish: true,
                    update_cached_mask_pixels: plan.update_cached_mask_pixels,
                },
            )
            .expect("valid fastedge mask grid configuration")
            .apply::<BinaryTraceRun>(
                eidos_mask::TraceFastCellGridMaskBuildPublishCleanArgs {
                    luma: &frame.gray,
                    width: frame.width,
                    height: frame.height,
                    tile_means: &mut scratch.tile_means,
                    tile_backgrounds: &mut scratch.tile_backgrounds,
                    tile_ranges: &mut scratch.tile_ranges,
                    tile_mins: &mut scratch.tile_mins,
                    shifted_backgrounds: &mut scratch.shifted_backgrounds,
                    shifted_ranges: &mut scratch.shifted_ranges,
                    shifted_mins: &mut scratch.shifted_mins,
                    count_grid: &mut scratch.tree_count,
                    binary_runs: plan.emit_binary_runs.then_some(&mut binary_runs),
                    row_offsets: plan.emit_binary_runs.then_some(&mut row_offsets),
                    cache_ready: &mut scratch.mask_ready,
                    cached_mask_pixels: &mut scratch.mask_pixels_cached,
                },
                &mut scratch.trace_fast_cell_grid_mask_build_publish_cleanup,
            )
            .expect("fastedge mask count grid build failed");
            if plan.emit_binary_runs {
                scratch.trace_binary_runs = binary_runs;
                scratch.trace_row_offsets = row_offsets;
            }
            report.mask_pixels
        }
        TraceInitialMaskCountsAction::SingleDualGridMask => {
            run_fastedge_mask_counts_mask_single(frame, scratch, plan.threshold, plan.min_range)
        }
        TraceInitialMaskCountsAction::CellGridPrepare => {
            run_fastedge_cellgrid_prepare(frame, scratch)
        }
        TraceInitialMaskCountsAction::CellGridBuildEmit => run_fastedge_mask_counts_mask_cellgrid(
            frame,
            scratch,
            plan.threshold,
            plan.min_range,
            plan.mask_only,
            plan.single_grid,
        ),
        TraceInitialMaskCountsAction::None => 0,
    }
}

pub(super) fn run_initial_mask_counts_for_pipeline(
    frame: &Frame,
    scratch: &mut Scratch,
    trace_mask_mode: TraceMaskMode,
    direct_mask_cc_runs_native: bool,
    roi_frontend_needs_tree_count: bool,
) -> usize {
    if direct_mask_cc_runs_native && trace_mask_mode.is_fastedge_cellgrid_mask_only() {
        let (threshold, min_range) = trace_mask_mode
            .fastedge_params()
            .expect("direct cc-run fastedge mode must have params");
        let start = Instant::now();
        let rowrun_config = fastedge_direct_rowrun_config();
        let report = eidos_mask::TraceFastCellGridPrepareCountEmitCleaner::new(
            eidos_mask::TraceFastCellGridPrepareCountEmitCleanConfig {
                mask_tile_size: MASK_TILE,
                count_tile_size: TREE_TILE,
                cell_size: 16,
                smooth_radius: 1,
                build_shifted: true,
                emit_counts: roi_frontend_needs_tree_count,
                threshold,
                min_range,
                min_dark_pixels: rowrun_config.cell_min_dark,
                min_mixed_cell_range: rowrun_config.mixed_cell_min_range,
            },
        )
        .apply(
            eidos_mask::TraceFastCellGridPrepareCountEmitCleanArgs {
                luma: &frame.gray,
                width: frame.width,
                height: frame.height,
                cell_sums: &mut scratch.cell_sums,
                cell_mins: &mut scratch.cell_mins,
                cell_maxs: &mut scratch.cell_maxs,
                regular_means: &mut scratch.tile_means,
                regular_backgrounds: &mut scratch.tile_backgrounds,
                regular_ranges: &mut scratch.tile_ranges,
                regular_mins: &mut scratch.tile_mins,
                shifted_means: &mut scratch.shifted_means,
                shifted_backgrounds: &mut scratch.shifted_backgrounds,
                shifted_ranges: &mut scratch.shifted_ranges,
                shifted_mins: &mut scratch.shifted_mins,
                count_grid: &mut scratch.tree_count,
                binary_runs: &mut scratch.trace_binary_runs,
                row_offsets: &mut scratch.trace_row_offsets,
                cache_ready: &mut scratch.mask_ready,
                cached_mask_pixels: &mut scratch.mask_pixels_cached,
                component_runs_ready: &mut scratch.mask_cc_runs_ready,
                component_labels_ready: &mut scratch.mask_cc_labels_ready,
                component_labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                component_bounds_ready: &mut scratch.mask_cc_bounds_ready,
                component_geom_ready: &mut scratch.trace_current_geom_ready,
                component_chains_ready: &mut scratch.trace_current_chains_ready,
                component_extrema_ready: &mut scratch.trace_current_extrema_ready,
            },
            &mut scratch.trace_fast_cell_grid_prepare_count_emit,
        )
        .expect("fastedge cell-grid prepare/count emit should accept frame dimensions");
        scratch.mask_profile_cell_us = elapsed_us(start);
        scratch.mask_profile_grid_us = scratch.mask_profile_cell_us;
        if roi_frontend_needs_tree_count {
            scratch.mask_profile_emit_us = scratch.mask_profile_cell_us;
            report.mask_pixels
        } else {
            0
        }
    } else {
        run_initial_mask_counts(frame, scratch, trace_mask_mode)
    }
}

pub(super) fn run_fastedge_cellgrid_prepare(frame: &Frame, scratch: &mut Scratch) -> usize {
    scratch.mask_profile_cell_us = 0.0;
    scratch.mask_profile_grid_us = 0.0;
    scratch.mask_profile_emit_us = 0.0;
    let start = Instant::now();
    eidos_mask::TraceFastCellGridPrepareCountEmitCleaner::new(
        eidos_mask::TraceFastCellGridPrepareCountEmitCleanConfig {
            mask_tile_size: MASK_TILE,
            count_tile_size: TREE_TILE,
            cell_size: 16,
            smooth_radius: 1,
            build_shifted: true,
            emit_counts: false,
            threshold: 0,
            min_range: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
        },
    )
    .apply(
        eidos_mask::TraceFastCellGridPrepareCountEmitCleanArgs {
            luma: &frame.gray,
            width: frame.width,
            height: frame.height,
            cell_sums: &mut scratch.cell_sums,
            cell_mins: &mut scratch.cell_mins,
            cell_maxs: &mut scratch.cell_maxs,
            regular_means: &mut scratch.tile_means,
            regular_backgrounds: &mut scratch.tile_backgrounds,
            regular_ranges: &mut scratch.tile_ranges,
            regular_mins: &mut scratch.tile_mins,
            shifted_means: &mut scratch.shifted_means,
            shifted_backgrounds: &mut scratch.shifted_backgrounds,
            shifted_ranges: &mut scratch.shifted_ranges,
            shifted_mins: &mut scratch.shifted_mins,
            count_grid: &mut scratch.tree_count,
            binary_runs: &mut scratch.trace_binary_runs,
            row_offsets: &mut scratch.trace_row_offsets,
            cache_ready: &mut scratch.mask_ready,
            cached_mask_pixels: &mut scratch.mask_pixels_cached,
            component_runs_ready: &mut scratch.mask_cc_runs_ready,
            component_labels_ready: &mut scratch.mask_cc_labels_ready,
            component_labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
            component_bounds_ready: &mut scratch.mask_cc_bounds_ready,
            component_geom_ready: &mut scratch.trace_current_geom_ready,
            component_chains_ready: &mut scratch.trace_current_chains_ready,
            component_extrema_ready: &mut scratch.trace_current_extrema_ready,
        },
        &mut scratch.trace_fast_cell_grid_prepare_count_emit,
    )
    .expect("fastedge cell grid build/prepare should accept frame dimensions");
    scratch.mask_profile_cell_us = elapsed_us(start);
    scratch.mask_profile_grid_us += scratch.mask_profile_cell_us;
    0
}

pub(crate) fn emit_fastedge_mask_cc_runs_from_cached_grids_for_mode(
    frame: &Frame,
    scratch: &mut Scratch,
    trace_mask_mode: TraceMaskMode,
) -> usize {
    let (threshold, min_range) = trace_mask_mode
        .fastedge_params()
        .expect("direct cc-run fastedge mode must have params");
    emit_fastedge_mask_cc_runs_from_cached_grids(frame, scratch, threshold, min_range)
}

pub(crate) fn emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped(
    frame: &Frame,
    scratch: &mut Scratch,
    trace_mask_mode: TraceMaskMode,
    rois: &[RoiBox],
) -> usize {
    let cached_config = fastedge_cached_grid_config();
    scratch.trace_roi_scope_requested = usize::from(cached_config.direct_trace_rois);
    scratch.trace_roi_scope_used = 0;
    scratch.trace_roi_scope_full_frame = 0;
    scratch.trace_roi_scope_selected_area_x1000 = 0;
    scratch.trace_roi_scope_union_area_x1000 = 0;
    scratch.trace_roi_scope_summed_area_x1000 = 0;
    if !cached_config.direct_trace_rois || !cached_config.direct_runs_nomask {
        scratch.trace_roi_scope_full_frame = 1;
        return emit_fastedge_mask_cc_runs_from_cached_grids_for_mode(
            frame,
            scratch,
            trace_mask_mode,
        );
    }
    let (threshold, min_range) = trace_mask_mode
        .fastedge_params()
        .expect("direct cc-run fastedge mode must have params");
    let pad = cached_config.direct_trace_roi_pad;
    let max_area_x1000 = cached_config.direct_trace_roi_max_area_x1000;
    let coverage_gate = eidos_geometry::HalfOpenBoxCoverageGateCleaner::new(
        eidos_geometry::HalfOpenBoxCoverageGateCleanConfig {
            pad,
            max_area_x1000,
            use_union_area: cached_config.direct_trace_roi_union_gate,
        },
    );
    let coverage_report = coverage_gate.evaluate(
        eidos_geometry::HalfOpenBoxCoverageGateCleanArgs {
            boxes: rois,
            width: frame.width,
            height: frame.height,
        },
        &mut scratch.half_open_box_coverage_gate,
    );
    scratch.trace_roi_scope_selected_area_x1000 = coverage_report.selected_area_x1000;
    scratch.trace_roi_scope_union_area_x1000 = coverage_report.coverage.union_area_x1000;
    scratch.trace_roi_scope_summed_area_x1000 = coverage_report.coverage.summed_area_x1000;
    if coverage_report.should_use_full_frame {
        scratch.trace_roi_scope_full_frame = 1;
        return emit_fastedge_mask_cc_runs_from_cached_grids(frame, scratch, threshold, min_range);
    }
    scratch.trace_roi_scope_used = 1;
    emit_fastedge_mask_only_rowruns_nomask_from_cached_grids_in_rois(
        frame, scratch, threshold, min_range, rois, pad,
    )
}

pub(super) fn emit_fastedge_mask_cc_runs_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> usize {
    let cached_config = fastedge_cached_grid_config();
    if cached_config.direct_runs_nomask {
        return emit_fastedge_mask_only_rowruns_nomask_from_cached_grids(
            frame, scratch, threshold, min_range,
        );
    }

    let report = eidos_mask::TraceCachedGridRunPublishCleaner::new(
        eidos_mask::TraceCachedGridRunPublishCleanConfig {
            tile_size: MASK_TILE,
            threshold,
            min_range,
            merge_gap: 0,
            clear_cache_before_publish: true,
        },
    )
    .publish(
        eidos_mask::TraceCachedGridRunPublishCleanArgs {
            gray: &frame.gray,
            width: frame.width,
            height: frame.height,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
            runs: &mut scratch.cc_runs,
            row_offsets: &mut scratch.cc_row_offsets,
            cache_ready: &mut scratch.mask_ready,
            cached_mask_pixels: &mut scratch.mask_pixels_cached,
            labels_ready: &mut scratch.mask_cc_labels_ready,
            labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
            bounds_ready: &mut scratch.mask_cc_bounds_ready,
            geom_ready: &mut scratch.trace_current_geom_ready,
            chains_ready: &mut scratch.trace_current_chains_ready,
            extrema_ready: &mut scratch.trace_current_extrema_ready,
        },
        &mut scratch.trace_cached_grid_run_publish,
    )
    .expect("valid fastedge dual-grid cached threshold run inputs");
    report.mask_pixels
}

pub(super) fn run_fastedge_mask_counts_mask_single(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> usize {
    let cached_config = fastedge_cached_grid_config();
    eidos_mask::TraceDualGridImageCountMaskCleaner::new(
        eidos_mask::TraceDualGridImageCountMaskCleanConfig {
            mask_tile_size: MASK_TILE,
            count_tile_size: TREE_TILE,
            cell_size: 16,
            smooth_radius: 1,
            threshold,
            min_range,
            parallel: cached_config.parallel_emit,
            parallel_min_pixels: 640 * 720,
        },
    )
    .apply(
        eidos_mask::TraceDualGridImageCountMaskCleanArgs {
            luma: &frame.gray,
            mask: &mut scratch.mask,
            counts: &mut scratch.tree_count,
            width: frame.width,
            height: frame.height,
            regular_means: &mut scratch.tile_means,
            regular_backgrounds: &mut scratch.tile_backgrounds,
            regular_ranges: &mut scratch.tile_ranges,
            regular_mins: &mut scratch.tile_mins,
            shifted_means: &mut scratch.shifted_means,
            shifted_backgrounds: &mut scratch.shifted_backgrounds,
            shifted_ranges: &mut scratch.shifted_ranges,
            shifted_mins: &mut scratch.shifted_mins,
            cache_ready: &mut scratch.mask_ready,
            cached_mask_pixels: &mut scratch.mask_pixels_cached,
        },
        &mut scratch.trace_dual_grid_image_count_mask,
    )
    .expect("valid fastedge dual-grid cached threshold full count/mask inputs")
    .mask_pixels
}

pub(super) fn run_fastedge_mask_counts_mask_cellgrid(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    mask_only: bool,
    single_grid: bool,
) -> usize {
    scratch.mask_profile_cell_us = 0.0;
    scratch.mask_profile_grid_us = 0.0;
    scratch.mask_profile_emit_us = 0.0;
    if single_grid {
        build_fastedge_regular_grid_from_cell16(frame, scratch);
    } else {
        build_fastedge_grids_from_cell16(frame, scratch);
    }
    emit_fastedge_mask_counts_from_cached_grids(
        frame,
        scratch,
        threshold,
        min_range,
        mask_only,
        single_grid,
    )
}

pub(super) fn emit_fastedge_mask_counts_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
    mask_only: bool,
    single_grid: bool,
) -> usize {
    let cached_config = fastedge_cached_grid_config();
    let direct_runs_nomask = mask_only && !single_grid && cached_config.direct_runs_nomask;
    let emit_start = Instant::now();
    let fused_mask_runs = mask_only && !single_grid && cached_config.fused_mask_runs;
    let mask_pixels = if direct_runs_nomask {
        emit_fastedge_mask_only_rowruns_nomask_from_cached_grids(
            frame, scratch, threshold, min_range,
        )
    } else {
        eidos_mask::TraceCachedGridMaskCountRunEmitCleaner::new(
            eidos_mask::TraceCachedGridMaskCountRunEmitCleanConfig {
                mask_only,
                single_grid,
                fused_mask_runs,
                tile_size: MASK_TILE,
                count_tile_size: TREE_TILE,
                threshold,
                min_range,
                parallel: cached_config.parallel_emit,
                parallel_min_pixels: 640 * 720,
            },
        )
        .emit(
            eidos_mask::TraceCachedGridMaskCountRunEmitCleanArgs {
                gray: &frame.gray,
                mask: &mut scratch.mask,
                counts: &mut scratch.tree_count,
                active_counts: &mut scratch.tree_active,
                width: frame.width,
                height: frame.height,
                tile_backgrounds: &scratch.tile_backgrounds,
                tile_ranges: &scratch.tile_ranges,
                tile_mins: &scratch.tile_mins,
                shifted_backgrounds: &scratch.shifted_backgrounds,
                shifted_ranges: &scratch.shifted_ranges,
                shifted_mins: &scratch.shifted_mins,
                cache_ready: &mut scratch.mask_ready,
                cached_mask_pixels: &mut scratch.mask_pixels_cached,
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                runs_ready: &mut scratch.mask_cc_runs_ready,
                labels_ready: &mut scratch.mask_cc_labels_ready,
                labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                bounds_ready: &mut scratch.mask_cc_bounds_ready,
                geom_ready: &mut scratch.trace_current_geom_ready,
                chains_ready: &mut scratch.trace_current_chains_ready,
                extrema_ready: &mut scratch.trace_current_extrema_ready,
            },
            &mut scratch.trace_cached_grid_mask_count_run_emit,
        )
        .expect("valid fastedge cached-grid threshold mask/count emit inputs")
        .mask_pixels
    };
    scratch.mask_profile_emit_us = elapsed_us(emit_start);
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    mask_pixels
}
