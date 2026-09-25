use std::time::Instant;

use crate::runtime_env::{
    direct_mask_run_tuning, elapsed_us, env_flag, fastedge_cached_grid_config,
    fastedge_direct_rowrun_config, fastedge_mask_prep_row_config, trace_current_labeled_config,
};
use eidos_mask::{
    BinaryRun, BinaryTraceRun, ComponentRowRunRecord, ComponentRunRecord, ComponentRunSpan,
    TraceInitialMaskCountsAction, TraceMaskMode,
};

use super::{
    labeled_rowrun_bands::{
        emit_fastedge_mask_only_labeled_rowruns_nomask_parallel_from_cached_grids,
        prebuild_current_labeled_run_chains, prebuild_current_labeled_run_geometry,
    },
    roi_frontend_env::{
        Frame, MASK_TILE, RoiBox, Scratch, TREE_TILE, build_fastedge_grids_from_cell16,
        build_fastedge_regular_grid_from_cell16, direct_full_word_band_local_prep_enabled,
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
    if direct_geom_only_enabled() {
        if direct_geom_only_two_band_enabled() {
            return emit_fastedge_geom_only_two_band_from_cached_grids(
                frame, scratch, threshold, min_range,
            );
        }
        return emit_fastedge_geom_only_from_cached_grids(frame, scratch, threshold, min_range);
    }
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
        return direct_nomask_reported_mask_pixels(scratch, pixels);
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
    direct_nomask_reported_mask_pixels(scratch, report.mask_pixels)
}

fn direct_nomask_reported_mask_pixels(scratch: &Scratch, mask_pixels: usize) -> usize {
    if direct_skip_run_mask_pixel_counts_enabled() && scratch.mask_pixels_cached != 0 {
        scratch.mask_pixels_cached
    } else {
        mask_pixels
    }
}

fn direct_skip_run_mask_pixel_counts_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn direct_skip_trace_run_mask_pixel_counts_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_SKIP_TRACE_RUN_MASK_PIXEL_COUNTS").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn materialized_mask_cc_enabled() -> bool {
    std::env::var_os("FASTEDGE_MATERIALIZED_MASK_CC").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn emit_materialized_mask_online_cc_runs(
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) -> Result<(), &'static str> {
    if scratch.mask.len() < width.saturating_mul(height) {
        return Err("materialized mask is smaller than frame dimensions");
    }
    scratch.cc_runs.clear();
    scratch.cc_row_offsets.clear();
    scratch.cc_row_offsets.resize(height.saturating_add(1), 0);
    scratch.cc_parent.clear();
    scratch.cc_x0.clear();
    scratch.cc_y0.clear();
    scratch.cc_x1.clear();
    scratch.cc_y1.clear();
    scratch.cc_pixels.clear();
    scratch.cc_parent.push(0);
    scratch.cc_x0.push(0);
    scratch.cc_y0.push(0);
    scratch.cc_x1.push(0);
    scratch.cc_y1.push(0);
    scratch.cc_pixels.push(0);
    scratch.trace_geom_only_row_runs.clear();
    scratch.trace_geom_only_prev_row_runs.clear();
    scratch.trace_touched_roots.clear();
    scratch.trace_candidate_roots.clear();
    scratch.trace_fused_runs.clear();
    scratch.trace_pre_filter_run_count = 0;
    scratch.trace_post_filter_run_count = 0;
    scratch.trace_same_candidate_rows = 0;
    scratch.trace_same_hit_rows = 0;
    scratch.trace_same_hit_runs = 0;

    let labeler = eidos_mask::ComponentRunOnlineBoundsLabeler::new(
        eidos_mask::ComponentRunOnlineLabelConfig {
            merge_gap: 0,
            reuse_identical_previous_row: true,
            resolve_first_previous_label: true,
        },
    );
    for y in 0..height {
        scratch.cc_row_offsets[y] = scratch.cc_runs.len();
        scratch.trace_geom_only_row_runs.clear();
        let row = &scratch.mask[y.saturating_mul(width)..y.saturating_mul(width) + width];
        emit_byte_mask_row_runs(row, y, &mut scratch.trace_geom_only_row_runs);
        scratch.trace_pre_filter_run_count = scratch
            .trace_pre_filter_run_count
            .saturating_add(scratch.trace_geom_only_row_runs.len());
        let report = labeler
            .apply(
                eidos_mask::ComponentRunOnlineBoundsLabelArgs {
                    current_runs: scratch.trace_geom_only_row_runs.as_mut_slice(),
                    previous_runs: scratch.trace_geom_only_prev_row_runs.as_slice(),
                    parent: &mut scratch.cc_parent,
                    x0: &mut scratch.cc_x0,
                    y0: &mut scratch.cc_y0,
                    x1: &mut scratch.cc_x1,
                    y1: &mut scratch.cc_y1,
                    pixels: &mut scratch.cc_pixels,
                },
                &mut scratch.trace_geom_only_online_label,
            )
            .map_err(|_| "materialized mask online label failed")?;
        if report.same_candidate_row {
            scratch.trace_same_candidate_rows = scratch.trace_same_candidate_rows.saturating_add(1);
        }
        if report.same_hit_row {
            scratch.trace_same_hit_rows = scratch.trace_same_hit_rows.saturating_add(1);
            scratch.trace_same_hit_runs = scratch
                .trace_same_hit_runs
                .saturating_add(report.same_hit_run_count);
        }
        scratch.trace_post_filter_run_count = scratch
            .trace_post_filter_run_count
            .saturating_add(scratch.trace_geom_only_row_runs.len());
        scratch
            .cc_runs
            .extend(scratch.trace_geom_only_row_runs.iter().copied().map(|run| {
                ComponentRunRecord {
                    y: run.y as u16,
                    x0: run.start_x as u16,
                    x1: run.end_x as u16,
                    label: run.label as u16,
                }
            }));
        scratch.trace_geom_only_prev_row_runs.clear();
        scratch
            .trace_geom_only_prev_row_runs
            .extend_from_slice(scratch.trace_geom_only_row_runs.as_slice());
    }
    scratch.cc_row_offsets[height] = scratch.cc_runs.len();

    for label in 1..scratch.cc_parent.len() {
        if scratch.cc_pixels.get(label).copied().unwrap_or(0) == 0 {
            continue;
        }
        let root = eidos_mask::component_label_find_readonly(scratch.cc_parent.as_slice(), label);
        if root == label {
            scratch.trace_touched_roots.push(root);
        }
    }
    Ok(())
}

fn emit_byte_mask_row_runs(row: &[u8], y: usize, out: &mut Vec<ComponentRunSpan>) {
    let width = row.len();
    let mut x = 0usize;
    while x < width {
        while x + 16 <= width && load_mask_u128(row, x) == 0 {
            x += 16;
        }
        while x + 8 <= width && load_mask_u64(row, x) == 0 {
            x += 8;
        }
        while x < width && row[x] == 0 {
            x += 1;
        }
        if x >= width {
            break;
        }
        let start = x;
        while x + 16 <= width && load_mask_u128(row, x) == u128::MAX {
            x += 16;
        }
        while x + 8 <= width && load_mask_u64(row, x) == u64::MAX {
            x += 8;
        }
        while x < width && row[x] != 0 {
            x += 1;
        }
        out.push(ComponentRunSpan {
            y: y as u32,
            start_x: start as u32,
            end_x: x as u32,
            label: 0,
        });
    }
}

#[inline(always)]
fn load_mask_u64(row: &[u8], x: usize) -> u64 {
    u64::from_ne_bytes(row[x..x + 8].try_into().expect("u64 chunk in bounds"))
}

#[inline(always)]
fn load_mask_u128(row: &[u8], x: usize) -> u128 {
    u128::from_ne_bytes(row[x..x + 16].try_into().expect("u128 chunk in bounds"))
}

fn direct_geom_only_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_geom_only_two_band_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY_TWO_BAND").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_geom_only_two_band_span_sidecar_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY_TWO_BAND_SPAN_SIDECAR").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_geom_only_two_band_boundary_runs_only_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY_TWO_BAND_BOUNDARY_RUNS_ONLY").is_some_and(
            |value| {
                let value = value.to_string_lossy();
                value == "1"
                    || value.eq_ignore_ascii_case("true")
                    || value.eq_ignore_ascii_case("yes")
            },
        )
    })
}

fn direct_geom_only_two_band_profile_enabled() -> bool {
    std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY_TWO_BAND_PROFILE").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn direct_online_geom_sidecar_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_ONLINE_GEOM_SIDECAR").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_exact_online_geom_sidecar_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_EXACT_ONLINE_GEOM_SIDECAR").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_exact_row_major_runs_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_EXACT_ROW_MAJOR_RUNS").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_exact_component_runs_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_EXACT_COMPONENT_RUNS").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

#[derive(Clone, Copy, Debug)]
struct ExactRunSupportFilterConfig {
    min_len: usize,
    keep_len: usize,
    gap: usize,
    require_both_sides: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct ExactRunSupportFilterReport {
    mask_pixels: usize,
    dropped_runs: usize,
    dropped_pixels: usize,
}

fn exact_run_support_filter_config() -> Option<ExactRunSupportFilterConfig> {
    let enabled = std::env::var_os("EIDOS_RUN_SUPPORT_FILTER").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    });
    enabled.then(|| ExactRunSupportFilterConfig {
        min_len: std::env::var("EIDOS_RUN_SUPPORT_MIN_LEN")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(3),
        keep_len: std::env::var("EIDOS_RUN_SUPPORT_KEEP_LEN")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(8),
        gap: std::env::var("EIDOS_RUN_SUPPORT_GAP")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(1),
        require_both_sides: std::env::var_os("EIDOS_RUN_SUPPORT_BOTH").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        }),
    })
}

fn exact_run_support_fused_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("EIDOS_RUN_SUPPORT_FUSED")
            .map(|value| {
                let value = value.to_string_lossy();
                value == "1"
                    || value.eq_ignore_ascii_case("true")
                    || value.eq_ignore_ascii_case("yes")
            })
            .unwrap_or(false)
    })
}

fn reset_fastedge_online_geom_sidecar(scratch: &mut Scratch) {
    scratch.trace_min_sum.clear();
    scratch.trace_max_sum.clear();
    scratch.trace_min_diff.clear();
    scratch.trace_max_diff.clear();
    scratch.trace_min_sum_point.clear();
    scratch.trace_max_sum_point.clear();
    scratch.trace_min_diff_point.clear();
    scratch.trace_max_diff_point.clear();
    scratch.trace_points_seen.clear();
    scratch.trace_touched_roots.clear();
    scratch.trace_hull_run_heads.clear();
    scratch.trace_hull_run_tails.clear();
    scratch.trace_hull_span_counts.clear();
    scratch.trace_hull_run_next.clear();
    scratch.trace_hull_row_spans.clear();
}

fn finish_fastedge_online_geom_sidecar(scratch: &mut Scratch, mask_pixels: usize) -> usize {
    let labels = scratch.cc_parent.len();
    scratch.trace_touched_roots.clear();
    scratch.direct_active_indices.clear();
    scratch.direct_active_indices.resize(labels, 0);
    for root in 0..labels {
        if scratch.trace_points_seen.get(root).copied().unwrap_or(0) != 0 {
            scratch.direct_active_indices[root] = 1;
            scratch.trace_touched_roots.push(root);
        }
    }
    scratch.trace_current_geom_ready = labels != 0;
    scratch.trace_current_extrema_ready = labels != 0;
    scratch.mask_cc_bounds_ready = true;
    mask_pixels
}

fn finish_fastedge_exact_online_geom_sidecar(scratch: &mut Scratch, mask_pixels: usize) -> usize {
    let labels = scratch.cc_parent.len();
    scratch.trace_touched_roots.clear();
    scratch.direct_active_indices.clear();
    scratch.direct_active_indices.resize(labels, 0);
    for root in 0..labels {
        let canonical =
            eidos_mask::component_label_find_readonly(scratch.cc_parent.as_slice(), root);
        if canonical < labels
            && scratch.trace_points_seen.get(root).copied().unwrap_or(0) != 0
            && scratch.direct_active_indices[canonical] == 0
        {
            scratch.direct_active_indices[canonical] = 1;
            scratch.trace_touched_roots.push(canonical);
        }
    }
    scratch.trace_current_geom_ready = labels != 0;
    scratch.trace_current_extrema_ready = labels != 0;
    scratch.trace_current_chains_ready = false;
    scratch.mask_cc_bounds_ready = true;
    mask_pixels
}

struct OnlineGeomSidecarSink<'a> {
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

impl OnlineGeomSidecarSink<'_> {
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

impl eidos_mask::ComponentRunLabelEventSink for OnlineGeomSidecarSink<'_> {
    fn run(&mut self, event: eidos_mask::ComponentRunLabelRunEvent) {
        if event.root >= self.points_seen.len() {
            self.ensure_slots(event.root.saturating_add(1));
        }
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

    fn union(&mut self, event: eidos_mask::ComponentRunLabelUnionEvent) {
        let labels = event.keep.max(event.drop).saturating_add(1);
        if labels > self.points_seen.len() {
            self.ensure_slots(labels);
        }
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

#[derive(Clone, Copy)]
struct GeomOnlyGridSlices<'a> {
    tile_backgrounds: &'a [u32],
    tile_ranges: &'a [u8],
    tile_mins: &'a [u8],
    shifted_backgrounds: &'a [u32],
    shifted_ranges: &'a [u8],
    shifted_mins: &'a [u8],
    cell_mins: &'a [u8],
    cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Default)]
struct GeomOnlyBandReport {
    mask_pixels: usize,
    pre_filter_run_count: usize,
    post_filter_run_count: usize,
    same_candidate_rows: usize,
    same_hit_rows: usize,
    same_hit_runs: usize,
    select_us: f64,
    row_emit_us: f64,
    row_label_us: f64,
    row_store_us: f64,
}

#[allow(clippy::too_many_arguments)]
fn emit_fastedge_geom_only_band_from_cached_grids(
    gray: &[u8],
    width: usize,
    height: usize,
    y_start: usize,
    y_end: usize,
    threshold: u8,
    min_range: u8,
    merge_gap: usize,
    grids: GeomOnlyGridSlices<'_>,
    active_cell_source: Option<&[u8]>,
    row_runs: &mut Vec<ComponentRunSpan>,
    prev_row_runs: &mut Vec<ComponentRunSpan>,
    row_emit: &mut eidos_mask::ThresholdActiveCellRowRunEmitScratch,
    label_scratch: &mut eidos_mask::ComponentRunOnlineLabelScratch,
    active_cells: &mut Vec<eidos_mask::ThresholdActiveCell>,
    runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut Vec<usize>,
    parent: &mut Vec<usize>,
    x0: &mut Vec<usize>,
    y0_bounds: &mut Vec<usize>,
    x1: &mut Vec<usize>,
    y1_bounds: &mut Vec<usize>,
    pixels: &mut Vec<usize>,
    mut root_scan_spans: Option<&mut Vec<eidos_mask::TraceComponentRunRootScanSpan>>,
    boundary_runs_only: bool,
    keep_last_boundary_row: bool,
) -> GeomOnlyBandReport {
    runs.clear();
    row_offsets.clear();
    row_offsets.resize(y_end.saturating_sub(y_start).saturating_add(1), 0);
    parent.clear();
    x0.clear();
    y0_bounds.clear();
    x1.clear();
    y1_bounds.clear();
    pixels.clear();
    row_runs.clear();
    prev_row_runs.clear();
    active_cells.clear();
    if let Some(spans) = root_scan_spans.as_deref_mut() {
        spans.clear();
    }

    let selector =
        eidos_mask::ThresholdActiveCellSelector::new(eidos_mask::ThresholdActiveCellSelectConfig {
            tile_size: MASK_TILE,
            threshold,
            min_range,
            min_mixed_cell_range: fastedge_direct_rowrun_config().mixed_cell_min_range,
            pack_full_spans: false,
        });
    let row_emitter = eidos_mask::ThresholdActiveCellRowRunEmitter::new(
        eidos_mask::ThresholdActiveCellRowRunEmitConfig::with_env_gates(
            merge_gap,
            direct_skip_trace_run_mask_pixel_counts_enabled(),
            false,
        ),
    );
    let labeler = eidos_mask::ComponentRunOnlineBoundsLabeler::new(
        eidos_mask::ComponentRunOnlineLabelConfig {
            merge_gap: merge_gap as u32,
            reuse_identical_previous_row: false,
            resolve_first_previous_label: true,
        },
    );

    let shift = MASK_TILE / 2;
    let mut report = GeomOnlyBandReport::default();
    let profile = direct_geom_only_two_band_profile_enabled();
    let mut y_chunk = y_start;
    while y_chunk < y_end {
        let chunk_end = y_chunk.saturating_add(shift).min(y_end);
        let cell_row = y_chunk / shift;
        let select_start = profile.then(Instant::now);
        let (active_range, select_report) = selector
            .select_append(
                eidos_mask::ThresholdActiveCellSelectArgs {
                    width,
                    height,
                    cell_row,
                    active_cells: active_cell_source,
                    tile_backgrounds: grids.tile_backgrounds,
                    tile_ranges: grids.tile_ranges,
                    tile_mins: grids.tile_mins,
                    shifted_backgrounds: grids.shifted_backgrounds,
                    shifted_ranges: grids.shifted_ranges,
                    shifted_mins: grids.shifted_mins,
                    cell_mins: grids.cell_mins,
                    cell_maxs: grids.cell_maxs,
                },
                active_cells,
            )
            .expect("geom-only two-band active-cell selection should accept cached grids");
        if let Some(start) = select_start {
            report.select_us += elapsed_us(start);
        }
        let selected_cells = &active_cells[active_range];
        report.pre_filter_run_count = report
            .pre_filter_run_count
            .saturating_add(select_report.active_cell_count);
        for y in y_chunk..chunk_end {
            let local_y = y.saturating_sub(y_start);
            row_offsets[local_y] = runs.len();
            row_runs.clear();
            if !selected_cells.is_empty() {
                let emit_start = profile.then(Instant::now);
                let row_report = row_emitter
                    .apply_into(
                        eidos_mask::ThresholdActiveCellRowRunEmitArgs {
                            gray,
                            width,
                            y,
                            active_cells: selected_cells,
                        },
                        row_runs,
                        row_emit,
                    )
                    .expect("geom-only two-band row run emitter should accept selected cells");
                if let Some(start) = emit_start {
                    report.row_emit_us += elapsed_us(start);
                }
                report.mask_pixels = report.mask_pixels.saturating_add(row_report.pixel_count);
                report.post_filter_run_count = report
                    .post_filter_run_count
                    .saturating_add(row_report.run_count);
            }
            let label_start = profile.then(Instant::now);
            let label_report = labeler
                .apply(
                    eidos_mask::ComponentRunOnlineBoundsLabelArgs {
                        current_runs: row_runs.as_mut_slice(),
                        previous_runs: prev_row_runs.as_slice(),
                        parent,
                        x0,
                        y0: y0_bounds,
                        x1,
                        y1: y1_bounds,
                        pixels,
                    },
                    label_scratch,
                )
                .expect("geom-only two-band online bounds labeler should accept row runs");
            if let Some(start) = label_start {
                report.row_label_us += elapsed_us(start);
            }
            report.same_candidate_rows = report
                .same_candidate_rows
                .saturating_add(usize::from(label_report.same_candidate_row));
            if label_report.same_hit_row {
                report.same_hit_rows = report.same_hit_rows.saturating_add(1);
                report.same_hit_runs = report
                    .same_hit_runs
                    .saturating_add(label_report.same_hit_run_count);
            }
            let store_start = profile.then(Instant::now);
            if boundary_runs_only {
                let keep_row = if keep_last_boundary_row {
                    y + 1 == y_end
                } else {
                    y == y_start
                };
                if keep_row {
                    runs.clear();
                    runs.extend(row_runs.iter().copied().map(|run| ComponentRunRecord {
                        y: run.y as u16,
                        x0: run.start_x as u16,
                        x1: run.end_x as u16,
                        label: run.label as u16,
                    }));
                }
            } else {
                runs.extend(row_runs.iter().copied().map(|run| ComponentRunRecord {
                    y: run.y as u16,
                    x0: run.start_x as u16,
                    x1: run.end_x as u16,
                    label: run.label as u16,
                }));
            }
            if let Some(spans) = root_scan_spans.as_deref_mut() {
                spans.extend(row_runs.iter().copied().map(|run| {
                    eidos_mask::TraceComponentRunRootScanSpan::new(
                        run.label as usize,
                        y,
                        run.start_x as usize,
                        run.end_x as usize,
                        true,
                    )
                }));
            }
            if let Some(start) = store_start {
                report.row_store_us += elapsed_us(start);
            }
            row_offsets[local_y + 1] = runs.len();
            prev_row_runs.clear();
            prev_row_runs.extend_from_slice(row_runs.as_slice());
        }
        y_chunk = chunk_end;
    }
    report
}

fn finish_fastedge_geom_only_from_merged_runs(
    width: usize,
    height: usize,
    scratch: &mut Scratch,
    mask_pixels: usize,
    relabel_start: Instant,
    spans_already_built: bool,
) -> usize {
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    scratch.mask_cc_labels_ready = true;
    scratch.mask_cc_bounds_ready = true;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.mask_cc_runs_ready = false;

    let labels = scratch.cc_parent.len();
    if labels == 0 {
        return mask_pixels;
    }

    scratch.trace_touched_roots.clear();
    scratch.trace_touched_roots.reserve(labels);
    scratch.direct_active_indices.clear();
    scratch.direct_active_indices.resize(labels, 0);
    if spans_already_built {
        for span in scratch.trace_component_run_root_scan_spans.iter_mut() {
            let root = eidos_mask::component_label_find_readonly(
                scratch.cc_parent.as_slice(),
                span.root(),
            );
            span.set_root(root);
            if root < labels && scratch.direct_active_indices[root] == 0 {
                scratch.direct_active_indices[root] = 1;
                scratch.trace_touched_roots.push(root);
            }
        }
    } else {
        scratch.trace_component_run_root_scan_spans.clear();
        for run in scratch.cc_runs.iter().copied() {
            let root = eidos_mask::component_label_find_readonly(
                scratch.cc_parent.as_slice(),
                run.label as usize,
            );
            scratch.trace_component_run_root_scan_spans.push(
                eidos_mask::TraceComponentRunRootScanSpan::new(
                    root,
                    run.y as usize,
                    run.x0 as usize,
                    run.x1 as usize,
                    true,
                ),
            );
            if root < labels && scratch.direct_active_indices[root] == 0 {
                scratch.direct_active_indices[root] = 1;
                scratch.trace_touched_roots.push(root);
            }
        }
    }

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
            run_capacity: scratch.trace_component_run_root_scan_spans.len(),
            bounds_mode: None,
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
    eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleaner::new(
        eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanConfig {
            chain_by_root: false,
            build_hull_spans: true,
            skip_extrema_for_hull: false,
            no_run: usize::MAX,
            hull_row_sample:
                eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig::default(),
            active_row_sample:
                eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig::default(),
        },
    )
    .process(
        eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanArgs {
            spans: scratch.trace_component_run_root_scan_spans.as_slice(),
            active: true,
            component_x0: scratch.cc_x0.as_slice(),
            component_y0: scratch.cc_y0.as_slice(),
            component_x1: scratch.cc_x1.as_slice(),
            component_y1: scratch.cc_y1.as_slice(),
            frame_width: width,
            frame_height: height,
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
    scratch.trace_profile_relabel_us = elapsed_us(relabel_start);
    scratch.trace_current_geom_ready = true;
    scratch.trace_current_extrema_ready = true;
    scratch.mask_cc_bounds_ready = true;
    mask_pixels
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::ptr_arg)]
fn join_fastedge_geom_only_two_band_boundary_runs(
    top_boundary_runs: &[ComponentRunRecord],
    bottom_boundary_runs: &[ComponentRunRecord],
    top_label_len: usize,
    parent: &mut Vec<usize>,
    top_x0: &mut Vec<usize>,
    top_y0: &mut Vec<usize>,
    top_x1: &mut Vec<usize>,
    top_y1: &mut Vec<usize>,
    top_pixels: &mut Vec<usize>,
    bottom_parent: &mut Vec<usize>,
    bottom_x0: &mut Vec<usize>,
    bottom_y0: &mut Vec<usize>,
    bottom_x1: &mut Vec<usize>,
    bottom_y1: &mut Vec<usize>,
    bottom_pixels: &mut Vec<usize>,
) -> usize {
    parent.reserve(bottom_parent.len());
    for label in bottom_parent.iter().copied() {
        parent.push(label.saturating_add(top_label_len));
    }
    top_x0.append(bottom_x0);
    top_y0.append(bottom_y0);
    top_x1.append(bottom_x1);
    top_y1.append(bottom_y1);
    top_pixels.append(bottom_pixels);

    let mut union_count = 0usize;
    let mut top_index_start = 0usize;
    for bottom in bottom_boundary_runs.iter().copied() {
        while top_index_start < top_boundary_runs.len()
            && (top_boundary_runs[top_index_start].x1 as usize) < bottom.x0 as usize
        {
            top_index_start += 1;
        }
        let mut top_index = top_index_start;
        let bottom_label = (bottom.label as usize).saturating_add(top_label_len);
        while top_index < top_boundary_runs.len()
            && (top_boundary_runs[top_index].x0 as usize) <= bottom.x1 as usize
        {
            let top = top_boundary_runs[top_index];
            eidos_mask::component_label_union_min_root_with_stats(
                parent.as_mut_slice(),
                top_x0.as_mut_slice(),
                top_y0.as_mut_slice(),
                top_x1.as_mut_slice(),
                top_y1.as_mut_slice(),
                top_pixels.as_mut_slice(),
                bottom_label,
                top.label as usize,
            );
            union_count += 1;
            top_index += 1;
        }
    }
    union_count
}

fn direct_geom_only_component_active_source_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY_COMPONENT_ACTIVE_SOURCE").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_geom_only_component_active_source_filter_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_GEOM_ONLY_COMPONENT_ACTIVE_FILTER").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn build_sparse_component_active_cell_source_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> bool {
    if !direct_geom_only_component_active_source_enabled() {
        return false;
    }
    let width = frame.width;
    let height = frame.height;
    let shift = MASK_TILE / 2;
    let cells_x = width.div_ceil(shift);
    let cells_y = height.div_ceil(shift);
    if cells_x == 0 || cells_y == 0 {
        scratch.trace_sparse_active_cells.clear();
        return true;
    }

    let report = eidos_mask::TraceFastCellGridActiveCellRunCleaner::new(
        eidos_mask::TraceFastCellGridActiveCellRunCleanConfig {
            mask_tile: MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels: direct_trace_row_span_min_dark_pixels(),
        },
    )
    .expect("valid fastedge active-cell component source configuration")
    .build_into(
        eidos_mask::TraceFastCellGridActiveCellRunCleanArgs {
            luma: frame.gray.as_ref(),
            width,
            height,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
        },
        &mut scratch.trace_fast_cell_grid_active_cell_run,
        &mut scratch.trace_sparse_rowspan_cell_runs,
    );
    scratch.trace_pre_filter_run_count = scratch
        .trace_pre_filter_run_count
        .saturating_add(report.active_cells);

    if direct_geom_only_component_active_source_filter_enabled() {
        filter_sparse_rowspan_cell_runs_by_components(width, height, scratch);
    }

    scratch.trace_sparse_active_cells.clear();
    scratch
        .trace_sparse_active_cells
        .resize(cells_x.saturating_mul(cells_y), 0);
    for run in scratch.trace_sparse_rowspan_cell_runs.iter().copied() {
        let y = run.y as usize;
        if y >= cells_y {
            continue;
        }
        let x0 = (run.start_x as usize).min(cells_x);
        let x1 = (run.end_x as usize).min(cells_x);
        if x0 >= x1 {
            continue;
        }
        let row = y.saturating_mul(cells_x);
        scratch.trace_sparse_active_cells[row + x0..row + x1].fill(1);
    }
    true
}

fn emit_fastedge_geom_only_two_band_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> usize {
    let width = frame.width;
    let height = frame.height;
    let run_tuning = direct_mask_run_tuning(MASK_TILE, threshold, min_range);
    if run_tuning.run_merge_gap != 0 {
        return emit_fastedge_geom_only_from_cached_grids(frame, scratch, threshold, min_range);
    }
    if direct_online_geom_sidecar_enabled() {
        return emit_fastedge_geom_only_from_cached_grids(frame, scratch, threshold, min_range);
    }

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
    scratch.trace_empty_active_band_skip_count = 0;
    scratch.trace_empty_active_row_skip_count = 0;

    scratch.cc_runs.clear();
    scratch.trace_runs.clear();
    scratch.cc_row_offsets.clear();
    scratch.trace_row_offsets.clear();
    scratch.cc_parent.clear();
    scratch.seed_parent.clear();
    scratch.cc_x0.clear();
    scratch.cc_y0.clear();
    scratch.cc_x1.clear();
    scratch.cc_y1.clear();
    scratch.cc_pixels.clear();
    scratch.seed_x0.clear();
    scratch.seed_y0.clear();
    scratch.seed_x1.clear();
    scratch.seed_y1.clear();
    scratch.seed_pixels.clear();
    scratch.trace_component_run_root_scan_spans.clear();
    scratch.direct_active_cells.clear();
    scratch.direct_active_cells_b.clear();
    scratch.trace_touched_roots.clear();
    scratch.trace_fused_runs.clear();
    scratch.trace_root_run_heads.clear();
    scratch.trace_root_run_tails.clear();
    scratch.trace_root_run_next.clear();
    scratch.mask_cc_runs_ready = false;
    scratch.mask_cc_labels_ready = false;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.mask_cc_bounds_ready = false;
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_chains_ready = false;
    scratch.trace_current_extrema_ready = false;

    if width == 0 || height == 0 {
        scratch.mask_ready = true;
        scratch.mask_pixels_cached = 0;
        return 0;
    }
    let shift = MASK_TILE / 2;
    let split_y = ((height / 2) / shift) * shift;
    if split_y == 0 || split_y >= height {
        return emit_fastedge_geom_only_from_cached_grids(frame, scratch, threshold, min_range);
    }

    let sparse_active_source_ready = build_sparse_component_active_cell_source_from_cached_grids(
        frame, scratch, threshold, min_range,
    );
    let grids = GeomOnlyGridSlices {
        tile_backgrounds: scratch.tile_backgrounds.as_slice(),
        tile_ranges: scratch.tile_ranges.as_slice(),
        tile_mins: scratch.tile_mins.as_slice(),
        shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
        shifted_ranges: scratch.shifted_ranges.as_slice(),
        shifted_mins: scratch.shifted_mins.as_slice(),
        cell_mins: scratch.cell_mins.as_slice(),
        cell_maxs: scratch.cell_maxs.as_slice(),
    };
    let publish_start = Instant::now();
    let span_sidecar = direct_geom_only_two_band_span_sidecar_enabled();
    let boundary_runs_only = span_sidecar && direct_geom_only_two_band_boundary_runs_only_enabled();
    let sparse_active_source =
        sparse_active_source_ready.then_some(scratch.trace_sparse_active_cells.as_slice());

    let gray = frame.gray.as_ref();
    #[cfg(feature = "rayon")]
    let (top_report, bottom_report) = rayon::join(
        || {
            emit_fastedge_geom_only_band_from_cached_grids(
                gray,
                width,
                height,
                0,
                split_y,
                threshold,
                min_range,
                run_tuning.run_merge_gap,
                grids,
                sparse_active_source,
                &mut scratch.trace_geom_only_row_runs,
                &mut scratch.trace_geom_only_prev_row_runs,
                &mut scratch.trace_geom_only_row_emit,
                &mut scratch.trace_geom_only_online_label,
                &mut scratch.direct_active_cells,
                &mut scratch.cc_runs,
                &mut scratch.cc_row_offsets,
                &mut scratch.cc_parent,
                &mut scratch.cc_x0,
                &mut scratch.cc_y0,
                &mut scratch.cc_x1,
                &mut scratch.cc_y1,
                &mut scratch.cc_pixels,
                span_sidecar.then_some(&mut scratch.trace_component_run_root_scan_spans),
                boundary_runs_only,
                true,
            )
        },
        || {
            emit_fastedge_geom_only_band_from_cached_grids(
                gray,
                width,
                height,
                split_y,
                height,
                threshold,
                min_range,
                run_tuning.run_merge_gap,
                grids,
                sparse_active_source,
                &mut scratch.trace_geom_only_bottom_row_runs,
                &mut scratch.trace_geom_only_bottom_prev_row_runs,
                &mut scratch.trace_geom_only_bottom_row_emit,
                &mut scratch.trace_geom_only_bottom_online_label,
                &mut scratch.direct_active_cells_b,
                &mut scratch.trace_runs,
                &mut scratch.trace_row_offsets,
                &mut scratch.seed_parent,
                &mut scratch.seed_x0,
                &mut scratch.seed_y0,
                &mut scratch.seed_x1,
                &mut scratch.seed_y1,
                &mut scratch.seed_pixels,
                span_sidecar.then_some(&mut scratch.trace_component_run_root_bounds_scan_spans),
                boundary_runs_only,
                false,
            )
        },
    );
    #[cfg(not(feature = "rayon"))]
    let (top_report, bottom_report) = {
        let top = emit_fastedge_geom_only_band_from_cached_grids(
            gray,
            width,
            height,
            0,
            split_y,
            threshold,
            min_range,
            run_tuning.run_merge_gap,
            grids,
            sparse_active_source,
            &mut scratch.trace_geom_only_row_runs,
            &mut scratch.trace_geom_only_prev_row_runs,
            &mut scratch.trace_geom_only_row_emit,
            &mut scratch.trace_geom_only_online_label,
            &mut scratch.direct_active_cells,
            &mut scratch.cc_runs,
            &mut scratch.cc_row_offsets,
            &mut scratch.cc_parent,
            &mut scratch.cc_x0,
            &mut scratch.cc_y0,
            &mut scratch.cc_x1,
            &mut scratch.cc_y1,
            &mut scratch.cc_pixels,
            span_sidecar.then_some(&mut scratch.trace_component_run_root_scan_spans),
            boundary_runs_only,
            true,
        );
        let bottom = emit_fastedge_geom_only_band_from_cached_grids(
            gray,
            width,
            height,
            split_y,
            height,
            threshold,
            min_range,
            run_tuning.run_merge_gap,
            grids,
            sparse_active_source,
            &mut scratch.trace_geom_only_bottom_row_runs,
            &mut scratch.trace_geom_only_bottom_prev_row_runs,
            &mut scratch.trace_geom_only_bottom_row_emit,
            &mut scratch.trace_geom_only_bottom_online_label,
            &mut scratch.direct_active_cells_b,
            &mut scratch.trace_runs,
            &mut scratch.trace_row_offsets,
            &mut scratch.seed_parent,
            &mut scratch.seed_x0,
            &mut scratch.seed_y0,
            &mut scratch.seed_x1,
            &mut scratch.seed_y1,
            &mut scratch.seed_pixels,
            span_sidecar.then_some(&mut scratch.trace_component_run_root_bounds_scan_spans),
            boundary_runs_only,
            false,
        );
        (top, bottom)
    };
    scratch.trace_profile_publish_us = elapsed_us(publish_start);

    scratch.trace_pre_filter_run_count = top_report
        .pre_filter_run_count
        .saturating_add(bottom_report.pre_filter_run_count);
    scratch.trace_post_filter_run_count = top_report
        .post_filter_run_count
        .saturating_add(bottom_report.post_filter_run_count);
    scratch.trace_same_candidate_rows = top_report
        .same_candidate_rows
        .saturating_add(bottom_report.same_candidate_rows);
    scratch.trace_same_hit_rows = top_report
        .same_hit_rows
        .saturating_add(bottom_report.same_hit_rows);
    scratch.trace_same_hit_runs = top_report
        .same_hit_runs
        .saturating_add(bottom_report.same_hit_runs);
    scratch.trace_empty_active_band_skip_count = 0;
    scratch.trace_empty_active_row_skip_count = 0;
    scratch.trace_profile_workspace_prepare_us = top_report.select_us + bottom_report.select_us;
    scratch.trace_profile_root_chain_us = top_report.row_emit_us + bottom_report.row_emit_us;
    scratch.trace_profile_post_compact_us = top_report.row_label_us + bottom_report.row_label_us;
    scratch.trace_profile_ready_finalize_us = top_report.row_store_us + bottom_report.row_store_us;
    let mask_pixels = top_report
        .mask_pixels
        .saturating_add(bottom_report.mask_pixels);

    let join_start = Instant::now();
    let top_label_len_before_join = scratch.cc_parent.len();
    if boundary_runs_only {
        let _ = join_fastedge_geom_only_two_band_boundary_runs(
            scratch.cc_runs.as_slice(),
            scratch.trace_runs.as_slice(),
            top_label_len_before_join,
            &mut scratch.cc_parent,
            &mut scratch.cc_x0,
            &mut scratch.cc_y0,
            &mut scratch.cc_x1,
            &mut scratch.cc_y1,
            &mut scratch.cc_pixels,
            &mut scratch.seed_parent,
            &mut scratch.seed_x0,
            &mut scratch.seed_y0,
            &mut scratch.seed_x1,
            &mut scratch.seed_y1,
            &mut scratch.seed_pixels,
        );
    } else {
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleaner::default()
            .join(
                eidos_mask::TraceLabeledRowrunTwoRangeJoinCleanArgs {
                    split_y,
                    height,
                    defer_bottom_label_offset: false,
                    build_bounds: true,
                    compress_labels: false,
                    top_runs: &mut scratch.cc_runs,
                    top_parent: &mut scratch.cc_parent,
                    top_row_offsets: &mut scratch.cc_row_offsets,
                    top_x0: &mut scratch.cc_x0,
                    top_y0: &mut scratch.cc_y0,
                    top_x1: &mut scratch.cc_x1,
                    top_y1: &mut scratch.cc_y1,
                    top_pixels: &mut scratch.cc_pixels,
                    bottom_runs: &mut scratch.trace_runs,
                    bottom_parent: &mut scratch.seed_parent,
                    bottom_row_offsets: &scratch.trace_row_offsets,
                    bottom_x0: &mut scratch.seed_x0,
                    bottom_y0: &mut scratch.seed_y0,
                    bottom_x1: &mut scratch.seed_x1,
                    bottom_y1: &mut scratch.seed_y1,
                    bottom_pixels: &mut scratch.seed_pixels,
                },
                &mut scratch.trace_labeled_rowrun_two_range_join,
            )
            .expect("geom-only two-band join should accept split run sets");
    }
    if span_sidecar {
        for span in scratch
            .trace_component_run_root_bounds_scan_spans
            .iter_mut()
        {
            span.set_root(span.root().saturating_add(top_label_len_before_join));
        }
        scratch.trace_component_run_root_scan_spans.extend(
            scratch
                .trace_component_run_root_bounds_scan_spans
                .iter()
                .copied(),
        );
    }
    scratch.trace_profile_join_us = elapsed_us(join_start);

    finish_fastedge_geom_only_from_merged_runs(
        width,
        height,
        scratch,
        mask_pixels,
        Instant::now(),
        span_sidecar,
    )
}

fn emit_fastedge_geom_only_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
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
    scratch.trace_empty_active_band_skip_count = 0;
    scratch.trace_empty_active_row_skip_count = 0;

    scratch.cc_runs.clear();
    scratch.trace_runs.clear();
    scratch.cc_row_offsets.clear();
    scratch.cc_row_offsets.resize(height.saturating_add(1), 0);
    scratch.cc_parent.clear();
    scratch.cc_x0.clear();
    scratch.cc_y0.clear();
    scratch.cc_x1.clear();
    scratch.cc_y1.clear();
    scratch.cc_pixels.clear();
    scratch.cc_prev_runs.clear();
    scratch.cc_curr_runs.clear();
    scratch.trace_geom_only_prev_row_runs.clear();
    scratch.trace_component_run_root_scan_spans.clear();
    scratch.direct_active_cells.clear();
    scratch.trace_touched_roots.clear();
    scratch.trace_fused_runs.clear();
    scratch.trace_root_run_heads.clear();
    scratch.trace_root_run_tails.clear();
    scratch.trace_root_run_next.clear();
    scratch.mask_cc_runs_ready = false;
    scratch.mask_cc_labels_ready = false;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.mask_cc_bounds_ready = false;
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_chains_ready = false;
    scratch.trace_current_extrema_ready = false;

    let online_geom_sidecar = direct_online_geom_sidecar_enabled();
    if online_geom_sidecar {
        reset_fastedge_online_geom_sidecar(scratch);
    }

    if width == 0 || height == 0 {
        scratch.mask_ready = true;
        scratch.mask_pixels_cached = 0;
        return 0;
    }

    let publish_start = Instant::now();
    let rowrun_config = fastedge_direct_rowrun_config();
    let selector =
        eidos_mask::ThresholdActiveCellSelector::new(eidos_mask::ThresholdActiveCellSelectConfig {
            tile_size: MASK_TILE,
            threshold,
            min_range,
            min_mixed_cell_range: rowrun_config.mixed_cell_min_range,
            pack_full_spans: false,
        });
    let run_tuning = direct_mask_run_tuning(MASK_TILE, threshold, min_range);
    let row_emitter = eidos_mask::ThresholdActiveCellRowRunEmitter::new(
        eidos_mask::ThresholdActiveCellRowRunEmitConfig::with_env_gates(
            run_tuning.run_merge_gap,
            direct_skip_trace_run_mask_pixel_counts_enabled(),
            false,
        ),
    );
    let labeler = eidos_mask::ComponentRunOnlineBoundsLabeler::new(
        eidos_mask::ComponentRunOnlineLabelConfig {
            merge_gap: run_tuning.run_merge_gap as u32,
            reuse_identical_previous_row: false,
            resolve_first_previous_label: true,
        },
    );
    let shift = MASK_TILE / 2;
    let mut mask_pixels = 0usize;
    let mut y0 = 0usize;
    let mut online_geom_sidecar_scratch =
        eidos_contour::ComponentRunRootGeometrySidecarCleanScratch::default();
    let online_geom_sidecar_cleaner =
        eidos_contour::ComponentRunRootGeometrySidecarCleaner::default();
    while y0 < height {
        let y1 = y0.saturating_add(shift).min(height);
        let cell_row = y0 / shift;
        let (active_range, select_report) = selector
            .select_append(
                eidos_mask::ThresholdActiveCellSelectArgs {
                    width,
                    height,
                    cell_row,
                    active_cells: None,
                    tile_backgrounds: scratch.tile_backgrounds.as_slice(),
                    tile_ranges: scratch.tile_ranges.as_slice(),
                    tile_mins: scratch.tile_mins.as_slice(),
                    shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
                    shifted_ranges: scratch.shifted_ranges.as_slice(),
                    shifted_mins: scratch.shifted_mins.as_slice(),
                    cell_mins: scratch.cell_mins.as_slice(),
                    cell_maxs: scratch.cell_maxs.as_slice(),
                },
                &mut scratch.direct_active_cells,
            )
            .expect("geom-only active-cell selection should accept cached grids");
        let active_cells = &scratch.direct_active_cells[active_range];
        scratch.trace_pre_filter_run_count = scratch
            .trace_pre_filter_run_count
            .saturating_add(select_report.active_cell_count);
        for y in y0..y1 {
            scratch.trace_geom_only_row_runs.clear();
            if !active_cells.is_empty() {
                let row_report = row_emitter
                    .apply_into(
                        eidos_mask::ThresholdActiveCellRowRunEmitArgs {
                            gray: frame.gray.as_ref(),
                            width,
                            y,
                            active_cells,
                        },
                        &mut scratch.trace_geom_only_row_runs,
                        &mut scratch.trace_geom_only_row_emit,
                    )
                    .expect("geom-only row run emitter should accept selected active cells");
                mask_pixels = mask_pixels.saturating_add(row_report.pixel_count);
                scratch.trace_post_filter_run_count = scratch
                    .trace_post_filter_run_count
                    .saturating_add(row_report.run_count);
            }
            let label_report = if online_geom_sidecar {
                let mut sidecar = OnlineGeomSidecarSink {
                    frame_width: width,
                    frame_height: height,
                    no_span: usize::MAX,
                    cleaner: &online_geom_sidecar_cleaner,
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
                    scratch: &mut online_geom_sidecar_scratch,
                };
                labeler
                    .apply_with_events(
                        eidos_mask::ComponentRunOnlineBoundsLabelArgs {
                            current_runs: scratch.trace_geom_only_row_runs.as_mut_slice(),
                            previous_runs: scratch.trace_geom_only_prev_row_runs.as_slice(),
                            parent: &mut scratch.cc_parent,
                            x0: &mut scratch.cc_x0,
                            y0: &mut scratch.cc_y0,
                            x1: &mut scratch.cc_x1,
                            y1: &mut scratch.cc_y1,
                            pixels: &mut scratch.cc_pixels,
                        },
                        &mut scratch.trace_geom_only_online_label,
                        &mut sidecar,
                    )
                    .expect("geom-only online bounds labeler should accept row runs")
            } else {
                labeler
                    .apply(
                        eidos_mask::ComponentRunOnlineBoundsLabelArgs {
                            current_runs: scratch.trace_geom_only_row_runs.as_mut_slice(),
                            previous_runs: scratch.trace_geom_only_prev_row_runs.as_slice(),
                            parent: &mut scratch.cc_parent,
                            x0: &mut scratch.cc_x0,
                            y0: &mut scratch.cc_y0,
                            x1: &mut scratch.cc_x1,
                            y1: &mut scratch.cc_y1,
                            pixels: &mut scratch.cc_pixels,
                        },
                        &mut scratch.trace_geom_only_online_label,
                    )
                    .expect("geom-only online bounds labeler should accept row runs")
            };
            if label_report.same_candidate_row {
                scratch.trace_same_candidate_rows =
                    scratch.trace_same_candidate_rows.saturating_add(1);
            }
            if label_report.same_hit_row {
                scratch.trace_same_hit_rows = scratch.trace_same_hit_rows.saturating_add(1);
                scratch.trace_same_hit_runs = scratch
                    .trace_same_hit_runs
                    .saturating_add(label_report.same_hit_run_count);
            }
            if !online_geom_sidecar {
                for run in scratch.trace_geom_only_row_runs.iter().copied() {
                    scratch.trace_component_run_root_scan_spans.push(
                        eidos_mask::TraceComponentRunRootScanSpan::new(
                            run.label as usize,
                            y,
                            run.start_x as usize,
                            run.end_x as usize,
                            true,
                        ),
                    );
                }
            }
            scratch.trace_geom_only_prev_row_runs.clear();
            scratch
                .trace_geom_only_prev_row_runs
                .extend_from_slice(scratch.trace_geom_only_row_runs.as_slice());
        }
        y0 = y1;
    }
    scratch.trace_profile_publish_us = elapsed_us(publish_start);
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    scratch.mask_cc_labels_ready = true;
    scratch.mask_cc_bounds_ready = true;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.mask_cc_runs_ready = false;

    let labels = scratch.cc_parent.len();
    if labels == 0 {
        return mask_pixels;
    }

    let relabel_start = Instant::now();
    if online_geom_sidecar {
        let mask_pixels = finish_fastedge_online_geom_sidecar(scratch, mask_pixels);
        scratch.trace_profile_relabel_us = elapsed_us(relabel_start);
        return mask_pixels;
    }
    scratch.trace_touched_roots.clear();
    scratch.trace_touched_roots.reserve(labels);
    scratch.direct_active_indices.clear();
    scratch.direct_active_indices.resize(labels, 0);
    for span in scratch.trace_component_run_root_scan_spans.iter_mut() {
        let root =
            eidos_mask::component_label_find_readonly(scratch.cc_parent.as_slice(), span.root());
        span.set_root(root);
        if root < labels && scratch.direct_active_indices[root] == 0 {
            scratch.direct_active_indices[root] = 1;
            scratch.trace_touched_roots.push(root);
        }
    }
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
            run_capacity: scratch.trace_component_run_root_scan_spans.len(),
            bounds_mode: None,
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
    eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleaner::new(
        eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanConfig {
            chain_by_root: false,
            build_hull_spans: true,
            skip_extrema_for_hull: false,
            no_run: usize::MAX,
            hull_row_sample:
                eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig::default(),
            active_row_sample:
                eidos_contour::ActiveHullRunBoundaryExtremaRowSampleCleanConfig::default(),
        },
    )
    .process(
        eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanArgs {
            spans: scratch.trace_component_run_root_scan_spans.as_slice(),
            active: true,
            component_x0: scratch.cc_x0.as_slice(),
            component_y0: scratch.cc_y0.as_slice(),
            component_x1: scratch.cc_x1.as_slice(),
            component_y1: scratch.cc_y1.as_slice(),
            frame_width: width,
            frame_height: height,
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
    scratch.trace_profile_relabel_us = elapsed_us(relabel_start);
    scratch.trace_current_geom_ready = true;
    scratch.trace_current_extrema_ready = true;
    scratch.mask_cc_bounds_ready = true;
    mask_pixels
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
    scratch.mask_profile_regular_grid_us = 0.0;
    scratch.mask_profile_shifted_grid_us = 0.0;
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
        if direct_full_word_band_local_prep_enabled() && !roi_frontend_needs_tree_count {
            scratch.mask_profile_cell_us = 0.0;
            scratch.mask_profile_grid_us = 0.0;
            scratch.mask_profile_regular_grid_us = 0.0;
            scratch.mask_profile_shifted_grid_us = 0.0;
            scratch.mask_profile_emit_us = 0.0;
            scratch.trace_binary_runs.clear();
            scratch.trace_row_offsets.clear();
            scratch.mask_ready = false;
            scratch.mask_pixels_cached = 0;
            scratch.mask_cc_runs_ready = false;
            scratch.mask_cc_labels_ready = false;
            scratch.mask_cc_run_labels_rooted = false;
            scratch.mask_cc_bounds_ready = false;
            scratch.trace_current_geom_ready = false;
            scratch.trace_current_chains_ready = false;
            scratch.trace_current_extrema_ready = false;
            return 0;
        }
        let rowrun_config = fastedge_mask_prep_row_config();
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
        let total_us = elapsed_us(start);
        scratch.mask_profile_cell_us = report.prepare.cell_stats_us as f64;
        scratch.mask_profile_regular_grid_us = report.prepare.regular_grid_us as f64;
        scratch.mask_profile_shifted_grid_us = report.prepare.shifted_grid_us as f64;
        scratch.mask_profile_grid_us = report
            .prepare
            .regular_grid_us
            .saturating_add(report.prepare.shifted_grid_us)
            as f64;
        if roi_frontend_needs_tree_count {
            let grid_prepare_us = scratch.mask_profile_cell_us + scratch.mask_profile_grid_us;
            scratch.mask_profile_emit_us = (total_us - grid_prepare_us).max(0.0);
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
    scratch.mask_profile_regular_grid_us = 0.0;
    scratch.mask_profile_shifted_grid_us = 0.0;
    scratch.mask_profile_emit_us = 0.0;
    let start = Instant::now();
    let report = eidos_mask::TraceFastCellGridPrepareCountEmitCleaner::new(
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
    let _total_us = elapsed_us(start);
    scratch.mask_profile_cell_us = report.prepare.cell_stats_us as f64;
    scratch.mask_profile_regular_grid_us = report.prepare.regular_grid_us as f64;
    scratch.mask_profile_shifted_grid_us = report.prepare.shifted_grid_us as f64;
    scratch.mask_profile_grid_us = report
        .prepare
        .regular_grid_us
        .saturating_add(report.prepare.shifted_grid_us) as f64;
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
    reset_trace_slab_profile(scratch);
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
    if direct_trace_row_spans_enabled() {
        scratch.trace_roi_scope_used = 1;
        return emit_fastedge_mask_only_rowruns_nomask_from_cached_grids_in_row_spans(
            frame, scratch, threshold, min_range,
        );
    }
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

fn reset_trace_slab_profile(scratch: &mut Scratch) {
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
}

fn direct_trace_row_spans_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_TRACE_ROW_SPANS").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_trace_row_span_min_dark_pixels() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_TRACE_ROW_SPAN_MIN_DARK_PIXELS")
            .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
            .unwrap_or(1)
    })
}

fn direct_trace_row_span_component_filter_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_FILTER").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_trace_row_span_component_min_cells() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_MIN_CELLS")
            .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
            .unwrap_or(2)
    })
}

fn direct_trace_row_span_component_pad_cells() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_TRACE_ROW_SPAN_COMPONENT_PAD_CELLS")
            .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
            .unwrap_or(0)
    })
}

fn direct_active_scope_cells_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS").is_some_and(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

fn direct_active_scope_cells_pad() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_ACTIVE_SCOPE_CELLS_PAD")
            .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
            .unwrap_or(0)
            .min(4)
    })
}

fn build_direct_active_scope_cells(
    frame: &Frame,
    scratch: &mut Scratch,
    threshold: u8,
    min_range: u8,
) -> bool {
    if !direct_active_scope_cells_enabled() || frame.width == 0 || frame.height == 0 {
        return false;
    }
    let shift = MASK_TILE / 2;
    let cells_x = frame.width.div_ceil(shift);
    let cells_y = frame.height.div_ceil(shift);
    if cells_x == 0 || cells_y == 0 {
        return false;
    }
    let _active_report = eidos_mask::TraceFastCellGridActiveCellRunCleaner::new(
        eidos_mask::TraceFastCellGridActiveCellRunCleanConfig {
            mask_tile: MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels: direct_trace_row_span_min_dark_pixels(),
        },
    )
    .expect("valid fastedge active-scope cell configuration")
    .build_into(
        eidos_mask::TraceFastCellGridActiveCellRunCleanArgs {
            luma: frame.gray.as_ref(),
            width: frame.width,
            height: frame.height,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
        },
        &mut scratch.trace_fast_cell_grid_active_cell_run,
        &mut scratch.trace_sparse_rowspan_cell_runs,
    );
    if direct_trace_row_span_component_filter_enabled() {
        filter_sparse_rowspan_cell_runs_by_components(frame.width, frame.height, scratch);
    }
    scratch.trace_sparse_active_cells.clear();
    scratch
        .trace_sparse_active_cells
        .resize(cells_x.saturating_mul(cells_y), 0);
    let pad = direct_active_scope_cells_pad();
    for run in scratch.trace_sparse_rowspan_cell_runs.iter().copied() {
        let y = run.y as usize;
        if y >= cells_y {
            continue;
        }
        let y0 = y.saturating_sub(pad);
        let y1 = y.saturating_add(pad).saturating_add(1).min(cells_y);
        let x0 = (run.start_x as usize).saturating_sub(pad).min(cells_x);
        let x1 = (run.end_x as usize).saturating_add(pad).min(cells_x);
        if x0 >= x1 {
            continue;
        }
        for yy in y0..y1 {
            let row = yy.saturating_mul(cells_x);
            scratch.trace_sparse_active_cells[row + x0..row + x1].fill(1);
        }
    }
    scratch
        .trace_sparse_active_cells
        .iter()
        .any(|value| *value != 0)
}

fn emit_fastedge_mask_only_rowruns_nomask_from_cached_grids_in_row_spans(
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
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_chains_ready = false;
    scratch.trace_current_extrema_ready = false;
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
        scratch.mask_ready = true;
        scratch.mask_pixels_cached = 0;
        scratch.mask_cc_labels_ready = false;
        scratch.mask_cc_run_labels_rooted = false;
        scratch.mask_cc_bounds_ready = false;
        return 0;
    }

    let publish_start = Instant::now();
    let publish_stage_profile =
        env_flag("FASTEDGE_DIRECT_PROFILE") || env_flag("FASTEDGE_DIRECT_ROW_STAGE_PROFILE");
    let active_build_start = publish_stage_profile.then(Instant::now);
    let _active_report = eidos_mask::TraceFastCellGridActiveCellRunCleaner::new(
        eidos_mask::TraceFastCellGridActiveCellRunCleanConfig {
            mask_tile: MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels: direct_trace_row_span_min_dark_pixels(),
        },
    )
    .expect("valid fastedge active-cell row-span configuration")
    .build_into(
        eidos_mask::TraceFastCellGridActiveCellRunCleanArgs {
            luma: frame.gray.as_ref(),
            width,
            height,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
        },
        &mut scratch.trace_fast_cell_grid_active_cell_run,
        &mut scratch.trace_sparse_rowspan_cell_runs,
    );
    if let Some(active_build_start) = active_build_start {
        scratch.trace_profile_publish_select_us = elapsed_us(active_build_start);
    }
    if direct_trace_row_span_component_filter_enabled() {
        filter_sparse_rowspan_cell_runs_by_components(width, height, scratch);
    }
    let exact_component_runs = direct_exact_component_runs_enabled();
    let exact_row_major_runs = direct_exact_row_major_runs_enabled();
    let exact_online_geom_sidecar = direct_exact_online_geom_sidecar_enabled();
    let exact_merge_gap = direct_mask_run_tuning(MASK_TILE, threshold, min_range).run_merge_gap;
    let support_config = exact_run_support_filter_config();
    let support_fused = support_config.is_some() && exact_run_support_fused_enabled();
    let exact_builder = eidos_mask::TraceFastCellGridSelectedCellExactRunCleaner::new(
        eidos_mask::TraceFastCellGridSelectedCellExactRunCleanConfig {
            mask_tile: MASK_TILE,
            threshold,
            min_range,
        },
    )
    .expect("valid fastedge selected-cell exact-run configuration");
    let exact_args = eidos_mask::TraceFastCellGridSelectedCellExactRunCleanArgs {
        luma: frame.gray.as_ref(),
        width,
        height,
        cell_runs: scratch.trace_sparse_rowspan_cell_runs.as_slice(),
        tile_backgrounds: scratch.tile_backgrounds.as_slice(),
        tile_ranges: scratch.tile_ranges.as_slice(),
        tile_mins: scratch.tile_mins.as_slice(),
        shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
        shifted_ranges: scratch.shifted_ranges.as_slice(),
        shifted_mins: scratch.shifted_mins.as_slice(),
    };
    let exact_build_start = publish_stage_profile.then(Instant::now);
    let mut merge_support_us = 0.0;
    let (exact_report, mut mask_pixels) = if exact_component_runs {
        exact_builder.build_row_major_component_runs_into(
            exact_args,
            &mut scratch.trace_fast_cell_grid_selected_cell_exact_run,
            &mut scratch.cc_runs,
            &mut scratch.cc_row_offsets,
        )
    } else {
        let exact_report = if exact_row_major_runs {
            exact_builder.build_row_major_into(
                exact_args,
                &mut scratch.trace_fast_cell_grid_selected_cell_exact_run,
                &mut scratch.trace_sparse_rowspan_exact_runs,
            )
        } else {
            exact_builder.build_into(
                exact_args,
                &mut scratch.trace_fast_cell_grid_selected_cell_exact_run,
                &mut scratch.trace_sparse_rowspan_exact_runs,
            )
        };
        if let Some(exact_build_start) = exact_build_start {
            scratch.trace_profile_publish_row_emit_us = elapsed_us(exact_build_start);
        }
        let merge_support_start = publish_stage_profile.then(Instant::now);
        let mask_pixels = if support_fused {
            let support_config = support_config.expect("checked fused support filter config");
            let support_report = sort_merge_filter_sparse_exact_runs_into_current_components(
                height,
                &mut scratch.trace_sparse_rowspan_exact_runs,
                exact_row_major_runs,
                exact_merge_gap,
                support_config,
                &mut scratch.cc_runs,
                &mut scratch.cc_row_offsets,
                &mut scratch.trace_support_prev_runs,
                &mut scratch.trace_support_curr_runs,
                &mut scratch.trace_support_next_runs,
            );
            scratch.trace_support_filter_dropped_runs = support_report.dropped_runs;
            scratch.trace_support_filter_dropped_pixels = support_report.dropped_pixels;
            support_report.mask_pixels
        } else {
            sort_merge_sparse_exact_runs_into_current_components(
                width,
                height,
                &mut scratch.trace_sparse_rowspan_exact_runs,
                exact_row_major_runs,
                exact_merge_gap,
                &mut scratch.cc_runs,
                &mut scratch.cc_row_offsets,
            )
        };
        if let Some(merge_support_start) = merge_support_start {
            merge_support_us += elapsed_us(merge_support_start);
        }
        (exact_report, mask_pixels)
    };
    if exact_component_runs && let Some(exact_build_start) = exact_build_start {
        scratch.trace_profile_publish_row_emit_us = elapsed_us(exact_build_start);
    }
    if (!support_fused || exact_component_runs)
        && let Some(support_config) = support_config
    {
        let support_start = publish_stage_profile.then(Instant::now);
        let support_report = filter_component_runs_by_exact_vertical_support(
            support_config,
            height,
            &mut scratch.cc_runs,
            &mut scratch.cc_row_offsets,
            &mut scratch.trace_row_offsets,
            &mut scratch.split_active,
        );
        if support_report.dropped_runs > 0 {
            mask_pixels = support_report.mask_pixels;
            scratch.trace_support_filter_dropped_runs = support_report.dropped_runs;
            scratch.trace_support_filter_dropped_pixels = support_report.dropped_pixels;
        }
        if let Some(support_start) = support_start {
            merge_support_us += elapsed_us(support_start);
        }
    }
    if publish_stage_profile {
        scratch.trace_profile_publish_row_label_us = merge_support_us;
    }
    scratch.trace_profile_publish_us = elapsed_us(publish_start);
    scratch.trace_pre_filter_run_count = exact_report.runs;
    scratch.trace_post_filter_run_count = scratch.cc_runs.len();

    let relabel_start = Instant::now();
    if exact_online_geom_sidecar {
        reset_fastedge_online_geom_sidecar(scratch);
        scratch.cc_parent.clear();
        scratch.cc_x0.clear();
        scratch.cc_y0.clear();
        scratch.cc_x1.clear();
        scratch.cc_y1.clear();
        scratch.cc_pixels.clear();
        let labeler = eidos_mask::ComponentRunEntryInPlaceRowLabeler::new(
            eidos_mask::ComponentRunEntryInPlaceRowLabelConfig {
                mode: eidos_mask::ComponentRunBufferedRowLabelMode::Reuse,
                online: eidos_mask::ComponentRunOnlineLabelConfig {
                    merge_gap: 0,
                    reuse_identical_previous_row: true,
                    resolve_first_previous_label: true,
                },
            },
        );
        let mut sidecar_scratch =
            eidos_contour::ComponentRunRootGeometrySidecarCleanScratch::default();
        let sidecar_cleaner = eidos_contour::ComponentRunRootGeometrySidecarCleaner::default();
        let mut sidecar = OnlineGeomSidecarSink {
            frame_width: width,
            frame_height: height,
            no_span: usize::MAX,
            cleaner: &sidecar_cleaner,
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
        for y in 0..height {
            let row_start = scratch
                .cc_row_offsets
                .get(y)
                .copied()
                .unwrap_or(scratch.cc_runs.len())
                .min(scratch.cc_runs.len());
            let row_end = scratch
                .cc_row_offsets
                .get(y.saturating_add(1))
                .copied()
                .unwrap_or(row_start)
                .min(scratch.cc_runs.len());
            if row_start == row_end {
                continue;
            }
            let report = labeler
                .apply_with_events(
                    eidos_mask::ComponentRunEntryInPlaceRowLabelArgs {
                        runs: scratch.cc_runs.as_mut_slice(),
                        row_offsets: scratch.cc_row_offsets.as_slice(),
                        y,
                        y_start: 0,
                        parent: &mut scratch.cc_parent,
                        x0: Some(&mut scratch.cc_x0),
                        y0: Some(&mut scratch.cc_y0),
                        x1: Some(&mut scratch.cc_x1),
                        y1: Some(&mut scratch.cc_y1),
                        pixels: Some(&mut scratch.cc_pixels),
                    },
                    &mut scratch.trace_current_component_run_in_place_row_label,
                    &mut sidecar,
                )
                .expect("exact sparse runs should in-place label with sidecar events");
            if report.same_candidate_row {
                scratch.trace_same_candidate_rows =
                    scratch.trace_same_candidate_rows.saturating_add(1);
            }
            if report.same_hit_row {
                scratch.trace_same_hit_rows = scratch.trace_same_hit_rows.saturating_add(1);
                scratch.trace_same_hit_runs = scratch
                    .trace_same_hit_runs
                    .saturating_add(report.same_hit_run_count);
            }
        }
        scratch.mask_cc_labels_ready = true;
        scratch.mask_cc_run_labels_rooted = true;
        scratch.mask_cc_bounds_ready = true;
    } else {
        eidos_mask::TraceCurrentComponentRunFullLabelCleaner::new(
            eidos_mask::TraceCurrentComponentRunFullLabelCleanConfig { merge_gap: 0 },
        )
        .apply::<ComponentRunRecord, ComponentRowRunRecord>(
            eidos_mask::TraceCurrentComponentRunFullLabelCleanArgs {
                runs: &mut scratch.cc_runs,
                row_offsets: &mut scratch.cc_row_offsets,
                width,
                height,
                parent: &mut scratch.cc_parent,
                x0: Some(&mut scratch.cc_x0),
                y0: Some(&mut scratch.cc_y0),
                x1: Some(&mut scratch.cc_x1),
                y1: Some(&mut scratch.cc_y1),
                pixels: Some(&mut scratch.cc_pixels),
                previous_runs: &mut scratch.cc_prev_runs,
                current_runs: &mut scratch.cc_curr_runs,
                labels_ready: &mut scratch.mask_cc_labels_ready,
                labels_rooted: &mut scratch.mask_cc_run_labels_rooted,
                bounds_ready: &mut scratch.mask_cc_bounds_ready,
            },
            &mut scratch.trace_current_component_run_full_label,
        )
        .expect("sparse row-span exact runs should label as current component runs");
    }
    scratch.trace_profile_relabel_us = elapsed_us(relabel_start);
    scratch.mask_ready = true;
    scratch.mask_pixels_cached = mask_pixels;
    scratch.mask_cc_runs_ready = true;

    let prebuild_start = Instant::now();
    if exact_online_geom_sidecar {
        finish_fastedge_exact_online_geom_sidecar(scratch, mask_pixels);
    } else if rowrun_config.prebuild_geom || rowrun_config.relabel_geom {
        prebuild_current_labeled_run_geometry(width, height, scratch);
    } else if rowrun_config.prebuild_chains || rowrun_config.relabel_chains {
        prebuild_current_labeled_run_chains(width, height, scratch);
    }
    scratch.trace_profile_prebuild_us = elapsed_us(prebuild_start);
    mask_pixels
}

fn filter_sparse_rowspan_cell_runs_by_components(
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) {
    let shift = MASK_TILE / 2;
    let cells_x = width.div_ceil(shift);
    let cells_y = height.div_ceil(shift);
    let cell_area = shift.saturating_mul(shift);
    eidos_mask::FastCellGridActiveCellComponentCleaner::new(
        eidos_mask::FastCellGridActiveCellComponentCleanConfig {
            merge_gap: 1,
            touching_merges: true,
        },
    )
    .build_into(
        eidos_mask::FastCellGridActiveCellComponentCleanArgs {
            cell_runs: scratch.trace_sparse_rowspan_cell_runs.as_slice(),
            cells_x,
            cells_y,
            cell_area,
            parent: &mut scratch.trace_sparse_rowspan_component_parent,
            previous_runs: &mut scratch.trace_sparse_rowspan_component_prev_runs,
            current_runs: &mut scratch.trace_sparse_rowspan_component_curr_runs,
            component_runs: &mut scratch.trace_sparse_rowspan_component_runs,
            x0: &mut scratch.trace_sparse_rowspan_component_x0,
            y0: &mut scratch.trace_sparse_rowspan_component_y0,
            x1: &mut scratch.trace_sparse_rowspan_component_x1,
            y1: &mut scratch.trace_sparse_rowspan_component_y1,
            pixels: &mut scratch.trace_sparse_rowspan_component_pixels,
            touched_roots: &mut scratch.trace_sparse_rowspan_component_touched_roots,
        },
        &mut scratch.trace_fast_cell_grid_active_cell_component,
    )
    .expect("fast cell active component filtering should accept active cell runs");

    let min_cells = direct_trace_row_span_component_min_cells();
    let pad_cells = direct_trace_row_span_component_pad_cells();
    scratch.trace_sparse_rowspan_cell_runs.clear();
    for run in scratch.trace_sparse_rowspan_component_runs.iter().copied() {
        let root = run.label as usize;
        let root_cells = scratch
            .trace_sparse_rowspan_component_pixels
            .get(root)
            .copied()
            .unwrap_or(0)
            / cell_area.max(1);
        if root_cells < min_cells {
            continue;
        }
        let y = run.y as usize;
        let x0 = (run.x0 as usize).saturating_sub(pad_cells);
        let x1 = (run.x1 as usize).saturating_add(pad_cells).min(cells_x);
        if x0 < x1 && y < cells_y {
            scratch.trace_sparse_rowspan_cell_runs.push(BinaryRun {
                y: y as u32,
                start_x: x0 as u32,
                end_x: x1 as u32,
            });
        }
    }
}

#[allow(clippy::ptr_arg)]
fn sort_merge_sparse_exact_runs_into_current_components(
    _width: usize,
    height: usize,
    exact_runs: &mut Vec<BinaryRun>,
    already_sorted: bool,
    merge_gap: usize,
    dst_runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut Vec<usize>,
) -> usize {
    if !already_sorted {
        exact_runs.sort_unstable_by_key(|run| (run.y, run.start_x, run.end_x));
    }
    dst_runs.clear();
    row_offsets.clear();
    row_offsets.resize(height.saturating_add(1), 0);
    let mut run_index = 0usize;
    let mut mask_pixels = 0usize;
    for y in 0..height {
        row_offsets[y] = dst_runs.len();
        let y_u32 = y as u32;
        let mut pending: Option<(usize, usize)> = None;
        while run_index < exact_runs.len() && exact_runs[run_index].y < y_u32 {
            run_index += 1;
        }
        while run_index < exact_runs.len() && exact_runs[run_index].y == y_u32 {
            let run = exact_runs[run_index];
            let x0 = run.start_x as usize;
            let x1 = run.end_x as usize;
            if x0 < x1 {
                match pending {
                    Some((start, end)) if x0 <= end.saturating_add(merge_gap) => {
                        pending = Some((start, end.max(x1)));
                    }
                    Some((start, end)) => {
                        mask_pixels = mask_pixels.saturating_add(end.saturating_sub(start));
                        dst_runs.push(ComponentRunRecord {
                            y: y as u16,
                            x0: start as u16,
                            x1: end as u16,
                            label: 0,
                        });
                        pending = Some((x0, x1));
                    }
                    None => pending = Some((x0, x1)),
                }
            }
            run_index += 1;
        }
        if let Some((start, end)) = pending {
            mask_pixels = mask_pixels.saturating_add(end.saturating_sub(start));
            dst_runs.push(ComponentRunRecord {
                y: y as u16,
                x0: start as u16,
                x1: end as u16,
                label: 0,
            });
        }
        row_offsets[y + 1] = dst_runs.len();
    }
    mask_pixels
}

#[allow(clippy::too_many_arguments)]
fn sort_merge_filter_sparse_exact_runs_into_current_components(
    height: usize,
    exact_runs: &mut Vec<BinaryRun>,
    already_sorted: bool,
    merge_gap: usize,
    support_config: ExactRunSupportFilterConfig,
    dst_runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut Vec<usize>,
    prev_runs: &mut Vec<ComponentRunRecord>,
    curr_runs: &mut Vec<ComponentRunRecord>,
    next_runs: &mut Vec<ComponentRunRecord>,
) -> ExactRunSupportFilterReport {
    if !already_sorted {
        exact_runs.sort_unstable_by_key(|run| (run.y, run.start_x, run.end_x));
    }
    dst_runs.clear();
    row_offsets.clear();
    row_offsets.resize(height.saturating_add(1), 0);
    prev_runs.clear();
    curr_runs.clear();
    next_runs.clear();

    let mut run_index = 0usize;
    collect_merged_sparse_exact_row(
        exact_runs.as_slice(),
        &mut run_index,
        0,
        merge_gap,
        curr_runs,
    );
    collect_merged_sparse_exact_row(
        exact_runs.as_slice(),
        &mut run_index,
        1,
        merge_gap,
        next_runs,
    );

    let mut mask_pixels = 0usize;
    let mut merged_runs = curr_runs.len().saturating_add(next_runs.len());
    let mut dropped_runs = 0usize;
    let mut dropped_pixels = 0usize;

    for y in 0..height {
        row_offsets[y] = dst_runs.len();
        publish_vertical_supported_exact_row(
            support_config,
            y,
            prev_runs.as_slice(),
            curr_runs.as_slice(),
            next_runs.as_slice(),
            dst_runs,
            &mut mask_pixels,
            &mut dropped_runs,
            &mut dropped_pixels,
        );
        row_offsets[y + 1] = dst_runs.len();

        std::mem::swap(prev_runs, curr_runs);
        std::mem::swap(curr_runs, next_runs);
        next_runs.clear();
        let next_y = y.saturating_add(2);
        if next_y < height {
            collect_merged_sparse_exact_row(
                exact_runs.as_slice(),
                &mut run_index,
                next_y,
                merge_gap,
                next_runs,
            );
            merged_runs = merged_runs.saturating_add(next_runs.len());
        }
    }

    ExactRunSupportFilterReport {
        mask_pixels,
        dropped_runs: dropped_runs.min(merged_runs),
        dropped_pixels,
    }
}

fn collect_merged_sparse_exact_row(
    exact_runs: &[BinaryRun],
    run_index: &mut usize,
    y: usize,
    merge_gap: usize,
    row_runs: &mut Vec<ComponentRunRecord>,
) {
    row_runs.clear();
    let y_u32 = y as u32;
    while *run_index < exact_runs.len() && exact_runs[*run_index].y < y_u32 {
        *run_index += 1;
    }
    let mut pending: Option<(usize, usize)> = None;
    while *run_index < exact_runs.len() && exact_runs[*run_index].y == y_u32 {
        let run = exact_runs[*run_index];
        let x0 = run.start_x as usize;
        let x1 = run.end_x as usize;
        if x0 < x1 {
            match pending {
                Some((start, end)) if x0 <= end.saturating_add(merge_gap) => {
                    pending = Some((start, end.max(x1)));
                }
                Some((start, end)) => {
                    row_runs.push(ComponentRunRecord {
                        y: y as u16,
                        x0: start as u16,
                        x1: end as u16,
                        label: 0,
                    });
                    pending = Some((x0, x1));
                }
                None => pending = Some((x0, x1)),
            }
        }
        *run_index += 1;
    }
    if let Some((start, end)) = pending {
        row_runs.push(ComponentRunRecord {
            y: y as u16,
            x0: start as u16,
            x1: end as u16,
            label: 0,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn publish_vertical_supported_exact_row(
    config: ExactRunSupportFilterConfig,
    y: usize,
    prev_row: &[ComponentRunRecord],
    curr_row: &[ComponentRunRecord],
    next_row: &[ComponentRunRecord],
    dst_runs: &mut Vec<ComponentRunRecord>,
    mask_pixels: &mut usize,
    dropped_runs: &mut usize,
    dropped_pixels: &mut usize,
) {
    let mut prev_cursor = 0usize;
    let mut next_cursor = 0usize;
    for run in curr_row.iter().copied() {
        let len = (run.x1 as usize).saturating_sub(run.x0 as usize);
        let keep = len >= config.keep_len
            || (len >= config.min_len && {
                let prev_hit =
                    has_exact_vertical_support_from(prev_row, &mut prev_cursor, run, config.gap);
                let next_hit =
                    has_exact_vertical_support_from(next_row, &mut next_cursor, run, config.gap);
                if config.require_both_sides {
                    prev_hit && next_hit
                } else {
                    prev_hit || next_hit
                }
            });
        if keep {
            *mask_pixels = mask_pixels.saturating_add(len);
            dst_runs.push(ComponentRunRecord {
                y: y as u16,
                x0: run.x0,
                x1: run.x1,
                label: 0,
            });
        } else {
            *dropped_runs = dropped_runs.saturating_add(1);
            *dropped_pixels = dropped_pixels.saturating_add(len);
        }
    }
}

fn filter_component_runs_by_exact_vertical_support(
    config: ExactRunSupportFilterConfig,
    height: usize,
    runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut Vec<usize>,
    temp_row_offsets: &mut Vec<usize>,
    keep_flags: &mut Vec<u8>,
) -> ExactRunSupportFilterReport {
    if height == 0 || runs.is_empty() {
        return ExactRunSupportFilterReport::default();
    }
    temp_row_offsets.clear();
    temp_row_offsets.extend_from_slice(row_offsets.as_slice());
    keep_flags.clear();
    keep_flags.resize(runs.len(), 0);

    let source_offsets = temp_row_offsets.as_slice();
    let mut dropped_pixels = 0usize;
    for row_index in 0..height {
        let row_start = source_offsets
            .get(row_index)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        let row_end = source_offsets
            .get(row_index + 1)
            .copied()
            .unwrap_or(row_start)
            .min(runs.len());
        if row_start >= row_end {
            continue;
        }

        let (prev_start, prev_end) = if row_index == 0 {
            (0, 0)
        } else {
            let start = source_offsets
                .get(row_index - 1)
                .copied()
                .unwrap_or(runs.len())
                .min(runs.len());
            let end = source_offsets
                .get(row_index)
                .copied()
                .unwrap_or(start)
                .min(runs.len());
            (start, end)
        };
        let (next_start, next_end) = if row_index + 1 >= height {
            (0, 0)
        } else {
            let start = source_offsets
                .get(row_index + 1)
                .copied()
                .unwrap_or(runs.len())
                .min(runs.len());
            let end = source_offsets
                .get(row_index + 2)
                .copied()
                .unwrap_or(start)
                .min(runs.len());
            (start, end)
        };
        let prev_row = &runs[prev_start..prev_end];
        let next_row = &runs[next_start..next_end];
        let mut prev_cursor = 0usize;
        let mut next_cursor = 0usize;

        for run_index in row_start..row_end {
            let run = runs[run_index];
            let len = (run.x1 as usize).saturating_sub(run.x0 as usize);
            let keep = len >= config.keep_len
                || (len >= config.min_len && {
                    let prev_hit = has_exact_vertical_support_from(
                        prev_row,
                        &mut prev_cursor,
                        run,
                        config.gap,
                    );
                    let next_hit = has_exact_vertical_support_from(
                        next_row,
                        &mut next_cursor,
                        run,
                        config.gap,
                    );
                    if config.require_both_sides {
                        prev_hit && next_hit
                    } else {
                        prev_hit || next_hit
                    }
                });
            if keep {
                keep_flags[run_index] = 1;
            } else {
                dropped_pixels = dropped_pixels.saturating_add(len);
            }
        }
    }

    let original_run_count = runs.len();
    let mut write = 0usize;
    let mut mask_pixels = 0usize;
    row_offsets.clear();
    row_offsets.resize(height.saturating_add(1), 0);
    for row_index in 0..height {
        row_offsets[row_index] = write;
        let row_start = source_offsets
            .get(row_index)
            .copied()
            .unwrap_or(original_run_count)
            .min(original_run_count);
        let row_end = source_offsets
            .get(row_index + 1)
            .copied()
            .unwrap_or(row_start)
            .min(original_run_count);
        for read in row_start..row_end {
            if keep_flags.get(read).copied().unwrap_or(0) == 0 {
                continue;
            }
            let mut run = runs[read];
            run.label = 0;
            mask_pixels =
                mask_pixels.saturating_add((run.x1 as usize).saturating_sub(run.x0 as usize));
            runs[write] = run;
            write += 1;
        }
    }
    runs.truncate(write);
    row_offsets[height] = runs.len();
    let dropped_runs = original_run_count.saturating_sub(runs.len());
    temp_row_offsets.clear();
    keep_flags.clear();
    ExactRunSupportFilterReport {
        mask_pixels,
        dropped_runs,
        dropped_pixels,
    }
}

fn has_exact_vertical_support_from(
    row: &[ComponentRunRecord],
    cursor: &mut usize,
    run: ComponentRunRecord,
    gap: usize,
) -> bool {
    let x0 = run.x0 as usize;
    let x1 = run.x1 as usize;
    while *cursor < row.len() && (row[*cursor].x1 as usize).saturating_add(gap) < x0 {
        *cursor += 1;
    }
    let mut index = *cursor;
    while index < row.len() {
        let other = row[index];
        if (other.x0 as usize) > x1.saturating_add(gap) {
            break;
        }
        if (other.x1 as usize).saturating_add(gap) >= x0
            && (other.x0 as usize) <= x1.saturating_add(gap)
        {
            return true;
        }
        index += 1;
    }
    false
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

    if materialized_mask_cc_enabled() {
        let mask_report = eidos_mask::TraceCachedGridMaskCountRunEmitCleaner::new(
            eidos_mask::TraceCachedGridMaskCountRunEmitCleanConfig {
                mask_only: true,
                single_grid: false,
                fused_mask_runs: false,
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
                active_cells: None,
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
        .expect("valid fastedge cached-grid threshold mask emit inputs");

        let publish_start = Instant::now();
        emit_materialized_mask_online_cc_runs(frame.width, frame.height, scratch)
            .expect("valid fastedge materialized byte mask online component inputs");
        scratch.trace_profile_publish_us = elapsed_us(publish_start);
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
        scratch.trace_profile_join_us = 0.0;
        scratch.trace_profile_workspace_prepare_us = 0.0;
        scratch.trace_profile_relabel_us = 0.0;
        scratch.trace_profile_root_chain_us = 0.0;
        scratch.trace_profile_post_compact_us = 0.0;
        scratch.trace_profile_ready_finalize_us = 0.0;
        scratch.mask_ready = true;
        scratch.mask_pixels_cached = mask_report.mask_pixels;
        scratch.mask_cc_runs_ready = true;
        scratch.mask_cc_labels_ready = true;
        scratch.mask_cc_run_labels_rooted = false;
        scratch.mask_cc_bounds_ready = true;
        scratch.trace_current_geom_ready = false;
        scratch.trace_current_chains_ready = false;
        scratch.trace_current_extrema_ready = false;
        let trace_config = trace_current_labeled_config();
        if trace_config.use_prebuilt_current_geom
            || trace_config.use_prebuilt_current_extrema
            || trace_config.prepared_hull_fast
        {
            let prebuild_start = Instant::now();
            prebuild_current_labeled_run_geometry(frame.width, frame.height, scratch);
            scratch.trace_profile_prebuild_us = elapsed_us(prebuild_start);
        } else {
            scratch.trace_profile_prebuild_us = 0.0;
        }
        return mask_report.mask_pixels;
    }

    let active_scope_ready = build_direct_active_scope_cells(frame, scratch, threshold, min_range);
    let report = eidos_mask::TraceCachedGridRunPublishCleaner::new(
        eidos_mask::TraceCachedGridRunPublishCleanConfig {
            tile_size: MASK_TILE,
            threshold,
            min_range,
            merge_gap: direct_mask_run_tuning(MASK_TILE, threshold, min_range).run_merge_gap,
            clear_cache_before_publish: true,
        },
    )
    .publish(
        eidos_mask::TraceCachedGridRunPublishCleanArgs {
            gray: &frame.gray,
            active_cells: active_scope_ready
                .then_some(scratch.trace_sparse_active_cells.as_slice()),
            width: frame.width,
            height: frame.height,
            tile_backgrounds: scratch.tile_backgrounds.as_slice(),
            tile_ranges: scratch.tile_ranges.as_slice(),
            tile_mins: scratch.tile_mins.as_slice(),
            shifted_backgrounds: scratch.shifted_backgrounds.as_slice(),
            shifted_ranges: scratch.shifted_ranges.as_slice(),
            shifted_mins: scratch.shifted_mins.as_slice(),
            cell_mins: Some(scratch.cell_mins.as_slice()),
            cell_maxs: Some(scratch.cell_maxs.as_slice()),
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
    scratch.mask_profile_regular_grid_us = 0.0;
    scratch.mask_profile_shifted_grid_us = 0.0;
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
                active_cells: None,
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
