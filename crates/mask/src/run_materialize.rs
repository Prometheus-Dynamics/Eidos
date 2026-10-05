use crate::{
    BinaryRun, BinaryTraceRun, ByteMaskRoiBounds, CompactRunImage, ComponentRunRecord,
    ComponentRunSpan, ComponentRunSpanEntry, ComponentRunSpanFromEntry, ComponentShapeKeepConfig,
    ComponentShapeKeeper, ComponentShapeStats, EidosResult, RunImage,
    TraceCurrentByteMaskRunComponentsPublishArgs, TraceCurrentByteMaskRunComponentsPublishConfig,
    TraceCurrentByteMaskRunComponentsPublishScratch, TraceCurrentByteMaskRunComponentsPublisher,
    TraceCurrentComponentRunFullLabelArgs, TraceCurrentComponentRunFullLabelScratch,
    TraceCurrentComponentRunFullLabeler,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRunMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRunMaterializeScratch {
    pub runs: RunImage,
}

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskComponentRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskEntryComponentRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ByteMaskEntryComponentRunPublishArgs<'a, R> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ByteMaskEntryRoiComponentRunPublishArgs<'a, R, Roi> {
    pub mask: &'a [u8],
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRunMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRunMaterializeScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
}

pub type ByteMaskEntryComponentRunMaterializeConfig = ByteMaskComponentRunMaterializeConfig;
pub type ByteMaskEntryComponentRunMaterializeReport = ByteMaskComponentRunMaterializeReport;
pub type ByteMaskEntryComponentRunPublishConfig = ByteMaskComponentRunMaterializeConfig;
pub type ByteMaskEntryComponentRunPublishReport = ByteMaskComponentRunMaterializeReport;
pub type ByteMaskEntryRoiComponentRunPublishConfig = ByteMaskRoiComponentRunMaterializeConfig;
pub type ByteMaskEntryRoiComponentRunPublishReport = ByteMaskRoiComponentRunMaterializeReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteMaskEntryComponentRunMaterializeScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    materialize: ByteMaskComponentRunMaterializeScratch,
}

impl<R> Default for ByteMaskEntryComponentRunMaterializeScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            materialize: ByteMaskComponentRunMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteMaskEntryComponentRunPublishScratch<R> {
    materialize: ByteMaskEntryComponentRunMaterializeScratch<R>,
}

impl<R> Default for ByteMaskEntryComponentRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            materialize: ByteMaskEntryComponentRunMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteMaskEntryRoiComponentRunPublishScratch<R> {
    materialize: ByteMaskEntryRoiComponentRunMaterializeScratch<R>,
}

impl<R> Default for ByteMaskEntryRoiComponentRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            materialize: ByteMaskEntryRoiComponentRunMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskRoiComponentRunMaterializeArgs<'a, R> {
    pub mask: &'a [u8],
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunRoiClipArgs<'a, R> {
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunEntryRoiClipArgs<'a, Run, Roi> {
    pub runs: &'a [Run],
    pub row_offsets: &'a [usize],
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryRoiClipPublishArgs<'a, Run, Roi> {
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
}

#[derive(Debug)]
pub struct TraceForegroundRunRoiClipPublishArgs<'a, Run, Roi> {
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiComponentRunMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRoiClipConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiComponentRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRoiClipReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiComponentRunMaterializeScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    intervals: Vec<(usize, usize)>,
}

pub type ByteMaskEntryRoiComponentRunMaterializeArgs<'a, R> =
    ByteMaskRoiComponentRunMaterializeArgs<'a, R>;
pub type ByteMaskEntryRoiComponentRunMaterializeConfig = ByteMaskRoiComponentRunMaterializeConfig;
pub type ByteMaskEntryRoiComponentRunMaterializeReport = ByteMaskRoiComponentRunMaterializeReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteMaskEntryRoiComponentRunMaterializeScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    materialize: ByteMaskRoiComponentRunMaterializeScratch,
}

impl<R> Default for ByteMaskEntryRoiComponentRunMaterializeScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            materialize: ByteMaskRoiComponentRunMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRoiClipScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    intervals: Vec<(usize, usize)>,
}

pub type ComponentRunEntryRoiClipConfig = ComponentRunRoiClipConfig;
pub type ComponentRunEntryRoiClipReport = ComponentRunRoiClipReport;
pub type ComponentRunEntryRoiClipPublishConfig = ComponentRunRoiClipConfig;
pub type ComponentRunEntryRoiClipPublishReport = ComponentRunRoiClipReport;
pub type TraceForegroundRunRoiClipPublishConfig = ComponentRunRoiClipConfig;
pub type TraceForegroundRunRoiClipPublishReport = ComponentRunRoiClipReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryRoiClipScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    intervals: Vec<(usize, usize)>,
}

impl<R> Default for ComponentRunEntryRoiClipScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            intervals: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryRoiClipPublishScratch<R> {
    clip: ComponentRunEntryRoiClipScratch<R>,
}

impl<R> Default for ComponentRunEntryRoiClipPublishScratch<R> {
    fn default() -> Self {
        Self {
            clip: ComponentRunEntryRoiClipScratch::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ActiveCellByteMaskComponentRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub active_cells: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveCellByteMaskComponentRunMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveCellByteMaskComponentRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub cell_cols: usize,
    pub cell_rows: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveCellByteMaskComponentRunMaterializeScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
}

pub type ActiveCellByteMaskEntryComponentRunMaterializeArgs<'a> =
    ActiveCellByteMaskComponentRunMaterializeArgs<'a>;
pub type ActiveCellByteMaskEntryComponentRunMaterializeConfig =
    ActiveCellByteMaskComponentRunMaterializeConfig;
pub type ActiveCellByteMaskEntryComponentRunMaterializeReport =
    ActiveCellByteMaskComponentRunMaterializeReport;
pub type ActiveCellByteMaskEntryComponentRunPublishConfig =
    ActiveCellByteMaskComponentRunMaterializeConfig;
pub type ActiveCellByteMaskEntryComponentRunPublishReport =
    ActiveCellByteMaskComponentRunMaterializeReport;
pub type TraceActiveCellByteMaskRunPublishReport = ActiveCellByteMaskEntryComponentRunPublishReport;

#[derive(Debug)]
pub struct ActiveCellByteMaskEntryComponentRunPublishArgs<'a, R> {
    pub mask: &'a [u8],
    pub active_cells: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceActiveCellByteMaskRunPublishArgs<'a, R> {
    pub mask: &'a [u8],
    pub active_cells: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveCellByteMaskEntryComponentRunMaterializeScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    materialize: ActiveCellByteMaskComponentRunMaterializeScratch,
}

impl<R> Default for ActiveCellByteMaskEntryComponentRunMaterializeScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            materialize: ActiveCellByteMaskComponentRunMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveCellByteMaskEntryComponentRunPublishScratch<R> {
    materialize: ActiveCellByteMaskEntryComponentRunMaterializeScratch<R>,
}

impl<R> Default for ActiveCellByteMaskEntryComponentRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            materialize: ActiveCellByteMaskEntryComponentRunMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceActiveCellByteMaskRunPublishScratch<R> {
    publish: ActiveCellByteMaskEntryComponentRunPublishScratch<R>,
}

impl<R> Default for TraceActiveCellByteMaskRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ActiveCellByteMaskEntryComponentRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CountGridRunMaterializeArgs<'a> {
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Debug)]
pub struct TraceCountGridCompactRunMaterializeArgs<'a> {
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
    pub threshold: u8,
    pub segments: &'a mut Vec<(usize, usize)>,
    pub runs: &'a mut Vec<BinaryRun>,
    pub dst: &'a mut CompactRunImage,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunMaterializeConfig {
    pub threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub count_cols: usize,
    pub count_rows: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRunMaterializeScratch {
    pub runs: RunImage,
    segments: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCountGridCompactRunMaterializeScratch;

#[derive(Debug)]
pub struct CountGridByteMaskMaterializeArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Debug)]
pub struct TraceCountGridByteMaskMaterializeArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridByteMaskMaterializeConfig {
    pub threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridByteMaskMaterializeReport {
    pub mask_pixels: usize,
    pub count_cols: usize,
    pub count_rows: usize,
}

pub type TraceCountGridByteMaskMaterializeConfig = CountGridByteMaskMaterializeConfig;
pub type TraceCountGridByteMaskMaterializeReport = CountGridByteMaskMaterializeReport;
pub type TraceCountGridCompactRunMaterializeReport = CountGridRunMaterializeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridByteMaskMaterializeScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceCountGridByteMaskMaterializeScratch {
    materialize: CountGridByteMaskMaterializeScratch,
}

#[derive(Debug)]
pub struct ByteMaskCountGridArgs<'a> {
    pub counts: &'a mut Vec<u8>,
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskCountGridConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskCountGridReport {
    pub mask_pixels: usize,
    pub count_cols: usize,
    pub count_rows: usize,
    pub count_cells: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskCountGridScratch;

#[derive(Clone, Copy, Debug)]
pub struct ActiveCountGridByteMaskRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveCountGridByteMaskRunMaterializeConfig {
    pub threshold: u8,
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveCountGridByteMaskRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub count_cols: usize,
    pub count_rows: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveCountGridByteMaskRunMaterializeScratch {
    pub runs: RunImage,
}

pub struct ActiveCountGridByteMaskRunMaterializer {
    config: ActiveCountGridByteMaskRunMaterializeConfig,
}

pub type ActiveCountGridByteMaskRunMaterializeCleanArgs<'a> =
    ActiveCountGridByteMaskRunMaterializeArgs<'a>;
pub type ActiveCountGridByteMaskRunMaterializeCleanConfig =
    ActiveCountGridByteMaskRunMaterializeConfig;
pub type ActiveCountGridByteMaskRunMaterializeCleanReport =
    ActiveCountGridByteMaskRunMaterializeReport;
pub type ActiveCountGridByteMaskRunMaterializeCleanScratch =
    ActiveCountGridByteMaskRunMaterializeScratch;

pub struct ActiveCountGridByteMaskRunMaterializeCleaner {
    config: ActiveCountGridByteMaskRunMaterializeCleanConfig,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunMaterializeArgs<'a> {
    pub width: usize,
    pub height: usize,
    pub active_labels: Option<&'a [u8]>,
}

#[derive(Clone, Copy, Debug)]
pub struct BinaryRunCompactMaterializeArgs {
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct BinaryRunByteMaskMaterializeArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [BinaryRun],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct TraceByteMaskRunPublishArgs<'a, R> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceByteMaskRoiRunPublishArgs<'a, R, Roi> {
    pub mask: &'a [u8],
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskRunPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskRoiRunPublishArgs<'a, R, Roi> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceBinaryRunCompactMaterializeArgs<'a> {
    pub trace_runs: &'a [BinaryTraceRun],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<BinaryRun>,
    pub dst: &'a mut CompactRunImage,
}

#[derive(Debug)]
pub struct TraceComponentRunCompactMaterializeArgs<'a, R> {
    pub component_runs: &'a [R],
    pub width: usize,
    pub height: usize,
    pub active_labels: Option<&'a [u8]>,
    pub runs: &'a mut Vec<BinaryRun>,
    pub dst: &'a mut CompactRunImage,
}

#[derive(Debug)]
pub struct TraceByteMaskCompactRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<BinaryRun>,
    pub dst: &'a mut CompactRunImage,
}

#[derive(Debug)]
pub struct ComponentRunByteMaskMaterializeArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [ComponentRunSpan],
    pub width: usize,
    pub height: usize,
    pub active_labels: Option<&'a [u8]>,
}

#[derive(Debug)]
pub struct ComponentRunEntryByteMaskMaterializeArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub width: usize,
    pub height: usize,
    pub active_labels: Option<&'a [u8]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMaterializeConfig {
    pub clamp_to_frame: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunByteMaskMaterializeConfig {
    pub clamp_to_frame: bool,
    pub active_value: u8,
    pub inactive_value: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BinaryRunCompactMaterializeConfig {
    pub clamp_to_frame: bool,
}

pub type TraceBinaryRunCompactMaterializeConfig = BinaryRunCompactMaterializeConfig;
pub type TraceComponentRunCompactMaterializeConfig = ComponentRunMaterializeConfig;
pub type TraceByteMaskCompactRunMaterializeConfig = ByteMaskRunMaterializeConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinaryRunByteMaskMaterializeConfig {
    pub clamp_to_frame: bool,
    pub active_value: u8,
    pub inactive_value: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BinaryRunCompactMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

pub type TraceBinaryRunCompactMaterializeReport = BinaryRunCompactMaterializeReport;
pub type TraceComponentRunCompactMaterializeReport = ComponentRunMaterializeReport;
pub type TraceByteMaskCompactRunMaterializeReport = ByteMaskRunMaterializeReport;
pub type TraceByteMaskRunPublishReport = ByteMaskEntryComponentRunPublishReport;
pub type TraceByteMaskRoiRunPublishReport = ByteMaskEntryRoiComponentRunPublishReport;
pub type TraceCurrentByteMaskRunPublishReport = TraceByteMaskRunPublishReport;
pub type TraceCurrentByteMaskRoiRunPublishReport = TraceByteMaskRoiRunPublishReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BinaryRunByteMaskMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunByteMaskMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

pub type ComponentRunEntryByteMaskMaterializeConfig = ComponentRunByteMaskMaterializeConfig;
pub type ComponentRunEntryByteMaskMaterializeReport = ComponentRunByteMaskMaterializeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMaterializeScratch {
    pub runs: RunImage,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunByteMaskMaterializeScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryByteMaskMaterializeScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceBinaryRunCompactMaterializeScratch;

pub type TraceBinaryRunCompactMaterializeCleanArgs<'a> = TraceBinaryRunCompactMaterializeArgs<'a>;
pub type TraceBinaryRunCompactMaterializeCleanConfig = TraceBinaryRunCompactMaterializeConfig;
pub type TraceBinaryRunCompactMaterializeCleanReport = TraceBinaryRunCompactMaterializeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceBinaryRunCompactMaterializeCleanScratch {
    materialize: TraceBinaryRunCompactMaterializeScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunCompactMaterializeScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskCompactRunMaterializeScratch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunPublishScratch<R> {
    publish: ByteMaskEntryComponentRunPublishScratch<R>,
}

impl<R> Default for TraceByteMaskRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ByteMaskEntryComponentRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRoiRunPublishScratch<R> {
    publish: ByteMaskEntryRoiComponentRunPublishScratch<R>,
}

impl<R> Default for TraceByteMaskRoiRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ByteMaskEntryRoiComponentRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskRunPublishScratch<R> {
    publish: TraceByteMaskRunPublishScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceByteMaskRunPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskRoiRunPublishScratch<R> {
    publish: TraceByteMaskRoiRunPublishScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskRoiRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceByteMaskRoiRunPublishScratch::default(),
        }
    }
}

#[derive(Debug)]
pub struct ComponentRunFilterMaterializeArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [ComponentRunSpan],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryFilterMaterializeArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryFilterMaterializePublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub active_labels: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
}

#[derive(Debug)]
pub struct TraceComponentRunFilterMaterializeArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub active_labels: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskComponentFilterMaterializeArgs<'a, R, RowRun> {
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
    pub active_labels_cache: &'a mut Vec<u8>,
    pub kept_runs: &'a mut Vec<R>,
}

#[derive(Debug)]
pub struct TraceBinaryRunComponentWorkspaceRestoreArgs<'a> {
    pub trace_runs: &'a [BinaryTraceRun],
    pub trace_row_offsets: &'a [usize],
    pub component_runs: &'a mut Vec<ComponentRunRecord>,
    pub component_row_offsets: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentRunInteriorFillMaterializeArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [ComponentRunSpan],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub current_mask_pixels: Option<usize>,
}

#[derive(Debug)]
pub struct ComponentRunEntryInteriorFillMaterializeArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub current_mask_pixels: Option<usize>,
}

#[derive(Debug)]
pub struct ComponentRunEntryInteriorFillMaterializePublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub current_mask_pixels: Option<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

#[derive(Debug)]
pub struct TraceComponentRunInteriorFillMaterializePublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub component_pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub current_mask_pixels: Option<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunFilterMaterializeConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunNoiseFilterConfig {
    pub min_keep_area: usize,
    pub min_low_density_area: usize,
    pub max_density_x1000: usize,
    pub max_aspect_x100: usize,
    pub aspect_min_area: usize,
}

pub type ComponentRunNoiseFilterCleanConfig = ComponentRunNoiseFilterConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMinAreaFilterConfig {
    pub min_area: usize,
}

pub type ComponentRunMinAreaFilterCleanConfig = ComponentRunMinAreaFilterConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentRunFilterConfig {
    MinArea(ComponentRunMinAreaFilterConfig),
    Noise(ComponentRunNoiseFilterConfig),
    Shape(ComponentShapeKeepConfig),
}

pub type ComponentRunFilterCleanConfig = ComponentRunFilterConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunInteriorFillMaterializeConfig {
    pub fill_value: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunFilterMaterializeReport {
    pub mask_pixels: usize,
    pub kept_components: usize,
    pub kept_runs: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillMaterializeReport {
    pub mask_pixels: usize,
    pub filled_components: usize,
    pub filled_runs: usize,
    pub filled_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunFilterMaterializeScratch {
    pub active_labels: Vec<u8>,
    pub kept_runs: Vec<ComponentRunSpan>,
}

pub type ComponentRunEntryFilterMaterializeConfig = ComponentRunFilterMaterializeConfig;
pub type ComponentRunEntryFilterMaterializeReport = ComponentRunFilterMaterializeReport;
pub type ComponentRunEntryFilterMaterializePublishConfig = ComponentRunFilterMaterializeConfig;
pub type ComponentRunEntryFilterMaterializePublishReport = ComponentRunFilterMaterializeReport;
pub type TraceComponentRunFilterMaterializeConfig = ComponentRunFilterMaterializeConfig;
pub type TraceComponentRunFilterMaterializeReport = ComponentRunFilterMaterializeReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskComponentFilterMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskComponentFilterMaterializeReport {
    pub label_count: usize,
    pub filter: TraceComponentRunFilterMaterializeReport,
    pub mask_ready: bool,
    pub mask_pixels_cached: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceBinaryRunComponentWorkspaceRestoreConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceBinaryRunComponentWorkspaceRestoreReport {
    pub run_count: usize,
    pub row_offset_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryFilterMaterializeScratch<R> {
    pub active_labels: Vec<u8>,
    pub kept_runs: Vec<R>,
}

impl<R> Default for ComponentRunEntryFilterMaterializeScratch<R> {
    fn default() -> Self {
        Self {
            active_labels: Vec::new(),
            kept_runs: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryFilterMaterializePublishScratch<R> {
    materialize: ComponentRunEntryFilterMaterializeScratch<R>,
}

impl<R> Default for ComponentRunEntryFilterMaterializePublishScratch<R> {
    fn default() -> Self {
        Self {
            materialize: ComponentRunEntryFilterMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceComponentRunFilterMaterializeScratch<R> {
    materialize: ComponentRunEntryFilterMaterializeScratch<R>,
}

impl<R> Default for TraceComponentRunFilterMaterializeScratch<R> {
    fn default() -> Self {
        Self {
            materialize: ComponentRunEntryFilterMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskComponentFilterMaterializeScratch<R> {
    label: TraceCurrentByteMaskRunComponentsPublishScratch<R>,
    filter: TraceComponentRunFilterMaterializeScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskComponentFilterMaterializeScratch<R> {
    fn default() -> Self {
        Self {
            label: TraceCurrentByteMaskRunComponentsPublishScratch::default(),
            filter: TraceComponentRunFilterMaterializeScratch::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceBinaryRunComponentWorkspaceRestoreScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillMaterializeScratch {
    pub active_labels: Vec<u8>,
}

pub type ComponentRunEntryInteriorFillMaterializeConfig = ComponentRunInteriorFillMaterializeConfig;
pub type ComponentRunEntryInteriorFillMaterializeReport = ComponentRunInteriorFillMaterializeReport;
pub type ComponentRunEntryInteriorFillMaterializePublishConfig =
    ComponentRunInteriorFillMaterializeConfig;
pub type ComponentRunEntryInteriorFillMaterializePublishReport =
    ComponentRunInteriorFillMaterializeReport;
pub type TraceComponentRunInteriorFillMaterializePublishConfig =
    ComponentRunInteriorFillMaterializeConfig;
pub type TraceComponentRunInteriorFillMaterializePublishReport =
    ComponentRunInteriorFillMaterializeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryInteriorFillMaterializeScratch {
    pub active_labels: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryInteriorFillMaterializePublishScratch {
    materialize: ComponentRunEntryInteriorFillMaterializeScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunInteriorFillMaterializePublishScratch {
    materialize: ComponentRunEntryInteriorFillMaterializePublishScratch,
}

#[derive(Debug)]
pub struct ComponentRunPublishArgs<'a> {
    pub runs: &'a [ComponentRunSpan],
    pub component_pixels: &'a [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPublishConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPublishReport {
    pub mask_pixels: usize,
    pub active_components: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPublishScratch {
    pub active_labels: Vec<u8>,
    pub runs: Vec<ComponentRunSpan>,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunEntryPublishArgs<'a, R> {
    pub runs: &'a [R],
    pub component_pixels: &'a [usize],
}

#[derive(Debug)]
pub struct ComponentRunEntryPublishIntoArgs<'a, R> {
    pub runs: &'a [R],
    pub component_pixels: &'a [usize],
    pub active_labels: &'a mut Vec<u8>,
    pub published_runs: &'a mut Vec<R>,
}

#[derive(Debug)]
pub struct TraceLabeledComponentRunPublishArgs<'a, R> {
    pub runs: &'a [R],
    pub component_pixels: &'a [usize],
    pub active_labels: &'a mut Vec<u8>,
    pub published_runs: &'a mut Vec<R>,
}

#[derive(Debug)]
pub struct TraceCurrentComponentRunForegroundPublishArgs<'a, R, RowRun> {
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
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
}

pub type ComponentRunEntryPublishConfig = ComponentRunPublishConfig;
pub type ComponentRunEntryPublishReport = ComponentRunPublishReport;
pub type ComponentRunEntryPublishIntoConfig = ComponentRunEntryPublishConfig;
pub type ComponentRunEntryPublishIntoReport = ComponentRunEntryPublishReport;
pub type TraceLabeledComponentRunPublishConfig = ComponentRunEntryPublishConfig;
pub type TraceLabeledComponentRunPublishReport = ComponentRunEntryPublishReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentComponentRunForegroundPublishConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentComponentRunForegroundPublishReport {
    pub label_count: usize,
    pub mask_pixels: usize,
    pub active_components: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryPublishScratch<R> {
    pub active_labels: Vec<u8>,
    pub runs: Vec<R>,
}

impl<R> Default for ComponentRunEntryPublishScratch<R> {
    fn default() -> Self {
        Self {
            active_labels: Vec::new(),
            runs: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryPublishIntoScratch<R> {
    publish: ComponentRunEntryPublishScratch<R>,
}

impl<R> Default for ComponentRunEntryPublishIntoScratch<R> {
    fn default() -> Self {
        Self {
            publish: ComponentRunEntryPublishScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceLabeledComponentRunPublishScratch<R> {
    publish: ComponentRunEntryPublishIntoScratch<R>,
}

impl<R> Default for TraceLabeledComponentRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ComponentRunEntryPublishIntoScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentComponentRunForegroundPublishScratch<R> {
    label: TraceCurrentComponentRunFullLabelScratch<R>,
    publish: TraceLabeledComponentRunPublishScratch<R>,
}

impl<R> Default for TraceCurrentComponentRunForegroundPublishScratch<R> {
    fn default() -> Self {
        Self {
            label: TraceCurrentComponentRunFullLabelScratch::default(),
            publish: TraceLabeledComponentRunPublishScratch::default(),
        }
    }
}

pub struct ByteMaskRunMaterializer {
    config: ByteMaskRunMaterializeConfig,
}

pub struct ByteMaskComponentRunMaterializer {
    config: ByteMaskComponentRunMaterializeConfig,
}

pub struct ByteMaskEntryComponentRunMaterializer {
    config: ByteMaskEntryComponentRunMaterializeConfig,
}

pub struct ByteMaskEntryComponentRunPublisher {
    config: ByteMaskEntryComponentRunPublishConfig,
}

pub struct ByteMaskRoiComponentRunMaterializer {
    config: ByteMaskRoiComponentRunMaterializeConfig,
}

pub struct ByteMaskEntryRoiComponentRunMaterializer {
    config: ByteMaskEntryRoiComponentRunMaterializeConfig,
}

pub struct ByteMaskEntryRoiComponentRunPublisher {
    config: ByteMaskEntryRoiComponentRunPublishConfig,
}

pub struct ComponentRunRoiClipper {
    config: ComponentRunRoiClipConfig,
}

pub struct ComponentRunEntryRoiClipper {
    config: ComponentRunEntryRoiClipConfig,
}

pub struct ComponentRunEntryRoiClipPublisher {
    config: ComponentRunEntryRoiClipConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunRoiClipPublishScratch<R> {
    clip: ComponentRunEntryRoiClipPublishScratch<R>,
}

impl<R> Default for TraceForegroundRunRoiClipPublishScratch<R> {
    fn default() -> Self {
        Self {
            clip: ComponentRunEntryRoiClipPublishScratch::default(),
        }
    }
}

pub struct TraceForegroundRunRoiClipPublisher {
    config: TraceForegroundRunRoiClipPublishConfig,
}

pub struct ActiveCellByteMaskComponentRunMaterializer {
    config: ActiveCellByteMaskComponentRunMaterializeConfig,
}

pub struct ActiveCellByteMaskEntryComponentRunMaterializer {
    config: ActiveCellByteMaskEntryComponentRunMaterializeConfig,
}

pub struct ActiveCellByteMaskEntryComponentRunPublisher {
    config: ActiveCellByteMaskEntryComponentRunPublishConfig,
}

pub struct TraceActiveCellByteMaskRunPublisher;

pub struct CountGridRunMaterializer {
    config: CountGridRunMaterializeConfig,
}

pub struct TraceCountGridCompactRunMaterializer;

pub type TraceCountGridCompactRunMaterializeCleanArgs<'a> =
    TraceCountGridCompactRunMaterializeArgs<'a>;
pub type TraceCountGridCompactRunMaterializeCleanReport = TraceCountGridCompactRunMaterializeReport;
pub type TraceCountGridCompactRunMaterializeCleanScratch =
    TraceCountGridCompactRunMaterializeScratch;

pub struct TraceCountGridCompactRunMaterializeCleaner;

pub struct CountGridByteMaskMaterializer {
    config: CountGridByteMaskMaterializeConfig,
}

pub struct TraceCountGridByteMaskMaterializer {
    config: TraceCountGridByteMaskMaterializeConfig,
}

pub struct ByteMaskCountGridBuilder {
    config: ByteMaskCountGridConfig,
}

pub type ByteMaskCountGridCleanArgs<'a> = ByteMaskCountGridArgs<'a>;
pub type ByteMaskCountGridCleanConfig = ByteMaskCountGridConfig;
pub type ByteMaskCountGridCleanReport = ByteMaskCountGridReport;
pub type ByteMaskCountGridCleanScratch = ByteMaskCountGridScratch;

pub struct ByteMaskCountGridCleaner {
    builder: ByteMaskCountGridBuilder,
}

pub struct ComponentRunMaterializer {
    config: ComponentRunMaterializeConfig,
}

pub struct BinaryRunCompactMaterializer {
    config: BinaryRunCompactMaterializeConfig,
}

pub struct TraceByteMaskRunPublisher;

pub struct TraceByteMaskRoiRunPublisher;

pub struct TraceBinaryRunCompactMaterializer {
    config: TraceBinaryRunCompactMaterializeConfig,
}

pub struct TraceBinaryRunCompactMaterializeCleaner {
    config: TraceBinaryRunCompactMaterializeCleanConfig,
}

pub struct TraceComponentRunCompactMaterializer {
    config: TraceComponentRunCompactMaterializeConfig,
}

pub type TraceComponentRunCompactMaterializeCleanArgs<'a, R> =
    TraceComponentRunCompactMaterializeArgs<'a, R>;
pub type TraceComponentRunCompactMaterializeCleanConfig = TraceComponentRunCompactMaterializeConfig;
pub type TraceComponentRunCompactMaterializeCleanReport = TraceComponentRunCompactMaterializeReport;
pub type TraceComponentRunCompactMaterializeCleanScratch =
    TraceComponentRunCompactMaterializeScratch;

pub struct TraceComponentRunCompactMaterializeCleaner {
    config: TraceComponentRunCompactMaterializeCleanConfig,
}

pub struct TraceByteMaskCompactRunMaterializer {
    config: TraceByteMaskCompactRunMaterializeConfig,
}

pub type TraceByteMaskCompactRunMaterializeCleanArgs<'a> =
    TraceByteMaskCompactRunMaterializeArgs<'a>;
pub type TraceByteMaskCompactRunMaterializeCleanConfig = TraceByteMaskCompactRunMaterializeConfig;
pub type TraceByteMaskCompactRunMaterializeCleanReport = TraceByteMaskCompactRunMaterializeReport;
pub type TraceByteMaskCompactRunMaterializeCleanScratch = TraceByteMaskCompactRunMaterializeScratch;

pub struct TraceByteMaskCompactRunMaterializeCleaner {
    config: TraceByteMaskCompactRunMaterializeCleanConfig,
}

pub struct BinaryRunByteMaskMaterializer {
    config: BinaryRunByteMaskMaterializeConfig,
}

pub struct ComponentRunByteMaskMaterializer {
    config: ComponentRunByteMaskMaterializeConfig,
}

pub struct ComponentRunEntryByteMaskMaterializer {
    config: ComponentRunEntryByteMaskMaterializeConfig,
}

pub struct ComponentRunFilterMaterializer {
    config: ComponentRunFilterMaterializeConfig,
}

pub struct ComponentRunEntryFilterMaterializer {
    config: ComponentRunEntryFilterMaterializeConfig,
}

pub struct ComponentRunEntryFilterMaterializePublisher {
    config: ComponentRunEntryFilterMaterializePublishConfig,
}

pub struct TraceComponentRunFilterMaterializer {
    config: TraceComponentRunFilterMaterializeConfig,
}

pub struct TraceCurrentByteMaskComponentFilterMaterializer {
    config: TraceCurrentByteMaskComponentFilterMaterializeConfig,
}

pub struct TraceBinaryRunComponentWorkspaceRestorer {
    config: TraceBinaryRunComponentWorkspaceRestoreConfig,
}

pub struct ComponentRunInteriorFillMaterializer {
    config: ComponentRunInteriorFillMaterializeConfig,
}

pub struct ComponentRunEntryInteriorFillMaterializer {
    config: ComponentRunEntryInteriorFillMaterializeConfig,
}

pub struct ComponentRunEntryInteriorFillMaterializePublisher {
    config: ComponentRunEntryInteriorFillMaterializePublishConfig,
}

pub struct TraceComponentRunInteriorFillMaterializePublisher {
    config: TraceComponentRunInteriorFillMaterializePublishConfig,
}

pub struct ComponentRunPublisher {
    config: ComponentRunPublishConfig,
}

pub struct ComponentRunEntryPublisher {
    config: ComponentRunEntryPublishConfig,
}

pub struct ComponentRunEntryPublishInto {
    config: ComponentRunEntryPublishIntoConfig,
}

pub struct TraceLabeledComponentRunPublisher {
    config: TraceLabeledComponentRunPublishConfig,
}

pub struct TraceCurrentComponentRunForegroundPublisher {
    config: TraceCurrentComponentRunForegroundPublishConfig,
}

impl ByteMaskRunMaterializer {
    pub fn new(config: ByteMaskRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRunMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskRunMaterializeArgs<'_>,
        scratch: &mut ByteMaskRunMaterializeScratch,
    ) -> EidosResult<ByteMaskRunMaterializeReport> {
        let mut runs = Vec::new();
        let report = self.collect_runs_into(args, &mut runs)?;
        scratch
            .runs
            .rebuild_from_sorted_runs(args.width as u32, args.height as u32, runs)?;
        Ok(report)
    }

    pub fn collect_runs_into(
        &self,
        args: ByteMaskRunMaterializeArgs<'_>,
        runs: &mut Vec<BinaryRun>,
    ) -> EidosResult<ByteMaskRunMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask run materializer dimensions exceed run image coordinates",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask run materializer source is smaller than dimensions",
            });
        }

        runs.clear();
        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            let row = &args.mask[y * args.width..(y + 1) * args.width];
            mask_pixels += append_mask_row_runs(row, y, self.config.foreground_is_nonzero, runs);
        }
        Ok(ByteMaskRunMaterializeReport {
            mask_pixels,
            run_count: runs.len(),
        })
    }

    pub fn collect_compact_runs_into(
        &self,
        args: ByteMaskRunMaterializeArgs<'_>,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<ByteMaskRunMaterializeReport> {
        let report = self.collect_runs_into(args, runs)?;
        dst.rebuild_from_sorted_binary_runs(
            args.width as u32,
            args.height as u32,
            runs.iter().copied(),
        )?;
        Ok(report)
    }
}

impl Default for ByteMaskRunMaterializer {
    fn default() -> Self {
        Self::new(ByteMaskRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ByteMaskComponentRunMaterializer {
    pub fn new(config: ByteMaskComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskComponentRunMaterializeArgs<'_>,
        scratch: &mut ByteMaskComponentRunMaterializeScratch,
    ) -> EidosResult<ByteMaskComponentRunMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask component run materializer dimensions exceed run coordinates",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask component run materializer source is smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row = &args.mask[y * args.width..(y + 1) * args.width];
            mask_pixels += append_mask_row_component_runs(
                row,
                y,
                self.config.foreground_is_nonzero,
                &mut scratch.runs,
            );
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(ByteMaskComponentRunMaterializeReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for ByteMaskComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ByteMaskComponentRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ByteMaskEntryComponentRunMaterializer {
    pub fn new(config: ByteMaskEntryComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskEntryComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: ByteMaskEntryComponentRunMaterializeArgs<'_>,
        scratch: &mut ByteMaskEntryComponentRunMaterializeScratch<R>,
    ) -> EidosResult<ByteMaskEntryComponentRunMaterializeReport> {
        let report = ByteMaskComponentRunMaterializer::new(ByteMaskComponentRunMaterializeConfig {
            foreground_is_nonzero: self.config.foreground_is_nonzero,
        })
        .apply(
            ByteMaskComponentRunMaterializeArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.materialize,
        )?;

        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .materialize
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.materialize.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ByteMaskEntryComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ByteMaskEntryComponentRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ByteMaskEntryComponentRunPublisher {
    pub fn new(config: ByteMaskEntryComponentRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskEntryComponentRunPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: ByteMaskEntryComponentRunPublishArgs<'_, R>,
        scratch: &mut ByteMaskEntryComponentRunPublishScratch<R>,
    ) -> EidosResult<ByteMaskEntryComponentRunPublishReport> {
        let report = ByteMaskEntryComponentRunMaterializer::new(
            ByteMaskEntryComponentRunMaterializeConfig {
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            },
        )
        .apply(
            ByteMaskEntryComponentRunMaterializeArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.materialize,
        )?;

        args.runs.clear();
        args.runs.append(&mut scratch.materialize.runs);
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.materialize.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ByteMaskEntryComponentRunPublisher {
    fn default() -> Self {
        Self::new(ByteMaskEntryComponentRunPublishConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ByteMaskRoiComponentRunMaterializer {
    pub fn new(config: ByteMaskRoiComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRoiComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskRoiComponentRunMaterializeArgs<'_, R>,
        scratch: &mut ByteMaskRoiComponentRunMaterializeScratch,
    ) -> EidosResult<ByteMaskRoiComponentRunMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask ROI component run materializer dimensions exceed run coordinates",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask ROI component run materializer source is smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        if args.rois.is_empty() || args.width == 0 || args.height == 0 {
            scratch.row_offsets.fill(0);
            return Ok(ByteMaskRoiComponentRunMaterializeReport {
                mask_pixels: 0,
                run_count: 0,
            });
        }

        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            scratch.intervals.clear();
            for roi in args.rois {
                let y0 = roi.y0().saturating_sub(args.pad);
                let y1 = roi.y1().saturating_add(args.pad).min(args.height);
                if y < y0 || y >= y1 {
                    continue;
                }
                let x0 = roi.x0().saturating_sub(args.pad).min(args.width);
                let x1 = roi.x1().saturating_add(args.pad).min(args.width);
                if x0 < x1 {
                    scratch.intervals.push((x0, x1));
                }
            }
            if scratch.intervals.is_empty() {
                continue;
            }
            scratch.intervals.sort_unstable_by_key(|(x0, _)| *x0);
            let row = y * args.width;
            let mut active = false;
            let mut clip_x0 = 0usize;
            let mut clip_x1 = 0usize;
            for (x0, x1) in scratch.intervals.iter().copied() {
                if !active {
                    clip_x0 = x0;
                    clip_x1 = x1;
                    active = true;
                } else if x0 <= clip_x1 {
                    clip_x1 = clip_x1.max(x1);
                } else {
                    mask_pixels += append_mask_interval_component_runs(
                        &args.mask[row + clip_x0..row + clip_x1],
                        y,
                        clip_x0,
                        self.config.foreground_is_nonzero,
                        &mut scratch.runs,
                    );
                    clip_x0 = x0;
                    clip_x1 = x1;
                }
            }
            if active {
                mask_pixels += append_mask_interval_component_runs(
                    &args.mask[row + clip_x0..row + clip_x1],
                    y,
                    clip_x0,
                    self.config.foreground_is_nonzero,
                    &mut scratch.runs,
                );
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(ByteMaskRoiComponentRunMaterializeReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for ByteMaskRoiComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ByteMaskRoiComponentRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ByteMaskEntryRoiComponentRunMaterializer {
    pub fn new(config: ByteMaskEntryRoiComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskEntryRoiComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: ByteMaskEntryRoiComponentRunMaterializeArgs<'_, Roi>,
        scratch: &mut ByteMaskEntryRoiComponentRunMaterializeScratch<Run>,
    ) -> EidosResult<ByteMaskEntryRoiComponentRunMaterializeReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let report = ByteMaskRoiComponentRunMaterializer::new(self.config).apply(
            ByteMaskRoiComponentRunMaterializeArgs {
                mask: args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
            },
            &mut scratch.materialize,
        )?;

        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .materialize
                .runs
                .iter()
                .copied()
                .map(Run::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.materialize.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ByteMaskEntryRoiComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ByteMaskEntryRoiComponentRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ByteMaskEntryRoiComponentRunPublisher {
    pub fn new(config: ByteMaskEntryRoiComponentRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskEntryRoiComponentRunPublishConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: ByteMaskEntryRoiComponentRunPublishArgs<'_, Run, Roi>,
        scratch: &mut ByteMaskEntryRoiComponentRunPublishScratch<Run>,
    ) -> EidosResult<ByteMaskEntryRoiComponentRunPublishReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let report = ByteMaskEntryRoiComponentRunMaterializer::new(self.config).apply(
            ByteMaskEntryRoiComponentRunMaterializeArgs {
                mask: args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
            },
            &mut scratch.materialize,
        )?;

        args.runs.clear();
        args.runs.append(&mut scratch.materialize.runs);
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.materialize.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ByteMaskEntryRoiComponentRunPublisher {
    fn default() -> Self {
        Self::new(ByteMaskEntryRoiComponentRunPublishConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl TraceByteMaskRunPublisher {
    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: TraceByteMaskRunPublishArgs<'_, R>,
        scratch: &mut TraceByteMaskRunPublishScratch<R>,
    ) -> EidosResult<TraceByteMaskRunPublishReport> {
        ByteMaskEntryComponentRunPublisher::new(ByteMaskEntryComponentRunPublishConfig {
            foreground_is_nonzero: args.foreground_is_nonzero,
        })
        .apply(
            ByteMaskEntryComponentRunPublishArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                runs: args.runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceByteMaskRunPublisher {
    fn default() -> Self {
        Self
    }
}

impl TraceByteMaskRoiRunPublisher {
    pub fn apply<Run, Roi>(
        &self,
        args: TraceByteMaskRoiRunPublishArgs<'_, Run, Roi>,
        scratch: &mut TraceByteMaskRoiRunPublishScratch<Run>,
    ) -> EidosResult<TraceByteMaskRoiRunPublishReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        ByteMaskEntryRoiComponentRunPublisher::new(ByteMaskEntryRoiComponentRunPublishConfig {
            foreground_is_nonzero: args.foreground_is_nonzero,
        })
        .apply(
            ByteMaskEntryRoiComponentRunPublishArgs {
                mask: args.mask,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
                runs: args.runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceByteMaskRoiRunPublisher {
    fn default() -> Self {
        Self
    }
}

pub struct TraceCurrentByteMaskRunPublisher;

impl TraceCurrentByteMaskRunPublisher {
    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: TraceCurrentByteMaskRunPublishArgs<'_, R>,
        scratch: &mut TraceCurrentByteMaskRunPublishScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskRunPublishReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            args.mask.resize(pixels, 0);
        }
        TraceByteMaskRunPublisher.apply(
            TraceByteMaskRunPublishArgs {
                mask: args.mask.as_slice(),
                width: args.width,
                height: args.height,
                foreground_is_nonzero: args.foreground_is_nonzero,
                runs: args.runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceCurrentByteMaskRunPublisher {
    fn default() -> Self {
        Self
    }
}

pub struct TraceCurrentByteMaskRoiRunPublisher;

impl TraceCurrentByteMaskRoiRunPublisher {
    pub fn apply<Run, Roi>(
        &self,
        args: TraceCurrentByteMaskRoiRunPublishArgs<'_, Run, Roi>,
        scratch: &mut TraceCurrentByteMaskRoiRunPublishScratch<Run>,
    ) -> EidosResult<TraceCurrentByteMaskRoiRunPublishReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            args.mask.resize(pixels, 0);
        }
        TraceByteMaskRoiRunPublisher.apply(
            TraceByteMaskRoiRunPublishArgs {
                mask: args.mask.as_slice(),
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
                foreground_is_nonzero: args.foreground_is_nonzero,
                runs: args.runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceCurrentByteMaskRoiRunPublisher {
    fn default() -> Self {
        Self
    }
}

impl ComponentRunRoiClipper {
    pub fn new(config: ComponentRunRoiClipConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRoiClipConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: ComponentRunRoiClipArgs<'_, R>,
        scratch: &mut ComponentRunRoiClipScratch,
    ) -> EidosResult<ComponentRunRoiClipReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run ROI clip dimensions exceed run coordinates",
            });
        }
        if args.row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run ROI clip row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        if args.rois.is_empty() || args.width == 0 || args.height == 0 {
            scratch.row_offsets.fill(0);
            return Ok(ComponentRunRoiClipReport::default());
        }

        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            scratch.intervals.clear();
            for roi in args.rois {
                let y0 = roi.y0().saturating_sub(args.pad);
                let y1 = roi.y1().saturating_add(args.pad).min(args.height);
                if y < y0 || y >= y1 {
                    continue;
                }
                let x0 = roi.x0().saturating_sub(args.pad).min(args.width);
                let x1 = roi.x1().saturating_add(args.pad).min(args.width);
                if x0 < x1 {
                    scratch.intervals.push((x0, x1));
                }
            }
            if scratch.intervals.is_empty() {
                continue;
            }
            scratch.intervals.sort_unstable_by_key(|(x0, _)| *x0);

            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());
            if row_start > row_end {
                continue;
            }
            let mut run_index = row_start;
            let mut active = false;
            let mut clip_x0 = 0usize;
            let mut clip_x1 = 0usize;
            for (x0, x1) in scratch.intervals.iter().copied() {
                if !active {
                    clip_x0 = x0;
                    clip_x1 = x1;
                    active = true;
                } else if x0 <= clip_x1 {
                    clip_x1 = clip_x1.max(x1);
                } else {
                    mask_pixels += push_clipped_component_runs(
                        y,
                        clip_x0,
                        clip_x1,
                        args.runs,
                        row_end,
                        &mut run_index,
                        &mut scratch.runs,
                    );
                    clip_x0 = x0;
                    clip_x1 = x1;
                }
            }
            if active {
                mask_pixels += push_clipped_component_runs(
                    y,
                    clip_x0,
                    clip_x1,
                    args.runs,
                    row_end,
                    &mut run_index,
                    &mut scratch.runs,
                );
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(ComponentRunRoiClipReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for ComponentRunRoiClipper {
    fn default() -> Self {
        Self::new(ComponentRunRoiClipConfig)
    }
}

impl ComponentRunEntryRoiClipper {
    pub fn new(config: ComponentRunEntryRoiClipConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryRoiClipConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: ComponentRunEntryRoiClipArgs<'_, Run, Roi>,
        scratch: &mut ComponentRunEntryRoiClipScratch<Run>,
    ) -> EidosResult<ComponentRunEntryRoiClipReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry ROI clip dimensions exceed run coordinates",
            });
        }
        if args.row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry ROI clip row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        if args.rois.is_empty() || args.width == 0 || args.height == 0 {
            scratch.row_offsets.fill(0);
            return Ok(ComponentRunEntryRoiClipReport::default());
        }

        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            scratch.intervals.clear();
            for roi in args.rois {
                let y0 = roi.y0().saturating_sub(args.pad);
                let y1 = roi.y1().saturating_add(args.pad).min(args.height);
                if y < y0 || y >= y1 {
                    continue;
                }
                let x0 = roi.x0().saturating_sub(args.pad).min(args.width);
                let x1 = roi.x1().saturating_add(args.pad).min(args.width);
                if x0 < x1 {
                    scratch.intervals.push((x0, x1));
                }
            }
            if scratch.intervals.is_empty() {
                continue;
            }
            scratch.intervals.sort_unstable_by_key(|(x0, _)| *x0);

            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());
            if row_start > row_end {
                continue;
            }
            let mut run_index = row_start;
            let mut active = false;
            let mut clip_x0 = 0usize;
            let mut clip_x1 = 0usize;
            for (x0, x1) in scratch.intervals.iter().copied() {
                if !active {
                    clip_x0 = x0;
                    clip_x1 = x1;
                    active = true;
                } else if x0 <= clip_x1 {
                    clip_x1 = clip_x1.max(x1);
                } else {
                    mask_pixels += push_clipped_component_run_entries(
                        y,
                        clip_x0,
                        clip_x1,
                        args.runs,
                        row_end,
                        &mut run_index,
                        &mut scratch.runs,
                    );
                    clip_x0 = x0;
                    clip_x1 = x1;
                }
            }
            if active {
                mask_pixels += push_clipped_component_run_entries(
                    y,
                    clip_x0,
                    clip_x1,
                    args.runs,
                    row_end,
                    &mut run_index,
                    &mut scratch.runs,
                );
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(ComponentRunEntryRoiClipReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for ComponentRunEntryRoiClipper {
    fn default() -> Self {
        Self::new(ComponentRunEntryRoiClipConfig::default())
    }
}

impl ComponentRunEntryRoiClipPublisher {
    pub fn new(config: ComponentRunEntryRoiClipPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryRoiClipPublishConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: ComponentRunEntryRoiClipPublishArgs<'_, Run, Roi>,
        scratch: &mut ComponentRunEntryRoiClipPublishScratch<Run>,
    ) -> EidosResult<ComponentRunEntryRoiClipPublishReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let report = ComponentRunEntryRoiClipper::new(self.config).apply(
            ComponentRunEntryRoiClipArgs {
                runs: args.runs.as_slice(),
                row_offsets: args.row_offsets.as_slice(),
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
            },
            &mut scratch.clip,
        )?;

        args.runs.clear();
        args.runs.append(&mut scratch.clip.runs);
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.clip.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ComponentRunEntryRoiClipPublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryRoiClipPublishConfig::default())
    }
}

impl TraceForegroundRunRoiClipPublisher {
    pub fn new(config: TraceForegroundRunRoiClipPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceForegroundRunRoiClipPublishConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: TraceForegroundRunRoiClipPublishArgs<'_, Run, Roi>,
        scratch: &mut TraceForegroundRunRoiClipPublishScratch<Run>,
    ) -> EidosResult<TraceForegroundRunRoiClipPublishReport>
    where
        Run: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        ComponentRunEntryRoiClipPublisher::new(self.config).apply(
            ComponentRunEntryRoiClipPublishArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                rois: args.rois,
                width: args.width,
                height: args.height,
                pad: args.pad,
            },
            &mut scratch.clip,
        )
    }
}

impl Default for TraceForegroundRunRoiClipPublisher {
    fn default() -> Self {
        Self::new(TraceForegroundRunRoiClipPublishConfig::default())
    }
}

impl ActiveCellByteMaskComponentRunMaterializer {
    pub fn new(config: ActiveCellByteMaskComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveCellByteMaskComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ActiveCellByteMaskComponentRunMaterializeArgs<'_>,
        scratch: &mut ActiveCellByteMaskComponentRunMaterializeScratch,
    ) -> EidosResult<ActiveCellByteMaskComponentRunMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active-cell byte mask component run materializer dimensions exceed run coordinates",
            });
        }
        if args.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active-cell byte mask component run materializer cell size is zero",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active-cell byte mask component run materializer source is smaller than dimensions",
            });
        }
        let cell_cols = args.width.div_ceil(args.cell_size);
        let cell_rows = args.height.div_ceil(args.cell_size);
        if args.active_cells.len() != cell_cols.saturating_mul(cell_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active-cell byte mask component run materializer active grid dimensions are incompatible",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row = &args.mask[y * args.width..(y + 1) * args.width];
            let cell_row = (y / args.cell_size) * cell_cols;
            let mut cell_x = 0usize;
            while cell_x < cell_cols {
                while cell_x < cell_cols && args.active_cells[cell_row + cell_x] == 0 {
                    cell_x += 1;
                }
                let start_cell = cell_x;
                while cell_x < cell_cols && args.active_cells[cell_row + cell_x] != 0 {
                    cell_x += 1;
                }
                if start_cell == cell_x {
                    continue;
                }
                let x0 = start_cell * args.cell_size;
                let x1 = (cell_x * args.cell_size).min(args.width);
                mask_pixels += append_mask_interval_component_runs(
                    &row[x0..x1],
                    y,
                    x0,
                    self.config.foreground_is_nonzero,
                    &mut scratch.runs,
                );
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(ActiveCellByteMaskComponentRunMaterializeReport {
            mask_pixels,
            run_count: scratch.runs.len(),
            cell_cols,
            cell_rows,
        })
    }
}

impl Default for ActiveCellByteMaskComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ActiveCellByteMaskComponentRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ActiveCellByteMaskEntryComponentRunMaterializer {
    pub fn new(config: ActiveCellByteMaskEntryComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveCellByteMaskEntryComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: ActiveCellByteMaskEntryComponentRunMaterializeArgs<'_>,
        scratch: &mut ActiveCellByteMaskEntryComponentRunMaterializeScratch<R>,
    ) -> EidosResult<ActiveCellByteMaskEntryComponentRunMaterializeReport> {
        let report = ActiveCellByteMaskComponentRunMaterializer::new(self.config).apply(
            ActiveCellByteMaskComponentRunMaterializeArgs {
                mask: args.mask,
                active_cells: args.active_cells,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
            },
            &mut scratch.materialize,
        )?;

        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .materialize
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.materialize.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ActiveCellByteMaskEntryComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ActiveCellByteMaskEntryComponentRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ActiveCellByteMaskEntryComponentRunPublisher {
    pub fn new(config: ActiveCellByteMaskEntryComponentRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveCellByteMaskEntryComponentRunPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: ActiveCellByteMaskEntryComponentRunPublishArgs<'_, R>,
        scratch: &mut ActiveCellByteMaskEntryComponentRunPublishScratch<R>,
    ) -> EidosResult<ActiveCellByteMaskEntryComponentRunPublishReport> {
        let report = ActiveCellByteMaskEntryComponentRunMaterializer::new(self.config).apply(
            ActiveCellByteMaskEntryComponentRunMaterializeArgs {
                mask: args.mask,
                active_cells: args.active_cells,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
            },
            &mut scratch.materialize,
        )?;

        args.runs.clear();
        args.runs.append(&mut scratch.materialize.runs);
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.materialize.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ActiveCellByteMaskEntryComponentRunPublisher {
    fn default() -> Self {
        Self::new(ActiveCellByteMaskEntryComponentRunPublishConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl TraceActiveCellByteMaskRunPublisher {
    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: TraceActiveCellByteMaskRunPublishArgs<'_, R>,
        scratch: &mut TraceActiveCellByteMaskRunPublishScratch<R>,
    ) -> EidosResult<TraceActiveCellByteMaskRunPublishReport> {
        ActiveCellByteMaskEntryComponentRunPublisher::new(
            ActiveCellByteMaskEntryComponentRunPublishConfig {
                foreground_is_nonzero: args.foreground_is_nonzero,
            },
        )
        .apply(
            ActiveCellByteMaskEntryComponentRunPublishArgs {
                mask: args.mask,
                active_cells: args.active_cells,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
                runs: args.runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceActiveCellByteMaskRunPublisher {
    fn default() -> Self {
        Self
    }
}

impl CountGridRunMaterializer {
    pub fn new(config: CountGridRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRunMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: CountGridRunMaterializeArgs<'_>,
        scratch: &mut CountGridRunMaterializeScratch,
    ) -> EidosResult<CountGridRunMaterializeReport> {
        let mut runs = Vec::new();
        let report = self.collect_runs_into(args, &mut scratch.segments, &mut runs)?;
        scratch
            .runs
            .rebuild_from_sorted_runs(args.width as u32, args.height as u32, runs)?;
        Ok(report)
    }

    pub fn collect_runs_into(
        &self,
        args: CountGridRunMaterializeArgs<'_>,
        segments: &mut Vec<(usize, usize)>,
        runs: &mut Vec<BinaryRun>,
    ) -> EidosResult<CountGridRunMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "count grid run materializer dimensions exceed run image coordinates",
            });
        }
        if args.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "count grid run materializer cell size is zero",
            });
        }
        let count_cols = args.width / args.cell_size;
        let count_rows = args.height / args.cell_size;
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "count grid run materializer source is smaller than dimensions",
            });
        }

        runs.clear();
        let mut mask_pixels = 0usize;
        for ty in 0..count_rows {
            segments.clear();
            let row = ty * count_cols;
            let mut tx = 0usize;
            while tx < count_cols {
                while tx < count_cols && args.counts[row + tx] < self.config.threshold {
                    tx += 1;
                }
                let start_tx = tx;
                while tx < count_cols && args.counts[row + tx] >= self.config.threshold {
                    tx += 1;
                }
                if start_tx == tx {
                    continue;
                }
                let x0 = start_tx * args.cell_size;
                let x1 = tx * args.cell_size;
                mask_pixels += x1.saturating_sub(x0) * args.cell_size;
                segments.push((x0, x1));
            }
            for y in ty * args.cell_size..(ty + 1) * args.cell_size {
                for &(x0, x1) in segments.iter() {
                    runs.push(BinaryRun {
                        y: y as u32,
                        start_x: x0 as u32,
                        end_x: x1 as u32,
                    });
                }
            }
        }
        Ok(CountGridRunMaterializeReport {
            mask_pixels,
            run_count: runs.len(),
            count_cols,
            count_rows,
        })
    }

    pub fn collect_compact_runs_into(
        &self,
        args: CountGridRunMaterializeArgs<'_>,
        segments: &mut Vec<(usize, usize)>,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<CountGridRunMaterializeReport> {
        let report = self.collect_runs_into(args, segments, runs)?;
        dst.rebuild_from_sorted_binary_runs(
            args.width as u32,
            args.height as u32,
            runs.iter().copied(),
        )?;
        Ok(report)
    }
}

impl Default for CountGridRunMaterializer {
    fn default() -> Self {
        Self::new(CountGridRunMaterializeConfig { threshold: 1 })
    }
}

impl TraceCountGridCompactRunMaterializer {
    pub fn apply(
        &self,
        args: TraceCountGridCompactRunMaterializeArgs<'_>,
        _scratch: &mut TraceCountGridCompactRunMaterializeScratch,
    ) -> EidosResult<TraceCountGridCompactRunMaterializeReport> {
        CountGridRunMaterializer::new(CountGridRunMaterializeConfig {
            threshold: args.threshold,
        })
        .collect_compact_runs_into(
            CountGridRunMaterializeArgs {
                counts: args.counts,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
            },
            args.segments,
            args.runs,
            args.dst,
        )
    }
}

impl Default for TraceCountGridCompactRunMaterializer {
    fn default() -> Self {
        Self
    }
}

impl TraceCountGridCompactRunMaterializeCleaner {
    pub fn apply(
        &self,
        args: TraceCountGridCompactRunMaterializeCleanArgs<'_>,
        scratch: &mut TraceCountGridCompactRunMaterializeCleanScratch,
    ) -> EidosResult<TraceCountGridCompactRunMaterializeCleanReport> {
        TraceCountGridCompactRunMaterializer.apply(args, scratch)
    }
}

impl Default for TraceCountGridCompactRunMaterializeCleaner {
    fn default() -> Self {
        Self
    }
}

impl CountGridByteMaskMaterializer {
    pub fn new(config: CountGridByteMaskMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridByteMaskMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: CountGridByteMaskMaterializeArgs<'_>,
        _scratch: &mut CountGridByteMaskMaterializeScratch,
    ) -> EidosResult<CountGridByteMaskMaterializeReport> {
        if args.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "count grid byte mask materializer cell size is zero",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(0);

        let count_cols = args.width / args.cell_size;
        let count_rows = args.height / args.cell_size;
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "count grid byte mask materializer source is smaller than dimensions",
            });
        }

        let mut mask_pixels = 0usize;
        for ty in 0..count_rows {
            let count_row = ty * count_cols;
            let y0 = ty * args.cell_size;
            for tx in 0..count_cols {
                if args.counts[count_row + tx] < self.config.threshold {
                    continue;
                }
                let x0 = tx * args.cell_size;
                let x1 = (x0 + args.cell_size).min(args.width);
                for y in y0..(y0 + args.cell_size).min(args.height) {
                    let row = y * args.width;
                    args.mask[row + x0..row + x1].fill(255);
                }
                mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0) * args.cell_size);
            }
        }

        Ok(CountGridByteMaskMaterializeReport {
            mask_pixels,
            count_cols,
            count_rows,
        })
    }
}

impl Default for CountGridByteMaskMaterializer {
    fn default() -> Self {
        Self::new(CountGridByteMaskMaterializeConfig { threshold: 1 })
    }
}

impl TraceCountGridByteMaskMaterializer {
    pub fn new(config: TraceCountGridByteMaskMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCountGridByteMaskMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceCountGridByteMaskMaterializeArgs<'_>,
        scratch: &mut TraceCountGridByteMaskMaterializeScratch,
    ) -> EidosResult<TraceCountGridByteMaskMaterializeReport> {
        CountGridByteMaskMaterializer::new(self.config).apply(
            CountGridByteMaskMaterializeArgs {
                mask: args.mask,
                counts: args.counts,
                width: args.width,
                height: args.height,
                cell_size: args.cell_size,
            },
            &mut scratch.materialize,
        )
    }
}

impl Default for TraceCountGridByteMaskMaterializer {
    fn default() -> Self {
        Self::new(TraceCountGridByteMaskMaterializeConfig::default())
    }
}

impl ByteMaskCountGridBuilder {
    pub fn new(config: ByteMaskCountGridConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskCountGridConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskCountGridArgs<'_>,
        _scratch: &mut ByteMaskCountGridScratch,
    ) -> EidosResult<ByteMaskCountGridReport> {
        if args.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask count grid builder cell size is zero",
            });
        }

        let count_cols = args.width / args.cell_size;
        let count_rows = args.height / args.cell_size;
        let count_cells = count_cols.saturating_mul(count_rows);
        args.counts.resize(count_cells, 0);
        args.counts.fill(0);

        if args.mask.len() < args.width.saturating_mul(args.height) {
            return Ok(ByteMaskCountGridReport {
                mask_pixels: 0,
                count_cols,
                count_rows,
                count_cells,
            });
        }

        let mut mask_pixels = 0usize;
        for ty in 0..count_rows {
            let y0 = ty * args.cell_size;
            for tx in 0..count_cols {
                let x0 = tx * args.cell_size;
                let mut count = 0u8;
                for yy in 0..args.cell_size {
                    let offset = (y0 + yy) * args.width + x0;
                    for xx in 0..args.cell_size {
                        let pixel = args.mask[offset + xx];
                        let active = if self.config.foreground_is_nonzero {
                            pixel != 0
                        } else {
                            pixel == 0
                        };
                        count = count.saturating_add(u8::from(active));
                    }
                }
                args.counts[ty * count_cols + tx] = count;
                mask_pixels = mask_pixels.saturating_add(count as usize);
            }
        }

        Ok(ByteMaskCountGridReport {
            mask_pixels,
            count_cols,
            count_rows,
            count_cells,
        })
    }
}

impl ByteMaskCountGridCleaner {
    pub fn new(config: ByteMaskCountGridCleanConfig) -> Self {
        Self {
            builder: ByteMaskCountGridBuilder::new(config),
        }
    }

    pub fn config(&self) -> ByteMaskCountGridCleanConfig {
        self.builder.config()
    }

    pub fn apply(
        &self,
        args: ByteMaskCountGridCleanArgs<'_>,
        scratch: &mut ByteMaskCountGridCleanScratch,
    ) -> EidosResult<ByteMaskCountGridCleanReport> {
        self.builder.apply(args, scratch)
    }
}

impl Default for ByteMaskCountGridBuilder {
    fn default() -> Self {
        Self::new(ByteMaskCountGridConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl Default for ByteMaskCountGridCleaner {
    fn default() -> Self {
        Self::new(ByteMaskCountGridCleanConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl ActiveCountGridByteMaskRunMaterializer {
    pub fn new(config: ActiveCountGridByteMaskRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveCountGridByteMaskRunMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ActiveCountGridByteMaskRunMaterializeArgs<'_>,
        scratch: &mut ActiveCountGridByteMaskRunMaterializeScratch,
    ) -> EidosResult<ActiveCountGridByteMaskRunMaterializeReport> {
        let mut runs = Vec::new();
        let report = self.collect_runs_into(args, &mut runs)?;
        scratch
            .runs
            .rebuild_from_sorted_runs(args.width as u32, args.height as u32, runs)?;
        Ok(report)
    }

    pub fn collect_runs_into(
        &self,
        args: ActiveCountGridByteMaskRunMaterializeArgs<'_>,
        runs: &mut Vec<BinaryRun>,
    ) -> EidosResult<ActiveCountGridByteMaskRunMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active count-grid byte mask run materializer dimensions exceed run image coordinates",
            });
        }
        if args.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active count-grid byte mask run materializer cell size is zero",
            });
        }
        if args.mask.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active count-grid byte mask run materializer mask is smaller than dimensions",
            });
        }
        let count_cols = args.width / args.cell_size;
        let count_rows = args.height / args.cell_size;
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "active count-grid byte mask run materializer counts are smaller than dimensions",
            });
        }

        runs.clear();
        let mut mask_pixels = 0usize;
        for y in 0..args.height {
            let cell_y = y / args.cell_size;
            if cell_y >= count_rows {
                break;
            }
            let row_offset = y * args.width;
            let count_row = cell_y * count_cols;
            let mut cell_x = 0usize;
            while cell_x < count_cols {
                while cell_x < count_cols && args.counts[count_row + cell_x] < self.config.threshold
                {
                    cell_x += 1;
                }
                let start_cell = cell_x;
                while cell_x < count_cols
                    && args.counts[count_row + cell_x] >= self.config.threshold
                {
                    cell_x += 1;
                }
                if start_cell == cell_x {
                    continue;
                }

                let x_offset = start_cell * args.cell_size;
                let x_end = (cell_x * args.cell_size).min(args.width);
                let row = &args.mask[row_offset + x_offset..row_offset + x_end];
                let mut x = 0usize;
                while x < row.len() {
                    while x < row.len() && !self.is_foreground(row[x]) {
                        x += 1;
                    }
                    let x0 = x;
                    while x < row.len() && self.is_foreground(row[x]) {
                        x += 1;
                    }
                    if x0 == x {
                        continue;
                    }
                    mask_pixels = mask_pixels.saturating_add(x - x0);
                    runs.push(BinaryRun {
                        y: y as u32,
                        start_x: (x_offset + x0) as u32,
                        end_x: (x_offset + x) as u32,
                    });
                }
            }
        }

        Ok(ActiveCountGridByteMaskRunMaterializeReport {
            mask_pixels,
            run_count: runs.len(),
            count_cols,
            count_rows,
        })
    }

    pub fn collect_compact_runs_into(
        &self,
        args: ActiveCountGridByteMaskRunMaterializeArgs<'_>,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<ActiveCountGridByteMaskRunMaterializeReport> {
        let report = self.collect_runs_into(args, runs)?;
        dst.rebuild_from_sorted_binary_runs(
            args.width as u32,
            args.height as u32,
            runs.iter().copied(),
        )?;
        Ok(report)
    }

    #[inline(always)]
    fn is_foreground(&self, value: u8) -> bool {
        (value != 0) == self.config.foreground_is_nonzero
    }
}

impl Default for ActiveCountGridByteMaskRunMaterializer {
    fn default() -> Self {
        Self::new(ActiveCountGridByteMaskRunMaterializeConfig {
            threshold: 1,
            foreground_is_nonzero: true,
        })
    }
}

impl ActiveCountGridByteMaskRunMaterializeCleaner {
    pub fn new(config: ActiveCountGridByteMaskRunMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveCountGridByteMaskRunMaterializeCleanConfig {
        self.config
    }

    pub fn collect_compact_runs_into(
        &self,
        args: ActiveCountGridByteMaskRunMaterializeCleanArgs<'_>,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<ActiveCountGridByteMaskRunMaterializeCleanReport> {
        ActiveCountGridByteMaskRunMaterializer::new(self.config)
            .collect_compact_runs_into(args, runs, dst)
    }
}

impl Default for ActiveCountGridByteMaskRunMaterializeCleaner {
    fn default() -> Self {
        Self::new(ActiveCountGridByteMaskRunMaterializeCleanConfig {
            threshold: 1,
            foreground_is_nonzero: true,
        })
    }
}

impl ComponentRunMaterializer {
    pub fn new(config: ComponentRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunMaterializeConfig {
        self.config
    }

    pub fn apply<I>(
        &self,
        args: ComponentRunMaterializeArgs<'_>,
        source_runs: I,
        scratch: &mut ComponentRunMaterializeScratch,
    ) -> EidosResult<ComponentRunMaterializeReport>
    where
        I: IntoIterator<Item = ComponentRunSpan>,
    {
        let mut runs = Vec::new();
        let report = self.collect_runs_into(args, source_runs, &mut runs)?;
        scratch
            .runs
            .rebuild_from_sorted_runs(args.width as u32, args.height as u32, runs)?;
        Ok(report)
    }

    pub fn collect_runs_into<I>(
        &self,
        args: ComponentRunMaterializeArgs<'_>,
        source_runs: I,
        runs: &mut Vec<BinaryRun>,
    ) -> EidosResult<ComponentRunMaterializeReport>
    where
        I: IntoIterator<Item = ComponentRunSpan>,
    {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run materializer dimensions exceed run image coordinates",
            });
        }

        runs.clear();
        let mut mask_pixels = 0usize;
        for run in source_runs {
            if args
                .active_labels
                .is_some_and(|labels| labels.get(run.label as usize).copied().unwrap_or(0) == 0)
            {
                continue;
            }

            let (y, start_x, end_x) = if self.config.clamp_to_frame {
                (
                    run.y.min(args.height as u32),
                    run.start_x.min(args.width as u32),
                    run.end_x.min(args.width as u32),
                )
            } else {
                (run.y, run.start_x, run.end_x)
            };
            if y >= args.height as u32 || start_x >= end_x || end_x > args.width as u32 {
                continue;
            }

            mask_pixels = mask_pixels.saturating_add((end_x - start_x) as usize);
            runs.push(BinaryRun { y, start_x, end_x });
        }

        Ok(ComponentRunMaterializeReport {
            mask_pixels,
            run_count: runs.len(),
        })
    }

    pub fn collect_compact_runs_into<I>(
        &self,
        args: ComponentRunMaterializeArgs<'_>,
        source_runs: I,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<ComponentRunMaterializeReport>
    where
        I: IntoIterator<Item = ComponentRunSpan>,
    {
        let report = self.collect_runs_into(args, source_runs, runs)?;
        dst.rebuild_from_sorted_binary_runs(
            args.width as u32,
            args.height as u32,
            runs.iter().copied(),
        )?;
        Ok(report)
    }

    pub fn collect_entry_runs_into<I, R>(
        &self,
        args: ComponentRunMaterializeArgs<'_>,
        source_runs: I,
        runs: &mut Vec<BinaryRun>,
    ) -> EidosResult<ComponentRunMaterializeReport>
    where
        I: IntoIterator<Item = R>,
        R: ComponentRunSpanEntry,
    {
        self.collect_runs_into(
            args,
            source_runs
                .into_iter()
                .map(ComponentRunSpanEntry::to_component_run_span),
            runs,
        )
    }

    pub fn collect_entry_compact_runs_into<I, R>(
        &self,
        args: ComponentRunMaterializeArgs<'_>,
        source_runs: I,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<ComponentRunMaterializeReport>
    where
        I: IntoIterator<Item = R>,
        R: ComponentRunSpanEntry,
    {
        let report = self.collect_entry_runs_into(args, source_runs, runs)?;
        dst.rebuild_from_sorted_binary_runs(
            args.width as u32,
            args.height as u32,
            runs.iter().copied(),
        )?;
        Ok(report)
    }
}

impl Default for ComponentRunMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunMaterializeConfig {
            clamp_to_frame: true,
        })
    }
}

impl BinaryRunCompactMaterializer {
    pub fn new(config: BinaryRunCompactMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BinaryRunCompactMaterializeConfig {
        self.config
    }

    pub fn collect_compact_runs_into<I>(
        &self,
        args: BinaryRunCompactMaterializeArgs,
        source_runs: I,
        runs: &mut Vec<BinaryRun>,
        dst: &mut CompactRunImage,
    ) -> EidosResult<BinaryRunCompactMaterializeReport>
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "binary run compact materializer dimensions exceed run image coordinates",
            });
        }

        runs.clear();
        let mut mask_pixels = 0usize;
        for run in source_runs {
            let (y, start_x, end_x) = if self.config.clamp_to_frame {
                (
                    run.y.min(args.height as u32),
                    run.start_x.min(args.width as u32),
                    run.end_x.min(args.width as u32),
                )
            } else {
                (run.y, run.start_x, run.end_x)
            };
            if y >= args.height as u32 || start_x >= end_x || end_x > args.width as u32 {
                continue;
            }

            mask_pixels = mask_pixels.saturating_add((end_x - start_x) as usize);
            runs.push(BinaryRun { y, start_x, end_x });
        }
        dst.rebuild_from_sorted_binary_runs(
            args.width as u32,
            args.height as u32,
            runs.iter().copied(),
        )?;
        Ok(BinaryRunCompactMaterializeReport {
            mask_pixels,
            run_count: runs.len(),
        })
    }
}

impl Default for BinaryRunCompactMaterializer {
    fn default() -> Self {
        Self::new(BinaryRunCompactMaterializeConfig {
            clamp_to_frame: true,
        })
    }
}

impl TraceBinaryRunCompactMaterializer {
    pub fn new(config: TraceBinaryRunCompactMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceBinaryRunCompactMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceBinaryRunCompactMaterializeArgs<'_>,
        _scratch: &mut TraceBinaryRunCompactMaterializeScratch,
    ) -> EidosResult<TraceBinaryRunCompactMaterializeReport> {
        BinaryRunCompactMaterializer::new(self.config).collect_compact_runs_into(
            BinaryRunCompactMaterializeArgs {
                width: args.width,
                height: args.height,
            },
            args.trace_runs.iter().copied().map(|run| BinaryRun {
                y: run.y,
                start_x: run.x0,
                end_x: run.x1,
            }),
            args.runs,
            args.dst,
        )
    }
}

impl Default for TraceBinaryRunCompactMaterializer {
    fn default() -> Self {
        Self::new(TraceBinaryRunCompactMaterializeConfig {
            clamp_to_frame: true,
        })
    }
}

impl TraceBinaryRunCompactMaterializeCleaner {
    pub fn new(config: TraceBinaryRunCompactMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceBinaryRunCompactMaterializeCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceBinaryRunCompactMaterializeCleanArgs<'_>,
        scratch: &mut TraceBinaryRunCompactMaterializeCleanScratch,
    ) -> EidosResult<TraceBinaryRunCompactMaterializeCleanReport> {
        TraceBinaryRunCompactMaterializer::new(self.config).apply(args, &mut scratch.materialize)
    }
}

impl Default for TraceBinaryRunCompactMaterializeCleaner {
    fn default() -> Self {
        Self::new(TraceBinaryRunCompactMaterializeCleanConfig {
            clamp_to_frame: true,
        })
    }
}

impl TraceComponentRunCompactMaterializer {
    pub fn new(config: TraceComponentRunCompactMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunCompactMaterializeConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceComponentRunCompactMaterializeArgs<'_, R>,
        _scratch: &mut TraceComponentRunCompactMaterializeScratch,
    ) -> EidosResult<TraceComponentRunCompactMaterializeReport>
    where
        R: ComponentRunSpanEntry,
    {
        ComponentRunMaterializer::new(self.config).collect_entry_compact_runs_into(
            ComponentRunMaterializeArgs {
                width: args.width,
                height: args.height,
                active_labels: args.active_labels,
            },
            args.component_runs.iter().copied(),
            args.runs,
            args.dst,
        )
    }
}

impl Default for TraceComponentRunCompactMaterializer {
    fn default() -> Self {
        Self::new(TraceComponentRunCompactMaterializeConfig {
            clamp_to_frame: true,
        })
    }
}

impl TraceComponentRunCompactMaterializeCleaner {
    pub fn new(config: TraceComponentRunCompactMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunCompactMaterializeCleanConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunCompactMaterializeCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunCompactMaterializeCleanScratch,
    ) -> EidosResult<TraceComponentRunCompactMaterializeCleanReport> {
        TraceComponentRunCompactMaterializer::new(self.config).apply(args, scratch)
    }
}

impl Default for TraceComponentRunCompactMaterializeCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunCompactMaterializeCleanConfig {
            clamp_to_frame: true,
        })
    }
}

impl TraceByteMaskCompactRunMaterializer {
    pub fn new(config: TraceByteMaskCompactRunMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskCompactRunMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceByteMaskCompactRunMaterializeArgs<'_>,
        _scratch: &mut TraceByteMaskCompactRunMaterializeScratch,
    ) -> EidosResult<TraceByteMaskCompactRunMaterializeReport> {
        ByteMaskRunMaterializer::new(self.config).collect_compact_runs_into(
            ByteMaskRunMaterializeArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
            },
            args.runs,
            args.dst,
        )
    }
}

impl Default for TraceByteMaskCompactRunMaterializer {
    fn default() -> Self {
        Self::new(TraceByteMaskCompactRunMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl TraceByteMaskCompactRunMaterializeCleaner {
    pub fn new(config: TraceByteMaskCompactRunMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskCompactRunMaterializeCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceByteMaskCompactRunMaterializeCleanArgs<'_>,
        scratch: &mut TraceByteMaskCompactRunMaterializeCleanScratch,
    ) -> EidosResult<TraceByteMaskCompactRunMaterializeCleanReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "trace byte mask compact run materializer dimensions exceed run image coordinates",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            args.runs.clear();
            args.dst.rebuild_from_sorted_binary_runs(
                args.width as u32,
                args.height as u32,
                args.runs.iter().copied(),
            )?;
            return Ok(TraceByteMaskCompactRunMaterializeCleanReport {
                mask_pixels: 0,
                run_count: 0,
            });
        }
        TraceByteMaskCompactRunMaterializer::new(self.config).apply(args, scratch)
    }
}

impl Default for TraceByteMaskCompactRunMaterializeCleaner {
    fn default() -> Self {
        Self::new(TraceByteMaskCompactRunMaterializeCleanConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl BinaryRunByteMaskMaterializer {
    pub fn new(config: BinaryRunByteMaskMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BinaryRunByteMaskMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: BinaryRunByteMaskMaterializeArgs<'_>,
    ) -> EidosResult<BinaryRunByteMaskMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "binary run byte mask materializer dimensions exceed run coordinates",
            });
        }

        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, self.config.inactive_value);
        args.mask.fill(self.config.inactive_value);

        let mut mask_pixels = 0usize;
        let mut run_count = 0usize;
        for run in args.runs.iter().copied() {
            let (y, start_x, end_x) = if self.config.clamp_to_frame {
                (
                    run.y.min(args.height as u32),
                    run.start_x.min(args.width as u32),
                    run.end_x.min(args.width as u32),
                )
            } else {
                (run.y, run.start_x, run.end_x)
            };
            if y >= args.height as u32 || start_x >= end_x || end_x > args.width as u32 {
                continue;
            }

            let start = y as usize * args.width + start_x as usize;
            let end = y as usize * args.width + end_x as usize;
            args.mask[start..end].fill(self.config.active_value);
            mask_pixels = mask_pixels.saturating_add((end_x - start_x) as usize);
            run_count += 1;
        }

        Ok(BinaryRunByteMaskMaterializeReport {
            mask_pixels,
            run_count,
        })
    }
}

impl Default for BinaryRunByteMaskMaterializer {
    fn default() -> Self {
        Self::new(BinaryRunByteMaskMaterializeConfig {
            clamp_to_frame: true,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

impl ComponentRunByteMaskMaterializer {
    pub fn new(config: ComponentRunByteMaskMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunByteMaskMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunByteMaskMaterializeArgs<'_>,
        _scratch: &mut ComponentRunByteMaskMaterializeScratch,
    ) -> EidosResult<ComponentRunByteMaskMaterializeReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run byte mask materializer dimensions exceed run coordinates",
            });
        }

        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(self.config.inactive_value);

        let mut mask_pixels = 0usize;
        let mut run_count = 0usize;
        for run in args.runs.iter().copied() {
            let active = args
                .active_labels
                .is_none_or(|labels| labels.get(run.label as usize).copied().unwrap_or(0) != 0);
            let (y, start_x, end_x) = if self.config.clamp_to_frame {
                (
                    run.y.min(args.height as u32),
                    run.start_x.min(args.width as u32),
                    run.end_x.min(args.width as u32),
                )
            } else {
                (run.y, run.start_x, run.end_x)
            };
            if y >= args.height as u32 || start_x >= end_x || end_x > args.width as u32 {
                continue;
            }

            let start = y as usize * args.width + start_x as usize;
            let end = y as usize * args.width + end_x as usize;
            if active {
                args.mask[start..end].fill(self.config.active_value);
                mask_pixels = mask_pixels.saturating_add((end_x - start_x) as usize);
                run_count += 1;
            } else {
                args.mask[start..end].fill(self.config.inactive_value);
            }
        }

        Ok(ComponentRunByteMaskMaterializeReport {
            mask_pixels,
            run_count,
        })
    }
}

impl Default for ComponentRunByteMaskMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunByteMaskMaterializeConfig {
            clamp_to_frame: true,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

impl ComponentRunEntryByteMaskMaterializer {
    pub fn new(config: ComponentRunEntryByteMaskMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryByteMaskMaterializeConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryByteMaskMaterializeArgs<'_, R>,
        _scratch: &mut ComponentRunEntryByteMaskMaterializeScratch,
    ) -> EidosResult<ComponentRunEntryByteMaskMaterializeReport>
    where
        R: ComponentRunSpanEntry,
    {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry byte mask materializer dimensions exceed run coordinates",
            });
        }

        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(self.config.inactive_value);

        let mut mask_pixels = 0usize;
        let mut run_count = 0usize;
        for run in args.runs.iter().copied() {
            let active = args
                .active_labels
                .is_none_or(|labels| labels.get(run.component_label()).copied().unwrap_or(0) != 0);
            let (y, x0, x1) = if self.config.clamp_to_frame {
                (
                    run.component_y().min(args.height),
                    run.component_x0().min(args.width),
                    run.component_x1().min(args.width),
                )
            } else {
                (run.component_y(), run.component_x0(), run.component_x1())
            };
            if y >= args.height || x0 >= x1 || x1 > args.width {
                continue;
            }

            let start = y * args.width + x0;
            let end = y * args.width + x1;
            if active {
                args.mask[start..end].fill(self.config.active_value);
                mask_pixels = mask_pixels.saturating_add(x1 - x0);
                run_count += 1;
            } else {
                args.mask[start..end].fill(self.config.inactive_value);
            }
        }

        Ok(ComponentRunEntryByteMaskMaterializeReport {
            mask_pixels,
            run_count,
        })
    }
}

impl Default for ComponentRunEntryByteMaskMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunEntryByteMaskMaterializeConfig {
            clamp_to_frame: true,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

impl ComponentRunFilterMaterializer {
    pub fn new(config: ComponentRunFilterMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunFilterMaterializeConfig {
        self.config
    }

    pub fn apply<F>(
        &self,
        args: ComponentRunFilterMaterializeArgs<'_>,
        scratch: &mut ComponentRunFilterMaterializeScratch,
        mut keep_component: F,
    ) -> EidosResult<ComponentRunFilterMaterializeReport>
    where
        F: FnMut(ComponentShapeStats) -> bool,
    {
        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(0);

        let label_count = args.component_pixels.len();
        if args.component_x0.len() < label_count
            || args.component_y0.len() < label_count
            || args.component_x1.len() < label_count
            || args.component_y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run filter materializer stats arrays are inconsistent",
            });
        }
        if args
            .runs
            .iter()
            .any(|run| run.label as usize >= label_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run filter materializer run label exceeds stats arrays",
            });
        }

        scratch.active_labels.resize(label_count, 0);
        scratch.active_labels.fill(0);
        scratch.kept_runs.clear();
        scratch.kept_runs.reserve(args.runs.len());

        let mut report = ComponentRunFilterMaterializeReport::default();
        for label in 0..label_count {
            let area = args.component_pixels[label];
            if area == 0 {
                continue;
            }
            if keep_component(ComponentShapeStats {
                area,
                x0: args.component_x0[label],
                y0: args.component_y0[label],
                x1: args.component_x1[label],
                y1: args.component_y1[label],
            }) {
                scratch.active_labels[label] = 1;
                report.kept_components += 1;
            }
        }

        for run in args.runs.iter().copied() {
            if scratch.active_labels[run.label as usize] == 0 {
                continue;
            }
            let y = run.y as usize;
            let x0 = (run.start_x as usize).min(args.width);
            let x1 = (run.end_x as usize).min(args.width);
            if y >= args.height || x0 >= x1 {
                continue;
            }
            let start = y * args.width + x0;
            let end = y * args.width + x1;
            args.mask[start..end].fill(255);
            report.mask_pixels += x1 - x0;
            report.kept_runs += 1;
            scratch.kept_runs.push(ComponentRunSpan {
                y: run.y,
                start_x: x0 as u32,
                end_x: x1 as u32,
                label: run.label,
            });
        }

        Ok(report)
    }

    pub fn apply_shape_filter(
        &self,
        args: ComponentRunFilterMaterializeArgs<'_>,
        scratch: &mut ComponentRunFilterMaterializeScratch,
        config: ComponentShapeKeepConfig,
    ) -> EidosResult<ComponentRunFilterMaterializeReport> {
        let keeper = ComponentShapeKeeper::new(config);
        self.apply(args, scratch, |stats| keeper.apply(stats).keep)
    }

    pub fn apply_configured_filter(
        &self,
        args: ComponentRunFilterMaterializeArgs<'_>,
        scratch: &mut ComponentRunFilterMaterializeScratch,
        config: ComponentRunFilterConfig,
    ) -> EidosResult<ComponentRunFilterMaterializeReport> {
        match config {
            ComponentRunFilterConfig::MinArea(config) => {
                self.apply_min_area_filter(args, scratch, config)
            }
            ComponentRunFilterConfig::Noise(config) => {
                self.apply_noise_filter(args, scratch, config)
            }
            ComponentRunFilterConfig::Shape(config) => {
                self.apply_shape_filter(args, scratch, config)
            }
        }
    }

    pub fn apply_min_area_filter(
        &self,
        args: ComponentRunFilterMaterializeArgs<'_>,
        scratch: &mut ComponentRunFilterMaterializeScratch,
        config: ComponentRunMinAreaFilterConfig,
    ) -> EidosResult<ComponentRunFilterMaterializeReport> {
        self.apply(args, scratch, |stats| stats.area >= config.min_area)
    }

    pub fn apply_noise_filter(
        &self,
        args: ComponentRunFilterMaterializeArgs<'_>,
        scratch: &mut ComponentRunFilterMaterializeScratch,
        config: ComponentRunNoiseFilterConfig,
    ) -> EidosResult<ComponentRunFilterMaterializeReport> {
        self.apply(args, scratch, |stats| {
            if stats.area < config.min_keep_area {
                return false;
            }
            let box_width = stats.x1.saturating_sub(stats.x0).max(1);
            let box_height = stats.y1.saturating_sub(stats.y0).max(1);
            let box_area = box_width.saturating_mul(box_height).max(1);
            let max_side = box_width.max(box_height);
            let min_side = box_width.min(box_height).max(1);
            let low_density = stats.area >= config.min_low_density_area
                && stats.area.saturating_mul(1000)
                    < box_area.saturating_mul(config.max_density_x1000);
            let too_skinny = stats.area >= config.aspect_min_area
                && max_side.saturating_mul(100) > min_side.saturating_mul(config.max_aspect_x100);
            !(low_density || too_skinny)
        })
    }
}

impl Default for ComponentRunFilterMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunFilterMaterializeConfig)
    }
}

impl ComponentRunEntryFilterMaterializer {
    pub fn new(config: ComponentRunEntryFilterMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryFilterMaterializeConfig {
        self.config
    }

    pub fn apply<R, F>(
        &self,
        args: ComponentRunEntryFilterMaterializeArgs<'_, R>,
        scratch: &mut ComponentRunEntryFilterMaterializeScratch<R>,
        mut keep_component: F,
    ) -> EidosResult<ComponentRunEntryFilterMaterializeReport>
    where
        R: ComponentRunSpanEntry,
        F: FnMut(ComponentShapeStats) -> bool,
    {
        let pixels = args.width.saturating_mul(args.height);
        args.mask.resize(pixels, 0);
        args.mask.fill(0);

        let label_count = args.component_pixels.len();
        if args.component_x0.len() < label_count
            || args.component_y0.len() < label_count
            || args.component_x1.len() < label_count
            || args.component_y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry filter materializer stats arrays are inconsistent",
            });
        }
        if args
            .runs
            .iter()
            .any(|run| run.component_label() >= label_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry filter materializer run label exceeds stats arrays",
            });
        }

        scratch.active_labels.resize(label_count, 0);
        scratch.active_labels.fill(0);
        scratch.kept_runs.clear();
        scratch.kept_runs.reserve(args.runs.len());

        let mut report = ComponentRunEntryFilterMaterializeReport::default();
        for label in 0..label_count {
            let area = args.component_pixels[label];
            if area == 0 {
                continue;
            }
            if keep_component(ComponentShapeStats {
                area,
                x0: args.component_x0[label],
                y0: args.component_y0[label],
                x1: args.component_x1[label],
                y1: args.component_y1[label],
            }) {
                scratch.active_labels[label] = 1;
                report.kept_components += 1;
            }
        }

        for run in args.runs.iter().copied() {
            if scratch.active_labels[run.component_label()] == 0 {
                continue;
            }
            let y = run.component_y();
            let x0 = run.component_x0().min(args.width);
            let x1 = run.component_x1().min(args.width);
            if y >= args.height || x0 >= x1 {
                continue;
            }
            let start = y * args.width + x0;
            let end = y * args.width + x1;
            args.mask[start..end].fill(255);
            report.mask_pixels += x1 - x0;
            report.kept_runs += 1;
            scratch.kept_runs.push(run);
        }

        Ok(report)
    }

    pub fn apply_shape_filter<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryFilterMaterializeArgs<'_, R>,
        scratch: &mut ComponentRunEntryFilterMaterializeScratch<R>,
        config: ComponentShapeKeepConfig,
    ) -> EidosResult<ComponentRunEntryFilterMaterializeReport> {
        let keeper = ComponentShapeKeeper::new(config);
        self.apply(args, scratch, |stats| keeper.apply(stats).keep)
    }

    pub fn apply_configured_filter<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryFilterMaterializeArgs<'_, R>,
        scratch: &mut ComponentRunEntryFilterMaterializeScratch<R>,
        config: ComponentRunFilterConfig,
    ) -> EidosResult<ComponentRunEntryFilterMaterializeReport> {
        match config {
            ComponentRunFilterConfig::MinArea(config) => {
                self.apply_min_area_filter(args, scratch, config)
            }
            ComponentRunFilterConfig::Noise(config) => {
                self.apply_noise_filter(args, scratch, config)
            }
            ComponentRunFilterConfig::Shape(config) => {
                self.apply_shape_filter(args, scratch, config)
            }
        }
    }

    pub fn apply_min_area_filter<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryFilterMaterializeArgs<'_, R>,
        scratch: &mut ComponentRunEntryFilterMaterializeScratch<R>,
        config: ComponentRunMinAreaFilterConfig,
    ) -> EidosResult<ComponentRunEntryFilterMaterializeReport> {
        self.apply(args, scratch, |stats| stats.area >= config.min_area)
    }

    pub fn apply_noise_filter<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryFilterMaterializeArgs<'_, R>,
        scratch: &mut ComponentRunEntryFilterMaterializeScratch<R>,
        config: ComponentRunNoiseFilterConfig,
    ) -> EidosResult<ComponentRunEntryFilterMaterializeReport> {
        self.apply(args, scratch, |stats| {
            if stats.area < config.min_keep_area {
                return false;
            }
            let box_width = stats.x1.saturating_sub(stats.x0).max(1);
            let box_height = stats.y1.saturating_sub(stats.y0).max(1);
            let box_area = box_width.saturating_mul(box_height).max(1);
            let max_side = box_width.max(box_height);
            let min_side = box_width.min(box_height).max(1);
            let low_density = stats.area >= config.min_low_density_area
                && stats.area.saturating_mul(1000)
                    < box_area.saturating_mul(config.max_density_x1000);
            let too_skinny = stats.area >= config.aspect_min_area
                && max_side.saturating_mul(100) > min_side.saturating_mul(config.max_aspect_x100);
            !(low_density || too_skinny)
        })
    }
}

impl Default for ComponentRunEntryFilterMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunEntryFilterMaterializeConfig::default())
    }
}

impl ComponentRunEntryFilterMaterializePublisher {
    pub fn new(config: ComponentRunEntryFilterMaterializePublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryFilterMaterializePublishConfig {
        self.config
    }

    pub fn apply_configured_filter<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryFilterMaterializePublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryFilterMaterializePublishScratch<R>,
        config: ComponentRunFilterConfig,
    ) -> EidosResult<ComponentRunEntryFilterMaterializePublishReport> {
        let report = ComponentRunEntryFilterMaterializer::new(self.config)
            .apply_configured_filter(
                ComponentRunEntryFilterMaterializeArgs {
                    mask: args.mask,
                    runs: args.runs,
                    component_x0: args.component_x0,
                    component_y0: args.component_y0,
                    component_x1: args.component_x1,
                    component_y1: args.component_y1,
                    component_pixels: args.component_pixels,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.materialize,
                config,
            )?;

        args.active_labels.clear();
        args.active_labels
            .extend_from_slice(scratch.materialize.active_labels.as_slice());
        args.kept_runs.clear();
        args.kept_runs
            .extend(scratch.materialize.kept_runs.iter().copied());

        Ok(report)
    }
}

impl Default for ComponentRunEntryFilterMaterializePublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryFilterMaterializePublishConfig::default())
    }
}

impl TraceComponentRunFilterMaterializer {
    pub fn new(config: TraceComponentRunFilterMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunFilterMaterializeConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunFilterMaterializeArgs<'_, R>,
        scratch: &mut TraceComponentRunFilterMaterializeScratch<R>,
        filter: ComponentRunFilterConfig,
    ) -> EidosResult<TraceComponentRunFilterMaterializeReport> {
        let report = ComponentRunEntryFilterMaterializer::new(self.config)
            .apply_configured_filter(
                ComponentRunEntryFilterMaterializeArgs {
                    mask: args.mask,
                    runs: args.runs,
                    component_x0: args.component_x0,
                    component_y0: args.component_y0,
                    component_x1: args.component_x1,
                    component_y1: args.component_y1,
                    component_pixels: args.component_pixels,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.materialize,
                filter,
            )?;

        args.active_labels.clear();
        args.active_labels
            .extend_from_slice(scratch.materialize.active_labels.as_slice());
        args.kept_runs.clear();
        args.kept_runs
            .extend(scratch.materialize.kept_runs.iter().copied());

        Ok(report)
    }
}

impl Default for TraceComponentRunFilterMaterializer {
    fn default() -> Self {
        Self::new(TraceComponentRunFilterMaterializeConfig::default())
    }
}

impl TraceCurrentByteMaskComponentFilterMaterializer {
    pub fn new(config: TraceCurrentByteMaskComponentFilterMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskComponentFilterMaterializeConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentByteMaskComponentFilterMaterializeArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentByteMaskComponentFilterMaterializeScratch<R>,
        filter: ComponentRunFilterConfig,
    ) -> EidosResult<TraceCurrentByteMaskComponentFilterMaterializeReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        let label_report = TraceCurrentByteMaskRunComponentsPublisher::new(
            TraceCurrentByteMaskRunComponentsPublishConfig {
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            },
        )
        .apply(
            TraceCurrentByteMaskRunComponentsPublishArgs {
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
            },
            &mut scratch.label,
        )?;

        let filter_report = TraceComponentRunFilterMaterializer::new(
            TraceComponentRunFilterMaterializeConfig::default(),
        )
        .apply(
            TraceComponentRunFilterMaterializeArgs {
                mask: &mut *args.mask,
                runs: args.runs.as_slice(),
                component_x0: args.x0.as_slice(),
                component_y0: args.y0.as_slice(),
                component_x1: args.x1.as_slice(),
                component_y1: args.y1.as_slice(),
                component_pixels: &args.pixels[..label_report.label_count],
                width: args.width,
                height: args.height,
                active_labels: &mut *args.active_labels,
                kept_runs: &mut *args.kept_runs,
            },
            &mut scratch.filter,
            filter,
        )?;

        args.active_labels_cache.clear();
        args.active_labels_cache
            .extend_from_slice(args.active_labels.as_slice());

        Ok(TraceCurrentByteMaskComponentFilterMaterializeReport {
            label_count: label_report.label_count,
            filter: filter_report,
            mask_ready: true,
            mask_pixels_cached: filter_report.mask_pixels,
        })
    }
}

impl Default for TraceCurrentByteMaskComponentFilterMaterializer {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskComponentFilterMaterializeConfig {
            foreground_is_nonzero: true,
        })
    }
}

impl TraceBinaryRunComponentWorkspaceRestorer {
    pub fn new(config: TraceBinaryRunComponentWorkspaceRestoreConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceBinaryRunComponentWorkspaceRestoreConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceBinaryRunComponentWorkspaceRestoreArgs<'_>,
        _scratch: &mut TraceBinaryRunComponentWorkspaceRestoreScratch,
    ) -> EidosResult<TraceBinaryRunComponentWorkspaceRestoreReport> {
        args.component_runs.clear();
        args.component_runs.reserve(args.trace_runs.len());
        for (index, run) in args.trace_runs.iter().copied().enumerate() {
            args.component_runs.push(ComponentRunRecord {
                y: run.y as u16,
                x0: run.x0 as u16,
                x1: run.x1 as u16,
                label: index as u16,
            });
        }
        args.component_row_offsets.clear();
        args.component_row_offsets
            .extend_from_slice(args.trace_row_offsets);
        Ok(TraceBinaryRunComponentWorkspaceRestoreReport {
            run_count: args.component_runs.len(),
            row_offset_count: args.component_row_offsets.len(),
        })
    }
}

impl Default for TraceBinaryRunComponentWorkspaceRestorer {
    fn default() -> Self {
        Self::new(TraceBinaryRunComponentWorkspaceRestoreConfig)
    }
}

pub type TraceBinaryRunComponentWorkspaceRestoreCleanArgs<'a> =
    TraceBinaryRunComponentWorkspaceRestoreArgs<'a>;
pub type TraceBinaryRunComponentWorkspaceRestoreCleanConfig =
    TraceBinaryRunComponentWorkspaceRestoreConfig;
pub type TraceBinaryRunComponentWorkspaceRestoreCleanReport =
    TraceBinaryRunComponentWorkspaceRestoreReport;
pub type TraceBinaryRunComponentWorkspaceRestoreCleanScratch =
    TraceBinaryRunComponentWorkspaceRestoreScratch;

pub struct TraceBinaryRunComponentWorkspaceRestoreCleaner {
    restorer: TraceBinaryRunComponentWorkspaceRestorer,
}

impl TraceBinaryRunComponentWorkspaceRestoreCleaner {
    pub fn new(config: TraceBinaryRunComponentWorkspaceRestoreCleanConfig) -> Self {
        Self {
            restorer: TraceBinaryRunComponentWorkspaceRestorer::new(config),
        }
    }

    pub fn config(&self) -> TraceBinaryRunComponentWorkspaceRestoreCleanConfig {
        self.restorer.config()
    }

    pub fn apply(
        &self,
        args: TraceBinaryRunComponentWorkspaceRestoreCleanArgs<'_>,
        scratch: &mut TraceBinaryRunComponentWorkspaceRestoreCleanScratch,
    ) -> EidosResult<TraceBinaryRunComponentWorkspaceRestoreCleanReport> {
        self.restorer.apply(args, scratch)
    }
}

impl Default for TraceBinaryRunComponentWorkspaceRestoreCleaner {
    fn default() -> Self {
        Self::new(TraceBinaryRunComponentWorkspaceRestoreConfig)
    }
}

impl ComponentRunInteriorFillMaterializer {
    pub fn new(config: ComponentRunInteriorFillMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunInteriorFillMaterializeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunInteriorFillMaterializeArgs<'_>,
        scratch: &mut ComponentRunInteriorFillMaterializeScratch,
    ) -> EidosResult<ComponentRunInteriorFillMaterializeReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run interior fill mask is smaller than dimensions",
            });
        }

        let label_count = args.component_pixels.len();
        if args.component_x0.len() < label_count
            || args.component_y0.len() < label_count
            || args.component_x1.len() < label_count
            || args.component_y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run interior fill stats arrays are inconsistent",
            });
        }
        if args
            .runs
            .iter()
            .any(|run| run.label as usize >= label_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run interior fill run label exceeds stats arrays",
            });
        }

        scratch.active_labels.resize(label_count, 0);
        scratch.active_labels.fill(0);

        let mut report = ComponentRunInteriorFillMaterializeReport {
            mask_pixels: args.current_mask_pixels.unwrap_or_else(|| {
                args.mask
                    .iter()
                    .take(pixels)
                    .map(|value| usize::from(*value != 0))
                    .sum()
            }),
            ..ComponentRunInteriorFillMaterializeReport::default()
        };

        for label in 0..label_count {
            if args.component_pixels[label] == 0 {
                continue;
            }
            let touches_border = args.component_x0[label] == 0
                || args.component_y0[label] == 0
                || args.component_x1[label] >= args.width
                || args.component_y1[label] >= args.height;
            if !touches_border {
                scratch.active_labels[label] = 1;
                report.filled_components += 1;
            }
        }

        for run in args.runs.iter().copied() {
            if scratch.active_labels[run.label as usize] == 0 {
                continue;
            }
            let y = run.y as usize;
            let x0 = (run.start_x as usize).min(args.width);
            let x1 = (run.end_x as usize).min(args.width);
            if y >= args.height || x0 >= x1 {
                continue;
            }
            let start = y * args.width + x0;
            let end = y * args.width + x1;
            args.mask[start..end].fill(self.config.fill_value);
            let filled = x1 - x0;
            report.mask_pixels += filled;
            report.filled_pixels += filled;
            report.filled_runs += 1;
        }

        Ok(report)
    }
}

impl Default for ComponentRunInteriorFillMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunInteriorFillMaterializeConfig { fill_value: 255 })
    }
}

impl ComponentRunEntryInteriorFillMaterializer {
    pub fn new(config: ComponentRunEntryInteriorFillMaterializeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryInteriorFillMaterializeConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryInteriorFillMaterializeArgs<'_, R>,
        scratch: &mut ComponentRunEntryInteriorFillMaterializeScratch,
    ) -> EidosResult<ComponentRunEntryInteriorFillMaterializeReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry interior fill mask is smaller than dimensions",
            });
        }

        let label_count = args.component_pixels.len();
        if args.component_x0.len() < label_count
            || args.component_y0.len() < label_count
            || args.component_x1.len() < label_count
            || args.component_y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry interior fill stats arrays are inconsistent",
            });
        }
        if args
            .runs
            .iter()
            .any(|run| run.component_label() >= label_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry interior fill run label exceeds stats arrays",
            });
        }

        scratch.active_labels.resize(label_count, 0);
        scratch.active_labels.fill(0);

        let mut report = ComponentRunEntryInteriorFillMaterializeReport {
            mask_pixels: args.current_mask_pixels.unwrap_or_else(|| {
                args.mask
                    .iter()
                    .take(pixels)
                    .map(|value| usize::from(*value != 0))
                    .sum()
            }),
            ..ComponentRunEntryInteriorFillMaterializeReport::default()
        };

        for label in 0..label_count {
            if args.component_pixels[label] == 0 {
                continue;
            }
            let touches_border = args.component_x0[label] == 0
                || args.component_y0[label] == 0
                || args.component_x1[label] >= args.width
                || args.component_y1[label] >= args.height;
            if !touches_border {
                scratch.active_labels[label] = 1;
                report.filled_components += 1;
            }
        }

        for run in args.runs.iter().copied() {
            if scratch.active_labels[run.component_label()] == 0 {
                continue;
            }
            let y = run.component_y();
            let x0 = run.component_x0().min(args.width);
            let x1 = run.component_x1().min(args.width);
            if y >= args.height || x0 >= x1 {
                continue;
            }
            let start = y * args.width + x0;
            let end = y * args.width + x1;
            args.mask[start..end].fill(self.config.fill_value);
            let filled = x1 - x0;
            report.mask_pixels += filled;
            report.filled_pixels += filled;
            report.filled_runs += 1;
        }

        Ok(report)
    }
}

impl Default for ComponentRunEntryInteriorFillMaterializer {
    fn default() -> Self {
        Self::new(ComponentRunEntryInteriorFillMaterializeConfig { fill_value: 255 })
    }
}

impl ComponentRunEntryInteriorFillMaterializePublisher {
    pub fn new(config: ComponentRunEntryInteriorFillMaterializePublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryInteriorFillMaterializePublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryInteriorFillMaterializePublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryInteriorFillMaterializePublishScratch,
    ) -> EidosResult<ComponentRunEntryInteriorFillMaterializePublishReport> {
        let report = ComponentRunEntryInteriorFillMaterializer::new(self.config).apply(
            ComponentRunEntryInteriorFillMaterializeArgs {
                mask: args.mask,
                runs: args.runs,
                component_x0: args.component_x0,
                component_y0: args.component_y0,
                component_x1: args.component_x1,
                component_y1: args.component_y1,
                component_pixels: args.component_pixels,
                width: args.width,
                height: args.height,
                current_mask_pixels: args.current_mask_pixels,
            },
            &mut scratch.materialize,
        )?;

        args.active_labels.clear();
        args.active_labels
            .extend_from_slice(scratch.materialize.active_labels.as_slice());

        Ok(report)
    }
}

impl Default for ComponentRunEntryInteriorFillMaterializePublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryInteriorFillMaterializePublishConfig { fill_value: 255 })
    }
}

impl TraceComponentRunInteriorFillMaterializePublisher {
    pub fn new(config: TraceComponentRunInteriorFillMaterializePublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunInteriorFillMaterializePublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunInteriorFillMaterializePublishArgs<'_, R>,
        scratch: &mut TraceComponentRunInteriorFillMaterializePublishScratch,
    ) -> EidosResult<TraceComponentRunInteriorFillMaterializePublishReport> {
        ComponentRunEntryInteriorFillMaterializePublisher::new(self.config).apply(
            ComponentRunEntryInteriorFillMaterializePublishArgs {
                mask: args.mask,
                runs: args.runs,
                component_x0: args.component_x0,
                component_y0: args.component_y0,
                component_x1: args.component_x1,
                component_y1: args.component_y1,
                component_pixels: args.component_pixels,
                width: args.width,
                height: args.height,
                current_mask_pixels: args.current_mask_pixels,
                active_labels: args.active_labels,
            },
            &mut scratch.materialize,
        )
    }
}

impl Default for TraceComponentRunInteriorFillMaterializePublisher {
    fn default() -> Self {
        Self::new(TraceComponentRunInteriorFillMaterializePublishConfig { fill_value: 255 })
    }
}

impl ComponentRunPublisher {
    pub fn new(config: ComponentRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunPublishConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunPublishArgs<'_>,
        scratch: &mut ComponentRunPublishScratch,
    ) -> EidosResult<ComponentRunPublishReport> {
        if args
            .runs
            .iter()
            .any(|run| run.label as usize >= args.component_pixels.len())
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run publisher run label exceeds component pixels",
            });
        }

        scratch.active_labels.resize(args.component_pixels.len(), 0);
        scratch.active_labels.fill(0);
        scratch.runs.clear();
        scratch.runs.reserve(args.runs.len());

        let mut report = ComponentRunPublishReport::default();
        for (label, &pixels) in args.component_pixels.iter().enumerate() {
            if pixels == 0 {
                continue;
            }
            scratch.active_labels[label] = 1;
            report.mask_pixels = report.mask_pixels.saturating_add(pixels);
            report.active_components += 1;
        }
        scratch.runs.extend_from_slice(args.runs);
        report.run_count = scratch.runs.len();
        Ok(report)
    }
}

impl Default for ComponentRunPublisher {
    fn default() -> Self {
        Self::new(ComponentRunPublishConfig)
    }
}

impl ComponentRunEntryPublisher {
    pub fn new(config: ComponentRunEntryPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryPublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryPublishScratch<R>,
    ) -> EidosResult<ComponentRunEntryPublishReport> {
        let _ = self.config;
        if args
            .runs
            .iter()
            .any(|run| run.component_label() >= args.component_pixels.len())
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry publisher run label exceeds component pixels",
            });
        }

        scratch.active_labels.resize(args.component_pixels.len(), 0);
        scratch.active_labels.fill(0);
        scratch.runs.clear();
        scratch.runs.reserve(args.runs.len());

        let mut report = ComponentRunEntryPublishReport::default();
        for (label, &pixels) in args.component_pixels.iter().enumerate() {
            if pixels == 0 {
                continue;
            }
            scratch.active_labels[label] = 1;
            report.mask_pixels = report.mask_pixels.saturating_add(pixels);
            report.active_components += 1;
        }
        scratch.runs.extend_from_slice(args.runs);
        report.run_count = scratch.runs.len();
        Ok(report)
    }
}

impl Default for ComponentRunEntryPublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryPublishConfig::default())
    }
}

impl ComponentRunEntryPublishInto {
    pub fn new(config: ComponentRunEntryPublishIntoConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryPublishIntoConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryPublishIntoArgs<'_, R>,
        scratch: &mut ComponentRunEntryPublishIntoScratch<R>,
    ) -> EidosResult<ComponentRunEntryPublishIntoReport> {
        let report = ComponentRunEntryPublisher::new(self.config).apply(
            ComponentRunEntryPublishArgs {
                runs: args.runs,
                component_pixels: args.component_pixels,
            },
            &mut scratch.publish,
        )?;

        args.active_labels.clear();
        args.active_labels
            .extend_from_slice(scratch.publish.active_labels.as_slice());
        args.published_runs.clear();
        args.published_runs
            .extend(scratch.publish.runs.iter().copied());

        Ok(report)
    }
}

impl Default for ComponentRunEntryPublishInto {
    fn default() -> Self {
        Self::new(ComponentRunEntryPublishIntoConfig::default())
    }
}

impl TraceLabeledComponentRunPublisher {
    pub fn new(config: TraceLabeledComponentRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceLabeledComponentRunPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanEntry>(
        &self,
        args: TraceLabeledComponentRunPublishArgs<'_, R>,
        scratch: &mut TraceLabeledComponentRunPublishScratch<R>,
    ) -> EidosResult<TraceLabeledComponentRunPublishReport> {
        ComponentRunEntryPublishInto::new(self.config).apply(
            ComponentRunEntryPublishIntoArgs {
                runs: args.runs,
                component_pixels: args.component_pixels,
                active_labels: args.active_labels,
                published_runs: args.published_runs,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceLabeledComponentRunPublisher {
    fn default() -> Self {
        Self::new(TraceLabeledComponentRunPublishConfig::default())
    }
}

impl TraceCurrentComponentRunForegroundPublisher {
    pub fn new(config: TraceCurrentComponentRunForegroundPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentComponentRunForegroundPublishConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentComponentRunForegroundPublishArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentComponentRunForegroundPublishScratch<R>,
    ) -> EidosResult<TraceCurrentComponentRunForegroundPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let _ = self.config;
        let runs = args.runs;
        let row_offsets = args.row_offsets;
        let pixels = args.pixels;
        if row_offsets.len() < args.height.saturating_add(1) {
            args.active_labels.clear();
            args.published_runs.clear();
            return Ok(TraceCurrentComponentRunForegroundPublishReport::default());
        }

        let label_report = TraceCurrentComponentRunFullLabeler::default().apply(
            TraceCurrentComponentRunFullLabelArgs {
                runs: &mut *runs,
                row_offsets: &mut *row_offsets,
                width: args.width,
                height: args.height,
                parent: args.parent,
                x0: Some(args.x0),
                y0: Some(args.y0),
                x1: Some(args.x1),
                y1: Some(args.y1),
                pixels: Some(&mut *pixels),
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
            },
            &mut scratch.label,
        )?;

        let publish_report = TraceLabeledComponentRunPublisher::default().apply(
            TraceLabeledComponentRunPublishArgs {
                runs: runs.as_slice(),
                component_pixels: &pixels[..label_report.label_count],
                active_labels: args.active_labels,
                published_runs: args.published_runs,
            },
            &mut scratch.publish,
        )?;

        Ok(TraceCurrentComponentRunForegroundPublishReport {
            label_count: label_report.label_count,
            mask_pixels: publish_report.mask_pixels,
            active_components: publish_report.active_components,
            run_count: publish_report.run_count,
        })
    }
}

impl Default for TraceCurrentComponentRunForegroundPublisher {
    fn default() -> Self {
        Self::new(TraceCurrentComponentRunForegroundPublishConfig)
    }
}

fn append_mask_row_runs(
    row: &[u8],
    y: usize,
    foreground_is_nonzero: bool,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    let mut mask_pixels = 0usize;
    let mut x = 0usize;
    while x < row.len() {
        while x < row.len() && !is_foreground(row[x], foreground_is_nonzero) {
            x += 1;
        }
        let start_x = x;
        while x < row.len() && is_foreground(row[x], foreground_is_nonzero) {
            x += 1;
        }
        if start_x == x {
            continue;
        }
        mask_pixels += x.saturating_sub(start_x);
        runs.push(BinaryRun {
            y: y as u32,
            start_x: start_x as u32,
            end_x: x as u32,
        });
    }
    mask_pixels
}

fn append_mask_row_component_runs(
    row: &[u8],
    y: usize,
    foreground_is_nonzero: bool,
    runs: &mut Vec<ComponentRunSpan>,
) -> usize {
    append_mask_interval_component_runs(row, y, 0, foreground_is_nonzero, runs)
}

fn append_mask_interval_component_runs(
    row: &[u8],
    y: usize,
    x_offset: usize,
    foreground_is_nonzero: bool,
    runs: &mut Vec<ComponentRunSpan>,
) -> usize {
    let mut mask_pixels = 0usize;
    let mut x = 0usize;
    while x < row.len() {
        while x < row.len() && !is_foreground(row[x], foreground_is_nonzero) {
            x += 1;
        }
        let start_x = x;
        while x < row.len() && is_foreground(row[x], foreground_is_nonzero) {
            x += 1;
        }
        if start_x == x {
            continue;
        }
        mask_pixels += x.saturating_sub(start_x);
        runs.push(ComponentRunSpan {
            y: y as u32,
            start_x: (x_offset + start_x) as u32,
            end_x: (x_offset + x) as u32,
            label: runs.len() as u32,
        });
    }
    mask_pixels
}

fn push_clipped_component_runs(
    y: usize,
    clip_x0: usize,
    clip_x1: usize,
    source_runs: &[ComponentRunSpan],
    row_end: usize,
    run_index: &mut usize,
    dst: &mut Vec<ComponentRunSpan>,
) -> usize {
    while *run_index < row_end && source_runs[*run_index].end_x as usize <= clip_x0 {
        *run_index += 1;
    }
    let mut mask_pixels = 0usize;
    let mut index = *run_index;
    while index < row_end {
        let run = source_runs[index];
        if run.start_x as usize >= clip_x1 {
            break;
        }
        let x0 = (run.start_x as usize).max(clip_x0);
        let x1 = (run.end_x as usize).min(clip_x1);
        if x0 < x1 {
            mask_pixels += x1 - x0;
            dst.push(ComponentRunSpan {
                y: y as u32,
                start_x: x0 as u32,
                end_x: x1 as u32,
                label: dst.len() as u32,
            });
        }
        index += 1;
    }
    mask_pixels
}

fn push_clipped_component_run_entries<R>(
    y: usize,
    clip_x0: usize,
    clip_x1: usize,
    source_runs: &[R],
    row_end: usize,
    run_index: &mut usize,
    dst: &mut Vec<R>,
) -> usize
where
    R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
{
    while *run_index < row_end && source_runs[*run_index].component_x1() <= clip_x0 {
        *run_index += 1;
    }
    let mut mask_pixels = 0usize;
    let mut index = *run_index;
    while index < row_end {
        let run = source_runs[index];
        if run.component_x0() >= clip_x1 {
            break;
        }
        let x0 = run.component_x0().max(clip_x0);
        let x1 = run.component_x1().min(clip_x1);
        if x0 < x1 {
            mask_pixels += x1 - x0;
            dst.push(R::from_component_run_span(ComponentRunSpan {
                y: y as u32,
                start_x: x0 as u32,
                end_x: x1 as u32,
                label: dst.len() as u32,
            }));
        }
        index += 1;
    }
    mask_pixels
}

#[inline(always)]
fn is_foreground(value: u8, foreground_is_nonzero: bool) -> bool {
    if foreground_is_nonzero {
        value != 0
    } else {
        value == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RowRun;

    #[test]
    fn materializes_nonzero_byte_mask_runs() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let materializer = ByteMaskRunMaterializer::default();
        let mut scratch = ByteMaskRunMaterializeScratch::default();
        let report = materializer
            .apply(
                ByteMaskRunMaterializeArgs {
                    mask: &mask,
                    width: 6,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 6);
        assert_eq!(report.run_count, 4);
        assert_eq!(
            scratch.runs.runs(),
            &[
                BinaryRun {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                },
                BinaryRun {
                    y: 0,
                    start_x: 4,
                    end_x: 5,
                },
                BinaryRun {
                    y: 1,
                    start_x: 0,
                    end_x: 2,
                },
                BinaryRun {
                    y: 1,
                    start_x: 5,
                    end_x: 6,
                },
            ]
        );
    }

    #[test]
    fn materializes_nonzero_byte_mask_compact_runs() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let materializer = ByteMaskRunMaterializer::default();
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();
        let report = materializer
            .collect_compact_runs_into(
                ByteMaskRunMaterializeArgs {
                    mask: &mask,
                    width: 6,
                    height: 2,
                },
                &mut runs,
                &mut compact,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 6);
        assert_eq!(report.run_count, 4);
        assert_eq!(
            compact.row_runs(0),
            &[
                RowRun {
                    start_x: 1,
                    end_x: 3,
                },
                RowRun {
                    start_x: 4,
                    end_x: 5,
                },
            ]
        );
        assert_eq!(
            compact.row_runs(1),
            &[
                RowRun {
                    start_x: 0,
                    end_x: 2,
                },
                RowRun {
                    start_x: 5,
                    end_x: 6,
                },
            ]
        );
        assert_eq!(runs.len(), 4);
    }

    #[test]
    fn materializes_byte_mask_component_runs_with_row_offsets() {
        let mask = [0, 1, 1, 0, 1, 0, 0, 7, 7, 7, 0, 3];
        let materializer = ByteMaskComponentRunMaterializer::default();
        let mut scratch = ByteMaskComponentRunMaterializeScratch::default();
        let report = materializer
            .apply(
                ByteMaskComponentRunMaterializeArgs {
                    mask: &mask,
                    width: 6,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 7);
        assert_eq!(scratch.row_offsets, [0, 2, 4]);
        assert_eq!(
            scratch.runs,
            [
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 5,
                    label: 1,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 1,
                    end_x: 4,
                    label: 2,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 5,
                    end_x: 6,
                    label: 3,
                },
            ]
        );
    }

    #[test]
    fn materializes_active_cell_byte_mask_component_runs() {
        let mut mask = vec![0u8; 8 * 8];
        mask[1] = 1;
        mask[2] = 1;
        mask[5 * 8 + 4] = 5;
        let active_cells = [1, 0, 0, 1];
        let materializer = ActiveCellByteMaskComponentRunMaterializer::default();
        let mut scratch = ActiveCellByteMaskComponentRunMaterializeScratch::default();
        let report = materializer
            .apply(
                ActiveCellByteMaskComponentRunMaterializeArgs {
                    mask: &mask,
                    active_cells: &active_cells,
                    width: 8,
                    height: 8,
                    cell_size: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 3);
        assert_eq!(scratch.row_offsets, [0, 1, 1, 1, 1, 1, 2, 2, 2]);
        assert_eq!(
            scratch.runs,
            [
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 5,
                    start_x: 4,
                    end_x: 5,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn materializes_active_cell_byte_mask_external_component_runs_without_conversion() {
        let mut mask = vec![0u8; 8 * 8];
        mask[1] = 1;
        mask[2] = 1;
        mask[5 * 8 + 4] = 5;
        let active_cells = [1, 0, 0, 1];
        let materializer = ActiveCellByteMaskEntryComponentRunMaterializer::default();
        let mut scratch = ActiveCellByteMaskEntryComponentRunMaterializeScratch::<
            ExternalComponentRun,
        >::default();
        let report = materializer
            .apply(
                ActiveCellByteMaskEntryComponentRunMaterializeArgs {
                    mask: &mask,
                    active_cells: &active_cells,
                    width: 8,
                    height: 8,
                    cell_size: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 3);
        assert_eq!(scratch.row_offsets, [0, 1, 1, 1, 1, 1, 2, 2, 2]);
        assert_eq!(
            scratch.runs,
            [
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 5,
                    x0: 4,
                    x1: 5,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn materializes_thresholded_count_grid_runs() {
        let counts = [0, 2, 3, 0, 1, 0, 4, 5];
        let materializer =
            CountGridRunMaterializer::new(CountGridRunMaterializeConfig { threshold: 2 });
        let mut scratch = CountGridRunMaterializeScratch::default();
        let report = materializer
            .apply(
                CountGridRunMaterializeArgs {
                    counts: &counts,
                    width: 16,
                    height: 8,
                    cell_size: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 8);
        assert_eq!(
            scratch.runs.runs(),
            &[
                BinaryRun {
                    y: 0,
                    start_x: 4,
                    end_x: 12,
                },
                BinaryRun {
                    y: 1,
                    start_x: 4,
                    end_x: 12,
                },
                BinaryRun {
                    y: 2,
                    start_x: 4,
                    end_x: 12,
                },
                BinaryRun {
                    y: 3,
                    start_x: 4,
                    end_x: 12,
                },
                BinaryRun {
                    y: 4,
                    start_x: 8,
                    end_x: 16,
                },
                BinaryRun {
                    y: 5,
                    start_x: 8,
                    end_x: 16,
                },
                BinaryRun {
                    y: 6,
                    start_x: 8,
                    end_x: 16,
                },
                BinaryRun {
                    y: 7,
                    start_x: 8,
                    end_x: 16,
                },
            ]
        );
    }

    #[test]
    fn materializes_thresholded_count_grid_compact_runs() {
        let counts = [0, 2, 3, 0, 1, 0, 4, 5];
        let materializer =
            CountGridRunMaterializer::new(CountGridRunMaterializeConfig { threshold: 2 });
        let mut segments = Vec::new();
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();
        let report = materializer
            .collect_compact_runs_into(
                CountGridRunMaterializeArgs {
                    counts: &counts,
                    width: 16,
                    height: 8,
                    cell_size: 4,
                },
                &mut segments,
                &mut runs,
                &mut compact,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 8);
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 4,
                end_x: 12,
            }]
        );
        assert_eq!(
            compact.row_runs(4),
            &[RowRun {
                start_x: 8,
                end_x: 16,
            }]
        );
        assert_eq!(runs.len(), 8);
    }

    #[test]
    fn trace_count_grid_compact_runs_materializes_thresholded_grid() {
        let counts = [0, 2, 3, 0, 1, 0, 4, 5];
        let mut scratch = TraceCountGridCompactRunMaterializeScratch;
        let mut segments = Vec::new();
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();

        let report = TraceCountGridCompactRunMaterializer
            .apply(
                TraceCountGridCompactRunMaterializeArgs {
                    counts: &counts,
                    width: 16,
                    height: 8,
                    cell_size: 4,
                    threshold: 2,
                    segments: &mut segments,
                    runs: &mut runs,
                    dst: &mut compact,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 8);
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 4,
                end_x: 12,
            }]
        );
        assert_eq!(
            compact.row_runs(4),
            &[RowRun {
                start_x: 8,
                end_x: 16,
            }]
        );
        assert_eq!(runs.len(), 8);
    }

    #[test]
    fn materializes_binary_runs_to_compact_runs() {
        let source_runs = [
            BinaryRun {
                y: 0,
                start_x: 1,
                end_x: 4,
            },
            BinaryRun {
                y: 2,
                start_x: 0,
                end_x: 2,
            },
            BinaryRun {
                y: 2,
                start_x: 5,
                end_x: 7,
            },
        ];
        let materializer = BinaryRunCompactMaterializer::default();
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();
        let report = materializer
            .collect_compact_runs_into(
                BinaryRunCompactMaterializeArgs {
                    width: 8,
                    height: 3,
                },
                source_runs,
                &mut runs,
                &mut compact,
            )
            .unwrap();

        assert_eq!(
            report,
            BinaryRunCompactMaterializeReport {
                mask_pixels: 7,
                run_count: 3,
            }
        );
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 1,
                end_x: 4,
            }]
        );
        assert!(compact.row_runs(1).is_empty());
        assert_eq!(
            compact.row_runs(2),
            &[
                RowRun {
                    start_x: 0,
                    end_x: 2,
                },
                RowRun {
                    start_x: 5,
                    end_x: 7,
                },
            ]
        );
        assert_eq!(runs, source_runs);
    }

    #[test]
    fn materializes_trace_binary_runs_to_compact_runs() {
        let source_runs = [
            BinaryTraceRun { y: 0, x0: 1, x1: 4 },
            BinaryTraceRun { y: 2, x0: 0, x1: 2 },
            BinaryTraceRun { y: 2, x0: 5, x1: 7 },
        ];
        let materializer = TraceBinaryRunCompactMaterializer::default();
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();
        let mut scratch = TraceBinaryRunCompactMaterializeScratch;
        let report = materializer
            .apply(
                TraceBinaryRunCompactMaterializeArgs {
                    trace_runs: &source_runs,
                    width: 8,
                    height: 3,
                    runs: &mut runs,
                    dst: &mut compact,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceBinaryRunCompactMaterializeReport {
                mask_pixels: 7,
                run_count: 3,
            }
        );
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 1,
                end_x: 4,
            }]
        );
        assert!(compact.row_runs(1).is_empty());
        assert_eq!(
            compact.row_runs(2),
            &[
                RowRun {
                    start_x: 0,
                    end_x: 2,
                },
                RowRun {
                    start_x: 5,
                    end_x: 7,
                },
            ]
        );
        assert_eq!(
            runs,
            vec![
                BinaryRun {
                    y: 0,
                    start_x: 1,
                    end_x: 4,
                },
                BinaryRun {
                    y: 2,
                    start_x: 0,
                    end_x: 2,
                },
                BinaryRun {
                    y: 2,
                    start_x: 5,
                    end_x: 7,
                },
            ]
        );
    }

    #[test]
    fn clean_materializes_trace_binary_runs_to_compact_runs() {
        let source_runs = [
            BinaryTraceRun { y: 0, x0: 1, x1: 4 },
            BinaryTraceRun { y: 2, x0: 0, x1: 2 },
        ];
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();
        let mut scratch = TraceBinaryRunCompactMaterializeCleanScratch::default();

        let report = TraceBinaryRunCompactMaterializeCleaner::default()
            .apply(
                TraceBinaryRunCompactMaterializeCleanArgs {
                    trace_runs: &source_runs,
                    width: 8,
                    height: 3,
                    runs: &mut runs,
                    dst: &mut compact,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceBinaryRunCompactMaterializeCleanReport {
                mask_pixels: 5,
                run_count: 2,
            }
        );
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 1,
                end_x: 4,
            }]
        );
        assert_eq!(
            compact.row_runs(2),
            &[RowRun {
                start_x: 0,
                end_x: 2,
            }]
        );
    }

    #[test]
    fn materializes_binary_runs_to_byte_mask() {
        let source_runs = [
            BinaryRun {
                y: 0,
                start_x: 1,
                end_x: 4,
            },
            BinaryRun {
                y: 2,
                start_x: 0,
                end_x: 2,
            },
            BinaryRun {
                y: 2,
                start_x: 5,
                end_x: 99,
            },
            BinaryRun {
                y: 9,
                start_x: 0,
                end_x: 2,
            },
        ];
        let mut mask = vec![7; 2];
        let report = BinaryRunByteMaskMaterializer::default()
            .apply(BinaryRunByteMaskMaterializeArgs {
                mask: &mut mask,
                runs: &source_runs,
                width: 8,
                height: 3,
            })
            .unwrap();

        assert_eq!(
            report,
            BinaryRunByteMaskMaterializeReport {
                mask_pixels: 8,
                run_count: 3,
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 255, 0, 0, 0, 0, //
                0, 0, 0, 0, 0, 0, 0, 0, //
                255, 255, 0, 0, 0, 255, 255, 255,
            ]
        );
    }

    #[test]
    fn fills_interior_component_runs_into_existing_mask() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, //
            255, 0, 0, 255, 0, 0, //
            255, 0, 0, 255, 255, 255, //
            255, 255, 255, 255, 255, 255,
        ];
        let runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 3,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 1,
                end_x: 3,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 4,
                end_x: 6,
                label: 1,
            },
        ];
        let component_x0 = [1, 4];
        let component_y0 = [1, 1];
        let component_x1 = [3, 6];
        let component_y1 = [3, 2];
        let component_pixels = [4, 2];
        let mut scratch = ComponentRunInteriorFillMaterializeScratch::default();

        let report = ComponentRunInteriorFillMaterializer::default()
            .apply(
                ComponentRunInteriorFillMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &component_x0,
                    component_y0: &component_y0,
                    component_x1: &component_x1,
                    component_y1: &component_y1,
                    component_pixels: &component_pixels,
                    width: 6,
                    height: 4,
                    current_mask_pixels: Some(18),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunInteriorFillMaterializeReport {
                mask_pixels: 22,
                filled_components: 1,
                filled_runs: 2,
                filled_pixels: 4,
            }
        );
        assert_eq!(scratch.active_labels, [1, 0]);
        assert_eq!(
            mask,
            vec![
                255, 255, 255, 255, 255, 255, //
                255, 255, 255, 255, 0, 0, //
                255, 255, 255, 255, 255, 255, //
                255, 255, 255, 255, 255, 255,
            ]
        );
    }

    #[test]
    fn materializes_thresholded_count_grid_to_byte_mask() {
        let counts = [
            0, 2, //
            3, 0,
        ];
        let materializer =
            CountGridByteMaskMaterializer::new(CountGridByteMaskMaterializeConfig { threshold: 2 });
        let mut scratch = CountGridByteMaskMaterializeScratch;
        let mut mask = Vec::new();

        let report = materializer
            .apply(
                CountGridByteMaskMaterializeArgs {
                    mask: &mut mask,
                    counts: &counts,
                    width: 4,
                    height: 4,
                    cell_size: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            CountGridByteMaskMaterializeReport {
                mask_pixels: 8,
                count_cols: 2,
                count_rows: 2,
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 0, 255, 255, //
                0, 0, 255, 255, //
                255, 255, 0, 0, //
                255, 255, 0, 0,
            ]
        );
    }

    #[test]
    fn trace_count_grid_byte_mask_materializes_thresholded_grid() {
        let counts = [
            0, 2, //
            3, 0,
        ];
        let materializer =
            TraceCountGridByteMaskMaterializer::new(TraceCountGridByteMaskMaterializeConfig {
                threshold: 2,
            });
        let mut scratch = TraceCountGridByteMaskMaterializeScratch::default();
        let mut mask = Vec::new();

        let report = materializer
            .apply(
                TraceCountGridByteMaskMaterializeArgs {
                    mask: &mut mask,
                    counts: &counts,
                    width: 4,
                    height: 4,
                    cell_size: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceCountGridByteMaskMaterializeReport {
                mask_pixels: 8,
                count_cols: 2,
                count_rows: 2,
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 0, 255, 255, //
                0, 0, 255, 255, //
                255, 255, 0, 0, //
                255, 255, 0, 0,
            ]
        );
    }

    #[test]
    fn builds_count_grid_from_byte_mask() {
        let mask = [
            0, 255, 0, 255, //
            255, 255, 0, 0, //
            0, 0, 255, 255, //
            255, 0, 255, 0,
        ];
        let builder = ByteMaskCountGridBuilder::new(ByteMaskCountGridConfig {
            foreground_is_nonzero: true,
        });
        let mut scratch = ByteMaskCountGridScratch;
        let mut counts = Vec::new();

        let report = builder
            .apply(
                ByteMaskCountGridArgs {
                    counts: &mut counts,
                    mask: &mask,
                    width: 4,
                    height: 4,
                    cell_size: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ByteMaskCountGridReport {
                mask_pixels: 8,
                count_cols: 2,
                count_rows: 2,
                count_cells: 4,
            }
        );
        assert_eq!(counts, vec![3, 1, 1, 3]);
    }

    #[test]
    fn byte_mask_count_grid_zeros_counts_when_mask_is_short() {
        let builder = ByteMaskCountGridBuilder::default();
        let mut scratch = ByteMaskCountGridScratch;
        let mut counts = vec![9, 9, 9, 9, 9];

        let report = builder
            .apply(
                ByteMaskCountGridArgs {
                    counts: &mut counts,
                    mask: &[255; 3],
                    width: 4,
                    height: 4,
                    cell_size: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ByteMaskCountGridReport {
                mask_pixels: 0,
                count_cols: 2,
                count_rows: 2,
                count_cells: 4,
            }
        );
        assert_eq!(counts, vec![0, 0, 0, 0]);
    }

    #[test]
    fn materializes_byte_mask_runs_inside_active_count_grid_cells() {
        let mask = [
            0, 1, 1, 0, 1, 1, 0, 0, //
            1, 1, 0, 0, 0, 1, 1, 0, //
            0, 0, 1, 1, 1, 0, 1, 1, //
            1, 0, 0, 1, 1, 1, 0, 1,
        ];
        let counts = [2, 0, 1, 0, 0, 0, 1, 2];
        let materializer = ActiveCountGridByteMaskRunMaterializer::new(
            ActiveCountGridByteMaskRunMaterializeConfig {
                threshold: 2,
                foreground_is_nonzero: true,
            },
        );
        let mut runs = Vec::new();

        let report = materializer
            .collect_runs_into(
                ActiveCountGridByteMaskRunMaterializeArgs {
                    mask: &mask,
                    counts: &counts,
                    width: 8,
                    height: 4,
                    cell_size: 2,
                },
                &mut runs,
            )
            .unwrap();

        assert_eq!(report.count_cols, 4);
        assert_eq!(report.count_rows, 2);
        assert_eq!(report.mask_pixels, 6);
        assert_eq!(
            runs,
            vec![
                BinaryRun {
                    y: 0,
                    start_x: 1,
                    end_x: 2,
                },
                BinaryRun {
                    y: 1,
                    start_x: 0,
                    end_x: 2,
                },
                BinaryRun {
                    y: 2,
                    start_x: 6,
                    end_x: 8,
                },
                BinaryRun {
                    y: 3,
                    start_x: 7,
                    end_x: 8,
                },
            ]
        );
    }

    #[test]
    fn materializes_filtered_component_runs() {
        let source = [
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 1,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 5,
                end_x: 10,
                label: 2,
            },
        ];
        let labels = [1, 0, 1];
        let materializer = ComponentRunMaterializer::default();
        let mut scratch = ComponentRunMaterializeScratch::default();
        let report = materializer
            .apply(
                ComponentRunMaterializeArgs {
                    width: 8,
                    height: 3,
                    active_labels: Some(&labels),
                },
                source,
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 6);
        assert_eq!(
            scratch.runs.runs(),
            &[
                BinaryRun {
                    y: 0,
                    start_x: 1,
                    end_x: 4,
                },
                BinaryRun {
                    y: 2,
                    start_x: 5,
                    end_x: 8,
                },
            ]
        );
    }

    #[test]
    fn trace_component_run_compact_materializes_active_labels() {
        let source = [
            ExternalComponentRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 2,
                label: 1,
            },
            ExternalComponentRun {
                y: 2,
                x0: 5,
                x1: 10,
                label: 2,
            },
        ];
        let labels = [1, 0, 1];
        let mut scratch = TraceComponentRunCompactMaterializeScratch;
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();

        let report = TraceComponentRunCompactMaterializer::default()
            .apply(
                TraceComponentRunCompactMaterializeArgs {
                    component_runs: &source,
                    width: 8,
                    height: 3,
                    active_labels: Some(&labels),
                    runs: &mut runs,
                    dst: &mut compact,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunCompactMaterializeReport {
                mask_pixels: 6,
                run_count: 2,
            }
        );
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 1,
                end_x: 4,
            }]
        );
        assert_eq!(
            compact.row_runs(2),
            &[RowRun {
                start_x: 5,
                end_x: 8,
            }]
        );
    }

    #[test]
    fn trace_byte_mask_compact_materializes_foreground_runs() {
        let mask = vec![
            0, 255, 255, 0, //
            255, 0, 255, 255,
        ];
        let mut scratch = TraceByteMaskCompactRunMaterializeScratch;
        let mut runs = Vec::new();
        let mut compact = CompactRunImage::default();

        let report = TraceByteMaskCompactRunMaterializer::default()
            .apply(
                TraceByteMaskCompactRunMaterializeArgs {
                    mask: &mask,
                    width: 4,
                    height: 2,
                    runs: &mut runs,
                    dst: &mut compact,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceByteMaskCompactRunMaterializeReport {
                mask_pixels: 5,
                run_count: 3,
            }
        );
        assert_eq!(
            compact.row_runs(0),
            &[RowRun {
                start_x: 1,
                end_x: 3,
            }]
        );
        assert_eq!(
            compact.row_runs(1),
            &[
                RowRun {
                    start_x: 0,
                    end_x: 1,
                },
                RowRun {
                    start_x: 2,
                    end_x: 4,
                },
            ]
        );
    }

    #[test]
    fn trace_byte_mask_compact_cleaner_publishes_empty_image_for_short_mask() {
        let mask = vec![255, 255, 255];
        let mut scratch = TraceByteMaskCompactRunMaterializeCleanScratch::default();
        let mut runs = vec![BinaryRun {
            y: 7,
            start_x: 1,
            end_x: 3,
        }];
        let mut compact = CompactRunImage::default();

        let report = TraceByteMaskCompactRunMaterializeCleaner::default()
            .apply(
                TraceByteMaskCompactRunMaterializeCleanArgs {
                    mask: &mask,
                    width: 4,
                    height: 2,
                    runs: &mut runs,
                    dst: &mut compact,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceByteMaskCompactRunMaterializeCleanReport {
                mask_pixels: 0,
                run_count: 0,
            }
        );
        assert!(runs.is_empty());
        assert_eq!(compact.width(), 4);
        assert_eq!(compact.height(), 2);
        assert!(compact.row_runs(0).is_empty());
        assert!(compact.row_runs(1).is_empty());
    }

    #[test]
    fn materializes_component_runs_inside_merged_rois() {
        let mask = vec![
            0, 255, 255, 0, 255, 255, 0, 0, 0, 255, 0, 255, 255, 0, 255, 0,
        ];
        let rois = [
            crate::ByteMaskRoi {
                x0: 1,
                y0: 0,
                x1: 4,
                y1: 2,
            },
            crate::ByteMaskRoi {
                x0: 3,
                y0: 0,
                x1: 7,
                y1: 2,
            },
        ];
        let mut scratch = ByteMaskRoiComponentRunMaterializeScratch::default();
        let report = ByteMaskRoiComponentRunMaterializer::default()
            .apply(
                ByteMaskRoiComponentRunMaterializeArgs {
                    mask: &mask,
                    rois: &rois,
                    width: 8,
                    height: 2,
                    pad: 0,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 8);
        assert_eq!(report.run_count, 5);
        assert_eq!(scratch.row_offsets, vec![0, 2, 5]);
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 6,
                    label: 1
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 1,
                    end_x: 2,
                    label: 2
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 3,
                    end_x: 5,
                    label: 3
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 6,
                    end_x: 7,
                    label: 4
                },
            ]
        );
    }

    #[test]
    fn clips_component_runs_to_merged_rois() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 6,
                label: 9,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 8,
                label: 10,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 4,
                end_x: 7,
                label: 11,
            },
        ];
        let row_offsets = vec![0, 1, 2, 3];
        let rois = [
            crate::ByteMaskRoi {
                x0: 1,
                y0: 0,
                x1: 4,
                y1: 2,
            },
            crate::ByteMaskRoi {
                x0: 3,
                y0: 1,
                x1: 6,
                y1: 3,
            },
        ];
        let mut scratch = ComponentRunRoiClipScratch::default();
        let report = ComponentRunRoiClipper::default()
            .apply(
                ComponentRunRoiClipArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    rois: &rois,
                    width: 8,
                    height: 3,
                    pad: 0,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunRoiClipReport {
                mask_pixels: 9,
                run_count: 3,
            }
        );
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 4,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 2,
                    end_x: 6,
                    label: 1,
                },
                ComponentRunSpan {
                    y: 2,
                    start_x: 4,
                    end_x: 6,
                    label: 2,
                },
            ]
        );
        assert_eq!(scratch.row_offsets, [0, 1, 2, 3]);
    }

    #[test]
    fn clips_external_component_runs_to_rois_without_conversion() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 4,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 2,
                x1: 7,
                label: 1,
            },
            ExternalComponentRun {
                y: 2,
                x0: 4,
                x1: 6,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 1, 2, 3];
        let rois = [
            crate::ByteMaskRoi {
                x0: 1,
                y0: 0,
                x1: 4,
                y1: 2,
            },
            crate::ByteMaskRoi {
                x0: 3,
                y0: 1,
                x1: 6,
                y1: 3,
            },
        ];
        let mut scratch = ComponentRunEntryRoiClipScratch::default();

        let report = ComponentRunEntryRoiClipper::default()
            .apply(
                ComponentRunEntryRoiClipArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    rois: &rois,
                    width: 8,
                    height: 3,
                    pad: 0,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryRoiClipReport {
                mask_pixels: 9,
                run_count: 3,
            }
        );
        assert_eq!(
            scratch.runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 4,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 2,
                    x1: 6,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 2,
                    x0: 4,
                    x1: 6,
                    label: 2,
                },
            ]
        );
        assert_eq!(scratch.row_offsets, [0, 1, 2, 3]);
    }

    #[test]
    fn trace_foreground_run_roi_clip_publishes_clipped_runs() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 1,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 2,
                x1: 7,
                label: 1,
            },
            ExternalComponentRun {
                y: 2,
                x0: 4,
                x1: 6,
                label: 2,
            },
        ];
        let mut row_offsets = vec![0, 1, 2, 3];
        let rois = [crate::ByteMaskRoi {
            x0: 3,
            y0: 0,
            x1: 6,
            y1: 3,
        }];
        let mut scratch = TraceForegroundRunRoiClipPublishScratch::default();

        let report = TraceForegroundRunRoiClipPublisher::default()
            .apply(
                TraceForegroundRunRoiClipPublishArgs {
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    rois: &rois,
                    width: 8,
                    height: 3,
                    pad: 0,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceForegroundRunRoiClipPublishReport {
                mask_pixels: 7,
                run_count: 3,
            }
        );
        assert_eq!(row_offsets, [0, 1, 2, 3]);
        assert_eq!(runs[0].x0, 3);
        assert_eq!(runs[0].x1, 5);
        assert_eq!(runs[1].x0, 3);
        assert_eq!(runs[1].x1, 6);
        assert_eq!(runs[2].x0, 4);
        assert_eq!(runs[2].x1, 6);
    }

    #[test]
    fn materializes_active_component_runs_into_byte_mask() {
        let mut mask = vec![17; 12];
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 1,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 2,
                end_x: 4,
                label: 2,
            },
        ];
        let labels = vec![1, 0, 1];
        let mut scratch = ComponentRunByteMaskMaterializeScratch;

        let report = ComponentRunByteMaskMaterializer::default()
            .apply(
                ComponentRunByteMaskMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    width: 4,
                    height: 3,
                    active_labels: Some(&labels),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 5);
        assert_eq!(report.run_count, 2);
        assert_eq!(mask, vec![0, 255, 255, 255, 0, 0, 0, 0, 0, 0, 255, 255]);
    }

    #[test]
    fn materializes_component_run_entries_into_byte_mask() {
        let mut mask = vec![17; 12];
        let runs = vec![
            ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ComponentRunRecord {
                y: 1,
                x0: 0,
                x1: 2,
                label: 1,
            },
            ComponentRunRecord {
                y: 2,
                x0: 2,
                x1: 4,
                label: 2,
            },
        ];
        let labels = vec![1, 0, 1];
        let mut scratch = ComponentRunEntryByteMaskMaterializeScratch;

        let report = ComponentRunEntryByteMaskMaterializer::default()
            .apply(
                ComponentRunEntryByteMaskMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    width: 4,
                    height: 3,
                    active_labels: Some(&labels),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 5);
        assert_eq!(report.run_count, 2);
        assert_eq!(mask, vec![0, 255, 255, 255, 0, 0, 0, 0, 0, 0, 255, 255]);
    }

    #[test]
    fn materializes_packed_component_run_entries_into_byte_mask() {
        let mut mask = vec![17; 12];
        let runs = vec![
            crate::PackedComponentRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            crate::PackedComponentRun {
                y: 1,
                x0: 0,
                x1: 2,
                label: 1,
            },
            crate::PackedComponentRun {
                y: 2,
                x0: 2,
                x1: 4,
                label: 2,
            },
        ];
        let mut scratch = ComponentRunEntryByteMaskMaterializeScratch;

        let report = ComponentRunEntryByteMaskMaterializer::default()
            .apply(
                ComponentRunEntryByteMaskMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    width: 4,
                    height: 3,
                    active_labels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 7);
        assert_eq!(report.run_count, 3);
        assert_eq!(mask, vec![0, 255, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255]);
    }

    #[test]
    fn filters_component_runs_and_materializes_kept_mask() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 3,
                end_x: 5,
                label: 1,
            },
        ];
        let mut mask = vec![17; 15];
        let mut scratch = ComponentRunFilterMaterializeScratch::default();

        let report = ComponentRunFilterMaterializer::default()
            .apply(
                ComponentRunFilterMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 3],
                    component_y0: &[0, 2],
                    component_x1: &[2, 5],
                    component_y1: &[2, 3],
                    component_pixels: &[4, 2],
                    width: 5,
                    height: 3,
                },
                &mut scratch,
                |stats| stats.area >= 3,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunFilterMaterializeReport {
                mask_pixels: 4,
                kept_components: 1,
                kept_runs: 2,
            }
        );
        assert_eq!(
            mask,
            vec![
                255, 255, 0, 0, 0, //
                255, 255, 0, 0, 0, //
                0, 0, 0, 0, 0,
            ]
        );
        assert_eq!(scratch.active_labels, vec![1, 0]);
        assert_eq!(scratch.kept_runs, runs[..2]);
    }

    #[test]
    fn min_area_filters_component_runs_and_materializes_kept_mask() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 3,
                end_x: 5,
                label: 1,
            },
        ];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunFilterMaterializeScratch::default();

        let report = ComponentRunFilterMaterializer::default()
            .apply_min_area_filter(
                ComponentRunFilterMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 3],
                    component_y0: &[0, 2],
                    component_x1: &[2, 5],
                    component_y1: &[2, 3],
                    component_pixels: &[4, 2],
                    width: 5,
                    height: 3,
                },
                &mut scratch,
                ComponentRunMinAreaFilterConfig { min_area: 3 },
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 4);
        assert_eq!(report.kept_components, 1);
        assert_eq!(scratch.active_labels, vec![1, 0]);
        assert_eq!(scratch.kept_runs, runs[..2]);
    }

    #[test]
    fn shape_filters_component_runs_and_materializes_kept_mask() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 0,
                end_x: 12,
                label: 1,
            },
        ];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunFilterMaterializeScratch::default();

        let report = ComponentRunFilterMaterializer::default()
            .apply_shape_filter(
                ComponentRunFilterMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 0],
                    component_y0: &[0, 2],
                    component_x1: &[4, 12],
                    component_y1: &[2, 3],
                    component_pixels: &[8, 12],
                    width: 12,
                    height: 3,
                },
                &mut scratch,
                ComponentShapeKeepConfig {
                    min_keep_area: 4,
                    low_density_area: 100,
                    strict_density_x1000: 350,
                    skinny_aspect_x100: 700,
                    aspect_min_area: 8,
                    shape_density_x1000: 300,
                    shape_aspect_x100: 220,
                    shape_max_box_area: 64,
                    shape_min_side: 2,
                    shape_min_max_side: 4,
                },
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunFilterMaterializeReport {
                mask_pixels: 8,
                kept_components: 1,
                kept_runs: 2,
            }
        );
        assert_eq!(scratch.active_labels, vec![1, 0]);
        assert_eq!(scratch.kept_runs, runs[..2]);
    }

    #[test]
    fn noise_filters_component_runs_and_materializes_kept_mask() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 4,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 4,
                label: 1,
            },
        ];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunFilterMaterializeScratch::default();

        let report = ComponentRunFilterMaterializer::default()
            .apply_noise_filter(
                ComponentRunFilterMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 0],
                    component_y0: &[0, 1],
                    component_x1: &[5, 4],
                    component_y1: &[3, 2],
                    component_pixels: &[2, 4],
                    width: 5,
                    height: 3,
                },
                &mut scratch,
                ComponentRunNoiseFilterConfig {
                    min_keep_area: 1,
                    min_low_density_area: 2,
                    max_density_x1000: 500,
                    max_aspect_x100: 1_000,
                    aspect_min_area: 100,
                },
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunFilterMaterializeReport {
                mask_pixels: 4,
                kept_components: 1,
                kept_runs: 1,
            }
        );
        assert_eq!(scratch.active_labels, vec![0, 1]);
        assert_eq!(scratch.kept_runs, runs[2..]);
    }

    #[test]
    fn publishes_all_component_runs_and_active_nonzero_labels() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 1,
            },
        ];
        let mut scratch = ComponentRunPublishScratch::default();

        let report = ComponentRunPublisher::default()
            .apply(
                ComponentRunPublishArgs {
                    runs: &runs,
                    component_pixels: &[2, 0, 7],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunPublishReport {
                mask_pixels: 9,
                active_components: 2,
                run_count: 2,
            }
        );
        assert_eq!(scratch.active_labels, vec![1, 0, 1]);
        assert_eq!(scratch.runs, runs);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExternalComponentRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl ComponentRunSpanEntry for ExternalComponentRun {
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

    impl ComponentRunSpanFromEntry for ExternalComponentRun {
        fn from_component_run_span(run: ComponentRunSpan) -> Self {
            Self {
                y: run.y as usize,
                x0: run.start_x as usize,
                x1: run.end_x as usize,
                label: run.label as usize,
            }
        }
    }

    #[test]
    fn publishes_external_component_runs_without_conversion() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 2,
            },
        ];
        let mut scratch = ComponentRunEntryPublishScratch::default();

        let report = ComponentRunEntryPublisher::default()
            .apply(
                ComponentRunEntryPublishArgs {
                    runs: &runs,
                    component_pixels: &[2, 0, 7],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryPublishReport {
                mask_pixels: 9,
                active_components: 2,
                run_count: 2,
            }
        );
        assert_eq!(scratch.active_labels, vec![1, 0, 1]);
        assert_eq!(scratch.runs, runs);
    }

    #[test]
    fn publishes_external_component_runs_into_destination_buffers() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 2,
            },
        ];
        let mut active_labels = vec![9];
        let mut published_runs = Vec::new();
        let mut scratch = ComponentRunEntryPublishIntoScratch::default();

        let report = ComponentRunEntryPublishInto::default()
            .apply(
                ComponentRunEntryPublishIntoArgs {
                    runs: &runs,
                    component_pixels: &[2, 0, 7],
                    active_labels: &mut active_labels,
                    published_runs: &mut published_runs,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryPublishIntoReport {
                mask_pixels: 9,
                active_components: 2,
                run_count: 2,
            }
        );
        assert_eq!(active_labels, vec![1, 0, 1]);
        assert_eq!(published_runs, runs);
    }

    #[test]
    fn trace_labeled_component_runs_publish_destination_buffers() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 2,
            },
        ];
        let mut active_labels = vec![9];
        let mut published_runs = Vec::new();
        let mut scratch = TraceLabeledComponentRunPublishScratch::default();

        let report = TraceLabeledComponentRunPublisher::default()
            .apply(
                TraceLabeledComponentRunPublishArgs {
                    runs: &runs,
                    component_pixels: &[2, 0, 7],
                    active_labels: &mut active_labels,
                    published_runs: &mut published_runs,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceLabeledComponentRunPublishReport {
                mask_pixels: 9,
                active_components: 2,
                run_count: 2,
            }
        );
        assert_eq!(active_labels, vec![1, 0, 1]);
        assert_eq!(published_runs, runs);
    }

    #[test]
    fn trace_current_component_run_foreground_publisher_labels_and_publishes() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 7,
            },
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 3,
                label: 8,
            },
        ];
        let mut row_offsets = vec![0, 1, 2];
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = vec![ExternalComponentRun {
            y: 9,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut current_runs = previous_runs.clone();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut scratch =
            TraceCurrentComponentRunForegroundPublishScratch::<ExternalComponentRun>::default();

        let report = TraceCurrentComponentRunForegroundPublisher::default()
            .apply(
                TraceCurrentComponentRunForegroundPublishArgs {
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    width: 4,
                    height: 2,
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceCurrentComponentRunForegroundPublishReport {
                label_count: 2,
                mask_pixels: 4,
                active_components: 1,
                run_count: 2,
            }
        );
        assert_eq!(active_labels, vec![1, 0]);
        assert_eq!(published_runs, runs);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn filter_materialize_publisher_writes_active_labels_and_kept_runs() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 0,
                x0: 3,
                x1: 5,
                label: 1,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 5,
                label: 2,
            },
        ];
        let mut mask = vec![9; 10];
        let mut active_labels = vec![9];
        let mut kept_runs = Vec::new();
        let mut scratch = ComponentRunEntryFilterMaterializePublishScratch::default();

        let report = ComponentRunEntryFilterMaterializePublisher::default()
            .apply_configured_filter(
                ComponentRunEntryFilterMaterializePublishArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 3, 0],
                    component_y0: &[0, 0, 1],
                    component_x1: &[2, 5, 5],
                    component_y1: &[1, 1, 2],
                    component_pixels: &[2, 2, 5],
                    width: 5,
                    height: 2,
                    active_labels: &mut active_labels,
                    kept_runs: &mut kept_runs,
                },
                &mut scratch,
                ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig { min_area: 3 }),
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryFilterMaterializePublishReport {
                mask_pixels: 5,
                kept_components: 1,
                kept_runs: 1,
            }
        );
        assert_eq!(active_labels, vec![0, 0, 1]);
        assert_eq!(kept_runs, runs[2..]);
        assert_eq!(mask, vec![0, 0, 0, 0, 0, 255, 255, 255, 255, 255]);
    }

    #[test]
    fn trace_component_run_filter_materializer_writes_active_labels_and_kept_runs() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 0,
                x0: 3,
                x1: 5,
                label: 1,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 5,
                label: 2,
            },
        ];
        let mut mask = vec![9; 10];
        let mut active_labels = vec![9];
        let mut kept_runs = Vec::new();
        let mut scratch = TraceComponentRunFilterMaterializeScratch::default();

        let report = TraceComponentRunFilterMaterializer::default()
            .apply(
                TraceComponentRunFilterMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 3, 0],
                    component_y0: &[0, 0, 1],
                    component_x1: &[2, 5, 5],
                    component_y1: &[1, 1, 2],
                    component_pixels: &[2, 2, 5],
                    width: 5,
                    height: 2,
                    active_labels: &mut active_labels,
                    kept_runs: &mut kept_runs,
                },
                &mut scratch,
                ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig { min_area: 3 }),
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunFilterMaterializeReport {
                mask_pixels: 5,
                kept_components: 1,
                kept_runs: 1,
            }
        );
        assert_eq!(active_labels, vec![0, 0, 1]);
        assert_eq!(kept_runs, runs[2..]);
        assert_eq!(mask, vec![0, 0, 0, 0, 0, 255, 255, 255, 255, 255]);
    }

    #[test]
    fn trace_current_byte_mask_component_filter_materializes_kept_components() {
        let mut mask = vec![255, 255, 0, 0, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255];
        let mut parent = Vec::new();
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = vec![ExternalComponentRun {
            y: 9,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut current_runs = previous_runs.clone();
        let mut active_labels = vec![9];
        let mut active_labels_cache = Vec::new();
        let mut kept_runs = Vec::new();
        let mut scratch = TraceCurrentByteMaskComponentFilterMaterializeScratch::<
            ExternalComponentRun,
        >::default();

        let report = TraceCurrentByteMaskComponentFilterMaterializer::default()
            .apply(
                TraceCurrentByteMaskComponentFilterMaterializeArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 3,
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
                    active_labels_cache: &mut active_labels_cache,
                    kept_runs: &mut kept_runs,
                },
                &mut scratch,
                ComponentRunFilterConfig::MinArea(ComponentRunMinAreaFilterConfig { min_area: 3 }),
            )
            .unwrap();

        assert_eq!(report.label_count, 3);
        assert!(report.mask_ready);
        assert_eq!(report.mask_pixels_cached, 4);
        assert_eq!(
            report.filter,
            TraceComponentRunFilterMaterializeReport {
                mask_pixels: 4,
                kept_components: 1,
                kept_runs: 2,
            }
        );
        assert_eq!(active_labels, vec![0, 0, 1]);
        assert_eq!(active_labels_cache, active_labels);
        assert_eq!(kept_runs, runs[1..]);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn trace_binary_run_restorer_rebuilds_component_workspace() {
        let trace_runs = vec![
            BinaryTraceRun { y: 2, x0: 3, x1: 7 },
            BinaryTraceRun { y: 4, x0: 1, x1: 5 },
        ];
        let trace_row_offsets = vec![0, 0, 1, 1, 2, 2];
        let mut component_runs = vec![ComponentRunRecord {
            y: 99,
            x0: 99,
            x1: 100,
            label: 77,
        }];
        let mut component_row_offsets = vec![42];
        let mut scratch = TraceBinaryRunComponentWorkspaceRestoreScratch;

        let report = TraceBinaryRunComponentWorkspaceRestorer::default()
            .apply(
                TraceBinaryRunComponentWorkspaceRestoreArgs {
                    trace_runs: &trace_runs,
                    trace_row_offsets: &trace_row_offsets,
                    component_runs: &mut component_runs,
                    component_row_offsets: &mut component_row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceBinaryRunComponentWorkspaceRestoreReport {
                run_count: 2,
                row_offset_count: 6,
            }
        );
        assert_eq!(
            component_runs,
            vec![
                ComponentRunRecord {
                    y: 2,
                    x0: 3,
                    x1: 7,
                    label: 0,
                },
                ComponentRunRecord {
                    y: 4,
                    x0: 1,
                    x1: 5,
                    label: 1,
                },
            ]
        );
        assert_eq!(component_row_offsets, trace_row_offsets);
    }

    #[test]
    fn materializes_byte_mask_external_component_runs_without_conversion() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let mut scratch =
            ByteMaskEntryComponentRunMaterializeScratch::<ExternalComponentRun>::default();

        let report = ByteMaskEntryComponentRunMaterializer::default()
            .apply(
                ByteMaskEntryComponentRunMaterializeArgs {
                    mask: &mask,
                    width: 6,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ByteMaskEntryComponentRunMaterializeReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(
            scratch.runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 4,
                    x1: 5,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 5,
                    x1: 6,
                    label: 3,
                },
            ]
        );
        assert_eq!(scratch.row_offsets, [0, 2, 4]);
    }

    #[test]
    fn publishes_byte_mask_external_component_runs_into_destination_buffers() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = ByteMaskEntryComponentRunPublishScratch::default();

        let report = ByteMaskEntryComponentRunPublisher::default()
            .apply(
                ByteMaskEntryComponentRunPublishArgs {
                    mask: &mask,
                    width: 6,
                    height: 2,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ByteMaskEntryComponentRunPublishReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(
            runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 4,
                    x1: 5,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 5,
                    x1: 6,
                    label: 3,
                },
            ]
        );
        assert_eq!(row_offsets, [0, 2, 4]);
    }

    #[test]
    fn publishes_trace_byte_mask_runs_into_destination_buffers() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = TraceByteMaskRunPublishScratch::default();

        let report = TraceByteMaskRunPublisher
            .apply(
                TraceByteMaskRunPublishArgs {
                    mask: &mask,
                    width: 6,
                    height: 2,
                    foreground_is_nonzero: true,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceByteMaskRunPublishReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(
            runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 4,
                    x1: 5,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 5,
                    x1: 6,
                    label: 3,
                },
            ]
        );
        assert_eq!(row_offsets, [0, 2, 4]);
    }

    #[test]
    fn publishes_trace_byte_mask_roi_runs_into_destination_buffers() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 6,
            y1: 2,
        }];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = TraceByteMaskRoiRunPublishScratch::default();

        let report = TraceByteMaskRoiRunPublisher
            .apply(
                TraceByteMaskRoiRunPublishArgs {
                    mask: &mask,
                    rois: &rois,
                    width: 6,
                    height: 2,
                    pad: 0,
                    foreground_is_nonzero: true,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceByteMaskRoiRunPublishReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(row_offsets, [0, 2, 4]);
        assert_eq!(runs.len(), 4);
    }

    #[test]
    fn publishes_current_trace_byte_mask_runs_and_resizes_mask() {
        let mut mask = vec![0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = TraceCurrentByteMaskRunPublishScratch::default();

        let report = TraceCurrentByteMaskRunPublisher
            .apply(
                TraceCurrentByteMaskRunPublishArgs {
                    mask: &mut mask,
                    width: 6,
                    height: 3,
                    foreground_is_nonzero: true,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(mask.len(), 18);
        assert_eq!(
            report,
            TraceCurrentByteMaskRunPublishReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(row_offsets, [0, 2, 4, 4]);
        assert_eq!(runs.len(), 4);
    }

    #[test]
    fn publishes_current_trace_byte_mask_roi_runs_and_resizes_mask() {
        let mut mask = vec![0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 6,
            y1: 2,
        }];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = TraceCurrentByteMaskRoiRunPublishScratch::default();

        let report = TraceCurrentByteMaskRoiRunPublisher
            .apply(
                TraceCurrentByteMaskRoiRunPublishArgs {
                    mask: &mut mask,
                    rois: &rois,
                    width: 6,
                    height: 3,
                    pad: 0,
                    foreground_is_nonzero: true,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(mask.len(), 18);
        assert_eq!(
            report,
            TraceCurrentByteMaskRoiRunPublishReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(row_offsets, [0, 2, 4, 4]);
        assert_eq!(runs.len(), 4);
    }

    #[test]
    fn publishes_active_cell_byte_mask_external_component_runs_into_destination_buffers() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let active_cells = [0, 1];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = ActiveCellByteMaskEntryComponentRunPublishScratch::default();

        let report = ActiveCellByteMaskEntryComponentRunPublisher::default()
            .apply(
                ActiveCellByteMaskEntryComponentRunPublishArgs {
                    mask: &mask,
                    active_cells: &active_cells,
                    width: 6,
                    height: 2,
                    cell_size: 3,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ActiveCellByteMaskEntryComponentRunPublishReport {
                mask_pixels: 2,
                run_count: 2,
                cell_cols: 2,
                cell_rows: 1,
            }
        );
        assert_eq!(
            runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 4,
                    x1: 5,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 5,
                    x1: 6,
                    label: 1,
                },
            ]
        );
        assert_eq!(row_offsets, [0, 1, 2]);
    }

    #[test]
    fn trace_active_cell_byte_mask_runs_publish_destination_buffers() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let active_cells = [0, 1];
        let mut runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut row_offsets = vec![7, 8];
        let mut scratch = TraceActiveCellByteMaskRunPublishScratch::default();

        let report = TraceActiveCellByteMaskRunPublisher
            .apply(
                TraceActiveCellByteMaskRunPublishArgs {
                    mask: &mask,
                    active_cells: &active_cells,
                    width: 6,
                    height: 2,
                    cell_size: 3,
                    foreground_is_nonzero: true,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceActiveCellByteMaskRunPublishReport {
                mask_pixels: 2,
                run_count: 2,
                cell_cols: 2,
                cell_rows: 1,
            }
        );
        assert_eq!(runs.len(), 2);
        assert_eq!(row_offsets, [0, 1, 2]);
    }

    #[test]
    fn materializes_byte_mask_roi_external_component_runs_without_conversion() {
        let mask = [0, 255, 255, 0, 7, 0, 9, 9, 0, 0, 0, 1];
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 6,
            y1: 2,
        }];
        let mut scratch =
            ByteMaskEntryRoiComponentRunMaterializeScratch::<ExternalComponentRun>::default();

        let report = ByteMaskEntryRoiComponentRunMaterializer::default()
            .apply(
                ByteMaskEntryRoiComponentRunMaterializeArgs {
                    mask: &mask,
                    rois: &rois,
                    width: 6,
                    height: 2,
                    pad: 0,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ByteMaskEntryRoiComponentRunMaterializeReport {
                mask_pixels: 6,
                run_count: 4,
            }
        );
        assert_eq!(
            scratch.runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 4,
                    x1: 5,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 5,
                    x1: 6,
                    label: 3,
                },
            ]
        );
        assert_eq!(scratch.row_offsets, [0, 2, 4]);
    }

    #[test]
    fn filters_external_component_runs_without_conversion() {
        let runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 4,
                label: 1,
            },
        ];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunEntryFilterMaterializeScratch::default();

        let report = ComponentRunEntryFilterMaterializer::default()
            .apply_min_area_filter(
                ComponentRunEntryFilterMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[0, 0],
                    component_y0: &[0, 2],
                    component_x1: &[2, 4],
                    component_y1: &[2, 3],
                    component_pixels: &[4, 4],
                    width: 4,
                    height: 3,
                },
                &mut scratch,
                ComponentRunMinAreaFilterConfig { min_area: 4 },
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryFilterMaterializeReport {
                mask_pixels: 8,
                kept_components: 2,
                kept_runs: 3,
            }
        );
        assert_eq!(scratch.active_labels, vec![1, 1]);
        assert_eq!(scratch.kept_runs, runs);
        assert_eq!(
            mask,
            vec![255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 255, 255]
        );
    }

    #[test]
    fn fills_external_component_runs_without_conversion() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, //
            255, 0, 0, 255, 0, 0, //
            255, 0, 0, 255, 255, 255, //
            255, 255, 255, 255, 255, 255,
        ];
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 3,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 3,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 6,
                label: 1,
            },
        ];
        let mut scratch = ComponentRunEntryInteriorFillMaterializeScratch::default();

        let report = ComponentRunEntryInteriorFillMaterializer::default()
            .apply(
                ComponentRunEntryInteriorFillMaterializeArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[1, 4],
                    component_y0: &[1, 1],
                    component_x1: &[3, 6],
                    component_y1: &[3, 2],
                    component_pixels: &[4, 2],
                    width: 6,
                    height: 4,
                    current_mask_pixels: Some(18),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryInteriorFillMaterializeReport {
                mask_pixels: 22,
                filled_components: 1,
                filled_runs: 2,
                filled_pixels: 4,
            }
        );
        assert_eq!(scratch.active_labels, [1, 0]);
        assert_eq!(
            mask,
            vec![
                255, 255, 255, 255, 255, 255, //
                255, 255, 255, 255, 0, 0, //
                255, 255, 255, 255, 255, 255, //
                255, 255, 255, 255, 255, 255,
            ]
        );
    }

    #[test]
    fn publishes_entry_component_run_interior_active_labels() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, //
            255, 0, 0, 255, 0, 0, //
            255, 0, 0, 255, 255, 255, //
            255, 255, 255, 255, 255, 255,
        ];
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 3,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 3,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 6,
                label: 1,
            },
        ];
        let mut active_labels = vec![9];
        let mut scratch = ComponentRunEntryInteriorFillMaterializePublishScratch::default();

        let report = ComponentRunEntryInteriorFillMaterializePublisher::default()
            .apply(
                ComponentRunEntryInteriorFillMaterializePublishArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[1, 4],
                    component_y0: &[1, 1],
                    component_x1: &[3, 6],
                    component_y1: &[3, 2],
                    component_pixels: &[4, 2],
                    width: 6,
                    height: 4,
                    current_mask_pixels: Some(18),
                    active_labels: &mut active_labels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryInteriorFillMaterializePublishReport {
                mask_pixels: 22,
                filled_components: 1,
                filled_runs: 2,
                filled_pixels: 4,
            }
        );
        assert_eq!(active_labels, [1, 0]);
    }

    #[test]
    fn trace_component_run_interior_fill_materialize_publishes_active_labels() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, //
            255, 0, 0, 255, 0, 0, //
            255, 0, 0, 255, 255, 255, //
            255, 255, 255, 255, 255, 255,
        ];
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 3,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 3,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 6,
                label: 1,
            },
        ];
        let mut active_labels = vec![9];
        let mut scratch = TraceComponentRunInteriorFillMaterializePublishScratch::default();

        let report = TraceComponentRunInteriorFillMaterializePublisher::default()
            .apply(
                TraceComponentRunInteriorFillMaterializePublishArgs {
                    mask: &mut mask,
                    runs: &runs,
                    component_x0: &[1, 4],
                    component_y0: &[1, 1],
                    component_x1: &[3, 6],
                    component_y1: &[3, 2],
                    component_pixels: &[4, 2],
                    width: 6,
                    height: 4,
                    current_mask_pixels: Some(18),
                    active_labels: &mut active_labels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunInteriorFillMaterializePublishReport {
                mask_pixels: 22,
                filled_components: 1,
                filled_runs: 2,
                filled_pixels: 4,
            }
        );
        assert_eq!(active_labels, [1, 0]);
    }
}
