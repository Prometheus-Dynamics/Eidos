use crate::run_label::{
    ComponentRunSpanEntry, ComponentRunSpanFromEntry, ComponentRunSpanMutEntry,
    TraceComponentRunRootRelabelBoundsCleanArgs, TraceComponentRunRootRelabelCleanArgs,
    TraceComponentRunRootRelabelCleanRelabeler, TraceComponentRunRootRelabelCleanScratch,
};
use crate::{
    BinaryRun, BinaryRunEntry, ByteMaskComponentPruneArgs, ByteMaskComponentPruneConfig,
    ByteMaskComponentPruneOp, ByteMaskComponentPruneReport, ByteMaskComponentPruneScratch,
    ByteMaskComponentPruner, ByteMaskHoleFill, ByteMaskHoleFillArgs, ByteMaskHoleFillReport,
    ByteMaskHoleFillScratch, ByteMaskRoiBounds, CompactRunImage, ComponentBoundsMergeCleanArgs,
    ComponentBoundsMergeCleanScratch, ComponentBoundsMergeCleaner, ComponentBoundsPrepareCleanArgs,
    ComponentBoundsPrepareCleaner, ComponentBoundsPrepareConfig, ComponentBoundsPrepareMode,
    ComponentBoundsPrepareScratch, ComponentRunEntryByteMaskMaterializeArgs,
    ComponentRunEntryByteMaskMaterializeConfig, ComponentRunEntryByteMaskMaterializeReport,
    ComponentRunEntryByteMaskMaterializeScratch, ComponentRunEntryByteMaskMaterializer,
    ComponentRunEntryRelabelBoundsCleanArgs, ComponentRunEntryRelabelBoundsCleanScratch,
    ComponentRunEntryRelabelBoundsCleaner, ComponentRunFilterConfig,
    ComponentRunMinAreaFilterConfig, ComponentTouchedRootListDrainArgs,
    ComponentTouchedRootListDrainScratch, ComponentTouchedRootListDrainer, EidosResult,
    PackedComponentRun, ThresholdActiveCell, TraceActiveCellByteMaskRunPublishArgs,
    TraceActiveCellByteMaskRunPublishScratch, TraceActiveCellByteMaskRunPublisher,
    TraceComponentRunCompactMaterializeArgs, TraceComponentRunCompactMaterializeCleanConfig,
    TraceComponentRunCompactMaterializeCleaner, TraceComponentRunCompactMaterializeScratch,
    TraceCountGridByteMaskMaterializeArgs, TraceCountGridByteMaskMaterializeConfig,
    TraceCountGridByteMaskMaterializeScratch, TraceCountGridByteMaskMaterializer,
    TraceCurrentByteMaskBackgroundInteriorFillArgs,
    TraceCurrentByteMaskBackgroundInteriorFillConfig,
    TraceCurrentByteMaskBackgroundInteriorFillScratch,
    TraceCurrentByteMaskBackgroundInteriorFiller,
    TraceCurrentByteMaskBorderBackgroundInteriorFillArgs,
    TraceCurrentByteMaskBorderBackgroundInteriorFillConfig,
    TraceCurrentByteMaskBorderBackgroundInteriorFillScratch,
    TraceCurrentByteMaskBorderBackgroundInteriorFiller,
    TraceCurrentByteMaskComponentFilterMaterializeArgs,
    TraceCurrentByteMaskComponentFilterMaterializeScratch,
    TraceCurrentByteMaskComponentFilterMaterializer,
    TraceCurrentByteMaskForegroundComponentsPublishArgs,
    TraceCurrentByteMaskForegroundComponentsPublishConfig,
    TraceCurrentByteMaskForegroundComponentsPublishScratch,
    TraceCurrentByteMaskForegroundComponentsPublisher, TraceCurrentByteMaskGapClosePublishArgs,
    TraceCurrentByteMaskGapClosePublishConfig, TraceCurrentByteMaskGapClosePublishScratch,
    TraceCurrentByteMaskGapClosePublisher, TraceCurrentByteMaskOpen3ForegroundPublishArgs,
    TraceCurrentByteMaskOpen3ForegroundPublishConfig,
    TraceCurrentByteMaskOpen3ForegroundPublishScratch,
    TraceCurrentByteMaskOpen3ForegroundPublisher, TraceCurrentByteMaskRoiGapClosePublishArgs,
    TraceCurrentByteMaskRoiGapClosePublishConfig, TraceCurrentByteMaskRoiGapClosePublishScratch,
    TraceCurrentByteMaskRoiGapClosePublisher, TraceCurrentByteMaskRoiRunPublishArgs,
    TraceCurrentByteMaskRoiRunPublishScratch, TraceCurrentByteMaskRoiRunPublisher,
    TraceCurrentByteMaskRunComponentsPublishArgs, TraceCurrentByteMaskRunComponentsPublishConfig,
    TraceCurrentByteMaskRunComponentsPublishScratch, TraceCurrentByteMaskRunComponentsPublisher,
    TraceCurrentByteMaskRunPublishArgs, TraceCurrentByteMaskRunPublishScratch,
    TraceCurrentByteMaskRunPublisher, TraceCurrentComponentRunFullLabelArgs,
    TraceCurrentComponentRunFullLabelConfig, TraceCurrentComponentRunFullLabelReport,
    TraceCurrentComponentRunFullLabelScratch, TraceCurrentComponentRunFullLabeler,
    TraceCurrentForegroundRunInteriorFillArgs, TraceCurrentForegroundRunInteriorFillConfig,
    TraceCurrentForegroundRunInteriorFillScratch, TraceCurrentForegroundRunInteriorFiller,
    TraceDualGridCachedThresholdCountEmitArgs, TraceDualGridCachedThresholdCountEmitConfig,
    TraceDualGridCachedThresholdCountEmitScratch, TraceDualGridCachedThresholdCountEmitter,
    TraceDualGridCachedThresholdCountMaskEmitArgs, TraceDualGridCachedThresholdCountMaskEmitConfig,
    TraceDualGridCachedThresholdCountMaskEmitScratch, TraceDualGridCachedThresholdCountMaskEmitter,
    TraceDualGridCachedThresholdMaskEmitArgs, TraceDualGridCachedThresholdMaskEmitConfig,
    TraceDualGridCachedThresholdMaskEmitScratch, TraceDualGridCachedThresholdMaskEmitter,
    TraceDualGridCachedThresholdRunPublishArgs, TraceDualGridCachedThresholdRunPublishConfig,
    TraceDualGridCachedThresholdRunPublishScratch, TraceDualGridCachedThresholdRunPublisher,
    TraceDualGridDirectCellGate, TraceDualGridDirectCellGateArgs,
    TraceDualGridDirectCellGateReport, TraceDualGridDirectCellGateScratch,
    TraceDualGridRoiCellThresholdRunPublishArgs, TraceDualGridRoiCellThresholdRunPublishConfig,
    TraceDualGridRoiCellThresholdRunPublishReport, TraceDualGridRoiCellThresholdRunPublishScratch,
    TraceDualGridRoiCellThresholdRunPublisher, TraceDualGridThresholdFullLabelArgs,
    TraceDualGridThresholdFullLabelConfig, TraceDualGridThresholdFullLabelReport,
    TraceDualGridThresholdFullLabelScratch, TraceDualGridThresholdFullLabeler,
    TraceDualGridThresholdRunPublishArgs, TraceDualGridThresholdRunPublishConfig,
    TraceDualGridThresholdRunPublishReport, TraceDualGridThresholdRunPublishScratch,
    TraceDualGridThresholdRunPublisher, TraceDualGridThresholdTwoBandRunPublishArgs,
    TraceDualGridThresholdTwoBandRunPublishConfig, TraceDualGridThresholdTwoBandRunPublishReport,
    TraceDualGridThresholdTwoBandRunPublishScratch, TraceDualGridThresholdTwoBandRunPublisher,
    TraceFastCellGridMaskBuildPublishArgs, TraceFastCellGridMaskBuildPublishConfig,
    TraceFastCellGridMaskBuildPublishScratch, TraceFastCellGridMaskBuildPublisher,
    TraceForegroundRunGapCloseArgs, TraceForegroundRunGapCloseConfig,
    TraceForegroundRunGapCloseScratch, TraceForegroundRunGapCloser,
    TraceMaskCachedEditPlanApplyCleanArgs, TraceMaskCachedEditPlanApplyCleanScratch,
    TraceMaskCachedEditPlanApplyCleaner, TraceMaskCachedEditPreset,
    TraceMaskCachedEditPresetApplier, TraceMaskCachedEditPresetArgs,
    TraceMaskCachedEditPresetCleanArgs, TraceMaskCachedEditPresetCleanConfig,
    TraceMaskCachedEditPresetCleanScratch, TraceMaskCachedEditPresetCleaner,
    TraceMaskCachedEditPresetConfig, TraceMaskCachedEditPresetScratch, TraceMaskCleanupMode,
    TraceMaskFillRunOpen3FilterPlan, TraceMaskOpen3RunFilterKind, TraceMaskOpen3RunFilterPlan,
    TraceMaskPresetFillKind, TraceMaskPresetFillPlan, TraceMaskPresetRunFilterPlan,
    TraceRegularGridCachedThresholdMaskEmitArgs, TraceRegularGridCachedThresholdMaskEmitConfig,
    TraceRegularGridCachedThresholdMaskEmitScratch, TraceRegularGridCachedThresholdMaskEmitter,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::HalfOpenBoxU;

#[derive(Debug)]
pub struct TraceByteMaskCleanupArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceByteMaskCleanupOp {
    FillEnclosedHoles,
    PruneComponents(ByteMaskComponentPruneOp),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskCleanupConfig {
    pub op: TraceByteMaskCleanupOp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskCleanupReport {
    pub mask_pixels: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskCleanupScratch {
    pub hole_fill: ByteMaskHoleFillScratch,
    pub component_prune: ByteMaskComponentPruneScratch,
}

pub struct TraceByteMaskCleaner {
    config: TraceByteMaskCleanupConfig,
}

pub type TraceByteMaskCleanupCleanArgs<'a> = TraceByteMaskCleanupArgs<'a>;
pub type TraceByteMaskCleanupCleanConfig = TraceByteMaskCleanupConfig;
pub type TraceByteMaskCleanupCleanReport = TraceByteMaskCleanupReport;
pub type TraceByteMaskCleanupCleanScratch = TraceByteMaskCleanupScratch;

pub struct TraceByteMaskCleanupCleaner {
    config: TraceByteMaskCleanupCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskFillOpen3CleanArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillOpen3CleanConfig {
    pub min_area: usize,
}

impl Default for TraceByteMaskFillOpen3CleanConfig {
    fn default() -> Self {
        Self { min_area: 16 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillOpen3CleanReport {
    pub mask_pixels: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillOpen3CleanScratch {
    cleanup: TraceByteMaskCleanupScratch,
    open3: TraceMaskCachedEditPresetScratch,
}

pub struct TraceByteMaskFillOpen3Cleaner {
    config: TraceByteMaskFillOpen3CleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskOpen3PruneCleanArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskOpen3PruneCleanConfig {
    pub prune_op: ByteMaskComponentPruneOp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskOpen3PruneCleanReport {
    pub mask_pixels: usize,
    pub open3_mask_pixels: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskOpen3PruneCleanScratch {
    open3: TraceMaskCachedEditPresetScratch,
    cleanup: TraceByteMaskCleanupScratch,
}

pub struct TraceByteMaskOpen3PruneCleaner {
    config: TraceByteMaskOpen3PruneCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskFillRunOpen3CleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3CleanConfig {
    pub min_area: usize,
}

impl Default for TraceByteMaskFillRunOpen3CleanConfig {
    fn default() -> Self {
        Self { min_area: 16 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3CleanReport {
    pub mask_pixels: usize,
    pub fill_run_count: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3CleanScratch<R> {
    fill: TraceCurrentByteMaskBackgroundInteriorFillScratch<R>,
    filter: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
    open3: TraceMaskCachedEditPresetScratch,
}

impl<R> Default for TraceByteMaskFillRunOpen3CleanScratch<R> {
    fn default() -> Self {
        Self {
            fill: TraceCurrentByteMaskBackgroundInteriorFillScratch::default(),
            filter: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
            open3: TraceMaskCachedEditPresetScratch::default(),
        }
    }
}

pub struct TraceByteMaskFillRunOpen3Cleaner {
    config: TraceByteMaskFillRunOpen3CleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskFillRunFilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunFilterCleanConfig {
    pub filter: ComponentRunFilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillRunFilterCleanReport {
    pub mask_pixels: usize,
    pub fill_run_count: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunFilterCleanScratch<R> {
    fill: TraceCurrentByteMaskBackgroundInteriorFillScratch<R>,
    filter: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
}

impl<R> Default for TraceByteMaskFillRunFilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            fill: TraceCurrentByteMaskBackgroundInteriorFillScratch::default(),
            filter: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
        }
    }
}

pub struct TraceByteMaskFillRunFilterCleaner {
    config: TraceByteMaskFillRunFilterCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskRunFilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunFilterCleanConfig {
    pub filter: ComponentRunFilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskRunFilterCleanReport {
    pub mask_pixels: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunFilterCleanScratch<R> {
    filter: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
}

impl<R> Default for TraceByteMaskRunFilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            filter: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
        }
    }
}

pub struct TraceByteMaskRunFilterCleaner {
    config: TraceByteMaskRunFilterCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskForegroundComponentsCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub published_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskForegroundComponentsCleanConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskForegroundComponentsCleanReport {
    pub label_count: usize,
    pub source_run_count: usize,
    pub mask_pixels: usize,
    pub active_components: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskForegroundComponentsCleanScratch<R> {
    publish: TraceCurrentByteMaskForegroundComponentsPublishScratch<R>,
}

impl<R> Default for TraceByteMaskForegroundComponentsCleanScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceCurrentByteMaskForegroundComponentsPublishScratch::default(),
        }
    }
}

pub struct TraceByteMaskForegroundComponentsCleaner {
    config: TraceByteMaskForegroundComponentsCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskPresetRunFilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetRunFilterCleanConfig {
    pub first_preset: TraceMaskCachedEditPreset,
    pub second_preset: Option<TraceMaskCachedEditPreset>,
    pub filter: ComponentRunFilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetRunFilterCleanReport {
    pub mask_pixels: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
    pub edit_steps_applied: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetRunFilterCleanScratch<R> {
    first_preset: TraceMaskCachedEditPresetScratch,
    second_preset: TraceMaskCachedEditPresetScratch,
    filter: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
}

impl<R> Default for TraceByteMaskPresetRunFilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            first_preset: TraceMaskCachedEditPresetScratch::default(),
            second_preset: TraceMaskCachedEditPresetScratch::default(),
            filter: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
        }
    }
}

pub struct TraceByteMaskPresetRunFilterCleaner {
    config: TraceByteMaskPresetRunFilterCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskPresetRunFilterPlanCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub plan: TraceMaskPresetRunFilterPlan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetRunFilterPlanCleanConfig;

pub type TraceByteMaskPresetRunFilterPlanCleanReport = TraceByteMaskPresetRunFilterCleanReport;
pub type TraceByteMaskPresetRunFilterPlanCleanScratch<R> =
    TraceByteMaskPresetRunFilterCleanScratch<R>;

pub struct TraceByteMaskPresetRunFilterPlanCleaner {
    config: TraceByteMaskPresetRunFilterPlanCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskFillRunOpen3FilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3FilterCleanConfig {
    pub min_area: usize,
    pub filter: ComponentRunFilterConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskFillRunOpen3FilterPlanCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub plan: TraceMaskFillRunOpen3FilterPlan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3FilterPlanCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3FilterCleanReport {
    pub mask_pixels: usize,
    pub open3_mask_pixels: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunOpen3FilterCleanScratch<R> {
    fill_open3: TraceByteMaskFillRunOpen3CleanScratch<R>,
    filter: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
}

impl<R> Default for TraceByteMaskFillRunOpen3FilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            fill_open3: TraceByteMaskFillRunOpen3CleanScratch::default(),
            filter: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
        }
    }
}

pub struct TraceByteMaskFillRunOpen3FilterCleaner {
    config: TraceByteMaskFillRunOpen3FilterCleanConfig,
}

pub type TraceByteMaskFillRunOpen3FilterPlanCleanReport =
    TraceByteMaskFillRunOpen3FilterCleanReport;
pub type TraceByteMaskFillRunOpen3FilterPlanCleanScratch<R> =
    TraceByteMaskFillRunOpen3FilterCleanScratch<R>;

pub struct TraceByteMaskFillRunOpen3FilterPlanCleaner {
    config: TraceByteMaskFillRunOpen3FilterPlanCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskRunOpen3CleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub published_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskRunOpen3CleanConfig {
    pub materialize_mask: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskRunOpen3CleanReport {
    pub mask_pixels: usize,
    pub mask_ready: bool,
    pub run_count: usize,
    pub active_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunOpen3CleanScratch<R> {
    open3: TraceCurrentByteMaskOpen3ForegroundPublishScratch<R>,
}

impl<R> Default for TraceByteMaskRunOpen3CleanScratch<R> {
    fn default() -> Self {
        Self {
            open3: TraceCurrentByteMaskOpen3ForegroundPublishScratch::default(),
        }
    }
}

pub struct TraceByteMaskRunOpen3Cleaner {
    config: TraceByteMaskRunOpen3CleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskRunOpen3FilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunOpen3FilterCleanConfig {
    pub filter: ComponentRunFilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskRunOpen3FilterCleanReport {
    pub mask_pixels: usize,
    pub open3_mask_pixels: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunOpen3FilterCleanScratch<R> {
    open3: TraceCurrentByteMaskOpen3ForegroundPublishScratch<R>,
    filter: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
}

impl<R> Default for TraceByteMaskRunOpen3FilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            open3: TraceCurrentByteMaskOpen3ForegroundPublishScratch::default(),
            filter: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
        }
    }
}

pub struct TraceByteMaskRunOpen3FilterCleaner {
    config: TraceByteMaskRunOpen3FilterCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskOpen3RunFilterPlanCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub plan: TraceMaskOpen3RunFilterPlan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskOpen3RunFilterPlanCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskOpen3RunFilterPlanCleanReport {
    pub mask_pixels: usize,
    pub open3_mask_pixels: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
    pub edit_steps_applied: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskOpen3RunFilterPlanCleanScratch<R> {
    preset_run_filter: TraceByteMaskPresetRunFilterPlanCleanScratch<R>,
    run_open3_filter: TraceByteMaskRunOpen3FilterCleanScratch<R>,
}

impl<R> Default for TraceByteMaskOpen3RunFilterPlanCleanScratch<R> {
    fn default() -> Self {
        Self {
            preset_run_filter: TraceByteMaskPresetRunFilterPlanCleanScratch::default(),
            run_open3_filter: TraceByteMaskRunOpen3FilterCleanScratch::default(),
        }
    }
}

pub struct TraceByteMaskOpen3RunFilterPlanCleaner {
    config: TraceByteMaskOpen3RunFilterPlanCleanConfig,
}

#[derive(Debug)]
pub struct TraceMaskCleanupApplyCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub work_a: &'a mut Vec<u8>,
    pub work_b: &'a mut Vec<u8>,
    pub work_c: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub mode: TraceMaskCleanupMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCleanupApplyCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskCleanupApplyCleanReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceMaskCleanupApplyCleanScratch<R> {
    cleanup: TraceByteMaskCleanupCleanScratch,
    fill_open3: TraceByteMaskFillOpen3CleanScratch,
    open3_prune: TraceByteMaskOpen3PruneCleanScratch,
    fillrun_open3: TraceByteMaskFillRunOpen3CleanScratch<R>,
    fillrun_filter: TraceByteMaskFillRunFilterCleanScratch<R>,
    fillrun_double_filter: TraceByteMaskFillRunDoubleFilterCleanScratch<R>,
    border_background_fill: TraceByteMaskBorderBackgroundFillCleanScratch<R>,
    background_fill: TraceByteMaskBackgroundFillCleanScratch<R>,
    preset_fill_plan: TraceByteMaskPresetFillPlanCleanScratch<R>,
    preset_run_filter_plan: TraceByteMaskPresetRunFilterPlanCleanScratch<R>,
    cached_edit_plan: TraceMaskCachedEditPlanApplyCleanScratch,
    cached_edit_preset: TraceMaskCachedEditPresetCleanScratch,
    open3_run_filter_plan: TraceByteMaskOpen3RunFilterPlanCleanScratch<R>,
    fillrun_open3_filter_plan: TraceByteMaskFillRunOpen3FilterPlanCleanScratch<R>,
    gap_fill: TraceByteMaskGapFillCleanScratch<R>,
    roi_gap_fill: TraceByteMaskRoiGapFillCleanScratch<R>,
    run_open3: TraceByteMaskRunOpen3CleanScratch<R>,
}

impl<R> Default for TraceMaskCleanupApplyCleanScratch<R> {
    fn default() -> Self {
        Self {
            cleanup: TraceByteMaskCleanupCleanScratch::default(),
            fill_open3: TraceByteMaskFillOpen3CleanScratch::default(),
            open3_prune: TraceByteMaskOpen3PruneCleanScratch::default(),
            fillrun_open3: TraceByteMaskFillRunOpen3CleanScratch::default(),
            fillrun_filter: TraceByteMaskFillRunFilterCleanScratch::default(),
            fillrun_double_filter: TraceByteMaskFillRunDoubleFilterCleanScratch::default(),
            border_background_fill: TraceByteMaskBorderBackgroundFillCleanScratch::default(),
            background_fill: TraceByteMaskBackgroundFillCleanScratch::default(),
            preset_fill_plan: TraceByteMaskPresetFillPlanCleanScratch::default(),
            preset_run_filter_plan: TraceByteMaskPresetRunFilterPlanCleanScratch::default(),
            cached_edit_plan: TraceMaskCachedEditPlanApplyCleanScratch::default(),
            cached_edit_preset: TraceMaskCachedEditPresetCleanScratch::default(),
            open3_run_filter_plan: TraceByteMaskOpen3RunFilterPlanCleanScratch::default(),
            fillrun_open3_filter_plan: TraceByteMaskFillRunOpen3FilterPlanCleanScratch::default(),
            gap_fill: TraceByteMaskGapFillCleanScratch::default(),
            roi_gap_fill: TraceByteMaskRoiGapFillCleanScratch::default(),
            run_open3: TraceByteMaskRunOpen3CleanScratch::default(),
        }
    }
}

pub struct TraceMaskCleanupApplyCleaner {
    config: TraceMaskCleanupApplyCleanConfig,
}

#[derive(Debug)]
pub struct TraceMaskComponentCleanupApplyCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub work_a: &'a mut Vec<u8>,
    pub work_b: &'a mut Vec<u8>,
    pub work_c: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub mode: TraceMaskCleanupMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskComponentCleanupApplyCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceMaskComponentCleanupApplyCleanReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceMaskComponentCleanupApplyCleanScratch<R> {
    foreground_components: TraceByteMaskForegroundComponentsCleanScratch<R>,
    run_open3: TraceByteMaskRunOpen3CleanScratch<R>,
    cleanup: TraceMaskCleanupApplyCleanScratch<R>,
}

impl<R> Default for TraceMaskComponentCleanupApplyCleanScratch<R> {
    fn default() -> Self {
        Self {
            foreground_components: TraceByteMaskForegroundComponentsCleanScratch::default(),
            run_open3: TraceByteMaskRunOpen3CleanScratch::default(),
            cleanup: TraceMaskCleanupApplyCleanScratch::default(),
        }
    }
}

pub struct TraceMaskComponentCleanupApplyCleaner {
    config: TraceMaskComponentCleanupApplyCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskFillRunDoubleFilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunDoubleFilterCleanConfig {
    pub first_filter: ComponentRunFilterConfig,
    pub second_filter: ComponentRunFilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskFillRunDoubleFilterCleanReport {
    pub mask_pixels: usize,
    pub first_mask_pixels: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskFillRunDoubleFilterCleanScratch<R> {
    first: TraceByteMaskFillRunFilterCleanScratch<R>,
    second: TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
}

impl<R> Default for TraceByteMaskFillRunDoubleFilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            first: TraceByteMaskFillRunFilterCleanScratch::default(),
            second: TraceCurrentByteMaskComponentFilterMaterializeScratch::default(),
        }
    }
}

pub struct TraceByteMaskFillRunDoubleFilterCleaner {
    config: TraceByteMaskFillRunDoubleFilterCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskPresetFillRunFilterCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub active_labels_cache: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetFillRunFilterCleanConfig {
    pub preset: TraceMaskCachedEditPreset,
    pub filter: ComponentRunFilterConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetFillRunFilterCleanReport {
    pub mask_pixels: usize,
    pub preset_mask_pixels: usize,
    pub edit_steps_applied: usize,
    pub label_count: usize,
    pub kept_components: usize,
    pub pruned_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetFillRunFilterCleanScratch<R> {
    preset: TraceMaskCachedEditPresetScratch,
    fillrun_filter: TraceByteMaskFillRunFilterCleanScratch<R>,
}

impl<R> Default for TraceByteMaskPresetFillRunFilterCleanScratch<R> {
    fn default() -> Self {
        Self {
            preset: TraceMaskCachedEditPresetScratch::default(),
            fillrun_filter: TraceByteMaskFillRunFilterCleanScratch::default(),
        }
    }
}

pub struct TraceByteMaskPresetFillRunFilterCleaner {
    config: TraceByteMaskPresetFillRunFilterCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskPresetBackgroundFillCleanArgs<'a, R, Run> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<Run>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetBackgroundFillCleanConfig {
    pub preset: TraceMaskCachedEditPreset,
    pub filter: Option<ComponentRunFilterConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetBackgroundFillCleanReport {
    pub mask_pixels: usize,
    pub preset_mask_pixels: usize,
    pub fill_run_count: usize,
    pub edit_steps_applied: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetBackgroundFillCleanScratch<Run> {
    preset: TraceMaskCachedEditPresetScratch,
    fill: TraceCurrentByteMaskBackgroundInteriorFillScratch<Run>,
}

impl<Run> Default for TraceByteMaskPresetBackgroundFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            preset: TraceMaskCachedEditPresetScratch::default(),
            fill: TraceCurrentByteMaskBackgroundInteriorFillScratch::default(),
        }
    }
}

pub struct TraceByteMaskPresetBackgroundFillCleaner {
    config: TraceByteMaskPresetBackgroundFillCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskBackgroundFillCleanArgs<'a, Run> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<Run>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskBackgroundFillCleanConfig {
    pub filter: Option<ComponentRunFilterConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskBackgroundFillCleanReport {
    pub mask_pixels: usize,
    pub fill_run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskBackgroundFillCleanScratch<Run> {
    fill: TraceCurrentByteMaskBackgroundInteriorFillScratch<Run>,
}

impl<Run> Default for TraceByteMaskBackgroundFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            fill: TraceCurrentByteMaskBackgroundInteriorFillScratch::default(),
        }
    }
}

pub struct TraceByteMaskBackgroundFillCleaner {
    config: TraceByteMaskBackgroundFillCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskBorderBackgroundFillCleanArgs<'a, Run, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<Run>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub border_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskBorderBackgroundFillCleanConfig {
    pub filter: Option<ComponentRunFilterConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskBorderBackgroundFillCleanReport {
    pub mask_pixels: usize,
    pub background_labels: usize,
    pub border_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskBorderBackgroundFillCleanScratch<Run> {
    fill: TraceCurrentByteMaskBorderBackgroundInteriorFillScratch<Run>,
}

impl<Run> Default for TraceByteMaskBorderBackgroundFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            fill: TraceCurrentByteMaskBorderBackgroundInteriorFillScratch::default(),
        }
    }
}

pub struct TraceByteMaskBorderBackgroundFillCleaner {
    config: TraceByteMaskBorderBackgroundFillCleanConfig,
}

#[derive(Debug)]
pub struct TraceForegroundRunFillCleanArgs<'a, Run> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<Run>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceForegroundRunFillCleanConfig {
    pub filter: Option<ComponentRunFilterConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceForegroundRunFillCleanReport {
    pub mask_pixels: usize,
    pub fill_run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunFillCleanScratch<Run> {
    fill: TraceCurrentForegroundRunInteriorFillScratch<Run>,
}

impl<Run> Default for TraceForegroundRunFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            fill: TraceCurrentForegroundRunInteriorFillScratch::default(),
        }
    }
}

pub struct TraceForegroundRunFillCleaner {
    config: TraceForegroundRunFillCleanConfig,
}

#[derive(Debug)]
pub struct TraceForegroundRunGapFillCleanArgs<'a, Run> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<Run>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceForegroundRunGapFillCompactMaterializeCleanArgs<'a, Run> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<Run>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub compact_runs: &'a mut Vec<BinaryRun>,
    pub dst: &'a mut CompactRunImage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunGapFillCleanConfig {
    pub max_gap: usize,
    pub filter: Option<ComponentRunFilterConfig>,
}

impl Default for TraceForegroundRunGapFillCleanConfig {
    fn default() -> Self {
        Self {
            max_gap: 1,
            filter: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunGapFillCompactMaterializeCleanConfig {
    pub gap_fill: TraceForegroundRunGapFillCleanConfig,
    pub materialize: TraceComponentRunCompactMaterializeCleanConfig,
}

impl Default for TraceForegroundRunGapFillCompactMaterializeCleanConfig {
    fn default() -> Self {
        Self {
            gap_fill: TraceForegroundRunGapFillCleanConfig::default(),
            materialize: TraceComponentRunCompactMaterializeCleanConfig {
                clamp_to_frame: true,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceForegroundRunGapFillCleanReport {
    pub mask_pixels: usize,
    pub gap_closed_runs: usize,
    pub fill_run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceForegroundRunGapFillCompactMaterializeCleanReport {
    pub mask_pixels: usize,
    pub gap_closed_runs: usize,
    pub fill_run_count: usize,
    pub compact_run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunGapFillCleanScratch<Run> {
    gap_close: TraceForegroundRunGapCloseScratch<Run>,
    fill: TraceForegroundRunFillCleanScratch<Run>,
}

impl<Run> Default for TraceForegroundRunGapFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            gap_close: TraceForegroundRunGapCloseScratch::default(),
            fill: TraceForegroundRunFillCleanScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunGapFillCompactMaterializeCleanScratch<Run> {
    gap_fill: TraceForegroundRunGapFillCleanScratch<Run>,
    materialize: TraceComponentRunCompactMaterializeScratch,
}

impl<Run> Default for TraceForegroundRunGapFillCompactMaterializeCleanScratch<Run> {
    fn default() -> Self {
        Self {
            gap_fill: TraceForegroundRunGapFillCleanScratch::default(),
            materialize: TraceComponentRunCompactMaterializeScratch,
        }
    }
}

pub struct TraceForegroundRunGapFillCleaner {
    config: TraceForegroundRunGapFillCleanConfig,
}

pub struct TraceForegroundRunGapFillCompactMaterializeCleaner {
    config: TraceForegroundRunGapFillCompactMaterializeCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskGapFillCleanArgs<'a, Run> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<Run>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceByteMaskRunPublishCleanArgs<'a, Run> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub runs_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceByteMaskRoiRunPublishCleanArgs<'a, Run, Roi> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceActiveCellByteMaskRunPublishCleanArgs<'a, Run> {
    pub mask: &'a [u8],
    pub active_cells: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdRunPublishCleanArgs<'a, Run> {
    pub gray: &'a [u8],
    pub mask: Option<&'a mut [u8]>,
    pub active_cells: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: Option<&'a [u8]>,
    pub cell_maxs: Option<&'a [u8]>,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: Option<&'a mut bool>,
    pub cached_mask_pixels: Option<&'a mut usize>,
    pub runs_ready: Option<&'a mut bool>,
    pub labels_ready: Option<&'a mut bool>,
    pub labels_rooted: Option<&'a mut bool>,
    pub bounds_ready: Option<&'a mut bool>,
    pub geom_ready: Option<&'a mut bool>,
    pub chains_ready: Option<&'a mut bool>,
    pub extrema_ready: Option<&'a mut bool>,
}

#[derive(Debug)]
pub struct TraceFastCellGridMaskBuildPublishCleanArgs<'a, Run> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_means: &'a mut Vec<u32>,
    pub tile_backgrounds: &'a mut Vec<u32>,
    pub tile_ranges: &'a mut Vec<u8>,
    pub tile_mins: &'a mut Vec<u8>,
    pub shifted_backgrounds: &'a mut Vec<u32>,
    pub shifted_ranges: &'a mut Vec<u8>,
    pub shifted_mins: &'a mut Vec<u8>,
    pub count_grid: &'a mut Vec<u8>,
    pub binary_runs: Option<&'a mut Vec<Run>>,
    pub row_offsets: Option<&'a mut Vec<usize>>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceFastCellGridPrepareCleanArgs<'a, Run> {
    pub count_grid: &'a mut Vec<u8>,
    pub binary_runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub component_runs_ready: Option<&'a mut bool>,
    pub component_labels_ready: Option<&'a mut bool>,
    pub component_labels_rooted: Option<&'a mut bool>,
    pub component_bounds_ready: Option<&'a mut bool>,
    pub component_geom_ready: Option<&'a mut bool>,
    pub component_chains_ready: Option<&'a mut bool>,
    pub component_extrema_ready: Option<&'a mut bool>,
}

#[derive(Debug)]
pub struct TraceCountGridByteMaskMaterializeCleanArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceByteMaskRunComponentsCleanArgs<'a, R, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdCountEmitCleanArgs<'a> {
    pub gray: &'a [u8],
    pub counts: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub component_runs_ready: Option<&'a mut bool>,
    pub component_labels_ready: Option<&'a mut bool>,
    pub component_labels_rooted: Option<&'a mut bool>,
    pub component_bounds_ready: Option<&'a mut bool>,
    pub component_geom_ready: Option<&'a mut bool>,
    pub component_chains_ready: Option<&'a mut bool>,
    pub component_extrema_ready: Option<&'a mut bool>,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdCountMaskEmitCleanArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceRegularGridCachedThresholdMaskEmitCleanArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdMaskEmitCleanArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Debug)]
pub struct TraceDualGridThresholdRunPublishCleanArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub active_cells_source: Option<&'a [u8]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub runs_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceDualGridThresholdTwoBandRunPublishCleanArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub split_y: usize,
    pub active_cells_source: Option<&'a [u8]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub spill_runs: &'a mut Vec<R>,
    pub spill_row_offsets: &'a mut Vec<usize>,
    pub spill_active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub runs_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceDualGridCachedRowrunPublishCleanArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub split_y: Option<usize>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub spill_runs: &'a mut Vec<R>,
    pub spill_row_offsets: &'a mut Vec<usize>,
    pub spill_active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub runs_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceDualGridThresholdFullLabelCleanArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub active_cells: Option<&'a [u8]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
    pub runs_ready: &'a mut bool,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: Option<&'a mut bool>,
    pub chains_ready: Option<&'a mut bool>,
    pub extrema_ready: Option<&'a mut bool>,
}

#[derive(Debug)]
pub struct TraceDualGridRoiCellThresholdRunPublishCleanArgs<'a, Run, Roi> {
    pub gray: &'a [u8],
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cached_mask_pixels: &'a mut usize,
    pub runs_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceDualGridCachedRoiRowrunPublishCleanArgs<'a, Run, Roi> {
    pub gray: &'a [u8],
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cached_mask_pixels: &'a mut usize,
    pub runs_ready: &'a mut bool,
}

pub struct TraceDualGridCachedRoiRowrunLabelCleanArgs<'a, Run, RowRun, Roi> {
    pub gray: &'a [u8],
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub cached_mask_pixels: &'a mut usize,
    pub mask_ready: &'a mut bool,
    pub runs_ready: &'a mut bool,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: &'a mut bool,
    pub chains_ready: &'a mut bool,
    pub extrema_ready: &'a mut bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunReadyStateCleanArgs {
    pub labels_rooted: bool,
    pub geom_ready: bool,
    pub chains_ready: bool,
    pub extrema_ready: bool,
    pub bounds_requested: bool,
    pub lean_bounds: bool,
    pub relabel_roots: bool,
    pub relabel_bounds: bool,
    pub post_compact: bool,
    pub prebuild_geom: bool,
    pub prebuild_chains: bool,
    pub prebuild_chain_extrema: bool,
}

#[derive(Debug)]
pub struct TraceCachedRowrunEmptyFrameResetCleanArgs<'a, R> {
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub runs_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceCachedRowrunReadyStateApplyCleanArgs<'a> {
    pub state: TraceCachedRowrunReadyStateCleanArgs,
    pub runs_ready: &'a mut bool,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: &'a mut bool,
    pub chains_ready: &'a mut bool,
    pub extrema_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceDualGridDirectCellGateCleanArgs<'a> {
    pub gray: &'a [u8],
    pub keep_cells: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Debug)]
pub struct TraceComponentRunEntryByteMaskMaterializeCleanArgs<'a, R, F> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub fallback_runs: &'a [F],
    pub width: usize,
    pub height: usize,
    pub active_labels: Option<&'a [u8]>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: Option<&'a mut usize>,
}

#[derive(Debug)]
pub struct TraceCurrentComponentRunFullLabelCleanArgs<'a, R, RowRun> {
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
}

#[derive(Debug)]
pub struct TraceByteMaskRoiGapFillCleanArgs<'a, Run, Roi> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<Run>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskGapFillCleanConfig {
    pub max_gap: usize,
    pub foreground_is_nonzero: bool,
    pub filter: Option<ComponentRunFilterConfig>,
}

impl Default for TraceByteMaskGapFillCleanConfig {
    fn default() -> Self {
        Self {
            max_gap: 1,
            foreground_is_nonzero: true,
            filter: None,
        }
    }
}

pub type TraceByteMaskRoiGapFillCleanConfig = TraceByteMaskGapFillCleanConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunPublishCleanConfig {
    pub foreground_is_nonzero: bool,
}

impl Default for TraceByteMaskRunPublishCleanConfig {
    fn default() -> Self {
        Self {
            foreground_is_nonzero: true,
        }
    }
}

pub type TraceByteMaskRoiRunPublishCleanConfig = TraceByteMaskRunPublishCleanConfig;
pub type TraceActiveCellByteMaskRunPublishCleanConfig = TraceByteMaskRunPublishCleanConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdRunPublishCleanConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub merge_gap: usize,
    pub clear_cache_before_publish: bool,
}

impl Default for TraceDualGridCachedThresholdRunPublishCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 8,
            threshold: 5,
            min_range: 1,
            merge_gap: 0,
            clear_cache_before_publish: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceFastCellGridMaskBuildPublishCleanConfig {
    pub mask_tile: usize,
    pub count_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub background_radius: usize,
    pub clear_cache_before_publish: bool,
    pub update_cached_mask_pixels: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridPrepareCleanConfig;

pub type TraceCountGridByteMaskMaterializeCleanConfig = TraceCountGridByteMaskMaterializeConfig;

pub type TraceByteMaskRunComponentsCleanConfig = TraceCurrentByteMaskRunComponentsPublishConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountEmitCleanConfig {
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

impl Default for TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 8,
            count_tile_size: 16,
            threshold: 5,
            min_range: 1,
            parallel: false,
            parallel_min_pixels: usize::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceRegularGridCachedThresholdMaskEmitCleanConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

impl Default for TraceRegularGridCachedThresholdMaskEmitCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 8,
            threshold: 5,
            min_range: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdMaskEmitCleanConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

impl Default for TraceDualGridCachedThresholdMaskEmitCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 8,
            threshold: 5,
            min_range: 1,
            parallel: false,
            parallel_min_pixels: usize::MAX,
        }
    }
}

pub type TraceDualGridThresholdRunPublishCleanConfig = TraceDualGridThresholdRunPublishConfig;
pub type TraceDualGridThresholdTwoBandRunPublishCleanConfig =
    TraceDualGridThresholdTwoBandRunPublishConfig;
pub type TraceDualGridThresholdFullLabelCleanConfig = TraceDualGridThresholdFullLabelConfig;
pub type TraceDualGridRoiCellThresholdRunPublishCleanConfig =
    TraceDualGridRoiCellThresholdRunPublishConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectRunCleanParams {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub merge_gap: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub count_pixels: bool,
}

impl TraceDualGridDirectRunCleanParams {
    pub fn rowrun_config(self) -> TraceDualGridThresholdRunPublishCleanConfig {
        TraceDualGridThresholdRunPublishCleanConfig {
            tile_size: self.tile_size,
            threshold: self.threshold,
            min_range: self.min_range,
            merge_gap: self.merge_gap,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
            count_pixels: self.count_pixels,
        }
    }

    pub fn full_label_config(self) -> TraceDualGridThresholdFullLabelCleanConfig {
        self.rowrun_config().full_label_config()
    }

    pub fn roi_cell_config(self) -> TraceDualGridRoiCellThresholdRunPublishCleanConfig {
        self.rowrun_config().roi_cell_config()
    }

    pub fn count_emit_config(
        self,
        count_tile_size: usize,
    ) -> TraceDualGridCachedThresholdCountEmitCleanConfig {
        TraceDualGridCachedThresholdCountEmitCleanConfig {
            tile_size: self.tile_size,
            count_tile_size,
            threshold: self.threshold,
            min_range: self.min_range,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
        }
    }
}

pub struct TraceCachedGridRowrunEmitCleanArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
    pub active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub spill_runs: &'a mut Vec<R>,
    pub spill_row_offsets: &'a mut Vec<usize>,
    pub spill_active_cells: &'a mut Vec<ThresholdActiveCell>,
    pub runs_ready: &'a mut bool,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: Option<&'a mut bool>,
    pub chains_ready: Option<&'a mut bool>,
    pub extrema_ready: Option<&'a mut bool>,
}

pub struct TraceFullLabelRootRelabelCleanArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
    pub packed_runs: Option<&'a mut Vec<PackedComponentRun>>,
    pub runs_ready: &'a mut bool,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: Option<&'a mut bool>,
    pub chains_ready: Option<&'a mut bool>,
    pub extrema_ready: Option<&'a mut bool>,
}

pub struct TraceTwoRangeFastBoundsRelabelCleanArgs<'a, R> {
    pub runs: &'a mut [R],
    pub top_run_len: usize,
    pub top_label_len: usize,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_touched_roots: &'a mut Vec<usize>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_touched_roots: &'a mut Vec<usize>,
}

pub struct TraceTwoRangeFastBoundsRelabelBottomDrainCleanArgs<'a, R> {
    pub runs: &'a mut [R],
    pub top_run_len: usize,
    pub top_label_len: usize,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_touched_roots: &'a mut Vec<usize>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedGridRowrunEmitCleanConfig {
    pub threshold: TraceDualGridDirectRunCleanParams,
    pub parallel_direct: bool,
    pub label_direct: bool,
    pub bound_direct: bool,
    pub parallel_min_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceFullLabelRootRelabelCleanConfig {
    pub threshold: TraceDualGridDirectRunCleanParams,
    pub build_bounds: bool,
    pub relabel_roots: bool,
    pub relabel_bounds: bool,
    pub post_compact: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRelabelCleanConfig {
    pub skip_bottom_bounds_prefill: bool,
}

pub type TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig =
    TraceTwoRangeFastBoundsRelabelCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedGridRowrunEmitCleanReport {
    pub handled: bool,
    pub mask_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceFullLabelRootRelabelCleanReport {
    pub mask_pixels: usize,
    pub relabeled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRelabelCleanReport {
    pub top_run_count: usize,
    pub bottom_run_count: usize,
    pub touched_root_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRelabelBottomDrainCleanReport {
    pub relabel: TraceTwoRangeFastBoundsRelabelCleanReport,
    pub bottom_touched_root_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCachedGridRowrunEmitCleanScratch<R> {
    full_label: TraceDualGridThresholdFullLabelCleanScratch<R>,
    rowrun: TraceDualGridCachedRowrunPublishCleanScratch<R>,
}

impl<R> Default for TraceCachedGridRowrunEmitCleanScratch<R> {
    fn default() -> Self {
        Self {
            full_label: TraceDualGridThresholdFullLabelCleanScratch::default(),
            rowrun: TraceDualGridCachedRowrunPublishCleanScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceFullLabelRootRelabelCleanScratch<R> {
    full_label: TraceDualGridThresholdFullLabelCleanScratch<R>,
    root_relabel: TraceComponentRunRootRelabelCleanScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRelabelCleanScratch {
    top_relabel: ComponentRunEntryRelabelBoundsCleanScratch,
    bottom_relabel: ComponentRunEntryRelabelBoundsCleanScratch,
    bounds_merge: ComponentBoundsMergeCleanScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRelabelBottomDrainCleanScratch {
    drain: ComponentTouchedRootListDrainScratch,
    relabel: TraceTwoRangeFastBoundsRelabelCleanScratch,
}

impl<R> Default for TraceFullLabelRootRelabelCleanScratch<R> {
    fn default() -> Self {
        Self {
            full_label: TraceDualGridThresholdFullLabelCleanScratch::default(),
            root_relabel: TraceComponentRunRootRelabelCleanScratch::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedRowrunPublishCleanConfig {
    pub threshold: TraceDualGridThresholdRunPublishCleanConfig,
}

pub type TraceDualGridCachedRoiRowrunPublishCleanConfig =
    TraceDualGridRoiCellThresholdRunPublishCleanConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedRoiRowrunLabelCleanConfig {
    pub publish: TraceDualGridCachedRoiRowrunPublishCleanConfig,
    pub label_runs: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunReadyStateCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunEmptyFrameResetCleanConfig;

pub type TraceComponentRunEntryByteMaskMaterializeCleanConfig =
    ComponentRunEntryByteMaskMaterializeConfig;
pub type TraceCurrentComponentRunFullLabelCleanConfig = TraceCurrentComponentRunFullLabelConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridDirectCellGateCleanConfig {
    pub min_box_area: usize,
    pub min_component_cells: usize,
    pub min_fill_x1000: usize,
    pub max_aspect_x100: usize,
    pub halo_cells: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
}

impl Default for TraceDualGridDirectCellGateCleanConfig {
    fn default() -> Self {
        Self {
            min_box_area: 700,
            min_component_cells: 0,
            min_fill_x1000: 0,
            max_aspect_x100: 0,
            halo_cells: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
        }
    }
}

impl Default for TraceDualGridCachedThresholdCountEmitCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 8,
            count_tile_size: 16,
            threshold: 5,
            min_range: 1,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
        }
    }
}

impl Default for TraceFastCellGridMaskBuildPublishCleanConfig {
    fn default() -> Self {
        Self {
            mask_tile: 32,
            count_tile: 8,
            threshold: 6,
            min_range: 12,
            background_radius: 1,
            clear_cache_before_publish: true,
            update_cached_mask_pixels: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskGapFillCleanReport {
    pub source_mask_pixels: usize,
    pub source_run_count: usize,
    pub gap_mask_pixels: usize,
    pub gap_run_count: usize,
    pub mask_pixels: usize,
    pub fill_run_count: usize,
}

pub type TraceByteMaskRoiGapFillCleanReport = TraceByteMaskGapFillCleanReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskRunPublishCleanReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub cache_hit: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskRoiRunPublishCleanReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

pub type TraceActiveCellByteMaskRunPublishCleanReport = TraceByteMaskRoiRunPublishCleanReport;
pub type TraceDualGridCachedThresholdRunPublishCleanReport = TraceByteMaskRoiRunPublishCleanReport;
pub type TraceFastCellGridMaskBuildPublishCleanReport =
    crate::TraceFastCellGridMaskBuildPublishReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridPrepareCleanReport;
pub type TraceCountGridByteMaskMaterializeCleanReport =
    crate::TraceCountGridByteMaskMaterializeReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountEmitCleanReport {
    pub mask_pixels: usize,
    pub count_cols: usize,
    pub count_rows: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountMaskEmitCleanReport {
    pub mask_pixels: usize,
    pub count_cols: usize,
    pub count_rows: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceRegularGridCachedThresholdMaskEmitCleanReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdMaskEmitCleanReport {
    pub mask_pixels: usize,
}

pub type TraceDualGridThresholdRunPublishCleanReport = TraceDualGridThresholdRunPublishReport;
pub type TraceDualGridThresholdTwoBandRunPublishCleanReport =
    TraceDualGridThresholdTwoBandRunPublishReport;
pub type TraceDualGridThresholdFullLabelCleanReport = TraceDualGridThresholdFullLabelReport;
pub type TraceDualGridRoiCellThresholdRunPublishCleanReport =
    TraceDualGridRoiCellThresholdRunPublishReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedRowrunPublishCleanReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub two_band: bool,
}

pub type TraceDualGridCachedRoiRowrunPublishCleanReport =
    TraceDualGridRoiCellThresholdRunPublishCleanReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedRoiRowrunLabelCleanReport {
    pub publish: TraceDualGridCachedRoiRowrunPublishCleanReport,
    pub label: Option<TraceCurrentComponentRunFullLabelCleanReport>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunReadyStateCleanReport {
    pub runs_ready: bool,
    pub labels_ready: bool,
    pub labels_rooted: bool,
    pub bounds_ready: bool,
    pub geom_ready: bool,
    pub chains_ready: bool,
    pub extrema_ready: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunEmptyFrameResetCleanReport {
    pub height: usize,
    pub row_offsets_len: usize,
    pub cleared_runs: bool,
    pub runs_ready: bool,
}

pub type TraceDualGridDirectCellGateCleanReport = TraceDualGridDirectCellGateReport;

pub type TraceComponentRunEntryByteMaskMaterializeCleanReport =
    ComponentRunEntryByteMaskMaterializeReport;
pub type TraceCurrentComponentRunFullLabelCleanReport = TraceCurrentComponentRunFullLabelReport;

pub type TraceByteMaskRunComponentsCleanReport =
    crate::TraceCurrentByteMaskRunComponentsPublishReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskGapFillCleanScratch<Run> {
    gap_close: TraceCurrentByteMaskGapClosePublishScratch<Run>,
    fill: TraceForegroundRunFillCleanScratch<Run>,
}

impl<Run> Default for TraceByteMaskGapFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            gap_close: TraceCurrentByteMaskGapClosePublishScratch::default(),
            fill: TraceForegroundRunFillCleanScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRoiGapFillCleanScratch<Run> {
    gap_close: TraceCurrentByteMaskRoiGapClosePublishScratch<Run>,
    fill: TraceForegroundRunFillCleanScratch<Run>,
}

impl<Run> Default for TraceByteMaskRoiGapFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            gap_close: TraceCurrentByteMaskRoiGapClosePublishScratch::default(),
            fill: TraceForegroundRunFillCleanScratch::default(),
        }
    }
}

pub struct TraceByteMaskGapFillCleaner {
    config: TraceByteMaskGapFillCleanConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunPublishCleanScratch<Run> {
    publish: TraceCurrentByteMaskRunPublishScratch<Run>,
}

impl<Run> Default for TraceByteMaskRunPublishCleanScratch<Run> {
    fn default() -> Self {
        Self {
            publish: TraceCurrentByteMaskRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRoiRunPublishCleanScratch<Run> {
    publish: TraceCurrentByteMaskRoiRunPublishScratch<Run>,
}

impl<Run> Default for TraceByteMaskRoiRunPublishCleanScratch<Run> {
    fn default() -> Self {
        Self {
            publish: TraceCurrentByteMaskRoiRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceActiveCellByteMaskRunPublishCleanScratch<Run> {
    publish: TraceActiveCellByteMaskRunPublishScratch<Run>,
}

impl<Run> Default for TraceActiveCellByteMaskRunPublishCleanScratch<Run> {
    fn default() -> Self {
        Self {
            publish: TraceActiveCellByteMaskRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdRunPublishCleanScratch<Run> {
    publish: TraceDualGridCachedThresholdRunPublishScratch<Run>,
}

impl<Run> Default for TraceDualGridCachedThresholdRunPublishCleanScratch<Run> {
    fn default() -> Self {
        Self {
            publish: TraceDualGridCachedThresholdRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridMaskBuildPublishCleanScratch {
    build_publish: TraceFastCellGridMaskBuildPublishScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridPrepareCleanScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCountGridByteMaskMaterializeCleanScratch {
    materialize: TraceCountGridByteMaskMaterializeScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountEmitCleanScratch {
    emit: TraceDualGridCachedThresholdCountEmitScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountMaskEmitCleanScratch {
    emit: TraceDualGridCachedThresholdCountMaskEmitScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceRegularGridCachedThresholdMaskEmitCleanScratch {
    emit: TraceRegularGridCachedThresholdMaskEmitScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdMaskEmitCleanScratch {
    emit: TraceDualGridCachedThresholdMaskEmitScratch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridThresholdRunPublishCleanScratch<R> {
    publish: TraceDualGridThresholdRunPublishScratch<R>,
}

impl<R> Default for TraceDualGridThresholdRunPublishCleanScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceDualGridThresholdRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridThresholdTwoBandRunPublishCleanScratch<R> {
    publish: TraceDualGridThresholdTwoBandRunPublishScratch<R>,
}

impl<R> Default for TraceDualGridThresholdTwoBandRunPublishCleanScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceDualGridThresholdTwoBandRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedRowrunPublishCleanScratch<R> {
    single: TraceDualGridThresholdRunPublishCleanScratch<R>,
    two_band: TraceDualGridThresholdTwoBandRunPublishCleanScratch<R>,
}

impl<R> Default for TraceDualGridCachedRowrunPublishCleanScratch<R> {
    fn default() -> Self {
        Self {
            single: TraceDualGridThresholdRunPublishCleanScratch::default(),
            two_band: TraceDualGridThresholdTwoBandRunPublishCleanScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridThresholdFullLabelCleanScratch<R> {
    label: TraceDualGridThresholdFullLabelScratch<R>,
}

impl<R> Default for TraceDualGridThresholdFullLabelCleanScratch<R> {
    fn default() -> Self {
        Self {
            label: TraceDualGridThresholdFullLabelScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridRoiCellThresholdRunPublishCleanScratch<R> {
    publish: TraceDualGridRoiCellThresholdRunPublishScratch<R>,
}

impl<R> Default for TraceDualGridRoiCellThresholdRunPublishCleanScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceDualGridRoiCellThresholdRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedRoiRowrunPublishCleanScratch<R> {
    roi: TraceDualGridRoiCellThresholdRunPublishCleanScratch<R>,
}

impl<R> Default for TraceDualGridCachedRoiRowrunPublishCleanScratch<R> {
    fn default() -> Self {
        Self {
            roi: TraceDualGridRoiCellThresholdRunPublishCleanScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedRoiRowrunLabelCleanScratch<R> {
    publish: TraceDualGridCachedRoiRowrunPublishCleanScratch<R>,
    label: TraceCurrentComponentRunFullLabelCleanScratch<R>,
}

impl<R> Default for TraceDualGridCachedRoiRowrunLabelCleanScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceDualGridCachedRoiRowrunPublishCleanScratch::default(),
            label: TraceCurrentComponentRunFullLabelCleanScratch::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunReadyStateCleanScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCachedRowrunEmptyFrameResetCleanScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellGateCleanScratch {
    gate: TraceDualGridDirectCellGateScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunEntryByteMaskMaterializeCleanScratch {
    materialize: ComponentRunEntryByteMaskMaterializeScratch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentComponentRunFullLabelCleanScratch<R> {
    label: TraceCurrentComponentRunFullLabelScratch<R>,
}

impl<R> Default for TraceCurrentComponentRunFullLabelCleanScratch<R> {
    fn default() -> Self {
        Self {
            label: TraceCurrentComponentRunFullLabelScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunComponentsCleanScratch<Run> {
    publish: TraceCurrentByteMaskRunComponentsPublishScratch<Run>,
}

impl<Run> Default for TraceByteMaskRunComponentsCleanScratch<Run> {
    fn default() -> Self {
        Self {
            publish: TraceCurrentByteMaskRunComponentsPublishScratch::default(),
        }
    }
}

pub struct TraceByteMaskRunPublishCleaner {
    config: TraceByteMaskRunPublishCleanConfig,
}

pub struct TraceByteMaskRoiRunPublishCleaner {
    config: TraceByteMaskRoiRunPublishCleanConfig,
}

pub struct TraceActiveCellByteMaskRunPublishCleaner {
    config: TraceActiveCellByteMaskRunPublishCleanConfig,
}

pub struct TraceDualGridCachedThresholdRunPublishCleaner {
    config: TraceDualGridCachedThresholdRunPublishCleanConfig,
}

pub struct TraceFastCellGridMaskBuildPublishCleaner {
    config: TraceFastCellGridMaskBuildPublishCleanConfig,
}

#[derive(Clone, Debug, Default)]
pub struct TraceFastCellGridPrepareCleaner {
    config: TraceFastCellGridPrepareCleanConfig,
}

pub struct TraceCountGridByteMaskMaterializeCleaner {
    config: TraceCountGridByteMaskMaterializeCleanConfig,
}

pub struct TraceDualGridCachedThresholdCountEmitCleaner {
    config: TraceDualGridCachedThresholdCountEmitCleanConfig,
}

pub struct TraceDualGridCachedThresholdCountMaskEmitCleaner {
    config: TraceDualGridCachedThresholdCountMaskEmitCleanConfig,
}

pub struct TraceRegularGridCachedThresholdMaskEmitCleaner {
    config: TraceRegularGridCachedThresholdMaskEmitCleanConfig,
}

pub struct TraceDualGridCachedThresholdMaskEmitCleaner {
    config: TraceDualGridCachedThresholdMaskEmitCleanConfig,
}

pub struct TraceDualGridThresholdRunPublishCleaner {
    config: TraceDualGridThresholdRunPublishCleanConfig,
}

pub struct TraceDualGridThresholdTwoBandRunPublishCleaner {
    config: TraceDualGridThresholdTwoBandRunPublishCleanConfig,
}

pub struct TraceDualGridCachedRowrunPublishCleaner {
    config: TraceDualGridCachedRowrunPublishCleanConfig,
}

pub struct TraceCachedGridRowrunEmitCleaner {
    config: TraceCachedGridRowrunEmitCleanConfig,
}

pub struct TraceFullLabelRootRelabelCleaner {
    config: TraceFullLabelRootRelabelCleanConfig,
}

pub struct TraceTwoRangeFastBoundsRelabelCleaner {
    config: TraceTwoRangeFastBoundsRelabelCleanConfig,
}

pub struct TraceTwoRangeFastBoundsRelabelBottomDrainCleaner {
    config: TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig,
}

pub struct TraceDualGridThresholdFullLabelCleaner {
    config: TraceDualGridThresholdFullLabelCleanConfig,
}

pub struct TraceDualGridRoiCellThresholdRunPublishCleaner {
    config: TraceDualGridRoiCellThresholdRunPublishCleanConfig,
}

pub struct TraceDualGridCachedRoiRowrunPublishCleaner {
    config: TraceDualGridCachedRoiRowrunPublishCleanConfig,
}

pub struct TraceDualGridCachedRoiRowrunLabelCleaner {
    config: TraceDualGridCachedRoiRowrunLabelCleanConfig,
}

pub struct TraceCachedRowrunReadyStateCleaner {
    config: TraceCachedRowrunReadyStateCleanConfig,
}

pub struct TraceCachedRowrunEmptyFrameResetCleaner {
    config: TraceCachedRowrunEmptyFrameResetCleanConfig,
}

pub struct TraceDualGridDirectCellGateCleaner {
    config: TraceDualGridDirectCellGateCleanConfig,
}

pub struct TraceComponentRunEntryByteMaskMaterializeCleaner {
    config: TraceComponentRunEntryByteMaskMaterializeCleanConfig,
}

pub struct TraceCurrentComponentRunFullLabelCleaner {
    config: TraceCurrentComponentRunFullLabelCleanConfig,
}

pub struct TraceByteMaskRunComponentsCleaner {
    config: TraceByteMaskRunComponentsCleanConfig,
}

pub struct TraceByteMaskRoiGapFillCleaner {
    config: TraceByteMaskRoiGapFillCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskPresetBorderBackgroundFillCleanArgs<'a, R, Run, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<Run>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub border_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetBorderBackgroundFillCleanConfig {
    pub preset: TraceMaskCachedEditPreset,
    pub filter: Option<ComponentRunFilterConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetBorderBackgroundFillCleanReport {
    pub mask_pixels: usize,
    pub preset_mask_pixels: usize,
    pub background_labels: usize,
    pub border_components: usize,
    pub edit_steps_applied: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetBorderBackgroundFillCleanScratch<Run> {
    preset: TraceMaskCachedEditPresetScratch,
    fill: TraceCurrentByteMaskBorderBackgroundInteriorFillScratch<Run>,
}

impl<Run> Default for TraceByteMaskPresetBorderBackgroundFillCleanScratch<Run> {
    fn default() -> Self {
        Self {
            preset: TraceMaskCachedEditPresetScratch::default(),
            fill: TraceCurrentByteMaskBorderBackgroundInteriorFillScratch::default(),
        }
    }
}

pub struct TraceByteMaskPresetBorderBackgroundFillCleaner {
    config: TraceByteMaskPresetBorderBackgroundFillCleanConfig,
}

#[derive(Debug)]
pub struct TraceByteMaskPresetFillPlanCleanArgs<'a, R, Run, RowRun> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub filled_runs: &'a mut Vec<Run>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
    pub exterior_active: &'a mut Vec<u8>,
    pub border_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub plan: TraceMaskPresetFillPlan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetFillPlanCleanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPresetFillPlanCleanReport {
    pub mask_pixels: usize,
    pub preset_mask_pixels: usize,
    pub fill_run_count: usize,
    pub background_labels: usize,
    pub border_components: usize,
    pub edit_steps_applied: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskPresetFillPlanCleanScratch<Run> {
    background_fill: TraceByteMaskPresetBackgroundFillCleanScratch<Run>,
    border_background_fill: TraceByteMaskPresetBorderBackgroundFillCleanScratch<Run>,
}

impl<Run> Default for TraceByteMaskPresetFillPlanCleanScratch<Run> {
    fn default() -> Self {
        Self {
            background_fill: TraceByteMaskPresetBackgroundFillCleanScratch::default(),
            border_background_fill: TraceByteMaskPresetBorderBackgroundFillCleanScratch::default(),
        }
    }
}

pub struct TraceByteMaskPresetFillPlanCleaner {
    config: TraceByteMaskPresetFillPlanCleanConfig,
}

impl TraceByteMaskCleaner {
    pub fn new(config: TraceByteMaskCleanupConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskCleanupConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceByteMaskCleanupArgs<'_>,
        scratch: &mut TraceByteMaskCleanupScratch,
    ) -> EidosResult<TraceByteMaskCleanupReport> {
        match self.config.op {
            TraceByteMaskCleanupOp::FillEnclosedHoles => {
                let report = ByteMaskHoleFill::default().apply(
                    ByteMaskHoleFillArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.hole_fill,
                )?;
                Ok(report.into())
            }
            TraceByteMaskCleanupOp::PruneComponents(op) => {
                let report = ByteMaskComponentPruner::new(ByteMaskComponentPruneConfig { op })
                    .apply(
                        ByteMaskComponentPruneArgs {
                            mask: args.mask,
                            width: args.width,
                            height: args.height,
                        },
                        &mut scratch.component_prune,
                    )?;
                Ok(report.into())
            }
        }
    }
}

impl TraceByteMaskCleanupCleaner {
    pub fn new(config: TraceByteMaskCleanupCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskCleanupCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceByteMaskCleanupCleanArgs<'_>,
        scratch: &mut TraceByteMaskCleanupCleanScratch,
    ) -> EidosResult<TraceByteMaskCleanupCleanReport> {
        TraceByteMaskCleaner::new(self.config).apply(args, scratch)
    }
}

impl TraceByteMaskFillOpen3Cleaner {
    pub fn new(config: TraceByteMaskFillOpen3CleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFillOpen3CleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceByteMaskFillOpen3CleanArgs<'_>,
        scratch: &mut TraceByteMaskFillOpen3CleanScratch,
    ) -> EidosResult<TraceByteMaskFillOpen3CleanReport> {
        TraceByteMaskCleaner::new(TraceByteMaskCleanupConfig {
            op: TraceByteMaskCleanupOp::FillEnclosedHoles,
        })
        .apply(
            TraceByteMaskCleanupArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.cleanup,
        )?;
        let prune_report = TraceByteMaskCleaner::new(TraceByteMaskCleanupConfig {
            op: TraceByteMaskCleanupOp::PruneComponents(ByteMaskComponentPruneOp::MinArea {
                min_area: self.config.min_area,
            }),
        })
        .apply(
            TraceByteMaskCleanupArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.cleanup,
        )?;
        let open3_report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::Open3,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut *args.mask,
                rois: &[] as &[crate::ByteMaskRoi],
                width: args.width,
                height: args.height,
                cache_ready: args.cache_ready,
                cached_mask_pixels: args.cached_mask_pixels,
            },
            &mut scratch.open3,
        )?;
        Ok(TraceByteMaskFillOpen3CleanReport {
            mask_pixels: open3_report.mask_pixels,
            kept_components: prune_report.kept_components,
            pruned_components: prune_report.pruned_components,
        })
    }
}

impl Default for TraceByteMaskFillOpen3Cleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskFillOpen3CleanConfig::default())
    }
}

impl TraceByteMaskOpen3PruneCleaner {
    pub fn new(config: TraceByteMaskOpen3PruneCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskOpen3PruneCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceByteMaskOpen3PruneCleanArgs<'_>,
        scratch: &mut TraceByteMaskOpen3PruneCleanScratch,
    ) -> EidosResult<TraceByteMaskOpen3PruneCleanReport> {
        let open3_report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::Open3,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut *args.mask,
                rois: &[] as &[crate::ByteMaskRoi],
                width: args.width,
                height: args.height,
                cache_ready: &mut *args.cache_ready,
                cached_mask_pixels: &mut *args.cached_mask_pixels,
            },
            &mut scratch.open3,
        )?;

        let prune_report = TraceByteMaskCleaner::new(TraceByteMaskCleanupConfig {
            op: TraceByteMaskCleanupOp::PruneComponents(self.config.prune_op),
        })
        .apply(
            TraceByteMaskCleanupArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.cleanup,
        )?;
        *args.cache_ready = true;
        *args.cached_mask_pixels = prune_report.mask_pixels;

        Ok(TraceByteMaskOpen3PruneCleanReport {
            mask_pixels: prune_report.mask_pixels,
            open3_mask_pixels: open3_report.mask_pixels,
            kept_components: prune_report.kept_components,
            pruned_components: prune_report.pruned_components,
        })
    }
}

impl TraceByteMaskFillRunOpen3Cleaner {
    pub fn new(config: TraceByteMaskFillRunOpen3CleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFillRunOpen3CleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskFillRunOpen3CleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskFillRunOpen3CleanScratch<R>,
    ) -> EidosResult<TraceByteMaskFillRunOpen3CleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        if args.width.saturating_mul(args.height) == 0 {
            args.mask.clear();
            args.runs.clear();
            args.row_offsets.clear();
            args.filled_runs.clear();
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceByteMaskFillRunOpen3CleanReport::default());
        }

        let fill_report = TraceCurrentByteMaskBackgroundInteriorFiller::default().apply(
            TraceCurrentByteMaskBackgroundInteriorFillArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                filled_runs: &mut *args.filled_runs,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                exterior_active: &mut *args.exterior_active,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        let filter_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.filled_runs,
            },
            &mut scratch.filter,
            ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                min_area: self.config.min_area,
            }),
        )?;
        *args.cache_ready = filter_report.mask_ready;
        *args.cached_mask_pixels = filter_report.mask_pixels_cached;

        let open3_report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: TraceMaskCachedEditPreset::Open3,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut *args.mask,
                rois: &[] as &[crate::ByteMaskRoi],
                width: args.width,
                height: args.height,
                cache_ready: args.cache_ready,
                cached_mask_pixels: args.cached_mask_pixels,
            },
            &mut scratch.open3,
        )?;

        Ok(TraceByteMaskFillRunOpen3CleanReport {
            mask_pixels: open3_report.mask_pixels,
            fill_run_count: fill_report.run_count,
            label_count: filter_report.label_count,
            kept_components: filter_report.filter.kept_components,
            pruned_components: filter_report
                .label_count
                .saturating_sub(filter_report.filter.kept_components),
        })
    }
}

impl Default for TraceByteMaskFillRunOpen3Cleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskFillRunOpen3CleanConfig::default())
    }
}

impl TraceByteMaskFillRunFilterCleaner {
    pub fn new(config: TraceByteMaskFillRunFilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFillRunFilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskFillRunFilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskFillRunFilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskFillRunFilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        if args.width.saturating_mul(args.height) == 0 {
            args.mask.clear();
            args.runs.clear();
            args.row_offsets.clear();
            args.filled_runs.clear();
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceByteMaskFillRunFilterCleanReport::default());
        }

        let fill_report = TraceCurrentByteMaskBackgroundInteriorFiller::default().apply(
            TraceCurrentByteMaskBackgroundInteriorFillArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                filled_runs: &mut *args.filled_runs,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                exterior_active: &mut *args.exterior_active,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        let filter_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.filled_runs,
            },
            &mut scratch.filter,
            self.config.filter,
        )?;
        *args.cache_ready = filter_report.mask_ready;
        *args.cached_mask_pixels = filter_report.mask_pixels_cached;

        Ok(TraceByteMaskFillRunFilterCleanReport {
            mask_pixels: filter_report.mask_pixels_cached,
            fill_run_count: fill_report.run_count,
            label_count: filter_report.label_count,
            kept_components: filter_report.filter.kept_components,
            pruned_components: filter_report
                .label_count
                .saturating_sub(filter_report.filter.kept_components),
        })
    }
}

impl TraceByteMaskRunFilterCleaner {
    pub fn new(config: TraceByteMaskRunFilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRunFilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskRunFilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskRunFilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskRunFilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        if args.width.saturating_mul(args.height) == 0 {
            args.mask.clear();
            args.runs.clear();
            args.row_offsets.clear();
            args.kept_runs.clear();
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceByteMaskRunFilterCleanReport::default());
        }

        let filter_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.kept_runs,
            },
            &mut scratch.filter,
            self.config.filter,
        )?;
        *args.cache_ready = filter_report.mask_ready;
        *args.cached_mask_pixels = filter_report.mask_pixels_cached;

        Ok(TraceByteMaskRunFilterCleanReport {
            mask_pixels: filter_report.mask_pixels_cached,
            label_count: filter_report.label_count,
            kept_components: filter_report.filter.kept_components,
            pruned_components: filter_report
                .label_count
                .saturating_sub(filter_report.filter.kept_components),
        })
    }
}

impl TraceByteMaskForegroundComponentsCleaner {
    pub fn new(config: TraceByteMaskForegroundComponentsCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskForegroundComponentsCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskForegroundComponentsCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskForegroundComponentsCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskForegroundComponentsCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let report = TraceCurrentByteMaskForegroundComponentsPublisher::new(
            TraceCurrentByteMaskForegroundComponentsPublishConfig {
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            },
        )
        .apply(
            TraceCurrentByteMaskForegroundComponentsPublishArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                published_runs: &mut *args.published_runs,
            },
            &mut scratch.publish,
        )?;
        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;

        Ok(TraceByteMaskForegroundComponentsCleanReport {
            label_count: report.label_count,
            source_run_count: report.source_run_count,
            mask_pixels: report.mask_pixels,
            active_components: report.active_components,
            run_count: report.run_count,
        })
    }
}

impl TraceByteMaskPresetRunFilterCleaner {
    pub fn new(config: TraceByteMaskPresetRunFilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPresetRunFilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskPresetRunFilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskPresetRunFilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskPresetRunFilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        if args.width.saturating_mul(args.height) == 0 {
            args.mask.clear();
            args.runs.clear();
            args.row_offsets.clear();
            args.kept_runs.clear();
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceByteMaskPresetRunFilterCleanReport::default());
        }

        let first_report = TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
            preset: self.config.first_preset,
        })
        .apply(
            TraceMaskCachedEditPresetArgs {
                mask: &mut *args.mask,
                rois: &[] as &[crate::ByteMaskRoi],
                width: args.width,
                height: args.height,
                cache_ready: &mut *args.cache_ready,
                cached_mask_pixels: &mut *args.cached_mask_pixels,
            },
            &mut scratch.first_preset,
        )?;

        let mut edit_steps_applied = first_report.steps_applied;
        if let Some(preset) = self.config.second_preset {
            let second_report =
                TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig { preset })
                    .apply(
                    TraceMaskCachedEditPresetArgs {
                        mask: &mut *args.mask,
                        rois: &[] as &[crate::ByteMaskRoi],
                        width: args.width,
                        height: args.height,
                        cache_ready: &mut *args.cache_ready,
                        cached_mask_pixels: &mut *args.cached_mask_pixels,
                    },
                    &mut scratch.second_preset,
                )?;
            edit_steps_applied += second_report.steps_applied;
        }

        let filter_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.kept_runs,
            },
            &mut scratch.filter,
            self.config.filter,
        )?;
        *args.cache_ready = filter_report.mask_ready;
        *args.cached_mask_pixels = filter_report.mask_pixels_cached;

        Ok(TraceByteMaskPresetRunFilterCleanReport {
            mask_pixels: filter_report.mask_pixels_cached,
            label_count: filter_report.label_count,
            kept_components: filter_report.filter.kept_components,
            pruned_components: filter_report
                .label_count
                .saturating_sub(filter_report.filter.kept_components),
            edit_steps_applied,
        })
    }
}

impl TraceByteMaskPresetRunFilterPlanCleaner {
    pub fn new(config: TraceByteMaskPresetRunFilterPlanCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPresetRunFilterPlanCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskPresetRunFilterPlanCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskPresetRunFilterPlanCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskPresetRunFilterPlanCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let _ = self.config;
        TraceByteMaskPresetRunFilterCleaner::new(TraceByteMaskPresetRunFilterCleanConfig {
            first_preset: args.plan.first_preset,
            second_preset: args.plan.second_preset,
            filter: args.plan.filter,
        })
        .apply(
            TraceByteMaskPresetRunFilterCleanArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                runs: args.runs,
                row_offsets: args.row_offsets,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
                active_labels: args.active_labels,
                active_labels_cache: args.active_labels_cache,
                kept_runs: args.kept_runs,
                cache_ready: args.cache_ready,
                cached_mask_pixels: args.cached_mask_pixels,
            },
            scratch,
        )
    }
}

impl Default for TraceByteMaskPresetRunFilterPlanCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskPresetRunFilterPlanCleanConfig)
    }
}

impl TraceByteMaskFillRunOpen3FilterCleaner {
    pub fn new(config: TraceByteMaskFillRunOpen3FilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFillRunOpen3FilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskFillRunOpen3FilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskFillRunOpen3FilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskFillRunOpen3FilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let open3_report =
            TraceByteMaskFillRunOpen3Cleaner::new(TraceByteMaskFillRunOpen3CleanConfig {
                min_area: self.config.min_area,
            })
            .apply(
                TraceByteMaskFillRunOpen3CleanArgs {
                    mask: &mut *args.mask,
                    width: args.width,
                    height: args.height,
                    runs: &mut *args.runs,
                    row_offsets: &mut *args.row_offsets,
                    filled_runs: &mut *args.filled_runs,
                    parent: &mut *args.parent,
                    x0: &mut *args.x0,
                    y0: &mut *args.y0,
                    x1: &mut *args.x1,
                    y1: &mut *args.y1,
                    pixels: &mut *args.pixels,
                    previous_runs: &mut *args.previous_runs,
                    current_runs: &mut *args.current_runs,
                    exterior_active: &mut *args.exterior_active,
                    active_labels: &mut *args.active_labels,
                    active_labels_cache: &mut *args.active_labels_cache,
                    cache_ready: &mut *args.cache_ready,
                    cached_mask_pixels: &mut *args.cached_mask_pixels,
                },
                &mut scratch.fill_open3,
            )?;

        let filter_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.filled_runs,
            },
            &mut scratch.filter,
            self.config.filter,
        )?;
        *args.cache_ready = filter_report.mask_ready;
        *args.cached_mask_pixels = filter_report.mask_pixels_cached;

        Ok(TraceByteMaskFillRunOpen3FilterCleanReport {
            mask_pixels: filter_report.mask_pixels_cached,
            open3_mask_pixels: open3_report.mask_pixels,
            label_count: filter_report.label_count,
            kept_components: filter_report.filter.kept_components,
            pruned_components: filter_report
                .label_count
                .saturating_sub(filter_report.filter.kept_components),
        })
    }
}

impl TraceByteMaskFillRunOpen3FilterPlanCleaner {
    pub fn new(config: TraceByteMaskFillRunOpen3FilterPlanCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFillRunOpen3FilterPlanCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskFillRunOpen3FilterPlanCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskFillRunOpen3FilterPlanCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskFillRunOpen3FilterPlanCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let _ = self.config;
        TraceByteMaskFillRunOpen3FilterCleaner::new(TraceByteMaskFillRunOpen3FilterCleanConfig {
            min_area: args.plan.min_area,
            filter: args.plan.filter,
        })
        .apply(
            TraceByteMaskFillRunOpen3FilterCleanArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                runs: args.runs,
                row_offsets: args.row_offsets,
                filled_runs: args.filled_runs,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
                exterior_active: args.exterior_active,
                active_labels: args.active_labels,
                active_labels_cache: args.active_labels_cache,
                cache_ready: args.cache_ready,
                cached_mask_pixels: args.cached_mask_pixels,
            },
            scratch,
        )
    }
}

impl Default for TraceByteMaskFillRunOpen3FilterPlanCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskFillRunOpen3FilterPlanCleanConfig)
    }
}

impl TraceByteMaskRunOpen3Cleaner {
    pub fn new(config: TraceByteMaskRunOpen3CleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRunOpen3CleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskRunOpen3CleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskRunOpen3CleanScratch<R>,
    ) -> EidosResult<TraceByteMaskRunOpen3CleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let report = TraceCurrentByteMaskOpen3ForegroundPublisher::new(
            TraceCurrentByteMaskOpen3ForegroundPublishConfig {
                materialize_mask: self.config.materialize_mask,
            },
        )
        .apply(
            TraceCurrentByteMaskOpen3ForegroundPublishArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                published_runs: &mut *args.published_runs,
            },
            &mut scratch.open3,
        )?;
        *args.cache_ready = report.mask_ready;
        *args.cached_mask_pixels = report.mask_pixels;

        Ok(TraceByteMaskRunOpen3CleanReport {
            mask_pixels: report.mask_pixels,
            mask_ready: report.mask_ready,
            run_count: report.run_count,
            active_components: report.active_components,
        })
    }
}

impl TraceByteMaskRunOpen3FilterCleaner {
    pub fn new(config: TraceByteMaskRunOpen3FilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRunOpen3FilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskRunOpen3FilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskRunOpen3FilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskRunOpen3FilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let open3_report = TraceCurrentByteMaskOpen3ForegroundPublisher::new(
            TraceCurrentByteMaskOpen3ForegroundPublishConfig {
                materialize_mask: true,
            },
        )
        .apply(
            TraceCurrentByteMaskOpen3ForegroundPublishArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                published_runs: &mut *args.kept_runs,
            },
            &mut scratch.open3,
        )?;
        *args.cache_ready = open3_report.mask_ready;
        *args.cached_mask_pixels = open3_report.mask_pixels;

        let filter_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.kept_runs,
            },
            &mut scratch.filter,
            self.config.filter,
        )?;
        *args.cache_ready = filter_report.mask_ready;
        *args.cached_mask_pixels = filter_report.mask_pixels_cached;

        Ok(TraceByteMaskRunOpen3FilterCleanReport {
            mask_pixels: filter_report.mask_pixels_cached,
            open3_mask_pixels: open3_report.mask_pixels,
            label_count: filter_report.label_count,
            kept_components: filter_report.filter.kept_components,
            pruned_components: filter_report
                .label_count
                .saturating_sub(filter_report.filter.kept_components),
        })
    }
}

impl TraceByteMaskOpen3RunFilterPlanCleaner {
    pub fn new(config: TraceByteMaskOpen3RunFilterPlanCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskOpen3RunFilterPlanCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskOpen3RunFilterPlanCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskOpen3RunFilterPlanCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskOpen3RunFilterPlanCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let _ = self.config;
        match args.plan.kind {
            TraceMaskOpen3RunFilterKind::PresetRunFilter => {
                let report = TraceByteMaskPresetRunFilterPlanCleaner::default().apply(
                    TraceByteMaskPresetRunFilterPlanCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels: args.active_labels,
                        active_labels_cache: args.active_labels_cache,
                        kept_runs: args.kept_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        plan: TraceMaskPresetRunFilterPlan {
                            first_preset: TraceMaskCachedEditPreset::Open3,
                            second_preset: None,
                            filter: args.plan.filter,
                        },
                    },
                    &mut scratch.preset_run_filter,
                )?;
                Ok(TraceByteMaskOpen3RunFilterPlanCleanReport {
                    mask_pixels: report.mask_pixels,
                    open3_mask_pixels: 0,
                    label_count: report.label_count,
                    kept_components: report.kept_components,
                    pruned_components: report.pruned_components,
                    edit_steps_applied: report.edit_steps_applied,
                })
            }
            TraceMaskOpen3RunFilterKind::RunOpen3Filter => {
                let report = TraceByteMaskRunOpen3FilterCleaner::new(
                    TraceByteMaskRunOpen3FilterCleanConfig {
                        filter: args.plan.filter,
                    },
                )
                .apply(
                    TraceByteMaskRunOpen3FilterCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels: args.active_labels,
                        active_labels_cache: args.active_labels_cache,
                        kept_runs: args.kept_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.run_open3_filter,
                )?;
                Ok(TraceByteMaskOpen3RunFilterPlanCleanReport {
                    mask_pixels: report.mask_pixels,
                    open3_mask_pixels: report.open3_mask_pixels,
                    label_count: report.label_count,
                    kept_components: report.kept_components,
                    pruned_components: report.pruned_components,
                    edit_steps_applied: 0,
                })
            }
        }
    }
}

impl Default for TraceByteMaskOpen3RunFilterPlanCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskOpen3RunFilterPlanCleanConfig)
    }
}

impl TraceMaskCleanupApplyCleaner {
    pub fn new(config: TraceMaskCleanupApplyCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskCleanupApplyCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceMaskCleanupApplyCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceMaskCleanupApplyCleanScratch<R>,
    ) -> EidosResult<TraceMaskCleanupApplyCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let _ = self.config;
        let mask_pixels = self.apply_inner(args, scratch)?;
        Ok(TraceMaskCleanupApplyCleanReport { mask_pixels })
    }

    fn apply_inner<R, RowRun>(
        &self,
        args: TraceMaskCleanupApplyCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceMaskCleanupApplyCleanScratch<R>,
    ) -> EidosResult<usize>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        if let Some(filter) = args.mode.fillrun_filter_config() {
            let mask_pixels =
                TraceByteMaskFillRunFilterCleaner::new(TraceByteMaskFillRunFilterCleanConfig {
                    filter,
                })
                .apply(
                    TraceByteMaskFillRunFilterCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        filled_runs: args.filled_runs,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        exterior_active: args.work_a,
                        active_labels: args.work_b,
                        active_labels_cache: args.work_c,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.fillrun_filter,
                )?
                .mask_pixels;
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        if let Some((first_filter, second_filter)) = args.mode.fillrun_double_filter_config() {
            let mask_pixels = TraceByteMaskFillRunDoubleFilterCleaner::new(
                TraceByteMaskFillRunDoubleFilterCleanConfig {
                    first_filter,
                    second_filter,
                },
            )
            .apply(
                TraceByteMaskFillRunDoubleFilterCleanArgs {
                    mask: args.mask,
                    width: args.width,
                    height: args.height,
                    runs: args.runs,
                    row_offsets: args.row_offsets,
                    filled_runs: args.filled_runs,
                    parent: args.parent,
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                    previous_runs: args.previous_runs,
                    current_runs: args.current_runs,
                    exterior_active: args.work_a,
                    active_labels: args.work_b,
                    active_labels_cache: args.work_c,
                    cache_ready: args.cache_ready,
                    cached_mask_pixels: args.cached_mask_pixels,
                },
                &mut scratch.fillrun_double_filter,
            )?
            .mask_pixels;
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        if let Some(filter) = args.mode.border_background_filter_config() {
            if matches!(
                args.mode,
                TraceMaskCleanupMode::FillUnionDirectHGap4NoiseBMin512Shape3Run
            ) {
                Self::fill_horizontal_gaps(
                    args.mask,
                    args.rois,
                    args.width,
                    args.height,
                    4,
                    args.cache_ready,
                    args.cached_mask_pixels,
                    &mut scratch.cached_edit_preset,
                )?;
            }
            let mask_pixels = TraceByteMaskBorderBackgroundFillCleaner::new(
                TraceByteMaskBorderBackgroundFillCleanConfig {
                    filter: Some(filter),
                },
            )
            .apply(
                TraceByteMaskBorderBackgroundFillCleanArgs {
                    mask: args.mask,
                    width: args.width,
                    height: args.height,
                    runs: args.runs,
                    row_offsets: args.row_offsets,
                    filled_runs: args.filled_runs,
                    parent: args.parent,
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                    previous_runs: args.previous_runs,
                    current_runs: args.current_runs,
                    border_active: args.work_a,
                    active_labels: args.work_b,
                    cache_ready: args.cache_ready,
                    cached_mask_pixels: args.cached_mask_pixels,
                },
                &mut scratch.border_background_fill,
            )?
            .mask_pixels;
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        if let Some(plan) = args.mode.preset_fill_plan() {
            let rois = if plan.use_roi_boxes { args.rois } else { &[] };
            return TraceByteMaskPresetFillPlanCleaner::default()
                .apply(
                    TraceByteMaskPresetFillPlanCleanArgs {
                        mask: args.mask,
                        rois,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        filled_runs: args.filled_runs,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        exterior_active: args.work_a,
                        border_active: args.work_c,
                        active_labels: args.work_b,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        plan,
                    },
                    &mut scratch.preset_fill_plan,
                )
                .map(|report| report.mask_pixels);
        }

        if let Some(plan) = args.mode.preset_run_filter_plan() {
            return TraceByteMaskPresetRunFilterPlanCleaner::default()
                .apply(
                    TraceByteMaskPresetRunFilterPlanCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels: args.work_a,
                        active_labels_cache: args.work_b,
                        kept_runs: args.filled_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        plan,
                    },
                    &mut scratch.preset_run_filter_plan,
                )
                .map(|report| report.mask_pixels);
        }

        if let Some(plan) = args.mode.cached_edit_plan() {
            let rois = if plan.use_roi_boxes { args.rois } else { &[] };
            return TraceMaskCachedEditPlanApplyCleaner::default()
                .apply(
                    TraceMaskCachedEditPlanApplyCleanArgs {
                        mask: args.mask,
                        rois,
                        width: args.width,
                        height: args.height,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        plan,
                    },
                    &mut scratch.cached_edit_plan,
                )
                .map(|report| report.mask_pixels);
        }

        if let Some(plan) = args.mode.gap_fill_plan() {
            let mask_pixels = if let Some(pad) = plan.roi_pad {
                TraceByteMaskRoiGapFillCleaner::new(TraceByteMaskRoiGapFillCleanConfig {
                    max_gap: plan.max_gap,
                    foreground_is_nonzero: plan.foreground_is_nonzero,
                    filter: plan.filter,
                })
                .apply(
                    TraceByteMaskRoiGapFillCleanArgs {
                        mask: args.mask,
                        rois: args.rois,
                        width: args.width,
                        height: args.height,
                        pad,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        external_labels: args.work_a,
                        filled_runs: args.filled_runs,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        active_labels: args.work_b,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.roi_gap_fill,
                )?
                .mask_pixels
            } else {
                TraceByteMaskGapFillCleaner::new(TraceByteMaskGapFillCleanConfig {
                    max_gap: plan.max_gap,
                    foreground_is_nonzero: plan.foreground_is_nonzero,
                    filter: plan.filter,
                })
                .apply(
                    TraceByteMaskGapFillCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        external_labels: args.work_a,
                        filled_runs: args.filled_runs,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        active_labels: args.work_b,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.gap_fill,
                )?
                .mask_pixels
            };
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        if let Some(prune_op) = args.mode.open3_prune_op() {
            let mask_pixels = if matches!(args.mode, TraceMaskCleanupMode::FillOpen3NoiseB) {
                TraceByteMaskFillOpen3Cleaner::new(TraceByteMaskFillOpen3CleanConfig {
                    min_area: 16,
                })
                .apply(
                    TraceByteMaskFillOpen3CleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.fill_open3,
                )?;
                TraceByteMaskCleanupCleaner::new(TraceByteMaskCleanupCleanConfig {
                    op: TraceByteMaskCleanupOp::PruneComponents(prune_op),
                })
                .apply(
                    TraceByteMaskCleanupCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.cleanup,
                )?
                .mask_pixels
            } else {
                TraceByteMaskOpen3PruneCleaner::new(TraceByteMaskOpen3PruneCleanConfig { prune_op })
                    .apply(
                        TraceByteMaskOpen3PruneCleanArgs {
                            mask: args.mask,
                            width: args.width,
                            height: args.height,
                            cache_ready: args.cache_ready,
                            cached_mask_pixels: args.cached_mask_pixels,
                        },
                        &mut scratch.open3_prune,
                    )?
                    .mask_pixels
            };
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        if let Some(plan) = args.mode.open3_run_filter_plan() {
            let (active_labels, active_labels_cache) = match plan.kind {
                TraceMaskOpen3RunFilterKind::PresetRunFilter => (args.work_a, args.work_b),
                TraceMaskOpen3RunFilterKind::RunOpen3Filter => (args.work_b, args.work_c),
            };
            let mask_pixels = TraceByteMaskOpen3RunFilterPlanCleaner::default()
                .apply(
                    TraceByteMaskOpen3RunFilterPlanCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels,
                        active_labels_cache,
                        kept_runs: args.filled_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        plan,
                    },
                    &mut scratch.open3_run_filter_plan,
                )?
                .mask_pixels;
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        if let Some(plan) = args.mode.fillrun_open3_filter_plan() {
            let mask_pixels = TraceByteMaskFillRunOpen3FilterPlanCleaner::default()
                .apply(
                    TraceByteMaskFillRunOpen3FilterPlanCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        filled_runs: args.filled_runs,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        exterior_active: args.work_a,
                        active_labels: args.work_b,
                        active_labels_cache: args.work_c,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        plan,
                    },
                    &mut scratch.fillrun_open3_filter_plan,
                )?
                .mask_pixels;
            *args.cache_ready = true;
            *args.cached_mask_pixels = mask_pixels;
            return Ok(mask_pixels);
        }

        let mask_pixels = match args.mode {
            TraceMaskCleanupMode::None => *args.cached_mask_pixels,
            TraceMaskCleanupMode::Holefill => {
                TraceByteMaskCleanupCleaner::new(TraceByteMaskCleanupCleanConfig {
                    op: TraceByteMaskCleanupOp::FillEnclosedHoles,
                })
                .apply(
                    TraceByteMaskCleanupCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.cleanup,
                )?
                .mask_pixels
            }
            TraceMaskCleanupMode::HolefillRun => {
                return self.background_fill(args, scratch, None);
            }
            TraceMaskCleanupMode::MajorityHolefillPrune16 => {
                Self::apply_cached_preset(
                    args.mask,
                    &[],
                    args.width,
                    args.height,
                    TraceMaskCachedEditPreset::Majority3x3Ge5,
                    args.cache_ready,
                    args.cached_mask_pixels,
                    &mut scratch.cached_edit_preset,
                )?;
                TraceByteMaskCleanupCleaner::new(TraceByteMaskCleanupCleanConfig {
                    op: TraceByteMaskCleanupOp::FillEnclosedHoles,
                })
                .apply(
                    TraceByteMaskCleanupCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.cleanup,
                )?;
                TraceByteMaskCleanupCleaner::new(TraceByteMaskCleanupCleanConfig {
                    op: TraceByteMaskCleanupOp::PruneComponents(
                        ByteMaskComponentPruneOp::MinArea { min_area: 16 },
                    ),
                })
                .apply(
                    TraceByteMaskCleanupCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.cleanup,
                )?
                .mask_pixels
            }
            TraceMaskCleanupMode::Open3Run => {
                TraceByteMaskRunOpen3Cleaner::new(TraceByteMaskRunOpen3CleanConfig {
                    materialize_mask: true,
                })
                .apply(
                    TraceByteMaskRunOpen3CleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels: args.work_b,
                        published_runs: args.filled_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.run_open3,
                )?
                .mask_pixels
            }
            TraceMaskCleanupMode::FillOpen3 => {
                TraceByteMaskFillOpen3Cleaner::new(TraceByteMaskFillOpen3CleanConfig {
                    min_area: 16,
                })
                .apply(
                    TraceByteMaskFillOpen3CleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.fill_open3,
                )?
                .mask_pixels
            }
            TraceMaskCleanupMode::FillRunOpen3 => {
                TraceByteMaskFillRunOpen3Cleaner::new(TraceByteMaskFillRunOpen3CleanConfig {
                    min_area: 16,
                })
                .apply(
                    TraceByteMaskFillRunOpen3CleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        filled_runs: args.filled_runs,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        exterior_active: args.work_a,
                        active_labels: args.work_b,
                        active_labels_cache: args.work_c,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.fillrun_open3,
                )?
                .mask_pixels
            }
            _ => unreachable!("handled by eidos-mask cleanup policy"),
        };
        *args.cache_ready = true;
        *args.cached_mask_pixels = mask_pixels;
        Ok(mask_pixels)
    }

    fn background_fill<R, RowRun>(
        &self,
        args: TraceMaskCleanupApplyCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceMaskCleanupApplyCleanScratch<R>,
        filter: Option<ComponentRunFilterConfig>,
    ) -> EidosResult<usize>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        TraceByteMaskBackgroundFillCleaner::new(TraceByteMaskBackgroundFillCleanConfig { filter })
            .apply(
                TraceByteMaskBackgroundFillCleanArgs {
                    mask: args.mask,
                    width: args.width,
                    height: args.height,
                    runs: args.runs,
                    row_offsets: args.row_offsets,
                    filled_runs: args.filled_runs,
                    parent: args.parent,
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                    exterior_active: args.work_a,
                    active_labels: args.work_b,
                    cache_ready: args.cache_ready,
                    cached_mask_pixels: args.cached_mask_pixels,
                },
                &mut scratch.background_fill,
            )
            .map(|report| report.mask_pixels)
    }

    fn apply_cached_preset(
        mask: &mut Vec<u8>,
        rois: &[HalfOpenBoxU],
        width: usize,
        height: usize,
        preset: TraceMaskCachedEditPreset,
        cache_ready: &mut bool,
        cached_mask_pixels: &mut usize,
        scratch: &mut TraceMaskCachedEditPresetCleanScratch,
    ) -> EidosResult<usize> {
        TraceMaskCachedEditPresetCleaner::new(TraceMaskCachedEditPresetCleanConfig { preset })
            .apply(
                TraceMaskCachedEditPresetCleanArgs {
                    mask,
                    rois,
                    width,
                    height,
                    cache_ready,
                    cached_mask_pixels,
                },
                scratch,
            )
            .map(|report| report.mask_pixels)
    }

    fn fill_horizontal_gaps(
        mask: &mut Vec<u8>,
        rois: &[HalfOpenBoxU],
        width: usize,
        height: usize,
        max_gap: usize,
        cache_ready: &mut bool,
        cached_mask_pixels: &mut usize,
        scratch: &mut TraceMaskCachedEditPresetCleanScratch,
    ) -> EidosResult<usize> {
        if width.saturating_mul(height) == 0 || max_gap == 0 {
            return Ok(*cached_mask_pixels);
        }
        Self::apply_cached_preset(
            mask,
            rois,
            width,
            height,
            TraceMaskCachedEditPreset::HorizontalGapFill { max_gap },
            cache_ready,
            cached_mask_pixels,
            scratch,
        )
    }
}

impl Default for TraceMaskCleanupApplyCleaner {
    fn default() -> Self {
        Self::new(TraceMaskCleanupApplyCleanConfig)
    }
}

impl TraceMaskComponentCleanupApplyCleaner {
    pub fn new(config: TraceMaskComponentCleanupApplyCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskComponentCleanupApplyCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceMaskComponentCleanupApplyCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceMaskComponentCleanupApplyCleanScratch<R>,
    ) -> EidosResult<TraceMaskComponentCleanupApplyCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let _ = self.config;
        let mask_pixels = match args.mode {
            TraceMaskCleanupMode::None => {
                TraceByteMaskForegroundComponentsCleaner::new(
                    TraceByteMaskForegroundComponentsCleanConfig {
                        foreground_is_nonzero: true,
                    },
                )
                .apply(
                    TraceByteMaskForegroundComponentsCleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        parent: args.parent,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels: args.work_b,
                        published_runs: args.filled_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.foreground_components,
                )?
                .mask_pixels
            }
            TraceMaskCleanupMode::Open3Run => {
                TraceByteMaskRunOpen3Cleaner::new(TraceByteMaskRunOpen3CleanConfig {
                    materialize_mask: false,
                })
                .apply(
                    TraceByteMaskRunOpen3CleanArgs {
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        active_labels: args.work_b,
                        published_runs: args.filled_runs,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.run_open3,
                )?
                .mask_pixels
            }
            mode if mode.enabled() => {
                TraceMaskCleanupApplyCleaner::default()
                    .apply(
                        TraceMaskCleanupApplyCleanArgs {
                            mask: args.mask,
                            rois: args.rois,
                            width: args.width,
                            height: args.height,
                            runs: args.runs,
                            row_offsets: args.row_offsets,
                            filled_runs: args.filled_runs,
                            parent: args.parent,
                            x0: args.x0,
                            y0: args.y0,
                            x1: args.x1,
                            y1: args.y1,
                            pixels: args.pixels,
                            previous_runs: args.previous_runs,
                            current_runs: args.current_runs,
                            work_a: args.work_a,
                            work_b: args.work_b,
                            work_c: args.work_c,
                            cache_ready: args.cache_ready,
                            cached_mask_pixels: args.cached_mask_pixels,
                            mode,
                        },
                        &mut scratch.cleanup,
                    )?
                    .mask_pixels
            }
            _ => *args.cached_mask_pixels,
        };
        *args.cached_mask_pixels = mask_pixels;
        Ok(TraceMaskComponentCleanupApplyCleanReport { mask_pixels })
    }
}

impl Default for TraceMaskComponentCleanupApplyCleaner {
    fn default() -> Self {
        Self::new(TraceMaskComponentCleanupApplyCleanConfig)
    }
}

impl TraceByteMaskFillRunDoubleFilterCleaner {
    pub fn new(config: TraceByteMaskFillRunDoubleFilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskFillRunDoubleFilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskFillRunDoubleFilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskFillRunDoubleFilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskFillRunDoubleFilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let first_report =
            TraceByteMaskFillRunFilterCleaner::new(TraceByteMaskFillRunFilterCleanConfig {
                filter: self.config.first_filter,
            })
            .apply(
                TraceByteMaskFillRunFilterCleanArgs {
                    mask: &mut *args.mask,
                    width: args.width,
                    height: args.height,
                    runs: &mut *args.runs,
                    row_offsets: &mut *args.row_offsets,
                    filled_runs: &mut *args.filled_runs,
                    parent: &mut *args.parent,
                    x0: &mut *args.x0,
                    y0: &mut *args.y0,
                    x1: &mut *args.x1,
                    y1: &mut *args.y1,
                    pixels: &mut *args.pixels,
                    previous_runs: &mut *args.previous_runs,
                    current_runs: &mut *args.current_runs,
                    exterior_active: &mut *args.exterior_active,
                    active_labels: &mut *args.active_labels,
                    active_labels_cache: &mut *args.active_labels_cache,
                    cache_ready: &mut *args.cache_ready,
                    cached_mask_pixels: &mut *args.cached_mask_pixels,
                },
                &mut scratch.first,
            )?;

        let second_report = TraceCurrentByteMaskComponentFilterMaterializer::default().apply(
            TraceCurrentByteMaskComponentFilterMaterializeArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                active_labels: &mut *args.active_labels,
                active_labels_cache: &mut *args.active_labels_cache,
                kept_runs: &mut *args.filled_runs,
            },
            &mut scratch.second,
            self.config.second_filter,
        )?;
        *args.cache_ready = second_report.mask_ready;
        *args.cached_mask_pixels = second_report.mask_pixels_cached;

        Ok(TraceByteMaskFillRunDoubleFilterCleanReport {
            mask_pixels: second_report.mask_pixels_cached,
            first_mask_pixels: first_report.mask_pixels,
            label_count: second_report.label_count,
            kept_components: second_report.filter.kept_components,
            pruned_components: second_report
                .label_count
                .saturating_sub(second_report.filter.kept_components),
        })
    }
}

impl TraceByteMaskPresetFillRunFilterCleaner {
    pub fn new(config: TraceByteMaskPresetFillRunFilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPresetFillRunFilterCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceByteMaskPresetFillRunFilterCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceByteMaskPresetFillRunFilterCleanScratch<R>,
    ) -> EidosResult<TraceByteMaskPresetFillRunFilterCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let preset_report =
            TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
                preset: self.config.preset,
            })
            .apply(
                TraceMaskCachedEditPresetArgs {
                    mask: &mut *args.mask,
                    rois: &[] as &[crate::ByteMaskRoi],
                    width: args.width,
                    height: args.height,
                    cache_ready: &mut *args.cache_ready,
                    cached_mask_pixels: &mut *args.cached_mask_pixels,
                },
                &mut scratch.preset,
            )?;

        let fillrun_report =
            TraceByteMaskFillRunFilterCleaner::new(TraceByteMaskFillRunFilterCleanConfig {
                filter: self.config.filter,
            })
            .apply(
                TraceByteMaskFillRunFilterCleanArgs {
                    mask: &mut *args.mask,
                    width: args.width,
                    height: args.height,
                    runs: &mut *args.runs,
                    row_offsets: &mut *args.row_offsets,
                    filled_runs: &mut *args.filled_runs,
                    parent: &mut *args.parent,
                    x0: &mut *args.x0,
                    y0: &mut *args.y0,
                    x1: &mut *args.x1,
                    y1: &mut *args.y1,
                    pixels: &mut *args.pixels,
                    previous_runs: &mut *args.previous_runs,
                    current_runs: &mut *args.current_runs,
                    exterior_active: &mut *args.exterior_active,
                    active_labels: &mut *args.active_labels,
                    active_labels_cache: &mut *args.active_labels_cache,
                    cache_ready: &mut *args.cache_ready,
                    cached_mask_pixels: &mut *args.cached_mask_pixels,
                },
                &mut scratch.fillrun_filter,
            )?;

        Ok(TraceByteMaskPresetFillRunFilterCleanReport {
            mask_pixels: fillrun_report.mask_pixels,
            preset_mask_pixels: preset_report.mask_pixels,
            edit_steps_applied: preset_report.steps_applied,
            label_count: fillrun_report.label_count,
            kept_components: fillrun_report.kept_components,
            pruned_components: fillrun_report.pruned_components,
        })
    }
}

impl TraceByteMaskPresetBackgroundFillCleaner {
    pub fn new(config: TraceByteMaskPresetBackgroundFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPresetBackgroundFillCleanConfig {
        self.config
    }

    pub fn apply<R, Run>(
        &self,
        args: TraceByteMaskPresetBackgroundFillCleanArgs<'_, R, Run>,
        scratch: &mut TraceByteMaskPresetBackgroundFillCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskPresetBackgroundFillCleanReport>
    where
        R: crate::ByteMaskRoiBounds,
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let preset_report =
            TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
                preset: self.config.preset,
            })
            .apply(
                TraceMaskCachedEditPresetArgs {
                    mask: &mut *args.mask,
                    rois: args.rois,
                    width: args.width,
                    height: args.height,
                    cache_ready: &mut *args.cache_ready,
                    cached_mask_pixels: &mut *args.cached_mask_pixels,
                },
                &mut scratch.preset,
            )?;

        let fill_report = TraceCurrentByteMaskBackgroundInteriorFiller::new(
            TraceCurrentByteMaskBackgroundInteriorFillConfig {
                filter: self.config.filter,
                external_labels_by_run_index: false,
            },
        )
        .apply(
            TraceCurrentByteMaskBackgroundInteriorFillArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                filled_runs: &mut *args.filled_runs,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                exterior_active: &mut *args.exterior_active,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        Ok(TraceByteMaskPresetBackgroundFillCleanReport {
            mask_pixels: fill_report.mask_pixels_cached,
            preset_mask_pixels: preset_report.mask_pixels,
            fill_run_count: fill_report.run_count,
            edit_steps_applied: preset_report.steps_applied,
        })
    }
}

impl TraceByteMaskBackgroundFillCleaner {
    pub fn new(config: TraceByteMaskBackgroundFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskBackgroundFillCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceByteMaskBackgroundFillCleanArgs<'_, Run>,
        scratch: &mut TraceByteMaskBackgroundFillCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskBackgroundFillCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let fill_report = TraceCurrentByteMaskBackgroundInteriorFiller::new(
            TraceCurrentByteMaskBackgroundInteriorFillConfig {
                filter: self.config.filter,
                external_labels_by_run_index: false,
            },
        )
        .apply(
            TraceCurrentByteMaskBackgroundInteriorFillArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                filled_runs: &mut *args.filled_runs,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                exterior_active: &mut *args.exterior_active,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        Ok(TraceByteMaskBackgroundFillCleanReport {
            mask_pixels: fill_report.mask_pixels_cached,
            fill_run_count: fill_report.run_count,
        })
    }
}

impl TraceByteMaskBorderBackgroundFillCleaner {
    pub fn new(config: TraceByteMaskBorderBackgroundFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskBorderBackgroundFillCleanConfig {
        self.config
    }

    pub fn apply<Run, RowRun>(
        &self,
        args: TraceByteMaskBorderBackgroundFillCleanArgs<'_, Run, RowRun>,
        scratch: &mut TraceByteMaskBorderBackgroundFillCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskBorderBackgroundFillCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let fill_report = TraceCurrentByteMaskBorderBackgroundInteriorFiller::new(
            TraceCurrentByteMaskBorderBackgroundInteriorFillConfig {
                filter: self.config.filter,
                external_labels_by_run_index: false,
            },
        )
        .apply(
            TraceCurrentByteMaskBorderBackgroundInteriorFillArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                filled_runs: &mut *args.filled_runs,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                border_active: &mut *args.border_active,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        Ok(TraceByteMaskBorderBackgroundFillCleanReport {
            mask_pixels: fill_report.mask_pixels_cached,
            background_labels: fill_report.background_labels,
            border_components: fill_report.border_components,
        })
    }
}

impl TraceForegroundRunFillCleaner {
    pub fn new(config: TraceForegroundRunFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceForegroundRunFillCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceForegroundRunFillCleanArgs<'_, Run>,
        scratch: &mut TraceForegroundRunFillCleanScratch<Run>,
    ) -> EidosResult<TraceForegroundRunFillCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let fill_report = TraceCurrentForegroundRunInteriorFiller::new(
            TraceCurrentForegroundRunInteriorFillConfig {
                filter: self.config.filter,
            },
        )
        .apply(
            TraceCurrentForegroundRunInteriorFillArgs {
                mask: &mut *args.mask,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                external_labels: &mut *args.external_labels,
                filled_runs: &mut *args.filled_runs,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        Ok(TraceForegroundRunFillCleanReport {
            mask_pixels: fill_report.mask_pixels_cached,
            fill_run_count: fill_report.fill.filled_runs,
        })
    }
}

impl TraceForegroundRunGapFillCleaner {
    pub fn new(config: TraceForegroundRunGapFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceForegroundRunGapFillCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceForegroundRunGapFillCleanArgs<'_, Run>,
        scratch: &mut TraceForegroundRunGapFillCleanScratch<Run>,
    ) -> EidosResult<TraceForegroundRunGapFillCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let gap_report = TraceForegroundRunGapCloser::new(TraceForegroundRunGapCloseConfig {
            max_gap: self.config.max_gap,
        })
        .apply(
            TraceForegroundRunGapCloseArgs {
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.gap_close,
        )?;

        let fill_report = TraceForegroundRunFillCleaner::new(TraceForegroundRunFillCleanConfig {
            filter: self.config.filter,
        })
        .apply(
            TraceForegroundRunFillCleanArgs {
                mask: &mut *args.mask,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                external_labels: &mut *args.external_labels,
                filled_runs: &mut *args.filled_runs,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                active_labels: &mut *args.active_labels,
                cache_ready: &mut *args.cache_ready,
                cached_mask_pixels: &mut *args.cached_mask_pixels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceForegroundRunGapFillCleanReport {
            mask_pixels: fill_report.mask_pixels,
            gap_closed_runs: gap_report.run_count,
            fill_run_count: fill_report.fill_run_count,
        })
    }
}

impl TraceForegroundRunGapFillCompactMaterializeCleaner {
    pub fn new(config: TraceForegroundRunGapFillCompactMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceForegroundRunGapFillCompactMaterializeCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceForegroundRunGapFillCompactMaterializeCleanArgs<'_, Run>,
        scratch: &mut TraceForegroundRunGapFillCompactMaterializeCleanScratch<Run>,
    ) -> EidosResult<TraceForegroundRunGapFillCompactMaterializeCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry + Copy,
    {
        let gap_report = TraceForegroundRunGapFillCleaner::new(self.config.gap_fill).apply(
            TraceForegroundRunGapFillCleanArgs {
                mask: &mut *args.mask,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                external_labels: &mut *args.external_labels,
                filled_runs: &mut *args.filled_runs,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                active_labels: &mut *args.active_labels,
                cache_ready: &mut *args.cache_ready,
                cached_mask_pixels: &mut *args.cached_mask_pixels,
            },
            &mut scratch.gap_fill,
        )?;

        let materialize_report =
            TraceComponentRunCompactMaterializeCleaner::new(self.config.materialize).apply(
                TraceComponentRunCompactMaterializeArgs {
                    component_runs: args.filled_runs.as_slice(),
                    width: args.width,
                    height: args.height,
                    active_labels: Some(args.active_labels.as_slice()),
                    runs: args.compact_runs,
                    dst: args.dst,
                },
                &mut scratch.materialize,
            )?;

        Ok(TraceForegroundRunGapFillCompactMaterializeCleanReport {
            mask_pixels: gap_report.mask_pixels,
            gap_closed_runs: gap_report.gap_closed_runs,
            fill_run_count: gap_report.fill_run_count,
            compact_run_count: materialize_report.run_count,
        })
    }
}

impl TraceByteMaskGapFillCleaner {
    pub fn new(config: TraceByteMaskGapFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskGapFillCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceByteMaskGapFillCleanArgs<'_, Run>,
        scratch: &mut TraceByteMaskGapFillCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskGapFillCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let gap_report =
            TraceCurrentByteMaskGapClosePublisher::new(TraceCurrentByteMaskGapClosePublishConfig {
                max_gap: self.config.max_gap,
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            })
            .apply(
                TraceCurrentByteMaskGapClosePublishArgs {
                    mask: &mut *args.mask,
                    width: args.width,
                    height: args.height,
                    runs: &mut *args.runs,
                    row_offsets: &mut *args.row_offsets,
                },
                &mut scratch.gap_close,
            )?;

        let fill_report = TraceForegroundRunFillCleaner::new(TraceForegroundRunFillCleanConfig {
            filter: self.config.filter,
        })
        .apply(
            TraceForegroundRunFillCleanArgs {
                mask: &mut *args.mask,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                external_labels: &mut *args.external_labels,
                filled_runs: &mut *args.filled_runs,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                active_labels: &mut *args.active_labels,
                cache_ready: &mut *args.cache_ready,
                cached_mask_pixels: &mut *args.cached_mask_pixels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceByteMaskGapFillCleanReport {
            source_mask_pixels: gap_report.source_mask_pixels,
            source_run_count: gap_report.source_run_count,
            gap_mask_pixels: gap_report.mask_pixels,
            gap_run_count: gap_report.run_count,
            mask_pixels: fill_report.mask_pixels,
            fill_run_count: fill_report.fill_run_count,
        })
    }
}

impl TraceByteMaskRunPublishCleaner {
    pub fn new(config: TraceByteMaskRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRunPublishCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceByteMaskRunPublishCleanArgs<'_, Run>,
        scratch: &mut TraceByteMaskRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskRunPublishCleanReport>
    where
        Run: ComponentRunSpanFromEntry,
    {
        if *args.runs_ready && args.row_offsets.len() == args.height + 1 {
            *args.cache_ready = true;
            return Ok(TraceByteMaskRunPublishCleanReport {
                mask_pixels: *args.cached_mask_pixels,
                run_count: args.runs.len(),
                cache_hit: true,
            });
        }

        let report = TraceCurrentByteMaskRunPublisher.apply(
            TraceCurrentByteMaskRunPublishArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                foreground_is_nonzero: self.config.foreground_is_nonzero,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.publish,
        )?;

        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;
        *args.runs_ready = true;

        Ok(TraceByteMaskRunPublishCleanReport {
            mask_pixels: report.mask_pixels,
            run_count: report.run_count,
            cache_hit: false,
        })
    }
}

impl TraceByteMaskRoiRunPublishCleaner {
    pub fn new(config: TraceByteMaskRoiRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRoiRunPublishCleanConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: TraceByteMaskRoiRunPublishCleanArgs<'_, Run, Roi>,
        scratch: &mut TraceByteMaskRoiRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskRoiRunPublishCleanReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: crate::ByteMaskRoiBounds,
    {
        let report = TraceCurrentByteMaskRoiRunPublisher.apply(
            TraceCurrentByteMaskRoiRunPublishArgs {
                mask: &mut *args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
                foreground_is_nonzero: self.config.foreground_is_nonzero,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.publish,
        )?;

        Ok(TraceByteMaskRoiRunPublishCleanReport {
            mask_pixels: report.mask_pixels,
            run_count: report.run_count,
        })
    }
}

impl TraceActiveCellByteMaskRunPublishCleaner {
    pub fn new(config: TraceActiveCellByteMaskRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceActiveCellByteMaskRunPublishCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceActiveCellByteMaskRunPublishCleanArgs<'_, Run>,
        scratch: &mut TraceActiveCellByteMaskRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceActiveCellByteMaskRunPublishCleanReport>
    where
        Run: ComponentRunSpanFromEntry,
    {
        let report = TraceActiveCellByteMaskRunPublisher.apply(
            TraceActiveCellByteMaskRunPublishArgs {
                mask: args.mask,
                active_cells: args.active_cells,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
                foreground_is_nonzero: self.config.foreground_is_nonzero,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.publish,
        )?;

        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;

        Ok(TraceActiveCellByteMaskRunPublishCleanReport {
            mask_pixels: report.mask_pixels,
            run_count: report.run_count,
        })
    }
}

impl TraceDualGridCachedThresholdRunPublishCleaner {
    pub fn new(config: TraceDualGridCachedThresholdRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdRunPublishCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        mut args: TraceDualGridCachedThresholdRunPublishCleanArgs<'_, Run>,
        scratch: &mut TraceDualGridCachedThresholdRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceDualGridCachedThresholdRunPublishCleanReport>
    where
        Run: ComponentRunSpanFromEntry + Copy,
    {
        args.runs.clear();
        args.row_offsets.resize(args.height + 1, 0);
        if self.config.clear_cache_before_publish {
            if let Some(cache_ready) = args.cache_ready {
                *cache_ready = false;
            }
            if let Some(cached_mask_pixels) = args.cached_mask_pixels.as_deref_mut() {
                *cached_mask_pixels = 0;
            }
        }
        if let Some(labels_ready) = args.labels_ready.as_deref_mut() {
            *labels_ready = false;
        }
        if let Some(labels_rooted) = args.labels_rooted.as_deref_mut() {
            *labels_rooted = false;
        }
        if let Some(bounds_ready) = args.bounds_ready.as_deref_mut() {
            *bounds_ready = false;
        }
        if let Some(geom_ready) = args.geom_ready.as_deref_mut() {
            *geom_ready = false;
        }
        if let Some(chains_ready) = args.chains_ready.as_deref_mut() {
            *chains_ready = false;
        }
        if let Some(extrema_ready) = args.extrema_ready.as_deref_mut() {
            *extrema_ready = false;
        }

        if args.width == 0 || args.height == 0 {
            args.row_offsets.fill(0);
            if let Some(runs_ready) = args.runs_ready {
                *runs_ready = true;
            }
            return Ok(TraceDualGridCachedThresholdRunPublishCleanReport {
                mask_pixels: 0,
                run_count: 0,
            });
        }

        let report = TraceDualGridCachedThresholdRunPublisher::new(
            TraceDualGridCachedThresholdRunPublishConfig {
                tile_size: self.config.tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                merge_gap: self.config.merge_gap,
            },
        )
        .publish(
            TraceDualGridCachedThresholdRunPublishArgs {
                gray: args.gray,
                mask: args.mask,
                active_cells: args.active_cells,
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.publish,
        )?;

        if let Some(cached_mask_pixels) = args.cached_mask_pixels {
            *cached_mask_pixels = report.mask_pixels;
        }
        if let Some(runs_ready) = args.runs_ready {
            *runs_ready = true;
        }

        Ok(TraceDualGridCachedThresholdRunPublishCleanReport {
            mask_pixels: report.mask_pixels,
            run_count: report.run_count,
        })
    }
}

impl TraceFastCellGridMaskBuildPublishCleaner {
    pub fn new(config: TraceFastCellGridMaskBuildPublishCleanConfig) -> EidosResult<Self> {
        TraceFastCellGridMaskBuildPublisher::new(TraceFastCellGridMaskBuildPublishConfig {
            mask_tile: config.mask_tile,
            count_tile: config.count_tile,
            threshold: config.threshold,
            min_range: config.min_range,
            background_radius: config.background_radius,
        })?;
        Ok(Self { config })
    }

    pub fn config(&self) -> TraceFastCellGridMaskBuildPublishCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceFastCellGridMaskBuildPublishCleanArgs<'_, Run>,
        scratch: &mut TraceFastCellGridMaskBuildPublishCleanScratch,
    ) -> EidosResult<TraceFastCellGridMaskBuildPublishCleanReport>
    where
        Run: BinaryRunEntry,
    {
        if self.config.clear_cache_before_publish {
            *args.cache_ready = false;
            *args.cached_mask_pixels = 0;
        }

        let report =
            TraceFastCellGridMaskBuildPublisher::new(TraceFastCellGridMaskBuildPublishConfig {
                mask_tile: self.config.mask_tile,
                count_tile: self.config.count_tile,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                background_radius: self.config.background_radius,
            })?
            .build_publish(
                TraceFastCellGridMaskBuildPublishArgs {
                    luma: args.luma,
                    width: args.width,
                    height: args.height,
                    tile_means: args.tile_means,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    count_grid: args.count_grid,
                    binary_runs: args.binary_runs,
                    row_offsets: args.row_offsets,
                },
                &mut scratch.build_publish,
            )?;

        if self.config.update_cached_mask_pixels {
            *args.cached_mask_pixels = report.mask_pixels;
        }

        Ok(report)
    }
}

impl TraceFastCellGridPrepareCleaner {
    pub fn new(config: TraceFastCellGridPrepareCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceFastCellGridPrepareCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        mut args: TraceFastCellGridPrepareCleanArgs<'_, Run>,
        _scratch: &mut TraceFastCellGridPrepareCleanScratch,
    ) -> TraceFastCellGridPrepareCleanReport {
        args.count_grid.clear();
        args.binary_runs.clear();
        args.row_offsets.clear();
        *args.cache_ready = false;
        *args.cached_mask_pixels = 0;
        if let Some(component_runs_ready) = args.component_runs_ready.as_deref_mut() {
            *component_runs_ready = false;
        }
        if let Some(component_labels_ready) = args.component_labels_ready.as_deref_mut() {
            *component_labels_ready = false;
        }
        if let Some(component_labels_rooted) = args.component_labels_rooted.as_deref_mut() {
            *component_labels_rooted = false;
        }
        if let Some(component_bounds_ready) = args.component_bounds_ready.as_deref_mut() {
            *component_bounds_ready = false;
        }
        if let Some(component_geom_ready) = args.component_geom_ready.as_deref_mut() {
            *component_geom_ready = false;
        }
        if let Some(component_chains_ready) = args.component_chains_ready.as_deref_mut() {
            *component_chains_ready = false;
        }
        if let Some(component_extrema_ready) = args.component_extrema_ready.as_deref_mut() {
            *component_extrema_ready = false;
        }
        TraceFastCellGridPrepareCleanReport
    }
}

impl TraceCountGridByteMaskMaterializeCleaner {
    pub fn new(config: TraceCountGridByteMaskMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCountGridByteMaskMaterializeCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceCountGridByteMaskMaterializeCleanArgs<'_>,
        scratch: &mut TraceCountGridByteMaskMaterializeCleanScratch,
    ) -> EidosResult<TraceCountGridByteMaskMaterializeCleanReport> {
        let report = TraceCountGridByteMaskMaterializer::new(self.config).apply(
            TraceCountGridByteMaskMaterializeArgs {
                mask: args.mask,
                counts: args.counts,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
            },
            &mut scratch.materialize,
        )?;

        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;

        Ok(report)
    }
}

impl TraceDualGridCachedThresholdCountEmitCleaner {
    pub fn new(config: TraceDualGridCachedThresholdCountEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdCountEmitCleanConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceDualGridCachedThresholdCountEmitCleanArgs<'_>,
        scratch: &mut TraceDualGridCachedThresholdCountEmitCleanScratch,
    ) -> EidosResult<TraceDualGridCachedThresholdCountEmitCleanReport> {
        let count_cols = if self.config.count_tile_size == 0 {
            0
        } else {
            args.width / self.config.count_tile_size
        };
        let count_rows = if self.config.count_tile_size == 0 {
            0
        } else {
            args.height / self.config.count_tile_size
        };
        let len = count_cols.saturating_mul(count_rows);
        args.counts.resize(len, 0);
        args.counts.fill(0);
        *args.cache_ready = false;
        *args.cached_mask_pixels = 0;
        if let Some(ready) = args.component_runs_ready {
            *ready = false;
        }
        if let Some(ready) = args.component_labels_ready {
            *ready = false;
        }
        if let Some(ready) = args.component_labels_rooted {
            *ready = false;
        }
        if let Some(ready) = args.component_bounds_ready {
            *ready = false;
        }
        if let Some(ready) = args.component_geom_ready {
            *ready = false;
        }
        if let Some(ready) = args.component_chains_ready {
            *ready = false;
        }
        if let Some(ready) = args.component_extrema_ready {
            *ready = false;
        }

        if args.width == 0 || args.height == 0 || count_cols == 0 || count_rows == 0 {
            return Ok(TraceDualGridCachedThresholdCountEmitCleanReport {
                mask_pixels: 0,
                count_cols,
                count_rows,
            });
        }

        let report = TraceDualGridCachedThresholdCountEmitter::new(
            TraceDualGridCachedThresholdCountEmitConfig {
                tile_size: self.config.tile_size,
                count_tile_size: self.config.count_tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                min_dark_pixels: self.config.min_dark_pixels,
                min_mixed_cell_range: self.config.min_mixed_cell_range,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountEmitArgs {
                gray: args.gray,
                counts: args.counts.as_mut_slice(),
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.emit,
        )?;

        *args.cached_mask_pixels = report.mask_pixels;
        Ok(TraceDualGridCachedThresholdCountEmitCleanReport {
            mask_pixels: report.mask_pixels,
            count_cols,
            count_rows,
        })
    }
}

impl TraceDualGridCachedThresholdCountMaskEmitCleaner {
    pub fn new(config: TraceDualGridCachedThresholdCountMaskEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceDualGridCachedThresholdCountMaskEmitCleanArgs<'_>,
        scratch: &mut TraceDualGridCachedThresholdCountMaskEmitCleanScratch,
    ) -> EidosResult<TraceDualGridCachedThresholdCountMaskEmitCleanReport> {
        let pixels = args.width.saturating_mul(args.height);
        let count_cols = if self.config.count_tile_size == 0 {
            0
        } else {
            args.width / self.config.count_tile_size
        };
        let count_rows = if self.config.count_tile_size == 0 {
            0
        } else {
            args.height / self.config.count_tile_size
        };
        args.mask.resize(pixels, 0);
        args.mask.fill(0);
        args.counts.resize(count_cols.saturating_mul(count_rows), 0);
        args.counts.fill(0);

        if args.width == 0 || args.height == 0 || count_cols == 0 || count_rows == 0 {
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceDualGridCachedThresholdCountMaskEmitCleanReport {
                mask_pixels: 0,
                count_cols,
                count_rows,
            });
        }

        let report = TraceDualGridCachedThresholdCountMaskEmitter::new(
            TraceDualGridCachedThresholdCountMaskEmitConfig {
                tile_size: self.config.tile_size,
                count_tile_size: self.config.count_tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                parallel: self.config.parallel,
                parallel_min_pixels: self.config.parallel_min_pixels,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountMaskEmitArgs {
                gray: args.gray,
                mask: args.mask.as_mut_slice(),
                counts: args.counts.as_mut_slice(),
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
            },
            &mut scratch.emit,
        )?;

        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;

        Ok(TraceDualGridCachedThresholdCountMaskEmitCleanReport {
            mask_pixels: report.mask_pixels,
            count_cols,
            count_rows,
        })
    }
}

impl TraceRegularGridCachedThresholdMaskEmitCleaner {
    pub fn new(config: TraceRegularGridCachedThresholdMaskEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceRegularGridCachedThresholdMaskEmitCleanConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceRegularGridCachedThresholdMaskEmitCleanArgs<'_>,
        scratch: &mut TraceRegularGridCachedThresholdMaskEmitCleanScratch,
    ) -> EidosResult<TraceRegularGridCachedThresholdMaskEmitCleanReport> {
        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(0);

        if args.width == 0 || args.height == 0 {
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceRegularGridCachedThresholdMaskEmitCleanReport { mask_pixels: 0 });
        }

        let report = TraceRegularGridCachedThresholdMaskEmitter::new(
            TraceRegularGridCachedThresholdMaskEmitConfig {
                tile_size: self.config.tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
            },
        )
        .emit(
            TraceRegularGridCachedThresholdMaskEmitArgs {
                gray: args.gray,
                mask: args.mask.as_mut_slice(),
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
            },
            &mut scratch.emit,
        )?;

        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;
        Ok(TraceRegularGridCachedThresholdMaskEmitCleanReport {
            mask_pixels: report.mask_pixels,
        })
    }
}

impl TraceDualGridCachedThresholdMaskEmitCleaner {
    pub fn new(config: TraceDualGridCachedThresholdMaskEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdMaskEmitCleanConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceDualGridCachedThresholdMaskEmitCleanArgs<'_>,
        scratch: &mut TraceDualGridCachedThresholdMaskEmitCleanScratch,
    ) -> EidosResult<TraceDualGridCachedThresholdMaskEmitCleanReport> {
        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(0);

        if args.width == 0 || args.height == 0 {
            *args.cache_ready = true;
            *args.cached_mask_pixels = 0;
            return Ok(TraceDualGridCachedThresholdMaskEmitCleanReport { mask_pixels: 0 });
        }

        let report = TraceDualGridCachedThresholdMaskEmitter::new(
            TraceDualGridCachedThresholdMaskEmitConfig {
                tile_size: self.config.tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                parallel: self.config.parallel,
                parallel_min_pixels: self.config.parallel_min_pixels,
            },
        )
        .emit(
            TraceDualGridCachedThresholdMaskEmitArgs {
                gray: args.gray,
                mask: args.mask.as_mut_slice(),
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
            },
            &mut scratch.emit,
        )?;

        *args.cache_ready = true;
        *args.cached_mask_pixels = report.mask_pixels;
        Ok(TraceDualGridCachedThresholdMaskEmitCleanReport {
            mask_pixels: report.mask_pixels,
        })
    }
}

impl TraceDualGridThresholdRunPublishCleaner {
    pub fn new(config: TraceDualGridThresholdRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridThresholdRunPublishCleanConfig {
        self.config
    }

    pub fn publish<R>(
        &self,
        args: TraceDualGridThresholdRunPublishCleanArgs<'_, R>,
        scratch: &mut TraceDualGridThresholdRunPublishCleanScratch<R>,
    ) -> EidosResult<TraceDualGridThresholdRunPublishCleanReport>
    where
        R: ComponentRunSpanFromEntry + Copy,
    {
        args.runs.clear();
        args.row_offsets.resize(args.height + 1, 0);
        args.active_cells.clear();

        if args.width == 0 || args.height == 0 || args.y_start >= args.y_end {
            args.row_offsets.fill(0);
            *args.runs_ready = true;
            return Ok(TraceDualGridThresholdRunPublishCleanReport {
                mask_pixels: 0,
                run_count: 0,
            });
        }

        let report = TraceDualGridThresholdRunPublisher::new(self.config).publish(
            TraceDualGridThresholdRunPublishArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: args.y_start,
                y_end: args.y_end,
                active_cells_source: args.active_cells_source,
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
                active_cells: args.active_cells,
            },
            &mut scratch.publish,
        )?;
        *args.runs_ready = true;
        Ok(report)
    }
}

impl TraceDualGridThresholdTwoBandRunPublishCleaner {
    pub fn new(config: TraceDualGridThresholdTwoBandRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridThresholdTwoBandRunPublishCleanConfig {
        self.config
    }

    pub fn publish<R>(
        &self,
        args: TraceDualGridThresholdTwoBandRunPublishCleanArgs<'_, R>,
        scratch: &mut TraceDualGridThresholdTwoBandRunPublishCleanScratch<R>,
    ) -> EidosResult<TraceDualGridThresholdTwoBandRunPublishCleanReport>
    where
        R: ComponentRunSpanFromEntry + Copy + Send,
    {
        args.runs.clear();
        args.row_offsets.clear();
        args.active_cells.clear();
        args.spill_runs.clear();
        args.spill_row_offsets.clear();
        args.spill_active_cells.clear();

        if args.width == 0 || args.height == 0 || args.split_y == 0 || args.split_y >= args.height {
            args.row_offsets.resize(args.height + 1, 0);
            *args.runs_ready = true;
            return Ok(TraceDualGridThresholdTwoBandRunPublishCleanReport {
                mask_pixels: 0,
                run_count: 0,
            });
        }

        let report = TraceDualGridThresholdTwoBandRunPublisher::new(self.config).publish(
            TraceDualGridThresholdTwoBandRunPublishArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                split_y: args.split_y,
                active_cells_source: args.active_cells_source,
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
                active_cells: args.active_cells,
                spill_runs: args.spill_runs,
                spill_row_offsets: args.spill_row_offsets,
                spill_active_cells: args.spill_active_cells,
            },
            &mut scratch.publish,
        )?;
        *args.runs_ready = true;
        Ok(report)
    }
}

impl TraceDualGridCachedRowrunPublishCleaner {
    pub fn new(config: TraceDualGridCachedRowrunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedRowrunPublishCleanConfig {
        self.config
    }

    pub fn publish<R>(
        &self,
        args: TraceDualGridCachedRowrunPublishCleanArgs<'_, R>,
        scratch: &mut TraceDualGridCachedRowrunPublishCleanScratch<R>,
    ) -> EidosResult<TraceDualGridCachedRowrunPublishCleanReport>
    where
        R: ComponentRunSpanFromEntry + Copy + Send,
    {
        if let Some(split_y) = args.split_y {
            let report = TraceDualGridThresholdTwoBandRunPublishCleaner::new(
                self.config.threshold.two_band_config(),
            )
            .publish(
                TraceDualGridThresholdTwoBandRunPublishCleanArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    split_y,
                    active_cells_source: None,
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
                    active_cells: args.active_cells,
                    spill_runs: args.spill_runs,
                    spill_row_offsets: args.spill_row_offsets,
                    spill_active_cells: args.spill_active_cells,
                    runs_ready: args.runs_ready,
                },
                &mut scratch.two_band,
            )?;
            return Ok(TraceDualGridCachedRowrunPublishCleanReport {
                mask_pixels: report.mask_pixels,
                run_count: report.run_count,
                two_band: true,
            });
        }

        let report = TraceDualGridThresholdRunPublishCleaner::new(self.config.threshold).publish(
            TraceDualGridThresholdRunPublishCleanArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: 0,
                y_end: args.height,
                active_cells_source: None,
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
                active_cells: args.active_cells,
                runs_ready: args.runs_ready,
            },
            &mut scratch.single,
        )?;
        args.spill_runs.clear();
        args.spill_row_offsets.clear();
        args.spill_active_cells.clear();
        Ok(TraceDualGridCachedRowrunPublishCleanReport {
            mask_pixels: report.mask_pixels,
            run_count: report.run_count,
            two_band: false,
        })
    }
}

impl TraceCachedGridRowrunEmitCleaner {
    pub fn new(config: TraceCachedGridRowrunEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCachedGridRowrunEmitCleanConfig {
        self.config
    }

    pub fn emit<R>(
        &self,
        args: TraceCachedGridRowrunEmitCleanArgs<'_, R>,
        scratch: &mut TraceCachedGridRowrunEmitCleanScratch<R>,
    ) -> EidosResult<TraceCachedGridRowrunEmitCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy + Send,
    {
        if args.width == 0 || args.height == 0 {
            args.runs.clear();
            args.row_offsets.resize(args.height + 1, 0);
            args.row_offsets.fill(0);
            *args.runs_ready = true;
            return Ok(TraceCachedGridRowrunEmitCleanReport {
                handled: true,
                mask_pixels: 0,
            });
        }

        if self.config.label_direct && self.config.parallel_direct {
            return Ok(TraceCachedGridRowrunEmitCleanReport {
                handled: false,
                mask_pixels: 0,
            });
        }

        if self.config.label_direct {
            let report = TraceDualGridThresholdFullLabelCleaner::new(
                self.config.threshold.full_label_config(),
            )
            .apply(
                TraceDualGridThresholdFullLabelCleanArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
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
                    x0: self.config.bound_direct.then_some(args.x0).flatten(),
                    y0: self.config.bound_direct.then_some(args.y0).flatten(),
                    x1: self.config.bound_direct.then_some(args.x1).flatten(),
                    y1: self.config.bound_direct.then_some(args.y1).flatten(),
                    pixels: self.config.bound_direct.then_some(args.pixels).flatten(),
                    runs_ready: args.runs_ready,
                    labels_ready: args.labels_ready,
                    labels_rooted: args.labels_rooted,
                    bounds_ready: args.bounds_ready,
                    geom_ready: args.geom_ready,
                    chains_ready: args.chains_ready,
                    extrema_ready: args.extrema_ready,
                },
                &mut scratch.full_label,
            )?;
            return Ok(TraceCachedGridRowrunEmitCleanReport {
                handled: true,
                mask_pixels: report.mask_pixels,
            });
        }

        let split_y = if self.config.parallel_direct && self.config.threshold.tile_size >= 2 {
            let half_tile = self.config.threshold.tile_size / 2;
            let split_y = ((args.height / 2) / half_tile) * half_tile;
            (args.width.saturating_mul(args.height) >= self.config.parallel_min_pixels
                && split_y != 0
                && split_y < args.height)
                .then_some(split_y)
        } else {
            None
        };
        let report = TraceDualGridCachedRowrunPublishCleaner::new(
            TraceDualGridCachedRowrunPublishCleanConfig {
                threshold: self.config.threshold.rowrun_config(),
            },
        )
        .publish(
            TraceDualGridCachedRowrunPublishCleanArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                split_y,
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
                active_cells: args.active_cells,
                spill_runs: args.spill_runs,
                spill_row_offsets: args.spill_row_offsets,
                spill_active_cells: args.spill_active_cells,
                runs_ready: args.runs_ready,
            },
            &mut scratch.rowrun,
        )?;
        Ok(TraceCachedGridRowrunEmitCleanReport {
            handled: true,
            mask_pixels: report.mask_pixels,
        })
    }
}

impl TraceFullLabelRootRelabelCleaner {
    pub fn new(config: TraceFullLabelRootRelabelCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceFullLabelRootRelabelCleanConfig {
        self.config
    }

    pub fn emit<R>(
        &self,
        args: TraceFullLabelRootRelabelCleanArgs<'_, R>,
        scratch: &mut TraceFullLabelRootRelabelCleanScratch<R>,
    ) -> EidosResult<TraceFullLabelRootRelabelCleanReport>
    where
        R: ComponentRunSpanEntry
            + ComponentRunSpanFromEntry
            + ComponentRunSpanMutEntry
            + Copy
            + Send,
    {
        let effective_relabel_bounds =
            self.config.relabel_roots && self.config.relabel_bounds && !self.config.build_bounds;
        let label_report =
            TraceDualGridThresholdFullLabelCleaner::new(self.config.threshold.full_label_config())
                .apply(
                    TraceDualGridThresholdFullLabelCleanArgs {
                        gray: args.gray,
                        width: args.width,
                        height: args.height,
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
                        x0: self.config.build_bounds.then_some(args.x0),
                        y0: self.config.build_bounds.then_some(args.y0),
                        x1: self.config.build_bounds.then_some(args.x1),
                        y1: self.config.build_bounds.then_some(args.y1),
                        pixels: self.config.build_bounds.then_some(args.pixels),
                        runs_ready: args.runs_ready,
                        labels_ready: args.labels_ready,
                        labels_rooted: args.labels_rooted,
                        bounds_ready: args.bounds_ready,
                        geom_ready: args.geom_ready,
                        chains_ready: args.chains_ready,
                        extrema_ready: args.extrema_ready,
                    },
                    &mut scratch.full_label,
                )?;

        if self.config.relabel_roots {
            if effective_relabel_bounds {
                ComponentBoundsPrepareCleaner::new(ComponentBoundsPrepareConfig {
                    clear_touched_roots: true,
                })
                .prepare(
                    ComponentBoundsPrepareCleanArgs {
                        label_count: args.parent.len(),
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        touched_roots: args.touched_roots,
                    },
                    ComponentBoundsPrepareMode::Full {
                        width: args.width,
                        height: args.height,
                    },
                    &mut ComponentBoundsPrepareScratch,
                );
            }
            let bounds =
                effective_relabel_bounds.then_some(TraceComponentRunRootRelabelBoundsCleanArgs {
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                    touched_roots: args.touched_roots,
                });
            TraceComponentRunRootRelabelCleanRelabeler::default().apply(
                TraceComponentRunRootRelabelCleanArgs {
                    runs: args.runs,
                    label_offset: 0,
                    parent: args.parent,
                    compress_parent: true,
                    labels_compressed: true,
                    frame_height: args.height,
                    bounds,
                    packed_runs: args.packed_runs,
                },
                &mut scratch.root_relabel,
            )?;
            *args.labels_rooted = true;
            if !self.config.post_compact {
                *args.bounds_ready = self.config.build_bounds || effective_relabel_bounds;
            }
        }

        Ok(TraceFullLabelRootRelabelCleanReport {
            mask_pixels: label_report.mask_pixels,
            relabeled: self.config.relabel_roots,
        })
    }
}

impl TraceTwoRangeFastBoundsRelabelCleaner {
    pub fn new(config: TraceTwoRangeFastBoundsRelabelCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceTwoRangeFastBoundsRelabelCleanConfig {
        self.config
    }

    pub fn relabel<R>(
        &self,
        args: TraceTwoRangeFastBoundsRelabelCleanArgs<'_, R>,
        scratch: &mut TraceTwoRangeFastBoundsRelabelCleanScratch,
    ) -> EidosResult<TraceTwoRangeFastBoundsRelabelCleanReport>
    where
        R: ComponentRunSpanMutEntry,
    {
        args.bottom_touched_roots.clear();
        ComponentBoundsPrepareCleaner::default().prepare(
            ComponentBoundsPrepareCleanArgs {
                label_count: args.parent.len(),
                x0: &mut *args.bottom_x0,
                y0: &mut *args.bottom_y0,
                x1: &mut *args.bottom_x1,
                y1: &mut *args.bottom_y1,
                pixels: &mut *args.bottom_pixels,
                touched_roots: &mut *args.bottom_touched_roots,
            },
            if self.config.skip_bottom_bounds_prefill {
                ComponentBoundsPrepareMode::Zeroed
            } else {
                ComponentBoundsPrepareMode::Full {
                    width: args.width,
                    height: args.height,
                }
            },
            &mut ComponentBoundsPrepareScratch,
        );

        let top_run_len = args.top_run_len.min(args.runs.len());
        let (top_slice, bottom_slice) = args.runs.split_at_mut(top_run_len);
        ComponentRunEntryRelabelBoundsCleaner::default().apply(
            ComponentRunEntryRelabelBoundsCleanArgs {
                runs: top_slice,
                label_offset: 0,
                parent: args.parent,
                width: args.width,
                height: args.height,
                x0: &mut *args.top_x0,
                y0: &mut *args.top_y0,
                x1: &mut *args.top_x1,
                y1: &mut *args.top_y1,
                pixels: &mut *args.top_pixels,
                touched_roots: &mut *args.top_touched_roots,
            },
            &mut scratch.top_relabel,
        )?;
        ComponentRunEntryRelabelBoundsCleaner::default().apply(
            ComponentRunEntryRelabelBoundsCleanArgs {
                runs: bottom_slice,
                label_offset: args.top_label_len,
                parent: args.parent,
                width: args.width,
                height: args.height,
                x0: &mut *args.bottom_x0,
                y0: &mut *args.bottom_y0,
                x1: &mut *args.bottom_x1,
                y1: &mut *args.bottom_y1,
                pixels: &mut *args.bottom_pixels,
                touched_roots: &mut *args.bottom_touched_roots,
            },
            &mut scratch.bottom_relabel,
        )?;
        ComponentBoundsMergeCleaner::default().apply(
            ComponentBoundsMergeCleanArgs {
                src_touched_roots: args.bottom_touched_roots.as_slice(),
                src_x0: &*args.bottom_x0,
                src_y0: &*args.bottom_y0,
                src_x1: &*args.bottom_x1,
                src_y1: &*args.bottom_y1,
                src_pixels: &*args.bottom_pixels,
                dst_x0: &mut *args.top_x0,
                dst_y0: &mut *args.top_y0,
                dst_x1: &mut *args.top_x1,
                dst_y1: &mut *args.top_y1,
                dst_pixels: &mut *args.top_pixels,
                dst_touched_roots: &mut *args.top_touched_roots,
            },
            &mut scratch.bounds_merge,
        )?;
        Ok(TraceTwoRangeFastBoundsRelabelCleanReport {
            top_run_count: top_run_len,
            bottom_run_count: args.runs.len().saturating_sub(top_run_len),
            touched_root_count: args.top_touched_roots.len(),
        })
    }
}

impl TraceTwoRangeFastBoundsRelabelBottomDrainCleaner {
    pub fn new(config: TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig {
        self.config
    }

    pub fn relabel<R>(
        &self,
        args: TraceTwoRangeFastBoundsRelabelBottomDrainCleanArgs<'_, R>,
        scratch: &mut TraceTwoRangeFastBoundsRelabelBottomDrainCleanScratch,
    ) -> EidosResult<TraceTwoRangeFastBoundsRelabelBottomDrainCleanReport>
    where
        R: ComponentRunSpanMutEntry,
    {
        let mut bottom_touched_roots = ComponentTouchedRootListDrainer::default()
            .drain(
                ComponentTouchedRootListDrainArgs {
                    touched_roots: args.bottom_touched_roots,
                },
                &mut scratch.drain,
            )
            .touched_roots;
        let relabel = TraceTwoRangeFastBoundsRelabelCleaner::new(self.config).relabel(
            TraceTwoRangeFastBoundsRelabelCleanArgs {
                runs: args.runs,
                top_run_len: args.top_run_len,
                top_label_len: args.top_label_len,
                parent: args.parent,
                width: args.width,
                height: args.height,
                top_x0: args.top_x0,
                top_y0: args.top_y0,
                top_x1: args.top_x1,
                top_y1: args.top_y1,
                top_pixels: args.top_pixels,
                top_touched_roots: args.top_touched_roots,
                bottom_x0: args.bottom_x0,
                bottom_y0: args.bottom_y0,
                bottom_x1: args.bottom_x1,
                bottom_y1: args.bottom_y1,
                bottom_pixels: args.bottom_pixels,
                bottom_touched_roots: &mut bottom_touched_roots,
            },
            &mut scratch.relabel,
        )?;
        let bottom_touched_root_count = bottom_touched_roots.len();
        *args.bottom_touched_roots = bottom_touched_roots;
        Ok(TraceTwoRangeFastBoundsRelabelBottomDrainCleanReport {
            relabel,
            bottom_touched_root_count,
        })
    }
}

impl TraceDualGridThresholdFullLabelCleaner {
    pub fn new(config: TraceDualGridThresholdFullLabelCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridThresholdFullLabelCleanConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        mut args: TraceDualGridThresholdFullLabelCleanArgs<'_, R>,
        scratch: &mut TraceDualGridThresholdFullLabelCleanScratch<R>,
    ) -> EidosResult<TraceDualGridThresholdFullLabelCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        args.runs.clear();
        args.row_offsets.resize(args.height + 1, 0);
        args.parent.clear();
        if let Some(x0) = args.x0.as_deref_mut() {
            x0.clear();
        }
        if let Some(y0) = args.y0.as_deref_mut() {
            y0.clear();
        }
        if let Some(x1) = args.x1.as_deref_mut() {
            x1.clear();
        }
        if let Some(y1) = args.y1.as_deref_mut() {
            y1.clear();
        }
        if let Some(pixels) = args.pixels.as_deref_mut() {
            pixels.clear();
        }

        if args.width == 0 || args.height == 0 {
            args.row_offsets.fill(0);
            *args.runs_ready = true;
            *args.labels_ready = true;
            *args.labels_rooted = false;
            *args.bounds_ready = args.x0.is_some()
                && args.y0.is_some()
                && args.x1.is_some()
                && args.y1.is_some()
                && args.pixels.is_some();
            if let Some(ready) = args.geom_ready {
                *ready = false;
            }
            if let Some(ready) = args.chains_ready {
                *ready = false;
            }
            if let Some(ready) = args.extrema_ready {
                *ready = false;
            }
            return Ok(TraceDualGridThresholdFullLabelCleanReport {
                mask_pixels: 0,
                run_count: 0,
                label_count: 0,
            });
        }

        let bounds_requested = args.x0.is_some()
            && args.y0.is_some()
            && args.x1.is_some()
            && args.y1.is_some()
            && args.pixels.is_some();
        let report = TraceDualGridThresholdFullLabeler::new(self.config).apply(
            TraceDualGridThresholdFullLabelArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                active_cells: args.active_cells,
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
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.label,
        )?;
        *args.runs_ready = true;
        *args.labels_ready = true;
        *args.labels_rooted = false;
        *args.bounds_ready = bounds_requested;
        if let Some(ready) = args.geom_ready {
            *ready = false;
        }
        if let Some(ready) = args.chains_ready {
            *ready = false;
        }
        if let Some(ready) = args.extrema_ready {
            *ready = false;
        }
        Ok(report)
    }
}

impl TraceDualGridRoiCellThresholdRunPublishCleaner {
    pub fn new(config: TraceDualGridRoiCellThresholdRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridRoiCellThresholdRunPublishCleanConfig {
        self.config
    }

    pub fn publish<Run, Roi>(
        &self,
        args: TraceDualGridRoiCellThresholdRunPublishCleanArgs<'_, Run, Roi>,
        scratch: &mut TraceDualGridRoiCellThresholdRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceDualGridRoiCellThresholdRunPublishCleanReport>
    where
        Roi: ByteMaskRoiBounds,
        Run: ComponentRunSpanFromEntry + Copy,
    {
        args.runs.clear();
        args.row_offsets.resize(args.height + 1, 0);

        if args.width == 0 || args.height == 0 || args.rois.is_empty() {
            args.row_offsets.fill(0);
            *args.cached_mask_pixels = 0;
            *args.runs_ready = true;
            return Ok(TraceDualGridRoiCellThresholdRunPublishCleanReport {
                mask_pixels: 0,
                run_count: 0,
            });
        }

        let report = TraceDualGridRoiCellThresholdRunPublisher::new(self.config).publish(
            TraceDualGridRoiCellThresholdRunPublishArgs {
                gray: args.gray,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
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
            },
            &mut scratch.publish,
        )?;
        *args.cached_mask_pixels = report.mask_pixels;
        *args.runs_ready = true;
        Ok(report)
    }
}

impl TraceDualGridCachedRoiRowrunPublishCleaner {
    pub fn new(config: TraceDualGridCachedRoiRowrunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedRoiRowrunPublishCleanConfig {
        self.config
    }

    pub fn publish<Run, Roi>(
        &self,
        args: TraceDualGridCachedRoiRowrunPublishCleanArgs<'_, Run, Roi>,
        scratch: &mut TraceDualGridCachedRoiRowrunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceDualGridCachedRoiRowrunPublishCleanReport>
    where
        Roi: ByteMaskRoiBounds,
        Run: ComponentRunSpanFromEntry + Copy,
    {
        TraceDualGridRoiCellThresholdRunPublishCleaner::new(self.config).publish(
            TraceDualGridRoiCellThresholdRunPublishCleanArgs {
                gray: args.gray,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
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
                cached_mask_pixels: args.cached_mask_pixels,
                runs_ready: args.runs_ready,
            },
            &mut scratch.roi,
        )
    }
}

impl TraceDualGridCachedRoiRowrunLabelCleaner {
    pub fn new(config: TraceDualGridCachedRoiRowrunLabelCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedRoiRowrunLabelCleanConfig {
        self.config
    }

    pub fn publish<Run, RowRun, Roi>(
        &self,
        args: TraceDualGridCachedRoiRowrunLabelCleanArgs<'_, Run, RowRun, Roi>,
        scratch: &mut TraceDualGridCachedRoiRowrunLabelCleanScratch<Run>,
    ) -> EidosResult<TraceDualGridCachedRoiRowrunLabelCleanReport>
    where
        Roi: ByteMaskRoiBounds,
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        *args.mask_ready = false;
        *args.cached_mask_pixels = 0;
        *args.runs_ready = false;
        *args.labels_ready = false;
        *args.labels_rooted = false;
        *args.bounds_ready = false;
        *args.geom_ready = false;
        *args.chains_ready = false;
        *args.extrema_ready = false;
        if args.width == 0 || args.height == 0 || args.rois.is_empty() {
            args.runs.clear();
            args.row_offsets.resize(args.height + 1, 0);
            args.row_offsets.fill(0);
            *args.runs_ready = true;
            return Ok(TraceDualGridCachedRoiRowrunLabelCleanReport::default());
        }

        let publish = TraceDualGridCachedRoiRowrunPublishCleaner::new(self.config.publish)
            .publish(
                TraceDualGridCachedRoiRowrunPublishCleanArgs {
                    gray: args.gray,
                    rois: args.rois,
                    width: args.width,
                    height: args.height,
                    pad: args.pad,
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
                    cached_mask_pixels: args.cached_mask_pixels,
                    runs_ready: args.runs_ready,
                },
                &mut scratch.publish,
            )?;

        let label = if self.config.label_runs {
            Some(
                TraceCurrentComponentRunFullLabelCleaner::new(
                    TraceCurrentComponentRunFullLabelCleanConfig::default(),
                )
                .apply(
                    TraceCurrentComponentRunFullLabelCleanArgs {
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        width: args.width,
                        height: args.height,
                        parent: args.parent,
                        x0: Some(args.x0),
                        y0: Some(args.y0),
                        x1: Some(args.x1),
                        y1: Some(args.y1),
                        pixels: Some(args.pixels),
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        labels_ready: args.labels_ready,
                        labels_rooted: args.labels_rooted,
                        bounds_ready: args.bounds_ready,
                    },
                    &mut scratch.label,
                )?,
            )
        } else {
            None
        };

        Ok(TraceDualGridCachedRoiRowrunLabelCleanReport { publish, label })
    }
}

impl TraceCachedRowrunReadyStateCleaner {
    pub fn new(config: TraceCachedRowrunReadyStateCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCachedRowrunReadyStateCleanConfig {
        self.config
    }

    pub fn compute(
        &self,
        args: TraceCachedRowrunReadyStateCleanArgs,
        _scratch: &mut TraceCachedRowrunReadyStateCleanScratch,
    ) -> TraceCachedRowrunReadyStateCleanReport {
        let labels_rooted = args.labels_rooted && args.relabel_roots;
        let prebuilt_extrema =
            args.prebuild_geom || (args.prebuild_chains && args.prebuild_chain_extrema);
        TraceCachedRowrunReadyStateCleanReport {
            runs_ready: true,
            labels_ready: true,
            labels_rooted,
            bounds_ready: args.bounds_requested
                || args.lean_bounds
                || (labels_rooted && args.relabel_bounds)
                || args.post_compact
                || args.geom_ready
                || args.chains_ready,
            geom_ready: args.prebuild_geom && args.geom_ready,
            chains_ready: args.prebuild_chains && args.chains_ready,
            extrema_ready: prebuilt_extrema && args.extrema_ready,
        }
    }

    pub fn apply(
        &self,
        args: TraceCachedRowrunReadyStateApplyCleanArgs<'_>,
        scratch: &mut TraceCachedRowrunReadyStateCleanScratch,
    ) -> TraceCachedRowrunReadyStateCleanReport {
        let report = self.compute(args.state, scratch);
        *args.runs_ready = report.runs_ready;
        *args.labels_ready = report.labels_ready;
        *args.labels_rooted = report.labels_rooted;
        *args.bounds_ready = report.bounds_ready;
        *args.geom_ready = report.geom_ready;
        *args.chains_ready = report.chains_ready;
        *args.extrema_ready = report.extrema_ready;
        report
    }
}

impl TraceCachedRowrunEmptyFrameResetCleaner {
    pub fn new(config: TraceCachedRowrunEmptyFrameResetCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCachedRowrunEmptyFrameResetCleanConfig {
        self.config
    }

    pub fn reset<R>(
        &self,
        args: TraceCachedRowrunEmptyFrameResetCleanArgs<'_, R>,
        _scratch: &mut TraceCachedRowrunEmptyFrameResetCleanScratch,
    ) -> TraceCachedRowrunEmptyFrameResetCleanReport {
        let _ = self.config;
        let cleared_runs = !args.runs.is_empty();
        args.runs.clear();
        args.row_offsets.resize(args.height + 1, 0);
        *args.runs_ready = true;
        TraceCachedRowrunEmptyFrameResetCleanReport {
            height: args.height,
            row_offsets_len: args.row_offsets.len(),
            cleared_runs,
            runs_ready: *args.runs_ready,
        }
    }
}

impl Default for TraceCachedRowrunEmptyFrameResetCleaner {
    fn default() -> Self {
        Self::new(TraceCachedRowrunEmptyFrameResetCleanConfig)
    }
}

impl TraceDualGridDirectCellGateCleaner {
    pub fn new(config: TraceDualGridDirectCellGateCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellGateCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceDualGridDirectCellGateCleanArgs<'_>,
        scratch: &mut TraceDualGridDirectCellGateCleanScratch,
    ) -> EidosResult<TraceDualGridDirectCellGateCleanReport> {
        args.keep_cells.clear();
        if args.width == 0 || args.height == 0 || args.tile_size == 0 {
            return Ok(TraceDualGridDirectCellGateCleanReport::default());
        }

        TraceDualGridDirectCellGate::default().apply(
            TraceDualGridDirectCellGateArgs {
                gray: args.gray,
                keep_cells: args.keep_cells,
                width: args.width,
                height: args.height,
                tile_size: args.tile_size,
                threshold: args.threshold,
                min_range: args.min_range,
                min_box_area: self.config.min_box_area,
                min_component_cells: self.config.min_component_cells,
                min_fill_x1000: self.config.min_fill_x1000,
                max_aspect_x100: self.config.max_aspect_x100,
                halo_cells: self.config.halo_cells,
                min_dark_pixels: self.config.min_dark_pixels,
                min_mixed_cell_range: self.config.min_mixed_cell_range,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.gate,
        )
    }
}

impl TraceComponentRunEntryByteMaskMaterializeCleaner {
    pub fn new(config: TraceComponentRunEntryByteMaskMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunEntryByteMaskMaterializeCleanConfig {
        self.config
    }

    pub fn apply<R, F>(
        &self,
        args: TraceComponentRunEntryByteMaskMaterializeCleanArgs<'_, R, F>,
        scratch: &mut TraceComponentRunEntryByteMaskMaterializeCleanScratch,
    ) -> EidosResult<TraceComponentRunEntryByteMaskMaterializeCleanReport>
    where
        R: ComponentRunSpanEntry,
        F: ComponentRunSpanEntry,
    {
        let report = if args.runs.is_empty() && !args.fallback_runs.is_empty() {
            ComponentRunEntryByteMaskMaterializer::new(self.config).apply(
                ComponentRunEntryByteMaskMaterializeArgs {
                    mask: args.mask,
                    runs: args.fallback_runs,
                    width: args.width,
                    height: args.height,
                    active_labels: args.active_labels,
                },
                &mut scratch.materialize,
            )?
        } else {
            ComponentRunEntryByteMaskMaterializer::new(self.config).apply(
                ComponentRunEntryByteMaskMaterializeArgs {
                    mask: args.mask,
                    runs: args.runs,
                    width: args.width,
                    height: args.height,
                    active_labels: args.active_labels,
                },
                &mut scratch.materialize,
            )?
        };
        *args.cache_ready = true;
        if let Some(cached_mask_pixels) = args.cached_mask_pixels {
            *cached_mask_pixels = report.mask_pixels;
        }
        Ok(report)
    }
}

impl TraceCurrentComponentRunFullLabelCleaner {
    pub fn new(config: TraceCurrentComponentRunFullLabelCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentComponentRunFullLabelCleanConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentComponentRunFullLabelCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentComponentRunFullLabelCleanScratch<R>,
    ) -> EidosResult<TraceCurrentComponentRunFullLabelCleanReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let bounds_requested = args.x0.is_some()
            && args.y0.is_some()
            && args.x1.is_some()
            && args.y1.is_some()
            && args.pixels.is_some();
        let report = TraceCurrentComponentRunFullLabeler::new(self.config).apply(
            TraceCurrentComponentRunFullLabelArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
            },
            &mut scratch.label,
        )?;
        *args.labels_ready = true;
        *args.labels_rooted = true;
        *args.bounds_ready = bounds_requested;
        Ok(report)
    }
}

impl TraceByteMaskRunComponentsCleaner {
    pub fn new(config: TraceByteMaskRunComponentsCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRunComponentsCleanConfig {
        self.config
    }

    pub fn apply<Run, RowRun>(
        &self,
        args: TraceByteMaskRunComponentsCleanArgs<'_, Run, RowRun>,
        scratch: &mut TraceByteMaskRunComponentsCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskRunComponentsCleanReport>
    where
        Run: ComponentRunSpanFromEntry + Copy,
    {
        TraceCurrentByteMaskRunComponentsPublisher::new(self.config).apply(
            TraceCurrentByteMaskRunComponentsPublishArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                parent: args.parent,
                runs: args.runs,
                row_offsets: args.row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
            },
            &mut scratch.publish,
        )
    }
}

impl TraceByteMaskRoiGapFillCleaner {
    pub fn new(config: TraceByteMaskRoiGapFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRoiGapFillCleanConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: TraceByteMaskRoiGapFillCleanArgs<'_, Run, Roi>,
        scratch: &mut TraceByteMaskRoiGapFillCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskRoiGapFillCleanReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
        Roi: crate::ByteMaskRoiBounds,
    {
        let gap_report = TraceCurrentByteMaskRoiGapClosePublisher::new(
            TraceCurrentByteMaskRoiGapClosePublishConfig {
                max_gap: self.config.max_gap,
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            },
        )
        .apply(
            TraceCurrentByteMaskRoiGapClosePublishArgs {
                mask: &mut *args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.gap_close,
        )?;

        let fill_report = TraceForegroundRunFillCleaner::new(TraceForegroundRunFillCleanConfig {
            filter: self.config.filter,
        })
        .apply(
            TraceForegroundRunFillCleanArgs {
                mask: &mut *args.mask,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                width: args.width,
                height: args.height,
                parent: &mut *args.parent,
                external_labels: &mut *args.external_labels,
                filled_runs: &mut *args.filled_runs,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                active_labels: &mut *args.active_labels,
                cache_ready: &mut *args.cache_ready,
                cached_mask_pixels: &mut *args.cached_mask_pixels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceByteMaskRoiGapFillCleanReport {
            source_mask_pixels: gap_report.source_mask_pixels,
            source_run_count: gap_report.source_run_count,
            gap_mask_pixels: gap_report.mask_pixels,
            gap_run_count: gap_report.run_count,
            mask_pixels: fill_report.mask_pixels,
            fill_run_count: fill_report.fill_run_count,
        })
    }
}

impl TraceByteMaskPresetBorderBackgroundFillCleaner {
    pub fn new(config: TraceByteMaskPresetBorderBackgroundFillCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPresetBorderBackgroundFillCleanConfig {
        self.config
    }

    pub fn apply<R, Run, RowRun>(
        &self,
        args: TraceByteMaskPresetBorderBackgroundFillCleanArgs<'_, R, Run, RowRun>,
        scratch: &mut TraceByteMaskPresetBorderBackgroundFillCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskPresetBorderBackgroundFillCleanReport>
    where
        R: crate::ByteMaskRoiBounds,
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let preset_report =
            TraceMaskCachedEditPresetApplier::new(TraceMaskCachedEditPresetConfig {
                preset: self.config.preset,
            })
            .apply(
                TraceMaskCachedEditPresetArgs {
                    mask: &mut *args.mask,
                    rois: args.rois,
                    width: args.width,
                    height: args.height,
                    cache_ready: &mut *args.cache_ready,
                    cached_mask_pixels: &mut *args.cached_mask_pixels,
                },
                &mut scratch.preset,
            )?;

        let fill_report = TraceCurrentByteMaskBorderBackgroundInteriorFiller::new(
            TraceCurrentByteMaskBorderBackgroundInteriorFillConfig {
                filter: self.config.filter,
                external_labels_by_run_index: false,
            },
        )
        .apply(
            TraceCurrentByteMaskBorderBackgroundInteriorFillArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
                filled_runs: &mut *args.filled_runs,
                parent: &mut *args.parent,
                x0: &mut *args.x0,
                y0: &mut *args.y0,
                x1: &mut *args.x1,
                y1: &mut *args.y1,
                pixels: &mut *args.pixels,
                previous_runs: &mut *args.previous_runs,
                current_runs: &mut *args.current_runs,
                border_active: &mut *args.border_active,
                active_labels: &mut *args.active_labels,
            },
            &mut scratch.fill,
        )?;
        *args.cache_ready = fill_report.mask_ready;
        *args.cached_mask_pixels = fill_report.mask_pixels_cached;

        Ok(TraceByteMaskPresetBorderBackgroundFillCleanReport {
            mask_pixels: fill_report.mask_pixels_cached,
            preset_mask_pixels: preset_report.mask_pixels,
            background_labels: fill_report.background_labels,
            border_components: fill_report.border_components,
            edit_steps_applied: preset_report.steps_applied,
        })
    }
}

impl TraceByteMaskPresetFillPlanCleaner {
    pub fn new(config: TraceByteMaskPresetFillPlanCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPresetFillPlanCleanConfig {
        self.config
    }

    pub fn apply<R, Run, RowRun>(
        &self,
        args: TraceByteMaskPresetFillPlanCleanArgs<'_, R, Run, RowRun>,
        scratch: &mut TraceByteMaskPresetFillPlanCleanScratch<Run>,
    ) -> EidosResult<TraceByteMaskPresetFillPlanCleanReport>
    where
        R: crate::ByteMaskRoiBounds,
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let _ = self.config;
        match args.plan.kind {
            TraceMaskPresetFillKind::Background => {
                let report = TraceByteMaskPresetBackgroundFillCleaner::new(
                    TraceByteMaskPresetBackgroundFillCleanConfig {
                        preset: args.plan.preset,
                        filter: args.plan.filter,
                    },
                )
                .apply(
                    TraceByteMaskPresetBackgroundFillCleanArgs {
                        mask: args.mask,
                        rois: args.rois,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        filled_runs: args.filled_runs,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        exterior_active: args.exterior_active,
                        active_labels: args.active_labels,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.background_fill,
                )?;
                Ok(TraceByteMaskPresetFillPlanCleanReport {
                    mask_pixels: report.mask_pixels,
                    preset_mask_pixels: report.preset_mask_pixels,
                    fill_run_count: report.fill_run_count,
                    background_labels: 0,
                    border_components: 0,
                    edit_steps_applied: report.edit_steps_applied,
                })
            }
            TraceMaskPresetFillKind::BorderBackground => {
                let report = TraceByteMaskPresetBorderBackgroundFillCleaner::new(
                    TraceByteMaskPresetBorderBackgroundFillCleanConfig {
                        preset: args.plan.preset,
                        filter: args.plan.filter,
                    },
                )
                .apply(
                    TraceByteMaskPresetBorderBackgroundFillCleanArgs {
                        mask: args.mask,
                        rois: args.rois,
                        width: args.width,
                        height: args.height,
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        filled_runs: args.filled_runs,
                        parent: args.parent,
                        x0: args.x0,
                        y0: args.y0,
                        x1: args.x1,
                        y1: args.y1,
                        pixels: args.pixels,
                        previous_runs: args.previous_runs,
                        current_runs: args.current_runs,
                        border_active: args.border_active,
                        active_labels: args.active_labels,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.border_background_fill,
                )?;
                Ok(TraceByteMaskPresetFillPlanCleanReport {
                    mask_pixels: report.mask_pixels,
                    preset_mask_pixels: report.preset_mask_pixels,
                    fill_run_count: 0,
                    background_labels: report.background_labels,
                    border_components: report.border_components,
                    edit_steps_applied: report.edit_steps_applied,
                })
            }
        }
    }
}

impl Default for TraceByteMaskPresetFillPlanCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskPresetFillPlanCleanConfig)
    }
}

impl From<ByteMaskHoleFillReport> for TraceByteMaskCleanupReport {
    fn from(report: ByteMaskHoleFillReport) -> Self {
        Self {
            mask_pixels: report.mask_pixels,
            kept_components: 0,
            pruned_components: 0,
        }
    }
}

impl From<ByteMaskComponentPruneReport> for TraceByteMaskCleanupReport {
    fn from(report: ByteMaskComponentPruneReport) -> Self {
        Self {
            mask_pixels: report.mask_pixels,
            kept_components: report.kept_components,
            pruned_components: report.pruned_components,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_enclosed_trace_mask_holes() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, 0, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        let mut scratch = TraceByteMaskCleanupScratch::default();

        let report = TraceByteMaskCleaner::new(TraceByteMaskCleanupConfig {
            op: TraceByteMaskCleanupOp::FillEnclosedHoles,
        })
        .apply(
            TraceByteMaskCleanupArgs {
                mask: &mut mask,
                width: 5,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 15);
        assert!(mask.iter().all(|value| *value == 255));
    }

    #[test]
    fn prunes_small_trace_mask_components() {
        let mut mask = vec![255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 255];
        let mut scratch = TraceByteMaskCleanupScratch::default();

        let report = TraceByteMaskCleaner::new(TraceByteMaskCleanupConfig {
            op: TraceByteMaskCleanupOp::PruneComponents(ByteMaskComponentPruneOp::MinArea {
                min_area: 2,
            }),
        })
        .apply(
            TraceByteMaskCleanupArgs {
                mask: &mut mask,
                width: 5,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 2);
        assert_eq!(report.kept_components, 1);
        assert_eq!(report.pruned_components, 2);
        assert_eq!(mask, vec![255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,]);
    }

    #[test]
    fn fill_open3_cleaner_updates_cache_state() {
        let mut mask = vec![255; 25];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceByteMaskFillOpen3CleanScratch::default();

        let report =
            TraceByteMaskFillOpen3Cleaner::new(TraceByteMaskFillOpen3CleanConfig { min_area: 1 })
                .apply(
                    TraceByteMaskFillOpen3CleanArgs {
                        mask: &mut mask,
                        width: 5,
                        height: 5,
                        cache_ready: &mut cache_ready,
                        cached_mask_pixels: &mut cached_mask_pixels,
                    },
                    &mut scratch,
                )
                .unwrap();

        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, report.mask_pixels);
        assert_eq!(report.mask_pixels, 25);
        assert!(mask.iter().all(|value| *value == 255));
    }

    #[test]
    fn open3_prune_cleaner_owns_byte_cleanup_sequence() {
        let mut mask = vec![0; 121];
        for y in 2..=8 {
            for x in 2..=8 {
                mask[y * 11 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceByteMaskOpen3PruneCleanScratch::default();

        let report = TraceByteMaskOpen3PruneCleaner::new(TraceByteMaskOpen3PruneCleanConfig {
            prune_op: ByteMaskComponentPruneOp::MinArea { min_area: 16 },
        })
        .apply(
            TraceByteMaskOpen3PruneCleanArgs {
                mask: &mut mask,
                width: 11,
                height: 11,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 49);
        assert_eq!(cached_mask_pixels, 49);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 49);
    }

    #[test]
    fn fillrun_open3_cleaner_owns_run_filter_sequence() {
        let mut mask = vec![0; 49];
        for y in 1..=5 {
            for x in 1..=5 {
                mask[y * 7 + x] = 255;
            }
        }
        mask[3 * 7 + 3] = 0;
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskFillRunOpen3CleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskFillRunOpen3Cleaner::new(TraceByteMaskFillRunOpen3CleanConfig {
            min_area: 16,
        })
        .apply(
            TraceByteMaskFillRunOpen3CleanArgs {
                mask: &mut mask,
                width: 7,
                height: 7,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                exterior_active: &mut exterior_active,
                active_labels: &mut active_labels,
                active_labels_cache: &mut active_labels_cache,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn fillrun_filter_cleaner_keeps_filter_sequence_in_mask() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[4 * 9 + 4] = 0;
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskFillRunFilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskFillRunFilterCleaner::new(TraceByteMaskFillRunFilterCleanConfig {
                filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                    min_area: 16,
                }),
            })
            .apply(
                TraceByteMaskFillRunFilterCleanArgs {
                    mask: &mut mask,
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    exterior_active: &mut exterior_active,
                    active_labels: &mut active_labels,
                    active_labels_cache: &mut active_labels_cache,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
        assert!(cache_ready);
    }

    #[test]
    fn preset_run_filter_cleaner_applies_edit_then_run_filter() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut kept_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskPresetRunFilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskPresetRunFilterCleaner::new(TraceByteMaskPresetRunFilterCleanConfig {
                first_preset: TraceMaskCachedEditPreset::Open3,
                second_preset: None,
                filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                    min_area: 16,
                }),
            })
            .apply(
                TraceByteMaskPresetRunFilterCleanArgs {
                    mask: &mut mask,
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    active_labels: &mut active_labels,
                    active_labels_cache: &mut active_labels_cache,
                    kept_runs: &mut kept_runs,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(report.edit_steps_applied, 2);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn preset_run_filter_plan_cleaner_applies_plan() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut kept_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskPresetRunFilterPlanCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskPresetRunFilterPlanCleaner::default()
            .apply(
                TraceByteMaskPresetRunFilterPlanCleanArgs {
                    mask: &mut mask,
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    active_labels: &mut active_labels,
                    active_labels_cache: &mut active_labels_cache,
                    kept_runs: &mut kept_runs,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    plan: TraceMaskPresetRunFilterPlan {
                        first_preset: TraceMaskCachedEditPreset::Open3,
                        second_preset: None,
                        filter: ComponentRunFilterConfig::MinArea(
                            ComponentRunMinAreaFilterConfig { min_area: 16 },
                        ),
                    },
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(report.edit_steps_applied, 2);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn open3_run_filter_plan_cleaner_dispatches_run_open3_filter_plan() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut kept_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskOpen3RunFilterPlanCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskOpen3RunFilterPlanCleaner::default()
            .apply(
                TraceByteMaskOpen3RunFilterPlanCleanArgs {
                    mask: &mut mask,
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    active_labels: &mut active_labels,
                    active_labels_cache: &mut active_labels_cache,
                    kept_runs: &mut kept_runs,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    plan: TraceMaskOpen3RunFilterPlan {
                        kind: TraceMaskOpen3RunFilterKind::RunOpen3Filter,
                        filter: ComponentRunFilterConfig::MinArea(
                            ComponentRunMinAreaFilterConfig { min_area: 16 },
                        ),
                    },
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(report.open3_mask_pixels, 25);
        assert_eq!(report.edit_steps_applied, 0);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn fillrun_open3_filter_cleaner_owns_full_sequence() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[4 * 9 + 4] = 0;
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskFillRunOpen3FilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskFillRunOpen3FilterCleaner::new(
            TraceByteMaskFillRunOpen3FilterCleanConfig {
                min_area: 16,
                filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                    min_area: 16,
                }),
            },
        )
        .apply(
            TraceByteMaskFillRunOpen3FilterCleanArgs {
                mask: &mut mask,
                width: 9,
                height: 9,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                exterior_active: &mut exterior_active,
                active_labels: &mut active_labels,
                active_labels_cache: &mut active_labels_cache,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn fillrun_open3_filter_plan_cleaner_applies_plan() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[4 * 9 + 4] = 0;
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskFillRunOpen3FilterPlanCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskFillRunOpen3FilterPlanCleaner::default()
            .apply(
                TraceByteMaskFillRunOpen3FilterPlanCleanArgs {
                    mask: &mut mask,
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    exterior_active: &mut exterior_active,
                    active_labels: &mut active_labels,
                    active_labels_cache: &mut active_labels_cache,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    plan: TraceMaskFillRunOpen3FilterPlan {
                        min_area: 16,
                        filter: ComponentRunFilterConfig::MinArea(
                            ComponentRunMinAreaFilterConfig { min_area: 16 },
                        ),
                    },
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(report.open3_mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn cleanup_apply_cleaner_dispatches_fillrun_open3_mode() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[4 * 9 + 4] = 0;
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut work_a = Vec::new();
        let mut work_b = Vec::new();
        let mut work_c = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceMaskCleanupApplyCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceMaskCleanupApplyCleaner::default()
            .apply(
                TraceMaskCleanupApplyCleanArgs {
                    mask: &mut mask,
                    rois: &[],
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    work_a: &mut work_a,
                    work_b: &mut work_b,
                    work_c: &mut work_c,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    mode: TraceMaskCleanupMode::FillRunOpen3,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn run_open3_filter_cleaner_owns_run_open_sequence() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut kept_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskRunOpen3FilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskRunOpen3FilterCleaner::new(TraceByteMaskRunOpen3FilterCleanConfig {
                filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                    min_area: 16,
                }),
            })
            .apply(
                TraceByteMaskRunOpen3FilterCleanArgs {
                    mask: &mut mask,
                    width: 9,
                    height: 9,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    active_labels: &mut active_labels,
                    active_labels_cache: &mut active_labels_cache,
                    kept_runs: &mut kept_runs,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn run_open3_cleaner_owns_run_open_materialize() {
        let width = 5;
        let height = 5;
        let mut mask = vec![0; width * height];
        for y in 1..4 {
            for x in 1..4 {
                mask[x + y * width] = 255;
            }
        }
        mask[4] = 255;
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceByteMaskRunOpen3CleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskRunOpen3Cleaner::new(TraceByteMaskRunOpen3CleanConfig {
            materialize_mask: true,
        })
        .apply(
            TraceByteMaskRunOpen3CleanArgs {
                mask: &mut mask,
                width,
                height,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                active_labels: &mut active_labels,
                published_runs: &mut published_runs,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 9);
        assert!(report.mask_ready);
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 9);
        assert_eq!(published_runs.len(), 3);
        assert_eq!(mask.iter().filter(|value| **value == 255).count(), 9);
        assert_eq!(mask[4], 0);
    }

    #[test]
    fn run_open3_cleaner_owns_components_only_mode() {
        let width = 5;
        let height = 5;
        let mut mask = vec![0; width * height];
        for y in 1..4 {
            for x in 1..4 {
                mask[x + y * width] = 255;
            }
        }
        mask[4] = 255;
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut cache_ready = true;
        let mut cached_mask_pixels = 10;
        let mut scratch = TraceByteMaskRunOpen3CleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskRunOpen3Cleaner::new(TraceByteMaskRunOpen3CleanConfig {
            materialize_mask: false,
        })
        .apply(
            TraceByteMaskRunOpen3CleanArgs {
                mask: &mut mask,
                width,
                height,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                active_labels: &mut active_labels,
                published_runs: &mut published_runs,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 9);
        assert!(!report.mask_ready);
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 9);
        assert_eq!(published_runs.len(), 3);
        assert_eq!(mask[4], 255);
    }

    #[test]
    fn component_cleanup_apply_cleaner_dispatches_none_to_foreground_components() {
        let width = 7;
        let height = 4;
        let mut mask = vec![0; width * height];
        for y in 1..3 {
            for x in 1..3 {
                mask[x + y * width] = 255;
            }
        }
        mask[5 + width] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut work_a = Vec::new();
        let mut work_b = Vec::new();
        let mut work_c = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceMaskComponentCleanupApplyCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceMaskComponentCleanupApplyCleaner::default()
            .apply(
                TraceMaskComponentCleanupApplyCleanArgs {
                    mask: &mut mask,
                    rois: &[],
                    width,
                    height,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    work_a: &mut work_a,
                    work_b: &mut work_b,
                    work_c: &mut work_c,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    mode: TraceMaskCleanupMode::None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 5);
        assert_eq!(cached_mask_pixels, 5);
        assert!(cache_ready);
        assert_eq!(filled_runs.len(), 3);
        assert_eq!(pixels.len(), 3);
    }

    #[test]
    fn run_filter_cleaner_owns_direct_filter() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut kept_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskRunFilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskRunFilterCleaner::new(TraceByteMaskRunFilterCleanConfig {
            filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                min_area: 16,
            }),
        })
        .apply(
            TraceByteMaskRunFilterCleanArgs {
                mask: &mut mask,
                width: 9,
                height: 9,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                active_labels: &mut active_labels,
                active_labels_cache: &mut active_labels_cache,
                kept_runs: &mut kept_runs,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert_eq!(report.kept_components, 1);
        assert_eq!(report.pruned_components, 5);
        assert!(cache_ready);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 25);
    }

    #[test]
    fn foreground_components_cleaner_owns_publish_from_byte_mask() {
        let width = 7;
        let height = 4;
        let mut mask = vec![0; width * height];
        for y in 1..3 {
            for x in 1..3 {
                mask[x + y * width] = 255;
            }
        }
        mask[5 + width] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskForegroundComponentsCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskForegroundComponentsCleaner::new(
            TraceByteMaskForegroundComponentsCleanConfig {
                foreground_is_nonzero: true,
            },
        )
        .apply(
            TraceByteMaskForegroundComponentsCleanArgs {
                mask: &mut mask,
                width,
                height,
                parent: &mut parent,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                active_labels: &mut active_labels,
                published_runs: &mut published_runs,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 5);
        assert_eq!(cached_mask_pixels, 5);
        assert!(cache_ready);
        assert_eq!(report.active_components, 2);
        assert_eq!(published_runs.len(), report.run_count);
        assert_eq!(active_labels.iter().filter(|label| **label != 0).count(), 2);
    }

    #[test]
    fn fillrun_double_filter_cleaner_owns_prune_then_noise_sequence() {
        let mut mask = vec![0; 81];
        for y in 2..=6 {
            for x in 2..=6 {
                mask[y * 9 + x] = 255;
            }
        }
        mask[4 * 9 + 4] = 0;
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskFillRunDoubleFilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskFillRunDoubleFilterCleaner::new(
            TraceByteMaskFillRunDoubleFilterCleanConfig {
                first_filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                    min_area: 16,
                }),
                second_filter: ComponentRunFilterConfig::Noise(
                    crate::ComponentRunNoiseFilterConfig {
                        min_keep_area: 0,
                        min_low_density_area: 4096,
                        max_density_x1000: 350,
                        max_aspect_x100: 700,
                        aspect_min_area: 1024,
                    },
                ),
            },
        )
        .apply(
            TraceByteMaskFillRunDoubleFilterCleanArgs {
                mask: &mut mask,
                width: 9,
                height: 9,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                exterior_active: &mut exterior_active,
                active_labels: &mut active_labels,
                active_labels_cache: &mut active_labels_cache,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
    }

    #[test]
    fn preset_fillrun_filter_cleaner_owns_edit_then_fillrun_sequence() {
        let mut mask = vec![0; 121];
        for y in 2..=8 {
            for x in 2..=8 {
                mask[y * 11 + x] = 255;
            }
        }
        mask[0] = 255;

        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut active_labels_cache = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskPresetFillRunFilterCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskPresetFillRunFilterCleaner::new(
            TraceByteMaskPresetFillRunFilterCleanConfig {
                preset: TraceMaskCachedEditPreset::Open3,
                filter: ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig {
                    min_area: 16,
                }),
            },
        )
        .apply(
            TraceByteMaskPresetFillRunFilterCleanArgs {
                mask: &mut mask,
                width: 11,
                height: 11,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                exterior_active: &mut exterior_active,
                active_labels: &mut active_labels,
                active_labels_cache: &mut active_labels_cache,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 49);
        assert_eq!(cached_mask_pixels, 49);
        assert!(cache_ready);
    }

    #[test]
    fn preset_background_fill_cleaner_owns_cached_edit_then_fill() {
        let mut mask = vec![
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 0, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255,
        ];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 24;
        let mut scratch =
            TraceByteMaskPresetBackgroundFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskPresetBackgroundFillCleaner::new(
            TraceByteMaskPresetBackgroundFillCleanConfig {
                preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                filter: None,
            },
        )
        .apply(
            TraceByteMaskPresetBackgroundFillCleanArgs {
                mask: &mut mask,
                rois: &[] as &[crate::ByteMaskRoi],
                width: 5,
                height: 5,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                exterior_active: &mut exterior_active,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert!(mask.iter().all(|value| *value != 0));
    }

    #[test]
    fn background_fill_cleaner_owns_direct_fill() {
        let mut mask = vec![
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 0, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255,
        ];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut exterior_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 24;
        let mut scratch =
            TraceByteMaskBackgroundFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskBackgroundFillCleaner::new(TraceByteMaskBackgroundFillCleanConfig {
                filter: None,
            })
            .apply(
                TraceByteMaskBackgroundFillCleanArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 5,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    exterior_active: &mut exterior_active,
                    active_labels: &mut active_labels,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert!(mask.iter().all(|value| *value != 0));
    }

    #[test]
    fn preset_border_background_fill_cleaner_owns_cached_edit_then_fill() {
        let mut mask = vec![
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 0, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255,
        ];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut border_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 24;
        let mut scratch = TraceByteMaskPresetBorderBackgroundFillCleanScratch::<
            crate::ComponentRunRecord,
        >::default();

        let report = TraceByteMaskPresetBorderBackgroundFillCleaner::new(
            TraceByteMaskPresetBorderBackgroundFillCleanConfig {
                preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                filter: None,
            },
        )
        .apply(
            TraceByteMaskPresetBorderBackgroundFillCleanArgs {
                mask: &mut mask,
                rois: &[] as &[crate::ByteMaskRoi],
                width: 5,
                height: 5,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                border_active: &mut border_active,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert!(mask.iter().all(|value| *value != 0));
    }

    #[test]
    fn preset_fill_plan_cleaner_dispatches_border_background_plan() {
        let mut mask = vec![
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 0, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255,
        ];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut exterior_active = Vec::new();
        let mut border_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 24;
        let mut scratch =
            TraceByteMaskPresetFillPlanCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskPresetFillPlanCleaner::default()
            .apply(
                TraceByteMaskPresetFillPlanCleanArgs {
                    mask: &mut mask,
                    rois: &[] as &[crate::ByteMaskRoi],
                    width: 5,
                    height: 5,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    exterior_active: &mut exterior_active,
                    border_active: &mut border_active,
                    active_labels: &mut active_labels,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    plan: TraceMaskPresetFillPlan {
                        kind: TraceMaskPresetFillKind::BorderBackground,
                        preset: TraceMaskCachedEditPreset::CloseHorizontal5,
                        filter: None,
                        use_roi_boxes: false,
                    },
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert!(mask.iter().all(|value| *value != 0));
    }

    #[test]
    fn border_background_fill_cleaner_owns_direct_fill() {
        let mut mask = vec![
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 0, 255, 255, //
            255, 255, 255, 255, 255, //
            255, 255, 255, 255, 255,
        ];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRowRunRecord>::new();
        let mut border_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 24;
        let mut scratch =
            TraceByteMaskBorderBackgroundFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskBorderBackgroundFillCleaner::new(
            TraceByteMaskBorderBackgroundFillCleanConfig { filter: None },
        )
        .apply(
            TraceByteMaskBorderBackgroundFillCleanArgs {
                mask: &mut mask,
                width: 5,
                height: 5,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                border_active: &mut border_active,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 25);
        assert_eq!(cached_mask_pixels, 25);
        assert!(cache_ready);
        assert!(mask.iter().all(|value| *value != 0));
    }

    #[test]
    fn foreground_run_fill_cleaner_owns_direct_fill() {
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 0,
                x1: 5,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 4,
                x1: 5,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 2,
                x0: 4,
                x1: 5,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 3,
                x0: 0,
                x1: 5,
                label: 0,
            },
        ];
        let mut row_offsets = vec![0, 1, 3, 5, 6];
        let mut mask = Vec::new();
        let mut parent = Vec::new();
        let mut external_labels = Vec::new();
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceForegroundRunFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceForegroundRunFillCleaner::new(TraceForegroundRunFillCleanConfig {
            filter: Some(ComponentRunFilterConfig::MinArea(
                crate::ComponentRunMinAreaFilterConfig { min_area: 1 },
            )),
        })
        .apply(
            TraceForegroundRunFillCleanArgs {
                mask: &mut mask,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                width: 5,
                height: 4,
                parent: &mut parent,
                external_labels: &mut external_labels,
                filled_runs: &mut filled_runs,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, report.mask_pixels);
        assert_eq!(row_offsets, vec![0, 0, 1, 2, 2]);
        assert_eq!(
            runs.iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 4), (2, 1, 4)]
        );
    }

    #[test]
    fn foreground_run_gap_fill_cleaner_owns_gap_close_then_fill() {
        let mut mask = Vec::new();
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 1,
                x0: 1,
                x1: 3,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 5,
                x1: 6,
                label: 0,
            },
        ];
        let mut row_offsets = vec![0, 0, 2, 2];
        let mut parent = Vec::new();
        let mut external_labels = Vec::new();
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceForegroundRunGapFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceForegroundRunGapFillCleaner::new(TraceForegroundRunGapFillCleanConfig {
            max_gap: 2,
            filter: None,
        })
        .apply(
            TraceForegroundRunGapFillCleanArgs {
                mask: &mut mask,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                width: 7,
                height: 3,
                parent: &mut parent,
                external_labels: &mut external_labels,
                filled_runs: &mut filled_runs,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.gap_closed_runs, 1);
        assert_eq!(report.mask_pixels, 14);
        assert_eq!(cached_mask_pixels, 14);
        assert!(cache_ready);
    }

    #[test]
    fn foreground_gap_fill_compact_materialize_cleaner_owns_pipeline() {
        let mut mask = Vec::new();
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 1,
                x0: 1,
                x1: 3,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 5,
                x1: 6,
                label: 0,
            },
        ];
        let mut row_offsets = vec![0, 0, 2, 2];
        let mut parent = Vec::new();
        let mut external_labels = Vec::new();
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut compact_runs = Vec::new();
        let mut compact = crate::CompactRunImage::new(0, 0);
        let mut scratch = TraceForegroundRunGapFillCompactMaterializeCleanScratch::<
            crate::ComponentRunRecord,
        >::default();

        let report = TraceForegroundRunGapFillCompactMaterializeCleaner::new(
            TraceForegroundRunGapFillCompactMaterializeCleanConfig {
                gap_fill: TraceForegroundRunGapFillCleanConfig {
                    max_gap: 2,
                    filter: None,
                },
                materialize: TraceComponentRunCompactMaterializeCleanConfig {
                    clamp_to_frame: true,
                },
            },
        )
        .apply(
            TraceForegroundRunGapFillCompactMaterializeCleanArgs {
                mask: &mut mask,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                width: 7,
                height: 3,
                parent: &mut parent,
                external_labels: &mut external_labels,
                filled_runs: &mut filled_runs,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                compact_runs: &mut compact_runs,
                dst: &mut compact,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 14);
        assert_eq!(report.compact_run_count, compact_runs.len());
        assert_eq!(cached_mask_pixels, 14);
        assert!(cache_ready);
        assert_eq!(compact.width(), 7);
        assert_eq!(compact.height(), 3);
        assert_eq!(compact_runs.len(), 2);
    }

    #[test]
    fn byte_mask_gap_fill_cleaner_owns_publish_gap_close_then_fill() {
        let width = 7;
        let height = 3;
        let mut mask = vec![0; width * height];
        mask[1 + width] = 255;
        mask[2 + width] = 255;
        mask[5 + width] = 255;
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut external_labels = Vec::new();
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceByteMaskGapFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskGapFillCleaner::new(TraceByteMaskGapFillCleanConfig {
            max_gap: 2,
            foreground_is_nonzero: true,
            filter: None,
        })
        .apply(
            TraceByteMaskGapFillCleanArgs {
                mask: &mut mask,
                width,
                height,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                external_labels: &mut external_labels,
                filled_runs: &mut filled_runs,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.source_mask_pixels, 3);
        assert_eq!(report.gap_run_count, 1);
        assert_eq!(report.mask_pixels, cached_mask_pixels);
        assert!(cache_ready);
    }

    #[test]
    fn byte_mask_run_publish_cleaner_owns_cached_publish() {
        let width = 5;
        let height = 3;
        let mut mask = vec![0; width * height];
        mask[1] = 255;
        mask[2] = 255;
        mask[3 + width] = 255;
        mask[4 + width] = 255;
        mask[2 + width * 2] = 255;
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut runs_ready = false;
        let mut scratch =
            TraceByteMaskRunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskRunPublishCleaner::new(TraceByteMaskRunPublishCleanConfig::default())
                .apply(
                    TraceByteMaskRunPublishCleanArgs {
                        mask: &mut mask,
                        width,
                        height,
                        runs: &mut runs,
                        row_offsets: &mut row_offsets,
                        cache_ready: &mut cache_ready,
                        cached_mask_pixels: &mut cached_mask_pixels,
                        runs_ready: &mut runs_ready,
                    },
                    &mut scratch,
                )
                .unwrap();

        assert_eq!(report.mask_pixels, 5);
        assert_eq!(report.run_count, 3);
        assert!(!report.cache_hit);
        assert!(cache_ready);
        assert!(runs_ready);
        assert_eq!(cached_mask_pixels, 5);
        assert_eq!(row_offsets, vec![0, 1, 2, 3]);
    }

    #[test]
    fn byte_mask_run_publish_cleaner_owns_cache_hit() {
        let width = 4;
        let height = 2;
        let mut mask = vec![255; width * height];
        let mut runs = vec![crate::ComponentRunRecord {
            y: 0,
            x0: 1,
            x1: 2,
            label: 0,
        }];
        let mut row_offsets = vec![0, 1, 1];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 77;
        let mut runs_ready = true;
        let mut scratch =
            TraceByteMaskRunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskRunPublishCleaner::new(TraceByteMaskRunPublishCleanConfig::default())
                .apply(
                    TraceByteMaskRunPublishCleanArgs {
                        mask: &mut mask,
                        width,
                        height,
                        runs: &mut runs,
                        row_offsets: &mut row_offsets,
                        cache_ready: &mut cache_ready,
                        cached_mask_pixels: &mut cached_mask_pixels,
                        runs_ready: &mut runs_ready,
                    },
                    &mut scratch,
                )
                .unwrap();

        assert_eq!(report.mask_pixels, 77);
        assert_eq!(report.run_count, 1);
        assert!(report.cache_hit);
        assert!(cache_ready);
        assert_eq!(runs.len(), 1);
        assert_eq!(row_offsets, vec![0, 1, 1]);
    }

    #[test]
    fn byte_mask_roi_run_publish_cleaner_owns_roi_publish() {
        let width = 6;
        let height = 3;
        let mut mask = vec![0; width * height];
        mask[1 + width] = 255;
        mask[2 + width] = 255;
        mask[5 + width] = 255;
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 4,
            y1: 3,
        }];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut scratch =
            TraceByteMaskRoiRunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskRoiRunPublishCleaner::new(
            TraceByteMaskRoiRunPublishCleanConfig::default(),
        )
        .apply(
            TraceByteMaskRoiRunPublishCleanArgs {
                mask: &mut mask,
                rois: &rois,
                width,
                height,
                pad: 0,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 2);
        assert_eq!(report.run_count, 1);
        assert_eq!(row_offsets, vec![0, 0, 1, 1]);
        assert_eq!(
            runs.iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 3)]
        );
    }

    #[test]
    fn active_cell_byte_mask_run_publish_cleaner_owns_cache_publish() {
        let width = 4;
        let height = 2;
        let mask = vec![255; width * height];
        let active_cells = vec![1, 0];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceActiveCellByteMaskRunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceActiveCellByteMaskRunPublishCleaner::new(
            TraceActiveCellByteMaskRunPublishCleanConfig::default(),
        )
        .apply(
            TraceActiveCellByteMaskRunPublishCleanArgs {
                mask: &mask,
                active_cells: &active_cells,
                width,
                height,
                cell_size: 2,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 4);
        assert_eq!(report.run_count, 2);
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 4);
        assert_eq!(row_offsets, vec![0, 1, 2]);
        assert_eq!(
            runs.iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(0, 0, 2), (1, 0, 2)]
        );
    }

    #[test]
    fn dual_grid_cached_threshold_run_publish_cleaner_owns_cache_publish() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut cache_ready = true;
        let mut cached_mask_pixels = 99;
        let mut scratch = TraceDualGridCachedThresholdRunPublishCleanScratch::<
            crate::ComponentRunRecord,
        >::default();

        let report = TraceDualGridCachedThresholdRunPublishCleaner::new(
            TraceDualGridCachedThresholdRunPublishCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                clear_cache_before_publish: true,
            },
        )
        .apply(
            TraceDualGridCachedThresholdRunPublishCleanArgs {
                gray: &gray,
                mask: None,
                active_cells: None,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: None,
                cell_maxs: None,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                cache_ready: Some(&mut cache_ready),
                cached_mask_pixels: Some(&mut cached_mask_pixels),
                runs_ready: None,
                labels_ready: None,
                labels_rooted: None,
                bounds_ready: None,
                geom_ready: None,
                chains_ready: None,
                extrema_ready: None,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 10);
        assert_eq!(row_offsets, vec![0, 3, 5]);
    }

    #[test]
    fn dual_grid_cached_threshold_run_publish_cleaner_owns_zero_frame_state() {
        let mut runs = vec![crate::ComponentRunRecord {
            y: 0,
            x0: 0,
            x1: 1,
            label: 0,
        }];
        let mut row_offsets = vec![0, 1];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 11;
        let mut runs_ready = false;
        let mut labels_ready = true;
        let mut labels_rooted = true;
        let mut bounds_ready = true;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch = TraceDualGridCachedThresholdRunPublishCleanScratch::<
            crate::ComponentRunRecord,
        >::default();

        let report = TraceDualGridCachedThresholdRunPublishCleaner::new(
            TraceDualGridCachedThresholdRunPublishCleanConfig::default(),
        )
        .apply(
            TraceDualGridCachedThresholdRunPublishCleanArgs {
                gray: &[],
                mask: None,
                active_cells: None,
                width: 0,
                height: 0,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                shifted_backgrounds: &[],
                shifted_ranges: &[],
                shifted_mins: &[],
                cell_mins: None,
                cell_maxs: None,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                cache_ready: Some(&mut cache_ready),
                cached_mask_pixels: Some(&mut cached_mask_pixels),
                runs_ready: Some(&mut runs_ready),
                labels_ready: Some(&mut labels_ready),
                labels_rooted: Some(&mut labels_rooted),
                bounds_ready: Some(&mut bounds_ready),
                geom_ready: Some(&mut geom_ready),
                chains_ready: Some(&mut chains_ready),
                extrema_ready: Some(&mut extrema_ready),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 0);
        assert_eq!(report.run_count, 0);
        assert!(runs.is_empty());
        assert_eq!(row_offsets, vec![0]);
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 0);
        assert!(runs_ready);
        assert!(!labels_ready);
        assert!(!labels_rooted);
        assert!(!bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
    }

    #[test]
    fn fast_cell_grid_prepare_cleaner_owns_cached_grid_state_reset() {
        let mut count_grid = vec![1, 2, 3];
        let mut binary_runs = vec![crate::BinaryRun {
            y: 0,
            start_x: 1,
            end_x: 3,
        }];
        let mut row_offsets = vec![0, 1];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 42;
        let mut runs_ready = true;
        let mut labels_ready = true;
        let mut labels_rooted = true;
        let mut bounds_ready = true;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch = TraceFastCellGridPrepareCleanScratch;

        TraceFastCellGridPrepareCleaner::new(TraceFastCellGridPrepareCleanConfig).apply(
            TraceFastCellGridPrepareCleanArgs {
                count_grid: &mut count_grid,
                binary_runs: &mut binary_runs,
                row_offsets: &mut row_offsets,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                component_runs_ready: Some(&mut runs_ready),
                component_labels_ready: Some(&mut labels_ready),
                component_labels_rooted: Some(&mut labels_rooted),
                component_bounds_ready: Some(&mut bounds_ready),
                component_geom_ready: Some(&mut geom_ready),
                component_chains_ready: Some(&mut chains_ready),
                component_extrema_ready: Some(&mut extrema_ready),
            },
            &mut scratch,
        );

        assert!(count_grid.is_empty());
        assert!(binary_runs.is_empty());
        assert!(row_offsets.is_empty());
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 0);
        assert!(!runs_ready);
        assert!(!labels_ready);
        assert!(!labels_rooted);
        assert!(!bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
    }

    #[test]
    fn fast_cell_grid_mask_build_publish_cleaner_owns_cache_publish() {
        let width = 32usize;
        let height = 32usize;
        let mut gray = vec![220u8; width * height];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * width + x] = 20;
            }
        }
        let mut tile_means = Vec::new();
        let mut tile_backgrounds = Vec::new();
        let mut tile_ranges = Vec::new();
        let mut tile_mins = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut count_grid = Vec::new();
        let mut runs = Vec::<crate::BinaryRun>::new();
        let mut row_offsets = Vec::new();
        let mut cache_ready = true;
        let mut cached_mask_pixels = 99;
        let mut scratch = TraceFastCellGridMaskBuildPublishCleanScratch::default();

        let report = TraceFastCellGridMaskBuildPublishCleaner::new(
            TraceFastCellGridMaskBuildPublishCleanConfig {
                mask_tile: 32,
                count_tile: 8,
                threshold: 6,
                min_range: 12,
                background_radius: 1,
                clear_cache_before_publish: true,
                update_cached_mask_pixels: true,
            },
        )
        .unwrap()
        .apply(
            TraceFastCellGridMaskBuildPublishCleanArgs {
                luma: &gray,
                width,
                height,
                tile_means: &mut tile_means,
                tile_backgrounds: &mut tile_backgrounds,
                tile_ranges: &mut tile_ranges,
                tile_mins: &mut tile_mins,
                shifted_backgrounds: &mut shifted_backgrounds,
                shifted_ranges: &mut shifted_ranges,
                shifted_mins: &mut shifted_mins,
                count_grid: &mut count_grid,
                binary_runs: Some(&mut runs),
                row_offsets: Some(&mut row_offsets),
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 8);
        assert_eq!(report.row_offset_count, height + 1);
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 64);
    }

    #[test]
    fn count_grid_byte_mask_materialize_cleaner_owns_cache_publish() {
        let counts = [
            0, 2, //
            3, 0,
        ];
        let mut mask = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceCountGridByteMaskMaterializeCleanScratch::default();

        let report = TraceCountGridByteMaskMaterializeCleaner::new(
            TraceCountGridByteMaskMaterializeCleanConfig { threshold: 2 },
        )
        .apply(
            TraceCountGridByteMaskMaterializeCleanArgs {
                mask: &mut mask,
                counts: &counts,
                width: 4,
                height: 4,
                cell_size: 2,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 8);
        assert_eq!(cached_mask_pixels, 8);
        assert!(cache_ready);
    }

    #[test]
    fn dual_grid_cached_threshold_count_emit_cleaner_owns_count_cache_state() {
        let gray = vec![
            1, 2, 30, 30, //
            3, 4, 30, 30, //
            30, 30, 1, 30, //
            30, 30, 30, 2,
        ];
        let mut counts = vec![99u8; 1];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 99;
        let mut component_runs_ready = true;
        let mut component_labels_ready = true;
        let mut component_labels_rooted = true;
        let mut component_bounds_ready = true;
        let mut component_geom_ready = true;
        let mut component_chains_ready = true;
        let mut component_extrema_ready = true;
        let mut scratch = TraceDualGridCachedThresholdCountEmitCleanScratch::default();

        let report = TraceDualGridCachedThresholdCountEmitCleaner::new(
            TraceDualGridCachedThresholdCountEmitCleanConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountEmitCleanArgs {
                gray: &gray,
                counts: &mut counts,
                width: 4,
                height: 4,
                tile_backgrounds: &[20],
                tile_ranges: &[2],
                tile_mins: &[0],
                shifted_backgrounds: &[20, 20, 20, 20],
                shifted_ranges: &[2, 2, 2, 2],
                shifted_mins: &[0, 0, 0, 0],
                cell_mins: &[1, 30, 30, 1],
                cell_maxs: &[4, 30, 30, 30],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                component_runs_ready: Some(&mut component_runs_ready),
                component_labels_ready: Some(&mut component_labels_ready),
                component_labels_rooted: Some(&mut component_labels_rooted),
                component_bounds_ready: Some(&mut component_bounds_ready),
                component_geom_ready: Some(&mut component_geom_ready),
                component_chains_ready: Some(&mut component_chains_ready),
                component_extrema_ready: Some(&mut component_extrema_ready),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 6);
        assert_eq!(report.count_cols, 2);
        assert_eq!(report.count_rows, 2);
        assert_eq!(counts, vec![4, 0, 0, 2]);
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 6);
        assert!(!component_runs_ready);
        assert!(!component_labels_ready);
        assert!(!component_labels_rooted);
        assert!(!component_bounds_ready);
        assert!(!component_geom_ready);
        assert!(!component_chains_ready);
        assert!(!component_extrema_ready);
    }

    #[test]
    fn dual_grid_cached_threshold_count_emit_cleaner_owns_zero_frame_state() {
        let mut counts = vec![7, 8, 9];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 12;
        let mut component_runs_ready = true;
        let mut scratch = TraceDualGridCachedThresholdCountEmitCleanScratch::default();

        let report = TraceDualGridCachedThresholdCountEmitCleaner::new(
            TraceDualGridCachedThresholdCountEmitCleanConfig {
                count_tile_size: 2,
                ..TraceDualGridCachedThresholdCountEmitCleanConfig::default()
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountEmitCleanArgs {
                gray: &[],
                counts: &mut counts,
                width: 0,
                height: 0,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                shifted_backgrounds: &[],
                shifted_ranges: &[],
                shifted_mins: &[],
                cell_mins: &[],
                cell_maxs: &[],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                component_runs_ready: Some(&mut component_runs_ready),
                component_labels_ready: None,
                component_labels_rooted: None,
                component_bounds_ready: None,
                component_geom_ready: None,
                component_chains_ready: None,
                component_extrema_ready: None,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 0);
        assert_eq!(report.count_cols, 0);
        assert_eq!(report.count_rows, 0);
        assert!(counts.is_empty());
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 0);
        assert!(!component_runs_ready);
    }

    #[test]
    fn dual_grid_cached_threshold_count_mask_emit_cleaner_owns_mask_and_count_cache_state() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![9u8; 1];
        let mut counts = vec![9u8; 1];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceDualGridCachedThresholdCountMaskEmitCleanScratch::default();

        let report = TraceDualGridCachedThresholdCountMaskEmitCleaner::new(
            TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountMaskEmitCleanArgs {
                gray: &gray,
                mask: &mut mask,
                counts: &mut counts,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.count_cols, 4);
        assert_eq!(report.count_rows, 1);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0
            ]
        );
        assert_eq!(counts, vec![3, 1, 4, 2]);
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 10);
    }

    #[test]
    fn dual_grid_cached_threshold_count_mask_emit_cleaner_owns_zero_frame_state() {
        let mut mask = vec![1, 2, 3];
        let mut counts = vec![4, 5, 6];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 99;
        let mut scratch = TraceDualGridCachedThresholdCountMaskEmitCleanScratch::default();

        let report = TraceDualGridCachedThresholdCountMaskEmitCleaner::new(
            TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
                count_tile_size: 2,
                ..TraceDualGridCachedThresholdCountMaskEmitCleanConfig::default()
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountMaskEmitCleanArgs {
                gray: &[],
                mask: &mut mask,
                counts: &mut counts,
                width: 0,
                height: 0,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                shifted_backgrounds: &[],
                shifted_ranges: &[],
                shifted_mins: &[],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 0);
        assert_eq!(report.count_cols, 0);
        assert_eq!(report.count_rows, 0);
        assert!(mask.is_empty());
        assert!(counts.is_empty());
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 0);
    }

    #[test]
    fn regular_grid_cached_threshold_mask_emit_cleaner_owns_mask_cache_state() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![9u8; 1];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceRegularGridCachedThresholdMaskEmitCleanScratch::default();

        let report = TraceRegularGridCachedThresholdMaskEmitCleaner::new(
            TraceRegularGridCachedThresholdMaskEmitCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            },
        )
        .emit(
            TraceRegularGridCachedThresholdMaskEmitCleanArgs {
                gray: &gray,
                mask: &mut mask,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0
            ]
        );
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 10);
    }

    #[test]
    fn regular_grid_cached_threshold_mask_emit_cleaner_owns_zero_frame_state() {
        let mut mask = vec![1, 2, 3];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 99;
        let mut scratch = TraceRegularGridCachedThresholdMaskEmitCleanScratch::default();

        let report = TraceRegularGridCachedThresholdMaskEmitCleaner::new(
            TraceRegularGridCachedThresholdMaskEmitCleanConfig::default(),
        )
        .emit(
            TraceRegularGridCachedThresholdMaskEmitCleanArgs {
                gray: &[],
                mask: &mut mask,
                width: 0,
                height: 0,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 0);
        assert!(mask.is_empty());
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 0);
    }

    #[test]
    fn dual_grid_cached_threshold_mask_emit_cleaner_owns_mask_cache_state() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![9u8; 1];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceDualGridCachedThresholdMaskEmitCleanScratch::default();

        let report = TraceDualGridCachedThresholdMaskEmitCleaner::new(
            TraceDualGridCachedThresholdMaskEmitCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            },
        )
        .emit(
            TraceDualGridCachedThresholdMaskEmitCleanArgs {
                gray: &gray,
                mask: &mut mask,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0
            ]
        );
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 10);
    }

    #[test]
    fn dual_grid_cached_threshold_mask_emit_cleaner_owns_zero_frame_state() {
        let mut mask = vec![1, 2, 3];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 99;
        let mut scratch = TraceDualGridCachedThresholdMaskEmitCleanScratch::default();

        let report = TraceDualGridCachedThresholdMaskEmitCleaner::new(
            TraceDualGridCachedThresholdMaskEmitCleanConfig::default(),
        )
        .emit(
            TraceDualGridCachedThresholdMaskEmitCleanArgs {
                gray: &[],
                mask: &mut mask,
                width: 0,
                height: 0,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                shifted_backgrounds: &[],
                shifted_ranges: &[],
                shifted_mins: &[],
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 0);
        assert!(mask.is_empty());
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 0);
    }

    #[test]
    fn dual_grid_threshold_run_publish_cleaner_owns_runs_ready_state() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut runs_ready = false;
        let mut scratch =
            TraceDualGridThresholdRunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceDualGridThresholdRunPublishCleaner::new(
            TraceDualGridThresholdRunPublishCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            },
        )
        .publish(
            TraceDualGridThresholdRunPublishCleanArgs {
                gray: &gray,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                active_cells_source: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                active_cells: &mut active_cells,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert_eq!(row_offsets, [0, 3, 5]);
        assert_eq!(runs.len(), 5);
        assert_eq!(active_cells.len(), 4);
        assert!(runs_ready);
    }

    #[test]
    fn dual_grid_threshold_two_band_run_publish_cleaner_owns_spill_and_ready_state() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_runs = vec![crate::ComponentRunRecord {
            y: 9,
            x0: 0,
            x1: 1,
            label: 0,
        }];
        let mut spill_row_offsets = vec![1, 1];
        let mut spill_active_cells = Vec::new();
        let mut runs_ready = false;
        let mut scratch = TraceDualGridThresholdTwoBandRunPublishCleanScratch::<
            crate::ComponentRunRecord,
        >::default();

        let report = TraceDualGridThresholdTwoBandRunPublishCleaner::new(
            TraceDualGridThresholdTwoBandRunPublishCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            },
        )
        .publish(
            TraceDualGridThresholdTwoBandRunPublishCleanArgs {
                gray: &gray,
                width: 8,
                height: 2,
                split_y: 1,
                active_cells_source: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                active_cells: &mut active_cells,
                spill_runs: &mut spill_runs,
                spill_row_offsets: &mut spill_row_offsets,
                spill_active_cells: &mut spill_active_cells,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert_eq!(row_offsets, [0, 3, 5]);
        assert!(spill_runs.is_empty());
        assert!(runs_ready);
    }

    #[test]
    fn dual_grid_cached_rowrun_publish_cleaner_selects_single_band() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_runs = vec![crate::ComponentRunRecord {
            y: 9,
            x0: 0,
            x1: 1,
            label: 0,
        }];
        let mut spill_row_offsets = vec![1, 1];
        let mut spill_active_cells = Vec::new();
        let mut runs_ready = false;
        let mut scratch =
            TraceDualGridCachedRowrunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceDualGridCachedRowrunPublishCleaner::new(
            TraceDualGridCachedRowrunPublishCleanConfig {
                threshold: TraceDualGridThresholdRunPublishCleanConfig {
                    tile_size: 4,
                    threshold: 5,
                    min_range: 1,
                    merge_gap: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    count_pixels: true,
                },
            },
        )
        .publish(
            TraceDualGridCachedRowrunPublishCleanArgs {
                gray: &gray,
                width: 8,
                height: 2,
                split_y: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                active_cells: &mut active_cells,
                spill_runs: &mut spill_runs,
                spill_row_offsets: &mut spill_row_offsets,
                spill_active_cells: &mut spill_active_cells,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert!(!report.two_band);
        assert_eq!(row_offsets, [0, 3, 5]);
        assert!(spill_runs.is_empty());
        assert!(spill_row_offsets.is_empty());
        assert!(runs_ready);
    }

    #[test]
    fn dual_grid_cached_rowrun_publish_cleaner_selects_two_band() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_runs = Vec::new();
        let mut spill_row_offsets = Vec::new();
        let mut spill_active_cells = Vec::new();
        let mut runs_ready = false;
        let mut scratch =
            TraceDualGridCachedRowrunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceDualGridCachedRowrunPublishCleaner::new(
            TraceDualGridCachedRowrunPublishCleanConfig {
                threshold: TraceDualGridThresholdRunPublishCleanConfig {
                    tile_size: 4,
                    threshold: 5,
                    min_range: 1,
                    merge_gap: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    count_pixels: true,
                },
            },
        )
        .publish(
            TraceDualGridCachedRowrunPublishCleanArgs {
                gray: &gray,
                width: 8,
                height: 2,
                split_y: Some(1),
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                active_cells: &mut active_cells,
                spill_runs: &mut spill_runs,
                spill_row_offsets: &mut spill_row_offsets,
                spill_active_cells: &mut spill_active_cells,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert!(report.two_band);
        assert_eq!(row_offsets, [0, 3, 5]);
        assert!(spill_runs.is_empty());
        assert!(runs_ready);
    }

    #[test]
    fn cached_grid_rowrun_emit_cleaner_handles_empty_frame() {
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_runs = Vec::<crate::ComponentRunRecord>::new();
        let mut spill_row_offsets = Vec::new();
        let mut spill_active_cells = Vec::new();
        let mut runs_ready = false;
        let mut labels_ready = true;
        let mut labels_rooted = true;
        let mut bounds_ready = true;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch =
            TraceCachedGridRowrunEmitCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceCachedGridRowrunEmitCleaner::new(TraceCachedGridRowrunEmitCleanConfig {
            threshold: TraceDualGridDirectRunCleanParams {
                tile_size: 32,
                threshold: 7,
                min_range: 2,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: false,
            },
            parallel_direct: false,
            label_direct: false,
            bound_direct: false,
            parallel_min_pixels: 1,
        })
        .emit(
            TraceCachedGridRowrunEmitCleanArgs {
                gray: &[],
                width: 0,
                height: 0,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                shifted_backgrounds: &[],
                shifted_ranges: &[],
                shifted_mins: &[],
                cell_mins: &[],
                cell_maxs: &[],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: Some(&mut x0),
                y0: Some(&mut y0),
                x1: Some(&mut x1),
                y1: Some(&mut y1),
                pixels: Some(&mut pixels),
                active_cells: &mut active_cells,
                spill_runs: &mut spill_runs,
                spill_row_offsets: &mut spill_row_offsets,
                spill_active_cells: &mut spill_active_cells,
                runs_ready: &mut runs_ready,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
                geom_ready: Some(&mut geom_ready),
                chains_ready: Some(&mut chains_ready),
                extrema_ready: Some(&mut extrema_ready),
            },
            &mut scratch,
        )
        .unwrap();

        assert!(report.handled);
        assert_eq!(report.mask_pixels, 0);
        assert!(runs_ready);
        assert_eq!(row_offsets, [0]);
    }

    #[test]
    fn full_label_root_relabel_cleaner_roots_labels_and_builds_bounds() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut touched_roots = Vec::new();
        let mut packed_runs = Vec::new();
        let mut runs_ready = false;
        let mut labels_ready = false;
        let mut labels_rooted = false;
        let mut bounds_ready = false;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch =
            TraceFullLabelRootRelabelCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceFullLabelRootRelabelCleaner::new(TraceFullLabelRootRelabelCleanConfig {
            threshold: TraceDualGridDirectRunCleanParams {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            },
            build_bounds: false,
            relabel_roots: true,
            relabel_bounds: true,
            post_compact: false,
        })
        .emit(
            TraceFullLabelRootRelabelCleanArgs {
                gray: &gray,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                touched_roots: &mut touched_roots,
                packed_runs: Some(&mut packed_runs),
                runs_ready: &mut runs_ready,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
                geom_ready: Some(&mut geom_ready),
                chains_ready: Some(&mut chains_ready),
                extrema_ready: Some(&mut extrema_ready),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert!(report.relabeled);
        assert!(runs_ready);
        assert!(labels_ready);
        assert!(labels_rooted);
        assert!(bounds_ready);
        assert!(!touched_roots.is_empty());
        assert_eq!(packed_runs.len(), runs.len());
    }

    #[test]
    fn two_range_fast_bounds_relabel_cleaner_merges_bottom_bounds() {
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 6,
                label: 0,
            },
        ];
        let parent = vec![0usize, 1];
        let mut top_x0 = vec![8, 8];
        let mut top_y0 = vec![2, 2];
        let mut top_x1 = vec![0, 0];
        let mut top_y1 = vec![0, 0];
        let mut top_pixels = vec![0, 0];
        let mut touched_roots = Vec::new();
        let mut bottom_x0 = Vec::new();
        let mut bottom_y0 = Vec::new();
        let mut bottom_x1 = Vec::new();
        let mut bottom_y1 = Vec::new();
        let mut bottom_pixels = Vec::new();
        let mut bottom_touched_roots = Vec::new();
        let mut scratch = TraceTwoRangeFastBoundsRelabelCleanScratch::default();

        let report =
            TraceTwoRangeFastBoundsRelabelCleaner::new(TraceTwoRangeFastBoundsRelabelCleanConfig {
                skip_bottom_bounds_prefill: false,
            })
            .relabel(
                TraceTwoRangeFastBoundsRelabelCleanArgs {
                    runs: &mut runs,
                    top_run_len: 1,
                    top_label_len: 1,
                    parent: &parent,
                    width: 8,
                    height: 2,
                    top_x0: &mut top_x0,
                    top_y0: &mut top_y0,
                    top_x1: &mut top_x1,
                    top_y1: &mut top_y1,
                    top_pixels: &mut top_pixels,
                    top_touched_roots: &mut touched_roots,
                    bottom_x0: &mut bottom_x0,
                    bottom_y0: &mut bottom_y0,
                    bottom_x1: &mut bottom_x1,
                    bottom_y1: &mut bottom_y1,
                    bottom_pixels: &mut bottom_pixels,
                    bottom_touched_roots: &mut bottom_touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.top_run_count, 1);
        assert_eq!(report.bottom_run_count, 1);
        let top_label = runs[0].label;
        let bottom_label = runs[1].label;
        assert_eq!(top_label, 0);
        assert_eq!(bottom_label, 1);
        assert_eq!(top_x0[0], 1);
        assert_eq!(top_x0[1], 2);
        assert_eq!(top_x1[1], 6);
        assert!(touched_roots.contains(&0));
        assert!(touched_roots.contains(&1));
    }

    #[test]
    fn two_range_fast_bounds_relabel_bottom_drain_restores_bottom_roots() {
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 6,
                label: 0,
            },
        ];
        let parent = vec![0usize, 1];
        let mut top_x0 = vec![8, 8];
        let mut top_y0 = vec![2, 2];
        let mut top_x1 = vec![0, 0];
        let mut top_y1 = vec![0, 0];
        let mut top_pixels = vec![0, 0];
        let mut touched_roots = Vec::new();
        let mut bottom_x0 = Vec::new();
        let mut bottom_y0 = Vec::new();
        let mut bottom_x1 = Vec::new();
        let mut bottom_y1 = Vec::new();
        let mut bottom_pixels = Vec::new();
        let mut bottom_touched_roots = vec![99];
        let mut scratch = TraceTwoRangeFastBoundsRelabelBottomDrainCleanScratch::default();

        let report = TraceTwoRangeFastBoundsRelabelBottomDrainCleaner::new(
            TraceTwoRangeFastBoundsRelabelBottomDrainCleanConfig {
                skip_bottom_bounds_prefill: false,
            },
        )
        .relabel(
            TraceTwoRangeFastBoundsRelabelBottomDrainCleanArgs {
                runs: &mut runs,
                top_run_len: 1,
                top_label_len: 1,
                parent: &parent,
                width: 8,
                height: 2,
                top_x0: &mut top_x0,
                top_y0: &mut top_y0,
                top_x1: &mut top_x1,
                top_y1: &mut top_y1,
                top_pixels: &mut top_pixels,
                top_touched_roots: &mut touched_roots,
                bottom_x0: &mut bottom_x0,
                bottom_y0: &mut bottom_y0,
                bottom_x1: &mut bottom_x1,
                bottom_y1: &mut bottom_y1,
                bottom_pixels: &mut bottom_pixels,
                bottom_touched_roots: &mut bottom_touched_roots,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.relabel.top_run_count, 1);
        assert_eq!(report.relabel.bottom_run_count, 1);
        assert_eq!(report.bottom_touched_root_count, bottom_touched_roots.len());
        assert_eq!(bottom_touched_roots, vec![1]);
        let bottom_label = runs[1].label;
        assert_eq!(bottom_label, 1);
        assert!(touched_roots.contains(&0));
        assert!(touched_roots.contains(&1));
    }

    #[test]
    fn cached_rowrun_empty_frame_reset_clears_runs_and_marks_ready() {
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 3,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 4,
                label: 1,
            },
        ];
        let mut row_offsets = vec![9, 9];
        let mut runs_ready = false;
        let mut scratch = TraceCachedRowrunEmptyFrameResetCleanScratch;

        let report = TraceCachedRowrunEmptyFrameResetCleaner::default().reset(
            TraceCachedRowrunEmptyFrameResetCleanArgs {
                height: 3,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        );

        assert!(runs.is_empty());
        assert_eq!(row_offsets, vec![9, 9, 0, 0]);
        assert!(runs_ready);
        assert_eq!(
            report,
            TraceCachedRowrunEmptyFrameResetCleanReport {
                height: 3,
                row_offsets_len: 4,
                cleared_runs: true,
                runs_ready: true,
            }
        );
    }

    #[test]
    fn cached_rowrun_ready_state_computes_component_flags() {
        let mut scratch = TraceCachedRowrunReadyStateCleanScratch;

        let report =
            TraceCachedRowrunReadyStateCleaner::new(TraceCachedRowrunReadyStateCleanConfig)
                .compute(
                    TraceCachedRowrunReadyStateCleanArgs {
                        labels_rooted: true,
                        geom_ready: true,
                        chains_ready: false,
                        extrema_ready: true,
                        bounds_requested: false,
                        lean_bounds: false,
                        relabel_roots: true,
                        relabel_bounds: true,
                        post_compact: false,
                        prebuild_geom: true,
                        prebuild_chains: false,
                        prebuild_chain_extrema: false,
                    },
                    &mut scratch,
                );

        assert_eq!(
            report,
            TraceCachedRowrunReadyStateCleanReport {
                runs_ready: true,
                labels_ready: true,
                labels_rooted: true,
                bounds_ready: true,
                geom_ready: true,
                chains_ready: false,
                extrema_ready: true,
            }
        );

        let report =
            TraceCachedRowrunReadyStateCleaner::new(TraceCachedRowrunReadyStateCleanConfig)
                .compute(
                    TraceCachedRowrunReadyStateCleanArgs {
                        labels_rooted: true,
                        geom_ready: true,
                        chains_ready: true,
                        extrema_ready: true,
                        bounds_requested: false,
                        lean_bounds: false,
                        relabel_roots: false,
                        relabel_bounds: true,
                        post_compact: false,
                        prebuild_geom: false,
                        prebuild_chains: true,
                        prebuild_chain_extrema: true,
                    },
                    &mut scratch,
                );

        assert_eq!(
            report,
            TraceCachedRowrunReadyStateCleanReport {
                runs_ready: true,
                labels_ready: true,
                labels_rooted: false,
                bounds_ready: true,
                geom_ready: false,
                chains_ready: true,
                extrema_ready: true,
            }
        );
    }

    #[test]
    fn cached_rowrun_ready_state_apply_updates_component_flags() {
        let mut scratch = TraceCachedRowrunReadyStateCleanScratch;
        let mut runs_ready = false;
        let mut labels_ready = false;
        let mut labels_rooted = true;
        let mut bounds_ready = false;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;

        let report =
            TraceCachedRowrunReadyStateCleaner::new(TraceCachedRowrunReadyStateCleanConfig).apply(
                TraceCachedRowrunReadyStateApplyCleanArgs {
                    state: TraceCachedRowrunReadyStateCleanArgs {
                        labels_rooted,
                        geom_ready,
                        chains_ready,
                        extrema_ready,
                        bounds_requested: false,
                        lean_bounds: false,
                        relabel_roots: false,
                        relabel_bounds: true,
                        post_compact: true,
                        prebuild_geom: false,
                        prebuild_chains: false,
                        prebuild_chain_extrema: false,
                    },
                    runs_ready: &mut runs_ready,
                    labels_ready: &mut labels_ready,
                    labels_rooted: &mut labels_rooted,
                    bounds_ready: &mut bounds_ready,
                    geom_ready: &mut geom_ready,
                    chains_ready: &mut chains_ready,
                    extrema_ready: &mut extrema_ready,
                },
                &mut scratch,
            );

        assert_eq!(
            report,
            TraceCachedRowrunReadyStateCleanReport {
                runs_ready: true,
                labels_ready: true,
                labels_rooted: false,
                bounds_ready: true,
                geom_ready: false,
                chains_ready: false,
                extrema_ready: false,
            }
        );
        assert!(runs_ready);
        assert!(labels_ready);
        assert!(!labels_rooted);
        assert!(bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
    }

    #[test]
    fn direct_run_clean_params_derive_threshold_configs() {
        let params = TraceDualGridDirectRunCleanParams {
            tile_size: 32,
            threshold: 7,
            min_range: 11,
            merge_gap: 2,
            min_dark_pixels: 3,
            min_mixed_cell_range: 5,
            count_pixels: true,
        };

        let rowrun = params.rowrun_config();
        assert_eq!(rowrun.tile_size, 32);
        assert_eq!(rowrun.threshold, 7);
        assert_eq!(rowrun.min_range, 11);
        assert_eq!(rowrun.merge_gap, 2);
        assert_eq!(rowrun.min_dark_pixels, 3);
        assert_eq!(rowrun.min_mixed_cell_range, 5);
        assert!(rowrun.count_pixels);

        let full_label = params.full_label_config();
        assert_eq!(full_label.tile_size, 32);
        assert_eq!(full_label.threshold, 7);

        let roi_cell = params.roi_cell_config();
        assert_eq!(roi_cell.tile_size, 32);
        assert_eq!(roi_cell.threshold, 7);
        assert_eq!(roi_cell.min_dark_pixels, 3);

        let count_emit = params.count_emit_config(8);
        assert_eq!(count_emit.tile_size, 32);
        assert_eq!(count_emit.count_tile_size, 8);
        assert_eq!(count_emit.threshold, 7);
        assert_eq!(count_emit.min_range, 11);
        assert_eq!(count_emit.min_mixed_cell_range, 5);
    }

    #[test]
    fn dual_grid_threshold_full_label_cleaner_owns_label_ready_state() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut runs_ready = false;
        let mut labels_ready = false;
        let mut labels_rooted = true;
        let mut bounds_ready = false;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch =
            TraceDualGridThresholdFullLabelCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceDualGridThresholdFullLabelCleaner::new(
            TraceDualGridThresholdFullLabelCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            },
        )
        .apply(
            TraceDualGridThresholdFullLabelCleanArgs {
                gray: &gray,
                width: 8,
                height: 2,
                active_cells: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: Some(&mut x0),
                y0: Some(&mut y0),
                x1: Some(&mut x1),
                y1: Some(&mut y1),
                pixels: Some(&mut pixels),
                runs_ready: &mut runs_ready,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
                geom_ready: Some(&mut geom_ready),
                chains_ready: Some(&mut chains_ready),
                extrema_ready: Some(&mut extrema_ready),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert_eq!(report.label_count, 5);
        assert_eq!(row_offsets, [0, 3, 5]);
        assert!(runs_ready);
        assert!(labels_ready);
        assert!(!labels_rooted);
        assert!(bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
    }

    #[test]
    fn dual_grid_roi_cell_threshold_run_publish_cleaner_owns_cached_pixels() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let rois = [crate::ByteMaskRoi {
            x0: 4,
            y0: 0,
            x1: 8,
            y1: 2,
        }];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut cached_mask_pixels = 99;
        let mut runs_ready = false;
        let mut scratch = TraceDualGridRoiCellThresholdRunPublishCleanScratch::<
            crate::ComponentRunRecord,
        >::default();

        let report = TraceDualGridRoiCellThresholdRunPublishCleaner::new(
            TraceDualGridRoiCellThresholdRunPublishCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            },
        )
        .publish(
            TraceDualGridRoiCellThresholdRunPublishCleanArgs {
                gray: &gray,
                rois: &rois,
                width: 8,
                height: 2,
                pad: 0,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                cached_mask_pixels: &mut cached_mask_pixels,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 6);
        assert_eq!(report.run_count, 3);
        assert_eq!(cached_mask_pixels, 6);
        assert_eq!(row_offsets, [0, 2, 3]);
        assert_eq!(runs.len(), 3);
        assert!(runs_ready);
    }

    #[test]
    fn dual_grid_cached_roi_rowrun_publish_cleaner_owns_roi_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let rois = [crate::ByteMaskRoi {
            x0: 4,
            y0: 0,
            x1: 8,
            y1: 2,
        }];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut cached_mask_pixels = 99;
        let mut runs_ready = false;
        let mut scratch =
            TraceDualGridCachedRoiRowrunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceDualGridCachedRoiRowrunPublishCleaner::new(
            TraceDualGridCachedRoiRowrunPublishCleanConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            },
        )
        .publish(
            TraceDualGridCachedRoiRowrunPublishCleanArgs {
                gray: &gray,
                rois: &rois,
                width: 8,
                height: 2,
                pad: 0,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                cached_mask_pixels: &mut cached_mask_pixels,
                runs_ready: &mut runs_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 6);
        assert_eq!(report.run_count, 3);
        assert_eq!(cached_mask_pixels, 6);
        assert_eq!(row_offsets, [0, 2, 3]);
        assert_eq!(runs.len(), 3);
        assert!(runs_ready);
    }

    #[test]
    fn dual_grid_cached_roi_rowrun_label_cleaner_publishes_and_labels_roi_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let rois = [crate::ByteMaskRoi {
            x0: 4,
            y0: 0,
            x1: 8,
            y1: 2,
        }];
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<crate::ComponentRunRecord>::new();
        let mut current_runs = Vec::<crate::ComponentRunRecord>::new();
        let mut cached_mask_pixels = 99;
        let mut mask_ready = true;
        let mut runs_ready = false;
        let mut labels_ready = false;
        let mut labels_rooted = false;
        let mut bounds_ready = false;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch =
            TraceDualGridCachedRoiRowrunLabelCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceDualGridCachedRoiRowrunLabelCleaner::new(
            TraceDualGridCachedRoiRowrunLabelCleanConfig {
                publish: TraceDualGridCachedRoiRowrunPublishCleanConfig {
                    tile_size: 4,
                    threshold: 5,
                    min_range: 1,
                    merge_gap: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    count_pixels: true,
                },
                label_runs: true,
            },
        )
        .publish(
            TraceDualGridCachedRoiRowrunLabelCleanArgs {
                gray: &gray,
                rois: &rois,
                width: 8,
                height: 2,
                pad: 0,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                cached_mask_pixels: &mut cached_mask_pixels,
                mask_ready: &mut mask_ready,
                runs_ready: &mut runs_ready,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
                geom_ready: &mut geom_ready,
                chains_ready: &mut chains_ready,
                extrema_ready: &mut extrema_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.publish.mask_pixels, 6);
        assert_eq!(report.publish.run_count, 3);
        assert_eq!(report.label.map(|label| label.label_count), Some(3));
        assert_eq!(cached_mask_pixels, 6);
        assert_eq!(row_offsets, [0, 2, 3]);
        assert_eq!(runs.len(), 3);
        assert!(!mask_ready);
        assert!(runs_ready);
        assert!(labels_ready);
        assert!(labels_rooted);
        assert!(bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
        assert_eq!(x0[0], 4);
        assert_eq!(x1[2], 7);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn dual_grid_direct_cell_gate_cleaner_owns_keep_grid() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut keep = vec![9u8; 3];
        let mut scratch = TraceDualGridDirectCellGateCleanScratch::default();

        let report =
            TraceDualGridDirectCellGateCleaner::new(TraceDualGridDirectCellGateCleanConfig {
                min_box_area: 1,
                min_component_cells: 0,
                min_fill_x1000: 0,
                max_aspect_x100: 0,
                halo_cells: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
            })
            .apply(
                TraceDualGridDirectCellGateCleanArgs {
                    gray: gray.as_slice(),
                    keep_cells: &mut keep,
                    width,
                    height,
                    tile_size,
                    threshold: 6,
                    min_range: 11,
                    tile_backgrounds: &vec![20; tw * th],
                    tile_ranges: &vec![11; tw * th],
                    tile_mins: &vec![0; tw * th],
                    shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                    shifted_ranges: &vec![11; shifted_tw * shifted_th],
                    shifted_mins: &vec![0; shifted_tw * shifted_th],
                    cell_mins: &vec![0; cells_x * cells_y],
                    cell_maxs: &vec![0; cells_x * cells_y],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceDualGridDirectCellGateCleanReport {
                active_cell_count: cells_x * cells_y,
                kept_cell_count: cells_x * cells_y,
                component_count: 2,
                kept_component_count: 1,
            }
        );
        assert_eq!(keep, vec![1; cells_x * cells_y]);
    }

    #[test]
    fn dual_grid_direct_cell_gate_cleaner_owns_zero_frame_state() {
        let mut keep = vec![1, 2, 3];
        let mut scratch = TraceDualGridDirectCellGateCleanScratch::default();

        let report = TraceDualGridDirectCellGateCleaner::new(
            TraceDualGridDirectCellGateCleanConfig::default(),
        )
        .apply(
            TraceDualGridDirectCellGateCleanArgs {
                gray: &[],
                keep_cells: &mut keep,
                width: 0,
                height: 0,
                tile_size: 4,
                threshold: 6,
                min_range: 11,
                tile_backgrounds: &[],
                tile_ranges: &[],
                tile_mins: &[],
                shifted_backgrounds: &[],
                shifted_ranges: &[],
                shifted_mins: &[],
                cell_mins: &[],
                cell_maxs: &[],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report, TraceDualGridDirectCellGateCleanReport::default());
        assert!(keep.is_empty());
    }

    #[test]
    fn component_run_entry_byte_mask_materialize_cleaner_uses_primary_runs() {
        let runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 3,
                label: 1,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 0,
                x1: 2,
                label: 2,
            },
        ];
        let fallback_runs = vec![crate::ComponentRunRecord {
            y: 1,
            x0: 3,
            x1: 4,
            label: 3,
        }];
        let mut mask = vec![7u8; 1];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceComponentRunEntryByteMaskMaterializeCleanScratch::default();

        let report = TraceComponentRunEntryByteMaskMaterializeCleaner::new(
            TraceComponentRunEntryByteMaskMaterializeCleanConfig {
                clamp_to_frame: true,
                active_value: 255,
                inactive_value: 0,
            },
        )
        .apply(
            TraceComponentRunEntryByteMaskMaterializeCleanArgs {
                mask: &mut mask,
                runs: &runs,
                fallback_runs: &fallback_runs,
                width: 4,
                height: 2,
                active_labels: None,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: Some(&mut cached_mask_pixels),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 4);
        assert_eq!(report.run_count, 2);
        assert_eq!(mask, vec![0, 255, 255, 0, 255, 255, 0, 0]);
        assert!(cache_ready);
        assert_eq!(cached_mask_pixels, 4);
    }

    #[test]
    fn component_run_entry_byte_mask_materialize_cleaner_uses_fallback_runs() {
        let fallback_runs = vec![crate::ComponentRunRecord {
            y: 1,
            x0: 2,
            x1: 4,
            label: 1,
        }];
        let mut mask = Vec::new();
        let mut cache_ready = false;
        let mut scratch = TraceComponentRunEntryByteMaskMaterializeCleanScratch::default();

        let report = TraceComponentRunEntryByteMaskMaterializeCleaner::new(
            TraceComponentRunEntryByteMaskMaterializeCleanConfig {
                clamp_to_frame: true,
                active_value: 255,
                inactive_value: 0,
            },
        )
        .apply(
            TraceComponentRunEntryByteMaskMaterializeCleanArgs {
                mask: &mut mask,
                runs: &[] as &[crate::ComponentRunRecord],
                fallback_runs: &fallback_runs,
                width: 4,
                height: 2,
                active_labels: None,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: None,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 2);
        assert_eq!(report.run_count, 1);
        assert_eq!(mask, vec![0, 0, 0, 0, 0, 0, 255, 255]);
        assert!(cache_ready);
    }

    #[test]
    fn current_component_run_full_label_cleaner_owns_label_ready_state() {
        let mut runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 3,
                label: 9,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 4,
                label: 10,
            },
        ];
        let mut row_offsets = vec![0, 1, 2];
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = vec![crate::ComponentRunRecord {
            y: 9,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut current_runs = previous_runs.clone();
        let mut labels_ready = false;
        let mut labels_rooted = false;
        let mut bounds_ready = false;
        let mut scratch =
            TraceCurrentComponentRunFullLabelCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceCurrentComponentRunFullLabelCleaner::new(
            TraceCurrentComponentRunFullLabelCleanConfig::default(),
        )
        .apply(
            TraceCurrentComponentRunFullLabelCleanArgs {
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                width: 5,
                height: 2,
                parent: &mut parent,
                x0: Some(&mut x0),
                y0: Some(&mut y0),
                x1: Some(&mut x1),
                y1: Some(&mut y1),
                pixels: Some(&mut pixels),
                previous_runs: &mut previous_runs,
                current_runs: &mut current_runs,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.label_count, 2);
        assert_eq!(report.run_count, 2);
        assert_eq!(row_offsets, vec![0, 1, 2]);
        assert!(labels_ready);
        assert!(labels_rooted);
        assert!(bounds_ready);
        assert_eq!(parent[1], 0);
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 4);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 4);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn byte_mask_run_components_cleaner_owns_component_publish() {
        let mut mask = vec![255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0];
        let mut parent = Vec::new();
        let mut runs = Vec::<crate::ComponentRunRecord>::new();
        let mut row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = vec![crate::ComponentRunRecord {
            y: 9,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut current_runs = previous_runs.clone();
        let mut scratch =
            TraceByteMaskRunComponentsCleanScratch::<crate::ComponentRunRecord>::default();

        let report =
            TraceByteMaskRunComponentsCleaner::new(TraceByteMaskRunComponentsCleanConfig {
                foreground_is_nonzero: true,
            })
            .apply(
                TraceByteMaskRunComponentsCleanArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 4,
                    parent: &mut parent,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(row_offsets, vec![0, 1, 2, 3, 3]);
        let root = runs[1].label as usize;
        assert_eq!(runs[2].label as usize, root);
        assert_eq!(parent[root], root);
        assert_eq!(x0[root], 0);
        assert_eq!(y0[root], 0);
        assert_eq!(x1[root], 2);
        assert_eq!(y1[root], 3);
        assert_eq!(pixels[root], 5);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn byte_mask_roi_gap_fill_cleaner_owns_roi_publish_gap_close_then_fill() {
        let width = 9;
        let height = 3;
        let mut mask = vec![0; width * height];
        mask[1 + width] = 255;
        mask[2 + width] = 255;
        mask[5 + width] = 255;
        mask[8 + width] = 255;
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 7,
            y1: 3,
        }];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut external_labels = Vec::new();
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch =
            TraceByteMaskRoiGapFillCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceByteMaskRoiGapFillCleaner::new(TraceByteMaskRoiGapFillCleanConfig {
            max_gap: 2,
            foreground_is_nonzero: true,
            filter: None,
        })
        .apply(
            TraceByteMaskRoiGapFillCleanArgs {
                mask: &mut mask,
                rois: &rois,
                width,
                height,
                pad: 0,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                parent: &mut parent,
                external_labels: &mut external_labels,
                filled_runs: &mut filled_runs,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.source_mask_pixels, 3);
        assert_eq!(report.gap_run_count, 1);
        assert_eq!(report.mask_pixels, cached_mask_pixels);
        assert!(cache_ready);
    }
}
