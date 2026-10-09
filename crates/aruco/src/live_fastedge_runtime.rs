use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, CandidateQuadFinder,
    CandidateQuadFinderConfig, DetectionDedupMeta, DetectionGridEvidenceScore,
    DictionaryLookupTable, FinalGeometryCleanupConfig, QuadDetectionDecoder,
    detection_runtime::{
        FastFalsePositiveGateRuntimeConfig, SameIdEvidenceAlternateConfig,
        SameIdGeometryAlternateConfig,
    },
    final_geometry_cleanup::FinalGeometryCleanupMeta,
    final_geometry_refine::LiveCornerPostprocessConfig,
    predecode_variants::LiveBaseExtraPregateConfig,
    runtime_env::{
        RoiFrontendConfig, append_component_boundary_extrema_quad_source_enabled,
        append_component_hull_dp_quad_source_enabled, live_parallel_trace_config,
    },
};
use eidos_contour::QuadMode;
use eidos_core::{
    ColorSpace, ExternalBacking, FourCc, FrameLease, FrameMeta, FrameMutability, MaskFrame,
    MediaFormat, Resolution, plane_layout_with_stride,
};
use eidos_frame::FrameRoi;
use eidos_mask::{
    BinaryRun, CompactRunImage, ComponentRunRecord, ConnectedComponents,
    ThresholdActiveCellBandRunEmitProfile,
};

use crate::roi_frontend_env::{Frame, RoiBox, Scratch};

static LIVE_DEBUG_DECODE_QUADS_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_live_debug_decode_quads_enabled(enabled: bool) {
    LIVE_DEBUG_DECODE_QUADS_ENABLED.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn live_debug_decode_quads_override_enabled() -> bool {
    LIVE_DEBUG_DECODE_QUADS_ENABLED.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) fn frame_roi_from_box(roi: RoiBox) -> FrameRoi {
    FrameRoi {
        x: roi.x0 as u32,
        y: roi.y0 as u32,
        width: roi.x1.saturating_sub(roi.x0) as u32,
        height: roi.y1.saturating_sub(roi.y0) as u32,
    }
}

pub(crate) fn aruco_quads_with_capacity(capacity: usize) -> ArucoQuads {
    ArucoQuads {
        items: Vec::with_capacity(capacity),
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LiveDecodePassStats {
    pub primary_input_count: usize,
    pub primary_decoded_count: usize,
    pub primary_rejected_count: usize,
    pub primary_sampler_out_of_bounds_count: usize,
    pub primary_correction_reject_count: usize,
    pub primary_empty_dictionary_reject_count: usize,
    pub primary_wrong_size_reject_count: usize,
    pub extra_input_count: usize,
    pub extra_decoded_count: usize,
    pub extra_rejected_count: usize,
    pub extra_sampler_out_of_bounds_count: usize,
    pub extra_correction_reject_count: usize,
    pub extra_empty_dictionary_reject_count: usize,
    pub extra_wrong_size_reject_count: usize,
    pub extra_pregate_rejected_count: usize,
}

impl LiveDecodePassStats {
    pub fn add_assign(&mut self, other: Self) {
        self.primary_input_count = self
            .primary_input_count
            .saturating_add(other.primary_input_count);
        self.primary_decoded_count = self
            .primary_decoded_count
            .saturating_add(other.primary_decoded_count);
        self.primary_rejected_count = self
            .primary_rejected_count
            .saturating_add(other.primary_rejected_count);
        self.primary_sampler_out_of_bounds_count = self
            .primary_sampler_out_of_bounds_count
            .saturating_add(other.primary_sampler_out_of_bounds_count);
        self.primary_correction_reject_count = self
            .primary_correction_reject_count
            .saturating_add(other.primary_correction_reject_count);
        self.primary_empty_dictionary_reject_count = self
            .primary_empty_dictionary_reject_count
            .saturating_add(other.primary_empty_dictionary_reject_count);
        self.primary_wrong_size_reject_count = self
            .primary_wrong_size_reject_count
            .saturating_add(other.primary_wrong_size_reject_count);
        self.extra_input_count = self
            .extra_input_count
            .saturating_add(other.extra_input_count);
        self.extra_decoded_count = self
            .extra_decoded_count
            .saturating_add(other.extra_decoded_count);
        self.extra_rejected_count = self
            .extra_rejected_count
            .saturating_add(other.extra_rejected_count);
        self.extra_sampler_out_of_bounds_count = self
            .extra_sampler_out_of_bounds_count
            .saturating_add(other.extra_sampler_out_of_bounds_count);
        self.extra_correction_reject_count = self
            .extra_correction_reject_count
            .saturating_add(other.extra_correction_reject_count);
        self.extra_empty_dictionary_reject_count = self
            .extra_empty_dictionary_reject_count
            .saturating_add(other.extra_empty_dictionary_reject_count);
        self.extra_wrong_size_reject_count = self
            .extra_wrong_size_reject_count
            .saturating_add(other.extra_wrong_size_reject_count);
        self.extra_pregate_rejected_count = self
            .extra_pregate_rejected_count
            .saturating_add(other.extra_pregate_rejected_count);
    }

    pub fn input_count(self) -> usize {
        self.primary_input_count
            .saturating_add(self.extra_input_count)
    }

    pub fn decoded_count(self) -> usize {
        self.primary_decoded_count
            .saturating_add(self.extra_decoded_count)
    }

    pub fn rejected_count(self) -> usize {
        self.primary_rejected_count
            .saturating_add(self.extra_rejected_count)
    }

    pub fn sampler_out_of_bounds_count(self) -> usize {
        self.primary_sampler_out_of_bounds_count
            .saturating_add(self.extra_sampler_out_of_bounds_count)
    }

    pub fn correction_reject_count(self) -> usize {
        self.primary_correction_reject_count
            .saturating_add(self.extra_correction_reject_count)
    }

    pub fn empty_dictionary_reject_count(self) -> usize {
        self.primary_empty_dictionary_reject_count
            .saturating_add(self.extra_empty_dictionary_reject_count)
    }

    pub fn wrong_size_reject_count(self) -> usize {
        self.primary_wrong_size_reject_count
            .saturating_add(self.extra_wrong_size_reject_count)
    }

    pub fn estimated_payload_sample_count(self) -> usize {
        self.input_count().saturating_mul(16)
    }

    pub fn estimated_mean3x3_luma_load_count(self) -> usize {
        self.estimated_payload_sample_count().saturating_mul(9)
    }

    pub(crate) fn from_union_report(report: crate::detection_runtime::DecodeUnionReport) -> Self {
        Self {
            primary_input_count: report.primary.input_count,
            primary_decoded_count: report.primary.decoded_count,
            primary_rejected_count: report.primary.rejected_count,
            primary_sampler_out_of_bounds_count: report.primary.sampler_out_of_bounds_count,
            primary_correction_reject_count: report.primary.correction_reject_count,
            primary_empty_dictionary_reject_count: report.primary.empty_dictionary_reject_count,
            primary_wrong_size_reject_count: report.primary.wrong_size_reject_count,
            extra_input_count: report.extra.input_count,
            extra_decoded_count: report.extra.decoded_count,
            extra_rejected_count: report.extra.rejected_count,
            extra_sampler_out_of_bounds_count: report.extra.sampler_out_of_bounds_count,
            extra_correction_reject_count: report.extra.correction_reject_count,
            extra_empty_dictionary_reject_count: report.extra.empty_dictionary_reject_count,
            extra_wrong_size_reject_count: report.extra.wrong_size_reject_count,
            extra_pregate_rejected_count: report.extra_pregate_rejected_count,
        }
    }
}

pub(crate) fn aruco_detections_with_capacity(capacity: usize) -> ArucoDetections {
    ArucoDetections {
        items: Vec::with_capacity(capacity),
    }
}

pub(crate) fn prepare_live_parallel_trace_rois(
    rois: &[RoiBox],
    frame_width: usize,
    frame_height: usize,
    dst: &mut Vec<RoiBox>,
) -> bool {
    let config = live_parallel_trace_config();
    if !config.enabled {
        return false;
    }

    dst.clear();
    let mut scratch = eidos_geometry::HalfOpenBoxStripeSplitCleanScratch::default();
    eidos_geometry::HalfOpenBoxStripeSplitCleaner::new(
        eidos_geometry::HalfOpenBoxStripeSplitCleanConfig {
            split_count: config.split_count,
            min_area: config.min_area,
            min_span: config.min_span,
            overlap: config.overlap,
        },
    )
    .split_into(
        eidos_geometry::HalfOpenBoxStripeSplitCleanArgs {
            boxes: rois,
            width: frame_width,
            height: frame_height,
        },
        &mut scratch,
        dst,
    );

    dst.len() >= 2
}

pub(crate) fn copy_live_luma_to_frame(
    raw_luma: &[u8],
    width: usize,
    dst: &mut FrameLease,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut rows = dst.visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        let start = y * width;
        row.data()[..width].copy_from_slice(&raw_luma[start..start + width]);
    });
    Ok(())
}

pub(crate) struct LiveLumaExternalBacking {
    data: std::sync::Arc<[u8]>,
}

impl ExternalBacking for LiveLumaExternalBacking {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.data.as_ref())
    }

    fn backing_bytes(&self) -> Option<usize> {
        Some(self.data.len())
    }

    fn backing_kind(&self) -> &'static str {
        "eidos-live-fastedge-luma"
    }
}

pub(crate) fn borrowed_live_luma_frame(
    frame: &Frame,
) -> Result<FrameLease, Box<dyn std::error::Error>> {
    let resolution =
        Resolution::new(frame.width as u32, frame.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    let meta = FrameMeta::new(format, 0).with_mutability(FrameMutability::ReadOnly);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, frame.width);
    let backing: std::sync::Arc<dyn ExternalBacking> =
        std::sync::Arc::new(LiveLumaExternalBacking {
            data: std::sync::Arc::clone(&frame.gray),
        });
    let lease = FrameLease::from_external(meta, smallvec::smallvec![layout], backing);
    lease.validate_plane_layouts()?;
    Ok(lease)
}

pub(crate) fn materialize_live_cc_runs_mask(
    width: usize,
    height: usize,
    scratch: &mut Scratch,
    dst: &mut MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    eidos_mask::TraceComponentRunEntryByteMaskMaterializeCleaner::new(
        eidos_mask::TraceComponentRunEntryByteMaskMaterializeCleanConfig {
            clamp_to_frame: true,
            active_value: 255,
            inactive_value: 0,
        },
    )
    .apply(
        eidos_mask::TraceComponentRunEntryByteMaskMaterializeCleanArgs {
            mask: &mut scratch.mask,
            runs: scratch.cc_runs.as_slice(),
            fallback_runs: scratch.trace_fused_runs.as_slice(),
            width,
            height,
            active_labels: None,
            cache_ready: &mut scratch.mask_ready,
            cached_mask_pixels: Some(&mut scratch.mask_pixels_cached),
        },
        &mut scratch.component_run_entry_byte_mask_materialize_cleanup,
    )
    .expect("component runs should materialize into live mask");
    eidos_mask::TraceByteMaskFrameCopyCleaner::default().copy(
        eidos_mask::TraceByteMaskFrameCopyCleanArgs {
            mask: &scratch.mask,
            width,
            height: dst.as_frame().descriptor().height as usize,
            dst,
        },
        &mut scratch.trace_byte_mask_frame_copy,
    )?;
    Ok(())
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum PredecodeVariantSource {
    All,
    Trace,
}

pub(crate) struct ParallelRoiTraceWorker {
    pub(crate) quad_finder: CandidateQuadFinder,
    pub(crate) indexed_quads: Vec<(usize, ArucoQuad)>,
    pub(crate) assignment_indices: Vec<usize>,
    pub(crate) assignment_order: Vec<usize>,
    pub(crate) assignment_weights: Vec<usize>,
    pub(crate) assignment_mask_pixels: Vec<usize>,
    pub(crate) compact_run_roi_lpt_order: eidos_mask::CompactRunRoiLptOrderCleanScratch,
    pub(crate) compact_run_roi_lpt_nway_assign: eidos_mask::CompactRunRoiLptNWayAssignCleanScratch,
    pub(crate) area_roi_lpt_order: eidos_mask::AreaRoiLptOrderCleanScratch,
    pub(crate) area_roi_lpt_nway_assign: eidos_mask::AreaRoiLptNWayAssignCleanScratch,
    pub(crate) indexed_candidate_merge: eidos_contour::IndexedCandidateMergeCleanScratch<ArucoQuad>,
}

pub(crate) fn new_parallel_roi_trace_workers(
    config: CandidateQuadFinderConfig,
    worker_count: usize,
) -> Vec<ParallelRoiTraceWorker> {
    let mut workers = Vec::with_capacity(worker_count);
    for _ in 0..worker_count {
        workers.push(ParallelRoiTraceWorker {
            quad_finder: CandidateQuadFinder::new_with_external_only(config, true),
            indexed_quads: Vec::with_capacity(256),
            assignment_indices: Vec::with_capacity(64),
            assignment_order: Vec::with_capacity(64),
            assignment_weights: Vec::with_capacity(64),
            assignment_mask_pixels: Vec::with_capacity(64),
            compact_run_roi_lpt_order: eidos_mask::CompactRunRoiLptOrderCleanScratch::default(),
            compact_run_roi_lpt_nway_assign:
                eidos_mask::CompactRunRoiLptNWayAssignCleanScratch::default(),
            area_roi_lpt_order: eidos_mask::AreaRoiLptOrderCleanScratch::default(),
            area_roi_lpt_nway_assign: eidos_mask::AreaRoiLptNWayAssignCleanScratch::default(),
            indexed_candidate_merge: eidos_contour::IndexedCandidateMergeCleanScratch::default(),
        });
    }
    workers
}

pub(crate) fn should_append_component_hull_dp_quad_source(quad_mode: QuadMode) -> bool {
    append_component_hull_dp_quad_source_enabled()
        && quad_mode.needs_compact_runs()
        && !matches!(
            quad_mode,
            QuadMode::MaskComponentBoundaryExtremaHullDp
                | QuadMode::FastedgeCellHullDp
                | QuadMode::ComponentHullDp
        )
}

pub(crate) fn should_append_component_boundary_extrema_quad_source(quad_mode: QuadMode) -> bool {
    append_component_boundary_extrema_quad_source_enabled()
        && quad_mode.needs_compact_runs()
        && !matches!(
            quad_mode,
            QuadMode::ComponentBoundaryExtrema | QuadMode::RoiComponentBoundaryExtrema
        )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn append_component_hull_dp_quad_source_if_enabled(
    quad_mode: QuadMode,
    component_finder: &mut ConnectedComponents,
    frame_width: usize,
    frame_height: usize,
    runs: &CompactRunImage,
    rois: &[RoiBox],
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    if !should_append_component_hull_dp_quad_source(quad_mode) {
        return Ok(());
    }
    let finder = eidos_contour::CompactRunComponentHullDpQuadBatchCleaner::new(
        eidos_contour::CompactRunComponentHullDpQuadBatchCleanConfig {
            filter_for_union: true,
            ..eidos_contour::CompactRunComponentHullDpQuadBatchCleanConfig::default()
        },
    );
    let mut scratch = eidos_contour::CompactRunComponentHullDpQuadBatchCleanScratch::default();
    let mut contour_quads = Vec::new();
    let report = finder.find_into(
        eidos_contour::CompactRunComponentHullDpQuadBatchCleanArgs {
            component_finder,
            frame_width,
            frame_height,
            runs,
            rois,
        },
        &mut scratch,
        &mut contour_quads,
    )?;
    dst.items.reserve(report.quad_count);
    eidos_contour::ContourExtremaQuadItemsAppendCleaner::new(
        eidos_contour::ContourExtremaQuadItemsAppendCleanConfig {
            filter_basic: true,
            reserve_for_source: false,
        },
    )
    .append(
        eidos_contour::ContourExtremaQuadItemsAppendCleanArgs {
            quads: contour_quads.as_slice(),
            items: &mut dst.items,
        },
        &mut eidos_contour::ContourExtremaQuadItemsAppendScratch,
    );
    Ok(())
}

pub(crate) fn append_component_boundary_extrema_quad_source_if_enabled(
    quad_mode: QuadMode,
    component_finder: &mut ConnectedComponents,
    frame_width: usize,
    frame_height: usize,
    runs: &CompactRunImage,
    rois: &[RoiBox],
    dst: &mut ArucoQuads,
) -> Result<(), Box<dyn std::error::Error>> {
    if !should_append_component_boundary_extrema_quad_source(quad_mode) {
        return Ok(());
    }
    if rois.is_empty() {
        return Ok(());
    }
    let mut finder_scratch =
        eidos_contour::CompactRunComponentBoundaryExtremaCleanScratch::default();
    let mut component_quads = Vec::new();
    let report = eidos_contour::CompactRunComponentBoundaryExtremaCleaner::default().find_into(
        eidos_contour::CompactRunComponentBoundaryExtremaCleanArgs {
            component_finder,
            frame_width,
            frame_height,
            runs,
            rois,
        },
        &mut finder_scratch,
        &mut component_quads,
    )?;
    dst.items.reserve(report.quad_count);
    eidos_contour::ContourExtremaQuadItemsAppendCleaner::new(
        eidos_contour::ContourExtremaQuadItemsAppendCleanConfig {
            filter_basic: true,
            reserve_for_source: false,
        },
    )
    .append(
        eidos_contour::ContourExtremaQuadItemsAppendCleanArgs {
            quads: component_quads.as_slice(),
            items: &mut dst.items,
        },
        &mut eidos_contour::ContourExtremaQuadItemsAppendScratch,
    );
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LiveFastedgeTiming {
    pub total: std::time::Duration,
    pub source_setup: std::time::Duration,
    pub mask_prep: std::time::Duration,
    pub mask_cell_stats: std::time::Duration,
    pub mask_grid_build: std::time::Duration,
    pub mask_regular_grid: std::time::Duration,
    pub mask_shifted_grid: std::time::Duration,
    pub mask_emit: std::time::Duration,
    pub ccl_roi_select: std::time::Duration,
    pub prepare_trace_rois: std::time::Duration,
    pub emit_trace_cc_runs: std::time::Duration,
    pub materialize_compact_runs: std::time::Duration,
    pub roi_quads: std::time::Duration,
    pub trace_compact_quads: std::time::Duration,
    pub append_hull_dp_quads: std::time::Duration,
    pub append_boundary_extrema_quads: std::time::Duration,
    pub trace_publish: std::time::Duration,
    pub trace_publish_select: std::time::Duration,
    pub trace_publish_row_emit: std::time::Duration,
    pub trace_publish_row_label: std::time::Duration,
    pub trace_publish_top: std::time::Duration,
    pub trace_publish_bottom: std::time::Duration,
    pub trace_publish_top_select: std::time::Duration,
    pub trace_publish_bottom_select: std::time::Duration,
    pub trace_publish_top_row_emit: std::time::Duration,
    pub trace_publish_bottom_row_emit: std::time::Duration,
    pub trace_publish_top_row_label: std::time::Duration,
    pub trace_publish_bottom_row_label: std::time::Duration,
    pub trace_slab_clear: std::time::Duration,
    pub trace_slab_cell_fill: std::time::Duration,
    pub trace_slab_bit_read: std::time::Duration,
    pub trace_slab_run_push: std::time::Duration,
    pub trace_slab_profile: std::time::Duration,
    pub trace_slab_cell_fill_unaccounted: std::time::Duration,
    pub trace_slab_scan: std::time::Duration,
    pub trace_top_slab_clear: std::time::Duration,
    pub trace_bottom_slab_clear: std::time::Duration,
    pub trace_top_slab_cell_fill: std::time::Duration,
    pub trace_bottom_slab_cell_fill: std::time::Duration,
    pub trace_top_slab_bit_read: std::time::Duration,
    pub trace_bottom_slab_bit_read: std::time::Duration,
    pub trace_top_slab_run_push: std::time::Duration,
    pub trace_bottom_slab_run_push: std::time::Duration,
    pub trace_top_slab_profile: std::time::Duration,
    pub trace_bottom_slab_profile: std::time::Duration,
    pub trace_top_slab_cell_fill_unaccounted: std::time::Duration,
    pub trace_bottom_slab_cell_fill_unaccounted: std::time::Duration,
    pub trace_top_slab_scan: std::time::Duration,
    pub trace_bottom_slab_scan: std::time::Duration,
    pub trace_join: std::time::Duration,
    pub trace_workspace_prepare: std::time::Duration,
    pub trace_relabel: std::time::Duration,
    pub trace_root_chain: std::time::Duration,
    pub trace_post_compact: std::time::Duration,
    pub trace_ready_finalize: std::time::Duration,
    pub trace_prebuild: std::time::Duration,
    pub selective_trace_predecode: std::time::Duration,
    pub prepare_variant_source: std::time::Duration,
    pub predecode_edge_refine: std::time::Duration,
    pub decode_post: std::time::Duration,
    pub quad_dedup: std::time::Duration,
    pub build_primary_variants: std::time::Duration,
    pub decode_base: std::time::Duration,
    pub decode_base_primary: std::time::Duration,
    pub decode_base_extra_select: std::time::Duration,
    pub decode_base_extra: std::time::Duration,
    pub decode_base_extra_publish: std::time::Duration,
    pub filter_primary_variants: std::time::Duration,
    pub pregate_primary_variants: std::time::Duration,
    pub decode_primary_variants: std::time::Duration,
    pub decode_primary_core: std::time::Duration,
    pub failed_local_filter_build: std::time::Duration,
    pub failed_local_initial_filter: std::time::Duration,
    pub failed_local_edge_refine_build: std::time::Duration,
    pub failed_local_split_build: std::time::Duration,
    pub failed_local_transform_build: std::time::Duration,
    pub failed_local_refilter: std::time::Duration,
    pub failed_local_decode: std::time::Duration,
    pub failed_extra_perspective_build: std::time::Duration,
    pub failed_extra_perspective_decode: std::time::Duration,
    pub failed_fine_filter_build: std::time::Duration,
    pub failed_fine_decode: std::time::Duration,
    pub lattice_rescue_decode: std::time::Duration,
    pub prepare_supplemental_source: std::time::Duration,
    pub pregate_supplemental_source: std::time::Duration,
    pub build_supplemental_variants: std::time::Duration,
    pub pregate_supplemental_variants: std::time::Duration,
    pub decode_supplemental_variants: std::time::Duration,
    pub final_postprocess: std::time::Duration,
    pub final_outer_border_gate: std::time::Duration,
    pub final_fast_fp_gate: std::time::Duration,
    pub final_same_id_geom_alt: std::time::Duration,
    pub final_same_id_evidence_alt: std::time::Duration,
    pub final_cross_id_evidence: std::time::Duration,
    pub final_corrected_edge_filter: std::time::Duration,
    pub final_detection_dedup: std::time::Duration,
    pub final_corner_postprocess: std::time::Duration,
    pub final_geom_cleanup: std::time::Duration,
    pub final_source_quad_snap: std::time::Duration,
    pub final_input_detection_count: usize,
    pub final_after_outer_border_gate_count: usize,
    pub final_after_fast_fp_gate_count: usize,
    pub final_after_same_id_geom_alt_count: usize,
    pub final_after_same_id_evidence_alt_count: usize,
    pub final_after_cross_id_evidence_count: usize,
    pub final_after_corrected_edge_filter_count: usize,
    pub final_after_detection_dedup_count: usize,
    pub final_after_source_quad_snap_count: usize,
    pub final_after_corner_postprocess_count: usize,
    pub final_after_geom_cleanup_count: usize,
    pub decode_base_stats: LiveDecodePassStats,
    pub decode_primary_core_stats: LiveDecodePassStats,
    pub failed_local_decode_stats: LiveDecodePassStats,
    pub failed_extra_perspective_decode_stats: LiveDecodePassStats,
    pub failed_fine_decode_stats: LiveDecodePassStats,
    pub supplemental_decode_stats: LiveDecodePassStats,
    pub lattice_rescue_decode_stats: LiveDecodePassStats,
    pub trace_roi_count: usize,
    pub roi_quad_count_before_dedup: usize,
    pub roi_quad_count_after_dedup: usize,
    pub frame_pixels: usize,
    pub mask_pixels: usize,
    pub direct_active_cells: usize,
    pub direct_full_active_cells: usize,
    pub direct_partial_active_cells: usize,
    pub direct_active_indices: usize,
    pub cc_run_count: usize,
    pub trace_run_count: usize,
    pub trace_binary_run_count: usize,
    pub trace_fused_run_count: usize,
    pub cc_label_count: usize,
    pub trace_candidate_root_count: usize,
    pub trace_touched_root_count: usize,
    pub trace_pre_filter_run_count: usize,
    pub trace_post_filter_run_count: usize,
    pub trace_support_filter_dropped_runs: usize,
    pub trace_support_filter_dropped_pixels: usize,
    pub trace_same_candidate_rows: usize,
    pub trace_same_hit_rows: usize,
    pub trace_same_hit_runs: usize,
    pub trace_label_new_count: usize,
    pub trace_label_union_count: usize,
    pub trace_label_find_count: usize,
    pub trace_label_root_canonical_hit_count: usize,
    pub trace_label_root_full_walk_count: usize,
    pub trace_label_previous_scan_count: usize,
    pub trace_label_overlap_count: usize,
    pub trace_label_bound_update_count: usize,
    pub trace_empty_active_band_skip_count: usize,
    pub trace_empty_active_row_skip_count: usize,
    pub trace_label_event_run_count: usize,
    pub trace_label_event_union_count: usize,
    pub trace_emit_profile: ThresholdActiveCellBandRunEmitProfile,
    pub trace_roi_scope_requested: usize,
    pub trace_roi_scope_used: usize,
    pub trace_roi_scope_full_frame: usize,
    pub trace_roi_scope_selected_area_x1000: usize,
    pub trace_roi_scope_union_area_x1000: usize,
    pub trace_roi_scope_summed_area_x1000: usize,
    pub trace_candidate_geom_broad_runs_avoided: usize,
    pub trace_candidate_geom_bounds_runs_scanned: usize,
    pub trace_candidate_geom_touched_roots: usize,
    pub trace_candidate_geom_considered_roots: usize,
    pub trace_candidate_geom_candidate_roots: usize,
    pub trace_candidate_geom_input_root_runs: usize,
    pub trace_candidate_geom_reused_root_runs: usize,
    pub trace_candidate_geom_skipped_root_runs: usize,
    pub trace_candidate_geom_fallback_prebuild_skipped: usize,
    pub trace_candidate_geom_ready: usize,
    pub compact_run_count: usize,
    pub trace_roi_area_sum: usize,
    pub trace_roi_area_max: usize,
    pub variant_source_quad_count: usize,
    pub primary_variant_quad_count: usize,
    pub filtered_primary_variant_quad_count: usize,
    pub pregated_primary_variant_quad_count: usize,
    pub base_extra_decode_quad_count: usize,
    pub failed_local_source_quad_count: usize,
    pub failed_local_variant_quad_count: usize,
    pub failed_local_split_generated_count: usize,
    pub failed_local_split_pregate_attempt_count: usize,
    pub failed_local_split_pregate_reject_count: usize,
    pub failed_local_split_accept_count: usize,
    pub failed_local_split_kind_attempt_counts: [usize; 6],
    pub failed_local_split_kind_accept_counts: [usize; 6],
    pub failed_extra_perspective_quad_count: usize,
    pub failed_fine_source_quad_count: usize,
    pub failed_fine_variant_quad_count: usize,
    pub primary_core_added_detection_count: usize,
    pub failed_local_added_detection_count: usize,
    pub failed_extra_perspective_added_detection_count: usize,
    pub failed_fine_added_detection_count: usize,
    pub supplemental_source_quad_count: usize,
    pub pregated_supplemental_source_quad_count: usize,
    pub supplemental_variant_quad_count: usize,
    pub pregated_supplemental_variant_quad_count: usize,
    pub supplemental_decode_quad_count: usize,
}

pub struct LiveFastedgeOutput<'a> {
    pub rois: &'a [FrameRoi],
    pub quads: &'a ArucoQuads,
    pub quad_sources: &'a [u8],
    pub decode_debug_quads: LiveDecodeDebugQuads<'a>,
    pub detections: &'a ArucoDetections,
    pub cc_runs: &'a [ComponentRunRecord],
    pub components: LiveFastedgeComponents<'a>,
    pub timing: LiveFastedgeTiming,
}

pub struct LiveDecodeDebugQuads<'a> {
    pub base: &'a ArucoQuads,
    pub base_extra: &'a ArucoQuads,
    pub lattice_rescue: &'a ArucoQuads,
    pub primary_core: &'a ArucoQuads,
    pub failed_local: &'a ArucoQuads,
    pub failed_extra_perspective: &'a ArucoQuads,
    pub failed_fine: &'a ArucoQuads,
    pub supplemental: &'a ArucoQuads,
    pub pre_final_detections: &'a ArucoDetections,
}

pub struct LiveFastedgeComponents<'a> {
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub touched_roots: &'a [usize],
}

#[derive(Clone, Copy)]
pub(crate) struct LiveFastedgeRuntimeConfig {
    pub(crate) zero_copy_source_frame: bool,
    pub(crate) base_extra_decode_enabled: bool,
    pub(crate) variant_extra_decode_enabled: bool,
    pub(crate) primary_variants_enabled: bool,
    pub(crate) fused_primary_variants: bool,
    pub(crate) supplemental_variants_enabled: bool,
    pub(crate) primary_max_variants: usize,
    pub(crate) primary_skip_center_px: f32,
    pub(crate) supplemental_max_variants: usize,
    pub(crate) supplemental_source_pregate_min_delta: i16,
    pub(crate) supplemental_source_pregate_min_range: i16,
    pub(crate) supplemental_variant_pregate_min_total: i16,
    pub(crate) supplemental_variant_pregate_min_border: i16,
    pub(crate) roi_frontend_config: RoiFrontendConfig,
    pub(crate) trace_roi_min_area: usize,
    pub(crate) trace_roi_max_area: usize,
    pub(crate) trace_roi_split_size: usize,
    pub(crate) trace_roi_split_pad: usize,
    pub(crate) trace_roi_min_mask_pixels: usize,
    pub(crate) selective_compact_trace: bool,
    pub(crate) append_hull_from_current: bool,
    pub(crate) append_current_boundary_extrema: bool,
    pub(crate) selective_trace_skip_cover_x100: usize,
    pub(crate) selective_trace_large_roi_area: usize,
    pub(crate) selective_trace_large_roi_skip_cover_x100: usize,
    pub(crate) disable_compact_trace: bool,
    pub(crate) trace_crop_foreground: bool,
    pub(crate) trace_lpt_foreground_weight: bool,
    pub(crate) trace_lpt_run_weight: bool,
    pub(crate) parallel_roi_trace: bool,
    pub(crate) parallel_trace_min_area_x1000: usize,
    pub(crate) parallel_trace_task_count: usize,
    pub(crate) trace_compact_i16: bool,
    pub(crate) boundary_extrema_max_hull_quads: usize,
    pub(crate) quad_mode: QuadMode,
    pub(crate) parallel_quad_sources: bool,
    pub(crate) dedup_quads_before_variants: bool,
    pub(crate) candidate_max_aspect_x100: usize,
    pub(crate) candidate_min_fill_x1000: usize,
    pub(crate) candidate_max_side_ratio_x100: usize,
    pub(crate) candidate_source_shape_filter: bool,
    pub(crate) candidate_hull_max_aspect_x100: usize,
    pub(crate) candidate_hull_min_fill_x1000: usize,
    pub(crate) candidate_hull_max_side_ratio_x100: usize,
    pub(crate) candidate_boundary_max_aspect_x100: usize,
    pub(crate) candidate_boundary_min_fill_x1000: usize,
    pub(crate) candidate_boundary_max_side_ratio_x100: usize,
    pub(crate) prepare_variant_source_stats: bool,
    pub(crate) lattice_rescue: bool,
    pub(crate) lattice_rescue_min_step_px: f32,
    pub(crate) lattice_rescue_max_step_px: f32,
    pub(crate) lattice_rescue_min_area_ratio: f32,
    pub(crate) lattice_rescue_skip_center_px: f32,
    pub(crate) lattice_rescue_max_quads: usize,
    pub(crate) lattice_rescue_extra_decoder: bool,
    pub(crate) lattice_rescue_grid_total: usize,
    pub(crate) lattice_rescue_grid_border: usize,
    pub(crate) lattice_rescue_outer_delta: i16,
    pub(crate) supplemental_filter_source_near_detections: bool,
    pub(crate) supplemental_skip_center_px: f32,
    pub(crate) supplemental_max_output_per_source: usize,
    pub(crate) supplemental_max_attempts_per_source: usize,
    pub(crate) skip_quad_dedup: bool,
    pub(crate) skip_outer_border_gate: bool,
    pub(crate) skip_fast_fp_gate: bool,
    pub(crate) skip_detection_dedup: bool,
    pub(crate) fast_detection_dedup: bool,
    pub(crate) skip_corner_postprocess: bool,
    pub(crate) skip_final_geom_cleanup: bool,
    pub(crate) cache_decode_post_env: bool,
    pub(crate) corner_postprocess: LiveCornerPostprocessConfig,
    pub(crate) base_extra_pregate: LiveBaseExtraPregateConfig,
    pub(crate) final_geom_cleanup: FinalGeometryCleanupConfig,
    pub(crate) outer_border_gate_interior_margin: i32,
    pub(crate) fast_fp_gate: FastFalsePositiveGateRuntimeConfig,
    pub(crate) same_id_geom_alt: SameIdGeometryAlternateConfig,
    pub(crate) same_id_evidence_alt: SameIdEvidenceAlternateConfig,
}

pub struct LiveFastedgeDetector {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) dictionary_kind: crate::ArucoDictionaryKind,
    /// Acceptance guards for the 36h11 path; `None` for other dictionaries.
    pub(crate) decode_guards: Option<crate::fastedge_decode_guards::FastedgeDecodeGate>,
    pub(crate) live_config: LiveFastedgeRuntimeConfig,
    pub(crate) force_current_boundary_quads: bool,
    pub(crate) force_trace_component_roi_min_pixels: usize,
    pub(crate) force_primary_variants_min_cc_labels: usize,
    pub(crate) force_primary_variants_max_mask_pixels: usize,
    pub(crate) frame: Frame,
    pub(crate) source_frame: Option<FrameLease>,
    pub(crate) mask_frame: MaskFrame,
    pub(crate) scratch: Scratch,
    #[cfg(feature = "rayon")]
    pub(crate) packed_prewake_gate: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub(crate) compact_runs: CompactRunImage,
    pub(crate) binary_runs: Vec<BinaryRun>,
    pub(crate) component_finder: ConnectedComponents,
    pub(crate) quad_finder: CandidateQuadFinder,
    pub(crate) parallel_roi_trace_workers: Vec<ParallelRoiTraceWorker>,
    pub(crate) trace_rois: Vec<RoiBox>,
    pub(crate) emit_rois: Vec<RoiBox>,
    pub(crate) parallel_trace_rois: Vec<RoiBox>,
    pub(crate) selective_trace_rois: Vec<RoiBox>,
    pub(crate) selective_trace_skip_rois: Vec<u8>,
    pub(crate) output_rois: Vec<FrameRoi>,
    pub(crate) decoder: QuadDetectionDecoder,
    pub(crate) extra_decoder: QuadDetectionDecoder,
    pub(crate) dictionary_lookup: DictionaryLookupTable,
    pub(crate) dictionary_key_bits16: [u64; 1024],
    pub(crate) dictionary_min_hamming16: Box<[u8; 65536]>,
    pub(crate) roi_quads: ArucoQuads,
    pub(crate) roi_quad_sources: Vec<u8>,
    pub(crate) selective_trace_quads: ArucoQuads,
    pub(crate) variant_source_quads: ArucoQuads,
    pub(crate) variant_quads: ArucoQuads,
    pub(crate) filtered_variant_quads: ArucoQuads,
    pub(crate) pregated_variant_quads: ArucoQuads,
    pub(crate) supplemental_variant_source_quads: ArucoQuads,
    pub(crate) supplemental_variant_quads: ArucoQuads,
    pub(crate) pregated_supplemental_source_quads: ArucoQuads,
    pub(crate) pregated_supplemental_variant_quads: ArucoQuads,
    pub(crate) detections: ArucoDetections,
    pub(crate) extra_detections: ArucoDetections,
    pub(crate) selective_decode_detections: ArucoDetections,
    pub(crate) base_extra_decode_quads: ArucoQuads,
    pub(crate) debug_base_decode_quads: ArucoQuads,
    pub(crate) debug_base_extra_decode_quads: ArucoQuads,
    pub(crate) debug_lattice_rescue_decode_quads: ArucoQuads,
    pub(crate) debug_primary_core_decode_quads: ArucoQuads,
    pub(crate) debug_failed_local_decode_quads: ArucoQuads,
    pub(crate) debug_failed_extra_perspective_decode_quads: ArucoQuads,
    pub(crate) debug_failed_fine_decode_quads: ArucoQuads,
    pub(crate) debug_supplemental_decode_quads: ArucoQuads,
    pub(crate) debug_pre_final_detections: ArucoDetections,
    pub(crate) base_primary_decode_keys: Vec<u128>,
    pub(crate) detection_dedup_metas: Vec<DetectionDedupMeta>,
    pub(crate) same_id_evidence_kept_detections: Vec<ArucoDetection2d>,
    pub(crate) same_id_evidence_kept_scores: Vec<DetectionGridEvidenceScore>,
    pub(crate) cross_id_evidence_scores: Vec<DetectionGridEvidenceScore>,
    pub(crate) cross_id_kept_scores: Vec<DetectionGridEvidenceScore>,
    pub(crate) final_cleanup_drop: Vec<bool>,
    pub(crate) final_cleanup_metadata: Vec<FinalGeometryCleanupMeta>,
    pub(crate) variant_skip_centers: Vec<(i32, i32)>,
    pub(crate) variant_seen_keys: std::collections::HashSet<u128>,
}

pub struct LiveFastedgeExternalCcRuns {
    pub runs: Vec<ComponentRunRecord>,
    pub row_offsets: Vec<usize>,
    pub parent: Vec<usize>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
    pub mask_pixels: usize,
}
