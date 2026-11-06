pub(crate) fn elapsed_us(start: std::time::Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1_000_000.0
}

pub(crate) fn env_flag(name: &str) -> bool {
    std::env::var_os(name)
        .and_then(|value| {
            value
                .to_str()
                .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        })
        .unwrap_or(false)
}

pub(crate) fn env_flag_default(name: &str, default: bool) -> bool {
    std::env::var_os(name)
        .and_then(|value| {
            value
                .to_str()
                .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        })
        .unwrap_or(default)
}

pub(crate) fn env_usize(name: &str, default: usize) -> usize {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.parse::<usize>().ok()))
        .unwrap_or(default)
}

pub(crate) fn env_u8(name: &str, default: u8) -> u8 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.parse::<u8>().ok()))
        .unwrap_or(default)
}

pub(crate) fn direct_emit_replay_iters() -> usize {
    env_usize("FASTEDGE_DIRECT_EMIT_REPLAY_ITERS", 1).clamp(1, 10_000)
}

fn runtime_string(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

pub(crate) fn parse_runtime_i32_list(name: &str) -> Option<Vec<i32>> {
    let raw = runtime_string(name)?;
    let mut out = Vec::new();
    for part in raw.split([':', ',']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Ok(value) = part.parse::<i32>() {
            out.push(value);
        }
    }
    (!out.is_empty()).then_some(out)
}

pub(crate) fn outer_border_gate_interior_margin() -> i32 {
    env_usize("EIDOS_DECODE_OUTER_BORDER_GATE_INTERIOR_MARGIN", 0) as i32
}

pub(crate) fn predecode_cap_output_variants(pregate_present: bool) -> bool {
    pregate_present && env_flag_default("EIDOS_PREDECODE_CAP_OUTPUT_VARIANTS", true)
}

pub(crate) fn predecode_max_attempt_variants(default: usize) -> usize {
    env_usize("EIDOS_PREDECODE_MAX_ATTEMPT_VARIANTS", default)
}

pub(crate) fn live_base_extra_pregate_config()
-> crate::predecode_variants::LiveBaseExtraPregateConfig {
    let min_delta = env_i16("FASTEDGE_LIVE_BASE_EXTRA_PREGATE_MIN_DELTA", 0);
    let min_range = env_i16("FASTEDGE_LIVE_BASE_EXTRA_PREGATE_MIN_RANGE", 0);
    let point_exact = env_flag("FASTEDGE_LIVE_BASE_EXTRA_PREGATE_POINT_EXACT");
    let point_max_hamming = env_i16("FASTEDGE_LIVE_BASE_EXTRA_PREGATE_POINT_MAX_HAMMING", -1);
    let enabled = crate::predecode_grid_pregate_enabled(min_delta, min_range)
        || crate::predecode_point_pregate_enabled(point_exact, point_max_hamming);
    crate::predecode_variants::LiveBaseExtraPregateConfig {
        min_delta,
        min_range,
        point_exact,
        point_max_hamming,
        enabled,
    }
}

pub(crate) fn quad_dedup_config() -> crate::QuadDedupConfig {
    crate::QuadDedupConfig {
        center_dist_px: env_f32("FASTEDGE_QUAD_DEDUP_CENTER_PX", 16.0),
        min_area_ratio: env_f32("FASTEDGE_QUAD_DEDUP_MIN_AREA_RATIO", 0.35),
        max_corner_dist_px: env_f32("FASTEDGE_QUAD_DEDUP_MAX_CORNER_PX", 32.0),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LiveParallelTraceConfig {
    pub(crate) enabled: bool,
    pub(crate) split_count: usize,
    pub(crate) min_area: usize,
    pub(crate) min_span: usize,
    pub(crate) overlap: usize,
}

pub(crate) fn live_parallel_trace_config() -> LiveParallelTraceConfig {
    LiveParallelTraceConfig {
        enabled: env_flag_default("FASTEDGE_LIVE_PARALLEL_ROI_TRACE", false),
        split_count: env_usize("FASTEDGE_LIVE_PARALLEL_TRACE_SPLITS", 2).clamp(2, 8),
        min_area: env_usize("FASTEDGE_LIVE_PARALLEL_TRACE_MIN_AREA", 260_000),
        min_span: env_usize("FASTEDGE_LIVE_PARALLEL_TRACE_MIN_SPAN", 160),
        overlap: env_usize("FASTEDGE_LIVE_PARALLEL_TRACE_OVERLAP", 128),
    }
}

pub(crate) fn append_component_hull_dp_quad_source_enabled() -> bool {
    env_flag("FASTEDGE_APPEND_COMPONENT_HULL_DP_QUADS")
}

pub(crate) fn append_component_boundary_extrema_quad_source_enabled() -> bool {
    env_flag("FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS")
}

#[cfg(feature = "rayon")]
pub(crate) fn decode_parallel_adaptive_min_quads() -> usize {
    env_usize("EIDOS_DECODE_PARALLEL_ADAPTIVE_MIN_QUADS", 512)
}

pub(crate) fn exact16_fast_probe_mode_name() -> String {
    runtime_string("EIDOS_DECODE_EXACT16_FAST_PROBE").unwrap_or_default()
}

pub(crate) fn live_extra_sample_mode()
-> Result<crate::BitGridSampleMode, Box<dyn std::error::Error>> {
    match runtime_string("FASTEDGE_LIVE_EXTRA_SAMPLE_MODE") {
        Some(value) => crate::parse_bit_grid_sample_mode(&value),
        None => Ok(crate::BitGridSampleMode::Mean3x3BestHammingPerspective),
    }
}

pub(crate) fn live_primary_sample_mode()
-> Result<crate::BitGridSampleMode, Box<dyn std::error::Error>> {
    match runtime_string("FASTEDGE_LIVE_PRIMARY_SAMPLE_MODE") {
        Some(value) => crate::parse_bit_grid_sample_mode(&value),
        None => Ok(crate::BitGridSampleMode::Mean3x3BestHamming),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LiveTraceComponentRoiConfig {
    pub(crate) enabled: bool,
    pub(crate) min_area: usize,
    pub(crate) max_area: usize,
    pub(crate) min_pixels: usize,
    pub(crate) max_density_x1000: usize,
    pub(crate) min_density_x1000: usize,
    pub(crate) max_aspect_x100: usize,
    pub(crate) min_overlap_area: usize,
    pub(crate) min_overlap_x1000: usize,
    pub(crate) clip_to_source_roi: bool,
    pub(crate) pad: usize,
}

pub(crate) fn live_trace_component_roi_config(
    min_area: usize,
    max_area: usize,
    split_pad: usize,
) -> LiveTraceComponentRoiConfig {
    LiveTraceComponentRoiConfig {
        enabled: env_flag("FASTEDGE_TRACE_ROIS_FROM_CURRENT_COMPONENTS"),
        min_area: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MIN_AREA", min_area),
        max_area: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MAX_AREA", max_area),
        min_pixels: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MIN_PIXELS", 0),
        max_density_x1000: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MAX_DENSITY_X1000", 0),
        min_density_x1000: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MIN_DENSITY_X1000", 0),
        max_aspect_x100: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MAX_ASPECT_X100", 0),
        min_overlap_area: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MIN_OVERLAP_AREA", 0),
        min_overlap_x1000: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_MIN_OVERLAP_X1000", 0),
        clip_to_source_roi: env_flag("FASTEDGE_TRACE_COMPONENT_ROI_CLIP_TO_SOURCE"),
        pad: env_usize("FASTEDGE_TRACE_COMPONENT_ROI_PAD", split_pad),
    }
}

pub(crate) fn live_quad_finder_config() -> crate::CandidateQuadFinderConfig {
    crate::CandidateQuadFinderConfig {
        min_width: env_usize("FASTEDGE_LIVE_QUAD_MIN_WIDTH", 4).min(u32::MAX as usize) as u32,
        min_height: env_usize("FASTEDGE_LIVE_QUAD_MIN_HEIGHT", 4).min(u32::MAX as usize) as u32,
        min_points: env_usize("FASTEDGE_LIVE_QUAD_MIN_POINTS", 4),
        contour_algorithm: eidos_contour::ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        douglas_peucker_fraction_x1000: 50,
        douglas_peucker_min_x100: 100,
        preserve_contour_points: false,
        solid_max_side: 0,
        min_side: 0,
        dp_hull_fallback_min_side: 0,
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LiveHullDpSamplingConfig {
    pub(crate) row_points: usize,
    pub(crate) row4_max_rows: usize,
    pub(crate) max_sampled_rows: usize,
}

pub(crate) fn live_hull_dp_sampling_config() -> LiveHullDpSamplingConfig {
    LiveHullDpSamplingConfig {
        row_points: env_usize("FASTEDGE_LIVE_HULL_DP_ROW_POINTS", 4),
        row4_max_rows: env_usize("FASTEDGE_LIVE_HULL_DP_ROW4_MAX_ROWS", 40),
        max_sampled_rows: env_usize("FASTEDGE_LIVE_HULL_DP_MAX_SAMPLED_ROWS", 24),
    }
}

pub(crate) fn direct_emit_frontend_rois() -> bool {
    env_flag("FASTEDGE_DIRECT_EMIT_FRONTEND_ROIS")
}

#[derive(Clone, Debug)]
pub(crate) struct GridCornerRefineConfig {
    pub(crate) enabled: bool,
    pub(crate) min_gain: f32,
    pub(crate) max_center_move: f32,
    pub(crate) max_corner_move: f32,
    pub(crate) scales_x100: Vec<i32>,
    pub(crate) steps: Vec<i32>,
}

pub(crate) fn grid_corner_refine_config() -> GridCornerRefineConfig {
    GridCornerRefineConfig {
        enabled: env_flag("EIDOS_DETECTION_GRID_REFINE"),
        min_gain: env_f32("EIDOS_DETECTION_GRID_REFINE_MIN_GAIN", 3.0),
        max_center_move: env_f32("EIDOS_DETECTION_GRID_REFINE_MAX_CENTER_MOVE", 5.0),
        max_corner_move: env_f32("EIDOS_DETECTION_GRID_REFINE_MAX_CORNER_MOVE", 8.0),
        scales_x100: parse_runtime_i32_list("EIDOS_DETECTION_GRID_REFINE_SCALES_X100")
            .unwrap_or_else(|| vec![96, 100, 104]),
        steps: parse_runtime_i32_list("EIDOS_DETECTION_GRID_REFINE_STEPS")
            .unwrap_or_else(|| vec![2, 1]),
    }
}

pub(crate) fn live_edge_refine_config() -> crate::grid_corner_refine::LiveEdgeRefineConfig {
    let use_side_offsets = env_flag("EIDOS_DETECTION_EDGE_REFINE_SIDE_OFFSETS")
        || runtime_string("EIDOS_DETECTION_EDGE_REFINE_MODE")
            .map(|value| value == "side-offset" || value == "side_offsets")
            .unwrap_or(false);
    crate::grid_corner_refine::LiveEdgeRefineConfig {
        enabled: env_flag("EIDOS_DETECTION_EDGE_REFINE"),
        use_side_offsets,
        use_local_corners: env_flag("EIDOS_DETECTION_EDGE_REFINE_LOCAL_CORNERS"),
        grid_guard: env_flag("EIDOS_DETECTION_EDGE_REFINE_GRID_GUARD"),
        grid_guard_min_gain: env_f32("EIDOS_DETECTION_EDGE_REFINE_GRID_GUARD_MIN_GAIN", 0.5),
        max_uneven_corner_move: env_f32("EIDOS_DETECTION_EDGE_REFINE_MAX_UNEVEN_CORNER_MOVE", 0.0)
            .max(0.0),
        search_px: env_i32("EIDOS_DETECTION_EDGE_REFINE_SEARCH_PX", 3).clamp(2, 48),
        min_side_score: env_f32("EIDOS_DETECTION_EDGE_REFINE_MIN_SIDE_SCORE", 8.0),
        sample_gap: env_f32("EIDOS_DETECTION_EDGE_REFINE_SAMPLE_GAP", 2.0).max(1.0),
        side_sample_divisor: env_f32("EIDOS_DETECTION_EDGE_REFINE_SAMPLE_DIVISOR", 10.0)
            .clamp(2.0, 32.0),
        side_sample_min: env_usize("EIDOS_DETECTION_EDGE_REFINE_SAMPLE_MIN", 4).clamp(3, 64),
        side_sample_max: env_usize("EIDOS_DETECTION_EDGE_REFINE_SAMPLE_MAX", 8).clamp(4, 48),
        closest_strong: env_flag("EIDOS_DETECTION_EDGE_REFINE_CLOSEST_STRONG"),
        outermost: env_flag("EIDOS_DETECTION_EDGE_REFINE_OUTERMOST"),
    }
}

pub(crate) fn large_edge_repair_config() -> (
    bool,
    f32,
    f32,
    f32,
    f32,
    f32,
    f32,
    f32,
    usize,
    crate::grid_corner_refine::LiveEdgeRefineConfig,
) {
    let enabled = env_flag_default("EIDOS_DETECTION_LARGE_EDGE_REPAIR", false);
    let min_side = env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MIN_SIDE", 120.0).max(8.0);
    let min_frame_frac =
        env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MIN_FRAME_FRAC", 0.0).clamp(0.0, 1.0);
    let min_move = env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MIN_MOVE", 1.0).max(0.0);
    let max_move = env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MAX_MOVE", 0.0).max(0.0);
    let min_area_ratio =
        env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MIN_AREA_RATIO", 0.60).clamp(0.0, 10.0);
    let max_area_ratio =
        env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MAX_AREA_RATIO", 1.60).clamp(0.0, 10.0);
    let target_border_below = env_f32(
        "EIDOS_DETECTION_LARGE_EDGE_REPAIR_TARGET_BORDER_BELOW",
        20.0,
    );
    let max_detections = env_usize("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MAX_DETECTIONS", 2);
    let config = crate::grid_corner_refine::LiveEdgeRefineConfig {
        enabled,
        use_side_offsets: true,
        use_local_corners: false,
        grid_guard: env_flag_default("EIDOS_DETECTION_LARGE_EDGE_REPAIR_GRID_GUARD", true),
        grid_guard_min_gain: env_f32(
            "EIDOS_DETECTION_LARGE_EDGE_REPAIR_GRID_GUARD_MIN_GAIN",
            -20.0,
        ),
        max_uneven_corner_move: env_f32(
            "EIDOS_DETECTION_LARGE_EDGE_REPAIR_MAX_UNEVEN_CORNER_MOVE",
            0.0,
        )
        .max(0.0),
        search_px: env_i32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_SEARCH_PX", 20).clamp(2, 48),
        min_side_score: env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_MIN_SIDE_SCORE", 1.0),
        sample_gap: env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_SAMPLE_GAP", 2.0).max(1.0),
        side_sample_divisor: env_f32("EIDOS_DETECTION_LARGE_EDGE_REPAIR_SAMPLE_DIVISOR", 10.0)
            .clamp(2.0, 32.0),
        side_sample_min: env_usize("EIDOS_DETECTION_LARGE_EDGE_REPAIR_SAMPLE_MIN", 8).clamp(3, 64),
        side_sample_max: env_usize("EIDOS_DETECTION_LARGE_EDGE_REPAIR_SAMPLE_MAX", 24).clamp(4, 48),
        closest_strong: env_flag("EIDOS_DETECTION_LARGE_EDGE_REPAIR_CLOSEST_STRONG"),
        outermost: env_flag("EIDOS_DETECTION_LARGE_EDGE_REPAIR_OUTERMOST"),
    };
    (
        enabled,
        min_side,
        min_frame_frac,
        min_move,
        max_move,
        min_area_ratio,
        max_area_ratio,
        target_border_below,
        max_detections,
        config,
    )
}

pub(crate) fn small_shift_repair_config() -> (bool, f32, f32, i32, f32, f32, f32) {
    (
        env_flag_default("EIDOS_DETECTION_SMALL_SHIFT_REPAIR", false),
        env_f32("EIDOS_DETECTION_SMALL_SHIFT_REPAIR_MIN_SIDE", 31.0).max(1.0),
        env_f32("EIDOS_DETECTION_SMALL_SHIFT_REPAIR_MAX_SIDE", 34.0).max(1.0),
        env_i32("EIDOS_DETECTION_SMALL_SHIFT_REPAIR_MAX_SHIFT", 2).clamp(1, 12),
        env_f32("EIDOS_DETECTION_SMALL_SHIFT_REPAIR_BORDER_BELOW", 35.0),
        env_f32("EIDOS_DETECTION_SMALL_SHIFT_REPAIR_MIN_BORDER_GAIN", 5.0),
        env_f32("EIDOS_DETECTION_SMALL_SHIFT_REPAIR_GRID_MIN_DELTA", -2.0),
    )
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PathologyCornerRepairConfig {
    pub(crate) enabled: bool,
    pub(crate) shadow: bool,
    pub(crate) min_side_max: f32,
    pub(crate) max_side_max: f32,
    pub(crate) target_border_below: f32,
    pub(crate) frame_margin: i32,
    pub(crate) max_move: f32,
    pub(crate) max_center: f32,
    pub(crate) min_area_ratio: f32,
    pub(crate) max_area_ratio: f32,
    pub(crate) min_gain: f32,
    pub(crate) side_search_px: i32,
    pub(crate) side_sample_divisor: f32,
    pub(crate) side_sample_max: usize,
}

pub(crate) fn pathology_corner_repair_config() -> PathologyCornerRepairConfig {
    PathologyCornerRepairConfig {
        enabled: env_flag_default("EIDOS_DETECTION_PATHOLOGY_CORNER_REPAIR", false),
        shadow: env_flag("EIDOS_DETECTION_PATHOLOGY_CORNER_REPAIR_SHADOW"),
        min_side_max: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MIN_SIDE_MAX", 72.0).max(1.0),
        max_side_max: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MAX_SIDE_MAX", 360.0).max(1.0),
        target_border_below: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_BORDER_BELOW", 28.0),
        frame_margin: env_i32("EIDOS_DETECTION_PATHOLOGY_CORNER_FRAME_MARGIN", 8).clamp(0, 48),
        max_move: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MAX_MOVE", 18.0).max(0.0),
        max_center: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MAX_CENTER_MOVE", 8.0).max(0.0),
        min_area_ratio: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MIN_AREA_RATIO", 0.75)
            .clamp(0.0, 10.0),
        max_area_ratio: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MAX_AREA_RATIO", 1.35)
            .clamp(0.0, 10.0),
        min_gain: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_MIN_GAIN", 3.0),
        side_search_px: env_i32("EIDOS_DETECTION_PATHOLOGY_CORNER_SEARCH_PX", 14).clamp(2, 48),
        side_sample_divisor: env_f32("EIDOS_DETECTION_PATHOLOGY_CORNER_SAMPLE_DIVISOR", 10.0)
            .clamp(2.0, 32.0),
        side_sample_max: env_usize("EIDOS_DETECTION_PATHOLOGY_CORNER_SAMPLE_MAX", 16).clamp(4, 48),
    }
}

pub(crate) fn frame_clipped_corner_repair_config() -> (bool, i32, f32) {
    (
        env_flag_default("EIDOS_DETECTION_FRAME_CLIPPED_CORNER_REPAIR", true),
        env_i32("EIDOS_DETECTION_FRAME_CLIPPED_CORNER_MARGIN", 4).clamp(1, 12),
        env_f32("EIDOS_DETECTION_FRAME_CLIPPED_CORNER_SHORT_RATIO", 0.86).clamp(0.50, 1.00),
    )
}

pub(crate) fn edge_refine_scan_config() -> (i32, f32, bool, bool) {
    (
        env_i32("EIDOS_DETECTION_EDGE_REFINE_SEARCH_PX", 8).clamp(2, 48),
        env_f32("EIDOS_DETECTION_EDGE_REFINE_MIN_GRADIENT", 12.0),
        env_flag("EIDOS_DETECTION_EDGE_REFINE_CLOSEST_STRONG"),
        env_flag("EIDOS_DETECTION_EDGE_REFINE_OUTERMOST"),
    )
}

pub(crate) fn local_corner_refine_config() -> (i32, f32) {
    (
        env_i32("EIDOS_DETECTION_EDGE_REFINE_LOCAL_SEARCH_PX", 6).clamp(1, 12),
        env_f32("EIDOS_DETECTION_EDGE_REFINE_LOCAL_MIN_GAIN", 3.0),
    )
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CollapsedQuadRepairConfig {
    pub(crate) max_move: f32,
    pub(crate) max_center: f32,
    pub(crate) min_gain: f32,
    pub(crate) min_changed_move: f32,
    pub(crate) min_area_ratio: f32,
    pub(crate) max_area_ratio: f32,
}

pub(crate) fn collapsed_quad_repair_config(side: f32) -> CollapsedQuadRepairConfig {
    let max_move = env_f32(
        "EIDOS_COLLAPSED_QUAD_REPAIR_MAX_MOVE",
        13.0_f32.min(6.0_f32.max(side * 0.20)),
    );
    CollapsedQuadRepairConfig {
        max_move,
        max_center: env_f32(
            "EIDOS_COLLAPSED_QUAD_REPAIR_MAX_CENTER_MOVE",
            (max_move * 0.75).min(8.0),
        ),
        min_gain: env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MIN_GAIN", 6.0),
        min_changed_move: env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MIN_CHANGED_MOVE", 1.5),
        min_area_ratio: env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MIN_AREA_RATIO", 0.90),
        max_area_ratio: env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MAX_AREA_RATIO", 1.24),
    }
}

pub(crate) fn collapsed_quad_repair_border_weight() -> f32 {
    env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_BORDER_WEIGHT", 0.20)
}

pub(crate) fn collapsed_quad_repair_local_component_config() -> (f32, f32, bool) {
    (
        env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_PAD_RATIO", 0.26).max(0.0),
        env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_QUANTILE", 0.35).clamp(0.02, 0.80),
        !env_flag("EIDOS_COLLAPSED_QUAD_REPAIR_NO_CLOSE_3X3"),
    )
}

pub(crate) fn collapsed_quad_pathology_config() -> (f32, f32, f32) {
    (
        env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MIN_OPP_LEN", 0.24),
        env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MIN_OPP_ANGLE", 18.0),
        env_f32("EIDOS_COLLAPSED_QUAD_REPAIR_MIN_DIAG_RATIO", 1.18),
    )
}

pub(crate) fn fast_detection_dedup_enabled() -> bool {
    env_flag("FASTEDGE_FAST_DETECTION_DEDUP")
}

pub(crate) fn live_corner_postprocess_config()
-> crate::final_geometry_refine::LiveCornerPostprocessConfig {
    let frame_clipped_repair = frame_clipped_corner_repair_config();
    let small_shift_repair_enabled = small_shift_repair_config().0;
    let pathology_repair_enabled = pathology_corner_repair_config().enabled;
    let large_edge_repair_enabled = large_edge_repair_config().0;
    crate::final_geometry_refine::LiveCornerPostprocessConfig {
        edge_refine: live_edge_refine_config(),
        grid_refine_enabled: env_flag("EIDOS_DETECTION_GRID_REFINE"),
        collapsed_repair_enabled: env_flag("EIDOS_DETECTION_COLLAPSED_QUAD_REPAIR"),
        spike_corner_repair_enabled: env_flag_default("EIDOS_DETECTION_SPIKE_CORNER_REPAIR", true),
        guarded_corner_select_enabled: env_flag("EIDOS_DETECTION_GUARDED_CORNER_SELECT"),
        post_scale_x100: env_usize("EIDOS_DETECTION_POST_SCALE_X100", 100),
        post_scale_min_frame_margin: env_usize("EIDOS_DETECTION_POST_SCALE_MIN_FRAME_MARGIN", 4)
            as i32,
        frame_clipped_repair,
        small_shift_repair_enabled,
        pathology_repair_enabled,
        large_edge_repair_enabled,
        marker_order_enabled: crate::final_geometry_refine::marker_order_detection_corners_enabled(
        ),
    }
}

pub(crate) fn final_geometry_cleanup_config() -> crate::FinalGeometryCleanupConfig {
    crate::FinalGeometryCleanupConfig {
        enabled: env_flag_default("EIDOS_DETECTION_FINAL_GEOM_CLEANUP", true),
        drop_right_edge_partial: env_flag_default(
            "EIDOS_DETECTION_FINAL_DROP_RIGHT_EDGE_PARTIAL",
            true,
        ),
        right_edge_margin: env_usize("EIDOS_DETECTION_FINAL_RIGHT_EDGE_MARGIN", 5) as i32,
        right_edge_center_frac: env_f32("EIDOS_DETECTION_FINAL_RIGHT_EDGE_CENTER_FRAC", 0.94),
        right_edge_max_poly_area: env_f32(
            "EIDOS_DETECTION_FINAL_RIGHT_EDGE_MAX_POLY_AREA",
            9_000.0,
        ),
        right_edge_max_bbox_area: env_f32(
            "EIDOS_DETECTION_FINAL_RIGHT_EDGE_MAX_BBOX_AREA",
            12_000.0,
        ),
        right_edge_min_y_frac: env_f32("EIDOS_DETECTION_FINAL_RIGHT_EDGE_MIN_Y_FRAC", 0.25),
        right_edge_max_y_frac: env_f32("EIDOS_DETECTION_FINAL_RIGHT_EDGE_MAX_Y_FRAC", 0.75),
        drop_cross_id_overlap: env_flag_default(
            "EIDOS_DETECTION_FINAL_DROP_CROSS_ID_OVERLAP",
            true,
        ),
        cross_id_min_bbox_iou: env_f32("EIDOS_DETECTION_FINAL_CROSS_ID_MIN_BBOX_IOU", 0.45),
        cross_id_min_area_ratio: env_f32("EIDOS_DETECTION_FINAL_CROSS_ID_MIN_AREA_RATIO", 0.30)
            .clamp(0.0, 1.0),
        drop_multi_containers: env_flag_default(
            "EIDOS_DETECTION_FINAL_DROP_MULTI_CONTAINERS",
            true,
        ),
        container_min_area: env_f32("EIDOS_DETECTION_FINAL_CONTAINER_MIN_AREA", 2_500.0),
        container_max_child_area_ratio: env_f32(
            "EIDOS_DETECTION_FINAL_CONTAINER_MAX_CHILD_AREA_RATIO",
            0.65,
        )
        .clamp(0.0, 1.0),
        container_min_children: env_usize("EIDOS_DETECTION_FINAL_CONTAINER_MIN_CHILDREN", 2),
        container_one_child_sliver_min_area: env_f32(
            "EIDOS_DETECTION_FINAL_CONTAINER_ONE_CHILD_SLIVER_MIN_AREA",
            6_000.0,
        ),
        container_one_child_sliver_min_aspect: env_f32(
            "EIDOS_DETECTION_FINAL_CONTAINER_ONE_CHILD_SLIVER_MIN_ASPECT",
            3.0,
        ),
        drop_pathological_slivers: env_flag_default(
            "EIDOS_DETECTION_FINAL_DROP_PATHOLOGICAL_SLIVERS",
            true,
        ),
        pathological_sliver_min_aspect: env_f32(
            "EIDOS_DETECTION_FINAL_PATHOLOGICAL_SLIVER_MIN_ASPECT",
            4.0,
        ),
        pathological_sliver_hamming_min_aspect: env_f32(
            "EIDOS_DETECTION_FINAL_PATHOLOGICAL_SLIVER_HAMMING_MIN_ASPECT",
            3.5,
        ),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GuardedCornerRefineConfig {
    pub(crate) enabled: bool,
    pub(crate) min_gain: f32,
    pub(crate) use_threshold_outer: bool,
    pub(crate) use_grid: bool,
    pub(crate) use_side_offset: bool,
    pub(crate) use_side_pair: bool,
    pub(crate) use_local: bool,
    pub(crate) target_border_below: f32,
    pub(crate) target_hamming_min: u8,
    pub(crate) target_hamming_max: u8,
    pub(crate) target_sparse_max_detections: usize,
    pub(crate) target_min_side: f32,
    pub(crate) target_frame_margin: i32,
    pub(crate) target_collapsed: bool,
    pub(crate) max_detections: usize,
}

pub(crate) fn guarded_corner_refine_config() -> GuardedCornerRefineConfig {
    GuardedCornerRefineConfig {
        enabled: env_flag("EIDOS_DETECTION_GUARDED_CORNER_SELECT"),
        min_gain: env_f32("EIDOS_GUARDED_CORNER_MIN_GAIN", 20.0),
        use_threshold_outer: env_flag_default("EIDOS_GUARDED_CORNER_USE_THRESHOLD_OUTER", true),
        use_grid: env_flag_default("EIDOS_GUARDED_CORNER_USE_GRID", true),
        use_side_offset: env_flag_default("EIDOS_GUARDED_CORNER_USE_SIDE_OFFSET", true),
        use_side_pair: env_flag("EIDOS_GUARDED_CORNER_USE_SIDE_PAIR"),
        use_local: env_flag("EIDOS_GUARDED_CORNER_USE_LOCAL"),
        target_border_below: env_f32("EIDOS_GUARDED_CORNER_TARGET_BORDER_BELOW", 0.0),
        target_hamming_min: env_usize("EIDOS_GUARDED_CORNER_TARGET_HAMMING_MIN", 0).min(255) as u8,
        target_hamming_max: env_usize("EIDOS_GUARDED_CORNER_TARGET_HAMMING_MAX", 255).min(255)
            as u8,
        target_sparse_max_detections: env_usize(
            "EIDOS_GUARDED_CORNER_TARGET_SPARSE_MAX_DETECTIONS",
            0,
        ),
        target_min_side: env_f32("EIDOS_GUARDED_CORNER_TARGET_MIN_SIDE", 0.0).max(0.0),
        target_frame_margin: env_i32("EIDOS_GUARDED_CORNER_TARGET_FRAME_MARGIN", -1),
        target_collapsed: env_flag("EIDOS_GUARDED_CORNER_TARGET_COLLAPSED"),
        max_detections: env_usize("EIDOS_GUARDED_CORNER_MAX_DETECTIONS", 0),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GuardedCornerCandidateConfig {
    pub(crate) max_move: f32,
    pub(crate) max_center: f32,
    pub(crate) frame_margin: f32,
    pub(crate) min_area_ratio: f32,
    pub(crate) max_area_ratio: f32,
}

pub(crate) fn guarded_corner_candidate_config() -> GuardedCornerCandidateConfig {
    GuardedCornerCandidateConfig {
        max_move: env_f32("EIDOS_GUARDED_CORNER_MAX_MOVE", 10.5),
        max_center: env_f32("EIDOS_GUARDED_CORNER_MAX_CENTER_MOVE", 2.4),
        frame_margin: env_f32("EIDOS_GUARDED_CORNER_FRAME_MARGIN", 4.0),
        min_area_ratio: env_f32("EIDOS_GUARDED_CORNER_MIN_AREA_RATIO", 0.94),
        max_area_ratio: env_f32("EIDOS_GUARDED_CORNER_MAX_AREA_RATIO", 1.16),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GuardedCornerScoreConfig {
    pub(crate) border_weight: f32,
    pub(crate) move_penalty: f32,
    pub(crate) center_penalty: f32,
}

pub(crate) fn guarded_corner_score_config() -> GuardedCornerScoreConfig {
    GuardedCornerScoreConfig {
        border_weight: env_f32("EIDOS_GUARDED_CORNER_BORDER_WEIGHT", 2.2),
        move_penalty: env_f32("EIDOS_GUARDED_CORNER_MOVE_PENALTY", 0.20),
        center_penalty: env_f32("EIDOS_GUARDED_CORNER_CENTER_PENALTY", 0.12),
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GuardedThresholdOuterConfig {
    pub(crate) search: i32,
    pub(crate) samples: usize,
    pub(crate) min_delta: f32,
    pub(crate) min_fraction: f32,
}

pub(crate) fn guarded_threshold_outer_config() -> GuardedThresholdOuterConfig {
    GuardedThresholdOuterConfig {
        search: env_i32("EIDOS_GUARDED_CORNER_THRESHOLD_SEARCH_PX", 6).clamp(2, 14),
        samples: env_usize("EIDOS_GUARDED_CORNER_THRESHOLD_SAMPLES", 10).clamp(4, 24),
        min_delta: env_f32("EIDOS_GUARDED_CORNER_THRESHOLD_MIN_DELTA", 8.0),
        min_fraction: env_f32("EIDOS_GUARDED_CORNER_THRESHOLD_MIN_FRACTION", 0.45).clamp(0.10, 1.0),
    }
}

pub(crate) fn direct_mask_run_tuning(
    mask_tile: usize,
    threshold: u8,
    min_range: u8,
) -> eidos_mask::TraceDirectMaskRunTuning {
    eidos_mask::TraceDirectMaskRunTuning {
        mask_tile,
        threshold,
        min_range,
        run_merge_gap: env_usize("FASTEDGE_DIRECT_RUN_MERGE_GAP", 0),
        min_dark_pixels: env_usize("FASTEDGE_DIRECT_CELL_MIN_DARK", 0),
        min_mixed_cell_range: env_u8("FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE", 0),
        count_pixels: env_flag("FASTEDGE_DIRECT_COUNT_MASK_PIXELS"),
    }
}

pub(crate) fn direct_lean_config() -> eidos_mask::TraceLabeledRowrunRangeLeanCleanConfig {
    static CACHED: std::sync::OnceLock<eidos_mask::TraceLabeledRowrunRangeLeanCleanConfig> =
        std::sync::OnceLock::new();
    if env_flag_default("FASTEDGE_DIRECT_LEAN_CACHE_ENV", true) {
        *CACHED.get_or_init(direct_lean_config_from_env)
    } else {
        direct_lean_config_from_env()
    }
}

fn direct_lean_config_from_env() -> eidos_mask::TraceLabeledRowrunRangeLeanCleanConfig {
    eidos_mask::TraceLabeledRowrunRangeLeanCleanConfig {
        label_from_runs: env_flag("FASTEDGE_DIRECT_LABEL_FROM_RUNS"),
        lean_bounds: env_flag("FASTEDGE_DIRECT_LEAN_BOUNDS"),
        pair_pending: env_flag("FASTEDGE_DIRECT_LEAN_PAIR_PENDING"),
        pair_any_pending: env_flag("FASTEDGE_DIRECT_LEAN_PAIR_ANY_PENDING"),
        quad_pending: env_flag("FASTEDGE_DIRECT_LEAN_QUAD_PENDING"),
        oct_pending: env_flag("FASTEDGE_DIRECT_LEAN_OCT_PENDING"),
        group_max: env_usize("FASTEDGE_DIRECT_LEAN_GROUP_MAX", 6).clamp(4, 8),
        quad_min: env_usize("FASTEDGE_DIRECT_LEAN_QUAD_MIN", 3).clamp(2, 4),
        gap2: env_flag("FASTEDGE_DIRECT_LEAN_GAP2"),
        gap2_inner: env_flag("FASTEDGE_DIRECT_LEAN_GAP2_INNER"),
        pregroup: env_flag("FASTEDGE_DIRECT_LEAN_PREGROUP"),
        full_spans: env_flag("FASTEDGE_DIRECT_LEAN_FULL_SPANS"),
    }
}

pub(crate) fn labeled_rowrun_range_config(
    mask_tile: usize,
    threshold: u8,
    min_range: u8,
    build_bounds: bool,
    cell_keep_present: bool,
) -> eidos_mask::TraceLabeledRowrunRangeCleanConfig {
    let reuse_prev_labels = !build_bounds && env_flag("FASTEDGE_DIRECT_REUSE_PREV_LABELS");
    direct_mask_run_tuning(mask_tile, threshold, min_range)
        .labeled_rowrun_tuning(
            reuse_prev_labels,
            reuse_prev_labels && env_flag("FASTEDGE_DIRECT_REUSE_RAW_PREV_LABELS"),
            cell_keep_present && env_flag("FASTEDGE_DIRECT_LEAN_CELL_KEEP"),
            env_flag("FASTEDGE_DIRECT_SPECIALIZE_DEFAULTS"),
            env_flag("FASTEDGE_DIRECT_LEAN_DEFAULT"),
            env_flag("FASTEDGE_DIRECT_PROFILE"),
            direct_lean_config(),
        )
        .range_config(build_bounds, cell_keep_present)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FastedgeDirectRowrunConfig {
    pub(crate) compress_labels: bool,
    pub(crate) prebuild_chain_extrema: bool,
    pub(crate) auto_split_base_weight: usize,
    pub(crate) auto_split_active_weight: usize,
    pub(crate) relabel_roots: bool,
    pub(crate) relabel_bounds: bool,
    pub(crate) relabel_chains: bool,
    pub(crate) relabel_geom: bool,
    pub(crate) relabel_extrema: bool,
    pub(crate) relabel_lazy_bounds: bool,
    pub(crate) relabel_fast_bounds: bool,
    pub(crate) relabel_geom_specialized: bool,
    pub(crate) relabel_geom_defer_extrema: bool,
    pub(crate) relabel_geom_unchecked: bool,
    pub(crate) par_relabel_fast_bounds: bool,
    pub(crate) par_relabel_geom: bool,
    pub(crate) candidate_geom_after_bounds: bool,
    pub(crate) relabel_skip_bounds_prefill: bool,
    pub(crate) post_compact: bool,
    pub(crate) prebuild_geom: bool,
    pub(crate) prebuild_chains: bool,
    pub(crate) geom_skip_extrema_rebuild: bool,
    pub(crate) lean_bounds: bool,
    pub(crate) lean_bounds_roots: bool,
    pub(crate) cell_min_dark: usize,
    pub(crate) mixed_cell_min_range: u8,
    pub(crate) split_den: usize,
    pub(crate) split_num: usize,
    pub(crate) auto_split: bool,
    pub(crate) inline_fused_runs: bool,
    pub(crate) trace_use_post_compact_runs: bool,
    pub(crate) cell_gate: bool,
    pub(crate) cell_gate_min_bbox_area: usize,
    pub(crate) cell_gate_min_component_cells: usize,
    pub(crate) cell_gate_min_fill_x1000: usize,
    pub(crate) cell_gate_max_aspect_x100: usize,
    pub(crate) cell_gate_halo_cells: usize,
    pub(crate) split_bands: usize,
    pub(crate) defer_bottom_label_offset: bool,
    pub(crate) build_fast_chains: bool,
    pub(crate) clear_bottom_workspace_after_join: bool,
}

pub(crate) fn fastedge_direct_rowrun_config() -> FastedgeDirectRowrunConfig {
    FastedgeDirectRowrunConfig {
        compress_labels: env_flag("FASTEDGE_DIRECT_COMPRESS_LABELS"),
        prebuild_chain_extrema: env_flag("FASTEDGE_DIRECT_PREBUILD_CHAIN_EXTREMA"),
        auto_split_base_weight: env_usize("FASTEDGE_DIRECT_AUTO_SPLIT_BASE_WEIGHT", 1),
        auto_split_active_weight: env_usize("FASTEDGE_DIRECT_AUTO_SPLIT_ACTIVE_WEIGHT", 16),
        relabel_roots: env_flag("FASTEDGE_DIRECT_RELABEL_ROOTS"),
        relabel_bounds: env_flag("FASTEDGE_DIRECT_RELABEL_BOUNDS"),
        relabel_chains: env_flag("FASTEDGE_DIRECT_RELABEL_CHAINS"),
        relabel_geom: env_flag("FASTEDGE_DIRECT_RELABEL_GEOM"),
        relabel_extrema: env_flag("FASTEDGE_DIRECT_RELABEL_EXTREMA"),
        relabel_lazy_bounds: env_flag("FASTEDGE_DIRECT_RELABEL_LAZY_BOUNDS"),
        relabel_fast_bounds: env_flag("FASTEDGE_DIRECT_RELABEL_FAST_BOUNDS"),
        relabel_geom_specialized: env_flag("FASTEDGE_DIRECT_RELABEL_GEOM_SPECIALIZED"),
        relabel_geom_defer_extrema: env_flag("FASTEDGE_DIRECT_RELABEL_GEOM_DEFER_EXTREMA"),
        relabel_geom_unchecked: env_flag("FASTEDGE_DIRECT_RELABEL_GEOM_UNCHECKED"),
        par_relabel_fast_bounds: env_flag_default("FASTEDGE_DIRECT_PAR_RELABEL_FAST_BOUNDS", true),
        par_relabel_geom: env_flag("FASTEDGE_DIRECT_PAR_RELABEL_GEOM"),
        candidate_geom_after_bounds: env_flag("FASTEDGE_DIRECT_CANDIDATE_GEOM_AFTER_BOUNDS"),
        relabel_skip_bounds_prefill: env_flag_default(
            "FASTEDGE_DIRECT_RELABEL_SKIP_BOUNDS_PREFILL",
            true,
        ),
        post_compact: env_flag("FASTEDGE_DIRECT_POST_COMPACT"),
        prebuild_geom: env_flag("FASTEDGE_DIRECT_PREBUILD_GEOM"),
        prebuild_chains: env_flag("FASTEDGE_DIRECT_PREBUILD_CHAINS"),
        geom_skip_extrema_rebuild: env_flag("FASTEDGE_DIRECT_GEOM_SKIP_EXTREMA_REBUILD"),
        lean_bounds: env_flag("FASTEDGE_DIRECT_LEAN_BOUNDS"),
        lean_bounds_roots: env_flag("FASTEDGE_DIRECT_LEAN_BOUNDS_ROOTS"),
        cell_min_dark: env_usize("FASTEDGE_DIRECT_CELL_MIN_DARK", 0),
        mixed_cell_min_range: env_u8("FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE", 0),
        split_den: env_usize("FASTEDGE_DIRECT_SPLIT_DEN", 2).max(1),
        split_num: env_usize("FASTEDGE_DIRECT_SPLIT_NUM", 1),
        auto_split: env_flag("FASTEDGE_DIRECT_AUTO_SPLIT"),
        inline_fused_runs: env_flag("FASTEDGE_DIRECT_INLINE_FUSED_RUNS"),
        trace_use_post_compact_runs: env_flag("TRACE_USE_POST_COMPACT_RUNS"),
        cell_gate: env_flag("FASTEDGE_DIRECT_CELL_GATE"),
        cell_gate_min_bbox_area: env_usize("FASTEDGE_DIRECT_CELL_GATE_MIN_BBOX_AREA", 700),
        cell_gate_min_component_cells: env_usize(
            "FASTEDGE_DIRECT_CELL_GATE_MIN_COMPONENT_CELLS",
            0,
        ),
        cell_gate_min_fill_x1000: env_usize("FASTEDGE_DIRECT_CELL_GATE_MIN_FILL_X1000", 0),
        cell_gate_max_aspect_x100: env_usize("FASTEDGE_DIRECT_CELL_GATE_MAX_ASPECT_X100", 0),
        cell_gate_halo_cells: env_usize("FASTEDGE_DIRECT_CELL_GATE_HALO_CELLS", 0),
        split_bands: env_usize("FASTEDGE_DIRECT_SPLIT_BANDS", 2),
        defer_bottom_label_offset: env_flag_default(
            "FASTEDGE_DIRECT_DEFER_BOTTOM_LABEL_OFFSET",
            true,
        ),
        build_fast_chains: env_flag("FASTEDGE_DIRECT_BUILD_FAST_CHAINS"),
        clear_bottom_workspace_after_join: env_flag(
            "FASTEDGE_DIRECT_CLEAR_BOTTOM_WORKSPACE_AFTER_JOIN",
        ),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FastedgeMaskPrepRowConfig {
    pub(crate) cell_min_dark: usize,
    pub(crate) mixed_cell_min_range: u8,
}

pub(crate) fn fastedge_mask_prep_row_config() -> FastedgeMaskPrepRowConfig {
    static VALUE: std::sync::OnceLock<FastedgeMaskPrepRowConfig> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| FastedgeMaskPrepRowConfig {
        cell_min_dark: env_usize("FASTEDGE_DIRECT_CELL_MIN_DARK", 0),
        mixed_cell_min_range: env_u8("FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE", 0),
    })
}

pub(crate) fn fastedge_direct_explicit_band_splits_y(height: usize) -> Option<[usize; 3]> {
    env_split_ys("FASTEDGE_DIRECT_SPLIT_YS", height)
        .or_else(|| env_split_pcts("FASTEDGE_DIRECT_SPLIT_PCTS", height))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FastedgeCachedGridConfig {
    pub(crate) direct_threshold_override: Option<u8>,
    pub(crate) direct_min_range_override: Option<u8>,
    pub(crate) direct_runs_nomask: bool,
    pub(crate) direct_runs_nomask_parallel: bool,
    pub(crate) direct_label_runs: bool,
    pub(crate) direct_bound_runs: bool,
    pub(crate) direct_inline_fused_runs: bool,
    pub(crate) direct_trace_rois: bool,
    pub(crate) direct_trace_roi_pad: usize,
    pub(crate) direct_trace_roi_max_area_x1000: usize,
    pub(crate) direct_trace_roi_union_gate: bool,
    pub(crate) parallel_emit: bool,
    pub(crate) fused_mask_runs: bool,
}

pub(crate) fn fastedge_cached_grid_config() -> FastedgeCachedGridConfig {
    FastedgeCachedGridConfig {
        direct_threshold_override: std::env::var_os("FASTEDGE_DIRECT_THRESHOLD")
            .and_then(|value| value.to_str().and_then(|value| value.parse::<u8>().ok())),
        direct_min_range_override: std::env::var_os("FASTEDGE_DIRECT_MIN_RANGE")
            .and_then(|value| value.to_str().and_then(|value| value.parse::<u8>().ok())),
        direct_runs_nomask: env_flag("FASTEDGE_DIRECT_RUNS_NOMASK"),
        direct_runs_nomask_parallel: env_flag("FASTEDGE_DIRECT_RUNS_NOMASK_PAR"),
        direct_label_runs: env_flag("FASTEDGE_DIRECT_LABEL_RUNS"),
        direct_bound_runs: env_flag("FASTEDGE_DIRECT_BOUND_RUNS"),
        direct_inline_fused_runs: env_flag("FASTEDGE_DIRECT_INLINE_FUSED_RUNS"),
        direct_trace_rois: env_flag("FASTEDGE_DIRECT_TRACE_ROIS"),
        direct_trace_roi_pad: env_usize("FASTEDGE_DIRECT_TRACE_ROI_PAD", 0),
        direct_trace_roi_max_area_x1000: env_usize("FASTEDGE_DIRECT_TRACE_ROI_MAX_AREA_X1000", 950),
        direct_trace_roi_union_gate: env_flag("FASTEDGE_DIRECT_TRACE_ROI_UNION_GATE"),
        parallel_emit: env_flag("FASTEDGE_PAR_EMIT"),
        fused_mask_runs: env_flag("FASTEDGE_FUSED_MASK_RUNS"),
    }
}

fn current_component_boundary_trace_config_from_env()
-> eidos_contour::CurrentComponentBoundaryTraceConfig {
    eidos_contour::CurrentComponentBoundaryTraceConfig {
        subcomponents: env_flag("FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENTS"),
        hybrid_subcomponents: env_flag("FASTEDGE_CURRENT_BOUNDARY_HYBRID_SUBCOMPONENTS"),
        min_side: env_usize("FASTEDGE_CURRENT_BOUNDARY_MIN_SIDE", 0),
        hybrid_min_bbox_area: env_usize("FASTEDGE_CURRENT_BOUNDARY_HYBRID_MIN_BBOX_AREA", 1024),
        hybrid_min_side: env_usize("FASTEDGE_CURRENT_BOUNDARY_HYBRID_MIN_SIDE", 0),
        hybrid_max_density_x1000: env_usize(
            "FASTEDGE_CURRENT_BOUNDARY_HYBRID_MAX_DENSITY_X1000",
            1000,
        ),
        per_roi_spans: env_flag("FASTEDGE_CURRENT_BOUNDARY_PER_ROI_SPANS"),
        bbox_all_runs: env_flag("FASTEDGE_CURRENT_BOUNDARY_BBOX_ALL_RUNS"),
        supplement_bbox_all_runs: env_flag("FASTEDGE_CURRENT_BOUNDARY_SUPPLEMENT_BBOX_ALL_RUNS"),
        selective_bbox_supplement: env_flag_default(
            "FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_BBOX_SUPPLEMENT",
            true,
        ),
        selective_max_bbox_area: env_usize(
            "FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_MAX_BBOX_AREA",
            1_536,
        ),
        selective_min_coverage_x100: env_usize(
            "FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_MIN_COVERAGE_X100",
            0,
        ),
        selective_max_coverage_x100: env_usize(
            "FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_MAX_COVERAGE_X100",
            0,
        ),
        selective_max_density_x1000: env_usize(
            "FASTEDGE_CURRENT_BOUNDARY_SELECTIVE_MAX_DENSITY_X1000",
            0,
        ),
        per_roi: env_flag("FASTEDGE_CURRENT_BOUNDARY_PER_ROI"),
    }
}

pub(crate) fn current_component_boundary_trace_config()
-> eidos_contour::CurrentComponentBoundaryTraceConfig {
    static CACHED: std::sync::OnceLock<eidos_contour::CurrentComponentBoundaryTraceConfig> =
        std::sync::OnceLock::new();
    if env_flag_default("FASTEDGE_CURRENT_BOUNDARY_CACHE_ENV", true) {
        *CACHED.get_or_init(current_component_boundary_trace_config_from_env)
    } else {
        current_component_boundary_trace_config_from_env()
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CurrentSubcomponentBoundaryTraceConfig {
    pub(crate) touching_merges: bool,
    pub(crate) bbox_all_runs_row_sweep: bool,
    pub(crate) bbox_all_runs: bool,
}

fn current_subcomponent_boundary_trace_config_from_env() -> CurrentSubcomponentBoundaryTraceConfig {
    CurrentSubcomponentBoundaryTraceConfig {
        touching_merges: !env_flag("FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_TOUCH"),
        bbox_all_runs_row_sweep: env_flag(
            "FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_BBOX_ALL_RUNS_ROW_SWEEP",
        ),
        bbox_all_runs: env_flag("FASTEDGE_CURRENT_BOUNDARY_SUBCOMPONENT_BBOX_ALL_RUNS"),
    }
}

pub(crate) fn current_subcomponent_boundary_trace_config() -> CurrentSubcomponentBoundaryTraceConfig
{
    static CACHED: std::sync::OnceLock<CurrentSubcomponentBoundaryTraceConfig> =
        std::sync::OnceLock::new();
    if env_flag_default("FASTEDGE_CURRENT_BOUNDARY_CACHE_ENV", true) {
        *CACHED.get_or_init(current_subcomponent_boundary_trace_config_from_env)
    } else {
        current_subcomponent_boundary_trace_config_from_env()
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CompactTraceParallelConfig {
    pub(crate) serpentine_assign: bool,
    pub(crate) dynamic_assign: bool,
    pub(crate) dynamic_column_order: bool,
    pub(crate) dynamic_work_order: bool,
    pub(crate) append_unsorted: bool,
}

fn compact_trace_parallel_config_from_env() -> CompactTraceParallelConfig {
    CompactTraceParallelConfig {
        serpentine_assign: env_flag("FASTEDGE_LIVE_TRACE_SERPENTINE_ASSIGN"),
        dynamic_assign: env_flag("FASTEDGE_LIVE_TRACE_DYNAMIC_ASSIGN"),
        dynamic_column_order: env_flag("FASTEDGE_LIVE_TRACE_DYNAMIC_COLUMN_ORDER"),
        dynamic_work_order: env_flag("FASTEDGE_LIVE_TRACE_DYNAMIC_WORK_ORDER"),
        append_unsorted: env_flag("FASTEDGE_LIVE_TRACE_APPEND_UNSORTED"),
    }
}

pub(crate) fn compact_trace_parallel_config() -> CompactTraceParallelConfig {
    static CACHED: std::sync::OnceLock<CompactTraceParallelConfig> = std::sync::OnceLock::new();
    if env_flag_default("FASTEDGE_LIVE_TRACE_CACHE_ENV", true) {
        *CACHED.get_or_init(compact_trace_parallel_config_from_env)
    } else {
        compact_trace_parallel_config_from_env()
    }
}

#[derive(Clone, Copy)]
pub(crate) enum RoiFrontendMode {
    TileccSeedrun,
    FullFrame,
    Countgrid,
    CountgridHyst,
    CountgridHystAxisD6,
    CountgridHystSupportSm,
    CountgridHystNoforceSupportSm,
    CountgridHystNoforceSupportSmOverlap,
    FastedgeCell,
    FastedgeCellComponent,
}

impl RoiFrontendMode {
    pub(crate) fn parse(value: &str) -> Result<Self, Box<dyn std::error::Error>> {
        match value {
            "tilecc-seedrun" | "tilecc_seedrun" => Ok(Self::TileccSeedrun),
            "full-frame" | "full_frame" => Ok(Self::FullFrame),
            "countgrid" => Ok(Self::Countgrid),
            "countgrid-hyst" | "countgrid_hyst" => Ok(Self::CountgridHyst),
            "countgrid-hyst-axis-d6" | "countgrid_hyst_axis_d6" => Ok(Self::CountgridHystAxisD6),
            "countgrid-hyst-support-sm" | "countgrid_hyst_support_sm" => {
                Ok(Self::CountgridHystSupportSm)
            }
            "countgrid-hyst-noforce-support-sm" | "countgrid_hyst_noforce_support_sm" => {
                Ok(Self::CountgridHystNoforceSupportSm)
            }
            "countgrid-hyst-noforce-support-sm-overlap"
            | "countgrid_hyst_noforce_support_sm_overlap" => {
                Ok(Self::CountgridHystNoforceSupportSmOverlap)
            }
            "fastedge-cell" | "fastedge_cell" => Ok(Self::FastedgeCell),
            "fastedge-cell-component" | "fastedge_cell_component" => Ok(Self::FastedgeCellComponent),
            _ => Err("--roi-frontend-mode must be tilecc-seedrun, full-frame, countgrid, countgrid-hyst, countgrid-hyst-axis-d6, countgrid-hyst-support-sm, countgrid-hyst-noforce-support-sm, countgrid-hyst-noforce-support-sm-overlap, fastedge-cell, or fastedge-cell-component".into()),
        }
    }

    pub(crate) fn needs_tree_count(self) -> bool {
        !matches!(
            self,
            Self::FullFrame | Self::FastedgeCell | Self::FastedgeCellComponent
        )
    }
}

#[derive(Clone, Copy)]
pub(crate) struct RoiFrontendConfig {
    pub(crate) mode: RoiFrontendMode,
    pub(crate) weak_pad: usize,
    pub(crate) weak_support_min: usize,
    pub(crate) weak_cap_x1000: usize,
}

pub(crate) fn live_roi_frontend_config() -> Result<RoiFrontendConfig, Box<dyn std::error::Error>> {
    let mode = match std::env::var("FASTEDGE_LIVE_ROI_FRONTEND_MODE")
        .ok()
        .or_else(|| std::env::var("FASTEDGE_LIVE_ROI_FRONTEND").ok())
    {
        Some(value) if !value.trim().is_empty() => RoiFrontendMode::parse(value.trim())?,
        _ => RoiFrontendMode::FullFrame,
    };
    Ok(RoiFrontendConfig {
        mode,
        weak_pad: env_usize("FASTEDGE_LIVE_ROI_WEAK_PAD", 112),
        weak_support_min: env_usize("FASTEDGE_LIVE_ROI_WEAK_SUPPORT_MIN", 128),
        weak_cap_x1000: env_usize("FASTEDGE_LIVE_ROI_WEAK_CAP_X1000", 80),
    })
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FastedgeCellRoiConfig {
    pub(crate) threshold: u8,
    pub(crate) min_range: u8,
    pub(crate) min_mixed_cell_range: u8,
    pub(crate) min_cells: usize,
    pub(crate) pad: usize,
}

pub(crate) fn fastedge_cell_roi_config() -> FastedgeCellRoiConfig {
    FastedgeCellRoiConfig {
        threshold: env_u8("FASTEDGE_CELL_ROI_THRESHOLD", 5),
        min_range: env_u8("FASTEDGE_CELL_ROI_MIN_RANGE", 10),
        min_mixed_cell_range: env_u8("FASTEDGE_DIRECT_MIXED_CELL_MIN_RANGE", 0),
        min_cells: env_usize("FASTEDGE_CELL_ROI_MIN_CELLS", 1),
        pad: env_usize("FASTEDGE_CELL_ROI_PAD", 16),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SliverDiagonalCompletionConfig {
    pub(crate) min_major_len: f32,
    pub(crate) min_aspect: f32,
    pub(crate) ratio: f32,
}

pub(crate) fn sliver_diagonal_completion_config() -> SliverDiagonalCompletionConfig {
    static CACHED: std::sync::OnceLock<SliverDiagonalCompletionConfig> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| SliverDiagonalCompletionConfig {
        min_major_len: env_f32("FASTEDGE_SLIVER_MIN_MAJOR_LEN", 16.0),
        min_aspect: env_f32("FASTEDGE_SLIVER_MIN_ASPECT", 4.0),
        ratio: env_f32("FASTEDGE_SLIVER_RATIO", 0.40),
    })
}

pub(crate) fn same_id_geometry_alternate_config()
-> crate::detection_runtime::SameIdGeometryAlternateConfig {
    let center_px = env_f32("EIDOS_DECODE_GEOM_ALT_CENTER_PX", 90.0).max(0.0);
    crate::detection_runtime::SameIdGeometryAlternateConfig {
        enabled: env_flag("EIDOS_DECODE_SAME_ID_GEOM_ALT_REPLACE"),
        center_dist2: center_px * center_px,
        min_iou: env_f32("EIDOS_DECODE_GEOM_ALT_MIN_IOU", 0.35).clamp(0.0, 1.0),
        min_area_ratio: env_f32("EIDOS_DECODE_GEOM_ALT_MIN_AREA_RATIO", 0.55).clamp(0.0, 1.0),
        max_area_ratio: env_f32("EIDOS_DECODE_GEOM_ALT_MAX_AREA_RATIO", 1.35).max(1.0),
    }
}

pub(crate) fn same_id_evidence_alternate_config()
-> crate::detection_runtime::SameIdEvidenceAlternateConfig {
    let center_px = env_f32("EIDOS_DECODE_SAME_ID_EVIDENCE_CENTER_PX", 28.0).max(0.0);
    crate::detection_runtime::SameIdEvidenceAlternateConfig {
        enabled: env_flag("EIDOS_DECODE_SAME_ID_EVIDENCE_ALT_REPLACE"),
        center_dist2: center_px * center_px,
        min_iou: env_f32("EIDOS_DECODE_SAME_ID_EVIDENCE_MIN_IOU", 0.18).clamp(0.0, 1.0),
        min_area_ratio: env_f32("EIDOS_DECODE_SAME_ID_EVIDENCE_MIN_AREA_RATIO", 0.35)
            .clamp(0.0, 1.0),
        max_area_ratio: env_f32("EIDOS_DECODE_SAME_ID_EVIDENCE_MAX_AREA_RATIO", 2.85).max(1.0),
    }
}

pub(crate) fn fast_false_positive_gate_config() -> crate::FastFalsePositiveGateConfig {
    crate::FastFalsePositiveGateConfig {
        min_poly_area: env_f32("EIDOS_DECODE_MIN_POLY_AREA", 450.0),
        right_edge_partial_margin: env_usize("EIDOS_DECODE_RIGHT_EDGE_PARTIAL_MARGIN", 5) as i32,
        reject_narrow_top_partial: env_flag_default("EIDOS_DECODE_REJECT_NARROW_TOP_PARTIAL", true),
        narrow_top_partial_margin: env_usize("EIDOS_DECODE_NARROW_TOP_PARTIAL_MARGIN", 6) as i32,
        narrow_top_partial_max_center_frac: env_f32(
            "EIDOS_DECODE_NARROW_TOP_PARTIAL_MAX_CENTER_FRAC",
            0.055,
        ),
        narrow_top_partial_min_aspect: env_f32("EIDOS_DECODE_NARROW_TOP_PARTIAL_MIN_ASPECT", 2.50),
        narrow_top_partial_max_poly_area: env_f32(
            "EIDOS_DECODE_NARROW_TOP_PARTIAL_MAX_POLY_AREA",
            6_800.0,
        ),
        narrow_top_partial_max_bbox_area: env_f32(
            "EIDOS_DECODE_NARROW_TOP_PARTIAL_MAX_BBOX_AREA",
            9_000.0,
        ),
        sliver_grid_evidence_gate: env_flag_default("EIDOS_DECODE_SLIVER_GRID_EVIDENCE_GATE", true),
        sliver_grid_min_diag_ratio: env_f32("EIDOS_DECODE_SLIVER_GRID_MIN_DIAG_RATIO", 2.0),
        sliver_grid_min_bbox_area: env_f32("EIDOS_DECODE_SLIVER_GRID_MIN_BBOX_AREA", 5_000.0),
        sliver_grid_max_bbox_area: env_f32("EIDOS_DECODE_SLIVER_GRID_MAX_BBOX_AREA", 20_000.0),
        sliver_grid_min_total: env_usize("EIDOS_DECODE_SLIVER_GRID_MIN_TOTAL", 32),
        sliver_grid_min_border: env_usize("EIDOS_DECODE_SLIVER_GRID_MIN_BORDER", 18),
        sliver_grid_min_p10_margin2: env_i16("EIDOS_DECODE_SLIVER_GRID_MIN_P10_MARGIN2", 0),
        sliver_grid_min_median_margin2: env_i16(
            "EIDOS_DECODE_SLIVER_GRID_MIN_MEDIAN_MARGIN2",
            i16::MIN,
        ),
    }
}

pub(crate) fn fast_false_positive_gate_runtime_config()
-> crate::detection_runtime::FastFalsePositiveGateRuntimeConfig {
    crate::detection_runtime::FastFalsePositiveGateRuntimeConfig {
        grid_gate_all: env_flag("EIDOS_DECODE_GRID_EVIDENCE_GATE_ALL"),
        grid_gate_min_total: env_usize("EIDOS_DECODE_GRID_EVIDENCE_GATE_MIN_TOTAL", 32),
        grid_gate_min_border: env_usize("EIDOS_DECODE_GRID_EVIDENCE_GATE_MIN_BORDER", 18),
        grid_gate_min_p10_margin2: env_i16("EIDOS_DECODE_GRID_EVIDENCE_GATE_MIN_P10_MARGIN2", 0),
        grid_gate_min_median_margin2: env_i16(
            "EIDOS_DECODE_GRID_EVIDENCE_GATE_MIN_MEDIAN_MARGIN2",
            i16::MIN,
        ),
        grid_gate_max_hamming: env_u8("EIDOS_DECODE_GRID_EVIDENCE_GATE_MAX_HAMMING", u8::MAX),
        reject_weak_grid: env_flag("EIDOS_DECODE_REJECT_WEAK_GRID"),
        weak_grid_max_total: env_usize("EIDOS_DECODE_WEAK_GRID_MAX_TOTAL", 32),
        weak_grid_max_border: env_usize("EIDOS_DECODE_WEAK_GRID_MAX_BORDER", 16),
        weak_grid_min_p10_margin2: env_i16("EIDOS_DECODE_WEAK_GRID_MIN_P10_MARGIN2", 0),
        hamming_grid_gate: env_flag("EIDOS_DECODE_HAMMING_EVIDENCE_GATE"),
        hamming_grid_min_total: env_usize("EIDOS_DECODE_HAMMING_EVIDENCE_MIN_TOTAL", 30),
        hamming_grid_min_border: env_usize("EIDOS_DECODE_HAMMING_EVIDENCE_MIN_BORDER", 18),
        hamming_grid_min_p10_margin2: env_i16(
            "EIDOS_DECODE_HAMMING_EVIDENCE_MIN_P10_MARGIN2",
            i16::MIN,
        ),
        hamming_grid_min_median_margin2: env_i16(
            "EIDOS_DECODE_HAMMING_EVIDENCE_MIN_MEDIAN_MARGIN2",
            i16::MIN,
        ),
        reject_near_frame_partial: env_flag("EIDOS_DECODE_REJECT_NEAR_FRAME_PARTIAL"),
        near_frame_margin: env_usize("EIDOS_DECODE_NEAR_FRAME_PARTIAL_MARGIN", 12) as i32,
        near_frame_max_area: env_f32("EIDOS_DECODE_NEAR_FRAME_PARTIAL_MAX_AREA", 40_000.0),
        near_frame_left_diag: env_f32("EIDOS_DECODE_NEAR_FRAME_PARTIAL_LEFT_DIAG_RATIO", 1.45),
        near_frame_top_diag: env_f32("EIDOS_DECODE_NEAR_FRAME_PARTIAL_TOP_DIAG_RATIO", 1.42),
        near_frame_top_aspect: env_f32("EIDOS_DECODE_NEAR_FRAME_PARTIAL_TOP_BBOX_ASPECT", 0.0),
        fast_fp: fast_false_positive_gate_config(),
    }
}

pub(crate) fn live_fastedge_runtime_config()
-> Result<crate::live_fastedge_runtime::LiveFastedgeRuntimeConfig, Box<dyn std::error::Error>> {
    let extra_decode_enabled = !env_flag("FASTEDGE_LIVE_DISABLE_EXTRA_DECODER");
    Ok(crate::live_fastedge_runtime::LiveFastedgeRuntimeConfig {
        zero_copy_source_frame: env_flag_default("FASTEDGE_LIVE_ZERO_COPY_SOURCE_FRAME", true),
        base_extra_decode_enabled: extra_decode_enabled
            && !env_flag("FASTEDGE_LIVE_DISABLE_BASE_EXTRA_DECODER"),
        variant_extra_decode_enabled: extra_decode_enabled
            && !env_flag("FASTEDGE_LIVE_DISABLE_VARIANT_EXTRA_DECODER"),
        primary_variants_enabled: !env_flag("FASTEDGE_LIVE_DISABLE_PRIMARY_VARIANTS"),
        fused_primary_variants: env_flag_default("FASTEDGE_LIVE_FUSED_PRIMARY_VARIANTS", false),
        // 2026-07-01 baseline: regular and golden both use base + selected
        // failed-local decode. Do not re-enable supplemental/lattice/fast-FP
        // as default behavior without a fresh CM5 baseline update.
        supplemental_variants_enabled: false,
        primary_max_variants: env_usize("FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS", 32_768),
        primary_skip_center_px: env_f32("FASTEDGE_LIVE_PRIMARY_SKIP_CENTER_PX", 1.0),
        supplemental_max_variants: env_usize("FASTEDGE_LIVE_SUPPLEMENTAL_MAX_VARIANTS", 108),
        supplemental_source_pregate_min_delta: env_i16(
            "FASTEDGE_LIVE_SUPPLEMENTAL_SOURCE_PREGATE_MIN_DELTA",
            0,
        ),
        supplemental_source_pregate_min_range: env_i16(
            "FASTEDGE_LIVE_SUPPLEMENTAL_SOURCE_PREGATE_MIN_RANGE",
            38,
        ),
        supplemental_variant_pregate_min_total: env_i16(
            "FASTEDGE_LIVE_SUPPLEMENTAL_VARIANT_PREGATE_MIN_TOTAL",
            23,
        ),
        supplemental_variant_pregate_min_border: env_i16(
            "FASTEDGE_LIVE_SUPPLEMENTAL_VARIANT_PREGATE_MIN_BORDER",
            0,
        ),
        roi_frontend_config: live_roi_frontend_config()?,
        trace_roi_min_area: env_usize("FASTEDGE_LIVE_TRACE_ROI_MIN_AREA", 0),
        trace_roi_max_area: env_usize("FASTEDGE_LIVE_TRACE_ROI_MAX_AREA", 0),
        trace_roi_split_size: env_usize("FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE", 0),
        trace_roi_split_pad: env_usize("FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD", 16),
        trace_roi_min_mask_pixels: env_usize("FASTEDGE_LIVE_TRACE_ROI_MIN_MASK_PIXELS", 8),
        selective_compact_trace: env_flag_default("FASTEDGE_LIVE_SELECTIVE_COMPACT_TRACE", false),
        append_hull_from_current: env_flag_default("FASTEDGE_LIVE_APPEND_HULL_FROM_CURRENT", true),
        append_current_boundary_extrema: env_flag_default(
            "FASTEDGE_APPEND_CURRENT_COMPONENT_BOUNDARY_EXTREMA_QUADS",
            true,
        ),
        selective_trace_skip_cover_x100: env_usize(
            "FASTEDGE_LIVE_SELECTIVE_TRACE_SKIP_COVER_X100",
            15,
        ),
        selective_trace_large_roi_area: env_usize(
            "FASTEDGE_LIVE_SELECTIVE_TRACE_LARGE_ROI_AREA",
            0,
        ),
        selective_trace_large_roi_skip_cover_x100: env_usize(
            "FASTEDGE_LIVE_SELECTIVE_TRACE_LARGE_ROI_SKIP_COVER_X100",
            0,
        ),
        disable_compact_trace: env_flag_default("FASTEDGE_LIVE_DISABLE_COMPACT_TRACE", false),
        trace_crop_foreground: env_flag_default("FASTEDGE_LIVE_TRACE_CROP_FOREGROUND", false),
        trace_lpt_foreground_weight: env_flag_default(
            "FASTEDGE_LIVE_TRACE_LPT_FOREGROUND_WEIGHT",
            false,
        ),
        trace_lpt_run_weight: env_flag_default("FASTEDGE_LIVE_TRACE_LPT_RUN_WEIGHT", false),
        parallel_roi_trace: env_flag_default("FASTEDGE_LIVE_PARALLEL_ROI_TRACE", false),
        parallel_trace_min_area_x1000: env_usize("FASTEDGE_LIVE_PARALLEL_TRACE_MIN_AREA_X1000", 0),
        parallel_trace_task_count: env_usize("FASTEDGE_LIVE_PARALLEL_TRACE_TASKS", 2).clamp(2, 8),
        trace_compact_i16: env_flag_default("FASTEDGE_LIVE_TRACE_COMPACT_I16", false),
        boundary_extrema_max_hull_quads: env_usize(
            "FASTEDGE_LIVE_BOUNDARY_EXTREMA_MAX_HULL_QUADS",
            usize::MAX,
        ),
        quad_mode: eidos_contour::QuadMode::parse(
            &runtime_string("FASTEDGE_LIVE_QUAD_MODE")
                .unwrap_or_else(|| "compact-suzuki-frame-bounds".to_string()),
        )?,
        parallel_quad_sources: env_flag_default("FASTEDGE_LIVE_PARALLEL_QUAD_SOURCES", false),
        dedup_quads_before_variants: env_flag_default(
            "FASTEDGE_LIVE_DEDUP_QUADS_BEFORE_VARIANTS",
            true,
        ),
        candidate_max_aspect_x100: env_usize("FASTEDGE_LIVE_CANDIDATE_MAX_ASPECT_X100", 0),
        candidate_min_fill_x1000: env_usize("FASTEDGE_LIVE_CANDIDATE_MIN_FILL_X1000", 0),
        candidate_max_side_ratio_x100: env_usize("FASTEDGE_LIVE_CANDIDATE_MAX_SIDE_RATIO_X100", 0),
        candidate_source_shape_filter: env_flag("FASTEDGE_LIVE_CANDIDATE_SOURCE_SHAPE_FILTER"),
        candidate_hull_max_aspect_x100: env_usize(
            "FASTEDGE_LIVE_CANDIDATE_HULL_MAX_ASPECT_X100",
            0,
        ),
        candidate_hull_min_fill_x1000: env_usize("FASTEDGE_LIVE_CANDIDATE_HULL_MIN_FILL_X1000", 0),
        candidate_hull_max_side_ratio_x100: env_usize(
            "FASTEDGE_LIVE_CANDIDATE_HULL_MAX_SIDE_RATIO_X100",
            0,
        ),
        candidate_boundary_max_aspect_x100: env_usize(
            "FASTEDGE_LIVE_CANDIDATE_BOUNDARY_MAX_ASPECT_X100",
            0,
        ),
        candidate_boundary_min_fill_x1000: env_usize(
            "FASTEDGE_LIVE_CANDIDATE_BOUNDARY_MIN_FILL_X1000",
            0,
        ),
        candidate_boundary_max_side_ratio_x100: env_usize(
            "FASTEDGE_LIVE_CANDIDATE_BOUNDARY_MAX_SIDE_RATIO_X100",
            0,
        ),
        prepare_variant_source_stats: env_flag("FASTEDGE_LIVE_PREPARE_VARIANT_SOURCE_STATS"),
        lattice_rescue: false,
        lattice_rescue_min_step_px: env_f32("FASTEDGE_LIVE_LATTICE_RESCUE_MIN_STEP_PX", 20.0),
        lattice_rescue_max_step_px: env_f32("FASTEDGE_LIVE_LATTICE_RESCUE_MAX_STEP_PX", 76.0),
        lattice_rescue_min_area_ratio: env_f32("FASTEDGE_LIVE_LATTICE_RESCUE_MIN_AREA_RATIO", 0.55),
        lattice_rescue_skip_center_px: env_f32("FASTEDGE_LIVE_LATTICE_RESCUE_SKIP_CENTER_PX", 9.0),
        lattice_rescue_max_quads: env_usize("FASTEDGE_LIVE_LATTICE_RESCUE_MAX_QUADS", 96),
        lattice_rescue_extra_decoder: env_flag("FASTEDGE_LIVE_LATTICE_RESCUE_EXTRA_DECODER"),
        lattice_rescue_grid_total: env_usize("FASTEDGE_LIVE_LATTICE_RESCUE_GRID_TOTAL", 0),
        lattice_rescue_grid_border: env_usize("FASTEDGE_LIVE_LATTICE_RESCUE_GRID_BORDER", 0),
        lattice_rescue_outer_delta: env_i16("FASTEDGE_LIVE_LATTICE_RESCUE_OUTER_DELTA", 0),
        supplemental_filter_source_near_detections: env_flag(
            "FASTEDGE_LIVE_SUPPLEMENTAL_FILTER_SOURCE_NEAR_DETECTIONS",
        ),
        supplemental_skip_center_px: env_f32("FASTEDGE_LIVE_SUPPLEMENTAL_SKIP_CENTER_PX", 40.0),
        supplemental_max_output_per_source: env_usize(
            "FASTEDGE_LIVE_SUPPLEMENTAL_MAX_OUTPUT_PER_SOURCE",
            0,
        ),
        supplemental_max_attempts_per_source: env_usize(
            "FASTEDGE_LIVE_SUPPLEMENTAL_MAX_ATTEMPTS_PER_SOURCE",
            0,
        ),
        skip_quad_dedup: env_flag("FASTEDGE_SKIP_QUAD_DEDUP"),
        skip_outer_border_gate: env_flag("FASTEDGE_LIVE_SKIP_OUTER_BORDER_GATE"),
        skip_fast_fp_gate: true,
        skip_detection_dedup: env_flag("FASTEDGE_LIVE_SKIP_DETECTION_DEDUP"),
        fast_detection_dedup: env_flag("FASTEDGE_FAST_DETECTION_DEDUP"),
        skip_corner_postprocess: env_flag("FASTEDGE_LIVE_SKIP_CORNER_POSTPROCESS"),
        skip_final_geom_cleanup: env_flag("FASTEDGE_LIVE_SKIP_FINAL_GEOM_CLEANUP"),
        cache_decode_post_env: env_flag_default("FASTEDGE_LIVE_CACHE_DECODE_POST_ENV", true),
        corner_postprocess: live_corner_postprocess_config(),
        base_extra_pregate: live_base_extra_pregate_config(),
        final_geom_cleanup: final_geometry_cleanup_config(),
        outer_border_gate_interior_margin: outer_border_gate_interior_margin(),
        fast_fp_gate: fast_false_positive_gate_runtime_config(),
        same_id_geom_alt: same_id_geometry_alternate_config(),
        same_id_evidence_alt: same_id_evidence_alternate_config(),
    })
}

pub(crate) const TRACE_CURRENT_MIN_COMPONENT_BBOX_AREA: usize = 1024;

#[derive(Clone, Copy)]
pub(crate) struct TraceCurrentLabeledConfig {
    pub(crate) skip_hull_dp: bool,
    pub(crate) hull_gate_min_area: usize,
    pub(crate) hull_gate_max_area: usize,
    pub(crate) hull_gate_min_width: usize,
    pub(crate) hull_gate_min_height: usize,
    pub(crate) hull_gate_min_side: usize,
    pub(crate) hull_gate_min_aspect_x100: usize,
    pub(crate) hull_gate_max_density_x1000: usize,
    pub(crate) hull_gate_min_density_x1000: usize,
    pub(crate) hull_large_area: usize,
    pub(crate) hull_large_max_rows: usize,
    pub(crate) early_sample_hull_spans: bool,
    pub(crate) early_sample_min_bbox_height: usize,
    pub(crate) active_early_sample: bool,
    pub(crate) active_early_sample_min_bbox_height: usize,
    pub(crate) hull_only: bool,
    pub(crate) hull_extrema: bool,
    pub(crate) hull_span_extrema: bool,
    pub(crate) append_active_geom_alternates: bool,
    pub(crate) active_min_area: usize,
    pub(crate) active_max_area: usize,
    pub(crate) active_bbox_only: bool,
    pub(crate) skip_hull_when_active: bool,
    pub(crate) skip_hull_when_active_max_area: usize,
    pub(crate) force_bbox_active_extrema: bool,
    pub(crate) bbox_active_extrema: bool,
    pub(crate) bbox_active_extrema_active_min_area: usize,
    pub(crate) bbox_active_extrema_active_max_area: usize,
    pub(crate) active_pregate_min_delta: i16,
    pub(crate) active_pregate_min_range: i16,
    pub(crate) active_pregate_point_exact: bool,
    pub(crate) active_pregate_point_max_hamming: i16,
    pub(crate) active_pregate_enabled: bool,
    pub(crate) profile_enabled: bool,
    pub(crate) use_post_compact_runs: bool,
    pub(crate) chain_runs: bool,
    pub(crate) onepass_geom: bool,
    pub(crate) scan_cc_runs: bool,
    pub(crate) firstpass_extrema: bool,
    pub(crate) lazy_candidate_reset_enabled: bool,
    pub(crate) parent_labels_compressed: bool,
    pub(crate) use_prebuilt_current_geom: bool,
    pub(crate) use_prebuilt_current_chains: bool,
    pub(crate) use_prebuilt_current_extrema: bool,
    pub(crate) trust_current_run_bounds: bool,
    pub(crate) retain_candidate_roots: bool,
    pub(crate) build_candidate_roots: bool,
    pub(crate) use_prepared_candidate_roots: bool,
    pub(crate) prepared_hull_fast: bool,
    pub(crate) process_by_bbox_rows: bool,
    pub(crate) packed_run_flags: bool,
    pub(crate) parallel_hull: bool,
    pub(crate) parallel_hull_min_roots: usize,
    pub(crate) reuse_bounds_touched_roots: bool,
    pub(crate) ignore_roi_gate: bool,
    pub(crate) trace_rois_from_current_components: bool,
}

pub(crate) fn trace_current_labeled_config() -> &'static TraceCurrentLabeledConfig {
    static CONFIG: std::sync::OnceLock<TraceCurrentLabeledConfig> = std::sync::OnceLock::new();
    CONFIG.get_or_init(|| {
        let active_min_area = env_usize(
            "TRACE_COMPACT_ACTIVE_MIN_AREA",
            TRACE_CURRENT_MIN_COMPONENT_BBOX_AREA,
        );
        let active_max_area = env_usize("TRACE_COMPACT_ACTIVE_MAX_AREA", 0);
        let active_pregate_min_delta = env_i16("TRACE_COMPACT_ACTIVE_PREGATE_MIN_DELTA", 0);
        let active_pregate_min_range = env_i16("TRACE_COMPACT_ACTIVE_PREGATE_MIN_RANGE", 0);
        let active_pregate_point_exact = env_flag("TRACE_COMPACT_ACTIVE_PREGATE_POINT_EXACT");
        let active_pregate_point_max_hamming =
            env_i16("TRACE_COMPACT_ACTIVE_PREGATE_POINT_MAX_HAMMING", -1);
        let active_pregate_enabled = env_flag("TRACE_COMPACT_SKIP_HULL_ACTIVE_PREGATE")
            && (crate::predecode_grid_pregate_enabled(
                active_pregate_min_delta,
                active_pregate_min_range,
            ) || crate::predecode_point_pregate_enabled(
                active_pregate_point_exact,
                active_pregate_point_max_hamming,
            ));
        let force_bbox_active_extrema = env_flag("TRACE_COMPACT_FORCE_BBOX_ACTIVE_EXTREMA");
        let bbox_active_extrema =
            env_flag("TRACE_COMPACT_BBOX_ACTIVE_EXTREMA") || force_bbox_active_extrema;
        let use_post_compact_runs = env_flag("TRACE_USE_POST_COMPACT_RUNS");
        let chain_runs = env_flag("TRACE_COMPACT_CHAIN_RUNS");
        let onepass_geom = env_flag("TRACE_COMPACT_ONEPASS_GEOM");
        let scan_cc_runs = env_flag("TRACE_COMPACT_SCAN_CC_RUNS");
        let firstpass_extrema = env_flag("TRACE_COMPACT_FIRSTPASS_EXTREMA");
        let use_prebuilt_current_geom = env_flag("TRACE_USE_PREBUILT_CURRENT_GEOM");
        let use_prebuilt_current_chains = env_flag("TRACE_USE_PREBUILT_CURRENT_CHAINS");
        let use_prebuilt_current_extrema = env_flag("TRACE_USE_PREBUILT_CURRENT_EXTREMA");
        let process_by_bbox_rows = env_flag("TRACE_COMPACT_PROCESS_BY_BBOX_ROWS");
        let packed_run_flags = env_flag("TRACE_COMPACT_PACK_RUN_FLAGS");
        TraceCurrentLabeledConfig {
            skip_hull_dp: env_flag("TRACE_COMPACT_SKIP_HULL_DP"),
            hull_gate_min_area: env_usize("TRACE_COMPACT_HULL_MIN_AREA", 0),
            hull_gate_max_area: env_usize("TRACE_COMPACT_HULL_MAX_AREA", 0),
            hull_gate_min_width: env_usize("TRACE_COMPACT_HULL_MIN_WIDTH", 0),
            hull_gate_min_height: env_usize("TRACE_COMPACT_HULL_MIN_HEIGHT", 0),
            hull_gate_min_side: env_usize("TRACE_COMPACT_HULL_MIN_SIDE", 0),
            hull_gate_min_aspect_x100: env_usize("TRACE_COMPACT_HULL_MIN_ASPECT_X100", 0),
            hull_gate_max_density_x1000: env_usize("TRACE_COMPACT_HULL_MAX_DENSITY_X1000", 0),
            hull_gate_min_density_x1000: env_usize("TRACE_COMPACT_HULL_MIN_DENSITY_X1000", 0),
            hull_large_area: env_usize("TRACE_COMPACT_HULL_LARGE_AREA", 0),
            hull_large_max_rows: env_usize("TRACE_COMPACT_HULL_LARGE_MAX_ROWS", 0),
            early_sample_hull_spans: env_flag("TRACE_COMPACT_HULL_EARLY_SAMPLE"),
            early_sample_min_bbox_height: env_usize(
                "TRACE_COMPACT_HULL_EARLY_SAMPLE_MIN_HEIGHT",
                24,
            ),
            active_early_sample: env_flag("TRACE_COMPACT_ACTIVE_EARLY_SAMPLE"),
            active_early_sample_min_bbox_height: env_usize(
                "TRACE_COMPACT_ACTIVE_EARLY_SAMPLE_MIN_HEIGHT",
                24,
            ),
            hull_only: env_flag("TRACE_COMPACT_HULL_ONLY"),
            hull_extrema: env_flag("TRACE_COMPACT_HULL_EXTREMA"),
            hull_span_extrema: env_flag("TRACE_COMPACT_HULL_SPAN_EXTREMA"),
            append_active_geom_alternates: env_flag("TRACE_COMPACT_APPEND_ACTIVE_GEOM_ALTS"),
            active_min_area,
            active_max_area,
            active_bbox_only: env_flag("TRACE_COMPACT_ACTIVE_BBOX_ONLY"),
            skip_hull_when_active: env_flag("TRACE_COMPACT_SKIP_HULL_WHEN_ACTIVE"),
            skip_hull_when_active_max_area: env_usize(
                "TRACE_COMPACT_SKIP_HULL_WHEN_ACTIVE_MAX_AREA",
                active_max_area,
            ),
            force_bbox_active_extrema,
            bbox_active_extrema,
            bbox_active_extrema_active_min_area: env_usize(
                "TRACE_COMPACT_BBOX_ACTIVE_EXTREMA_ACTIVE_MIN_AREA",
                0,
            ),
            bbox_active_extrema_active_max_area: env_usize(
                "TRACE_COMPACT_BBOX_ACTIVE_EXTREMA_ACTIVE_MAX_AREA",
                0,
            ),
            active_pregate_min_delta,
            active_pregate_min_range,
            active_pregate_point_exact,
            active_pregate_point_max_hamming,
            active_pregate_enabled,
            profile_enabled: env_flag("TRACE_CURRENT_PROFILE"),
            use_post_compact_runs,
            chain_runs,
            onepass_geom,
            scan_cc_runs,
            firstpass_extrema,
            lazy_candidate_reset_enabled: env_flag("TRACE_COMPACT_LAZY_CANDIDATE_RESET"),
            parent_labels_compressed: env_flag("TRACE_COMPACT_PARENT_LABELS_COMPRESSED"),
            use_prebuilt_current_geom,
            use_prebuilt_current_chains,
            use_prebuilt_current_extrema,
            trust_current_run_bounds: env_flag("TRACE_COMPACT_TRUST_RUN_BOUNDS"),
            retain_candidate_roots: env_flag("TRACE_COMPACT_RETAIN_CANDIDATE_ROOTS"),
            build_candidate_roots: env_flag("TRACE_COMPACT_BUILD_CANDIDATE_ROOTS"),
            use_prepared_candidate_roots: env_flag("TRACE_COMPACT_USE_PREPARED_CANDIDATE_ROOTS"),
            prepared_hull_fast: env_flag("TRACE_COMPACT_PREPARED_HULL_FAST"),
            process_by_bbox_rows,
            packed_run_flags,
            parallel_hull: env_flag("TRACE_COMPACT_PAR_HULL"),
            parallel_hull_min_roots: env_usize("TRACE_COMPACT_PAR_HULL_MIN_ROOTS", 64),
            reuse_bounds_touched_roots: env_flag("TRACE_REUSE_BOUNDS_TOUCHED_ROOTS"),
            ignore_roi_gate: env_flag("TRACE_COMPACT_IGNORE_ROI_GATE"),
            trace_rois_from_current_components: env_flag(
                "FASTEDGE_TRACE_ROIS_FROM_CURRENT_COMPONENTS",
            ),
        }
    })
}

pub(crate) fn env_f32(name: &str, default: f32) -> f32 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.parse::<f32>().ok()))
        .unwrap_or(default)
}

pub(crate) fn env_i16(name: &str, default: i16) -> i16 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.parse::<i16>().ok()))
        .unwrap_or(default)
}

pub(crate) fn env_i32(name: &str, default: i32) -> i32 {
    std::env::var_os(name)
        .and_then(|value| value.to_str().and_then(|value| value.parse::<i32>().ok()))
        .unwrap_or(default)
}

pub(crate) fn env_split_ys(name: &str, height: usize) -> Option<[usize; 3]> {
    let value = std::env::var(name).ok()?;
    let mut splits = [0usize; 3];
    let mut count = 0usize;
    for part in value.split([',', ':', ';']) {
        let split = part.trim().parse::<usize>().ok()?;
        if split == 0 || split >= height {
            return None;
        }
        splits[count] = split;
        count += 1;
        if count == splits.len() {
            break;
        }
    }
    if count == splits.len() && splits[0] < splits[1] && splits[1] < splits[2] {
        Some(splits)
    } else {
        None
    }
}

pub(crate) fn env_split_pcts(name: &str, height: usize) -> Option<[usize; 3]> {
    const FASTEDGE_MASK_TILE: usize = 32;

    let value = std::env::var(name).ok()?;
    let shift = FASTEDGE_MASK_TILE / 2;
    let mut splits = [0usize; 3];
    let mut count = 0usize;
    for part in value.split([',', ':', ';']) {
        let pct = part.trim().parse::<usize>().ok()?;
        if pct == 0 || pct >= 100 {
            return None;
        }
        let mut split = height.saturating_mul(pct) / 100;
        split = (split / shift) * shift;
        if split == 0 || split >= height {
            return None;
        }
        splits[count] = split;
        count += 1;
        if count == splits.len() {
            break;
        }
    }
    if count == splits.len() && splits[0] < splits[1] && splits[1] < splits[2] {
        Some(splits)
    } else {
        None
    }
}
