use std::time::{Duration, Instant};

use crate::runtime_env::{
    direct_emit_frontend_rois, fast_false_positive_gate_runtime_config, live_extra_sample_mode,
    live_fastedge_runtime_config, live_hull_dp_sampling_config, live_quad_finder_config,
    live_trace_component_roi_config, outer_border_gate_interior_margin,
    same_id_evidence_alternate_config, same_id_geometry_alternate_config,
    trace_current_labeled_config,
};
use crate::{
    ArucoDictionaryKind, ArucoQuad, BitGridSampleMode, BitGridSamplerConfig, CandidateQuadFinder,
    DecodeQuadsArgs, LatticeExtrapolatedQuadConfig, QuadDetectionDecoder,
    QuadDetectionDecoderConfig, append_lattice_extrapolated_detection_quads,
    build_dictionary_key_bits16, build_dictionary_min_hamming16,
    compact_run_materialize::{
        materialize_cc_runs_compact_runs, trace_roi_quads_compact_parallel_two,
    },
    current_boundary_extrema::append_current_labeled_component_boundary_extrema_quads,
    current_fused_hull_dp::trace_current_labeled_fused_runs_component_hull_dp_quads,
    dedup_detections_after_decode_cached_with_scratch,
    detection_runtime::{
        decode_quads_into_union, decode_quads_primary_into_union,
        dedup_cross_id_overlaps_by_grid_evidence, dedup_roi_quads_before_decode,
        filter_detections_by_fast_false_positive_gate, filter_detections_by_outer_border_gate,
        filter_trace_rois_by_skip, mark_trace_rois_for_detection_quads,
        replace_detections_with_same_id_evidence_alternates,
        replace_detections_with_same_id_geometry_alternates,
    },
    dictionary,
    final_geometry_refine::{
        cleanup_final_detection_geometry_after_corner_refine_with_config_and_scratch,
        dedup_detections_after_decode, postprocess_detection_corners_if_enabled,
    },
    predecode_variants::{
        build_predecode_quad_variants_with_frame_pregate,
        build_predecode_quad_variants_with_scratch, filter_predecode_quads_by_grid_pregate,
    },
    trace_roi_rank_decode::{
        prepare_predecode_variant_source_quads, prepare_supplemental_variant_source_quads,
    },
};
use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution};
use eidos_mask::{
    CompactRunImage, ComponentGateMode, ConnectedComponents, ConnectedComponentsAlgorithm,
    TraceMaskMode,
};

use super::mask_cached_grids::{
    emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped,
    run_initial_mask_counts_for_pipeline,
};
use super::roi_frontend_env::run_roi_frontend_from_counts;
use super::roi_frontend_env::{Frame, RoiBox, Scratch};
use crate::filter_variant_quads_not_near_detections_with_scratch;
use crate::live_fastedge_runtime::{
    LiveFastedgeComponents, LiveFastedgeDetector, LiveFastedgeOutput, LiveFastedgeRuntimeConfig,
    LiveFastedgeTiming, PredecodeVariantSource,
    append_component_boundary_extrema_quad_source_if_enabled,
    append_component_hull_dp_quad_source_if_enabled, aruco_detections_with_capacity,
    aruco_quads_with_capacity, borrowed_live_luma_frame, copy_live_luma_to_frame,
    frame_roi_from_box, materialize_live_cc_runs_mask, new_parallel_roi_trace_workers,
    prepare_live_parallel_trace_rois, should_append_component_boundary_extrema_quad_source,
    should_append_component_hull_dp_quad_source,
};

const TRACE_MASK_MODE: TraceMaskMode =
    TraceMaskMode::FullFastedgeThr5Range10CellGridMaskOnlyFusedCompact;
const COMPONENT_GATE_MODE: ComponentGateMode = ComponentGateMode::NoiseMid;
const HULL_DP_MIN_BBOX_AREA: usize = 520;
const PREDECODE_SCALES_X100: &[i32] = &[96, 104];
const PREDECODE_SINGLE_SIDE_OFFSETS: &[i32] = &[32, 48, 64, 80];
const PREDECODE_BBOX_SQUARE_SCALES_X100: &[i32] = &[100];
const PREDECODE_SPLIT_SEGMENTS: &[i32] = &[2, 3, 4];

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
    split_size: usize,
    split_pad: usize,
    dst: &mut Vec<RoiBox>,
) -> bool {
    let roi_config = live_trace_component_roi_config(min_area, max_area, split_pad);
    if !roi_config.enabled {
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
            component_min_pixels: roi_config.min_pixels,
            component_min_density_x1000: roi_config.min_density_x1000,
            component_max_density_x1000: roi_config.max_density_x1000,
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
}

struct SupplementalVariantRunArgs<'a> {
    source_frame: &'a FrameLease,
    live_config: LiveFastedgeRuntimeConfig,
    width: usize,
    height: usize,
    roi_quads: &'a crate::ArucoQuads,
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
    extra_detections: &'a mut crate::ArucoDetections,
    dictionary_lookup: &'a crate::DictionaryLookupTable,
}

impl LiveFastedgeDetector {
    pub fn new_current_reviewed(
        width: usize,
        height: usize,
        dictionary_kind: ArucoDictionaryKind,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if dictionary_kind != ArucoDictionaryKind::AprilTag16h5 {
            return Err("fastedge live profile is currently tuned for AprilTag16h5".into());
        }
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
        let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
        let dictionary_lookup = dictionary.compact_lookup_table();
        let dictionary_key_bits16 = build_dictionary_key_bits16(&dictionary_lookup);
        let dictionary_min_hamming16 = build_dictionary_min_hamming16(&dictionary_lookup);
        let extra_sample_mode = live_extra_sample_mode()?;
        let decoder = QuadDetectionDecoder::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits: 0,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: 128,
                    border_bits: 1,
                    sample_mode: BitGridSampleMode::Mean3x3BestHamming,
                },
            },
        );
        let extra_decoder = QuadDetectionDecoder::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits: 0,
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

        Ok(Self {
            width,
            height,
            live_config,
            frame,
            source_frame: Some(source_frame),
            mask_frame: eidos_mask::byte_mask_frame(width, height)?,
            scratch: Scratch::default(),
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
            base_primary_decode_keys: Vec::with_capacity(192),
            detection_dedup_metas: Vec::with_capacity(128),
            same_id_evidence_kept_detections: Vec::with_capacity(96),
            same_id_evidence_kept_scores: Vec::with_capacity(96),
            cross_id_evidence_scores: Vec::with_capacity(96),
            cross_id_kept_scores: Vec::with_capacity(96),
            final_cleanup_drop: Vec::with_capacity(96),
            variant_skip_centers: Vec::with_capacity(96),
            variant_seen_keys: std::collections::HashSet::with_capacity(512),
        })
    }

    pub fn detect_luma(
        &mut self,
        raw_luma: &[u8],
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        self.detect_luma_inner(raw_luma, None)
    }

    pub fn detect_luma_arc(
        &mut self,
        raw_luma: std::sync::Arc<[u8]>,
    ) -> Result<LiveFastedgeOutput<'_>, Box<dyn std::error::Error>> {
        let raw_luma_view = std::sync::Arc::clone(&raw_luma);
        self.detect_luma_inner(raw_luma_view.as_ref(), Some(raw_luma))
    }

    fn detect_luma_inner(
        &mut self,
        raw_luma: &[u8],
        raw_luma_owned: Option<std::sync::Arc<[u8]>>,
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
        let hull_dp_sampling = live_hull_dp_sampling_config();
        let hull_dp_row_points = hull_dp_sampling.row_points;
        let hull_dp_row4_max_rows = hull_dp_sampling.row4_max_rows;
        let hull_dp_max_sampled_rows = hull_dp_sampling.max_sampled_rows;
        let base_extra_decode_enabled = live_config.base_extra_decode_enabled;
        let variant_extra_decode_enabled = live_config.variant_extra_decode_enabled;
        let primary_variants_enabled = live_config.primary_variants_enabled;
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

        let total_start = Instant::now();

        let mask_start = Instant::now();
        let _ = run_initial_mask_counts_for_pipeline(
            &self.frame,
            &mut self.scratch,
            TRACE_MASK_MODE,
            true,
            roi_frontend_config.mode.needs_tree_count(),
        );
        let mask_prep = mask_start.elapsed();
        let mask_cell_stats =
            std::time::Duration::from_secs_f64(self.scratch.mask_profile_cell_us / 1_000_000.0);
        let mask_grid_build =
            std::time::Duration::from_secs_f64(self.scratch.mask_profile_grid_us / 1_000_000.0);
        let mask_emit =
            std::time::Duration::from_secs_f64(self.scratch.mask_profile_emit_us / 1_000_000.0);
        let trace_publish =
            std::time::Duration::from_secs_f64(self.scratch.trace_profile_publish_us / 1_000_000.0);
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
        let trace_prebuild = std::time::Duration::from_secs_f64(
            self.scratch.trace_profile_prebuild_us / 1_000_000.0,
        );

        let roi_start = Instant::now();
        let _ = run_roi_frontend_from_counts(&self.frame, &mut self.scratch, roi_frontend_config);
        let ccl_roi_select = roi_start.elapsed();

        let prepare_trace_rois_start = Instant::now();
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
        let prepare_trace_rois = prepare_trace_rois_start.elapsed();
        self.output_rois.clear();
        self.output_rois
            .extend(self.trace_rois.iter().copied().map(frame_roi_from_box));
        let output_trace_roi_count = self.trace_rois.len();

        let emit_trace_cc_runs_start = Instant::now();
        let emit_trace_rois = if direct_emit_frontend_rois() {
            self.emit_rois.clear();
            self.emit_rois
                .extend(self.scratch.roi_boxes.iter().copied());
            self.emit_rois.as_slice()
        } else {
            self.trace_rois.as_slice()
        };
        let trace_mask_pixels = emit_fastedge_mask_cc_runs_from_cached_grids_for_mode_scoped(
            &self.frame,
            &mut self.scratch,
            TRACE_MASK_MODE,
            emit_trace_rois,
        );
        let emit_trace_cc_runs = emit_trace_cc_runs_start.elapsed();
        if prepare_trace_rois_from_current_components(
            &mut self.scratch,
            self.width,
            self.height,
            trace_roi_min_area,
            trace_roi_max_area,
            trace_roi_split_size,
            trace_roi_split_pad,
            &mut self.trace_rois,
        ) {
            self.output_rois.clear();
            self.output_rois
                .extend(self.trace_rois.iter().copied().map(frame_roi_from_box));
        }
        let hull_uses_current_runs = live_config.append_hull_from_current
            && should_append_component_hull_dp_quad_source(quad_mode);
        let boundary_uses_current_runs = live_config.append_hull_from_current
            && live_config.append_current_boundary_extrema
            && should_append_component_boundary_extrema_quad_source(quad_mode);
        let compact_trace_disabled = live_config.disable_compact_trace;
        let lazy_boundary_compact_runs =
            compact_trace_disabled && hull_uses_current_runs && !boundary_uses_current_runs;
        let compact_runs_needed = !lazy_boundary_compact_runs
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
        let trace_rois_for_quads = if live_config.parallel_roi_trace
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
                if live_config.append_hull_from_current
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
                    if live_config.append_hull_from_current
                        && live_config.append_current_boundary_extrema
                        && should_append_component_boundary_extrema_quad_source(quad_mode)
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
                    && live_config.parallel_roi_trace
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

                    let (trace_result, aux_result) = rayon::join(
                        || -> Result<std::time::Duration, String> {
                            let trace_compact_quads_start = Instant::now();
                            if live_config.disable_compact_trace {
                                roi_quads.items.clear();
                            } else if trace_rois.len() >= 2
                                && trace_workers.len() >= 2
                                && live_config.parallel_roi_trace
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
                            if live_config.append_hull_from_current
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
                                if live_config.append_hull_from_current
                                    && live_config.append_current_boundary_extrema
                                    && should_append_component_boundary_extrema_quad_source(
                                        quad_mode,
                                    )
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
                    trace_compact_quads =
                        trace_result.map_err(|message| std::io::Error::other(message))?;
                    let aux_timings =
                        aux_result.map_err(|message| std::io::Error::other(message))?;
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
                        && live_config.parallel_roi_trace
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
                    if live_config.append_hull_from_current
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
                        if live_config.append_hull_from_current
                            && live_config.append_current_boundary_extrema
                            && should_append_component_boundary_extrema_quad_source(quad_mode)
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

        let decode_base_start = Instant::now();
        decode_quads_into_union(
            &mut self.decoder,
            if base_extra_decode_enabled {
                Some(&mut self.extra_decoder)
            } else {
                None
            },
            &mut self.extra_detections,
            &mut self.base_extra_decode_quads,
            &mut self.base_primary_decode_keys,
            &live_config.base_extra_pregate,
            source_frame,
            &self.roi_quads,
            &self.dictionary_key_bits16,
            &self.dictionary_min_hamming16,
            &mut self.detections,
        )?;
        let decode_base = decode_base_start.elapsed();
        let base_extra_decode_quad_count = self.base_extra_decode_quads.items.len();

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
            decode_quads_primary_into_union(
                &mut self.decoder,
                if live_config.lattice_rescue_extra_decoder {
                    Some(&mut self.extra_decoder)
                } else {
                    None
                },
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

        let decode_primary_variants_start = Instant::now();
        if primary_variants_enabled {
            decode_quads_primary_into_union(
                &mut self.decoder,
                if variant_extra_decode_enabled {
                    Some(&mut self.extra_decoder)
                } else {
                    None
                },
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
        }
        let decode_primary_variants = decode_primary_variants_start.elapsed();

        let supplemental_variants = Self::run_supplemental_variants(SupplementalVariantRunArgs {
            source_frame,
            live_config,
            width: self.width,
            height: self.height,
            roi_quads: &self.roi_quads,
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
            extra_detections: &mut self.extra_detections,
            dictionary_lookup: &self.dictionary_lookup,
        })?;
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

        let final_postprocess = Self::run_final_postprocess(
            source_frame,
            live_config,
            &mut self.detections,
            &self.dictionary_lookup,
            self.width,
            self.height,
            &mut self.same_id_evidence_kept_detections,
            &mut self.same_id_evidence_kept_scores,
            &mut self.cross_id_evidence_scores,
            &mut self.cross_id_kept_scores,
            &mut self.detection_dedup_metas,
            &mut self.final_cleanup_drop,
        )?;
        let decode_post = decode_start.elapsed();

        let timing = LiveFastedgeTiming {
            total: total_start.elapsed(),
            source_setup,
            mask_prep,
            mask_cell_stats,
            mask_grid_build,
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
            trace_join,
            trace_workspace_prepare,
            trace_relabel,
            trace_root_chain,
            trace_post_compact,
            trace_ready_finalize,
            trace_prebuild,
            selective_trace_predecode,
            prepare_variant_source,
            decode_post,
            quad_dedup,
            build_primary_variants,
            decode_base,
            filter_primary_variants,
            pregate_primary_variants,
            decode_primary_variants,
            prepare_supplemental_source,
            pregate_supplemental_source,
            build_supplemental_variants,
            pregate_supplemental_variants,
            decode_supplemental_variants,
            final_postprocess,
            trace_roi_count,
            roi_quad_count_before_dedup,
            roi_quad_count_after_dedup,
            frame_pixels: self.width.saturating_mul(self.height),
            mask_pixels: self.scratch.mask_pixels_cached.max(trace_mask_pixels),
            direct_active_cells: self.scratch.direct_active_cells.len()
                + self.scratch.direct_active_cells_b.len()
                + self.scratch.direct_active_cells_c.len()
                + self.scratch.direct_active_cells_d.len(),
            direct_active_indices: self.scratch.direct_active_indices.len()
                + self.scratch.direct_active_indices_b.len(),
            cc_run_count: self.scratch.cc_runs.len(),
            trace_run_count: self.scratch.trace_runs.len(),
            trace_binary_run_count: self.scratch.trace_binary_runs.len(),
            trace_fused_run_count: self.scratch.trace_fused_runs.len(),
            trace_touched_root_count: self.scratch.trace_touched_roots.len(),
            trace_pre_filter_run_count: self.scratch.trace_pre_filter_run_count,
            trace_post_filter_run_count: self.scratch.trace_post_filter_run_count,
            trace_support_filter_dropped_runs: self.scratch.trace_support_filter_dropped_runs,
            trace_support_filter_dropped_pixels: self.scratch.trace_support_filter_dropped_pixels,
            trace_roi_scope_requested: self.scratch.trace_roi_scope_requested,
            trace_roi_scope_used: self.scratch.trace_roi_scope_used,
            trace_roi_scope_full_frame: self.scratch.trace_roi_scope_full_frame,
            trace_roi_scope_selected_area_x1000: self.scratch.trace_roi_scope_selected_area_x1000,
            trace_roi_scope_union_area_x1000: self.scratch.trace_roi_scope_union_area_x1000,
            trace_roi_scope_summed_area_x1000: self.scratch.trace_roi_scope_summed_area_x1000,
            compact_run_count: self.compact_runs.runs().len(),
            trace_roi_area_sum,
            trace_roi_area_max,
            variant_source_quad_count,
            primary_variant_quad_count,
            filtered_primary_variant_quad_count,
            pregated_primary_variant_quad_count,
            base_extra_decode_quad_count,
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
            decode_quads_primary_into_union(
                args.decoder,
                if live_config.variant_extra_decode_enabled {
                    Some(args.extra_decoder)
                } else {
                    None
                },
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
        detections: &mut crate::ArucoDetections,
        dictionary_lookup: &crate::DictionaryLookupTable,
        width: usize,
        height: usize,
        same_id_evidence_kept_detections: &mut Vec<crate::ArucoDetection2d>,
        same_id_evidence_kept_scores: &mut Vec<crate::DetectionGridEvidenceScore>,
        cross_id_evidence_scores: &mut Vec<crate::DetectionGridEvidenceScore>,
        cross_id_kept_scores: &mut Vec<crate::DetectionGridEvidenceScore>,
        detection_dedup_metas: &mut Vec<crate::DetectionDedupMeta>,
        final_cleanup_drop: &mut Vec<bool>,
    ) -> Result<std::time::Duration, Box<dyn std::error::Error>> {
        let final_postprocess_start = Instant::now();
        if !live_config.skip_outer_border_gate {
            let interior_margin = if live_config.cache_decode_post_env {
                live_config.outer_border_gate_interior_margin
            } else {
                outer_border_gate_interior_margin()
            };
            filter_detections_by_outer_border_gate(source_frame, detections, 8, interior_margin)?;
        }
        if !live_config.skip_fast_fp_gate {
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
        }
        if live_config.cache_decode_post_env {
            replace_detections_with_same_id_geometry_alternates(
                detections,
                &live_config.same_id_geom_alt,
            );
            replace_detections_with_same_id_evidence_alternates(
                source_frame,
                detections,
                dictionary_lookup,
                &live_config.same_id_evidence_alt,
                same_id_evidence_kept_detections,
                same_id_evidence_kept_scores,
            )?;
        } else {
            let same_id_geom_alt = same_id_geometry_alternate_config();
            let same_id_evidence_alt = same_id_evidence_alternate_config();
            replace_detections_with_same_id_geometry_alternates(detections, &same_id_geom_alt);
            replace_detections_with_same_id_evidence_alternates(
                source_frame,
                detections,
                dictionary_lookup,
                &same_id_evidence_alt,
                same_id_evidence_kept_detections,
                same_id_evidence_kept_scores,
            )?;
        }
        dedup_cross_id_overlaps_by_grid_evidence(
            source_frame,
            detections,
            dictionary_lookup,
            cross_id_evidence_scores,
            cross_id_kept_scores,
            detection_dedup_metas,
        )?;
        if !live_config.skip_detection_dedup {
            if live_config.fast_detection_dedup {
                dedup_detections_after_decode_cached_with_scratch(
                    detections,
                    true,
                    detection_dedup_metas,
                );
            } else {
                dedup_detections_after_decode(detections, true, true);
            }
        }
        if !live_config.skip_corner_postprocess {
            postprocess_detection_corners_if_enabled(
                source_frame,
                detections,
                width,
                height,
                &live_config.corner_postprocess,
            )?;
        }
        if !live_config.skip_final_geom_cleanup {
            cleanup_final_detection_geometry_after_corner_refine_with_config_and_scratch(
                detections,
                width,
                height,
                &live_config.final_geom_cleanup,
                final_cleanup_drop,
            );
        }
        Ok(final_postprocess_start.elapsed())
    }
}
