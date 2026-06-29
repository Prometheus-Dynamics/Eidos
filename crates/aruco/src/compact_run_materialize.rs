use crate::ArucoQuads;
use crate::runtime_env::{CompactTraceParallelConfig, compact_trace_parallel_config};
use eidos_mask::{BinaryRun, CompactRunImage};
use rayon::prelude::*;

use crate::live_fastedge_runtime::ParallelRoiTraceWorker;
use crate::roi_frontend_env::{Frame, RoiBox, Scratch};

pub(crate) fn materialize_cc_runs_compact_runs(
    frame: &Frame,
    scratch: &mut Scratch,
    runs: &mut Vec<BinaryRun>,
    dst: &mut CompactRunImage,
) -> Result<usize, Box<dyn std::error::Error>> {
    let materializer = eidos_mask::TraceComponentRunCompactMaterializeCleaner::new(
        eidos_mask::TraceComponentRunCompactMaterializeCleanConfig {
            clamp_to_frame: true,
        },
    );
    let report = materializer.apply(
        eidos_mask::TraceComponentRunCompactMaterializeCleanArgs {
            component_runs: scratch.cc_runs.as_slice(),
            width: frame.width,
            height: frame.height,
            active_labels: None,
            runs,
            dst,
        },
        &mut scratch.trace_component_run_compact_materialize,
    )?;
    Ok(report.mask_pixels)
}

fn fill_lpt_roi_box_assignments_with_config(
    workers: &mut [ParallelRoiTraceWorker],
    rois: &[RoiBox],
    config: CompactTraceParallelConfig,
) {
    if workers.is_empty() {
        return;
    }
    let worker_count = workers.len();
    let (first_worker, rest_workers) = workers
        .split_first_mut()
        .expect("workers is non-empty after guard");
    let mut assignments = vec![Vec::new(); worker_count];
    let mut weights = Vec::new();
    let mut order = Vec::new();
    eidos_mask::AreaRoiLptNWayAssignCleaner::new(eidos_mask::AreaRoiLptNWayAssignCleanConfig {
        tie_break: if config.serpentine_assign {
            eidos_mask::CompactRunRoiLptTieBreak::AreaThenYThenSerpentineX
        } else {
            eidos_mask::CompactRunRoiLptTieBreak::AreaThenYThenX
        },
    })
    .assign_into(
        eidos_mask::AreaRoiLptNWayAssignCleanArgs { rois, worker_count },
        &mut first_worker.area_roi_lpt_nway_assign,
        &mut assignments,
        &mut order,
        &mut weights,
    );
    for (worker, assignment) in std::iter::once(&mut *first_worker)
        .chain(rest_workers.iter_mut())
        .zip(assignments.iter())
    {
        worker.assignment_indices.clear();
        worker.assignment_indices.extend_from_slice(assignment);
        worker.assignment_mask_pixels.clear();
    }
    first_worker.assignment_order = order;
    first_worker.assignment_weights = weights;
}

fn fill_lpt_roi_box_assignments_by_compact_foreground(
    workers: &mut [ParallelRoiTraceWorker],
    rois: &[RoiBox],
    runs: &CompactRunImage,
    frame_width: usize,
    frame_height: usize,
) {
    if workers.is_empty() {
        return;
    }
    let worker_count = workers.len();
    let (first_worker, rest_workers) = workers
        .split_first_mut()
        .expect("workers is non-empty after guard");
    let mut mask_pixels = Vec::new();
    let mut assignments = vec![Vec::new(); worker_count];
    let mut order = Vec::new();
    let mut weights = Vec::new();
    eidos_mask::CompactRunRoiLptNWayAssignCleaner::new(
        eidos_mask::CompactRunRoiLptNWayAssignCleanConfig {
            weight_mode: eidos_mask::CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: eidos_mask::CompactRunRoiLptTieBreak::AreaThenYThenX,
        },
    )
    .assign_into(
        eidos_mask::CompactRunRoiLptNWayAssignCleanArgs {
            runs,
            rois,
            frame_width,
            frame_height,
            worker_count,
        },
        &mut first_worker.compact_run_roi_lpt_nway_assign,
        &mut assignments,
        &mut order,
        &mut weights,
        &mut mask_pixels,
    );
    for (worker, assignment) in std::iter::once(&mut *first_worker)
        .chain(rest_workers.iter_mut())
        .zip(assignments.iter())
    {
        worker.assignment_indices.clear();
        worker.assignment_indices.extend_from_slice(assignment);
        worker.assignment_mask_pixels.clear();
        worker
            .assignment_mask_pixels
            .extend(assignment.iter().map(|&index| weights[index]));
    }
    first_worker.assignment_order = order;
    first_worker.assignment_weights = weights;
}

fn fill_lpt_roi_box_assignments_by_compact_run_weight(
    workers: &mut [ParallelRoiTraceWorker],
    rois: &[RoiBox],
    runs: &CompactRunImage,
    frame_width: usize,
    frame_height: usize,
) {
    if workers.is_empty() {
        return;
    }
    let worker_count = workers.len();
    let (first_worker, rest_workers) = workers
        .split_first_mut()
        .expect("workers is non-empty after guard");
    let mut mask_pixels = Vec::new();
    let mut assignments = vec![Vec::new(); worker_count];
    let mut order = Vec::new();
    let mut weights = Vec::new();
    eidos_mask::CompactRunRoiLptNWayAssignCleaner::new(
        eidos_mask::CompactRunRoiLptNWayAssignCleanConfig {
            weight_mode: eidos_mask::CompactRunRoiLptWeightMode::RunWeight,
            tie_break: eidos_mask::CompactRunRoiLptTieBreak::AreaThenYThenX,
        },
    )
    .assign_into(
        eidos_mask::CompactRunRoiLptNWayAssignCleanArgs {
            runs,
            rois,
            frame_width,
            frame_height,
            worker_count,
        },
        &mut first_worker.compact_run_roi_lpt_nway_assign,
        &mut assignments,
        &mut order,
        &mut weights,
        &mut mask_pixels,
    );
    for (worker, assignment) in std::iter::once(&mut *first_worker)
        .chain(rest_workers.iter_mut())
        .zip(assignments.iter())
    {
        worker.assignment_indices.clear();
        worker.assignment_indices.extend_from_slice(assignment);
        worker.assignment_mask_pixels.clear();
        worker
            .assignment_mask_pixels
            .extend(assignment.iter().map(|&index| mask_pixels[index]));
    }
    first_worker.assignment_order = order;
    first_worker.assignment_weights = weights;
}

fn process_compact_trace_assignments(
    worker: &mut ParallelRoiTraceWorker,
    frame_width: usize,
    frame_height: usize,
    runs: &CompactRunImage,
    rois: &[RoiBox],
    min_mask_pixels: usize,
    crop_foreground: bool,
    trace_i16: bool,
) -> Result<(), String> {
    worker.indexed_quads.clear();
    worker
        .quad_finder
        .apply_compact_run_indexed_rois_quads_into_no_metrics(
            frame_width,
            frame_height,
            runs,
            rois,
            worker.assignment_indices.iter().copied(),
            min_mask_pixels,
            crop_foreground,
            trace_i16,
            &mut worker.indexed_quads,
        )
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn process_compact_trace_dynamic_assignments(
    worker: &mut ParallelRoiTraceWorker,
    next_roi: &std::sync::atomic::AtomicUsize,
    roi_order: &[usize],
    frame_width: usize,
    frame_height: usize,
    runs: &CompactRunImage,
    rois: &[RoiBox],
    min_mask_pixels: usize,
    crop_foreground: bool,
    trace_i16: bool,
) -> Result<(), String> {
    worker.indexed_quads.clear();
    let roi_len = if roi_order.is_empty() {
        rois.len()
    } else {
        roi_order.len()
    };
    let dynamic_indices = std::iter::from_fn(|| {
        let order_index = next_roi.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if order_index >= roi_len {
            return None;
        }
        Some(if roi_order.is_empty() {
            order_index
        } else {
            roi_order[order_index]
        })
    });
    worker
        .quad_finder
        .apply_compact_run_indexed_rois_quads_into_no_metrics(
            frame_width,
            frame_height,
            runs,
            rois,
            dynamic_indices,
            min_mask_pixels,
            crop_foreground,
            trace_i16,
            &mut worker.indexed_quads,
        )
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_roi_quads_compact_parallel_two(
    workers: &mut [ParallelRoiTraceWorker],
    frame_width: usize,
    frame_height: usize,
    runs: &CompactRunImage,
    rois: &[RoiBox],
    min_mask_pixels: usize,
    crop_foreground: bool,
    foreground_weight_lpt: bool,
    run_weight_lpt: bool,
    task_count: usize,
    trace_i16: bool,
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    dst.items.clear();
    if rois.is_empty() {
        return Ok(());
    }
    if workers.is_empty() {
        return Err("parallel compact ROI trace requires at least one worker".into());
    }
    if workers.len() < 2 || rois.len() < 2 {
        workers[0]
            .quad_finder
            .apply_compact_run_rois_quads_into_no_metrics(
                frame_width,
                frame_height,
                runs,
                rois,
                min_mask_pixels,
                crop_foreground,
                trace_i16,
                dst,
            )?;
        return Ok(());
    }

    let active_workers = task_count.clamp(2, workers.len());
    let mut merge_sorted_worker_quads = false;
    let config = compact_trace_parallel_config();
    if config.dynamic_assign {
        merge_sorted_worker_quads = !config.dynamic_column_order;
        let roi_order = if config.dynamic_column_order {
            let first_worker = &mut workers[0];
            first_worker.assignment_order.clear();
            let mut mask_pixels = Vec::new();
            if config.dynamic_work_order {
                eidos_mask::CompactRunRoiLptOrderCleaner::new(
                    eidos_mask::CompactRunRoiLptOrderCleanConfig {
                        weight_mode: eidos_mask::CompactRunRoiLptWeightMode::DynamicWork,
                        tie_break: eidos_mask::CompactRunRoiLptTieBreak::XThenY,
                    },
                )
                .build_into(
                    eidos_mask::CompactRunRoiLptOrderCleanArgs {
                        runs,
                        rois,
                        frame_width,
                        frame_height,
                    },
                    &mut first_worker.compact_run_roi_lpt_order,
                    &mut first_worker.assignment_order,
                    &mut first_worker.assignment_weights,
                    &mut mask_pixels,
                );
            } else {
                eidos_mask::AreaRoiLptOrderCleaner::new(eidos_mask::AreaRoiLptOrderCleanConfig {
                    tie_break: eidos_mask::CompactRunRoiLptTieBreak::XThenY,
                })
                .build_into(
                    eidos_mask::AreaRoiLptOrderCleanArgs { rois },
                    &mut first_worker.area_roi_lpt_order,
                    &mut first_worker.assignment_order,
                    &mut first_worker.assignment_weights,
                );
            }
            first_worker.assignment_order.clone()
        } else {
            Vec::new()
        };
        let next_roi = std::sync::atomic::AtomicUsize::new(0);
        workers[..active_workers]
            .par_iter_mut()
            .try_for_each(|worker| {
                process_compact_trace_dynamic_assignments(
                    worker,
                    &next_roi,
                    roi_order.as_slice(),
                    frame_width,
                    frame_height,
                    runs,
                    rois,
                    min_mask_pixels,
                    crop_foreground,
                    trace_i16,
                )
            })
            .map_err(std::io::Error::other)?;
    } else {
        for worker in workers.iter_mut().take(active_workers) {
            worker.assignment_indices.clear();
            worker.assignment_mask_pixels.clear();
        }
        if run_weight_lpt {
            fill_lpt_roi_box_assignments_by_compact_run_weight(
                &mut workers[..active_workers],
                rois,
                runs,
                frame_width,
                frame_height,
            );
        } else if foreground_weight_lpt {
            fill_lpt_roi_box_assignments_by_compact_foreground(
                &mut workers[..active_workers],
                rois,
                runs,
                frame_width,
                frame_height,
            );
        } else {
            fill_lpt_roi_box_assignments_with_config(&mut workers[..active_workers], rois, config);
        }
        if active_workers == 2 {
            let (left, right) = workers[..2].split_at_mut(1);
            let (left_result, right_result) = rayon::join(
                || {
                    process_compact_trace_assignments(
                        &mut left[0],
                        frame_width,
                        frame_height,
                        runs,
                        rois,
                        min_mask_pixels,
                        crop_foreground,
                        trace_i16,
                    )
                },
                || {
                    process_compact_trace_assignments(
                        &mut right[0],
                        frame_width,
                        frame_height,
                        runs,
                        rois,
                        min_mask_pixels,
                        crop_foreground,
                        trace_i16,
                    )
                },
            );
            left_result.map_err(std::io::Error::other)?;
            right_result.map_err(std::io::Error::other)?;
        } else {
            workers[..active_workers]
                .par_iter_mut()
                .try_for_each(|worker| {
                    process_compact_trace_assignments(
                        worker,
                        frame_width,
                        frame_height,
                        runs,
                        rois,
                        min_mask_pixels,
                        crop_foreground,
                        trace_i16,
                    )
                })
                .map_err(std::io::Error::other)?;
        }
    }

    let merge_mode = if merge_sorted_worker_quads {
        eidos_contour::IndexedCandidateMergeMode::MergeSorted
    } else if config.append_unsorted {
        eidos_contour::IndexedCandidateMergeMode::AppendUnsorted
    } else {
        eidos_contour::IndexedCandidateMergeMode::SortByIndex
    };
    let (first_worker, rest_workers) = workers[..active_workers]
        .split_first_mut()
        .expect("active worker count should be nonzero");
    let sources = std::iter::once(first_worker.indexed_quads.as_slice())
        .chain(
            rest_workers
                .iter()
                .map(|worker| worker.indexed_quads.as_slice()),
        )
        .collect::<Vec<_>>();
    dst.items
        .reserve(sources.iter().map(|source| source.len()).sum::<usize>());
    eidos_contour::IndexedCandidateMergeCleaner::new(
        eidos_contour::IndexedCandidateMergeCleanConfig { mode: merge_mode },
    )
    .merge(
        eidos_contour::IndexedCandidateMergeCleanArgs {
            sources: sources.as_slice(),
            dst: &mut dst.items,
        },
        &mut first_worker.indexed_candidate_merge,
    );
    Ok(())
}
