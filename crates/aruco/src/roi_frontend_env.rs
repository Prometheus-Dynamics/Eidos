use crate::PointI;
use crate::runtime_env::{RoiFrontendConfig, RoiFrontendMode, fastedge_cell_roi_config};
use eidos_contour::HullRowSpanRecord;
use eidos_mask::{
    BinaryTraceRun, ComponentRowRunRecord, ComponentRunRecord, PackedComponentRun,
    ThresholdActiveCell, ThresholdActiveCellBandRunEmitProfile,
};
use std::{sync::Arc, time::Instant};

use crate::runtime_env::elapsed_us;

pub(crate) const MASK_TILE: usize = 32;
pub(crate) const TREE_TILE: usize = 8;

pub(crate) fn direct_full_word_fused_min_area_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        direct_full_word_fused_min_area_value_enabled(
            std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_FUSED_MIN_AREA").as_deref(),
        )
    })
}

pub(crate) fn direct_full_word_fused_survivor_geometry_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        direct_full_word_fused_survivor_geometry_value_enabled(
            std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_FUSED_SURVIVOR_GEOMETRY").as_deref(),
        )
    })
}

pub(crate) fn direct_full_word_union_aware_area_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_UNION_AWARE_AREA")
            .is_some_and(|value| value == "1")
    })
}

pub(crate) fn direct_ccl_birth_area_slots_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_CCL_BIRTH_AREA_SLOTS").is_some_and(|value| value == "1")
    })
}

pub(crate) fn direct_early_ccl_retire_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        direct_early_ccl_retire_value_enabled(
            std::env::var_os("FASTEDGE_DIRECT_EARLY_CCL_RETIRE").as_deref(),
        )
    })
}

pub(crate) fn direct_full_word_band_local_prep_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        cfg!(feature = "rayon")
            && std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_FRONTEND")
                .is_some_and(|value| value != "0")
            && std::env::var_os("FASTEDGE_DIRECT_FULL_WORD_BAND_LOCAL_PREP")
                .is_none_or(|value| value != "0")
    })
}

fn direct_full_word_fused_min_area_value_enabled(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| value == "1")
}

fn direct_full_word_fused_survivor_geometry_value_enabled(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| value == "1")
}

fn direct_early_ccl_retire_value_enabled(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| value == "1")
}

#[cfg(test)]
mod fused_min_area_tests {
    use super::{
        direct_early_ccl_retire_value_enabled, direct_full_word_fused_min_area_value_enabled,
        direct_full_word_fused_survivor_geometry_value_enabled,
    };

    #[test]
    fn early_ccl_retire_is_default_off_and_requires_one() {
        assert!(!direct_early_ccl_retire_value_enabled(None));
        assert!(!direct_early_ccl_retire_value_enabled(Some("0".as_ref())));
        assert!(direct_early_ccl_retire_value_enabled(Some("1".as_ref())));
    }

    #[test]
    fn fused_min_area_is_default_off_and_requires_one() {
        assert!(!direct_full_word_fused_min_area_value_enabled(None));
        assert!(!direct_full_word_fused_min_area_value_enabled(Some(
            "0".as_ref()
        )));
        assert!(direct_full_word_fused_min_area_value_enabled(Some(
            "1".as_ref()
        )));
    }

    #[test]
    fn fused_survivor_geometry_is_default_off_and_requires_one() {
        assert!(!direct_full_word_fused_survivor_geometry_value_enabled(
            None
        ));
        assert!(!direct_full_word_fused_survivor_geometry_value_enabled(
            Some("0".as_ref())
        ));
        assert!(direct_full_word_fused_survivor_geometry_value_enabled(
            Some("1".as_ref())
        ));
    }
}

#[derive(Clone)]
pub(crate) struct Frame {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) gray: Arc<[u8]>,
}

#[cfg(feature = "rayon")]
#[repr(align(64))]
#[derive(Default)]
pub(crate) struct IsolatedPackedBottomWorkspace {
    pub(crate) mask: eidos_mask::BitMaskImage,
    pub(crate) build: eidos_mask::ThresholdActiveCellPackedWordMaskScratch,
    pub(crate) ccl: eidos_mask::ConnectedComponents,
    pub(crate) runs: Vec<ComponentRunRecord>,
    pub(crate) row_offsets: Vec<usize>,
    pub(crate) parent: Vec<usize>,
    pub(crate) root_areas: Vec<usize>,
    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) grids: BandLocalGridWorkspace,
    #[cfg(feature = "threshold-substage-timing")]
    pub(crate) profile_frontend_us: f64,
    #[cfg(feature = "threshold-substage-timing")]
    pub(crate) profile_prepare_us: f64,
    #[cfg(feature = "threshold-substage-timing")]
    pub(crate) profile_build_us: f64,
    #[cfg(feature = "threshold-substage-timing")]
    pub(crate) profile_ccl_us: f64,
}

#[cfg(feature = "rayon")]
#[cfg(test)]
#[derive(Default)]
pub(crate) struct BandLocalGridWorkspace {
    pub(crate) cell_sums: Vec<u32>,
    pub(crate) cell_mins: Vec<u8>,
    pub(crate) cell_maxs: Vec<u8>,
    pub(crate) regular_means: Vec<u32>,
    pub(crate) regular_backgrounds: Vec<u32>,
    pub(crate) regular_ranges: Vec<u8>,
    pub(crate) regular_mins: Vec<u8>,
    pub(crate) shifted_means: Vec<u32>,
    pub(crate) shifted_backgrounds: Vec<u32>,
    pub(crate) shifted_ranges: Vec<u8>,
    pub(crate) shifted_mins: Vec<u8>,
    pub(crate) cell_stats: eidos_mask::ImageCellGridStatsBuildScratch,
    pub(crate) regular_grid: eidos_mask::CellStatsTileGridBuildScratch,
    pub(crate) shifted_grid: eidos_mask::CellStatsTileGridBuildScratch,
}

#[derive(Default)]
pub(crate) struct Scratch {
    #[cfg(feature = "rayon")]
    pub(crate) isolated_packed_bottom_workspace: Option<Box<IsolatedPackedBottomWorkspace>>,
    pub(crate) packed_word_probe_mask: eidos_mask::BitMaskImage,
    #[cfg(not(feature = "rayon"))]
    pub(crate) packed_word_probe_mask_b: eidos_mask::BitMaskImage,
    pub(crate) packed_word_probe_build: eidos_mask::ThresholdActiveCellPackedWordMaskScratch,
    #[cfg(not(feature = "rayon"))]
    pub(crate) packed_word_probe_build_b: eidos_mask::ThresholdActiveCellPackedWordMaskScratch,
    pub(crate) packed_word_probe_ccl: eidos_mask::ConnectedComponents,
    #[cfg(not(feature = "rayon"))]
    pub(crate) packed_word_probe_ccl_b: eidos_mask::ConnectedComponents,
    #[cfg(feature = "threshold-substage-timing")]
    pub(crate) packed_word_probe_components: Vec<eidos_mask::Component>,
    #[cfg(any(not(feature = "rayon"), feature = "threshold-substage-timing"))]
    pub(crate) packed_word_probe_runs: Vec<ComponentRunRecord>,
    #[cfg(any(not(feature = "rayon"), feature = "threshold-substage-timing"))]
    pub(crate) packed_word_probe_row_offsets: Vec<usize>,
    #[cfg(any(not(feature = "rayon"), feature = "threshold-substage-timing"))]
    pub(crate) packed_word_probe_parent: Vec<usize>,
    pub(crate) packed_word_root_areas: Vec<usize>,
    pub(crate) packed_word_survivor_roots: Vec<u16>,
    #[cfg(feature = "rayon")]
    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) packed_word_top_grids: BandLocalGridWorkspace,
    #[cfg(not(feature = "rayon"))]
    pub(crate) packed_word_root_areas_b: Vec<usize>,
    pub(crate) trace_initial_mask_counts_plan: eidos_mask::TraceInitialMaskCountsPlanCleanScratch,
    pub(crate) trace_fast_cell_grid_mask_build_publish_cleanup:
        eidos_mask::TraceFastCellGridMaskBuildPublishCleanScratch,
    pub(crate) trace_fast_cell_grid_prepare_count_emit:
        eidos_mask::TraceFastCellGridPrepareCountEmitCleanScratch,
    pub(crate) trace_byte_mask_frame_copy: eidos_mask::TraceByteMaskFrameCopyCleanScratch,
    pub(crate) count_grid_hybrid_roi: eidos_mask::CountGridHybridRoiCleanScratch,
    pub(crate) byte_mask_count_grid: eidos_mask::ByteMaskCountGridCleanScratch,
    pub(crate) trace_dual_grid_image_count_mask:
        eidos_mask::TraceDualGridImageCountMaskCleanScratch,
    pub(crate) trace_cached_grid_mask_count_run_emit:
        eidos_mask::TraceCachedGridMaskCountRunEmitCleanScratch<ComponentRunRecord>,
    pub(crate) dual_grid_tile_stats: eidos_mask::DualGridTileStatsBuildCleanScratch,
    pub(crate) trace_cached_grid_rowrun_emit:
        eidos_mask::TraceCachedGridRowrunEmitCleanScratch<ComponentRunRecord>,
    pub(crate) trace_dual_grid_cached_roi_rowrun_label:
        eidos_mask::TraceDualGridCachedRoiRowrunLabelCleanScratch<ComponentRunRecord>,
    pub(crate) trace_cached_rowrun_ready_state: eidos_mask::TraceCachedRowrunReadyStateCleanScratch,
    pub(crate) trace_cached_rowrun_empty_frame_reset:
        eidos_mask::TraceCachedRowrunEmptyFrameResetCleanScratch,
    pub(crate) trace_dual_grid_threshold_full_label_cleanup:
        eidos_mask::TraceDualGridThresholdFullLabelCleanScratch<ComponentRunRecord>,
    pub(crate) trace_full_label_root_relabel:
        eidos_mask::TraceFullLabelRootRelabelCleanScratch<ComponentRunRecord>,
    pub(crate) trace_labeled_rowrun_four_band_publish:
        eidos_mask::TraceLabeledRowrunFourBandPublishCleanScratch,
    pub(crate) trace_labeled_rowrun_eight_band_publish:
        eidos_mask::TraceLabeledRowrunEightBandPublishCleanScratch,
    pub(crate) trace_labeled_rowrun_two_range_publish:
        eidos_mask::TraceLabeledRowrunTwoRangePublishCleanScratch,
    pub(crate) trace_labeled_rowrun_two_range_join:
        eidos_mask::TraceLabeledRowrunTwoRangeJoinCleanScratch,
    pub(crate) trace_labeled_rowrun_side_workspace_drain:
        eidos_mask::TraceLabeledRowrunSideWorkspaceDrainCleanScratch,
    pub(crate) trace_labeled_rowrun_side_pair_workspace_drain:
        eidos_mask::TraceLabeledRowrunSidePairWorkspaceDrainCleanScratch,
    pub(crate) trace_labeled_rowrun_band_set_drain:
        eidos_mask::TraceLabeledRowrunBandSetDrainCleanScratch,
    pub(crate) trace_labeled_rowrun_band_restore:
        eidos_mask::TraceLabeledRowrunBandRestoreCleanScratch,
    pub(crate) trace_two_range_fast_bounds_relabel_bottom_drain:
        eidos_mask::TraceTwoRangeFastBoundsRelabelBottomDrainCleanScratch,
    pub(crate) trace_cached_grid_run_publish:
        eidos_mask::TraceCachedGridRunPublishCleanScratch<ComponentRunRecord>,
    pub(crate) trace_fast_cell_grid_active_cell_run:
        eidos_mask::TraceFastCellGridActiveCellRunCleanScratch,
    pub(crate) trace_fast_cell_grid_selected_cell_exact_run:
        eidos_mask::TraceFastCellGridSelectedCellExactRunCleanScratch,
    pub(crate) trace_sparse_rowspan_cell_runs: Vec<eidos_mask::BinaryRun>,
    pub(crate) trace_sparse_rowspan_component_runs: Vec<ComponentRunRecord>,
    pub(crate) trace_sparse_rowspan_component_parent: Vec<usize>,
    pub(crate) trace_sparse_rowspan_component_prev_runs: Vec<ComponentRowRunRecord>,
    pub(crate) trace_sparse_rowspan_component_curr_runs: Vec<ComponentRowRunRecord>,
    pub(crate) trace_sparse_rowspan_component_x0: Vec<usize>,
    pub(crate) trace_sparse_rowspan_component_y0: Vec<usize>,
    pub(crate) trace_sparse_rowspan_component_x1: Vec<usize>,
    pub(crate) trace_sparse_rowspan_component_y1: Vec<usize>,
    pub(crate) trace_sparse_rowspan_component_pixels: Vec<usize>,
    pub(crate) trace_sparse_rowspan_component_touched_roots: Vec<usize>,
    pub(crate) trace_fast_cell_grid_active_cell_component:
        eidos_mask::FastCellGridActiveCellComponentCleanScratch,
    pub(crate) trace_sparse_active_cells: Vec<u8>,
    pub(crate) trace_sparse_rowspan_exact_runs: Vec<eidos_mask::BinaryRun>,
    pub(crate) trace_current_component_run_full_label:
        eidos_mask::TraceCurrentComponentRunFullLabelCleanScratch<ComponentRunRecord>,
    pub(crate) trace_current_component_run_in_place_row_label:
        eidos_mask::ComponentRunEntryInPlaceRowLabelScratch,
    pub(crate) trace_geom_only_row_emit: eidos_mask::ThresholdActiveCellRowRunEmitScratch,
    pub(crate) trace_geom_only_row_runs: Vec<eidos_mask::ComponentRunSpan>,
    pub(crate) trace_geom_only_prev_row_runs: Vec<eidos_mask::ComponentRunSpan>,
    pub(crate) trace_geom_only_online_label: eidos_mask::ComponentRunOnlineLabelScratch,
    pub(crate) trace_geom_only_bottom_row_emit: eidos_mask::ThresholdActiveCellRowRunEmitScratch,
    pub(crate) trace_geom_only_bottom_row_runs: Vec<eidos_mask::ComponentRunSpan>,
    pub(crate) trace_geom_only_bottom_prev_row_runs: Vec<eidos_mask::ComponentRunSpan>,
    pub(crate) trace_geom_only_bottom_online_label: eidos_mask::ComponentRunOnlineLabelScratch,
    pub(crate) trace_component_run_relabel_bounds_span_collect:
        eidos_mask::TraceComponentRunRelabelBoundsSpanCleanScratch,
    pub(crate) trace_candidate_geom_top_root_runs: Vec<eidos_mask::ComponentRootRunSpan>,
    pub(crate) trace_candidate_geom_bottom_root_runs: Vec<eidos_mask::ComponentRootRunSpan>,
    pub(crate) trace_component_run_post_compact_maybe:
        eidos_mask::TraceComponentRunPostCompactMaybeCleanScratch,
    pub(crate) trace_component_run_root_relabel:
        eidos_mask::TraceComponentRunRootRelabelCleanScratch,
    pub(crate) trace_component_run_packed_workspace_prepare:
        eidos_mask::TraceComponentRunPackedWorkspacePrepareCleanScratch,
    pub(crate) trace_full_label_fallback_workspace_prepare:
        eidos_mask::TraceFullLabelFallbackWorkspacePrepareCleanScratch,
    pub(crate) component_run_root_chain_build:
        eidos_mask::TraceComponentRunRootChainBuildCleanScratch,
    pub(crate) component_run_root_chain_build_maybe:
        eidos_mask::TraceComponentRunRootChainBuildMaybeScratch,
    pub(crate) trace_component_run_root_scan: eidos_mask::TraceComponentRunRootScanCleanScratch,
    pub(crate) trace_component_run_root_scan_spans: Vec<eidos_mask::TraceComponentRunRootScanSpan>,
    pub(crate) trace_component_run_root_bounds_scan:
        eidos_mask::TraceComponentRunRootBoundsScanCleanScratch,
    pub(crate) trace_component_run_root_bounds_scan_new_roots: Vec<usize>,
    pub(crate) trace_component_run_root_bounds_scan_spans:
        Vec<eidos_mask::TraceComponentRunRootScanSpan>,
    pub(crate) component_run_ready_state_finalize:
        eidos_mask::TraceComponentRunReadyStateFinalizeCleanScratch,
    pub(crate) component_bounds_ensure: eidos_mask::ComponentBoundsEnsureCleanScratch,
    pub(crate) component_touched_root_list_build:
        eidos_mask::ComponentTouchedRootListBuildCleanScratch,
    pub(crate) component_run_relabel_workspace_prepare:
        eidos_contour::ComponentRunRelabelWorkspacePrepareCleanScratch,
    pub(crate) component_run_prebuild_empty_workspace_clear:
        eidos_contour::ComponentRunPrebuildEmptyWorkspaceClearCleanScratch,
    pub(crate) component_boundary_trace_workspace_prepare:
        eidos_contour::ComponentBoundaryTraceWorkspacePrepareCleanScratch,
    pub(crate) trace_dual_grid_direct_cell_gate_cleanup:
        eidos_mask::TraceDualGridDirectCellGateCleanScratch,
    pub(crate) component_run_entry_byte_mask_materialize_cleanup:
        eidos_mask::TraceComponentRunEntryByteMaskMaterializeCleanScratch,
    pub(crate) trace_component_run_compact_materialize:
        eidos_mask::TraceComponentRunCompactMaterializeCleanScratch,
    pub(crate) component_trace_roi_prepare: eidos_contour::ComponentTraceRoiPrepareCleanScratch,
    pub(crate) hull_row_span_chain_append_many:
        eidos_contour::HullRowSpanChainAppendManyCleanScratch,
    pub(crate) two_range_relabel_bounds_hull_chain_bottom_drain:
        eidos_contour::TwoRangeRelabelBoundsHullChainBottomDrainCleanScratch,
    pub(crate) two_range_component_run_root_relabel_contour:
        eidos_contour::TwoRangeComponentRunRootRelabelContourCleanScratch,
    pub(crate) component_boundary_active_root_select:
        eidos_contour::ComponentBoundaryActiveRootSelectCleanScratch,
    pub(crate) component_boundary_roots: Vec<eidos_contour::ComponentBoundaryRoot>,
    pub(crate) component_boundary_active_roots: Vec<usize>,
    pub(crate) component_boundary_candidate_root_list:
        eidos_contour::ComponentBoundaryCandidateRootListCleanScratch,
    pub(crate) component_boundary_candidate_root_retain:
        eidos_contour::ComponentBoundaryCandidateRootRetainCleanScratch,
    pub(crate) component_boundary_prepared_candidate_root_flags:
        eidos_contour::ComponentBoundaryPreparedCandidateRootFlagsCleanScratch,
    pub(crate) component_boundary_hull_span_roi_extrema_batch_append:
        eidos_contour::ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanScratch,
    pub(crate) component_boundary_hull_chain_buffer_reserve:
        eidos_contour::ComponentBoundaryHullChainBufferReserveCleanScratch,
    pub(crate) component_boundary_run_entry_roi_extrema_batch_append:
        eidos_contour::ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanScratch,
    pub(crate) component_boundary_run_entry_bbox_extrema_batch_append:
        eidos_contour::ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanScratch,
    pub(crate) component_boundary_bbox_supplement_append_items:
        eidos_contour::ComponentBoundaryBboxSupplementAppendItemsCleanScratch,
    pub(crate) component_boundary_contour_quads: Vec<eidos_contour::ContourExtremaQuad>,
    pub(crate) component_boundary_root_role_classify:
        eidos_contour::ComponentBoundaryRootRoleClassifyCleanScratch,
    pub(crate) component_boundary_root_trace_flags:
        eidos_contour::ComponentBoundaryRootTraceFlagsCleanScratch,
    pub(crate) component_boundary_bbox_active_extrema_gate:
        eidos_contour::ComponentBoundaryBboxActiveExtremaGateCleanScratch,
    pub(crate) component_boundary_root_workspace_reset:
        eidos_contour::ComponentBoundaryRootWorkspaceResetCleanScratch,
    pub(crate) component_boundary_root_workspace_reset_maybe:
        eidos_contour::ComponentBoundaryRootWorkspaceResetMaybeCleanScratch,
    pub(crate) component_boundary_hybrid_subcomponent_partition:
        eidos_contour::ComponentBoundaryHybridSubcomponentPartitionCleanScratch,
    pub(crate) component_boundary_extrema_root_filter:
        eidos_contour::ComponentBoundaryExtremaRootFilterCleanScratch,
    pub(crate) component_boundary_extrema_rebuild_maybe:
        eidos_contour::ComponentBoundaryExtremaRebuildMaybeCleanScratch,
    pub(crate) component_boundary_extrema_workspace_prepare:
        eidos_contour::ComponentBoundaryExtremaWorkspacePrepareCleanScratch,
    pub(crate) component_boundary_extrema_ready_reset:
        eidos_contour::ComponentBoundaryExtremaReadyResetCleanScratch,
    pub(crate) component_run_subcomponent_boundary_extrema_build:
        eidos_contour::ComponentRunSubcomponentBoundaryExtremaBuildCleanScratch,
    pub(crate) boundary_extrema_hull_row_span_run_append:
        eidos_contour::BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    pub(crate) hull_row_span_chain_boundary_extrema_rebuild:
        eidos_contour::HullRowSpanChainBoundaryExtremaRebuildCleanScratch,
    pub(crate) active_hull_run_boundary_extrema_process_select:
        eidos_contour::ActiveHullRunBoundaryExtremaProcessSelectCleanScratch,
    pub(crate) active_hull_rooted_run_span_boundary_extrema:
        eidos_contour::ActiveHullRootedRunSpanBoundaryExtremaCleanScratch,
    pub(crate) component_boundary_active_extrema_quad_emit:
        eidos_contour::ComponentBoundaryActiveExtremaQuadEmitCleanScratch,
    pub(crate) component_boundary_active_extrema_quad_candidates:
        Vec<eidos_contour::ComponentBoundaryActiveExtremaQuadCandidate>,
    pub(crate) half_open_box_prepare: eidos_geometry::HalfOpenBoxPrepareCleanScratch,
    pub(crate) half_open_box_coverage_gate: eidos_geometry::HalfOpenBoxCoverageGateCleanScratch,
    pub(crate) half_open_box_contained_prune: eidos_geometry::HalfOpenBoxContainedChildPruneScratch,
    pub(crate) trace_dual_grid_direct_cell_split_plan_1:
        eidos_mask::TraceDualGridDirectCellBandSplitPlanScratch<1>,
    pub(crate) trace_dual_grid_direct_cell_split_plan_3:
        eidos_mask::TraceDualGridDirectCellBandSplitPlanScratch<3>,
    pub(crate) trace_dual_grid_direct_cell_equal_split_3:
        eidos_mask::TraceDualGridDirectCellEqualBandSplitScratch,
    pub(crate) trace_dual_grid_direct_cell_equal_split_7:
        eidos_mask::TraceDualGridDirectCellEqualBandSplitScratch,
    pub(crate) count_grid_projection_roi_split: eidos_mask::CountGridProjectionRoiSplitCleanScratch,
    pub(crate) count_grid_roi_post_filter: eidos_mask::CountGridRoiPostFilterCleanScratch,
    pub(crate) fast_cell_grid_roi: eidos_mask::FastCellGridRoiCleanScratch,
    pub(crate) trace_fast_cell_grid_component_roi:
        eidos_mask::TraceFastCellGridComponentRoiCleanScratch,
    pub(crate) fast_cell_roi_merge: eidos_geometry::HalfOpenBoxMergeScratch,
    pub(crate) boundary_extrema_slot_quad_batch:
        eidos_contour::BoundaryExtremaSlotQuadBatchCleanScratch,
    pub(crate) boundary_extrema_slot_quad_batch_append:
        eidos_contour::BoundaryExtremaSlotQuadBatchAppendCleanScratch,
    pub(crate) boundary_extrema_slot_roots: Vec<usize>,
    pub(crate) boundary_extrema_slot_quads: Vec<eidos_contour::ComponentBoundaryExtremaQuad>,
    pub(crate) tile_means: Vec<u32>,
    pub(crate) tile_backgrounds: Vec<u32>,
    pub(crate) tile_ranges: Vec<u8>,
    pub(crate) tile_mins: Vec<u8>,
    pub(crate) shifted_means: Vec<u32>,
    pub(crate) shifted_backgrounds: Vec<u32>,
    pub(crate) shifted_ranges: Vec<u8>,
    pub(crate) shifted_mins: Vec<u8>,
    pub(crate) cell_sums: Vec<u32>,
    pub(crate) cell_mins: Vec<u8>,
    pub(crate) cell_maxs: Vec<u8>,
    pub(crate) mask: Vec<u8>,
    pub(crate) mask_ready: bool,
    pub(crate) mask_cc_runs_ready: bool,
    pub(crate) mask_cc_labels_ready: bool,
    pub(crate) mask_cc_run_labels_rooted: bool,
    pub(crate) mask_cc_bounds_ready: bool,
    pub(crate) trace_current_geom_ready: bool,
    pub(crate) trace_current_chains_ready: bool,
    pub(crate) trace_current_extrema_ready: bool,
    pub(crate) mask_pixels_cached: usize,
    pub(crate) mask_profile_cell_us: f64,
    pub(crate) mask_profile_grid_us: f64,
    pub(crate) mask_profile_regular_grid_us: f64,
    pub(crate) mask_profile_shifted_grid_us: f64,
    pub(crate) mask_profile_emit_us: f64,
    pub(crate) trace_profile_publish_us: f64,
    pub(crate) trace_profile_publish_select_us: f64,
    pub(crate) trace_profile_publish_row_emit_us: f64,
    pub(crate) trace_profile_publish_row_label_us: f64,
    pub(crate) trace_profile_publish_top_us: f64,
    pub(crate) trace_profile_publish_bottom_us: f64,
    pub(crate) trace_profile_publish_top_select_us: f64,
    pub(crate) trace_profile_publish_bottom_select_us: f64,
    pub(crate) trace_profile_publish_top_row_emit_us: f64,
    pub(crate) trace_profile_publish_bottom_row_emit_us: f64,
    pub(crate) trace_profile_publish_top_row_label_us: f64,
    pub(crate) trace_profile_publish_bottom_row_label_us: f64,
    pub(crate) trace_profile_slab_clear_us: f64,
    pub(crate) trace_profile_slab_cell_fill_us: f64,
    pub(crate) trace_profile_slab_bit_read_us: f64,
    pub(crate) trace_profile_slab_run_push_us: f64,
    pub(crate) trace_profile_slab_profile_us: f64,
    pub(crate) trace_profile_slab_cell_fill_unaccounted_us: f64,
    pub(crate) trace_profile_slab_scan_us: f64,
    pub(crate) trace_profile_top_slab_clear_us: f64,
    pub(crate) trace_profile_bottom_slab_clear_us: f64,
    pub(crate) trace_profile_top_slab_cell_fill_us: f64,
    pub(crate) trace_profile_bottom_slab_cell_fill_us: f64,
    pub(crate) trace_profile_top_slab_bit_read_us: f64,
    pub(crate) trace_profile_bottom_slab_bit_read_us: f64,
    pub(crate) trace_profile_top_slab_run_push_us: f64,
    pub(crate) trace_profile_bottom_slab_run_push_us: f64,
    pub(crate) trace_profile_top_slab_profile_us: f64,
    pub(crate) trace_profile_bottom_slab_profile_us: f64,
    pub(crate) trace_profile_top_slab_cell_fill_unaccounted_us: f64,
    pub(crate) trace_profile_bottom_slab_cell_fill_unaccounted_us: f64,
    pub(crate) trace_profile_top_slab_scan_us: f64,
    pub(crate) trace_profile_bottom_slab_scan_us: f64,
    pub(crate) trace_emit_profile: ThresholdActiveCellBandRunEmitProfile,
    pub(crate) trace_profile_join_us: f64,
    pub(crate) trace_profile_workspace_prepare_us: f64,
    pub(crate) trace_profile_relabel_us: f64,
    pub(crate) trace_profile_root_chain_us: f64,
    pub(crate) trace_profile_post_compact_us: f64,
    pub(crate) trace_profile_ready_finalize_us: f64,
    pub(crate) trace_profile_prebuild_us: f64,
    pub(crate) trace_pre_filter_run_count: usize,
    pub(crate) trace_post_filter_run_count: usize,
    pub(crate) trace_support_filter_dropped_runs: usize,
    pub(crate) trace_support_filter_dropped_pixels: usize,
    pub(crate) trace_same_candidate_rows: usize,
    pub(crate) trace_same_hit_rows: usize,
    pub(crate) trace_same_hit_runs: usize,
    pub(crate) trace_label_new_count: usize,
    pub(crate) trace_label_union_count: usize,
    pub(crate) trace_label_find_count: usize,
    pub(crate) trace_label_root_canonical_hit_count: usize,
    pub(crate) trace_label_root_full_walk_count: usize,
    pub(crate) trace_label_previous_scan_count: usize,
    pub(crate) trace_label_overlap_count: usize,
    pub(crate) trace_label_bound_update_count: usize,
    pub(crate) trace_empty_active_band_skip_count: usize,
    pub(crate) trace_empty_active_row_skip_count: usize,
    pub(crate) trace_label_event_run_count: usize,
    pub(crate) trace_label_event_union_count: usize,
    pub(crate) trace_roi_scope_requested: usize,
    pub(crate) trace_roi_scope_used: usize,
    pub(crate) trace_roi_scope_full_frame: usize,
    pub(crate) trace_roi_scope_selected_area_x1000: usize,
    pub(crate) trace_roi_scope_union_area_x1000: usize,
    pub(crate) trace_roi_scope_summed_area_x1000: usize,
    pub(crate) trace_candidate_geom_broad_runs_avoided: usize,
    pub(crate) trace_candidate_geom_bounds_runs_scanned: usize,
    pub(crate) trace_candidate_geom_touched_roots: usize,
    pub(crate) trace_candidate_geom_considered_roots: usize,
    pub(crate) trace_candidate_geom_candidate_roots: usize,
    pub(crate) trace_candidate_geom_input_root_runs: usize,
    pub(crate) trace_candidate_geom_reused_root_runs: usize,
    pub(crate) trace_candidate_geom_skipped_root_runs: usize,
    pub(crate) trace_candidate_geom_fallback_prebuild_skipped: usize,
    pub(crate) trace_candidate_geom_ready: usize,
    pub(crate) tree_count: Vec<u8>,
    pub(crate) tree_active: Vec<u8>,
    pub(crate) tree_seed: Vec<u8>,
    pub(crate) direct_active_indices: Vec<usize>,
    pub(crate) direct_active_indices_b: Vec<usize>,
    pub(crate) direct_active_cells: Vec<ThresholdActiveCell>,
    pub(crate) direct_active_cells_b: Vec<ThresholdActiveCell>,
    pub(crate) direct_active_cells_c: Vec<ThresholdActiveCell>,
    pub(crate) direct_active_cells_d: Vec<ThresholdActiveCell>,
    pub(crate) split_active: Vec<u8>,
    pub(crate) split_seen: Vec<u8>,
    pub(crate) cc_parent: Vec<usize>,
    pub(crate) cc_runs: Vec<ComponentRunRecord>,
    pub(crate) cc_prev_runs: Vec<ComponentRowRunRecord>,
    pub(crate) cc_curr_runs: Vec<ComponentRowRunRecord>,
    pub(crate) cc_row_offsets: Vec<usize>,
    pub(crate) trace_runs: Vec<ComponentRunRecord>,
    pub(crate) trace_support_prev_runs: Vec<ComponentRunRecord>,
    pub(crate) trace_support_curr_runs: Vec<ComponentRunRecord>,
    pub(crate) trace_support_next_runs: Vec<ComponentRunRecord>,
    pub(crate) trace_binary_runs: Vec<BinaryTraceRun>,
    pub(crate) trace_row_offsets: Vec<usize>,
    pub(crate) direct_band_c_runs: Vec<ComponentRunRecord>,
    pub(crate) direct_band_c_parent: Vec<usize>,
    pub(crate) direct_band_c_prev_runs: Vec<ComponentRowRunRecord>,
    pub(crate) direct_band_c_curr_runs: Vec<ComponentRowRunRecord>,
    pub(crate) direct_band_c_row_offsets: Vec<usize>,
    pub(crate) direct_band_d_runs: Vec<ComponentRunRecord>,
    pub(crate) direct_band_d_parent: Vec<usize>,
    pub(crate) direct_band_d_prev_runs: Vec<ComponentRowRunRecord>,
    pub(crate) direct_band_d_curr_runs: Vec<ComponentRowRunRecord>,
    pub(crate) direct_band_d_row_offsets: Vec<usize>,
    pub(crate) cc_fg_prev_runs: Vec<ComponentRowRunRecord>,
    pub(crate) cc_fg_curr_runs: Vec<ComponentRowRunRecord>,
    pub(crate) cc_x0: Vec<usize>,
    pub(crate) cc_y0: Vec<usize>,
    pub(crate) cc_x1: Vec<usize>,
    pub(crate) cc_y1: Vec<usize>,
    pub(crate) cc_pixels: Vec<usize>,
    pub(crate) trace_min_sum: Vec<i32>,
    pub(crate) trace_max_sum: Vec<i32>,
    pub(crate) trace_min_diff: Vec<i32>,
    pub(crate) trace_max_diff: Vec<i32>,
    pub(crate) trace_min_sum_point: Vec<PointI>,
    pub(crate) trace_max_sum_point: Vec<PointI>,
    pub(crate) trace_min_diff_point: Vec<PointI>,
    pub(crate) trace_max_diff_point: Vec<PointI>,
    pub(crate) trace_points_seen: Vec<usize>,
    pub(crate) trace_touched_roots: Vec<usize>,
    pub(crate) trace_candidate_roots: Vec<usize>,
    pub(crate) trace_root_run_heads: Vec<usize>,
    pub(crate) trace_root_run_tails: Vec<usize>,
    pub(crate) trace_root_run_next: Vec<usize>,
    pub(crate) trace_hull_run_heads: Vec<usize>,
    pub(crate) trace_hull_run_tails: Vec<usize>,
    pub(crate) trace_hull_run_next: Vec<usize>,
    pub(crate) trace_hull_span_counts: Vec<usize>,
    pub(crate) trace_support_bits: Vec<u8>,
    pub(crate) trace_active_extrema_bits: Vec<u8>,
    pub(crate) trace_hull_row_spans: Vec<HullRowSpanRecord>,
    pub(crate) trace_fused_runs: Vec<PackedComponentRun>,
    pub(crate) seed_parent: Vec<usize>,
    pub(crate) seed_x0: Vec<usize>,
    pub(crate) seed_y0: Vec<usize>,
    pub(crate) seed_x1: Vec<usize>,
    pub(crate) seed_y1: Vec<usize>,
    pub(crate) seed_pixels: Vec<usize>,
    pub(crate) roi_boxes: Vec<RoiBox>,
}

pub(crate) type RoiBox = eidos_geometry::HalfOpenBoxU;

#[derive(Clone, Copy, Debug)]
pub(crate) struct RawCcParts;

pub(crate) fn build_fastedge_grids_from_cell16(frame: &Frame, scratch: &mut Scratch) {
    build_fastedge_cell16_grids(frame, scratch, true);
}

pub(crate) fn build_fastedge_regular_grid_from_cell16(frame: &Frame, scratch: &mut Scratch) {
    build_fastedge_cell16_grids(frame, scratch, false);
}

fn build_fastedge_cell16_grids(frame: &Frame, scratch: &mut Scratch, build_shifted: bool) {
    let cell_start = Instant::now();
    let cell_report =
        eidos_mask::ImageCellGridStatsBuilder::new(eidos_mask::ImageCellGridStatsBuildConfig {
            cell_size: 16,
        })
        .build(
            eidos_mask::ImageCellGridStatsBuildArgs {
                src: &frame.gray,
                width: frame.width,
                height: frame.height,
                sums: &mut scratch.cell_sums,
                mins: &mut scratch.cell_mins,
                maxs: &mut scratch.cell_maxs,
            },
            &mut scratch.dual_grid_tile_stats.image_cells,
        )
        .expect("fastedge cell16 stats builder should accept frame dimensions");
    scratch.mask_profile_cell_us = elapsed_us(cell_start);

    let grid_start = Instant::now();
    let regular_grid_start = Instant::now();
    let cell_cols = cell_report.cols;
    eidos_mask::CellStatsTileGridBuilder::new(eidos_mask::CellStatsTileGridBuildConfig {
        tile_size: MASK_TILE,
        cell_size: 16,
        x_shift: 0,
        y_shift: 0,
        smooth_radius: 1,
    })
    .build(
        eidos_mask::CellStatsTileGridBuildArgs {
            cell_sums: &scratch.cell_sums,
            cell_mins: &scratch.cell_mins,
            cell_maxs: &scratch.cell_maxs,
            cell_cols,
            width: frame.width,
            height: frame.height,
            means: &mut scratch.tile_means,
            backgrounds: &mut scratch.tile_backgrounds,
            ranges: &mut scratch.tile_ranges,
            mins: &mut scratch.tile_mins,
        },
        &mut scratch.dual_grid_tile_stats.cell_regular,
    )
    .expect("fastedge regular grid builder should accept frame dimensions");
    scratch.mask_profile_regular_grid_us = elapsed_us(regular_grid_start);
    scratch.mask_profile_shifted_grid_us = 0.0;
    if build_shifted {
        let shift = MASK_TILE / 2;
        let shifted_grid_start = Instant::now();
        eidos_mask::CellStatsTileGridBuilder::new(eidos_mask::CellStatsTileGridBuildConfig {
            tile_size: MASK_TILE,
            cell_size: 16,
            x_shift: shift,
            y_shift: shift,
            smooth_radius: 1,
        })
        .build(
            eidos_mask::CellStatsTileGridBuildArgs {
                cell_sums: &scratch.cell_sums,
                cell_mins: &scratch.cell_mins,
                cell_maxs: &scratch.cell_maxs,
                cell_cols,
                width: frame.width,
                height: frame.height,
                means: &mut scratch.shifted_means,
                backgrounds: &mut scratch.shifted_backgrounds,
                ranges: &mut scratch.shifted_ranges,
                mins: &mut scratch.shifted_mins,
            },
            &mut scratch.dual_grid_tile_stats.cell_shifted,
        )
        .expect("fastedge shifted grid builder should accept frame dimensions");
        scratch.mask_profile_shifted_grid_us = elapsed_us(shifted_grid_start);
    }
    scratch.mask_profile_grid_us = elapsed_us(grid_start);
}

pub(crate) fn countgrid_projection_boxes(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    projection_split_boxes(
        frame,
        scratch,
        eidos_mask::CountGridProjectionRoiSplitMode::CountGrid,
    )
}

pub(crate) fn countgrid_hyst_projection_boxes(frame: &Frame, scratch: &mut Scratch) -> Vec<RoiBox> {
    projection_split_boxes(
        frame,
        scratch,
        eidos_mask::CountGridProjectionRoiSplitMode::CountGridHysteresis,
    )
}

pub(crate) fn countgrid_hyst_noforce_projection_boxes(
    frame: &Frame,
    scratch: &mut Scratch,
) -> Vec<RoiBox> {
    projection_split_boxes(
        frame,
        scratch,
        eidos_mask::CountGridProjectionRoiSplitMode::CountGridHysteresisNoForce,
    )
}

pub(crate) fn projection_split_boxes(
    frame: &Frame,
    scratch: &mut Scratch,
    mode: eidos_mask::CountGridProjectionRoiSplitMode,
) -> Vec<RoiBox> {
    eidos_mask::CountGridProjectionRoiSplitCleaner::new(
        eidos_mask::CountGridProjectionRoiSplitCleanConfig { mode },
    )
    .split(
        eidos_mask::CountGridProjectionRoiSplitCleanArgs {
            counts: &scratch.tree_count,
            frame_width: frame.width,
            frame_height: frame.height,
            tile_size: TREE_TILE,
        },
        &mut scratch.count_grid_projection_roi_split,
    )
    .rois
}

pub(crate) fn post_filter_countgrid(
    boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) -> Vec<RoiBox> {
    apply_count_grid_roi_post_filter(
        boxes,
        width,
        height,
        None,
        None,
        eidos_mask::CountGridRoiPostFilterMode::CountGrid,
        &mut scratch.count_grid_roi_post_filter,
    )
}

pub(crate) fn post_filter_countgrid_hyst(
    boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
    scratch: &mut Scratch,
) -> Vec<RoiBox> {
    apply_count_grid_roi_post_filter(
        boxes,
        width,
        height,
        None,
        None,
        eidos_mask::CountGridRoiPostFilterMode::CountGridHysteresis,
        &mut scratch.count_grid_roi_post_filter,
    )
}

pub(crate) fn post_filter_countgrid_hyst_axis_d6(
    boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &mut Scratch,
) -> Vec<RoiBox> {
    apply_count_grid_roi_post_filter(
        boxes,
        frame.width,
        frame.height,
        Some(&scratch.tree_count),
        None,
        eidos_mask::CountGridRoiPostFilterMode::CountGridHysteresisAxisDensity6,
        &mut scratch.count_grid_roi_post_filter,
    )
}

pub(crate) fn post_filter_countgrid_hyst_support_sm(
    boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &mut Scratch,
) -> Vec<RoiBox> {
    apply_count_grid_roi_post_filter(
        boxes,
        frame.width,
        frame.height,
        Some(&scratch.tree_count),
        Some(&scratch.split_active),
        eidos_mask::CountGridRoiPostFilterMode::CountGridHysteresisSupportSmallUnion,
        &mut scratch.count_grid_roi_post_filter,
    )
}

pub(crate) fn post_filter_countgrid_hyst_support_sm_overlap(
    boxes: Vec<RoiBox>,
    frame: &Frame,
    scratch: &mut Scratch,
) -> Vec<RoiBox> {
    apply_count_grid_roi_post_filter(
        boxes,
        frame.width,
        frame.height,
        Some(&scratch.tree_count),
        Some(&scratch.split_active),
        eidos_mask::CountGridRoiPostFilterMode::CountGridHysteresisSupportSmallUnionOverlap,
        &mut scratch.count_grid_roi_post_filter,
    )
}

pub(crate) fn apply_count_grid_roi_post_filter(
    boxes: Vec<RoiBox>,
    width: usize,
    height: usize,
    counts: Option<&[u8]>,
    active: Option<&[u8]>,
    mode: eidos_mask::CountGridRoiPostFilterMode,
    scratch: &mut eidos_mask::CountGridRoiPostFilterCleanScratch,
) -> Vec<RoiBox> {
    eidos_mask::CountGridRoiPostFilterCleaner::new(eidos_mask::CountGridRoiPostFilterCleanConfig {
        mode,
    })
    .apply(
        eidos_mask::CountGridRoiPostFilterCleanArgs {
            rois: boxes,
            counts,
            active,
            frame_width: width,
            frame_height: height,
            tile_size: TREE_TILE,
        },
        scratch,
    )
    .expect("count-grid ROI post-filter should accept fastedge ROI boxes")
    .rois
}

pub(crate) fn run_roi_frontend_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
    config: RoiFrontendConfig,
) -> RawCcParts {
    if config.mode.needs_tree_count() && !tree_count_matches_frame(frame, scratch) {
        ensure_tree_count_from_mask(frame, scratch);
    }
    match config.mode {
        RoiFrontendMode::TileccSeedrun => {
            run_tilecc_hybrid_seedrun_config_from_counts(frame, scratch, config)
        }
        RoiFrontendMode::FullFrame => run_full_frame_frontend(frame, scratch),
        RoiFrontendMode::Countgrid => run_countgrid_frontend_from_counts(frame, scratch),
        RoiFrontendMode::CountgridHyst => run_countgrid_hyst_frontend_from_counts(frame, scratch),
        RoiFrontendMode::CountgridHystAxisD6 => {
            run_countgrid_hyst_axis_d6_frontend_from_counts(frame, scratch)
        }
        RoiFrontendMode::CountgridHystSupportSm => {
            run_countgrid_hyst_support_frontend_from_counts(frame, scratch, false, false)
        }
        RoiFrontendMode::CountgridHystNoforceSupportSm => {
            run_countgrid_hyst_support_frontend_from_counts(frame, scratch, true, false)
        }
        RoiFrontendMode::CountgridHystNoforceSupportSmOverlap => {
            run_countgrid_hyst_support_frontend_from_counts(frame, scratch, true, true)
        }
        RoiFrontendMode::FastedgeCell => {
            run_fastedge_cell_frontend_from_cached_grids(frame, scratch)
        }
        RoiFrontendMode::FastedgeCellComponent => {
            run_fastedge_cell_component_frontend_from_cached_grids(frame, scratch)
        }
    }
}

pub(crate) fn tree_count_matches_frame(frame: &Frame, scratch: &Scratch) -> bool {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    cols != 0 && rows != 0 && scratch.tree_count.len() == cols.saturating_mul(rows)
}

pub(crate) fn ensure_tree_count_from_mask(frame: &Frame, scratch: &mut Scratch) {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let len = cols.saturating_mul(rows);
    if len == 0 {
        return;
    }

    eidos_mask::ByteMaskCountGridCleaner::new(eidos_mask::ByteMaskCountGridCleanConfig {
        foreground_is_nonzero: true,
    })
    .apply(
        eidos_mask::ByteMaskCountGridCleanArgs {
            counts: &mut scratch.tree_count,
            mask: &scratch.mask,
            width: frame.width,
            height: frame.height,
            cell_size: TREE_TILE,
        },
        &mut scratch.byte_mask_count_grid,
    )
    .expect("byte-mask count grid builder should accept tree tile dimensions");
    debug_assert_eq!(scratch.tree_count.len(), len);
}

pub(crate) fn run_full_frame_frontend(frame: &Frame, scratch: &mut Scratch) -> RawCcParts {
    scratch.roi_boxes.clear();
    scratch.roi_boxes.push(RoiBox {
        x0: 0,
        y0: 0,
        x1: frame.width,
        y1: frame.height,
    });
    RawCcParts
}

pub(crate) fn run_countgrid_frontend_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    let boxes = countgrid_projection_boxes(frame, scratch);
    let boxes = post_filter_countgrid(boxes, frame.width, frame.height, scratch);
    scratch.roi_boxes.clear();
    scratch.roi_boxes.extend_from_slice(&boxes);
    RawCcParts
}

pub(crate) fn run_countgrid_hyst_frontend_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    let boxes = countgrid_hyst_projection_boxes(frame, scratch);
    let boxes = post_filter_countgrid_hyst(boxes, frame.width, frame.height, scratch);
    scratch.roi_boxes.clear();
    scratch.roi_boxes.extend_from_slice(&boxes);
    RawCcParts
}

pub(crate) fn run_countgrid_hyst_axis_d6_frontend_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    let boxes = countgrid_hyst_projection_boxes(frame, scratch);
    let boxes = post_filter_countgrid_hyst_axis_d6(boxes, frame, scratch);
    scratch.roi_boxes.clear();
    scratch.roi_boxes.extend_from_slice(&boxes);
    RawCcParts
}

pub(crate) fn run_countgrid_hyst_support_frontend_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
    noforce: bool,
    overlap: bool,
) -> RawCcParts {
    let boxes = if noforce {
        countgrid_hyst_noforce_projection_boxes(frame, scratch)
    } else {
        countgrid_hyst_projection_boxes(frame, scratch)
    };
    let boxes = if overlap {
        post_filter_countgrid_hyst_support_sm_overlap(boxes, frame, scratch)
    } else {
        post_filter_countgrid_hyst_support_sm(boxes, frame, scratch)
    };
    scratch.roi_boxes.clear();
    scratch.roi_boxes.extend_from_slice(&boxes);
    RawCcParts
}

pub(crate) fn run_fastedge_cell_frontend_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    let width = frame.width;
    let height = frame.height;
    scratch.roi_boxes.clear();
    let config = fastedge_cell_roi_config();
    let builder = eidos_mask::FastCellGridRoiCleaner::new(eidos_mask::FastCellGridRoiCleanConfig {
        mask_tile: MASK_TILE,
        threshold: config.threshold,
        min_range: config.min_range,
        min_mixed_cell_range: config.min_mixed_cell_range,
        min_cells: config.min_cells,
        pad: config.pad,
    })
    .expect("fastedge cell ROI builder should accept mask tile");
    let _ = builder.build_into(
        eidos_mask::FastCellGridRoiCleanArgs {
            width,
            height,
            tile_backgrounds: &scratch.tile_backgrounds,
            tile_ranges: &scratch.tile_ranges,
            tile_mins: &scratch.tile_mins,
            shifted_backgrounds: &scratch.shifted_backgrounds,
            shifted_ranges: &scratch.shifted_ranges,
            shifted_mins: &scratch.shifted_mins,
            cell_mins: &scratch.cell_mins,
            cell_maxs: &scratch.cell_maxs,
        },
        &mut scratch.fast_cell_grid_roi,
        &mut scratch.roi_boxes,
    );
    let merge_gap = std::env::var("FASTEDGE_CELL_ROI_MERGE_GAP")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    if merge_gap > 0 && scratch.roi_boxes.len() > 1 {
        let max_frame_percent = std::env::var("FASTEDGE_CELL_ROI_MERGE_MAX_FRAME_PERCENT")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(4);
        let boxes = std::mem::take(&mut scratch.roi_boxes);
        let report =
            eidos_geometry::HalfOpenBoxMergeFilter::new(eidos_geometry::HalfOpenBoxMergeConfig {
                policy: eidos_geometry::HalfOpenBoxMergePolicy::Gap {
                    gap: merge_gap,
                    max_frame_percent,
                },
            })
            .apply(
                eidos_geometry::HalfOpenBoxMergeArgs {
                    boxes,
                    width,
                    height,
                },
                &mut scratch.fast_cell_roi_merge,
            );
        scratch.roi_boxes = report.boxes;
    }

    RawCcParts
}

pub(crate) fn run_fastedge_cell_component_frontend_from_cached_grids(
    frame: &Frame,
    scratch: &mut Scratch,
) -> RawCcParts {
    let width = frame.width;
    let height = frame.height;
    scratch.roi_boxes.clear();
    let config = fastedge_cell_roi_config();
    let min_dark_pixels = std::env::var("FASTEDGE_CELL_COMPONENT_ROI_MIN_DARK_PIXELS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let min_bbox_area = std::env::var("FASTEDGE_CELL_COMPONENT_ROI_MIN_BBOX_AREA")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let bridge_gap_cells = std::env::var("FASTEDGE_CELL_COMPONENT_ROI_BRIDGE_GAP_CELLS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1);
    let builder = eidos_mask::TraceFastCellGridComponentRoiCleaner::new(
        eidos_mask::TraceFastCellGridComponentRoiCleanConfig {
            mask_tile: MASK_TILE,
            threshold: config.threshold,
            min_range: config.min_range,
            min_dark_pixels,
            min_bbox_area,
            bridge_gap_cells,
        },
    )
    .expect("fastedge cell component ROI builder should accept mask tile");
    let _ = builder.build_into(
        eidos_mask::TraceFastCellGridComponentRoiCleanArgs {
            luma: frame.gray.as_ref(),
            width,
            height,
            tile_backgrounds: &scratch.tile_backgrounds,
            tile_ranges: &scratch.tile_ranges,
            tile_mins: &scratch.tile_mins,
            shifted_backgrounds: &scratch.shifted_backgrounds,
            shifted_ranges: &scratch.shifted_ranges,
            shifted_mins: &scratch.shifted_mins,
            cell_mins: &scratch.cell_mins,
        },
        &mut scratch.trace_fast_cell_grid_component_roi,
        &mut scratch.roi_boxes,
    );
    let pad = std::env::var("FASTEDGE_CELL_COMPONENT_ROI_PAD")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(config.pad);
    if pad > 0 {
        for roi in &mut scratch.roi_boxes {
            roi.x0 = roi.x0.saturating_sub(pad);
            roi.y0 = roi.y0.saturating_sub(pad);
            roi.x1 = roi.x1.saturating_add(pad).min(width);
            roi.y1 = roi.y1.saturating_add(pad).min(height);
        }
    }
    let merge_gap = std::env::var("FASTEDGE_CELL_COMPONENT_ROI_MERGE_GAP")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    if merge_gap > 0 && scratch.roi_boxes.len() > 1 {
        let max_frame_percent =
            std::env::var("FASTEDGE_CELL_COMPONENT_ROI_MERGE_MAX_FRAME_PERCENT")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(4);
        let boxes = std::mem::take(&mut scratch.roi_boxes);
        let report =
            eidos_geometry::HalfOpenBoxMergeFilter::new(eidos_geometry::HalfOpenBoxMergeConfig {
                policy: eidos_geometry::HalfOpenBoxMergePolicy::Gap {
                    gap: merge_gap,
                    max_frame_percent,
                },
            })
            .apply(
                eidos_geometry::HalfOpenBoxMergeArgs {
                    boxes,
                    width,
                    height,
                },
                &mut scratch.fast_cell_roi_merge,
            );
        scratch.roi_boxes = report.boxes;
    }

    RawCcParts
}

pub(crate) fn run_tilecc_hybrid_seedrun_config_from_counts(
    frame: &Frame,
    scratch: &mut Scratch,
    config: RoiFrontendConfig,
) -> RawCcParts {
    let cols = frame.width / TREE_TILE;
    let rows = frame.height / TREE_TILE;
    let _ = eidos_mask::CountGridHybridRoiCleaner::new(eidos_mask::CountGridHybridRoiCleanConfig {
        tile_size: TREE_TILE,
        tile_threshold: 24,
        support_mode: eidos_mask::CountGridHybridSupportMode::ActiveTiles,
        support_min: 256,
        max_aspect_num: 4,
        base_pad: 8,
        seed_threshold: 56,
        seed_support_min: 160,
        seed_grow_tiles: 3,
        seed_pad: 16,
        weak_support_min: config.weak_support_min,
        weak_pad: config.weak_pad,
        weak_cap_num: config.weak_cap_x1000,
        weak_cap_den: 1000,
        split_cap_num: 1,
        split_cap_den: 5,
        max_frame_area_num: 2,
        max_frame_area_den: 5,
    })
    .extract_into(
        eidos_mask::CountGridHybridRoiCleanArgs {
            counts: &scratch.tree_count,
            cols,
            rows,
            frame_width: frame.width,
            frame_height: frame.height,
        },
        &mut scratch.count_grid_hybrid_roi,
        &mut scratch.roi_boxes,
    );

    RawCcParts
}
