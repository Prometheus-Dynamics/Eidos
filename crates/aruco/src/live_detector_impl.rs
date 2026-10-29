use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::runtime_env::{
    RoiFrontendMode, direct_emit_frontend_rois, direct_emit_replay_iters,
    fast_false_positive_gate_runtime_config, live_extra_sample_mode, live_fastedge_runtime_config,
    live_hull_dp_sampling_config, live_primary_sample_mode, live_quad_finder_config,
    live_trace_component_roi_config, outer_border_gate_interior_margin,
    same_id_evidence_alternate_config, same_id_geometry_alternate_config,
    trace_current_labeled_config,
};
use crate::{
    ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGridSamplerConfig, CandidateQuadFinder,
    DecodeQuadsArgs, LatticeExtrapolatedQuadConfig, QuadDetectionDecoder,
    QuadDetectionDecoderConfig, append_lattice_extrapolated_detection_quads,
    build_dictionary_key_bits16, build_dictionary_min_hamming16,
    collapsed_quad_repair::quad_border_score,
    compact_run_materialize::{
        materialize_cc_runs_compact_runs, trace_roi_quads_compact_parallel_two,
    },
    current_boundary_extrema::append_current_labeled_component_boundary_extrema_quads,
    current_fused_hull_dp::trace_current_labeled_fused_runs_component_hull_dp_quads,
    dedup_detections_after_decode_cached_with_scratch,
    detection_runtime::{
        decode_quads_into_union, decode_quads_primary_into_union,
        dedup_cross_id_overlaps_by_grid_evidence, dedup_roi_quads_before_decode,
        filter_corrected_detections_touching_frame, filter_detections_by_fast_false_positive_gate,
        filter_detections_by_outer_border_gate, filter_trace_rois_by_skip,
        mark_trace_rois_for_detection_quads, replace_detections_with_same_id_evidence_alternates,
        replace_detections_with_same_id_geometry_alternates,
    },
    dictionary,
    final_geometry_refine::{
        cleanup_final_detection_geometry_after_corner_refine_with_config_and_scratch,
        dedup_detections_after_decode, postprocess_detection_corners_if_enabled,
        trace_corner_boundary_alignment, trace_corner_postprocess_result,
    },
    grid_corner_refine::{
        points_to_quad, refine_quad_corners_local_from_gray_with_config,
        refine_quad_side_offsets_from_gray, refine_quad_side_offsets_from_gray_with_config,
    },
    predecode_quad_grid_pregate_passes,
    predecode_variants::{
        VariantPregate, build_predecode_quad_variants_with_frame_pregate,
        build_predecode_quad_variants_with_scratch, filter_predecode_quads_by_grid_pregate,
        push_unique_quad_variant, quad_from_side_offsets,
    },
    trace_roi_rank_decode::{
        prepare_predecode_variant_source_quads, prepare_supplemental_variant_source_quads,
    },
};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution};
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{
    PointI, lerp_point_i_ratio, min_area_rect_for_points_f32, point_i_add_sub,
    point_i_distance_x100, point_quad_i_center_x4, point_quad_i_from_bounds,
    point_quad_i_key_packed, point_quad_i_near_center_x4, point_quad_i_passes_basic_filters,
    point_quad_i_within_frame_slop, scale_point_quad_i_about_center, translate_point_quad_i,
};
use eidos_mask::{
    CompactRunImage, ComponentGateMode, ConnectedComponents, ConnectedComponentsAlgorithm,
    TraceMaskMode,
};

use super::labeled_rowrun_bands::prebuild_current_labeled_run_geometry;
use super::mask_cached_grids::{
    emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped,
    run_initial_mask_counts_for_pipeline,
};
use super::roi_frontend_env::run_roi_frontend_from_counts;
use super::roi_frontend_env::{Frame, RoiBox, Scratch};
use crate::filter_variant_quads_not_near_detections_with_scratch;
use crate::live_fastedge_runtime::{
    LiveDecodeDebugQuads, LiveDecodePassStats, LiveFastedgeComponents, LiveFastedgeDetector,
    LiveFastedgeExternalCcRuns, LiveFastedgeOutput, LiveFastedgeRuntimeConfig, LiveFastedgeTiming,
    PredecodeVariantSource, append_component_boundary_extrema_quad_source_if_enabled,
    append_component_hull_dp_quad_source_if_enabled, aruco_detections_with_capacity,
    aruco_quads_with_capacity, borrowed_live_luma_frame, copy_live_luma_to_frame,
    frame_roi_from_box, live_debug_decode_quads_override_enabled, materialize_live_cc_runs_mask,
    new_parallel_roi_trace_workers, prepare_live_parallel_trace_rois,
    should_append_component_boundary_extrema_quad_source,
    should_append_component_hull_dp_quad_source,
};

const TRACE_MASK_MODE: TraceMaskMode =
    TraceMaskMode::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact;
const COMPONENT_GATE_MODE: ComponentGateMode = ComponentGateMode::NoiseMid;
const HULL_DP_MIN_BBOX_AREA: usize = 520;
const V1_TRACE_COMPONENT_ROI_MIN_PIXELS: usize = 448;
const V1_PRIMARY_MAX_VARIANTS: usize = 16;
const V1_PRIMARY_VARIANTS_MIN_CC_LABELS: usize = 600;
const V1_PRIMARY_VARIANTS_MAX_MASK_PIXELS: usize = 80_000;
const PREDECODE_SCALES_X100: &[i32] = &[96, 104];
const PREDECODE_SINGLE_SIDE_OFFSETS: &[i32] = &[64, 80];
const PREDECODE_BBOX_SQUARE_SCALES_X100: &[i32] = &[100];
const PREDECODE_SPLIT_SEGMENTS: &[i32] = &[2, 3, 4];
const ACTIVE_CELL_LOCAL_SCALES_X100: &[i32] = &[100, 96, 104, 92, 108, 88, 112];
const ACTIVE_CELL_LOCAL_OFFSETS: &[(i32, i32)] = &[
    (0, 0),
    (0, -4),
    (-4, 0),
    (4, 0),
    (0, 4),
    (0, -8),
    (-8, 0),
    (8, 0),
    (0, 8),
    (-6, -6),
    (6, -6),
    (-6, 6),
    (6, 6),
];

#[cfg(feature = "rayon")]
struct PackedFrontendPrewake {
    gate: std::sync::Arc<std::sync::atomic::AtomicU64>,
    token: u64,
}

#[cfg(feature = "rayon")]
impl PackedFrontendPrewake {
    fn start(gate: &std::sync::Arc<std::sync::atomic::AtomicU64>) -> Self {
        let token = gate
            .fetch_add(2, std::sync::atomic::Ordering::AcqRel)
            .wrapping_add(2);
        let worker_gate = std::sync::Arc::clone(gate);
        rayon::spawn(move || {
            while worker_gate.load(std::sync::atomic::Ordering::Acquire) == token {
                std::hint::spin_loop();
            }
        });
        Self {
            gate: std::sync::Arc::clone(gate),
            token,
        }
    }

    fn release(&mut self) {
        if self.token == 0 {
            return;
        }
        let _ = self.gate.compare_exchange(
            self.token,
            self.token.wrapping_add(1),
            std::sync::atomic::Ordering::Release,
            std::sync::atomic::Ordering::Relaxed,
        );
        self.token = 0;
    }
}

#[cfg(feature = "rayon")]
impl Drop for PackedFrontendPrewake {
    fn drop(&mut self) {
        self.release();
    }
}

const FAILED_QUAD_LOCAL_SELECTED_TRANSFORMS: &[(i32, i32, i32)] = &[(100, 0, -6)];
const FAILED_QUAD_FINE_SCALES_X100: &[i32] = &[100, 102, 98];
const FAILED_QUAD_FINE_OFFSETS: &[(i32, i32)] = &[
    (0, -1),
    (-1, 0),
    (1, 0),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];
const FAILED_QUAD_EXTRA_PERSPECTIVE_PROBES: &[(i32, i32, i32)] = &[(100, 2, -4), (100, -6, 2)];

#[derive(Clone, Copy, Debug, Default)]
struct FailedQuadSplitVariantReport {
    generated: usize,
    pregate_attempts: usize,
    pregate_rejected: usize,
    accepted: usize,
    kind_attempts: [usize; FAILED_QUAD_SPLIT_KIND_COUNT],
    kind_accepts: [usize; FAILED_QUAD_SPLIT_KIND_COUNT],
}

const FAILED_QUAD_SPLIT_KIND_COUNT: usize = 6;
const FAILED_QUAD_SPLIT_KIND_PARALLELOGRAM: usize = 0;
const FAILED_QUAD_SPLIT_KIND_SIDE: usize = 1;
const FAILED_QUAD_SPLIT_KIND_BASE: usize = 2;
const FAILED_QUAD_SPLIT_KIND_BASE_TRANSLATE: usize = 3;
const FAILED_QUAD_SPLIT_KIND_SCALED: usize = 4;
const FAILED_QUAD_SPLIT_KIND_SCALED_TRANSLATE: usize = 5;

// 2026-07-01 baseline decode path:
// base decode + selected sequential pregated failed-local only.
// Keep lattice/supplemental/fine/failed-extra paths out of the default flow.
fn failed_quad_local_search_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_SEARCH", true)
}

fn failed_quad_local_search_max_variants() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MAX_VARIANTS", 256)
}

fn failed_quad_local_selected_profile_transforms() -> &'static [(i32, i32, i32)] {
    static OVERRIDE: std::sync::OnceLock<Option<Vec<(i32, i32, i32)>>> = std::sync::OnceLock::new();
    OVERRIDE
        .get_or_init(parse_failed_quad_local_transform_override)
        .as_deref()
        .unwrap_or(FAILED_QUAD_LOCAL_SELECTED_TRANSFORMS)
}

fn parse_failed_quad_local_transform_override() -> Option<Vec<(i32, i32, i32)>> {
    let raw = std::env::var("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_TRANSFORMS").ok()?;
    let mut transforms = Vec::new();
    for entry in raw.split([';', '|']) {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let mut parts = entry.split([',', ':']).map(str::trim);
        let scale_x100 = parts.next()?.parse::<i32>().ok()?;
        let dx = parts.next()?.parse::<i32>().ok()?;
        let dy = parts.next()?.parse::<i32>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        transforms.push((scale_x100, dx, dy));
    }
    (!transforms.is_empty()).then_some(transforms)
}

fn failed_quad_local_search_grid_total() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_GRID_TOTAL", 30)
}

fn failed_quad_local_search_grid_border() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_GRID_BORDER", 16)
}

fn failed_quad_local_min_support() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_MIN_SUPPORT", 1)
}

fn failed_quad_local_outer_delta() -> i16 {
    env_i16_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_OUTER_DELTA", 0)
}

fn failed_quad_edge_refine_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE", true)
}

fn failed_quad_edge_refine_after_transforms_enabled() -> bool {
    env_flag_default_local(
        "FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_AFTER_TRANSFORMS",
        true,
    )
}

fn failed_quad_edge_refine_max_source_quads() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_MAX_SOURCE_QUADS", 4)
}

fn failed_quad_edge_refine_max_bbox_area() -> i32 {
    env_i32_local("FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_MAX_BBOX_AREA", 6000).max(0)
}

fn failed_quad_edge_refine_local_search_px() -> i32 {
    env_i32_local("FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_LOCAL_SEARCH_PX", 2).clamp(1, 12)
}

fn failed_quad_edge_refine_local_min_gain() -> f32 {
    env_f32_local("FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_LOCAL_MIN_GAIN", 3.0)
}

fn failed_quad_transform_edge_refine_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_TRANSFORM_EDGE_REFINE", false)
}

fn failed_quad_transform_edge_refine_max_source_quads() -> usize {
    env_usize_local(
        "FASTEDGE_LIVE_FAILED_QUAD_TRANSFORM_EDGE_REFINE_MAX_SOURCE_QUADS",
        8,
    )
}

#[derive(Clone, Copy)]
enum FailedQuadEdgeRefineMode {
    Side,
    Local,
    Both,
}

fn failed_quad_edge_refine_mode() -> FailedQuadEdgeRefineMode {
    let value = std::env::var_os("FASTEDGE_LIVE_FAILED_QUAD_EDGE_REFINE_MODE")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()));
    match value.as_deref() {
        Some("local") | Some("corner") | Some("corners") => FailedQuadEdgeRefineMode::Local,
        Some("both") | Some("side-local") | Some("side_local") => FailedQuadEdgeRefineMode::Both,
        Some("side") | Some("offset") | Some("side-offset") | Some("side_offset") => {
            FailedQuadEdgeRefineMode::Side
        }
        _ => FailedQuadEdgeRefineMode::Local,
    }
}

fn failed_quad_local_transforms_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_TRANSFORMS_ENABLED", true)
}

fn failed_quad_local_split_variants_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_VARIANTS", true)
}

fn failed_quad_local_split_after_transforms_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_AFTER_TRANSFORMS", false)
}

fn failed_quad_local_split_max_output_per_source() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_OUTPUT_PER_SOURCE", 24)
}

fn failed_quad_local_split_max_attempts_per_source() -> usize {
    env_usize_local(
        "FASTEDGE_LIVE_FAILED_QUAD_SPLIT_MAX_ATTEMPTS_PER_SOURCE",
        128,
    )
}

fn failed_quad_local_split_parallelogram_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_PARALLELOGRAM", true)
}

fn failed_quad_local_split_side_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SIDE", true)
}

fn failed_quad_local_split_base_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_BASE", true)
}

fn failed_quad_local_split_base_translate_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_BASE_TRANSLATE", true)
}

fn failed_quad_local_split_scaled_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED", true)
}

fn failed_quad_local_split_scaled_translate_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_SPLIT_SCALED_TRANSLATE", true)
}

fn failed_quad_local_pregate_enabled() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE", true)
}

fn failed_quad_local_pregate_min_delta() -> i16 {
    env_i16_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_MIN_DELTA", 12)
}

fn failed_quad_local_pregate_min_range() -> i16 {
    env_i16_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_MIN_RANGE", 14)
}

fn failed_quad_local_pregate_point_exact() -> bool {
    env_flag_default_local("FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_POINT_EXACT", true)
}

fn failed_quad_local_pregate_point_max_hamming() -> i16 {
    env_i16_local(
        "FASTEDGE_LIVE_FAILED_QUAD_LOCAL_PREGATE_POINT_MAX_HAMMING",
        -1,
    )
}

fn failed_quad_extra_pregate_enabled() -> bool {
    false
}

fn failed_quad_local_sequential_enabled() -> bool {
    true
}

fn failed_quad_fine_search_enabled() -> bool {
    false
}

fn failed_quad_fine_search_max_variants() -> usize {
    env_usize_local("FASTEDGE_LIVE_FAILED_QUAD_FINE_MAX_VARIANTS", 64)
}

fn failed_quad_fine_search_min_delta() -> i16 {
    env_i16_local("FASTEDGE_LIVE_FAILED_QUAD_FINE_MIN_DELTA", 4)
}

fn failed_quad_fine_search_min_range() -> i16 {
    env_i16_local("FASTEDGE_LIVE_FAILED_QUAD_FINE_MIN_RANGE", 6)
}

fn live_extra_decoder_max_correction_bits() -> u8 {
    env_usize_local("FASTEDGE_LIVE_EXTRA_DECODER_MAX_CORRECTION_BITS", 0).min(1) as u8
}

fn live_primary_decoder_max_correction_bits() -> u8 {
    env_usize_local("FASTEDGE_LIVE_PRIMARY_DECODER_MAX_CORRECTION_BITS", 0).min(1) as u8
}

fn failed_quad_extra_perspective_max_variants() -> usize {
    0
}

fn failed_quad_extra_refilter_after_local_enabled() -> bool {
    false
}

fn live_debug_decode_quads_enabled() -> bool {
    live_debug_decode_quads_override_enabled() || env_flag_local("FASTEDGE_LIVE_DEBUG_DECODE_QUADS")
}

fn capture_debug_decode_quads(enabled: bool, source: &ArucoQuads, dst: &mut ArucoQuads) {
    dst.items.clear();
    if enabled {
        dst.items.extend_from_slice(source.items.as_slice());
    }
}

fn capture_debug_decode_detections(
    enabled: bool,
    source: &crate::ArucoDetections,
    dst: &mut crate::ArucoDetections,
) {
    dst.items.clear();
    if enabled {
        dst.items.extend_from_slice(source.items.as_slice());
    }
}

pub(crate) fn trace_root_min_area() -> usize {
    env_usize_local("FASTEDGE_LIVE_TRACE_ROOT_MIN_AREA", 0)
}

fn source_quad_snap_enabled() -> bool {
    env_flag_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP")
}

fn source_quad_snap_max_center_px() -> i32 {
    env_usize_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP_MAX_CENTER_PX", 80).min(i32::MAX as usize)
        as i32
}

fn source_quad_snap_min_bbox_iou_x1000() -> i32 {
    env_usize_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP_MIN_BBOX_IOU_X1000", 200).min(i32::MAX as usize)
        as i32
}

fn source_quad_snap_min_area_ratio_x1000() -> i64 {
    env_usize_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP_MIN_AREA_RATIO_X1000", 500)
        .min(i64::MAX as usize) as i64
}

fn source_quad_snap_max_area_ratio_x1000() -> i64 {
    env_usize_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP_MAX_AREA_RATIO_X1000", 2000)
        .min(i64::MAX as usize) as i64
}

fn source_quad_snap_min_side_ratio_x100() -> usize {
    env_usize_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP_MIN_SIDE_RATIO_X100", 0)
}

fn source_quad_snap_min_border_gain() -> f32 {
    env_f32_local("FASTEDGE_LIVE_SOURCE_QUAD_SNAP_MIN_BORDER_GAIN", 0.0)
}

fn early_corner_postprocess_before_dedup_enabled() -> bool {
    env_flag_local("FASTEDGE_LIVE_EARLY_CORNER_POSTPROCESS")
}

fn corner_trace_enabled_local() -> bool {
    std::env::var_os("EIDOS_CORNER_TRACE_CSV").is_some()
}

fn adjacent_quad_merge_enabled() -> bool {
    env_flag_local("FASTEDGE_LIVE_ADJACENT_QUAD_MERGE")
}

fn adjacent_quad_merge_max_added() -> usize {
    env_usize_local("FASTEDGE_LIVE_ADJACENT_QUAD_MERGE_MAX_ADDED", 96)
}

fn adjacent_quad_merge_drop_children_enabled() -> bool {
    env_flag_local("FASTEDGE_LIVE_ADJACENT_QUAD_MERGE_DROP_CHILDREN")
}

fn adjacent_quad_merge_minrect_enabled() -> bool {
    env_flag_local("FASTEDGE_LIVE_ADJACENT_QUAD_MERGE_MINRECT")
}

fn trace_roi_contained_prune_enabled() -> bool {
    env_flag_local("FASTEDGE_LIVE_TRACE_ROI_CONTAINED_PRUNE")
}

fn trace_roi_contained_prune_parent_max_frame_percent() -> usize {
    env_usize_local(
        "FASTEDGE_LIVE_TRACE_ROI_CONTAINED_PARENT_MAX_FRAME_PERCENT",
        25,
    )
}

fn trace_roi_contained_prune_child_intersection_percent() -> usize {
    env_usize_local(
        "FASTEDGE_LIVE_TRACE_ROI_CONTAINED_CHILD_INTERSECTION_PERCENT",
        100,
    )
}

fn env_flag_local(name: &str) -> bool {
    std::env::var_os(name)
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn env_flag_default_local(name: &str, default: bool) -> bool {
    std::env::var_os(name)
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .map(|value| !value.is_empty() && value != "0" && value != "false")
        .unwrap_or(default)
}

fn env_usize_local(name: &str, default: usize) -> usize {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.trim().parse().ok()))
        .unwrap_or(default)
}

fn env_i16_local(name: &str, default: i16) -> i16 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.trim().parse().ok()))
        .unwrap_or(default)
}

fn env_i32_local(name: &str, default: i32) -> i32 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.trim().parse().ok()))
        .unwrap_or(default)
}

fn env_f32_local(name: &str, default: f32) -> f32 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.trim().parse().ok()))
        .unwrap_or(default)
}

fn experimental_grid_box_predecode_only_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_GRID_BOX_PREDECODE_ONLY")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn live_component_frontend_enabled() -> bool {
    std::env::var_os("FASTEDGE_LIVE_COMPONENT_FRONTEND")
        .or_else(|| std::env::var_os("FASTEDGE_EXPERIMENT_COMPONENT_FRONTEND"))
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn compact_cc_runs_to_prepared_candidate_roots_enabled() -> bool {
    std::env::var_os("FASTEDGE_COMPACT_CC_RUNS_TO_PREPARED_CANDIDATES")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn compact_cc_runs_to_trace_touched_roots_enabled() -> bool {
    std::env::var_os("FASTEDGE_COMPACT_CC_RUNS_TO_TRACE_TOUCHED_ROOTS")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn compact_cc_runs_invalidates_prebuilt_geometry_enabled() -> bool {
    std::env::var_os("FASTEDGE_COMPACT_CC_RUNS_INVALIDATE_GEOM")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn solidify_cc_runs_to_component_bounds_enabled() -> bool {
    std::env::var_os("FASTEDGE_SOLIDIFY_CC_RUNS_TO_BOUNDS")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn compact_cc_runs_to_component_row_spans_enabled() -> bool {
    env_flag_local("FASTEDGE_COMPACT_CC_RUNS_TO_ROW_SPANS")
}

fn compact_cc_runs_to_component_row_spans_max_area_x1000() -> usize {
    env_usize_local("FASTEDGE_COMPACT_CC_RUNS_TO_ROW_SPANS_MAX_AREA_X1000", 4000)
}

fn clear_cc_runs_after_prebuilt_geometry_enabled() -> bool {
    std::env::var_os("FASTEDGE_CLEAR_CC_RUNS_AFTER_PREBUILT_GEOM")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn clear_cc_runs_after_prebuilt_geometry(scratch: &mut Scratch, height: usize) -> bool {
    if !clear_cc_runs_after_prebuilt_geometry_enabled()
        || !scratch.trace_current_geom_ready
        || !scratch.trace_current_extrema_ready
    {
        return false;
    }
    scratch.cc_runs.clear();
    scratch.cc_row_offsets.clear();
    scratch.cc_row_offsets.resize(height.saturating_add(1), 0);
    scratch.mask_cc_runs_ready = false;
    scratch.mask_cc_run_labels_rooted = false;
    scratch.trace_fused_runs.clear();
    true
}

fn filter_trace_touched_roots_by_min_area(scratch: &mut Scratch) {
    let min_area = trace_root_min_area();
    if min_area == 0 || scratch.trace_touched_roots.is_empty() || scratch.cc_pixels.is_empty() {
        return;
    }
    let labels = scratch.cc_pixels.len();
    scratch.trace_touched_roots.retain(|root| {
        let root = *root;
        root < labels && scratch.cc_pixels[root] >= min_area
    });
    if scratch.direct_active_indices.len() == labels {
        scratch.direct_active_indices.fill(0);
        for root in scratch.trace_touched_roots.iter().copied() {
            if root < labels {
                scratch.direct_active_indices[root] = 1;
            }
        }
    }
}

fn compact_cc_runs_to_trace_roots(scratch: &mut Scratch, height: usize) -> bool {
    let use_candidate_roots = compact_cc_runs_to_prepared_candidate_roots_enabled();
    let use_touched_roots = compact_cc_runs_to_trace_touched_roots_enabled();
    if (!use_candidate_roots && !use_touched_roots)
        || scratch.cc_parent.is_empty()
        || scratch.cc_runs.is_empty()
    {
        return false;
    }
    let source_roots = if use_candidate_roots {
        scratch.trace_candidate_roots.as_slice()
    } else {
        scratch.trace_touched_roots.as_slice()
    };
    if source_roots.is_empty() {
        return false;
    }

    let labels = scratch.cc_parent.len();
    scratch.split_active.clear();
    scratch.split_active.resize(labels, 0);
    for root in source_roots.iter().copied() {
        if root < labels {
            scratch.split_active[root] = 1;
        }
    }

    let mut write = 0usize;
    let run_count = scratch.cc_runs.len();
    for read in 0..run_count {
        let mut run = scratch.cc_runs[read];
        let root = if scratch.mask_cc_run_labels_rooted {
            run.label as usize
        } else {
            eidos_mask::component_label_find_readonly(
                scratch.cc_parent.as_slice(),
                run.label as usize,
            )
        };
        if root < labels && scratch.split_active[root] != 0 {
            run.label = root as u16;
            scratch.cc_runs[write] = run;
            write += 1;
        }
    }
    scratch.cc_runs.truncate(write);
    scratch.mask_cc_run_labels_rooted = true;
    scratch.mask_cc_runs_ready = true;
    scratch.trace_fused_runs.clear();

    scratch.cc_row_offsets.clear();
    scratch.cc_row_offsets.resize(height.saturating_add(1), 0);
    for run in scratch.cc_runs.iter().copied() {
        let y = run.y as usize;
        if y < height {
            scratch.cc_row_offsets[y + 1] = scratch.cc_row_offsets[y + 1].saturating_add(1);
        }
    }
    for y in 0..height {
        scratch.cc_row_offsets[y + 1] =
            scratch.cc_row_offsets[y + 1].saturating_add(scratch.cc_row_offsets[y]);
    }

    if compact_cc_runs_invalidates_prebuilt_geometry_enabled() {
        scratch.trace_current_geom_ready = false;
        scratch.trace_current_chains_ready = false;
        scratch.trace_current_extrema_ready = false;
        scratch.trace_hull_row_spans.clear();
        scratch.trace_hull_run_next.clear();
    }

    true
}

fn compact_cc_runs_to_component_row_spans(
    scratch: &mut Scratch,
    width: usize,
    height: usize,
) -> bool {
    if !compact_cc_runs_to_component_row_spans_enabled()
        || scratch.cc_parent.is_empty()
        || scratch.cc_runs.is_empty()
    {
        return false;
    }

    let labels = scratch.cc_parent.len();
    let source_roots = if !scratch.trace_candidate_roots.is_empty() {
        scratch.trace_candidate_roots.as_slice()
    } else {
        scratch.trace_touched_roots.as_slice()
    };
    if source_roots.is_empty() {
        return false;
    }

    scratch.split_active.clear();
    scratch.split_active.resize(labels, 0);
    for root in source_roots.iter().copied() {
        if root >= labels {
            continue;
        }
        let root = eidos_mask::component_label_find_readonly(scratch.cc_parent.as_slice(), root);
        if root < labels {
            scratch.split_active[root] = 1;
        }
    }

    let mut row_min_x = vec![usize::MAX; labels];
    let mut row_max_x = vec![0usize; labels];
    let mut row_roots = Vec::<usize>::new();
    let mut compacted_runs = Vec::<eidos_mask::ComponentRunRecord>::with_capacity(
        source_roots.len().saturating_mul(height.min(64)),
    );
    let mut current_y = None::<usize>;
    let mut active_source_runs = 0usize;
    let mut active_source_pixels = 0usize;
    let mut compacted_pixels = 0usize;

    for run in scratch.cc_runs.iter().copied() {
        let y = run.y as usize;
        if y >= height {
            continue;
        }
        if current_y != Some(y) {
            flush_component_row_spans(
                current_y,
                &mut row_roots,
                row_min_x.as_mut_slice(),
                row_max_x.as_mut_slice(),
                &mut compacted_runs,
                &mut compacted_pixels,
            );
            current_y = Some(y);
        }

        let label = run.label as usize;
        if label >= labels {
            continue;
        }
        let root = if scratch.mask_cc_run_labels_rooted {
            label
        } else {
            eidos_mask::component_label_find_readonly(scratch.cc_parent.as_slice(), label)
        };
        if root >= labels || scratch.split_active[root] == 0 {
            continue;
        }

        let x0 = (run.x0 as usize).min(width);
        let x1 = (run.x1 as usize).min(width);
        if x0 >= x1 {
            continue;
        }
        active_source_runs = active_source_runs.saturating_add(1);
        active_source_pixels = active_source_pixels.saturating_add(x1.saturating_sub(x0));
        if row_min_x[root] == usize::MAX {
            row_roots.push(root);
            row_min_x[root] = x0;
            row_max_x[root] = x1;
        } else {
            row_min_x[root] = row_min_x[root].min(x0);
            row_max_x[root] = row_max_x[root].max(x1);
        }
    }
    flush_component_row_spans(
        current_y,
        &mut row_roots,
        row_min_x.as_mut_slice(),
        row_max_x.as_mut_slice(),
        &mut compacted_runs,
        &mut compacted_pixels,
    );

    if compacted_runs.is_empty()
        || active_source_runs == 0
        || compacted_runs.len() >= scratch.cc_runs.len()
    {
        return false;
    }

    let max_area_x1000 = compact_cc_runs_to_component_row_spans_max_area_x1000();
    if max_area_x1000 > 0
        && compacted_pixels.saturating_mul(1000)
            > active_source_pixels.saturating_mul(max_area_x1000)
    {
        return false;
    }

    scratch.cc_runs = compacted_runs;
    scratch.cc_row_offsets.clear();
    scratch.cc_row_offsets.resize(height.saturating_add(1), 0);
    for run in scratch.cc_runs.iter().copied() {
        let y = run.y as usize;
        if y < height {
            scratch.cc_row_offsets[y + 1] = scratch.cc_row_offsets[y + 1].saturating_add(1);
        }
    }
    for y in 0..height {
        scratch.cc_row_offsets[y + 1] =
            scratch.cc_row_offsets[y + 1].saturating_add(scratch.cc_row_offsets[y]);
    }

    scratch.mask_cc_runs_ready = true;
    scratch.mask_cc_run_labels_rooted = true;
    scratch.trace_fused_runs.clear();
    true
}

fn flush_component_row_spans(
    y: Option<usize>,
    row_roots: &mut Vec<usize>,
    row_min_x: &mut [usize],
    row_max_x: &mut [usize],
    dst: &mut Vec<eidos_mask::ComponentRunRecord>,
    pixels: &mut usize,
) {
    let Some(y) = y else {
        return;
    };
    row_roots.sort_unstable_by_key(|root| row_min_x[*root]);
    for root in row_roots.drain(..) {
        let x0 = row_min_x[root];
        let x1 = row_max_x[root];
        row_min_x[root] = usize::MAX;
        row_max_x[root] = 0;
        if x0 >= x1 {
            continue;
        }
        *pixels = pixels.saturating_add(x1.saturating_sub(x0));
        dst.push(eidos_mask::ComponentRunRecord {
            y: y as u16,
            x0: x0 as u16,
            x1: x1 as u16,
            label: root as u16,
        });
    }
}

fn solidify_cc_runs_to_component_bounds(scratch: &mut Scratch, height: usize) -> bool {
    if !solidify_cc_runs_to_component_bounds_enabled()
        || scratch.cc_parent.is_empty()
        || scratch.cc_x0.is_empty()
        || scratch.cc_y0.is_empty()
        || scratch.cc_x1.is_empty()
        || scratch.cc_y1.is_empty()
    {
        return false;
    }

    let labels = scratch.cc_parent.len();
    scratch.split_active.clear();
    scratch.split_active.resize(labels, 0);
    let source_roots = if !scratch.trace_candidate_roots.is_empty() {
        scratch.trace_candidate_roots.as_slice()
    } else {
        scratch.trace_touched_roots.as_slice()
    };
    if source_roots.is_empty() {
        return false;
    }
    for root in source_roots.iter().copied() {
        if root < labels && scratch.cc_parent[root] == root {
            scratch.split_active[root] = 1;
        }
    }

    scratch.cc_runs.clear();
    scratch.cc_row_offsets.clear();
    scratch.cc_row_offsets.resize(height.saturating_add(1), 0);
    for root in 0..labels {
        if scratch.split_active[root] == 0 {
            continue;
        }
        let x0 = scratch.cc_x0[root];
        let x1 = scratch.cc_x1[root];
        let y0 = scratch.cc_y0[root].min(height);
        let y1 = scratch.cc_y1[root].min(height);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        for y in y0..y1 {
            scratch.cc_runs.push(eidos_mask::ComponentRunRecord {
                y: y as u16,
                x0: x0 as u16,
                x1: x1 as u16,
                label: root as u16,
            });
            scratch.cc_row_offsets[y + 1] = scratch.cc_row_offsets[y + 1].saturating_add(1);
        }
    }
    for y in 0..height {
        scratch.cc_row_offsets[y + 1] =
            scratch.cc_row_offsets[y + 1].saturating_add(scratch.cc_row_offsets[y]);
    }
    scratch.mask_cc_runs_ready = true;
    scratch.mask_cc_run_labels_rooted = true;
    scratch.trace_current_geom_ready = false;
    scratch.trace_current_chains_ready = false;
    scratch.trace_current_extrema_ready = false;
    scratch.trace_hull_row_spans.clear();
    scratch.trace_hull_run_next.clear();
    scratch.trace_fused_runs.clear();
    true
}

fn experimental_grid_box_predecode_max_area_x1000() -> usize {
    std::env::var_os("FASTEDGE_EXPERIMENT_GRID_BOX_PREDECODE_MAX_AREA_X1000")
        .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
        .unwrap_or(650)
}

fn experimental_grid_box_pregate_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_GRID_BOX_PREGATE")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn predecode_edge_refine_enabled() -> bool {
    std::env::var_os("FASTEDGE_PREDECODE_EDGE_REFINE")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .map(|value| !value.is_empty() && value != "0" && value != "false")
        .unwrap_or(true)
}

fn predecode_edge_refine_max_bbox_area() -> i32 {
    std::env::var("FASTEDGE_PREDECODE_EDGE_REFINE_MAX_BBOX_AREA")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(30_000)
        .max(0)
}

fn predecode_edge_refine_max_opposite_ratio_x100() -> usize {
    std::env::var("FASTEDGE_PREDECODE_EDGE_REFINE_MAX_OPPOSITE_RATIO_X100")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(160)
}

fn quad_opposite_side_ratio_x100(quad: ArucoQuad) -> usize {
    let mut lengths = [0.0f32; 4];
    for (index, length) in lengths.iter_mut().enumerate() {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        let dx = (b.x - a.x) as f32;
        let dy = (b.y - a.y) as f32;
        *length = dx.hypot(dy);
    }
    let ratio = |a: f32, b: f32| {
        if a <= f32::EPSILON || b <= f32::EPSILON {
            usize::MAX
        } else {
            ((a.max(b) / a.min(b)) * 100.0).round() as usize
        }
    };
    ratio(lengths[0], lengths[2]).max(ratio(lengths[1], lengths[3]))
}

fn experimental_active_cell_component_quads_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_COMPONENT_QUADS")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn experimental_active_cell_boundary_quads_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_BOUNDARY_QUADS")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn experimental_active_cell_boundary_include_bbox_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_BOUNDARY_INCLUDE_BBOX")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn experimental_active_cell_boundary_dp_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_BOUNDARY_DP")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn experimental_active_cell_edgelet_quads_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_EDGELET_QUADS")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .is_some_and(|value| !value.is_empty() && value != "0" && value != "false")
}

fn experimental_active_cell_edgelet_rich_enabled() -> bool {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_EDGELET_RICH")
        .and_then(|value| value.to_str().map(|value| value.trim().to_owned()))
        .map(|value| !value.is_empty() && value != "0" && value != "false")
        .unwrap_or(true)
}

fn experimental_active_cell_edgelet_scan_step() -> usize {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_EDGELET_SCAN_STEP")
        .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
        .map(|value| value.clamp(1, 16))
        .unwrap_or(3)
}

fn experimental_active_cell_edgelet_bbox_scan_pad() -> usize {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_EDGELET_BBOX_SCAN_PAD")
        .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
        .unwrap_or(crate::roi_frontend_env::MASK_TILE / 2)
}

fn experimental_active_cell_edgelet_min_side_points() -> usize {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_EDGELET_MIN_SIDE_POINTS")
        .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
        .map(|value| value.clamp(2, 24))
        .unwrap_or(4)
}

fn experimental_active_cell_boundary_dp_fraction() -> f32 {
    std::env::var_os("FASTEDGE_EXPERIMENT_ACTIVE_CELL_BOUNDARY_DP_FRACTION_X1000")
        .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
        .map(|value| (value as f32 / 1000.0).clamp(0.001, 0.25))
        .unwrap_or(0.04)
}

fn active_cell_preemit_rois_enabled() -> bool {
    env_flag_local("FASTEDGE_ACTIVE_CELL_PREEMIT_ROIS")
}

fn active_cell_preemit_rois_min_cells() -> usize {
    env_usize_local("FASTEDGE_ACTIVE_CELL_PREEMIT_ROIS_MIN_CELLS", 2)
}

fn active_cell_preemit_rois_pad_px() -> usize {
    env_usize_local("FASTEDGE_ACTIVE_CELL_PREEMIT_ROIS_PAD_PX", 8)
}

fn active_cell_preemit_rois_max_area_x1000() -> usize {
    env_usize_local("FASTEDGE_ACTIVE_CELL_PREEMIT_ROIS_MAX_AREA_X1000", 0)
}

fn build_active_cell_preemit_rois(frame: &Frame, scratch: &mut Scratch) -> bool {
    if !active_cell_preemit_rois_enabled() || frame.width == 0 || frame.height == 0 {
        return false;
    }

    let (threshold, min_range) = direct_experiment_threshold_params();
    let shift = crate::roi_frontend_env::MASK_TILE / 2;
    let cells_x = frame.width.div_ceil(shift);
    let cells_y = frame.height.div_ceil(shift);
    if cells_x == 0 || cells_y == 0 {
        return false;
    }

    eidos_mask::TraceFastCellGridActiveCellRunCleaner::new(
        eidos_mask::TraceFastCellGridActiveCellRunCleanConfig {
            mask_tile: crate::roi_frontend_env::MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels: 1,
        },
    )
    .expect("valid active-cell preemit ROI config")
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
    let _ = eidos_mask::FastCellGridActiveCellComponentCleaner::new(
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
            cell_area: shift.saturating_mul(shift),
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
    );

    scratch.roi_boxes.clear();
    let min_cells = active_cell_preemit_rois_min_cells();
    let pad = active_cell_preemit_rois_pad_px();
    let max_area_x1000 = active_cell_preemit_rois_max_area_x1000();
    let frame_area = frame.width.saturating_mul(frame.height).max(1);
    let cell_area = shift.saturating_mul(shift).max(1);
    for root in scratch
        .trace_sparse_rowspan_component_touched_roots
        .iter()
        .copied()
    {
        let cells = scratch
            .trace_sparse_rowspan_component_pixels
            .get(root)
            .copied()
            .unwrap_or(0)
            / cell_area;
        if cells < min_cells {
            continue;
        }
        let x0 = scratch
            .trace_sparse_rowspan_component_x0
            .get(root)
            .copied()
            .unwrap_or(0)
            .saturating_mul(shift)
            .saturating_sub(pad)
            .min(frame.width);
        let y0 = scratch
            .trace_sparse_rowspan_component_y0
            .get(root)
            .copied()
            .unwrap_or(0)
            .saturating_mul(shift)
            .saturating_sub(pad)
            .min(frame.height);
        let x1 = scratch
            .trace_sparse_rowspan_component_x1
            .get(root)
            .copied()
            .unwrap_or(0)
            .saturating_mul(shift)
            .saturating_add(pad)
            .min(frame.width);
        let y1 = scratch
            .trace_sparse_rowspan_component_y1
            .get(root)
            .copied()
            .unwrap_or(0)
            .saturating_mul(shift)
            .saturating_add(pad)
            .min(frame.height);
        let area = x1.saturating_sub(x0).saturating_mul(y1.saturating_sub(y0));
        if x0 >= x1
            || y0 >= y1
            || (max_area_x1000 > 0 && area.saturating_mul(1000) / frame_area > max_area_x1000)
        {
            continue;
        }
        scratch.roi_boxes.push(RoiBox { x0, y0, x1, y1 });
    }

    !scratch.roi_boxes.is_empty()
}

fn experimental_active_cell_pregated_local_variants_enabled() -> bool {
    env_flag_local("FASTEDGE_EXPERIMENT_ACTIVE_CELL_PREGATED_LOCAL_VARIANTS")
}

fn experimental_active_cell_pregated_local_max_added() -> usize {
    env_usize_local(
        "FASTEDGE_EXPERIMENT_ACTIVE_CELL_PREGATED_LOCAL_MAX_ADDED",
        512,
    )
}

fn experimental_active_cell_pregated_local_max_source() -> usize {
    env_usize_local(
        "FASTEDGE_EXPERIMENT_ACTIVE_CELL_PREGATED_LOCAL_MAX_SOURCE",
        512,
    )
}

fn experimental_active_cell_pregated_local_min_delta() -> i16 {
    env_i16_local(
        "FASTEDGE_EXPERIMENT_ACTIVE_CELL_PREGATED_LOCAL_MIN_DELTA",
        1,
    )
}

fn experimental_active_cell_pregated_local_min_range() -> i16 {
    env_i16_local(
        "FASTEDGE_EXPERIMENT_ACTIVE_CELL_PREGATED_LOCAL_MIN_RANGE",
        0,
    )
}

#[allow(clippy::too_many_arguments)]
fn append_active_cell_pregated_local_variants(
    quads: &mut ArucoQuads,
    gray: &[u8],
    width: usize,
    height: usize,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
) -> usize {
    if !experimental_active_cell_pregated_local_variants_enabled()
        || gray.len() < width.saturating_mul(height)
        || quads.items.is_empty()
    {
        return 0;
    }

    let original_len = quads.items.len();
    let max_added = experimental_active_cell_pregated_local_max_added();
    let max_source = experimental_active_cell_pregated_local_max_source().min(original_len);
    if max_added == 0 || max_source == 0 {
        return 0;
    }

    let min_delta = experimental_active_cell_pregated_local_min_delta();
    let min_range = experimental_active_cell_pregated_local_min_range();
    let cap = original_len.saturating_add(max_added);
    let mut added = 0usize;
    for index in 0..max_source {
        let source = quads.items[index];
        for &scale_x100 in ACTIVE_CELL_LOCAL_SCALES_X100 {
            for &(dx, dy) in ACTIVE_CELL_LOCAL_OFFSETS {
                if quads.items.len() >= cap {
                    return added;
                }
                let candidate = scale_translate_quad_about_center(source, scale_x100, dx, dy);
                if !predecode_quad_grid_pregate_passes(
                    gray,
                    width,
                    height,
                    candidate,
                    min_delta,
                    min_range,
                    false,
                    -1,
                    dictionary_key_bits16,
                    dictionary_min_hamming16,
                ) {
                    continue;
                }
                let before = quads.items.len();
                push_unique_quad_variant(quads, candidate, width, height, cap);
                if quads.items.len() != before {
                    added += 1;
                }
            }
        }
    }
    added
}

fn refine_predecode_quads_in_place(
    quads: &mut ArucoQuads,
    gray: &[u8],
    width: usize,
    height: usize,
) -> usize {
    if gray.len() < width.saturating_mul(height) {
        return 0;
    }
    let original_len = quads.items.len();
    let limit = original_len;
    let edge_refine_config = crate::runtime_env::live_edge_refine_config();
    let max_bbox_area = predecode_edge_refine_max_bbox_area();
    let max_opposite_ratio_x100 = predecode_edge_refine_max_opposite_ratio_x100();
    let mut added = 0usize;
    if limit == 0 {
        return 0;
    }
    for index in 0..limit {
        let quad = quads.items[index];
        if (max_bbox_area > 0 && quad_bounds_i(quad).area > max_bbox_area)
            || (max_opposite_ratio_x100 > 0
                && quad_opposite_side_ratio_x100(quad) > max_opposite_ratio_x100)
        {
            continue;
        }
        let Some(refined) = refine_quad_side_offsets_from_gray_with_config(
            quad,
            gray,
            width,
            height,
            &edge_refine_config,
        ) else {
            continue;
        };
        if refined.corners == quad.corners {
            continue;
        }
        quads.items[index] = refined;
        added += 1;
    }
    added
}

fn append_failed_quad_local_search_variants(
    source: &ArucoQuads,
    width: usize,
    height: usize,
    max_variants: usize,
    dst: &mut ArucoQuads,
) -> usize {
    let start_len = dst.items.len();
    if source.items.is_empty() || start_len >= max_variants {
        return 0;
    }

    for &(scale_x100, dx, dy) in failed_quad_local_selected_profile_transforms() {
        for &quad in source.items.iter() {
            if dst.items.len() >= max_variants {
                return dst.items.len().saturating_sub(start_len);
            }
            let candidate = scale_translate_quad_about_center(quad, scale_x100, dx, dy);
            push_unique_quad_variant(dst, candidate, width, height, max_variants);
        }
    }

    dst.items.len().saturating_sub(start_len)
}

#[allow(clippy::too_many_arguments)]
fn append_failed_quad_corner_split_variants(
    source: &ArucoQuads,
    detections: &crate::ArucoDetections,
    skip_center_dist_px: f32,
    width: usize,
    height: usize,
    max_variants: usize,
    max_output_per_source: usize,
    max_attempts_per_source: usize,
    pregate: Option<VariantPregate<'_>>,
    dst: &mut ArucoQuads,
    skip_centers: &mut Vec<(i32, i32)>,
    seen: &mut std::collections::HashSet<u128>,
) -> FailedQuadSplitVariantReport {
    let mut report = FailedQuadSplitVariantReport::default();
    let start_len = dst.items.len();
    if source.items.is_empty() || start_len >= max_variants {
        return report;
    }

    skip_centers.clear();
    if skip_center_dist_px > 0.0 {
        skip_centers.reserve(detections.items.len());
        for detection in &detections.items {
            if detection.hamming_distance == 0 {
                skip_centers.push(point_quad_i_center_x4(detection.quad.corners));
            }
        }
    }
    let skip_dist_x4 = if skip_center_dist_px > 0.0 {
        (skip_center_dist_px * 4.0).round() as i64
    } else {
        0
    };
    let skip_dist_x4_2 = skip_dist_x4.saturating_mul(skip_dist_x4);
    let split_parallelogram = failed_quad_local_split_parallelogram_enabled();
    let split_side = failed_quad_local_split_side_enabled();
    let split_base = failed_quad_local_split_base_enabled();
    let split_base_translate = failed_quad_local_split_base_translate_enabled();
    let split_scaled = failed_quad_local_split_scaled_enabled();
    let split_scaled_translate = failed_quad_local_split_scaled_translate_enabled();
    seen.clear();
    for &quad in &source.items {
        if dst.items.len() >= max_variants {
            break;
        }
        let mut source_output = 0usize;
        let mut source_attempts = 0usize;
        let mut source_done = false;
        let mut push_candidate = |kind: usize, candidate: ArucoQuad, dst: &mut ArucoQuads| {
            if dst.items.len() >= max_variants
                || (max_output_per_source > 0 && source_output >= max_output_per_source)
                || (max_attempts_per_source > 0 && source_attempts >= max_attempts_per_source)
            {
                return true;
            }
            report.generated = report.generated.saturating_add(1);
            if !point_quad_i_passes_basic_filters(candidate.corners)
                || !point_quad_i_within_frame_slop(candidate.corners, width, height, 8)
            {
                return false;
            }
            if skip_dist_x4 > 0
                && !skip_centers.is_empty()
                && point_quad_i_near_center_x4(candidate.corners, skip_centers, skip_dist_x4_2)
            {
                return false;
            }
            let key = point_quad_i_key_packed(candidate.corners);
            if !seen.insert(key) {
                return false;
            }
            source_attempts += 1;
            report.pregate_attempts = report.pregate_attempts.saturating_add(1);
            if let Some(attempts) = report.kind_attempts.get_mut(kind) {
                *attempts = attempts.saturating_add(1);
            }
            if let Some(pregate) = pregate
                && !predecode_quad_grid_pregate_passes(
                    pregate.data,
                    pregate.width,
                    pregate.height,
                    candidate,
                    pregate.min_delta,
                    pregate.min_range,
                    pregate.point_exact,
                    pregate.point_max_hamming,
                    pregate.dictionary_key_bits16,
                    pregate.dictionary_min_hamming16,
                )
            {
                report.pregate_rejected = report.pregate_rejected.saturating_add(1);
                return max_attempts_per_source > 0 && source_attempts >= max_attempts_per_source;
            }
            dst.items.push(candidate);
            source_output += 1;
            report.accepted = report.accepted.saturating_add(1);
            if let Some(accepts) = report.kind_accepts.get_mut(kind) {
                *accepts = accepts.saturating_add(1);
            }
            dst.items.len() >= max_variants
                || (max_output_per_source > 0 && source_output >= max_output_per_source)
                || (max_attempts_per_source > 0 && source_attempts >= max_attempts_per_source)
        };

        let c = quad.corners;
        if split_parallelogram {
            let parallelograms = [
                ArucoQuad {
                    corners: [point_i_add_sub(c[1], c[3], c[2]), c[1], c[2], c[3]],
                },
                ArucoQuad {
                    corners: [c[0], point_i_add_sub(c[0], c[2], c[3]), c[2], c[3]],
                },
                ArucoQuad {
                    corners: [c[0], c[1], point_i_add_sub(c[1], c[3], c[0]), c[3]],
                },
                ArucoQuad {
                    corners: [c[0], c[1], c[2], point_i_add_sub(c[0], c[2], c[1])],
                },
            ];
            for candidate in parallelograms {
                if push_candidate(FAILED_QUAD_SPLIT_KIND_PARALLELOGRAM, candidate, dst) {
                    source_done = true;
                    break;
                }
            }
        }

        if !source_done
            && split_side
            && failed_quad_near_frame_for_side_completion(quad, width, height)
        {
            for side in 0..4 {
                for offset in PREDECODE_SINGLE_SIDE_OFFSETS.iter().copied() {
                    let mut offsets = [0i32; 4];
                    offsets[side] = offset;
                    if let Some(candidate) = quad_from_side_offsets(quad, offsets, width, height)
                        && push_candidate(FAILED_QUAD_SPLIT_KIND_SIDE, candidate, dst)
                    {
                        source_done = true;
                        break;
                    }
                }
                if source_done {
                    break;
                }
            }
        }
        if source_done {
            continue;
        }

        let edge01 = point_i_distance_x100(c[0], c[1]);
        let edge12 = point_i_distance_x100(c[1], c[2]);
        let edge23 = point_i_distance_x100(c[2], c[3]);
        let edge30 = point_i_distance_x100(c[3], c[0]);
        let axis_u = edge01.saturating_add(edge23);
        let axis_v = edge12.saturating_add(edge30);
        let short_axis = axis_u.min(axis_v).max(1);
        let long_axis = axis_u.max(axis_v);
        let aspect_x100 = long_axis.saturating_mul(100) / short_axis;
        if aspect_x100 < 220 {
            continue;
        }
        let split_u = axis_u >= axis_v;
        for segments in [2, 3, 4] {
            if !predecode_split_segment_count_matches_aspect(aspect_x100, segments) {
                continue;
            }
            for segment in 0..segments {
                if segment != 0 && segment + 1 != segments {
                    continue;
                }
                let a_num = segment;
                let b_num = segment + 1;
                let candidate = if split_u {
                    ArucoQuad {
                        corners: [
                            lerp_point_i_ratio(c[0], c[1], a_num, segments),
                            lerp_point_i_ratio(c[0], c[1], b_num, segments),
                            lerp_point_i_ratio(c[3], c[2], b_num, segments),
                            lerp_point_i_ratio(c[3], c[2], a_num, segments),
                        ],
                    }
                } else {
                    ArucoQuad {
                        corners: [
                            lerp_point_i_ratio(c[0], c[3], a_num, segments),
                            lerp_point_i_ratio(c[1], c[2], a_num, segments),
                            lerp_point_i_ratio(c[1], c[2], b_num, segments),
                            lerp_point_i_ratio(c[0], c[3], b_num, segments),
                        ],
                    }
                };
                if push_split_candidate_translations(
                    candidate,
                    FAILED_QUAD_SPLIT_KIND_BASE,
                    FAILED_QUAD_SPLIT_KIND_BASE_TRANSLATE,
                    split_base,
                    split_base_translate,
                    &mut push_candidate,
                    dst,
                ) {
                    source_done = true;
                    break;
                }
                if segments == 3 {
                    let scaled = ArucoQuad {
                        corners: scale_point_quad_i_about_center(candidate.corners, 1.10),
                    };
                    if push_split_candidate_translations(
                        scaled,
                        FAILED_QUAD_SPLIT_KIND_SCALED,
                        FAILED_QUAD_SPLIT_KIND_SCALED_TRANSLATE,
                        split_scaled,
                        split_scaled_translate,
                        &mut push_candidate,
                        dst,
                    ) {
                        source_done = true;
                        break;
                    }
                }
            }
            if source_done {
                break;
            }
        }
    }

    report.accepted = dst.items.len().saturating_sub(start_len);
    report
}

fn failed_quad_near_frame_for_side_completion(
    quad: ArucoQuad,
    width: usize,
    height: usize,
) -> bool {
    let bounds = quad_bounds_i(quad);
    let margin = width.min(height).saturating_div(6).max(24) as i32;
    bounds.x0 <= margin
        || bounds.y0 <= margin
        || bounds.x1 >= width.saturating_sub(1) as i32 - margin
        || bounds.y1 >= height.saturating_sub(1) as i32 - margin
}

fn push_split_candidate_translations(
    candidate: ArucoQuad,
    base_kind: usize,
    translate_kind: usize,
    push_base: bool,
    push_translate: bool,
    push_candidate: &mut impl FnMut(usize, ArucoQuad, &mut ArucoQuads) -> bool,
    dst: &mut ArucoQuads,
) -> bool {
    if push_base && push_candidate(base_kind, candidate, dst) {
        return true;
    }
    if !push_translate {
        return false;
    }
    for &(dx, dy) in PREDECODE_SPLIT_TRANSLATIONS {
        if push_candidate(
            translate_kind,
            ArucoQuad {
                corners: translate_point_quad_i(candidate.corners, dx, dy),
            },
            dst,
        ) {
            return true;
        }
    }
    false
}

#[inline(always)]
fn predecode_split_segment_count_matches_aspect(aspect_x100: i64, segments: i32) -> bool {
    match segments {
        2 => aspect_x100 <= 360,
        3 => (220..=470).contains(&aspect_x100),
        4 => (220..=590).contains(&aspect_x100),
        _ => true,
    }
}

fn append_failed_quad_local_transform_variants(
    source: &ArucoQuads,
    gray: &[u8],
    width: usize,
    height: usize,
    scale_x100: i32,
    dx: i32,
    dy: i32,
    max_variants: usize,
    dst: &mut ArucoQuads,
) -> usize {
    let start_len = dst.items.len();
    if source.items.is_empty() || start_len >= max_variants {
        return 0;
    }
    let transform_edge_refine = failed_quad_transform_edge_refine_enabled() && {
        let max_source_quads = failed_quad_transform_edge_refine_max_source_quads();
        max_source_quads == 0 || source.items.len() <= max_source_quads
    };
    for &quad in source.items.iter() {
        if dst.items.len() >= max_variants {
            break;
        }
        let candidate = scale_translate_quad_about_center(quad, scale_x100, dx, dy);
        if transform_edge_refine {
            append_failed_quad_transform_edge_refined_candidate(
                candidate,
                gray,
                width,
                height,
                max_variants,
                dst,
            );
        }
        if dst.items.len() >= max_variants {
            break;
        }
        push_unique_quad_variant(dst, candidate, width, height, max_variants);
    }
    dst.items.len().saturating_sub(start_len)
}

#[allow(clippy::too_many_arguments)]
fn append_failed_quad_local_transform_variants_pregated(
    source: &ArucoQuads,
    gray: &[u8],
    width: usize,
    height: usize,
    scale_x100: i32,
    dx: i32,
    dy: i32,
    max_variants: usize,
    min_delta: i16,
    min_range: i16,
    point_exact: bool,
    point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
    dst: &mut ArucoQuads,
) -> usize {
    let start_len = dst.items.len();
    if source.items.is_empty()
        || start_len >= max_variants
        || gray.len() < width.saturating_mul(height)
    {
        return 0;
    }
    let transform_edge_refine = failed_quad_transform_edge_refine_enabled() && {
        let max_source_quads = failed_quad_transform_edge_refine_max_source_quads();
        max_source_quads == 0 || source.items.len() <= max_source_quads
    };
    for &quad in source.items.iter() {
        if dst.items.len() >= max_variants {
            break;
        }
        let candidate = scale_translate_quad_about_center(quad, scale_x100, dx, dy);
        if transform_edge_refine {
            append_failed_quad_transform_edge_refined_candidate_pregated(
                candidate,
                gray,
                width,
                height,
                max_variants,
                min_delta,
                min_range,
                point_exact,
                point_max_hamming,
                dictionary_key_bits16,
                dictionary_min_hamming16,
                dst,
            );
        }
        if dst.items.len() >= max_variants {
            break;
        }
        if predecode_quad_grid_pregate_passes(
            gray,
            width,
            height,
            candidate,
            min_delta,
            min_range,
            point_exact,
            point_max_hamming,
            dictionary_key_bits16,
            dictionary_min_hamming16,
        ) {
            push_unique_quad_variant(dst, candidate, width, height, max_variants);
        }
    }
    dst.items.len().saturating_sub(start_len)
}

fn append_failed_quad_transform_edge_refined_candidate(
    candidate: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    max_variants: usize,
    dst: &mut ArucoQuads,
) -> usize {
    if !failed_quad_transform_edge_refine_enabled()
        || dst.items.len() >= max_variants
        || gray.len() < width.saturating_mul(height)
        || (failed_quad_edge_refine_max_bbox_area() > 0
            && quad_bounds_i(candidate).area > failed_quad_edge_refine_max_bbox_area())
    {
        return 0;
    }
    let Some(refined) = refine_quad_corners_local_from_gray_with_config(
        candidate,
        gray,
        width,
        height,
        failed_quad_edge_refine_local_search_px(),
        failed_quad_edge_refine_local_min_gain(),
    ) else {
        return 0;
    };
    if refined.corners == candidate.corners {
        return 0;
    }
    let before = dst.items.len();
    push_unique_quad_variant(dst, refined, width, height, max_variants);
    dst.items.len().saturating_sub(before)
}

#[allow(clippy::too_many_arguments)]
fn append_failed_quad_transform_edge_refined_candidate_pregated(
    candidate: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    max_variants: usize,
    min_delta: i16,
    min_range: i16,
    point_exact: bool,
    point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
    dst: &mut ArucoQuads,
) -> usize {
    if !failed_quad_transform_edge_refine_enabled()
        || dst.items.len() >= max_variants
        || gray.len() < width.saturating_mul(height)
        || (failed_quad_edge_refine_max_bbox_area() > 0
            && quad_bounds_i(candidate).area > failed_quad_edge_refine_max_bbox_area())
    {
        return 0;
    }
    let Some(refined) = refine_quad_corners_local_from_gray_with_config(
        candidate,
        gray,
        width,
        height,
        failed_quad_edge_refine_local_search_px(),
        failed_quad_edge_refine_local_min_gain(),
    ) else {
        return 0;
    };
    if refined.corners == candidate.corners
        || !predecode_quad_grid_pregate_passes(
            gray,
            width,
            height,
            refined,
            min_delta,
            min_range,
            point_exact,
            point_max_hamming,
            dictionary_key_bits16,
            dictionary_min_hamming16,
        )
    {
        return 0;
    }
    let before = dst.items.len();
    push_unique_quad_variant(dst, refined, width, height, max_variants);
    dst.items.len().saturating_sub(before)
}

fn append_failed_quad_edge_refined_variants(
    source: &ArucoQuads,
    gray: &[u8],
    width: usize,
    height: usize,
    max_variants: usize,
    dst: &mut ArucoQuads,
) -> usize {
    let start_len = dst.items.len();
    if source.items.is_empty()
        || start_len >= max_variants
        || gray.len() < width.saturating_mul(height)
    {
        return 0;
    }
    let mode = failed_quad_edge_refine_mode();
    let max_source_quads = failed_quad_edge_refine_max_source_quads();
    if max_source_quads > 0 && source.items.len() > max_source_quads {
        return 0;
    }
    let max_bbox_area = failed_quad_edge_refine_max_bbox_area();
    for &quad in source.items.iter() {
        if dst.items.len() >= max_variants {
            break;
        }
        if max_bbox_area > 0 && quad_bounds_i(quad).area > max_bbox_area {
            continue;
        }
        if matches!(
            mode,
            FailedQuadEdgeRefineMode::Side | FailedQuadEdgeRefineMode::Both
        ) && let Some(refined) = refine_quad_side_offsets_from_gray(quad, gray, width, height)
            && refined.corners != quad.corners
        {
            push_unique_quad_variant(dst, refined, width, height, max_variants);
        }
        if dst.items.len() >= max_variants {
            break;
        }
        if matches!(
            mode,
            FailedQuadEdgeRefineMode::Local | FailedQuadEdgeRefineMode::Both
        ) && let Some(refined) = refine_quad_corners_local_from_gray_with_config(
            quad,
            gray,
            width,
            height,
            failed_quad_edge_refine_local_search_px(),
            failed_quad_edge_refine_local_min_gain(),
        ) && refined.corners != quad.corners
        {
            push_unique_quad_variant(dst, refined, width, height, max_variants);
        }
    }
    dst.items.len().saturating_sub(start_len)
}

fn append_failed_quad_extra_perspective_probe_variants(
    source: &ArucoQuads,
    width: usize,
    height: usize,
    max_variants: usize,
    dst: &mut ArucoQuads,
) -> usize {
    let start_len = dst.items.len();
    if source.items.is_empty() || start_len >= max_variants {
        return 0;
    }

    for &(scale_x100, dx, dy) in FAILED_QUAD_EXTRA_PERSPECTIVE_PROBES {
        for &quad in source.items.iter() {
            if dst.items.len() >= max_variants {
                return dst.items.len().saturating_sub(start_len);
            }
            let candidate = scale_translate_quad_about_center(quad, scale_x100, dx, dy);
            push_unique_quad_variant(dst, candidate, width, height, max_variants);
        }
    }

    dst.items.len().saturating_sub(start_len)
}

#[allow(clippy::too_many_arguments)]
fn append_failed_quad_fine_search_variants(
    source: &ArucoQuads,
    gray: &[u8],
    width: usize,
    height: usize,
    max_variants: usize,
    min_delta: i16,
    min_range: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
    dst: &mut ArucoQuads,
) -> usize {
    let start_len = dst.items.len();
    if source.items.is_empty() || gray.len() < width.saturating_mul(height) {
        return 0;
    }

    for &scale_x100 in FAILED_QUAD_FINE_SCALES_X100 {
        for &(dx, dy) in FAILED_QUAD_FINE_OFFSETS {
            for &quad in source.items.iter() {
                if dst.items.len().saturating_sub(start_len) >= max_variants {
                    return dst.items.len().saturating_sub(start_len);
                }
                let candidate = scale_translate_quad_about_center(quad, scale_x100, dx, dy);
                if predecode_quad_grid_pregate_passes(
                    gray,
                    width,
                    height,
                    candidate,
                    min_delta,
                    min_range,
                    false,
                    -1,
                    dictionary_key_bits16,
                    dictionary_min_hamming16,
                ) {
                    push_unique_quad_variant(dst, candidate, width, height, usize::MAX);
                }
            }
        }
    }

    dst.items.len().saturating_sub(start_len)
}

fn scale_translate_quad_about_center(
    quad: ArucoQuad,
    scale_x100: i32,
    dx: i32,
    dy: i32,
) -> ArucoQuad {
    let mut cx4 = 0i32;
    let mut cy4 = 0i32;
    for corner in quad.corners {
        cx4 += corner.x;
        cy4 += corner.y;
    }
    let corners = quad.corners.map(|point| {
        let x4 = cx4 + (point.x.saturating_mul(4).saturating_sub(cx4)) * scale_x100 / 100;
        let y4 = cy4 + (point.y.saturating_mul(4).saturating_sub(cy4)) * scale_x100 / 100;
        PointI {
            x: ((x4 + 2) / 4).saturating_add(dx),
            y: ((y4 + 2) / 4).saturating_add(dy),
        }
    });
    ArucoQuad { corners }
}

#[derive(Clone, Copy)]
struct QuadBoundsI {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    area: i32,
}

fn append_adjacent_quad_merge_candidates(
    quads: &mut ArucoQuads,
    width: usize,
    height: usize,
    max_added: usize,
) -> usize {
    let original_len = quads.items.len();
    if original_len < 2 || max_added == 0 {
        return 0;
    }
    let bounds: Vec<QuadBoundsI> = quads
        .items
        .iter()
        .take(original_len)
        .map(|quad| quad_bounds_i(*quad))
        .collect();
    let mut parent: Vec<usize> = (0..original_len).collect();
    let mut drop_child = vec![false; original_len];
    for i in 0..original_len {
        for j in (i + 1)..original_len {
            if quad_bounds_should_merge(bounds[i], bounds[j]) {
                union_indices(&mut parent, i, j);
            }
        }
    }

    let mut added = 0usize;
    for i in 0..original_len {
        if find_index(&mut parent, i) != i {
            continue;
        }
        let mut count = 0usize;
        let mut x0 = i32::MAX;
        let mut y0 = i32::MAX;
        let mut x1 = i32::MIN;
        let mut y1 = i32::MIN;
        let mut sum_area = 0i32;
        for j in 0..original_len {
            if find_index(&mut parent, j) != i {
                continue;
            }
            let b = bounds[j];
            count += 1;
            x0 = x0.min(b.x0);
            y0 = y0.min(b.y0);
            x1 = x1.max(b.x1);
            y1 = y1.max(b.y1);
            sum_area = sum_area.saturating_add(b.area);
        }
        if !(2..=8).contains(&count) {
            continue;
        }
        let w = x1.saturating_sub(x0).max(1);
        let h = y1.saturating_sub(y0).max(1);
        let union_area = w.saturating_mul(h).max(1);
        if union_area < 900 || w.max(h).saturating_mul(100) > w.min(h).saturating_mul(240) {
            continue;
        }
        if sum_area.saturating_mul(100) < union_area.saturating_mul(20) {
            continue;
        }
        let before = quads.items.len();
        let merged = if adjacent_quad_merge_minrect_enabled() {
            let mut points = Vec::with_capacity(count.saturating_mul(4));
            for j in 0..original_len {
                if find_index(&mut parent, j) != i {
                    continue;
                }
                points.extend(
                    quads.items[j]
                        .corners
                        .iter()
                        .map(|point| (point.x as f32, point.y as f32)),
                );
            }
            min_area_rect_for_points_f32(points.as_slice())
                .map(points_to_quad)
                .unwrap_or(ArucoQuad {
                    corners: point_quad_i_from_bounds(x0, y0, x1, y1),
                })
        } else {
            ArucoQuad {
                corners: point_quad_i_from_bounds(x0, y0, x1, y1),
            }
        };
        push_unique_quad_variant(
            quads,
            merged,
            width,
            height,
            original_len.saturating_add(max_added),
        );
        if quads.items.len() != before {
            for j in 0..original_len {
                if find_index(&mut parent, j) == i {
                    drop_child[j] = true;
                }
            }
            added += 1;
            if added >= max_added {
                break;
            }
        }
    }
    if added > 0 && adjacent_quad_merge_drop_children_enabled() {
        let appended: Vec<ArucoQuad> = quads.items[original_len..].to_vec();
        let mut merged_items = Vec::with_capacity(
            original_len
                .saturating_sub(drop_child.iter().filter(|drop| **drop).count())
                .saturating_add(appended.len()),
        );
        for (index, quad) in quads.items.iter().take(original_len).copied().enumerate() {
            if !drop_child[index] {
                merged_items.push(quad);
            }
        }
        merged_items.extend(appended);
        quads.items = merged_items;
    }
    added
}

fn quad_bounds_i(quad: ArucoQuad) -> QuadBoundsI {
    let mut x0 = i32::MAX;
    let mut y0 = i32::MAX;
    let mut x1 = i32::MIN;
    let mut y1 = i32::MIN;
    for point in quad.corners {
        x0 = x0.min(point.x);
        y0 = y0.min(point.y);
        x1 = x1.max(point.x);
        y1 = y1.max(point.y);
    }
    let w = x1.saturating_sub(x0).max(1);
    let h = y1.saturating_sub(y0).max(1);
    QuadBoundsI {
        x0,
        y0,
        x1,
        y1,
        area: w.saturating_mul(h),
    }
}

fn snap_detections_to_source_quads_if_enabled(
    source_frame: &FrameLease,
    detections: &mut crate::ArucoDetections,
    source_quads: &ArucoQuads,
    width: usize,
    height: usize,
) -> usize {
    if !source_quad_snap_enabled() || detections.items.is_empty() || source_quads.items.is_empty() {
        return 0;
    }

    let max_center = source_quad_snap_max_center_px();
    let max_center_dist2 = i64::from(max_center).saturating_mul(i64::from(max_center));
    let min_bbox_iou = source_quad_snap_min_bbox_iou_x1000();
    let min_area_ratio = source_quad_snap_min_area_ratio_x1000();
    let max_area_ratio = source_quad_snap_max_area_ratio_x1000().max(min_area_ratio);
    let min_side_ratio = source_quad_snap_min_side_ratio_x100();
    let min_border_gain = source_quad_snap_min_border_gain();
    let luma_source = (min_border_gain > 0.0)
        .then(|| luma_source(source_frame, LumaPolicy::PreferNative).ok())
        .flatten();
    let luma_rows = luma_source.as_ref().and_then(|source| source.rows().ok());
    let gray_rows = luma_rows.as_ref().and_then(|rows| {
        if rows.width() != width || rows.len() != height {
            return None;
        }
        rows.contiguous_data()
            .filter(|gray| gray.len() >= width.saturating_mul(height))
    });

    let mut changed = 0usize;
    for detection in &mut detections.items {
        let current = detection.quad;
        if min_side_ratio > 0 && quad_side_ratio_x100(current) < min_side_ratio {
            continue;
        }
        let current_center = quad_center_i4(current);
        let current_area = quad_area_x2_abs(current).max(1);
        let current_bounds = quad_bounds_i(current);
        let current_border =
            gray_rows.and_then(|gray| quad_border_score(current, gray, width, height));
        let mut best_quad = None::<ArucoQuad>;
        let mut best_score = f32::INFINITY;

        for &candidate in source_quads.items.iter() {
            let candidate_center = quad_center_i4(candidate);
            let dx4 = candidate_center.0.saturating_sub(current_center.0);
            let dy4 = candidate_center.1.saturating_sub(current_center.1);
            let center_dist2 = dx4
                .saturating_mul(dx4)
                .saturating_add(dy4.saturating_mul(dy4))
                / 16;
            if center_dist2 > max_center_dist2 {
                continue;
            }

            let candidate_area = quad_area_x2_abs(candidate).max(1);
            let ratio_x1000 = if candidate_area >= current_area {
                candidate_area.saturating_mul(1000) / current_area
            } else {
                current_area.saturating_mul(1000) / candidate_area
            };
            if ratio_x1000 < min_area_ratio || ratio_x1000 > max_area_ratio {
                continue;
            }

            let bbox_iou = quad_bounds_iou_x1000(current_bounds, quad_bounds_i(candidate));
            if bbox_iou < min_bbox_iou {
                continue;
            }

            let mut evidence_gain = 0.0f32;
            if min_border_gain > 0.0
                && let (Some(gray), Some(current_border)) = (gray_rows, current_border)
            {
                let Some(candidate_border) = quad_border_score(candidate, gray, width, height)
                else {
                    continue;
                };
                evidence_gain = candidate_border - current_border;
                if evidence_gain < min_border_gain {
                    continue;
                }
            }

            let score = center_dist2 as f32 * 1000.0 + (ratio_x1000 - 1000).abs() as f32 * 64.0
                - bbox_iou as f32 * 2.0
                - evidence_gain * 48.0;
            if score < best_score {
                best_score = score;
                best_quad = Some(candidate);
            }
        }

        if let Some(candidate) = best_quad {
            let snapped = reorder_quad_corners_to_match(candidate, current);
            if snapped.corners != current.corners {
                detection.quad = snapped;
                changed += 1;
            }
        }
    }

    changed
}

fn quad_center_i4(quad: ArucoQuad) -> (i64, i64) {
    let mut x4 = 0i64;
    let mut y4 = 0i64;
    for point in quad.corners {
        x4 = x4.saturating_add(i64::from(point.x));
        y4 = y4.saturating_add(i64::from(point.y));
    }
    (x4, y4)
}

fn quad_bounds_iou_x1000(a: QuadBoundsI, b: QuadBoundsI) -> i32 {
    let x_overlap = a.x1.min(b.x1).saturating_sub(a.x0.max(b.x0)).max(0);
    let y_overlap = a.y1.min(b.y1).saturating_sub(a.y0.max(b.y0)).max(0);
    let inter = x_overlap.saturating_mul(y_overlap);
    if inter <= 0 {
        return 0;
    }
    let union = a.area.saturating_add(b.area).saturating_sub(inter).max(1);
    inter.saturating_mul(1000) / union
}

fn reorder_quad_corners_to_match(candidate: ArucoQuad, reference: ArucoQuad) -> ArucoQuad {
    let forward = candidate.corners;
    let reverse = [
        candidate.corners[0],
        candidate.corners[3],
        candidate.corners[2],
        candidate.corners[1],
    ];
    let mut best = forward;
    let mut best_score = i64::MAX;
    for corners in [forward, reverse] {
        for shift in 0..4 {
            let ordered = [
                corners[shift],
                corners[(shift + 1) & 3],
                corners[(shift + 2) & 3],
                corners[(shift + 3) & 3],
            ];
            let score = ordered
                .iter()
                .zip(reference.corners.iter())
                .map(|(left, right)| {
                    let dx = i64::from(left.x).saturating_sub(i64::from(right.x));
                    let dy = i64::from(left.y).saturating_sub(i64::from(right.y));
                    dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy))
                })
                .sum();
            if score < best_score {
                best_score = score;
                best = ordered;
            }
        }
    }
    ArucoQuad { corners: best }
}

fn quad_bounds_should_merge(a: QuadBoundsI, b: QuadBoundsI) -> bool {
    let aw = a.x1.saturating_sub(a.x0).max(1);
    let ah = a.y1.saturating_sub(a.y0).max(1);
    let bw = b.x1.saturating_sub(b.x0).max(1);
    let bh = b.y1.saturating_sub(b.y0).max(1);
    let x_overlap = a.x1.min(b.x1).saturating_sub(a.x0.max(b.x0)).max(0);
    let y_overlap = a.y1.min(b.y1).saturating_sub(a.y0.max(b.y0)).max(0);
    let x_gap = a.x0.max(b.x0).saturating_sub(a.x1.min(b.x1)).max(0);
    let y_gap = a.y0.max(b.y0).saturating_sub(a.y1.min(b.y1)).max(0);

    let min_h = ah.min(bh);
    let min_w = aw.min(bw);
    let horizontal = y_overlap.saturating_mul(100) >= min_h.saturating_mul(40)
        && x_gap <= 4.max(min_w.saturating_mul(45) / 100)
        && y_gap <= 2;
    let vertical = x_overlap.saturating_mul(100) >= min_w.saturating_mul(40)
        && y_gap <= 4.max(min_w.saturating_mul(35) / 100)
        && x_gap <= 2;
    horizontal || vertical
}

fn find_index(parent: &mut [usize], index: usize) -> usize {
    let parent_index = parent[index];
    if parent_index == index {
        return index;
    }
    let root = find_index(parent, parent_index);
    parent[index] = root;
    root
}

fn union_indices(parent: &mut [usize], a: usize, b: usize) {
    let ra = find_index(parent, a);
    let rb = find_index(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}

fn direct_experiment_threshold_params() -> (u8, u8) {
    let (default_threshold, default_min_range) =
        TRACE_MASK_MODE.fastedge_params().unwrap_or((5, 10));
    let threshold = std::env::var("FASTEDGE_DIRECT_THRESHOLD")
        .ok()
        .and_then(|value| value.parse::<u8>().ok())
        .unwrap_or(default_threshold);
    let min_range = std::env::var("FASTEDGE_DIRECT_MIN_RANGE")
        .ok()
        .and_then(|value| value.parse::<u8>().ok())
        .unwrap_or(default_min_range);
    (threshold, min_range)
}

fn update_extrema_point(
    point: PointI,
    min_sum: &mut i32,
    max_sum: &mut i32,
    min_diff: &mut i32,
    max_diff: &mut i32,
    min_sum_point: &mut PointI,
    max_sum_point: &mut PointI,
    min_diff_point: &mut PointI,
    max_diff_point: &mut PointI,
) {
    let sum = point.x.saturating_add(point.y);
    let diff = point.x.saturating_sub(point.y);
    if sum < *min_sum {
        *min_sum = sum;
        *min_sum_point = point;
    }
    if sum > *max_sum {
        *max_sum = sum;
        *max_sum_point = point;
    }
    if diff < *min_diff {
        *min_diff = diff;
        *min_diff_point = point;
    }
    if diff > *max_diff {
        *max_diff = diff;
        *max_diff_point = point;
    }
}

fn append_experimental_active_cell_component_quads(
    frame: &Frame,
    scratch: &mut Scratch,
    dst: &mut ArucoQuads,
) {
    dst.items.clear();
    let width = frame.width;
    let height = frame.height;
    if width == 0 || height == 0 {
        return;
    }
    let (threshold, min_range) = direct_experiment_threshold_params();
    let shift = crate::roi_frontend_env::MASK_TILE / 2;
    let cells_x = width.div_ceil(shift);
    let cells_y = height.div_ceil(shift);
    if cells_x == 0 || cells_y == 0 {
        return;
    }
    eidos_mask::TraceFastCellGridActiveCellRunCleaner::new(
        eidos_mask::TraceFastCellGridActiveCellRunCleanConfig {
            mask_tile: crate::roi_frontend_env::MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels: 1,
        },
    )
    .expect("valid active-cell component quad source config")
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
    let _ = eidos_mask::FastCellGridActiveCellComponentCleaner::new(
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
            cell_area: shift.saturating_mul(shift),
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
    );

    let labels = scratch.trace_sparse_rowspan_component_parent.len();
    if labels == 0 {
        return;
    }
    scratch.trace_min_sum.clear();
    scratch.trace_max_sum.clear();
    scratch.trace_min_diff.clear();
    scratch.trace_max_diff.clear();
    scratch.trace_min_sum.resize(labels, i32::MAX);
    scratch.trace_max_sum.resize(labels, i32::MIN);
    scratch.trace_min_diff.resize(labels, i32::MAX);
    scratch.trace_max_diff.resize(labels, i32::MIN);
    scratch.trace_min_sum_point.clear();
    scratch.trace_max_sum_point.clear();
    scratch.trace_min_diff_point.clear();
    scratch.trace_max_diff_point.clear();
    scratch
        .trace_min_sum_point
        .resize(labels, PointI { x: 0, y: 0 });
    scratch
        .trace_max_sum_point
        .resize(labels, PointI { x: 0, y: 0 });
    scratch
        .trace_min_diff_point
        .resize(labels, PointI { x: 0, y: 0 });
    scratch
        .trace_max_diff_point
        .resize(labels, PointI { x: 0, y: 0 });

    for run in scratch.trace_sparse_rowspan_component_runs.iter().copied() {
        let root = run.label as usize;
        if root >= labels {
            continue;
        }
        let x0 = (run.x0 as usize).saturating_mul(shift).min(width) as i32;
        let x1 = (run.x1 as usize).saturating_mul(shift).min(width) as i32;
        let y0 = (run.y as usize).saturating_mul(shift).min(height) as i32;
        let y1 = (run.y as usize)
            .saturating_add(1)
            .saturating_mul(shift)
            .min(height) as i32;
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        for point in [
            PointI { x: x0, y: y0 },
            PointI { x: x1, y: y0 },
            PointI { x: x1, y: y1 },
            PointI { x: x0, y: y1 },
        ] {
            update_extrema_point(
                point,
                &mut scratch.trace_min_sum[root],
                &mut scratch.trace_max_sum[root],
                &mut scratch.trace_min_diff[root],
                &mut scratch.trace_max_diff[root],
                &mut scratch.trace_min_sum_point[root],
                &mut scratch.trace_max_sum_point[root],
                &mut scratch.trace_min_diff_point[root],
                &mut scratch.trace_max_diff_point[root],
            );
        }
    }

    let frame_area = width.saturating_mul(height).max(1);
    let max_area_x1000 = experimental_grid_box_predecode_max_area_x1000();
    for root in scratch
        .trace_sparse_rowspan_component_touched_roots
        .iter()
        .copied()
    {
        if root >= labels
            || scratch
                .trace_sparse_rowspan_component_pixels
                .get(root)
                .copied()
                .unwrap_or(0)
                < 64
        {
            continue;
        }
        let x0 = scratch.trace_sparse_rowspan_component_x0[root]
            .saturating_mul(shift)
            .min(width);
        let y0 = scratch.trace_sparse_rowspan_component_y0[root]
            .saturating_mul(shift)
            .min(height);
        let x1 = scratch.trace_sparse_rowspan_component_x1[root]
            .saturating_mul(shift)
            .min(width);
        let y1 = scratch.trace_sparse_rowspan_component_y1[root]
            .saturating_mul(shift)
            .min(height);
        let area = x1.saturating_sub(x0).saturating_mul(y1.saturating_sub(y0));
        if area >= frame_area
            || (max_area_x1000 > 0 && area.saturating_mul(1000) / frame_area > max_area_x1000)
        {
            continue;
        }
        let extrema = ArucoQuad {
            corners: [
                scratch.trace_min_sum_point[root],
                scratch.trace_max_diff_point[root],
                scratch.trace_max_sum_point[root],
                scratch.trace_min_diff_point[root],
            ],
        };
        dst.items.push(extrema);
        let bbox = ArucoQuad {
            corners: point_quad_i_from_bounds(x0 as i32, y0 as i32, x1 as i32, y1 as i32),
        };
        dst.items.push(bbox);
    }
}

fn point_key(point: PointI) -> (i32, i32) {
    (point.x, point.y)
}

fn candidate_quad_to_aruco_quad(candidate: eidos_contour::QuadCandidate) -> ArucoQuad {
    ArucoQuad {
        corners: candidate.quad.corners.map(|point| PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        }),
    }
}

fn best_ordered_boundary_chain(segments: &[(PointI, PointI)], dst: &mut Vec<PointI>) -> bool {
    dst.clear();
    if segments.len() < 4 {
        return false;
    }

    let mut next = HashMap::<(i32, i32), usize>::with_capacity(segments.len());
    for (index, (start, _)) in segments.iter().copied().enumerate() {
        next.entry(point_key(start)).or_insert(index);
    }

    let mut used = vec![false; segments.len()];
    let mut best = Vec::<PointI>::new();
    let mut chain = Vec::<PointI>::new();
    for start_index in 0..segments.len() {
        if used[start_index] {
            continue;
        }
        chain.clear();
        let (start, mut end) = segments[start_index];
        used[start_index] = true;
        chain.push(start);
        chain.push(end);
        while end != start {
            let Some(&next_index) = next.get(&point_key(end)) else {
                break;
            };
            if used[next_index] {
                break;
            }
            let (_, next_end) = segments[next_index];
            used[next_index] = true;
            end = next_end;
            chain.push(end);
        }
        if chain.len() > best.len() {
            best.clear();
            best.extend_from_slice(&chain);
        }
    }

    if best.len() < 4 {
        return false;
    }
    if best.first() == best.last() {
        best.pop();
    }
    dst.extend_from_slice(&best);
    dst.len() >= 4
}

fn append_active_cell_boundary_dp_quad(
    segments: &[(PointI, PointI)],
    width: usize,
    height: usize,
    dst: &mut ArucoQuads,
) {
    let mut chain = Vec::<PointI>::new();
    if !best_ordered_boundary_chain(segments, &mut chain) {
        return;
    }

    let contour = eidos_contour::Contour { points: chain };
    let mut scratch = eidos_contour::DouglasPeuckerQuadScratch::default();
    let config = eidos_contour::DouglasPeuckerConfig {
        epsilon: 1.0,
        closed: true,
        epsilon_policy: eidos_contour::DouglasPeuckerEpsilonPolicy::PerimeterFraction {
            fraction: experimental_active_cell_boundary_dp_fraction(),
            min: 1.0,
        },
    };
    let Some(candidate) =
        eidos_contour::approximate_quad_douglas_peucker(&contour, config, &mut scratch)
    else {
        return;
    };
    push_unique_quad_variant(
        dst,
        candidate_quad_to_aruco_quad(candidate),
        width,
        height,
        usize::MAX,
    );
}

#[allow(clippy::too_many_arguments)]
fn active_cell_cutoff_from_cached_grids(
    scratch: &Scratch,
    cell_x: usize,
    cell_y: usize,
    width: usize,
    height: usize,
    tile: usize,
    threshold: u8,
    min_range: u8,
) -> Option<u8> {
    let shift = tile / 2;
    let tile_cols = width.div_ceil(tile);
    let tile_rows = height.div_ceil(tile);
    let shifted_tile_cols = (width + shift).div_ceil(tile);
    let shifted_tile_rows = (height + shift).div_ceil(tile);
    if tile_cols == 0 || tile_rows == 0 || shifted_tile_cols == 0 || shifted_tile_rows == 0 {
        return None;
    }
    let tile_col = (cell_x / 2).min(tile_cols.saturating_sub(1));
    let tile_row = (cell_y / 2).min(tile_rows.saturating_sub(1));
    let shifted_tile_col = cell_x.div_ceil(2).min(shifted_tile_cols.saturating_sub(1));
    let shifted_tile_row = cell_y.div_ceil(2).min(shifted_tile_rows.saturating_sub(1));
    let tile_index = tile_row.saturating_mul(tile_cols).saturating_add(tile_col);
    let shifted_index = shifted_tile_row
        .saturating_mul(shifted_tile_cols)
        .saturating_add(shifted_tile_col);
    let threshold = u32::from(threshold);
    if scratch.tile_ranges.get(tile_index).copied()? < min_range
        || scratch.shifted_ranges.get(shifted_index).copied()? < min_range
        || scratch.tile_backgrounds.get(tile_index).copied()? < threshold
        || scratch.shifted_backgrounds.get(shifted_index).copied()? < threshold
    {
        return None;
    }
    let cutoff = scratch.tile_backgrounds[tile_index]
        .saturating_sub(threshold)
        .min(scratch.shifted_backgrounds[shifted_index].saturating_sub(threshold))
        .min(u32::from(u8::MAX)) as u8;
    if scratch.tile_mins.get(tile_index).copied()? > cutoff
        || scratch.shifted_mins.get(shifted_index).copied()? > cutoff
    {
        return None;
    }
    Some(cutoff)
}

#[allow(clippy::too_many_arguments)]
fn push_edgelet_scan_x(
    gray: &[u8],
    width: usize,
    height: usize,
    y: usize,
    x_start: isize,
    x_end: isize,
    step: isize,
    cutoff: u8,
    dst: &mut Vec<(f32, f32)>,
) {
    if y >= height || step == 0 {
        return;
    }
    let row = y.saturating_mul(width);
    let mut previous_x = x_start;
    let mut previous_dark = false;
    let mut have_previous = false;
    let mut x = x_start;
    loop {
        if x >= 0 && (x as usize) < width {
            let dark = gray[row + x as usize] <= cutoff;
            if dark {
                let edge_x = if have_previous && !previous_dark {
                    (previous_x as f32 + x as f32) * 0.5
                } else {
                    x as f32
                };
                dst.push((edge_x, y as f32));
                return;
            }
            previous_x = x;
            previous_dark = dark;
            have_previous = true;
        }
        if x == x_end {
            break;
        }
        let next = x.saturating_add(step);
        if (step > 0 && next > x_end) || (step < 0 && next < x_end) {
            x = x_end;
        } else {
            x = next;
        }
    }
}

fn push_edgelet_scan_y(
    gray: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y_start: isize,
    y_end: isize,
    step: isize,
    cutoff: u8,
    dst: &mut Vec<(f32, f32)>,
) {
    if x >= width || step == 0 {
        return;
    }
    let mut previous_y = y_start;
    let mut previous_dark = false;
    let mut have_previous = false;
    let mut y = y_start;
    loop {
        if y >= 0 && (y as usize) < height {
            let dark = gray[y as usize * width + x] <= cutoff;
            if dark {
                let edge_y = if have_previous && !previous_dark {
                    (previous_y as f32 + y as f32) * 0.5
                } else {
                    y as f32
                };
                dst.push((x as f32, edge_y));
                return;
            }
            previous_y = y;
            previous_dark = dark;
            have_previous = true;
        }
        if y == y_end {
            break;
        }
        let next = y.saturating_add(step);
        if (step > 0 && next > y_end) || (step < 0 && next < y_end) {
            y = y_end;
        } else {
            y = next;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_component_bbox_edgelet_points(
    gray: &[u8],
    width: usize,
    height: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    cutoff: u8,
    pad: usize,
    step: usize,
    side_points: &mut [Vec<(f32, f32)>; 4],
) {
    if x1 <= x0 || y1 <= y0 || width == 0 || height == 0 {
        return;
    }
    let x_start = x0.saturating_sub(pad);
    let y_start = y0.saturating_sub(pad);
    let x_end = x1.saturating_add(pad).min(width);
    let y_end = y1.saturating_add(pad).min(height);
    if x_end <= x_start || y_end <= y_start {
        return;
    }

    let step = step.max(1);
    let mut y = y_start.saturating_add(step / 2);
    while y < y_end {
        push_edgelet_scan_x(
            gray,
            width,
            height,
            y,
            x_start as isize,
            x_end.saturating_sub(1) as isize,
            1,
            cutoff,
            &mut side_points[3],
        );
        push_edgelet_scan_x(
            gray,
            width,
            height,
            y,
            x_end.saturating_sub(1) as isize,
            x_start as isize,
            -1,
            cutoff,
            &mut side_points[1],
        );
        y = y.saturating_add(step);
    }

    let mut x = x_start.saturating_add(step / 2);
    while x < x_end {
        push_edgelet_scan_y(
            gray,
            width,
            height,
            x,
            y_start as isize,
            y_end.saturating_sub(1) as isize,
            1,
            cutoff,
            &mut side_points[0],
        );
        push_edgelet_scan_y(
            gray,
            width,
            height,
            x,
            y_end.saturating_sub(1) as isize,
            y_start as isize,
            -1,
            cutoff,
            &mut side_points[2],
        );
        x = x.saturating_add(step);
    }
}

fn fit_edgelet_line_robust(points: &[(f32, f32)]) -> Option<eidos_geometry::FitLineF> {
    let line = eidos_geometry::fit_line_pca_f32(points)?;
    if points.len() < 8 {
        return Some(line);
    }

    let nx = -line.dir.y;
    let ny = line.dir.x;
    let mut mean = 0.0f32;
    for point in points {
        mean += ((point.0 - line.point.x) * nx + (point.1 - line.point.y) * ny).abs();
    }
    mean /= points.len() as f32;

    let mut variance = 0.0f32;
    for point in points {
        let distance = ((point.0 - line.point.x) * nx + (point.1 - line.point.y) * ny).abs();
        let delta = distance - mean;
        variance += delta * delta;
    }
    variance /= points.len() as f32;
    let threshold = (mean + variance.sqrt() * 1.5).max(1.75);

    let mut trimmed = Vec::<(f32, f32)>::with_capacity(points.len());
    for point in points {
        let distance = ((point.0 - line.point.x) * nx + (point.1 - line.point.y) * ny).abs();
        if distance <= threshold {
            trimmed.push(*point);
        }
    }
    if trimmed.len() >= 4 && trimmed.len() < points.len() {
        eidos_geometry::fit_line_pca_f32(trimmed.as_slice()).or(Some(line))
    } else {
        Some(line)
    }
}

fn push_scaled_quad_variant(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    scale_x100: i32,
    width: usize,
    height: usize,
) {
    if scale_x100 == 100 {
        push_unique_quad_variant(dst, quad, width, height, usize::MAX);
        return;
    }
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    for point in quad.corners {
        cx += point.x as f32;
        cy += point.y as f32;
    }
    cx *= 0.25;
    cy *= 0.25;
    let scale = scale_x100 as f32 / 100.0;
    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for (dst_point, src_point) in corners.iter_mut().zip(quad.corners.iter()) {
        dst_point.x = (cx + (src_point.x as f32 - cx) * scale).round() as i32;
        dst_point.y = (cy + (src_point.y as f32 - cy) * scale).round() as i32;
    }
    push_unique_quad_variant(dst, ArucoQuad { corners }, width, height, usize::MAX);
}

fn push_axis_quad_from_edgelet_sides(
    side_points: &[Vec<(f32, f32)>; 4],
    width: usize,
    height: usize,
    dst: &mut ArucoQuads,
) {
    let min_points = experimental_active_cell_edgelet_min_side_points();
    if side_points[0].len() < min_points
        || side_points[1].len() < min_points
        || side_points[2].len() < min_points
        || side_points[3].len() < min_points
    {
        return;
    }
    let average_x = |points: &[(f32, f32)]| -> f32 {
        points.iter().map(|point| point.0).sum::<f32>() / points.len() as f32
    };
    let average_y = |points: &[(f32, f32)]| -> f32 {
        points.iter().map(|point| point.1).sum::<f32>() / points.len() as f32
    };
    let left = average_x(side_points[3].as_slice()).round() as i32;
    let right = average_x(side_points[1].as_slice()).round() as i32;
    let top = average_y(side_points[0].as_slice()).round() as i32;
    let bottom = average_y(side_points[2].as_slice()).round() as i32;
    if right.saturating_sub(left) < 4 || bottom.saturating_sub(top) < 4 {
        return;
    }
    push_unique_quad_variant(
        dst,
        ArucoQuad {
            corners: point_quad_i_from_bounds(left, top, right, bottom),
        },
        width,
        height,
        usize::MAX,
    );
}

fn push_min_rect_quad_from_edgelet_points(
    side_points: &[Vec<(f32, f32)>; 4],
    width: usize,
    height: usize,
    dst: &mut ArucoQuads,
) {
    let point_count = side_points.iter().map(Vec::len).sum();
    if point_count < 8 {
        return;
    }
    let mut points = Vec::<(f32, f32)>::with_capacity(point_count);
    for side in side_points {
        points.extend_from_slice(side.as_slice());
    }
    let Some(rect) = min_area_rect_for_points_f32(points.as_slice()) else {
        return;
    };
    push_unique_quad_variant(dst, points_to_quad(rect), width, height, usize::MAX);
}

fn append_active_cell_edgelet_quads(
    side_points: &[Vec<(f32, f32)>; 4],
    bbox: [PointI; 4],
    width: usize,
    height: usize,
    dst: &mut ArucoQuads,
) {
    let mut lines = [eidos_geometry::FitLineF::default(); 4];
    let min_points = experimental_active_cell_edgelet_min_side_points();
    for side in 0..4 {
        if side_points[side].len() < min_points {
            if experimental_active_cell_edgelet_rich_enabled() {
                push_min_rect_quad_from_edgelet_points(side_points, width, height, dst);
                push_axis_quad_from_edgelet_sides(side_points, width, height, dst);
            }
            return;
        }
        let Some(line) = fit_edgelet_line_robust(side_points[side].as_slice()) else {
            return;
        };
        lines[side] = line;
    }

    let mut scratch = eidos_geometry::PointQuadIFromFitLinesCleanScratch::default();
    let (Some(corners), _) = eidos_geometry::PointQuadIFromFitLinesCleaner::find_corners(
        eidos_geometry::PointQuadIFromFitLinesCleanArgs {
            original: bbox,
            lines,
            frame_width: width,
            frame_height: height,
        },
        eidos_geometry::PointQuadIFromFitLinesCleanConfig {
            frame_slop: 8.0,
            min_area2_abs: 32,
            max_corner_move: width.max(height) as f32,
        },
        &mut scratch,
    ) else {
        if experimental_active_cell_edgelet_rich_enabled() {
            push_min_rect_quad_from_edgelet_points(side_points, width, height, dst);
            push_axis_quad_from_edgelet_sides(side_points, width, height, dst);
        }
        return;
    };
    let quad = ArucoQuad { corners };
    push_unique_quad_variant(dst, quad, width, height, usize::MAX);
    if experimental_active_cell_edgelet_rich_enabled() {
        for scale_x100 in [94, 98, 102, 106] {
            push_scaled_quad_variant(dst, quad, scale_x100, width, height);
        }
        push_min_rect_quad_from_edgelet_points(side_points, width, height, dst);
        push_axis_quad_from_edgelet_sides(side_points, width, height, dst);
    }
}

fn append_experimental_active_cell_boundary_quads(
    frame: &Frame,
    scratch: &mut Scratch,
    dst: &mut ArucoQuads,
) {
    dst.items.clear();
    let width = frame.width;
    let height = frame.height;
    if width == 0 || height == 0 {
        return;
    }

    let (threshold, min_range) = direct_experiment_threshold_params();
    let shift = crate::roi_frontend_env::MASK_TILE / 2;
    let cells_x = width.div_ceil(shift);
    let cells_y = height.div_ceil(shift);
    if cells_x == 0 || cells_y == 0 {
        return;
    }

    eidos_mask::TraceFastCellGridActiveCellRunCleaner::new(
        eidos_mask::TraceFastCellGridActiveCellRunCleanConfig {
            mask_tile: crate::roi_frontend_env::MASK_TILE,
            threshold,
            min_range,
            min_dark_pixels: 1,
        },
    )
    .expect("valid active-cell boundary quad source config")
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
    let _ = eidos_mask::FastCellGridActiveCellComponentCleaner::new(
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
            cell_area: shift.saturating_mul(shift),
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
    );

    let labels = scratch.trace_sparse_rowspan_component_parent.len();
    if labels == 0 {
        return;
    }

    let empty = usize::MAX;
    let mut cell_roots = vec![empty; cells_x.saturating_mul(cells_y)];
    for run in scratch.trace_sparse_rowspan_component_runs.iter().copied() {
        let root = run.label as usize;
        if root >= labels {
            continue;
        }
        let y = run.y as usize;
        if y >= cells_y {
            continue;
        }
        let x0 = (run.x0 as usize).min(cells_x);
        let x1 = (run.x1 as usize).min(cells_x);
        for x in x0..x1 {
            cell_roots[y * cells_x + x] = root;
        }
    }

    let mut boundary_points = Vec::<Vec<(f32, f32)>>::new();
    boundary_points.resize_with(labels, Vec::new);
    let use_dp = experimental_active_cell_boundary_dp_enabled();
    let use_edgelets = experimental_active_cell_edgelet_quads_enabled();
    let mut boundary_segments = if use_dp {
        let mut segments = Vec::<Vec<(PointI, PointI)>>::new();
        segments.resize_with(labels, Vec::new);
        Some(segments)
    } else {
        None
    };
    let mut edgelet_side_points = if use_edgelets {
        let mut points = Vec::<[Vec<(f32, f32)>; 4]>::new();
        points.resize_with(labels, || std::array::from_fn(|_| Vec::new()));
        Some(points)
    } else {
        None
    };
    let mut edgelet_cutoff_sum = if use_edgelets {
        vec![0u32; labels]
    } else {
        Vec::new()
    };
    let mut edgelet_cutoff_count = if use_edgelets {
        vec![0u32; labels]
    } else {
        Vec::new()
    };
    for run in scratch.trace_sparse_rowspan_component_runs.iter().copied() {
        let root = run.label as usize;
        if root >= labels {
            continue;
        }
        let y = run.y as usize;
        if y >= cells_y {
            continue;
        }
        let x0 = (run.x0 as usize).min(cells_x);
        let x1 = (run.x1 as usize).min(cells_x);
        for x in x0..x1 {
            let cell_px0 = x.saturating_mul(shift).min(width);
            let cell_px1 = x.saturating_add(1).saturating_mul(shift).min(width);
            let cell_py0 = y.saturating_mul(shift).min(height);
            let cell_py1 = y.saturating_add(1).saturating_mul(shift).min(height);
            let px0 = cell_px0 as f32;
            let px1 = cell_px1 as f32;
            let py0 = cell_py0 as f32;
            let py1 = cell_py1 as f32;
            if px0 >= px1 || py0 >= py1 {
                continue;
            }
            let row = y * cells_x;
            let left_open = x == 0 || cell_roots[row + x - 1] != root;
            let right_open = x + 1 >= cells_x || cell_roots[row + x + 1] != root;
            let top_open = y == 0 || cell_roots[(y - 1) * cells_x + x] != root;
            let bottom_open = y + 1 >= cells_y || cell_roots[(y + 1) * cells_x + x] != root;
            let points = &mut boundary_points[root];
            let cutoff = if use_edgelets {
                active_cell_cutoff_from_cached_grids(
                    scratch,
                    x,
                    y,
                    width,
                    height,
                    crate::roi_frontend_env::MASK_TILE,
                    threshold,
                    min_range,
                )
            } else {
                None
            };
            if let Some(cutoff) = cutoff {
                edgelet_cutoff_sum[root] = edgelet_cutoff_sum[root].saturating_add(cutoff as u32);
                edgelet_cutoff_count[root] = edgelet_cutoff_count[root].saturating_add(1);
            }
            if left_open {
                let mid = (py0 + py1) * 0.5;
                points.extend([(px0, py0), (px0, mid), (px0, py1)]);
                if let Some(segments) = boundary_segments.as_mut() {
                    segments[root].push((
                        PointI {
                            x: px0 as i32,
                            y: py1 as i32,
                        },
                        PointI {
                            x: px0 as i32,
                            y: py0 as i32,
                        },
                    ));
                }
                if let (Some(cutoff), Some(side_points)) = (cutoff, edgelet_side_points.as_mut()) {
                    let y_step = 4usize;
                    let mut sy = cell_py0.saturating_add(2);
                    while sy < cell_py1 {
                        push_edgelet_scan_x(
                            frame.gray.as_ref(),
                            width,
                            height,
                            sy,
                            cell_px0 as isize - 4,
                            cell_px1.saturating_sub(1) as isize,
                            1,
                            cutoff,
                            &mut side_points[root][3],
                        );
                        sy = sy.saturating_add(y_step);
                    }
                }
            }
            if right_open {
                let mid = (py0 + py1) * 0.5;
                points.extend([(px1, py0), (px1, mid), (px1, py1)]);
                if let Some(segments) = boundary_segments.as_mut() {
                    segments[root].push((
                        PointI {
                            x: px1 as i32,
                            y: py0 as i32,
                        },
                        PointI {
                            x: px1 as i32,
                            y: py1 as i32,
                        },
                    ));
                }
                if let (Some(cutoff), Some(side_points)) = (cutoff, edgelet_side_points.as_mut()) {
                    let y_step = 4usize;
                    let mut sy = cell_py0.saturating_add(2);
                    while sy < cell_py1 {
                        push_edgelet_scan_x(
                            frame.gray.as_ref(),
                            width,
                            height,
                            sy,
                            cell_px1 as isize + 3,
                            cell_px0 as isize,
                            -1,
                            cutoff,
                            &mut side_points[root][1],
                        );
                        sy = sy.saturating_add(y_step);
                    }
                }
            }
            if top_open {
                let mid = (px0 + px1) * 0.5;
                points.extend([(px0, py0), (mid, py0), (px1, py0)]);
                if let Some(segments) = boundary_segments.as_mut() {
                    segments[root].push((
                        PointI {
                            x: px0 as i32,
                            y: py0 as i32,
                        },
                        PointI {
                            x: px1 as i32,
                            y: py0 as i32,
                        },
                    ));
                }
                if let (Some(cutoff), Some(side_points)) = (cutoff, edgelet_side_points.as_mut()) {
                    let x_step = 4usize;
                    let mut sx = cell_px0.saturating_add(2);
                    while sx < cell_px1 {
                        push_edgelet_scan_y(
                            frame.gray.as_ref(),
                            width,
                            height,
                            sx,
                            cell_py0 as isize - 4,
                            cell_py1.saturating_sub(1) as isize,
                            1,
                            cutoff,
                            &mut side_points[root][0],
                        );
                        sx = sx.saturating_add(x_step);
                    }
                }
            }
            if bottom_open {
                let mid = (px0 + px1) * 0.5;
                points.extend([(px0, py1), (mid, py1), (px1, py1)]);
                if let Some(segments) = boundary_segments.as_mut() {
                    segments[root].push((
                        PointI {
                            x: px1 as i32,
                            y: py1 as i32,
                        },
                        PointI {
                            x: px0 as i32,
                            y: py1 as i32,
                        },
                    ));
                }
                if let (Some(cutoff), Some(side_points)) = (cutoff, edgelet_side_points.as_mut()) {
                    let x_step = 4usize;
                    let mut sx = cell_px0.saturating_add(2);
                    while sx < cell_px1 {
                        push_edgelet_scan_y(
                            frame.gray.as_ref(),
                            width,
                            height,
                            sx,
                            cell_py1 as isize + 3,
                            cell_py0 as isize,
                            -1,
                            cutoff,
                            &mut side_points[root][2],
                        );
                        sx = sx.saturating_add(x_step);
                    }
                }
            }
        }
    }

    if let Some(side_points) = edgelet_side_points.as_mut() {
        let pad = experimental_active_cell_edgelet_bbox_scan_pad();
        let step = experimental_active_cell_edgelet_scan_step();
        for root in scratch
            .trace_sparse_rowspan_component_touched_roots
            .iter()
            .copied()
        {
            if root >= labels || edgelet_cutoff_count.get(root).copied().unwrap_or(0) == 0 {
                continue;
            }
            let x0 = scratch.trace_sparse_rowspan_component_x0[root]
                .saturating_mul(shift)
                .min(width);
            let y0 = scratch.trace_sparse_rowspan_component_y0[root]
                .saturating_mul(shift)
                .min(height);
            let x1 = scratch.trace_sparse_rowspan_component_x1[root]
                .saturating_mul(shift)
                .min(width);
            let y1 = scratch.trace_sparse_rowspan_component_y1[root]
                .saturating_mul(shift)
                .min(height);
            let cutoff = (edgelet_cutoff_sum[root] / edgelet_cutoff_count[root]).min(255) as u8;
            append_component_bbox_edgelet_points(
                frame.gray.as_ref(),
                width,
                height,
                x0,
                y0,
                x1,
                y1,
                cutoff,
                pad,
                step,
                &mut side_points[root],
            );
        }
    }

    let frame_area = width.saturating_mul(height).max(1);
    let max_area_x1000 = experimental_grid_box_predecode_max_area_x1000();
    let include_bbox = experimental_active_cell_boundary_include_bbox_enabled();
    for root in scratch
        .trace_sparse_rowspan_component_touched_roots
        .iter()
        .copied()
    {
        if root >= labels
            || scratch
                .trace_sparse_rowspan_component_pixels
                .get(root)
                .copied()
                .unwrap_or(0)
                < 64
        {
            continue;
        }
        let points = &boundary_points[root];
        if points.len() < 8 {
            continue;
        }
        let x0 = scratch.trace_sparse_rowspan_component_x0[root]
            .saturating_mul(shift)
            .min(width);
        let y0 = scratch.trace_sparse_rowspan_component_y0[root]
            .saturating_mul(shift)
            .min(height);
        let x1 = scratch.trace_sparse_rowspan_component_x1[root]
            .saturating_mul(shift)
            .min(width);
        let y1 = scratch.trace_sparse_rowspan_component_y1[root]
            .saturating_mul(shift)
            .min(height);
        let area = x1.saturating_sub(x0).saturating_mul(y1.saturating_sub(y0));
        if area >= frame_area
            || (max_area_x1000 > 0 && area.saturating_mul(1000) / frame_area > max_area_x1000)
        {
            continue;
        }
        if include_bbox {
            dst.items.push(ArucoQuad {
                corners: point_quad_i_from_bounds(x0 as i32, y0 as i32, x1 as i32, y1 as i32),
            });
        }
        if let Some(segments) = boundary_segments.as_ref() {
            append_active_cell_boundary_dp_quad(segments[root].as_slice(), width, height, dst);
            continue;
        }
        if let Some(side_points) = edgelet_side_points.as_ref() {
            append_active_cell_edgelet_quads(
                &side_points[root],
                point_quad_i_from_bounds(x0 as i32, y0 as i32, x1 as i32, y1 as i32),
                width,
                height,
                dst,
            );
            continue;
        }
        let Some(rect) = min_area_rect_for_points_f32(points.as_slice()) else {
            continue;
        };
        dst.items.push(points_to_quad(rect));
    }
}

fn append_experimental_grid_box_predecode_quads(
    rois: &[RoiBox],
    width: usize,
    height: usize,
    dst: &mut ArucoQuads,
) {
    dst.items.clear();
    let frame_area = width.saturating_mul(height).max(1);
    let max_area_x1000 = experimental_grid_box_predecode_max_area_x1000();
    for roi in rois.iter().copied() {
        let x0 = roi.x0.min(width);
        let y0 = roi.y0.min(height);
        let x1 = roi.x1.min(width);
        let y1 = roi.y1.min(height);
        let box_w = x1.saturating_sub(x0);
        let box_h = y1.saturating_sub(y0);
        if box_w < 4 || box_h < 4 {
            continue;
        }
        let area = box_w.saturating_mul(box_h);
        if area >= frame_area {
            continue;
        }
        if max_area_x1000 > 0 && area.saturating_mul(1000) / frame_area > max_area_x1000 {
            continue;
        }

        dst.items.push(ArucoQuad {
            corners: point_quad_i_from_bounds(x0 as i32, y0 as i32, x1 as i32, y1 as i32),
        });

        let side = box_w.max(box_h);
        let cx = (x0 + x1) as i32 / 2;
        let cy = (y0 + y1) as i32 / 2;
        for scale_x100 in [90usize, 100, 110] {
            let scaled = side.saturating_mul(scale_x100).saturating_add(50) / 100;
            if scaled < 4 {
                continue;
            }
            let half = (scaled as i32 + 1) / 2;
            let sx0 = (cx - half).max(0);
            let sy0 = (cy - half).max(0);
            let sx1 = (cx + half).min(width as i32);
            let sy1 = (cy + half).min(height as i32);
            if sx1 - sx0 >= 4 && sy1 - sy0 >= 4 {
                dst.items.push(ArucoQuad {
                    corners: point_quad_i_from_bounds(sx0, sy0, sx1, sy1),
                });
            }
        }
    }
}

fn gray_frame(frame: &Frame) -> Result<FrameLease, Box<dyn std::error::Error>> {
    let resolution =
        Resolution::new(frame.width as u32, frame.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    let mut lease = FrameLease::allocate_host_owned(format, 0)?;
    let mut rows = lease.visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        let start = y * frame.width;
        row.data()[..frame.width].copy_from_slice(&frame.gray[start..start + frame.width]);
    });
    Ok(lease)
}

#[allow(clippy::too_many_arguments)]
fn prepare_trace_rois_from_current_components(
    scratch: &mut Scratch,
    frame_width: usize,
    frame_height: usize,
    min_area: usize,
    max_area: usize,
    min_pixels_override: usize,
    split_size: usize,
    split_pad: usize,
    force_enabled: bool,
    dst: &mut Vec<RoiBox>,
) -> bool {
    let roi_config = live_trace_component_roi_config(min_area, max_area, split_pad);
    if !force_enabled && !roi_config.enabled {
        return false;
    }
    let labels = scratch.cc_parent.len();
    if labels == 0
        || scratch.cc_x0.len() < labels
        || scratch.cc_y0.len() < labels
        || scratch.cc_x1.len() < labels
        || scratch.cc_y1.len() < labels
        || scratch.cc_pixels.len() < labels
    {
        return false;
    }

    let hull_config = if trace_current_labeled_config().use_prepared_candidate_roots {
        Some(*trace_current_labeled_config())
    } else {
        None
    };
    let prepare_hull_candidates = hull_config
        .map(|config| {
            config.hull_only
                && !config.skip_hull_dp
                && !config.active_pregate_enabled
                && !config.skip_hull_when_active
                && !config.build_candidate_roots
                && !config.retain_candidate_roots
        })
        .unwrap_or(false);
    let hull_candidate = if prepare_hull_candidates {
        let config = hull_config.expect("hull config exists when candidate preparation is enabled");
        eidos_contour::ComponentTraceRoiHullCandidateCleanConfig {
            enabled: true,
            min_area: config.hull_gate_min_area,
            max_area: config.hull_gate_max_area,
            min_aspect_x100: config.hull_gate_min_aspect_x100,
            max_density_x1000: config.hull_gate_max_density_x1000,
            min_density_x1000: config.hull_gate_min_density_x1000,
        }
    } else {
        eidos_contour::ComponentTraceRoiHullCandidateCleanConfig::default()
    };

    let report = eidos_contour::ComponentTraceRoiPrepareCleaner::new(
        eidos_contour::ComponentTraceRoiPrepareCleanConfig {
            component_min_area: roi_config.min_area,
            component_max_area: roi_config.max_area,
            component_min_pixels: roi_config.min_pixels.max(min_pixels_override),
            component_min_density_x1000: roi_config.min_density_x1000,
            component_max_density_x1000: roi_config.max_density_x1000,
            component_min_overlap_area: roi_config.min_overlap_area,
            component_min_overlap_x1000: roi_config.min_overlap_x1000,
            clip_to_source_roi: roi_config.clip_to_source_roi,
            pad: roi_config.pad,
            prepare: eidos_geometry::HalfOpenBoxPrepareCleanConfig {
                min_area,
                max_area,
                split_size,
                split_pad,
            },
            hull_candidate,
        },
    )
    .prepare_into(
        eidos_contour::ComponentTraceRoiPrepareCleanArgs {
            parent: scratch.cc_parent.as_slice(),
            x0: scratch.cc_x0.as_slice(),
            y0: scratch.cc_y0.as_slice(),
            x1: scratch.cc_x1.as_slice(),
            y1: scratch.cc_y1.as_slice(),
            pixels: scratch.cc_pixels.as_slice(),
            touched_roots: scratch.trace_touched_roots.as_slice(),
            source_rois: scratch.roi_boxes.as_slice(),
            frame_width,
            frame_height,
        },
        &mut scratch.component_trace_roi_prepare,
        dst,
        &mut scratch.trace_candidate_roots,
    );
    report.output_count != 0 && {
        filter_trace_rois_by_aspect(dst, roi_config.max_aspect_x100, frame_width, frame_height);
        if trace_roi_contained_prune_enabled() && dst.len() > 1 {
            let boxes = std::mem::take(dst);
            let report = eidos_geometry::HalfOpenBoxContainedChildPruner::new(
                eidos_geometry::HalfOpenBoxContainedChildPruneConfig {
                    parent_max_frame_percent: trace_roi_contained_prune_parent_max_frame_percent(),
                    child_intersection_percent:
                        trace_roi_contained_prune_child_intersection_percent(),
                },
            )
            .apply(
                eidos_geometry::HalfOpenBoxContainedChildPruneArgs {
                    boxes,
                    width: frame_width,
                    height: frame_height,
                },
                &mut scratch.half_open_box_contained_prune,
            );
            *dst = report.boxes;
        }
        !dst.is_empty()
    }
}

fn filter_trace_rois_by_aspect(
    rois: &mut Vec<RoiBox>,
    max_aspect_x100: usize,
    _frame_width: usize,
    _frame_height: usize,
) {
    if max_aspect_x100 == 0 {
        return;
    }
    rois.retain(|roi| {
        let width = roi.x1.saturating_sub(roi.x0);
        let height = roi.y1.saturating_sub(roi.y0);
        if width == 0 || height == 0 {
            return false;
        }
        let min_side = width.min(height).max(1);
        width.max(height).saturating_mul(100) / min_side <= max_aspect_x100
    });
}

fn direct_active_cell_shape_counts(scratch: &Scratch) -> (usize, usize, usize) {
    let mut total = 0usize;
    let mut full = 0usize;
    for cells in [
        scratch.direct_active_cells.as_slice(),
        scratch.direct_active_cells_b.as_slice(),
        scratch.direct_active_cells_c.as_slice(),
        scratch.direct_active_cells_d.as_slice(),
    ] {
        total = total.saturating_add(cells.len());
        full = full.saturating_add(cells.iter().filter(|cell| cell.full_cell).count());
    }
    if total == 0 && scratch.trace_emit_profile.active_cells > 0 {
        let total = scratch.trace_emit_profile.active_cells;
        let full = scratch.trace_emit_profile.full_cells.min(total);
        let partial = scratch
            .trace_emit_profile
            .partial_cells
            .min(total.saturating_sub(full));
        return (total, full, partial);
    }
    (total, full, total.saturating_sub(full))
}

fn filter_candidate_quads_by_shape(
    quads: &mut crate::ArucoQuads,
    max_aspect_x100: usize,
    min_fill_x1000: usize,
    max_side_ratio_x100: usize,
) {
    if max_aspect_x100 == 0 && min_fill_x1000 == 0 && max_side_ratio_x100 == 0 {
        return;
    }
    quads.items.retain(|quad| {
        (max_aspect_x100 == 0 || quad_bbox_aspect_x100(*quad) <= max_aspect_x100)
            && (min_fill_x1000 == 0 || quad_bbox_fill_x1000(*quad) >= min_fill_x1000)
            && (max_side_ratio_x100 == 0 || quad_side_ratio_x100(*quad) <= max_side_ratio_x100)
    });
}

fn classify_live_quad_sources(
    quads: &crate::ArucoQuads,
    source_quads: &crate::ArucoQuads,
    hull_len: usize,
    dst: &mut Vec<u8>,
) {
    dst.clear();
    dst.reserve(quads.items.len());
    for quad in quads.items.iter() {
        let source = source_quads
            .items
            .iter()
            .position(|source_quad| source_quad == quad)
            .map(|index| if index < hull_len { 1 } else { 2 })
            .unwrap_or(0);
        dst.push(source);
    }
}

#[allow(clippy::too_many_arguments)]
fn filter_candidate_quads_by_source_shape(
    quads: &mut crate::ArucoQuads,
    sources: &mut Vec<u8>,
    hull_max_aspect_x100: usize,
    hull_min_fill_x1000: usize,
    hull_max_side_ratio_x100: usize,
    boundary_max_aspect_x100: usize,
    boundary_min_fill_x1000: usize,
    boundary_max_side_ratio_x100: usize,
) {
    if quads.items.len() != sources.len() {
        return;
    }

    let mut write = 0usize;
    for read in 0..quads.items.len() {
        let quad = quads.items[read];
        let source = sources[read];
        let (max_aspect_x100, min_fill_x1000, max_side_ratio_x100) = match source {
            1 => (
                hull_max_aspect_x100,
                hull_min_fill_x1000,
                hull_max_side_ratio_x100,
            ),
            2 => (
                boundary_max_aspect_x100,
                boundary_min_fill_x1000,
                boundary_max_side_ratio_x100,
            ),
            _ => (0, 0, 0),
        };
        let keep = (max_aspect_x100 == 0 || quad_bbox_aspect_x100(quad) <= max_aspect_x100)
            && (min_fill_x1000 == 0 || quad_bbox_fill_x1000(quad) >= min_fill_x1000)
            && (max_side_ratio_x100 == 0 || quad_side_ratio_x100(quad) <= max_side_ratio_x100);
        if keep {
            quads.items[write] = quad;
            sources[write] = source;
            write += 1;
        }
    }
    quads.items.truncate(write);
    sources.truncate(write);
}

fn quad_bbox_aspect_x100(quad: ArucoQuad) -> usize {
    let mut x0 = i32::MAX;
    let mut y0 = i32::MAX;
    let mut x1 = i32::MIN;
    let mut y1 = i32::MIN;
    for point in quad.corners {
        x0 = x0.min(point.x);
        y0 = y0.min(point.y);
        x1 = x1.max(point.x);
        y1 = y1.max(point.y);
    }
    let width = x1.saturating_sub(x0).max(0) as usize;
    let height = y1.saturating_sub(y0).max(0) as usize;
    if width == 0 || height == 0 {
        return usize::MAX;
    }
    width.max(height).saturating_mul(100) / width.min(height)
}

fn quad_bbox_fill_x1000(quad: ArucoQuad) -> usize {
    let mut x0 = i32::MAX;
    let mut y0 = i32::MAX;
    let mut x1 = i32::MIN;
    let mut y1 = i32::MIN;
    for point in quad.corners {
        x0 = x0.min(point.x);
        y0 = y0.min(point.y);
        x1 = x1.max(point.x);
        y1 = y1.max(point.y);
    }
    let width = i64::from(x1.saturating_sub(x0).max(0));
    let height = i64::from(y1.saturating_sub(y0).max(0));
    let bbox_area = width.saturating_mul(height);
    if bbox_area <= 0 {
        return 0;
    }
    let area_x2_abs = quad_area_x2_abs(quad);
    (area_x2_abs.saturating_mul(500) / bbox_area) as usize
}

fn quad_area_x2_abs(quad: ArucoQuad) -> i64 {
    let mut area = 0i64;
    for index in 0..4 {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        area = area
            .saturating_add(i64::from(a.x).saturating_mul(i64::from(b.y)))
            .saturating_sub(i64::from(a.y).saturating_mul(i64::from(b.x)));
    }
    area.abs()
}

fn quad_side_ratio_x100(quad: ArucoQuad) -> usize {
    let mut min_side = usize::MAX;
    let mut max_side = 0usize;
    for index in 0..4 {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        let dx = i64::from(a.x) - i64::from(b.x);
        let dy = i64::from(a.y) - i64::from(b.y);
        let len2 = dx
            .saturating_mul(dx)
            .saturating_add(dy.saturating_mul(dy))
            .max(0) as usize;
        min_side = min_side.min(len2);
        max_side = max_side.max(len2);
    }
    if min_side == 0 || min_side == usize::MAX {
        return usize::MAX;
    }
    integer_sqrt(max_side).saturating_mul(100) / integer_sqrt(min_side).max(1)
}

fn integer_sqrt(value: usize) -> usize {
    (value as f64).sqrt().round() as usize
}

const PREDECODE_SPLIT_SCALES_X100: &[i32] = &[100];
const PREDECODE_SPLIT_EXTRA_SCALES_X100: &[i32] = &[110];
const PREDECODE_SPLIT_EXTRA_SCALE_SEGMENTS: &[i32] = &[3];
const PREDECODE_SPLIT_TRANSLATE_OFFSETS: &[i32] = &[-2, 2];
const PREDECODE_SPLIT_TRANSLATIONS: &[(i32, i32)] = &[(-2, -2), (-2, 2), (2, -2), (2, 2)];
const SUPPLEMENTAL_SCALES_X100: &[i32] = &[96, 104];
const SUPPLEMENTAL_SPLIT_SEGMENTS: &[i32] = &[2, 3, 4, 5];
const SUPPLEMENTAL_SPLIT_SCALES_X100: &[i32] = &[100];
const SUPPLEMENTAL_SPLIT_EXTRA_SCALES_X100: &[i32] = &[110];
const SUPPLEMENTAL_SPLIT_EXTRA_SCALE_SEGMENTS: &[i32] = &[3];
const SUPPLEMENTAL_SPLIT_TRANSLATE_OFFSETS: &[i32] = &[-2, 2];
const EMPTY_I32: &[i32] = &[];

#[derive(Default)]
struct SupplementalVariantRunReport {
    source_quad_count: usize,
    pregated_source_quad_count: usize,
    variant_quad_count: usize,
    pregated_variant_quad_count: usize,
    decode_quad_count: usize,
    prepare_source: Duration,
    pregate_source: Duration,
    build_variants: Duration,
    pregate_variants: Duration,
    decode_variants: Duration,
    decode_stats: LiveDecodePassStats,
}

#[derive(Clone, Copy, Debug, Default)]
struct FinalPostprocessTiming {
    total: Duration,
    outer_border_gate: Duration,
    fast_fp_gate: Duration,
    same_id_geom_alt: Duration,
    same_id_evidence_alt: Duration,
    cross_id_evidence: Duration,
    corrected_edge_filter: Duration,
    detection_dedup: Duration,
    corner_postprocess: Duration,
    geom_cleanup: Duration,
    source_quad_snap: Duration,
    input_detection_count: usize,
    after_outer_border_gate_count: usize,
    after_fast_fp_gate_count: usize,
    after_same_id_geom_alt_count: usize,
    after_same_id_evidence_alt_count: usize,
    after_cross_id_evidence_count: usize,
    after_corrected_edge_filter_count: usize,
    after_detection_dedup_count: usize,
    after_source_quad_snap_count: usize,
    after_corner_postprocess_count: usize,
    after_geom_cleanup_count: usize,
}

struct SupplementalVariantRunArgs<'a> {
    source_frame: &'a FrameLease,
    live_config: LiveFastedgeRuntimeConfig,
    width: usize,
    height: usize,
    roi_quads: &'a crate::ArucoQuads,
    roi_quads_deduped: bool,
    supplemental_variant_source_quads: &'a mut crate::ArucoQuads,
    detections: &'a mut crate::ArucoDetections,
    filtered_variant_quads: &'a mut crate::ArucoQuads,
    variant_skip_centers: &'a mut Vec<(i32, i32)>,
    dictionary_key_bits16: &'a [u64; 1024],
    dictionary_min_hamming16: &'a [u8; 65536],
    pregated_supplemental_source_quads: &'a mut crate::ArucoQuads,
    supplemental_variant_quads: &'a mut crate::ArucoQuads,
    variant_seen_keys: &'a mut std::collections::HashSet<u128>,
    pregated_supplemental_variant_quads: &'a mut crate::ArucoQuads,
    decoder: &'a mut QuadDetectionDecoder,
    extra_decoder: &'a mut QuadDetectionDecoder,
    extra_decode_quads: &'a mut crate::ArucoQuads,
    primary_decode_keys: &'a mut Vec<u128>,
    extra_decode_detections: &'a mut crate::ArucoDetections,
    extra_detections: &'a mut crate::ArucoDetections,
    dictionary_lookup: &'a crate::DictionaryLookupTable,
    debug_decode_quads: bool,
    debug_supplemental_decode_quads: &'a mut crate::ArucoQuads,
}

impl LiveFastedgeDetector {
    pub fn new_current_reviewed(
        width: usize,
        height: usize,
        dictionary_kind: ArucoDictionaryKind,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let live_config = live_fastedge_runtime_config()?;
        let pixels = width
            .checked_mul(height)
            .ok_or("live frame dimensions overflowed")?;
        let frame = Frame {
            width,
            height,
            gray: std::sync::Arc::from(vec![0u8; pixels]),
        };
        let source_frame = gray_frame(&frame)?;
        let dictionary = dictionary(dictionary_kind);
        let dictionary_lookup = dictionary.compact_lookup_table();
        let dictionary_key_bits16 = build_dictionary_key_bits16(&dictionary_lookup);
        let dictionary_min_hamming16 = build_dictionary_min_hamming16(&dictionary_lookup);
        if dictionary_kind == ArucoDictionaryKind::AprilTag16h5 {
            crate::predecode_pregate::prewarm_exact_pair_filter();
        }
        let primary_sample_mode = live_primary_sample_mode()?;
        let extra_sample_mode = live_extra_sample_mode()?;
        let decode_guards = (dictionary_kind == ArucoDictionaryKind::AprilTag36h11).then(|| {
            crate::fastedge_decode_guards::FastedgeDecodeGate::for_dictionary(
                crate::fastedge_decode_guards::FASTEDGE_36H11_DECODE_GUARDS,
                dictionary,
            )
        });
        let guarded_max_correction_bits = decode_guards
            .map_or(dictionary.max_correction_bits, |gate| {
                gate.max_correction_bits
            });
        let primary_max_correction_bits = if dictionary_kind == ArucoDictionaryKind::AprilTag16h5 {
            live_primary_decoder_max_correction_bits()
        } else {
            guarded_max_correction_bits
        };
        let extra_max_correction_bits = if dictionary_kind == ArucoDictionaryKind::AprilTag16h5 {
            live_extra_decoder_max_correction_bits()
        } else {
            guarded_max_correction_bits
        };
        let decoder = QuadDetectionDecoder::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits: primary_max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: 128,
                    border_bits: 1,
                    sample_mode: primary_sample_mode,
                },
            },
        );
        let extra_decoder = QuadDetectionDecoder::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits: extra_max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: 128,
                    border_bits: 1,
                    sample_mode: extra_sample_mode,
                },
            },
        );
        let quad_finder_config = live_quad_finder_config();
        let quad_finder = CandidateQuadFinder::new_with_external_only(quad_finder_config, true);
        let parallel_roi_trace_workers = new_parallel_roi_trace_workers(
            quad_finder_config,
            live_config.parallel_trace_task_count,
        );
        #[allow(unused_mut)]
        let mut scratch = Scratch::default();
        #[cfg(feature = "rayon")]
        {
            let mut workspace = crate::roi_frontend_env::IsolatedPackedBottomWorkspace::default();
            workspace
                .ccl
                .set_connectivity(eidos_mask::Connectivity::Eight);
            scratch.isolated_packed_bottom_workspace = Some(Box::new(workspace));
        }

        Ok(Self {
            width,
            height,
            dictionary_kind,
            decode_guards,
            live_config,
            force_current_boundary_quads: false,
            force_trace_component_roi_min_pixels: 0,
            force_primary_variants_min_cc_labels: 0,
            force_primary_variants_max_mask_pixels: 0,
            frame,
            source_frame: Some(source_frame),
            mask_frame: eidos_mask::byte_mask_frame(width, height)?,
            scratch,
            #[cfg(feature = "rayon")]
            packed_prewake_gate: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            compact_runs: CompactRunImage::new(width as u32, height as u32),
            binary_runs: Vec::with_capacity((pixels / 16).max(4096)),
            component_finder: ConnectedComponents::with_algorithm(
                ConnectedComponentsAlgorithm::RunLength,
            ),
            quad_finder,
            parallel_roi_trace_workers,
            trace_rois: Vec::with_capacity(96),
            emit_rois: Vec::with_capacity(96),
            parallel_trace_rois: Vec::with_capacity(128),
            selective_trace_rois: Vec::with_capacity(96),
            selective_trace_skip_rois: Vec::with_capacity(96),
            output_rois: Vec::with_capacity(96),
            decoder,
            extra_decoder,
            dictionary_lookup,
            dictionary_key_bits16,
            dictionary_min_hamming16,
            roi_quads: aruco_quads_with_capacity(256),
            roi_quad_sources: Vec::with_capacity(256),
            selective_trace_quads: aruco_quads_with_capacity(192),
            variant_source_quads: aruco_quads_with_capacity(256),
            variant_quads: aruco_quads_with_capacity(256),
            filtered_variant_quads: aruco_quads_with_capacity(256),
            pregated_variant_quads: aruco_quads_with_capacity(256),
            supplemental_variant_source_quads: aruco_quads_with_capacity(256),
            supplemental_variant_quads: aruco_quads_with_capacity(192),
            pregated_supplemental_source_quads: aruco_quads_with_capacity(192),
            pregated_supplemental_variant_quads: aruco_quads_with_capacity(192),
            detections: aruco_detections_with_capacity(96),
            extra_detections: aruco_detections_with_capacity(64),
            selective_decode_detections: aruco_detections_with_capacity(64),
            base_extra_decode_quads: aruco_quads_with_capacity(192),
            debug_base_decode_quads: aruco_quads_with_capacity(256),
            debug_base_extra_decode_quads: aruco_quads_with_capacity(192),
            debug_lattice_rescue_decode_quads: aruco_quads_with_capacity(96),
            debug_primary_core_decode_quads: aruco_quads_with_capacity(256),
            debug_failed_local_decode_quads: aruco_quads_with_capacity(128),
            debug_failed_extra_perspective_decode_quads: aruco_quads_with_capacity(64),
            debug_failed_fine_decode_quads: aruco_quads_with_capacity(96),
            debug_supplemental_decode_quads: aruco_quads_with_capacity(192),
            debug_pre_final_detections: aruco_detections_with_capacity(256),
            base_primary_decode_keys: Vec::with_capacity(192),
            detection_dedup_metas: Vec::with_capacity(128),
            same_id_evidence_kept_detections: Vec::with_capacity(96),
            same_id_evidence_kept_scores: Vec::with_capacity(96),
            cross_id_evidence_scores: Vec::with_capacity(96),
            cross_id_kept_scores: Vec::with_capacity(96),
            final_cleanup_drop: Vec::with_capacity(96),
            final_cleanup_metadata: Vec::with_capacity(96),
            variant_skip_centers: Vec::with_capacity(96),
            variant_seen_keys: std::collections::HashSet::with_capacity(512),
        })
    }

    pub fn new_v1_reviewed(
        width: usize,
        height: usize,
        dictionary_kind: ArucoDictionaryKind,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut detector = Self::new_current_reviewed(width, height, dictionary_kind)?;
        detector.force_current_boundary_quads = false;
        detector.force_trace_component_roi_min_pixels = V1_TRACE_COMPONENT_ROI_MIN_PIXELS;
        detector.force_primary_variants_min_cc_labels = V1_PRIMARY_VARIANTS_MIN_CC_LABELS;
        detector.force_primary_variants_max_mask_pixels = V1_PRIMARY_VARIANTS_MAX_MASK_PIXELS;
        detector.live_config.disable_compact_trace = true;
        detector.live_config.append_hull_from_current = true;
        detector.live_config.append_current_boundary_extrema = true;
        detector.live_config.fused_primary_variants = true;
        detector.live_config.primary_max_variants = V1_PRIMARY_MAX_VARIANTS;
        detector.live_config.skip_outer_border_gate = true;
        detector.live_config.fast_detection_dedup = true;
        detector.live_config.skip_corner_postprocess = true;
        Ok(detector)
    }

    /// Detects in one tight grey frame (`width * height` bytes). The input
    /// must be tight: the detector copies it into its own tight source frame
    /// (`copy_live_luma_to_frame`), and every stage after that reads the copy
    /// at `width` stride. A strided plane therefore needs one row copy first,
    /// so the call does not take a strided view.
    pub fn detect_luma(
        &mut self,
        raw_luma: &[u8],
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        self.detect_luma_inner(raw_luma, None, None)
    }

    pub fn detect_luma_arc(
        &mut self,
        raw_luma: std::sync::Arc<[u8]>,
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        let raw_luma_view = std::sync::Arc::clone(&raw_luma);
        self.detect_luma_inner(raw_luma_view.as_ref(), Some(raw_luma), None)
    }

    pub fn detect_luma_with_external_cc_runs(
        &mut self,
        raw_luma: &[u8],
        external_cc: &LiveFastedgeExternalCcRuns,
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        self.detect_luma_inner(raw_luma, None, Some(external_cc))
    }

    pub fn detect_luma_arc_with_external_cc_runs(
        &mut self,
        raw_luma: std::sync::Arc<[u8]>,
        external_cc: &LiveFastedgeExternalCcRuns,
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        let raw_luma_view = std::sync::Arc::clone(&raw_luma);
        self.detect_luma_inner(raw_luma_view.as_ref(), Some(raw_luma), Some(external_cc))
    }

    fn detect_luma_inner(
        &mut self,
        raw_luma: &[u8],
        raw_luma_owned: Option<std::sync::Arc<[u8]>>,
        external_cc: Option<&LiveFastedgeExternalCcRuns>,
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        let source_setup_start = Instant::now();
        if raw_luma.len() != self.width.saturating_mul(self.height) {
            return Err("live luma frame dimensions do not match fastedge detector".into());
        }
        if self.frame.gray.len() != raw_luma.len() {
            self.frame.gray = std::sync::Arc::from(vec![0u8; raw_luma.len()]);
        }
        let live_config = self.live_config;
        if let Some(raw_luma_owned) = raw_luma_owned {
            self.source_frame = None;
            self.frame.gray = raw_luma_owned;
            self.source_frame = Some(borrowed_live_luma_frame(&self.frame)?);
        } else if live_config.zero_copy_source_frame {
            self.source_frame = None;
            std::sync::Arc::make_mut(&mut self.frame.gray).copy_from_slice(raw_luma);
            self.source_frame = Some(borrowed_live_luma_frame(&self.frame)?);
        } else {
            std::sync::Arc::make_mut(&mut self.frame.gray).copy_from_slice(raw_luma);
            let source_frame = self
                .source_frame
                .as_mut()
                .ok_or("live source frame was not initialized")?;
            copy_live_luma_to_frame(raw_luma, self.width, source_frame)?;
        }
        let source_frame = self
            .source_frame
            .as_ref()
            .ok_or("live source frame was not initialized")?;
        let source_setup = source_setup_start.elapsed();

        let quad_mode = live_config.quad_mode;
        let supports_16h5_fast_path = self.dictionary_kind == ArucoDictionaryKind::AprilTag16h5;
        let hull_dp_sampling = live_hull_dp_sampling_config();
        let hull_dp_row_points = hull_dp_sampling.row_points;
        let hull_dp_row4_max_rows = hull_dp_sampling.row4_max_rows;
        let hull_dp_max_sampled_rows = hull_dp_sampling.max_sampled_rows;
        let base_extra_decode_enabled = live_config.base_extra_decode_enabled;
        let variant_extra_decode_enabled = live_config.variant_extra_decode_enabled;
        let mut base_extra_pregate = live_config.base_extra_pregate;
        if !supports_16h5_fast_path {
            base_extra_pregate.enabled = false;
        }
        let mut primary_variants_enabled =
            supports_16h5_fast_path && live_config.primary_variants_enabled;
        let fused_primary_variants = live_config.fused_primary_variants;
        let _supplemental_variants_enabled = live_config.supplemental_variants_enabled;
        let primary_max_variants = live_config.primary_max_variants;
        let primary_skip_center_px = live_config.primary_skip_center_px;
        let _supplemental_max_variants = live_config.supplemental_max_variants;
        let _supplemental_source_pregate_min_delta =
            live_config.supplemental_source_pregate_min_delta;
        let _supplemental_source_pregate_min_range =
            live_config.supplemental_source_pregate_min_range;
        let _supplemental_variant_pregate_min_total =
            live_config.supplemental_variant_pregate_min_total;
        let _supplemental_variant_pregate_min_border =
            live_config.supplemental_variant_pregate_min_border;
        let roi_frontend_config = live_config.roi_frontend_config;
        let trace_roi_min_area = live_config.trace_roi_min_area;
        let trace_roi_max_area = live_config.trace_roi_max_area;
        let trace_roi_split_size = live_config.trace_roi_split_size;
        let trace_roi_split_pad = live_config.trace_roi_split_pad;
        let trace_roi_min_mask_pixels = live_config.trace_roi_min_mask_pixels;
        let trace_crop_foreground = live_config.trace_crop_foreground;
        let trace_lpt_foreground_weight = live_config.trace_lpt_foreground_weight;
        let trace_lpt_run_weight = live_config.trace_lpt_run_weight;
        let parallel_trace_task_count = live_config.parallel_trace_task_count;
        let component_frontend = live_component_frontend_enabled()
            && matches!(roi_frontend_config.mode, RoiFrontendMode::FullFrame);
        let total_start = Instant::now();

        #[cfg(feature = "rayon")]
        let mut packed_prewake = external_cc
            .is_none()
            .then(|| PackedFrontendPrewake::start(&self.packed_prewake_gate));

        let mask_start = Instant::now();
        if external_cc.is_none() {
            let _ = run_initial_mask_counts_for_pipeline(
                &self.frame,
                &mut self.scratch,
                TRACE_MASK_MODE,
                true,
                roi_frontend_config.mode.needs_tree_count() && !component_frontend,
            );
        } else {
            self.scratch.mask_profile_cell_us = 0.0;
            self.scratch.mask_profile_grid_us = 0.0;
            self.scratch.mask_profile_regular_grid_us = 0.0;
            self.scratch.mask_profile_shifted_grid_us = 0.0;
            self.scratch.mask_profile_emit_us = 0.0;
            self.scratch.roi_boxes.clear();
            self.scratch.direct_active_cells.clear();
        }
        let active_cell_preemit_rois_ready =
            external_cc.is_none() && build_active_cell_preemit_rois(&self.frame, &mut self.scratch);
        let mask_prep = mask_start.elapsed();
        let mask_cell_stats =
            std::time::Duration::from_secs_f64(self.scratch.mask_profile_cell_us / 1_000_000.0);
        let mask_grid_build =
            std::time::Duration::from_secs_f64(self.scratch.mask_profile_grid_us / 1_000_000.0);
        let mask_regular_grid = std::time::Duration::from_secs_f64(
            self.scratch.mask_profile_regular_grid_us / 1_000_000.0,
        );
        let mask_shifted_grid = std::time::Duration::from_secs_f64(
            self.scratch.mask_profile_shifted_grid_us / 1_000_000.0,
        );
        let mask_emit =
            std::time::Duration::from_secs_f64(self.scratch.mask_profile_emit_us / 1_000_000.0);

        let roi_start = Instant::now();
        if external_cc.is_some() || component_frontend {
            self.scratch.roi_boxes.clear();
            self.scratch.roi_boxes.push(RoiBox {
                x0: 0,
                y0: 0,
                x1: self.width,
                y1: self.height,
            });
        } else if active_cell_preemit_rois_ready {
            // The active-cell preemit pass has already populated roi_boxes.
        } else {
            let _ =
                run_roi_frontend_from_counts(&self.frame, &mut self.scratch, roi_frontend_config);
        }
        let ccl_roi_select = roi_start.elapsed();

        let prepare_trace_rois_start = Instant::now();
        if external_cc.is_some() {
            self.trace_rois.clear();
        } else if component_frontend {
            self.trace_rois.clear();
            self.trace_rois.push(RoiBox {
                x0: 0,
                y0: 0,
                x1: self.width,
                y1: self.height,
            });
        } else {
            eidos_geometry::HalfOpenBoxPrepareCleaner::new(
                eidos_geometry::HalfOpenBoxPrepareCleanConfig {
                    min_area: trace_roi_min_area,
                    max_area: trace_roi_max_area,
                    split_size: trace_roi_split_size,
                    split_pad: trace_roi_split_pad,
                },
            )
            .prepare_into(
                eidos_geometry::HalfOpenBoxPrepareCleanArgs {
                    boxes: self.scratch.roi_boxes.as_slice(),
                    width: self.width,
                    height: self.height,
                },
                &mut self.scratch.half_open_box_prepare,
                &mut self.trace_rois,
            );
        }
        let prepare_trace_rois = prepare_trace_rois_start.elapsed();
        self.output_rois.clear();
        self.output_rois
            .extend(self.trace_rois.iter().copied().map(frame_roi_from_box));
        let output_trace_roi_count = self.trace_rois.len();

        if experimental_grid_box_predecode_only_enabled() {
            self.scratch.cc_runs.clear();
            self.scratch.cc_parent.clear();
            self.scratch.cc_x0.clear();
            self.scratch.cc_y0.clear();
            self.scratch.cc_x1.clear();
            self.scratch.cc_y1.clear();
            self.scratch.cc_pixels.clear();
            self.scratch.trace_touched_roots.clear();
            self.scratch.trace_fused_runs.clear();
            self.scratch.trace_runs.clear();
            self.scratch.trace_binary_runs.clear();

            let quad_start = Instant::now();
            if experimental_active_cell_boundary_quads_enabled() {
                append_experimental_active_cell_boundary_quads(
                    &self.frame,
                    &mut self.scratch,
                    &mut self.roi_quads,
                );
            } else if experimental_active_cell_component_quads_enabled() {
                append_experimental_active_cell_component_quads(
                    &self.frame,
                    &mut self.scratch,
                    &mut self.roi_quads,
                );
            } else {
                append_experimental_grid_box_predecode_quads(
                    self.trace_rois.as_slice(),
                    self.width,
                    self.height,
                    &mut self.roi_quads,
                );
            }
            let _ = append_active_cell_pregated_local_variants(
                &mut self.roi_quads,
                self.frame.gray.as_ref(),
                self.width,
                self.height,
                &self.dictionary_key_bits16,
                &self.dictionary_min_hamming16,
            );
            let prepare_variant_source = Duration::ZERO;
            self.variant_source_quads.items.clear();
            let roi_quads = quad_start.elapsed();
            let roi_quad_count_before_dedup = self.roi_quads.items.len();

            let decode_start = Instant::now();
            let quad_dedup_start = Instant::now();
            if !live_config.skip_quad_dedup {
                dedup_roi_quads_before_decode(&mut self.roi_quads);
            }
            let quad_dedup = quad_dedup_start.elapsed();
            if experimental_grid_box_pregate_enabled() {
                self.filtered_variant_quads.items.clear();
                filter_predecode_quads_by_grid_pregate(
                    source_frame,
                    &self.roi_quads,
                    4,
                    6,
                    true,
                    -1,
                    &self.dictionary_key_bits16,
                    &self.dictionary_min_hamming16,
                    &mut self.filtered_variant_quads,
                )?;
                self.roi_quads.items.clear();
                self.roi_quads
                    .items
                    .extend_from_slice(self.filtered_variant_quads.items.as_slice());
            }
            let roi_quad_count_after_dedup = self.roi_quads.items.len();

            let debug_decode_quads = live_debug_decode_quads_enabled();
            capture_debug_decode_quads(
                debug_decode_quads,
                &self.roi_quads,
                &mut self.debug_base_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_base_extra_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_lattice_rescue_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_primary_core_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_failed_local_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_failed_extra_perspective_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_failed_fine_decode_quads,
            );
            capture_debug_decode_quads(
                debug_decode_quads,
                &crate::ArucoQuads::default(),
                &mut self.debug_supplemental_decode_quads,
            );
            capture_debug_decode_detections(
                debug_decode_quads,
                &crate::ArucoDetections::default(),
                &mut self.debug_pre_final_detections,
            );

            self.detections.items.clear();
            let decode_base_start = Instant::now();
            let decode_base_report = decode_quads_into_union(
                &mut self.decoder,
                if base_extra_decode_enabled {
                    Some(&mut self.extra_decoder)
                } else {
                    None
                },
                &mut self.extra_detections,
                &mut self.base_extra_decode_quads,
                &mut self.base_primary_decode_keys,
                &base_extra_pregate,
                source_frame,
                &self.roi_quads,
                &self.dictionary_key_bits16,
                &self.dictionary_min_hamming16,
                &mut self.detections,
            )?;
            let decode_base_primary = decode_base_report.primary_elapsed;
            let decode_base_extra_select = decode_base_report.extra_select_elapsed;
            let decode_base_extra = decode_base_report.extra_elapsed;
            let decode_base_extra_publish = decode_base_report.extra_publish_elapsed;
            let decode_base_stats = LiveDecodePassStats::from_union_report(decode_base_report);
            let decode_base = decode_base_start.elapsed();
            let base_extra_decode_quad_count = self.base_extra_decode_quads.items.len();
            capture_debug_decode_quads(
                debug_decode_quads,
                &self.base_extra_decode_quads,
                &mut self.debug_base_extra_decode_quads,
            );

            let mut build_primary_variants = Duration::ZERO;
            let filter_primary_variants = Duration::ZERO;
            let pregate_primary_variants = Duration::ZERO;
            let mut decode_primary_variants = Duration::ZERO;
            let mut decode_primary_core_stats = LiveDecodePassStats::default();
            let mut primary_variant_quad_count = 0usize;
            let mut filtered_primary_variant_quad_count = 0usize;
            let mut pregated_primary_variant_quad_count = 0usize;
            if primary_variants_enabled {
                let build_primary_variants_start = Instant::now();
                build_predecode_quad_variants_with_frame_pregate(
                    source_frame,
                    &self.roi_quads,
                    self.width,
                    self.height,
                    Some(&self.detections),
                    primary_skip_center_px,
                    PREDECODE_SCALES_X100,
                    EMPTY_I32,
                    EMPTY_I32,
                    PREDECODE_SINGLE_SIDE_OFFSETS,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    true,
                    PREDECODE_BBOX_SQUARE_SCALES_X100,
                    true,
                    EMPTY_I32,
                    false,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    true,
                    PREDECODE_SPLIT_SEGMENTS,
                    true,
                    220,
                    PREDECODE_SPLIT_SCALES_X100,
                    PREDECODE_SPLIT_EXTRA_SCALES_X100,
                    PREDECODE_SPLIT_EXTRA_SCALE_SEGMENTS,
                    PREDECODE_SPLIT_TRANSLATE_OFFSETS,
                    true,
                    true,
                    primary_max_variants,
                    0,
                    0,
                    false,
                    12,
                    0,
                    true,
                    -1,
                    &self.dictionary_key_bits16,
                    &self.dictionary_min_hamming16,
                    &mut self.pregated_variant_quads,
                    &mut self.variant_skip_centers,
                    &mut self.variant_seen_keys,
                )?;
                build_primary_variants = build_primary_variants_start.elapsed();
                primary_variant_quad_count = self.pregated_variant_quads.items.len();
                filtered_primary_variant_quad_count = self.pregated_variant_quads.items.len();
                pregated_primary_variant_quad_count = self.pregated_variant_quads.items.len();

                let decode_primary_variants_start = Instant::now();
                capture_debug_decode_quads(
                    debug_decode_quads,
                    &self.pregated_variant_quads,
                    &mut self.debug_primary_core_decode_quads,
                );
                let decode_primary_report = decode_quads_primary_into_union(
                    &mut self.decoder,
                    if variant_extra_decode_enabled {
                        Some(&mut self.extra_decoder)
                    } else {
                        None
                    },
                    &mut self.base_extra_decode_quads,
                    &mut self.base_primary_decode_keys,
                    &mut self.selective_decode_detections,
                    source_frame,
                    &self.pregated_variant_quads,
                    &mut self.extra_detections,
                    &mut self.detections,
                    1,
                    &self.dictionary_lookup,
                    30,
                    16,
                    0,
                )?;
                decode_primary_core_stats =
                    LiveDecodePassStats::from_union_report(decode_primary_report);
                decode_primary_variants = decode_primary_variants_start.elapsed();
            } else {
                self.pregated_variant_quads.items.clear();
            }

            capture_debug_decode_detections(
                debug_decode_quads,
                &self.detections,
                &mut self.debug_pre_final_detections,
            );
            let final_postprocess = Self::run_final_postprocess(
                source_frame,
                live_config,
                supports_16h5_fast_path,
                self.decode_guards,
                &mut self.detections,
                &self.roi_quads,
                &self.dictionary_lookup,
                self.width,
                self.height,
                &mut self.same_id_evidence_kept_detections,
                &mut self.same_id_evidence_kept_scores,
                &mut self.cross_id_evidence_scores,
                &mut self.cross_id_kept_scores,
                &mut self.detection_dedup_metas,
                &mut self.final_cleanup_drop,
                &mut self.final_cleanup_metadata,
            )?;
            let decode_post = decode_start.elapsed();

            let (direct_active_cells, direct_full_active_cells, direct_partial_active_cells) =
                direct_active_cell_shape_counts(&self.scratch);
            let timing = LiveFastedgeTiming {
                total: total_start.elapsed(),
                source_setup,
                mask_prep,
                mask_cell_stats,
                mask_grid_build,
                mask_regular_grid,
                mask_shifted_grid,
                mask_emit,
                ccl_roi_select,
                prepare_trace_rois,
                emit_trace_cc_runs: Duration::ZERO,
                materialize_compact_runs: Duration::ZERO,
                roi_quads,
                trace_compact_quads: Duration::ZERO,
                append_hull_dp_quads: Duration::ZERO,
                append_boundary_extrema_quads: Duration::ZERO,
                trace_publish: Duration::ZERO,
                trace_publish_select: Duration::ZERO,
                trace_publish_row_emit: Duration::ZERO,
                trace_publish_row_label: Duration::ZERO,
                trace_publish_top: Duration::ZERO,
                trace_publish_bottom: Duration::ZERO,
                trace_publish_top_select: Duration::ZERO,
                trace_publish_bottom_select: Duration::ZERO,
                trace_publish_top_row_emit: Duration::ZERO,
                trace_publish_bottom_row_emit: Duration::ZERO,
                trace_publish_top_row_label: Duration::ZERO,
                trace_publish_bottom_row_label: Duration::ZERO,
                trace_slab_clear: Duration::ZERO,
                trace_slab_cell_fill: Duration::ZERO,
                trace_slab_bit_read: Duration::ZERO,
                trace_slab_run_push: Duration::ZERO,
                trace_slab_profile: Duration::ZERO,
                trace_slab_cell_fill_unaccounted: Duration::ZERO,
                trace_slab_scan: Duration::ZERO,
                trace_top_slab_clear: Duration::ZERO,
                trace_bottom_slab_clear: Duration::ZERO,
                trace_top_slab_cell_fill: Duration::ZERO,
                trace_bottom_slab_cell_fill: Duration::ZERO,
                trace_top_slab_bit_read: Duration::ZERO,
                trace_bottom_slab_bit_read: Duration::ZERO,
                trace_top_slab_run_push: Duration::ZERO,
                trace_bottom_slab_run_push: Duration::ZERO,
                trace_top_slab_profile: Duration::ZERO,
                trace_bottom_slab_profile: Duration::ZERO,
                trace_top_slab_cell_fill_unaccounted: Duration::ZERO,
                trace_bottom_slab_cell_fill_unaccounted: Duration::ZERO,
                trace_top_slab_scan: Duration::ZERO,
                trace_bottom_slab_scan: Duration::ZERO,
                trace_join: Duration::ZERO,
                trace_workspace_prepare: Duration::ZERO,
                trace_relabel: Duration::ZERO,
                trace_root_chain: Duration::ZERO,
                trace_post_compact: Duration::ZERO,
                trace_ready_finalize: Duration::ZERO,
                trace_prebuild: Duration::ZERO,
                selective_trace_predecode: Duration::ZERO,
                prepare_variant_source,
                predecode_edge_refine: Duration::ZERO,
                decode_post,
                quad_dedup,
                build_primary_variants,
                decode_base,
                decode_base_primary,
                decode_base_extra_select,
                decode_base_extra,
                decode_base_extra_publish,
                filter_primary_variants,
                pregate_primary_variants,
                decode_primary_variants,
                decode_primary_core: Duration::ZERO,
                failed_local_filter_build: Duration::ZERO,
                failed_local_initial_filter: Duration::ZERO,
                failed_local_edge_refine_build: Duration::ZERO,
                failed_local_split_build: Duration::ZERO,
                failed_local_transform_build: Duration::ZERO,
                failed_local_refilter: Duration::ZERO,
                failed_local_decode: Duration::ZERO,
                failed_extra_perspective_build: Duration::ZERO,
                failed_extra_perspective_decode: Duration::ZERO,
                failed_fine_filter_build: Duration::ZERO,
                failed_fine_decode: Duration::ZERO,
                lattice_rescue_decode: Duration::ZERO,
                prepare_supplemental_source: Duration::ZERO,
                pregate_supplemental_source: Duration::ZERO,
                build_supplemental_variants: Duration::ZERO,
                pregate_supplemental_variants: Duration::ZERO,
                decode_supplemental_variants: Duration::ZERO,
                final_postprocess: final_postprocess.total,
                final_outer_border_gate: final_postprocess.outer_border_gate,
                final_fast_fp_gate: final_postprocess.fast_fp_gate,
                final_same_id_geom_alt: final_postprocess.same_id_geom_alt,
                final_same_id_evidence_alt: final_postprocess.same_id_evidence_alt,
                final_cross_id_evidence: final_postprocess.cross_id_evidence,
                final_corrected_edge_filter: final_postprocess.corrected_edge_filter,
                final_detection_dedup: final_postprocess.detection_dedup,
                final_corner_postprocess: final_postprocess.corner_postprocess,
                final_geom_cleanup: final_postprocess.geom_cleanup,
                final_source_quad_snap: final_postprocess.source_quad_snap,
                final_input_detection_count: final_postprocess.input_detection_count,
                final_after_outer_border_gate_count: final_postprocess
                    .after_outer_border_gate_count,
                final_after_fast_fp_gate_count: final_postprocess.after_fast_fp_gate_count,
                final_after_same_id_geom_alt_count: final_postprocess.after_same_id_geom_alt_count,
                final_after_same_id_evidence_alt_count: final_postprocess
                    .after_same_id_evidence_alt_count,
                final_after_cross_id_evidence_count: final_postprocess
                    .after_cross_id_evidence_count,
                final_after_corrected_edge_filter_count: final_postprocess
                    .after_corrected_edge_filter_count,
                final_after_detection_dedup_count: final_postprocess.after_detection_dedup_count,
                final_after_source_quad_snap_count: final_postprocess.after_source_quad_snap_count,
                final_after_corner_postprocess_count: final_postprocess
                    .after_corner_postprocess_count,
                final_after_geom_cleanup_count: final_postprocess.after_geom_cleanup_count,
                decode_base_stats,
                decode_primary_core_stats,
                failed_local_decode_stats: LiveDecodePassStats::default(),
                failed_extra_perspective_decode_stats: LiveDecodePassStats::default(),
                failed_fine_decode_stats: LiveDecodePassStats::default(),
                supplemental_decode_stats: LiveDecodePassStats::default(),
                lattice_rescue_decode_stats: LiveDecodePassStats::default(),
                trace_roi_count: output_trace_roi_count,
                roi_quad_count_before_dedup,
                roi_quad_count_after_dedup,
                frame_pixels: self.width.saturating_mul(self.height),
                mask_pixels: self.scratch.mask_pixels_cached,
                direct_active_cells,
                direct_full_active_cells,
                direct_partial_active_cells,
                direct_active_indices: self.scratch.direct_active_indices.len()
                    + self.scratch.direct_active_indices_b.len(),
                cc_run_count: 0,
                trace_run_count: 0,
                trace_binary_run_count: 0,
                trace_fused_run_count: 0,
                cc_label_count: self.scratch.cc_parent.len(),
                trace_candidate_root_count: self.scratch.trace_candidate_roots.len(),
                trace_touched_root_count: 0,
                trace_pre_filter_run_count: 0,
                trace_post_filter_run_count: 0,
                trace_support_filter_dropped_runs: 0,
                trace_support_filter_dropped_pixels: 0,
                trace_same_candidate_rows: 0,
                trace_same_hit_rows: 0,
                trace_same_hit_runs: 0,
                trace_label_new_count: 0,
                trace_label_union_count: 0,
                trace_label_find_count: 0,
                trace_label_root_canonical_hit_count: 0,
                trace_label_root_full_walk_count: 0,
                trace_label_previous_scan_count: 0,
                trace_label_overlap_count: 0,
                trace_label_bound_update_count: 0,
                trace_empty_active_band_skip_count: 0,
                trace_empty_active_row_skip_count: 0,
                trace_label_event_run_count: 0,
                trace_label_event_union_count: 0,
                trace_emit_profile: Default::default(),
                trace_roi_scope_requested: 0,
                trace_roi_scope_used: 0,
                trace_roi_scope_full_frame: 0,
                trace_roi_scope_selected_area_x1000: 0,
                trace_roi_scope_union_area_x1000: 0,
                trace_roi_scope_summed_area_x1000: 0,
                trace_candidate_geom_broad_runs_avoided: 0,
                trace_candidate_geom_bounds_runs_scanned: 0,
                trace_candidate_geom_touched_roots: 0,
                trace_candidate_geom_considered_roots: 0,
                trace_candidate_geom_candidate_roots: 0,
                trace_candidate_geom_input_root_runs: 0,
                trace_candidate_geom_reused_root_runs: 0,
                trace_candidate_geom_skipped_root_runs: 0,
                trace_candidate_geom_fallback_prebuild_skipped: 0,
                trace_candidate_geom_ready: 0,
                compact_run_count: 0,
                trace_roi_area_sum: self
                    .trace_rois
                    .iter()
                    .map(|roi| roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0))
                    .sum(),
                trace_roi_area_max: self
                    .trace_rois
                    .iter()
                    .map(|roi| roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0))
                    .max()
                    .unwrap_or(0),
                variant_source_quad_count: 0,
                primary_variant_quad_count,
                filtered_primary_variant_quad_count,
                pregated_primary_variant_quad_count,
                base_extra_decode_quad_count,
                failed_local_source_quad_count: 0,
                failed_local_variant_quad_count: 0,
                failed_local_split_generated_count: 0,
                failed_local_split_pregate_attempt_count: 0,
                failed_local_split_pregate_reject_count: 0,
                failed_local_split_accept_count: 0,
                failed_local_split_kind_attempt_counts: [0; FAILED_QUAD_SPLIT_KIND_COUNT],
                failed_local_split_kind_accept_counts: [0; FAILED_QUAD_SPLIT_KIND_COUNT],
                failed_extra_perspective_quad_count: 0,
                failed_fine_source_quad_count: 0,
                failed_fine_variant_quad_count: 0,
                primary_core_added_detection_count: 0,
                failed_local_added_detection_count: 0,
                failed_extra_perspective_added_detection_count: 0,
                failed_fine_added_detection_count: 0,
                supplemental_source_quad_count: 0,
                pregated_supplemental_source_quad_count: 0,
                supplemental_variant_quad_count: 0,
                pregated_supplemental_variant_quad_count: 0,
                supplemental_decode_quad_count: 0,
            };
            return Ok(LiveFastedgeOutput {
                rois: self.output_rois.as_slice(),
                quads: &self.roi_quads,
                quad_sources: self.roi_quad_sources.as_slice(),
                decode_debug_quads: LiveDecodeDebugQuads {
                    base: &self.debug_base_decode_quads,
                    base_extra: &self.debug_base_extra_decode_quads,
                    lattice_rescue: &self.debug_lattice_rescue_decode_quads,
                    primary_core: &self.debug_primary_core_decode_quads,
                    failed_local: &self.debug_failed_local_decode_quads,
                    failed_extra_perspective: &self.debug_failed_extra_perspective_decode_quads,
                    failed_fine: &self.debug_failed_fine_decode_quads,
                    supplemental: &self.debug_supplemental_decode_quads,
                    pre_final_detections: &self.debug_pre_final_detections,
                },
                detections: &self.detections,
                cc_runs: self.scratch.cc_runs.as_slice(),
                components: LiveFastedgeComponents {
                    parent: self.scratch.cc_parent.as_slice(),
                    x0: self.scratch.cc_x0.as_slice(),
                    y0: self.scratch.cc_y0.as_slice(),
                    x1: self.scratch.cc_x1.as_slice(),
                    y1: self.scratch.cc_y1.as_slice(),
                    pixels: self.scratch.cc_pixels.as_slice(),
                    touched_roots: self.scratch.trace_touched_roots.as_slice(),
                },
                timing,
            });
        }

        let mut external_trace_prebuild = std::time::Duration::ZERO;
        let emit_trace_cc_runs_start = Instant::now();
        let trace_mask_pixels = if let Some(external_cc) = external_cc {
            self.scratch.cc_runs.clear();
            self.scratch
                .cc_runs
                .extend_from_slice(external_cc.runs.as_slice());
            self.scratch.cc_row_offsets.clear();
            self.scratch
                .cc_row_offsets
                .extend_from_slice(external_cc.row_offsets.as_slice());
            self.scratch.cc_parent.clear();
            self.scratch
                .cc_parent
                .extend_from_slice(external_cc.parent.as_slice());
            self.scratch.cc_x0.clear();
            self.scratch
                .cc_x0
                .extend_from_slice(external_cc.x0.as_slice());
            self.scratch.cc_y0.clear();
            self.scratch
                .cc_y0
                .extend_from_slice(external_cc.y0.as_slice());
            self.scratch.cc_x1.clear();
            self.scratch
                .cc_x1
                .extend_from_slice(external_cc.x1.as_slice());
            self.scratch.cc_y1.clear();
            self.scratch
                .cc_y1
                .extend_from_slice(external_cc.y1.as_slice());
            self.scratch.cc_pixels.clear();
            self.scratch
                .cc_pixels
                .extend_from_slice(external_cc.pixels.as_slice());
            self.scratch.mask_ready = true;
            self.scratch.mask_pixels_cached = external_cc.mask_pixels;
            self.scratch.mask_cc_runs_ready = true;
            self.scratch.mask_cc_labels_ready = true;
            self.scratch.mask_cc_run_labels_rooted = false;
            self.scratch.mask_cc_bounds_ready = true;
            self.scratch.trace_current_geom_ready = false;
            self.scratch.trace_current_chains_ready = false;
            self.scratch.trace_current_extrema_ready = false;
            self.scratch.trace_touched_roots.clear();
            for label in 1..self.scratch.cc_parent.len() {
                if self.scratch.cc_pixels.get(label).copied().unwrap_or(0) == 0 {
                    continue;
                }
                let root = eidos_mask::component_label_find_readonly(
                    self.scratch.cc_parent.as_slice(),
                    label,
                );
                if root == label {
                    self.scratch.trace_touched_roots.push(root);
                }
            }
            self.scratch.trace_candidate_roots.clear();
            self.scratch.trace_fused_runs.clear();
            self.scratch.trace_profile_publish_us = 0.0;
            self.scratch.trace_profile_publish_select_us = 0.0;
            self.scratch.trace_profile_publish_row_emit_us = 0.0;
            self.scratch.trace_profile_publish_row_label_us = 0.0;
            self.scratch.trace_profile_publish_top_us = 0.0;
            self.scratch.trace_profile_publish_bottom_us = 0.0;
            self.scratch.trace_profile_publish_top_select_us = 0.0;
            self.scratch.trace_profile_publish_bottom_select_us = 0.0;
            self.scratch.trace_profile_publish_top_row_emit_us = 0.0;
            self.scratch.trace_profile_publish_bottom_row_emit_us = 0.0;
            self.scratch.trace_profile_publish_top_row_label_us = 0.0;
            self.scratch.trace_profile_publish_bottom_row_label_us = 0.0;
            self.scratch.trace_profile_slab_clear_us = 0.0;
            self.scratch.trace_profile_slab_cell_fill_us = 0.0;
            self.scratch.trace_profile_slab_bit_read_us = 0.0;
            self.scratch.trace_profile_slab_run_push_us = 0.0;
            self.scratch.trace_profile_slab_profile_us = 0.0;
            self.scratch.trace_profile_slab_cell_fill_unaccounted_us = 0.0;
            self.scratch.trace_profile_slab_scan_us = 0.0;
            self.scratch.trace_profile_top_slab_clear_us = 0.0;
            self.scratch.trace_profile_bottom_slab_clear_us = 0.0;
            self.scratch.trace_profile_top_slab_cell_fill_us = 0.0;
            self.scratch.trace_profile_bottom_slab_cell_fill_us = 0.0;
            self.scratch.trace_profile_top_slab_bit_read_us = 0.0;
            self.scratch.trace_profile_bottom_slab_bit_read_us = 0.0;
            self.scratch.trace_profile_top_slab_run_push_us = 0.0;
            self.scratch.trace_profile_bottom_slab_run_push_us = 0.0;
            self.scratch.trace_profile_top_slab_profile_us = 0.0;
            self.scratch.trace_profile_bottom_slab_profile_us = 0.0;
            self.scratch.trace_profile_top_slab_cell_fill_unaccounted_us = 0.0;
            self.scratch
                .trace_profile_bottom_slab_cell_fill_unaccounted_us = 0.0;
            self.scratch.trace_profile_top_slab_scan_us = 0.0;
            self.scratch.trace_profile_bottom_slab_scan_us = 0.0;
            self.scratch.trace_emit_profile = Default::default();
            self.scratch.trace_profile_join_us = 0.0;
            self.scratch.trace_profile_workspace_prepare_us = 0.0;
            self.scratch.trace_profile_relabel_us = 0.0;
            self.scratch.trace_profile_root_chain_us = 0.0;
            self.scratch.trace_profile_post_compact_us = 0.0;
            self.scratch.trace_profile_ready_finalize_us = 0.0;
            self.scratch.trace_profile_prebuild_us = 0.0;
            let trace_config = trace_current_labeled_config();
            if trace_config.use_prebuilt_current_geom
                || trace_config.use_prebuilt_current_extrema
                || trace_config.prepared_hull_fast
            {
                let prebuild_start = Instant::now();
                prebuild_current_labeled_run_geometry(self.width, self.height, &mut self.scratch);
                external_trace_prebuild = prebuild_start.elapsed();
            }
            external_cc.mask_pixels
        } else {
            let emit_trace_rois = if direct_emit_frontend_rois() {
                self.emit_rois.clear();
                self.emit_rois
                    .extend(self.scratch.roi_boxes.iter().copied());
                self.emit_rois.as_slice()
            } else {
                self.trace_rois.as_slice()
            };
            #[cfg(feature = "rayon")]
            if let Some(prewake) = packed_prewake.as_mut() {
                prewake.release();
            }
            let replay_iters = direct_emit_replay_iters();
            let mut mask_pixels = 0;
            for _ in 0..replay_iters {
                mask_pixels = emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped(
                    &self.frame,
                    &mut self.scratch,
                    TRACE_MASK_MODE,
                    emit_trace_rois,
                );
            }
            mask_pixels
        };
        let emit_trace_cc_runs = emit_trace_cc_runs_start.elapsed();
        if external_cc.is_some() && self.force_primary_variants_min_cc_labels > 0 {
            let cc_label_count = self.scratch.cc_parent.len().saturating_sub(1);
            let mask_pixels_allowed = self.force_primary_variants_max_mask_pixels == 0
                || trace_mask_pixels <= self.force_primary_variants_max_mask_pixels;
            primary_variants_enabled = primary_variants_enabled
                && cc_label_count >= self.force_primary_variants_min_cc_labels
                && mask_pixels_allowed;
        }
        let trace_publish =
            std::time::Duration::from_secs_f64(self.scratch.trace_profile_publish_us / 1_000_000.0);
        let trace_publish_select = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_select_us / 1_000_000.0,
        );
        let trace_publish_row_emit = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_row_emit_us / 1_000_000.0,
        );
        let trace_publish_row_label = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_row_label_us / 1_000_000.0,
        );
        let trace_publish_top = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_top_us / 1_000_000.0,
        );
        let trace_publish_bottom = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_bottom_us / 1_000_000.0,
        );
        let trace_publish_top_select = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_top_select_us / 1_000_000.0,
        );
        let trace_publish_bottom_select = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_bottom_select_us / 1_000_000.0,
        );
        let trace_publish_top_row_emit = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_top_row_emit_us / 1_000_000.0,
        );
        let trace_publish_bottom_row_emit = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_bottom_row_emit_us / 1_000_000.0,
        );
        let trace_publish_top_row_label = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_top_row_label_us / 1_000_000.0,
        );
        let trace_publish_bottom_row_label = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_publish_bottom_row_label_us / 1_000_000.0,
        );
        let trace_slab_clear = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_clear_us / 1_000_000.0,
        );
        let trace_slab_cell_fill = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_cell_fill_us / 1_000_000.0,
        );
        let trace_slab_bit_read = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_bit_read_us / 1_000_000.0,
        );
        let trace_slab_run_push = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_run_push_us / 1_000_000.0,
        );
        let trace_slab_profile = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_profile_us / 1_000_000.0,
        );
        let trace_slab_cell_fill_unaccounted = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_cell_fill_unaccounted_us / 1_000_000.0,
        );
        let trace_slab_scan = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_slab_scan_us / 1_000_000.0,
        );
        let trace_top_slab_clear = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_clear_us / 1_000_000.0,
        );
        let trace_bottom_slab_clear = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_bottom_slab_clear_us / 1_000_000.0,
        );
        let trace_top_slab_cell_fill = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_cell_fill_us / 1_000_000.0,
        );
        let trace_bottom_slab_cell_fill = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_bottom_slab_cell_fill_us / 1_000_000.0,
        );
        let trace_top_slab_bit_read = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_bit_read_us / 1_000_000.0,
        );
        let trace_bottom_slab_bit_read = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_bottom_slab_bit_read_us / 1_000_000.0,
        );
        let trace_top_slab_run_push = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_run_push_us / 1_000_000.0,
        );
        let trace_bottom_slab_run_push = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_bottom_slab_run_push_us / 1_000_000.0,
        );
        let trace_top_slab_profile = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_profile_us / 1_000_000.0,
        );
        let trace_bottom_slab_profile = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_bottom_slab_profile_us / 1_000_000.0,
        );
        let trace_top_slab_cell_fill_unaccounted = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_cell_fill_unaccounted_us / 1_000_000.0,
        );
        let trace_bottom_slab_cell_fill_unaccounted = std::time::Duration::from_secs_f64(
            self.scratch
                .trace_profile_bottom_slab_cell_fill_unaccounted_us
                / 1_000_000.0,
        );
        let trace_top_slab_scan = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_top_slab_scan_us / 1_000_000.0,
        );
        let trace_bottom_slab_scan = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_bottom_slab_scan_us / 1_000_000.0,
        );
        let trace_join =
            std::time::Duration::from_secs_f64(self.scratch.trace_profile_join_us / 1_000_000.0);
        let trace_workspace_prepare = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_workspace_prepare_us / 1_000_000.0,
        );
        let trace_relabel =
            std::time::Duration::from_secs_f64(self.scratch.trace_profile_relabel_us / 1_000_000.0);
        let trace_root_chain = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_root_chain_us / 1_000_000.0,
        );
        let trace_post_compact = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_post_compact_us / 1_000_000.0,
        );
        let trace_ready_finalize = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_ready_finalize_us / 1_000_000.0,
        );
        let trace_prebuild = external_trace_prebuild
            + std::time::Duration::from_secs_f64(
                self.scratch.trace_profile_prebuild_us / 1_000_000.0,
            );
        filter_trace_touched_roots_by_min_area(&mut self.scratch);
        if prepare_trace_rois_from_current_components(
            &mut self.scratch,
            self.width,
            self.height,
            trace_roi_min_area,
            trace_roi_max_area,
            self.force_trace_component_roi_min_pixels,
            trace_roi_split_size,
            trace_roi_split_pad,
            external_cc.is_some(),
            &mut self.trace_rois,
        ) {
            self.output_rois.clear();
            self.output_rois
                .extend(self.trace_rois.iter().copied().map(frame_roi_from_box));
        }
        let compacted_cc_runs_to_row_spans =
            compact_cc_runs_to_component_row_spans(&mut self.scratch, self.width, self.height);
        if !compacted_cc_runs_to_row_spans {
            let _ = solidify_cc_runs_to_component_bounds(&mut self.scratch, self.height);
        }
        if !compacted_cc_runs_to_row_spans
            && !compact_cc_runs_to_trace_roots(&mut self.scratch, self.height)
        {
            clear_cc_runs_after_prebuilt_geometry(&mut self.scratch, self.height);
        }
        let force_current_boundary_quads =
            self.force_current_boundary_quads && external_cc.is_some();
        let hull_uses_current_runs = !force_current_boundary_quads
            && live_config.append_hull_from_current
            && should_append_component_hull_dp_quad_source(quad_mode);
        let boundary_uses_current_runs = force_current_boundary_quads
            || (live_config.append_hull_from_current
                && live_config.append_current_boundary_extrema
                && should_append_component_boundary_extrema_quad_source(quad_mode));
        let compact_trace_disabled =
            live_config.disable_compact_trace || force_current_boundary_quads;
        let lazy_boundary_compact_runs =
            compact_trace_disabled && hull_uses_current_runs && !boundary_uses_current_runs;
        let compact_runs_needed = !force_current_boundary_quads
            && !lazy_boundary_compact_runs
            && (!compact_trace_disabled || !hull_uses_current_runs || !boundary_uses_current_runs);
        let mut materialize_compact_runs = std::time::Duration::ZERO;
        if compact_runs_needed {
            let materialize_compact_runs_start = Instant::now();
            let _ = materialize_cc_runs_compact_runs(
                &self.frame,
                &mut self.scratch,
                &mut self.binary_runs,
                &mut self.compact_runs,
            )?;
            materialize_compact_runs = materialize_compact_runs_start.elapsed();
        }

        let quad_start = Instant::now();
        let base_trace_roi_area_sum = self
            .trace_rois
            .iter()
            .map(|roi| roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0))
            .sum::<usize>();
        let frame_area = self.width.saturating_mul(self.height).max(1);
        let parallel_trace_area_allowed = live_config.parallel_trace_min_area_x1000 == 0
            || base_trace_roi_area_sum.saturating_mul(1000) / frame_area
                >= live_config.parallel_trace_min_area_x1000;
        let parallel_roi_trace_enabled =
            live_config.parallel_roi_trace && parallel_trace_area_allowed;
        let trace_rois_for_quads = if parallel_roi_trace_enabled
            && prepare_live_parallel_trace_rois(
                self.trace_rois.as_slice(),
                self.width,
                self.height,
                &mut self.parallel_trace_rois,
            ) {
            self.parallel_trace_rois.as_slice()
        } else {
            self.trace_rois.as_slice()
        };
        let trace_roi_count = trace_rois_for_quads.len().max(output_trace_roi_count);
        let trace_roi_area_sum = trace_rois_for_quads
            .iter()
            .map(|roi| roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0))
            .sum::<usize>();
        let trace_roi_area_max = trace_rois_for_quads
            .iter()
            .map(|roi| roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0))
            .max()
            .unwrap_or(0);
        let selective_compact_trace = live_config.selective_compact_trace;
        let append_hull_dp_quads;
        let append_boundary_extrema_quads;
        let mut variant_source_hull_len = 0usize;
        let mut selective_trace_predecode = std::time::Duration::ZERO;
        let trace_compact_quads;

        let _: () = {
            if selective_compact_trace {
                self.roi_quads.items.clear();

                let append_hull_dp_quads_start = Instant::now();
                if !force_current_boundary_quads
                    && live_config.append_hull_from_current
                    && should_append_component_hull_dp_quad_source(quad_mode)
                {
                    trace_current_labeled_fused_runs_component_hull_dp_quads(
                        &mut self.scratch,
                        self.width,
                        self.height,
                        Some(self.frame.gray.as_ref()),
                        trace_rois_for_quads,
                        false,
                        COMPONENT_GATE_MODE,
                        HULL_DP_MIN_BBOX_AREA,
                        hull_dp_row_points,
                        hull_dp_row4_max_rows,
                        hull_dp_max_sampled_rows,
                        &mut self.variant_source_quads,
                    )?;
                    variant_source_hull_len = self.variant_source_quads.items.len();
                    self.roi_quads
                        .items
                        .extend(self.variant_source_quads.items.iter().copied());
                } else {
                    append_component_hull_dp_quad_source_if_enabled(
                        quad_mode,
                        &mut self.component_finder,
                        self.width,
                        self.height,
                        &self.compact_runs,
                        trace_rois_for_quads,
                        &mut self.roi_quads,
                    )?;
                }
                append_hull_dp_quads = append_hull_dp_quads_start.elapsed();

                let append_boundary_extrema_quads_start = Instant::now();
                if self.roi_quads.items.len() <= live_config.boundary_extrema_max_hull_quads {
                    if force_current_boundary_quads
                        || (live_config.append_hull_from_current
                            && live_config.append_current_boundary_extrema
                            && should_append_component_boundary_extrema_quad_source(quad_mode))
                    {
                        append_current_labeled_component_boundary_extrema_quads(
                            &mut self.scratch,
                            self.width,
                            self.height,
                            trace_rois_for_quads,
                            &mut self.roi_quads,
                        )?;
                    } else {
                        append_component_boundary_extrema_quad_source_if_enabled(
                            quad_mode,
                            &mut self.component_finder,
                            self.width,
                            self.height,
                            &self.compact_runs,
                            trace_rois_for_quads,
                            &mut self.roi_quads,
                        )?;
                    }
                }
                append_boundary_extrema_quads = append_boundary_extrema_quads_start.elapsed();

                let selective_trace_predecode_start = Instant::now();
                self.selective_trace_skip_rois.clear();
                self.selective_trace_skip_rois
                    .resize(trace_rois_for_quads.len(), 0);
                self.selective_decode_detections.items.clear();
                if !self.roi_quads.items.is_empty() {
                    dedup_roi_quads_before_decode(&mut self.roi_quads);
                    self.decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: source_frame,
                            quads: &self.roi_quads,
                        },
                        &mut self.selective_decode_detections,
                    )?;
                    let skip_cover = live_config.selective_trace_skip_cover_x100;
                    let _ = mark_trace_rois_for_detection_quads(
                        trace_rois_for_quads,
                        &self.selective_decode_detections,
                        0,
                        self.width,
                        self.height,
                        skip_cover,
                        live_config.selective_trace_large_roi_area,
                        live_config.selective_trace_large_roi_skip_cover_x100,
                        &mut self.selective_trace_skip_rois,
                    )?;
                }
                filter_trace_rois_by_skip(
                    trace_rois_for_quads,
                    self.selective_trace_skip_rois.as_slice(),
                    &mut self.selective_trace_rois,
                );
                selective_trace_predecode = selective_trace_predecode_start.elapsed();

                let trace_compact_quads_start = Instant::now();
                if live_config.disable_compact_trace {
                    self.selective_trace_quads.items.clear();
                } else if self.selective_trace_rois.len() >= 2
                    && self.parallel_roi_trace_workers.len() >= 2
                    && parallel_roi_trace_enabled
                {
                    trace_roi_quads_compact_parallel_two(
                        &mut self.parallel_roi_trace_workers,
                        self.width,
                        self.height,
                        &self.compact_runs,
                        self.selective_trace_rois.as_slice(),
                        trace_roi_min_mask_pixels,
                        trace_crop_foreground,
                        trace_lpt_foreground_weight,
                        trace_lpt_run_weight,
                        parallel_trace_task_count,
                        live_config.trace_compact_i16,
                        &mut self.selective_trace_quads,
                    )?;
                } else {
                    self.selective_trace_quads.items.clear();
                    self.quad_finder
                        .apply_compact_run_rois_quads_into_no_metrics(
                            self.width,
                            self.height,
                            &self.compact_runs,
                            self.selective_trace_rois.as_slice(),
                            trace_roi_min_mask_pixels,
                            trace_crop_foreground,
                            live_config.trace_compact_i16,
                            &mut self.selective_trace_quads,
                        )?;
                }
                self.roi_quads
                    .items
                    .extend(self.selective_trace_quads.items.iter().copied());
                trace_compact_quads = trace_compact_quads_start.elapsed();
            } else {
                if lazy_boundary_compact_runs {
                    trace_compact_quads = std::time::Duration::ZERO;
                    self.roi_quads.items.clear();
                    self.variant_source_quads.items.clear();

                    let append_hull_dp_quads_start = Instant::now();
                    trace_current_labeled_fused_runs_component_hull_dp_quads(
                        &mut self.scratch,
                        self.width,
                        self.height,
                        Some(self.frame.gray.as_ref()),
                        trace_rois_for_quads,
                        false,
                        COMPONENT_GATE_MODE,
                        HULL_DP_MIN_BBOX_AREA,
                        hull_dp_row_points,
                        hull_dp_row4_max_rows,
                        hull_dp_max_sampled_rows,
                        &mut self.variant_source_quads,
                    )?;
                    variant_source_hull_len = self.variant_source_quads.items.len();
                    append_hull_dp_quads = append_hull_dp_quads_start.elapsed();

                    let append_boundary_extrema_quads_start = Instant::now();
                    if self.variant_source_quads.items.len()
                        <= live_config.boundary_extrema_max_hull_quads
                    {
                        let materialize_compact_runs_start = Instant::now();
                        let _ = materialize_cc_runs_compact_runs(
                            &self.frame,
                            &mut self.scratch,
                            &mut self.binary_runs,
                            &mut self.compact_runs,
                        )?;
                        materialize_compact_runs = materialize_compact_runs_start.elapsed();
                        append_component_boundary_extrema_quad_source_if_enabled(
                            quad_mode,
                            &mut self.component_finder,
                            self.width,
                            self.height,
                            &self.compact_runs,
                            trace_rois_for_quads,
                            &mut self.variant_source_quads,
                        )?;
                    }
                    append_boundary_extrema_quads = append_boundary_extrema_quads_start.elapsed();
                    self.roi_quads
                        .items
                        .extend(self.variant_source_quads.items.iter().copied());
                } else if live_config.parallel_quad_sources {
                    self.variant_source_quads.items.clear();
                    let width = self.width;
                    let height = self.height;
                    let compact_runs = &self.compact_runs;
                    let frame_gray = self.frame.gray.as_ref();
                    let trace_rois = trace_rois_for_quads;
                    let trace_workers = &mut self.parallel_roi_trace_workers;
                    let quad_finder = &mut self.quad_finder;
                    let roi_quads = &mut self.roi_quads;
                    let scratch = &mut self.scratch;
                    let component_finder = &mut self.component_finder;
                    let aux_quads = &mut self.variant_source_quads;

                    let (trace_result, aux_result) = crate::parallel::join(
                        || -> Result<std::time::Duration, String> {
                            let trace_compact_quads_start = Instant::now();
                            if live_config.disable_compact_trace {
                                roi_quads.items.clear();
                            } else if trace_rois.len() >= 2
                                && trace_workers.len() >= 2
                                && parallel_roi_trace_enabled
                            {
                                trace_roi_quads_compact_parallel_two(
                                    trace_workers,
                                    width,
                                    height,
                                    compact_runs,
                                    trace_rois,
                                    trace_roi_min_mask_pixels,
                                    trace_crop_foreground,
                                    trace_lpt_foreground_weight,
                                    trace_lpt_run_weight,
                                    parallel_trace_task_count,
                                    live_config.trace_compact_i16,
                                    roi_quads,
                                )
                                .map_err(|err| err.to_string())?;
                            } else {
                                roi_quads.items.clear();
                                quad_finder
                                    .apply_compact_run_rois_quads_into_no_metrics(
                                        width,
                                        height,
                                        compact_runs,
                                        trace_rois,
                                        trace_roi_min_mask_pixels,
                                        trace_crop_foreground,
                                        live_config.trace_compact_i16,
                                        roi_quads,
                                    )
                                    .map_err(|err| err.to_string())?;
                            }
                            Ok(trace_compact_quads_start.elapsed())
                        },
                        || -> Result<(std::time::Duration, std::time::Duration), String> {
                            let append_hull_dp_quads_start = Instant::now();
                            if !force_current_boundary_quads
                                && live_config.append_hull_from_current
                                && should_append_component_hull_dp_quad_source(quad_mode)
                            {
                                trace_current_labeled_fused_runs_component_hull_dp_quads(
                                    scratch,
                                    width,
                                    height,
                                    Some(frame_gray),
                                    trace_rois,
                                    false,
                                    COMPONENT_GATE_MODE,
                                    HULL_DP_MIN_BBOX_AREA,
                                    hull_dp_row_points,
                                    hull_dp_row4_max_rows,
                                    hull_dp_max_sampled_rows,
                                    aux_quads,
                                )
                                .map_err(|err| err.to_string())?;
                            } else {
                                append_component_hull_dp_quad_source_if_enabled(
                                    quad_mode,
                                    component_finder,
                                    width,
                                    height,
                                    compact_runs,
                                    trace_rois,
                                    aux_quads,
                                )
                                .map_err(|err| err.to_string())?;
                            }
                            let hull_elapsed = append_hull_dp_quads_start.elapsed();

                            let append_boundary_extrema_quads_start = Instant::now();
                            if aux_quads.items.len() <= live_config.boundary_extrema_max_hull_quads
                            {
                                if force_current_boundary_quads
                                    || (live_config.append_hull_from_current
                                        && live_config.append_current_boundary_extrema
                                        && should_append_component_boundary_extrema_quad_source(
                                            quad_mode,
                                        ))
                                {
                                    append_current_labeled_component_boundary_extrema_quads(
                                        scratch, width, height, trace_rois, aux_quads,
                                    )
                                    .map_err(|err| err.to_string())?;
                                } else {
                                    append_component_boundary_extrema_quad_source_if_enabled(
                                        quad_mode,
                                        component_finder,
                                        width,
                                        height,
                                        compact_runs,
                                        trace_rois,
                                        aux_quads,
                                    )
                                    .map_err(|err| err.to_string())?;
                                }
                            }
                            Ok((hull_elapsed, append_boundary_extrema_quads_start.elapsed()))
                        },
                    );
                    trace_compact_quads = trace_result.map_err(std::io::Error::other)?;
                    let aux_timings = aux_result.map_err(std::io::Error::other)?;
                    append_hull_dp_quads = aux_timings.0;
                    append_boundary_extrema_quads = aux_timings.1;
                    variant_source_hull_len = self.variant_source_quads.items.len();
                    self.roi_quads
                        .items
                        .extend(self.variant_source_quads.items.iter().copied());
                } else {
                    self.variant_source_quads.items.clear();
                    let trace_compact_quads_start = Instant::now();
                    if live_config.disable_compact_trace {
                        self.roi_quads.items.clear();
                    } else if trace_rois_for_quads.len() >= 2
                        && self.parallel_roi_trace_workers.len() >= 2
                        && parallel_roi_trace_enabled
                    {
                        trace_roi_quads_compact_parallel_two(
                            &mut self.parallel_roi_trace_workers,
                            self.width,
                            self.height,
                            &self.compact_runs,
                            trace_rois_for_quads,
                            trace_roi_min_mask_pixels,
                            trace_crop_foreground,
                            trace_lpt_foreground_weight,
                            trace_lpt_run_weight,
                            parallel_trace_task_count,
                            live_config.trace_compact_i16,
                            &mut self.roi_quads,
                        )?;
                    } else {
                        self.roi_quads.items.clear();
                        self.quad_finder
                            .apply_compact_run_rois_quads_into_no_metrics(
                                self.width,
                                self.height,
                                &self.compact_runs,
                                self.trace_rois.as_slice(),
                                trace_roi_min_mask_pixels,
                                trace_crop_foreground,
                                live_config.trace_compact_i16,
                                &mut self.roi_quads,
                            )?;
                    }
                    trace_compact_quads = trace_compact_quads_start.elapsed();

                    let append_hull_dp_quads_start = Instant::now();
                    if !force_current_boundary_quads
                        && live_config.append_hull_from_current
                        && should_append_component_hull_dp_quad_source(quad_mode)
                    {
                        trace_current_labeled_fused_runs_component_hull_dp_quads(
                            &mut self.scratch,
                            self.width,
                            self.height,
                            Some(self.frame.gray.as_ref()),
                            trace_rois_for_quads,
                            false,
                            COMPONENT_GATE_MODE,
                            HULL_DP_MIN_BBOX_AREA,
                            hull_dp_row_points,
                            hull_dp_row4_max_rows,
                            hull_dp_max_sampled_rows,
                            &mut self.variant_source_quads,
                        )?;
                        variant_source_hull_len = self.variant_source_quads.items.len();
                    } else {
                        append_component_hull_dp_quad_source_if_enabled(
                            quad_mode,
                            &mut self.component_finder,
                            self.width,
                            self.height,
                            &self.compact_runs,
                            trace_rois_for_quads,
                            &mut self.roi_quads,
                        )?;
                    }
                    append_hull_dp_quads = append_hull_dp_quads_start.elapsed();

                    let append_boundary_extrema_quads_start = Instant::now();
                    let boundary_gate_count = if live_config.append_hull_from_current {
                        self.variant_source_quads.items.len()
                    } else {
                        self.roi_quads.items.len()
                    };
                    if boundary_gate_count <= live_config.boundary_extrema_max_hull_quads {
                        if force_current_boundary_quads
                            || (live_config.append_hull_from_current
                                && live_config.append_current_boundary_extrema
                                && should_append_component_boundary_extrema_quad_source(quad_mode))
                        {
                            append_current_labeled_component_boundary_extrema_quads(
                                &mut self.scratch,
                                self.width,
                                self.height,
                                trace_rois_for_quads,
                                &mut self.variant_source_quads,
                            )?;
                        } else {
                            append_component_boundary_extrema_quad_source_if_enabled(
                                quad_mode,
                                &mut self.component_finder,
                                self.width,
                                self.height,
                                &self.compact_runs,
                                trace_rois_for_quads,
                                &mut self.roi_quads,
                            )?;
                        }
                    }
                    append_boundary_extrema_quads = append_boundary_extrema_quads_start.elapsed();
                    if live_config.append_hull_from_current {
                        self.roi_quads
                            .items
                            .extend(self.variant_source_quads.items.iter().copied());
                    }
                }
            }
        };

        let mut roi_quads_deduped = false;
        if live_config.dedup_quads_before_variants && !live_config.skip_quad_dedup {
            dedup_roi_quads_before_decode(&mut self.roi_quads);
            roi_quads_deduped = true;
        }
        filter_candidate_quads_by_shape(
            &mut self.roi_quads,
            live_config.candidate_max_aspect_x100,
            live_config.candidate_min_fill_x1000,
            live_config.candidate_max_side_ratio_x100,
        );
        classify_live_quad_sources(
            &self.roi_quads,
            &self.variant_source_quads,
            variant_source_hull_len,
            &mut self.roi_quad_sources,
        );
        if live_config.candidate_source_shape_filter {
            filter_candidate_quads_by_source_shape(
                &mut self.roi_quads,
                &mut self.roi_quad_sources,
                live_config.candidate_hull_max_aspect_x100,
                live_config.candidate_hull_min_fill_x1000,
                live_config.candidate_hull_max_side_ratio_x100,
                live_config.candidate_boundary_max_aspect_x100,
                live_config.candidate_boundary_min_fill_x1000,
                live_config.candidate_boundary_max_side_ratio_x100,
            );
        }

        let predecode_edge_refine_start = Instant::now();
        if predecode_edge_refine_enabled()
            && refine_predecode_quads_in_place(
                &mut self.roi_quads,
                self.frame.gray.as_ref(),
                self.width,
                self.height,
            ) > 0
        {
            roi_quads_deduped = false;
            classify_live_quad_sources(
                &self.roi_quads,
                &self.variant_source_quads,
                variant_source_hull_len,
                &mut self.roi_quad_sources,
            );
        }
        if adjacent_quad_merge_enabled()
            && append_adjacent_quad_merge_candidates(
                &mut self.roi_quads,
                self.width,
                self.height,
                adjacent_quad_merge_max_added(),
            ) > 0
        {
            roi_quads_deduped = false;
            classify_live_quad_sources(
                &self.roi_quads,
                &self.variant_source_quads,
                variant_source_hull_len,
                &mut self.roi_quad_sources,
            );
        }
        let predecode_edge_refine = predecode_edge_refine_start.elapsed();

        let prepare_variant_source_start = Instant::now();
        if live_config.prepare_variant_source_stats {
            prepare_predecode_variant_source_quads(
                PredecodeVariantSource::All,
                &self.roi_quads,
                &mut self.variant_source_quads,
            );
        } else {
            self.variant_source_quads.items.clear();
        }
        let prepare_variant_source = prepare_variant_source_start.elapsed();
        let roi_quads = quad_start.elapsed();
        let roi_quad_count_before_dedup = self.roi_quads.items.len();
        let variant_source_quad_count = self.variant_source_quads.items.len();

        let decode_start = Instant::now();
        let quad_dedup_start = Instant::now();
        if !live_config.skip_quad_dedup && !roi_quads_deduped {
            dedup_roi_quads_before_decode(&mut self.roi_quads);
            roi_quads_deduped = true;
            classify_live_quad_sources(
                &self.roi_quads,
                &self.variant_source_quads,
                variant_source_hull_len,
                &mut self.roi_quad_sources,
            );
        }
        let quad_dedup = quad_dedup_start.elapsed();
        let roi_quad_count_after_dedup = self.roi_quads.items.len();

        let mut build_primary_variants = std::time::Duration::ZERO;
        let mut primary_variant_quad_count = 0usize;
        if primary_variants_enabled && !fused_primary_variants {
            let build_primary_variants_start = Instant::now();
            build_predecode_quad_variants_with_scratch(
                &self.roi_quads,
                self.width,
                self.height,
                None,
                0.0,
                PREDECODE_SCALES_X100,
                EMPTY_I32,
                EMPTY_I32,
                PREDECODE_SINGLE_SIDE_OFFSETS,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                true,
                PREDECODE_BBOX_SQUARE_SCALES_X100,
                true,
                EMPTY_I32,
                false,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                true,
                PREDECODE_SPLIT_SEGMENTS,
                true,
                220,
                PREDECODE_SPLIT_SCALES_X100,
                PREDECODE_SPLIT_EXTRA_SCALES_X100,
                PREDECODE_SPLIT_EXTRA_SCALE_SEGMENTS,
                PREDECODE_SPLIT_TRANSLATE_OFFSETS,
                true,
                true,
                primary_max_variants,
                0,
                0,
                false,
                None,
                &mut self.variant_quads,
                &mut self.variant_skip_centers,
                &mut self.variant_seen_keys,
            );
            build_primary_variants = build_primary_variants_start.elapsed();
            primary_variant_quad_count = self.variant_quads.items.len();
        } else {
            self.variant_quads.items.clear();
        }

        let debug_decode_quads = live_debug_decode_quads_enabled();
        capture_debug_decode_quads(
            debug_decode_quads,
            &self.roi_quads,
            &mut self.debug_base_decode_quads,
        );
        self.debug_base_extra_decode_quads.items.clear();
        self.debug_lattice_rescue_decode_quads.items.clear();
        self.debug_primary_core_decode_quads.items.clear();
        self.debug_failed_local_decode_quads.items.clear();
        self.debug_failed_extra_perspective_decode_quads
            .items
            .clear();
        self.debug_failed_fine_decode_quads.items.clear();
        self.debug_supplemental_decode_quads.items.clear();
        self.debug_pre_final_detections.items.clear();

        let decode_base_start = Instant::now();
        let decode_base_report = decode_quads_into_union(
            &mut self.decoder,
            if base_extra_decode_enabled {
                Some(&mut self.extra_decoder)
            } else {
                None
            },
            &mut self.extra_detections,
            &mut self.base_extra_decode_quads,
            &mut self.base_primary_decode_keys,
            &base_extra_pregate,
            source_frame,
            &self.roi_quads,
            &self.dictionary_key_bits16,
            &self.dictionary_min_hamming16,
            &mut self.detections,
        )?;
        let decode_base_primary = decode_base_report.primary_elapsed;
        let decode_base_extra_select = decode_base_report.extra_select_elapsed;
        let decode_base_extra = decode_base_report.extra_elapsed;
        let decode_base_extra_publish = decode_base_report.extra_publish_elapsed;
        let decode_base_stats = LiveDecodePassStats::from_union_report(decode_base_report);
        let decode_base = decode_base_start.elapsed();
        let base_extra_decode_quad_count = self.base_extra_decode_quads.items.len();
        capture_debug_decode_quads(
            debug_decode_quads,
            &self.base_extra_decode_quads,
            &mut self.debug_base_extra_decode_quads,
        );

        let mut lattice_rescue_decode_stats = LiveDecodePassStats::default();
        let mut lattice_rescue_decode = Duration::ZERO;
        if live_config.disable_compact_trace && live_config.lattice_rescue {
            self.supplemental_variant_source_quads.items.clear();
            append_lattice_extrapolated_detection_quads(
                &self.detections,
                LatticeExtrapolatedQuadConfig {
                    width: self.width,
                    height: self.height,
                    min_step_px: live_config.lattice_rescue_min_step_px,
                    max_step_px: live_config.lattice_rescue_max_step_px,
                    min_area_ratio: live_config.lattice_rescue_min_area_ratio,
                    skip_center_dist_px: live_config.lattice_rescue_skip_center_px,
                    max_quads: live_config.lattice_rescue_max_quads,
                },
                &mut self.supplemental_variant_source_quads,
            );
            filter_variant_quads_not_near_detections_with_scratch(
                &self.supplemental_variant_source_quads,
                &self.detections,
                live_config.lattice_rescue_skip_center_px,
                &mut self.filtered_variant_quads,
                &mut self.variant_skip_centers,
            );
            let lattice_rescue_decode_start = Instant::now();
            capture_debug_decode_quads(
                debug_decode_quads,
                &self.filtered_variant_quads,
                &mut self.debug_lattice_rescue_decode_quads,
            );
            let lattice_rescue_report = decode_quads_primary_into_union(
                &mut self.decoder,
                if live_config.lattice_rescue_extra_decoder {
                    Some(&mut self.extra_decoder)
                } else {
                    None
                },
                &mut self.base_extra_decode_quads,
                &mut self.base_primary_decode_keys,
                &mut self.selective_decode_detections,
                source_frame,
                &self.filtered_variant_quads,
                &mut self.extra_detections,
                &mut self.detections,
                1,
                &self.dictionary_lookup,
                live_config.lattice_rescue_grid_total,
                live_config.lattice_rescue_grid_border,
                live_config.lattice_rescue_outer_delta,
            )?;
            lattice_rescue_decode_stats =
                LiveDecodePassStats::from_union_report(lattice_rescue_report);
            lattice_rescue_decode = lattice_rescue_decode_start.elapsed();
        }

        let mut filter_primary_variants = std::time::Duration::ZERO;
        let mut pregate_primary_variants = std::time::Duration::ZERO;
        let filtered_primary_variant_quad_count;
        let pregated_primary_variant_quad_count;
        if primary_variants_enabled && fused_primary_variants {
            self.filtered_variant_quads.items.clear();
            let build_primary_variants_start = Instant::now();
            build_predecode_quad_variants_with_frame_pregate(
                source_frame,
                &self.roi_quads,
                self.width,
                self.height,
                Some(&self.detections),
                primary_skip_center_px,
                PREDECODE_SCALES_X100,
                EMPTY_I32,
                EMPTY_I32,
                PREDECODE_SINGLE_SIDE_OFFSETS,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                true,
                PREDECODE_BBOX_SQUARE_SCALES_X100,
                true,
                EMPTY_I32,
                false,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                EMPTY_I32,
                true,
                PREDECODE_SPLIT_SEGMENTS,
                true,
                220,
                PREDECODE_SPLIT_SCALES_X100,
                PREDECODE_SPLIT_EXTRA_SCALES_X100,
                PREDECODE_SPLIT_EXTRA_SCALE_SEGMENTS,
                PREDECODE_SPLIT_TRANSLATE_OFFSETS,
                true,
                true,
                primary_max_variants,
                0,
                0,
                false,
                12,
                0,
                true,
                -1,
                &self.dictionary_key_bits16,
                &self.dictionary_min_hamming16,
                &mut self.pregated_variant_quads,
                &mut self.variant_skip_centers,
                &mut self.variant_seen_keys,
            )?;
            build_primary_variants = build_primary_variants_start.elapsed();
            primary_variant_quad_count = self.pregated_variant_quads.items.len();
            filtered_primary_variant_quad_count = self.pregated_variant_quads.items.len();
            pregated_primary_variant_quad_count = self.pregated_variant_quads.items.len();
        } else {
            let filter_primary_variants_start = Instant::now();
            if primary_variants_enabled {
                filter_variant_quads_not_near_detections_with_scratch(
                    &self.variant_quads,
                    &self.detections,
                    primary_skip_center_px,
                    &mut self.filtered_variant_quads,
                    &mut self.variant_skip_centers,
                );
            } else {
                self.filtered_variant_quads.items.clear();
            }
            filter_primary_variants = filter_primary_variants_start.elapsed();
            filtered_primary_variant_quad_count = self.filtered_variant_quads.items.len();

            let pregate_primary_variants_start = Instant::now();
            if primary_variants_enabled {
                filter_predecode_quads_by_grid_pregate(
                    source_frame,
                    &self.filtered_variant_quads,
                    12,
                    0,
                    true,
                    -1,
                    &self.dictionary_key_bits16,
                    &self.dictionary_min_hamming16,
                    &mut self.pregated_variant_quads,
                )?;
            } else {
                self.pregated_variant_quads.items.clear();
            }
            pregate_primary_variants = pregate_primary_variants_start.elapsed();
            pregated_primary_variant_quad_count = self.pregated_variant_quads.items.len();
        }

        let mut decode_primary_core = Duration::ZERO;
        let mut failed_local_filter_build = Duration::ZERO;
        let mut failed_local_initial_filter = Duration::ZERO;
        let mut failed_local_edge_refine_build = Duration::ZERO;
        let mut failed_local_split_build = Duration::ZERO;
        let mut failed_local_transform_build = Duration::ZERO;
        let mut failed_local_refilter = Duration::ZERO;
        let mut failed_local_decode = Duration::ZERO;
        let mut failed_extra_perspective_build = Duration::ZERO;
        let mut failed_extra_perspective_decode = Duration::ZERO;
        let mut failed_fine_filter_build = Duration::ZERO;
        let mut failed_fine_decode = Duration::ZERO;
        let mut decode_primary_core_stats = LiveDecodePassStats::default();
        let mut failed_local_decode_stats = LiveDecodePassStats::default();
        let mut failed_extra_perspective_decode_stats = LiveDecodePassStats::default();
        let mut failed_fine_decode_stats = LiveDecodePassStats::default();
        let mut failed_local_source_quad_count = 0usize;
        let mut failed_local_variant_quad_count = 0usize;
        let mut failed_local_split_generated_count = 0usize;
        let mut failed_local_split_pregate_attempt_count = 0usize;
        let mut failed_local_split_pregate_reject_count = 0usize;
        let mut failed_local_split_accept_count = 0usize;
        let mut failed_local_split_kind_attempt_counts = [0usize; FAILED_QUAD_SPLIT_KIND_COUNT];
        let mut failed_local_split_kind_accept_counts = [0usize; FAILED_QUAD_SPLIT_KIND_COUNT];
        let mut failed_extra_perspective_quad_count = 0usize;
        let mut failed_fine_source_quad_count = 0usize;
        let mut failed_fine_variant_quad_count = 0usize;
        let mut primary_core_added_detection_count = 0usize;
        let mut failed_local_added_detection_count = 0usize;
        let mut failed_extra_perspective_added_detection_count = 0usize;
        let mut failed_fine_added_detection_count = 0usize;
        if primary_variants_enabled {
            let start = Instant::now();
            let before = self.detections.items.len();
            capture_debug_decode_quads(
                debug_decode_quads,
                &self.pregated_variant_quads,
                &mut self.debug_primary_core_decode_quads,
            );
            let decode_primary_report = decode_quads_primary_into_union(
                &mut self.decoder,
                if variant_extra_decode_enabled {
                    Some(&mut self.extra_decoder)
                } else {
                    None
                },
                &mut self.base_extra_decode_quads,
                &mut self.base_primary_decode_keys,
                &mut self.selective_decode_detections,
                source_frame,
                &self.pregated_variant_quads,
                &mut self.extra_detections,
                &mut self.detections,
                1,
                &self.dictionary_lookup,
                30,
                16,
                0,
            )?;
            decode_primary_core_stats =
                LiveDecodePassStats::from_union_report(decode_primary_report);
            primary_core_added_detection_count = self.detections.items.len().saturating_sub(before);
            decode_primary_core = start.elapsed();
        }
        if failed_quad_local_search_enabled() && supports_16h5_fast_path {
            let start = Instant::now();
            filter_variant_quads_not_near_detections_with_scratch(
                &self.roi_quads,
                &self.detections,
                primary_skip_center_px,
                &mut self.filtered_variant_quads,
                &mut self.variant_skip_centers,
            );
            failed_local_source_quad_count = self.filtered_variant_quads.items.len();
            failed_local_initial_filter = start.elapsed();
            failed_local_filter_build = failed_local_initial_filter;
            let max_variants = failed_quad_local_search_max_variants();
            let local_min_support = failed_quad_local_min_support();
            let local_grid_total = if supports_16h5_fast_path {
                failed_quad_local_search_grid_total()
            } else {
                0
            };
            let local_grid_border = if supports_16h5_fast_path {
                failed_quad_local_search_grid_border()
            } else {
                0
            };
            let local_outer_delta = if supports_16h5_fast_path {
                failed_quad_local_outer_delta()
            } else {
                0
            };
            let pregate_enabled = supports_16h5_fast_path && failed_quad_local_pregate_enabled();
            let pregate_min_delta = if supports_16h5_fast_path {
                failed_quad_local_pregate_min_delta()
            } else {
                0
            };
            let pregate_min_range = if supports_16h5_fast_path {
                failed_quad_local_pregate_min_range()
            } else {
                0
            };
            let pregate_point_exact =
                supports_16h5_fast_path && failed_quad_local_pregate_point_exact();
            let pregate_point_max_hamming = if supports_16h5_fast_path {
                failed_quad_local_pregate_point_max_hamming()
            } else {
                -1
            };
            if failed_quad_local_sequential_enabled() {
                self.variant_quads.items.clear();
                self.variant_quads
                    .items
                    .extend(self.filtered_variant_quads.items.iter().copied());
                let edge_refine_enabled = failed_quad_edge_refine_enabled();
                let edge_refine_after_transforms =
                    failed_quad_edge_refine_after_transforms_enabled();
                if edge_refine_enabled
                    && !edge_refine_after_transforms
                    && !self.variant_quads.items.is_empty()
                {
                    let start = Instant::now();
                    self.pregated_variant_quads.items.clear();
                    append_failed_quad_edge_refined_variants(
                        &self.variant_quads,
                        self.frame.gray.as_ref(),
                        self.width,
                        self.height,
                        max_variants,
                        &mut self.pregated_variant_quads,
                    );
                    failed_local_variant_quad_count = failed_local_variant_quad_count
                        .saturating_add(self.pregated_variant_quads.items.len());
                    let elapsed = start.elapsed();
                    failed_local_edge_refine_build += elapsed;
                    failed_local_filter_build += elapsed;
                    if !self.pregated_variant_quads.items.is_empty() {
                        if debug_decode_quads {
                            self.debug_failed_local_decode_quads
                                .items
                                .extend(self.pregated_variant_quads.items.iter().copied());
                        }
                        let start = Instant::now();
                        let before = self.detections.items.len();
                        let failed_local_report = decode_quads_primary_into_union(
                            &mut self.decoder,
                            if variant_extra_decode_enabled {
                                Some(&mut self.extra_decoder)
                            } else {
                                None
                            },
                            &mut self.base_extra_decode_quads,
                            &mut self.base_primary_decode_keys,
                            &mut self.selective_decode_detections,
                            source_frame,
                            &self.pregated_variant_quads,
                            &mut self.extra_detections,
                            &mut self.detections,
                            local_min_support,
                            &self.dictionary_lookup,
                            local_grid_total,
                            local_grid_border,
                            local_outer_delta,
                        )?;
                        failed_local_decode_stats.add_assign(
                            LiveDecodePassStats::from_union_report(failed_local_report),
                        );
                        let added = self.detections.items.len().saturating_sub(before);
                        failed_local_added_detection_count =
                            failed_local_added_detection_count.saturating_add(added);
                        failed_local_decode += start.elapsed();
                        if added > 0 {
                            let start = Instant::now();
                            filter_variant_quads_not_near_detections_with_scratch(
                                &self.variant_quads,
                                &self.detections,
                                primary_skip_center_px,
                                &mut self.filtered_variant_quads,
                                &mut self.variant_skip_centers,
                            );
                            std::mem::swap(
                                &mut self.variant_quads,
                                &mut self.filtered_variant_quads,
                            );
                            let elapsed = start.elapsed();
                            failed_local_refilter += elapsed;
                            failed_local_filter_build += elapsed;
                        }
                    }
                }
                if failed_quad_local_split_variants_enabled()
                    && !failed_quad_local_split_after_transforms_enabled()
                    && failed_local_variant_quad_count < max_variants
                    && !self.variant_quads.items.is_empty()
                {
                    let start = Instant::now();
                    self.pregated_variant_quads.items.clear();
                    let gray = self.frame.gray.as_ref();
                    let pregate = (pregate_enabled
                        && gray.len() >= self.width.saturating_mul(self.height))
                    .then_some(VariantPregate {
                        data: gray,
                        width: self.width,
                        height: self.height,
                        min_delta: pregate_min_delta,
                        min_range: pregate_min_range,
                        point_exact: pregate_point_exact,
                        point_max_hamming: pregate_point_max_hamming,
                        dictionary_key_bits16: &self.dictionary_key_bits16,
                        dictionary_min_hamming16: &self.dictionary_min_hamming16,
                    });
                    let split_report = append_failed_quad_corner_split_variants(
                        &self.variant_quads,
                        &self.detections,
                        primary_skip_center_px,
                        self.width,
                        self.height,
                        max_variants.saturating_sub(failed_local_variant_quad_count),
                        failed_quad_local_split_max_output_per_source(),
                        failed_quad_local_split_max_attempts_per_source(),
                        pregate,
                        &mut self.pregated_variant_quads,
                        &mut self.variant_skip_centers,
                        &mut self.variant_seen_keys,
                    );
                    failed_local_split_generated_count =
                        failed_local_split_generated_count.saturating_add(split_report.generated);
                    failed_local_split_pregate_attempt_count =
                        failed_local_split_pregate_attempt_count
                            .saturating_add(split_report.pregate_attempts);
                    failed_local_split_pregate_reject_count =
                        failed_local_split_pregate_reject_count
                            .saturating_add(split_report.pregate_rejected);
                    failed_local_split_accept_count =
                        failed_local_split_accept_count.saturating_add(split_report.accepted);
                    for kind in 0..FAILED_QUAD_SPLIT_KIND_COUNT {
                        failed_local_split_kind_attempt_counts[kind] =
                            failed_local_split_kind_attempt_counts[kind]
                                .saturating_add(split_report.kind_attempts[kind]);
                        failed_local_split_kind_accept_counts[kind] =
                            failed_local_split_kind_accept_counts[kind]
                                .saturating_add(split_report.kind_accepts[kind]);
                    }
                    failed_local_variant_quad_count = failed_local_variant_quad_count
                        .saturating_add(self.pregated_variant_quads.items.len());
                    let elapsed = start.elapsed();
                    failed_local_split_build += elapsed;
                    failed_local_filter_build += elapsed;
                    if !self.pregated_variant_quads.items.is_empty() {
                        if debug_decode_quads {
                            self.debug_failed_local_decode_quads
                                .items
                                .extend(self.pregated_variant_quads.items.iter().copied());
                        }
                        let start = Instant::now();
                        let before = self.detections.items.len();
                        let failed_local_report = decode_quads_primary_into_union(
                            &mut self.decoder,
                            if variant_extra_decode_enabled {
                                Some(&mut self.extra_decoder)
                            } else {
                                None
                            },
                            &mut self.base_extra_decode_quads,
                            &mut self.base_primary_decode_keys,
                            &mut self.selective_decode_detections,
                            source_frame,
                            &self.pregated_variant_quads,
                            &mut self.extra_detections,
                            &mut self.detections,
                            local_min_support,
                            &self.dictionary_lookup,
                            local_grid_total,
                            local_grid_border,
                            local_outer_delta,
                        )?;
                        failed_local_decode_stats.add_assign(
                            LiveDecodePassStats::from_union_report(failed_local_report),
                        );
                        let added = self.detections.items.len().saturating_sub(before);
                        failed_local_added_detection_count =
                            failed_local_added_detection_count.saturating_add(added);
                        failed_local_decode += start.elapsed();
                        if added > 0 {
                            let start = Instant::now();
                            filter_variant_quads_not_near_detections_with_scratch(
                                &self.variant_quads,
                                &self.detections,
                                primary_skip_center_px,
                                &mut self.filtered_variant_quads,
                                &mut self.variant_skip_centers,
                            );
                            std::mem::swap(
                                &mut self.variant_quads,
                                &mut self.filtered_variant_quads,
                            );
                            let elapsed = start.elapsed();
                            failed_local_refilter += elapsed;
                            failed_local_filter_build += elapsed;
                        }
                    }
                }
                let mut stop_failed_local = false;
                macro_rules! run_failed_local_transform {
                    ($scale_x100:expr, $dx:expr, $dy:expr) => {{
                        if !stop_failed_local
                            && failed_local_variant_quad_count < max_variants
                            && !self.variant_quads.items.is_empty()
                        {
                            let start = Instant::now();
                            self.pregated_variant_quads.items.clear();
                            if pregate_enabled {
                                append_failed_quad_local_transform_variants_pregated(
                                    &self.variant_quads,
                                    self.frame.gray.as_ref(),
                                    self.width,
                                    self.height,
                                    $scale_x100,
                                    $dx,
                                    $dy,
                                    max_variants.saturating_sub(failed_local_variant_quad_count),
                                    pregate_min_delta,
                                    pregate_min_range,
                                    pregate_point_exact,
                                    pregate_point_max_hamming,
                                    &self.dictionary_key_bits16,
                                    &self.dictionary_min_hamming16,
                                    &mut self.pregated_variant_quads,
                                );
                            } else {
                                append_failed_quad_local_transform_variants(
                                    &self.variant_quads,
                                    self.frame.gray.as_ref(),
                                    self.width,
                                    self.height,
                                    $scale_x100,
                                    $dx,
                                    $dy,
                                    max_variants.saturating_sub(failed_local_variant_quad_count),
                                    &mut self.pregated_variant_quads,
                                );
                            }
                            failed_local_variant_quad_count = failed_local_variant_quad_count
                                .saturating_add(self.pregated_variant_quads.items.len());
                            let elapsed = start.elapsed();
                            failed_local_transform_build += elapsed;
                            failed_local_filter_build += elapsed;
                            if !self.pregated_variant_quads.items.is_empty() {
                                if debug_decode_quads {
                                    self.debug_failed_local_decode_quads
                                        .items
                                        .extend(self.pregated_variant_quads.items.iter().copied());
                                }
                                let start = Instant::now();
                                let before = self.detections.items.len();
                                let failed_local_report = decode_quads_primary_into_union(
                                    &mut self.decoder,
                                    if variant_extra_decode_enabled {
                                        Some(&mut self.extra_decoder)
                                    } else {
                                        None
                                    },
                                    &mut self.base_extra_decode_quads,
                                    &mut self.base_primary_decode_keys,
                                    &mut self.selective_decode_detections,
                                    source_frame,
                                    &self.pregated_variant_quads,
                                    &mut self.extra_detections,
                                    &mut self.detections,
                                    local_min_support,
                                    &self.dictionary_lookup,
                                    local_grid_total,
                                    local_grid_border,
                                    local_outer_delta,
                                )?;
                                failed_local_decode_stats.add_assign(
                                    LiveDecodePassStats::from_union_report(failed_local_report),
                                );
                                let added = self.detections.items.len().saturating_sub(before);
                                failed_local_added_detection_count =
                                    failed_local_added_detection_count.saturating_add(added);
                                failed_local_decode += start.elapsed();
                                if added > 0 {
                                    let start = Instant::now();
                                    filter_variant_quads_not_near_detections_with_scratch(
                                        &self.variant_quads,
                                        &self.detections,
                                        primary_skip_center_px,
                                        &mut self.filtered_variant_quads,
                                        &mut self.variant_skip_centers,
                                    );
                                    std::mem::swap(
                                        &mut self.variant_quads,
                                        &mut self.filtered_variant_quads,
                                    );
                                    let elapsed = start.elapsed();
                                    failed_local_refilter += elapsed;
                                    failed_local_filter_build += elapsed;
                                }
                            }
                            stop_failed_local = failed_local_variant_quad_count >= max_variants
                                || self.variant_quads.items.is_empty();
                        }
                    }};
                }
                if failed_quad_local_transforms_enabled() {
                    for &(scale_x100, dx, dy) in failed_quad_local_selected_profile_transforms() {
                        run_failed_local_transform!(scale_x100, dx, dy);
                    }
                }
                if failed_quad_local_split_variants_enabled()
                    && failed_quad_local_split_after_transforms_enabled()
                    && failed_local_variant_quad_count < max_variants
                    && !self.variant_quads.items.is_empty()
                {
                    let start = Instant::now();
                    self.pregated_variant_quads.items.clear();
                    let gray = self.frame.gray.as_ref();
                    let pregate = (pregate_enabled
                        && gray.len() >= self.width.saturating_mul(self.height))
                    .then_some(VariantPregate {
                        data: gray,
                        width: self.width,
                        height: self.height,
                        min_delta: pregate_min_delta,
                        min_range: pregate_min_range,
                        point_exact: pregate_point_exact,
                        point_max_hamming: pregate_point_max_hamming,
                        dictionary_key_bits16: &self.dictionary_key_bits16,
                        dictionary_min_hamming16: &self.dictionary_min_hamming16,
                    });
                    let split_report = append_failed_quad_corner_split_variants(
                        &self.variant_quads,
                        &self.detections,
                        primary_skip_center_px,
                        self.width,
                        self.height,
                        max_variants.saturating_sub(failed_local_variant_quad_count),
                        failed_quad_local_split_max_output_per_source(),
                        failed_quad_local_split_max_attempts_per_source(),
                        pregate,
                        &mut self.pregated_variant_quads,
                        &mut self.variant_skip_centers,
                        &mut self.variant_seen_keys,
                    );
                    failed_local_split_generated_count =
                        failed_local_split_generated_count.saturating_add(split_report.generated);
                    failed_local_split_pregate_attempt_count =
                        failed_local_split_pregate_attempt_count
                            .saturating_add(split_report.pregate_attempts);
                    failed_local_split_pregate_reject_count =
                        failed_local_split_pregate_reject_count
                            .saturating_add(split_report.pregate_rejected);
                    failed_local_split_accept_count =
                        failed_local_split_accept_count.saturating_add(split_report.accepted);
                    for kind in 0..FAILED_QUAD_SPLIT_KIND_COUNT {
                        failed_local_split_kind_attempt_counts[kind] =
                            failed_local_split_kind_attempt_counts[kind]
                                .saturating_add(split_report.kind_attempts[kind]);
                        failed_local_split_kind_accept_counts[kind] =
                            failed_local_split_kind_accept_counts[kind]
                                .saturating_add(split_report.kind_accepts[kind]);
                    }
                    failed_local_variant_quad_count = failed_local_variant_quad_count
                        .saturating_add(self.pregated_variant_quads.items.len());
                    let elapsed = start.elapsed();
                    failed_local_split_build += elapsed;
                    failed_local_filter_build += elapsed;
                    if !self.pregated_variant_quads.items.is_empty() {
                        if debug_decode_quads {
                            self.debug_failed_local_decode_quads
                                .items
                                .extend(self.pregated_variant_quads.items.iter().copied());
                        }
                        let start = Instant::now();
                        let before = self.detections.items.len();
                        let failed_local_report = decode_quads_primary_into_union(
                            &mut self.decoder,
                            if variant_extra_decode_enabled {
                                Some(&mut self.extra_decoder)
                            } else {
                                None
                            },
                            &mut self.base_extra_decode_quads,
                            &mut self.base_primary_decode_keys,
                            &mut self.selective_decode_detections,
                            source_frame,
                            &self.pregated_variant_quads,
                            &mut self.extra_detections,
                            &mut self.detections,
                            local_min_support,
                            &self.dictionary_lookup,
                            local_grid_total,
                            local_grid_border,
                            local_outer_delta,
                        )?;
                        failed_local_decode_stats.add_assign(
                            LiveDecodePassStats::from_union_report(failed_local_report),
                        );
                        let added = self.detections.items.len().saturating_sub(before);
                        failed_local_added_detection_count =
                            failed_local_added_detection_count.saturating_add(added);
                        failed_local_decode += start.elapsed();
                        if added > 0 {
                            let start = Instant::now();
                            filter_variant_quads_not_near_detections_with_scratch(
                                &self.variant_quads,
                                &self.detections,
                                primary_skip_center_px,
                                &mut self.filtered_variant_quads,
                                &mut self.variant_skip_centers,
                            );
                            std::mem::swap(
                                &mut self.variant_quads,
                                &mut self.filtered_variant_quads,
                            );
                            let elapsed = start.elapsed();
                            failed_local_refilter += elapsed;
                            failed_local_filter_build += elapsed;
                        }
                    }
                }
                if edge_refine_enabled
                    && edge_refine_after_transforms
                    && !self.variant_quads.items.is_empty()
                {
                    let start = Instant::now();
                    self.pregated_variant_quads.items.clear();
                    append_failed_quad_edge_refined_variants(
                        &self.variant_quads,
                        self.frame.gray.as_ref(),
                        self.width,
                        self.height,
                        self.variant_quads.items.len(),
                        &mut self.pregated_variant_quads,
                    );
                    failed_local_variant_quad_count = failed_local_variant_quad_count
                        .saturating_add(self.pregated_variant_quads.items.len());
                    let elapsed = start.elapsed();
                    failed_local_edge_refine_build += elapsed;
                    failed_local_filter_build += elapsed;
                    if !self.pregated_variant_quads.items.is_empty() {
                        if debug_decode_quads {
                            self.debug_failed_local_decode_quads
                                .items
                                .extend(self.pregated_variant_quads.items.iter().copied());
                        }
                        let start = Instant::now();
                        let before = self.detections.items.len();
                        let failed_local_report = decode_quads_primary_into_union(
                            &mut self.decoder,
                            if variant_extra_decode_enabled {
                                Some(&mut self.extra_decoder)
                            } else {
                                None
                            },
                            &mut self.base_extra_decode_quads,
                            &mut self.base_primary_decode_keys,
                            &mut self.selective_decode_detections,
                            source_frame,
                            &self.pregated_variant_quads,
                            &mut self.extra_detections,
                            &mut self.detections,
                            local_min_support,
                            &self.dictionary_lookup,
                            local_grid_total,
                            local_grid_border,
                            local_outer_delta,
                        )?;
                        failed_local_decode_stats.add_assign(
                            LiveDecodePassStats::from_union_report(failed_local_report),
                        );
                        failed_local_added_detection_count = failed_local_added_detection_count
                            .saturating_add(self.detections.items.len().saturating_sub(before));
                        failed_local_decode += start.elapsed();
                    }
                }
            } else {
                let start = Instant::now();
                self.pregated_variant_quads.items.clear();
                append_failed_quad_local_search_variants(
                    &self.filtered_variant_quads,
                    self.width,
                    self.height,
                    max_variants,
                    &mut self.pregated_variant_quads,
                );
                failed_local_variant_quad_count = self.pregated_variant_quads.items.len();
                if pregate_enabled && !self.pregated_variant_quads.items.is_empty() {
                    filter_predecode_quads_by_grid_pregate(
                        source_frame,
                        &self.pregated_variant_quads,
                        pregate_min_delta,
                        pregate_min_range,
                        pregate_point_exact,
                        pregate_point_max_hamming,
                        &self.dictionary_key_bits16,
                        &self.dictionary_min_hamming16,
                        &mut self.variant_quads,
                    )?;
                    std::mem::swap(&mut self.pregated_variant_quads, &mut self.variant_quads);
                    failed_local_variant_quad_count = self.pregated_variant_quads.items.len();
                }
                let elapsed = start.elapsed();
                failed_local_transform_build += elapsed;
                failed_local_filter_build += elapsed;
                if !self.pregated_variant_quads.items.is_empty() {
                    let start = Instant::now();
                    let before = self.detections.items.len();
                    capture_debug_decode_quads(
                        debug_decode_quads,
                        &self.pregated_variant_quads,
                        &mut self.debug_failed_local_decode_quads,
                    );
                    let failed_local_report = decode_quads_primary_into_union(
                        &mut self.decoder,
                        if variant_extra_decode_enabled {
                            Some(&mut self.extra_decoder)
                        } else {
                            None
                        },
                        &mut self.base_extra_decode_quads,
                        &mut self.base_primary_decode_keys,
                        &mut self.selective_decode_detections,
                        source_frame,
                        &self.pregated_variant_quads,
                        &mut self.extra_detections,
                        &mut self.detections,
                        local_min_support,
                        &self.dictionary_lookup,
                        local_grid_total,
                        local_grid_border,
                        local_outer_delta,
                    )?;
                    failed_local_decode_stats =
                        LiveDecodePassStats::from_union_report(failed_local_report);
                    failed_local_added_detection_count =
                        self.detections.items.len().saturating_sub(before);
                    failed_local_decode = start.elapsed();
                }
            }
            let failed_extra_max_variants = failed_quad_extra_perspective_max_variants();
            if failed_extra_max_variants > 0 {
                let start = Instant::now();
                if failed_local_added_detection_count > 0
                    && failed_quad_extra_refilter_after_local_enabled()
                {
                    filter_variant_quads_not_near_detections_with_scratch(
                        &self.roi_quads,
                        &self.detections,
                        primary_skip_center_px,
                        &mut self.filtered_variant_quads,
                        &mut self.variant_skip_centers,
                    );
                }
                self.variant_quads.items.clear();
                append_failed_quad_extra_perspective_probe_variants(
                    &self.filtered_variant_quads,
                    self.width,
                    self.height,
                    failed_extra_max_variants,
                    &mut self.variant_quads,
                );
                failed_extra_perspective_quad_count = self.variant_quads.items.len();
                if failed_quad_extra_pregate_enabled() && !self.variant_quads.items.is_empty() {
                    filter_predecode_quads_by_grid_pregate(
                        source_frame,
                        &self.variant_quads,
                        pregate_min_delta,
                        pregate_min_range,
                        pregate_point_exact,
                        pregate_point_max_hamming,
                        &self.dictionary_key_bits16,
                        &self.dictionary_min_hamming16,
                        &mut self.pregated_variant_quads,
                    )?;
                    std::mem::swap(&mut self.variant_quads, &mut self.pregated_variant_quads);
                    failed_extra_perspective_quad_count = self.variant_quads.items.len();
                }
                failed_extra_perspective_build = start.elapsed();
                if !self.variant_quads.items.is_empty() {
                    let start = Instant::now();
                    let before = self.detections.items.len();
                    capture_debug_decode_quads(
                        debug_decode_quads,
                        &self.variant_quads,
                        &mut self.debug_failed_extra_perspective_decode_quads,
                    );
                    let failed_extra_report = decode_quads_primary_into_union(
                        &mut self.decoder,
                        Some(&mut self.extra_decoder),
                        &mut self.base_extra_decode_quads,
                        &mut self.base_primary_decode_keys,
                        &mut self.selective_decode_detections,
                        source_frame,
                        &self.variant_quads,
                        &mut self.extra_detections,
                        &mut self.detections,
                        1,
                        &self.dictionary_lookup,
                        local_grid_total,
                        local_grid_border,
                        0,
                    )?;
                    failed_extra_perspective_decode_stats =
                        LiveDecodePassStats::from_union_report(failed_extra_report);
                    failed_extra_perspective_added_detection_count =
                        self.detections.items.len().saturating_sub(before);
                    failed_extra_perspective_decode = start.elapsed();
                }
            }
        }
        if supports_16h5_fast_path && failed_quad_fine_search_enabled() {
            let start = Instant::now();
            filter_variant_quads_not_near_detections_with_scratch(
                &self.roi_quads,
                &self.detections,
                primary_skip_center_px,
                &mut self.filtered_variant_quads,
                &mut self.variant_skip_centers,
            );
            failed_fine_source_quad_count = self.filtered_variant_quads.items.len();
            self.pregated_variant_quads.items.clear();
            append_failed_quad_fine_search_variants(
                &self.filtered_variant_quads,
                self.frame.gray.as_ref(),
                self.width,
                self.height,
                failed_quad_fine_search_max_variants(),
                failed_quad_fine_search_min_delta(),
                failed_quad_fine_search_min_range(),
                &self.dictionary_key_bits16,
                &self.dictionary_min_hamming16,
                &mut self.pregated_variant_quads,
            );
            failed_fine_variant_quad_count = self.pregated_variant_quads.items.len();
            failed_fine_filter_build = start.elapsed();
            if !self.pregated_variant_quads.items.is_empty() {
                let start = Instant::now();
                let before = self.detections.items.len();
                capture_debug_decode_quads(
                    debug_decode_quads,
                    &self.pregated_variant_quads,
                    &mut self.debug_failed_fine_decode_quads,
                );
                let failed_fine_report = decode_quads_primary_into_union(
                    &mut self.decoder,
                    if variant_extra_decode_enabled {
                        Some(&mut self.extra_decoder)
                    } else {
                        None
                    },
                    &mut self.base_extra_decode_quads,
                    &mut self.base_primary_decode_keys,
                    &mut self.selective_decode_detections,
                    source_frame,
                    &self.pregated_variant_quads,
                    &mut self.extra_detections,
                    &mut self.detections,
                    1,
                    &self.dictionary_lookup,
                    failed_quad_local_search_grid_total(),
                    failed_quad_local_search_grid_border(),
                    0,
                )?;
                failed_fine_decode_stats =
                    LiveDecodePassStats::from_union_report(failed_fine_report);
                failed_fine_added_detection_count =
                    self.detections.items.len().saturating_sub(before);
                failed_fine_decode = start.elapsed();
            }
        }
        // Keep the legacy bucket aligned with the primary-core path only.
        // Failed-local and fine/extra rescue work have separate timing fields below.
        let decode_primary_variants = decode_primary_core;

        let supplemental_variants = if supports_16h5_fast_path {
            Self::run_supplemental_variants(SupplementalVariantRunArgs {
                source_frame,
                live_config,
                width: self.width,
                height: self.height,
                roi_quads: &self.roi_quads,
                roi_quads_deduped,
                supplemental_variant_source_quads: &mut self.supplemental_variant_source_quads,
                detections: &mut self.detections,
                filtered_variant_quads: &mut self.filtered_variant_quads,
                variant_skip_centers: &mut self.variant_skip_centers,
                dictionary_key_bits16: &self.dictionary_key_bits16,
                dictionary_min_hamming16: self.dictionary_min_hamming16.as_ref(),
                pregated_supplemental_source_quads: &mut self.pregated_supplemental_source_quads,
                supplemental_variant_quads: &mut self.supplemental_variant_quads,
                variant_seen_keys: &mut self.variant_seen_keys,
                pregated_supplemental_variant_quads: &mut self.pregated_supplemental_variant_quads,
                decoder: &mut self.decoder,
                extra_decoder: &mut self.extra_decoder,
                extra_decode_quads: &mut self.base_extra_decode_quads,
                primary_decode_keys: &mut self.base_primary_decode_keys,
                extra_decode_detections: &mut self.selective_decode_detections,
                extra_detections: &mut self.extra_detections,
                dictionary_lookup: &self.dictionary_lookup,
                debug_decode_quads,
                debug_supplemental_decode_quads: &mut self.debug_supplemental_decode_quads,
            })?
        } else {
            self.supplemental_variant_source_quads.items.clear();
            self.pregated_supplemental_source_quads.items.clear();
            self.supplemental_variant_quads.items.clear();
            self.pregated_supplemental_variant_quads.items.clear();
            SupplementalVariantRunReport::default()
        };
        let supplemental_source_quad_count = supplemental_variants.source_quad_count;
        let pregated_supplemental_source_quad_count =
            supplemental_variants.pregated_source_quad_count;
        let supplemental_variant_quad_count = supplemental_variants.variant_quad_count;
        let pregated_supplemental_variant_quad_count =
            supplemental_variants.pregated_variant_quad_count;
        let supplemental_decode_quad_count = supplemental_variants.decode_quad_count;
        let prepare_supplemental_source = supplemental_variants.prepare_source;
        let pregate_supplemental_source = supplemental_variants.pregate_source;
        let build_supplemental_variants = supplemental_variants.build_variants;
        let pregate_supplemental_variants = supplemental_variants.pregate_variants;
        let decode_supplemental_variants = supplemental_variants.decode_variants;
        let supplemental_decode_stats = supplemental_variants.decode_stats;

        capture_debug_decode_detections(
            debug_decode_quads,
            &self.detections,
            &mut self.debug_pre_final_detections,
        );
        let final_postprocess = Self::run_final_postprocess(
            source_frame,
            live_config,
            supports_16h5_fast_path,
            self.decode_guards,
            &mut self.detections,
            &self.roi_quads,
            &self.dictionary_lookup,
            self.width,
            self.height,
            &mut self.same_id_evidence_kept_detections,
            &mut self.same_id_evidence_kept_scores,
            &mut self.cross_id_evidence_scores,
            &mut self.cross_id_kept_scores,
            &mut self.detection_dedup_metas,
            &mut self.final_cleanup_drop,
            &mut self.final_cleanup_metadata,
        )?;
        let decode_post = decode_start.elapsed();

        let (direct_active_cells, direct_full_active_cells, direct_partial_active_cells) =
            direct_active_cell_shape_counts(&self.scratch);
        let timing = LiveFastedgeTiming {
            total: total_start.elapsed(),
            source_setup,
            mask_prep,
            mask_cell_stats,
            mask_grid_build,
            mask_regular_grid,
            mask_shifted_grid,
            mask_emit,
            ccl_roi_select,
            prepare_trace_rois,
            emit_trace_cc_runs,
            materialize_compact_runs,
            roi_quads,
            trace_compact_quads,
            append_hull_dp_quads,
            append_boundary_extrema_quads,
            trace_publish,
            trace_publish_select,
            trace_publish_row_emit,
            trace_publish_row_label,
            trace_publish_top,
            trace_publish_bottom,
            trace_publish_top_select,
            trace_publish_bottom_select,
            trace_publish_top_row_emit,
            trace_publish_bottom_row_emit,
            trace_publish_top_row_label,
            trace_publish_bottom_row_label,
            trace_slab_clear,
            trace_slab_cell_fill,
            trace_slab_bit_read,
            trace_slab_run_push,
            trace_slab_profile,
            trace_slab_cell_fill_unaccounted,
            trace_slab_scan,
            trace_top_slab_clear,
            trace_bottom_slab_clear,
            trace_top_slab_cell_fill,
            trace_bottom_slab_cell_fill,
            trace_top_slab_bit_read,
            trace_bottom_slab_bit_read,
            trace_top_slab_run_push,
            trace_bottom_slab_run_push,
            trace_top_slab_profile,
            trace_bottom_slab_profile,
            trace_top_slab_cell_fill_unaccounted,
            trace_bottom_slab_cell_fill_unaccounted,
            trace_top_slab_scan,
            trace_bottom_slab_scan,
            trace_join,
            trace_workspace_prepare,
            trace_relabel,
            trace_root_chain,
            trace_post_compact,
            trace_ready_finalize,
            trace_prebuild,
            selective_trace_predecode,
            prepare_variant_source,
            predecode_edge_refine,
            decode_post,
            quad_dedup,
            build_primary_variants,
            decode_base,
            decode_base_primary,
            decode_base_extra_select,
            decode_base_extra,
            decode_base_extra_publish,
            filter_primary_variants,
            pregate_primary_variants,
            decode_primary_variants,
            decode_primary_core,
            failed_local_filter_build,
            failed_local_initial_filter,
            failed_local_edge_refine_build,
            failed_local_split_build,
            failed_local_transform_build,
            failed_local_refilter,
            failed_local_decode,
            failed_extra_perspective_build,
            failed_extra_perspective_decode,
            failed_fine_filter_build,
            failed_fine_decode,
            lattice_rescue_decode,
            prepare_supplemental_source,
            pregate_supplemental_source,
            build_supplemental_variants,
            pregate_supplemental_variants,
            decode_supplemental_variants,
            final_postprocess: final_postprocess.total,
            final_outer_border_gate: final_postprocess.outer_border_gate,
            final_fast_fp_gate: final_postprocess.fast_fp_gate,
            final_same_id_geom_alt: final_postprocess.same_id_geom_alt,
            final_same_id_evidence_alt: final_postprocess.same_id_evidence_alt,
            final_cross_id_evidence: final_postprocess.cross_id_evidence,
            final_corrected_edge_filter: final_postprocess.corrected_edge_filter,
            final_detection_dedup: final_postprocess.detection_dedup,
            final_corner_postprocess: final_postprocess.corner_postprocess,
            final_geom_cleanup: final_postprocess.geom_cleanup,
            final_source_quad_snap: final_postprocess.source_quad_snap,
            final_input_detection_count: final_postprocess.input_detection_count,
            final_after_outer_border_gate_count: final_postprocess.after_outer_border_gate_count,
            final_after_fast_fp_gate_count: final_postprocess.after_fast_fp_gate_count,
            final_after_same_id_geom_alt_count: final_postprocess.after_same_id_geom_alt_count,
            final_after_same_id_evidence_alt_count: final_postprocess
                .after_same_id_evidence_alt_count,
            final_after_cross_id_evidence_count: final_postprocess.after_cross_id_evidence_count,
            final_after_corrected_edge_filter_count: final_postprocess
                .after_corrected_edge_filter_count,
            final_after_detection_dedup_count: final_postprocess.after_detection_dedup_count,
            final_after_source_quad_snap_count: final_postprocess.after_source_quad_snap_count,
            final_after_corner_postprocess_count: final_postprocess.after_corner_postprocess_count,
            final_after_geom_cleanup_count: final_postprocess.after_geom_cleanup_count,
            decode_base_stats,
            decode_primary_core_stats,
            failed_local_decode_stats,
            failed_extra_perspective_decode_stats,
            failed_fine_decode_stats,
            supplemental_decode_stats,
            lattice_rescue_decode_stats,
            trace_roi_count,
            roi_quad_count_before_dedup,
            roi_quad_count_after_dedup,
            frame_pixels: self.width.saturating_mul(self.height),
            mask_pixels: self.scratch.mask_pixels_cached.max(trace_mask_pixels),
            direct_active_cells,
            direct_full_active_cells,
            direct_partial_active_cells,
            direct_active_indices: self.scratch.direct_active_indices.len()
                + self.scratch.direct_active_indices_b.len(),
            cc_run_count: self.scratch.cc_runs.len(),
            trace_run_count: self.scratch.trace_runs.len(),
            trace_binary_run_count: self.scratch.trace_binary_runs.len(),
            trace_fused_run_count: self.scratch.trace_fused_runs.len(),
            cc_label_count: self.scratch.cc_parent.len(),
            trace_candidate_root_count: self.scratch.trace_candidate_roots.len(),
            trace_touched_root_count: self.scratch.trace_touched_roots.len(),
            trace_pre_filter_run_count: self.scratch.trace_pre_filter_run_count,
            trace_post_filter_run_count: self.scratch.trace_post_filter_run_count,
            trace_support_filter_dropped_runs: self.scratch.trace_support_filter_dropped_runs,
            trace_support_filter_dropped_pixels: self.scratch.trace_support_filter_dropped_pixels,
            trace_same_candidate_rows: self.scratch.trace_same_candidate_rows,
            trace_same_hit_rows: self.scratch.trace_same_hit_rows,
            trace_same_hit_runs: self.scratch.trace_same_hit_runs,
            trace_label_new_count: self.scratch.trace_label_new_count,
            trace_label_union_count: self.scratch.trace_label_union_count,
            trace_label_find_count: self.scratch.trace_label_find_count,
            trace_label_root_canonical_hit_count: self.scratch.trace_label_root_canonical_hit_count,
            trace_label_root_full_walk_count: self.scratch.trace_label_root_full_walk_count,
            trace_label_previous_scan_count: self.scratch.trace_label_previous_scan_count,
            trace_label_overlap_count: self.scratch.trace_label_overlap_count,
            trace_label_bound_update_count: self.scratch.trace_label_bound_update_count,
            trace_empty_active_band_skip_count: self.scratch.trace_empty_active_band_skip_count,
            trace_empty_active_row_skip_count: self.scratch.trace_empty_active_row_skip_count,
            trace_label_event_run_count: self.scratch.trace_label_event_run_count,
            trace_label_event_union_count: self.scratch.trace_label_event_union_count,
            trace_emit_profile: self.scratch.trace_emit_profile,
            trace_roi_scope_requested: self.scratch.trace_roi_scope_requested,
            trace_roi_scope_used: self.scratch.trace_roi_scope_used,
            trace_roi_scope_full_frame: self.scratch.trace_roi_scope_full_frame,
            trace_roi_scope_selected_area_x1000: self.scratch.trace_roi_scope_selected_area_x1000,
            trace_roi_scope_union_area_x1000: self.scratch.trace_roi_scope_union_area_x1000,
            trace_roi_scope_summed_area_x1000: self.scratch.trace_roi_scope_summed_area_x1000,
            trace_candidate_geom_broad_runs_avoided: self
                .scratch
                .trace_candidate_geom_broad_runs_avoided,
            trace_candidate_geom_bounds_runs_scanned: self
                .scratch
                .trace_candidate_geom_bounds_runs_scanned,
            trace_candidate_geom_touched_roots: self.scratch.trace_candidate_geom_touched_roots,
            trace_candidate_geom_considered_roots: self
                .scratch
                .trace_candidate_geom_considered_roots,
            trace_candidate_geom_candidate_roots: self.scratch.trace_candidate_geom_candidate_roots,
            trace_candidate_geom_input_root_runs: self.scratch.trace_candidate_geom_input_root_runs,
            trace_candidate_geom_reused_root_runs: self
                .scratch
                .trace_candidate_geom_reused_root_runs,
            trace_candidate_geom_skipped_root_runs: self
                .scratch
                .trace_candidate_geom_skipped_root_runs,
            trace_candidate_geom_fallback_prebuild_skipped: self
                .scratch
                .trace_candidate_geom_fallback_prebuild_skipped,
            trace_candidate_geom_ready: self.scratch.trace_candidate_geom_ready,
            compact_run_count: self.compact_runs.runs().len(),
            trace_roi_area_sum,
            trace_roi_area_max,
            variant_source_quad_count,
            primary_variant_quad_count,
            filtered_primary_variant_quad_count,
            pregated_primary_variant_quad_count,
            base_extra_decode_quad_count,
            failed_local_source_quad_count,
            failed_local_variant_quad_count,
            failed_local_split_generated_count,
            failed_local_split_pregate_attempt_count,
            failed_local_split_pregate_reject_count,
            failed_local_split_accept_count,
            failed_local_split_kind_attempt_counts,
            failed_local_split_kind_accept_counts,
            failed_extra_perspective_quad_count,
            failed_fine_source_quad_count,
            failed_fine_variant_quad_count,
            primary_core_added_detection_count,
            failed_local_added_detection_count,
            failed_extra_perspective_added_detection_count,
            failed_fine_added_detection_count,
            supplemental_source_quad_count,
            pregated_supplemental_source_quad_count,
            supplemental_variant_quad_count,
            pregated_supplemental_variant_quad_count,
            supplemental_decode_quad_count,
        };
        Ok(LiveFastedgeOutput {
            rois: self.output_rois.as_slice(),
            quads: &self.roi_quads,
            quad_sources: self.roi_quad_sources.as_slice(),
            decode_debug_quads: LiveDecodeDebugQuads {
                base: &self.debug_base_decode_quads,
                base_extra: &self.debug_base_extra_decode_quads,
                lattice_rescue: &self.debug_lattice_rescue_decode_quads,
                primary_core: &self.debug_primary_core_decode_quads,
                failed_local: &self.debug_failed_local_decode_quads,
                failed_extra_perspective: &self.debug_failed_extra_perspective_decode_quads,
                failed_fine: &self.debug_failed_fine_decode_quads,
                supplemental: &self.debug_supplemental_decode_quads,
                pre_final_detections: &self.debug_pre_final_detections,
            },
            detections: &self.detections,
            cc_runs: self.scratch.cc_runs.as_slice(),
            components: LiveFastedgeComponents {
                parent: self.scratch.cc_parent.as_slice(),
                x0: self.scratch.cc_x0.as_slice(),
                y0: self.scratch.cc_y0.as_slice(),
                x1: self.scratch.cc_x1.as_slice(),
                y1: self.scratch.cc_y1.as_slice(),
                pixels: self.scratch.cc_pixels.as_slice(),
                touched_roots: self.scratch.trace_touched_roots.as_slice(),
            },
            timing,
        })
    }

    pub fn materialize_threshold_mask(&mut self) -> Result<&MaskFrame, Box<dyn std::error::Error>> {
        materialize_live_cc_runs_mask(
            self.width,
            self.height,
            &mut self.scratch,
            &mut self.mask_frame,
        )?;
        Ok(&self.mask_frame)
    }

    fn run_supplemental_variants(
        args: SupplementalVariantRunArgs<'_>,
    ) -> Result<SupplementalVariantRunReport, Box<dyn std::error::Error>> {
        let live_config = args.live_config;
        let source_frame = args.source_frame;
        let mut report = SupplementalVariantRunReport::default();

        if live_config.supplemental_variants_enabled {
            let prepare_supplemental_source_start = Instant::now();
            prepare_supplemental_variant_source_quads(
                PredecodeVariantSource::Trace,
                args.roi_quads,
                args.supplemental_variant_source_quads,
                args.roi_quads_deduped,
            );
            if live_config.supplemental_filter_source_near_detections {
                filter_variant_quads_not_near_detections_with_scratch(
                    args.supplemental_variant_source_quads,
                    args.detections,
                    live_config.supplemental_skip_center_px,
                    args.filtered_variant_quads,
                    args.variant_skip_centers,
                );
                std::mem::swap(
                    args.supplemental_variant_source_quads,
                    args.filtered_variant_quads,
                );
            }
            report.prepare_source = prepare_supplemental_source_start.elapsed();
            report.source_quad_count = args.supplemental_variant_source_quads.items.len();

            let pregate_supplemental_source_start = Instant::now();
            filter_predecode_quads_by_grid_pregate(
                source_frame,
                args.supplemental_variant_source_quads,
                live_config.supplemental_source_pregate_min_delta,
                live_config.supplemental_source_pregate_min_range,
                false,
                -1,
                args.dictionary_key_bits16,
                args.dictionary_min_hamming16,
                args.pregated_supplemental_source_quads,
            )?;
            report.pregate_source = pregate_supplemental_source_start.elapsed();
            report.pregated_source_quad_count = args.pregated_supplemental_source_quads.items.len();

            let build_supplemental_variants_start = Instant::now();
            let supplemental_variant_pregate_fused =
                build_predecode_quad_variants_with_frame_pregate(
                    source_frame,
                    args.pregated_supplemental_source_quads,
                    args.width,
                    args.height,
                    Some(args.detections),
                    live_config.supplemental_skip_center_px,
                    SUPPLEMENTAL_SCALES_X100,
                    EMPTY_I32,
                    EMPTY_I32,
                    PREDECODE_SINGLE_SIDE_OFFSETS,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    true,
                    PREDECODE_BBOX_SQUARE_SCALES_X100,
                    true,
                    EMPTY_I32,
                    false,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    EMPTY_I32,
                    true,
                    SUPPLEMENTAL_SPLIT_SEGMENTS,
                    true,
                    320,
                    SUPPLEMENTAL_SPLIT_SCALES_X100,
                    SUPPLEMENTAL_SPLIT_EXTRA_SCALES_X100,
                    SUPPLEMENTAL_SPLIT_EXTRA_SCALE_SEGMENTS,
                    SUPPLEMENTAL_SPLIT_TRANSLATE_OFFSETS,
                    true,
                    true,
                    live_config.supplemental_max_variants,
                    live_config.supplemental_max_output_per_source,
                    live_config.supplemental_max_attempts_per_source,
                    false,
                    live_config.supplemental_variant_pregate_min_total,
                    live_config.supplemental_variant_pregate_min_border,
                    false,
                    -1,
                    args.dictionary_key_bits16,
                    args.dictionary_min_hamming16,
                    args.supplemental_variant_quads,
                    args.variant_skip_centers,
                    args.variant_seen_keys,
                )?;
            report.build_variants = build_supplemental_variants_start.elapsed();
            report.variant_quad_count = args.supplemental_variant_quads.items.len();

            let supplemental_decode_quads = if supplemental_variant_pregate_fused {
                args.supplemental_variant_quads
            } else {
                let pregate_supplemental_variants_start = Instant::now();
                filter_predecode_quads_by_grid_pregate(
                    source_frame,
                    args.supplemental_variant_quads,
                    live_config.supplemental_variant_pregate_min_total,
                    live_config.supplemental_variant_pregate_min_border,
                    false,
                    -1,
                    args.dictionary_key_bits16,
                    args.dictionary_min_hamming16,
                    args.pregated_supplemental_variant_quads,
                )?;
                report.pregate_variants = pregate_supplemental_variants_start.elapsed();
                report.pregated_variant_quad_count =
                    args.pregated_supplemental_variant_quads.items.len();
                args.pregated_supplemental_variant_quads
            };
            report.decode_quad_count = supplemental_decode_quads.items.len();

            let decode_supplemental_variants_start = Instant::now();
            capture_debug_decode_quads(
                args.debug_decode_quads,
                supplemental_decode_quads,
                args.debug_supplemental_decode_quads,
            );
            let supplemental_decode_report = decode_quads_primary_into_union(
                args.decoder,
                if live_config.variant_extra_decode_enabled {
                    Some(args.extra_decoder)
                } else {
                    None
                },
                args.extra_decode_quads,
                args.primary_decode_keys,
                args.extra_decode_detections,
                source_frame,
                supplemental_decode_quads,
                args.extra_detections,
                args.detections,
                1,
                args.dictionary_lookup,
                32,
                18,
                20,
            )?;
            report.decode_stats =
                LiveDecodePassStats::from_union_report(supplemental_decode_report);
            report.decode_variants = decode_supplemental_variants_start.elapsed();
        } else {
            args.supplemental_variant_source_quads.items.clear();
            args.pregated_supplemental_source_quads.items.clear();
            args.supplemental_variant_quads.items.clear();
            args.pregated_supplemental_variant_quads.items.clear();
        }

        Ok(report)
    }

    #[allow(clippy::too_many_arguments)]
    fn run_final_postprocess(
        source_frame: &FrameLease,
        live_config: LiveFastedgeRuntimeConfig,
        supports_16h5_fast_path: bool,
        decode_guards: Option<crate::fastedge_decode_guards::FastedgeDecodeGate>,
        detections: &mut crate::ArucoDetections,
        source_quads: &ArucoQuads,
        dictionary_lookup: &crate::DictionaryLookupTable,
        width: usize,
        height: usize,
        same_id_evidence_kept_detections: &mut Vec<crate::ArucoDetection2d>,
        same_id_evidence_kept_scores: &mut Vec<crate::DetectionGridEvidenceScore>,
        cross_id_evidence_scores: &mut Vec<crate::DetectionGridEvidenceScore>,
        cross_id_kept_scores: &mut Vec<crate::DetectionGridEvidenceScore>,
        detection_dedup_metas: &mut Vec<crate::DetectionDedupMeta>,
        final_cleanup_drop: &mut Vec<bool>,
        final_cleanup_metadata: &mut Vec<crate::final_geometry_cleanup::FinalGeometryCleanupMeta>,
    ) -> Result<FinalPostprocessTiming, Box<dyn std::error::Error>> {
        let final_postprocess_start = Instant::now();
        let mut timing = FinalPostprocessTiming {
            input_detection_count: detections.items.len(),
            ..FinalPostprocessTiming::default()
        };
        if let Some(gate) = decode_guards {
            crate::fastedge_decode_guards::filter_detections_by_decode_guards(
                source_frame,
                detections,
                gate,
            )?;
        }
        if supports_16h5_fast_path && !live_config.skip_outer_border_gate {
            let start = Instant::now();
            let interior_margin = if live_config.cache_decode_post_env {
                live_config.outer_border_gate_interior_margin
            } else {
                outer_border_gate_interior_margin()
            };
            filter_detections_by_outer_border_gate(source_frame, detections, 8, interior_margin)?;
            timing.outer_border_gate = start.elapsed();
        }
        timing.after_outer_border_gate_count = detections.items.len();
        if supports_16h5_fast_path && !live_config.skip_fast_fp_gate {
            let start = Instant::now();
            if live_config.cache_decode_post_env {
                filter_detections_by_fast_false_positive_gate(
                    source_frame,
                    detections,
                    dictionary_lookup,
                    &live_config.fast_fp_gate,
                )?;
            } else {
                let fast_fp_gate = fast_false_positive_gate_runtime_config();
                filter_detections_by_fast_false_positive_gate(
                    source_frame,
                    detections,
                    dictionary_lookup,
                    &fast_fp_gate,
                )?;
            }
            timing.fast_fp_gate = start.elapsed();
        }
        timing.after_fast_fp_gate_count = detections.items.len();
        if live_config.cache_decode_post_env {
            let start = Instant::now();
            replace_detections_with_same_id_geometry_alternates(
                detections,
                &live_config.same_id_geom_alt,
            );
            timing.same_id_geom_alt = start.elapsed();
            timing.after_same_id_geom_alt_count = detections.items.len();
            if supports_16h5_fast_path {
                let start = Instant::now();
                replace_detections_with_same_id_evidence_alternates(
                    source_frame,
                    detections,
                    dictionary_lookup,
                    &live_config.same_id_evidence_alt,
                    same_id_evidence_kept_detections,
                    same_id_evidence_kept_scores,
                )?;
                timing.same_id_evidence_alt = start.elapsed();
            }
            timing.after_same_id_evidence_alt_count = detections.items.len();
        } else {
            let same_id_geom_alt = same_id_geometry_alternate_config();
            let same_id_evidence_alt = same_id_evidence_alternate_config();
            let start = Instant::now();
            replace_detections_with_same_id_geometry_alternates(detections, &same_id_geom_alt);
            timing.same_id_geom_alt = start.elapsed();
            timing.after_same_id_geom_alt_count = detections.items.len();
            if supports_16h5_fast_path {
                let start = Instant::now();
                replace_detections_with_same_id_evidence_alternates(
                    source_frame,
                    detections,
                    dictionary_lookup,
                    &same_id_evidence_alt,
                    same_id_evidence_kept_detections,
                    same_id_evidence_kept_scores,
                )?;
                timing.same_id_evidence_alt = start.elapsed();
            }
            timing.after_same_id_evidence_alt_count = detections.items.len();
        }
        let early_corner_postprocess = supports_16h5_fast_path
            && early_corner_postprocess_before_dedup_enabled()
            && !live_config.skip_corner_postprocess;
        if early_corner_postprocess {
            let corner_before = corner_trace_enabled_local().then(|| {
                detections
                    .items
                    .iter()
                    .map(|detection| detection.quad)
                    .collect::<Vec<_>>()
            });
            let start = Instant::now();
            let changed = postprocess_detection_corners_if_enabled(
                source_frame,
                detections,
                width,
                height,
                &live_config.corner_postprocess,
            )?;
            timing.corner_postprocess += start.elapsed();
            if let Some(corner_before) = corner_before.as_deref() {
                trace_corner_postprocess_result(
                    "final_corner_postprocess_early",
                    corner_before,
                    detections,
                    changed,
                );
                trace_corner_boundary_alignment(
                    "final_corner_boundary_alignment_early",
                    source_frame,
                    detections,
                    width,
                    height,
                )?;
            }
        }
        if supports_16h5_fast_path {
            let start = Instant::now();
            dedup_cross_id_overlaps_by_grid_evidence(
                source_frame,
                detections,
                dictionary_lookup,
                cross_id_evidence_scores,
                cross_id_kept_scores,
                detection_dedup_metas,
            )?;
            timing.cross_id_evidence = start.elapsed();
        }
        timing.after_cross_id_evidence_count = detections.items.len();
        let start = Instant::now();
        filter_corrected_detections_touching_frame(detections, source_frame);
        timing.corrected_edge_filter = start.elapsed();
        timing.after_corrected_edge_filter_count = detections.items.len();
        if !live_config.skip_detection_dedup {
            let start = Instant::now();
            if live_config.fast_detection_dedup {
                dedup_detections_after_decode_cached_with_scratch(
                    detections,
                    true,
                    detection_dedup_metas,
                );
            } else {
                dedup_detections_after_decode(detections, true, true);
            }
            timing.detection_dedup = start.elapsed();
        }
        timing.after_detection_dedup_count = detections.items.len();
        if supports_16h5_fast_path {
            let start = Instant::now();
            snap_detections_to_source_quads_if_enabled(
                source_frame,
                detections,
                source_quads,
                width,
                height,
            );
            timing.source_quad_snap = start.elapsed();
        }
        timing.after_source_quad_snap_count = detections.items.len();
        if supports_16h5_fast_path
            && !live_config.skip_corner_postprocess
            && !early_corner_postprocess
        {
            let corner_before = corner_trace_enabled_local().then(|| {
                detections
                    .items
                    .iter()
                    .map(|detection| detection.quad)
                    .collect::<Vec<_>>()
            });
            let start = Instant::now();
            let changed = postprocess_detection_corners_if_enabled(
                source_frame,
                detections,
                width,
                height,
                &live_config.corner_postprocess,
            )?;
            timing.corner_postprocess = start.elapsed();
            if let Some(corner_before) = corner_before.as_deref() {
                trace_corner_postprocess_result(
                    "final_corner_postprocess_default",
                    corner_before,
                    detections,
                    changed,
                );
                trace_corner_boundary_alignment(
                    "final_corner_boundary_alignment_default",
                    source_frame,
                    detections,
                    width,
                    height,
                )?;
            }
        }
        timing.after_corner_postprocess_count = detections.items.len();
        if !live_config.skip_final_geom_cleanup {
            let start = Instant::now();
            cleanup_final_detection_geometry_after_corner_refine_with_config_and_scratch(
                detections,
                width,
                height,
                &live_config.final_geom_cleanup,
                final_cleanup_drop,
                final_cleanup_metadata,
            );
            timing.geom_cleanup = start.elapsed();
        }
        timing.after_geom_cleanup_count = detections.items.len();
        timing.total = final_postprocess_start.elapsed();
        Ok(timing)
    }
}
