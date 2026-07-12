#[cfg(feature = "threshold-substage-timing")]
use crate::run_label::ComponentRunEntryInPlaceRowLabelRangeArgs;
use crate::run_label::{
    ComponentRunLabelEventSink, ComponentRunLabelRunEvent, component_label_find_compress,
    component_label_find_readonly, component_run_label_geometry_events_enabled,
};
use crate::{
    ComponentRowRunRecord, ComponentRunBufferedRowLabelConfig, ComponentRunBufferedRowLabelMode,
    ComponentRunEntryBandMergeSource, ComponentRunEntrySplitBoundaryMergeArgs,
    ComponentRunEntrySplitBoundaryMerger, ComponentRunOnlineLabelConfig, ComponentRunRecord,
    ComponentRunSpanEntry, DualGridEntryThresholdWindowLabelArgs,
    DualGridEntryThresholdWindowLabelScratch, DualGridEntryThresholdWindowLabeler,
    DualGridThresholdRunBuildConfig, EidosResult, ThresholdActiveCell,
    ThresholdActiveCellBandEntryRunBuildConfig, ThresholdActiveCellBandEntryRunLabelArgs,
    ThresholdActiveCellBandEntryRunLabelScratch, ThresholdActiveCellBandEntryRunLabelStrategy,
    ThresholdActiveCellBandEntryRunLabeler, ThresholdActiveCellBandRunBuildConfig,
    ThresholdActiveCellBandRunEmitProfile, ThresholdActiveCellGroupConfig,
    TraceComponentLabelCompressAllArgs, TraceComponentLabelResolveScratch,
    TraceComponentLabelResolver, TraceComponentRunBandMergeArgs, TraceComponentRunBandMergeConfig,
    TraceComponentRunBandMergeScratch, TraceComponentRunBandMerger,
    TraceComponentRunSplitBoundaryMergeArgs, TraceComponentRunSplitBoundaryMergeConfig,
    TraceComponentRunSplitBoundaryMergeScratch, TraceComponentRunSplitBoundaryMerger,
    TraceComponentRunWorkspaceDrainArgs, TraceComponentRunWorkspaceDrainReport,
    TraceComponentRunWorkspaceDrainScratch, TraceComponentRunWorkspaceDrainer,
    TraceDualGridDirectRunCleanParams,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LabeledRowrunRangeLeanConfig {
    pub label_from_runs: bool,
    pub lean_bounds: bool,
    pub pair_pending: bool,
    pub pair_any_pending: bool,
    pub quad_pending: bool,
    pub oct_pending: bool,
    pub group_max: usize,
    pub quad_min: usize,
    pub gap2: bool,
    pub gap2_inner: bool,
    pub pregroup: bool,
    pub full_spans: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabeledRowrunRangeConfig {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub build_bounds: bool,
    pub run_merge_gap: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub count_pixels: bool,
    pub reuse_prev_labels: bool,
    pub reuse_raw_prev_labels: bool,
    pub lean_cell_keep: bool,
    pub specialize_defaults: bool,
    pub lean_default: bool,
    pub direct_profile: bool,
    pub lean: LabeledRowrunRangeLeanConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabeledRowrunRangeTuning {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub run_merge_gap: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub count_pixels: bool,
    pub reuse_prev_labels: bool,
    pub reuse_raw_prev_labels: bool,
    pub lean_cell_keep: bool,
    pub specialize_defaults: bool,
    pub lean_default: bool,
    pub direct_profile: bool,
    pub lean: LabeledRowrunRangeLeanConfig,
}

impl LabeledRowrunRangeTuning {
    pub fn range_config(
        self,
        build_bounds: bool,
        cell_keep_present: bool,
    ) -> LabeledRowrunRangeConfig {
        LabeledRowrunRangeConfig {
            mask_tile: self.mask_tile,
            threshold: self.threshold,
            min_range: self.min_range,
            build_bounds,
            run_merge_gap: self.run_merge_gap,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
            count_pixels: self.count_pixels,
            reuse_prev_labels: self.reuse_prev_labels,
            reuse_raw_prev_labels: self.reuse_raw_prev_labels,
            lean_cell_keep: cell_keep_present && self.lean_cell_keep,
            specialize_defaults: self.specialize_defaults,
            lean_default: self.lean_default,
            direct_profile: self.direct_profile,
            lean: self.lean,
        }
    }
}

impl LabeledRowrunRangeConfig {
    pub fn packed_word_build_config(self, width: usize) -> ThresholdActiveCellBandRunBuildConfig {
        let shift = self.mask_tile / 2;
        let cells_x = width.div_ceil(shift);
        let width_aligned = width.is_multiple_of(shift);
        let pair_partial_cells = width_aligned && self.lean.pair_pending;
        let gap2_partial_cells = width_aligned && self.lean.gap2;
        let gap2_inner_cells = width_aligned && !gap2_partial_cells && self.lean.gap2_inner;
        let pregroup = width_aligned && self.lean.pregroup;
        ThresholdActiveCellBandRunBuildConfig {
            tile_size: self.mask_tile,
            threshold: self.threshold,
            min_range: self.min_range,
            min_mixed_cell_range: self.min_mixed_cell_range,
            min_dark_pixels: self.min_dark_pixels,
            pack_full_spans: self.lean.full_spans && cells_x <= u8::MAX as usize,
            merge_gap: if gap2_partial_cells || gap2_inner_cells {
                2
            } else {
                self.run_merge_gap
            },
            group: ThresholdActiveCellGroupConfig {
                quad_partial_cells: pregroup && self.lean.quad_pending,
                quad_partial_max: if self.lean.oct_pending {
                    self.lean.group_max
                } else {
                    4
                },
                quad_partial_min: self.lean.quad_min,
                pair_partial_cells: pregroup && pair_partial_cells,
                pair_any_partial_cells: pair_partial_cells && self.lean.pair_any_pending,
            },
        }
    }
}

pub type TraceLabeledRowrunRangeTuning = LabeledRowrunRangeTuning;
pub type TraceLabeledRowrunRangeCleanTuning = TraceLabeledRowrunRangeTuning;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDirectMaskRunTuning {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub run_merge_gap: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub count_pixels: bool,
}

impl TraceDirectMaskRunTuning {
    pub fn direct_run_params(self) -> TraceDualGridDirectRunCleanParams {
        TraceDualGridDirectRunCleanParams {
            tile_size: self.mask_tile,
            threshold: self.threshold,
            min_range: self.min_range,
            merge_gap: self.run_merge_gap,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
            count_pixels: self.count_pixels,
        }
    }

    pub fn labeled_rowrun_tuning(
        self,
        reuse_prev_labels: bool,
        reuse_raw_prev_labels: bool,
        lean_cell_keep: bool,
        specialize_defaults: bool,
        lean_default: bool,
        direct_profile: bool,
        lean: TraceLabeledRowrunRangeLeanCleanConfig,
    ) -> TraceLabeledRowrunRangeCleanTuning {
        TraceLabeledRowrunRangeCleanTuning {
            mask_tile: self.mask_tile,
            threshold: self.threshold,
            min_range: self.min_range,
            run_merge_gap: self.run_merge_gap,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
            count_pixels: self.count_pixels,
            reuse_prev_labels,
            reuse_raw_prev_labels,
            lean_cell_keep,
            specialize_defaults,
            lean_default,
            direct_profile,
            lean,
        }
    }
}

pub type TraceDirectMaskRunCleanTuning = TraceDirectMaskRunTuning;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabeledRowrunRangeReport {
    pub mask_pixels: usize,
    pub pre_filter_run_count: usize,
    pub post_filter_run_count: usize,
    pub active_cell_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
    pub support_filter_dropped_runs: usize,
    pub support_filter_dropped_pixels: usize,
    pub same_candidate_rows: usize,
    pub same_hit_rows: usize,
    pub same_hit_runs: usize,
    pub label_new_count: usize,
    pub label_union_count: usize,
    pub label_find_count: usize,
    pub label_previous_scan_count: usize,
    pub label_overlap_count: usize,
    pub label_bound_update_count: usize,
    pub empty_active_band_skip_count: usize,
    pub empty_active_row_skip_count: usize,
    pub select_us: f64,
    pub row_emit_us: f64,
    pub row_label_us: f64,
    pub slab_clear_us: f64,
    pub slab_cell_fill_us: f64,
    pub slab_bit_read_us: f64,
    pub slab_run_push_us: f64,
    pub slab_profile_us: f64,
    pub slab_cell_fill_unaccounted_us: f64,
    pub slab_scan_us: f64,
    pub emit_profile: ThresholdActiveCellBandRunEmitProfile,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LabeledRowrunRangeScratch {
    active_cell_label:
        ThresholdActiveCellBandEntryRunLabelScratch<ComponentRunRecord, ComponentRowRunRecord>,
    window_label:
        DualGridEntryThresholdWindowLabelScratch<ComponentRunRecord, ComponentRowRunRecord>,
}

#[derive(Default)]
pub struct LabeledRowrunRangeEmitter;

pub type TraceLabeledRowrunRangeArgs<'a> = LabeledRowrunRangeArgs<'a>;
pub type TraceLabeledRowrunRangeConfig = LabeledRowrunRangeConfig;
pub type TraceLabeledRowrunRangeLeanConfig = LabeledRowrunRangeLeanConfig;
pub type TraceLabeledRowrunRangeReport = LabeledRowrunRangeReport;
pub type TraceLabeledRowrunRangeCleanConfig = TraceLabeledRowrunRangeConfig;
pub type TraceLabeledRowrunRangeLeanCleanConfig = TraceLabeledRowrunRangeLeanConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunRangeScratch {
    range: LabeledRowrunRangeScratch,
}

#[derive(Default)]
pub struct TraceLabeledRowrunRangeEmitter;

fn two_range_stage_wall_us(top: f64, bottom: f64) -> f64 {
    #[cfg(feature = "rayon")]
    {
        top.max(bottom)
    }
    #[cfg(not(feature = "rayon"))]
    {
        top + bottom
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LabeledRowrunBand {
    pub y_start: usize,
    pub mask_pixels: usize,
    pub runs: Vec<ComponentRunRecord>,
    pub parent: Vec<usize>,
    pub offsets: Vec<usize>,
    pub prev: Vec<ComponentRowRunRecord>,
    pub curr: Vec<ComponentRowRunRecord>,
    pub active: Vec<ThresholdActiveCell>,
}

pub type TraceLabeledRowrunBand = LabeledRowrunBand;
pub type TraceLabeledRowrunCleanBand = TraceLabeledRowrunBand;

pub struct TraceLabeledRowrunBandDrainArgs<'a> {
    pub band: &'a mut TraceLabeledRowrunBand,
}

pub type TraceLabeledRowrunBandDrainCleanArgs<'a> = TraceLabeledRowrunBandDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandDrainConfig;

pub type TraceLabeledRowrunBandDrainCleanConfig = TraceLabeledRowrunBandDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandDrainReport {
    pub y_start: usize,
    pub mask_pixels: usize,
    pub runs: Vec<ComponentRunRecord>,
    pub parent: Vec<usize>,
    pub offsets: Vec<usize>,
    pub prev: Vec<ComponentRowRunRecord>,
    pub curr: Vec<ComponentRowRunRecord>,
    pub active: Vec<ThresholdActiveCell>,
}

pub type TraceLabeledRowrunBandDrainCleanReport = TraceLabeledRowrunBandDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandDrainScratch;

pub type TraceLabeledRowrunBandDrainCleanScratch = TraceLabeledRowrunBandDrainScratch;

pub struct TraceLabeledRowrunBandDrainer {
    config: TraceLabeledRowrunBandDrainConfig,
}

pub struct TraceLabeledRowrunBandDrainCleaner {
    drainer: TraceLabeledRowrunBandDrainer,
}

pub struct TraceLabeledRowrunBandRestoreArgs<'a> {
    pub band: TraceLabeledRowrunBandDrainReport,
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub row_offsets: &'a mut Vec<usize>,
    pub prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
}

pub type TraceLabeledRowrunBandRestoreCleanArgs<'a> = TraceLabeledRowrunBandRestoreArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandRestoreConfig;

pub type TraceLabeledRowrunBandRestoreCleanConfig = TraceLabeledRowrunBandRestoreConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandRestoreReport {
    pub run_count: usize,
    pub label_count: usize,
    pub active_cell_count: usize,
}

pub type TraceLabeledRowrunBandRestoreCleanReport = TraceLabeledRowrunBandRestoreReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandRestoreScratch;

pub type TraceLabeledRowrunBandRestoreCleanScratch = TraceLabeledRowrunBandRestoreScratch;

pub struct TraceLabeledRowrunBandRestorer {
    config: TraceLabeledRowrunBandRestoreConfig,
}

pub struct TraceLabeledRowrunBandRestoreCleaner {
    restorer: TraceLabeledRowrunBandRestorer,
}

pub struct TraceLabeledRowrunBandSetDrainArgs<'a> {
    pub bands: &'a mut [TraceLabeledRowrunBand],
}

pub type TraceLabeledRowrunBandSetDrainCleanArgs<'a> = TraceLabeledRowrunBandSetDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandSetDrainConfig;

pub type TraceLabeledRowrunBandSetDrainCleanConfig = TraceLabeledRowrunBandSetDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandSetDrainReport {
    pub bands: Vec<TraceLabeledRowrunBandDrainReport>,
}

pub type TraceLabeledRowrunBandSetDrainCleanReport = TraceLabeledRowrunBandSetDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandSetDrainScratch {
    band: TraceLabeledRowrunBandDrainScratch,
}

pub type TraceLabeledRowrunBandSetDrainCleanScratch = TraceLabeledRowrunBandSetDrainScratch;

pub struct TraceLabeledRowrunBandSetDrainer {
    config: TraceLabeledRowrunBandSetDrainConfig,
}

pub struct TraceLabeledRowrunBandSetDrainCleaner {
    drainer: TraceLabeledRowrunBandSetDrainer,
}

pub struct TraceLabeledRowrunSideDrainArgs<'a> {
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub row_offsets: &'a mut Vec<usize>,
    pub prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
}

pub type TraceLabeledRowrunSideDrainCleanArgs<'a> = TraceLabeledRowrunSideDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSideDrainConfig;

pub type TraceLabeledRowrunSideDrainCleanConfig = TraceLabeledRowrunSideDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSideDrainReport {
    pub runs: Vec<ComponentRunRecord>,
    pub parent: Vec<usize>,
    pub row_offsets: Vec<usize>,
    pub prev_runs: Vec<ComponentRowRunRecord>,
    pub curr_runs: Vec<ComponentRowRunRecord>,
    pub active_cells: Vec<ThresholdActiveCell>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
}

pub type TraceLabeledRowrunSideDrainCleanReport = TraceLabeledRowrunSideDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSideDrainScratch;

pub type TraceLabeledRowrunSideDrainCleanScratch = TraceLabeledRowrunSideDrainScratch;

pub struct TraceLabeledRowrunSideDrainer {
    config: TraceLabeledRowrunSideDrainConfig,
}

pub struct TraceLabeledRowrunSideDrainCleaner {
    drainer: TraceLabeledRowrunSideDrainer,
}

pub struct TraceLabeledRowrunSidePairDrainArgs<'a> {
    pub top: TraceLabeledRowrunSideDrainArgs<'a>,
    pub bottom: TraceLabeledRowrunSideDrainArgs<'a>,
}

pub type TraceLabeledRowrunSidePairDrainCleanArgs<'a> = TraceLabeledRowrunSidePairDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSidePairDrainConfig;

pub type TraceLabeledRowrunSidePairDrainCleanConfig = TraceLabeledRowrunSidePairDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSidePairDrainReport {
    pub top: TraceLabeledRowrunSideDrainReport,
    pub bottom: TraceLabeledRowrunSideDrainReport,
}

pub type TraceLabeledRowrunSidePairDrainCleanReport = TraceLabeledRowrunSidePairDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSidePairDrainScratch {
    side: TraceLabeledRowrunSideDrainScratch,
}

pub type TraceLabeledRowrunSidePairDrainCleanScratch = TraceLabeledRowrunSidePairDrainScratch;

pub struct TraceLabeledRowrunSidePairDrainer {
    config: TraceLabeledRowrunSidePairDrainConfig,
}

pub struct TraceLabeledRowrunSidePairDrainCleaner {
    drainer: TraceLabeledRowrunSidePairDrainer,
}

pub struct TraceLabeledRowrunSideWorkspaceDrainArgs<'a> {
    pub side: TraceLabeledRowrunSideDrainArgs<'a>,
    pub workspace: TraceComponentRunWorkspaceDrainArgs<'a>,
}

pub type TraceLabeledRowrunSideWorkspaceDrainCleanArgs<'a> =
    TraceLabeledRowrunSideWorkspaceDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSideWorkspaceDrainConfig;

pub type TraceLabeledRowrunSideWorkspaceDrainCleanConfig =
    TraceLabeledRowrunSideWorkspaceDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSideWorkspaceDrainReport {
    pub side: TraceLabeledRowrunSideDrainReport,
    pub workspace: TraceComponentRunWorkspaceDrainReport,
}

pub type TraceLabeledRowrunSideWorkspaceDrainCleanReport =
    TraceLabeledRowrunSideWorkspaceDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSideWorkspaceDrainScratch {
    side: TraceLabeledRowrunSideDrainScratch,
    workspace: TraceComponentRunWorkspaceDrainScratch,
}

pub type TraceLabeledRowrunSideWorkspaceDrainCleanScratch =
    TraceLabeledRowrunSideWorkspaceDrainScratch;

pub struct TraceLabeledRowrunSideWorkspaceDrainer {
    config: TraceLabeledRowrunSideWorkspaceDrainConfig,
}

pub struct TraceLabeledRowrunSideWorkspaceDrainCleaner {
    drainer: TraceLabeledRowrunSideWorkspaceDrainer,
}

pub struct TraceLabeledRowrunSidePairWorkspaceDrainArgs<'a> {
    pub sides: TraceLabeledRowrunSidePairDrainArgs<'a>,
    pub workspace: TraceComponentRunWorkspaceDrainArgs<'a>,
}

pub type TraceLabeledRowrunSidePairWorkspaceDrainCleanArgs<'a> =
    TraceLabeledRowrunSidePairWorkspaceDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSidePairWorkspaceDrainConfig;

pub type TraceLabeledRowrunSidePairWorkspaceDrainCleanConfig =
    TraceLabeledRowrunSidePairWorkspaceDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSidePairWorkspaceDrainReport {
    pub sides: TraceLabeledRowrunSidePairDrainReport,
    pub workspace: TraceComponentRunWorkspaceDrainReport,
}

pub type TraceLabeledRowrunSidePairWorkspaceDrainCleanReport =
    TraceLabeledRowrunSidePairWorkspaceDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunSidePairWorkspaceDrainScratch {
    sides: TraceLabeledRowrunSidePairDrainScratch,
    workspace: TraceComponentRunWorkspaceDrainScratch,
}

pub type TraceLabeledRowrunSidePairWorkspaceDrainCleanScratch =
    TraceLabeledRowrunSidePairWorkspaceDrainScratch;

pub struct TraceLabeledRowrunSidePairWorkspaceDrainer {
    config: TraceLabeledRowrunSidePairWorkspaceDrainConfig,
}

pub struct TraceLabeledRowrunSidePairWorkspaceDrainCleaner {
    drainer: TraceLabeledRowrunSidePairWorkspaceDrainer,
}

pub struct TraceLabeledRowrunBandArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

pub type TraceLabeledRowrunBandConfig = TraceLabeledRowrunRangeConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunBandScratch {
    range: TraceLabeledRowrunRangeScratch,
    x0: Vec<usize>,
    y0: Vec<usize>,
    x1: Vec<usize>,
    y1: Vec<usize>,
    pixels: Vec<usize>,
}

#[derive(Default)]
pub struct TraceLabeledRowrunBandEmitter;

#[allow(clippy::too_many_arguments)]
pub struct TraceLabeledRowrunEightBandPublishArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub split_ys: [usize; 7],
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub config: TraceLabeledRowrunBandConfig,
    pub compress_labels: bool,
    pub relabel_runs_to_roots: bool,
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub row_offsets: &'a mut Vec<usize>,
    pub prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub spill_bands: &'a mut [TraceLabeledRowrunBand; 7],
}

pub type TraceLabeledRowrunEightBandPublishCleanArgs<'a> =
    TraceLabeledRowrunEightBandPublishArgs<'a>;

#[allow(clippy::too_many_arguments)]
pub struct TraceLabeledRowrunFourBandPublishArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub split_ys: [usize; 3],
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub config: TraceLabeledRowrunBandConfig,
    pub compress_labels: bool,
    pub relabel_runs_to_roots: bool,
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub row_offsets: &'a mut Vec<usize>,
    pub prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub spill_bands: &'a mut [TraceLabeledRowrunBand; 3],
}

pub type TraceLabeledRowrunFourBandPublishReport = TraceLabeledRowrunEightBandPublishReport;
pub type TraceLabeledRowrunFourBandPublishCleanArgs<'a> = TraceLabeledRowrunFourBandPublishArgs<'a>;

#[allow(clippy::too_many_arguments)]
pub struct TraceLabeledRowrunTwoRangePublishArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub split_y: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub cell_keep: Option<&'a [u8]>,
    pub config: TraceLabeledRowrunRangeConfig,
    pub top_runs: &'a mut Vec<ComponentRunRecord>,
    pub top_parent: &'a mut Vec<usize>,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_row_offsets: &'a mut Vec<usize>,
    pub top_prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub top_curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub top_active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub bottom_runs: &'a mut Vec<ComponentRunRecord>,
    pub bottom_parent: &'a mut Vec<usize>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_row_offsets: &'a mut Vec<usize>,
    pub bottom_prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub bottom_curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub bottom_active_cells: &'a mut Vec<ThresholdActiveCell>,
}

pub type TraceLabeledRowrunTwoRangePublishCleanArgs<'a> = TraceLabeledRowrunTwoRangePublishArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TraceLabeledRowrunTwoRangePublishReport {
    pub top_mask_pixels: usize,
    pub bottom_mask_pixels: usize,
    pub top_pre_filter_run_count: usize,
    pub bottom_pre_filter_run_count: usize,
    pub top_post_filter_run_count: usize,
    pub bottom_post_filter_run_count: usize,
    pub active_cell_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
    pub support_filter_dropped_runs: usize,
    pub support_filter_dropped_pixels: usize,
    pub same_candidate_rows: usize,
    pub same_hit_rows: usize,
    pub same_hit_runs: usize,
    pub label_new_count: usize,
    pub label_union_count: usize,
    pub label_find_count: usize,
    pub label_previous_scan_count: usize,
    pub label_overlap_count: usize,
    pub label_bound_update_count: usize,
    pub empty_active_band_skip_count: usize,
    pub empty_active_row_skip_count: usize,
    pub select_us: f64,
    pub row_emit_us: f64,
    pub row_label_us: f64,
    pub top_publish_us: f64,
    pub bottom_publish_us: f64,
    pub top_select_us: f64,
    pub bottom_select_us: f64,
    pub top_row_emit_us: f64,
    pub bottom_row_emit_us: f64,
    pub top_row_label_us: f64,
    pub bottom_row_label_us: f64,
    pub slab_clear_us: f64,
    pub slab_cell_fill_us: f64,
    pub slab_bit_read_us: f64,
    pub slab_run_push_us: f64,
    pub slab_profile_us: f64,
    pub slab_cell_fill_unaccounted_us: f64,
    pub slab_scan_us: f64,
    pub top_slab_clear_us: f64,
    pub bottom_slab_clear_us: f64,
    pub top_slab_cell_fill_us: f64,
    pub bottom_slab_cell_fill_us: f64,
    pub top_slab_bit_read_us: f64,
    pub bottom_slab_bit_read_us: f64,
    pub top_slab_run_push_us: f64,
    pub bottom_slab_run_push_us: f64,
    pub top_slab_profile_us: f64,
    pub bottom_slab_profile_us: f64,
    pub top_slab_cell_fill_unaccounted_us: f64,
    pub bottom_slab_cell_fill_unaccounted_us: f64,
    pub top_slab_scan_us: f64,
    pub bottom_slab_scan_us: f64,
    pub emit_profile: ThresholdActiveCellBandRunEmitProfile,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangePublishScratch {
    top: TraceLabeledRowrunRangeScratch,
    bottom: TraceLabeledRowrunRangeScratch,
}

pub type TraceLabeledRowrunTwoRangePublishCleanReport = TraceLabeledRowrunTwoRangePublishReport;
pub type TraceLabeledRowrunTwoRangePublishCleanScratch = TraceLabeledRowrunTwoRangePublishScratch;

#[derive(Default)]
pub struct TraceLabeledRowrunTwoRangePublisher;

#[derive(Default)]
pub struct TraceLabeledRowrunTwoRangePublishCleaner {
    publisher: TraceLabeledRowrunTwoRangePublisher,
}

pub struct TraceLabeledRowrunTwoRangeJoinArgs<'a> {
    pub split_y: usize,
    pub height: usize,
    pub defer_bottom_label_offset: bool,
    pub build_bounds: bool,
    pub compress_labels: bool,
    pub top_runs: &'a mut Vec<ComponentRunRecord>,
    pub top_parent: &'a mut Vec<usize>,
    pub top_row_offsets: &'a mut Vec<usize>,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub bottom_runs: &'a mut Vec<ComponentRunRecord>,
    pub bottom_parent: &'a mut Vec<usize>,
    pub bottom_row_offsets: &'a [usize],
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
}

pub type TraceLabeledRowrunTwoRangeJoinCleanArgs<'a> = TraceLabeledRowrunTwoRangeJoinArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangeJoinConfig;

pub type TraceLabeledRowrunTwoRangeJoinCleanConfig = TraceLabeledRowrunTwoRangeJoinConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangeJoinReport {
    pub top_run_len_before_join: usize,
    pub top_label_len_before_join: usize,
    pub run_count: usize,
    pub label_count: usize,
    pub bottom_run_count: usize,
    pub bottom_label_count: usize,
    pub boundary_union_count: usize,
    pub compressed_label_count: usize,
}

pub type TraceLabeledRowrunTwoRangeJoinCleanReport = TraceLabeledRowrunTwoRangeJoinReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunTwoRangeJoinScratch {
    boundary_merge: TraceComponentRunSplitBoundaryMergeScratch,
    label_resolve: TraceComponentLabelResolveScratch,
}

pub type TraceLabeledRowrunTwoRangeJoinCleanScratch = TraceLabeledRowrunTwoRangeJoinScratch;

pub struct TraceLabeledRowrunTwoRangeJoiner {
    config: TraceLabeledRowrunTwoRangeJoinConfig,
}

pub struct TraceLabeledRowrunTwoRangeJoinCleaner {
    joiner: TraceLabeledRowrunTwoRangeJoiner,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceLabeledRowrunFourBandPublishScratch {
    bands: [TraceLabeledRowrunBand; 4],
    band_scratch: [TraceLabeledRowrunBandScratch; 4],
    band_merge: TraceComponentRunBandMergeScratch,
}

pub type TraceLabeledRowrunFourBandPublishCleanReport = TraceLabeledRowrunFourBandPublishReport;
pub type TraceLabeledRowrunFourBandPublishCleanScratch = TraceLabeledRowrunFourBandPublishScratch;

impl Default for TraceLabeledRowrunFourBandPublishScratch {
    fn default() -> Self {
        Self {
            bands: std::array::from_fn(|_| TraceLabeledRowrunBand::default()),
            band_scratch: std::array::from_fn(|_| TraceLabeledRowrunBandScratch::default()),
            band_merge: TraceComponentRunBandMergeScratch::default(),
        }
    }
}

#[derive(Default)]
pub struct TraceLabeledRowrunFourBandPublisher;

#[derive(Default)]
pub struct TraceLabeledRowrunFourBandPublishCleaner {
    publisher: TraceLabeledRowrunFourBandPublisher,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceLabeledRowrunEightBandPublishReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub label_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceLabeledRowrunEightBandPublishScratch {
    bands: [TraceLabeledRowrunBand; 8],
    band_scratch: [TraceLabeledRowrunBandScratch; 8],
    band_merge: TraceComponentRunBandMergeScratch,
}

pub type TraceLabeledRowrunEightBandPublishCleanReport = TraceLabeledRowrunEightBandPublishReport;
pub type TraceLabeledRowrunEightBandPublishCleanScratch = TraceLabeledRowrunEightBandPublishScratch;

impl Default for TraceLabeledRowrunEightBandPublishScratch {
    fn default() -> Self {
        Self {
            bands: std::array::from_fn(|_| TraceLabeledRowrunBand::default()),
            band_scratch: std::array::from_fn(|_| TraceLabeledRowrunBandScratch::default()),
            band_merge: TraceComponentRunBandMergeScratch::default(),
        }
    }
}

#[derive(Default)]
pub struct TraceLabeledRowrunEightBandPublisher;

#[derive(Default)]
pub struct TraceLabeledRowrunEightBandPublishCleaner {
    publisher: TraceLabeledRowrunEightBandPublisher,
}

#[allow(clippy::too_many_arguments)]
pub struct LabeledRowrunRangeArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub cell_keep: Option<&'a [u8]>,
    pub runs: &'a mut Vec<ComponentRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub row_offsets: &'a mut Vec<usize>,
    pub prev_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub curr_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
}

impl LabeledRowrunRangeEmitter {
    pub fn emit(
        &self,
        args: LabeledRowrunRangeArgs<'_>,
        config: LabeledRowrunRangeConfig,
        scratch: &mut LabeledRowrunRangeScratch,
    ) -> EidosResult<LabeledRowrunRangeReport> {
        let width = args.width;
        let height = args.height;
        if config.specialize_defaults
            && (args.cell_keep.is_none() || config.lean_cell_keep)
            && config.threshold == 6
            && config.min_range == 11
            && !config.build_bounds
            && config.lean_default
            && (config.run_merge_gap == 1 || (!config.build_bounds && config.lean_default))
            && (config.min_dark_pixels == 0 || (!config.build_bounds && config.lean_default))
            && (config.min_mixed_cell_range == 10 || (!config.build_bounds && config.lean_default))
            && !config.count_pixels
            && config.reuse_prev_labels
            && config.reuse_raw_prev_labels
        {
            args.prev_runs.clear();
            args.curr_runs.clear();
            return self.emit_lean_default(args, config, scratch);
        }

        args.runs.clear();
        args.parent.clear();
        if config.build_bounds {
            args.x0.clear();
            args.y0.clear();
            args.x1.clear();
            args.y1.clear();
            args.pixels.clear();
        }
        args.prev_runs.clear();
        args.curr_runs.clear();
        args.row_offsets
            .resize(args.y_end.saturating_sub(args.y_start) + 1, 0);

        if config.specialize_defaults
            && (args.cell_keep.is_none() || config.lean_cell_keep)
            && config.threshold == 6
            && config.min_range == 11
            && (config.run_merge_gap == 1
                || (!config.build_bounds && config.lean_default && !config.direct_profile))
            && (config.min_dark_pixels == 0
                || (!config.build_bounds && config.lean_default && !config.direct_profile))
            && (config.min_mixed_cell_range == 10
                || (!config.build_bounds && config.lean_default && !config.direct_profile))
            && !config.count_pixels
            && config.reuse_prev_labels
            && config.reuse_raw_prev_labels
        {
            if config.build_bounds {
                DualGridEntryThresholdWindowLabeler::new(
                    crate::DualGridEntryThresholdWindowLabelConfig {
                        run: DualGridThresholdRunBuildConfig {
                            tile_size: config.mask_tile,
                            threshold: 6,
                            min_range: 11,
                            merge_gap: 1,
                            min_dark_pixels: 0,
                            min_mixed_cell_range: 10,
                            count_pixels: false,
                        },
                        label: ComponentRunBufferedRowLabelConfig {
                            mode: ComponentRunBufferedRowLabelMode::ReuseBounds,
                            ..ComponentRunBufferedRowLabelConfig::default()
                        },
                    },
                )
                .apply(
                    DualGridEntryThresholdWindowLabelArgs {
                        gray: args.gray,
                        width,
                        height,
                        y_start: args.y_start,
                        y_end: args.y_end,
                        active_cells: None,
                        tile_backgrounds: args.tile_backgrounds,
                        tile_ranges: args.tile_ranges,
                        tile_mins: args.tile_mins,
                        shifted_backgrounds: args.shifted_backgrounds,
                        shifted_ranges: args.shifted_ranges,
                        shifted_mins: args.shifted_mins,
                        cell_mins: args.cell_mins,
                        cell_maxs: args.cell_maxs,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: Some(args.x0),
                        y0: Some(args.y0),
                        x1: Some(args.x1),
                        y1: Some(args.y1),
                        pixels: Some(args.pixels),
                    },
                    &mut scratch.window_label,
                )?;
                args.prev_runs.clear();
                args.curr_runs.clear();
                return Ok(LabeledRowrunRangeReport {
                    pre_filter_run_count: args.runs.len(),
                    post_filter_run_count: args.runs.len(),
                    ..LabeledRowrunRangeReport::default()
                });
            }
            DualGridEntryThresholdWindowLabeler::new(
                crate::DualGridEntryThresholdWindowLabelConfig {
                    run: DualGridThresholdRunBuildConfig {
                        tile_size: config.mask_tile,
                        threshold: 6,
                        min_range: 11,
                        merge_gap: 1,
                        min_dark_pixels: 0,
                        min_mixed_cell_range: 10,
                        count_pixels: false,
                    },
                    label: ComponentRunBufferedRowLabelConfig::default(),
                },
            )
            .apply(
                DualGridEntryThresholdWindowLabelArgs {
                    gray: args.gray,
                    width,
                    height,
                    y_start: args.y_start,
                    y_end: args.y_end,
                    active_cells: None,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    runs: args.runs,
                    row_offsets: args.row_offsets,
                    parent: args.parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch.window_label,
            )?;
            args.prev_runs.clear();
            args.curr_runs.clear();
            return Ok(LabeledRowrunRangeReport {
                pre_filter_run_count: args.runs.len(),
                post_filter_run_count: args.runs.len(),
                ..LabeledRowrunRangeReport::default()
            });
        }

        let label_mode = if config.reuse_prev_labels {
            ComponentRunBufferedRowLabelMode::Reuse
        } else if config.build_bounds {
            ComponentRunBufferedRowLabelMode::FreshBounds
        } else {
            ComponentRunBufferedRowLabelMode::Fresh
        };
        let report = DualGridEntryThresholdWindowLabeler::new(
            crate::DualGridEntryThresholdWindowLabelConfig {
                run: DualGridThresholdRunBuildConfig {
                    tile_size: config.mask_tile,
                    threshold: config.threshold,
                    min_range: config.min_range,
                    merge_gap: config.run_merge_gap,
                    min_dark_pixels: config.min_dark_pixels,
                    min_mixed_cell_range: config.min_mixed_cell_range,
                    count_pixels: config.count_pixels,
                },
                label: ComponentRunBufferedRowLabelConfig {
                    mode: label_mode,
                    online: ComponentRunOnlineLabelConfig {
                        resolve_first_previous_label: !config.reuse_raw_prev_labels,
                        ..ComponentRunOnlineLabelConfig::default()
                    },
                },
            },
        )
        .apply(
            DualGridEntryThresholdWindowLabelArgs {
                gray: args.gray,
                width,
                height,
                y_start: args.y_start,
                y_end: args.y_end,
                active_cells: args.cell_keep,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                runs: args.runs,
                row_offsets: args.row_offsets,
                parent: args.parent,
                x0: config.build_bounds.then_some(args.x0),
                y0: config.build_bounds.then_some(args.y0),
                x1: config.build_bounds.then_some(args.x1),
                y1: config.build_bounds.then_some(args.y1),
                pixels: config.build_bounds.then_some(args.pixels),
            },
            &mut scratch.window_label,
        )?;
        args.prev_runs.clear();
        args.curr_runs.clear();
        Ok(LabeledRowrunRangeReport {
            mask_pixels: report.mask_pixels,
            pre_filter_run_count: args.runs.len(),
            post_filter_run_count: args.runs.len(),
            ..LabeledRowrunRangeReport::default()
        })
    }

    pub fn emit_with_events<S>(
        &self,
        args: LabeledRowrunRangeArgs<'_>,
        config: LabeledRowrunRangeConfig,
        scratch: &mut LabeledRowrunRangeScratch,
        sink: &mut S,
    ) -> EidosResult<LabeledRowrunRangeReport>
    where
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.emit(args, config, scratch);
        }

        self.emit_with_events_enabled(args, config, scratch, sink)
    }

    fn emit_with_events_enabled<S>(
        &self,
        args: LabeledRowrunRangeArgs<'_>,
        config: LabeledRowrunRangeConfig,
        scratch: &mut LabeledRowrunRangeScratch,
        sink: &mut S,
    ) -> EidosResult<LabeledRowrunRangeReport>
    where
        S: ComponentRunLabelEventSink,
    {
        let hot_lean_path = config.specialize_defaults
            && (args.cell_keep.is_none() || config.lean_cell_keep)
            && config.threshold == 6
            && config.min_range == 11
            && !config.build_bounds
            && config.lean_default
            && (config.run_merge_gap == 1 || (!config.build_bounds && config.lean_default))
            && (config.min_dark_pixels == 0 || (!config.build_bounds && config.lean_default))
            && (config.min_mixed_cell_range == 10 || (!config.build_bounds && config.lean_default))
            && !config.count_pixels
            && config.reuse_prev_labels
            && config.reuse_raw_prev_labels;
        if !hot_lean_path {
            return self.emit(args, config, scratch);
        }

        args.runs.clear();
        args.parent.clear();
        args.prev_runs.clear();
        args.curr_runs.clear();
        args.row_offsets
            .resize(args.y_end.saturating_sub(args.y_start) + 1, 0);
        self.emit_lean_default_with_events(args, config, scratch, sink)
    }

    fn emit_lean_default(
        &self,
        args: LabeledRowrunRangeArgs<'_>,
        config: LabeledRowrunRangeConfig,
        scratch: &mut LabeledRowrunRangeScratch,
    ) -> EidosResult<LabeledRowrunRangeReport> {
        let mut sink = ();
        self.emit_lean_default_with_events(args, config, scratch, &mut sink)
    }

    fn emit_lean_default_with_events<S>(
        &self,
        args: LabeledRowrunRangeArgs<'_>,
        config: LabeledRowrunRangeConfig,
        scratch: &mut LabeledRowrunRangeScratch,
        sink: &mut S,
    ) -> EidosResult<LabeledRowrunRangeReport>
    where
        S: ComponentRunLabelEventSink,
    {
        let shift = config.mask_tile / 2;
        let cells_x = args.width.div_ceil(shift);
        let width_aligned = args.width.is_multiple_of(shift);
        let lean = config.lean;
        let pair_partial_cells = width_aligned && lean.pair_pending;
        let pair_any_partial_cells = pair_partial_cells && lean.pair_any_pending;
        let quad_partial_cells = pair_partial_cells && lean.quad_pending;
        let quad_partial_max = if lean.oct_pending { lean.group_max } else { 4 };
        let gap2_partial_cells = width_aligned && lean.gap2;
        let gap2_inner_cells = width_aligned && !gap2_partial_cells && lean.gap2_inner;
        let pregroup_active_cells = width_aligned && lean.pregroup;
        let pack_full_spans = lean.full_spans && cells_x <= u8::MAX as usize;
        let (strategy, label) = if lean.lean_bounds {
            (
                ThresholdActiveCellBandEntryRunLabelStrategy::InPlace,
                ComponentRunBufferedRowLabelConfig {
                    mode: ComponentRunBufferedRowLabelMode::ReuseBounds,
                    online: fastedge_direct_online_label_config(),
                },
            )
        } else if lean.label_from_runs {
            (
                ThresholdActiveCellBandEntryRunLabelStrategy::InPlace,
                ComponentRunBufferedRowLabelConfig {
                    online: fastedge_direct_online_label_config(),
                    ..ComponentRunBufferedRowLabelConfig::default()
                },
            )
        } else {
            (
                ThresholdActiveCellBandEntryRunLabelStrategy::Window,
                ComponentRunBufferedRowLabelConfig {
                    online: fastedge_direct_online_label_config(),
                    ..ComponentRunBufferedRowLabelConfig::default()
                },
            )
        };

        let store_active_cells = direct_store_active_cells_enabled();
        let report = ThresholdActiveCellBandEntryRunLabeler::new(
            crate::ThresholdActiveCellBandEntryRunLabelConfig {
                run: ThresholdActiveCellBandEntryRunBuildConfig {
                    tile_size: config.mask_tile,
                    threshold: 6,
                    min_range: 11,
                    min_mixed_cell_range: config.min_mixed_cell_range,
                    min_dark_pixels: config.min_dark_pixels,
                    pack_full_spans,
                    merge_gap: if width_aligned && (gap2_partial_cells || gap2_inner_cells) {
                        2
                    } else {
                        config.run_merge_gap
                    },
                    group: ThresholdActiveCellGroupConfig {
                        quad_partial_cells: pregroup_active_cells && quad_partial_cells,
                        quad_partial_max,
                        quad_partial_min: lean.quad_min,
                        pair_partial_cells: pregroup_active_cells && pair_partial_cells,
                        pair_any_partial_cells,
                    },
                },
                label,
                strategy,
            },
        )
        .build_label_with_events(
            ThresholdActiveCellBandEntryRunLabelArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: args.y_start,
                y_end: args.y_end,
                active_cells: if config.lean_cell_keep {
                    args.cell_keep
                } else {
                    None
                },
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                runs: args.runs,
                row_offsets: args.row_offsets,
                active_cells_out: if store_active_cells {
                    Some(args.active_cells)
                } else {
                    None
                },
                parent: args.parent,
                x0: lean.lean_bounds.then_some(args.x0),
                y0: lean.lean_bounds.then_some(args.y0),
                x1: lean.lean_bounds.then_some(args.x1),
                y1: lean.lean_bounds.then_some(args.y1),
                pixels: lean.lean_bounds.then_some(args.pixels),
            },
            &mut scratch.active_cell_label,
            sink,
        )?;
        Ok(LabeledRowrunRangeReport {
            mask_pixels: report.mask_pixels,
            pre_filter_run_count: report.pre_filter_run_count,
            post_filter_run_count: report.run_count,
            active_cell_count: report.active_cell_count,
            full_cell_count: report.full_cell_count,
            partial_cell_count: report.partial_cell_count,
            support_filter_dropped_runs: report.support_filter_dropped_runs,
            support_filter_dropped_pixels: report.support_filter_dropped_pixels,
            same_candidate_rows: report.same_candidate_rows,
            same_hit_rows: report.same_hit_rows,
            same_hit_runs: report.same_hit_runs,
            label_new_count: report.label_new_count,
            label_union_count: report.label_union_count,
            label_find_count: report.label_find_count,
            label_previous_scan_count: report.label_previous_scan_count,
            label_overlap_count: report.label_overlap_count,
            label_bound_update_count: report.label_bound_update_count,
            empty_active_band_skip_count: report.empty_active_band_skip_count,
            empty_active_row_skip_count: report.empty_active_row_skip_count,
            select_us: report.select_us,
            row_emit_us: report.row_emit_us,
            row_label_us: report.row_label_us,
            slab_clear_us: report.slab_clear_us,
            slab_cell_fill_us: report.slab_cell_fill_us,
            slab_bit_read_us: report.slab_bit_read_us,
            slab_run_push_us: report.slab_run_push_us,
            slab_profile_us: report.slab_profile_us,
            slab_cell_fill_unaccounted_us: report.slab_cell_fill_unaccounted_us,
            slab_scan_us: report.slab_scan_us,
            emit_profile: report.emit_profile,
        })
    }
}

impl TraceLabeledRowrunRangeEmitter {
    pub fn emit(
        &self,
        args: TraceLabeledRowrunRangeArgs<'_>,
        config: TraceLabeledRowrunRangeConfig,
        scratch: &mut TraceLabeledRowrunRangeScratch,
    ) -> EidosResult<TraceLabeledRowrunRangeReport> {
        LabeledRowrunRangeEmitter.emit(args, config, &mut scratch.range)
    }

    pub fn emit_with_events<S>(
        &self,
        args: TraceLabeledRowrunRangeArgs<'_>,
        config: TraceLabeledRowrunRangeConfig,
        scratch: &mut TraceLabeledRowrunRangeScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunRangeReport>
    where
        S: ComponentRunLabelEventSink,
    {
        LabeledRowrunRangeEmitter.emit_with_events(args, config, &mut scratch.range, sink)
    }
}

fn fastedge_direct_online_label_config() -> ComponentRunOnlineLabelConfig {
    ComponentRunOnlineLabelConfig {
        merge_gap: env_usize_local("FASTEDGE_DIRECT_LABEL_MERGE_GAP", 0).min(u32::MAX as usize)
            as u32,
        reuse_identical_previous_row: env_bool_local("FASTEDGE_DIRECT_REUSE_IDENTICAL_ROWS"),
        ..ComponentRunOnlineLabelConfig::default()
    }
}

fn env_usize_local(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default)
}

fn env_bool_local(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn two_range_publish_profile_enabled() -> bool {
    env_bool_local("FASTEDGE_DIRECT_PROFILE") || env_bool_local("FASTEDGE_DIRECT_ROW_STAGE_PROFILE")
}

#[cfg(feature = "threshold-substage-timing")]
fn two_range_publish_probe_iters() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_PUBLISH_PROBE_ITERS", 0).min(10_000))
}

#[cfg(feature = "threshold-substage-timing")]
fn two_range_row_label_probe_iters() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_ROW_LABEL_PROBE_ITERS", 0).min(10_000))
}

#[cfg(feature = "threshold-substage-timing")]
#[inline(never)]
fn replay_raw_gap0_row_labels(
    runs: &mut [ComponentRunRecord],
    row_offsets: &[usize],
    parent: &mut Vec<usize>,
    iterations: usize,
) -> EidosResult<usize> {
    let labeler =
        crate::ComponentRunEntryInPlaceRowLabeler::new(ComponentRunBufferedRowLabelConfig {
            mode: ComponentRunBufferedRowLabelMode::Reuse,
            online: fastedge_direct_online_label_config(),
        });
    let mut checksum = 0usize;
    for _ in 0..iterations {
        parent.clear();
        for row_index in 0..row_offsets.len().saturating_sub(1) {
            let row_start = row_offsets[row_index].min(runs.len());
            let row_end = row_offsets[row_index + 1].min(runs.len());
            if row_start == row_end {
                continue;
            }
            let prev_row_start = if row_index == 0 {
                row_start
            } else {
                row_offsets[row_index - 1].min(row_start)
            };
            labeler.apply_ranges_reuse_raw_gap0(ComponentRunEntryInPlaceRowLabelRangeArgs {
                runs,
                row_start,
                row_end,
                prev_row_start,
                prev_row_end: row_start,
                parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
            })?;
        }
        checksum = checksum
            .wrapping_add(parent.len())
            .wrapping_add(runs.last().map_or(0, |run| run.label as usize));
        std::hint::black_box(checksum);
    }
    Ok(checksum)
}

fn direct_store_active_cells_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        std::env::var_os("FASTEDGE_DIRECT_STORE_ACTIVE_CELLS").map_or(true, |value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    })
}

impl TraceLabeledRowrunBandEmitter {
    pub fn emit(
        &self,
        args: TraceLabeledRowrunBandArgs<'_>,
        config: TraceLabeledRowrunBandConfig,
        scratch: &mut TraceLabeledRowrunBandScratch,
        band: &mut TraceLabeledRowrunBand,
    ) -> EidosResult<TraceLabeledRowrunBandReport> {
        band.y_start = args.y_start;
        band.mask_pixels = TraceLabeledRowrunRangeEmitter
            .emit(
                TraceLabeledRowrunRangeArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: args.y_start,
                    y_end: args.y_end,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    cell_keep: None,
                    runs: &mut band.runs,
                    parent: &mut band.parent,
                    x0: &mut scratch.x0,
                    y0: &mut scratch.y0,
                    x1: &mut scratch.x1,
                    y1: &mut scratch.y1,
                    pixels: &mut scratch.pixels,
                    row_offsets: &mut band.offsets,
                    prev_runs: &mut band.prev,
                    curr_runs: &mut band.curr,
                    active_cells: &mut band.active,
                },
                config,
                &mut scratch.range,
            )?
            .mask_pixels;

        Ok(TraceLabeledRowrunBandReport {
            mask_pixels: band.mask_pixels,
        })
    }
}

impl TraceLabeledRowrunTwoRangePublisher {
    pub fn publish(
        &self,
        args: TraceLabeledRowrunTwoRangePublishArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangePublishScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangePublishReport> {
        let profile_ranges = two_range_publish_profile_enabled();
        let mut emit_top = |scratch: &mut TraceLabeledRowrunRangeScratch| {
            let start = if profile_ranges {
                Some(std::time::Instant::now())
            } else {
                None
            };
            let result = TraceLabeledRowrunRangeEmitter.emit(
                TraceLabeledRowrunRangeArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: 0,
                    y_end: args.split_y,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    cell_keep: args.cell_keep,
                    runs: args.top_runs,
                    parent: args.top_parent,
                    x0: args.top_x0,
                    y0: args.top_y0,
                    x1: args.top_x1,
                    y1: args.top_y1,
                    pixels: args.top_pixels,
                    row_offsets: args.top_row_offsets,
                    prev_runs: args.top_prev_runs,
                    curr_runs: args.top_curr_runs,
                    active_cells: args.top_active_cells,
                },
                args.config,
                scratch,
            );
            result.map(|report| {
                (
                    report,
                    start
                        .map(|start| start.elapsed().as_secs_f64() * 1_000_000.0)
                        .unwrap_or(0.0),
                )
            })
        };
        let mut emit_bottom = |scratch: &mut TraceLabeledRowrunRangeScratch| {
            let start = if profile_ranges {
                Some(std::time::Instant::now())
            } else {
                None
            };
            let result = TraceLabeledRowrunRangeEmitter.emit(
                TraceLabeledRowrunRangeArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: args.split_y,
                    y_end: args.height,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    cell_keep: args.cell_keep,
                    runs: args.bottom_runs,
                    parent: args.bottom_parent,
                    x0: args.bottom_x0,
                    y0: args.bottom_y0,
                    x1: args.bottom_x1,
                    y1: args.bottom_y1,
                    pixels: args.bottom_pixels,
                    row_offsets: args.bottom_row_offsets,
                    prev_runs: args.bottom_prev_runs,
                    curr_runs: args.bottom_curr_runs,
                    active_cells: args.bottom_active_cells,
                },
                args.config,
                scratch,
            );
            result.map(|report| {
                (
                    report,
                    start
                        .map(|start| start.elapsed().as_secs_f64() * 1_000_000.0)
                        .unwrap_or(0.0),
                )
            })
        };

        #[cfg(feature = "threshold-substage-timing")]
        for _ in 0..two_range_publish_probe_iters() {
            #[cfg(feature = "rayon")]
            let (probe_top, probe_bottom) = rayon::join(
                || emit_top(&mut scratch.top),
                || emit_bottom(&mut scratch.bottom),
            );

            #[cfg(not(feature = "rayon"))]
            let (probe_top, probe_bottom) =
                (emit_top(&mut scratch.top), emit_bottom(&mut scratch.bottom));

            let (probe_top, _) = probe_top?;
            let (probe_bottom, _) = probe_bottom?;
            std::hint::black_box(
                probe_top
                    .mask_pixels
                    .wrapping_add(probe_bottom.mask_pixels)
                    .wrapping_add(probe_top.post_filter_run_count)
                    .wrapping_add(probe_bottom.post_filter_run_count),
            );
        }

        #[cfg(feature = "rayon")]
        let (top_report, bottom_report) = rayon::join(
            || emit_top(&mut scratch.top),
            || emit_bottom(&mut scratch.bottom),
        );

        #[cfg(not(feature = "rayon"))]
        let (top_report, bottom_report) =
            (emit_top(&mut scratch.top), emit_bottom(&mut scratch.bottom));

        #[cfg(feature = "threshold-substage-timing")]
        drop(emit_top);
        #[cfg(feature = "threshold-substage-timing")]
        drop(emit_bottom);

        let (top_report, top_publish_us) = top_report?;
        let (bottom_report, bottom_publish_us) = bottom_report?;

        #[cfg(feature = "threshold-substage-timing")]
        {
            let iterations = two_range_row_label_probe_iters();
            if iterations != 0 {
                #[cfg(feature = "rayon")]
                let (top_checksum, bottom_checksum) = rayon::join(
                    || {
                        replay_raw_gap0_row_labels(
                            args.top_runs.as_mut_slice(),
                            args.top_row_offsets.as_slice(),
                            args.top_parent,
                            iterations,
                        )
                    },
                    || {
                        replay_raw_gap0_row_labels(
                            args.bottom_runs.as_mut_slice(),
                            args.bottom_row_offsets.as_slice(),
                            args.bottom_parent,
                            iterations,
                        )
                    },
                );

                #[cfg(not(feature = "rayon"))]
                let (top_checksum, bottom_checksum) = (
                    replay_raw_gap0_row_labels(
                        args.top_runs.as_mut_slice(),
                        args.top_row_offsets.as_slice(),
                        args.top_parent,
                        iterations,
                    ),
                    replay_raw_gap0_row_labels(
                        args.bottom_runs.as_mut_slice(),
                        args.bottom_row_offsets.as_slice(),
                        args.bottom_parent,
                        iterations,
                    ),
                );

                std::hint::black_box(top_checksum?.wrapping_add(bottom_checksum?));
            }
        }
        let mut emit_profile = top_report.emit_profile;
        emit_profile.add_assign(bottom_report.emit_profile);
        Ok(TraceLabeledRowrunTwoRangePublishReport {
            top_mask_pixels: top_report.mask_pixels,
            bottom_mask_pixels: bottom_report.mask_pixels,
            top_pre_filter_run_count: top_report.pre_filter_run_count,
            bottom_pre_filter_run_count: bottom_report.pre_filter_run_count,
            top_post_filter_run_count: top_report.post_filter_run_count,
            bottom_post_filter_run_count: bottom_report.post_filter_run_count,
            active_cell_count: top_report
                .active_cell_count
                .saturating_add(bottom_report.active_cell_count),
            full_cell_count: top_report
                .full_cell_count
                .saturating_add(bottom_report.full_cell_count),
            partial_cell_count: top_report
                .partial_cell_count
                .saturating_add(bottom_report.partial_cell_count),
            support_filter_dropped_runs: top_report
                .support_filter_dropped_runs
                .saturating_add(bottom_report.support_filter_dropped_runs),
            support_filter_dropped_pixels: top_report
                .support_filter_dropped_pixels
                .saturating_add(bottom_report.support_filter_dropped_pixels),
            same_candidate_rows: top_report
                .same_candidate_rows
                .saturating_add(bottom_report.same_candidate_rows),
            same_hit_rows: top_report
                .same_hit_rows
                .saturating_add(bottom_report.same_hit_rows),
            same_hit_runs: top_report
                .same_hit_runs
                .saturating_add(bottom_report.same_hit_runs),
            label_new_count: top_report
                .label_new_count
                .saturating_add(bottom_report.label_new_count),
            label_union_count: top_report
                .label_union_count
                .saturating_add(bottom_report.label_union_count),
            label_find_count: top_report
                .label_find_count
                .saturating_add(bottom_report.label_find_count),
            label_previous_scan_count: top_report
                .label_previous_scan_count
                .saturating_add(bottom_report.label_previous_scan_count),
            label_overlap_count: top_report
                .label_overlap_count
                .saturating_add(bottom_report.label_overlap_count),
            label_bound_update_count: top_report
                .label_bound_update_count
                .saturating_add(bottom_report.label_bound_update_count),
            empty_active_band_skip_count: top_report
                .empty_active_band_skip_count
                .saturating_add(bottom_report.empty_active_band_skip_count),
            empty_active_row_skip_count: top_report
                .empty_active_row_skip_count
                .saturating_add(bottom_report.empty_active_row_skip_count),
            select_us: two_range_stage_wall_us(top_report.select_us, bottom_report.select_us),
            row_emit_us: two_range_stage_wall_us(top_report.row_emit_us, bottom_report.row_emit_us),
            row_label_us: two_range_stage_wall_us(
                top_report.row_label_us,
                bottom_report.row_label_us,
            ),
            slab_clear_us: two_range_stage_wall_us(
                top_report.slab_clear_us,
                bottom_report.slab_clear_us,
            ),
            slab_cell_fill_us: two_range_stage_wall_us(
                top_report.slab_cell_fill_us,
                bottom_report.slab_cell_fill_us,
            ),
            slab_bit_read_us: two_range_stage_wall_us(
                top_report.slab_bit_read_us,
                bottom_report.slab_bit_read_us,
            ),
            slab_run_push_us: two_range_stage_wall_us(
                top_report.slab_run_push_us,
                bottom_report.slab_run_push_us,
            ),
            slab_profile_us: two_range_stage_wall_us(
                top_report.slab_profile_us,
                bottom_report.slab_profile_us,
            ),
            slab_cell_fill_unaccounted_us: two_range_stage_wall_us(
                top_report.slab_cell_fill_unaccounted_us,
                bottom_report.slab_cell_fill_unaccounted_us,
            ),
            slab_scan_us: two_range_stage_wall_us(
                top_report.slab_scan_us,
                bottom_report.slab_scan_us,
            ),
            top_publish_us,
            bottom_publish_us,
            top_select_us: top_report.select_us,
            bottom_select_us: bottom_report.select_us,
            top_row_emit_us: top_report.row_emit_us,
            bottom_row_emit_us: bottom_report.row_emit_us,
            top_row_label_us: top_report.row_label_us,
            bottom_row_label_us: bottom_report.row_label_us,
            top_slab_clear_us: top_report.slab_clear_us,
            bottom_slab_clear_us: bottom_report.slab_clear_us,
            top_slab_cell_fill_us: top_report.slab_cell_fill_us,
            bottom_slab_cell_fill_us: bottom_report.slab_cell_fill_us,
            top_slab_bit_read_us: top_report.slab_bit_read_us,
            bottom_slab_bit_read_us: bottom_report.slab_bit_read_us,
            top_slab_run_push_us: top_report.slab_run_push_us,
            bottom_slab_run_push_us: bottom_report.slab_run_push_us,
            top_slab_profile_us: top_report.slab_profile_us,
            bottom_slab_profile_us: bottom_report.slab_profile_us,
            top_slab_cell_fill_unaccounted_us: top_report.slab_cell_fill_unaccounted_us,
            bottom_slab_cell_fill_unaccounted_us: bottom_report.slab_cell_fill_unaccounted_us,
            top_slab_scan_us: top_report.slab_scan_us,
            bottom_slab_scan_us: bottom_report.slab_scan_us,
            emit_profile,
        })
    }

    pub fn publish_with_events<S>(
        &self,
        args: TraceLabeledRowrunTwoRangePublishArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangePublishScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunTwoRangePublishReport>
    where
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.publish(args, scratch);
        }

        let top_start = std::time::Instant::now();
        let top_report = LabeledRowrunRangeEmitter.emit_with_events_enabled(
            TraceLabeledRowrunRangeArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: 0,
                y_end: args.split_y,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                cell_keep: args.cell_keep,
                runs: args.top_runs,
                parent: args.top_parent,
                x0: args.top_x0,
                y0: args.top_y0,
                x1: args.top_x1,
                y1: args.top_y1,
                pixels: args.top_pixels,
                row_offsets: args.top_row_offsets,
                prev_runs: args.top_prev_runs,
                curr_runs: args.top_curr_runs,
                active_cells: args.top_active_cells,
            },
            args.config,
            &mut scratch.top.range,
            sink,
        )?;
        let top_publish_us = top_start.elapsed().as_secs_f64() * 1_000_000.0;
        let bottom_start = std::time::Instant::now();
        let bottom_report = LabeledRowrunRangeEmitter.emit_with_events_enabled(
            TraceLabeledRowrunRangeArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: args.split_y,
                y_end: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                cell_keep: args.cell_keep,
                runs: args.bottom_runs,
                parent: args.bottom_parent,
                x0: args.bottom_x0,
                y0: args.bottom_y0,
                x1: args.bottom_x1,
                y1: args.bottom_y1,
                pixels: args.bottom_pixels,
                row_offsets: args.bottom_row_offsets,
                prev_runs: args.bottom_prev_runs,
                curr_runs: args.bottom_curr_runs,
                active_cells: args.bottom_active_cells,
            },
            args.config,
            &mut scratch.bottom.range,
            sink,
        )?;
        let bottom_publish_us = bottom_start.elapsed().as_secs_f64() * 1_000_000.0;

        let mut emit_profile = top_report.emit_profile;
        emit_profile.add_assign(bottom_report.emit_profile);
        Ok(TraceLabeledRowrunTwoRangePublishReport {
            top_mask_pixels: top_report.mask_pixels,
            bottom_mask_pixels: bottom_report.mask_pixels,
            top_pre_filter_run_count: top_report.pre_filter_run_count,
            bottom_pre_filter_run_count: bottom_report.pre_filter_run_count,
            top_post_filter_run_count: top_report.post_filter_run_count,
            bottom_post_filter_run_count: bottom_report.post_filter_run_count,
            active_cell_count: top_report
                .active_cell_count
                .saturating_add(bottom_report.active_cell_count),
            full_cell_count: top_report
                .full_cell_count
                .saturating_add(bottom_report.full_cell_count),
            partial_cell_count: top_report
                .partial_cell_count
                .saturating_add(bottom_report.partial_cell_count),
            support_filter_dropped_runs: top_report
                .support_filter_dropped_runs
                .saturating_add(bottom_report.support_filter_dropped_runs),
            support_filter_dropped_pixels: top_report
                .support_filter_dropped_pixels
                .saturating_add(bottom_report.support_filter_dropped_pixels),
            same_candidate_rows: top_report
                .same_candidate_rows
                .saturating_add(bottom_report.same_candidate_rows),
            same_hit_rows: top_report
                .same_hit_rows
                .saturating_add(bottom_report.same_hit_rows),
            same_hit_runs: top_report
                .same_hit_runs
                .saturating_add(bottom_report.same_hit_runs),
            label_new_count: top_report
                .label_new_count
                .saturating_add(bottom_report.label_new_count),
            label_union_count: top_report
                .label_union_count
                .saturating_add(bottom_report.label_union_count),
            label_find_count: top_report
                .label_find_count
                .saturating_add(bottom_report.label_find_count),
            label_previous_scan_count: top_report
                .label_previous_scan_count
                .saturating_add(bottom_report.label_previous_scan_count),
            label_overlap_count: top_report
                .label_overlap_count
                .saturating_add(bottom_report.label_overlap_count),
            label_bound_update_count: top_report
                .label_bound_update_count
                .saturating_add(bottom_report.label_bound_update_count),
            empty_active_band_skip_count: top_report
                .empty_active_band_skip_count
                .saturating_add(bottom_report.empty_active_band_skip_count),
            empty_active_row_skip_count: top_report
                .empty_active_row_skip_count
                .saturating_add(bottom_report.empty_active_row_skip_count),
            select_us: two_range_stage_wall_us(top_report.select_us, bottom_report.select_us),
            row_emit_us: two_range_stage_wall_us(top_report.row_emit_us, bottom_report.row_emit_us),
            row_label_us: two_range_stage_wall_us(
                top_report.row_label_us,
                bottom_report.row_label_us,
            ),
            slab_clear_us: two_range_stage_wall_us(
                top_report.slab_clear_us,
                bottom_report.slab_clear_us,
            ),
            slab_cell_fill_us: two_range_stage_wall_us(
                top_report.slab_cell_fill_us,
                bottom_report.slab_cell_fill_us,
            ),
            slab_bit_read_us: two_range_stage_wall_us(
                top_report.slab_bit_read_us,
                bottom_report.slab_bit_read_us,
            ),
            slab_run_push_us: two_range_stage_wall_us(
                top_report.slab_run_push_us,
                bottom_report.slab_run_push_us,
            ),
            slab_profile_us: two_range_stage_wall_us(
                top_report.slab_profile_us,
                bottom_report.slab_profile_us,
            ),
            slab_cell_fill_unaccounted_us: two_range_stage_wall_us(
                top_report.slab_cell_fill_unaccounted_us,
                bottom_report.slab_cell_fill_unaccounted_us,
            ),
            slab_scan_us: two_range_stage_wall_us(
                top_report.slab_scan_us,
                bottom_report.slab_scan_us,
            ),
            top_publish_us,
            bottom_publish_us,
            top_select_us: top_report.select_us,
            bottom_select_us: bottom_report.select_us,
            top_row_emit_us: top_report.row_emit_us,
            bottom_row_emit_us: bottom_report.row_emit_us,
            top_row_label_us: top_report.row_label_us,
            bottom_row_label_us: bottom_report.row_label_us,
            top_slab_clear_us: top_report.slab_clear_us,
            bottom_slab_clear_us: bottom_report.slab_clear_us,
            top_slab_cell_fill_us: top_report.slab_cell_fill_us,
            bottom_slab_cell_fill_us: bottom_report.slab_cell_fill_us,
            top_slab_bit_read_us: top_report.slab_bit_read_us,
            bottom_slab_bit_read_us: bottom_report.slab_bit_read_us,
            top_slab_run_push_us: top_report.slab_run_push_us,
            bottom_slab_run_push_us: bottom_report.slab_run_push_us,
            top_slab_profile_us: top_report.slab_profile_us,
            bottom_slab_profile_us: bottom_report.slab_profile_us,
            top_slab_cell_fill_unaccounted_us: top_report.slab_cell_fill_unaccounted_us,
            bottom_slab_cell_fill_unaccounted_us: bottom_report.slab_cell_fill_unaccounted_us,
            top_slab_scan_us: top_report.slab_scan_us,
            bottom_slab_scan_us: bottom_report.slab_scan_us,
            emit_profile,
        })
    }
}

impl TraceLabeledRowrunTwoRangePublishCleaner {
    pub fn publish(
        &self,
        args: TraceLabeledRowrunTwoRangePublishCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangePublishCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangePublishCleanReport> {
        self.publisher.publish(args, scratch)
    }

    pub fn publish_with_events<S>(
        &self,
        args: TraceLabeledRowrunTwoRangePublishCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangePublishCleanScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunTwoRangePublishCleanReport>
    where
        S: ComponentRunLabelEventSink,
    {
        self.publisher.publish_with_events(args, scratch, sink)
    }
}

impl TraceLabeledRowrunTwoRangeJoiner {
    pub fn new(config: TraceLabeledRowrunTwoRangeJoinConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunTwoRangeJoinConfig {
        self.config
    }

    pub fn join(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinReport> {
        let _ = self.config;
        let top_run_len = args.top_runs.len();
        let top_label_len = args.top_parent.len();
        let bottom_run_count = args.bottom_runs.len();
        let bottom_label_count = args.bottom_parent.len();

        if !args.defer_bottom_label_offset {
            for run in args.bottom_runs.iter_mut() {
                run.label = (run.label as usize).saturating_add(top_label_len) as u16;
            }
        }

        args.top_runs.reserve(args.bottom_runs.len());
        args.top_runs.append(args.bottom_runs);
        append_joined_bottom_row_offsets(
            args.top_row_offsets,
            args.split_y,
            args.height,
            top_run_len,
            bottom_run_count,
            args.bottom_row_offsets,
        );

        args.top_parent.reserve(args.bottom_parent.len());
        for parent in args.bottom_parent.iter().copied() {
            args.top_parent.push(parent.saturating_add(top_label_len));
        }

        if args.build_bounds {
            args.top_x0.append(args.bottom_x0);
            args.top_y0.append(args.bottom_y0);
            args.top_x1.append(args.bottom_x1);
            args.top_y1.append(args.bottom_y1);
            args.top_pixels.append(args.bottom_pixels);
        }

        let boundary_report =
            TraceComponentRunSplitBoundaryMerger::new(TraceComponentRunSplitBoundaryMergeConfig {
                merge_bounds: args.build_bounds,
            })
            .merge(
                TraceComponentRunSplitBoundaryMergeArgs {
                    split_y: args.split_y,
                    current_label_offset: if args.defer_bottom_label_offset {
                        top_label_len
                    } else {
                        0
                    },
                    runs: args.top_runs.as_slice(),
                    row_offsets: args.top_row_offsets.as_slice(),
                    parent: args.top_parent,
                    x0: args.build_bounds.then_some(args.top_x0),
                    y0: args.build_bounds.then_some(args.top_y0),
                    x1: args.build_bounds.then_some(args.top_x1),
                    y1: args.build_bounds.then_some(args.top_y1),
                    pixels: args.build_bounds.then_some(args.top_pixels),
                },
                &mut scratch.boundary_merge,
            )?;

        let mut compressed_label_count = 0usize;
        if args.compress_labels {
            compressed_label_count = compress_flat_two_range_boundary_parents(
                args.top_runs.as_slice(),
                args.top_row_offsets.as_slice(),
                args.split_y,
                if args.defer_bottom_label_offset {
                    top_label_len
                } else {
                    0
                },
                args.top_parent,
            );
        }

        Ok(TraceLabeledRowrunTwoRangeJoinReport {
            top_run_len_before_join: top_run_len,
            top_label_len_before_join: top_label_len,
            run_count: args.top_runs.len(),
            label_count: args.top_parent.len(),
            bottom_run_count,
            bottom_label_count,
            boundary_union_count: boundary_report.union_count,
            compressed_label_count,
        })
    }

    pub fn join_with_root_areas(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinArgs<'_>,
        top_root_areas: &mut Vec<usize>,
        bottom_root_areas: &mut Vec<usize>,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinReport> {
        let _ = self.config;
        let top_run_len = args.top_runs.len();
        let top_label_len = args.top_parent.len();
        let bottom_run_count = args.bottom_runs.len();
        let bottom_label_count = args.bottom_parent.len();
        if args.build_bounds {
            return Err(crate::EidosError::InvalidFrameDescriptor {
                reason: "fused root-area range join does not build component bounds",
            });
        }
        if top_root_areas.len() != top_label_len || bottom_root_areas.len() != bottom_label_count {
            return Err(crate::EidosError::InvalidFrameDescriptor {
                reason: "fused root-area range join areas do not match parent labels",
            });
        }

        if !args.defer_bottom_label_offset {
            for run in args.bottom_runs.iter_mut() {
                run.label = (run.label as usize).saturating_add(top_label_len) as u16;
            }
        }
        args.top_runs.reserve(args.bottom_runs.len());
        args.top_runs.append(args.bottom_runs);
        append_joined_bottom_row_offsets(
            args.top_row_offsets,
            args.split_y,
            args.height,
            top_run_len,
            bottom_run_count,
            args.bottom_row_offsets,
        );

        args.top_parent.reserve(bottom_label_count);
        for parent in args.bottom_parent.iter().copied() {
            args.top_parent.push(parent.saturating_add(top_label_len));
        }
        top_root_areas.reserve(bottom_label_count);
        top_root_areas.append(bottom_root_areas);

        let current_label_offset = if args.defer_bottom_label_offset {
            top_label_len
        } else {
            0
        };
        let boundary_report = ComponentRunEntrySplitBoundaryMerger::default().merge_root_areas(
            ComponentRunEntrySplitBoundaryMergeArgs {
                split_y: args.split_y,
                current_label_offset,
                runs: args.top_runs.as_slice(),
                row_offsets: args.top_row_offsets.as_slice(),
                parent: args.top_parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
            },
            top_root_areas,
        )?;

        let mut compressed_label_count = 0usize;
        if args.compress_labels {
            compressed_label_count = compress_flat_two_range_boundary_parents(
                args.top_runs.as_slice(),
                args.top_row_offsets.as_slice(),
                args.split_y,
                current_label_offset,
                args.top_parent,
            );
        }

        Ok(TraceLabeledRowrunTwoRangeJoinReport {
            top_run_len_before_join: top_run_len,
            top_label_len_before_join: top_label_len,
            run_count: args.top_runs.len(),
            label_count: args.top_parent.len(),
            bottom_run_count,
            bottom_label_count,
            boundary_union_count: boundary_report.union_count,
            compressed_label_count,
        })
    }

    pub fn join_with_events<S>(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinReport>
    where
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.join(args, scratch);
        }

        let _ = self.config;
        let top_run_len = args.top_runs.len();
        let top_label_len = args.top_parent.len();
        let bottom_run_count = args.bottom_runs.len();
        let bottom_label_count = args.bottom_parent.len();
        let current_label_offset = if args.defer_bottom_label_offset {
            top_label_len
        } else {
            0
        };

        if !args.defer_bottom_label_offset {
            for run in args.bottom_runs.iter_mut() {
                run.label = (run.label as usize).saturating_add(top_label_len) as u16;
            }
        }

        args.top_runs.reserve(args.bottom_runs.len());
        args.top_runs.append(args.bottom_runs);
        append_joined_bottom_row_offsets(
            args.top_row_offsets,
            args.split_y,
            args.height,
            top_run_len,
            bottom_run_count,
            args.bottom_row_offsets,
        );

        args.top_parent.reserve(args.bottom_parent.len());
        for parent in args.bottom_parent.iter().copied() {
            args.top_parent.push(parent.saturating_add(top_label_len));
        }

        if args.build_bounds {
            args.top_x0.append(args.bottom_x0);
            args.top_y0.append(args.bottom_y0);
            args.top_x1.append(args.bottom_x1);
            args.top_y1.append(args.bottom_y1);
            args.top_pixels.append(args.bottom_pixels);
        }

        for (offset, run) in args.top_runs[top_run_len..].iter().copied().enumerate() {
            let label = run.component_label().saturating_add(current_label_offset);
            sink.run(ComponentRunLabelRunEvent {
                run_index: top_run_len + offset,
                y: run.component_y(),
                x0: run.component_x0(),
                x1: run.component_x1(),
                label,
                root: component_label_find_readonly(args.top_parent.as_slice(), label),
            });
        }

        let boundary_report =
            TraceComponentRunSplitBoundaryMerger::new(TraceComponentRunSplitBoundaryMergeConfig {
                merge_bounds: args.build_bounds,
            })
            .merge_with_events(
                TraceComponentRunSplitBoundaryMergeArgs {
                    split_y: args.split_y,
                    current_label_offset,
                    runs: args.top_runs.as_slice(),
                    row_offsets: args.top_row_offsets.as_slice(),
                    parent: args.top_parent,
                    x0: args.build_bounds.then_some(args.top_x0),
                    y0: args.build_bounds.then_some(args.top_y0),
                    x1: args.build_bounds.then_some(args.top_x1),
                    y1: args.build_bounds.then_some(args.top_y1),
                    pixels: args.build_bounds.then_some(args.top_pixels),
                },
                &mut scratch.boundary_merge,
                sink,
            )?;

        let mut compressed_label_count = 0usize;
        if args.compress_labels {
            let label_count = args.top_parent.len();
            compressed_label_count = TraceComponentLabelResolver::default()
                .compress_all(
                    TraceComponentLabelCompressAllArgs {
                        parent: args.top_parent,
                        label_count,
                    },
                    &mut scratch.label_resolve,
                )
                .label_count;
        }

        Ok(TraceLabeledRowrunTwoRangeJoinReport {
            top_run_len_before_join: top_run_len,
            top_label_len_before_join: top_label_len,
            run_count: args.top_runs.len(),
            label_count: args.top_parent.len(),
            bottom_run_count,
            bottom_label_count,
            boundary_union_count: boundary_report.union_count,
            compressed_label_count,
        })
    }
}

fn compress_flat_two_range_boundary_parents<R: ComponentRunSpanEntry>(
    runs: &[R],
    row_offsets: &[usize],
    split_y: usize,
    current_label_offset: usize,
    parent: &mut [usize],
) -> usize {
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    for run in runs[prev_start..prev_end].iter().copied() {
        component_label_find_compress(parent, run.component_label());
    }
    for run in runs[prev_end..curr_end].iter().copied() {
        component_label_find_compress(
            parent,
            run.component_label().saturating_add(current_label_offset),
        );
    }
    for label in 0..parent.len() {
        let immediate = parent[label];
        parent[label] = parent[immediate];
    }
    parent.len()
}

fn append_joined_bottom_row_offsets(
    top_row_offsets: &mut Vec<usize>,
    split_y: usize,
    height: usize,
    top_run_len: usize,
    bottom_run_count: usize,
    bottom_row_offsets: &[usize],
) {
    let target_len = height.saturating_add(1);
    let split_len = split_y.saturating_add(1).min(target_len);
    top_row_offsets.resize(split_len, top_run_len);
    if let Some(split_offset) = top_row_offsets.last_mut() {
        *split_offset = top_run_len;
    }

    let remaining = target_len.saturating_sub(top_row_offsets.len());
    top_row_offsets.reserve(remaining);
    for offset in bottom_row_offsets.iter().copied().skip(1).take(remaining) {
        top_row_offsets.push(top_run_len.saturating_add(offset));
    }
    if top_row_offsets.len() < target_len {
        top_row_offsets.resize(target_len, top_run_len.saturating_add(bottom_run_count));
    }
}

fn compact_component_runs_by_root_area_rows(
    runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut [usize],
    parent: &[usize],
    root_areas: &[usize],
    min_area: usize,
) -> usize {
    let original_len = runs.len();
    let mut write = 0usize;
    for row in 0..row_offsets.len().saturating_sub(1) {
        let row_start = row_offsets[row].min(original_len);
        let row_end = row_offsets[row + 1].min(original_len);
        row_offsets[row] = write;
        for read in row_start..row_end {
            let run = runs[read];
            let root = parent
                .get(run.label as usize)
                .copied()
                .unwrap_or(usize::MAX);
            if root_areas.get(root).copied().unwrap_or(0) >= min_area {
                runs[write] = run;
                write += 1;
            }
        }
    }
    if let Some(last) = row_offsets.last_mut() {
        *last = write;
    }
    runs.truncate(write);
    original_len.saturating_sub(write)
}

fn compact_component_runs_by_survivor_dispatch_rows(
    runs: &mut Vec<ComponentRunRecord>,
    row_offsets: &mut [usize],
    parent: &[usize],
    root_areas: &[usize],
    min_area: usize,
    survivor_roots: &mut Vec<u16>,
) -> usize {
    survivor_roots.clear();
    survivor_roots.reserve(parent.len());
    survivor_roots.extend(parent.iter().copied().map(|root| {
        if root_areas.get(root).copied().unwrap_or(0) >= min_area {
            u16::try_from(root).unwrap_or(u16::MAX - 1)
        } else {
            u16::MAX
        }
    }));

    let original_len = runs.len();
    let mut write = 0usize;
    for row in 0..row_offsets.len().saturating_sub(1) {
        let row_start = row_offsets[row].min(original_len);
        let row_end = row_offsets[row + 1].min(original_len);
        row_offsets[row] = write;
        for read in row_start..row_end {
            let run = runs[read];
            if survivor_roots[run.label as usize] != u16::MAX {
                runs[write] = run;
                write += 1;
            }
        }
    }
    if let Some(last) = row_offsets.last_mut() {
        *last = write;
    }
    runs.truncate(write);
    original_len.saturating_sub(write)
}

impl Default for TraceLabeledRowrunTwoRangeJoiner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunTwoRangeJoinConfig)
    }
}

impl TraceLabeledRowrunTwoRangeJoinCleaner {
    pub fn new(config: TraceLabeledRowrunTwoRangeJoinCleanConfig) -> Self {
        Self {
            joiner: TraceLabeledRowrunTwoRangeJoiner::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunTwoRangeJoinCleanConfig {
        self.joiner.config()
    }

    pub fn join(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinCleanReport> {
        self.joiner.join(args, scratch)
    }

    pub fn join_with_root_areas(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinCleanArgs<'_>,
        top_root_areas: &mut Vec<usize>,
        bottom_root_areas: &mut Vec<usize>,
        _scratch: &mut TraceLabeledRowrunTwoRangeJoinCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinCleanReport> {
        self.joiner
            .join_with_root_areas(args, top_root_areas, bottom_root_areas)
    }

    pub fn compact_runs_by_root_area_rows(
        runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut [usize],
        parent: &[usize],
        root_areas: &[usize],
        min_area: usize,
    ) -> usize {
        compact_component_runs_by_root_area_rows(runs, row_offsets, parent, root_areas, min_area)
    }

    pub fn compact_runs_by_survivor_dispatch_rows(
        runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut [usize],
        parent: &[usize],
        root_areas: &[usize],
        min_area: usize,
        survivor_roots: &mut Vec<u16>,
    ) -> usize {
        compact_component_runs_by_survivor_dispatch_rows(
            runs,
            row_offsets,
            parent,
            root_areas,
            min_area,
            survivor_roots,
        )
    }

    pub fn join_with_events<S>(
        &self,
        args: TraceLabeledRowrunTwoRangeJoinCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunTwoRangeJoinCleanScratch,
        sink: &mut S,
    ) -> EidosResult<TraceLabeledRowrunTwoRangeJoinCleanReport>
    where
        S: ComponentRunLabelEventSink,
    {
        self.joiner.join_with_events(args, scratch, sink)
    }
}

impl Default for TraceLabeledRowrunTwoRangeJoinCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunTwoRangeJoinConfig)
    }
}

impl TraceLabeledRowrunBandDrainer {
    pub fn new(config: TraceLabeledRowrunBandDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunBandDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunBandDrainArgs<'_>,
        _scratch: &mut TraceLabeledRowrunBandDrainScratch,
    ) -> TraceLabeledRowrunBandDrainReport {
        TraceLabeledRowrunBandDrainReport {
            y_start: args.band.y_start,
            mask_pixels: args.band.mask_pixels,
            runs: std::mem::take(&mut args.band.runs),
            parent: std::mem::take(&mut args.band.parent),
            offsets: std::mem::take(&mut args.band.offsets),
            prev: std::mem::take(&mut args.band.prev),
            curr: std::mem::take(&mut args.band.curr),
            active: std::mem::take(&mut args.band.active),
        }
    }
}

impl Default for TraceLabeledRowrunBandDrainer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunBandDrainConfig)
    }
}

impl TraceLabeledRowrunBandDrainCleaner {
    pub fn new(config: TraceLabeledRowrunBandDrainCleanConfig) -> Self {
        Self {
            drainer: TraceLabeledRowrunBandDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunBandDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunBandDrainCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunBandDrainCleanScratch,
    ) -> TraceLabeledRowrunBandDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceLabeledRowrunBandDrainCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunBandDrainConfig)
    }
}

impl TraceLabeledRowrunBandRestorer {
    pub fn new(config: TraceLabeledRowrunBandRestoreConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunBandRestoreConfig {
        self.config
    }

    pub fn restore(
        &self,
        args: TraceLabeledRowrunBandRestoreArgs<'_>,
        _scratch: &mut TraceLabeledRowrunBandRestoreScratch,
    ) -> TraceLabeledRowrunBandRestoreReport {
        let run_count = args.band.runs.len();
        let label_count = args.band.parent.len();
        let active_cell_count = args.band.active.len();
        *args.runs = args.band.runs;
        *args.parent = args.band.parent;
        *args.row_offsets = args.band.offsets;
        *args.prev_runs = args.band.prev;
        *args.curr_runs = args.band.curr;
        *args.active_cells = args.band.active;
        TraceLabeledRowrunBandRestoreReport {
            run_count,
            label_count,
            active_cell_count,
        }
    }
}

impl Default for TraceLabeledRowrunBandRestorer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunBandRestoreConfig)
    }
}

impl TraceLabeledRowrunBandRestoreCleaner {
    pub fn new(config: TraceLabeledRowrunBandRestoreCleanConfig) -> Self {
        Self {
            restorer: TraceLabeledRowrunBandRestorer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunBandRestoreCleanConfig {
        self.restorer.config()
    }

    pub fn restore(
        &self,
        args: TraceLabeledRowrunBandRestoreCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunBandRestoreCleanScratch,
    ) -> TraceLabeledRowrunBandRestoreCleanReport {
        self.restorer.restore(args, scratch)
    }
}

impl Default for TraceLabeledRowrunBandRestoreCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunBandRestoreConfig)
    }
}

impl TraceLabeledRowrunBandSetDrainer {
    pub fn new(config: TraceLabeledRowrunBandSetDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunBandSetDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunBandSetDrainArgs<'_>,
        scratch: &mut TraceLabeledRowrunBandSetDrainScratch,
    ) -> TraceLabeledRowrunBandSetDrainReport {
        let mut bands = Vec::with_capacity(args.bands.len());
        let drainer = TraceLabeledRowrunBandDrainer::new(TraceLabeledRowrunBandDrainConfig);
        for band in args.bands {
            bands.push(drainer.drain(TraceLabeledRowrunBandDrainArgs { band }, &mut scratch.band));
        }
        TraceLabeledRowrunBandSetDrainReport { bands }
    }
}

impl Default for TraceLabeledRowrunBandSetDrainer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunBandSetDrainConfig)
    }
}

impl TraceLabeledRowrunBandSetDrainCleaner {
    pub fn new(config: TraceLabeledRowrunBandSetDrainCleanConfig) -> Self {
        Self {
            drainer: TraceLabeledRowrunBandSetDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunBandSetDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunBandSetDrainCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunBandSetDrainCleanScratch,
    ) -> TraceLabeledRowrunBandSetDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceLabeledRowrunBandSetDrainCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunBandSetDrainConfig)
    }
}

impl TraceLabeledRowrunSideDrainer {
    pub fn new(config: TraceLabeledRowrunSideDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunSideDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSideDrainArgs<'_>,
        _scratch: &mut TraceLabeledRowrunSideDrainScratch,
    ) -> TraceLabeledRowrunSideDrainReport {
        TraceLabeledRowrunSideDrainReport {
            runs: std::mem::take(args.runs),
            parent: std::mem::take(args.parent),
            row_offsets: std::mem::take(args.row_offsets),
            prev_runs: std::mem::take(args.prev_runs),
            curr_runs: std::mem::take(args.curr_runs),
            active_cells: std::mem::take(args.active_cells),
            x0: std::mem::take(args.x0),
            y0: std::mem::take(args.y0),
            x1: std::mem::take(args.x1),
            y1: std::mem::take(args.y1),
            pixels: std::mem::take(args.pixels),
        }
    }
}

impl Default for TraceLabeledRowrunSideDrainer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSideDrainConfig)
    }
}

impl TraceLabeledRowrunSideDrainCleaner {
    pub fn new(config: TraceLabeledRowrunSideDrainCleanConfig) -> Self {
        Self {
            drainer: TraceLabeledRowrunSideDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunSideDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSideDrainCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunSideDrainCleanScratch,
    ) -> TraceLabeledRowrunSideDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceLabeledRowrunSideDrainCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSideDrainConfig)
    }
}

impl TraceLabeledRowrunSidePairDrainer {
    pub fn new(config: TraceLabeledRowrunSidePairDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunSidePairDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSidePairDrainArgs<'_>,
        scratch: &mut TraceLabeledRowrunSidePairDrainScratch,
    ) -> TraceLabeledRowrunSidePairDrainReport {
        let drainer = TraceLabeledRowrunSideDrainer::default();
        TraceLabeledRowrunSidePairDrainReport {
            top: drainer.drain(args.top, &mut scratch.side),
            bottom: drainer.drain(args.bottom, &mut scratch.side),
        }
    }
}

impl Default for TraceLabeledRowrunSidePairDrainer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSidePairDrainConfig)
    }
}

impl TraceLabeledRowrunSidePairDrainCleaner {
    pub fn new(config: TraceLabeledRowrunSidePairDrainCleanConfig) -> Self {
        Self {
            drainer: TraceLabeledRowrunSidePairDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunSidePairDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSidePairDrainCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunSidePairDrainCleanScratch,
    ) -> TraceLabeledRowrunSidePairDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceLabeledRowrunSidePairDrainCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSidePairDrainConfig)
    }
}

impl TraceLabeledRowrunSideWorkspaceDrainer {
    pub fn new(config: TraceLabeledRowrunSideWorkspaceDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunSideWorkspaceDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSideWorkspaceDrainArgs<'_>,
        scratch: &mut TraceLabeledRowrunSideWorkspaceDrainScratch,
    ) -> TraceLabeledRowrunSideWorkspaceDrainReport {
        let _ = self.config;
        TraceLabeledRowrunSideWorkspaceDrainReport {
            side: TraceLabeledRowrunSideDrainer::default().drain(args.side, &mut scratch.side),
            workspace: TraceComponentRunWorkspaceDrainer::default()
                .drain(args.workspace, &mut scratch.workspace),
        }
    }
}

impl Default for TraceLabeledRowrunSideWorkspaceDrainer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSideWorkspaceDrainConfig)
    }
}

impl TraceLabeledRowrunSideWorkspaceDrainCleaner {
    pub fn new(config: TraceLabeledRowrunSideWorkspaceDrainCleanConfig) -> Self {
        Self {
            drainer: TraceLabeledRowrunSideWorkspaceDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunSideWorkspaceDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSideWorkspaceDrainCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunSideWorkspaceDrainCleanScratch,
    ) -> TraceLabeledRowrunSideWorkspaceDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceLabeledRowrunSideWorkspaceDrainCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSideWorkspaceDrainConfig)
    }
}

impl TraceLabeledRowrunSidePairWorkspaceDrainer {
    pub fn new(config: TraceLabeledRowrunSidePairWorkspaceDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledRowrunSidePairWorkspaceDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSidePairWorkspaceDrainArgs<'_>,
        scratch: &mut TraceLabeledRowrunSidePairWorkspaceDrainScratch,
    ) -> TraceLabeledRowrunSidePairWorkspaceDrainReport {
        let _ = self.config;
        TraceLabeledRowrunSidePairWorkspaceDrainReport {
            sides: TraceLabeledRowrunSidePairDrainer::default()
                .drain(args.sides, &mut scratch.sides),
            workspace: TraceComponentRunWorkspaceDrainer::default()
                .drain(args.workspace, &mut scratch.workspace),
        }
    }
}

impl Default for TraceLabeledRowrunSidePairWorkspaceDrainer {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSidePairWorkspaceDrainConfig)
    }
}

impl TraceLabeledRowrunSidePairWorkspaceDrainCleaner {
    pub fn new(config: TraceLabeledRowrunSidePairWorkspaceDrainCleanConfig) -> Self {
        Self {
            drainer: TraceLabeledRowrunSidePairWorkspaceDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceLabeledRowrunSidePairWorkspaceDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceLabeledRowrunSidePairWorkspaceDrainCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunSidePairWorkspaceDrainCleanScratch,
    ) -> TraceLabeledRowrunSidePairWorkspaceDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceLabeledRowrunSidePairWorkspaceDrainCleaner {
    fn default() -> Self {
        Self::new(TraceLabeledRowrunSidePairWorkspaceDrainConfig)
    }
}

impl TraceLabeledRowrunEightBandPublisher {
    pub fn publish(
        &self,
        args: TraceLabeledRowrunEightBandPublishArgs<'_>,
        scratch: &mut TraceLabeledRowrunEightBandPublishScratch,
    ) -> EidosResult<TraceLabeledRowrunEightBandPublishReport> {
        let starts = [
            0usize,
            args.split_ys[0],
            args.split_ys[1],
            args.split_ys[2],
            args.split_ys[3],
            args.split_ys[4],
            args.split_ys[5],
            args.split_ys[6],
        ];
        let ends = [
            args.split_ys[0],
            args.split_ys[1],
            args.split_ys[2],
            args.split_ys[3],
            args.split_ys[4],
            args.split_ys[5],
            args.split_ys[6],
            args.height,
        ];
        for index in 0..8 {
            TraceLabeledRowrunBandEmitter.emit(
                TraceLabeledRowrunBandArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: starts[index],
                    y_end: ends[index],
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                },
                args.config,
                &mut scratch.band_scratch[index],
                &mut scratch.bands[index],
            )?;
        }
        let mask_pixels = scratch
            .bands
            .iter()
            .fold(0usize, |total, band| total.saturating_add(band.mask_pixels));
        scratch.bands[0].offsets.resize(args.height + 1, 0);
        let (first, rest) = scratch.bands.split_at_mut(1);
        let primary = &mut first[0];
        let mut sources: Vec<_> = rest
            .iter_mut()
            .map(|band| ComponentRunEntryBandMergeSource {
                y_start: band.y_start,
                runs: &mut band.runs,
                parent: &mut band.parent,
                offsets: &band.offsets,
            })
            .collect();
        TraceComponentRunBandMerger::new(TraceComponentRunBandMergeConfig {
            merge_bounds: false,
        })
        .merge(
            TraceComponentRunBandMergeArgs {
                dst_runs: &mut primary.runs,
                dst_parent: &mut primary.parent,
                dst_offsets: &mut primary.offsets,
                sources: &mut sources,
                split_ys: &args.split_ys,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
                compress_labels: args.compress_labels,
                relabel_runs_to_roots: args.relabel_runs_to_roots,
            },
            &mut scratch.band_merge,
        )?;

        *args.runs = std::mem::take(&mut primary.runs);
        *args.parent = std::mem::take(&mut primary.parent);
        *args.row_offsets = std::mem::take(&mut primary.offsets);
        *args.prev_runs = std::mem::take(&mut primary.prev);
        *args.curr_runs = std::mem::take(&mut primary.curr);
        *args.active_cells = std::mem::take(&mut primary.active);
        for (dst, src) in args.spill_bands.iter_mut().zip(rest.iter_mut()) {
            *dst = std::mem::take(src);
        }

        Ok(TraceLabeledRowrunEightBandPublishReport {
            mask_pixels,
            run_count: args.runs.len(),
            label_count: args.parent.len(),
        })
    }
}

impl TraceLabeledRowrunEightBandPublishCleaner {
    pub fn publish(
        &self,
        args: TraceLabeledRowrunEightBandPublishCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunEightBandPublishCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunEightBandPublishCleanReport> {
        self.publisher.publish(args, scratch)
    }
}

impl TraceLabeledRowrunFourBandPublisher {
    pub fn publish(
        &self,
        args: TraceLabeledRowrunFourBandPublishArgs<'_>,
        scratch: &mut TraceLabeledRowrunFourBandPublishScratch,
    ) -> EidosResult<TraceLabeledRowrunFourBandPublishReport> {
        let starts = [0usize, args.split_ys[0], args.split_ys[1], args.split_ys[2]];
        let ends = [
            args.split_ys[0],
            args.split_ys[1],
            args.split_ys[2],
            args.height,
        ];
        for index in 0..4 {
            TraceLabeledRowrunBandEmitter.emit(
                TraceLabeledRowrunBandArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: starts[index],
                    y_end: ends[index],
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                },
                args.config,
                &mut scratch.band_scratch[index],
                &mut scratch.bands[index],
            )?;
        }
        let mask_pixels = scratch
            .bands
            .iter()
            .fold(0usize, |total, band| total.saturating_add(band.mask_pixels));
        scratch.bands[0].offsets.resize(args.height + 1, 0);
        let (first, rest) = scratch.bands.split_at_mut(1);
        let primary = &mut first[0];
        let [band1, band2, band3] = rest else {
            unreachable!("four-band publisher should have three spill bands");
        };
        let mut sources = [
            ComponentRunEntryBandMergeSource {
                y_start: band1.y_start,
                runs: &mut band1.runs,
                parent: &mut band1.parent,
                offsets: &band1.offsets,
            },
            ComponentRunEntryBandMergeSource {
                y_start: band2.y_start,
                runs: &mut band2.runs,
                parent: &mut band2.parent,
                offsets: &band2.offsets,
            },
            ComponentRunEntryBandMergeSource {
                y_start: band3.y_start,
                runs: &mut band3.runs,
                parent: &mut band3.parent,
                offsets: &band3.offsets,
            },
        ];
        TraceComponentRunBandMerger::new(TraceComponentRunBandMergeConfig {
            merge_bounds: false,
        })
        .merge(
            TraceComponentRunBandMergeArgs {
                dst_runs: &mut primary.runs,
                dst_parent: &mut primary.parent,
                dst_offsets: &mut primary.offsets,
                sources: &mut sources,
                split_ys: &args.split_ys,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
                compress_labels: args.compress_labels,
                relabel_runs_to_roots: args.relabel_runs_to_roots,
            },
            &mut scratch.band_merge,
        )?;

        *args.runs = std::mem::take(&mut primary.runs);
        *args.parent = std::mem::take(&mut primary.parent);
        *args.row_offsets = std::mem::take(&mut primary.offsets);
        *args.prev_runs = std::mem::take(&mut primary.prev);
        *args.curr_runs = std::mem::take(&mut primary.curr);
        *args.active_cells = std::mem::take(&mut primary.active);
        for (dst, src) in args.spill_bands.iter_mut().zip(rest.iter_mut()) {
            *dst = std::mem::take(src);
        }

        Ok(TraceLabeledRowrunFourBandPublishReport {
            mask_pixels,
            run_count: args.runs.len(),
            label_count: args.parent.len(),
        })
    }
}

impl TraceLabeledRowrunFourBandPublishCleaner {
    pub fn publish(
        &self,
        args: TraceLabeledRowrunFourBandPublishCleanArgs<'_>,
        scratch: &mut TraceLabeledRowrunFourBandPublishCleanScratch,
    ) -> EidosResult<TraceLabeledRowrunFourBandPublishCleanReport> {
        self.publisher.publish(args, scratch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_boundary_parent_compress_matches_generic_forest_compress() {
        let runs = vec![
            ComponentRunRecord {
                y: 1,
                x0: 0,
                x1: 4,
                label: 2,
            },
            ComponentRunRecord {
                y: 1,
                x0: 5,
                x1: 9,
                label: 4,
            },
            ComponentRunRecord {
                y: 2,
                x0: 0,
                x1: 9,
                label: 6,
            },
        ];
        let row_offsets = [0usize, 0, 2, 3];
        // Labels 3/5/7 still point at their formerly canonical local roots.
        let mut generic = vec![0usize, 1, 1, 2, 2, 4, 4, 6, 8];
        let mut specialized = generic.clone();
        let label_count = generic.len();
        TraceComponentLabelResolver::default().compress_all(
            TraceComponentLabelCompressAllArgs {
                parent: generic.as_mut_slice(),
                label_count,
            },
            &mut TraceComponentLabelResolveScratch::default(),
        );

        let compressed = compress_flat_two_range_boundary_parents(
            runs.as_slice(),
            row_offsets.as_slice(),
            2,
            0,
            specialized.as_mut_slice(),
        );

        assert_eq!(compressed, label_count);
        assert_eq!(specialized, generic);
    }

    #[test]
    fn trace_labeled_rowrun_range_emits_empty_window() {
        let mut runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut row_offsets = Vec::new();
        let mut prev_runs = Vec::new();
        let mut curr_runs = Vec::new();
        let mut active_cells = Vec::new();
        let mut scratch = TraceLabeledRowrunRangeScratch::default();

        let gray = vec![30u8; 16];
        let report = TraceLabeledRowrunRangeEmitter
            .emit(
                TraceLabeledRowrunRangeArgs {
                    gray: &gray,
                    width: 8,
                    height: 2,
                    y_start: 0,
                    y_end: 2,
                    tile_backgrounds: &[20, 20],
                    tile_ranges: &[2, 2],
                    tile_mins: &[0, 0],
                    shifted_backgrounds: &[20, 20, 20],
                    shifted_ranges: &[2, 2, 2],
                    shifted_mins: &[0, 0, 0],
                    cell_mins: &[0, 0, 0, 0],
                    cell_maxs: &[30, 30, 30, 30],
                    cell_keep: None,
                    runs: &mut runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    row_offsets: &mut row_offsets,
                    prev_runs: &mut prev_runs,
                    curr_runs: &mut curr_runs,
                    active_cells: &mut active_cells,
                },
                TraceLabeledRowrunRangeConfig {
                    mask_tile: 8,
                    threshold: 6,
                    min_range: 1,
                    build_bounds: false,
                    run_merge_gap: 1,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    count_pixels: false,
                    reuse_prev_labels: true,
                    reuse_raw_prev_labels: true,
                    lean_cell_keep: false,
                    specialize_defaults: false,
                    lean_default: false,
                    direct_profile: false,
                    lean: LabeledRowrunRangeLeanConfig::default(),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report, TraceLabeledRowrunRangeReport::default());
        assert!(runs.is_empty());
        assert!(parent.is_empty());
        assert_eq!(row_offsets, vec![0, 0, 0]);
    }

    #[test]
    fn trace_labeled_rowrun_band_emits_empty_window() {
        let gray = vec![30u8; 16];
        let mut scratch = TraceLabeledRowrunBandScratch::default();
        let mut band = TraceLabeledRowrunBand::default();

        let report = TraceLabeledRowrunBandEmitter
            .emit(
                TraceLabeledRowrunBandArgs {
                    gray: &gray,
                    width: 8,
                    height: 2,
                    y_start: 0,
                    y_end: 2,
                    tile_backgrounds: &[20, 20],
                    tile_ranges: &[2, 2],
                    tile_mins: &[0, 0],
                    shifted_backgrounds: &[20, 20, 20],
                    shifted_ranges: &[2, 2, 2],
                    shifted_mins: &[0, 0, 0],
                    cell_mins: &[0, 0, 0, 0],
                    cell_maxs: &[30, 30, 30, 30],
                },
                TraceLabeledRowrunBandConfig {
                    mask_tile: 8,
                    threshold: 6,
                    min_range: 1,
                    build_bounds: false,
                    run_merge_gap: 1,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    count_pixels: false,
                    reuse_prev_labels: true,
                    reuse_raw_prev_labels: true,
                    lean_cell_keep: false,
                    specialize_defaults: false,
                    lean_default: false,
                    direct_profile: false,
                    lean: LabeledRowrunRangeLeanConfig::default(),
                },
                &mut scratch,
                &mut band,
            )
            .unwrap();

        assert_eq!(report, TraceLabeledRowrunBandReport { mask_pixels: 0 });
        assert_eq!(band.y_start, 0);
        assert!(band.runs.is_empty());
        assert!(band.parent.is_empty());
        assert_eq!(band.offsets, vec![0, 0, 0]);
    }

    #[test]
    fn trace_labeled_rowrun_two_range_publisher_emits_empty_window() {
        let gray = vec![30u8; 32];
        let mut scratch = TraceLabeledRowrunTwoRangePublishScratch::default();
        let mut top_runs = Vec::new();
        let mut top_parent = Vec::new();
        let mut top_x0 = Vec::new();
        let mut top_y0 = Vec::new();
        let mut top_x1 = Vec::new();
        let mut top_y1 = Vec::new();
        let mut top_pixels = Vec::new();
        let mut top_row_offsets = Vec::new();
        let mut top_prev_runs = Vec::new();
        let mut top_curr_runs = Vec::new();
        let mut top_active_cells = Vec::new();
        let mut bottom_runs = Vec::new();
        let mut bottom_parent = Vec::new();
        let mut bottom_x0 = Vec::new();
        let mut bottom_y0 = Vec::new();
        let mut bottom_x1 = Vec::new();
        let mut bottom_y1 = Vec::new();
        let mut bottom_pixels = Vec::new();
        let mut bottom_row_offsets = Vec::new();
        let mut bottom_prev_runs = Vec::new();
        let mut bottom_curr_runs = Vec::new();
        let mut bottom_active_cells = Vec::new();

        let report = TraceLabeledRowrunTwoRangePublisher
            .publish(
                TraceLabeledRowrunTwoRangePublishArgs {
                    gray: &gray,
                    width: 8,
                    height: 4,
                    split_y: 2,
                    tile_backgrounds: &[20; 4],
                    tile_ranges: &[2; 4],
                    tile_mins: &[0; 4],
                    shifted_backgrounds: &[20; 5],
                    shifted_ranges: &[2; 5],
                    shifted_mins: &[0; 5],
                    cell_mins: &[0; 8],
                    cell_maxs: &[30; 8],
                    cell_keep: None,
                    config: TraceLabeledRowrunRangeConfig {
                        mask_tile: 8,
                        threshold: 6,
                        min_range: 1,
                        build_bounds: false,
                        run_merge_gap: 1,
                        min_dark_pixels: 0,
                        min_mixed_cell_range: 0,
                        count_pixels: false,
                        reuse_prev_labels: true,
                        reuse_raw_prev_labels: true,
                        lean_cell_keep: false,
                        specialize_defaults: false,
                        lean_default: false,
                        direct_profile: false,
                        lean: LabeledRowrunRangeLeanConfig::default(),
                    },
                    top_runs: &mut top_runs,
                    top_parent: &mut top_parent,
                    top_x0: &mut top_x0,
                    top_y0: &mut top_y0,
                    top_x1: &mut top_x1,
                    top_y1: &mut top_y1,
                    top_pixels: &mut top_pixels,
                    top_row_offsets: &mut top_row_offsets,
                    top_prev_runs: &mut top_prev_runs,
                    top_curr_runs: &mut top_curr_runs,
                    top_active_cells: &mut top_active_cells,
                    bottom_runs: &mut bottom_runs,
                    bottom_parent: &mut bottom_parent,
                    bottom_x0: &mut bottom_x0,
                    bottom_y0: &mut bottom_y0,
                    bottom_x1: &mut bottom_x1,
                    bottom_y1: &mut bottom_y1,
                    bottom_pixels: &mut bottom_pixels,
                    bottom_row_offsets: &mut bottom_row_offsets,
                    bottom_prev_runs: &mut bottom_prev_runs,
                    bottom_curr_runs: &mut bottom_curr_runs,
                    bottom_active_cells: &mut bottom_active_cells,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceLabeledRowrunTwoRangePublishReport {
                top_mask_pixels: 0,
                bottom_mask_pixels: 0,
                top_pre_filter_run_count: 0,
                bottom_pre_filter_run_count: 0,
                top_post_filter_run_count: 0,
                bottom_post_filter_run_count: 0,
                active_cell_count: 0,
                full_cell_count: 0,
                partial_cell_count: 0,
                support_filter_dropped_runs: 0,
                support_filter_dropped_pixels: 0,
                same_candidate_rows: 0,
                same_hit_rows: 0,
                same_hit_runs: 0,
                label_new_count: 0,
                label_union_count: 0,
                label_find_count: 0,
                label_previous_scan_count: 0,
                label_overlap_count: 0,
                label_bound_update_count: 0,
                empty_active_band_skip_count: 0,
                empty_active_row_skip_count: 0,
                select_us: 0.0,
                row_emit_us: 0.0,
                row_label_us: 0.0,
                slab_clear_us: 0.0,
                slab_cell_fill_us: 0.0,
                slab_bit_read_us: 0.0,
                slab_run_push_us: 0.0,
                slab_profile_us: 0.0,
                slab_cell_fill_unaccounted_us: 0.0,
                slab_scan_us: 0.0,
                top_publish_us: 0.0,
                bottom_publish_us: 0.0,
                top_select_us: 0.0,
                bottom_select_us: 0.0,
                top_row_emit_us: 0.0,
                bottom_row_emit_us: 0.0,
                top_row_label_us: 0.0,
                bottom_row_label_us: 0.0,
                top_slab_clear_us: 0.0,
                bottom_slab_clear_us: 0.0,
                top_slab_cell_fill_us: 0.0,
                bottom_slab_cell_fill_us: 0.0,
                top_slab_bit_read_us: 0.0,
                bottom_slab_bit_read_us: 0.0,
                top_slab_run_push_us: 0.0,
                bottom_slab_run_push_us: 0.0,
                top_slab_profile_us: 0.0,
                bottom_slab_profile_us: 0.0,
                top_slab_cell_fill_unaccounted_us: 0.0,
                bottom_slab_cell_fill_unaccounted_us: 0.0,
                top_slab_scan_us: 0.0,
                bottom_slab_scan_us: 0.0,
                emit_profile: Default::default(),
            }
        );
        assert!(top_runs.is_empty());
        assert!(bottom_runs.is_empty());
        assert_eq!(top_row_offsets, vec![0, 0, 0]);
        assert_eq!(bottom_row_offsets, vec![0, 0, 0]);
    }

    #[test]
    fn trace_labeled_rowrun_eight_band_publisher_emits_empty_window() {
        let gray = vec![30u8; 64];
        let mut scratch = TraceLabeledRowrunEightBandPublishScratch::default();
        let mut runs = Vec::new();
        let mut parent = Vec::new();
        let mut row_offsets = Vec::new();
        let mut prev_runs = Vec::new();
        let mut curr_runs = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_bands: [TraceLabeledRowrunBand; 7] =
            std::array::from_fn(|_| TraceLabeledRowrunBand::default());

        let report = TraceLabeledRowrunEightBandPublisher
            .publish(
                TraceLabeledRowrunEightBandPublishArgs {
                    gray: &gray,
                    width: 8,
                    height: 8,
                    split_ys: [1, 2, 3, 4, 5, 6, 7],
                    tile_backgrounds: &[20; 8],
                    tile_ranges: &[2; 8],
                    tile_mins: &[0; 8],
                    shifted_backgrounds: &[20; 9],
                    shifted_ranges: &[2; 9],
                    shifted_mins: &[0; 9],
                    cell_mins: &[0; 16],
                    cell_maxs: &[30; 16],
                    config: TraceLabeledRowrunBandConfig {
                        mask_tile: 8,
                        threshold: 6,
                        min_range: 1,
                        build_bounds: false,
                        run_merge_gap: 1,
                        min_dark_pixels: 0,
                        min_mixed_cell_range: 0,
                        count_pixels: false,
                        reuse_prev_labels: true,
                        reuse_raw_prev_labels: true,
                        lean_cell_keep: false,
                        specialize_defaults: false,
                        lean_default: false,
                        direct_profile: false,
                        lean: LabeledRowrunRangeLeanConfig::default(),
                    },
                    compress_labels: false,
                    relabel_runs_to_roots: false,
                    runs: &mut runs,
                    parent: &mut parent,
                    row_offsets: &mut row_offsets,
                    prev_runs: &mut prev_runs,
                    curr_runs: &mut curr_runs,
                    active_cells: &mut active_cells,
                    spill_bands: &mut spill_bands,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceLabeledRowrunEightBandPublishReport {
                mask_pixels: 0,
                run_count: 0,
                label_count: 0,
            }
        );
        assert!(runs.is_empty());
        assert!(parent.is_empty());
        assert_eq!(row_offsets, vec![0; 9]);
        assert!(spill_bands.iter().all(|band| band.runs.is_empty()));
    }

    #[test]
    fn trace_labeled_rowrun_four_band_publisher_emits_empty_window() {
        let gray = vec![30u8; 32];
        let mut scratch = TraceLabeledRowrunFourBandPublishScratch::default();
        let mut runs = Vec::new();
        let mut parent = Vec::new();
        let mut row_offsets = Vec::new();
        let mut prev_runs = Vec::new();
        let mut curr_runs = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_bands: [TraceLabeledRowrunBand; 3] =
            std::array::from_fn(|_| TraceLabeledRowrunBand::default());

        let report = TraceLabeledRowrunFourBandPublisher
            .publish(
                TraceLabeledRowrunFourBandPublishArgs {
                    gray: &gray,
                    width: 8,
                    height: 4,
                    split_ys: [1, 2, 3],
                    tile_backgrounds: &[20; 4],
                    tile_ranges: &[2; 4],
                    tile_mins: &[0; 4],
                    shifted_backgrounds: &[20; 6],
                    shifted_ranges: &[2; 6],
                    shifted_mins: &[0; 6],
                    cell_mins: &[0; 8],
                    cell_maxs: &[30; 8],
                    config: TraceLabeledRowrunBandConfig {
                        mask_tile: 8,
                        threshold: 6,
                        min_range: 1,
                        build_bounds: false,
                        run_merge_gap: 1,
                        min_dark_pixels: 0,
                        min_mixed_cell_range: 0,
                        count_pixels: false,
                        reuse_prev_labels: true,
                        reuse_raw_prev_labels: true,
                        lean_cell_keep: false,
                        specialize_defaults: false,
                        lean_default: false,
                        direct_profile: false,
                        lean: LabeledRowrunRangeLeanConfig::default(),
                    },
                    compress_labels: false,
                    relabel_runs_to_roots: false,
                    runs: &mut runs,
                    parent: &mut parent,
                    row_offsets: &mut row_offsets,
                    prev_runs: &mut prev_runs,
                    curr_runs: &mut curr_runs,
                    active_cells: &mut active_cells,
                    spill_bands: &mut spill_bands,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceLabeledRowrunFourBandPublishReport {
                mask_pixels: 0,
                run_count: 0,
                label_count: 0,
            }
        );
        assert!(runs.is_empty());
        assert!(parent.is_empty());
        assert_eq!(row_offsets, vec![0; 5]);
        assert!(spill_bands.iter().all(|band| band.runs.is_empty()));
    }

    #[test]
    fn trace_labeled_rowrun_band_drainer_moves_band_buffers() {
        let mut band = TraceLabeledRowrunBand {
            y_start: 7,
            mask_pixels: 11,
            runs: vec![ComponentRunRecord {
                y: 7,
                x0: 1,
                x1: 4,
                label: 0,
            }],
            parent: vec![0],
            offsets: vec![0, 1],
            prev: vec![ComponentRowRunRecord {
                x0: 1,
                x1: 2,
                label: 0,
            }],
            curr: vec![ComponentRowRunRecord {
                x0: 2,
                x1: 4,
                label: 0,
            }],
            active: vec![ThresholdActiveCell {
                index: 3,
                x0: 1,
                x1: 4,
                cutoff: 9,
                full_cell: true,
                group_len: 1,
            }],
        };
        let mut scratch = TraceLabeledRowrunBandDrainScratch;

        let report = TraceLabeledRowrunBandDrainer::default().drain(
            TraceLabeledRowrunBandDrainArgs { band: &mut band },
            &mut scratch,
        );

        assert_eq!(report.y_start, 7);
        assert_eq!(report.mask_pixels, 11);
        assert_eq!(report.runs.len(), 1);
        assert_eq!(report.parent, [0]);
        assert_eq!(report.offsets, [0, 1]);
        assert_eq!(report.prev.len(), 1);
        assert_eq!(report.curr.len(), 1);
        assert_eq!(report.active.len(), 1);
        assert!(band.runs.is_empty());
        assert!(band.parent.is_empty());
        assert!(band.offsets.is_empty());
        assert!(band.prev.is_empty());
        assert!(band.curr.is_empty());
        assert!(band.active.is_empty());
    }

    #[test]
    fn trace_labeled_rowrun_side_drainer_moves_side_workspace() {
        let mut runs = vec![ComponentRunRecord {
            y: 3,
            x0: 2,
            x1: 5,
            label: 1,
        }];
        let mut parent = vec![0, 1];
        let mut row_offsets = vec![0, 1, 1];
        let mut prev_runs = vec![ComponentRowRunRecord {
            x0: 0,
            x1: 1,
            label: 0,
        }];
        let mut curr_runs = vec![ComponentRowRunRecord {
            x0: 2,
            x1: 5,
            label: 1,
        }];
        let mut active_cells = vec![ThresholdActiveCell {
            index: 4,
            x0: 2,
            x1: 5,
            cutoff: 8,
            full_cell: false,
            group_len: 2,
        }];
        let mut x0 = vec![2, 3];
        let mut y0 = vec![3, 4];
        let mut x1 = vec![5, 6];
        let mut y1 = vec![7, 8];
        let mut pixels = vec![9, 10];
        let mut scratch = TraceLabeledRowrunSideDrainScratch;

        let report = TraceLabeledRowrunSideDrainer::default().drain(
            TraceLabeledRowrunSideDrainArgs {
                runs: &mut runs,
                parent: &mut parent,
                row_offsets: &mut row_offsets,
                prev_runs: &mut prev_runs,
                curr_runs: &mut curr_runs,
                active_cells: &mut active_cells,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );

        assert_eq!(report.runs.len(), 1);
        assert_eq!(report.parent, [0, 1]);
        assert_eq!(report.row_offsets, [0, 1, 1]);
        assert_eq!(report.prev_runs.len(), 1);
        assert_eq!(report.curr_runs.len(), 1);
        assert_eq!(report.active_cells.len(), 1);
        assert_eq!(report.x0, [2, 3]);
        assert_eq!(report.y0, [3, 4]);
        assert_eq!(report.x1, [5, 6]);
        assert_eq!(report.y1, [7, 8]);
        assert_eq!(report.pixels, [9, 10]);
        assert!(runs.is_empty());
        assert!(parent.is_empty());
        assert!(row_offsets.is_empty());
        assert!(prev_runs.is_empty());
        assert!(curr_runs.is_empty());
        assert!(active_cells.is_empty());
        assert!(x0.is_empty());
        assert!(y0.is_empty());
        assert!(x1.is_empty());
        assert!(y1.is_empty());
        assert!(pixels.is_empty());
    }

    #[test]
    fn trace_labeled_rowrun_side_pair_drainer_moves_top_and_bottom_workspaces() {
        let mut top_runs = vec![ComponentRunRecord {
            y: 1,
            x0: 2,
            x1: 4,
            label: 1,
        }];
        let mut top_parent = vec![0, 1];
        let mut top_row_offsets = vec![0, 1];
        let mut top_prev_runs = vec![ComponentRowRunRecord {
            x0: 1,
            x1: 2,
            label: 1,
        }];
        let mut top_curr_runs = vec![ComponentRowRunRecord {
            x0: 2,
            x1: 4,
            label: 1,
        }];
        let mut top_active_cells = vec![ThresholdActiveCell {
            index: 1,
            x0: 2,
            x1: 4,
            cutoff: 7,
            full_cell: true,
            group_len: 1,
        }];
        let mut top_x0 = vec![2];
        let mut top_y0 = vec![1];
        let mut top_x1 = vec![4];
        let mut top_y1 = vec![3];
        let mut top_pixels = vec![5];
        let mut bottom_runs = vec![ComponentRunRecord {
            y: 8,
            x0: 6,
            x1: 9,
            label: 2,
        }];
        let mut bottom_parent = vec![0, 2];
        let mut bottom_row_offsets = vec![0, 0, 1];
        let mut bottom_prev_runs = vec![ComponentRowRunRecord {
            x0: 5,
            x1: 6,
            label: 2,
        }];
        let mut bottom_curr_runs = vec![ComponentRowRunRecord {
            x0: 6,
            x1: 9,
            label: 2,
        }];
        let mut bottom_active_cells = vec![ThresholdActiveCell {
            index: 3,
            x0: 6,
            x1: 9,
            cutoff: 10,
            full_cell: false,
            group_len: 2,
        }];
        let mut bottom_x0 = vec![6];
        let mut bottom_y0 = vec![8];
        let mut bottom_x1 = vec![9];
        let mut bottom_y1 = vec![10];
        let mut bottom_pixels = vec![12];
        let mut scratch = TraceLabeledRowrunSidePairDrainScratch::default();

        let report = TraceLabeledRowrunSidePairDrainer::default().drain(
            TraceLabeledRowrunSidePairDrainArgs {
                top: TraceLabeledRowrunSideDrainArgs {
                    runs: &mut top_runs,
                    parent: &mut top_parent,
                    row_offsets: &mut top_row_offsets,
                    prev_runs: &mut top_prev_runs,
                    curr_runs: &mut top_curr_runs,
                    active_cells: &mut top_active_cells,
                    x0: &mut top_x0,
                    y0: &mut top_y0,
                    x1: &mut top_x1,
                    y1: &mut top_y1,
                    pixels: &mut top_pixels,
                },
                bottom: TraceLabeledRowrunSideDrainArgs {
                    runs: &mut bottom_runs,
                    parent: &mut bottom_parent,
                    row_offsets: &mut bottom_row_offsets,
                    prev_runs: &mut bottom_prev_runs,
                    curr_runs: &mut bottom_curr_runs,
                    active_cells: &mut bottom_active_cells,
                    x0: &mut bottom_x0,
                    y0: &mut bottom_y0,
                    x1: &mut bottom_x1,
                    y1: &mut bottom_y1,
                    pixels: &mut bottom_pixels,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.top.runs.len(), 1);
        assert_eq!(report.top.parent, [0, 1]);
        assert_eq!(report.top.row_offsets, [0, 1]);
        assert_eq!(report.top.active_cells.len(), 1);
        assert_eq!(report.top.x0, [2]);
        assert_eq!(report.bottom.runs.len(), 1);
        assert_eq!(report.bottom.parent, [0, 2]);
        assert_eq!(report.bottom.row_offsets, [0, 0, 1]);
        assert_eq!(report.bottom.active_cells.len(), 1);
        assert_eq!(report.bottom.x0, [6]);
        assert!(top_runs.is_empty());
        assert!(top_parent.is_empty());
        assert!(top_row_offsets.is_empty());
        assert!(top_prev_runs.is_empty());
        assert!(top_curr_runs.is_empty());
        assert!(top_active_cells.is_empty());
        assert!(top_x0.is_empty());
        assert!(top_y0.is_empty());
        assert!(top_x1.is_empty());
        assert!(top_y1.is_empty());
        assert!(top_pixels.is_empty());
        assert!(bottom_runs.is_empty());
        assert!(bottom_parent.is_empty());
        assert!(bottom_row_offsets.is_empty());
        assert!(bottom_prev_runs.is_empty());
        assert!(bottom_curr_runs.is_empty());
        assert!(bottom_active_cells.is_empty());
        assert!(bottom_x0.is_empty());
        assert!(bottom_y0.is_empty());
        assert!(bottom_x1.is_empty());
        assert!(bottom_y1.is_empty());
        assert!(bottom_pixels.is_empty());
    }

    #[test]
    fn trace_labeled_rowrun_side_workspace_drainer_moves_side_and_component_workspace() {
        let mut runs = vec![ComponentRunRecord {
            y: 3,
            x0: 2,
            x1: 5,
            label: 1,
        }];
        let mut parent = vec![0, 1];
        let mut row_offsets = vec![0, 1];
        let mut prev_runs = Vec::new();
        let mut curr_runs = Vec::new();
        let mut active_cells = Vec::new();
        let mut x0 = vec![2];
        let mut y0 = vec![3];
        let mut x1 = vec![5];
        let mut y1 = vec![4];
        let mut pixels = vec![3];
        let mut packed_runs = vec![crate::PackedComponentRun {
            y: 3,
            x0: 2,
            x1: 5,
            label: 1,
        }];
        let mut touched_roots = vec![1];
        let mut root_run_heads = vec![usize::MAX, 0];
        let mut root_run_tails = vec![usize::MAX, 0];
        let mut root_run_next = vec![usize::MAX];
        let mut scratch = TraceLabeledRowrunSideWorkspaceDrainScratch::default();

        let report = TraceLabeledRowrunSideWorkspaceDrainer::default().drain(
            TraceLabeledRowrunSideWorkspaceDrainArgs {
                side: TraceLabeledRowrunSideDrainArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    row_offsets: &mut row_offsets,
                    prev_runs: &mut prev_runs,
                    curr_runs: &mut curr_runs,
                    active_cells: &mut active_cells,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                },
                workspace: TraceComponentRunWorkspaceDrainArgs {
                    packed_runs: &mut packed_runs,
                    touched_roots: &mut touched_roots,
                    root_run_heads: &mut root_run_heads,
                    root_run_tails: &mut root_run_tails,
                    root_run_next: &mut root_run_next,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.side.runs.len(), 1);
        assert_eq!(report.side.parent, [0, 1]);
        assert_eq!(report.workspace.packed_runs.len(), 1);
        assert_eq!(report.workspace.touched_roots, [1]);
        assert!(runs.is_empty());
        assert!(parent.is_empty());
        assert!(packed_runs.is_empty());
        assert!(touched_roots.is_empty());
        assert!(root_run_heads.is_empty());
        assert!(root_run_tails.is_empty());
        assert!(root_run_next.is_empty());
    }

    #[test]
    fn trace_labeled_rowrun_side_pair_workspace_drainer_moves_pair_and_component_workspace() {
        let mut top_runs = vec![ComponentRunRecord {
            y: 1,
            x0: 1,
            x1: 3,
            label: 0,
        }];
        let mut top_parent = vec![0];
        let mut top_row_offsets = vec![0, 1];
        let mut top_prev_runs = Vec::new();
        let mut top_curr_runs = Vec::new();
        let mut top_active_cells = Vec::new();
        let mut top_x0 = vec![1];
        let mut top_y0 = vec![1];
        let mut top_x1 = vec![3];
        let mut top_y1 = vec![2];
        let mut top_pixels = vec![2];
        let mut bottom_runs = vec![ComponentRunRecord {
            y: 6,
            x0: 4,
            x1: 7,
            label: 1,
        }];
        let mut bottom_parent = vec![0, 1];
        let mut bottom_row_offsets = vec![0, 0, 1];
        let mut bottom_prev_runs = Vec::new();
        let mut bottom_curr_runs = Vec::new();
        let mut bottom_active_cells = Vec::new();
        let mut bottom_x0 = vec![4];
        let mut bottom_y0 = vec![6];
        let mut bottom_x1 = vec![7];
        let mut bottom_y1 = vec![7];
        let mut bottom_pixels = vec![3];
        let mut packed_runs = vec![crate::PackedComponentRun {
            y: 6,
            x0: 4,
            x1: 7,
            label: 1,
        }];
        let mut touched_roots = vec![0, 1];
        let mut root_run_heads = vec![0, 1];
        let mut root_run_tails = vec![0, 1];
        let mut root_run_next = vec![usize::MAX, usize::MAX];
        let mut scratch = TraceLabeledRowrunSidePairWorkspaceDrainScratch::default();

        let report = TraceLabeledRowrunSidePairWorkspaceDrainer::default().drain(
            TraceLabeledRowrunSidePairWorkspaceDrainArgs {
                sides: TraceLabeledRowrunSidePairDrainArgs {
                    top: TraceLabeledRowrunSideDrainArgs {
                        runs: &mut top_runs,
                        parent: &mut top_parent,
                        row_offsets: &mut top_row_offsets,
                        prev_runs: &mut top_prev_runs,
                        curr_runs: &mut top_curr_runs,
                        active_cells: &mut top_active_cells,
                        x0: &mut top_x0,
                        y0: &mut top_y0,
                        x1: &mut top_x1,
                        y1: &mut top_y1,
                        pixels: &mut top_pixels,
                    },
                    bottom: TraceLabeledRowrunSideDrainArgs {
                        runs: &mut bottom_runs,
                        parent: &mut bottom_parent,
                        row_offsets: &mut bottom_row_offsets,
                        prev_runs: &mut bottom_prev_runs,
                        curr_runs: &mut bottom_curr_runs,
                        active_cells: &mut bottom_active_cells,
                        x0: &mut bottom_x0,
                        y0: &mut bottom_y0,
                        x1: &mut bottom_x1,
                        y1: &mut bottom_y1,
                        pixels: &mut bottom_pixels,
                    },
                },
                workspace: TraceComponentRunWorkspaceDrainArgs {
                    packed_runs: &mut packed_runs,
                    touched_roots: &mut touched_roots,
                    root_run_heads: &mut root_run_heads,
                    root_run_tails: &mut root_run_tails,
                    root_run_next: &mut root_run_next,
                },
            },
            &mut scratch,
        );

        assert_eq!(report.sides.top.runs.len(), 1);
        assert_eq!(report.sides.bottom.runs.len(), 1);
        assert_eq!(report.workspace.packed_runs.len(), 1);
        assert_eq!(report.workspace.touched_roots, [0, 1]);
        assert!(top_runs.is_empty());
        assert!(bottom_runs.is_empty());
        assert!(packed_runs.is_empty());
        assert!(touched_roots.is_empty());
        assert!(root_run_heads.is_empty());
        assert!(root_run_tails.is_empty());
        assert!(root_run_next.is_empty());
    }

    #[test]
    fn trace_labeled_rowrun_range_tuning_builds_context_config() {
        let tuning = TraceLabeledRowrunRangeCleanTuning {
            mask_tile: 16,
            threshold: 6,
            min_range: 11,
            run_merge_gap: 1,
            min_dark_pixels: 3,
            min_mixed_cell_range: 10,
            count_pixels: true,
            reuse_prev_labels: true,
            reuse_raw_prev_labels: false,
            lean_cell_keep: true,
            specialize_defaults: true,
            lean_default: true,
            direct_profile: false,
            lean: TraceLabeledRowrunRangeLeanCleanConfig {
                label_from_runs: true,
                lean_bounds: true,
                pair_pending: true,
                pair_any_pending: false,
                quad_pending: true,
                oct_pending: false,
                group_max: 6,
                quad_min: 3,
                gap2: true,
                gap2_inner: false,
                pregroup: true,
                full_spans: false,
            },
        };

        let config = tuning.range_config(false, true);

        assert_eq!(config.mask_tile, 16);
        assert_eq!(config.threshold, 6);
        assert_eq!(config.min_range, 11);
        assert!(!config.build_bounds);
        assert_eq!(config.run_merge_gap, 1);
        assert_eq!(config.min_dark_pixels, 3);
        assert_eq!(config.min_mixed_cell_range, 10);
        assert!(config.count_pixels);
        assert!(config.reuse_prev_labels);
        assert!(!config.reuse_raw_prev_labels);
        assert!(config.lean_cell_keep);
        assert!(config.specialize_defaults);
        assert!(config.lean_default);
        assert!(!config.direct_profile);
        assert_eq!(config.lean, tuning.lean);

        assert!(!tuning.range_config(false, false).lean_cell_keep);
        assert!(tuning.range_config(true, true).build_bounds);
    }

    #[test]
    fn trace_direct_mask_run_tuning_builds_run_and_rowrun_configs() {
        let tuning = TraceDirectMaskRunCleanTuning {
            mask_tile: 16,
            threshold: 7,
            min_range: 12,
            run_merge_gap: 2,
            min_dark_pixels: 4,
            min_mixed_cell_range: 9,
            count_pixels: true,
        };

        let direct = tuning.direct_run_params();

        assert_eq!(direct.tile_size, 16);
        assert_eq!(direct.threshold, 7);
        assert_eq!(direct.min_range, 12);
        assert_eq!(direct.merge_gap, 2);
        assert_eq!(direct.min_dark_pixels, 4);
        assert_eq!(direct.min_mixed_cell_range, 9);
        assert!(direct.count_pixels);

        let rowrun = tuning.labeled_rowrun_tuning(
            true,
            false,
            true,
            true,
            false,
            true,
            TraceLabeledRowrunRangeLeanCleanConfig {
                label_from_runs: true,
                lean_bounds: true,
                pair_pending: false,
                pair_any_pending: false,
                quad_pending: true,
                oct_pending: false,
                group_max: 6,
                quad_min: 3,
                gap2: true,
                gap2_inner: false,
                pregroup: true,
                full_spans: false,
            },
        );

        assert_eq!(rowrun.mask_tile, 16);
        assert_eq!(rowrun.threshold, 7);
        assert_eq!(rowrun.min_range, 12);
        assert_eq!(rowrun.run_merge_gap, 2);
        assert_eq!(rowrun.min_dark_pixels, 4);
        assert_eq!(rowrun.min_mixed_cell_range, 9);
        assert!(rowrun.count_pixels);
        assert!(rowrun.reuse_prev_labels);
        assert!(!rowrun.reuse_raw_prev_labels);
        assert!(rowrun.lean_cell_keep);
        assert!(rowrun.specialize_defaults);
        assert!(!rowrun.lean_default);
        assert!(rowrun.direct_profile);
        assert!(rowrun.lean.label_from_runs);
    }

    #[test]
    fn trace_labeled_rowrun_two_range_joiner_offsets_bottom_runs_and_labels() {
        let mut top_runs = vec![ComponentRunRecord {
            y: 0,
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let mut top_parent = vec![0usize];
        let mut top_offsets = vec![0, 1, 1];
        let mut top_x0 = Vec::new();
        let mut top_y0 = Vec::new();
        let mut top_x1 = Vec::new();
        let mut top_y1 = Vec::new();
        let mut top_pixels = Vec::new();
        let mut bottom_runs = vec![ComponentRunRecord {
            y: 2,
            x0: 2,
            x1: 5,
            label: 0,
        }];
        let mut bottom_parent = vec![0usize];
        let bottom_offsets = vec![0, 1, 1];
        let mut bottom_x0 = Vec::new();
        let mut bottom_y0 = Vec::new();
        let mut bottom_x1 = Vec::new();
        let mut bottom_y1 = Vec::new();
        let mut bottom_pixels = Vec::new();
        let mut scratch = TraceLabeledRowrunTwoRangeJoinScratch::default();

        let report = TraceLabeledRowrunTwoRangeJoiner::default()
            .join(
                TraceLabeledRowrunTwoRangeJoinArgs {
                    split_y: 2,
                    height: 4,
                    defer_bottom_label_offset: false,
                    build_bounds: false,
                    compress_labels: false,
                    top_runs: &mut top_runs,
                    top_parent: &mut top_parent,
                    top_row_offsets: &mut top_offsets,
                    top_x0: &mut top_x0,
                    top_y0: &mut top_y0,
                    top_x1: &mut top_x1,
                    top_y1: &mut top_y1,
                    top_pixels: &mut top_pixels,
                    bottom_runs: &mut bottom_runs,
                    bottom_parent: &mut bottom_parent,
                    bottom_row_offsets: &bottom_offsets,
                    bottom_x0: &mut bottom_x0,
                    bottom_y0: &mut bottom_y0,
                    bottom_x1: &mut bottom_x1,
                    bottom_y1: &mut bottom_y1,
                    bottom_pixels: &mut bottom_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.top_run_len_before_join, 1);
        assert_eq!(report.top_label_len_before_join, 1);
        assert_eq!(report.run_count, 2);
        assert_eq!(report.label_count, 2);
        assert!(bottom_runs.is_empty());
        let joined_label = top_runs[1].label;
        assert_eq!(joined_label, 1);
        assert_eq!(top_parent, vec![0, 1]);
        assert_eq!(top_offsets, vec![0, 1, 1, 2, 2]);
    }

    #[test]
    fn fused_root_area_join_keeps_component_only_large_after_boundary_union() {
        let mut top_runs = vec![ComponentRunRecord {
            y: 0,
            x0: 0,
            x1: 300,
            label: 0,
        }];
        let mut top_parent = vec![0];
        let mut top_offsets = vec![0, 1];
        let mut top_root_areas = vec![300];
        let mut bottom_runs = vec![ComponentRunRecord {
            y: 1,
            x0: 0,
            x1: 300,
            label: 0,
        }];
        let mut bottom_parent = vec![0];
        let bottom_offsets = vec![0, 1];
        let mut bottom_root_areas = vec![300];
        let mut empty = Vec::new();

        TraceLabeledRowrunTwoRangeJoiner::default()
            .join_with_root_areas(
                TraceLabeledRowrunTwoRangeJoinArgs {
                    split_y: 1,
                    height: 2,
                    defer_bottom_label_offset: false,
                    build_bounds: false,
                    compress_labels: true,
                    top_runs: &mut top_runs,
                    top_parent: &mut top_parent,
                    top_row_offsets: &mut top_offsets,
                    top_x0: &mut empty,
                    top_y0: &mut Vec::new(),
                    top_x1: &mut Vec::new(),
                    top_y1: &mut Vec::new(),
                    top_pixels: &mut Vec::new(),
                    bottom_runs: &mut bottom_runs,
                    bottom_parent: &mut bottom_parent,
                    bottom_row_offsets: &bottom_offsets,
                    bottom_x0: &mut Vec::new(),
                    bottom_y0: &mut Vec::new(),
                    bottom_x1: &mut Vec::new(),
                    bottom_y1: &mut Vec::new(),
                    bottom_pixels: &mut Vec::new(),
                },
                &mut top_root_areas,
                &mut bottom_root_areas,
            )
            .unwrap();

        assert_eq!(top_root_areas, [600, 0]);
        compact_component_runs_by_root_area_rows(
            &mut top_runs,
            &mut top_offsets,
            &top_parent,
            &top_root_areas,
            432,
        );
        assert_eq!(top_runs.len(), 2);
        assert_eq!(top_offsets, [0, 1, 2]);
    }

    #[test]
    fn root_area_compaction_rewrites_empty_row_offsets_in_one_pass() {
        let mut runs = vec![
            ComponentRunRecord {
                y: 0,
                x0: 0,
                x1: 3,
                label: 0,
            },
            ComponentRunRecord {
                y: 2,
                x0: 5,
                x1: 9,
                label: 1,
            },
            ComponentRunRecord {
                y: 3,
                x0: 1,
                x1: 6,
                label: 2,
            },
        ];
        let mut offsets = vec![0, 1, 1, 2, 3];
        let parent = vec![0, 1, 2];
        let root_areas = vec![3, 4, 5];

        let removed = compact_component_runs_by_root_area_rows(
            &mut runs,
            &mut offsets,
            &parent,
            &root_areas,
            5,
        );

        assert_eq!(removed, 2);
        assert_eq!(runs.iter().map(|run| run.y).collect::<Vec<_>>(), [3]);
        assert_eq!(offsets, [0, 0, 0, 0, 1]);

        let removed = compact_component_runs_by_root_area_rows(
            &mut runs,
            &mut offsets,
            &parent,
            &root_areas,
            0,
        );
        assert_eq!(removed, 0);
        assert_eq!(offsets, [0, 0, 0, 0, 1]);
    }

    #[test]
    fn trace_labeled_rowrun_band_set_drainer_moves_each_band_buffer() {
        let mut bands = [
            TraceLabeledRowrunBand {
                y_start: 1,
                mask_pixels: 3,
                runs: vec![ComponentRunRecord {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 0,
                }],
                parent: vec![0],
                offsets: vec![0, 1],
                prev: Vec::new(),
                curr: Vec::new(),
                active: Vec::new(),
            },
            TraceLabeledRowrunBand {
                y_start: 4,
                mask_pixels: 5,
                runs: vec![ComponentRunRecord {
                    y: 4,
                    x0: 2,
                    x1: 5,
                    label: 1,
                }],
                parent: vec![0, 1],
                offsets: vec![0, 0, 1],
                prev: Vec::new(),
                curr: Vec::new(),
                active: vec![ThresholdActiveCell {
                    index: 2,
                    x0: 2,
                    x1: 5,
                    cutoff: 8,
                    full_cell: false,
                    group_len: 1,
                }],
            },
        ];
        let mut scratch = TraceLabeledRowrunBandSetDrainScratch::default();

        let report = TraceLabeledRowrunBandSetDrainer::default().drain(
            TraceLabeledRowrunBandSetDrainArgs { bands: &mut bands },
            &mut scratch,
        );

        assert_eq!(report.bands.len(), 2);
        assert_eq!(report.bands[0].y_start, 1);
        assert_eq!(report.bands[0].mask_pixels, 3);
        assert_eq!(report.bands[0].runs.len(), 1);
        assert_eq!(report.bands[1].y_start, 4);
        assert_eq!(report.bands[1].mask_pixels, 5);
        assert_eq!(report.bands[1].parent, [0, 1]);
        assert_eq!(report.bands[1].active.len(), 1);
        assert!(bands.iter().all(|band| band.runs.is_empty()
            && band.parent.is_empty()
            && band.offsets.is_empty()
            && band.prev.is_empty()
            && band.curr.is_empty()
            && band.active.is_empty()));
    }

    #[test]
    fn trace_labeled_rowrun_band_restorer_moves_band_buffers_into_destinations() {
        let band = TraceLabeledRowrunBandDrainReport {
            y_start: 2,
            mask_pixels: 4,
            runs: vec![ComponentRunRecord {
                y: 2,
                x0: 1,
                x1: 3,
                label: 0,
            }],
            parent: vec![0],
            offsets: vec![0, 1],
            prev: vec![ComponentRowRunRecord {
                x0: 1,
                x1: 3,
                label: 0,
            }],
            curr: Vec::new(),
            active: vec![ThresholdActiveCell {
                index: 9,
                x0: 1,
                x1: 3,
                cutoff: 7,
                full_cell: true,
                group_len: 1,
            }],
        };
        let mut runs = Vec::new();
        let mut parent = Vec::new();
        let mut row_offsets = Vec::new();
        let mut prev_runs = Vec::new();
        let mut curr_runs = Vec::new();
        let mut active_cells = Vec::new();
        let mut scratch = TraceLabeledRowrunBandRestoreScratch;

        let report = TraceLabeledRowrunBandRestorer::default().restore(
            TraceLabeledRowrunBandRestoreArgs {
                band,
                runs: &mut runs,
                parent: &mut parent,
                row_offsets: &mut row_offsets,
                prev_runs: &mut prev_runs,
                curr_runs: &mut curr_runs,
                active_cells: &mut active_cells,
            },
            &mut scratch,
        );

        assert_eq!(report.run_count, 1);
        assert_eq!(report.label_count, 1);
        assert_eq!(report.active_cell_count, 1);
        assert_eq!(runs[0].y, 2);
        assert_eq!(parent, [0]);
        assert_eq!(row_offsets, [0, 1]);
        assert_eq!(prev_runs.len(), 1);
        assert!(curr_runs.is_empty());
        assert_eq!(active_cells[0].index, 9);
    }
}
