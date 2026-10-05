use crate::{
    BoundaryExtremaHullRowSpanAppendCleanScratch, BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    BoundaryExtremaSlotMergeArgs, BoundaryExtremaSlotMergeScratch, BoundaryExtremaSlotMerger,
    BoundaryExtremaSlotQuadBatchArgs, BoundaryExtremaSlotQuadBatchFinder,
    BoundaryExtremaSlotQuadBatchReport, BoundaryExtremaSlotQuadBatchScratch,
    ClippedBoundaryExtremaRunUpdateArgs, ClippedBoundaryExtremaRunUpdateScratch,
    ClippedBoundaryExtremaRunUpdater, ComponentBoundaryExtremaQuad,
    ComponentBoundaryExtremaQuadItemsAppendArgs, ComponentBoundaryExtremaQuadItemsAppendConfig,
    ComponentBoundaryExtremaQuadItemsAppendReport, ComponentBoundaryExtremaQuadItemsAppendScratch,
    ComponentBoundaryExtremaQuadItemsAppender, ComponentRunEntryBoundaryExtremaBatchArgs,
    ComponentRunEntryBoundaryExtremaBatchConfig, ComponentRunEntryBoundaryExtremaBatchFinder,
    ComponentRunEntryBoundaryExtremaBatchScratch, ComponentRunEntryBoundaryExtremaQuadArgs,
    ComponentRunEntryBoundaryExtremaQuadConfig, ComponentRunEntryBoundaryExtremaQuadFinder,
    ComponentRunEntryBoundaryExtremaQuadScratch, ComponentRunEntryRoiBoundaryExtremaBatchArgs,
    ComponentRunEntryRoiBoundaryExtremaBatchConfig, ComponentRunEntryRoiBoundaryExtremaBatchFinder,
    ComponentRunEntryRoiBoundaryExtremaBatchScratch,
    ComponentRunRelabelHullGeometryEnsureCleanArgs,
    ComponentRunRelabelHullGeometryEnsureCleanConfig,
    ComponentRunRelabelHullGeometryEnsureCleanScratch,
    ComponentRunRelabelHullGeometryEnsureCleaner, ContourExtremaQuad,
    ContourExtremaQuadItemsAppendArgs, ContourExtremaQuadItemsAppendConfig,
    ContourExtremaQuadItemsAppendReport, ContourExtremaQuadItemsAppendScratch,
    ContourExtremaQuadItemsAppender, EidosResult, HullDpUnionBboxGate, HullDpUnionBboxGateArgs,
    HullDpUnionBboxGateConfig, HullDpUnionBboxGateScratch,
    HullRowSpanChainBoundaryExtremaRebuildArgs, HullRowSpanChainBoundaryExtremaRebuildConfig,
    HullRowSpanChainBoundaryExtremaRebuildReport, HullRowSpanChainBoundaryExtremaRebuildScratch,
    HullRowSpanChainBoundaryExtremaRebuilder, HullRowSpanChainEntry,
    HullRowSpanChainRoiBoundaryExtremaBatchArgs, HullRowSpanChainRoiBoundaryExtremaBatchConfig,
    HullRowSpanChainRoiBoundaryExtremaBatchFinder, HullRowSpanChainRoiBoundaryExtremaBatchScratch,
    HullRowSpanRecord, RunBoundaryExtremaQuadArgs, RunBoundaryExtremaQuadConfig,
    RunBoundaryExtremaQuadFinder, RunBoundaryExtremaQuadScratch,
    append_boundary_extrema_run_to_slot_vectors, boundary_extrema_quad_from_slot_vectors,
    reset_boundary_extrema_slot_vector_root,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::{
    HalfOpenBoxAreaRangeGateArgs, HalfOpenBoxAreaRangeGateCleanConfig,
    HalfOpenBoxAreaRangeGateCleanScratch, HalfOpenBoxAreaRangeGateCleaner, HalfOpenBoxU, PointI,
    point_quad_i_bounds, point_quad_i_from_bounds, point_quad_i_passes_basic_filters,
};
use eidos_mask::{
    CompactRunImage, ComponentFilterConfig, ComponentNoisePrefilter, ComponentNoisePrefilterArgs,
    ComponentNoisePrefilterConfig, ComponentNoisePrefilterScratch,
    ComponentRowRunOnlineBoundsAppendArgs, ComponentRowRunOnlineBoundsAppendConfig,
    ComponentRowRunOnlineBoundsAppendScratch, ComponentRowRunOnlineBoundsAppender,
    ComponentRowRunRecord, ComponentRunRootBounds, ComponentRunSpanEntry, ComponentSupportGate,
    ComponentSupportGateArgs, ComponentSupportGateConfig, ComponentSupportGateScratch,
    ConnectedComponents, TraceComponentLabelResolveCleanArgs,
    TraceComponentLabelResolveCleanScratch, TraceComponentLabelResolveCleaner,
    TraceComponentRunSupportBitsMarkArgs, TraceComponentRunSupportBitsMarkScratch,
    TraceComponentRunSupportBitsMarker,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentBoundaryRootSelectConfig {
    pub min_bbox_area: usize,
    pub min_side: usize,
    pub require_roi_intersection: bool,
    pub prefilter: Option<ComponentNoisePrefilterConfig>,
    pub hull_gate: Option<HullDpUnionBboxGateConfig>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentComponentBoundaryTraceConfig {
    pub subcomponents: bool,
    pub hybrid_subcomponents: bool,
    pub min_side: usize,
    pub hybrid_min_bbox_area: usize,
    pub hybrid_min_side: usize,
    pub hybrid_max_density_x1000: usize,
    pub per_roi_spans: bool,
    pub bbox_all_runs: bool,
    pub supplement_bbox_all_runs: bool,
    pub selective_bbox_supplement: bool,
    pub selective_max_bbox_area: usize,
    pub selective_min_coverage_x100: usize,
    pub selective_max_coverage_x100: usize,
    pub selective_max_density_x1000: usize,
    pub per_roi: bool,
}

impl Default for CurrentComponentBoundaryTraceConfig {
    fn default() -> Self {
        Self {
            subcomponents: false,
            hybrid_subcomponents: false,
            min_side: 0,
            hybrid_min_bbox_area: 1024,
            hybrid_min_side: 0,
            hybrid_max_density_x1000: 1000,
            per_roi_spans: false,
            bbox_all_runs: false,
            supplement_bbox_all_runs: false,
            selective_bbox_supplement: true,
            selective_max_bbox_area: 1_536,
            selective_min_coverage_x100: 0,
            selective_max_coverage_x100: 0,
            selective_max_density_x1000: 0,
            per_roi: false,
        }
    }
}

pub type CurrentComponentBoundaryTraceCleanConfig = CurrentComponentBoundaryTraceConfig;

#[derive(Debug)]
pub struct ComponentBoundaryRootSelectArgs<'a> {
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub roots: Option<&'a [usize]>,
    pub required_roots: Option<&'a [u8]>,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRoot {
    pub root: usize,
    pub bbox: HalfOpenBoxU,
    pub bbox_area: usize,
    pub pixels: usize,
    pub active: bool,
    pub hull_candidate: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootSelectReport {
    pub visited_count: usize,
    pub output_count: usize,
    pub active_count: usize,
    pub hull_candidate_count: usize,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryRootSelectScratch {
    prefilter: ComponentNoisePrefilterScratch,
    hull_gate: HullDpUnionBboxGateScratch,
}

pub struct ComponentBoundaryRootSelector {
    config: ComponentBoundaryRootSelectConfig,
}

#[derive(Debug)]
pub struct ComponentBoundaryBboxSupplementGateArgs {
    pub bbox: HalfOpenBoxU,
    pub pixels: usize,
    pub quad_corners: [PointI; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementGateConfig {
    pub max_bbox_area: usize,
    pub min_coverage_x100: usize,
    pub max_coverage_x100: usize,
    pub max_density_x1000: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementGateReport {
    pub bbox_area: usize,
    pub quad_bbox_area: usize,
    pub coverage_x100: usize,
    pub density_x1000: usize,
    pub should_supplement: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementGateScratch;

pub struct ComponentBoundaryBboxSupplementGate {
    config: ComponentBoundaryBboxSupplementGateConfig,
}

pub type ComponentBoundaryBboxSupplementGateCleanArgs = ComponentBoundaryBboxSupplementGateArgs;
pub type ComponentBoundaryBboxSupplementGateCleanConfig = ComponentBoundaryBboxSupplementGateConfig;
pub type ComponentBoundaryBboxSupplementGateCleanReport = ComponentBoundaryBboxSupplementGateReport;
pub type ComponentBoundaryBboxSupplementGateCleanScratch =
    ComponentBoundaryBboxSupplementGateScratch;

pub struct ComponentBoundaryBboxSupplementGateCleaner {
    gate: ComponentBoundaryBboxSupplementGate,
}

#[derive(Debug)]
pub struct ComponentBoundaryBboxSupplementAppendArgs<'a, R> {
    pub component_quad: ComponentBoundaryExtremaQuad,
    pub supplement_all: bool,
    pub selective_gate: Option<ComponentBoundaryBboxSupplementGateConfig>,
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementAppendReport {
    pub root: usize,
    pub selected: bool,
    pub gate_report: Option<ComponentBoundaryBboxSupplementGateReport>,
    pub bbox_report: Option<ComponentBoundaryRunEntryBboxExtremaBatchReport>,
    pub appended_quads: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementAppendScratch {
    gate: ComponentBoundaryBboxSupplementGateScratch,
    bbox_batch: ComponentBoundaryRunEntryBboxExtremaBatchScratch,
}

pub struct ComponentBoundaryBboxSupplementAppender {
    config: ComponentBoundaryBboxSupplementAppendConfig,
}

pub type ComponentBoundaryBboxSupplementAppendCleanArgs<'a, R> =
    ComponentBoundaryBboxSupplementAppendArgs<'a, R>;
pub type ComponentBoundaryBboxSupplementAppendCleanConfig =
    ComponentBoundaryBboxSupplementAppendConfig;
pub type ComponentBoundaryBboxSupplementAppendCleanReport =
    ComponentBoundaryBboxSupplementAppendReport;
pub type ComponentBoundaryBboxSupplementAppendCleanScratch =
    ComponentBoundaryBboxSupplementAppendScratch;

pub struct ComponentBoundaryBboxSupplementAppendCleaner {
    appender: ComponentBoundaryBboxSupplementAppender,
}

#[derive(Debug)]
pub struct ComponentBoundaryBboxSupplementAppendItemsArgs<'a, R, T> {
    pub supplement: ComponentBoundaryBboxSupplementAppendArgs<'a, R>,
    pub quads: &'a mut Vec<ContourExtremaQuad>,
    pub items: &'a mut Vec<T>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementAppendItemsConfig {
    pub supplement: ComponentBoundaryBboxSupplementAppendConfig,
    pub append: ComponentBoundaryContourExtremaBatchAppendConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementAppendItemsReport {
    pub prepare: ComponentBoundaryQuadBufferPrepareReport,
    pub supplement: ComponentBoundaryBboxSupplementAppendReport,
    pub append: ContourExtremaQuadItemsAppendReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxSupplementAppendItemsScratch {
    prepare: ComponentBoundaryQuadBufferPrepareScratch,
    supplement: ComponentBoundaryBboxSupplementAppendScratch,
    append: ContourExtremaQuadItemsAppendScratch,
}

pub type ComponentBoundaryBboxSupplementAppendItemsCleanArgs<'a, R, T> =
    ComponentBoundaryBboxSupplementAppendItemsArgs<'a, R, T>;
pub type ComponentBoundaryBboxSupplementAppendItemsCleanConfig =
    ComponentBoundaryBboxSupplementAppendItemsConfig;
pub type ComponentBoundaryBboxSupplementAppendItemsCleanReport =
    ComponentBoundaryBboxSupplementAppendItemsReport;
pub type ComponentBoundaryBboxSupplementAppendItemsCleanScratch =
    ComponentBoundaryBboxSupplementAppendItemsScratch;

pub struct ComponentBoundaryBboxSupplementAppendItemsAppender {
    config: ComponentBoundaryBboxSupplementAppendItemsConfig,
}

pub struct ComponentBoundaryBboxSupplementAppendItemsCleaner {
    appender: ComponentBoundaryBboxSupplementAppendItemsAppender,
}

pub type ComponentBoundaryRootSelectCleanArgs<'a> = ComponentBoundaryRootSelectArgs<'a>;
pub type ComponentBoundaryRootSelectCleanConfig = ComponentBoundaryRootSelectConfig;
pub type ComponentBoundaryRootSelectCleanReport = ComponentBoundaryRootSelectReport;
pub type ComponentBoundaryRootSelectCleanScratch = ComponentBoundaryRootSelectScratch;

pub struct ComponentBoundaryRootSelectCleaner {
    config: ComponentBoundaryRootSelectCleanConfig,
}

#[derive(Debug)]
pub struct ComponentBoundaryActiveRootListArgs<'a> {
    pub selected_roots: &'a [ComponentBoundaryRoot],
    pub label_count: usize,
    pub active_flags: &'a mut [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryActiveRootListConfig {
    pub clear_flags: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryActiveRootListReport {
    pub visited_roots: usize,
    pub active_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryActiveRootListScratch;

pub struct ComponentBoundaryActiveRootListBuilder {
    config: ComponentBoundaryActiveRootListConfig,
}

pub type ComponentBoundaryActiveRootListCleanArgs<'a> = ComponentBoundaryActiveRootListArgs<'a>;
pub type ComponentBoundaryActiveRootListCleanConfig = ComponentBoundaryActiveRootListConfig;
pub type ComponentBoundaryActiveRootListCleanReport = ComponentBoundaryActiveRootListReport;
pub type ComponentBoundaryActiveRootListCleanScratch = ComponentBoundaryActiveRootListScratch;

pub struct ComponentBoundaryActiveRootListCleaner {
    builder: ComponentBoundaryActiveRootListBuilder,
}

#[derive(Debug)]
pub struct ComponentBoundaryActiveRootSelectArgs<'a> {
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub roots: Option<&'a [usize]>,
    pub required_roots: Option<&'a [u8]>,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
    pub label_count: usize,
    pub active_flags: &'a mut [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentBoundaryActiveRootSelectConfig {
    pub select: ComponentBoundaryRootSelectConfig,
    pub clear_flags: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryActiveRootSelectReport {
    pub selected: ComponentBoundaryRootSelectReport,
    pub active_list: ComponentBoundaryActiveRootListReport,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryActiveRootSelectScratch {
    select: ComponentBoundaryRootSelectScratch,
    active_list: ComponentBoundaryActiveRootListScratch,
}

pub struct ComponentBoundaryActiveRootSelector {
    config: ComponentBoundaryActiveRootSelectConfig,
}

pub type ComponentBoundaryActiveRootSelectCleanArgs<'a> = ComponentBoundaryActiveRootSelectArgs<'a>;
pub type ComponentBoundaryActiveRootSelectCleanConfig = ComponentBoundaryActiveRootSelectConfig;
pub type ComponentBoundaryActiveRootSelectCleanReport = ComponentBoundaryActiveRootSelectReport;
pub type ComponentBoundaryActiveRootSelectCleanScratch = ComponentBoundaryActiveRootSelectScratch;

pub struct ComponentBoundaryActiveRootSelectCleaner {
    selector: ComponentBoundaryActiveRootSelector,
}

#[derive(Debug)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchArgs<'a, S> {
    pub roots: &'a [usize],
    pub active_roots: &'a [u8],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub run_heads: &'a [usize],
    pub no_span: usize,
    pub run_next: &'a [usize],
    pub row_spans: &'a [S],
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchConfig {
    pub finder: HullRowSpanChainRoiBoundaryExtremaBatchConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchReport {
    pub visited_roots: usize,
    pub skipped_roots: usize,
    pub roi_count: usize,
    pub visited_span_count: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchScratch {
    finder: HullRowSpanChainRoiBoundaryExtremaBatchScratch,
}

pub struct ComponentBoundaryHullSpanRoiExtremaBatchFinder {
    config: ComponentBoundaryHullSpanRoiExtremaBatchConfig,
}

pub type ComponentBoundaryHullSpanRoiExtremaBatchCleanArgs<'a, S> =
    ComponentBoundaryHullSpanRoiExtremaBatchArgs<'a, S>;
pub type ComponentBoundaryHullSpanRoiExtremaBatchCleanConfig =
    ComponentBoundaryHullSpanRoiExtremaBatchConfig;
pub type ComponentBoundaryHullSpanRoiExtremaBatchCleanReport =
    ComponentBoundaryHullSpanRoiExtremaBatchReport;
pub type ComponentBoundaryHullSpanRoiExtremaBatchCleanScratch =
    ComponentBoundaryHullSpanRoiExtremaBatchScratch;

pub struct ComponentBoundaryHullSpanRoiExtremaBatchCleaner {
    finder: ComponentBoundaryHullSpanRoiExtremaBatchFinder,
}

#[derive(Debug)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchArgs<'a, R> {
    pub roots: &'a [usize],
    pub active_roots: &'a [u8],
    pub runs: &'a [R],
    pub parent: Option<&'a [usize]>,
    pub labels_rooted: bool,
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchConfig {
    pub finder: ComponentRunEntryRoiBoundaryExtremaBatchConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchReport {
    pub visited_roots: usize,
    pub skipped_roots: usize,
    pub roi_count: usize,
    pub visited_run_count: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchScratch {
    finder: ComponentRunEntryRoiBoundaryExtremaBatchScratch,
}

pub struct ComponentBoundaryRunEntryRoiExtremaBatchFinder {
    config: ComponentBoundaryRunEntryRoiExtremaBatchConfig,
}

pub type ComponentBoundaryRunEntryRoiExtremaBatchCleanArgs<'a, R> =
    ComponentBoundaryRunEntryRoiExtremaBatchArgs<'a, R>;
pub type ComponentBoundaryRunEntryRoiExtremaBatchCleanConfig =
    ComponentBoundaryRunEntryRoiExtremaBatchConfig;
pub type ComponentBoundaryRunEntryRoiExtremaBatchCleanReport =
    ComponentBoundaryRunEntryRoiExtremaBatchReport;
pub type ComponentBoundaryRunEntryRoiExtremaBatchCleanScratch =
    ComponentBoundaryRunEntryRoiExtremaBatchScratch;

pub struct ComponentBoundaryRunEntryRoiExtremaBatchCleaner {
    finder: ComponentBoundaryRunEntryRoiExtremaBatchFinder,
}

#[derive(Debug)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchArgs<'a, R> {
    pub roots: &'a [usize],
    pub active_roots: Option<&'a [u8]>,
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchConfig {
    pub finder: ComponentRunEntryBoundaryExtremaQuadConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchReport {
    pub visited_roots: usize,
    pub skipped_roots: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchScratch {
    finder: ComponentRunEntryBoundaryExtremaQuadScratch,
}

pub struct ComponentBoundaryRunEntryBboxExtremaBatchFinder {
    config: ComponentBoundaryRunEntryBboxExtremaBatchConfig,
}

pub type ComponentBoundaryRunEntryBboxExtremaBatchCleanArgs<'a, R> =
    ComponentBoundaryRunEntryBboxExtremaBatchArgs<'a, R>;
pub type ComponentBoundaryRunEntryBboxExtremaBatchCleanConfig =
    ComponentBoundaryRunEntryBboxExtremaBatchConfig;
pub type ComponentBoundaryRunEntryBboxExtremaBatchCleanReport =
    ComponentBoundaryRunEntryBboxExtremaBatchReport;
pub type ComponentBoundaryRunEntryBboxExtremaBatchCleanScratch =
    ComponentBoundaryRunEntryBboxExtremaBatchScratch;

pub struct ComponentBoundaryRunEntryBboxExtremaBatchCleaner {
    finder: ComponentBoundaryRunEntryBboxExtremaBatchFinder,
}

#[derive(Debug)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchAppendArgs<'a, S, T> {
    pub batch: ComponentBoundaryHullSpanRoiExtremaBatchArgs<'a, S>,
    pub quads: &'a mut Vec<ContourExtremaQuad>,
    pub items: &'a mut Vec<T>,
}

#[derive(Debug)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchAppendArgs<'a, R, T> {
    pub batch: ComponentBoundaryRunEntryRoiExtremaBatchArgs<'a, R>,
    pub quads: &'a mut Vec<ContourExtremaQuad>,
    pub items: &'a mut Vec<T>,
}

#[derive(Debug)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchAppendArgs<'a, R, T> {
    pub batch: ComponentBoundaryRunEntryBboxExtremaBatchArgs<'a, R>,
    pub quads: &'a mut Vec<ContourExtremaQuad>,
    pub items: &'a mut Vec<T>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryContourExtremaBatchAppendConfig {
    pub target_quad_count: usize,
    pub clear_quads: bool,
    pub reserve_quads_for_target: bool,
    pub filter_basic: bool,
    pub reserve_items_for_source: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig {
    pub batch: ComponentBoundaryHullSpanRoiExtremaBatchConfig,
    pub append: ComponentBoundaryContourExtremaBatchAppendConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchAppendReport {
    pub prepare: ComponentBoundaryQuadBufferPrepareReport,
    pub batch: ComponentBoundaryHullSpanRoiExtremaBatchReport,
    pub append: ContourExtremaQuadItemsAppendReport,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchAppendReport {
    pub prepare: ComponentBoundaryQuadBufferPrepareReport,
    pub batch: ComponentBoundaryRunEntryRoiExtremaBatchReport,
    pub append: ContourExtremaQuadItemsAppendReport,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchAppendReport {
    pub prepare: ComponentBoundaryQuadBufferPrepareReport,
    pub batch: ComponentBoundaryRunEntryBboxExtremaBatchReport,
    pub append: ContourExtremaQuadItemsAppendReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullSpanRoiExtremaBatchAppendScratch {
    prepare: ComponentBoundaryQuadBufferPrepareScratch,
    batch: ComponentBoundaryHullSpanRoiExtremaBatchScratch,
    append: ContourExtremaQuadItemsAppendScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryRoiExtremaBatchAppendScratch {
    prepare: ComponentBoundaryQuadBufferPrepareScratch,
    batch: ComponentBoundaryRunEntryRoiExtremaBatchScratch,
    append: ContourExtremaQuadItemsAppendScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRunEntryBboxExtremaBatchAppendScratch {
    prepare: ComponentBoundaryQuadBufferPrepareScratch,
    batch: ComponentBoundaryRunEntryBboxExtremaBatchScratch,
    append: ContourExtremaQuadItemsAppendScratch,
}

pub type ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanArgs<'a, S, T> =
    ComponentBoundaryHullSpanRoiExtremaBatchAppendArgs<'a, S, T>;
pub type ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanArgs<'a, R, T> =
    ComponentBoundaryRunEntryRoiExtremaBatchAppendArgs<'a, R, T>;
pub type ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanArgs<'a, R, T> =
    ComponentBoundaryRunEntryBboxExtremaBatchAppendArgs<'a, R, T>;
pub type ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanConfig =
    ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig;
pub type ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanConfig =
    ComponentBoundaryContourExtremaBatchAppendConfig;
pub type ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanConfig =
    ComponentBoundaryContourExtremaBatchAppendConfig;
pub type ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanReport =
    ComponentBoundaryHullSpanRoiExtremaBatchAppendReport;
pub type ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanReport =
    ComponentBoundaryRunEntryRoiExtremaBatchAppendReport;
pub type ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanReport =
    ComponentBoundaryRunEntryBboxExtremaBatchAppendReport;
pub type ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanScratch =
    ComponentBoundaryHullSpanRoiExtremaBatchAppendScratch;
pub type ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanScratch =
    ComponentBoundaryRunEntryRoiExtremaBatchAppendScratch;
pub type ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanScratch =
    ComponentBoundaryRunEntryBboxExtremaBatchAppendScratch;

pub struct ComponentBoundaryHullSpanRoiExtremaBatchAppender {
    config: ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig,
}

pub struct ComponentBoundaryRunEntryRoiExtremaBatchAppender {
    config: ComponentBoundaryContourExtremaBatchAppendConfig,
}

pub struct ComponentBoundaryRunEntryBboxExtremaBatchAppender {
    config: ComponentBoundaryContourExtremaBatchAppendConfig,
}

pub struct ComponentBoundaryHullSpanRoiExtremaBatchAppendCleaner {
    appender: ComponentBoundaryHullSpanRoiExtremaBatchAppender,
}

pub struct ComponentBoundaryRunEntryRoiExtremaBatchAppendCleaner {
    appender: ComponentBoundaryRunEntryRoiExtremaBatchAppender,
}

pub struct ComponentBoundaryRunEntryBboxExtremaBatchAppendCleaner {
    appender: ComponentBoundaryRunEntryBboxExtremaBatchAppender,
}

#[derive(Debug)]
pub struct ComponentBoundaryRootWorkspaceResetArgs<'a> {
    pub roots: &'a [usize],
    pub no_span: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub root_run_heads: &'a mut [usize],
    pub root_run_tails: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootWorkspaceResetConfig {
    pub reset_extrema: bool,
    pub reset_hull: bool,
    pub reset_chains: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootWorkspaceResetReport {
    pub visited_roots: usize,
    pub extrema_roots: usize,
    pub hull_roots: usize,
    pub chain_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootWorkspaceResetScratch;

pub struct ComponentBoundaryRootWorkspaceResetter {
    config: ComponentBoundaryRootWorkspaceResetConfig,
}

pub type ComponentBoundaryRootWorkspaceResetCleanArgs<'a> =
    ComponentBoundaryRootWorkspaceResetArgs<'a>;
pub type ComponentBoundaryRootWorkspaceResetCleanConfig = ComponentBoundaryRootWorkspaceResetConfig;
pub type ComponentBoundaryRootWorkspaceResetCleanReport = ComponentBoundaryRootWorkspaceResetReport;
pub type ComponentBoundaryRootWorkspaceResetCleanScratch =
    ComponentBoundaryRootWorkspaceResetScratch;

pub struct ComponentBoundaryRootWorkspaceResetCleaner {
    resetter: ComponentBoundaryRootWorkspaceResetter,
}

#[derive(Debug)]
pub struct ComponentBoundaryRootWorkspaceResetMaybeArgs<'a> {
    pub roots: &'a [usize],
    pub no_span: usize,
    pub prebuilt_extrema: bool,
    pub skip_hull: bool,
    pub chain_runs: bool,
    pub lazy_candidate_reset: bool,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub root_run_heads: &'a mut [usize],
    pub root_run_tails: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootWorkspaceResetMaybeConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootWorkspaceResetMaybeReport {
    pub reset_executed: bool,
    pub reset: ComponentBoundaryRootWorkspaceResetReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootWorkspaceResetMaybeScratch {
    reset: ComponentBoundaryRootWorkspaceResetScratch,
}

pub struct ComponentBoundaryRootWorkspaceResetMaybe {
    config: ComponentBoundaryRootWorkspaceResetMaybeConfig,
}

pub type ComponentBoundaryRootWorkspaceResetMaybeCleanArgs<'a> =
    ComponentBoundaryRootWorkspaceResetMaybeArgs<'a>;
pub type ComponentBoundaryRootWorkspaceResetMaybeCleanConfig =
    ComponentBoundaryRootWorkspaceResetMaybeConfig;
pub type ComponentBoundaryRootWorkspaceResetMaybeCleanReport =
    ComponentBoundaryRootWorkspaceResetMaybeReport;
pub type ComponentBoundaryRootWorkspaceResetMaybeCleanScratch =
    ComponentBoundaryRootWorkspaceResetMaybeScratch;

pub struct ComponentBoundaryRootWorkspaceResetMaybeCleaner {
    resetter: ComponentBoundaryRootWorkspaceResetMaybe,
}

#[derive(Debug)]
pub struct ComponentBoundaryTraceWorkspacePrepareArgs<'a> {
    pub labels: usize,
    pub run_count: usize,
    pub scan_run_count: usize,
    pub no_span: usize,
    pub skip_hull_dp: bool,
    pub chain_runs: bool,
    pub prebuilt_current_geom: bool,
    pub split_active: &'a mut Vec<u8>,
    pub split_seen: &'a mut Vec<u8>,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<PointI>,
    pub max_sum_point: &'a mut Vec<PointI>,
    pub min_diff_point: &'a mut Vec<PointI>,
    pub max_diff_point: &'a mut Vec<PointI>,
    pub points_seen: &'a mut Vec<usize>,
    pub hull_run_heads: &'a mut Vec<usize>,
    pub hull_run_tails: &'a mut Vec<usize>,
    pub hull_span_counts: &'a mut Vec<usize>,
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
    pub root_run_heads: &'a mut Vec<usize>,
    pub root_run_tails: &'a mut Vec<usize>,
    pub root_run_next: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryTraceWorkspacePrepareConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryTraceWorkspacePrepareReport {
    pub labels: usize,
    pub resized_active_flags: bool,
    pub resized_hull_flags: bool,
    pub cleared_hull_chains: bool,
    pub reserved_hull_run_next: bool,
    pub reserved_hull_row_spans: bool,
    pub resized_root_run_heads: bool,
    pub resized_root_run_next: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryTraceWorkspacePrepareScratch {
    ensure: ComponentRunRelabelHullGeometryEnsureCleanScratch,
}

pub struct ComponentBoundaryTraceWorkspacePreparer {
    config: ComponentBoundaryTraceWorkspacePrepareConfig,
}

pub type ComponentBoundaryTraceWorkspacePrepareCleanArgs<'a> =
    ComponentBoundaryTraceWorkspacePrepareArgs<'a>;
pub type ComponentBoundaryTraceWorkspacePrepareCleanConfig =
    ComponentBoundaryTraceWorkspacePrepareConfig;
pub type ComponentBoundaryTraceWorkspacePrepareCleanReport =
    ComponentBoundaryTraceWorkspacePrepareReport;
pub type ComponentBoundaryTraceWorkspacePrepareCleanScratch =
    ComponentBoundaryTraceWorkspacePrepareScratch;

pub struct ComponentBoundaryTraceWorkspacePrepareCleaner {
    preparer: ComponentBoundaryTraceWorkspacePreparer,
}

#[derive(Debug)]
pub struct ComponentBoundaryExtremaWorkspacePrepareArgs<'a> {
    pub labels: usize,
    pub split_active: &'a mut Vec<u8>,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<PointI>,
    pub max_sum_point: &'a mut Vec<PointI>,
    pub min_diff_point: &'a mut Vec<PointI>,
    pub max_diff_point: &'a mut Vec<PointI>,
    pub points_seen: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaWorkspacePrepareConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaWorkspacePrepareReport {
    pub labels: usize,
    pub resized_active_flags: bool,
    pub resized_extrema_slots: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaWorkspacePrepareScratch;

pub struct ComponentBoundaryExtremaWorkspacePreparer {
    config: ComponentBoundaryExtremaWorkspacePrepareConfig,
}

pub type ComponentBoundaryExtremaWorkspacePrepareCleanArgs<'a> =
    ComponentBoundaryExtremaWorkspacePrepareArgs<'a>;
pub type ComponentBoundaryExtremaWorkspacePrepareCleanConfig =
    ComponentBoundaryExtremaWorkspacePrepareConfig;
pub type ComponentBoundaryExtremaWorkspacePrepareCleanReport =
    ComponentBoundaryExtremaWorkspacePrepareReport;
pub type ComponentBoundaryExtremaWorkspacePrepareCleanScratch =
    ComponentBoundaryExtremaWorkspacePrepareScratch;

pub struct ComponentBoundaryExtremaWorkspacePrepareCleaner {
    preparer: ComponentBoundaryExtremaWorkspacePreparer,
}

#[derive(Debug)]
pub struct ComponentBoundaryExtremaReadyResetArgs<'a> {
    pub labels: usize,
    pub current_extrema_ready: bool,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub points_seen: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaReadyResetConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaReadyResetReport {
    pub labels: usize,
    pub use_prebuilt_extrema: bool,
    pub reset_extrema: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaReadyResetScratch;

pub struct ComponentBoundaryExtremaReadyReset {
    config: ComponentBoundaryExtremaReadyResetConfig,
}

pub type ComponentBoundaryExtremaReadyResetCleanArgs<'a> =
    ComponentBoundaryExtremaReadyResetArgs<'a>;
pub type ComponentBoundaryExtremaReadyResetCleanConfig = ComponentBoundaryExtremaReadyResetConfig;
pub type ComponentBoundaryExtremaReadyResetCleanReport = ComponentBoundaryExtremaReadyResetReport;
pub type ComponentBoundaryExtremaReadyResetCleanScratch = ComponentBoundaryExtremaReadyResetScratch;

pub struct ComponentBoundaryExtremaReadyResetCleaner {
    resetter: ComponentBoundaryExtremaReadyReset,
}

#[derive(Debug)]
pub struct ComponentBoundaryHullChainBufferReserveArgs<'a> {
    pub target_run_count: usize,
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<HullRowSpanRecord>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullChainBufferReserveConfig {
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullChainBufferReserveReport {
    pub target_run_count: usize,
    pub reserved_run_next: bool,
    pub reserved_row_spans: bool,
    pub run_next_capacity: usize,
    pub row_spans_capacity: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHullChainBufferReserveScratch;

pub struct ComponentBoundaryHullChainBufferReserver {
    config: ComponentBoundaryHullChainBufferReserveConfig,
}

pub type ComponentBoundaryHullChainBufferReserveCleanArgs<'a> =
    ComponentBoundaryHullChainBufferReserveArgs<'a>;
pub type ComponentBoundaryHullChainBufferReserveCleanConfig =
    ComponentBoundaryHullChainBufferReserveConfig;
pub type ComponentBoundaryHullChainBufferReserveCleanReport =
    ComponentBoundaryHullChainBufferReserveReport;
pub type ComponentBoundaryHullChainBufferReserveCleanScratch =
    ComponentBoundaryHullChainBufferReserveScratch;

pub struct ComponentBoundaryHullChainBufferReserveCleaner {
    reserver: ComponentBoundaryHullChainBufferReserver,
}

#[derive(Debug)]
pub struct ComponentBoundaryCandidateRootListArgs<'a> {
    pub roots: &'a [usize],
    pub active_roots: &'a [u8],
    pub hull_roots: &'a [u8],
    pub dst: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryCandidateRootListConfig {
    pub clear_dst: bool,
    pub reserve_for_roots: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryCandidateRootListReport {
    pub visited_roots: usize,
    pub candidate_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryCandidateRootListScratch;

pub struct ComponentBoundaryCandidateRootListBuilder {
    config: ComponentBoundaryCandidateRootListConfig,
}

pub type ComponentBoundaryCandidateRootListCleanArgs<'a> =
    ComponentBoundaryCandidateRootListArgs<'a>;
pub type ComponentBoundaryCandidateRootListCleanConfig = ComponentBoundaryCandidateRootListConfig;
pub type ComponentBoundaryCandidateRootListCleanReport = ComponentBoundaryCandidateRootListReport;
pub type ComponentBoundaryCandidateRootListCleanScratch = ComponentBoundaryCandidateRootListScratch;

pub struct ComponentBoundaryCandidateRootListCleaner {
    builder: ComponentBoundaryCandidateRootListBuilder,
}

#[derive(Debug)]
pub struct ComponentBoundaryCandidateRootRetainArgs<'a> {
    pub roots: &'a mut Vec<usize>,
    pub active_roots: &'a [u8],
    pub hull_roots: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryCandidateRootRetainConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryCandidateRootRetainReport {
    pub visited_roots: usize,
    pub retained_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryCandidateRootRetainScratch;

pub struct ComponentBoundaryCandidateRootRetainer {
    config: ComponentBoundaryCandidateRootRetainConfig,
}

pub type ComponentBoundaryCandidateRootRetainCleanArgs<'a> =
    ComponentBoundaryCandidateRootRetainArgs<'a>;
pub type ComponentBoundaryCandidateRootRetainCleanConfig =
    ComponentBoundaryCandidateRootRetainConfig;
pub type ComponentBoundaryCandidateRootRetainCleanReport =
    ComponentBoundaryCandidateRootRetainReport;
pub type ComponentBoundaryCandidateRootRetainCleanScratch =
    ComponentBoundaryCandidateRootRetainScratch;

pub struct ComponentBoundaryCandidateRootRetainCleaner {
    retainer: ComponentBoundaryCandidateRootRetainer,
}

#[derive(Debug)]
pub struct ComponentBoundaryPreparedCandidateRootFlagsArgs<'a> {
    pub roots: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub active_roots: &'a mut [u8],
    pub hull_roots: &'a mut [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryPreparedCandidateRootFlagsConfig {
    pub min_width: usize,
    pub min_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryPreparedCandidateRootFlagsReport {
    pub visited_roots: usize,
    pub marked_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryPreparedCandidateRootFlagsScratch;

pub struct ComponentBoundaryPreparedCandidateRootFlagsMarker {
    config: ComponentBoundaryPreparedCandidateRootFlagsConfig,
}

pub type ComponentBoundaryPreparedCandidateRootFlagsCleanArgs<'a> =
    ComponentBoundaryPreparedCandidateRootFlagsArgs<'a>;
pub type ComponentBoundaryPreparedCandidateRootFlagsCleanConfig =
    ComponentBoundaryPreparedCandidateRootFlagsConfig;
pub type ComponentBoundaryPreparedCandidateRootFlagsCleanReport =
    ComponentBoundaryPreparedCandidateRootFlagsReport;
pub type ComponentBoundaryPreparedCandidateRootFlagsCleanScratch =
    ComponentBoundaryPreparedCandidateRootFlagsScratch;

pub struct ComponentBoundaryPreparedCandidateRootFlagsCleaner {
    marker: ComponentBoundaryPreparedCandidateRootFlagsMarker,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootRoleGateConfig {
    pub min_bbox_area: usize,
    pub max_bbox_area: usize,
    pub min_width: usize,
    pub min_height: usize,
    pub min_side: usize,
    pub min_aspect_x100: usize,
    pub min_density_x1000: usize,
    pub max_density_x1000: usize,
}

pub type ComponentBoundaryRootRoleGateCleanConfig = ComponentBoundaryRootRoleGateConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentBoundaryRootRoleClassifyConfig {
    pub require_roi_intersection: bool,
    pub active_enabled: bool,
    pub active_min_bbox_area: usize,
    pub active_max_bbox_area: usize,
    pub active_prefilter: Option<ComponentNoisePrefilterConfig>,
    pub hull_enabled: bool,
    pub hull_role_gate: ComponentBoundaryRootRoleGateConfig,
    pub hull_gate: Option<HullDpUnionBboxGateConfig>,
}

#[derive(Debug)]
pub struct ComponentBoundaryRootRoleClassifyArgs<'a> {
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub roots: Option<&'a [usize]>,
    pub required_roots: Option<&'a [u8]>,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootRoleClassifyReport {
    pub visited_count: usize,
    pub output_count: usize,
    pub active_count: usize,
    pub hull_count: usize,
    pub roi_rejected_count: usize,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryRootRoleClassifyScratch {
    prefilter: ComponentNoisePrefilterScratch,
    hull_gate: HullDpUnionBboxGateScratch,
}

pub struct ComponentBoundaryRootRoleClassifier {
    config: ComponentBoundaryRootRoleClassifyConfig,
}

pub type ComponentBoundaryRootRoleClassifyCleanArgs<'a> = ComponentBoundaryRootRoleClassifyArgs<'a>;
pub type ComponentBoundaryRootRoleClassifyCleanConfig = ComponentBoundaryRootRoleClassifyConfig;
pub type ComponentBoundaryRootRoleClassifyCleanReport = ComponentBoundaryRootRoleClassifyReport;
pub type ComponentBoundaryRootRoleClassifyCleanScratch = ComponentBoundaryRootRoleClassifyScratch;

pub struct ComponentBoundaryRootRoleClassifyCleaner {
    config: ComponentBoundaryRootRoleClassifyCleanConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootTraceFlagsConfig {
    pub active_bbox_only: bool,
    pub firstpass_extrema: bool,
    pub prebuilt_extrema: bool,
    pub hull_extrema: bool,
    pub append_active_geom_alternates: bool,
    pub force_bbox_active_extrema: bool,
    pub bbox_active_min_area: usize,
    pub bbox_active_max_area: usize,
    pub packed_run_flags: bool,
}

#[derive(Debug)]
pub struct ComponentBoundaryRootTraceFlagsArgs<'a> {
    pub roots: &'a [usize],
    pub label_count: usize,
    pub hull_roots: &'a [u8],
    pub active_roots: &'a [u8],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub active_extrema_bits: &'a mut Vec<u8>,
    pub support_bits: &'a mut Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootTraceFlagsReport {
    pub visited_roots: usize,
    pub hull_candidate_roots: usize,
    pub extrema_candidate_roots: usize,
    pub active_roots: usize,
    pub support_bits_written: usize,
    pub skipped_roots: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootTraceFlagsScratch {
    area_range: ComponentBoundaryBboxActiveExtremaGateScratch,
}

pub struct ComponentBoundaryRootTraceFlagsPreparer {
    config: ComponentBoundaryRootTraceFlagsConfig,
}

pub type ComponentBoundaryRootTraceFlagsCleanArgs<'a> = ComponentBoundaryRootTraceFlagsArgs<'a>;
pub type ComponentBoundaryRootTraceFlagsCleanConfig = ComponentBoundaryRootTraceFlagsConfig;
pub type ComponentBoundaryRootTraceFlagsCleanReport = ComponentBoundaryRootTraceFlagsReport;
pub type ComponentBoundaryRootTraceFlagsCleanScratch = ComponentBoundaryRootTraceFlagsScratch;

pub struct ComponentBoundaryRootTraceFlagsCleaner {
    preparer: ComponentBoundaryRootTraceFlagsPreparer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentBoundaryActiveExtremaQuadCandidate {
    pub root: usize,
    pub quad: ContourExtremaQuad,
    pub append_sliver_variants: bool,
}

#[derive(Debug)]
pub struct ComponentBoundaryActiveExtremaQuadEmitArgs<'a> {
    pub roots: &'a [usize],
    pub active_roots: &'a [u8],
    pub hull_roots: &'a [u8],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub active_extrema_quads: &'a [ComponentBoundaryExtremaQuad],
    pub dst: &'a mut Vec<ComponentBoundaryActiveExtremaQuadCandidate>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryActiveExtremaQuadEmitConfig {
    pub active_bbox_only: bool,
    pub bbox_active_extrema: bool,
    pub hull_extrema: bool,
    pub append_active_geom_alternates: bool,
    pub filter_basic: bool,
    pub bbox_gate: ComponentBoundaryBboxActiveExtremaGateConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryActiveExtremaQuadEmitReport {
    pub visited_roots: usize,
    pub skipped_roots: usize,
    pub emitted_quads: usize,
    pub emitted_alternates: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryActiveExtremaQuadEmitScratch {
    bbox_gate: ComponentBoundaryBboxActiveExtremaGateScratch,
}

pub struct ComponentBoundaryActiveExtremaQuadEmitter {
    config: ComponentBoundaryActiveExtremaQuadEmitConfig,
}

pub type ComponentBoundaryActiveExtremaQuadEmitCleanArgs<'a> =
    ComponentBoundaryActiveExtremaQuadEmitArgs<'a>;
pub type ComponentBoundaryActiveExtremaQuadEmitCleanConfig =
    ComponentBoundaryActiveExtremaQuadEmitConfig;
pub type ComponentBoundaryActiveExtremaQuadEmitCleanReport =
    ComponentBoundaryActiveExtremaQuadEmitReport;
pub type ComponentBoundaryActiveExtremaQuadEmitCleanScratch =
    ComponentBoundaryActiveExtremaQuadEmitScratch;

pub struct ComponentBoundaryActiveExtremaQuadEmitCleaner {
    emitter: ComponentBoundaryActiveExtremaQuadEmitter,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxActiveExtremaGateConfig {
    pub force_bbox_active_extrema: bool,
    pub active_min_area: usize,
    pub active_max_area: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxActiveExtremaGateArgs {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxActiveExtremaGateReport {
    pub passed: bool,
    pub rejected_empty_forced_range: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryBboxActiveExtremaGateScratch {
    area_range: HalfOpenBoxAreaRangeGateCleanScratch,
}

pub struct ComponentBoundaryBboxActiveExtremaGate {
    config: ComponentBoundaryBboxActiveExtremaGateConfig,
}

pub type ComponentBoundaryBboxActiveExtremaGateCleanArgs =
    ComponentBoundaryBboxActiveExtremaGateArgs;
pub type ComponentBoundaryBboxActiveExtremaGateCleanConfig =
    ComponentBoundaryBboxActiveExtremaGateConfig;
pub type ComponentBoundaryBboxActiveExtremaGateCleanReport =
    ComponentBoundaryBboxActiveExtremaGateReport;
pub type ComponentBoundaryBboxActiveExtremaGateCleanScratch =
    ComponentBoundaryBboxActiveExtremaGateScratch;

pub struct ComponentBoundaryBboxActiveExtremaGateCleaner {
    gate: ComponentBoundaryBboxActiveExtremaGate,
}

#[derive(Debug)]
pub struct ComponentBoundaryQuadBufferPrepareArgs<'a, Q> {
    pub target_quad_count: usize,
    pub quads: &'a mut Vec<Q>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryQuadBufferPrepareConfig {
    pub clear: bool,
    pub reserve_for_target: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryQuadBufferPrepareReport {
    pub target_quad_count: usize,
    pub cleared: bool,
    pub reserved: bool,
    pub capacity_after: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryQuadBufferPrepareScratch;

pub struct ComponentBoundaryQuadBufferPreparer {
    config: ComponentBoundaryQuadBufferPrepareConfig,
}

pub type ComponentBoundaryQuadBufferPrepareCleanArgs<'a, Q> =
    ComponentBoundaryQuadBufferPrepareArgs<'a, Q>;
pub type ComponentBoundaryQuadBufferPrepareCleanConfig = ComponentBoundaryQuadBufferPrepareConfig;
pub type ComponentBoundaryQuadBufferPrepareCleanReport = ComponentBoundaryQuadBufferPrepareReport;
pub type ComponentBoundaryQuadBufferPrepareCleanScratch = ComponentBoundaryQuadBufferPrepareScratch;

pub struct ComponentBoundaryQuadBufferPrepareCleaner {
    preparer: ComponentBoundaryQuadBufferPreparer,
}

#[derive(Debug)]
pub struct BoundaryExtremaSlotQuadBatchAppendArgs<'a, T> {
    pub roots: &'a [usize],
    pub active_roots: Option<&'a [u8]>,
    pub skip_roots: Option<&'a [u8]>,
    pub min_sum_point: &'a [PointI],
    pub max_sum_point: &'a [PointI],
    pub min_diff_point: &'a [PointI],
    pub max_diff_point: &'a [PointI],
    pub points_seen: &'a [usize],
    pub quads: &'a mut Vec<ComponentBoundaryExtremaQuad>,
    pub items: &'a mut Vec<T>,
}

pub type BoundaryExtremaSlotQuadBatchAppendCleanArgs<'a, T> =
    BoundaryExtremaSlotQuadBatchAppendArgs<'a, T>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotQuadBatchAppendConfig {
    pub target_quad_count: usize,
    pub clear_quads: bool,
    pub reserve_quads_for_target: bool,
    pub filter_basic: bool,
    pub reserve_items_for_source: bool,
}

pub type BoundaryExtremaSlotQuadBatchAppendCleanConfig = BoundaryExtremaSlotQuadBatchAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotQuadBatchAppendReport {
    pub prepare: ComponentBoundaryQuadBufferPrepareReport,
    pub batch: BoundaryExtremaSlotQuadBatchReport,
    pub append: ComponentBoundaryExtremaQuadItemsAppendReport,
}

pub type BoundaryExtremaSlotQuadBatchAppendCleanReport = BoundaryExtremaSlotQuadBatchAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotQuadBatchAppendScratch {
    prepare: ComponentBoundaryQuadBufferPrepareScratch,
    batch: BoundaryExtremaSlotQuadBatchScratch,
    append: ComponentBoundaryExtremaQuadItemsAppendScratch,
}

pub type BoundaryExtremaSlotQuadBatchAppendCleanScratch = BoundaryExtremaSlotQuadBatchAppendScratch;

pub struct BoundaryExtremaSlotQuadBatchAppender {
    config: BoundaryExtremaSlotQuadBatchAppendConfig,
}

pub struct BoundaryExtremaSlotQuadBatchAppendCleaner {
    appender: BoundaryExtremaSlotQuadBatchAppender,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHybridSubcomponentPartitionConfig {
    pub min_bbox_area: usize,
    pub min_side: usize,
    pub max_density_x1000: usize,
}

#[derive(Debug)]
pub struct ComponentBoundaryHybridSubcomponentPartitionArgs<'a> {
    pub roots: &'a [usize],
    pub active_roots: &'a mut [u8],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryHybridSubcomponentPartitionReport {
    pub visited_roots: usize,
    pub slot_roots: usize,
    pub subcomponent_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryHybridSubcomponentPartitionScratch;

pub struct ComponentBoundaryHybridSubcomponentPartitioner {
    config: ComponentBoundaryHybridSubcomponentPartitionConfig,
}

pub type ComponentBoundaryHybridSubcomponentPartitionCleanArgs<'a> =
    ComponentBoundaryHybridSubcomponentPartitionArgs<'a>;
pub type ComponentBoundaryHybridSubcomponentPartitionCleanConfig =
    ComponentBoundaryHybridSubcomponentPartitionConfig;
pub type ComponentBoundaryHybridSubcomponentPartitionCleanReport =
    ComponentBoundaryHybridSubcomponentPartitionReport;
pub type ComponentBoundaryHybridSubcomponentPartitionCleanScratch =
    ComponentBoundaryHybridSubcomponentPartitionScratch;

pub struct ComponentBoundaryHybridSubcomponentPartitionCleaner {
    partitioner: ComponentBoundaryHybridSubcomponentPartitioner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaRootFilterConfig {
    pub min_bbox_area: usize,
    pub min_side: usize,
    pub min_points_seen: usize,
    pub require_roi_intersection: bool,
}

impl Default for ComponentBoundaryExtremaRootFilterConfig {
    fn default() -> Self {
        Self {
            min_bbox_area: 0,
            min_side: 0,
            min_points_seen: 4,
            require_roi_intersection: false,
        }
    }
}

#[derive(Debug)]
pub struct ComponentBoundaryExtremaRootFilterArgs<'a> {
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub points_seen: &'a [usize],
    pub rois: &'a [HalfOpenBoxU],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaRootFilterReport {
    pub visited_labels: usize,
    pub selected_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryExtremaRootFilterScratch;

pub struct ComponentBoundaryExtremaRootFilter {
    config: ComponentBoundaryExtremaRootFilterConfig,
}

pub type ComponentBoundaryExtremaRootFilterCleanArgs<'a> =
    ComponentBoundaryExtremaRootFilterArgs<'a>;
pub type ComponentBoundaryExtremaRootFilterCleanConfig = ComponentBoundaryExtremaRootFilterConfig;
pub type ComponentBoundaryExtremaRootFilterCleanReport = ComponentBoundaryExtremaRootFilterReport;
pub type ComponentBoundaryExtremaRootFilterCleanScratch = ComponentBoundaryExtremaRootFilterScratch;

pub struct ComponentBoundaryExtremaRootFilterCleaner {
    filter: ComponentBoundaryExtremaRootFilter,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootRegisterConfig {
    pub reset_root_chain: bool,
}

#[derive(Debug)]
pub struct ComponentBoundaryRootRegisterArgs<'a> {
    pub root: usize,
    pub label_count: usize,
    pub no_run: usize,
    pub touched_roots: &'a mut Vec<usize>,
    pub seen_roots: &'a mut [u8],
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub root_run_heads: Option<&'a mut [usize]>,
    pub root_run_tails: Option<&'a mut [usize]>,
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootRegisterReport {
    pub inserted: bool,
    pub skipped: bool,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryRootRegisterScratch;

pub struct ComponentBoundaryRootRegistrar {
    config: ComponentBoundaryRootRegisterConfig,
}

pub type ComponentBoundaryRootRegisterCleanArgs<'a> = ComponentBoundaryRootRegisterArgs<'a>;
pub type ComponentBoundaryRootRegisterCleanConfig = ComponentBoundaryRootRegisterConfig;
pub type ComponentBoundaryRootRegisterCleanReport = ComponentBoundaryRootRegisterReport;
pub type ComponentBoundaryRootRegisterCleanScratch = ComponentBoundaryRootRegisterScratch;

pub struct ComponentBoundaryRootRegisterCleaner {
    registrar: ComponentBoundaryRootRegistrar,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootBoundsRegisterConfig {
    pub reset_root_chain: bool,
}

#[derive(Debug)]
pub struct ComponentBoundaryRootBoundsRegisterArgs<'a> {
    pub bounds: &'a [ComponentRunRootBounds],
    pub label_count: usize,
    pub no_run: usize,
    pub touched_roots: &'a mut Vec<usize>,
    pub seen_roots: &'a mut [u8],
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub root_run_heads: Option<&'a mut [usize]>,
    pub root_run_tails: Option<&'a mut [usize]>,
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryRootBoundsRegisterReport {
    pub visited_bounds: usize,
    pub inserted_roots: usize,
    pub merged_roots: usize,
    pub skipped_roots: usize,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryRootBoundsRegisterScratch {
    register: ComponentBoundaryRootRegisterScratch,
}

pub struct ComponentBoundaryRootBoundsRegistrar {
    config: ComponentBoundaryRootBoundsRegisterConfig,
}

pub type ComponentBoundaryRootBoundsRegisterCleanArgs<'a> =
    ComponentBoundaryRootBoundsRegisterArgs<'a>;
pub type ComponentBoundaryRootBoundsRegisterCleanConfig = ComponentBoundaryRootBoundsRegisterConfig;
pub type ComponentBoundaryRootBoundsRegisterCleanReport = ComponentBoundaryRootBoundsRegisterReport;
pub type ComponentBoundaryRootBoundsRegisterCleanScratch =
    ComponentBoundaryRootBoundsRegisterScratch;

pub struct ComponentBoundaryRootBoundsRegisterCleaner {
    registrar: ComponentBoundaryRootBoundsRegistrar,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComponentRunBoundaryExtremaSelectConfig {
    pub roots: ComponentBoundaryRootSelectConfig,
    pub support_gate: Option<ComponentSupportGateConfig>,
}

#[derive(Debug)]
pub struct ComponentRunBoundaryExtremaSelectArgs<'a, R> {
    pub runs: &'a [R],
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub roots: Option<&'a [usize]>,
    pub required_roots: Option<&'a [u8]>,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaSelectReport {
    pub selected_roots: usize,
    pub active_roots: usize,
    pub support_rejected_roots: usize,
    pub visited_runs: usize,
    pub updated_runs: usize,
    pub quads: usize,
}

#[derive(Debug, Default)]
pub struct ComponentRunBoundaryExtremaSelectScratch {
    root_select: ComponentBoundaryRootSelectScratch,
    selected_roots: Vec<ComponentBoundaryRoot>,
    active_roots: Vec<u8>,
    support_bits: Vec<u8>,
    support_mark: TraceComponentRunSupportBitsMarkScratch,
    support_gate: ComponentSupportGateScratch,
    extrema: ComponentRunEntryBoundaryExtremaBatchScratch,
}

pub struct ComponentRunBoundaryExtremaSelector {
    config: ComponentRunBoundaryExtremaSelectConfig,
}

pub type ComponentRunBoundaryExtremaSelectCleanArgs<'a, R> =
    ComponentRunBoundaryExtremaSelectArgs<'a, R>;
pub type ComponentRunBoundaryExtremaSelectCleanConfig = ComponentRunBoundaryExtremaSelectConfig;
pub type ComponentRunBoundaryExtremaSelectCleanReport = ComponentRunBoundaryExtremaSelectReport;
pub type ComponentRunBoundaryExtremaSelectCleanScratch = ComponentRunBoundaryExtremaSelectScratch;

pub struct ComponentRunBoundaryExtremaSelectCleaner {
    config: ComponentRunBoundaryExtremaSelectCleanConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunSubcomponentBboxSweepConfig {
    pub min_bbox_area: usize,
    pub min_side: usize,
}

impl Default for ComponentRunSubcomponentBboxSweepConfig {
    fn default() -> Self {
        Self {
            min_bbox_area: 1024,
            min_side: 4,
        }
    }
}

#[derive(Debug)]
pub struct ComponentRunSubcomponentBboxSweepArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSubcomponentBboxSweepReport {
    pub selected_roots: usize,
    pub visited_runs: usize,
    pub updated_runs: usize,
    pub quads: usize,
}

#[derive(Debug, Default)]
pub struct ComponentRunSubcomponentBboxSweepScratch {
    selected_roots: Vec<usize>,
    active_roots: Vec<usize>,
    min_sum: Vec<i32>,
    max_sum: Vec<i32>,
    min_diff: Vec<i32>,
    max_diff: Vec<i32>,
    min_sum_point: Vec<PointI>,
    max_sum_point: Vec<PointI>,
    min_diff_point: Vec<PointI>,
    max_diff_point: Vec<PointI>,
    points_seen: Vec<usize>,
    run_heads: Vec<usize>,
    run_tails: Vec<usize>,
    span_counts: Vec<usize>,
    run_next: Vec<usize>,
    row_spans: Vec<crate::HullRowSpanRecord>,
    run_append: BoundaryExtremaHullRowSpanRunAppendCleanScratch,
}

pub struct ComponentRunSubcomponentBboxSweepFinder {
    config: ComponentRunSubcomponentBboxSweepConfig,
}

pub type ComponentRunSubcomponentBboxSweepCleanArgs<'a, R> =
    ComponentRunSubcomponentBboxSweepArgs<'a, R>;
pub type ComponentRunSubcomponentBboxSweepCleanConfig = ComponentRunSubcomponentBboxSweepConfig;
pub type ComponentRunSubcomponentBboxSweepCleanReport = ComponentRunSubcomponentBboxSweepReport;
pub type ComponentRunSubcomponentBboxSweepCleanScratch = ComponentRunSubcomponentBboxSweepScratch;

pub struct ComponentRunSubcomponentBboxSweepCleaner {
    finder: ComponentRunSubcomponentBboxSweepFinder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunSubcomponentBoundaryExtremaBuildConfig {
    pub touching_merges: bool,
}

impl Default for ComponentRunSubcomponentBoundaryExtremaBuildConfig {
    fn default() -> Self {
        Self {
            touching_merges: true,
        }
    }
}

#[derive(Debug)]
pub struct ComponentRunSubcomponentBoundaryExtremaBuildArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub source_parent: &'a [usize],
    pub source_labels_rooted: bool,
    pub active_source_roots: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub min_sum: &'a mut Vec<i32>,
    pub max_sum: &'a mut Vec<i32>,
    pub min_diff: &'a mut Vec<i32>,
    pub max_diff: &'a mut Vec<i32>,
    pub min_sum_point: &'a mut Vec<PointI>,
    pub max_sum_point: &'a mut Vec<PointI>,
    pub min_diff_point: &'a mut Vec<PointI>,
    pub max_diff_point: &'a mut Vec<PointI>,
    pub points_seen: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSubcomponentBoundaryExtremaBuildReport {
    pub visited_runs: usize,
    pub accepted_runs: usize,
    pub appended_runs: usize,
    pub extrema_updates: usize,
    pub merged_slots: usize,
    pub components: usize,
}

#[derive(Debug, Default)]
pub struct ComponentRunSubcomponentBoundaryExtremaBuildScratch {
    previous_runs: Vec<ComponentRowRunRecord>,
    current_runs: Vec<ComponentRowRunRecord>,
    row_append: ComponentRowRunOnlineBoundsAppendScratch,
    label_resolve: TraceComponentLabelResolveCleanScratch,
    extrema_update: ClippedBoundaryExtremaRunUpdateScratch,
    slot_merge: BoundaryExtremaSlotMergeScratch,
}

pub struct ComponentRunSubcomponentBoundaryExtremaBuilder {
    config: ComponentRunSubcomponentBoundaryExtremaBuildConfig,
}

pub type ComponentRunSubcomponentBoundaryExtremaBuildCleanArgs<'a, R> =
    ComponentRunSubcomponentBoundaryExtremaBuildArgs<'a, R>;
pub type ComponentRunSubcomponentBoundaryExtremaBuildCleanConfig =
    ComponentRunSubcomponentBoundaryExtremaBuildConfig;
pub type ComponentRunSubcomponentBoundaryExtremaBuildCleanReport =
    ComponentRunSubcomponentBoundaryExtremaBuildReport;
pub type ComponentRunSubcomponentBoundaryExtremaBuildCleanScratch =
    ComponentRunSubcomponentBoundaryExtremaBuildScratch;

pub struct ComponentRunSubcomponentBoundaryExtremaBuildCleaner {
    builder: ComponentRunSubcomponentBoundaryExtremaBuilder,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaSlotRebuildConfig;

#[derive(Debug)]
pub struct ComponentRunBoundaryExtremaSlotRebuildArgs<'a, R> {
    pub runs: &'a [R],
    pub parent: &'a [usize],
    pub labels_rooted: bool,
    pub active_roots: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaSlotRebuildReport {
    pub active_roots: usize,
    pub visited_runs: usize,
    pub updated_runs: usize,
    pub skipped_runs: usize,
}

#[derive(Debug, Default)]
pub struct ComponentRunBoundaryExtremaSlotRebuildScratch {
    label_resolve: TraceComponentLabelResolveCleanScratch,
    extrema_update: ClippedBoundaryExtremaRunUpdateScratch,
}

pub struct ComponentRunBoundaryExtremaSlotRebuilder {
    config: ComponentRunBoundaryExtremaSlotRebuildConfig,
}

pub type ComponentRunBoundaryExtremaSlotRebuildCleanArgs<'a, R> =
    ComponentRunBoundaryExtremaSlotRebuildArgs<'a, R>;
pub type ComponentRunBoundaryExtremaSlotRebuildCleanConfig =
    ComponentRunBoundaryExtremaSlotRebuildConfig;
pub type ComponentRunBoundaryExtremaSlotRebuildCleanReport =
    ComponentRunBoundaryExtremaSlotRebuildReport;
pub type ComponentRunBoundaryExtremaSlotRebuildCleanScratch =
    ComponentRunBoundaryExtremaSlotRebuildScratch;

pub struct ComponentRunBoundaryExtremaSlotRebuildCleaner {
    rebuilder: ComponentRunBoundaryExtremaSlotRebuilder,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaRebuildMaybeConfig;

#[derive(Debug)]
pub struct ComponentBoundaryExtremaRebuildMaybeArgs<'a, R, S> {
    pub rebuild: bool,
    pub labels: usize,
    pub geometry_ready: bool,
    pub roots: &'a [usize],
    pub no_span: usize,
    pub run_heads: &'a [usize],
    pub run_next: &'a [usize],
    pub row_spans: &'a [S],
    pub runs: &'a [R],
    pub parent: &'a [usize],
    pub labels_rooted: bool,
    pub active_roots: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComponentBoundaryExtremaRebuildSource {
    #[default]
    None,
    HullSpans,
    Runs,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaRebuildMaybeReport {
    pub rebuilt: bool,
    pub source: ComponentBoundaryExtremaRebuildSource,
    pub hull_span_report: Option<HullRowSpanChainBoundaryExtremaRebuildReport>,
    pub run_report: Option<ComponentRunBoundaryExtremaSlotRebuildReport>,
}

#[derive(Debug, Default)]
pub struct ComponentBoundaryExtremaRebuildMaybeScratch {
    hull_spans: HullRowSpanChainBoundaryExtremaRebuildScratch,
    runs: ComponentRunBoundaryExtremaSlotRebuildScratch,
}

pub struct ComponentBoundaryExtremaRebuildMaybeCleaner {
    config: ComponentBoundaryExtremaRebuildMaybeConfig,
}

pub type ComponentBoundaryExtremaRebuildMaybeCleanArgs<'a, R, S> =
    ComponentBoundaryExtremaRebuildMaybeArgs<'a, R, S>;
pub type ComponentBoundaryExtremaRebuildMaybeCleanConfig =
    ComponentBoundaryExtremaRebuildMaybeConfig;
pub type ComponentBoundaryExtremaRebuildMaybeCleanReport =
    ComponentBoundaryExtremaRebuildMaybeReport;
pub type ComponentBoundaryExtremaRebuildMaybeCleanScratch =
    ComponentBoundaryExtremaRebuildMaybeScratch;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaHullSpanAppendConfig;

#[derive(Debug)]
pub struct ComponentRunBoundaryExtremaHullSpanAppendArgs<'a, R, S> {
    pub runs: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaHullSpanAppendReport {
    pub visited_runs: usize,
    pub appended_runs: usize,
    pub extrema_updates: usize,
    pub hull_spans: usize,
}

#[derive(Debug, Default)]
pub struct ComponentRunBoundaryExtremaHullSpanAppendScratch {
    append: BoundaryExtremaHullRowSpanAppendCleanScratch,
}

pub struct ComponentRunBoundaryExtremaHullSpanAppender {
    config: ComponentRunBoundaryExtremaHullSpanAppendConfig,
}

pub type ComponentRunBoundaryExtremaHullSpanAppendCleanArgs<'a, R, S> =
    ComponentRunBoundaryExtremaHullSpanAppendArgs<'a, R, S>;
pub type ComponentRunBoundaryExtremaHullSpanAppendCleanConfig =
    ComponentRunBoundaryExtremaHullSpanAppendConfig;
pub type ComponentRunBoundaryExtremaHullSpanAppendCleanReport =
    ComponentRunBoundaryExtremaHullSpanAppendReport;
pub type ComponentRunBoundaryExtremaHullSpanAppendCleanScratch =
    ComponentRunBoundaryExtremaHullSpanAppendScratch;

pub struct ComponentRunBoundaryExtremaHullSpanAppendCleaner {
    appender: ComponentRunBoundaryExtremaHullSpanAppender,
}

impl ComponentRunSubcomponentBboxSweepFinder {
    pub fn new(config: ComponentRunSubcomponentBboxSweepConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunSubcomponentBboxSweepConfig {
        self.config
    }

    pub fn find_into<R>(
        &self,
        args: ComponentRunSubcomponentBboxSweepArgs<'_, R>,
        scratch: &mut ComponentRunSubcomponentBboxSweepScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> EidosResult<ComponentRunSubcomponentBboxSweepReport>
    where
        R: ComponentRunSpanEntry,
    {
        dst.clear();
        scratch.selected_roots.clear();
        if args.rois.is_empty()
            || args.parent.is_empty()
            || args.row_offsets.len() < args.frame_height.saturating_add(1)
        {
            return Ok(ComponentRunSubcomponentBboxSweepReport::default());
        }

        let labels = args
            .parent
            .len()
            .min(args.x0.len())
            .min(args.y0.len())
            .min(args.x1.len())
            .min(args.y1.len())
            .min(args.pixels.len());
        if labels == 0 {
            return Ok(ComponentRunSubcomponentBboxSweepReport::default());
        }

        scratch.min_sum.resize(labels, i32::MAX);
        scratch.max_sum.resize(labels, i32::MIN);
        scratch.min_diff.resize(labels, i32::MAX);
        scratch.max_diff.resize(labels, i32::MIN);
        scratch.min_sum_point.resize(labels, PointI { x: 0, y: 0 });
        scratch.max_sum_point.resize(labels, PointI { x: 0, y: 0 });
        scratch.min_diff_point.resize(labels, PointI { x: 0, y: 0 });
        scratch.max_diff_point.resize(labels, PointI { x: 0, y: 0 });
        scratch.points_seen.resize(labels, 0);
        scratch.run_heads.resize(labels, usize::MAX);
        scratch.run_tails.resize(labels, usize::MAX);
        scratch.span_counts.resize(labels, 0);
        scratch.run_heads[..labels].fill(usize::MAX);
        scratch.run_tails[..labels].fill(usize::MAX);
        scratch.span_counts[..labels].fill(0);
        scratch.run_next.clear();
        scratch.row_spans.clear();

        for label in 0..labels {
            if args.parent[label] != label || args.pixels[label] == 0 {
                continue;
            }
            let width = args.x1[label].saturating_sub(args.x0[label]);
            let height = args.y1[label].saturating_sub(args.y0[label]);
            if width < self.config.min_side || height < self.config.min_side {
                continue;
            }
            if width.saturating_mul(height) < self.config.min_bbox_area {
                continue;
            }
            let bbox = HalfOpenBoxU {
                x0: args.x0[label],
                y0: args.y0[label],
                x1: args.x1[label],
                y1: args.y1[label],
            };
            if !args
                .rois
                .iter()
                .copied()
                .any(|roi| roi.intersection_area(bbox) > 0)
            {
                continue;
            }
            reset_boundary_extrema_slot_vector_root(
                label,
                &mut scratch.min_sum,
                &mut scratch.max_sum,
                &mut scratch.min_diff,
                &mut scratch.max_diff,
                &mut scratch.min_sum_point,
                &mut scratch.max_sum_point,
                &mut scratch.min_diff_point,
                &mut scratch.max_diff_point,
                &mut scratch.points_seen,
            );
            scratch.selected_roots.push(label);
        }

        if scratch.selected_roots.is_empty() {
            return Ok(ComponentRunSubcomponentBboxSweepReport::default());
        }

        let mut visited_runs = 0usize;
        let mut updated_runs = 0usize;
        for y in 0..args.frame_height {
            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());
            if row_start >= row_end {
                continue;
            }

            scratch.active_roots.clear();
            for label in scratch.selected_roots.iter().copied() {
                if args.y0[label] <= y && y < args.y1[label] {
                    scratch.active_roots.push(label);
                }
            }
            if scratch.active_roots.is_empty() {
                continue;
            }
            scratch
                .active_roots
                .sort_unstable_by_key(|label| args.x0[*label]);

            for run_index in row_start..row_end {
                visited_runs += 1;
                let run = args.runs[run_index];
                let run_x0 = run.component_x0().min(args.frame_width);
                let run_x1 = run.component_x1().min(args.frame_width);
                if run_x0 >= run_x1 {
                    continue;
                }

                for label in scratch.active_roots.iter().copied() {
                    let bbox_x0 = args.x0[label].min(args.frame_width);
                    if bbox_x0 >= run_x1 {
                        break;
                    }
                    let bbox_x1 = args.x1[label].min(args.frame_width);
                    if bbox_x1 <= run_x0 {
                        continue;
                    }
                    let x0 = run_x0.max(bbox_x0);
                    let x1 = run_x1.min(bbox_x1);
                    append_boundary_extrema_run_to_slot_vectors(
                        label,
                        y,
                        x0,
                        x1,
                        args.frame_height,
                        &mut scratch.min_sum,
                        &mut scratch.max_sum,
                        &mut scratch.min_diff,
                        &mut scratch.max_diff,
                        &mut scratch.min_sum_point,
                        &mut scratch.max_sum_point,
                        &mut scratch.min_diff_point,
                        &mut scratch.max_diff_point,
                        &mut scratch.points_seen,
                        &mut scratch.run_heads,
                        &mut scratch.run_tails,
                        &mut scratch.span_counts,
                        &mut scratch.run_next,
                        &mut scratch.row_spans,
                        &mut scratch.run_append,
                    );
                    updated_runs += 1;
                }
            }
        }

        dst.reserve(scratch.selected_roots.len());
        for label in scratch.selected_roots.iter().copied() {
            if let Some(quad) = boundary_extrema_quad_from_slot_vectors(
                label,
                &scratch.min_sum,
                &scratch.max_sum,
                &scratch.min_diff,
                &scratch.max_diff,
                &scratch.min_sum_point,
                &scratch.max_sum_point,
                &scratch.min_diff_point,
                &scratch.max_diff_point,
                &scratch.points_seen,
            ) {
                dst.push(ComponentBoundaryExtremaQuad { root: label, quad });
            }
        }

        Ok(ComponentRunSubcomponentBboxSweepReport {
            selected_roots: scratch.selected_roots.len(),
            visited_runs,
            updated_runs,
            quads: dst.len(),
        })
    }
}

impl Default for ComponentRunSubcomponentBboxSweepFinder {
    fn default() -> Self {
        Self::new(ComponentRunSubcomponentBboxSweepConfig::default())
    }
}

impl ComponentRunSubcomponentBboxSweepCleaner {
    pub fn new(config: ComponentRunSubcomponentBboxSweepCleanConfig) -> Self {
        Self {
            finder: ComponentRunSubcomponentBboxSweepFinder::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunSubcomponentBboxSweepCleanConfig {
        self.finder.config()
    }

    pub fn find_into<R>(
        &self,
        args: ComponentRunSubcomponentBboxSweepCleanArgs<'_, R>,
        scratch: &mut ComponentRunSubcomponentBboxSweepCleanScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> EidosResult<ComponentRunSubcomponentBboxSweepCleanReport>
    where
        R: ComponentRunSpanEntry,
    {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for ComponentRunSubcomponentBboxSweepCleaner {
    fn default() -> Self {
        Self::new(ComponentRunSubcomponentBboxSweepCleanConfig::default())
    }
}

impl ComponentBoundaryRootSelector {
    pub fn new(config: ComponentBoundaryRootSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootSelectConfig {
        self.config
    }

    pub fn select_into(
        &self,
        args: ComponentBoundaryRootSelectArgs<'_>,
        scratch: &mut ComponentBoundaryRootSelectScratch,
        dst: &mut Vec<ComponentBoundaryRoot>,
    ) -> ComponentBoundaryRootSelectReport {
        dst.clear();
        let labels = args
            .parent
            .len()
            .min(args.x0.len())
            .min(args.y0.len())
            .min(args.x1.len())
            .min(args.y1.len())
            .min(args.pixels.len());
        if labels == 0 {
            return ComponentBoundaryRootSelectReport::default();
        }

        let full_frame = if self.config.require_roi_intersection {
            eidos_geometry::half_open_boxes_cover_full_frame(
                args.rois,
                args.frame_width,
                args.frame_height,
            )
        } else {
            true
        };

        let root_count = args.roots.map_or(labels, <[usize]>::len);
        let mut visited_count = 0usize;
        let mut active_count = 0usize;
        let mut hull_candidate_count = 0usize;
        for root_index in 0..root_count {
            let root = args.roots.map_or(root_index, |roots| roots[root_index]);
            if root >= labels {
                continue;
            }
            if let Some(required_roots) = args.required_roots
                && required_roots.get(root).copied().unwrap_or(0) == 0
            {
                continue;
            }
            if args.parent[root] != root || args.pixels[root] == 0 {
                continue;
            }
            visited_count = visited_count.saturating_add(1);

            let bbox = HalfOpenBoxU {
                x0: args.x0[root].min(args.frame_width),
                y0: args.y0[root].min(args.frame_height),
                x1: args.x1[root].min(args.frame_width),
                y1: args.y1[root].min(args.frame_height),
            };
            let width = bbox.x1.saturating_sub(bbox.x0);
            let height = bbox.y1.saturating_sub(bbox.y0);
            let bbox_area = width.saturating_mul(height);
            if width == 0 || height == 0 {
                continue;
            }
            if !full_frame
                && !args
                    .rois
                    .iter()
                    .copied()
                    .any(|roi| roi.intersection_area(bbox) > 0)
            {
                continue;
            }

            let active = bbox_area >= self.config.min_bbox_area
                && width.min(height) >= self.config.min_side
                && self.prefilter_passes(args.pixels[root], bbox_area, width, height, scratch);
            let hull_candidate = self.hull_candidate_passes(
                bbox,
                bbox_area,
                args.frame_width,
                args.frame_height,
                scratch,
            );
            if !active && !hull_candidate {
                continue;
            }
            active_count += usize::from(active);
            hull_candidate_count += usize::from(hull_candidate);
            dst.push(ComponentBoundaryRoot {
                root,
                bbox,
                bbox_area,
                pixels: args.pixels[root],
                active,
                hull_candidate,
            });
        }

        ComponentBoundaryRootSelectReport {
            visited_count,
            output_count: dst.len(),
            active_count,
            hull_candidate_count,
        }
    }

    fn prefilter_passes(
        &self,
        area: usize,
        bbox_area: usize,
        width: usize,
        height: usize,
        scratch: &mut ComponentBoundaryRootSelectScratch,
    ) -> bool {
        let Some(config) = self.config.prefilter else {
            return true;
        };
        ComponentNoisePrefilter::new(config)
            .apply(
                ComponentNoisePrefilterArgs {
                    area,
                    bbox_area,
                    width,
                    height,
                },
                &mut scratch.prefilter,
            )
            .passes
    }

    fn hull_candidate_passes(
        &self,
        bbox: HalfOpenBoxU,
        bbox_area: usize,
        frame_width: usize,
        frame_height: usize,
        scratch: &mut ComponentBoundaryRootSelectScratch,
    ) -> bool {
        let Some(config) = self.config.hull_gate else {
            return false;
        };
        HullDpUnionBboxGate::new(config)
            .evaluate(
                HullDpUnionBboxGateArgs {
                    bbox,
                    bbox_area,
                    frame_width,
                    frame_height,
                },
                &mut scratch.hull_gate,
            )
            .passes
    }
}

impl ComponentBoundaryRootRoleClassifier {
    pub fn new(config: ComponentBoundaryRootRoleClassifyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootRoleClassifyConfig {
        self.config
    }

    pub fn classify_into(
        &self,
        args: ComponentBoundaryRootRoleClassifyArgs<'_>,
        scratch: &mut ComponentBoundaryRootRoleClassifyScratch,
        active_roots: &mut [u8],
        hull_roots: &mut [u8],
        dst: &mut Vec<ComponentBoundaryRoot>,
    ) -> ComponentBoundaryRootRoleClassifyReport {
        dst.clear();
        let labels = args
            .parent
            .len()
            .min(args.x0.len())
            .min(args.y0.len())
            .min(args.x1.len())
            .min(args.y1.len())
            .min(args.pixels.len())
            .min(active_roots.len())
            .min(hull_roots.len());
        if labels == 0 {
            return ComponentBoundaryRootRoleClassifyReport::default();
        }

        let full_frame = if self.config.require_roi_intersection {
            eidos_geometry::half_open_boxes_cover_full_frame(
                args.rois,
                args.frame_width,
                args.frame_height,
            )
        } else {
            true
        };

        let root_count = args.roots.map_or(labels, <[usize]>::len);
        let mut visited_count = 0usize;
        let mut active_count = 0usize;
        let mut hull_count = 0usize;
        let mut roi_rejected_count = 0usize;
        for root_index in 0..root_count {
            let root = args.roots.map_or(root_index, |roots| roots[root_index]);
            if root >= labels {
                continue;
            }
            if let Some(required_roots) = args.required_roots
                && required_roots.get(root).copied().unwrap_or(0) == 0
            {
                continue;
            }
            active_roots[root] = 0;
            hull_roots[root] = 0;
            if args.parent[root] != root || args.pixels[root] == 0 {
                continue;
            }
            visited_count = visited_count.saturating_add(1);

            let bbox = HalfOpenBoxU {
                x0: args.x0[root].min(args.frame_width),
                y0: args.y0[root].min(args.frame_height),
                x1: args.x1[root].min(args.frame_width),
                y1: args.y1[root].min(args.frame_height),
            };
            let width = bbox.x1.saturating_sub(bbox.x0);
            let height = bbox.y1.saturating_sub(bbox.y0);
            let bbox_area = width.saturating_mul(height);
            if width == 0 || height == 0 {
                continue;
            }
            if !full_frame
                && !args
                    .rois
                    .iter()
                    .copied()
                    .any(|roi| roi.intersection_area(bbox) > 0)
            {
                roi_rejected_count = roi_rejected_count.saturating_add(1);
                continue;
            }

            let active = self.active_passes(args.pixels[root], bbox_area, width, height, scratch);
            let hull_candidate = self.hull_passes(
                args.pixels[root],
                bbox,
                bbox_area,
                width,
                height,
                args.frame_width,
                args.frame_height,
                scratch,
            );
            active_roots[root] = u8::from(active);
            hull_roots[root] = u8::from(hull_candidate);
            active_count += usize::from(active);
            hull_count += usize::from(hull_candidate);
            if active || hull_candidate {
                dst.push(ComponentBoundaryRoot {
                    root,
                    bbox,
                    bbox_area,
                    pixels: args.pixels[root],
                    active,
                    hull_candidate,
                });
            }
        }

        ComponentBoundaryRootRoleClassifyReport {
            visited_count,
            output_count: dst.len(),
            active_count,
            hull_count,
            roi_rejected_count,
        }
    }

    fn active_passes(
        &self,
        area: usize,
        bbox_area: usize,
        width: usize,
        height: usize,
        scratch: &mut ComponentBoundaryRootRoleClassifyScratch,
    ) -> bool {
        if !self.config.active_enabled {
            return false;
        }
        if bbox_area < self.config.active_min_bbox_area {
            return false;
        }
        if self.config.active_max_bbox_area != 0 && bbox_area > self.config.active_max_bbox_area {
            return false;
        }
        let Some(config) = self.config.active_prefilter else {
            return true;
        };
        ComponentNoisePrefilter::new(config)
            .apply(
                ComponentNoisePrefilterArgs {
                    area,
                    bbox_area,
                    width: width.max(1),
                    height: height.max(1),
                },
                &mut scratch.prefilter,
            )
            .passes
    }

    fn hull_passes(
        &self,
        area: usize,
        bbox: HalfOpenBoxU,
        bbox_area: usize,
        width: usize,
        height: usize,
        frame_width: usize,
        frame_height: usize,
        scratch: &mut ComponentBoundaryRootRoleClassifyScratch,
    ) -> bool {
        if !self.config.hull_enabled {
            return false;
        }
        if !self
            .config
            .hull_role_gate
            .passes(area, bbox_area, width, height)
        {
            return false;
        }
        let Some(config) = self.config.hull_gate else {
            return true;
        };
        HullDpUnionBboxGate::new(config)
            .evaluate(
                HullDpUnionBboxGateArgs {
                    bbox,
                    bbox_area,
                    frame_width,
                    frame_height,
                },
                &mut scratch.hull_gate,
            )
            .passes
    }
}

impl ComponentBoundaryRootRoleGateConfig {
    fn passes(self, area: usize, bbox_area: usize, width: usize, height: usize) -> bool {
        if self.min_bbox_area != 0 && bbox_area < self.min_bbox_area {
            return false;
        }
        if self.max_bbox_area != 0 && bbox_area > self.max_bbox_area {
            return false;
        }
        if self.min_width != 0 && width < self.min_width {
            return false;
        }
        if self.min_height != 0 && height < self.min_height {
            return false;
        }
        if self.min_side != 0 && width.min(height) < self.min_side {
            return false;
        }
        let min_side = width.min(height).max(1);
        let aspect_x100 = width.max(height).saturating_mul(100) / min_side;
        if self.min_aspect_x100 != 0 && aspect_x100 < self.min_aspect_x100 {
            return false;
        }
        let density_x1000 = area
            .saturating_mul(1000)
            .checked_div(bbox_area)
            .unwrap_or(0);
        if self.min_density_x1000 != 0 && density_x1000 < self.min_density_x1000 {
            return false;
        }
        if self.max_density_x1000 != 0 && density_x1000 > self.max_density_x1000 {
            return false;
        }
        true
    }
}

impl ComponentRunBoundaryExtremaSelector {
    pub fn new(config: ComponentRunBoundaryExtremaSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBoundaryExtremaSelectConfig {
        self.config
    }

    pub fn select_into<R>(
        &self,
        args: ComponentRunBoundaryExtremaSelectArgs<'_, R>,
        scratch: &mut ComponentRunBoundaryExtremaSelectScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> EidosResult<ComponentRunBoundaryExtremaSelectReport>
    where
        R: ComponentRunSpanEntry,
    {
        dst.clear();
        let labels = args
            .parent
            .len()
            .min(args.x0.len())
            .min(args.y0.len())
            .min(args.x1.len())
            .min(args.y1.len())
            .min(args.pixels.len());
        if labels == 0 {
            scratch.active_roots.clear();
            scratch.support_bits.clear();
            return Ok(ComponentRunBoundaryExtremaSelectReport::default());
        }

        let root_report = ComponentBoundaryRootSelector::new(self.config.roots).select_into(
            ComponentBoundaryRootSelectArgs {
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                roots: args.roots,
                required_roots: args.required_roots,
                rois: args.rois,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.root_select,
            &mut scratch.selected_roots,
        );

        scratch.active_roots.resize(labels, 0);
        scratch.active_roots[..labels].fill(0);
        for selected in scratch.selected_roots.iter().copied() {
            if selected.root < labels && selected.active {
                scratch.active_roots[selected.root] = 1;
            }
        }

        let mut support_rejected_roots = 0usize;
        if let Some(support_config) = self.config.support_gate {
            scratch.support_bits.resize(labels, 0);
            scratch.support_bits[..labels].fill(0);
            TraceComponentRunSupportBitsMarker::default().mark(
                TraceComponentRunSupportBitsMarkArgs {
                    runs: args.runs,
                    active_roots: &scratch.active_roots[..labels],
                    x0: &args.x0[..labels],
                    y0: &args.y0[..labels],
                    x1: &args.x1[..labels],
                    y1: &args.y1[..labels],
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    support_bits: &mut scratch.support_bits[..labels],
                },
                &mut scratch.support_mark,
            )?;
            let gate = ComponentSupportGate::new(support_config);
            for selected in scratch.selected_roots.iter().copied() {
                let root = selected.root;
                if root >= labels || scratch.active_roots[root] == 0 {
                    continue;
                }
                if !gate
                    .apply(
                        ComponentSupportGateArgs {
                            area: args.pixels[root],
                            bbox_area: selected.bbox_area.max(1),
                            support_bits: scratch.support_bits[root],
                        },
                        &mut scratch.support_gate,
                    )
                    .passes
                {
                    scratch.active_roots[root] = 0;
                    support_rejected_roots += 1;
                }
            }
        } else {
            scratch.support_bits.clear();
        }

        let extrema_report = ComponentRunEntryBoundaryExtremaBatchFinder.find_into(
            ComponentRunEntryBoundaryExtremaBatchArgs {
                runs: args.runs,
                active_roots: &scratch.active_roots[..labels],
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            ComponentRunEntryBoundaryExtremaBatchConfig,
            &mut scratch.extrema,
            dst,
        );

        Ok(ComponentRunBoundaryExtremaSelectReport {
            selected_roots: root_report.output_count,
            active_roots: scratch
                .active_roots
                .iter()
                .filter(|&&active| active != 0)
                .count(),
            support_rejected_roots,
            visited_runs: extrema_report.visited_runs,
            updated_runs: extrema_report.updated_runs,
            quads: extrema_report.quads,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactRunComponentBoundaryExtremaConfig {
    pub min_bbox_area: usize,
    pub component_filter: ComponentFilterConfig,
}

impl Default for CompactRunComponentBoundaryExtremaConfig {
    fn default() -> Self {
        Self {
            min_bbox_area: 1024,
            component_filter: ComponentFilterConfig {
                min_area: Some(16),
                min_width: Some(4),
                min_height: Some(4),
                ..ComponentFilterConfig::default()
            },
        }
    }
}

pub struct CompactRunComponentBoundaryExtremaArgs<'a> {
    pub component_finder: &'a mut ConnectedComponents,
    pub frame_width: usize,
    pub frame_height: usize,
    pub runs: &'a CompactRunImage,
    pub rois: &'a [HalfOpenBoxU],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunComponentBoundaryExtremaReport {
    pub component_count: usize,
    pub quad_count: usize,
}

#[derive(Debug, Default)]
pub struct CompactRunComponentBoundaryExtremaScratch {
    run_boundary_extrema: RunBoundaryExtremaQuadScratch,
}

pub struct CompactRunComponentBoundaryExtremaFinder {
    config: CompactRunComponentBoundaryExtremaConfig,
}

pub type CompactRunComponentBoundaryExtremaCleanArgs<'a> =
    CompactRunComponentBoundaryExtremaArgs<'a>;
pub type CompactRunComponentBoundaryExtremaCleanConfig = CompactRunComponentBoundaryExtremaConfig;
pub type CompactRunComponentBoundaryExtremaCleanReport = CompactRunComponentBoundaryExtremaReport;
pub type CompactRunComponentBoundaryExtremaCleanScratch = CompactRunComponentBoundaryExtremaScratch;

pub struct CompactRunComponentBoundaryExtremaCleaner {
    config: CompactRunComponentBoundaryExtremaCleanConfig,
}

impl CompactRunComponentBoundaryExtremaFinder {
    pub fn new(config: CompactRunComponentBoundaryExtremaConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunComponentBoundaryExtremaConfig {
        self.config
    }

    pub fn find_into(
        &self,
        args: CompactRunComponentBoundaryExtremaArgs<'_>,
        scratch: &mut CompactRunComponentBoundaryExtremaScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> EidosResult<CompactRunComponentBoundaryExtremaReport> {
        dst.clear();
        if args.rois.is_empty() {
            return Ok(CompactRunComponentBoundaryExtremaReport::default());
        }
        let components = args
            .component_finder
            .apply_compact_run_image_without_label_image_with_component_filter(
                args.runs,
                self.config.component_filter,
            )?;
        let component_count = components.items.len();
        dst.reserve(component_count);
        let run_boundary_extrema_finder = RunBoundaryExtremaQuadFinder;
        for component in components.items.iter().copied() {
            let bbox = HalfOpenBoxU {
                x0: component.min_x as usize,
                y0: component.min_y as usize,
                x1: component.max_x.saturating_add(1) as usize,
                y1: component.max_y.saturating_add(1) as usize,
            };
            let bbox_area = bbox.area();
            if bbox_area < self.config.min_bbox_area {
                continue;
            }
            if !args
                .rois
                .iter()
                .copied()
                .any(|roi| roi.intersection_area(bbox) > 0)
            {
                continue;
            }
            if let Some(quad) = run_boundary_extrema_finder
                .find(
                    RunBoundaryExtremaQuadArgs {
                        runs: args.runs,
                        roi: bbox,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                    },
                    RunBoundaryExtremaQuadConfig,
                    &mut scratch.run_boundary_extrema,
                )
                .quad
            {
                dst.push(quad);
            }
        }
        Ok(CompactRunComponentBoundaryExtremaReport {
            component_count,
            quad_count: dst.len(),
        })
    }
}

impl Default for CompactRunComponentBoundaryExtremaFinder {
    fn default() -> Self {
        Self::new(CompactRunComponentBoundaryExtremaConfig::default())
    }
}

impl ComponentBoundaryBboxSupplementGate {
    pub fn new(config: ComponentBoundaryBboxSupplementGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryBboxSupplementGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: ComponentBoundaryBboxSupplementGateArgs,
        _scratch: &mut ComponentBoundaryBboxSupplementGateScratch,
    ) -> ComponentBoundaryBboxSupplementGateReport {
        let bbox_area = args.bbox.area();
        let (quad_min_x, quad_min_y, quad_max_x, quad_max_y) =
            point_quad_i_bounds(args.quad_corners);
        let quad_bbox_w = quad_max_x.saturating_sub(quad_min_x).max(0) as usize;
        let quad_bbox_h = quad_max_y.saturating_sub(quad_min_y).max(0) as usize;
        let quad_bbox_area = quad_bbox_w.saturating_mul(quad_bbox_h);
        let coverage_x100 = quad_bbox_area
            .saturating_mul(100)
            .checked_div(bbox_area)
            .unwrap_or(0);
        let density_x1000 = args
            .pixels
            .saturating_mul(1000)
            .checked_div(bbox_area)
            .unwrap_or(0);

        let mut should_supplement =
            self.config.max_bbox_area > 0 && bbox_area <= self.config.max_bbox_area;
        if !should_supplement
            && (self.config.min_coverage_x100 > 0 || self.config.max_coverage_x100 > 0)
        {
            should_supplement = (self.config.min_coverage_x100 > 0
                && coverage_x100 < self.config.min_coverage_x100)
                || (self.config.max_coverage_x100 > 0
                    && coverage_x100 > self.config.max_coverage_x100);
        }
        if !should_supplement && self.config.max_density_x1000 > 0 {
            should_supplement = density_x1000 <= self.config.max_density_x1000;
        }

        ComponentBoundaryBboxSupplementGateReport {
            bbox_area,
            quad_bbox_area,
            coverage_x100,
            density_x1000,
            should_supplement,
        }
    }
}

impl Default for ComponentBoundaryBboxSupplementGate {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxSupplementGateConfig::default())
    }
}

impl ComponentBoundaryBboxSupplementGateCleaner {
    pub fn new(config: ComponentBoundaryBboxSupplementGateCleanConfig) -> Self {
        Self {
            gate: ComponentBoundaryBboxSupplementGate::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryBboxSupplementGateCleanConfig {
        self.gate.config()
    }

    pub fn evaluate(
        &self,
        args: ComponentBoundaryBboxSupplementGateCleanArgs,
        scratch: &mut ComponentBoundaryBboxSupplementGateCleanScratch,
    ) -> ComponentBoundaryBboxSupplementGateCleanReport {
        self.gate.evaluate(args, scratch)
    }
}

impl Default for ComponentBoundaryBboxSupplementGateCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxSupplementGateConfig::default())
    }
}

impl ComponentBoundaryBboxSupplementAppender {
    pub fn new(config: ComponentBoundaryBboxSupplementAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryBboxSupplementAppendConfig {
        self.config
    }

    pub fn append_into<R>(
        &self,
        args: ComponentBoundaryBboxSupplementAppendArgs<'_, R>,
        scratch: &mut ComponentBoundaryBboxSupplementAppendScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryBboxSupplementAppendReport
    where
        R: ComponentRunSpanEntry,
    {
        let _ = self.config;
        let root = args.component_quad.root;
        let mut report = ComponentBoundaryBboxSupplementAppendReport {
            root,
            ..ComponentBoundaryBboxSupplementAppendReport::default()
        };
        if root >= args.x0.len()
            || root >= args.y0.len()
            || root >= args.x1.len()
            || root >= args.y1.len()
            || root >= args.pixels.len()
        {
            return report;
        }

        let mut selected = args.supplement_all;
        if let Some(config) = args.selective_gate {
            let gate_report = ComponentBoundaryBboxSupplementGate::new(config).evaluate(
                ComponentBoundaryBboxSupplementGateArgs {
                    bbox: HalfOpenBoxU {
                        x0: args.x0[root],
                        y0: args.y0[root],
                        x1: args.x1[root],
                        y1: args.y1[root],
                    },
                    pixels: args.pixels[root],
                    quad_corners: args.component_quad.quad.corners,
                },
                &mut scratch.gate,
            );
            selected |= gate_report.should_supplement;
            report.gate_report = Some(gate_report);
        }
        report.selected = selected;
        if !selected {
            return report;
        }

        let before = dst.len();
        let roots = [root];
        let bbox_report = ComponentBoundaryRunEntryBboxExtremaBatchFinder::default().find_into(
            ComponentBoundaryRunEntryBboxExtremaBatchArgs {
                roots: &roots,
                active_roots: None,
                runs: args.runs,
                row_offsets: args.row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.bbox_batch,
            dst,
        );
        report.appended_quads = dst.len().saturating_sub(before);
        report.bbox_report = Some(bbox_report);
        report
    }
}

impl Default for ComponentBoundaryBboxSupplementAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxSupplementAppendConfig)
    }
}

impl ComponentBoundaryBboxSupplementAppendCleaner {
    pub fn new(config: ComponentBoundaryBboxSupplementAppendCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryBboxSupplementAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryBboxSupplementAppendCleanConfig {
        self.appender.config()
    }

    pub fn append_into<R>(
        &self,
        args: ComponentBoundaryBboxSupplementAppendCleanArgs<'_, R>,
        scratch: &mut ComponentBoundaryBboxSupplementAppendCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryBboxSupplementAppendCleanReport
    where
        R: ComponentRunSpanEntry,
    {
        self.appender.append_into(args, scratch, dst)
    }
}

impl Default for ComponentBoundaryBboxSupplementAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxSupplementAppendConfig)
    }
}

impl ComponentBoundaryBboxSupplementAppendItemsAppender {
    pub fn new(config: ComponentBoundaryBboxSupplementAppendItemsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryBboxSupplementAppendItemsConfig {
        self.config
    }

    pub fn append<R, T>(
        &self,
        args: ComponentBoundaryBboxSupplementAppendItemsArgs<'_, R, T>,
        scratch: &mut ComponentBoundaryBboxSupplementAppendItemsScratch,
    ) -> ComponentBoundaryBboxSupplementAppendItemsReport
    where
        R: ComponentRunSpanEntry,
        T: From<[PointI; 4]>,
    {
        let prepare =
            prepare_contour_quad_batch(self.config.append, args.quads, &mut scratch.prepare);
        let supplement = ComponentBoundaryBboxSupplementAppender::new(self.config.supplement)
            .append_into(args.supplement, &mut scratch.supplement, args.quads);
        let append = append_contour_quad_batch_items(
            self.config.append,
            args.quads.as_slice(),
            args.items,
            &mut scratch.append,
        );
        ComponentBoundaryBboxSupplementAppendItemsReport {
            prepare,
            supplement,
            append,
        }
    }
}

impl Default for ComponentBoundaryBboxSupplementAppendItemsAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxSupplementAppendItemsConfig::default())
    }
}

impl ComponentBoundaryBboxSupplementAppendItemsCleaner {
    pub fn new(config: ComponentBoundaryBboxSupplementAppendItemsCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryBboxSupplementAppendItemsAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryBboxSupplementAppendItemsCleanConfig {
        self.appender.config()
    }

    pub fn append<R, T>(
        &self,
        args: ComponentBoundaryBboxSupplementAppendItemsCleanArgs<'_, R, T>,
        scratch: &mut ComponentBoundaryBboxSupplementAppendItemsCleanScratch,
    ) -> ComponentBoundaryBboxSupplementAppendItemsCleanReport
    where
        R: ComponentRunSpanEntry,
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentBoundaryBboxSupplementAppendItemsCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxSupplementAppendItemsConfig::default())
    }
}

impl ComponentBoundaryRootSelectCleaner {
    pub fn new(config: ComponentBoundaryRootSelectCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootSelectCleanConfig {
        self.config
    }

    pub fn select_into(
        &self,
        args: ComponentBoundaryRootSelectCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootSelectCleanScratch,
        dst: &mut Vec<ComponentBoundaryRoot>,
    ) -> ComponentBoundaryRootSelectCleanReport {
        ComponentBoundaryRootSelector::new(self.config).select_into(args, scratch, dst)
    }
}

impl ComponentBoundaryActiveRootListBuilder {
    pub fn new(config: ComponentBoundaryActiveRootListConfig) -> Self {
        Self { config }
    }

    pub fn build_into(
        &self,
        args: ComponentBoundaryActiveRootListArgs<'_>,
        _scratch: &mut ComponentBoundaryActiveRootListScratch,
        dst: &mut Vec<usize>,
    ) -> ComponentBoundaryActiveRootListReport {
        if self.config.clear_flags {
            args.active_flags.fill(0);
        }
        dst.clear();
        let mut skipped_roots = 0usize;
        for selected in args.selected_roots.iter().copied() {
            if selected.root >= args.label_count || selected.root >= args.active_flags.len() {
                skipped_roots += 1;
                continue;
            }
            if !selected.active {
                continue;
            }
            args.active_flags[selected.root] = 1;
            dst.push(selected.root);
        }
        ComponentBoundaryActiveRootListReport {
            visited_roots: args.selected_roots.len(),
            active_roots: dst.len(),
            skipped_roots,
        }
    }
}

impl Default for ComponentBoundaryActiveRootListBuilder {
    fn default() -> Self {
        Self::new(ComponentBoundaryActiveRootListConfig::default())
    }
}

impl ComponentBoundaryActiveRootListCleaner {
    pub fn new(config: ComponentBoundaryActiveRootListCleanConfig) -> Self {
        Self {
            builder: ComponentBoundaryActiveRootListBuilder::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryActiveRootListCleanConfig {
        self.builder.config
    }

    pub fn build_into(
        &self,
        args: ComponentBoundaryActiveRootListCleanArgs<'_>,
        scratch: &mut ComponentBoundaryActiveRootListCleanScratch,
        dst: &mut Vec<usize>,
    ) -> ComponentBoundaryActiveRootListCleanReport {
        self.builder.build_into(args, scratch, dst)
    }
}

impl Default for ComponentBoundaryActiveRootListCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryActiveRootListCleanConfig::default())
    }
}

impl ComponentBoundaryActiveRootSelector {
    pub fn new(config: ComponentBoundaryActiveRootSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryActiveRootSelectConfig {
        self.config
    }

    pub fn select_into(
        &self,
        args: ComponentBoundaryActiveRootSelectArgs<'_>,
        scratch: &mut ComponentBoundaryActiveRootSelectScratch,
        selected_roots: &mut Vec<ComponentBoundaryRoot>,
        active_roots: &mut Vec<usize>,
    ) -> ComponentBoundaryActiveRootSelectReport {
        let selected = ComponentBoundaryRootSelector::new(self.config.select).select_into(
            ComponentBoundaryRootSelectArgs {
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                roots: args.roots,
                required_roots: args.required_roots,
                rois: args.rois,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.select,
            selected_roots,
        );
        let active_list =
            ComponentBoundaryActiveRootListBuilder::new(ComponentBoundaryActiveRootListConfig {
                clear_flags: self.config.clear_flags,
            })
            .build_into(
                ComponentBoundaryActiveRootListArgs {
                    selected_roots: selected_roots.as_slice(),
                    label_count: args.label_count,
                    active_flags: args.active_flags,
                },
                &mut scratch.active_list,
                active_roots,
            );
        debug_assert_eq!(selected.active_count, active_list.active_roots);
        ComponentBoundaryActiveRootSelectReport {
            selected,
            active_list,
        }
    }
}

impl Default for ComponentBoundaryActiveRootSelector {
    fn default() -> Self {
        Self::new(ComponentBoundaryActiveRootSelectConfig::default())
    }
}

impl ComponentBoundaryActiveRootSelectCleaner {
    pub fn new(config: ComponentBoundaryActiveRootSelectCleanConfig) -> Self {
        Self {
            selector: ComponentBoundaryActiveRootSelector::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryActiveRootSelectCleanConfig {
        self.selector.config()
    }

    pub fn select_into(
        &self,
        args: ComponentBoundaryActiveRootSelectCleanArgs<'_>,
        scratch: &mut ComponentBoundaryActiveRootSelectCleanScratch,
        selected_roots: &mut Vec<ComponentBoundaryRoot>,
        active_roots: &mut Vec<usize>,
    ) -> ComponentBoundaryActiveRootSelectCleanReport {
        self.selector
            .select_into(args, scratch, selected_roots, active_roots)
    }
}

impl Default for ComponentBoundaryActiveRootSelectCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryActiveRootSelectConfig::default())
    }
}

impl ComponentBoundaryHullSpanRoiExtremaBatchFinder {
    pub fn new(config: ComponentBoundaryHullSpanRoiExtremaBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryHullSpanRoiExtremaBatchConfig {
        self.config
    }

    pub fn find_into<S: HullRowSpanChainEntry>(
        &self,
        args: ComponentBoundaryHullSpanRoiExtremaBatchArgs<'_, S>,
        scratch: &mut ComponentBoundaryHullSpanRoiExtremaBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryHullSpanRoiExtremaBatchReport {
        let before = dst.len();
        let finder = HullRowSpanChainRoiBoundaryExtremaBatchFinder::new(self.config.finder);
        let mut report = ComponentBoundaryHullSpanRoiExtremaBatchReport::default();
        for root in args.roots.iter().copied() {
            report.visited_roots = report.visited_roots.saturating_add(1);
            if root >= args.active_roots.len()
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
                || root >= args.run_heads.len()
                || args.active_roots[root] == 0
                || args.run_heads[root] == args.no_span
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let bbox = HalfOpenBoxU {
                x0: args.x0[root].min(args.frame_width),
                y0: args.y0[root].min(args.frame_height),
                x1: args.x1[root].min(args.frame_width),
                y1: args.y1[root].min(args.frame_height),
            };
            let root_report = finder.find_into(
                HullRowSpanChainRoiBoundaryExtremaBatchArgs {
                    run_head: args.run_heads[root],
                    no_span: args.no_span,
                    run_next: args.run_next,
                    row_spans: args.row_spans,
                    bbox,
                    rois: args.rois,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                },
                &mut scratch.finder,
                dst,
            );
            report.roi_count = report.roi_count.saturating_add(root_report.roi_count);
            report.visited_span_count = report
                .visited_span_count
                .saturating_add(root_report.visited_span_count);
        }
        report.quad_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for ComponentBoundaryHullSpanRoiExtremaBatchFinder {
    fn default() -> Self {
        Self::new(ComponentBoundaryHullSpanRoiExtremaBatchConfig::default())
    }
}

impl ComponentBoundaryHullSpanRoiExtremaBatchCleaner {
    pub fn new(config: ComponentBoundaryHullSpanRoiExtremaBatchCleanConfig) -> Self {
        Self {
            finder: ComponentBoundaryHullSpanRoiExtremaBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryHullSpanRoiExtremaBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into<S: HullRowSpanChainEntry>(
        &self,
        args: ComponentBoundaryHullSpanRoiExtremaBatchCleanArgs<'_, S>,
        scratch: &mut ComponentBoundaryHullSpanRoiExtremaBatchCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryHullSpanRoiExtremaBatchCleanReport {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for ComponentBoundaryHullSpanRoiExtremaBatchCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryHullSpanRoiExtremaBatchCleanConfig::default())
    }
}

impl ComponentBoundaryRunEntryRoiExtremaBatchFinder {
    pub fn new(config: ComponentBoundaryRunEntryRoiExtremaBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRunEntryRoiExtremaBatchConfig {
        self.config
    }

    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentBoundaryRunEntryRoiExtremaBatchArgs<'_, R>,
        scratch: &mut ComponentBoundaryRunEntryRoiExtremaBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryRunEntryRoiExtremaBatchReport {
        let before = dst.len();
        let finder = ComponentRunEntryRoiBoundaryExtremaBatchFinder::new(self.config.finder);
        let mut report = ComponentBoundaryRunEntryRoiExtremaBatchReport::default();
        for root in args.roots.iter().copied() {
            report.visited_roots = report.visited_roots.saturating_add(1);
            if root >= args.active_roots.len()
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
                || args.active_roots[root] == 0
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let bbox = HalfOpenBoxU {
                x0: args.x0[root].min(args.frame_width),
                y0: args.y0[root].min(args.frame_height),
                x1: args.x1[root].min(args.frame_width),
                y1: args.y1[root].min(args.frame_height),
            };
            let root_report = finder.find_into(
                ComponentRunEntryRoiBoundaryExtremaBatchArgs {
                    runs: args.runs,
                    parent: args.parent,
                    labels_rooted: args.labels_rooted,
                    root,
                    bbox,
                    rois: args.rois,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                },
                &mut scratch.finder,
                dst,
            );
            report.roi_count = report.roi_count.saturating_add(root_report.roi_count);
            report.visited_run_count = report
                .visited_run_count
                .saturating_add(root_report.visited_run_count);
        }
        report.quad_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for ComponentBoundaryRunEntryRoiExtremaBatchFinder {
    fn default() -> Self {
        Self::new(ComponentBoundaryRunEntryRoiExtremaBatchConfig::default())
    }
}

impl ComponentBoundaryRunEntryRoiExtremaBatchCleaner {
    pub fn new(config: ComponentBoundaryRunEntryRoiExtremaBatchCleanConfig) -> Self {
        Self {
            finder: ComponentBoundaryRunEntryRoiExtremaBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRunEntryRoiExtremaBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentBoundaryRunEntryRoiExtremaBatchCleanArgs<'_, R>,
        scratch: &mut ComponentBoundaryRunEntryRoiExtremaBatchCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryRunEntryRoiExtremaBatchCleanReport {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for ComponentBoundaryRunEntryRoiExtremaBatchCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRunEntryRoiExtremaBatchCleanConfig::default())
    }
}

impl ComponentBoundaryRunEntryBboxExtremaBatchFinder {
    pub fn new(config: ComponentBoundaryRunEntryBboxExtremaBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRunEntryBboxExtremaBatchConfig {
        self.config
    }

    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentBoundaryRunEntryBboxExtremaBatchArgs<'_, R>,
        scratch: &mut ComponentBoundaryRunEntryBboxExtremaBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryRunEntryBboxExtremaBatchReport {
        let before = dst.len();
        let finder = ComponentRunEntryBoundaryExtremaQuadFinder;
        let mut report = ComponentBoundaryRunEntryBboxExtremaBatchReport::default();
        if args.row_offsets.len() < args.frame_height.saturating_add(1) {
            report.skipped_roots = args.roots.len();
            return report;
        }
        for root in args.roots.iter().copied() {
            report.visited_roots = report.visited_roots.saturating_add(1);
            if args
                .active_roots
                .is_some_and(|active_roots| root >= active_roots.len() || active_roots[root] == 0)
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let bbox = HalfOpenBoxU {
                x0: args.x0[root].min(args.frame_width),
                y0: args.y0[root].min(args.frame_height),
                x1: args.x1[root].min(args.frame_width),
                y1: args.y1[root].min(args.frame_height),
            };
            if let Some(quad) = finder
                .find(
                    ComponentRunEntryBoundaryExtremaQuadArgs {
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        roi: bbox,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                    },
                    self.config.finder,
                    &mut scratch.finder,
                )
                .quad
            {
                dst.push(quad);
            }
        }
        report.quad_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for ComponentBoundaryRunEntryBboxExtremaBatchFinder {
    fn default() -> Self {
        Self::new(ComponentBoundaryRunEntryBboxExtremaBatchConfig::default())
    }
}

impl ComponentBoundaryRunEntryBboxExtremaBatchCleaner {
    pub fn new(config: ComponentBoundaryRunEntryBboxExtremaBatchCleanConfig) -> Self {
        Self {
            finder: ComponentBoundaryRunEntryBboxExtremaBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRunEntryBboxExtremaBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentBoundaryRunEntryBboxExtremaBatchCleanArgs<'_, R>,
        scratch: &mut ComponentBoundaryRunEntryBboxExtremaBatchCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentBoundaryRunEntryBboxExtremaBatchCleanReport {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for ComponentBoundaryRunEntryBboxExtremaBatchCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRunEntryBboxExtremaBatchConfig::default())
    }
}

fn prepare_contour_quad_batch<Q>(
    config: ComponentBoundaryContourExtremaBatchAppendConfig,
    quads: &mut Vec<Q>,
    scratch: &mut ComponentBoundaryQuadBufferPrepareScratch,
) -> ComponentBoundaryQuadBufferPrepareReport {
    ComponentBoundaryQuadBufferPreparer::new(ComponentBoundaryQuadBufferPrepareConfig {
        clear: config.clear_quads,
        reserve_for_target: config.reserve_quads_for_target,
    })
    .prepare(
        ComponentBoundaryQuadBufferPrepareArgs {
            target_quad_count: config.target_quad_count,
            quads,
        },
        scratch,
    )
}

fn append_contour_quad_batch_items<T>(
    config: ComponentBoundaryContourExtremaBatchAppendConfig,
    quads: &[ContourExtremaQuad],
    items: &mut Vec<T>,
    scratch: &mut ContourExtremaQuadItemsAppendScratch,
) -> ContourExtremaQuadItemsAppendReport
where
    T: From<[PointI; 4]>,
{
    ContourExtremaQuadItemsAppender::new(ContourExtremaQuadItemsAppendConfig {
        filter_basic: config.filter_basic,
        reserve_for_source: config.reserve_items_for_source,
    })
    .append(ContourExtremaQuadItemsAppendArgs { quads, items }, scratch)
}

impl ComponentBoundaryHullSpanRoiExtremaBatchAppender {
    pub fn new(config: ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig {
        self.config
    }

    pub fn append<S, T>(
        &self,
        args: ComponentBoundaryHullSpanRoiExtremaBatchAppendArgs<'_, S, T>,
        scratch: &mut ComponentBoundaryHullSpanRoiExtremaBatchAppendScratch,
    ) -> ComponentBoundaryHullSpanRoiExtremaBatchAppendReport
    where
        S: HullRowSpanChainEntry,
        T: From<[PointI; 4]>,
    {
        let prepare =
            prepare_contour_quad_batch(self.config.append, args.quads, &mut scratch.prepare);
        let batch = ComponentBoundaryHullSpanRoiExtremaBatchFinder::new(self.config.batch)
            .find_into(args.batch, &mut scratch.batch, args.quads);
        let append = append_contour_quad_batch_items(
            self.config.append,
            args.quads.as_slice(),
            args.items,
            &mut scratch.append,
        );
        ComponentBoundaryHullSpanRoiExtremaBatchAppendReport {
            prepare,
            batch,
            append,
        }
    }
}

impl Default for ComponentBoundaryHullSpanRoiExtremaBatchAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig::default())
    }
}

impl ComponentBoundaryHullSpanRoiExtremaBatchAppendCleaner {
    pub fn new(config: ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryHullSpanRoiExtremaBatchAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<S, T>(
        &self,
        args: ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanArgs<'_, S, T>,
        scratch: &mut ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanScratch,
    ) -> ComponentBoundaryHullSpanRoiExtremaBatchAppendCleanReport
    where
        S: HullRowSpanChainEntry,
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentBoundaryHullSpanRoiExtremaBatchAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig::default())
    }
}

impl ComponentBoundaryRunEntryRoiExtremaBatchAppender {
    pub fn new(config: ComponentBoundaryContourExtremaBatchAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryContourExtremaBatchAppendConfig {
        self.config
    }

    pub fn append<R, T>(
        &self,
        args: ComponentBoundaryRunEntryRoiExtremaBatchAppendArgs<'_, R, T>,
        scratch: &mut ComponentBoundaryRunEntryRoiExtremaBatchAppendScratch,
    ) -> ComponentBoundaryRunEntryRoiExtremaBatchAppendReport
    where
        R: ComponentRunSpanEntry,
        T: From<[PointI; 4]>,
    {
        let prepare = prepare_contour_quad_batch(self.config, args.quads, &mut scratch.prepare);
        let batch = ComponentBoundaryRunEntryRoiExtremaBatchFinder::default().find_into(
            args.batch,
            &mut scratch.batch,
            args.quads,
        );
        let append = append_contour_quad_batch_items(
            self.config,
            args.quads.as_slice(),
            args.items,
            &mut scratch.append,
        );
        ComponentBoundaryRunEntryRoiExtremaBatchAppendReport {
            prepare,
            batch,
            append,
        }
    }
}

impl Default for ComponentBoundaryRunEntryRoiExtremaBatchAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryContourExtremaBatchAppendConfig::default())
    }
}

impl ComponentBoundaryRunEntryRoiExtremaBatchAppendCleaner {
    pub fn new(config: ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryRunEntryRoiExtremaBatchAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<R, T>(
        &self,
        args: ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanArgs<'_, R, T>,
        scratch: &mut ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanScratch,
    ) -> ComponentBoundaryRunEntryRoiExtremaBatchAppendCleanReport
    where
        R: ComponentRunSpanEntry,
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentBoundaryRunEntryRoiExtremaBatchAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryContourExtremaBatchAppendConfig::default())
    }
}

impl ComponentBoundaryRunEntryBboxExtremaBatchAppender {
    pub fn new(config: ComponentBoundaryContourExtremaBatchAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryContourExtremaBatchAppendConfig {
        self.config
    }

    pub fn append<R, T>(
        &self,
        args: ComponentBoundaryRunEntryBboxExtremaBatchAppendArgs<'_, R, T>,
        scratch: &mut ComponentBoundaryRunEntryBboxExtremaBatchAppendScratch,
    ) -> ComponentBoundaryRunEntryBboxExtremaBatchAppendReport
    where
        R: ComponentRunSpanEntry,
        T: From<[PointI; 4]>,
    {
        let prepare = prepare_contour_quad_batch(self.config, args.quads, &mut scratch.prepare);
        let batch = ComponentBoundaryRunEntryBboxExtremaBatchFinder::default().find_into(
            args.batch,
            &mut scratch.batch,
            args.quads,
        );
        let append = append_contour_quad_batch_items(
            self.config,
            args.quads.as_slice(),
            args.items,
            &mut scratch.append,
        );
        ComponentBoundaryRunEntryBboxExtremaBatchAppendReport {
            prepare,
            batch,
            append,
        }
    }
}

impl Default for ComponentBoundaryRunEntryBboxExtremaBatchAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryContourExtremaBatchAppendConfig::default())
    }
}

impl ComponentBoundaryRunEntryBboxExtremaBatchAppendCleaner {
    pub fn new(config: ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryRunEntryBboxExtremaBatchAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<R, T>(
        &self,
        args: ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanArgs<'_, R, T>,
        scratch: &mut ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanScratch,
    ) -> ComponentBoundaryRunEntryBboxExtremaBatchAppendCleanReport
    where
        R: ComponentRunSpanEntry,
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentBoundaryRunEntryBboxExtremaBatchAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryContourExtremaBatchAppendConfig::default())
    }
}

impl ComponentBoundaryRootWorkspaceResetter {
    pub fn new(config: ComponentBoundaryRootWorkspaceResetConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootWorkspaceResetConfig {
        self.config
    }

    pub fn reset(
        &self,
        args: ComponentBoundaryRootWorkspaceResetArgs<'_>,
        _scratch: &mut ComponentBoundaryRootWorkspaceResetScratch,
    ) -> ComponentBoundaryRootWorkspaceResetReport {
        let mut report = ComponentBoundaryRootWorkspaceResetReport {
            visited_roots: args.roots.len(),
            ..ComponentBoundaryRootWorkspaceResetReport::default()
        };
        for root in args.roots.iter().copied() {
            let extrema_ready = !self.config.reset_extrema
                || (root < args.min_sum.len()
                    && root < args.max_sum.len()
                    && root < args.min_diff.len()
                    && root < args.max_diff.len()
                    && root < args.min_sum_point.len()
                    && root < args.max_sum_point.len()
                    && root < args.min_diff_point.len()
                    && root < args.max_diff_point.len()
                    && root < args.points_seen.len());
            let hull_ready = !self.config.reset_hull
                || (root < args.hull_run_heads.len()
                    && root < args.hull_run_tails.len()
                    && root < args.hull_span_counts.len());
            let chain_ready = !self.config.reset_chains
                || (root < args.root_run_heads.len() && root < args.root_run_tails.len());
            if !extrema_ready || !hull_ready || !chain_ready {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }

            if self.config.reset_extrema {
                reset_boundary_extrema_slot_vector_root(
                    root,
                    args.min_sum,
                    args.max_sum,
                    args.min_diff,
                    args.max_diff,
                    args.min_sum_point,
                    args.max_sum_point,
                    args.min_diff_point,
                    args.max_diff_point,
                    args.points_seen,
                );
                report.extrema_roots = report.extrema_roots.saturating_add(1);
            }
            if self.config.reset_hull {
                args.hull_run_heads[root] = args.no_span;
                args.hull_run_tails[root] = args.no_span;
                args.hull_span_counts[root] = 0;
                report.hull_roots = report.hull_roots.saturating_add(1);
            }
            if self.config.reset_chains {
                args.root_run_heads[root] = args.no_span;
                args.root_run_tails[root] = args.no_span;
                report.chain_roots = report.chain_roots.saturating_add(1);
            }
        }
        report
    }
}

impl Default for ComponentBoundaryRootWorkspaceResetter {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootWorkspaceResetConfig::default())
    }
}

impl ComponentBoundaryRootWorkspaceResetCleaner {
    pub fn new(config: ComponentBoundaryRootWorkspaceResetCleanConfig) -> Self {
        Self {
            resetter: ComponentBoundaryRootWorkspaceResetter::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRootWorkspaceResetCleanConfig {
        self.resetter.config()
    }

    pub fn reset(
        &self,
        args: ComponentBoundaryRootWorkspaceResetCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootWorkspaceResetCleanScratch,
    ) -> ComponentBoundaryRootWorkspaceResetCleanReport {
        self.resetter.reset(args, scratch)
    }
}

impl Default for ComponentBoundaryRootWorkspaceResetCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootWorkspaceResetConfig::default())
    }
}

impl ComponentBoundaryRootWorkspaceResetMaybe {
    pub fn new(config: ComponentBoundaryRootWorkspaceResetMaybeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootWorkspaceResetMaybeConfig {
        self.config
    }

    pub fn reset(
        &self,
        args: ComponentBoundaryRootWorkspaceResetMaybeArgs<'_>,
        scratch: &mut ComponentBoundaryRootWorkspaceResetMaybeScratch,
    ) -> ComponentBoundaryRootWorkspaceResetMaybeReport {
        let _ = self.config;
        let reset_config = if !args.lazy_candidate_reset {
            Some(ComponentBoundaryRootWorkspaceResetConfig {
                reset_extrema: !args.prebuilt_extrema,
                reset_hull: !args.skip_hull,
                reset_chains: args.chain_runs,
            })
        } else if args.chain_runs {
            Some(ComponentBoundaryRootWorkspaceResetConfig {
                reset_extrema: false,
                reset_hull: false,
                reset_chains: true,
            })
        } else {
            None
        };

        let Some(reset_config) = reset_config else {
            return ComponentBoundaryRootWorkspaceResetMaybeReport::default();
        };

        let reset = ComponentBoundaryRootWorkspaceResetter::new(reset_config).reset(
            ComponentBoundaryRootWorkspaceResetArgs {
                roots: args.roots,
                no_span: args.no_span,
                min_sum: args.min_sum,
                max_sum: args.max_sum,
                min_diff: args.min_diff,
                max_diff: args.max_diff,
                min_sum_point: args.min_sum_point,
                max_sum_point: args.max_sum_point,
                min_diff_point: args.min_diff_point,
                max_diff_point: args.max_diff_point,
                points_seen: args.points_seen,
                hull_run_heads: args.hull_run_heads,
                hull_run_tails: args.hull_run_tails,
                hull_span_counts: args.hull_span_counts,
                root_run_heads: args.root_run_heads,
                root_run_tails: args.root_run_tails,
            },
            &mut scratch.reset,
        );
        ComponentBoundaryRootWorkspaceResetMaybeReport {
            reset_executed: true,
            reset,
        }
    }
}

impl Default for ComponentBoundaryRootWorkspaceResetMaybe {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootWorkspaceResetMaybeConfig)
    }
}

impl ComponentBoundaryRootWorkspaceResetMaybeCleaner {
    pub fn new(config: ComponentBoundaryRootWorkspaceResetMaybeCleanConfig) -> Self {
        Self {
            resetter: ComponentBoundaryRootWorkspaceResetMaybe::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRootWorkspaceResetMaybeCleanConfig {
        self.resetter.config()
    }

    pub fn reset(
        &self,
        args: ComponentBoundaryRootWorkspaceResetMaybeCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootWorkspaceResetMaybeCleanScratch,
    ) -> ComponentBoundaryRootWorkspaceResetMaybeCleanReport {
        self.resetter.reset(args, scratch)
    }
}

impl Default for ComponentBoundaryRootWorkspaceResetMaybeCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootWorkspaceResetMaybeConfig)
    }
}

impl ComponentBoundaryTraceWorkspacePreparer {
    pub fn new(config: ComponentBoundaryTraceWorkspacePrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryTraceWorkspacePrepareConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: ComponentBoundaryTraceWorkspacePrepareArgs<'_>,
        scratch: &mut ComponentBoundaryTraceWorkspacePrepareScratch,
    ) -> ComponentBoundaryTraceWorkspacePrepareReport {
        let _ = self.config;
        let resized_active_flags = args.split_active.len() < args.labels;
        if resized_active_flags {
            args.split_active.resize(args.labels, 0);
        }
        let resized_hull_flags = args.split_seen.len() < args.labels;
        if resized_hull_flags {
            args.split_seen.resize(args.labels, 0);
        }

        ComponentRunRelabelHullGeometryEnsureCleaner::new(
            ComponentRunRelabelHullGeometryEnsureCleanConfig,
        )
        .ensure(
            ComponentRunRelabelHullGeometryEnsureCleanArgs {
                labels: args.labels,
                include_hull_slots: !args.skip_hull_dp,
                min_sum: args.min_sum,
                max_sum: args.max_sum,
                min_diff: args.min_diff,
                max_diff: args.max_diff,
                min_sum_point: args.min_sum_point,
                max_sum_point: args.max_sum_point,
                min_diff_point: args.min_diff_point,
                max_diff_point: args.max_diff_point,
                points_seen: args.points_seen,
                run_heads: args.hull_run_heads,
                run_tails: args.hull_run_tails,
                span_counts: args.hull_span_counts,
            },
            &mut scratch.ensure,
        );

        args.split_active[..args.labels].fill(0);
        args.split_seen[..args.labels].fill(0);

        let cleared_hull_chains = !args.skip_hull_dp && !args.prebuilt_current_geom;
        if cleared_hull_chains {
            args.hull_run_next.clear();
            args.hull_row_spans.clear();
        }

        let mut resized_root_run_heads = false;
        let mut resized_root_run_next = false;
        if args.chain_runs {
            resized_root_run_heads =
                args.root_run_heads.len() < args.labels || args.root_run_tails.len() < args.labels;
            if args.root_run_heads.len() < args.labels {
                args.root_run_heads.resize(args.labels, args.no_span);
            }
            if args.root_run_tails.len() < args.labels {
                args.root_run_tails.resize(args.labels, args.no_span);
            }
            resized_root_run_next = args.root_run_next.len() < args.run_count;
            if resized_root_run_next {
                args.root_run_next.resize(args.run_count, args.no_span);
            }
        }

        let reserved_hull_run_next = !args.skip_hull_dp
            && !args.prebuilt_current_geom
            && args.hull_run_next.capacity() < args.scan_run_count;
        if reserved_hull_run_next {
            args.hull_run_next.reserve(args.scan_run_count);
        }
        let reserved_hull_row_spans = !args.skip_hull_dp
            && !args.prebuilt_current_geom
            && args.hull_row_spans.capacity() < args.scan_run_count;
        if reserved_hull_row_spans {
            args.hull_row_spans.reserve(args.scan_run_count);
        }

        ComponentBoundaryTraceWorkspacePrepareReport {
            labels: args.labels,
            resized_active_flags,
            resized_hull_flags,
            cleared_hull_chains,
            reserved_hull_run_next,
            reserved_hull_row_spans,
            resized_root_run_heads,
            resized_root_run_next,
        }
    }
}

impl Default for ComponentBoundaryTraceWorkspacePreparer {
    fn default() -> Self {
        Self::new(ComponentBoundaryTraceWorkspacePrepareConfig)
    }
}

impl ComponentBoundaryTraceWorkspacePrepareCleaner {
    pub fn new(config: ComponentBoundaryTraceWorkspacePrepareCleanConfig) -> Self {
        Self {
            preparer: ComponentBoundaryTraceWorkspacePreparer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryTraceWorkspacePrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: ComponentBoundaryTraceWorkspacePrepareCleanArgs<'_>,
        scratch: &mut ComponentBoundaryTraceWorkspacePrepareCleanScratch,
    ) -> ComponentBoundaryTraceWorkspacePrepareCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for ComponentBoundaryTraceWorkspacePrepareCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryTraceWorkspacePrepareConfig)
    }
}

impl ComponentBoundaryExtremaWorkspacePreparer {
    pub fn new(config: ComponentBoundaryExtremaWorkspacePrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaWorkspacePrepareConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: ComponentBoundaryExtremaWorkspacePrepareArgs<'_>,
        _scratch: &mut ComponentBoundaryExtremaWorkspacePrepareScratch,
    ) -> ComponentBoundaryExtremaWorkspacePrepareReport {
        let _ = self.config;
        let resized_active_flags = args.split_active.len() < args.labels;
        if resized_active_flags {
            args.split_active.resize(args.labels, 0);
        }

        let resized_extrema_slots = args.min_sum.len() < args.labels
            || args.max_sum.len() < args.labels
            || args.min_diff.len() < args.labels
            || args.max_diff.len() < args.labels
            || args.min_sum_point.len() < args.labels
            || args.max_sum_point.len() < args.labels
            || args.min_diff_point.len() < args.labels
            || args.max_diff_point.len() < args.labels
            || args.points_seen.len() < args.labels;
        if args.min_sum.len() < args.labels {
            args.min_sum.resize(args.labels, i32::MAX);
        }
        if args.max_sum.len() < args.labels {
            args.max_sum.resize(args.labels, i32::MIN);
        }
        if args.min_diff.len() < args.labels {
            args.min_diff.resize(args.labels, i32::MAX);
        }
        if args.max_diff.len() < args.labels {
            args.max_diff.resize(args.labels, i32::MIN);
        }
        let zero = PointI { x: 0, y: 0 };
        if args.min_sum_point.len() < args.labels {
            args.min_sum_point.resize(args.labels, zero);
        }
        if args.max_sum_point.len() < args.labels {
            args.max_sum_point.resize(args.labels, zero);
        }
        if args.min_diff_point.len() < args.labels {
            args.min_diff_point.resize(args.labels, zero);
        }
        if args.max_diff_point.len() < args.labels {
            args.max_diff_point.resize(args.labels, zero);
        }
        if args.points_seen.len() < args.labels {
            args.points_seen.resize(args.labels, 0);
        }

        args.split_active[..args.labels].fill(0);

        ComponentBoundaryExtremaWorkspacePrepareReport {
            labels: args.labels,
            resized_active_flags,
            resized_extrema_slots,
        }
    }
}

impl Default for ComponentBoundaryExtremaWorkspacePreparer {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaWorkspacePrepareConfig)
    }
}

impl ComponentBoundaryExtremaWorkspacePrepareCleaner {
    pub fn new(config: ComponentBoundaryExtremaWorkspacePrepareCleanConfig) -> Self {
        Self {
            preparer: ComponentBoundaryExtremaWorkspacePreparer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaWorkspacePrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: ComponentBoundaryExtremaWorkspacePrepareCleanArgs<'_>,
        scratch: &mut ComponentBoundaryExtremaWorkspacePrepareCleanScratch,
    ) -> ComponentBoundaryExtremaWorkspacePrepareCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for ComponentBoundaryExtremaWorkspacePrepareCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaWorkspacePrepareConfig)
    }
}

impl ComponentBoundaryExtremaReadyReset {
    pub fn new(config: ComponentBoundaryExtremaReadyResetConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaReadyResetConfig {
        self.config
    }

    pub fn reset(
        &self,
        args: ComponentBoundaryExtremaReadyResetArgs<'_>,
        _scratch: &mut ComponentBoundaryExtremaReadyResetScratch,
    ) -> ComponentBoundaryExtremaReadyResetReport {
        let _ = self.config;
        let use_prebuilt_extrema = args.current_extrema_ready
            && args.min_sum.len() >= args.labels
            && args.max_sum.len() >= args.labels
            && args.min_diff.len() >= args.labels
            && args.max_diff.len() >= args.labels
            && args.points_seen.len() >= args.labels;
        let reset_extrema = !use_prebuilt_extrema;
        if reset_extrema {
            args.min_sum[..args.labels].fill(i32::MAX);
            args.max_sum[..args.labels].fill(i32::MIN);
            args.min_diff[..args.labels].fill(i32::MAX);
            args.max_diff[..args.labels].fill(i32::MIN);
            args.points_seen[..args.labels].fill(0);
        }

        ComponentBoundaryExtremaReadyResetReport {
            labels: args.labels,
            use_prebuilt_extrema,
            reset_extrema,
        }
    }
}

impl Default for ComponentBoundaryExtremaReadyReset {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaReadyResetConfig)
    }
}

impl ComponentBoundaryExtremaReadyResetCleaner {
    pub fn new(config: ComponentBoundaryExtremaReadyResetCleanConfig) -> Self {
        Self {
            resetter: ComponentBoundaryExtremaReadyReset::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaReadyResetCleanConfig {
        self.resetter.config()
    }

    pub fn reset(
        &self,
        args: ComponentBoundaryExtremaReadyResetCleanArgs<'_>,
        scratch: &mut ComponentBoundaryExtremaReadyResetCleanScratch,
    ) -> ComponentBoundaryExtremaReadyResetCleanReport {
        self.resetter.reset(args, scratch)
    }
}

impl Default for ComponentBoundaryExtremaReadyResetCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaReadyResetConfig)
    }
}

impl ComponentBoundaryHullChainBufferReserver {
    pub fn new(config: ComponentBoundaryHullChainBufferReserveConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryHullChainBufferReserveConfig {
        self.config
    }

    pub fn reserve(
        &self,
        args: ComponentBoundaryHullChainBufferReserveArgs<'_>,
        _scratch: &mut ComponentBoundaryHullChainBufferReserveScratch,
    ) -> ComponentBoundaryHullChainBufferReserveReport {
        if !self.config.enabled {
            return ComponentBoundaryHullChainBufferReserveReport {
                target_run_count: args.target_run_count,
                run_next_capacity: args.hull_run_next.capacity(),
                row_spans_capacity: args.hull_row_spans.capacity(),
                ..ComponentBoundaryHullChainBufferReserveReport::default()
            };
        }

        let reserved_run_next = args.hull_run_next.capacity() < args.target_run_count;
        if reserved_run_next {
            args.hull_run_next.reserve(args.target_run_count);
        }
        let reserved_row_spans = args.hull_row_spans.capacity() < args.target_run_count;
        if reserved_row_spans {
            args.hull_row_spans.reserve(args.target_run_count);
        }
        ComponentBoundaryHullChainBufferReserveReport {
            target_run_count: args.target_run_count,
            reserved_run_next,
            reserved_row_spans,
            run_next_capacity: args.hull_run_next.capacity(),
            row_spans_capacity: args.hull_row_spans.capacity(),
        }
    }
}

impl Default for ComponentBoundaryHullChainBufferReserver {
    fn default() -> Self {
        Self::new(ComponentBoundaryHullChainBufferReserveConfig::default())
    }
}

impl ComponentBoundaryHullChainBufferReserveCleaner {
    pub fn new(config: ComponentBoundaryHullChainBufferReserveCleanConfig) -> Self {
        Self {
            reserver: ComponentBoundaryHullChainBufferReserver::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryHullChainBufferReserveCleanConfig {
        self.reserver.config()
    }

    pub fn reserve(
        &self,
        args: ComponentBoundaryHullChainBufferReserveCleanArgs<'_>,
        scratch: &mut ComponentBoundaryHullChainBufferReserveCleanScratch,
    ) -> ComponentBoundaryHullChainBufferReserveCleanReport {
        self.reserver.reserve(args, scratch)
    }
}

impl Default for ComponentBoundaryHullChainBufferReserveCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryHullChainBufferReserveConfig::default())
    }
}

impl ComponentBoundaryCandidateRootListBuilder {
    pub fn new(config: ComponentBoundaryCandidateRootListConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryCandidateRootListConfig {
        self.config
    }

    pub fn build(
        &self,
        args: ComponentBoundaryCandidateRootListArgs<'_>,
        _scratch: &mut ComponentBoundaryCandidateRootListScratch,
    ) -> ComponentBoundaryCandidateRootListReport {
        if self.config.clear_dst {
            args.dst.clear();
        }
        if self.config.reserve_for_roots && args.dst.capacity() < args.roots.len() {
            args.dst
                .reserve(args.roots.len().saturating_sub(args.dst.capacity()));
        }

        let mut report = ComponentBoundaryCandidateRootListReport {
            visited_roots: args.roots.len(),
            ..ComponentBoundaryCandidateRootListReport::default()
        };
        for root in args.roots.iter().copied() {
            if root >= args.active_roots.len() || root >= args.hull_roots.len() {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            if args.active_roots[root] != 0 || args.hull_roots[root] != 0 {
                args.dst.push(root);
                report.candidate_roots = report.candidate_roots.saturating_add(1);
            }
        }
        report
    }
}

impl Default for ComponentBoundaryCandidateRootListBuilder {
    fn default() -> Self {
        Self::new(ComponentBoundaryCandidateRootListConfig::default())
    }
}

impl ComponentBoundaryCandidateRootListCleaner {
    pub fn new(config: ComponentBoundaryCandidateRootListCleanConfig) -> Self {
        Self {
            builder: ComponentBoundaryCandidateRootListBuilder::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryCandidateRootListCleanConfig {
        self.builder.config()
    }

    pub fn build(
        &self,
        args: ComponentBoundaryCandidateRootListCleanArgs<'_>,
        scratch: &mut ComponentBoundaryCandidateRootListCleanScratch,
    ) -> ComponentBoundaryCandidateRootListCleanReport {
        self.builder.build(args, scratch)
    }
}

impl Default for ComponentBoundaryCandidateRootListCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryCandidateRootListConfig::default())
    }
}

impl ComponentBoundaryCandidateRootRetainer {
    pub fn new(config: ComponentBoundaryCandidateRootRetainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryCandidateRootRetainConfig {
        self.config
    }

    pub fn retain(
        &self,
        args: ComponentBoundaryCandidateRootRetainArgs<'_>,
        _scratch: &mut ComponentBoundaryCandidateRootRetainScratch,
    ) -> ComponentBoundaryCandidateRootRetainReport {
        let _ = self.config;
        let visited_roots = args.roots.len();
        let active_roots = args.active_roots;
        let hull_roots = args.hull_roots;
        let mut skipped_roots = 0usize;
        args.roots.retain(|&root| {
            if root >= active_roots.len() || root >= hull_roots.len() {
                skipped_roots = skipped_roots.saturating_add(1);
                return false;
            }
            active_roots[root] != 0 || hull_roots[root] != 0
        });
        ComponentBoundaryCandidateRootRetainReport {
            visited_roots,
            retained_roots: args.roots.len(),
            skipped_roots,
        }
    }
}

impl Default for ComponentBoundaryCandidateRootRetainer {
    fn default() -> Self {
        Self::new(ComponentBoundaryCandidateRootRetainConfig)
    }
}

impl ComponentBoundaryCandidateRootRetainCleaner {
    pub fn new(config: ComponentBoundaryCandidateRootRetainCleanConfig) -> Self {
        Self {
            retainer: ComponentBoundaryCandidateRootRetainer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryCandidateRootRetainCleanConfig {
        self.retainer.config()
    }

    pub fn retain(
        &self,
        args: ComponentBoundaryCandidateRootRetainCleanArgs<'_>,
        scratch: &mut ComponentBoundaryCandidateRootRetainCleanScratch,
    ) -> ComponentBoundaryCandidateRootRetainCleanReport {
        self.retainer.retain(args, scratch)
    }
}

impl Default for ComponentBoundaryCandidateRootRetainCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryCandidateRootRetainConfig)
    }
}

impl ComponentBoundaryPreparedCandidateRootFlagsMarker {
    pub fn new(config: ComponentBoundaryPreparedCandidateRootFlagsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryPreparedCandidateRootFlagsConfig {
        self.config
    }

    pub fn mark(
        &self,
        args: ComponentBoundaryPreparedCandidateRootFlagsArgs<'_>,
        _scratch: &mut ComponentBoundaryPreparedCandidateRootFlagsScratch,
    ) -> ComponentBoundaryPreparedCandidateRootFlagsReport {
        let mut report = ComponentBoundaryPreparedCandidateRootFlagsReport {
            visited_roots: args.roots.len(),
            ..ComponentBoundaryPreparedCandidateRootFlagsReport::default()
        };
        for root in args.roots.iter().copied() {
            if root >= args.hull_roots.len()
                || root >= args.active_roots.len()
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let width = args.x1[root].saturating_sub(args.x0[root]);
            let height = args.y1[root].saturating_sub(args.y0[root]);
            if width < self.config.min_width || height < self.config.min_height {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            args.hull_roots[root] = 1;
            args.active_roots[root] = 0;
            report.marked_roots = report.marked_roots.saturating_add(1);
        }
        report
    }
}

impl Default for ComponentBoundaryPreparedCandidateRootFlagsMarker {
    fn default() -> Self {
        Self::new(ComponentBoundaryPreparedCandidateRootFlagsConfig::default())
    }
}

impl ComponentBoundaryPreparedCandidateRootFlagsCleaner {
    pub fn new(config: ComponentBoundaryPreparedCandidateRootFlagsCleanConfig) -> Self {
        Self {
            marker: ComponentBoundaryPreparedCandidateRootFlagsMarker::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryPreparedCandidateRootFlagsCleanConfig {
        self.marker.config()
    }

    pub fn mark(
        &self,
        args: ComponentBoundaryPreparedCandidateRootFlagsCleanArgs<'_>,
        scratch: &mut ComponentBoundaryPreparedCandidateRootFlagsCleanScratch,
    ) -> ComponentBoundaryPreparedCandidateRootFlagsCleanReport {
        self.marker.mark(args, scratch)
    }
}

impl Default for ComponentBoundaryPreparedCandidateRootFlagsCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryPreparedCandidateRootFlagsConfig::default())
    }
}

impl ComponentBoundaryRootRoleClassifyCleaner {
    pub fn new(config: ComponentBoundaryRootRoleClassifyCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootRoleClassifyCleanConfig {
        self.config
    }

    pub fn classify_into(
        &self,
        args: ComponentBoundaryRootRoleClassifyCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootRoleClassifyCleanScratch,
        active_roots: &mut [u8],
        hull_roots: &mut [u8],
        dst: &mut Vec<ComponentBoundaryRoot>,
    ) -> ComponentBoundaryRootRoleClassifyCleanReport {
        ComponentBoundaryRootRoleClassifier::new(self.config).classify_into(
            args,
            scratch,
            active_roots,
            hull_roots,
            dst,
        )
    }
}

impl ComponentRunBoundaryExtremaSelectCleaner {
    pub fn new(config: ComponentRunBoundaryExtremaSelectCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBoundaryExtremaSelectCleanConfig {
        self.config
    }

    pub fn select_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunBoundaryExtremaSelectCleanArgs<'_, R>,
        scratch: &mut ComponentRunBoundaryExtremaSelectCleanScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> EidosResult<ComponentRunBoundaryExtremaSelectCleanReport> {
        ComponentRunBoundaryExtremaSelector::new(self.config).select_into(args, scratch, dst)
    }
}

impl ComponentRunSubcomponentBoundaryExtremaBuilder {
    pub fn new(config: ComponentRunSubcomponentBoundaryExtremaBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunSubcomponentBoundaryExtremaBuildConfig {
        self.config
    }

    pub fn build<R>(
        &self,
        args: ComponentRunSubcomponentBoundaryExtremaBuildArgs<'_, R>,
        scratch: &mut ComponentRunSubcomponentBoundaryExtremaBuildScratch,
    ) -> EidosResult<ComponentRunSubcomponentBoundaryExtremaBuildReport>
    where
        R: ComponentRunSpanEntry,
    {
        args.parent.clear();
        args.x0.clear();
        args.y0.clear();
        args.x1.clear();
        args.y1.clear();
        args.pixels.clear();
        args.min_sum.clear();
        args.max_sum.clear();
        args.min_diff.clear();
        args.max_diff.clear();
        args.min_sum_point.clear();
        args.max_sum_point.clear();
        args.min_diff_point.clear();
        args.max_diff_point.clear();
        args.points_seen.clear();
        scratch.previous_runs.clear();
        scratch.current_runs.clear();

        if args.frame_width == 0
            || args.frame_height == 0
            || args.row_offsets.len() < args.frame_height.saturating_add(1)
        {
            return Ok(ComponentRunSubcomponentBoundaryExtremaBuildReport::default());
        }

        let row_appender =
            ComponentRowRunOnlineBoundsAppender::new(ComponentRowRunOnlineBoundsAppendConfig {
                merge_gap: 0,
                touching_merges: self.config.touching_merges,
            });
        let mut report = ComponentRunSubcomponentBoundaryExtremaBuildReport::default();

        for y in 0..args.frame_height {
            core::mem::swap(&mut scratch.previous_runs, &mut scratch.current_runs);
            scratch.current_runs.clear();
            let mut previous_start = 0usize;
            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());

            for run in args.runs[row_start..row_end].iter().copied() {
                report.visited_runs = report.visited_runs.saturating_add(1);
                let source_label = run.component_label();
                let source_root = if args.source_labels_rooted {
                    source_label
                } else {
                    TraceComponentLabelResolveCleaner::default()
                        .find_readonly(
                            TraceComponentLabelResolveCleanArgs {
                                parent: args.source_parent,
                                label: source_label,
                            },
                            &mut scratch.label_resolve,
                        )
                        .root
                };
                if source_root >= args.active_source_roots.len()
                    || args.active_source_roots[source_root] == 0
                {
                    continue;
                }

                let x0 = run.component_x0().min(args.frame_width);
                let x1 = run.component_x1().min(args.frame_width);
                if x0 >= x1 {
                    continue;
                }
                report.accepted_runs = report.accepted_runs.saturating_add(1);

                let append_report = row_appender.append(
                    ComponentRowRunOnlineBoundsAppendArgs {
                        y,
                        x0,
                        x1,
                        previous_runs: scratch.previous_runs.as_slice(),
                        current_runs: &mut scratch.current_runs,
                        previous_start: &mut previous_start,
                        parent: &mut *args.parent,
                        component_x0: &mut *args.x0,
                        component_y0: &mut *args.y0,
                        component_x1: &mut *args.x1,
                        component_y1: &mut *args.y1,
                        component_pixels: &mut *args.pixels,
                    },
                    &mut scratch.row_append,
                )?;
                if !append_report.appended {
                    continue;
                }
                report.appended_runs = report.appended_runs.saturating_add(1);
                let label = append_report.label;
                while args.min_sum.len() <= label {
                    args.min_sum.push(i32::MAX);
                    args.max_sum.push(i32::MIN);
                    args.min_diff.push(i32::MAX);
                    args.max_diff.push(i32::MIN);
                    args.min_sum_point.push(PointI { x: 0, y: 0 });
                    args.max_sum_point.push(PointI { x: 0, y: 0 });
                    args.min_diff_point.push(PointI { x: 0, y: 0 });
                    args.max_diff_point.push(PointI { x: 0, y: 0 });
                    args.points_seen.push(0);
                }
                if ClippedBoundaryExtremaRunUpdater::default()
                    .update(
                        ClippedBoundaryExtremaRunUpdateArgs {
                            root: label,
                            y,
                            x0,
                            x1,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            min_sum: &mut *args.min_sum,
                            max_sum: &mut *args.max_sum,
                            min_diff: &mut *args.min_diff,
                            max_diff: &mut *args.max_diff,
                            min_sum_point: &mut *args.min_sum_point,
                            max_sum_point: &mut *args.max_sum_point,
                            min_diff_point: &mut *args.min_diff_point,
                            max_diff_point: &mut *args.max_diff_point,
                            points_seen: &mut *args.points_seen,
                        },
                        &mut scratch.extrema_update,
                    )
                    .updated
                {
                    report.extrema_updates = report.extrema_updates.saturating_add(1);
                }
                for union in scratch.row_append.unions.iter().copied() {
                    if BoundaryExtremaSlotMerger::default()
                        .merge(
                            BoundaryExtremaSlotMergeArgs {
                                keep: union.keep,
                                drop: union.drop,
                                min_sum: &mut *args.min_sum,
                                max_sum: &mut *args.max_sum,
                                min_diff: &mut *args.min_diff,
                                max_diff: &mut *args.max_diff,
                                min_sum_point: &mut *args.min_sum_point,
                                max_sum_point: &mut *args.max_sum_point,
                                min_diff_point: &mut *args.min_diff_point,
                                max_diff_point: &mut *args.max_diff_point,
                                points_seen: &mut *args.points_seen,
                            },
                            &mut scratch.slot_merge,
                        )
                        .merged
                    {
                        report.merged_slots = report.merged_slots.saturating_add(1);
                    }
                }
            }
        }

        report.components = args.parent.len();
        Ok(report)
    }
}

impl Default for ComponentRunSubcomponentBoundaryExtremaBuilder {
    fn default() -> Self {
        Self::new(ComponentRunSubcomponentBoundaryExtremaBuildConfig::default())
    }
}

impl ComponentRunSubcomponentBoundaryExtremaBuildCleaner {
    pub fn new(config: ComponentRunSubcomponentBoundaryExtremaBuildCleanConfig) -> Self {
        Self {
            builder: ComponentRunSubcomponentBoundaryExtremaBuilder::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunSubcomponentBoundaryExtremaBuildCleanConfig {
        self.builder.config()
    }

    pub fn build<R>(
        &self,
        args: ComponentRunSubcomponentBoundaryExtremaBuildCleanArgs<'_, R>,
        scratch: &mut ComponentRunSubcomponentBoundaryExtremaBuildCleanScratch,
    ) -> EidosResult<ComponentRunSubcomponentBoundaryExtremaBuildCleanReport>
    where
        R: ComponentRunSpanEntry,
    {
        self.builder.build(args, scratch)
    }
}

impl Default for ComponentRunSubcomponentBoundaryExtremaBuildCleaner {
    fn default() -> Self {
        Self::new(ComponentRunSubcomponentBoundaryExtremaBuildConfig::default())
    }
}

impl ComponentRunBoundaryExtremaSlotRebuilder {
    pub fn new(config: ComponentRunBoundaryExtremaSlotRebuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBoundaryExtremaSlotRebuildConfig {
        self.config
    }

    pub fn rebuild<R>(
        &self,
        args: ComponentRunBoundaryExtremaSlotRebuildArgs<'_, R>,
        scratch: &mut ComponentRunBoundaryExtremaSlotRebuildScratch,
    ) -> ComponentRunBoundaryExtremaSlotRebuildReport
    where
        R: ComponentRunSpanEntry,
    {
        let _ = self.config;
        let mut report = ComponentRunBoundaryExtremaSlotRebuildReport {
            active_roots: args
                .active_roots
                .iter()
                .filter(|active| **active != 0)
                .count(),
            visited_runs: args.runs.len(),
            ..ComponentRunBoundaryExtremaSlotRebuildReport::default()
        };

        for (root, active) in args.active_roots.iter().copied().enumerate() {
            if active == 0
                || root >= args.min_sum.len()
                || root >= args.max_sum.len()
                || root >= args.min_diff.len()
                || root >= args.max_diff.len()
                || root >= args.min_sum_point.len()
                || root >= args.max_sum_point.len()
                || root >= args.min_diff_point.len()
                || root >= args.max_diff_point.len()
                || root >= args.points_seen.len()
            {
                continue;
            }
            crate::reset_boundary_extrema_slot_vector_root(
                root,
                &mut *args.min_sum,
                &mut *args.max_sum,
                &mut *args.min_diff,
                &mut *args.max_diff,
                &mut *args.min_sum_point,
                &mut *args.max_sum_point,
                &mut *args.min_diff_point,
                &mut *args.max_diff_point,
                &mut *args.points_seen,
            );
        }

        for run in args.runs.iter().copied() {
            let label = run.component_label();
            let root = if args.labels_rooted {
                label
            } else {
                TraceComponentLabelResolveCleaner::default()
                    .find_readonly(
                        TraceComponentLabelResolveCleanArgs {
                            parent: args.parent,
                            label,
                        },
                        &mut scratch.label_resolve,
                    )
                    .root
            };
            if root >= args.active_roots.len() || args.active_roots[root] == 0 {
                report.skipped_runs = report.skipped_runs.saturating_add(1);
                continue;
            }
            if ClippedBoundaryExtremaRunUpdater::default()
                .update(
                    ClippedBoundaryExtremaRunUpdateArgs {
                        root,
                        y: run.component_y(),
                        x0: run.component_x0(),
                        x1: run.component_x1(),
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        min_sum: &mut *args.min_sum,
                        max_sum: &mut *args.max_sum,
                        min_diff: &mut *args.min_diff,
                        max_diff: &mut *args.max_diff,
                        min_sum_point: &mut *args.min_sum_point,
                        max_sum_point: &mut *args.max_sum_point,
                        min_diff_point: &mut *args.min_diff_point,
                        max_diff_point: &mut *args.max_diff_point,
                        points_seen: &mut *args.points_seen,
                    },
                    &mut scratch.extrema_update,
                )
                .updated
            {
                report.updated_runs = report.updated_runs.saturating_add(1);
            } else {
                report.skipped_runs = report.skipped_runs.saturating_add(1);
            }
        }

        report
    }
}

impl Default for ComponentRunBoundaryExtremaSlotRebuilder {
    fn default() -> Self {
        Self::new(ComponentRunBoundaryExtremaSlotRebuildConfig)
    }
}

impl ComponentRunBoundaryExtremaSlotRebuildCleaner {
    pub fn new(config: ComponentRunBoundaryExtremaSlotRebuildCleanConfig) -> Self {
        Self {
            rebuilder: ComponentRunBoundaryExtremaSlotRebuilder::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunBoundaryExtremaSlotRebuildCleanConfig {
        self.rebuilder.config()
    }

    pub fn rebuild<R>(
        &self,
        args: ComponentRunBoundaryExtremaSlotRebuildCleanArgs<'_, R>,
        scratch: &mut ComponentRunBoundaryExtremaSlotRebuildCleanScratch,
    ) -> ComponentRunBoundaryExtremaSlotRebuildCleanReport
    where
        R: ComponentRunSpanEntry,
    {
        self.rebuilder.rebuild(args, scratch)
    }
}

impl Default for ComponentRunBoundaryExtremaSlotRebuildCleaner {
    fn default() -> Self {
        Self::new(ComponentRunBoundaryExtremaSlotRebuildConfig)
    }
}

impl ComponentBoundaryExtremaRebuildMaybeCleaner {
    pub fn new(config: ComponentBoundaryExtremaRebuildMaybeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaRebuildMaybeCleanConfig {
        self.config
    }

    pub fn rebuild<R, S>(
        &self,
        args: ComponentBoundaryExtremaRebuildMaybeCleanArgs<'_, R, S>,
        scratch: &mut ComponentBoundaryExtremaRebuildMaybeCleanScratch,
    ) -> ComponentBoundaryExtremaRebuildMaybeCleanReport
    where
        R: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        let _ = self.config;
        if !args.rebuild {
            return ComponentBoundaryExtremaRebuildMaybeCleanReport::default();
        }

        let use_hull_spans = args.geometry_ready
            && args.run_heads.len() >= args.labels
            && args.run_next.len() >= args.row_spans.len();
        if use_hull_spans {
            let report = HullRowSpanChainBoundaryExtremaRebuilder::new(
                HullRowSpanChainBoundaryExtremaRebuildConfig,
            )
            .rebuild(
                HullRowSpanChainBoundaryExtremaRebuildArgs {
                    roots: args.roots,
                    no_span: args.no_span,
                    run_heads: args.run_heads,
                    run_next: args.run_next,
                    row_spans: args.row_spans,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                },
                &mut scratch.hull_spans,
            );
            return ComponentBoundaryExtremaRebuildMaybeCleanReport {
                rebuilt: true,
                source: ComponentBoundaryExtremaRebuildSource::HullSpans,
                hull_span_report: Some(report),
                run_report: None,
            };
        }

        let report = ComponentRunBoundaryExtremaSlotRebuilder::new(
            ComponentRunBoundaryExtremaSlotRebuildConfig,
        )
        .rebuild(
            ComponentRunBoundaryExtremaSlotRebuildArgs {
                runs: args.runs,
                parent: args.parent,
                labels_rooted: args.labels_rooted,
                active_roots: args.active_roots,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
                min_sum: args.min_sum,
                max_sum: args.max_sum,
                min_diff: args.min_diff,
                max_diff: args.max_diff,
                min_sum_point: args.min_sum_point,
                max_sum_point: args.max_sum_point,
                min_diff_point: args.min_diff_point,
                max_diff_point: args.max_diff_point,
                points_seen: args.points_seen,
            },
            &mut scratch.runs,
        );
        ComponentBoundaryExtremaRebuildMaybeCleanReport {
            rebuilt: true,
            source: ComponentBoundaryExtremaRebuildSource::Runs,
            hull_span_report: None,
            run_report: Some(report),
        }
    }
}

impl Default for ComponentBoundaryExtremaRebuildMaybeCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaRebuildMaybeConfig)
    }
}

impl ComponentBoundaryHybridSubcomponentPartitioner {
    pub fn new(config: ComponentBoundaryHybridSubcomponentPartitionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryHybridSubcomponentPartitionConfig {
        self.config
    }

    pub fn partition_into(
        &self,
        args: ComponentBoundaryHybridSubcomponentPartitionArgs<'_>,
        _scratch: &mut ComponentBoundaryHybridSubcomponentPartitionScratch,
        slot_roots: &mut Vec<usize>,
    ) -> ComponentBoundaryHybridSubcomponentPartitionReport {
        let mut report = ComponentBoundaryHybridSubcomponentPartitionReport {
            visited_roots: args.roots.len(),
            ..ComponentBoundaryHybridSubcomponentPartitionReport::default()
        };

        for root in args.roots.iter().copied() {
            if root >= args.active_roots.len()
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
                || root >= args.pixels.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            if args.active_roots[root] == 0 {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }

            let width = args.x1[root].saturating_sub(args.x0[root]);
            let height = args.y1[root].saturating_sub(args.y0[root]);
            let bbox_area = width.saturating_mul(height);
            let density_x1000 = args.pixels[root]
                .saturating_mul(1000)
                .checked_div(bbox_area)
                .unwrap_or(0);
            let use_subcomponent = bbox_area >= self.config.min_bbox_area
                && width >= self.config.min_side
                && height >= self.config.min_side
                && density_x1000 <= self.config.max_density_x1000;

            if use_subcomponent {
                report.subcomponent_roots = report.subcomponent_roots.saturating_add(1);
            } else {
                args.active_roots[root] = 0;
                slot_roots.push(root);
                report.slot_roots = report.slot_roots.saturating_add(1);
            }
        }

        report
    }
}

impl Default for ComponentBoundaryHybridSubcomponentPartitioner {
    fn default() -> Self {
        Self::new(ComponentBoundaryHybridSubcomponentPartitionConfig::default())
    }
}

impl ComponentBoundaryHybridSubcomponentPartitionCleaner {
    pub fn new(config: ComponentBoundaryHybridSubcomponentPartitionCleanConfig) -> Self {
        Self {
            partitioner: ComponentBoundaryHybridSubcomponentPartitioner::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryHybridSubcomponentPartitionCleanConfig {
        self.partitioner.config()
    }

    pub fn partition_into(
        &self,
        args: ComponentBoundaryHybridSubcomponentPartitionCleanArgs<'_>,
        scratch: &mut ComponentBoundaryHybridSubcomponentPartitionCleanScratch,
        slot_roots: &mut Vec<usize>,
    ) -> ComponentBoundaryHybridSubcomponentPartitionCleanReport {
        self.partitioner.partition_into(args, scratch, slot_roots)
    }
}

impl Default for ComponentBoundaryHybridSubcomponentPartitionCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryHybridSubcomponentPartitionConfig::default())
    }
}

impl ComponentBoundaryExtremaRootFilter {
    pub fn new(config: ComponentBoundaryExtremaRootFilterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaRootFilterConfig {
        self.config
    }

    pub fn select_into(
        &self,
        args: ComponentBoundaryExtremaRootFilterArgs<'_>,
        _scratch: &mut ComponentBoundaryExtremaRootFilterScratch,
        dst: &mut Vec<usize>,
    ) -> ComponentBoundaryExtremaRootFilterReport {
        let mut report = ComponentBoundaryExtremaRootFilterReport {
            visited_labels: args.parent.len(),
            ..ComponentBoundaryExtremaRootFilterReport::default()
        };

        for label in 0..args.parent.len() {
            if args.parent[label] != label || label >= args.pixels.len() || args.pixels[label] == 0
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            if label >= args.x0.len()
                || label >= args.y0.len()
                || label >= args.x1.len()
                || label >= args.y1.len()
                || label >= args.points_seen.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }

            let width = args.x1[label].saturating_sub(args.x0[label]);
            let height = args.y1[label].saturating_sub(args.y0[label]);
            if width < self.config.min_side || height < self.config.min_side {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            if width.saturating_mul(height) < self.config.min_bbox_area {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let bbox = HalfOpenBoxU {
                x0: args.x0[label],
                y0: args.y0[label],
                x1: args.x1[label],
                y1: args.y1[label],
            };
            if self.config.require_roi_intersection
                && !args
                    .rois
                    .iter()
                    .copied()
                    .any(|roi| roi.intersection_area(bbox) > 0)
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            if args.points_seen[label] < self.config.min_points_seen {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }

            dst.push(label);
            report.selected_roots = report.selected_roots.saturating_add(1);
        }

        report
    }
}

impl Default for ComponentBoundaryExtremaRootFilter {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaRootFilterConfig::default())
    }
}

impl ComponentBoundaryExtremaRootFilterCleaner {
    pub fn new(config: ComponentBoundaryExtremaRootFilterCleanConfig) -> Self {
        Self {
            filter: ComponentBoundaryExtremaRootFilter::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaRootFilterCleanConfig {
        self.filter.config()
    }

    pub fn select_into(
        &self,
        args: ComponentBoundaryExtremaRootFilterCleanArgs<'_>,
        scratch: &mut ComponentBoundaryExtremaRootFilterCleanScratch,
        dst: &mut Vec<usize>,
    ) -> ComponentBoundaryExtremaRootFilterCleanReport {
        self.filter.select_into(args, scratch, dst)
    }
}

impl Default for ComponentBoundaryExtremaRootFilterCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaRootFilterConfig::default())
    }
}

impl ComponentBoundaryRootTraceFlagsPreparer {
    pub fn new(config: ComponentBoundaryRootTraceFlagsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootTraceFlagsConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: ComponentBoundaryRootTraceFlagsArgs<'_>,
        scratch: &mut ComponentBoundaryRootTraceFlagsScratch,
    ) -> ComponentBoundaryRootTraceFlagsReport {
        if args.active_extrema_bits.len() < args.label_count {
            args.active_extrema_bits.resize(args.label_count, 0);
        }
        args.active_extrema_bits[..args.label_count].fill(0);

        if self.config.packed_run_flags {
            if args.support_bits.len() < args.label_count {
                args.support_bits.resize(args.label_count, 0);
            }
            args.support_bits[..args.label_count].fill(0);
        }

        let mut report = ComponentBoundaryRootTraceFlagsReport {
            visited_roots: args.roots.len(),
            ..ComponentBoundaryRootTraceFlagsReport::default()
        };

        for root in args.roots.iter().copied() {
            if root >= args.label_count
                || root >= args.hull_roots.len()
                || root >= args.active_roots.len()
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }

            let hull_candidate = args.hull_roots[root] != 0;
            let extrema_candidate =
                args.active_roots[root] != 0 || (self.config.hull_extrema && hull_candidate);
            let bbox_allowed = ComponentBoundaryBboxActiveExtremaGateCleaner::new(
                ComponentBoundaryBboxActiveExtremaGateConfig {
                    force_bbox_active_extrema: self.config.force_bbox_active_extrema,
                    active_min_area: self.config.bbox_active_min_area,
                    active_max_area: self.config.bbox_active_max_area,
                },
            )
            .evaluate(
                ComponentBoundaryBboxActiveExtremaGateArgs {
                    x0: args.x0[root],
                    y0: args.y0[root],
                    x1: args.x1[root],
                    y1: args.y1[root],
                },
                &mut scratch.area_range,
            )
            .passed;
            let active = !self.config.active_bbox_only
                && extrema_candidate
                && !self.config.firstpass_extrema
                && !self.config.prebuilt_extrema
                && (self.config.hull_extrema
                    || self.config.append_active_geom_alternates
                    || bbox_allowed);

            report.hull_candidate_roots = report
                .hull_candidate_roots
                .saturating_add(usize::from(hull_candidate));
            report.extrema_candidate_roots = report
                .extrema_candidate_roots
                .saturating_add(usize::from(extrema_candidate));
            report.active_roots = report.active_roots.saturating_add(usize::from(active));
            args.active_extrema_bits[root] = u8::from(active);
            if self.config.packed_run_flags {
                args.support_bits[root] = u8::from(hull_candidate) | (u8::from(active) << 1);
                report.support_bits_written = report.support_bits_written.saturating_add(1);
            }
        }

        report
    }
}

impl Default for ComponentBoundaryRootTraceFlagsPreparer {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootTraceFlagsConfig::default())
    }
}

impl ComponentBoundaryRootTraceFlagsCleaner {
    pub fn new(config: ComponentBoundaryRootTraceFlagsCleanConfig) -> Self {
        Self {
            preparer: ComponentBoundaryRootTraceFlagsPreparer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRootTraceFlagsCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: ComponentBoundaryRootTraceFlagsCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootTraceFlagsCleanScratch,
    ) -> ComponentBoundaryRootTraceFlagsCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for ComponentBoundaryRootTraceFlagsCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootTraceFlagsConfig::default())
    }
}

impl ComponentBoundaryActiveExtremaQuadEmitter {
    pub fn new(config: ComponentBoundaryActiveExtremaQuadEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryActiveExtremaQuadEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: ComponentBoundaryActiveExtremaQuadEmitArgs<'_>,
        scratch: &mut ComponentBoundaryActiveExtremaQuadEmitScratch,
    ) -> ComponentBoundaryActiveExtremaQuadEmitReport {
        args.dst.clear();
        args.dst.reserve(args.roots.len().saturating_mul(2));
        let mut report = ComponentBoundaryActiveExtremaQuadEmitReport {
            visited_roots: args.roots.len(),
            ..ComponentBoundaryActiveExtremaQuadEmitReport::default()
        };
        let bbox_gate = ComponentBoundaryBboxActiveExtremaGate::new(self.config.bbox_gate);
        let mut active_extrema_quad_index = 0usize;

        for &root in args.roots {
            if root >= args.active_roots.len()
                || root >= args.hull_roots.len()
                || root >= args.x0.len()
                || root >= args.y0.len()
                || root >= args.x1.len()
                || root >= args.y1.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let hull_extrema_candidate = self.config.hull_extrema && args.hull_roots[root] != 0;
            if args.active_roots[root] == 0 && !hull_extrema_candidate {
                continue;
            }
            let active_extrema_allowed = (!self.config.active_bbox_only
                && bbox_gate
                    .evaluate(
                        ComponentBoundaryBboxActiveExtremaGateArgs {
                            x0: args.x0[root],
                            y0: args.y0[root],
                            x1: args.x1[root],
                            y1: args.y1[root],
                        },
                        &mut scratch.bbox_gate,
                    )
                    .passed)
                || hull_extrema_candidate;
            let active_quad = if active_extrema_quad_index < args.active_extrema_quads.len()
                && args.active_extrema_quads[active_extrema_quad_index].root == root
            {
                let quad = args.active_extrema_quads[active_extrema_quad_index].quad;
                active_extrema_quad_index = active_extrema_quad_index.saturating_add(1);
                Some(quad)
            } else {
                None
            };
            let quad = if active_extrema_allowed {
                if let Some(quad) = active_quad {
                    quad
                } else {
                    continue;
                }
            } else if self.config.bbox_active_extrema {
                ContourExtremaQuad {
                    corners: point_quad_i_from_bounds(
                        args.x0[root].min(args.frame_width) as i32,
                        args.y0[root].min(args.frame_height) as i32,
                        args.x1[root].min(args.frame_width) as i32,
                        args.y1[root].min(args.frame_height) as i32,
                    ),
                }
            } else {
                continue;
            };
            if !self.config.filter_basic || point_quad_i_passes_basic_filters(quad.corners) {
                args.dst.push(ComponentBoundaryActiveExtremaQuadCandidate {
                    root,
                    quad,
                    append_sliver_variants: true,
                });
                report.emitted_quads = report.emitted_quads.saturating_add(1);
            }
            if self.config.append_active_geom_alternates
                && !active_extrema_allowed
                && let Some(active_quad) = active_quad
                && (!self.config.filter_basic
                    || point_quad_i_passes_basic_filters(active_quad.corners))
            {
                args.dst.push(ComponentBoundaryActiveExtremaQuadCandidate {
                    root,
                    quad: active_quad,
                    append_sliver_variants: false,
                });
                report.emitted_alternates = report.emitted_alternates.saturating_add(1);
            }
        }

        report
    }
}

impl Default for ComponentBoundaryActiveExtremaQuadEmitter {
    fn default() -> Self {
        Self::new(ComponentBoundaryActiveExtremaQuadEmitConfig::default())
    }
}

impl ComponentBoundaryActiveExtremaQuadEmitCleaner {
    pub fn new(config: ComponentBoundaryActiveExtremaQuadEmitCleanConfig) -> Self {
        Self {
            emitter: ComponentBoundaryActiveExtremaQuadEmitter::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryActiveExtremaQuadEmitCleanConfig {
        self.emitter.config()
    }

    pub fn emit(
        &self,
        args: ComponentBoundaryActiveExtremaQuadEmitCleanArgs<'_>,
        scratch: &mut ComponentBoundaryActiveExtremaQuadEmitCleanScratch,
    ) -> ComponentBoundaryActiveExtremaQuadEmitCleanReport {
        self.emitter.emit(args, scratch)
    }
}

impl Default for ComponentBoundaryActiveExtremaQuadEmitCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryActiveExtremaQuadEmitConfig::default())
    }
}

impl ComponentBoundaryBboxActiveExtremaGate {
    pub fn new(config: ComponentBoundaryBboxActiveExtremaGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryBboxActiveExtremaGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: ComponentBoundaryBboxActiveExtremaGateArgs,
        scratch: &mut ComponentBoundaryBboxActiveExtremaGateScratch,
    ) -> ComponentBoundaryBboxActiveExtremaGateReport {
        if self.config.force_bbox_active_extrema
            && self.config.active_min_area == 0
            && self.config.active_max_area == 0
        {
            return ComponentBoundaryBboxActiveExtremaGateReport {
                passed: false,
                rejected_empty_forced_range: true,
            };
        }

        let passed = HalfOpenBoxAreaRangeGateCleaner::new(HalfOpenBoxAreaRangeGateCleanConfig {
            enabled: self.config.force_bbox_active_extrema,
            min_area: self.config.active_min_area,
            max_area: self.config.active_max_area,
        })
        .evaluate(
            HalfOpenBoxAreaRangeGateArgs {
                bbox: HalfOpenBoxU {
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                },
            },
            &mut scratch.area_range,
        )
        .passed;

        ComponentBoundaryBboxActiveExtremaGateReport {
            passed,
            rejected_empty_forced_range: false,
        }
    }
}

impl Default for ComponentBoundaryBboxActiveExtremaGate {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxActiveExtremaGateConfig::default())
    }
}

impl ComponentBoundaryBboxActiveExtremaGateCleaner {
    pub fn new(config: ComponentBoundaryBboxActiveExtremaGateCleanConfig) -> Self {
        Self {
            gate: ComponentBoundaryBboxActiveExtremaGate::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryBboxActiveExtremaGateCleanConfig {
        self.gate.config()
    }

    pub fn evaluate(
        &self,
        args: ComponentBoundaryBboxActiveExtremaGateCleanArgs,
        scratch: &mut ComponentBoundaryBboxActiveExtremaGateCleanScratch,
    ) -> ComponentBoundaryBboxActiveExtremaGateCleanReport {
        self.gate.evaluate(args, scratch)
    }
}

impl Default for ComponentBoundaryBboxActiveExtremaGateCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryBboxActiveExtremaGateConfig::default())
    }
}

impl ComponentBoundaryQuadBufferPreparer {
    pub fn new(config: ComponentBoundaryQuadBufferPrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryQuadBufferPrepareConfig {
        self.config
    }

    pub fn prepare<Q>(
        &self,
        args: ComponentBoundaryQuadBufferPrepareArgs<'_, Q>,
        _scratch: &mut ComponentBoundaryQuadBufferPrepareScratch,
    ) -> ComponentBoundaryQuadBufferPrepareReport {
        if self.config.clear {
            args.quads.clear();
        }
        let reserved =
            self.config.reserve_for_target && args.quads.capacity() < args.target_quad_count;
        if reserved {
            args.quads.reserve(args.target_quad_count);
        }
        ComponentBoundaryQuadBufferPrepareReport {
            target_quad_count: args.target_quad_count,
            cleared: self.config.clear,
            reserved,
            capacity_after: args.quads.capacity(),
        }
    }
}

impl Default for ComponentBoundaryQuadBufferPreparer {
    fn default() -> Self {
        Self::new(ComponentBoundaryQuadBufferPrepareConfig::default())
    }
}

impl ComponentBoundaryQuadBufferPrepareCleaner {
    pub fn new(config: ComponentBoundaryQuadBufferPrepareCleanConfig) -> Self {
        Self {
            preparer: ComponentBoundaryQuadBufferPreparer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryQuadBufferPrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare<Q>(
        &self,
        args: ComponentBoundaryQuadBufferPrepareCleanArgs<'_, Q>,
        scratch: &mut ComponentBoundaryQuadBufferPrepareCleanScratch,
    ) -> ComponentBoundaryQuadBufferPrepareCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for ComponentBoundaryQuadBufferPrepareCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryQuadBufferPrepareConfig::default())
    }
}

impl BoundaryExtremaSlotQuadBatchAppender {
    pub fn new(config: BoundaryExtremaSlotQuadBatchAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaSlotQuadBatchAppendConfig {
        self.config
    }

    pub fn append<T>(
        &self,
        args: BoundaryExtremaSlotQuadBatchAppendArgs<'_, T>,
        scratch: &mut BoundaryExtremaSlotQuadBatchAppendScratch,
    ) -> BoundaryExtremaSlotQuadBatchAppendReport
    where
        T: From<[PointI; 4]>,
    {
        let prepare =
            ComponentBoundaryQuadBufferPreparer::new(ComponentBoundaryQuadBufferPrepareConfig {
                clear: self.config.clear_quads,
                reserve_for_target: self.config.reserve_quads_for_target,
            })
            .prepare(
                ComponentBoundaryQuadBufferPrepareArgs {
                    target_quad_count: self.config.target_quad_count,
                    quads: &mut *args.quads,
                },
                &mut scratch.prepare,
            );
        let batch = BoundaryExtremaSlotQuadBatchFinder::default().find_into(
            BoundaryExtremaSlotQuadBatchArgs {
                roots: args.roots,
                active_roots: args.active_roots,
                skip_roots: args.skip_roots,
                min_sum_point: args.min_sum_point,
                max_sum_point: args.max_sum_point,
                min_diff_point: args.min_diff_point,
                max_diff_point: args.max_diff_point,
                points_seen: args.points_seen,
            },
            &mut scratch.batch,
            &mut *args.quads,
        );
        let append = ComponentBoundaryExtremaQuadItemsAppender::new(
            ComponentBoundaryExtremaQuadItemsAppendConfig {
                filter_basic: self.config.filter_basic,
                reserve_for_source: self.config.reserve_items_for_source,
            },
        )
        .append(
            ComponentBoundaryExtremaQuadItemsAppendArgs {
                quads: args.quads.as_slice(),
                items: args.items,
            },
            &mut scratch.append,
        );
        BoundaryExtremaSlotQuadBatchAppendReport {
            prepare,
            batch,
            append,
        }
    }
}

impl Default for BoundaryExtremaSlotQuadBatchAppender {
    fn default() -> Self {
        Self::new(BoundaryExtremaSlotQuadBatchAppendConfig::default())
    }
}

impl BoundaryExtremaSlotQuadBatchAppendCleaner {
    pub fn new(config: BoundaryExtremaSlotQuadBatchAppendCleanConfig) -> Self {
        Self {
            appender: BoundaryExtremaSlotQuadBatchAppender::new(config),
        }
    }

    pub fn config(&self) -> BoundaryExtremaSlotQuadBatchAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<T>(
        &self,
        args: BoundaryExtremaSlotQuadBatchAppendCleanArgs<'_, T>,
        scratch: &mut BoundaryExtremaSlotQuadBatchAppendCleanScratch,
    ) -> BoundaryExtremaSlotQuadBatchAppendCleanReport
    where
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for BoundaryExtremaSlotQuadBatchAppendCleaner {
    fn default() -> Self {
        Self::new(BoundaryExtremaSlotQuadBatchAppendConfig::default())
    }
}

impl ComponentBoundaryRootRegistrar {
    pub fn new(config: ComponentBoundaryRootRegisterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootRegisterConfig {
        self.config
    }

    pub fn register(
        &self,
        args: ComponentBoundaryRootRegisterArgs<'_>,
        _scratch: &mut ComponentBoundaryRootRegisterScratch,
    ) -> ComponentBoundaryRootRegisterReport {
        let root = args.root;
        let labels = args
            .label_count
            .min(args.seen_roots.len())
            .min(args.min_sum.len())
            .min(args.max_sum.len())
            .min(args.min_diff.len())
            .min(args.max_diff.len())
            .min(args.min_sum_point.len())
            .min(args.max_sum_point.len())
            .min(args.min_diff_point.len())
            .min(args.max_diff_point.len())
            .min(args.points_seen.len())
            .min(args.hull_run_heads.len())
            .min(args.hull_run_tails.len())
            .min(args.hull_span_counts.len());
        if root >= labels {
            return ComponentBoundaryRootRegisterReport {
                inserted: false,
                skipped: true,
            };
        }
        if args.seen_roots[root] != 0 {
            return ComponentBoundaryRootRegisterReport {
                inserted: false,
                skipped: false,
            };
        }

        args.seen_roots[root] = 1;
        args.touched_roots.push(root);
        reset_boundary_extrema_slot_vector_root(
            root,
            args.min_sum,
            args.max_sum,
            args.min_diff,
            args.max_diff,
            args.min_sum_point,
            args.max_sum_point,
            args.min_diff_point,
            args.max_diff_point,
            args.points_seen,
        );

        if self.config.reset_root_chain {
            if let Some(root_run_heads) = args.root_run_heads
                && root < root_run_heads.len()
            {
                root_run_heads[root] = args.no_run;
            }
            if let Some(root_run_tails) = args.root_run_tails
                && root < root_run_tails.len()
            {
                root_run_tails[root] = args.no_run;
            }
        }
        args.hull_run_heads[root] = args.no_run;
        args.hull_run_tails[root] = args.no_run;
        args.hull_span_counts[root] = 0;

        ComponentBoundaryRootRegisterReport {
            inserted: true,
            skipped: false,
        }
    }
}

impl Default for ComponentBoundaryRootRegistrar {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootRegisterConfig::default())
    }
}

impl ComponentBoundaryRootRegisterCleaner {
    pub fn new(config: ComponentBoundaryRootRegisterCleanConfig) -> Self {
        Self {
            registrar: ComponentBoundaryRootRegistrar::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRootRegisterCleanConfig {
        self.registrar.config()
    }

    pub fn register(
        &self,
        args: ComponentBoundaryRootRegisterCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootRegisterCleanScratch,
    ) -> ComponentBoundaryRootRegisterCleanReport {
        self.registrar.register(args, scratch)
    }
}

impl Default for ComponentBoundaryRootRegisterCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootRegisterConfig::default())
    }
}

impl ComponentBoundaryRootBoundsRegistrar {
    pub fn new(config: ComponentBoundaryRootBoundsRegisterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryRootBoundsRegisterConfig {
        self.config
    }

    pub fn register_bounds(
        &self,
        mut args: ComponentBoundaryRootBoundsRegisterArgs<'_>,
        scratch: &mut ComponentBoundaryRootBoundsRegisterScratch,
    ) -> ComponentBoundaryRootBoundsRegisterReport {
        let mut report = ComponentBoundaryRootBoundsRegisterReport {
            visited_bounds: args.bounds.len(),
            ..ComponentBoundaryRootBoundsRegisterReport::default()
        };
        let labels = args
            .label_count
            .min(args.x0.len())
            .min(args.y0.len())
            .min(args.x1.len())
            .min(args.y1.len())
            .min(args.pixels.len());
        for bounds in args.bounds.iter().copied() {
            let root = bounds.root;
            if root >= labels {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let register_report =
                ComponentBoundaryRootRegistrar::new(ComponentBoundaryRootRegisterConfig {
                    reset_root_chain: self.config.reset_root_chain,
                })
                .register(
                    ComponentBoundaryRootRegisterArgs {
                        root,
                        label_count: args.label_count,
                        no_run: args.no_run,
                        touched_roots: args.touched_roots,
                        seen_roots: args.seen_roots,
                        min_sum: args.min_sum,
                        max_sum: args.max_sum,
                        min_diff: args.min_diff,
                        max_diff: args.max_diff,
                        min_sum_point: args.min_sum_point,
                        max_sum_point: args.max_sum_point,
                        min_diff_point: args.min_diff_point,
                        max_diff_point: args.max_diff_point,
                        points_seen: args.points_seen,
                        root_run_heads: args.root_run_heads.as_deref_mut(),
                        root_run_tails: args.root_run_tails.as_deref_mut(),
                        hull_run_heads: args.hull_run_heads,
                        hull_run_tails: args.hull_run_tails,
                        hull_span_counts: args.hull_span_counts,
                    },
                    &mut scratch.register,
                );
            if register_report.skipped {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            if register_report.inserted {
                args.x0[root] = bounds.x0;
                args.y0[root] = bounds.y0;
                args.x1[root] = bounds.x1;
                args.y1[root] = bounds.y1;
                args.pixels[root] = bounds.pixels;
                report.inserted_roots = report.inserted_roots.saturating_add(1);
            } else {
                args.x0[root] = args.x0[root].min(bounds.x0);
                args.y0[root] = args.y0[root].min(bounds.y0);
                args.x1[root] = args.x1[root].max(bounds.x1);
                args.y1[root] = args.y1[root].max(bounds.y1);
                args.pixels[root] = args.pixels[root].saturating_add(bounds.pixels);
                report.merged_roots = report.merged_roots.saturating_add(1);
            }
        }
        report
    }
}

impl Default for ComponentBoundaryRootBoundsRegistrar {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootBoundsRegisterConfig::default())
    }
}

impl ComponentBoundaryRootBoundsRegisterCleaner {
    pub fn new(config: ComponentBoundaryRootBoundsRegisterCleanConfig) -> Self {
        Self {
            registrar: ComponentBoundaryRootBoundsRegistrar::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryRootBoundsRegisterCleanConfig {
        self.registrar.config()
    }

    pub fn register_bounds(
        &self,
        args: ComponentBoundaryRootBoundsRegisterCleanArgs<'_>,
        scratch: &mut ComponentBoundaryRootBoundsRegisterCleanScratch,
    ) -> ComponentBoundaryRootBoundsRegisterCleanReport {
        self.registrar.register_bounds(args, scratch)
    }
}

impl Default for ComponentBoundaryRootBoundsRegisterCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryRootBoundsRegisterConfig::default())
    }
}

impl ComponentRunBoundaryExtremaHullSpanAppender {
    pub fn new(config: ComponentRunBoundaryExtremaHullSpanAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBoundaryExtremaHullSpanAppendConfig {
        self.config
    }

    pub fn append<R, S>(
        &self,
        args: ComponentRunBoundaryExtremaHullSpanAppendArgs<'_, R, S>,
        scratch: &mut ComponentRunBoundaryExtremaHullSpanAppendScratch,
    ) -> ComponentRunBoundaryExtremaHullSpanAppendReport
    where
        R: ComponentRunSpanEntry,
        S: crate::HullRowSpanChainEntry,
    {
        let _ = self.config;
        let mut report = ComponentRunBoundaryExtremaHullSpanAppendReport {
            visited_runs: args.runs.len(),
            ..ComponentRunBoundaryExtremaHullSpanAppendReport::default()
        };
        for run in args.runs.iter().copied() {
            let before_seen = args
                .points_seen
                .get(run.component_label())
                .copied()
                .unwrap_or(0);
            let append_report = crate::BoundaryExtremaHullRowSpanAppendCleaner::default().append(
                crate::BoundaryExtremaHullRowSpanAppendCleanArgs {
                    root: run.component_label(),
                    y: run.component_y(),
                    x0: run.component_x0(),
                    x1: run.component_x1(),
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: &mut *args.min_sum,
                    max_sum: &mut *args.max_sum,
                    min_diff: &mut *args.min_diff,
                    max_diff: &mut *args.max_diff,
                    min_sum_point: &mut *args.min_sum_point,
                    max_sum_point: &mut *args.max_sum_point,
                    min_diff_point: &mut *args.min_diff_point,
                    max_diff_point: &mut *args.max_diff_point,
                    points_seen: &mut *args.points_seen,
                    hull_run_heads: &mut *args.hull_run_heads,
                    hull_run_tails: &mut *args.hull_run_tails,
                    hull_span_counts: &mut *args.hull_span_counts,
                    hull_run_next: args.hull_run_next,
                    hull_row_spans: args.hull_row_spans,
                },
                &mut scratch.append,
            );
            if append_report.updated {
                report.appended_runs = report.appended_runs.saturating_add(1);
            }
            if args
                .points_seen
                .get(run.component_label())
                .copied()
                .unwrap_or(0)
                > before_seen
            {
                report.extrema_updates = report.extrema_updates.saturating_add(1);
            }
            report.hull_spans = report
                .hull_spans
                .saturating_add(usize::from(append_report.hull_appended));
        }
        report
    }
}

impl Default for ComponentRunBoundaryExtremaHullSpanAppender {
    fn default() -> Self {
        Self::new(ComponentRunBoundaryExtremaHullSpanAppendConfig)
    }
}

impl ComponentRunBoundaryExtremaHullSpanAppendCleaner {
    pub fn new(config: ComponentRunBoundaryExtremaHullSpanAppendCleanConfig) -> Self {
        Self {
            appender: ComponentRunBoundaryExtremaHullSpanAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunBoundaryExtremaHullSpanAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<R, S>(
        &self,
        args: ComponentRunBoundaryExtremaHullSpanAppendCleanArgs<'_, R, S>,
        scratch: &mut ComponentRunBoundaryExtremaHullSpanAppendCleanScratch,
    ) -> ComponentRunBoundaryExtremaHullSpanAppendCleanReport
    where
        R: ComponentRunSpanEntry,
        S: crate::HullRowSpanChainEntry,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentRunBoundaryExtremaHullSpanAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentRunBoundaryExtremaHullSpanAppendConfig)
    }
}

impl CompactRunComponentBoundaryExtremaCleaner {
    pub fn new(config: CompactRunComponentBoundaryExtremaCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunComponentBoundaryExtremaCleanConfig {
        self.config
    }

    pub fn find_into(
        &self,
        args: CompactRunComponentBoundaryExtremaCleanArgs<'_>,
        scratch: &mut CompactRunComponentBoundaryExtremaCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> EidosResult<CompactRunComponentBoundaryExtremaCleanReport> {
        CompactRunComponentBoundaryExtremaFinder::new(self.config).find_into(args, scratch, dst)
    }
}

impl Default for CompactRunComponentBoundaryExtremaCleaner {
    fn default() -> Self {
        Self::new(CompactRunComponentBoundaryExtremaCleanConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roi(x0: usize, y0: usize, x1: usize, y1: usize) -> HalfOpenBoxU {
        HalfOpenBoxU { x0, y0, x1, y1 }
    }

    #[test]
    fn selects_active_and_hull_candidate_roots() {
        let parent = [0, 1, 2];
        let x0 = [4, 90, 20];
        let y0 = [4, 90, 20];
        let x1 = [40, 112, 21];
        let y1 = [40, 112, 50];
        let pixels = [700, 200, 20];
        let mut scratch = ComponentBoundaryRootSelectScratch::default();
        let mut roots = Vec::new();

        let report = ComponentBoundaryRootSelector::new(ComponentBoundaryRootSelectConfig {
            min_bbox_area: 256,
            min_side: 0,
            require_roi_intersection: true,
            prefilter: None,
            hull_gate: Some(HullDpUnionBboxGateConfig {
                min_bbox_area: 256,
                ..HullDpUnionBboxGateConfig::default()
            }),
        })
        .select_into(
            ComponentBoundaryRootSelectArgs {
                parent: &parent,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                pixels: &pixels,
                roots: None,
                required_roots: None,
                rois: &[roi(0, 0, 128, 128)],
                frame_width: 128,
                frame_height: 128,
            },
            &mut scratch,
            &mut roots,
        );

        assert_eq!(report.visited_count, 3);
        assert_eq!(report.active_count, 2);
        assert_eq!(
            roots.iter().map(|root| root.root).collect::<Vec<_>>(),
            [0, 1]
        );
        assert!(roots[0].hull_candidate);
    }

    #[test]
    fn builds_active_root_list_and_flags() {
        let selected_roots = [
            ComponentBoundaryRoot {
                root: 1,
                active: true,
                ..ComponentBoundaryRoot::default()
            },
            ComponentBoundaryRoot {
                root: 4,
                active: true,
                ..ComponentBoundaryRoot::default()
            },
            ComponentBoundaryRoot {
                root: 2,
                active: false,
                ..ComponentBoundaryRoot::default()
            },
        ];
        let mut flags = [9, 9, 9];
        let mut scratch = ComponentBoundaryActiveRootListScratch;
        let mut active_roots = Vec::new();

        let report =
            ComponentBoundaryActiveRootListBuilder::new(ComponentBoundaryActiveRootListConfig {
                clear_flags: true,
            })
            .build_into(
                ComponentBoundaryActiveRootListArgs {
                    selected_roots: &selected_roots,
                    label_count: flags.len(),
                    active_flags: &mut flags,
                },
                &mut scratch,
                &mut active_roots,
            );

        assert_eq!(
            report,
            ComponentBoundaryActiveRootListReport {
                visited_roots: 3,
                active_roots: 1,
                skipped_roots: 1,
            }
        );
        assert_eq!(active_roots, [1]);
        assert_eq!(flags, [0, 1, 0]);
    }

    #[test]
    fn active_root_selector_selects_roots_and_sets_flags() {
        let parent = [0, 1, 2];
        let x0 = [4, 90, 20];
        let y0 = [4, 90, 20];
        let x1 = [40, 112, 21];
        let y1 = [40, 112, 50];
        let pixels = [700, 200, 20];
        let mut active = vec![9; 3];
        let mut scratch = ComponentBoundaryActiveRootSelectScratch::default();
        let mut selected_roots = Vec::new();
        let mut active_roots = Vec::new();

        let report =
            ComponentBoundaryActiveRootSelector::new(ComponentBoundaryActiveRootSelectConfig {
                select: ComponentBoundaryRootSelectConfig {
                    min_bbox_area: 256,
                    min_side: 0,
                    require_roi_intersection: true,
                    prefilter: None,
                    hull_gate: None,
                },
                clear_flags: true,
            })
            .select_into(
                ComponentBoundaryActiveRootSelectArgs {
                    parent: &parent,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    pixels: &pixels,
                    roots: None,
                    required_roots: None,
                    rois: &[roi(0, 0, 128, 128)],
                    frame_width: 128,
                    frame_height: 128,
                    label_count: parent.len(),
                    active_flags: active.as_mut_slice(),
                },
                &mut scratch,
                &mut selected_roots,
                &mut active_roots,
            );

        assert_eq!(report.selected.visited_count, 3);
        assert_eq!(report.selected.active_count, 2);
        assert_eq!(report.active_list.active_roots, 2);
        assert_eq!(active_roots, [0, 1]);
        assert_eq!(active, [1, 1, 0]);
        assert_eq!(
            selected_roots
                .iter()
                .map(|selected| selected.root)
                .collect::<Vec<_>>(),
            [0, 1]
        );
    }

    #[test]
    fn bbox_supplement_gate_triggers_from_bbox_coverage_and_density() {
        let bbox = roi(0, 0, 20, 10);
        let corners = [
            PointI { x: 2, y: 1 },
            PointI { x: 10, y: 1 },
            PointI { x: 10, y: 5 },
            PointI { x: 2, y: 5 },
        ];
        let mut scratch = ComponentBoundaryBboxSupplementGateScratch;

        let small_bbox =
            ComponentBoundaryBboxSupplementGate::new(ComponentBoundaryBboxSupplementGateConfig {
                max_bbox_area: 256,
                ..ComponentBoundaryBboxSupplementGateConfig::default()
            })
            .evaluate(
                ComponentBoundaryBboxSupplementGateArgs {
                    bbox,
                    pixels: 120,
                    quad_corners: corners,
                },
                &mut scratch,
            );
        assert_eq!(small_bbox.bbox_area, 200);
        assert!(small_bbox.should_supplement);

        let low_coverage =
            ComponentBoundaryBboxSupplementGate::new(ComponentBoundaryBboxSupplementGateConfig {
                min_coverage_x100: 25,
                ..ComponentBoundaryBboxSupplementGateConfig::default()
            })
            .evaluate(
                ComponentBoundaryBboxSupplementGateArgs {
                    bbox,
                    pixels: 120,
                    quad_corners: corners,
                },
                &mut scratch,
            );
        assert_eq!(low_coverage.quad_bbox_area, 32);
        assert_eq!(low_coverage.coverage_x100, 16);
        assert!(low_coverage.should_supplement);

        let sparse =
            ComponentBoundaryBboxSupplementGate::new(ComponentBoundaryBboxSupplementGateConfig {
                max_density_x1000: 100,
                ..ComponentBoundaryBboxSupplementGateConfig::default()
            })
            .evaluate(
                ComponentBoundaryBboxSupplementGateArgs {
                    bbox,
                    pixels: 10,
                    quad_corners: corners,
                },
                &mut scratch,
            );
        assert_eq!(sparse.density_x1000, 50);
        assert!(sparse.should_supplement);
    }

    #[test]
    fn appends_bbox_supplement_quad_when_selected() {
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 4,
                label: 0,
            },
            TestRun {
                y: 2,
                x0: 2,
                x1: 5,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 1,
                x1: 5,
                label: 0,
            },
        ];
        let row_offsets = [0usize, 0, 1, 2, 3, 3];
        let component_quad = ComponentBoundaryExtremaQuad {
            root: 0,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 2, y: 1 },
                    PointI { x: 3, y: 1 },
                    PointI { x: 3, y: 2 },
                    PointI { x: 2, y: 2 },
                ],
            },
        };
        let x0 = [1usize];
        let y0 = [1usize];
        let x1 = [5usize];
        let y1 = [4usize];
        let pixels = [8usize];
        let mut scratch = ComponentBoundaryBboxSupplementAppendScratch::default();
        let mut dst = Vec::new();

        let report = ComponentBoundaryBboxSupplementAppender::default().append_into(
            ComponentBoundaryBboxSupplementAppendArgs {
                component_quad,
                supplement_all: false,
                selective_gate: Some(ComponentBoundaryBboxSupplementGateConfig {
                    min_coverage_x100: 80,
                    ..ComponentBoundaryBboxSupplementGateConfig::default()
                }),
                runs: &runs,
                row_offsets: &row_offsets,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                pixels: &pixels,
                frame_width: 8,
                frame_height: 5,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.root, 0);
        assert!(report.selected);
        assert_eq!(report.appended_quads, 1);
        assert_eq!(dst.len(), 1);
    }

    #[test]
    fn batches_hull_span_roi_extrema_for_active_roots() {
        let roots = [0, 1];
        let active = [1, 0];
        let x0 = [0, 0];
        let y0 = [0, 0];
        let x1 = [32, 32];
        let y1 = [32, 32];
        let run_heads = [0, usize::MAX];
        let run_next = [1, usize::MAX];
        let row_spans = [
            crate::HullRowSpanRecord {
                y: 4,
                min_x: 4,
                max_x: 28,
            },
            crate::HullRowSpanRecord {
                y: 28,
                min_x: 5,
                max_x: 29,
            },
        ];
        let mut scratch = ComponentBoundaryHullSpanRoiExtremaBatchScratch::default();
        let mut quads = Vec::new();

        let report = ComponentBoundaryHullSpanRoiExtremaBatchFinder::new(
            ComponentBoundaryHullSpanRoiExtremaBatchConfig {
                finder: HullRowSpanChainRoiBoundaryExtremaBatchConfig {
                    min_roi_intersection_area: 1,
                },
            },
        )
        .find_into(
            ComponentBoundaryHullSpanRoiExtremaBatchArgs {
                roots: &roots,
                active_roots: &active,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                run_heads: &run_heads,
                no_span: usize::MAX,
                run_next: &run_next,
                row_spans: &row_spans,
                rois: &[roi(0, 0, 8, 8)],
                frame_width: 8,
                frame_height: 8,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.visited_roots, 2);
        assert_eq!(report.skipped_roots, 1);
        assert_eq!(report.quad_count, 1);
        assert_eq!(quads.len(), 1);
    }

    #[test]
    fn batches_run_entry_roi_extrema_for_active_roots() {
        let roots = [0, 1];
        let active = [1, 0];
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            TestRun {
                y: 6,
                x0: 2,
                x1: 7,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 1,
                x1: 3,
                label: 1,
            },
        ];
        let x0 = [0, 0];
        let y0 = [0, 0];
        let x1 = [8, 8];
        let y1 = [8, 8];
        let mut scratch = ComponentBoundaryRunEntryRoiExtremaBatchScratch::default();
        let mut quads = Vec::new();

        let report = ComponentBoundaryRunEntryRoiExtremaBatchFinder::default().find_into(
            ComponentBoundaryRunEntryRoiExtremaBatchArgs {
                roots: &roots,
                active_roots: &active,
                runs: &runs,
                parent: None,
                labels_rooted: true,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                rois: &[roi(0, 0, 8, 8)],
                frame_width: 8,
                frame_height: 8,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.visited_roots, 2);
        assert_eq!(report.skipped_roots, 1);
        assert_eq!(report.quad_count, 1);
        assert_eq!(quads.len(), 1);
    }

    #[test]
    fn batches_run_entry_bbox_extrema_for_active_roots() {
        let roots = [0, 1];
        let active = [1, 0];
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            TestRun {
                y: 6,
                x0: 2,
                x1: 7,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 1,
                x1: 3,
                label: 1,
            },
        ];
        let row_offsets = [0, 0, 1, 1, 2, 2, 2, 3, 3];
        let x0 = [0, 0];
        let y0 = [0, 0];
        let x1 = [8, 8];
        let y1 = [8, 8];
        let mut scratch = ComponentBoundaryRunEntryBboxExtremaBatchScratch::default();
        let mut quads = Vec::new();

        let report = ComponentBoundaryRunEntryBboxExtremaBatchFinder::default().find_into(
            ComponentBoundaryRunEntryBboxExtremaBatchArgs {
                roots: &roots,
                active_roots: Some(&active),
                runs: &runs,
                row_offsets: &row_offsets,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                frame_width: 8,
                frame_height: 8,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.visited_roots, 2);
        assert_eq!(report.skipped_roots, 1);
        assert_eq!(report.quad_count, 1);
        assert_eq!(quads.len(), 1);
    }

    #[test]
    fn appends_hull_span_roi_extrema_batch_items() {
        let roots = [0, 1];
        let active = [1, 0];
        let x0 = [0, 0];
        let y0 = [0, 0];
        let x1 = [8, 8];
        let y1 = [8, 8];
        let run_heads = [0, usize::MAX];
        let run_next = [1, usize::MAX];
        let row_spans = [
            crate::HullRowSpanRecord {
                y: 1,
                min_x: 1,
                max_x: 6,
            },
            crate::HullRowSpanRecord {
                y: 6,
                min_x: 2,
                max_x: 7,
            },
        ];
        let mut scratch = ComponentBoundaryHullSpanRoiExtremaBatchAppendScratch::default();
        let mut quads = Vec::new();
        let mut items = Vec::<[PointI; 4]>::new();

        let report = ComponentBoundaryHullSpanRoiExtremaBatchAppender::new(
            ComponentBoundaryHullSpanRoiExtremaBatchAppendConfig {
                batch: ComponentBoundaryHullSpanRoiExtremaBatchConfig {
                    finder: HullRowSpanChainRoiBoundaryExtremaBatchConfig {
                        min_roi_intersection_area: 1,
                    },
                },
                append: ComponentBoundaryContourExtremaBatchAppendConfig {
                    clear_quads: true,
                    filter_basic: false,
                    reserve_items_for_source: true,
                    ..ComponentBoundaryContourExtremaBatchAppendConfig::default()
                },
            },
        )
        .append(
            ComponentBoundaryHullSpanRoiExtremaBatchAppendArgs {
                batch: ComponentBoundaryHullSpanRoiExtremaBatchArgs {
                    roots: &roots,
                    active_roots: &active,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    run_heads: &run_heads,
                    no_span: usize::MAX,
                    run_next: &run_next,
                    row_spans: &row_spans,
                    rois: &[roi(0, 0, 32, 32)],
                    frame_width: 32,
                    frame_height: 32,
                },
                quads: &mut quads,
                items: &mut items,
            },
            &mut scratch,
        );

        assert_eq!(report.batch.quad_count, 1);
        assert_eq!(report.append.appended_quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn appends_run_entry_roi_extrema_batch_items() {
        let roots = [0, 1];
        let active = [1, 0];
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            TestRun {
                y: 6,
                x0: 2,
                x1: 7,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 1,
                x1: 3,
                label: 1,
            },
        ];
        let x0 = [0, 0];
        let y0 = [0, 0];
        let x1 = [8, 8];
        let y1 = [8, 8];
        let mut scratch = ComponentBoundaryRunEntryRoiExtremaBatchAppendScratch::default();
        let mut quads = Vec::new();
        let mut items = Vec::<[PointI; 4]>::new();

        let report = ComponentBoundaryRunEntryRoiExtremaBatchAppender::new(
            ComponentBoundaryContourExtremaBatchAppendConfig {
                clear_quads: true,
                filter_basic: true,
                reserve_items_for_source: true,
                ..ComponentBoundaryContourExtremaBatchAppendConfig::default()
            },
        )
        .append(
            ComponentBoundaryRunEntryRoiExtremaBatchAppendArgs {
                batch: ComponentBoundaryRunEntryRoiExtremaBatchArgs {
                    roots: &roots,
                    active_roots: &active,
                    runs: &runs,
                    parent: None,
                    labels_rooted: true,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    rois: &[roi(0, 0, 8, 8)],
                    frame_width: 8,
                    frame_height: 8,
                },
                quads: &mut quads,
                items: &mut items,
            },
            &mut scratch,
        );

        assert_eq!(report.batch.quad_count, 1);
        assert_eq!(report.append.appended_quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn appends_run_entry_bbox_extrema_batch_items() {
        let roots = [0, 1];
        let active = [1, 0];
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            TestRun {
                y: 6,
                x0: 2,
                x1: 7,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 1,
                x1: 3,
                label: 1,
            },
        ];
        let row_offsets = [0, 0, 1, 1, 2, 2, 2, 3, 3];
        let x0 = [0, 0];
        let y0 = [0, 0];
        let x1 = [8, 8];
        let y1 = [8, 8];
        let mut scratch = ComponentBoundaryRunEntryBboxExtremaBatchAppendScratch::default();
        let mut quads = Vec::new();
        let mut items = Vec::<[PointI; 4]>::new();

        let report = ComponentBoundaryRunEntryBboxExtremaBatchAppender::new(
            ComponentBoundaryContourExtremaBatchAppendConfig {
                clear_quads: true,
                filter_basic: true,
                reserve_items_for_source: true,
                ..ComponentBoundaryContourExtremaBatchAppendConfig::default()
            },
        )
        .append(
            ComponentBoundaryRunEntryBboxExtremaBatchAppendArgs {
                batch: ComponentBoundaryRunEntryBboxExtremaBatchArgs {
                    roots: &roots,
                    active_roots: Some(&active),
                    runs: &runs,
                    row_offsets: &row_offsets,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    frame_width: 8,
                    frame_height: 8,
                },
                quads: &mut quads,
                items: &mut items,
            },
            &mut scratch,
        );

        assert_eq!(report.batch.quad_count, 1);
        assert_eq!(report.append.appended_quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn appends_bbox_supplement_items() {
        let component_quad = ComponentBoundaryExtremaQuad {
            root: 0,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 1, y: 1 },
                    PointI { x: 6, y: 1 },
                    PointI { x: 6, y: 4 },
                    PointI { x: 1, y: 4 },
                ],
            },
        };
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            TestRun {
                y: 4,
                x0: 1,
                x1: 6,
                label: 0,
            },
        ];
        let row_offsets = [0, 0, 1, 1, 1, 2];
        let x0 = [0];
        let y0 = [0];
        let x1 = [8];
        let y1 = [5];
        let pixels = [20];
        let mut scratch = ComponentBoundaryBboxSupplementAppendItemsScratch::default();
        let mut quads = Vec::new();
        let mut items = Vec::<[PointI; 4]>::new();

        let report = ComponentBoundaryBboxSupplementAppendItemsAppender::new(
            ComponentBoundaryBboxSupplementAppendItemsConfig {
                append: ComponentBoundaryContourExtremaBatchAppendConfig {
                    clear_quads: true,
                    filter_basic: true,
                    reserve_items_for_source: true,
                    ..ComponentBoundaryContourExtremaBatchAppendConfig::default()
                },
                ..ComponentBoundaryBboxSupplementAppendItemsConfig::default()
            },
        )
        .append(
            ComponentBoundaryBboxSupplementAppendItemsArgs {
                supplement: ComponentBoundaryBboxSupplementAppendArgs {
                    component_quad,
                    supplement_all: true,
                    selective_gate: None,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    pixels: &pixels,
                    frame_width: 8,
                    frame_height: 5,
                },
                quads: &mut quads,
                items: &mut items,
            },
            &mut scratch,
        );

        assert!(report.supplement.selected);
        assert_eq!(report.supplement.appended_quads, 1);
        assert_eq!(report.append.appended_quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn resets_boundary_root_workspace_for_selected_roots() {
        let roots = [1, 4];
        let mut min_sum = [7, 7, 7];
        let mut max_sum = [7, 7, 7];
        let mut min_diff = [7, 7, 7];
        let mut max_diff = [7, 7, 7];
        let mut min_sum_point = [PointI { x: 3, y: 4 }; 3];
        let mut max_sum_point = [PointI { x: 3, y: 4 }; 3];
        let mut min_diff_point = [PointI { x: 3, y: 4 }; 3];
        let mut max_diff_point = [PointI { x: 3, y: 4 }; 3];
        let mut points_seen = [9, 9, 9];
        let mut hull_run_heads = [2, 2, 2];
        let mut hull_run_tails = [2, 2, 2];
        let mut hull_span_counts = [5, 5, 5];
        let mut root_run_heads = [3, 3, 3];
        let mut root_run_tails = [3, 3, 3];
        let mut scratch = ComponentBoundaryRootWorkspaceResetScratch;

        let report = ComponentBoundaryRootWorkspaceResetter::new(
            ComponentBoundaryRootWorkspaceResetConfig {
                reset_extrema: true,
                reset_hull: true,
                reset_chains: true,
            },
        )
        .reset(
            ComponentBoundaryRootWorkspaceResetArgs {
                roots: &roots,
                no_span: usize::MAX,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryRootWorkspaceResetReport {
                visited_roots: 2,
                extrema_roots: 1,
                hull_roots: 1,
                chain_roots: 1,
                skipped_roots: 1,
            }
        );
        assert_eq!(min_sum[1], i32::MAX);
        assert_eq!(max_sum[1], i32::MIN);
        assert_eq!(points_seen[1], 0);
        assert_eq!(hull_run_heads[1], usize::MAX);
        assert_eq!(hull_run_tails[1], usize::MAX);
        assert_eq!(hull_span_counts[1], 0);
        assert_eq!(root_run_heads[1], usize::MAX);
        assert_eq!(root_run_tails[1], usize::MAX);
        assert_eq!(min_sum[0], 7);
    }

    #[test]
    fn maybe_resets_boundary_root_workspace_by_policy() {
        let roots = [1];
        let mut min_sum = [7, 7];
        let mut max_sum = [7, 7];
        let mut min_diff = [7, 7];
        let mut max_diff = [7, 7];
        let mut min_sum_point = [PointI { x: 3, y: 4 }; 2];
        let mut max_sum_point = [PointI { x: 3, y: 4 }; 2];
        let mut min_diff_point = [PointI { x: 3, y: 4 }; 2];
        let mut max_diff_point = [PointI { x: 3, y: 4 }; 2];
        let mut points_seen = [9, 9];
        let mut hull_run_heads = [2, 2];
        let mut hull_run_tails = [2, 2];
        let mut hull_span_counts = [5, 5];
        let mut root_run_heads = [3, 3];
        let mut root_run_tails = [3, 3];
        let mut scratch = ComponentBoundaryRootWorkspaceResetMaybeScratch::default();

        let full = ComponentBoundaryRootWorkspaceResetMaybe::default().reset(
            ComponentBoundaryRootWorkspaceResetMaybeArgs {
                roots: &roots,
                no_span: usize::MAX,
                prebuilt_extrema: false,
                skip_hull: false,
                chain_runs: true,
                lazy_candidate_reset: false,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
            },
            &mut scratch,
        );
        assert!(full.reset_executed);
        assert_eq!(points_seen[1], 0);
        assert_eq!(hull_run_heads[1], usize::MAX);
        assert_eq!(root_run_heads[1], usize::MAX);

        points_seen[1] = 9;
        hull_run_heads[1] = 2;
        root_run_heads[1] = 3;
        let chain_only = ComponentBoundaryRootWorkspaceResetMaybe::default().reset(
            ComponentBoundaryRootWorkspaceResetMaybeArgs {
                roots: &roots,
                no_span: usize::MAX,
                prebuilt_extrema: false,
                skip_hull: false,
                chain_runs: true,
                lazy_candidate_reset: true,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
            },
            &mut scratch,
        );
        assert!(chain_only.reset_executed);
        assert_eq!(points_seen[1], 9);
        assert_eq!(hull_run_heads[1], 2);
        assert_eq!(root_run_heads[1], usize::MAX);

        let skipped = ComponentBoundaryRootWorkspaceResetMaybe::default().reset(
            ComponentBoundaryRootWorkspaceResetMaybeArgs {
                roots: &roots,
                no_span: usize::MAX,
                prebuilt_extrema: false,
                skip_hull: false,
                chain_runs: false,
                lazy_candidate_reset: true,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
            },
            &mut scratch,
        );
        assert_eq!(
            skipped,
            ComponentBoundaryRootWorkspaceResetMaybeReport::default()
        );
    }

    #[test]
    fn prepares_boundary_extrema_workspace_without_shrinking_slots() {
        let mut split_active = vec![1, 1, 1, 1];
        let mut min_sum = vec![7, 8];
        let mut max_sum = vec![9, 10];
        let mut min_diff = vec![11, 12];
        let mut max_diff = vec![13, 14];
        let mut min_sum_point = vec![PointI { x: 1, y: 2 }; 2];
        let mut max_sum_point = vec![PointI { x: 3, y: 4 }; 2];
        let mut min_diff_point = vec![PointI { x: 5, y: 6 }; 2];
        let mut max_diff_point = vec![PointI { x: 7, y: 8 }; 2];
        let mut points_seen = vec![2, 3];
        let mut scratch = ComponentBoundaryExtremaWorkspacePrepareScratch;

        let report = ComponentBoundaryExtremaWorkspacePrepareCleaner::default().prepare(
            ComponentBoundaryExtremaWorkspacePrepareArgs {
                labels: 3,
                split_active: &mut split_active,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryExtremaWorkspacePrepareReport {
                labels: 3,
                resized_active_flags: false,
                resized_extrema_slots: true,
            }
        );
        assert_eq!(split_active, vec![0, 0, 0, 1]);
        assert_eq!(min_sum, vec![7, 8, i32::MAX]);
        assert_eq!(max_sum, vec![9, 10, i32::MIN]);
        assert_eq!(min_diff, vec![11, 12, i32::MAX]);
        assert_eq!(max_diff, vec![13, 14, i32::MIN]);
        assert_eq!(min_sum_point[2], PointI { x: 0, y: 0 });
        assert_eq!(max_sum_point[2], PointI { x: 0, y: 0 });
        assert_eq!(min_diff_point[2], PointI { x: 0, y: 0 });
        assert_eq!(max_diff_point[2], PointI { x: 0, y: 0 });
        assert_eq!(points_seen, vec![2, 3, 0]);

        let report = ComponentBoundaryExtremaWorkspacePrepareCleaner::default().prepare(
            ComponentBoundaryExtremaWorkspacePrepareArgs {
                labels: 2,
                split_active: &mut split_active,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryExtremaWorkspacePrepareReport {
                labels: 2,
                resized_active_flags: false,
                resized_extrema_slots: false,
            }
        );
        assert_eq!(split_active, vec![0, 0, 0, 1]);
        assert_eq!(min_sum, vec![7, 8, i32::MAX]);
        assert_eq!(points_seen, vec![2, 3, 0]);
    }

    #[test]
    fn boundary_extrema_ready_reset_preserves_ready_slots_or_resets_current_slots() {
        let mut min_sum = vec![7, 8, 9];
        let mut max_sum = vec![10, 11, 12];
        let mut min_diff = vec![13, 14, 15];
        let mut max_diff = vec![16, 17, 18];
        let mut points_seen = vec![1, 2, 3];
        let mut scratch = ComponentBoundaryExtremaReadyResetScratch;

        let ready_report = ComponentBoundaryExtremaReadyResetCleaner::default().reset(
            ComponentBoundaryExtremaReadyResetArgs {
                labels: 2,
                current_extrema_ready: true,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            ready_report,
            ComponentBoundaryExtremaReadyResetReport {
                labels: 2,
                use_prebuilt_extrema: true,
                reset_extrema: false,
            }
        );
        assert_eq!(min_sum, vec![7, 8, 9]);
        assert_eq!(points_seen, vec![1, 2, 3]);

        let reset_report = ComponentBoundaryExtremaReadyResetCleaner::default().reset(
            ComponentBoundaryExtremaReadyResetArgs {
                labels: 2,
                current_extrema_ready: false,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            reset_report,
            ComponentBoundaryExtremaReadyResetReport {
                labels: 2,
                use_prebuilt_extrema: false,
                reset_extrema: true,
            }
        );
        assert_eq!(min_sum, vec![i32::MAX, i32::MAX, 9]);
        assert_eq!(max_sum, vec![i32::MIN, i32::MIN, 12]);
        assert_eq!(min_diff, vec![i32::MAX, i32::MAX, 15]);
        assert_eq!(max_diff, vec![i32::MIN, i32::MIN, 18]);
        assert_eq!(points_seen, vec![0, 0, 3]);
    }

    #[test]
    fn prepares_component_boundary_trace_workspace() {
        let mut split_active = vec![7];
        let mut split_seen = vec![8];
        let mut min_sum = Vec::new();
        let mut max_sum = Vec::new();
        let mut min_diff = Vec::new();
        let mut max_diff = Vec::new();
        let mut min_sum_point = Vec::new();
        let mut max_sum_point = Vec::new();
        let mut min_diff_point = Vec::new();
        let mut max_diff_point = Vec::new();
        let mut points_seen = Vec::new();
        let mut hull_run_heads = Vec::new();
        let mut hull_run_tails = Vec::new();
        let mut hull_span_counts = Vec::new();
        let mut hull_run_next = vec![1, 2];
        let mut hull_row_spans = vec![HullRowSpanRecord {
            y: 1,
            min_x: 2,
            max_x: 3,
        }];
        let mut root_run_heads = Vec::new();
        let mut root_run_tails = Vec::new();
        let mut root_run_next = Vec::new();
        let mut scratch = ComponentBoundaryTraceWorkspacePrepareScratch::default();

        let report = ComponentBoundaryTraceWorkspacePreparer::default().prepare(
            ComponentBoundaryTraceWorkspacePrepareArgs {
                labels: 3,
                run_count: 5,
                scan_run_count: 7,
                no_span: usize::MAX,
                skip_hull_dp: false,
                chain_runs: true,
                prebuilt_current_geom: false,
                split_active: &mut split_active,
                split_seen: &mut split_seen,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
                root_run_next: &mut root_run_next,
            },
            &mut scratch,
        );

        assert_eq!(split_active, vec![0, 0, 0]);
        assert_eq!(split_seen, vec![0, 0, 0]);
        assert_eq!(min_sum, vec![i32::MAX; 3]);
        assert_eq!(max_sum, vec![i32::MIN; 3]);
        assert_eq!(points_seen, vec![0; 3]);
        assert_eq!(hull_run_heads, vec![usize::MAX; 3]);
        assert_eq!(hull_run_tails, vec![usize::MAX; 3]);
        assert_eq!(hull_span_counts, vec![0; 3]);
        assert!(hull_run_next.is_empty());
        assert!(hull_row_spans.is_empty());
        assert_eq!(root_run_heads, vec![usize::MAX; 3]);
        assert_eq!(root_run_tails, vec![usize::MAX; 3]);
        assert_eq!(root_run_next, vec![usize::MAX; 5]);
        assert_eq!(
            report,
            ComponentBoundaryTraceWorkspacePrepareReport {
                labels: 3,
                resized_active_flags: true,
                resized_hull_flags: true,
                cleared_hull_chains: true,
                reserved_hull_run_next: true,
                reserved_hull_row_spans: true,
                resized_root_run_heads: true,
                resized_root_run_next: true,
            }
        );
    }

    #[test]
    fn reserves_component_boundary_hull_chain_buffers() {
        let mut hull_run_next = Vec::new();
        let mut hull_row_spans = Vec::new();
        let mut scratch = ComponentBoundaryHullChainBufferReserveScratch;

        let report = ComponentBoundaryHullChainBufferReserver::new(
            ComponentBoundaryHullChainBufferReserveConfig { enabled: true },
        )
        .reserve(
            ComponentBoundaryHullChainBufferReserveArgs {
                target_run_count: 8,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
            },
            &mut scratch,
        );

        assert!(report.reserved_run_next);
        assert!(report.reserved_row_spans);
        assert!(hull_run_next.capacity() >= 8);
        assert!(hull_row_spans.capacity() >= 8);

        let disabled = ComponentBoundaryHullChainBufferReserver::new(
            ComponentBoundaryHullChainBufferReserveConfig { enabled: false },
        )
        .reserve(
            ComponentBoundaryHullChainBufferReserveArgs {
                target_run_count: 32,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
            },
            &mut scratch,
        );

        assert!(!disabled.reserved_run_next);
        assert!(!disabled.reserved_row_spans);
    }

    #[test]
    fn builds_candidate_root_list_from_active_and_hull_flags() {
        let roots = [0, 1, 2, 5];
        let active_roots = [0, 1, 0];
        let hull_roots = [1, 0, 0];
        let mut dst = vec![99];
        let mut scratch = ComponentBoundaryCandidateRootListScratch;

        let report = ComponentBoundaryCandidateRootListBuilder::new(
            ComponentBoundaryCandidateRootListConfig {
                clear_dst: true,
                reserve_for_roots: true,
            },
        )
        .build(
            ComponentBoundaryCandidateRootListArgs {
                roots: &roots,
                active_roots: &active_roots,
                hull_roots: &hull_roots,
                dst: &mut dst,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryCandidateRootListReport {
                visited_roots: 4,
                candidate_roots: 2,
                skipped_roots: 1,
            }
        );
        assert_eq!(dst, [0, 1]);
    }

    #[test]
    fn retains_candidate_roots_from_active_and_hull_flags() {
        let active_roots = [0, 1, 0, 0];
        let hull_roots = [1, 0, 0, 1];
        let mut roots = vec![0, 1, 2, 3, 8];
        let mut scratch = ComponentBoundaryCandidateRootRetainScratch;

        let report = ComponentBoundaryCandidateRootRetainer::default().retain(
            ComponentBoundaryCandidateRootRetainArgs {
                roots: &mut roots,
                active_roots: &active_roots,
                hull_roots: &hull_roots,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryCandidateRootRetainReport {
                visited_roots: 5,
                retained_roots: 3,
                skipped_roots: 1,
            }
        );
        assert_eq!(roots, [0, 1, 3]);
    }

    #[test]
    fn marks_prepared_candidate_roots_as_hull_only() {
        let roots = [0, 2, 5];
        let x0 = [0, 0, 0, 0, 0, 0];
        let y0 = [0, 0, 0, 0, 0, 0];
        let x1 = [10, 10, 10, 10, 10, 10];
        let y1 = [10, 10, 10, 10, 10, 10];
        let mut active_roots = [1, 1, 1];
        let mut hull_roots = [0, 0, 0];
        let mut scratch = ComponentBoundaryPreparedCandidateRootFlagsScratch;

        let report = ComponentBoundaryPreparedCandidateRootFlagsMarker::default().mark(
            ComponentBoundaryPreparedCandidateRootFlagsArgs {
                roots: &roots,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                active_roots: &mut active_roots,
                hull_roots: &mut hull_roots,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryPreparedCandidateRootFlagsReport {
                visited_roots: 3,
                marked_roots: 2,
                skipped_roots: 1,
            }
        );
        assert_eq!(active_roots, [0, 1, 0]);
        assert_eq!(hull_roots, [1, 0, 1]);
    }

    #[test]
    fn partitions_hybrid_subcomponent_roots_by_bbox_density() {
        let roots = [0, 1, 2, 3];
        let mut active_roots = [1, 1, 0, 1];
        let x0 = [0, 10, 30, 50];
        let y0 = [0, 10, 30, 50];
        let x1 = [30, 18, 60, 86];
        let y1 = [30, 18, 60, 86];
        let pixels = [150, 40, 20, 900];
        let mut scratch = ComponentBoundaryHybridSubcomponentPartitionScratch;
        let mut slot_roots = Vec::new();

        let report = ComponentBoundaryHybridSubcomponentPartitioner::new(
            ComponentBoundaryHybridSubcomponentPartitionConfig {
                min_bbox_area: 256,
                min_side: 16,
                max_density_x1000: 400,
            },
        )
        .partition_into(
            ComponentBoundaryHybridSubcomponentPartitionArgs {
                roots: &roots,
                active_roots: &mut active_roots,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                pixels: &pixels,
            },
            &mut scratch,
            &mut slot_roots,
        );

        assert_eq!(
            report,
            ComponentBoundaryHybridSubcomponentPartitionReport {
                visited_roots: 4,
                slot_roots: 2,
                subcomponent_roots: 1,
                skipped_roots: 1,
            }
        );
        assert_eq!(slot_roots, [1, 3]);
        assert_eq!(active_roots, [1, 0, 0, 0]);
    }

    #[test]
    fn filters_boundary_extrema_roots_by_bounds_roi_and_points() {
        let parent = [0, 1, 2, 2, 4];
        let x0 = [2, 40, 12, 0, 70];
        let y0 = [2, 40, 12, 0, 70];
        let x1 = [18, 50, 36, 0, 92];
        let y1 = [18, 50, 36, 0, 92];
        let pixels = [128, 80, 200, 0, 140];
        let points_seen = [4, 9, 3, 0, 8];
        let mut scratch = ComponentBoundaryExtremaRootFilterScratch;
        let mut roots = Vec::new();

        let report =
            ComponentBoundaryExtremaRootFilter::new(ComponentBoundaryExtremaRootFilterConfig {
                min_bbox_area: 128,
                min_side: 12,
                min_points_seen: 4,
                require_roi_intersection: true,
            })
            .select_into(
                ComponentBoundaryExtremaRootFilterArgs {
                    parent: &parent,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    pixels: &pixels,
                    points_seen: &points_seen,
                    rois: &[roi(0, 0, 64, 64)],
                },
                &mut scratch,
                &mut roots,
            );

        assert_eq!(
            report,
            ComponentBoundaryExtremaRootFilterReport {
                visited_labels: 5,
                selected_roots: 1,
                skipped_roots: 4,
            }
        );
        assert_eq!(roots, [0]);
    }

    #[test]
    fn appends_boundary_extrema_slot_quad_batch_items() {
        let roots = [0usize, 1, 2];
        let active = [1u8, 1, 0];
        let skip = [0u8, 1, 0];
        let min_sum_point = [
            PointI { x: 1, y: 1 },
            PointI { x: 10, y: 1 },
            PointI { x: 20, y: 1 },
        ];
        let max_sum_point = [
            PointI { x: 5, y: 5 },
            PointI { x: 14, y: 5 },
            PointI { x: 24, y: 5 },
        ];
        let min_diff_point = [
            PointI { x: 1, y: 5 },
            PointI { x: 10, y: 5 },
            PointI { x: 20, y: 5 },
        ];
        let max_diff_point = [
            PointI { x: 5, y: 1 },
            PointI { x: 14, y: 1 },
            PointI { x: 24, y: 1 },
        ];
        let points_seen = [4usize, 4, 4];
        let mut quads = Vec::new();
        let mut items = Vec::<[PointI; 4]>::new();
        let mut scratch = BoundaryExtremaSlotQuadBatchAppendScratch::default();

        let report =
            BoundaryExtremaSlotQuadBatchAppender::new(BoundaryExtremaSlotQuadBatchAppendConfig {
                target_quad_count: roots.len(),
                clear_quads: true,
                reserve_quads_for_target: true,
                filter_basic: true,
                reserve_items_for_source: true,
            })
            .append(
                BoundaryExtremaSlotQuadBatchAppendArgs {
                    roots: &roots,
                    active_roots: Some(&active),
                    skip_roots: Some(&skip),
                    min_sum_point: &min_sum_point,
                    max_sum_point: &max_sum_point,
                    min_diff_point: &min_diff_point,
                    max_diff_point: &max_diff_point,
                    points_seen: &points_seen,
                    quads: &mut quads,
                    items: &mut items,
                },
                &mut scratch,
            );

        assert_eq!(report.batch.root_count, 3);
        assert_eq!(report.batch.quad_count, 1);
        assert_eq!(report.append.appended_quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].root, 0);
        assert_eq!(
            items,
            [[
                PointI { x: 1, y: 1 },
                PointI { x: 5, y: 1 },
                PointI { x: 5, y: 5 },
                PointI { x: 1, y: 5 },
            ]]
        );
    }

    #[test]
    fn classifies_active_and_hull_root_roles() {
        let parent = [0, 1, 2];
        let x0 = [4, 20, 120];
        let y0 = [4, 20, 120];
        let x1 = [24, 28, 140];
        let y1 = [24, 80, 140];
        let pixels = [300, 120, 300];
        let roots = [0, 1, 2];
        let mut active_roots = [9u8; 3];
        let mut hull_roots = [9u8; 3];
        let mut scratch = ComponentBoundaryRootRoleClassifyScratch::default();
        let mut selected = Vec::new();

        let report =
            ComponentBoundaryRootRoleClassifier::new(ComponentBoundaryRootRoleClassifyConfig {
                require_roi_intersection: true,
                active_enabled: true,
                active_min_bbox_area: 256,
                active_max_bbox_area: 450,
                active_prefilter: None,
                hull_enabled: true,
                hull_role_gate: ComponentBoundaryRootRoleGateConfig {
                    min_bbox_area: 256,
                    min_aspect_x100: 500,
                    ..ComponentBoundaryRootRoleGateConfig::default()
                },
                hull_gate: Some(HullDpUnionBboxGateConfig {
                    min_bbox_area: 256,
                    ..HullDpUnionBboxGateConfig::default()
                }),
            })
            .classify_into(
                ComponentBoundaryRootRoleClassifyArgs {
                    parent: &parent,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    pixels: &pixels,
                    roots: Some(&roots),
                    required_roots: None,
                    rois: &[roi(0, 0, 96, 96)],
                    frame_width: 160,
                    frame_height: 160,
                },
                &mut scratch,
                &mut active_roots,
                &mut hull_roots,
                &mut selected,
            );

        assert_eq!(report.visited_count, 3);
        assert_eq!(report.roi_rejected_count, 1);
        assert_eq!(report.active_count, 1);
        assert_eq!(report.hull_count, 1);
        assert_eq!(active_roots, [1, 0, 0]);
        assert_eq!(hull_roots, [0, 1, 0]);
        assert_eq!(
            selected.iter().map(|root| root.root).collect::<Vec<_>>(),
            [0, 1]
        );
    }

    #[test]
    fn bbox_active_extrema_gate_applies_forced_empty_and_area_range_policy() {
        let mut scratch = ComponentBoundaryBboxActiveExtremaGateScratch::default();

        let forced_empty = ComponentBoundaryBboxActiveExtremaGateCleaner::new(
            ComponentBoundaryBboxActiveExtremaGateConfig {
                force_bbox_active_extrema: true,
                active_min_area: 0,
                active_max_area: 0,
            },
        )
        .evaluate(
            ComponentBoundaryBboxActiveExtremaGateArgs {
                x0: 0,
                y0: 0,
                x1: 4,
                y1: 4,
            },
            &mut scratch,
        );
        assert_eq!(
            forced_empty,
            ComponentBoundaryBboxActiveExtremaGateReport {
                passed: false,
                rejected_empty_forced_range: true,
            }
        );

        let in_range = ComponentBoundaryBboxActiveExtremaGateCleaner::new(
            ComponentBoundaryBboxActiveExtremaGateConfig {
                force_bbox_active_extrema: true,
                active_min_area: 8,
                active_max_area: 20,
            },
        )
        .evaluate(
            ComponentBoundaryBboxActiveExtremaGateArgs {
                x0: 0,
                y0: 0,
                x1: 4,
                y1: 4,
            },
            &mut scratch,
        );
        assert_eq!(
            in_range,
            ComponentBoundaryBboxActiveExtremaGateReport {
                passed: true,
                rejected_empty_forced_range: false,
            }
        );

        let out_of_range = ComponentBoundaryBboxActiveExtremaGateCleaner::new(
            ComponentBoundaryBboxActiveExtremaGateConfig {
                force_bbox_active_extrema: true,
                active_min_area: 20,
                active_max_area: 30,
            },
        )
        .evaluate(
            ComponentBoundaryBboxActiveExtremaGateArgs {
                x0: 0,
                y0: 0,
                x1: 4,
                y1: 4,
            },
            &mut scratch,
        );
        assert!(!out_of_range.passed);
        assert!(!out_of_range.rejected_empty_forced_range);
    }

    #[test]
    fn component_boundary_quad_buffer_prepare_clears_and_reserves_for_target() {
        let mut quads = vec![1usize, 2, 3];
        let mut scratch = ComponentBoundaryQuadBufferPrepareScratch;

        let report = ComponentBoundaryQuadBufferPrepareCleaner::new(
            ComponentBoundaryQuadBufferPrepareConfig {
                clear: true,
                reserve_for_target: true,
            },
        )
        .prepare(
            ComponentBoundaryQuadBufferPrepareArgs {
                target_quad_count: 8,
                quads: &mut quads,
            },
            &mut scratch,
        );

        assert!(quads.is_empty());
        assert_eq!(report.target_quad_count, 8);
        assert!(report.cleared);
        assert!(report.capacity_after >= 8);

        quads.extend([4, 5]);
        let capacity = quads.capacity();
        let report = ComponentBoundaryQuadBufferPrepareCleaner::new(
            ComponentBoundaryQuadBufferPrepareConfig {
                clear: true,
                reserve_for_target: false,
            },
        )
        .prepare(
            ComponentBoundaryQuadBufferPrepareArgs {
                target_quad_count: 0,
                quads: &mut quads,
            },
            &mut scratch,
        );

        assert!(quads.is_empty());
        assert_eq!(report.capacity_after, capacity);
        assert!(!report.reserved);
    }

    #[test]
    fn prepares_trace_flags_from_root_roles_and_bounds() {
        let roots = [0, 1, 2, 9];
        let hull_roots = [1, 0, 1];
        let active_roots = [0, 1, 0];
        let x0 = [0, 10, 20];
        let y0 = [0, 10, 20];
        let x1 = [20, 30, 23];
        let y1 = [20, 30, 50];
        let mut active_bits = vec![9; 5];
        let mut support_bits = vec![9; 5];
        let mut scratch = ComponentBoundaryRootTraceFlagsCleanScratch::default();

        let report = ComponentBoundaryRootTraceFlagsCleaner::new(
            ComponentBoundaryRootTraceFlagsCleanConfig {
                hull_extrema: false,
                append_active_geom_alternates: false,
                force_bbox_active_extrema: true,
                bbox_active_min_area: 256,
                bbox_active_max_area: 500,
                packed_run_flags: true,
                ..ComponentBoundaryRootTraceFlagsCleanConfig::default()
            },
        )
        .prepare(
            ComponentBoundaryRootTraceFlagsCleanArgs {
                roots: &roots,
                label_count: 3,
                hull_roots: &hull_roots,
                active_roots: &active_roots,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                active_extrema_bits: &mut active_bits,
                support_bits: &mut support_bits,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryRootTraceFlagsCleanReport {
                visited_roots: 4,
                hull_candidate_roots: 2,
                extrema_candidate_roots: 1,
                active_roots: 1,
                support_bits_written: 3,
                skipped_roots: 1,
            }
        );
        assert_eq!(&active_bits[..3], &[0, 1, 0]);
        assert_eq!(&support_bits[..3], &[1, 2, 1]);
    }

    #[test]
    fn registers_component_boundary_root_once_and_resets_workspace() {
        let mut touched_roots = Vec::new();
        let mut seen_roots = vec![0u8; 3];
        let mut min_sum = vec![0; 3];
        let mut max_sum = vec![0; 3];
        let mut min_diff = vec![0; 3];
        let mut max_diff = vec![0; 3];
        let mut min_sum_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut max_sum_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut min_diff_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut max_diff_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut points_seen = vec![4usize; 3];
        let mut root_run_heads = vec![7usize; 3];
        let mut root_run_tails = vec![8usize; 3];
        let mut hull_run_heads = vec![9usize; 3];
        let mut hull_run_tails = vec![10usize; 3];
        let mut hull_span_counts = vec![11usize; 3];
        let mut scratch = ComponentBoundaryRootRegisterScratch;
        let cleaner =
            ComponentBoundaryRootRegisterCleaner::new(ComponentBoundaryRootRegisterConfig {
                reset_root_chain: true,
            });

        let report = cleaner.register(
            ComponentBoundaryRootRegisterArgs {
                root: 1,
                label_count: 3,
                no_run: usize::MAX,
                touched_roots: &mut touched_roots,
                seen_roots: &mut seen_roots,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                root_run_heads: Some(&mut root_run_heads),
                root_run_tails: Some(&mut root_run_tails),
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryRootRegisterReport {
                inserted: true,
                skipped: false,
            }
        );
        assert_eq!(touched_roots, [1]);
        assert_eq!(seen_roots[1], 1);
        assert_eq!(min_sum[1], i32::MAX);
        assert_eq!(max_sum[1], i32::MIN);
        assert_eq!(min_diff[1], i32::MAX);
        assert_eq!(max_diff[1], i32::MIN);
        assert_eq!(min_sum_point[1], PointI { x: 0, y: 0 });
        assert_eq!(points_seen[1], 0);
        assert_eq!(root_run_heads[1], usize::MAX);
        assert_eq!(root_run_tails[1], usize::MAX);
        assert_eq!(hull_run_heads[1], usize::MAX);
        assert_eq!(hull_run_tails[1], usize::MAX);
        assert_eq!(hull_span_counts[1], 0);

        let duplicate = cleaner.register(
            ComponentBoundaryRootRegisterArgs {
                root: 1,
                label_count: 3,
                no_run: usize::MAX,
                touched_roots: &mut touched_roots,
                seen_roots: &mut seen_roots,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                root_run_heads: Some(&mut root_run_heads),
                root_run_tails: Some(&mut root_run_tails),
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
            },
            &mut scratch,
        );
        assert_eq!(
            duplicate,
            ComponentBoundaryRootRegisterReport {
                inserted: false,
                skipped: false,
            }
        );
        assert_eq!(touched_roots, [1]);
    }

    #[test]
    fn registers_component_boundary_bounds_and_merges_duplicate_roots() {
        let bounds = [
            ComponentRunRootBounds {
                root: 1,
                x0: 4,
                y0: 5,
                x1: 10,
                y1: 12,
                pixels: 20,
            },
            ComponentRunRootBounds {
                root: 1,
                x0: 2,
                y0: 6,
                x1: 14,
                y1: 15,
                pixels: 7,
            },
        ];
        let mut touched_roots = Vec::new();
        let mut seen_roots = vec![0u8; 3];
        let mut x0 = vec![0usize; 3];
        let mut y0 = vec![0usize; 3];
        let mut x1 = vec![0usize; 3];
        let mut y1 = vec![0usize; 3];
        let mut pixels = vec![0usize; 3];
        let mut min_sum = vec![0; 3];
        let mut max_sum = vec![0; 3];
        let mut min_diff = vec![0; 3];
        let mut max_diff = vec![0; 3];
        let mut min_sum_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut max_sum_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut min_diff_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut max_diff_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut points_seen = vec![4usize; 3];
        let mut root_run_heads = vec![7usize; 3];
        let mut root_run_tails = vec![8usize; 3];
        let mut hull_run_heads = vec![9usize; 3];
        let mut hull_run_tails = vec![10usize; 3];
        let mut hull_span_counts = vec![11usize; 3];
        let mut scratch = ComponentBoundaryRootBoundsRegisterScratch::default();

        let report = ComponentBoundaryRootBoundsRegisterCleaner::new(
            ComponentBoundaryRootBoundsRegisterConfig {
                reset_root_chain: true,
            },
        )
        .register_bounds(
            ComponentBoundaryRootBoundsRegisterArgs {
                bounds: &bounds,
                label_count: 3,
                no_run: usize::MAX,
                touched_roots: &mut touched_roots,
                seen_roots: &mut seen_roots,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                root_run_heads: Some(&mut root_run_heads),
                root_run_tails: Some(&mut root_run_tails),
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryRootBoundsRegisterReport {
                visited_bounds: 2,
                inserted_roots: 1,
                merged_roots: 1,
                skipped_roots: 0,
            }
        );
        assert_eq!(touched_roots, [1]);
        assert_eq!((x0[1], y0[1], x1[1], y1[1]), (2, 5, 14, 15));
        assert_eq!(pixels[1], 27);
        assert_eq!(points_seen[1], 0);
        assert_eq!(root_run_heads[1], usize::MAX);
        assert_eq!(hull_span_counts[1], 0);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl ComponentRunSpanEntry for TestRun {
        fn component_y(self) -> usize {
            self.y
        }

        fn component_x0(self) -> usize {
            self.x0
        }

        fn component_x1(self) -> usize {
            self.x1
        }

        fn component_label(self) -> usize {
            self.label
        }
    }

    #[test]
    fn builds_subcomponent_boundary_extrema_slots_from_active_runs() {
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 4,
                label: 0,
            },
            TestRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 0,
            },
            TestRun {
                y: 4,
                x0: 6,
                x1: 9,
                label: 1,
            },
        ];
        let row_offsets = [0usize, 0, 1, 2, 2, 3];
        let source_parent = [0usize, 1];
        let active_source_roots = [1u8, 0];
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut min_sum = Vec::new();
        let mut max_sum = Vec::new();
        let mut min_diff = Vec::new();
        let mut max_diff = Vec::new();
        let mut min_sum_point = Vec::new();
        let mut max_sum_point = Vec::new();
        let mut min_diff_point = Vec::new();
        let mut max_diff_point = Vec::new();
        let mut points_seen = Vec::new();
        let mut scratch = ComponentRunSubcomponentBoundaryExtremaBuildScratch::default();

        let report = ComponentRunSubcomponentBoundaryExtremaBuilder::default()
            .build(
                ComponentRunSubcomponentBoundaryExtremaBuildArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    source_parent: &source_parent,
                    source_labels_rooted: true,
                    active_source_roots: &active_source_roots,
                    frame_width: 8,
                    frame_height: 5,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    min_sum: &mut min_sum,
                    max_sum: &mut max_sum,
                    min_diff: &mut min_diff,
                    max_diff: &mut max_diff,
                    min_sum_point: &mut min_sum_point,
                    max_sum_point: &mut max_sum_point,
                    min_diff_point: &mut min_diff_point,
                    max_diff_point: &mut max_diff_point,
                    points_seen: &mut points_seen,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.visited_runs, 3);
        assert_eq!(report.accepted_runs, 2);
        assert_eq!(report.components, 2);
        assert_eq!(parent, vec![0, 0]);
        assert_eq!((x0[0], y0[0], x1[0], y1[0], pixels[0]), (1, 1, 4, 3, 6));
        assert_eq!(pixels[1], 0);
        assert_eq!(points_seen[0], 8);
        assert_eq!(min_sum_point[0], PointI { x: 1, y: 1 });
        assert_eq!(max_sum_point[0], PointI { x: 4, y: 3 });
    }

    #[test]
    fn rebuilds_boundary_extrema_slots_for_active_component_runs() {
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 4,
                label: 1,
            },
            TestRun {
                y: 2,
                x0: 2,
                x1: 5,
                label: 1,
            },
            TestRun {
                y: 3,
                x0: 6,
                x1: 9,
                label: 2,
            },
        ];
        let parent = [0usize, 0, 2];
        let active_roots = [1u8, 0, 0];
        let mut min_sum = vec![123, 123, 123];
        let mut max_sum = vec![123, 123, 123];
        let mut min_diff = vec![123, 123, 123];
        let mut max_diff = vec![123, 123, 123];
        let mut min_sum_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut max_sum_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut min_diff_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut max_diff_point = vec![PointI { x: 9, y: 9 }; 3];
        let mut points_seen = vec![9usize; 3];
        let mut scratch = ComponentRunBoundaryExtremaSlotRebuildScratch::default();

        let report = ComponentRunBoundaryExtremaSlotRebuilder::default().rebuild(
            ComponentRunBoundaryExtremaSlotRebuildArgs {
                runs: &runs,
                parent: &parent,
                labels_rooted: false,
                active_roots: &active_roots,
                frame_width: 8,
                frame_height: 6,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunBoundaryExtremaSlotRebuildReport {
                active_roots: 1,
                visited_runs: 3,
                updated_runs: 2,
                skipped_runs: 1,
            }
        );
        assert_eq!(points_seen[0], 8);
        assert_eq!(points_seen[1], 9);
        assert_eq!(points_seen[2], 9);
        assert_eq!(min_sum_point[0], PointI { x: 1, y: 1 });
        assert_eq!(max_sum_point[0], PointI { x: 5, y: 3 });
    }

    #[test]
    fn maybe_rebuilds_boundary_extrema_from_runs_or_hull_spans() {
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 4,
                label: 1,
            },
            TestRun {
                y: 2,
                x0: 2,
                x1: 5,
                label: 1,
            },
        ];
        let parent = [0usize, 1];
        let active_roots = [0u8, 1];
        let roots = [1usize];
        let row_spans = [
            crate::HullRowSpanRecord {
                y: 1,
                min_x: 2,
                max_x: 5,
            },
            crate::HullRowSpanRecord {
                y: 3,
                min_x: 1,
                max_x: 6,
            },
        ];
        let run_heads = [usize::MAX, 0];
        let run_next = [1, usize::MAX];

        let mut min_sum = vec![123, 123];
        let mut max_sum = vec![123, 123];
        let mut min_diff = vec![123, 123];
        let mut max_diff = vec![123, 123];
        let mut min_sum_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut max_sum_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut min_diff_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut max_diff_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut points_seen = vec![9usize; 2];
        let mut scratch = ComponentBoundaryExtremaRebuildMaybeScratch::default();

        let run_report = ComponentBoundaryExtremaRebuildMaybeCleaner::default().rebuild(
            ComponentBoundaryExtremaRebuildMaybeArgs {
                rebuild: true,
                labels: 2,
                geometry_ready: false,
                roots: &roots,
                no_span: usize::MAX,
                run_heads: &run_heads,
                run_next: &run_next,
                row_spans: &row_spans,
                runs: &runs,
                parent: &parent,
                labels_rooted: true,
                active_roots: &active_roots,
                frame_width: 8,
                frame_height: 6,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            run_report.source,
            ComponentBoundaryExtremaRebuildSource::Runs
        );
        assert_eq!(run_report.run_report.unwrap().updated_runs, 2);
        assert_eq!(points_seen[1], 8);
        assert_eq!(min_sum_point[1], PointI { x: 1, y: 1 });
        assert_eq!(max_sum_point[1], PointI { x: 5, y: 3 });

        points_seen.fill(9);
        min_sum_point.fill(PointI { x: 9, y: 9 });
        max_sum_point.fill(PointI { x: 9, y: 9 });

        let hull_report = ComponentBoundaryExtremaRebuildMaybeCleaner::default().rebuild(
            ComponentBoundaryExtremaRebuildMaybeArgs {
                rebuild: true,
                labels: 2,
                geometry_ready: true,
                roots: &roots,
                no_span: usize::MAX,
                run_heads: &run_heads,
                run_next: &run_next,
                row_spans: &row_spans,
                runs: &runs,
                parent: &parent,
                labels_rooted: true,
                active_roots: &active_roots,
                frame_width: 8,
                frame_height: 6,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            hull_report.source,
            ComponentBoundaryExtremaRebuildSource::HullSpans
        );
        assert_eq!(hull_report.hull_span_report.unwrap().updated_span_count, 2);
        assert_eq!(points_seen[1], 8);
        assert_eq!(min_sum_point[1], PointI { x: 2, y: 1 });
        assert_eq!(max_sum_point[1], PointI { x: 6, y: 4 });
    }

    #[test]
    fn appends_boundary_extrema_hull_spans_for_rooted_runs() {
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 4,
                label: 0,
            },
            TestRun {
                y: 2,
                x0: 2,
                x1: 5,
                label: 0,
            },
        ];
        let mut min_sum = vec![i32::MAX];
        let mut max_sum = vec![i32::MIN];
        let mut min_diff = vec![i32::MAX];
        let mut max_diff = vec![i32::MIN];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }];
        let mut points_seen = vec![0usize];
        let mut run_heads = vec![usize::MAX];
        let mut run_tails = vec![usize::MAX];
        let mut span_counts = vec![0usize];
        let mut run_next = Vec::new();
        let mut row_spans = Vec::<crate::HullRowSpanRecord>::new();
        let mut scratch = ComponentRunBoundaryExtremaHullSpanAppendScratch::default();

        let report = ComponentRunBoundaryExtremaHullSpanAppender::default().append(
            ComponentRunBoundaryExtremaHullSpanAppendArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 8,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut run_heads,
                hull_run_tails: &mut run_tails,
                hull_span_counts: &mut span_counts,
                hull_run_next: &mut run_next,
                hull_row_spans: &mut row_spans,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunBoundaryExtremaHullSpanAppendReport {
                visited_runs: 2,
                appended_runs: 2,
                extrema_updates: 2,
                hull_spans: 2,
            }
        );
        assert_eq!(points_seen[0], 8);
        assert_eq!(span_counts[0], 2);
        assert_eq!(row_spans.len(), 2);
        assert_eq!(min_sum_point[0], PointI { x: 1, y: 1 });
        assert_eq!(max_sum_point[0], PointI { x: 5, y: 3 });
    }

    #[test]
    fn selects_component_run_boundary_extrema_quads() {
        let runs = [
            TestRun {
                y: 1,
                x0: 1,
                x1: 4,
                label: 0,
            },
            TestRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 1,
                x1: 4,
                label: 0,
            },
        ];
        let parent = [0];
        let x0 = [1];
        let y0 = [1];
        let x1 = [4];
        let y1 = [4];
        let pixels = [9];
        let mut scratch = ComponentRunBoundaryExtremaSelectScratch::default();
        let mut quads = Vec::new();

        let report =
            ComponentRunBoundaryExtremaSelector::new(ComponentRunBoundaryExtremaSelectConfig {
                roots: ComponentBoundaryRootSelectConfig {
                    min_bbox_area: 1,
                    min_side: 0,
                    require_roi_intersection: true,
                    prefilter: None,
                    hull_gate: None,
                },
                support_gate: None,
            })
            .select_into(
                ComponentRunBoundaryExtremaSelectArgs {
                    runs: &runs,
                    parent: &parent,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    pixels: &pixels,
                    roots: None,
                    required_roots: None,
                    rois: &[roi(0, 0, 8, 8)],
                    frame_width: 8,
                    frame_height: 8,
                },
                &mut scratch,
                &mut quads,
            )
            .unwrap();

        assert_eq!(report.selected_roots, 1);
        assert_eq!(report.active_roots, 1);
        assert_eq!(report.quads, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].root, 0);
    }

    #[test]
    fn component_run_subcomponent_bbox_sweep_clips_runs_to_selected_bounds() {
        let runs = [
            TestRun {
                y: 0,
                x0: 0,
                x1: 8,
                label: 0,
            },
            TestRun {
                y: 1,
                x0: 0,
                x1: 8,
                label: 0,
            },
            TestRun {
                y: 2,
                x0: 0,
                x1: 8,
                label: 0,
            },
            TestRun {
                y: 3,
                x0: 0,
                x1: 8,
                label: 0,
            },
        ];
        let row_offsets = [0, 1, 2, 3, 4];
        let parent = [0];
        let x0 = [2];
        let y0 = [1];
        let x1 = [6];
        let y1 = [4];
        let pixels = [12];
        let mut scratch = ComponentRunSubcomponentBboxSweepScratch::default();
        let mut quads = Vec::new();

        let report =
            ComponentRunSubcomponentBboxSweepFinder::new(ComponentRunSubcomponentBboxSweepConfig {
                min_bbox_area: 1,
                min_side: 1,
            })
            .find_into(
                ComponentRunSubcomponentBboxSweepArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &parent,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    pixels: &pixels,
                    rois: &[roi(0, 0, 8, 8)],
                    frame_width: 8,
                    frame_height: 4,
                },
                &mut scratch,
                &mut quads,
            )
            .unwrap();

        assert_eq!(report.selected_roots, 1);
        assert_eq!(report.visited_runs, 3);
        assert_eq!(report.updated_runs, 3);
        assert_eq!(report.quads, 1);
        assert_eq!(quads[0].root, 0);
        assert!(
            quads[0]
                .quad
                .corners
                .iter()
                .all(|point| point.x >= 2 && point.x <= 6)
        );
    }

    #[test]
    fn active_extrema_quad_emitter_selects_bbox_and_active_alternate() {
        let roots = [0usize];
        let active_roots = [1u8];
        let hull_roots = [0u8];
        let x0 = [2usize];
        let y0 = [3usize];
        let x1 = [12usize];
        let y1 = [15usize];
        let active_quad = ComponentBoundaryExtremaQuad {
            root: 0,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 2, y: 3 },
                    PointI { x: 12, y: 3 },
                    PointI { x: 12, y: 15 },
                    PointI { x: 2, y: 15 },
                ],
            },
        };
        let mut dst = Vec::new();
        let mut scratch = ComponentBoundaryActiveExtremaQuadEmitScratch::default();

        let report = ComponentBoundaryActiveExtremaQuadEmitter::new(
            ComponentBoundaryActiveExtremaQuadEmitConfig {
                active_bbox_only: false,
                bbox_active_extrema: true,
                hull_extrema: false,
                append_active_geom_alternates: true,
                filter_basic: true,
                bbox_gate: ComponentBoundaryBboxActiveExtremaGateConfig {
                    force_bbox_active_extrema: true,
                    active_min_area: 10_000,
                    active_max_area: 20_000,
                },
            },
        )
        .emit(
            ComponentBoundaryActiveExtremaQuadEmitArgs {
                roots: &roots,
                active_roots: &active_roots,
                hull_roots: &hull_roots,
                x0: &x0,
                y0: &y0,
                x1: &x1,
                y1: &y1,
                frame_width: 20,
                frame_height: 20,
                active_extrema_quads: &[active_quad],
                dst: &mut dst,
            },
            &mut scratch,
        );

        assert_eq!(report.visited_roots, 1);
        assert_eq!(report.emitted_quads, 1);
        assert_eq!(report.emitted_alternates, 1);
        assert_eq!(dst.len(), 2);
        assert!(dst[0].append_sliver_variants);
        assert!(!dst[1].append_sliver_variants);
        assert_eq!(point_quad_i_bounds(dst[0].quad.corners), (2, 3, 12, 15));
    }

    #[test]
    fn current_component_boundary_trace_config_defaults_match_current_pipeline_policy() {
        let config = CurrentComponentBoundaryTraceConfig::default();

        assert!(!config.subcomponents);
        assert!(!config.hybrid_subcomponents);
        assert_eq!(config.hybrid_min_bbox_area, 1024);
        assert_eq!(config.hybrid_min_side, 0);
        assert_eq!(config.hybrid_max_density_x1000, 1000);
        assert!(!config.per_roi_spans);
        assert!(!config.bbox_all_runs);
        assert!(!config.supplement_bbox_all_runs);
        assert!(config.selective_bbox_supplement);
        assert_eq!(config.selective_max_bbox_area, 1_536);
        assert_eq!(config.selective_min_coverage_x100, 0);
        assert_eq!(config.selective_max_coverage_x100, 0);
        assert_eq!(config.selective_max_density_x1000, 0);
        assert!(!config.per_roi);
    }
}
