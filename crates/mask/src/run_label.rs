use crate::{
    ByteMaskRoiBounds, CompactRunImage, ComponentRunSpan, EidosResult, PackedComponentRun,
};
use eidos_core::EidosError;

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunLabelArgs<'a> {
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunEntryFullLabelArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryFullLabelIntoArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub labeled_runs: &'a mut Vec<R>,
    pub labeled_row_offsets: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Debug)]
pub struct TraceComponentRunFullLabelPublishArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub labeled_runs: &'a mut Vec<R>,
    pub labeled_row_offsets: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Clone, Copy, Debug)]
pub struct CompactRunComponentLabelArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunLabelConfig {
    pub merge_gap: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunComponentLabelConfig {
    pub merge_gap: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunLabelReport {
    pub label_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunComponentLabelReport {
    pub label_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunLabelScratch {
    pub parent: Vec<usize>,
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub prev_runs: Vec<ComponentRunSpan>,
    pub curr_runs: Vec<ComponentRunSpan>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
}

pub type ComponentRunEntryFullLabelConfig = ComponentRunLabelConfig;
pub type ComponentRunEntryFullLabelReport = ComponentRunLabelReport;
pub type ComponentRunEntryFullLabelIntoConfig = ComponentRunEntryFullLabelConfig;
pub type ComponentRunEntryFullLabelIntoReport = ComponentRunEntryFullLabelReport;
pub type TraceComponentRunFullLabelPublishConfig = ComponentRunEntryFullLabelConfig;
pub type TraceComponentRunFullLabelPublishReport = ComponentRunEntryFullLabelReport;

#[derive(Debug)]
pub struct TraceCurrentComponentRunFullLabelArgs<'a, R, RowRun> {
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
}

pub type TraceCurrentComponentRunFullLabelConfig = TraceComponentRunFullLabelPublishConfig;
pub type TraceCurrentComponentRunFullLabelReport = TraceComponentRunFullLabelPublishReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentComponentRunFullLabelScratch<R> {
    publish: TraceComponentRunFullLabelPublishScratch<R>,
}

impl<R> Default for TraceCurrentComponentRunFullLabelScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceComponentRunFullLabelPublishScratch::default(),
        }
    }
}

pub struct TraceCurrentComponentRunFullLabeler {
    config: TraceCurrentComponentRunFullLabelConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryFullLabelScratch<R> {
    pub parent: Vec<usize>,
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
    span_runs: Vec<ComponentRunSpan>,
    label: ComponentRunLabelScratch,
}

impl<R> Default for ComponentRunEntryFullLabelScratch<R> {
    fn default() -> Self {
        Self {
            parent: Vec::new(),
            runs: Vec::new(),
            row_offsets: Vec::new(),
            x0: Vec::new(),
            y0: Vec::new(),
            x1: Vec::new(),
            y1: Vec::new(),
            pixels: Vec::new(),
            span_runs: Vec::new(),
            label: ComponentRunLabelScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryFullLabelIntoScratch<R> {
    label: ComponentRunEntryFullLabelScratch<R>,
}

impl<R> Default for ComponentRunEntryFullLabelIntoScratch<R> {
    fn default() -> Self {
        Self {
            label: ComponentRunEntryFullLabelScratch::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunComponentLabelScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub label: ComponentRunLabelScratch,
}

pub type CompactRunEntryComponentLabelArgs<'a> = CompactRunComponentLabelArgs<'a>;
pub type CompactRunEntryComponentLabelConfig = CompactRunComponentLabelConfig;
pub type CompactRunEntryComponentLabelReport = CompactRunComponentLabelReport;
pub type CompactRunEntryComponentLabelPublishConfig = CompactRunComponentLabelConfig;
pub type CompactRunEntryComponentLabelPublishReport = CompactRunComponentLabelReport;
pub type TraceCompactRunComponentLabelPublishConfig = CompactRunComponentLabelConfig;
pub type TraceCompactRunComponentLabelPublishReport = CompactRunComponentLabelReport;
pub type TraceCurrentCompactRunComponentLabelPublishConfig =
    TraceCompactRunComponentLabelPublishConfig;
pub type TraceCurrentCompactRunComponentLabelPublishReport =
    TraceCompactRunComponentLabelPublishReport;

#[derive(Debug)]
pub struct CompactRunEntryComponentLabelPublishArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub labeled_runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceCompactRunComponentLabelPublishArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub labeled_runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct TraceCurrentCompactRunComponentLabelPublishArgs<'a, R, RowRun> {
    pub runs: &'a CompactRunImage,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub labeled_runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<RowRun>,
    pub current_runs: &'a mut Vec<RowRun>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactRunEntryComponentLabelScratch<R> {
    pub parent: Vec<usize>,
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
    compact: CompactRunComponentLabelScratch,
}

impl<R> Default for CompactRunEntryComponentLabelScratch<R> {
    fn default() -> Self {
        Self {
            parent: Vec::new(),
            runs: Vec::new(),
            row_offsets: Vec::new(),
            x0: Vec::new(),
            y0: Vec::new(),
            x1: Vec::new(),
            y1: Vec::new(),
            pixels: Vec::new(),
            compact: CompactRunComponentLabelScratch::default(),
        }
    }
}

pub struct ComponentRunLabeler {
    config: ComponentRunLabelConfig,
}

pub struct ComponentRunEntryFullLabeler {
    config: ComponentRunEntryFullLabelConfig,
}

pub struct ComponentRunEntryFullLabelInto {
    config: ComponentRunEntryFullLabelIntoConfig,
}

pub struct TraceComponentRunFullLabelPublisher {
    config: TraceComponentRunFullLabelPublishConfig,
}

pub struct CompactRunComponentLabeler {
    config: CompactRunComponentLabelConfig,
}

pub struct CompactRunEntryComponentLabeler {
    config: CompactRunEntryComponentLabelConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactRunEntryComponentLabelPublishScratch<R> {
    label: CompactRunEntryComponentLabelScratch<R>,
}

impl<R> Default for CompactRunEntryComponentLabelPublishScratch<R> {
    fn default() -> Self {
        Self {
            label: CompactRunEntryComponentLabelScratch::default(),
        }
    }
}

pub struct CompactRunEntryComponentLabelPublisher {
    config: CompactRunEntryComponentLabelPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceComponentRunFullLabelPublishScratch<R> {
    publish: ComponentRunEntryFullLabelIntoScratch<R>,
}

impl<R> Default for TraceComponentRunFullLabelPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ComponentRunEntryFullLabelIntoScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCompactRunComponentLabelPublishScratch<R> {
    publish: CompactRunEntryComponentLabelPublishScratch<R>,
}

impl<R> Default for TraceCompactRunComponentLabelPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: CompactRunEntryComponentLabelPublishScratch::default(),
        }
    }
}

pub struct TraceCompactRunComponentLabelPublisher {
    config: TraceCompactRunComponentLabelPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentCompactRunComponentLabelPublishScratch<R> {
    publish: TraceCompactRunComponentLabelPublishScratch<R>,
}

impl<R> Default for TraceCurrentCompactRunComponentLabelPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceCompactRunComponentLabelPublishScratch::default(),
        }
    }
}

pub struct TraceCurrentCompactRunComponentLabelPublisher {
    config: TraceCurrentCompactRunComponentLabelPublishConfig,
}

#[derive(Debug)]
pub struct ComponentRunOnlineLabelArgs<'a> {
    pub current_runs: &'a mut [ComponentRunSpan],
    pub previous_runs: &'a [ComponentRunSpan],
    pub parent: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentRunOnlineBoundsLabelArgs<'a> {
    pub current_runs: &'a mut [ComponentRunSpan],
    pub previous_runs: &'a [ComponentRunSpan],
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentRunOnlineFreshBoundsLabelArgs<'a> {
    pub current_runs: &'a mut [ComponentRunSpan],
    pub previous_runs: &'a [ComponentRunSpan],
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentRunBufferedRowLabelArgs<'a> {
    pub current_runs: &'a mut [ComponentRunSpan],
    pub previous_runs: &'a [ComponentRunSpan],
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Debug)]
pub struct ComponentRunWindowRowLabelArgs<'a> {
    pub runs: &'a mut [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub y: usize,
    pub y_start: usize,
    pub previous_runs: &'a mut Vec<ComponentRunSpan>,
    pub current_runs: &'a mut Vec<ComponentRunSpan>,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Debug)]
pub struct ComponentRunInPlaceRowLabelArgs<'a> {
    pub runs: &'a mut [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub y: usize,
    pub y_start: usize,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Debug)]
pub struct ComponentRunSplitBoundaryMergeArgs<'a> {
    pub split_y: usize,
    pub current_label_offset: usize,
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub parent: &'a mut [usize],
    pub x0: Option<&'a mut [usize]>,
    pub y0: Option<&'a mut [usize]>,
    pub x1: Option<&'a mut [usize]>,
    pub y1: Option<&'a mut [usize]>,
    pub pixels: Option<&'a mut [usize]>,
}

#[derive(Debug)]
pub struct ComponentRunBorderTouchMarkArgs<'a> {
    pub runs: &'a mut [ComponentRunSpan],
    pub parent: &'a mut [usize],
    pub active: &'a mut [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunBoundsCollectArgs<'a> {
    pub runs: &'a mut [ComponentRunSpan],
    pub parent: &'a [usize],
    pub label_count: usize,
}

#[derive(Debug)]
pub struct ComponentRunSupportBitMarkArgs<R> {
    pub run: ComponentRunSpan,
    pub bbox: R,
    pub bits: u8,
}

#[derive(Debug)]
pub struct ComponentRunEntrySupportBitMarkArgs<Run, Roi> {
    pub run: Run,
    pub bbox: Roi,
    pub bits: u8,
}

#[derive(Debug)]
pub struct ComponentRunEntrySupportBitsMarkArgs<'a, Run> {
    pub runs: &'a [Run],
    pub active_roots: &'a [u8],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub support_bits: &'a mut [u8],
}

pub trait ComponentRunSpanEntry: Copy {
    fn component_y(self) -> usize;
    fn component_x0(self) -> usize;
    fn component_x1(self) -> usize;
    fn component_label(self) -> usize;

    fn to_component_run_span(self) -> ComponentRunSpan {
        ComponentRunSpan {
            y: self.component_y() as u32,
            start_x: self.component_x0() as u32,
            end_x: self.component_x1() as u32,
            label: self.component_label() as u32,
        }
    }
}

pub trait ComponentRunSpanMutEntry: ComponentRunSpanEntry {
    fn set_component_label(&mut self, label: usize);
}

pub trait ComponentRunSpanFromEntry: Sized {
    fn from_component_run_span(run: ComponentRunSpan) -> Self;
}

pub trait ComponentRowRunEntry: Copy {
    fn new_component_row_run(x0: usize, x1: usize, label: usize) -> Self;
    fn row_x0(self) -> usize;
    fn row_x1(self) -> usize;
    fn row_label(self) -> usize;

    fn to_component_run_span(self, y: usize) -> ComponentRunSpan {
        ComponentRunSpan {
            y: y as u32,
            start_x: self.row_x0() as u32,
            end_x: self.row_x1() as u32,
            label: self.row_label() as u32,
        }
    }
}

#[derive(Debug)]
pub struct ComponentRowRunOnlineBoundsAppendArgs<'a, R> {
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub previous_runs: &'a [R],
    pub current_runs: &'a mut Vec<R>,
    pub previous_start: &'a mut usize,
    pub parent: &'a mut Vec<usize>,
    pub component_x0: &'a mut Vec<usize>,
    pub component_y0: &'a mut Vec<usize>,
    pub component_x1: &'a mut Vec<usize>,
    pub component_y1: &'a mut Vec<usize>,
    pub component_pixels: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentRowRunOnlinePackedAppendArgs<'a, R> {
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub previous_runs: &'a [R],
    pub current_runs: &'a mut Vec<R>,
    pub previous_start: &'a mut usize,
    pub parent: &'a mut Vec<usize>,
    pub component_x0: &'a mut Vec<usize>,
    pub component_y0: &'a mut Vec<usize>,
    pub component_x1: &'a mut Vec<usize>,
    pub component_y1: &'a mut Vec<usize>,
    pub component_pixels: &'a mut Vec<usize>,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

#[derive(Debug)]
pub struct ComponentRowRunOnlineAppendArgs<'a, R> {
    pub x0: usize,
    pub x1: usize,
    pub previous_runs: &'a [R],
    pub current_runs: &'a mut Vec<R>,
    pub previous_start: &'a mut usize,
    pub parent: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentRunEntryBandAppendArgs<'a, R> {
    pub dst_runs: &'a mut Vec<R>,
    pub dst_parent: &'a mut Vec<usize>,
    pub dst_offsets: &'a mut [usize],
    pub y_start: usize,
    pub src_runs: &'a mut Vec<R>,
    pub src_parent: &'a mut Vec<usize>,
    pub src_offsets: &'a [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBandAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBandAppendReport {
    pub appended_run_count: usize,
    pub appended_label_count: usize,
    pub updated_offset_count: usize,
    pub run_offset: usize,
    pub label_offset: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBandAppendScratch;

pub struct ComponentRunEntryBandAppender {
    config: ComponentRunEntryBandAppendConfig,
}

pub struct ComponentRunEntryBandMergeSource<'a, R> {
    pub y_start: usize,
    pub runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub offsets: &'a [usize],
}

pub struct ComponentRunEntryBandMergeArgs<'a, R> {
    pub dst_runs: &'a mut Vec<R>,
    pub dst_parent: &'a mut Vec<usize>,
    pub dst_offsets: &'a mut [usize],
    pub sources: &'a mut [ComponentRunEntryBandMergeSource<'a, R>],
    pub split_ys: &'a [usize],
    pub x0: Option<&'a mut [usize]>,
    pub y0: Option<&'a mut [usize]>,
    pub x1: Option<&'a mut [usize]>,
    pub y1: Option<&'a mut [usize]>,
    pub pixels: Option<&'a mut [usize]>,
    pub compress_labels: bool,
    pub relabel_runs_to_roots: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBandMergeConfig {
    pub merge_bounds: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBandMergeReport {
    pub appended_band_count: usize,
    pub appended_run_count: usize,
    pub appended_label_count: usize,
    pub split_merge_count: usize,
    pub split_union_count: usize,
    pub compressed_label_count: usize,
    pub relabeled_run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBandMergeScratch {
    append: ComponentRunEntryBandAppendScratch,
    split: ComponentRunEntrySplitBoundaryMergeScratch,
}

pub struct ComponentRunEntryBandMerger {
    config: ComponentRunEntryBandMergeConfig,
}

pub type TraceComponentRunBandMergeArgs<'a, R> = ComponentRunEntryBandMergeArgs<'a, R>;
pub type TraceComponentRunBandMergeConfig = ComponentRunEntryBandMergeConfig;
pub type TraceComponentRunBandMergeReport = ComponentRunEntryBandMergeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunBandMergeScratch {
    merge: ComponentRunEntryBandMergeScratch,
}

pub struct TraceComponentRunBandMerger {
    config: TraceComponentRunBandMergeConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryRelabelBoundsArgs<'a, R> {
    pub runs: &'a mut [R],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryRelabelBoundsConfig;

pub type ComponentRunEntryRelabelBoundsReport = ComponentRunRelabelBoundsReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryRelabelBoundsScratch;

pub struct ComponentRunEntryRelabelBounds {
    config: ComponentRunEntryRelabelBoundsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRootRunSpan {
    pub run_index: usize,
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryRelabelBoundsRootRunArgs<'a, R> {
    pub bounds: ComponentRunEntryRelabelBoundsArgs<'a, R>,
    pub frame_height: usize,
    pub run_index_offset: usize,
    pub root_runs: &'a mut Vec<ComponentRootRunSpan>,
    pub root_run_index_offset: usize,
    pub root_run_heads: Option<&'a mut [usize]>,
    pub root_run_tails: Option<&'a mut [usize]>,
    pub root_run_next: Option<&'a mut Vec<usize>>,
    pub no_root_run: usize,
}

pub type ComponentRunEntryRelabelBoundsRootRunCleanArgs<'a, R> =
    ComponentRunEntryRelabelBoundsRootRunArgs<'a, R>;
pub type ComponentRunEntryRelabelBoundsRootRunCleanReport = ComponentRunEntryRelabelBoundsReport;

#[derive(Debug)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelArgs<'a, R> {
    pub runs: &'a mut [R],
    pub top_run_len: usize,
    pub bottom_label_offset: usize,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_touched_roots: &'a mut Vec<usize>,
    pub top_root_runs: &'a mut Vec<ComponentRootRunSpan>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_touched_roots: &'a mut Vec<usize>,
    pub bottom_root_runs: &'a mut Vec<ComponentRootRunSpan>,
    pub root_run_heads: &'a mut Vec<usize>,
    pub root_run_tails: &'a mut Vec<usize>,
    pub root_run_next: &'a mut Vec<usize>,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelCleanArgs<'a, R> =
    TraceTwoRangeFastBoundsRootRunRelabelArgs<'a, R>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelConfig {
    pub skip_bottom_bounds_prefill: bool,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelCleanConfig =
    TraceTwoRangeFastBoundsRootRunRelabelConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelReport {
    pub top_run_count: usize,
    pub bottom_run_count: usize,
    pub touched_root_count: usize,
    pub top_root_run_count: usize,
    pub bottom_root_run_count: usize,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelCleanReport =
    TraceTwoRangeFastBoundsRootRunRelabelReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelScratch {
    top_relabel: ComponentRunEntryRelabelBoundsScratch,
    bottom_relabel: ComponentRunEntryRelabelBoundsScratch,
    bounds_merge: ComponentBoundsMergeCleanScratch,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelCleanScratch =
    TraceTwoRangeFastBoundsRootRunRelabelScratch;

pub struct TraceTwoRangeFastBoundsRootRunRelabeler {
    config: TraceTwoRangeFastBoundsRootRunRelabelConfig,
}

pub struct TraceTwoRangeFastBoundsRootRunRelabelCleaner {
    relabeler: TraceTwoRangeFastBoundsRootRunRelabeler,
}

#[derive(Debug)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelBottomDrainArgs<'a, R> {
    pub runs: &'a mut [R],
    pub top_run_len: usize,
    pub bottom_label_offset: usize,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub top_x0: &'a mut Vec<usize>,
    pub top_y0: &'a mut Vec<usize>,
    pub top_x1: &'a mut Vec<usize>,
    pub top_y1: &'a mut Vec<usize>,
    pub top_pixels: &'a mut Vec<usize>,
    pub top_touched_roots: &'a mut Vec<usize>,
    pub top_root_runs: &'a mut Vec<ComponentRootRunSpan>,
    pub bottom_x0: &'a mut Vec<usize>,
    pub bottom_y0: &'a mut Vec<usize>,
    pub bottom_x1: &'a mut Vec<usize>,
    pub bottom_y1: &'a mut Vec<usize>,
    pub bottom_pixels: &'a mut Vec<usize>,
    pub bottom_touched_roots: &'a mut Vec<usize>,
    pub bottom_root_runs: &'a mut Vec<ComponentRootRunSpan>,
    pub root_run_heads: &'a mut Vec<usize>,
    pub root_run_tails: &'a mut Vec<usize>,
    pub root_run_next: &'a mut Vec<usize>,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanArgs<'a, R> =
    TraceTwoRangeFastBoundsRootRunRelabelBottomDrainArgs<'a, R>;
pub type TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanConfig =
    TraceTwoRangeFastBoundsRootRunRelabelConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelBottomDrainReport {
    pub relabel: TraceTwoRangeFastBoundsRootRunRelabelReport,
    pub bottom_touched_root_count: usize,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanReport =
    TraceTwoRangeFastBoundsRootRunRelabelBottomDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceTwoRangeFastBoundsRootRunRelabelBottomDrainScratch {
    drain: ComponentTouchedRootListDrainScratch,
    relabel: TraceTwoRangeFastBoundsRootRunRelabelScratch,
}

pub type TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanScratch =
    TraceTwoRangeFastBoundsRootRunRelabelBottomDrainScratch;

pub struct TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleaner {
    config: TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryRelabelBoundsRunCollectArgs<'a, R> {
    pub runs: &'a mut [R],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryRelabelBoundsRunCollectConfig {
    pub validate_runs: bool,
}

impl Default for ComponentRunEntryRelabelBoundsRunCollectConfig {
    fn default() -> Self {
        Self {
            validate_runs: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryRelabelBoundsRunCollectReport {
    pub run_count: usize,
    pub touched_root_count: usize,
    pub emitted_run_count: usize,
    pub skipped_run_count: usize,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryRelabelBoundsRunCollectScratch {
    pub root_runs: Vec<ComponentRootRunSpan>,
}

pub struct ComponentRunEntryRelabelBoundsRunCollector {
    config: ComponentRunEntryRelabelBoundsRunCollectConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunRelabelBoundsRunCollectArgs<'a, R> {
    pub runs: &'a mut [R],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

pub type TraceComponentRunRelabelBoundsRunCollectConfig =
    ComponentRunEntryRelabelBoundsRunCollectConfig;
pub type TraceComponentRunRelabelBoundsRunCollectReport =
    ComponentRunEntryRelabelBoundsRunCollectReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsRunCollectScratch {
    pub root_runs: Vec<ComponentRootRunSpan>,
}

pub struct TraceComponentRunRelabelBoundsRunCollector {
    config: TraceComponentRunRelabelBoundsRunCollectConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunRelabelBoundsSpanCollectArgs<'a, R> {
    pub runs: &'a mut [R],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

pub type TraceComponentRunRelabelBoundsSpanCollectConfig =
    TraceComponentRunRelabelBoundsRunCollectConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsSpanCollectReport {
    pub run_count: usize,
    pub touched_start: usize,
    pub touched_end: usize,
    pub touched_root_count: usize,
    pub emitted_run_count: usize,
    pub skipped_run_count: usize,
    pub pixels: usize,
    pub root_run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsSpanCollectScratch {
    pub collect: TraceComponentRunRelabelBoundsRunCollectScratch,
}

pub struct TraceComponentRunRelabelBoundsSpanCollector {
    config: TraceComponentRunRelabelBoundsSpanCollectConfig,
}

pub type TraceComponentRunRelabelBoundsSpanCleanArgs<'a, R> =
    TraceComponentRunRelabelBoundsSpanCollectArgs<'a, R>;
pub type TraceComponentRunRelabelBoundsSpanCleanConfig =
    TraceComponentRunRelabelBoundsSpanCollectConfig;
pub type TraceComponentRunRelabelBoundsSpanCleanReport =
    TraceComponentRunRelabelBoundsSpanCollectReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRelabelBoundsSpanCleanScratch {
    collect: TraceComponentRunRelabelBoundsSpanCollectScratch,
}

pub struct TraceComponentRunRelabelBoundsSpanCleanCollector {
    config: TraceComponentRunRelabelBoundsSpanCleanConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunRootRelabelBoundsArgs<'a> {
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

pub type TraceComponentRunRootRelabelBoundsCleanArgs<'a> =
    TraceComponentRunRootRelabelBoundsArgs<'a>;

#[derive(Debug)]
pub struct TraceComponentRunRootRelabelArgs<'a, R> {
    pub runs: &'a mut [R],
    pub label_offset: usize,
    pub parent: &'a mut [usize],
    pub compress_parent: bool,
    pub labels_compressed: bool,
    pub frame_height: usize,
    pub bounds: Option<TraceComponentRunRootRelabelBoundsArgs<'a>>,
    pub packed_runs: Option<&'a mut Vec<PackedComponentRun>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootRelabelConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootRelabelReport {
    pub run_count: usize,
    pub compressed_label_count: usize,
    pub touched_root_count: usize,
    pub packed_run_count: usize,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootRelabelScratch {
    pub collect: TraceComponentRunRelabelBoundsRunCollectScratch,
}

pub struct TraceComponentRunRootRelabeler {
    config: TraceComponentRunRootRelabelConfig,
}

pub type TraceComponentRunRootRelabelCleanArgs<'a, R> = TraceComponentRunRootRelabelArgs<'a, R>;
pub type TraceComponentRunRootRelabelCleanConfig = TraceComponentRunRootRelabelConfig;
pub type TraceComponentRunRootRelabelCleanReport = TraceComponentRunRootRelabelReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootRelabelCleanScratch {
    relabel: TraceComponentRunRootRelabelScratch,
}

pub struct TraceComponentRunRootRelabelCleanRelabeler {
    config: TraceComponentRunRootRelabelCleanConfig,
}

#[derive(Debug)]
pub struct ComponentRunRootChainBuildArgs<'a, R> {
    pub runs: &'a [R],
    pub label_count: usize,
    pub no_run: usize,
    pub run_heads: &'a mut Vec<usize>,
    pub run_tails: &'a mut Vec<usize>,
    pub run_next: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainBuildConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainBuildReport {
    pub run_count: usize,
    pub linked_run_count: usize,
    pub skipped_run_count: usize,
    pub active_root_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainBuildScratch {
    touched_roots: Vec<usize>,
    seen_roots: Vec<u8>,
}

pub struct ComponentRunRootChainBuilder {
    config: ComponentRunRootChainBuildConfig,
}

#[derive(Debug)]
pub struct ComponentTouchedRootListBuildArgs<'a> {
    pub parent: &'a [usize],
    pub pixels: &'a [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListBuildConfig {
    pub clear_touched_roots: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListBuildReport {
    pub label_count: usize,
    pub touched_root_count: usize,
    pub skipped_label_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListBuildScratch;

pub struct ComponentTouchedRootListBuilder {
    config: ComponentTouchedRootListBuildConfig,
}

pub type ComponentTouchedRootListBuildCleanArgs<'a> = ComponentTouchedRootListBuildArgs<'a>;
pub type ComponentTouchedRootListBuildCleanConfig = ComponentTouchedRootListBuildConfig;
pub type ComponentTouchedRootListBuildCleanReport = ComponentTouchedRootListBuildReport;
pub type ComponentTouchedRootListBuildCleanScratch = ComponentTouchedRootListBuildScratch;

pub struct ComponentTouchedRootListBuildCleaner {
    builder: ComponentTouchedRootListBuilder,
}

#[derive(Debug)]
pub struct ComponentTouchedRootListDrainArgs<'a> {
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListDrainReport {
    pub touched_roots: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListDrainScratch;

pub struct ComponentTouchedRootListDrainer {
    config: ComponentTouchedRootListDrainConfig,
}

pub type ComponentTouchedRootListDrainCleanArgs<'a> = ComponentTouchedRootListDrainArgs<'a>;
pub type ComponentTouchedRootListDrainCleanConfig = ComponentTouchedRootListDrainConfig;
pub type ComponentTouchedRootListDrainCleanReport = ComponentTouchedRootListDrainReport;
pub type ComponentTouchedRootListDrainCleanScratch = ComponentTouchedRootListDrainScratch;

pub struct ComponentTouchedRootListDrainCleaner {
    drainer: ComponentTouchedRootListDrainer,
}

#[derive(Debug)]
pub struct ComponentTouchedRootListRefreshArgs<'a> {
    pub parent: &'a [usize],
    pub pixels: &'a [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListRefreshConfig {
    pub build_from_bounds: bool,
    pub reuse_existing: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListRefreshReport {
    pub label_count: usize,
    pub touched_root_count: usize,
    pub skipped_label_count: usize,
    pub reused_existing: bool,
    pub built_from_bounds: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentTouchedRootListRefreshScratch {
    build: ComponentTouchedRootListBuildScratch,
}

pub struct ComponentTouchedRootListRefresher {
    config: ComponentTouchedRootListRefreshConfig,
}

pub type ComponentTouchedRootListRefreshCleanArgs<'a> = ComponentTouchedRootListRefreshArgs<'a>;
pub type ComponentTouchedRootListRefreshCleanConfig = ComponentTouchedRootListRefreshConfig;
pub type ComponentTouchedRootListRefreshCleanReport = ComponentTouchedRootListRefreshReport;
pub type ComponentTouchedRootListRefreshCleanScratch = ComponentTouchedRootListRefreshScratch;

pub struct ComponentTouchedRootListRefreshCleaner {
    refresher: ComponentTouchedRootListRefresher,
}

#[derive(Debug)]
pub struct ComponentRunRootChainAppendArgs<'a> {
    pub root: usize,
    pub run_index: usize,
    pub no_run: usize,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub run_next: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainAppendReport {
    pub appended: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootChainAppendScratch;

pub struct ComponentRunRootChainAppender {
    config: ComponentRunRootChainAppendConfig,
}

pub type TraceComponentRunRootChainBuildCleanArgs<'a, R> = ComponentRunRootChainBuildArgs<'a, R>;
pub type TraceComponentRunRootChainBuildCleanConfig = ComponentRunRootChainBuildConfig;
pub type TraceComponentRunRootChainBuildCleanReport = ComponentRunRootChainBuildReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootChainBuildCleanScratch {
    build: ComponentRunRootChainBuildScratch,
}

pub struct TraceComponentRunRootChainBuildCleaner {
    config: TraceComponentRunRootChainBuildCleanConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunRootChainBuildMaybeArgs<'a, R> {
    pub runs: &'a [R],
    pub label_count: usize,
    pub no_run: usize,
    pub run_heads: &'a mut Vec<usize>,
    pub run_tails: &'a mut Vec<usize>,
    pub run_next: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootChainBuildMaybeConfig {
    pub root_run_labels: bool,
    pub relabel_bounds: bool,
    pub relabel_chains: bool,
    pub relabel_geom: bool,
    pub relabel_extrema: bool,
    pub post_compact: bool,
    pub build_fast_chains: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootChainBuildMaybeReport {
    pub built: bool,
    pub build: ComponentRunRootChainBuildReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootChainBuildMaybeScratch {
    build: TraceComponentRunRootChainBuildCleanScratch,
}

pub struct TraceComponentRunRootChainBuildMaybeCleaner {
    config: TraceComponentRunRootChainBuildMaybeConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunReadyStateResolveConfig {
    pub relabel_geom: bool,
    pub relabel_extrema: bool,
    pub relabel_chains: bool,
    pub built_fast_chains: bool,
    pub prebuild_geom: bool,
    pub prebuild_chains: bool,
    pub skip_geom_extrema_ready: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceComponentRunReadyStatePrebuild {
    #[default]
    None,
    Geometry,
    Chains,
}

#[derive(Debug)]
pub struct TraceComponentRunReadyStateResolveArgs<'a> {
    pub geom_ready: &'a mut bool,
    pub chains_ready: &'a mut bool,
    pub extrema_ready: &'a mut bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunReadyStateResolveReport {
    pub geom_ready: bool,
    pub chains_ready: bool,
    pub extrema_ready: bool,
    pub prebuild: TraceComponentRunReadyStatePrebuild,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunReadyStateResolveScratch;

pub struct TraceComponentRunReadyStateResolver {
    config: TraceComponentRunReadyStateResolveConfig,
}

pub type TraceComponentRunReadyStateResolveCleanArgs<'a> =
    TraceComponentRunReadyStateResolveArgs<'a>;
pub type TraceComponentRunReadyStateResolveCleanConfig = TraceComponentRunReadyStateResolveConfig;
pub type TraceComponentRunReadyStateResolveCleanReport = TraceComponentRunReadyStateResolveReport;
pub type TraceComponentRunReadyStateResolveCleanScratch = TraceComponentRunReadyStateResolveScratch;

pub struct TraceComponentRunReadyStateResolveCleaner {
    resolver: TraceComponentRunReadyStateResolver,
}

#[derive(Debug)]
pub struct TraceComponentRunReadyStateFinalizeArgs<'a> {
    pub geom_ready: &'a mut bool,
    pub chains_ready: &'a mut bool,
    pub extrema_ready: &'a mut bool,
    pub bounds_ready: &'a mut bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunReadyStateFinalizeConfig {
    pub relabel_geom: bool,
    pub relabel_extrema: bool,
    pub relabel_chains: bool,
    pub built_fast_chains: bool,
    pub prebuild_geom: bool,
    pub prebuild_chains: bool,
    pub skip_geom_extrema_ready: bool,
    pub mark_bounds_ready: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunReadyStateFinalizeReport {
    pub resolve: TraceComponentRunReadyStateResolveReport,
    pub bounds_ready: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunReadyStateFinalizeScratch {
    resolve: TraceComponentRunReadyStateResolveScratch,
}

pub struct TraceComponentRunReadyStateFinalizer {
    config: TraceComponentRunReadyStateFinalizeConfig,
}

pub type TraceComponentRunReadyStateFinalizeCleanArgs<'a> =
    TraceComponentRunReadyStateFinalizeArgs<'a>;
pub type TraceComponentRunReadyStateFinalizeCleanConfig = TraceComponentRunReadyStateFinalizeConfig;
pub type TraceComponentRunReadyStateFinalizeCleanReport = TraceComponentRunReadyStateFinalizeReport;
pub type TraceComponentRunReadyStateFinalizeCleanScratch =
    TraceComponentRunReadyStateFinalizeScratch;

pub struct TraceComponentRunReadyStateFinalizeCleaner {
    finalizer: TraceComponentRunReadyStateFinalizer,
}

pub type TraceComponentRunRootChainAppendCleanArgs<'a> = ComponentRunRootChainAppendArgs<'a>;
pub type TraceComponentRunRootChainAppendCleanConfig = ComponentRunRootChainAppendConfig;
pub type TraceComponentRunRootChainAppendCleanReport = ComponentRunRootChainAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootChainAppendCleanScratch {
    append: ComponentRunRootChainAppendScratch,
}

pub struct TraceComponentRunRootChainAppendCleaner {
    config: TraceComponentRunRootChainAppendCleanConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootScanSpan {
    pub root: u32,
    pub y: u16,
    pub x0: u16,
    pub x1: u16,
    pub include_hull: bool,
}

impl TraceComponentRunRootScanSpan {
    #[inline]
    pub fn new(root: usize, y: usize, x0: usize, x1: usize, include_hull: bool) -> Self {
        Self {
            root: root as u32,
            y: y as u16,
            x0: x0 as u16,
            x1: x1 as u16,
            include_hull,
        }
    }

    #[inline]
    pub fn root(self) -> usize {
        self.root as usize
    }

    #[inline]
    pub fn y(self) -> usize {
        self.y as usize
    }

    #[inline]
    pub fn x0(self) -> usize {
        self.x0 as usize
    }

    #[inline]
    pub fn x1(self) -> usize {
        self.x1 as usize
    }

    #[inline]
    pub fn set_root(&mut self, root: usize) {
        self.root = root as u32;
    }
}

#[derive(Debug)]
pub struct TraceComponentRunRootScanArgs<'a, R> {
    pub runs: &'a mut [R],
    pub parent: &'a [usize],
    pub label_count: usize,
    pub no_run: usize,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub run_next: &'a mut [usize],
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
    pub spans: &'a mut Vec<TraceComponentRunRootScanSpan>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootScanConfig {
    pub run_labels_rooted: bool,
    pub parent_labels_compressed: bool,
    pub normalize_run_label: bool,
    pub chain_runs: bool,
    pub onepass_geom: bool,
    pub scan_runs_only: bool,
    pub firstpass_extrema: bool,
    pub onepass_include_hull: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootScanReport {
    pub run_count: usize,
    pub skipped_root_count: usize,
    pub chained_count: usize,
    pub packed_count: usize,
    pub span_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootScanScratch {
    resolve: TraceComponentRunRootResolveScratch,
    chain_append: TraceComponentRunRootChainAppendCleanScratch,
    packed_append: TraceComponentRunPackedAppendCleanScratch,
}

pub struct TraceComponentRunRootScanner {
    config: TraceComponentRunRootScanConfig,
}

pub type TraceComponentRunRootScanCleanArgs<'a, R> = TraceComponentRunRootScanArgs<'a, R>;
pub type TraceComponentRunRootScanCleanConfig = TraceComponentRunRootScanConfig;
pub type TraceComponentRunRootScanCleanReport = TraceComponentRunRootScanReport;
pub type TraceComponentRunRootScanCleanScratch = TraceComponentRunRootScanScratch;

pub struct TraceComponentRunRootScanCleaner {
    scanner: TraceComponentRunRootScanner,
}

#[derive(Debug)]
pub struct TraceComponentRunRootBoundsScanArgs<'a, R> {
    pub runs: &'a mut [R],
    pub parent: &'a [usize],
    pub label_count: usize,
    pub no_run: usize,
    pub active_roots: &'a mut [u8],
    pub touched_roots: &'a mut Vec<usize>,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub run_next: &'a mut [usize],
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
    pub new_roots: &'a mut Vec<usize>,
    pub spans: &'a mut Vec<TraceComponentRunRootScanSpan>,
}

pub type TraceComponentRunRootBoundsScanConfig = TraceComponentRunRootScanConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootBoundsScanReport {
    pub run_count: usize,
    pub skipped_root_count: usize,
    pub new_root_count: usize,
    pub chained_count: usize,
    pub packed_count: usize,
    pub span_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootBoundsScanScratch {
    resolve: TraceComponentRunRootResolveScratch,
    bounds_append: TraceComponentRunRootBoundsAppendCleanScratch,
    chain_append: TraceComponentRunRootChainAppendCleanScratch,
    packed_append: TraceComponentRunPackedAppendCleanScratch,
}

pub struct TraceComponentRunRootBoundsScanner {
    config: TraceComponentRunRootBoundsScanConfig,
}

pub type TraceComponentRunRootBoundsScanCleanArgs<'a, R> =
    TraceComponentRunRootBoundsScanArgs<'a, R>;
pub type TraceComponentRunRootBoundsScanCleanConfig = TraceComponentRunRootBoundsScanConfig;
pub type TraceComponentRunRootBoundsScanCleanReport = TraceComponentRunRootBoundsScanReport;
pub type TraceComponentRunRootBoundsScanCleanScratch = TraceComponentRunRootBoundsScanScratch;

pub struct TraceComponentRunRootBoundsScanCleaner {
    scanner: TraceComponentRunRootBoundsScanner,
}

#[derive(Debug)]
pub struct TraceComponentRootRunSpanChainAppendArgs<'a> {
    pub root_runs: &'a [ComponentRootRunSpan],
    pub run_index_offset: usize,
    pub no_run: usize,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub run_next: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRootRunSpanChainAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRootRunSpanChainAppendReport {
    pub run_count: usize,
    pub appended_count: usize,
    pub skipped_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRootRunSpanChainAppendScratch {
    append: ComponentRunRootChainAppendScratch,
}

pub struct TraceComponentRootRunSpanChainAppender {
    config: TraceComponentRootRunSpanChainAppendConfig,
}

pub type TraceComponentRootRunSpanChainAppendCleanArgs<'a> =
    TraceComponentRootRunSpanChainAppendArgs<'a>;
pub type TraceComponentRootRunSpanChainAppendCleanConfig =
    TraceComponentRootRunSpanChainAppendConfig;
pub type TraceComponentRootRunSpanChainAppendCleanReport =
    TraceComponentRootRunSpanChainAppendReport;
pub type TraceComponentRootRunSpanChainAppendCleanScratch =
    TraceComponentRootRunSpanChainAppendScratch;

pub struct TraceComponentRootRunSpanChainAppendCleaner {
    appender: TraceComponentRootRunSpanChainAppender,
}

#[derive(Debug)]
pub struct ComponentRunPackedAppendArgs<'a, R> {
    pub run: R,
    pub label: usize,
    pub dst: &'a mut Vec<PackedComponentRun>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPackedAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPackedAppendReport {
    pub appended: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunPackedAppendScratch;

pub struct ComponentRunPackedAppender {
    config: ComponentRunPackedAppendConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunPackedBufferPrepareArgs<'a> {
    pub target_run_count: usize,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedBufferPrepareConfig {
    pub reserve_for_target: bool,
    pub clear_when_not_reserving: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedBufferPrepareReport {
    pub target_run_count: usize,
    pub cleared: bool,
    pub reserved: bool,
    pub capacity_after: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedBufferPrepareScratch;

pub struct TraceComponentRunPackedBufferPreparer {
    config: TraceComponentRunPackedBufferPrepareConfig,
}

pub type TraceComponentRunPackedBufferPrepareCleanArgs<'a> =
    TraceComponentRunPackedBufferPrepareArgs<'a>;
pub type TraceComponentRunPackedBufferPrepareCleanConfig =
    TraceComponentRunPackedBufferPrepareConfig;
pub type TraceComponentRunPackedBufferPrepareCleanReport =
    TraceComponentRunPackedBufferPrepareReport;
pub type TraceComponentRunPackedBufferPrepareCleanScratch =
    TraceComponentRunPackedBufferPrepareScratch;

pub struct TraceComponentRunPackedBufferPrepareCleaner {
    preparer: TraceComponentRunPackedBufferPreparer,
}

#[derive(Debug)]
pub struct TraceComponentRunPackedWorkspacePrepareArgs<'a> {
    pub parent: &'a [usize],
    pub pixels: &'a [usize],
    pub touched_roots: &'a mut Vec<usize>,
    pub target_run_count: usize,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedWorkspacePrepareConfig {
    pub refresh_touched_roots: bool,
    pub refresh_build_from_bounds: bool,
    pub refresh_reuse_existing: bool,
    pub reserve_for_target: bool,
    pub clear_when_not_reserving: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedWorkspacePrepareReport {
    pub touched_roots: Option<ComponentTouchedRootListRefreshReport>,
    pub packed: TraceComponentRunPackedBufferPrepareReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedWorkspacePrepareScratch {
    touched_roots: ComponentTouchedRootListRefreshScratch,
    packed: TraceComponentRunPackedBufferPrepareScratch,
}

pub struct TraceComponentRunPackedWorkspacePreparer {
    config: TraceComponentRunPackedWorkspacePrepareConfig,
}

pub type TraceComponentRunPackedWorkspacePrepareCleanArgs<'a> =
    TraceComponentRunPackedWorkspacePrepareArgs<'a>;
pub type TraceComponentRunPackedWorkspacePrepareCleanConfig =
    TraceComponentRunPackedWorkspacePrepareConfig;
pub type TraceComponentRunPackedWorkspacePrepareCleanReport =
    TraceComponentRunPackedWorkspacePrepareReport;
pub type TraceComponentRunPackedWorkspacePrepareCleanScratch =
    TraceComponentRunPackedWorkspacePrepareScratch;

pub struct TraceComponentRunPackedWorkspacePrepareCleaner {
    preparer: TraceComponentRunPackedWorkspacePreparer,
}

#[derive(Debug)]
pub struct TraceFullLabelFallbackWorkspacePrepareArgs<'a> {
    pub post_compact: bool,
    pub inline_fused_runs: bool,
    pub trace_use_post_compact_runs: bool,
    pub frame_width: usize,
    pub frame_height: usize,
    pub run_count: usize,
    pub parent: &'a [usize],
    pub pixels: &'a [usize],
    pub touched_roots: &'a mut Vec<usize>,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

pub type TraceFullLabelFallbackWorkspacePrepareCleanArgs<'a> =
    TraceFullLabelFallbackWorkspacePrepareArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceFullLabelFallbackWorkspacePrepareConfig;

pub type TraceFullLabelFallbackWorkspacePrepareCleanConfig =
    TraceFullLabelFallbackWorkspacePrepareConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceFullLabelFallbackWorkspacePrepareReport {
    pub refreshed_touched_roots: bool,
    pub inline_fused_runs: bool,
    pub packed: TraceComponentRunPackedBufferPrepareReport,
}

pub type TraceFullLabelFallbackWorkspacePrepareCleanReport =
    TraceFullLabelFallbackWorkspacePrepareReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFullLabelFallbackWorkspacePrepareScratch {
    workspace: TraceComponentRunPackedWorkspacePrepareScratch,
}

pub type TraceFullLabelFallbackWorkspacePrepareCleanScratch =
    TraceFullLabelFallbackWorkspacePrepareScratch;

pub struct TraceFullLabelFallbackWorkspacePreparer {
    config: TraceFullLabelFallbackWorkspacePrepareConfig,
}

pub struct TraceFullLabelFallbackWorkspacePrepareCleaner {
    preparer: TraceFullLabelFallbackWorkspacePreparer,
}

#[derive(Debug)]
pub struct TraceComponentRunWorkspaceDrainArgs<'a> {
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
    pub touched_roots: &'a mut Vec<usize>,
    pub root_run_heads: &'a mut Vec<usize>,
    pub root_run_tails: &'a mut Vec<usize>,
    pub root_run_next: &'a mut Vec<usize>,
}

pub type TraceComponentRunWorkspaceDrainCleanArgs<'a> = TraceComponentRunWorkspaceDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunWorkspaceDrainConfig;

pub type TraceComponentRunWorkspaceDrainCleanConfig = TraceComponentRunWorkspaceDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunWorkspaceDrainReport {
    pub packed_runs: Vec<PackedComponentRun>,
    pub touched_roots: Vec<usize>,
    pub root_run_heads: Vec<usize>,
    pub root_run_tails: Vec<usize>,
    pub root_run_next: Vec<usize>,
}

pub type TraceComponentRunWorkspaceDrainCleanReport = TraceComponentRunWorkspaceDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunWorkspaceDrainScratch;

pub type TraceComponentRunWorkspaceDrainCleanScratch = TraceComponentRunWorkspaceDrainScratch;

pub struct TraceComponentRunWorkspaceDrainer {
    config: TraceComponentRunWorkspaceDrainConfig,
}

pub struct TraceComponentRunWorkspaceDrainCleaner {
    drainer: TraceComponentRunWorkspaceDrainer,
}

pub type TraceComponentRunPackedAppendCleanArgs<'a, R> = ComponentRunPackedAppendArgs<'a, R>;
pub type TraceComponentRunPackedAppendCleanConfig = ComponentRunPackedAppendConfig;
pub type TraceComponentRunPackedAppendCleanReport = ComponentRunPackedAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPackedAppendCleanScratch {
    append: ComponentRunPackedAppendScratch,
}

pub struct TraceComponentRunPackedAppendCleaner {
    config: TraceComponentRunPackedAppendCleanConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunPostCompactArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPostCompactConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPostCompactReport {
    pub run_count: usize,
    pub label_count: usize,
    pub touched_root_count: usize,
    pub packed_run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPostCompactScratch {
    bounds_prepare: ComponentBoundsPrepareScratch,
    relabel_bounds: TraceComponentRunRelabelBoundsSpanCleanScratch,
    packed_append: TraceComponentRunPackedAppendCleanScratch,
}

pub struct TraceComponentRunPostCompacter {
    config: TraceComponentRunPostCompactConfig,
}

pub type TraceComponentRunPostCompactCleanArgs<'a, R> = TraceComponentRunPostCompactArgs<'a, R>;
pub type TraceComponentRunPostCompactCleanConfig = TraceComponentRunPostCompactConfig;
pub type TraceComponentRunPostCompactCleanReport = TraceComponentRunPostCompactReport;
pub type TraceComponentRunPostCompactCleanScratch = TraceComponentRunPostCompactScratch;

pub struct TraceComponentRunPostCompactCleaner {
    compacter: TraceComponentRunPostCompacter,
}

#[derive(Debug)]
pub struct TraceComponentRunPostCompactMaybeArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPostCompactMaybeConfig {
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPostCompactMaybeReport {
    pub compacted: bool,
    pub compact: Option<TraceComponentRunPostCompactReport>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunPostCompactMaybeScratch {
    compact: TraceComponentRunPostCompactScratch,
}

pub struct TraceComponentRunPostCompactMaybe {
    config: TraceComponentRunPostCompactMaybeConfig,
}

pub type TraceComponentRunPostCompactMaybeCleanArgs<'a, R> =
    TraceComponentRunPostCompactMaybeArgs<'a, R>;
pub type TraceComponentRunPostCompactMaybeCleanConfig = TraceComponentRunPostCompactMaybeConfig;
pub type TraceComponentRunPostCompactMaybeCleanReport = TraceComponentRunPostCompactMaybeReport;
pub type TraceComponentRunPostCompactMaybeCleanScratch = TraceComponentRunPostCompactMaybeScratch;

pub struct TraceComponentRunPostCompactMaybeCleaner {
    maybe: TraceComponentRunPostCompactMaybe,
}

#[derive(Debug)]
pub struct ComponentRunRootBoundsAppendArgs<'a, R> {
    pub root: usize,
    pub run: R,
    pub active_roots: &'a mut [u8],
    pub touched_roots: &'a mut Vec<usize>,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootBoundsAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootBoundsAppendReport {
    pub appended: bool,
    pub new_root: bool,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootBoundsAppendScratch;

pub struct ComponentRunRootBoundsAppender {
    config: ComponentRunRootBoundsAppendConfig,
}

pub type TraceComponentRunRootBoundsAppendCleanArgs<'a, R> =
    ComponentRunRootBoundsAppendArgs<'a, R>;
pub type TraceComponentRunRootBoundsAppendCleanConfig = ComponentRunRootBoundsAppendConfig;
pub type TraceComponentRunRootBoundsAppendCleanReport = ComponentRunRootBoundsAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootBoundsAppendCleanScratch {
    append: ComponentRunRootBoundsAppendScratch,
}

pub struct TraceComponentRunRootBoundsAppendCleaner {
    config: TraceComponentRunRootBoundsAppendCleanConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryFrameRelabelBoundsRunCollectArgs<'a, R> {
    pub runs: &'a mut [R],
    pub parent: &'a mut [usize],
    pub labels_compressed: bool,
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryFrameRelabelBoundsRunCollectConfig;

pub type ComponentRunEntryFrameRelabelBoundsRunCollectReport =
    ComponentRunEntryRelabelBoundsRunCollectReport;

pub type ComponentRunEntryFrameRelabelBoundsRunCollectScratch =
    ComponentRunEntryRelabelBoundsRunCollectScratch;

pub struct ComponentRunEntryFrameRelabelBoundsRunCollector {
    config: ComponentRunEntryFrameRelabelBoundsRunCollectConfig,
}

#[derive(Debug)]
pub struct TraceComponentRunFrameRelabelBoundsRunCollectArgs<'a, R> {
    pub runs: &'a mut [R],
    pub parent: &'a mut [usize],
    pub labels_compressed: bool,
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

pub type TraceComponentRunFrameRelabelBoundsRunCollectConfig =
    ComponentRunEntryFrameRelabelBoundsRunCollectConfig;
pub type TraceComponentRunFrameRelabelBoundsRunCollectReport =
    ComponentRunEntryFrameRelabelBoundsRunCollectReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunFrameRelabelBoundsRunCollectScratch {
    pub root_runs: Vec<ComponentRootRunSpan>,
}

pub struct TraceComponentRunFrameRelabelBoundsRunCollector {
    config: TraceComponentRunFrameRelabelBoundsRunCollectConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryWindowRowLabelArgs<'a, R, W> {
    pub runs: &'a mut [R],
    pub row_offsets: &'a [usize],
    pub y: usize,
    pub y_start: usize,
    pub previous_runs: &'a mut Vec<W>,
    pub current_runs: &'a mut Vec<W>,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

pub type ComponentRunEntryWindowRowLabelConfig = ComponentRunBufferedRowLabelConfig;
pub type ComponentRunEntryWindowRowLabelReport = ComponentRunOnlineLabelReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryWindowRowLabelScratch {
    runs: Vec<ComponentRunSpan>,
    previous: Vec<ComponentRunSpan>,
    current: Vec<ComponentRunSpan>,
    online: ComponentRunOnlineLabelScratch,
}

pub struct ComponentRunEntryWindowRowLabeler {
    config: ComponentRunEntryWindowRowLabelConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryInPlaceRowLabelArgs<'a, R> {
    pub runs: &'a mut [R],
    pub row_offsets: &'a [usize],
    pub y: usize,
    pub y_start: usize,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Debug)]
pub struct ComponentRunEntryInPlaceRowLabelRangeArgs<'a, R> {
    pub runs: &'a mut [R],
    pub row_start: usize,
    pub row_end: usize,
    pub prev_row_start: usize,
    pub prev_row_end: usize,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

pub type ComponentRunEntryInPlaceRowLabelConfig = ComponentRunBufferedRowLabelConfig;
pub type ComponentRunEntryInPlaceRowLabelReport = ComponentRunOnlineLabelReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryInPlaceRowLabelScratch {
    runs: Vec<ComponentRunSpan>,
    previous: Vec<ComponentRunSpan>,
    label: ComponentRunOnlineLabelScratch,
}

pub struct ComponentRunEntryInPlaceRowLabeler {
    config: ComponentRunEntryInPlaceRowLabelConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntrySplitBoundaryMergeArgs<'a, R> {
    pub split_y: usize,
    pub current_label_offset: usize,
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub parent: &'a mut [usize],
    pub x0: Option<&'a mut [usize]>,
    pub y0: Option<&'a mut [usize]>,
    pub x1: Option<&'a mut [usize]>,
    pub y1: Option<&'a mut [usize]>,
    pub pixels: Option<&'a mut [usize]>,
}

pub type ComponentRunEntrySplitBoundaryMergeConfig = ComponentRunSplitBoundaryMergeConfig;
pub type ComponentRunEntrySplitBoundaryMergeReport = ComponentRunSplitBoundaryMergeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntrySplitBoundaryMergeScratch {
    runs: Vec<ComponentRunSpan>,
    merge: ComponentRunSplitBoundaryMergeScratch,
}

pub struct ComponentRunEntrySplitBoundaryMerger {
    config: ComponentRunEntrySplitBoundaryMergeConfig,
}

pub type TraceComponentRunSplitBoundaryMergeArgs<'a, R> =
    ComponentRunEntrySplitBoundaryMergeArgs<'a, R>;
pub type TraceComponentRunSplitBoundaryMergeConfig = ComponentRunEntrySplitBoundaryMergeConfig;
pub type TraceComponentRunSplitBoundaryMergeReport = ComponentRunEntrySplitBoundaryMergeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunSplitBoundaryMergeScratch {
    merge: ComponentRunEntrySplitBoundaryMergeScratch,
}

pub struct TraceComponentRunSplitBoundaryMerger {
    config: TraceComponentRunSplitBoundaryMergeConfig,
}

pub type TraceComponentRunSplitBoundaryMergeCleanArgs<'a, R> =
    TraceComponentRunSplitBoundaryMergeArgs<'a, R>;
pub type TraceComponentRunSplitBoundaryMergeCleanConfig = TraceComponentRunSplitBoundaryMergeConfig;
pub type TraceComponentRunSplitBoundaryMergeCleanReport = TraceComponentRunSplitBoundaryMergeReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunSplitBoundaryMergeCleanScratch {
    merge: TraceComponentRunSplitBoundaryMergeScratch,
}

pub struct TraceComponentRunSplitBoundaryMergeCleaner {
    config: TraceComponentRunSplitBoundaryMergeCleanConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryBoundsCollectArgs<'a, R> {
    pub runs: &'a mut [R],
    pub parent: &'a [usize],
    pub label_count: usize,
}

pub type ComponentRunEntryBoundsCollectConfig = ComponentRunBoundsCollectConfig;
pub type ComponentRunEntryBoundsCollectReport = ComponentRunBoundsCollectReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBoundsCollectScratch {
    pub bounds: Vec<ComponentRunRootBounds>,
    seen_slot: Vec<usize>,
}

pub struct ComponentRunEntryBoundsCollector {
    config: ComponentRunEntryBoundsCollectConfig,
}

pub type TraceComponentRunBoundsCollectArgs<'a, R> = ComponentRunEntryBoundsCollectArgs<'a, R>;
pub type TraceComponentRunBoundsCollectConfig = ComponentRunEntryBoundsCollectConfig;
pub type TraceComponentRunBoundsCollectReport = ComponentRunEntryBoundsCollectReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunBoundsCollectScratch {
    pub bounds: Vec<ComponentRunRootBounds>,
    collect: ComponentRunEntryBoundsCollectScratch,
}

pub struct TraceComponentRunBoundsCollector {
    config: TraceComponentRunBoundsCollectConfig,
}

pub type TraceComponentRunBoundsCollectCleanArgs<'a, R> = TraceComponentRunBoundsCollectArgs<'a, R>;
pub type TraceComponentRunBoundsCollectCleanConfig = TraceComponentRunBoundsCollectConfig;
pub type TraceComponentRunBoundsCollectCleanReport = TraceComponentRunBoundsCollectReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunBoundsCollectCleanScratch {
    collect: TraceComponentRunBoundsCollectScratch,
}

pub struct TraceComponentRunBoundsCollectCleaner {
    config: TraceComponentRunBoundsCollectCleanConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryBorderTouchMarkArgs<'a, R> {
    pub runs: &'a mut [R],
    pub parent: &'a mut [usize],
    pub active: &'a mut [u8],
    pub width: usize,
    pub height: usize,
}

pub type ComponentRunEntryBorderTouchMarkConfig = ComponentRunBorderTouchMarkConfig;
pub type ComponentRunEntryBorderTouchMarkReport = ComponentRunBorderTouchMarkReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBorderTouchMarkScratch;

pub struct ComponentRunEntryBorderTouchMarker {
    config: ComponentRunEntryBorderTouchMarkConfig,
}

pub type TraceComponentRunBorderTouchMarkArgs<'a, R> = ComponentRunEntryBorderTouchMarkArgs<'a, R>;
pub type TraceComponentRunBorderTouchMarkConfig = ComponentRunEntryBorderTouchMarkConfig;
pub type TraceComponentRunBorderTouchMarkReport = ComponentRunEntryBorderTouchMarkReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunBorderTouchMarkScratch {
    mark: ComponentRunEntryBorderTouchMarkScratch,
}

pub struct TraceComponentRunBorderTouchMarker {
    config: TraceComponentRunBorderTouchMarkConfig,
}

pub type TraceComponentRunBorderTouchMarkCleanArgs<'a, R> =
    TraceComponentRunBorderTouchMarkArgs<'a, R>;
pub type TraceComponentRunBorderTouchMarkCleanConfig = TraceComponentRunBorderTouchMarkConfig;
pub type TraceComponentRunBorderTouchMarkCleanReport = TraceComponentRunBorderTouchMarkReport;
pub type TraceComponentRunBorderTouchMarkCleanScratch = TraceComponentRunBorderTouchMarkScratch;

pub struct TraceComponentRunBorderTouchMarkCleaner {
    marker: TraceComponentRunBorderTouchMarker,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSplitBoundaryMergeConfig {
    pub merge_bounds: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBorderTouchMarkConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundsCollectConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSupportBitMarkConfig;

pub type ComponentRunEntrySupportBitsMarkConfig = ComponentRunSupportBitMarkConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSplitBoundaryMergeReport {
    pub current_run_count: usize,
    pub previous_scan_count: usize,
    pub union_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBorderTouchMarkReport {
    pub run_count: usize,
    pub touched_run_count: usize,
    pub touched_label_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundsCollectReport {
    pub run_count: usize,
    pub root_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSupportBitMarkReport {
    pub bits: u8,
    pub touched_side_count: u32,
    pub touched_corner_count: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntrySupportBitsMarkReport {
    pub run_count: usize,
    pub active_root_count: usize,
    pub marked_run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRootBounds {
    pub root: usize,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSplitBoundaryMergeScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBorderTouchMarkScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundsCollectScratch {
    pub bounds: Vec<ComponentRunRootBounds>,
    seen_slot: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunSupportBitMarkScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntrySupportBitsMarkScratch;

#[derive(Debug)]
pub struct ComponentRunRelabelBoundsArgs<'a> {
    pub runs: &'a mut [ComponentRunSpan],
    pub label_offset: usize,
    pub parent: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut [usize],
    pub y0: &'a mut [usize],
    pub x1: &'a mut [usize],
    pub y1: &'a mut [usize],
    pub pixels: &'a mut [usize],
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentBoundsMergeArgs<'a> {
    pub src_touched_roots: &'a [usize],
    pub src_x0: &'a [usize],
    pub src_y0: &'a [usize],
    pub src_x1: &'a [usize],
    pub src_y1: &'a [usize],
    pub src_pixels: &'a [usize],
    pub dst_x0: &'a mut [usize],
    pub dst_y0: &'a mut [usize],
    pub dst_x1: &'a mut [usize],
    pub dst_y1: &'a mut [usize],
    pub dst_pixels: &'a mut [usize],
    pub dst_touched_roots: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentBoundsFilteredMergeArgs<'a> {
    pub src_touched_roots: &'a [usize],
    pub src_root_limit: usize,
    pub src_x0: &'a [usize],
    pub src_y0: &'a [usize],
    pub src_x1: &'a [usize],
    pub src_y1: &'a [usize],
    pub src_pixels: &'a [usize],
    pub dst_x0: &'a mut [usize],
    pub dst_y0: &'a mut [usize],
    pub dst_x1: &'a mut [usize],
    pub dst_y1: &'a mut [usize],
    pub dst_pixels: &'a mut [usize],
    pub dst_touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentBoundsPrepareMode {
    Full { width: usize, height: usize },
    Zeroed,
    LazyResetTouched,
}

#[derive(Debug)]
pub struct ComponentBoundsPrepareArgs<'a> {
    pub label_count: usize,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Debug)]
pub struct ComponentBoundsEnsureArgs<'a> {
    pub label_count: usize,
    pub width: usize,
    pub height: usize,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsPrepareConfig {
    pub clear_touched_roots: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsEnsureConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsPrepareReport {
    pub label_count: usize,
    pub reset_touched_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsEnsureReport {
    pub label_count: usize,
    pub extended: bool,
    pub previous_len: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelBoundsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsMergeConfig;

pub type ComponentBoundsFilteredMergeConfig = ComponentBoundsMergeConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelBoundsReport {
    pub run_count: usize,
    pub touched_root_count: usize,
    pub pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsMergeReport {
    pub merged_root_count: usize,
    pub new_root_count: usize,
    pub pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsFilteredMergeReport {
    pub considered_root_count: usize,
    pub filtered_root_count: usize,
    pub merged_root_count: usize,
    pub new_root_count: usize,
    pub pixels: usize,
    pub touched_start: usize,
    pub touched_end: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunRelabelBoundsScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsMergeScratch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsFilteredMergeScratch {
    pub merge_roots: Vec<usize>,
    pub merge: ComponentBoundsMergeScratch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunOnlineLabelConfig {
    pub merge_gap: u32,
    pub reuse_identical_previous_row: bool,
    pub resolve_first_previous_label: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunOnlineLabelReport {
    pub run_count: usize,
    pub previous_run_count: usize,
    pub new_label_count: usize,
    pub union_count: usize,
    pub find_count: usize,
    pub previous_advance_count: usize,
    pub previous_scan_count: usize,
    pub overlap_count: usize,
    pub same_candidate_row: bool,
    pub same_hit_row: bool,
    pub same_hit_run_count: usize,
    pub bound_update_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunOnlineLabelProfile {
    pub rows: usize,
    pub empty_rows: usize,
    pub row_runs: usize,
    pub prev_runs: usize,
    pub same_candidate_rows: usize,
    pub same_hit_rows: usize,
    pub same_hit_runs: usize,
    pub prev_advances: usize,
    pub prev_scans: usize,
    pub overlap_hits: usize,
    pub union_calls: usize,
    pub find_calls: usize,
    pub new_labels: usize,
    pub bound_updates: usize,
}

impl ComponentRunOnlineLabelProfile {
    pub fn observe_row(&mut self, report: ComponentRunOnlineLabelReport) {
        self.rows = self.rows.saturating_add(1);
        self.row_runs = self.row_runs.saturating_add(report.run_count);
        self.prev_runs = self.prev_runs.saturating_add(report.previous_run_count);
        if report.run_count == 0 {
            self.empty_rows = self.empty_rows.saturating_add(1);
        }
        if report.same_candidate_row {
            self.same_candidate_rows = self.same_candidate_rows.saturating_add(1);
        }
        if report.same_hit_row {
            self.same_hit_rows = self.same_hit_rows.saturating_add(1);
            self.same_hit_runs = self.same_hit_runs.saturating_add(report.same_hit_run_count);
        }
        self.prev_advances = self
            .prev_advances
            .saturating_add(report.previous_advance_count);
        self.prev_scans = self.prev_scans.saturating_add(report.previous_scan_count);
        self.overlap_hits = self.overlap_hits.saturating_add(report.overlap_count);
        self.union_calls = self.union_calls.saturating_add(report.union_count);
        self.find_calls = self.find_calls.saturating_add(report.find_count);
        self.new_labels = self.new_labels.saturating_add(report.new_label_count);
        self.bound_updates = self.bound_updates.saturating_add(report.bound_update_count);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunOnlineLabelScratch {
    pub current_row_runs: Vec<ComponentRunSpan>,
}

pub struct ComponentRunOnlineLabeler {
    config: ComponentRunOnlineLabelConfig,
}

pub struct ComponentRunOnlineBoundsLabeler {
    config: ComponentRunOnlineLabelConfig,
}

pub struct ComponentRunOnlineFreshLabeler {
    config: ComponentRunOnlineLabelConfig,
}

pub struct ComponentRunOnlineFreshBoundsLabeler {
    config: ComponentRunOnlineLabelConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBufferedRowLabelConfig {
    pub mode: ComponentRunBufferedRowLabelMode,
    pub online: ComponentRunOnlineLabelConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComponentRunBufferedRowLabelMode {
    #[default]
    Reuse,
    ReuseBounds,
    Fresh,
    FreshBounds,
}

pub struct ComponentRunBufferedRowLabeler {
    config: ComponentRunBufferedRowLabelConfig,
}

pub struct ComponentRunWindowRowLabeler {
    config: ComponentRunBufferedRowLabelConfig,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInPlaceRowLabelScratch {
    current_runs: Vec<ComponentRunSpan>,
    previous_runs: Vec<ComponentRunSpan>,
    online: ComponentRunOnlineLabelScratch,
}

pub struct ComponentRunInPlaceRowLabeler {
    config: ComponentRunBufferedRowLabelConfig,
}

pub struct ComponentRunSplitBoundaryMerger {
    config: ComponentRunSplitBoundaryMergeConfig,
}

pub struct ComponentRunBorderTouchMarker {
    config: ComponentRunBorderTouchMarkConfig,
}

pub type ComponentRunBorderTouchMarkCleanArgs<'a> = ComponentRunBorderTouchMarkArgs<'a>;
pub type ComponentRunBorderTouchMarkCleanConfig = ComponentRunBorderTouchMarkConfig;
pub type ComponentRunBorderTouchMarkCleanReport = ComponentRunBorderTouchMarkReport;
pub type ComponentRunBorderTouchMarkCleanScratch = ComponentRunBorderTouchMarkScratch;

pub struct ComponentRunBorderTouchMarkCleaner {
    marker: ComponentRunBorderTouchMarker,
}

pub struct ComponentRunBoundsCollector {
    config: ComponentRunBoundsCollectConfig,
}

pub struct ComponentRunSupportBitMarker {
    config: ComponentRunSupportBitMarkConfig,
}

pub struct ComponentRunEntrySupportBitMarker {
    config: ComponentRunSupportBitMarkConfig,
}

pub struct ComponentRunEntrySupportBitsMarker {
    config: ComponentRunEntrySupportBitsMarkConfig,
}

pub type TraceComponentRunSupportBitMarkArgs<Run, Roi> =
    ComponentRunEntrySupportBitMarkArgs<Run, Roi>;
pub type TraceComponentRunSupportBitMarkConfig = ComponentRunSupportBitMarkConfig;
pub type TraceComponentRunSupportBitMarkReport = ComponentRunSupportBitMarkReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunSupportBitMarkScratch {
    mark: ComponentRunSupportBitMarkScratch,
}

pub struct TraceComponentRunSupportBitMarker {
    config: TraceComponentRunSupportBitMarkConfig,
}

pub type TraceComponentRunSupportBitMarkCleanArgs<Run, Roi> =
    TraceComponentRunSupportBitMarkArgs<Run, Roi>;
pub type TraceComponentRunSupportBitMarkCleanConfig = TraceComponentRunSupportBitMarkConfig;
pub type TraceComponentRunSupportBitMarkCleanReport = TraceComponentRunSupportBitMarkReport;
pub type TraceComponentRunSupportBitMarkCleanScratch = TraceComponentRunSupportBitMarkScratch;

pub struct TraceComponentRunSupportBitMarkCleaner {
    marker: TraceComponentRunSupportBitMarker,
}

pub type TraceComponentRunSupportBitsMarkArgs<'a, Run> =
    ComponentRunEntrySupportBitsMarkArgs<'a, Run>;
pub type TraceComponentRunSupportBitsMarkConfig = ComponentRunEntrySupportBitsMarkConfig;
pub type TraceComponentRunSupportBitsMarkReport = ComponentRunEntrySupportBitsMarkReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunSupportBitsMarkScratch {
    mark: ComponentRunEntrySupportBitsMarkScratch,
}

pub struct TraceComponentRunSupportBitsMarker {
    config: TraceComponentRunSupportBitsMarkConfig,
}

pub type TraceComponentRunSupportBitsMarkCleanArgs<'a, Run> =
    TraceComponentRunSupportBitsMarkArgs<'a, Run>;
pub type TraceComponentRunSupportBitsMarkCleanConfig = TraceComponentRunSupportBitsMarkConfig;
pub type TraceComponentRunSupportBitsMarkCleanReport = TraceComponentRunSupportBitsMarkReport;
pub type TraceComponentRunSupportBitsMarkCleanScratch = TraceComponentRunSupportBitsMarkScratch;

pub struct TraceComponentRunSupportBitsMarkCleaner {
    marker: TraceComponentRunSupportBitsMarker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRowRunOnlineBoundsAppendConfig {
    pub merge_gap: usize,
    pub touching_merges: bool,
}

impl ComponentRowRunOnlineBoundsAppendConfig {
    fn previous_is_before(self, previous_x1: usize, x0: usize) -> bool {
        let previous_x1 = previous_x1.saturating_add(self.merge_gap);
        if self.touching_merges {
            previous_x1 < x0
        } else {
            previous_x1 <= x0
        }
    }

    fn previous_can_overlap(self, previous_x0: usize, x1: usize) -> bool {
        let x1 = x1.saturating_add(self.merge_gap);
        if self.touching_merges {
            previous_x0 <= x1
        } else {
            previous_x0 < x1
        }
    }

    fn overlaps(self, previous_x0: usize, previous_x1: usize, x0: usize, x1: usize) -> bool {
        let previous_x1 = previous_x1.saturating_add(self.merge_gap);
        let x1 = x1.saturating_add(self.merge_gap);
        if self.touching_merges {
            previous_x1 >= x0 && x1 >= previous_x0
        } else {
            previous_x1 > x0 && x1 > previous_x0
        }
    }
}

impl Default for ComponentRowRunOnlineBoundsAppendConfig {
    fn default() -> Self {
        Self {
            merge_gap: 0,
            touching_merges: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRowRunOnlineBoundsAppendReport {
    pub appended: bool,
    pub label: usize,
    pub root: usize,
    pub previous_scan_count: usize,
    pub union_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentLabelUnion {
    pub keep: usize,
    pub drop: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunLabelRunEvent {
    pub run_index: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub label: usize,
    pub root: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunLabelUnionEvent {
    pub run_index: usize,
    pub previous_run_index: usize,
    pub current_label: usize,
    pub previous_label: usize,
    pub keep: usize,
    pub drop: usize,
}

pub trait ComponentRunLabelEventSink {
    fn run(&mut self, _event: ComponentRunLabelRunEvent) {}
    fn union(&mut self, _event: ComponentRunLabelUnionEvent) {}
}

impl ComponentRunLabelEventSink for () {}

impl<RunFn, UnionFn> ComponentRunLabelEventSink for (RunFn, UnionFn)
where
    RunFn: FnMut(ComponentRunLabelRunEvent),
    UnionFn: FnMut(ComponentRunLabelUnionEvent),
{
    fn run(&mut self, event: ComponentRunLabelRunEvent) {
        (self.0)(event);
    }

    fn union(&mut self, event: ComponentRunLabelUnionEvent) {
        (self.1)(event);
    }
}

pub fn component_run_label_geometry_events_enabled() -> bool {
    env_bool_run_label("EIDOS_MASK_ROW_LABEL_GEOMETRY_EVENTS")
        || env_bool_run_label("FASTEDGE_DIRECT_ONLINE_GEOM_SIDECAR")
        || env_bool_run_label("FASTEDGE_DIRECT_EXACT_ONLINE_GEOM_SIDECAR")
}

fn env_bool_run_label(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRowRunOnlineBoundsAppendScratch {
    pub unions: Vec<ComponentLabelUnion>,
}

pub struct ComponentRowRunOnlineBoundsAppender {
    config: ComponentRowRunOnlineBoundsAppendConfig,
}

pub type ComponentRowRunOnlineBoundsAppendCleanArgs<'a, R> =
    ComponentRowRunOnlineBoundsAppendArgs<'a, R>;
pub type ComponentRowRunOnlineBoundsAppendCleanConfig = ComponentRowRunOnlineBoundsAppendConfig;
pub type ComponentRowRunOnlineBoundsAppendCleanReport = ComponentRowRunOnlineBoundsAppendReport;
pub type ComponentRowRunOnlineBoundsAppendCleanScratch = ComponentRowRunOnlineBoundsAppendScratch;

pub struct ComponentRowRunOnlineBoundsAppendCleaner {
    config: ComponentRowRunOnlineBoundsAppendCleanConfig,
}

pub type ComponentRowRunOnlinePackedAppendCleanArgs<'a, R> =
    ComponentRowRunOnlinePackedAppendArgs<'a, R>;
pub type ComponentRowRunOnlinePackedAppendCleanConfig = ComponentRowRunOnlineBoundsAppendConfig;
pub type ComponentRowRunOnlinePackedAppendCleanReport = ComponentRowRunOnlineBoundsAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRowRunOnlinePackedAppendCleanScratch {
    bounds_append: ComponentRowRunOnlineBoundsAppendCleanScratch,
}

pub struct ComponentRowRunOnlinePackedAppendCleaner {
    config: ComponentRowRunOnlinePackedAppendCleanConfig,
}

pub type ComponentRowRunOnlineAppendConfig = ComponentRowRunOnlineBoundsAppendConfig;
pub type ComponentRowRunOnlineAppendReport = ComponentRowRunOnlineBoundsAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRowRunOnlineAppendScratch {
    pub unions: Vec<ComponentLabelUnion>,
}

pub struct ComponentRowRunOnlineAppender {
    config: ComponentRowRunOnlineAppendConfig,
}

pub struct ComponentRunRelabelBounds {
    config: ComponentRunRelabelBoundsConfig,
}

pub struct ComponentBoundsMerger {
    config: ComponentBoundsMergeConfig,
}

pub struct ComponentBoundsFilteredMerger {
    config: ComponentBoundsFilteredMergeConfig,
}

pub type ComponentBoundsPrepareCleanArgs<'a> = ComponentBoundsPrepareArgs<'a>;
pub type ComponentBoundsPrepareCleanConfig = ComponentBoundsPrepareConfig;
pub type ComponentBoundsPrepareCleanReport = ComponentBoundsPrepareReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsPrepareScratch;

pub struct ComponentBoundsPreparer {
    config: ComponentBoundsPrepareConfig,
}

pub struct ComponentBoundsPrepareCleaner {
    preparer: ComponentBoundsPreparer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundsEnsureScratch;

pub struct ComponentBoundsEnsurer {
    config: ComponentBoundsEnsureConfig,
}

pub type ComponentBoundsEnsureCleanArgs<'a> = ComponentBoundsEnsureArgs<'a>;
pub type ComponentBoundsEnsureCleanConfig = ComponentBoundsEnsureConfig;
pub type ComponentBoundsEnsureCleanReport = ComponentBoundsEnsureReport;
pub type ComponentBoundsEnsureCleanScratch = ComponentBoundsEnsureScratch;

pub struct ComponentBoundsEnsureCleaner {
    ensurer: ComponentBoundsEnsurer,
}

pub type ComponentBoundsMergeCleanArgs<'a> = ComponentBoundsMergeArgs<'a>;
pub type ComponentBoundsMergeCleanConfig = ComponentBoundsMergeConfig;
pub type ComponentBoundsMergeCleanReport = ComponentBoundsMergeReport;
pub type ComponentBoundsMergeCleanScratch = ComponentBoundsMergeScratch;

pub struct ComponentBoundsMergeCleaner {
    merger: ComponentBoundsMerger,
}

pub type ComponentBoundsFilteredMergeCleanArgs<'a> = ComponentBoundsFilteredMergeArgs<'a>;
pub type ComponentBoundsFilteredMergeCleanConfig = ComponentBoundsFilteredMergeConfig;
pub type ComponentBoundsFilteredMergeCleanReport = ComponentBoundsFilteredMergeReport;
pub type ComponentBoundsFilteredMergeCleanScratch = ComponentBoundsFilteredMergeScratch;

pub struct ComponentBoundsFilteredMergeCleaner {
    merger: ComponentBoundsFilteredMerger,
}

impl ComponentRowRunOnlineAppender {
    pub fn new(config: ComponentRowRunOnlineAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRowRunOnlineAppendConfig {
        self.config
    }

    pub fn append<R: ComponentRowRunEntry>(
        &self,
        args: ComponentRowRunOnlineAppendArgs<'_, R>,
        scratch: &mut ComponentRowRunOnlineAppendScratch,
    ) -> EidosResult<ComponentRowRunOnlineAppendReport> {
        scratch.unions.clear();
        if args.x0 >= args.x1 {
            return Ok(ComponentRowRunOnlineAppendReport::default());
        }

        let label = args.parent.len();
        args.parent.push(label);
        let mut report = ComponentRowRunOnlineAppendReport {
            appended: true,
            label,
            root: label,
            ..ComponentRowRunOnlineAppendReport::default()
        };
        while *args.previous_start < args.previous_runs.len()
            && self
                .config
                .previous_is_before(args.previous_runs[*args.previous_start].row_x1(), args.x0)
        {
            *args.previous_start += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }

        let mut previous_index = *args.previous_start;
        while previous_index < args.previous_runs.len()
            && self
                .config
                .previous_can_overlap(args.previous_runs[previous_index].row_x0(), args.x1)
        {
            let previous = args.previous_runs[previous_index];
            if self
                .config
                .overlaps(previous.row_x0(), previous.row_x1(), args.x0, args.x1)
            {
                let previous_root =
                    component_label_find_readonly(args.parent, previous.row_label());
                let root = report.root;
                if previous_root != root {
                    let (keep, drop) = if previous_root < root {
                        (previous_root, root)
                    } else {
                        (root, previous_root)
                    };
                    scratch.unions.push(ComponentLabelUnion { keep, drop });
                }
                report.root = component_label_union_new_label_min_root(
                    args.parent,
                    report.root,
                    previous.row_label(),
                );
                report.union_count = report.union_count.saturating_add(1);
            }
            previous_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }

        args.current_runs
            .push(R::new_component_row_run(args.x0, args.x1, label));
        Ok(report)
    }
}

impl Default for ComponentRowRunOnlineAppender {
    fn default() -> Self {
        Self::new(ComponentRowRunOnlineAppendConfig::default())
    }
}

impl ComponentRowRunOnlineBoundsAppender {
    pub fn new(config: ComponentRowRunOnlineBoundsAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRowRunOnlineBoundsAppendConfig {
        self.config
    }

    pub fn append<R: ComponentRowRunEntry>(
        &self,
        args: ComponentRowRunOnlineBoundsAppendArgs<'_, R>,
        scratch: &mut ComponentRowRunOnlineBoundsAppendScratch,
    ) -> EidosResult<ComponentRowRunOnlineBoundsAppendReport> {
        scratch.unions.clear();
        if args.x0 >= args.x1 {
            return Ok(ComponentRowRunOnlineBoundsAppendReport::default());
        }
        if args.component_x0.len() != args.parent.len()
            || args.component_y0.len() != args.parent.len()
            || args.component_x1.len() != args.parent.len()
            || args.component_y1.len() != args.parent.len()
            || args.component_pixels.len() != args.parent.len()
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component row-run online bounds append component tables must match parent labels",
            });
        }

        let label = args.parent.len();
        args.parent.push(label);
        args.component_x0.push(args.x0);
        args.component_y0.push(args.y);
        args.component_x1.push(args.x1);
        args.component_y1.push(args.y.saturating_add(1));
        args.component_pixels.push(args.x1.saturating_sub(args.x0));

        let mut report = ComponentRowRunOnlineBoundsAppendReport {
            appended: true,
            label,
            root: label,
            ..ComponentRowRunOnlineBoundsAppendReport::default()
        };
        while *args.previous_start < args.previous_runs.len()
            && self
                .config
                .previous_is_before(args.previous_runs[*args.previous_start].row_x1(), args.x0)
        {
            *args.previous_start += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }

        let mut previous_index = *args.previous_start;
        while previous_index < args.previous_runs.len()
            && self
                .config
                .previous_can_overlap(args.previous_runs[previous_index].row_x0(), args.x1)
        {
            let previous = args.previous_runs[previous_index];
            if self
                .config
                .overlaps(previous.row_x0(), previous.row_x1(), args.x0, args.x1)
            {
                let previous_root =
                    component_label_find_readonly(args.parent, previous.row_label());
                let root = report.root;
                if previous_root != root {
                    let (keep, drop) = if previous_root < root {
                        (previous_root, root)
                    } else {
                        (root, previous_root)
                    };
                    scratch.unions.push(ComponentLabelUnion { keep, drop });
                }
                report.root = component_label_union_new_label_min_root_with_stats(
                    args.parent,
                    args.component_x0,
                    args.component_y0,
                    args.component_x1,
                    args.component_y1,
                    args.component_pixels,
                    report.root,
                    previous.row_label(),
                );
                report.union_count = report.union_count.saturating_add(1);
            }
            previous_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }

        args.current_runs
            .push(R::new_component_row_run(args.x0, args.x1, label));
        Ok(report)
    }
}

impl Default for ComponentRowRunOnlineBoundsAppender {
    fn default() -> Self {
        Self::new(ComponentRowRunOnlineBoundsAppendConfig::default())
    }
}

impl ComponentRowRunOnlineBoundsAppendCleaner {
    pub fn new(config: ComponentRowRunOnlineBoundsAppendCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRowRunOnlineBoundsAppendCleanConfig {
        self.config
    }

    pub fn append<R: ComponentRowRunEntry>(
        &self,
        args: ComponentRowRunOnlineBoundsAppendCleanArgs<'_, R>,
        scratch: &mut ComponentRowRunOnlineBoundsAppendCleanScratch,
    ) -> EidosResult<ComponentRowRunOnlineBoundsAppendCleanReport> {
        ComponentRowRunOnlineBoundsAppender::new(self.config).append(args, scratch)
    }
}

impl Default for ComponentRowRunOnlineBoundsAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentRowRunOnlineBoundsAppendCleanConfig::default())
    }
}

impl ComponentRowRunOnlinePackedAppendCleaner {
    pub fn new(config: ComponentRowRunOnlinePackedAppendCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRowRunOnlinePackedAppendCleanConfig {
        self.config
    }

    pub fn append<R: ComponentRowRunEntry>(
        &self,
        args: ComponentRowRunOnlinePackedAppendCleanArgs<'_, R>,
        scratch: &mut ComponentRowRunOnlinePackedAppendCleanScratch,
    ) -> EidosResult<ComponentRowRunOnlinePackedAppendCleanReport> {
        if args.x0 >= args.x1 || args.y > u16::MAX as usize || args.x1 > u16::MAX as usize {
            return Ok(ComponentRowRunOnlinePackedAppendCleanReport::default());
        }
        if args.parent.len() > u32::MAX as usize {
            return Ok(ComponentRowRunOnlinePackedAppendCleanReport::default());
        }
        let report = ComponentRowRunOnlineBoundsAppendCleaner::new(self.config).append(
            ComponentRowRunOnlineBoundsAppendCleanArgs {
                y: args.y,
                x0: args.x0,
                x1: args.x1,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
                previous_start: args.previous_start,
                parent: args.parent,
                component_x0: args.component_x0,
                component_y0: args.component_y0,
                component_x1: args.component_x1,
                component_y1: args.component_y1,
                component_pixels: args.component_pixels,
            },
            &mut scratch.bounds_append,
        )?;
        if report.appended {
            args.packed_runs.push(PackedComponentRun {
                y: args.y as u16,
                x0: args.x0 as u16,
                x1: args.x1 as u16,
                label: report.label as u32,
            });
        }
        Ok(report)
    }
}

impl Default for ComponentRowRunOnlinePackedAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentRowRunOnlinePackedAppendCleanConfig::default())
    }
}

impl ComponentRunLabeler {
    pub fn new(config: ComponentRunLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunLabelArgs<'_>,
        scratch: &mut ComponentRunLabelScratch,
    ) -> EidosResult<ComponentRunLabelReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run label dimensions exceed run coordinates",
            });
        }
        if args.row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run label row offsets are smaller than dimensions",
            });
        }

        scratch.parent.clear();
        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        scratch.prev_runs.clear();
        scratch.curr_runs.clear();
        scratch.x0.clear();
        scratch.y0.clear();
        scratch.x1.clear();
        scratch.y1.clear();
        scratch.pixels.clear();

        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            scratch.curr_runs.clear();
            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());
            if row_start > row_end {
                continue;
            }
            let mut prev_start = 0usize;
            for run in args.runs[row_start..row_end].iter().copied() {
                let x0 = (run.start_x as usize).min(args.width);
                let x1 = (run.end_x as usize).min(args.width);
                if x0 >= x1 {
                    continue;
                }
                let label = scratch.parent.len();
                scratch.parent.push(label);
                scratch.x0.push(x0);
                scratch.y0.push(y);
                scratch.x1.push(x1);
                scratch.y1.push(y.saturating_add(1).min(args.height));
                scratch.pixels.push(x1.saturating_sub(x0));
                let mut root = label;
                while prev_start < scratch.prev_runs.len()
                    && scratch.prev_runs[prev_start]
                        .end_x
                        .saturating_add(self.config.merge_gap)
                        < x0 as u32
                {
                    prev_start += 1;
                }
                let mut prev_index = prev_start;
                while prev_index < scratch.prev_runs.len()
                    && scratch.prev_runs[prev_index].start_x
                        <= (x1 as u32).saturating_add(self.config.merge_gap)
                {
                    let prev = scratch.prev_runs[prev_index];
                    if prev.end_x.saturating_add(self.config.merge_gap) >= x0 as u32
                        && (x1 as u32).saturating_add(self.config.merge_gap) >= prev.start_x
                    {
                        root = cc_union_new_label_min_root_with_stats(
                            &mut scratch.parent,
                            &mut scratch.x0,
                            &mut scratch.y0,
                            &mut scratch.x1,
                            &mut scratch.y1,
                            &mut scratch.pixels,
                            root,
                            prev.label as usize,
                        );
                    }
                    prev_index += 1;
                }
                scratch.curr_runs.push(ComponentRunSpan {
                    y: y as u32,
                    start_x: x0 as u32,
                    end_x: x1 as u32,
                    label: label as u32,
                });
                scratch.runs.push(ComponentRunSpan {
                    y: y as u32,
                    start_x: x0 as u32,
                    end_x: x1 as u32,
                    label: label as u32,
                });
            }
            scratch.prev_runs.clear();
            std::mem::swap(&mut scratch.prev_runs, &mut scratch.curr_runs);
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        Ok(ComponentRunLabelReport {
            label_count: scratch.parent.len(),
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for ComponentRunLabeler {
    fn default() -> Self {
        Self::new(ComponentRunLabelConfig::default())
    }
}

impl ComponentRunEntryFullLabeler {
    pub fn new(config: ComponentRunEntryFullLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryFullLabelConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryFullLabelArgs<'_, R>,
        scratch: &mut ComponentRunEntryFullLabelScratch<R>,
    ) -> EidosResult<ComponentRunEntryFullLabelReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        scratch.span_runs.clear();
        scratch.span_runs.extend(
            args.runs
                .iter()
                .copied()
                .map(|run| run.to_component_run_span()),
        );

        let report = ComponentRunLabeler::new(self.config).apply(
            ComponentRunLabelArgs {
                runs: scratch.span_runs.as_slice(),
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        scratch.parent.clear();
        scratch.parent.extend_from_slice(&scratch.label.parent);
        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .label
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.label.row_offsets.as_slice());
        scratch.x0.clear();
        scratch.x0.extend_from_slice(&scratch.label.x0);
        scratch.y0.clear();
        scratch.y0.extend_from_slice(&scratch.label.y0);
        scratch.x1.clear();
        scratch.x1.extend_from_slice(&scratch.label.x1);
        scratch.y1.clear();
        scratch.y1.extend_from_slice(&scratch.label.y1);
        scratch.pixels.clear();
        scratch.pixels.extend_from_slice(&scratch.label.pixels);

        Ok(report)
    }
}

impl Default for ComponentRunEntryFullLabeler {
    fn default() -> Self {
        Self::new(ComponentRunEntryFullLabelConfig::default())
    }
}

impl ComponentRunEntryFullLabelInto {
    pub fn new(config: ComponentRunEntryFullLabelIntoConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryFullLabelIntoConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        mut args: ComponentRunEntryFullLabelIntoArgs<'_, R>,
        scratch: &mut ComponentRunEntryFullLabelIntoScratch<R>,
    ) -> EidosResult<ComponentRunEntryFullLabelIntoReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let report = ComponentRunEntryFullLabeler::new(self.config).apply(
            ComponentRunEntryFullLabelArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        args.parent.clear();
        args.parent
            .extend_from_slice(scratch.label.parent.as_slice());
        args.labeled_runs.clear();
        args.labeled_runs.extend(scratch.label.runs.iter().copied());
        args.labeled_row_offsets.clear();
        args.labeled_row_offsets
            .extend_from_slice(scratch.label.row_offsets.as_slice());
        if let Some(x0) = args.x0.as_deref_mut() {
            x0.clear();
            x0.extend_from_slice(scratch.label.x0.as_slice());
        }
        if let Some(y0) = args.y0.as_deref_mut() {
            y0.clear();
            y0.extend_from_slice(scratch.label.y0.as_slice());
        }
        if let Some(x1) = args.x1.as_deref_mut() {
            x1.clear();
            x1.extend_from_slice(scratch.label.x1.as_slice());
        }
        if let Some(y1) = args.y1.as_deref_mut() {
            y1.clear();
            y1.extend_from_slice(scratch.label.y1.as_slice());
        }
        if let Some(pixels) = args.pixels.as_deref_mut() {
            pixels.clear();
            pixels.extend_from_slice(scratch.label.pixels.as_slice());
        }

        Ok(report)
    }
}

impl Default for ComponentRunEntryFullLabelInto {
    fn default() -> Self {
        Self::new(ComponentRunEntryFullLabelIntoConfig::default())
    }
}

impl TraceComponentRunFullLabelPublisher {
    pub fn new(config: TraceComponentRunFullLabelPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunFullLabelPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceComponentRunFullLabelPublishArgs<'_, R>,
        scratch: &mut TraceComponentRunFullLabelPublishScratch<R>,
    ) -> EidosResult<TraceComponentRunFullLabelPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        ComponentRunEntryFullLabelInto::new(ComponentRunEntryFullLabelIntoConfig {
            merge_gap: self.config.merge_gap,
        })
        .apply(
            ComponentRunEntryFullLabelIntoArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
                parent: args.parent,
                labeled_runs: args.labeled_runs,
                labeled_row_offsets: args.labeled_row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceComponentRunFullLabelPublisher {
    fn default() -> Self {
        Self::new(TraceComponentRunFullLabelPublishConfig::default())
    }
}

impl TraceCurrentComponentRunFullLabeler {
    pub fn new(config: TraceCurrentComponentRunFullLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentComponentRunFullLabelConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentComponentRunFullLabelArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentComponentRunFullLabelScratch<R>,
    ) -> EidosResult<TraceCurrentComponentRunFullLabelReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let source_runs = std::mem::take(args.runs);
        let source_row_offsets = std::mem::take(args.row_offsets);
        let report = TraceComponentRunFullLabelPublisher::new(self.config).apply(
            TraceComponentRunFullLabelPublishArgs {
                runs: source_runs.as_slice(),
                row_offsets: source_row_offsets.as_slice(),
                width: args.width,
                height: args.height,
                parent: args.parent,
                labeled_runs: args.runs,
                labeled_row_offsets: args.row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.publish,
        )?;
        args.previous_runs.clear();
        args.current_runs.clear();
        Ok(report)
    }
}

impl Default for TraceCurrentComponentRunFullLabeler {
    fn default() -> Self {
        Self::new(TraceCurrentComponentRunFullLabelConfig::default())
    }
}

impl CompactRunComponentLabeler {
    pub fn new(config: CompactRunComponentLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunComponentLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: CompactRunComponentLabelArgs<'_>,
        scratch: &mut CompactRunComponentLabelScratch,
    ) -> EidosResult<CompactRunComponentLabelReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact run component label dimensions exceed run coordinates",
            });
        }
        let row_offsets = args.runs.row_offsets();
        let source_runs = args.runs.runs();
        if row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "compact run component label row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row_start = row_offsets[y].min(source_runs.len());
            let row_end = row_offsets[y + 1].min(source_runs.len());
            if row_start > row_end {
                continue;
            }
            scratch
                .runs
                .extend(source_runs[row_start..row_end].iter().copied().map(|run| {
                    ComponentRunSpan {
                        y: y as u32,
                        start_x: run.start_x as u32,
                        end_x: run.end_x as u32,
                        label: 0,
                    }
                }));
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        let report = ComponentRunLabeler::new(ComponentRunLabelConfig {
            merge_gap: self.config.merge_gap,
        })
        .apply(
            ComponentRunLabelArgs {
                runs: scratch.runs.as_slice(),
                row_offsets: scratch.row_offsets.as_slice(),
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        Ok(CompactRunComponentLabelReport {
            label_count: report.label_count,
            run_count: report.run_count,
        })
    }
}

impl Default for CompactRunComponentLabeler {
    fn default() -> Self {
        Self::new(CompactRunComponentLabelConfig::default())
    }
}

impl CompactRunEntryComponentLabeler {
    pub fn new(config: CompactRunEntryComponentLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunEntryComponentLabelConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: CompactRunEntryComponentLabelArgs<'_>,
        scratch: &mut CompactRunEntryComponentLabelScratch<R>,
    ) -> EidosResult<CompactRunEntryComponentLabelReport> {
        let report =
            CompactRunComponentLabeler::new(self.config).apply(args, &mut scratch.compact)?;
        let label = &scratch.compact.label;

        scratch.parent.clear();
        scratch.parent.extend_from_slice(label.parent.as_slice());
        scratch.runs.clear();
        scratch
            .runs
            .extend(label.runs.iter().copied().map(R::from_component_run_span));
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(label.row_offsets.as_slice());
        scratch.x0.clear();
        scratch.x0.extend_from_slice(label.x0.as_slice());
        scratch.y0.clear();
        scratch.y0.extend_from_slice(label.y0.as_slice());
        scratch.x1.clear();
        scratch.x1.extend_from_slice(label.x1.as_slice());
        scratch.y1.clear();
        scratch.y1.extend_from_slice(label.y1.as_slice());
        scratch.pixels.clear();
        scratch.pixels.extend_from_slice(label.pixels.as_slice());

        Ok(report)
    }
}

impl CompactRunEntryComponentLabelPublisher {
    pub fn new(config: CompactRunEntryComponentLabelPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunEntryComponentLabelPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry + Copy>(
        &self,
        args: CompactRunEntryComponentLabelPublishArgs<'_, R>,
        scratch: &mut CompactRunEntryComponentLabelPublishScratch<R>,
    ) -> EidosResult<CompactRunEntryComponentLabelPublishReport> {
        let report = CompactRunEntryComponentLabeler::new(self.config).apply(
            CompactRunEntryComponentLabelArgs {
                runs: args.runs,
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        let labels = report.label_count;
        args.parent.clear();
        args.parent
            .extend_from_slice(scratch.label.parent.as_slice());
        args.labeled_runs.clear();
        args.labeled_runs.extend(scratch.label.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.label.row_offsets.as_slice());
        if args.x0.len() < labels {
            args.x0.resize(labels, args.width);
        }
        if args.y0.len() < labels {
            args.y0.resize(labels, args.height);
        }
        if args.x1.len() < labels {
            args.x1.resize(labels, 0);
        }
        if args.y1.len() < labels {
            args.y1.resize(labels, 0);
        }
        if args.pixels.len() < labels {
            args.pixels.resize(labels, 0);
        }
        args.x0[..labels].copy_from_slice(&scratch.label.x0[..labels]);
        args.y0[..labels].copy_from_slice(&scratch.label.y0[..labels]);
        args.x1[..labels].copy_from_slice(&scratch.label.x1[..labels]);
        args.y1[..labels].copy_from_slice(&scratch.label.y1[..labels]);
        args.pixels[..labels].copy_from_slice(&scratch.label.pixels[..labels]);

        Ok(report)
    }
}

impl Default for CompactRunEntryComponentLabelPublisher {
    fn default() -> Self {
        Self::new(CompactRunEntryComponentLabelPublishConfig::default())
    }
}

impl TraceCompactRunComponentLabelPublisher {
    pub fn new(config: TraceCompactRunComponentLabelPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCompactRunComponentLabelPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry + Copy>(
        &self,
        args: TraceCompactRunComponentLabelPublishArgs<'_, R>,
        scratch: &mut TraceCompactRunComponentLabelPublishScratch<R>,
    ) -> EidosResult<TraceCompactRunComponentLabelPublishReport> {
        CompactRunEntryComponentLabelPublisher::new(CompactRunEntryComponentLabelPublishConfig {
            merge_gap: self.config.merge_gap,
        })
        .apply(
            CompactRunEntryComponentLabelPublishArgs {
                runs: args.runs,
                width: args.width,
                height: args.height,
                parent: args.parent,
                labeled_runs: args.labeled_runs,
                row_offsets: args.row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceCompactRunComponentLabelPublisher {
    fn default() -> Self {
        Self::new(TraceCompactRunComponentLabelPublishConfig::default())
    }
}

impl TraceCurrentCompactRunComponentLabelPublisher {
    pub fn new(config: TraceCurrentCompactRunComponentLabelPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentCompactRunComponentLabelPublishConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentCompactRunComponentLabelPublishArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentCompactRunComponentLabelPublishScratch<R>,
    ) -> EidosResult<TraceCurrentCompactRunComponentLabelPublishReport>
    where
        R: ComponentRunSpanFromEntry + Copy,
    {
        let report = TraceCompactRunComponentLabelPublisher::new(self.config).apply(
            TraceCompactRunComponentLabelPublishArgs {
                runs: args.runs,
                width: args.width,
                height: args.height,
                parent: args.parent,
                labeled_runs: args.labeled_runs,
                row_offsets: args.row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.publish,
        )?;
        args.previous_runs.clear();
        args.current_runs.clear();
        Ok(report)
    }
}

impl Default for TraceCurrentCompactRunComponentLabelPublisher {
    fn default() -> Self {
        Self::new(TraceCurrentCompactRunComponentLabelPublishConfig::default())
    }
}

pub type TraceCurrentCompactRunComponentLabelPublishCleanArgs<'a, R, RowRun> =
    TraceCurrentCompactRunComponentLabelPublishArgs<'a, R, RowRun>;
pub type TraceCurrentCompactRunComponentLabelPublishCleanConfig =
    TraceCurrentCompactRunComponentLabelPublishConfig;
pub type TraceCurrentCompactRunComponentLabelPublishCleanReport =
    TraceCurrentCompactRunComponentLabelPublishReport;
pub type TraceCurrentCompactRunComponentLabelPublishCleanScratch<R> =
    TraceCurrentCompactRunComponentLabelPublishScratch<R>;

pub struct TraceCurrentCompactRunComponentLabelPublishCleaner {
    publisher: TraceCurrentCompactRunComponentLabelPublisher,
}

impl TraceCurrentCompactRunComponentLabelPublishCleaner {
    pub fn new(config: TraceCurrentCompactRunComponentLabelPublishCleanConfig) -> Self {
        Self {
            publisher: TraceCurrentCompactRunComponentLabelPublisher::new(config),
        }
    }

    pub fn config(&self) -> TraceCurrentCompactRunComponentLabelPublishCleanConfig {
        self.publisher.config()
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentCompactRunComponentLabelPublishCleanArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentCompactRunComponentLabelPublishCleanScratch<R>,
    ) -> EidosResult<TraceCurrentCompactRunComponentLabelPublishCleanReport>
    where
        R: ComponentRunSpanFromEntry + Copy,
    {
        self.publisher.apply(args, scratch)
    }
}

impl Default for TraceCurrentCompactRunComponentLabelPublishCleaner {
    fn default() -> Self {
        Self::new(TraceCurrentCompactRunComponentLabelPublishCleanConfig::default())
    }
}

impl Default for CompactRunEntryComponentLabeler {
    fn default() -> Self {
        Self::new(CompactRunEntryComponentLabelConfig::default())
    }
}

impl ComponentRunEntryBandAppender {
    pub fn new(config: ComponentRunEntryBandAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryBandAppendConfig {
        self.config
    }

    pub fn append<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryBandAppendArgs<'_, R>,
        _scratch: &mut ComponentRunEntryBandAppendScratch,
    ) -> ComponentRunEntryBandAppendReport {
        let _ = self.config;
        let run_offset = args.dst_runs.len();
        let label_offset = args.dst_parent.len();
        let mut updated_offset_count = 0usize;
        for (index, offset) in args.src_offsets.iter().copied().enumerate() {
            let dst_index = args.y_start.saturating_add(index);
            if dst_index < args.dst_offsets.len() {
                args.dst_offsets[dst_index] = run_offset.saturating_add(offset);
                updated_offset_count = updated_offset_count.saturating_add(1);
            }
        }

        let appended_run_count = args.src_runs.len();
        for run in args.src_runs.iter_mut() {
            run.set_component_label(run.component_label().saturating_add(label_offset));
        }
        args.dst_runs.reserve(appended_run_count);
        args.dst_runs.append(args.src_runs);

        let appended_label_count = args.src_parent.len();
        args.dst_parent.reserve(appended_label_count);
        args.dst_parent.extend(
            args.src_parent
                .iter()
                .copied()
                .map(|parent| parent.saturating_add(label_offset)),
        );
        args.src_parent.clear();

        ComponentRunEntryBandAppendReport {
            appended_run_count,
            appended_label_count,
            updated_offset_count,
            run_offset,
            label_offset,
        }
    }
}

impl Default for ComponentRunEntryBandAppender {
    fn default() -> Self {
        Self::new(ComponentRunEntryBandAppendConfig)
    }
}

impl ComponentRunEntryBandMerger {
    pub fn new(config: ComponentRunEntryBandMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryBandMergeConfig {
        self.config
    }

    pub fn merge<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryBandMergeArgs<'_, R>,
        scratch: &mut ComponentRunEntryBandMergeScratch,
    ) -> EidosResult<ComponentRunEntryBandMergeReport> {
        let mut report = ComponentRunEntryBandMergeReport::default();

        for source in args.sources.iter_mut() {
            let append_report = ComponentRunEntryBandAppender::default().append(
                ComponentRunEntryBandAppendArgs {
                    dst_runs: &mut *args.dst_runs,
                    dst_parent: &mut *args.dst_parent,
                    dst_offsets: &mut *args.dst_offsets,
                    y_start: source.y_start,
                    src_runs: &mut *source.runs,
                    src_parent: &mut *source.parent,
                    src_offsets: source.offsets,
                },
                &mut scratch.append,
            );
            report.appended_band_count = report.appended_band_count.saturating_add(1);
            report.appended_run_count = report
                .appended_run_count
                .saturating_add(append_report.appended_run_count);
            report.appended_label_count = report
                .appended_label_count
                .saturating_add(append_report.appended_label_count);
        }

        let split_boundary_merger =
            ComponentRunEntrySplitBoundaryMerger::new(ComponentRunEntrySplitBoundaryMergeConfig {
                merge_bounds: self.config.merge_bounds,
            });
        let mut x0 = args.x0;
        let mut y0 = args.y0;
        let mut x1 = args.x1;
        let mut y1 = args.y1;
        let mut pixels = args.pixels;
        for &split_y in args.split_ys {
            let split_report = split_boundary_merger.merge(
                ComponentRunEntrySplitBoundaryMergeArgs {
                    split_y,
                    current_label_offset: 0,
                    runs: args.dst_runs.as_slice(),
                    row_offsets: args.dst_offsets,
                    parent: args.dst_parent,
                    x0: x0.as_deref_mut(),
                    y0: y0.as_deref_mut(),
                    x1: x1.as_deref_mut(),
                    y1: y1.as_deref_mut(),
                    pixels: pixels.as_deref_mut(),
                },
                &mut scratch.split,
            )?;
            report.split_merge_count = report.split_merge_count.saturating_add(1);
            report.split_union_count = report
                .split_union_count
                .saturating_add(split_report.union_count);
        }

        if args.compress_labels {
            for label in 0..args.dst_parent.len() {
                let root = component_label_find_compress(args.dst_parent, label);
                args.dst_parent[label] = root;
            }
            report.compressed_label_count = args.dst_parent.len();
        }

        if args.relabel_runs_to_roots {
            for run in args.dst_runs.iter_mut() {
                let root = component_label_find_readonly(args.dst_parent, run.component_label());
                run.set_component_label(root);
            }
            report.relabeled_run_count = args.dst_runs.len();
        }

        Ok(report)
    }
}

impl Default for ComponentRunEntryBandMerger {
    fn default() -> Self {
        Self::new(ComponentRunEntryBandMergeConfig::default())
    }
}

impl TraceComponentRunBandMerger {
    pub fn new(config: TraceComponentRunBandMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunBandMergeConfig {
        self.config
    }

    pub fn merge<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunBandMergeArgs<'_, R>,
        scratch: &mut TraceComponentRunBandMergeScratch,
    ) -> EidosResult<TraceComponentRunBandMergeReport> {
        ComponentRunEntryBandMerger::new(self.config).merge(args, &mut scratch.merge)
    }
}

impl Default for TraceComponentRunBandMerger {
    fn default() -> Self {
        Self::new(TraceComponentRunBandMergeConfig::default())
    }
}

impl ComponentBoundsPreparer {
    pub fn new(config: ComponentBoundsPrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundsPrepareConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: ComponentBoundsPrepareArgs<'_>,
        mode: ComponentBoundsPrepareMode,
        _scratch: &mut ComponentBoundsPrepareScratch,
    ) -> ComponentBoundsPrepareReport {
        let labels = args.label_count;
        let mut reset_touched_count = 0usize;
        match mode {
            ComponentBoundsPrepareMode::Full { width, height } => {
                args.x0.clear();
                args.y0.clear();
                args.x1.clear();
                args.y1.clear();
                args.pixels.clear();
                args.x0.resize(labels, width);
                args.y0.resize(labels, height);
                args.x1.resize(labels, 0);
                args.y1.resize(labels, 0);
                args.pixels.resize(labels, 0);
            }
            ComponentBoundsPrepareMode::Zeroed => {
                if args.x0.len() < labels {
                    args.x0.resize(labels, 0);
                } else {
                    args.x0.truncate(labels);
                }
                if args.y0.len() < labels {
                    args.y0.resize(labels, 0);
                } else {
                    args.y0.truncate(labels);
                }
                if args.x1.len() < labels {
                    args.x1.resize(labels, 0);
                } else {
                    args.x1.truncate(labels);
                }
                if args.y1.len() < labels {
                    args.y1.resize(labels, 0);
                } else {
                    args.y1.truncate(labels);
                }
                args.pixels.clear();
                args.pixels.resize(labels, 0);
            }
            ComponentBoundsPrepareMode::LazyResetTouched => {
                for &root in args.touched_roots.iter() {
                    if root < args.pixels.len() {
                        args.pixels[root] = 0;
                        reset_touched_count = reset_touched_count.saturating_add(1);
                    }
                }
                if args.x0.len() < labels {
                    args.x0.resize(labels, 0);
                }
                if args.y0.len() < labels {
                    args.y0.resize(labels, 0);
                }
                if args.x1.len() < labels {
                    args.x1.resize(labels, 0);
                }
                if args.y1.len() < labels {
                    args.y1.resize(labels, 0);
                }
                args.pixels.resize(labels, 0);
            }
        }
        if self.config.clear_touched_roots {
            args.touched_roots.clear();
        }
        ComponentBoundsPrepareReport {
            label_count: labels,
            reset_touched_count,
        }
    }
}

impl Default for ComponentBoundsPreparer {
    fn default() -> Self {
        Self::new(ComponentBoundsPrepareConfig::default())
    }
}

impl ComponentBoundsPrepareCleaner {
    pub fn new(config: ComponentBoundsPrepareCleanConfig) -> Self {
        Self {
            preparer: ComponentBoundsPreparer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundsPrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: ComponentBoundsPrepareCleanArgs<'_>,
        mode: ComponentBoundsPrepareMode,
        scratch: &mut ComponentBoundsPrepareScratch,
    ) -> ComponentBoundsPrepareCleanReport {
        self.preparer.prepare(args, mode, scratch)
    }
}

impl Default for ComponentBoundsPrepareCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundsPrepareConfig::default())
    }
}

impl ComponentBoundsEnsurer {
    pub fn new(config: ComponentBoundsEnsureConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundsEnsureConfig {
        self.config
    }

    pub fn ensure(
        &self,
        args: ComponentBoundsEnsureArgs<'_>,
        _scratch: &mut ComponentBoundsEnsureScratch,
    ) -> ComponentBoundsEnsureReport {
        let _ = self.config;
        let previous_len = args.x0.len();
        let labels = args.label_count;
        let extended = args.x0.len() < labels
            || args.y0.len() < labels
            || args.x1.len() < labels
            || args.y1.len() < labels
            || args.pixels.len() < labels;
        if args.x0.len() < labels {
            args.x0.resize(labels, args.width);
        }
        if args.y0.len() < labels {
            args.y0.resize(labels, args.height);
        }
        if args.x1.len() < labels {
            args.x1.resize(labels, 0);
        }
        if args.y1.len() < labels {
            args.y1.resize(labels, 0);
        }
        if args.pixels.len() < labels {
            args.pixels.resize(labels, 0);
        }
        ComponentBoundsEnsureReport {
            label_count: labels,
            extended,
            previous_len,
        }
    }
}

impl Default for ComponentBoundsEnsurer {
    fn default() -> Self {
        Self::new(ComponentBoundsEnsureConfig)
    }
}

impl ComponentBoundsEnsureCleaner {
    pub fn new(config: ComponentBoundsEnsureCleanConfig) -> Self {
        Self {
            ensurer: ComponentBoundsEnsurer::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundsEnsureCleanConfig {
        self.ensurer.config()
    }

    pub fn ensure(
        &self,
        args: ComponentBoundsEnsureCleanArgs<'_>,
        scratch: &mut ComponentBoundsEnsureCleanScratch,
    ) -> ComponentBoundsEnsureCleanReport {
        self.ensurer.ensure(args, scratch)
    }
}

impl Default for ComponentBoundsEnsureCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundsEnsureConfig)
    }
}

fn append_component_root_run_span_chain(
    root: usize,
    root_run_index: usize,
    no_root_run: usize,
    root_run_heads: &mut [usize],
    root_run_tails: &mut [usize],
    root_run_next: &mut Vec<usize>,
) -> bool {
    if root >= root_run_heads.len() || root >= root_run_tails.len() {
        return false;
    }
    if root_run_index == root_run_next.len() {
        root_run_next.push(no_root_run);
    } else if root_run_index < root_run_next.len() {
        root_run_next[root_run_index] = no_root_run;
    } else {
        root_run_next.resize(root_run_index.saturating_add(1), no_root_run);
    }

    let tail = root_run_tails[root];
    if tail == no_root_run {
        root_run_heads[root] = root_run_index;
    } else if tail < root_run_next.len() {
        root_run_next[tail] = root_run_index;
    } else {
        return false;
    }
    root_run_tails[root] = root_run_index;
    true
}

impl ComponentRunRelabelBounds {
    pub fn new(config: ComponentRunRelabelBoundsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRelabelBoundsConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunRelabelBoundsArgs<'_>,
        _scratch: &mut ComponentRunRelabelBoundsScratch,
    ) -> EidosResult<ComponentRunRelabelBoundsReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run relabel bounds dimensions exceed run coordinates",
            });
        }
        let label_count = args.pixels.len();
        if args.x0.len() < label_count
            || args.y0.len() < label_count
            || args.x1.len() < label_count
            || args.y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run relabel bounds arrays are inconsistent",
            });
        }
        if args.runs.iter().any(|run| {
            (run.label as usize).saturating_add(args.label_offset) >= args.parent.len()
                || args.parent[(run.label as usize).saturating_add(args.label_offset)]
                    >= label_count
        }) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run relabel bounds parent table is smaller than run labels",
            });
        }

        let run_count = args.runs.len();
        let touched_start = args.touched_roots.len();
        let mut pixels_total = 0usize;
        for run in &mut *args.runs {
            let root = args.parent[(run.label as usize).saturating_add(args.label_offset)];
            run.label = root as u32;
            let y = run.y as usize;
            let x0 = run.start_x as usize;
            let x1 = run.end_x as usize;
            let pixels = x1.saturating_sub(x0);
            pixels_total = pixels_total.saturating_add(pixels);
            if args.pixels[root] == 0 {
                args.touched_roots.push(root);
                args.x0[root] = x0.min(args.width);
                args.y0[root] = y.min(args.height);
                args.x1[root] = x1.min(args.width);
                args.y1[root] = y.saturating_add(1).min(args.height);
                args.pixels[root] = pixels;
            } else {
                args.x0[root] = args.x0[root].min(x0);
                args.y0[root] = args.y0[root].min(y);
                args.x1[root] = args.x1[root].max(x1);
                args.y1[root] = args.y1[root].max(y.saturating_add(1));
                args.pixels[root] = args.pixels[root].saturating_add(pixels);
            }
        }

        Ok(ComponentRunRelabelBoundsReport {
            run_count,
            touched_root_count: args.touched_roots.len().saturating_sub(touched_start),
            pixels: pixels_total,
        })
    }
}

impl Default for ComponentRunRelabelBounds {
    fn default() -> Self {
        Self::new(ComponentRunRelabelBoundsConfig)
    }
}

pub type ComponentRunEntryRelabelBoundsCleanArgs<'a, R> = ComponentRunEntryRelabelBoundsArgs<'a, R>;
pub type ComponentRunEntryRelabelBoundsCleanConfig = ComponentRunEntryRelabelBoundsConfig;
pub type ComponentRunEntryRelabelBoundsCleanReport = ComponentRunEntryRelabelBoundsReport;
pub type ComponentRunEntryRelabelBoundsCleanScratch = ComponentRunEntryRelabelBoundsScratch;

pub struct ComponentRunEntryRelabelBoundsCleaner {
    relabeler: ComponentRunEntryRelabelBounds,
}

impl ComponentRunEntryRelabelBoundsCleaner {
    pub fn new(config: ComponentRunEntryRelabelBoundsCleanConfig) -> Self {
        Self {
            relabeler: ComponentRunEntryRelabelBounds::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunEntryRelabelBoundsCleanConfig {
        self.relabeler.config()
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryRelabelBoundsCleanArgs<'_, R>,
        scratch: &mut ComponentRunEntryRelabelBoundsCleanScratch,
    ) -> EidosResult<ComponentRunEntryRelabelBoundsCleanReport> {
        self.relabeler.apply(args, scratch)
    }

    pub fn apply_with_root_runs<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryRelabelBoundsRootRunCleanArgs<'_, R>,
        scratch: &mut ComponentRunEntryRelabelBoundsCleanScratch,
    ) -> EidosResult<ComponentRunEntryRelabelBoundsRootRunCleanReport> {
        self.relabeler.apply_with_root_runs(args, scratch)
    }
}

impl Default for ComponentRunEntryRelabelBoundsCleaner {
    fn default() -> Self {
        Self::new(ComponentRunEntryRelabelBoundsConfig)
    }
}

impl ComponentRunEntryRelabelBounds {
    pub fn new(config: ComponentRunEntryRelabelBoundsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryRelabelBoundsConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryRelabelBoundsArgs<'_, R>,
        _scratch: &mut ComponentRunEntryRelabelBoundsScratch,
    ) -> EidosResult<ComponentRunEntryRelabelBoundsReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds dimensions exceed run coordinates",
            });
        }
        let label_count = args.pixels.len();
        if args.x0.len() < label_count
            || args.y0.len() < label_count
            || args.x1.len() < label_count
            || args.y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds arrays are inconsistent",
            });
        }
        if args.runs.iter().any(|run| {
            run.component_label().saturating_add(args.label_offset) >= args.parent.len()
                || args.parent[run.component_label().saturating_add(args.label_offset)]
                    >= label_count
        }) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds parent table is smaller than run labels",
            });
        }

        let run_count = args.runs.len();
        let touched_start = args.touched_roots.len();
        let mut pixels_total = 0usize;
        for run in &mut *args.runs {
            let root = args.parent[run.component_label().saturating_add(args.label_offset)];
            run.set_component_label(root);
            let y = run.component_y();
            let x0 = run.component_x0();
            let x1 = run.component_x1();
            let pixels = x1.saturating_sub(x0);
            pixels_total = pixels_total.saturating_add(pixels);
            if args.pixels[root] == 0 {
                args.touched_roots.push(root);
                args.x0[root] = x0.min(args.width);
                args.y0[root] = y.min(args.height);
                args.x1[root] = x1.min(args.width);
                args.y1[root] = y.saturating_add(1).min(args.height);
                args.pixels[root] = pixels;
            } else {
                args.x0[root] = args.x0[root].min(x0);
                args.y0[root] = args.y0[root].min(y);
                args.x1[root] = args.x1[root].max(x1);
                args.y1[root] = args.y1[root].max(y.saturating_add(1));
                args.pixels[root] = args.pixels[root].saturating_add(pixels);
            }
        }

        Ok(ComponentRunEntryRelabelBoundsReport {
            run_count,
            touched_root_count: args.touched_roots.len().saturating_sub(touched_start),
            pixels: pixels_total,
        })
    }

    pub fn apply_with_root_runs<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryRelabelBoundsRootRunArgs<'_, R>,
        scratch: &mut ComponentRunEntryRelabelBoundsScratch,
    ) -> EidosResult<ComponentRunEntryRelabelBoundsReport> {
        let ComponentRunEntryRelabelBoundsRootRunArgs {
            bounds,
            frame_height,
            run_index_offset,
            root_runs,
            root_run_index_offset,
            root_run_heads,
            root_run_tails,
            root_run_next,
            no_root_run,
        } = args;
        let ComponentRunEntryRelabelBoundsArgs {
            runs,
            label_offset,
            parent,
            width,
            height,
            x0,
            y0,
            x1,
            y1,
            pixels,
            touched_roots,
        } = bounds;
        if width > u32::MAX as usize || height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds dimensions exceed run coordinates",
            });
        }
        let label_count = pixels.len();
        if x0.len() < label_count
            || y0.len() < label_count
            || x1.len() < label_count
            || y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds arrays are inconsistent",
            });
        }
        if runs.iter().any(|run| {
            run.component_label().saturating_add(label_offset) >= parent.len()
                || parent[run.component_label().saturating_add(label_offset)] >= label_count
        }) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds parent table is smaller than run labels",
            });
        }

        let _ = scratch;
        root_runs.clear();
        let mut root_run_chain = match (root_run_heads, root_run_tails, root_run_next) {
            (Some(heads), Some(tails), Some(next)) => Some((heads, tails, next)),
            _ => None,
        };
        let run_count = runs.len();
        let touched_start = touched_roots.len();
        let mut pixels_total = 0usize;
        for (relative_run_index, run) in runs.iter_mut().enumerate() {
            let root = component_label_find_compressed_or_readonly(
                parent,
                run.component_label().saturating_add(label_offset),
            );
            run.set_component_label(root);
            let y = run.component_y();
            let run_x0 = run.component_x0();
            let run_x1 = run.component_x1();
            let run_pixels = run_x1.saturating_sub(run_x0);
            pixels_total = pixels_total.saturating_add(run_pixels);
            if pixels[root] == 0 {
                touched_roots.push(root);
                x0[root] = run_x0.min(width);
                y0[root] = y.min(height);
                x1[root] = run_x1.min(width);
                y1[root] = y.saturating_add(1).min(height);
                pixels[root] = run_pixels;
            } else {
                x0[root] = x0[root].min(run_x0);
                y0[root] = y0[root].min(y);
                x1[root] = x1[root].max(run_x1);
                y1[root] = y1[root].max(y.saturating_add(1));
                pixels[root] = pixels[root].saturating_add(run_pixels);
            }

            if run_x0 < run_x1 && y < frame_height {
                let root_run_index = root_run_index_offset.saturating_add(root_runs.len());
                root_runs.push(ComponentRootRunSpan {
                    run_index: run_index_offset.saturating_add(relative_run_index),
                    root,
                    y,
                    x0: run_x0,
                    x1: run_x1,
                });
                if let Some((heads, tails, next)) = root_run_chain.as_mut() {
                    append_component_root_run_span_chain(
                        root,
                        root_run_index,
                        no_root_run,
                        heads,
                        tails,
                        next,
                    );
                }
            }
        }

        Ok(ComponentRunEntryRelabelBoundsReport {
            run_count,
            touched_root_count: touched_roots.len().saturating_sub(touched_start),
            pixels: pixels_total,
        })
    }
}

impl Default for ComponentRunEntryRelabelBounds {
    fn default() -> Self {
        Self::new(ComponentRunEntryRelabelBoundsConfig)
    }
}

impl TraceTwoRangeFastBoundsRootRunRelabeler {
    pub fn new(config: TraceTwoRangeFastBoundsRootRunRelabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceTwoRangeFastBoundsRootRunRelabelConfig {
        self.config
    }

    pub fn relabel<R>(
        &self,
        args: TraceTwoRangeFastBoundsRootRunRelabelArgs<'_, R>,
        scratch: &mut TraceTwoRangeFastBoundsRootRunRelabelScratch,
    ) -> EidosResult<TraceTwoRangeFastBoundsRootRunRelabelReport>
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
        let no_root_run = usize::MAX;
        args.root_run_heads.clear();
        args.root_run_heads.resize(args.parent.len(), no_root_run);
        args.root_run_tails.clear();
        args.root_run_tails.resize(args.parent.len(), no_root_run);
        args.root_run_next.clear();
        ComponentRunEntryRelabelBoundsCleaner::default().apply_with_root_runs(
            ComponentRunEntryRelabelBoundsRootRunArgs {
                bounds: ComponentRunEntryRelabelBoundsArgs {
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
                frame_height: args.height,
                run_index_offset: 0,
                root_runs: args.top_root_runs,
                root_run_index_offset: 0,
                root_run_heads: Some(args.root_run_heads.as_mut_slice()),
                root_run_tails: Some(args.root_run_tails.as_mut_slice()),
                root_run_next: Some(&mut *args.root_run_next),
                no_root_run,
            },
            &mut scratch.top_relabel,
        )?;
        let bottom_root_run_index_offset = args.top_root_runs.len();
        ComponentRunEntryRelabelBoundsCleaner::default().apply_with_root_runs(
            ComponentRunEntryRelabelBoundsRootRunArgs {
                bounds: ComponentRunEntryRelabelBoundsArgs {
                    runs: bottom_slice,
                    label_offset: args.bottom_label_offset,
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
                frame_height: args.height,
                run_index_offset: top_run_len,
                root_runs: args.bottom_root_runs,
                root_run_index_offset: bottom_root_run_index_offset,
                root_run_heads: Some(args.root_run_heads.as_mut_slice()),
                root_run_tails: Some(args.root_run_tails.as_mut_slice()),
                root_run_next: Some(&mut *args.root_run_next),
                no_root_run,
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
        Ok(TraceTwoRangeFastBoundsRootRunRelabelReport {
            top_run_count: top_run_len,
            bottom_run_count: args.runs.len().saturating_sub(top_run_len),
            touched_root_count: args.top_touched_roots.len(),
            top_root_run_count: args.top_root_runs.len(),
            bottom_root_run_count: args.bottom_root_runs.len(),
        })
    }
}

impl Default for TraceTwoRangeFastBoundsRootRunRelabeler {
    fn default() -> Self {
        Self::new(TraceTwoRangeFastBoundsRootRunRelabelConfig::default())
    }
}

impl TraceTwoRangeFastBoundsRootRunRelabelCleaner {
    pub fn new(config: TraceTwoRangeFastBoundsRootRunRelabelCleanConfig) -> Self {
        Self {
            relabeler: TraceTwoRangeFastBoundsRootRunRelabeler::new(config),
        }
    }

    pub fn config(&self) -> TraceTwoRangeFastBoundsRootRunRelabelCleanConfig {
        self.relabeler.config()
    }

    pub fn relabel<R>(
        &self,
        args: TraceTwoRangeFastBoundsRootRunRelabelCleanArgs<'_, R>,
        scratch: &mut TraceTwoRangeFastBoundsRootRunRelabelCleanScratch,
    ) -> EidosResult<TraceTwoRangeFastBoundsRootRunRelabelCleanReport>
    where
        R: ComponentRunSpanMutEntry,
    {
        self.relabeler.relabel(args, scratch)
    }
}

impl Default for TraceTwoRangeFastBoundsRootRunRelabelCleaner {
    fn default() -> Self {
        Self::new(TraceTwoRangeFastBoundsRootRunRelabelConfig::default())
    }
}

impl TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleaner {
    pub fn new(config: TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanConfig {
        self.config
    }

    pub fn relabel<R>(
        &self,
        args: TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanArgs<'_, R>,
        scratch: &mut TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanScratch,
    ) -> EidosResult<TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleanReport>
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
        let relabel = TraceTwoRangeFastBoundsRootRunRelabelCleaner::new(self.config).relabel(
            TraceTwoRangeFastBoundsRootRunRelabelArgs {
                runs: args.runs,
                top_run_len: args.top_run_len,
                bottom_label_offset: args.bottom_label_offset,
                parent: args.parent,
                width: args.width,
                height: args.height,
                top_x0: args.top_x0,
                top_y0: args.top_y0,
                top_x1: args.top_x1,
                top_y1: args.top_y1,
                top_pixels: args.top_pixels,
                top_touched_roots: args.top_touched_roots,
                top_root_runs: args.top_root_runs,
                bottom_x0: args.bottom_x0,
                bottom_y0: args.bottom_y0,
                bottom_x1: args.bottom_x1,
                bottom_y1: args.bottom_y1,
                bottom_pixels: args.bottom_pixels,
                bottom_touched_roots: &mut bottom_touched_roots,
                bottom_root_runs: args.bottom_root_runs,
                root_run_heads: args.root_run_heads,
                root_run_tails: args.root_run_tails,
                root_run_next: args.root_run_next,
            },
            &mut scratch.relabel,
        )?;
        let bottom_touched_root_count = bottom_touched_roots.len();
        *args.bottom_touched_roots = bottom_touched_roots;
        Ok(TraceTwoRangeFastBoundsRootRunRelabelBottomDrainReport {
            relabel,
            bottom_touched_root_count,
        })
    }
}

impl Default for TraceTwoRangeFastBoundsRootRunRelabelBottomDrainCleaner {
    fn default() -> Self {
        Self::new(TraceTwoRangeFastBoundsRootRunRelabelConfig::default())
    }
}

impl ComponentRunEntryRelabelBoundsRunCollector {
    pub fn new(config: ComponentRunEntryRelabelBoundsRunCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryRelabelBoundsRunCollectConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryRelabelBoundsRunCollectArgs<'_, R>,
        scratch: &mut ComponentRunEntryRelabelBoundsRunCollectScratch,
    ) -> EidosResult<ComponentRunEntryRelabelBoundsRunCollectReport> {
        let label_count = args.pixels.len();
        if args.x0.len() < label_count
            || args.y0.len() < label_count
            || args.x1.len() < label_count
            || args.y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry relabel bounds run arrays are inconsistent",
            });
        }
        if self.config.validate_runs {
            for run in args.runs.iter().copied() {
                let label = run.component_label().saturating_add(args.label_offset);
                if label >= args.parent.len() {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "component run entry relabel bounds run parent table is smaller than run labels",
                    });
                }
                let root = if args.labels_compressed {
                    args.parent[label]
                } else {
                    component_label_find_readonly(args.parent, label)
                };
                if root >= label_count {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "component run entry relabel bounds run root exceeds bounds arrays",
                    });
                }
            }
        }

        scratch.root_runs.clear();
        let run_count = args.runs.len();
        let touched_start = args.touched_roots.len();
        let mut pixels_total = 0usize;
        let mut skipped_run_count = 0usize;
        for (run_index, run) in args.runs.iter_mut().enumerate() {
            let label = run.component_label().saturating_add(args.label_offset);
            let root = if args.labels_compressed {
                args.parent[label]
            } else {
                component_label_find_readonly(args.parent, label)
            };
            run.set_component_label(root);
            let y = run.component_y();
            let x0 = run.component_x0();
            let x1 = run.component_x1();
            let pixels = x1.saturating_sub(x0);
            pixels_total = pixels_total.saturating_add(pixels);
            if args.pixels[root] == 0 {
                args.touched_roots.push(root);
                args.x0[root] = x0;
                args.y0[root] = y;
                args.x1[root] = x1;
                args.y1[root] = y.saturating_add(1);
                args.pixels[root] = pixels;
            } else {
                args.x0[root] = args.x0[root].min(x0);
                args.y0[root] = args.y0[root].min(y);
                args.x1[root] = args.x1[root].max(x1);
                args.y1[root] = args.y1[root].max(y.saturating_add(1));
                args.pixels[root] = args.pixels[root].saturating_add(pixels);
            }

            if x0 >= x1 || y >= args.frame_height {
                skipped_run_count = skipped_run_count.saturating_add(1);
                continue;
            }
            scratch.root_runs.push(ComponentRootRunSpan {
                run_index,
                root,
                y,
                x0,
                x1,
            });
        }

        Ok(ComponentRunEntryRelabelBoundsRunCollectReport {
            run_count,
            touched_root_count: args.touched_roots.len().saturating_sub(touched_start),
            emitted_run_count: scratch.root_runs.len(),
            skipped_run_count,
            pixels: pixels_total,
        })
    }
}

impl Default for ComponentRunEntryRelabelBoundsRunCollector {
    fn default() -> Self {
        Self::new(ComponentRunEntryRelabelBoundsRunCollectConfig::default())
    }
}

impl TraceComponentRunRelabelBoundsRunCollector {
    pub fn new(config: TraceComponentRunRelabelBoundsRunCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRelabelBoundsRunCollectConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunRelabelBoundsRunCollectArgs<'_, R>,
        scratch: &mut TraceComponentRunRelabelBoundsRunCollectScratch,
    ) -> EidosResult<TraceComponentRunRelabelBoundsRunCollectReport> {
        let mut collect_scratch = ComponentRunEntryRelabelBoundsRunCollectScratch {
            root_runs: std::mem::take(&mut scratch.root_runs),
        };
        let report = ComponentRunEntryRelabelBoundsRunCollector::new(self.config).apply(
            ComponentRunEntryRelabelBoundsRunCollectArgs {
                runs: args.runs,
                label_offset: args.label_offset,
                parent: args.parent,
                labels_compressed: args.labels_compressed,
                frame_height: args.frame_height,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                touched_roots: args.touched_roots,
            },
            &mut collect_scratch,
        )?;
        scratch.root_runs = collect_scratch.root_runs;
        Ok(report)
    }
}

impl Default for TraceComponentRunRelabelBoundsRunCollector {
    fn default() -> Self {
        Self::new(TraceComponentRunRelabelBoundsRunCollectConfig::default())
    }
}

impl TraceComponentRunRelabelBoundsSpanCollector {
    pub fn new(config: TraceComponentRunRelabelBoundsSpanCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRelabelBoundsSpanCollectConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunRelabelBoundsSpanCollectArgs<'_, R>,
        scratch: &mut TraceComponentRunRelabelBoundsSpanCollectScratch,
    ) -> EidosResult<TraceComponentRunRelabelBoundsSpanCollectReport> {
        let TraceComponentRunRelabelBoundsSpanCollectArgs {
            runs,
            label_offset,
            parent,
            labels_compressed,
            frame_height,
            x0,
            y0,
            x1,
            y1,
            pixels,
            touched_roots,
        } = args;
        let touched_start = touched_roots.len();
        let report = TraceComponentRunRelabelBoundsRunCollector::new(self.config).apply(
            TraceComponentRunRelabelBoundsRunCollectArgs {
                runs,
                label_offset,
                parent,
                labels_compressed,
                frame_height,
                x0,
                y0,
                x1,
                y1,
                pixels,
                touched_roots,
            },
            &mut scratch.collect,
        )?;
        let touched_end = touched_roots.len();
        Ok(TraceComponentRunRelabelBoundsSpanCollectReport {
            run_count: report.run_count,
            touched_start,
            touched_end,
            touched_root_count: report.touched_root_count,
            emitted_run_count: report.emitted_run_count,
            skipped_run_count: report.skipped_run_count,
            pixels: report.pixels,
            root_run_count: scratch.collect.root_runs.len(),
        })
    }
}

impl Default for TraceComponentRunRelabelBoundsSpanCollector {
    fn default() -> Self {
        Self::new(TraceComponentRunRelabelBoundsSpanCollectConfig::default())
    }
}

impl TraceComponentRunRelabelBoundsSpanCleanCollector {
    pub fn new(config: TraceComponentRunRelabelBoundsSpanCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRelabelBoundsSpanCleanConfig {
        self.config
    }

    pub fn collect<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunRelabelBoundsSpanCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRelabelBoundsSpanCleanScratch,
    ) -> EidosResult<TraceComponentRunRelabelBoundsSpanCleanReport> {
        TraceComponentRunRelabelBoundsSpanCollector::new(self.config)
            .apply(args, &mut scratch.collect)
    }

    pub fn collect_with_root_runs<R, F>(
        &self,
        args: TraceComponentRunRelabelBoundsSpanCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRelabelBoundsSpanCleanScratch,
        consume_root_runs: F,
    ) -> EidosResult<TraceComponentRunRelabelBoundsSpanCleanReport>
    where
        R: ComponentRunSpanMutEntry,
        F: FnOnce(
            &TraceComponentRunRelabelBoundsSpanCleanReport,
            &[ComponentRootRunSpan],
            &[usize],
        ),
    {
        let TraceComponentRunRelabelBoundsSpanCollectArgs {
            runs,
            label_offset,
            parent,
            labels_compressed,
            frame_height,
            x0,
            y0,
            x1,
            y1,
            pixels,
            touched_roots,
        } = args;
        let report = self.collect(
            TraceComponentRunRelabelBoundsSpanCleanArgs {
                runs,
                label_offset,
                parent,
                labels_compressed,
                frame_height,
                x0,
                y0,
                x1,
                y1,
                pixels,
                touched_roots,
            },
            scratch,
        )?;
        let root_runs = std::mem::take(&mut scratch.collect.collect.root_runs);
        consume_root_runs(
            &report,
            &root_runs,
            &touched_roots[report.touched_start..report.touched_end],
        );
        scratch.collect.collect.root_runs = root_runs;
        Ok(report)
    }
}

impl Default for TraceComponentRunRelabelBoundsSpanCleanCollector {
    fn default() -> Self {
        Self::new(TraceComponentRunRelabelBoundsSpanCleanConfig::default())
    }
}

impl TraceComponentRunRootRelabeler {
    pub fn new(config: TraceComponentRunRootRelabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootRelabelConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunRootRelabelArgs<'_, R>,
        scratch: &mut TraceComponentRunRootRelabelScratch,
    ) -> EidosResult<TraceComponentRunRootRelabelReport> {
        let _ = self.config;
        let TraceComponentRunRootRelabelArgs {
            runs,
            label_offset,
            parent,
            compress_parent,
            labels_compressed,
            frame_height,
            bounds,
            packed_runs,
        } = args;

        let mut report = TraceComponentRunRootRelabelReport {
            run_count: runs.len(),
            ..TraceComponentRunRootRelabelReport::default()
        };

        if compress_parent {
            for label in 0..parent.len() {
                let root = component_label_find_compress(parent, label);
                parent[label] = root;
            }
            report.compressed_label_count = parent.len();
        }

        match bounds {
            Some(bounds) => {
                let TraceComponentRunRootRelabelBoundsArgs {
                    x0,
                    y0,
                    x1,
                    y1,
                    pixels,
                    touched_roots,
                } = bounds;
                let before_touched = touched_roots.len();
                let collect = TraceComponentRunRelabelBoundsRunCollector::default().apply(
                    TraceComponentRunRelabelBoundsRunCollectArgs {
                        runs,
                        label_offset,
                        parent,
                        labels_compressed,
                        frame_height,
                        x0,
                        y0,
                        x1,
                        y1,
                        pixels,
                        touched_roots,
                    },
                    &mut scratch.collect,
                )?;
                report.touched_root_count = touched_roots.len().saturating_sub(before_touched);
                report.pixels = collect.pixels;
                if let Some(packed_runs) = packed_runs {
                    append_packed_component_runs(runs, packed_runs);
                    report.packed_run_count = runs.len();
                }
            }
            None => {
                for run in runs.iter_mut() {
                    let raw_label = run.component_label().saturating_add(label_offset);
                    let root = if labels_compressed {
                        parent[raw_label]
                    } else {
                        component_label_find_readonly(parent, raw_label)
                    };
                    run.set_component_label(root);
                }
                if let Some(packed_runs) = packed_runs {
                    append_packed_component_runs(runs, packed_runs);
                    report.packed_run_count = runs.len();
                }
            }
        }

        Ok(report)
    }
}

impl Default for TraceComponentRunRootRelabeler {
    fn default() -> Self {
        Self::new(TraceComponentRunRootRelabelConfig)
    }
}

impl TraceComponentRunRootRelabelCleanRelabeler {
    pub fn new(config: TraceComponentRunRootRelabelCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootRelabelCleanConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunRootRelabelCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootRelabelCleanScratch,
    ) -> EidosResult<TraceComponentRunRootRelabelCleanReport> {
        TraceComponentRunRootRelabeler::new(self.config).apply(args, &mut scratch.relabel)
    }

    pub fn apply_with_root_runs<R, F>(
        &self,
        args: TraceComponentRunRootRelabelCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootRelabelCleanScratch,
        consume_root_runs: F,
    ) -> EidosResult<TraceComponentRunRootRelabelCleanReport>
    where
        R: ComponentRunSpanMutEntry,
        F: FnOnce(&TraceComponentRunRootRelabelCleanReport, &[ComponentRootRunSpan], &[usize]),
    {
        let TraceComponentRunRootRelabelArgs {
            runs,
            label_offset,
            parent,
            compress_parent,
            labels_compressed,
            frame_height,
            bounds,
            packed_runs,
        } = args;
        match bounds {
            Some(bounds) => {
                let TraceComponentRunRootRelabelBoundsArgs {
                    x0,
                    y0,
                    x1,
                    y1,
                    pixels,
                    touched_roots,
                } = bounds;
                let touched_start = touched_roots.len();
                let report = self.apply(
                    TraceComponentRunRootRelabelCleanArgs {
                        runs,
                        label_offset,
                        parent,
                        compress_parent,
                        labels_compressed,
                        frame_height,
                        bounds: Some(TraceComponentRunRootRelabelBoundsArgs {
                            x0,
                            y0,
                            x1,
                            y1,
                            pixels,
                            touched_roots,
                        }),
                        packed_runs,
                    },
                    scratch,
                )?;
                let root_runs = std::mem::take(&mut scratch.relabel.collect.root_runs);
                consume_root_runs(
                    &report,
                    &root_runs,
                    &touched_roots[touched_start..touched_roots.len()],
                );
                scratch.relabel.collect.root_runs = root_runs;
                Ok(report)
            }
            None => {
                let report = self.apply(
                    TraceComponentRunRootRelabelCleanArgs {
                        runs,
                        label_offset,
                        parent,
                        compress_parent,
                        labels_compressed,
                        frame_height,
                        bounds: None,
                        packed_runs,
                    },
                    scratch,
                )?;
                consume_root_runs(&report, &[], &[]);
                Ok(report)
            }
        }
    }
}

impl Default for TraceComponentRunRootRelabelCleanRelabeler {
    fn default() -> Self {
        Self::new(TraceComponentRunRootRelabelConfig)
    }
}

impl ComponentRunRootChainBuilder {
    pub fn new(config: ComponentRunRootChainBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRootChainBuildConfig {
        self.config
    }

    pub fn build<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunRootChainBuildArgs<'_, R>,
        scratch: &mut ComponentRunRootChainBuildScratch,
    ) -> ComponentRunRootChainBuildReport {
        let _ = self.config;
        args.run_heads.clear();
        args.run_tails.clear();
        args.run_next.clear();
        args.run_heads.resize(args.label_count, args.no_run);
        args.run_tails.resize(args.label_count, args.no_run);
        args.run_next.resize(args.runs.len(), args.no_run);
        scratch.touched_roots.clear();
        if scratch.seen_roots.len() < args.label_count {
            scratch.seen_roots.resize(args.label_count, 0);
        }

        let mut report = ComponentRunRootChainBuildReport {
            run_count: args.runs.len(),
            ..ComponentRunRootChainBuildReport::default()
        };

        for (run_index, run) in args.runs.iter().copied().enumerate() {
            let root = run.component_label();
            if root >= args.label_count {
                report.skipped_run_count = report.skipped_run_count.saturating_add(1);
                continue;
            }
            if scratch.seen_roots[root] == 0 {
                scratch.seen_roots[root] = 1;
                scratch.touched_roots.push(root);
            }
            let tail = args.run_tails[root];
            if tail == args.no_run {
                args.run_heads[root] = run_index;
            } else {
                args.run_next[tail] = run_index;
            }
            args.run_tails[root] = run_index;
            report.linked_run_count = report.linked_run_count.saturating_add(1);
        }

        report.active_root_count = scratch.touched_roots.len();
        for root in scratch.touched_roots.iter().copied() {
            scratch.seen_roots[root] = 0;
        }
        report
    }
}

impl Default for ComponentRunRootChainBuilder {
    fn default() -> Self {
        Self::new(ComponentRunRootChainBuildConfig)
    }
}

impl ComponentTouchedRootListBuilder {
    pub fn new(config: ComponentTouchedRootListBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentTouchedRootListBuildConfig {
        self.config
    }

    pub fn build(
        &self,
        args: ComponentTouchedRootListBuildArgs<'_>,
        _scratch: &mut ComponentTouchedRootListBuildScratch,
    ) -> ComponentTouchedRootListBuildReport {
        if self.config.clear_touched_roots {
            args.touched_roots.clear();
        }

        let limit = args.parent.len().min(args.pixels.len());
        let mut report = ComponentTouchedRootListBuildReport {
            label_count: args.parent.len(),
            ..ComponentTouchedRootListBuildReport::default()
        };

        for root in 0..limit {
            if args.pixels[root] != 0 && args.parent[root] == root {
                args.touched_roots.push(root);
                report.touched_root_count = report.touched_root_count.saturating_add(1);
            } else {
                report.skipped_label_count = report.skipped_label_count.saturating_add(1);
            }
        }
        report.skipped_label_count = report
            .skipped_label_count
            .saturating_add(args.parent.len().saturating_sub(limit));

        report
    }
}

impl Default for ComponentTouchedRootListBuilder {
    fn default() -> Self {
        Self::new(ComponentTouchedRootListBuildConfig::default())
    }
}

impl ComponentTouchedRootListBuildCleaner {
    pub fn new(config: ComponentTouchedRootListBuildCleanConfig) -> Self {
        Self {
            builder: ComponentTouchedRootListBuilder::new(config),
        }
    }

    pub fn config(&self) -> ComponentTouchedRootListBuildCleanConfig {
        self.builder.config()
    }

    pub fn build(
        &self,
        args: ComponentTouchedRootListBuildCleanArgs<'_>,
        scratch: &mut ComponentTouchedRootListBuildCleanScratch,
    ) -> ComponentTouchedRootListBuildCleanReport {
        self.builder.build(args, scratch)
    }
}

impl Default for ComponentTouchedRootListBuildCleaner {
    fn default() -> Self {
        Self::new(ComponentTouchedRootListBuildConfig::default())
    }
}

impl ComponentTouchedRootListDrainer {
    pub fn new(config: ComponentTouchedRootListDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentTouchedRootListDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: ComponentTouchedRootListDrainArgs<'_>,
        _scratch: &mut ComponentTouchedRootListDrainScratch,
    ) -> ComponentTouchedRootListDrainReport {
        ComponentTouchedRootListDrainReport {
            touched_roots: std::mem::take(args.touched_roots),
        }
    }
}

impl Default for ComponentTouchedRootListDrainer {
    fn default() -> Self {
        Self::new(ComponentTouchedRootListDrainConfig)
    }
}

impl ComponentTouchedRootListDrainCleaner {
    pub fn new(config: ComponentTouchedRootListDrainCleanConfig) -> Self {
        Self {
            drainer: ComponentTouchedRootListDrainer::new(config),
        }
    }

    pub fn config(&self) -> ComponentTouchedRootListDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: ComponentTouchedRootListDrainCleanArgs<'_>,
        scratch: &mut ComponentTouchedRootListDrainCleanScratch,
    ) -> ComponentTouchedRootListDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for ComponentTouchedRootListDrainCleaner {
    fn default() -> Self {
        Self::new(ComponentTouchedRootListDrainConfig)
    }
}

impl ComponentTouchedRootListRefresher {
    pub fn new(config: ComponentTouchedRootListRefreshConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentTouchedRootListRefreshConfig {
        self.config
    }

    pub fn refresh(
        &self,
        args: ComponentTouchedRootListRefreshArgs<'_>,
        scratch: &mut ComponentTouchedRootListRefreshScratch,
    ) -> ComponentTouchedRootListRefreshReport {
        if !self.config.build_from_bounds {
            let label_count = args.parent.len();
            args.touched_roots.clear();
            return ComponentTouchedRootListRefreshReport {
                label_count,
                ..ComponentTouchedRootListRefreshReport::default()
            };
        }

        if self.config.reuse_existing && !args.touched_roots.is_empty() {
            let label_count = args.parent.len();
            let parent = args.parent;
            let pixels = args.pixels;
            let mut skipped_label_count = 0usize;
            args.touched_roots.retain(|&root| {
                let keep = root < parent.len()
                    && root < pixels.len()
                    && parent[root] == root
                    && pixels[root] != 0;
                if !keep {
                    skipped_label_count = skipped_label_count.saturating_add(1);
                }
                keep
            });
            return ComponentTouchedRootListRefreshReport {
                label_count,
                touched_root_count: args.touched_roots.len(),
                skipped_label_count,
                reused_existing: true,
                built_from_bounds: true,
            };
        }

        let build = ComponentTouchedRootListBuilder::new(ComponentTouchedRootListBuildConfig {
            clear_touched_roots: true,
        })
        .build(
            ComponentTouchedRootListBuildArgs {
                parent: args.parent,
                pixels: args.pixels,
                touched_roots: args.touched_roots,
            },
            &mut scratch.build,
        );
        ComponentTouchedRootListRefreshReport {
            label_count: build.label_count,
            touched_root_count: build.touched_root_count,
            skipped_label_count: build.skipped_label_count,
            reused_existing: false,
            built_from_bounds: true,
        }
    }
}

impl Default for ComponentTouchedRootListRefresher {
    fn default() -> Self {
        Self::new(ComponentTouchedRootListRefreshConfig::default())
    }
}

impl ComponentTouchedRootListRefreshCleaner {
    pub fn new(config: ComponentTouchedRootListRefreshCleanConfig) -> Self {
        Self {
            refresher: ComponentTouchedRootListRefresher::new(config),
        }
    }

    pub fn config(&self) -> ComponentTouchedRootListRefreshCleanConfig {
        self.refresher.config()
    }

    pub fn refresh(
        &self,
        args: ComponentTouchedRootListRefreshCleanArgs<'_>,
        scratch: &mut ComponentTouchedRootListRefreshCleanScratch,
    ) -> ComponentTouchedRootListRefreshCleanReport {
        self.refresher.refresh(args, scratch)
    }
}

impl Default for ComponentTouchedRootListRefreshCleaner {
    fn default() -> Self {
        Self::new(ComponentTouchedRootListRefreshConfig::default())
    }
}

impl TraceComponentRunRootChainBuildCleaner {
    pub fn new(config: TraceComponentRunRootChainBuildCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootChainBuildCleanConfig {
        self.config
    }

    pub fn build<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunRootChainBuildCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootChainBuildCleanScratch,
    ) -> TraceComponentRunRootChainBuildCleanReport {
        ComponentRunRootChainBuilder::new(self.config).build(args, &mut scratch.build)
    }
}

impl Default for TraceComponentRunRootChainBuildCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRootChainBuildConfig)
    }
}

impl TraceComponentRunRootChainBuildMaybeCleaner {
    pub fn new(config: TraceComponentRunRootChainBuildMaybeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootChainBuildMaybeConfig {
        self.config
    }

    pub fn should_build(&self) -> bool {
        self.config.root_run_labels
            && self.config.relabel_bounds
            && !self.config.relabel_chains
            && !self.config.relabel_geom
            && !self.config.relabel_extrema
            && !self.config.post_compact
            && self.config.build_fast_chains
    }

    pub fn build<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunRootChainBuildMaybeArgs<'_, R>,
        scratch: &mut TraceComponentRunRootChainBuildMaybeScratch,
    ) -> TraceComponentRunRootChainBuildMaybeReport {
        if !self.should_build() {
            return TraceComponentRunRootChainBuildMaybeReport::default();
        }

        let build = TraceComponentRunRootChainBuildCleaner::default().build(
            TraceComponentRunRootChainBuildCleanArgs {
                runs: args.runs,
                label_count: args.label_count,
                no_run: args.no_run,
                run_heads: args.run_heads,
                run_tails: args.run_tails,
                run_next: args.run_next,
            },
            &mut scratch.build,
        );
        TraceComponentRunRootChainBuildMaybeReport { built: true, build }
    }
}

impl Default for TraceComponentRunRootChainBuildMaybeCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunRootChainBuildMaybeConfig::default())
    }
}

impl TraceComponentRunReadyStateResolver {
    pub fn new(config: TraceComponentRunReadyStateResolveConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunReadyStateResolveConfig {
        self.config
    }

    pub fn resolve(
        &self,
        args: TraceComponentRunReadyStateResolveArgs<'_>,
        _scratch: &mut TraceComponentRunReadyStateResolveScratch,
    ) -> TraceComponentRunReadyStateResolveReport {
        let prebuild = if self.config.relabel_geom {
            *args.geom_ready = true;
            *args.chains_ready = false;
            *args.extrema_ready = !self.config.skip_geom_extrema_ready;
            TraceComponentRunReadyStatePrebuild::None
        } else if self.config.relabel_extrema {
            *args.geom_ready = false;
            *args.chains_ready = false;
            *args.extrema_ready = true;
            TraceComponentRunReadyStatePrebuild::None
        } else if self.config.relabel_chains || self.config.built_fast_chains {
            *args.geom_ready = false;
            *args.chains_ready = true;
            *args.extrema_ready = false;
            TraceComponentRunReadyStatePrebuild::None
        } else if self.config.prebuild_geom {
            TraceComponentRunReadyStatePrebuild::Geometry
        } else if self.config.prebuild_chains {
            TraceComponentRunReadyStatePrebuild::Chains
        } else {
            *args.geom_ready = false;
            *args.chains_ready = false;
            *args.extrema_ready = false;
            TraceComponentRunReadyStatePrebuild::None
        };

        TraceComponentRunReadyStateResolveReport {
            geom_ready: *args.geom_ready,
            chains_ready: *args.chains_ready,
            extrema_ready: *args.extrema_ready,
            prebuild,
        }
    }
}

impl Default for TraceComponentRunReadyStateResolver {
    fn default() -> Self {
        Self::new(TraceComponentRunReadyStateResolveConfig::default())
    }
}

impl TraceComponentRunReadyStateResolveCleaner {
    pub fn new(config: TraceComponentRunReadyStateResolveCleanConfig) -> Self {
        Self {
            resolver: TraceComponentRunReadyStateResolver::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunReadyStateResolveCleanConfig {
        self.resolver.config()
    }

    pub fn resolve(
        &self,
        args: TraceComponentRunReadyStateResolveCleanArgs<'_>,
        scratch: &mut TraceComponentRunReadyStateResolveCleanScratch,
    ) -> TraceComponentRunReadyStateResolveCleanReport {
        self.resolver.resolve(args, scratch)
    }
}

impl Default for TraceComponentRunReadyStateResolveCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunReadyStateResolveConfig::default())
    }
}

impl TraceComponentRunReadyStateFinalizer {
    pub fn new(config: TraceComponentRunReadyStateFinalizeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunReadyStateFinalizeConfig {
        self.config
    }

    pub fn finalize(
        &self,
        args: TraceComponentRunReadyStateFinalizeArgs<'_>,
        scratch: &mut TraceComponentRunReadyStateFinalizeScratch,
    ) -> TraceComponentRunReadyStateFinalizeReport {
        if self.config.mark_bounds_ready {
            *args.bounds_ready = true;
        }
        let resolve =
            TraceComponentRunReadyStateResolver::new(TraceComponentRunReadyStateResolveConfig {
                relabel_geom: self.config.relabel_geom,
                relabel_extrema: self.config.relabel_extrema,
                relabel_chains: self.config.relabel_chains,
                built_fast_chains: self.config.built_fast_chains,
                prebuild_geom: self.config.prebuild_geom,
                prebuild_chains: self.config.prebuild_chains,
                skip_geom_extrema_ready: self.config.skip_geom_extrema_ready,
            })
            .resolve(
                TraceComponentRunReadyStateResolveArgs {
                    geom_ready: args.geom_ready,
                    chains_ready: args.chains_ready,
                    extrema_ready: args.extrema_ready,
                },
                &mut scratch.resolve,
            );
        TraceComponentRunReadyStateFinalizeReport {
            resolve,
            bounds_ready: *args.bounds_ready,
        }
    }
}

impl Default for TraceComponentRunReadyStateFinalizer {
    fn default() -> Self {
        Self::new(TraceComponentRunReadyStateFinalizeConfig::default())
    }
}

impl TraceComponentRunReadyStateFinalizeCleaner {
    pub fn new(config: TraceComponentRunReadyStateFinalizeCleanConfig) -> Self {
        Self {
            finalizer: TraceComponentRunReadyStateFinalizer::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunReadyStateFinalizeCleanConfig {
        self.finalizer.config()
    }

    pub fn finalize(
        &self,
        args: TraceComponentRunReadyStateFinalizeCleanArgs<'_>,
        scratch: &mut TraceComponentRunReadyStateFinalizeCleanScratch,
    ) -> TraceComponentRunReadyStateFinalizeCleanReport {
        self.finalizer.finalize(args, scratch)
    }
}

impl Default for TraceComponentRunReadyStateFinalizeCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunReadyStateFinalizeConfig::default())
    }
}

impl ComponentRunRootChainAppender {
    pub fn new(config: ComponentRunRootChainAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRootChainAppendConfig {
        self.config
    }

    pub fn append(
        &self,
        args: ComponentRunRootChainAppendArgs<'_>,
        _scratch: &mut ComponentRunRootChainAppendScratch,
    ) -> ComponentRunRootChainAppendReport {
        let _ = self.config;
        if args.root >= args.run_heads.len()
            || args.root >= args.run_tails.len()
            || args.run_index >= args.run_next.len()
        {
            return ComponentRunRootChainAppendReport { appended: false };
        }
        args.run_next[args.run_index] = args.no_run;
        let tail = args.run_tails[args.root];
        if tail == args.no_run {
            args.run_heads[args.root] = args.run_index;
        } else if tail < args.run_next.len() {
            args.run_next[tail] = args.run_index;
        } else {
            return ComponentRunRootChainAppendReport { appended: false };
        }
        args.run_tails[args.root] = args.run_index;
        ComponentRunRootChainAppendReport { appended: true }
    }
}

impl Default for ComponentRunRootChainAppender {
    fn default() -> Self {
        Self::new(ComponentRunRootChainAppendConfig)
    }
}

impl TraceComponentRunRootChainAppendCleaner {
    pub fn new(config: TraceComponentRunRootChainAppendCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootChainAppendCleanConfig {
        self.config
    }

    pub fn append(
        &self,
        args: TraceComponentRunRootChainAppendCleanArgs<'_>,
        scratch: &mut TraceComponentRunRootChainAppendCleanScratch,
    ) -> TraceComponentRunRootChainAppendCleanReport {
        ComponentRunRootChainAppender::new(self.config).append(args, &mut scratch.append)
    }
}

impl Default for TraceComponentRunRootChainAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRootChainAppendConfig)
    }
}

impl TraceComponentRootRunSpanChainAppender {
    pub fn new(config: TraceComponentRootRunSpanChainAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRootRunSpanChainAppendConfig {
        self.config
    }

    pub fn append(
        &self,
        args: TraceComponentRootRunSpanChainAppendArgs<'_>,
        scratch: &mut TraceComponentRootRunSpanChainAppendScratch,
    ) -> TraceComponentRootRunSpanChainAppendReport {
        let _ = self.config;
        let mut report = TraceComponentRootRunSpanChainAppendReport {
            run_count: args.root_runs.len(),
            ..TraceComponentRootRunSpanChainAppendReport::default()
        };
        for span in args.root_runs.iter().copied() {
            let run_index = span.run_index.saturating_add(args.run_index_offset);
            let appended = ComponentRunRootChainAppender::default()
                .append(
                    ComponentRunRootChainAppendArgs {
                        root: span.root,
                        run_index,
                        no_run: args.no_run,
                        run_heads: args.run_heads,
                        run_tails: args.run_tails,
                        run_next: args.run_next,
                    },
                    &mut scratch.append,
                )
                .appended;
            if appended {
                report.appended_count = report.appended_count.saturating_add(1);
            } else {
                report.skipped_count = report.skipped_count.saturating_add(1);
            }
        }
        report
    }
}

impl Default for TraceComponentRootRunSpanChainAppender {
    fn default() -> Self {
        Self::new(TraceComponentRootRunSpanChainAppendConfig)
    }
}

impl TraceComponentRootRunSpanChainAppendCleaner {
    pub fn new(config: TraceComponentRootRunSpanChainAppendCleanConfig) -> Self {
        Self {
            appender: TraceComponentRootRunSpanChainAppender::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRootRunSpanChainAppendCleanConfig {
        self.appender.config()
    }

    pub fn append(
        &self,
        args: TraceComponentRootRunSpanChainAppendCleanArgs<'_>,
        scratch: &mut TraceComponentRootRunSpanChainAppendCleanScratch,
    ) -> TraceComponentRootRunSpanChainAppendCleanReport {
        self.appender.append(args, scratch)
    }
}

impl Default for TraceComponentRootRunSpanChainAppendCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRootRunSpanChainAppendConfig)
    }
}

impl TraceComponentRunPackedBufferPreparer {
    pub fn new(config: TraceComponentRunPackedBufferPrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunPackedBufferPrepareConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: TraceComponentRunPackedBufferPrepareArgs<'_>,
        _scratch: &mut TraceComponentRunPackedBufferPrepareScratch,
    ) -> TraceComponentRunPackedBufferPrepareReport {
        let should_clear = self.config.reserve_for_target || self.config.clear_when_not_reserving;
        if should_clear {
            args.packed_runs.clear();
        }
        let reserved =
            self.config.reserve_for_target && args.packed_runs.capacity() < args.target_run_count;
        if reserved {
            args.packed_runs.reserve(args.target_run_count);
        }

        TraceComponentRunPackedBufferPrepareReport {
            target_run_count: args.target_run_count,
            cleared: should_clear,
            reserved,
            capacity_after: args.packed_runs.capacity(),
        }
    }
}

impl Default for TraceComponentRunPackedBufferPreparer {
    fn default() -> Self {
        Self::new(TraceComponentRunPackedBufferPrepareConfig::default())
    }
}

impl TraceComponentRunPackedBufferPrepareCleaner {
    pub fn new(config: TraceComponentRunPackedBufferPrepareCleanConfig) -> Self {
        Self {
            preparer: TraceComponentRunPackedBufferPreparer::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunPackedBufferPrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: TraceComponentRunPackedBufferPrepareCleanArgs<'_>,
        scratch: &mut TraceComponentRunPackedBufferPrepareCleanScratch,
    ) -> TraceComponentRunPackedBufferPrepareCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for TraceComponentRunPackedBufferPrepareCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunPackedBufferPrepareConfig::default())
    }
}

impl TraceComponentRunPackedWorkspacePreparer {
    pub fn new(config: TraceComponentRunPackedWorkspacePrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunPackedWorkspacePrepareConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: TraceComponentRunPackedWorkspacePrepareArgs<'_>,
        scratch: &mut TraceComponentRunPackedWorkspacePrepareScratch,
    ) -> TraceComponentRunPackedWorkspacePrepareReport {
        let touched_roots = self.config.refresh_touched_roots.then(|| {
            ComponentTouchedRootListRefresher::new(ComponentTouchedRootListRefreshConfig {
                build_from_bounds: self.config.refresh_build_from_bounds,
                reuse_existing: self.config.refresh_reuse_existing,
            })
            .refresh(
                ComponentTouchedRootListRefreshArgs {
                    parent: args.parent,
                    pixels: args.pixels,
                    touched_roots: args.touched_roots,
                },
                &mut scratch.touched_roots,
            )
        });

        let packed = TraceComponentRunPackedBufferPreparer::new(
            TraceComponentRunPackedBufferPrepareConfig {
                reserve_for_target: self.config.reserve_for_target,
                clear_when_not_reserving: self.config.clear_when_not_reserving,
            },
        )
        .prepare(
            TraceComponentRunPackedBufferPrepareArgs {
                target_run_count: args.target_run_count,
                packed_runs: args.packed_runs,
            },
            &mut scratch.packed,
        );

        TraceComponentRunPackedWorkspacePrepareReport {
            touched_roots,
            packed,
        }
    }
}

impl Default for TraceComponentRunPackedWorkspacePreparer {
    fn default() -> Self {
        Self::new(TraceComponentRunPackedWorkspacePrepareConfig::default())
    }
}

impl TraceComponentRunPackedWorkspacePrepareCleaner {
    pub fn new(config: TraceComponentRunPackedWorkspacePrepareCleanConfig) -> Self {
        Self {
            preparer: TraceComponentRunPackedWorkspacePreparer::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunPackedWorkspacePrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: TraceComponentRunPackedWorkspacePrepareCleanArgs<'_>,
        scratch: &mut TraceComponentRunPackedWorkspacePrepareCleanScratch,
    ) -> TraceComponentRunPackedWorkspacePrepareCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for TraceComponentRunPackedWorkspacePrepareCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunPackedWorkspacePrepareConfig::default())
    }
}

impl TraceFullLabelFallbackWorkspacePreparer {
    pub fn new(config: TraceFullLabelFallbackWorkspacePrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceFullLabelFallbackWorkspacePrepareConfig {
        self.config
    }

    pub fn prepare(
        &self,
        args: TraceFullLabelFallbackWorkspacePrepareArgs<'_>,
        scratch: &mut TraceFullLabelFallbackWorkspacePrepareScratch,
    ) -> TraceFullLabelFallbackWorkspacePrepareReport {
        let inline_fused_runs = args.inline_fused_runs
            && args.trace_use_post_compact_runs
            && args.frame_width <= u16::MAX as usize
            && args.frame_height <= u16::MAX as usize;
        let workspace = TraceComponentRunPackedWorkspacePreparer::new(
            TraceComponentRunPackedWorkspacePrepareConfig {
                refresh_touched_roots: args.post_compact,
                refresh_build_from_bounds: false,
                refresh_reuse_existing: false,
                reserve_for_target: inline_fused_runs,
                clear_when_not_reserving: args.post_compact,
            },
        )
        .prepare(
            TraceComponentRunPackedWorkspacePrepareArgs {
                parent: args.parent,
                pixels: args.pixels,
                touched_roots: args.touched_roots,
                target_run_count: args.run_count,
                packed_runs: args.packed_runs,
            },
            &mut scratch.workspace,
        );

        TraceFullLabelFallbackWorkspacePrepareReport {
            refreshed_touched_roots: args.post_compact,
            inline_fused_runs,
            packed: workspace.packed,
        }
    }
}

impl Default for TraceFullLabelFallbackWorkspacePreparer {
    fn default() -> Self {
        Self::new(TraceFullLabelFallbackWorkspacePrepareConfig)
    }
}

impl TraceFullLabelFallbackWorkspacePrepareCleaner {
    pub fn new(config: TraceFullLabelFallbackWorkspacePrepareCleanConfig) -> Self {
        Self {
            preparer: TraceFullLabelFallbackWorkspacePreparer::new(config),
        }
    }

    pub fn config(&self) -> TraceFullLabelFallbackWorkspacePrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare(
        &self,
        args: TraceFullLabelFallbackWorkspacePrepareCleanArgs<'_>,
        scratch: &mut TraceFullLabelFallbackWorkspacePrepareCleanScratch,
    ) -> TraceFullLabelFallbackWorkspacePrepareCleanReport {
        self.preparer.prepare(args, scratch)
    }
}

impl Default for TraceFullLabelFallbackWorkspacePrepareCleaner {
    fn default() -> Self {
        Self::new(TraceFullLabelFallbackWorkspacePrepareConfig)
    }
}

impl TraceComponentRunWorkspaceDrainer {
    pub fn new(config: TraceComponentRunWorkspaceDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunWorkspaceDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceComponentRunWorkspaceDrainArgs<'_>,
        _scratch: &mut TraceComponentRunWorkspaceDrainScratch,
    ) -> TraceComponentRunWorkspaceDrainReport {
        TraceComponentRunWorkspaceDrainReport {
            packed_runs: std::mem::take(args.packed_runs),
            touched_roots: std::mem::take(args.touched_roots),
            root_run_heads: std::mem::take(args.root_run_heads),
            root_run_tails: std::mem::take(args.root_run_tails),
            root_run_next: std::mem::take(args.root_run_next),
        }
    }
}

impl Default for TraceComponentRunWorkspaceDrainer {
    fn default() -> Self {
        Self::new(TraceComponentRunWorkspaceDrainConfig)
    }
}

impl TraceComponentRunWorkspaceDrainCleaner {
    pub fn new(config: TraceComponentRunWorkspaceDrainCleanConfig) -> Self {
        Self {
            drainer: TraceComponentRunWorkspaceDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunWorkspaceDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceComponentRunWorkspaceDrainCleanArgs<'_>,
        scratch: &mut TraceComponentRunWorkspaceDrainCleanScratch,
    ) -> TraceComponentRunWorkspaceDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceComponentRunWorkspaceDrainCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunWorkspaceDrainConfig)
    }
}

impl ComponentRunPackedAppender {
    pub fn new(config: ComponentRunPackedAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunPackedAppendConfig {
        self.config
    }

    pub fn append<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunPackedAppendArgs<'_, R>,
        _scratch: &mut ComponentRunPackedAppendScratch,
    ) -> ComponentRunPackedAppendReport {
        let _ = self.config;
        let run = args.run;
        args.dst.push(PackedComponentRun {
            y: run.component_y() as u16,
            x0: run.component_x0() as u16,
            x1: run.component_x1() as u16,
            label: args.label as u32,
        });
        ComponentRunPackedAppendReport { appended: true }
    }
}

impl Default for ComponentRunPackedAppender {
    fn default() -> Self {
        Self::new(ComponentRunPackedAppendConfig)
    }
}

impl TraceComponentRunPackedAppendCleaner {
    pub fn new(config: TraceComponentRunPackedAppendCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunPackedAppendCleanConfig {
        self.config
    }

    pub fn append<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunPackedAppendCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunPackedAppendCleanScratch,
    ) -> TraceComponentRunPackedAppendCleanReport {
        ComponentRunPackedAppender::new(self.config).append(args, &mut scratch.append)
    }
}

impl Default for TraceComponentRunPackedAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentRunPackedAppendConfig)
    }
}

impl TraceComponentRunRootScanner {
    pub fn new(config: TraceComponentRunRootScanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootScanConfig {
        self.config
    }

    pub fn scan<R>(
        &self,
        args: TraceComponentRunRootScanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootScanScratch,
    ) -> TraceComponentRunRootScanReport
    where
        R: ComponentRunSpanMutEntry,
    {
        args.spans.clear();
        let mut report = TraceComponentRunRootScanReport {
            run_count: args.runs.len(),
            ..TraceComponentRunRootScanReport::default()
        };
        let resolver = TraceComponentRunRootResolver::new(TraceComponentRunRootResolveConfig {
            run_labels_rooted: self.config.run_labels_rooted,
            parent_labels_compressed: self.config.parent_labels_compressed,
            normalize_run_label: self.config.normalize_run_label,
        });

        for run_index in 0..args.runs.len() {
            let root = resolver
                .resolve(
                    TraceComponentRunRootResolveArgs {
                        runs: args.runs,
                        run_index,
                        parent: args.parent,
                    },
                    &mut scratch.resolve,
                )
                .root;
            if root >= args.label_count {
                report.skipped_root_count = report.skipped_root_count.saturating_add(1);
                continue;
            }
            let run = args.runs[run_index];
            if self.config.chain_runs {
                let chain = TraceComponentRunRootChainAppendCleaner::default().append(
                    ComponentRunRootChainAppendArgs {
                        root,
                        run_index,
                        no_run: args.no_run,
                        run_heads: args.run_heads,
                        run_tails: args.run_tails,
                        run_next: args.run_next,
                    },
                    &mut scratch.chain_append,
                );
                if chain.appended {
                    report.chained_count = report.chained_count.saturating_add(1);
                }
                if self.config.firstpass_extrema {
                    args.spans.push(TraceComponentRunRootScanSpan::new(
                        root,
                        run.component_y(),
                        run.component_x0(),
                        run.component_x1(),
                        false,
                    ));
                }
            } else if self.config.onepass_geom {
                args.spans.push(TraceComponentRunRootScanSpan::new(
                    root,
                    run.component_y(),
                    run.component_x0(),
                    run.component_x1(),
                    self.config.onepass_include_hull,
                ));
            } else if self.config.scan_runs_only {
                if self.config.firstpass_extrema {
                    args.spans.push(TraceComponentRunRootScanSpan::new(
                        root,
                        run.component_y(),
                        run.component_x0(),
                        run.component_x1(),
                        false,
                    ));
                }
            } else {
                if self.config.firstpass_extrema {
                    args.spans.push(TraceComponentRunRootScanSpan::new(
                        root,
                        run.component_y(),
                        run.component_x0(),
                        run.component_x1(),
                        false,
                    ));
                }
                let packed = TraceComponentRunPackedAppendCleaner::default().append(
                    ComponentRunPackedAppendArgs {
                        run,
                        label: root,
                        dst: args.packed_runs,
                    },
                    &mut scratch.packed_append,
                );
                if packed.appended {
                    report.packed_count = report.packed_count.saturating_add(1);
                }
            }
        }
        report.span_count = args.spans.len();
        report
    }
}

impl Default for TraceComponentRunRootScanner {
    fn default() -> Self {
        Self::new(TraceComponentRunRootScanConfig::default())
    }
}

impl TraceComponentRunRootScanCleaner {
    pub fn new(config: TraceComponentRunRootScanCleanConfig) -> Self {
        Self {
            scanner: TraceComponentRunRootScanner::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunRootScanCleanConfig {
        self.scanner.config()
    }

    pub fn scan<R>(
        &self,
        args: TraceComponentRunRootScanCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootScanCleanScratch,
    ) -> TraceComponentRunRootScanCleanReport
    where
        R: ComponentRunSpanMutEntry,
    {
        self.scanner.scan(args, scratch)
    }
}

impl Default for TraceComponentRunRootScanCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunRootScanConfig::default())
    }
}

impl TraceComponentRunRootBoundsScanner {
    pub fn new(config: TraceComponentRunRootBoundsScanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootBoundsScanConfig {
        self.config
    }

    pub fn scan<R>(
        &self,
        args: TraceComponentRunRootBoundsScanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootBoundsScanScratch,
    ) -> TraceComponentRunRootBoundsScanReport
    where
        R: ComponentRunSpanMutEntry,
    {
        args.new_roots.clear();
        args.spans.clear();
        let mut report = TraceComponentRunRootBoundsScanReport {
            run_count: args.runs.len(),
            ..TraceComponentRunRootBoundsScanReport::default()
        };
        let resolver = TraceComponentRunRootResolver::new(TraceComponentRunRootResolveConfig {
            run_labels_rooted: self.config.run_labels_rooted,
            parent_labels_compressed: self.config.parent_labels_compressed,
            normalize_run_label: self.config.normalize_run_label,
        });

        for run_index in 0..args.runs.len() {
            let root = resolver
                .resolve(
                    TraceComponentRunRootResolveArgs {
                        runs: args.runs,
                        run_index,
                        parent: args.parent,
                    },
                    &mut scratch.resolve,
                )
                .root;
            if root >= args.label_count {
                report.skipped_root_count = report.skipped_root_count.saturating_add(1);
                continue;
            }
            let run = args.runs[run_index];
            let bounds = TraceComponentRunRootBoundsAppendCleaner::default().append(
                ComponentRunRootBoundsAppendArgs {
                    root,
                    run,
                    active_roots: args.active_roots,
                    touched_roots: args.touched_roots,
                    x0: args.x0,
                    y0: args.y0,
                    x1: args.x1,
                    y1: args.y1,
                    pixels: args.pixels,
                },
                &mut scratch.bounds_append,
            );
            if bounds.new_root {
                args.new_roots.push(root);
            }

            if self.config.chain_runs {
                let chain = TraceComponentRunRootChainAppendCleaner::default().append(
                    ComponentRunRootChainAppendArgs {
                        root,
                        run_index,
                        no_run: args.no_run,
                        run_heads: args.run_heads,
                        run_tails: args.run_tails,
                        run_next: args.run_next,
                    },
                    &mut scratch.chain_append,
                );
                if chain.appended {
                    report.chained_count = report.chained_count.saturating_add(1);
                }
                if self.config.firstpass_extrema {
                    args.spans.push(TraceComponentRunRootScanSpan::new(
                        root,
                        run.component_y(),
                        run.component_x0(),
                        run.component_x1(),
                        false,
                    ));
                }
            } else if self.config.onepass_geom {
                args.spans.push(TraceComponentRunRootScanSpan::new(
                    root,
                    run.component_y(),
                    run.component_x0(),
                    run.component_x1(),
                    self.config.onepass_include_hull,
                ));
            } else if self.config.scan_runs_only {
                if self.config.firstpass_extrema {
                    args.spans.push(TraceComponentRunRootScanSpan::new(
                        root,
                        run.component_y(),
                        run.component_x0(),
                        run.component_x1(),
                        false,
                    ));
                }
            } else {
                if self.config.firstpass_extrema {
                    args.spans.push(TraceComponentRunRootScanSpan::new(
                        root,
                        run.component_y(),
                        run.component_x0(),
                        run.component_x1(),
                        false,
                    ));
                }
                let packed = TraceComponentRunPackedAppendCleaner::default().append(
                    ComponentRunPackedAppendArgs {
                        run,
                        label: root,
                        dst: args.packed_runs,
                    },
                    &mut scratch.packed_append,
                );
                if packed.appended {
                    report.packed_count = report.packed_count.saturating_add(1);
                }
            }
        }
        report.new_root_count = args.new_roots.len();
        report.span_count = args.spans.len();
        report
    }
}

impl Default for TraceComponentRunRootBoundsScanner {
    fn default() -> Self {
        Self::new(TraceComponentRunRootBoundsScanConfig::default())
    }
}

impl TraceComponentRunRootBoundsScanCleaner {
    pub fn new(config: TraceComponentRunRootBoundsScanCleanConfig) -> Self {
        Self {
            scanner: TraceComponentRunRootBoundsScanner::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunRootBoundsScanCleanConfig {
        self.scanner.config()
    }

    pub fn scan<R>(
        &self,
        args: TraceComponentRunRootBoundsScanCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootBoundsScanCleanScratch,
    ) -> TraceComponentRunRootBoundsScanCleanReport
    where
        R: ComponentRunSpanMutEntry,
    {
        self.scanner.scan(args, scratch)
    }
}

impl Default for TraceComponentRunRootBoundsScanCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunRootBoundsScanConfig::default())
    }
}

impl TraceComponentRunPostCompacter {
    pub fn new(config: TraceComponentRunPostCompactConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunPostCompactConfig {
        self.config
    }

    pub fn compact<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunPostCompactArgs<'_, R>,
        scratch: &mut TraceComponentRunPostCompactScratch,
    ) -> EidosResult<TraceComponentRunPostCompactReport> {
        let TraceComponentRunPostCompactArgs {
            runs,
            parent,
            width,
            height,
            x0,
            y0,
            x1,
            y1,
            pixels,
            touched_roots,
            packed_runs,
        } = args;

        packed_runs.clear();
        if packed_runs.capacity() < runs.len() {
            packed_runs.reserve(runs.len());
        }
        touched_roots.clear();

        ComponentBoundsPrepareCleaner::default().prepare(
            ComponentBoundsPrepareCleanArgs {
                label_count: parent.len(),
                x0,
                y0,
                x1,
                y1,
                pixels,
                touched_roots,
            },
            ComponentBoundsPrepareMode::Full { width, height },
            &mut scratch.bounds_prepare,
        );

        let relabel_report = TraceComponentRunRelabelBoundsSpanCleanCollector::default().collect(
            TraceComponentRunRelabelBoundsSpanCleanArgs {
                runs,
                label_offset: 0,
                parent,
                labels_compressed: false,
                frame_height: height,
                x0,
                y0,
                x1,
                y1,
                pixels,
                touched_roots,
            },
            &mut scratch.relabel_bounds,
        )?;

        for run in runs.iter().copied() {
            TraceComponentRunPackedAppendCleaner::default().append(
                TraceComponentRunPackedAppendCleanArgs {
                    run,
                    label: run.component_label(),
                    dst: packed_runs,
                },
                &mut scratch.packed_append,
            );
        }

        Ok(TraceComponentRunPostCompactReport {
            run_count: runs.len(),
            label_count: parent.len(),
            touched_root_count: relabel_report.touched_root_count,
            packed_run_count: packed_runs.len(),
        })
    }
}

impl Default for TraceComponentRunPostCompacter {
    fn default() -> Self {
        Self::new(TraceComponentRunPostCompactConfig)
    }
}

impl TraceComponentRunPostCompactCleaner {
    pub fn new(config: TraceComponentRunPostCompactCleanConfig) -> Self {
        Self {
            compacter: TraceComponentRunPostCompacter::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunPostCompactCleanConfig {
        self.compacter.config()
    }

    pub fn compact<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunPostCompactCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunPostCompactCleanScratch,
    ) -> EidosResult<TraceComponentRunPostCompactCleanReport> {
        self.compacter.compact(args, scratch)
    }
}

impl Default for TraceComponentRunPostCompactCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunPostCompactConfig)
    }
}

impl TraceComponentRunPostCompactMaybe {
    pub fn new(config: TraceComponentRunPostCompactMaybeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunPostCompactMaybeConfig {
        self.config
    }

    pub fn compact<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunPostCompactMaybeArgs<'_, R>,
        scratch: &mut TraceComponentRunPostCompactMaybeScratch,
    ) -> EidosResult<TraceComponentRunPostCompactMaybeReport> {
        if !self.config.enabled {
            return Ok(TraceComponentRunPostCompactMaybeReport::default());
        }
        let compact = TraceComponentRunPostCompacter::default().compact(
            TraceComponentRunPostCompactArgs {
                runs: args.runs,
                parent: args.parent,
                width: args.width,
                height: args.height,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                touched_roots: args.touched_roots,
                packed_runs: args.packed_runs,
            },
            &mut scratch.compact,
        )?;
        Ok(TraceComponentRunPostCompactMaybeReport {
            compacted: true,
            compact: Some(compact),
        })
    }
}

impl Default for TraceComponentRunPostCompactMaybe {
    fn default() -> Self {
        Self::new(TraceComponentRunPostCompactMaybeConfig::default())
    }
}

impl TraceComponentRunPostCompactMaybeCleaner {
    pub fn new(config: TraceComponentRunPostCompactMaybeCleanConfig) -> Self {
        Self {
            maybe: TraceComponentRunPostCompactMaybe::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunPostCompactMaybeCleanConfig {
        self.maybe.config()
    }

    pub fn compact<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunPostCompactMaybeCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunPostCompactMaybeCleanScratch,
    ) -> EidosResult<TraceComponentRunPostCompactMaybeCleanReport> {
        self.maybe.compact(args, scratch)
    }
}

impl Default for TraceComponentRunPostCompactMaybeCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunPostCompactMaybeConfig::default())
    }
}

impl ComponentRunRootBoundsAppender {
    pub fn new(config: ComponentRunRootBoundsAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunRootBoundsAppendConfig {
        self.config
    }

    pub fn append<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunRootBoundsAppendArgs<'_, R>,
        _scratch: &mut ComponentRunRootBoundsAppendScratch,
    ) -> ComponentRunRootBoundsAppendReport {
        let _ = self.config;
        let root = args.root;
        if root >= args.active_roots.len()
            || root >= args.x0.len()
            || root >= args.y0.len()
            || root >= args.x1.len()
            || root >= args.y1.len()
            || root >= args.pixels.len()
        {
            return ComponentRunRootBoundsAppendReport::default();
        }

        let run = args.run;
        let y = run.component_y();
        let x0 = run.component_x0();
        let x1 = run.component_x1();
        let pixels = x1.saturating_sub(x0);
        let new_root = args.active_roots[root] == 0;
        if new_root {
            args.active_roots[root] = 1;
            args.touched_roots.push(root);
            args.x0[root] = x0;
            args.y0[root] = y;
            args.x1[root] = x1;
            args.y1[root] = y.saturating_add(1);
            args.pixels[root] = pixels;
        } else {
            args.x0[root] = args.x0[root].min(x0);
            args.y0[root] = args.y0[root].min(y);
            args.x1[root] = args.x1[root].max(x1);
            args.y1[root] = args.y1[root].max(y.saturating_add(1));
            args.pixels[root] = args.pixels[root].saturating_add(pixels);
        }

        ComponentRunRootBoundsAppendReport {
            appended: true,
            new_root,
            pixels,
        }
    }
}

impl Default for ComponentRunRootBoundsAppender {
    fn default() -> Self {
        Self::new(ComponentRunRootBoundsAppendConfig)
    }
}

impl TraceComponentRunRootBoundsAppendCleaner {
    pub fn new(config: TraceComponentRunRootBoundsAppendCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootBoundsAppendCleanConfig {
        self.config
    }

    pub fn append<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunRootBoundsAppendCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootBoundsAppendCleanScratch,
    ) -> TraceComponentRunRootBoundsAppendCleanReport {
        ComponentRunRootBoundsAppender::new(self.config).append(args, &mut scratch.append)
    }
}

impl Default for TraceComponentRunRootBoundsAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentRunRootBoundsAppendConfig)
    }
}

fn append_packed_component_runs<R: ComponentRunSpanEntry>(
    runs: &[R],
    packed_runs: &mut Vec<PackedComponentRun>,
) {
    packed_runs.extend(runs.iter().copied().map(|run| PackedComponentRun {
        y: run.component_y() as u16,
        x0: run.component_x0() as u16,
        x1: run.component_x1() as u16,
        label: run.component_label() as u32,
    }));
}

impl ComponentRunEntryFrameRelabelBoundsRunCollector {
    pub fn new(config: ComponentRunEntryFrameRelabelBoundsRunCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryFrameRelabelBoundsRunCollectConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryFrameRelabelBoundsRunCollectArgs<'_, R>,
        scratch: &mut ComponentRunEntryFrameRelabelBoundsRunCollectScratch,
    ) -> EidosResult<ComponentRunEntryFrameRelabelBoundsRunCollectReport> {
        let label_count = args.pixels.len();
        if args.x0.len() < label_count
            || args.y0.len() < label_count
            || args.x1.len() < label_count
            || args.y1.len() < label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry frame relabel bounds run arrays are inconsistent",
            });
        }
        for run in args.runs.iter().copied() {
            let x0 = run.component_x0().min(args.width);
            let x1 = run.component_x1().min(args.width);
            if x0 >= x1 || run.component_y() >= args.height {
                continue;
            }
            let label = run.component_label();
            if label >= args.parent.len() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry frame relabel bounds run parent table is smaller than run labels",
                });
            }
            let root = if args.labels_compressed {
                args.parent[label]
            } else {
                component_label_find_readonly(args.parent, label)
            };
            if root >= label_count {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry frame relabel bounds run root exceeds bounds arrays",
                });
            }
        }

        scratch.root_runs.clear();
        let run_count = args.runs.len();
        let touched_start = args.touched_roots.len();
        let mut pixels_total = 0usize;
        let mut skipped_run_count = 0usize;
        for (run_index, run) in args.runs.iter_mut().enumerate() {
            let y = run.component_y();
            let x0 = run.component_x0().min(args.width);
            let x1 = run.component_x1().min(args.width);
            if x0 >= x1 || y >= args.height {
                skipped_run_count = skipped_run_count.saturating_add(1);
                continue;
            }
            let label = run.component_label();
            let root = if args.labels_compressed {
                args.parent[label]
            } else {
                cc_find(args.parent, label)
            };
            run.set_component_label(root);

            let pixels = x1 - x0;
            pixels_total = pixels_total.saturating_add(pixels);
            if args.pixels[root] == 0 {
                args.touched_roots.push(root);
                args.x0[root] = x0;
                args.y0[root] = y;
                args.x1[root] = x1;
                args.y1[root] = y + 1;
                args.pixels[root] = pixels;
            } else {
                args.x0[root] = args.x0[root].min(x0);
                args.y0[root] = args.y0[root].min(y);
                args.x1[root] = args.x1[root].max(x1);
                args.y1[root] = args.y1[root].max(y + 1);
                args.pixels[root] = args.pixels[root].saturating_add(pixels);
            }

            scratch.root_runs.push(ComponentRootRunSpan {
                run_index,
                root,
                y,
                x0,
                x1,
            });
        }

        Ok(ComponentRunEntryRelabelBoundsRunCollectReport {
            run_count,
            touched_root_count: args.touched_roots.len().saturating_sub(touched_start),
            emitted_run_count: scratch.root_runs.len(),
            skipped_run_count,
            pixels: pixels_total,
        })
    }
}

impl Default for ComponentRunEntryFrameRelabelBoundsRunCollector {
    fn default() -> Self {
        Self::new(ComponentRunEntryFrameRelabelBoundsRunCollectConfig)
    }
}

impl TraceComponentRunFrameRelabelBoundsRunCollector {
    pub fn new(config: TraceComponentRunFrameRelabelBoundsRunCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunFrameRelabelBoundsRunCollectConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunFrameRelabelBoundsRunCollectArgs<'_, R>,
        scratch: &mut TraceComponentRunFrameRelabelBoundsRunCollectScratch,
    ) -> EidosResult<TraceComponentRunFrameRelabelBoundsRunCollectReport> {
        let mut collect_scratch = ComponentRunEntryFrameRelabelBoundsRunCollectScratch {
            root_runs: std::mem::take(&mut scratch.root_runs),
        };
        let report = ComponentRunEntryFrameRelabelBoundsRunCollector::new(self.config).apply(
            ComponentRunEntryFrameRelabelBoundsRunCollectArgs {
                runs: args.runs,
                parent: args.parent,
                labels_compressed: args.labels_compressed,
                width: args.width,
                height: args.height,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                touched_roots: args.touched_roots,
            },
            &mut collect_scratch,
        )?;
        scratch.root_runs = collect_scratch.root_runs;
        Ok(report)
    }
}

impl Default for TraceComponentRunFrameRelabelBoundsRunCollector {
    fn default() -> Self {
        Self::new(TraceComponentRunFrameRelabelBoundsRunCollectConfig::default())
    }
}

impl ComponentRunEntryWindowRowLabeler {
    pub fn new(config: ComponentRunEntryWindowRowLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryWindowRowLabelConfig {
        self.config
    }

    pub fn apply<R, W>(
        &self,
        args: ComponentRunEntryWindowRowLabelArgs<'_, R, W>,
        scratch: &mut ComponentRunEntryWindowRowLabelScratch,
    ) -> EidosResult<ComponentRunEntryWindowRowLabelReport>
    where
        R: ComponentRunSpanMutEntry,
        W: ComponentRowRunEntry,
    {
        let row_index = args.y.saturating_sub(args.y_start);
        if row_index + 1 >= args.row_offsets.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry window row label row offsets are smaller than row index",
            });
        }
        let row_start = args.row_offsets[row_index].min(args.runs.len());
        let row_end = args.row_offsets[row_index + 1].min(args.runs.len());
        if row_start > row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry window row label offsets are not monotonic",
            });
        }

        scratch.runs.clear();
        scratch.runs.extend(
            args.runs
                .iter()
                .copied()
                .map(|run| run.to_component_run_span()),
        );
        let previous_y = args.y.saturating_sub(1);
        scratch.previous.clear();
        scratch.previous.extend(
            args.previous_runs
                .iter()
                .copied()
                .map(|run| run.to_component_run_span(previous_y)),
        );
        scratch.current.clear();

        let report = ComponentRunWindowRowLabeler::new(self.config).apply(
            ComponentRunWindowRowLabelArgs {
                runs: scratch.runs.as_mut_slice(),
                row_offsets: args.row_offsets,
                y: args.y,
                y_start: args.y_start,
                previous_runs: &mut scratch.previous,
                current_runs: &mut scratch.current,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.online,
        )?;

        for (dst, src) in args.runs[row_start..row_end]
            .iter_mut()
            .zip(scratch.runs[row_start..row_end].iter().copied())
        {
            dst.set_component_label(src.label as usize);
        }
        args.current_runs.clear();
        args.current_runs
            .extend(scratch.previous.iter().copied().map(|run| {
                W::new_component_row_run(
                    run.start_x as usize,
                    run.end_x as usize,
                    run.label as usize,
                )
            }));
        args.previous_runs.clear();
        std::mem::swap(args.previous_runs, args.current_runs);
        Ok(report)
    }
}

impl Default for ComponentRunEntryWindowRowLabeler {
    fn default() -> Self {
        Self::new(ComponentRunEntryWindowRowLabelConfig::default())
    }
}

impl ComponentRunEntryInPlaceRowLabeler {
    pub fn new(config: ComponentRunEntryInPlaceRowLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryInPlaceRowLabelConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryInPlaceRowLabelArgs<'_, R>,
        scratch: &mut ComponentRunEntryInPlaceRowLabelScratch,
    ) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport> {
        let row_index = args.y.saturating_sub(args.y_start);
        if row_index + 1 >= args.row_offsets.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label row offsets are smaller than row index",
            });
        }
        let row_start = args.row_offsets[row_index].min(args.runs.len());
        let row_end = args.row_offsets[row_index + 1].min(args.runs.len());
        if row_start > row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label offsets are not monotonic",
            });
        }
        let (prev_row_start, prev_row_end) = if row_index == 0 {
            (row_start, row_start)
        } else {
            (
                args.row_offsets[row_index - 1].min(args.runs.len()),
                args.row_offsets[row_index].min(args.runs.len()),
            )
        };
        if prev_row_start > prev_row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label previous offsets are not monotonic",
            });
        }
        self.apply_ranges(
            ComponentRunEntryInPlaceRowLabelRangeArgs {
                runs: args.runs,
                row_start,
                row_end,
                prev_row_start,
                prev_row_end,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            scratch,
        )
    }

    pub fn apply_ranges<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryInPlaceRowLabelRangeArgs<'_, R>,
        scratch: &mut ComponentRunEntryInPlaceRowLabelScratch,
    ) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport> {
        if args.prev_row_start > args.prev_row_end || args.row_start > args.row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label ranges are not monotonic",
            });
        }
        if args.prev_row_end > args.row_start || args.row_end > args.runs.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label ranges overlap or exceed runs",
            });
        }
        if args.row_start == args.row_end {
            return Ok(ComponentRunEntryInPlaceRowLabelReport {
                previous_run_count: args.prev_row_end.saturating_sub(args.prev_row_start),
                ..ComponentRunEntryInPlaceRowLabelReport::default()
            });
        }
        let runs = args.runs;
        let parent = args.parent;
        let bounds = (args.x0, args.y0, args.x1, args.y1, args.pixels);
        match (self.config.mode, bounds) {
            (ComponentRunBufferedRowLabelMode::Reuse, (None, None, None, None, None)) => {
                return label_component_run_entries_reuse_in_place(
                    self.config.online,
                    runs,
                    args.row_start,
                    args.row_end,
                    args.prev_row_start,
                    args.prev_row_end,
                    parent,
                    None,
                );
            }
            (
                ComponentRunBufferedRowLabelMode::Reuse,
                (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)),
            ) => {
                return label_component_run_entries_reuse_in_place(
                    self.config.online,
                    runs,
                    args.row_start,
                    args.row_end,
                    args.prev_row_start,
                    args.prev_row_end,
                    parent,
                    Some(ComponentRunEntryInPlaceStatsMut {
                        x0,
                        y0,
                        x1,
                        y1,
                        pixels,
                    }),
                );
            }
            (_, (x0, y0, x1, y1, pixels)) => {
                scratch.runs.clear();
                scratch.runs.extend(
                    runs[args.row_start..args.row_end]
                        .iter()
                        .copied()
                        .map(|run| run.to_component_run_span()),
                );
                scratch.previous.clear();
                scratch.previous.extend(
                    runs[args.prev_row_start..args.prev_row_end]
                        .iter()
                        .copied()
                        .map(|run| run.to_component_run_span()),
                );

                let report = ComponentRunBufferedRowLabeler::new(self.config).apply(
                    ComponentRunBufferedRowLabelArgs {
                        current_runs: scratch.runs.as_mut_slice(),
                        previous_runs: scratch.previous.as_slice(),
                        parent,
                        x0,
                        y0,
                        x1,
                        y1,
                        pixels,
                    },
                    &mut scratch.label,
                )?;
                for (dst, src) in runs[args.row_start..args.row_end]
                    .iter_mut()
                    .zip(scratch.runs.iter().copied())
                {
                    dst.set_component_label(src.label as usize);
                }
                Ok(report)
            }
        }
    }

    pub fn apply_ranges_reuse_raw_gap0<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryInPlaceRowLabelRangeArgs<'_, R>,
    ) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport> {
        if args.prev_row_start > args.prev_row_end || args.row_start > args.row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label ranges are not monotonic",
            });
        }
        if args.prev_row_end > args.row_start || args.row_end > args.runs.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label ranges overlap or exceed runs",
            });
        }
        if args.x0.is_some()
            || args.y0.is_some()
            || args.x1.is_some()
            || args.y1.is_some()
            || args.pixels.is_some()
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "specialized raw row label path does not accept bounds arrays",
            });
        }
        label_component_run_entries_reuse_raw_gap0_in_place(
            args.runs,
            args.row_start,
            args.row_end,
            args.prev_row_start,
            args.prev_row_end,
            args.parent,
        )
    }

    pub fn apply_with_events<R, S>(
        &self,
        args: ComponentRunEntryInPlaceRowLabelArgs<'_, R>,
        scratch: &mut ComponentRunEntryInPlaceRowLabelScratch,
        sink: &mut S,
    ) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport>
    where
        R: ComponentRunSpanMutEntry,
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.apply(args, scratch);
        }

        let row_index = args.y.saturating_sub(args.y_start);
        if row_index + 1 >= args.row_offsets.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label row offsets are smaller than row index",
            });
        }
        let row_start = args.row_offsets[row_index].min(args.runs.len());
        let row_end = args.row_offsets[row_index + 1].min(args.runs.len());
        if row_start > row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label offsets are not monotonic",
            });
        }
        let (prev_row_start, prev_row_end) = if row_index == 0 {
            (row_start, row_start)
        } else {
            (
                args.row_offsets[row_index - 1].min(args.runs.len()),
                args.row_offsets[row_index].min(args.runs.len()),
            )
        };
        if prev_row_start > prev_row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry in-place row label previous offsets are not monotonic",
            });
        }
        if row_start == row_end {
            return Ok(ComponentRunEntryInPlaceRowLabelReport {
                previous_run_count: prev_row_end.saturating_sub(prev_row_start),
                ..ComponentRunEntryInPlaceRowLabelReport::default()
            });
        }
        let runs = args.runs;
        let parent = args.parent;
        let bounds = (args.x0, args.y0, args.x1, args.y1, args.pixels);
        match (self.config.mode, bounds) {
            (ComponentRunBufferedRowLabelMode::Reuse, (None, None, None, None, None)) => {
                label_component_run_entries_reuse_in_place_with_events(
                    self.config.online,
                    runs,
                    row_start,
                    row_end,
                    prev_row_start,
                    prev_row_end,
                    parent,
                    None,
                    sink,
                )
            }
            (
                ComponentRunBufferedRowLabelMode::Reuse,
                (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)),
            ) => label_component_run_entries_reuse_in_place_with_events(
                self.config.online,
                runs,
                row_start,
                row_end,
                prev_row_start,
                prev_row_end,
                parent,
                Some(ComponentRunEntryInPlaceStatsMut {
                    x0,
                    y0,
                    x1,
                    y1,
                    pixels,
                }),
                sink,
            ),
            (_, (x0, y0, x1, y1, pixels)) => {
                scratch.runs.clear();
                scratch.runs.extend(
                    runs[row_start..row_end]
                        .iter()
                        .copied()
                        .map(|run| run.to_component_run_span()),
                );
                scratch.previous.clear();
                scratch.previous.extend(
                    runs[prev_row_start..prev_row_end]
                        .iter()
                        .copied()
                        .map(|run| run.to_component_run_span()),
                );

                let report = ComponentRunBufferedRowLabeler::new(self.config).apply(
                    ComponentRunBufferedRowLabelArgs {
                        current_runs: scratch.runs.as_mut_slice(),
                        previous_runs: scratch.previous.as_slice(),
                        parent,
                        x0,
                        y0,
                        x1,
                        y1,
                        pixels,
                    },
                    &mut scratch.label,
                )?;
                for (offset, src) in scratch.runs.iter().copied().enumerate() {
                    let dst = &mut runs[row_start + offset];
                    dst.set_component_label(src.label as usize);
                    let label = src.label as usize;
                    sink.run(ComponentRunLabelRunEvent {
                        run_index: row_start + offset,
                        y: src.y as usize,
                        x0: src.start_x as usize,
                        x1: src.end_x as usize,
                        label,
                        root: component_label_find_readonly(parent, label),
                    });
                }
                Ok(report)
            }
        }
    }
}

impl Default for ComponentRunEntryInPlaceRowLabeler {
    fn default() -> Self {
        Self::new(ComponentRunEntryInPlaceRowLabelConfig::default())
    }
}

struct ComponentRunEntryInPlaceStatsMut<'a> {
    x0: &'a mut Vec<usize>,
    y0: &'a mut Vec<usize>,
    x1: &'a mut Vec<usize>,
    y1: &'a mut Vec<usize>,
    pixels: &'a mut Vec<usize>,
}

fn label_component_run_entries_reuse_raw_gap0_in_place<R: ComponentRunSpanMutEntry>(
    runs: &mut [R],
    row_start: usize,
    row_end: usize,
    prev_row_start: usize,
    prev_row_end: usize,
    parent: &mut Vec<usize>,
) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport> {
    let mut report = ComponentRunEntryInPlaceRowLabelReport {
        run_count: row_end.saturating_sub(row_start),
        previous_run_count: prev_row_end.saturating_sub(prev_row_start),
        ..ComponentRunEntryInPlaceRowLabelReport::default()
    };
    if row_start == row_end {
        return Ok(report);
    }

    let (previous_area, current_area) = runs.split_at_mut(row_start);
    let previous_runs = &previous_area[prev_row_start..prev_row_end];
    let current_runs = &mut current_area[..row_end - row_start];

    if !current_runs.is_empty() && current_runs.len() == previous_runs.len() {
        report.same_candidate_row = true;
        let same = current_runs
            .iter()
            .zip(previous_runs.iter())
            .all(|(current, previous)| {
                current.component_x0() == previous.component_x0()
                    && current.component_x1() == previous.component_x1()
            });
        if same {
            report.same_hit_row = true;
            report.same_hit_run_count = current_runs.len();
            for (current, previous) in current_runs.iter_mut().zip(previous_runs.iter()) {
                current.set_component_label(previous.component_label());
            }
            return Ok(report);
        }
    }

    let mut prev_start = 0usize;
    for run in current_runs.iter_mut() {
        let run_x0 = run.component_x0();
        let run_x1 = run.component_x1();
        let mut root = usize::MAX;
        while prev_start < previous_runs.len() && previous_runs[prev_start].component_x1() < run_x0
        {
            prev_start += 1;
            report.previous_advance_count = report.previous_advance_count.saturating_add(1);
        }
        let mut prev_index = prev_start;
        while prev_index < previous_runs.len() && previous_runs[prev_index].component_x0() <= run_x1
        {
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
            let prev = previous_runs[prev_index];
            if prev.component_x1() >= run_x0 && run_x1 >= prev.component_x0() {
                report.overlap_count = report.overlap_count.saturating_add(1);
                let prev_label = prev.component_label();
                root = if root == usize::MAX {
                    prev_label
                } else {
                    report.union_count = report.union_count.saturating_add(1);
                    report.find_count = report.find_count.saturating_add(1);
                    cc_union_new_label_min_root(parent, root, prev_label)
                };
            }
            prev_index += 1;
        }
        if root == usize::MAX {
            root = parent.len();
            parent.push(root);
            report.new_label_count = report.new_label_count.saturating_add(1);
        }
        run.set_component_label(root);
    }
    Ok(report)
}

fn label_component_run_entries_reuse_in_place<R: ComponentRunSpanMutEntry>(
    config: ComponentRunOnlineLabelConfig,
    runs: &mut [R],
    row_start: usize,
    row_end: usize,
    prev_row_start: usize,
    prev_row_end: usize,
    parent: &mut Vec<usize>,
    mut stats: Option<ComponentRunEntryInPlaceStatsMut<'_>>,
) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport> {
    if prev_row_end > row_start || row_end > runs.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run entry direct row label ranges overlap or exceed runs",
        });
    }
    let mut report = ComponentRunEntryInPlaceRowLabelReport {
        run_count: row_end.saturating_sub(row_start),
        previous_run_count: prev_row_end.saturating_sub(prev_row_start),
        ..ComponentRunEntryInPlaceRowLabelReport::default()
    };
    let (previous_area, current_area) = runs.split_at_mut(row_start);
    let previous_runs = &previous_area[prev_row_start..prev_row_end];
    let current_runs = &mut current_area[..row_end - row_start];
    let merge_gap = config.merge_gap as usize;

    if config.reuse_identical_previous_row
        && !current_runs.is_empty()
        && current_runs.len() == previous_runs.len()
    {
        report.same_candidate_row = true;
        let same = current_runs
            .iter()
            .zip(previous_runs.iter())
            .all(|(current, previous)| {
                current.component_x0() == previous.component_x0()
                    && current.component_x1() == previous.component_x1()
            });
        if same {
            report.same_hit_row = true;
            report.same_hit_run_count = current_runs.len();
            for (current, previous) in current_runs.iter_mut().zip(previous_runs.iter()) {
                let prev_label = previous.component_label();
                let root = if let Some(stats) = stats.as_mut() {
                    let root = if parent[prev_label] == prev_label {
                        prev_label
                    } else {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(parent, prev_label)
                    };
                    let run_y = current.component_y();
                    let run_pixels = current
                        .component_x1()
                        .saturating_sub(current.component_x0());
                    stats.y1[root] = stats.y1[root].max(run_y.saturating_add(1));
                    stats.pixels[root] = stats.pixels[root].saturating_add(run_pixels);
                    report.bound_update_count = report.bound_update_count.saturating_add(1);
                    root
                } else {
                    prev_label
                };
                current.set_component_label(root);
            }
            return Ok(report);
        }
    }

    let mut prev_start = 0usize;
    for run in current_runs.iter_mut() {
        let run_x0 = run.component_x0();
        let run_x1 = run.component_x1();
        let mut root = usize::MAX;
        while prev_start < previous_runs.len()
            && previous_runs[prev_start]
                .component_x1()
                .saturating_add(merge_gap)
                < run_x0
        {
            prev_start += 1;
            report.previous_advance_count = report.previous_advance_count.saturating_add(1);
        }
        let mut prev_index = prev_start;
        while prev_index < previous_runs.len()
            && previous_runs[prev_index].component_x0() <= run_x1.saturating_add(merge_gap)
        {
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
            let prev = previous_runs[prev_index];
            if prev.component_x1().saturating_add(merge_gap) >= run_x0
                && run_x1.saturating_add(merge_gap) >= prev.component_x0()
            {
                report.overlap_count = report.overlap_count.saturating_add(1);
                let prev_label = prev.component_label();
                root = if root == usize::MAX {
                    if config.resolve_first_previous_label {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(parent, prev_label)
                    } else {
                        prev_label
                    }
                } else {
                    report.union_count = report.union_count.saturating_add(1);
                    report.find_count = report.find_count.saturating_add(1);
                    if let Some(stats) = stats.as_mut() {
                        cc_union_new_label_min_root_with_stats(
                            parent,
                            stats.x0,
                            stats.y0,
                            stats.x1,
                            stats.y1,
                            stats.pixels,
                            root,
                            prev_label,
                        )
                    } else {
                        cc_union_new_label_min_root(parent, root, prev_label)
                    }
                };
            }
            prev_index += 1;
        }
        let run_y = run.component_y();
        let run_x0 = run.component_x0();
        let run_x1 = run.component_x1();
        let run_pixels = run_x1.saturating_sub(run_x0);
        if root == usize::MAX {
            root = parent.len();
            parent.push(root);
            if let Some(stats) = stats.as_mut() {
                stats.x0.push(run_x0);
                stats.y0.push(run_y);
                stats.x1.push(run_x1);
                stats.y1.push(run_y.saturating_add(1));
                stats.pixels.push(run_pixels);
                report.bound_update_count = report.bound_update_count.saturating_add(1);
            }
            report.new_label_count = report.new_label_count.saturating_add(1);
        } else if let Some(stats) = stats.as_mut() {
            root = cc_find(parent, root);
            stats.x0[root] = stats.x0[root].min(run_x0);
            stats.y0[root] = stats.y0[root].min(run_y);
            stats.x1[root] = stats.x1[root].max(run_x1);
            stats.y1[root] = stats.y1[root].max(run_y.saturating_add(1));
            stats.pixels[root] = stats.pixels[root].saturating_add(run_pixels);
            report.bound_update_count = report.bound_update_count.saturating_add(1);
        }
        run.set_component_label(root);
    }
    Ok(report)
}

fn label_component_run_entries_reuse_in_place_with_events<
    R: ComponentRunSpanMutEntry,
    S: ComponentRunLabelEventSink,
>(
    config: ComponentRunOnlineLabelConfig,
    runs: &mut [R],
    row_start: usize,
    row_end: usize,
    prev_row_start: usize,
    prev_row_end: usize,
    parent: &mut Vec<usize>,
    mut stats: Option<ComponentRunEntryInPlaceStatsMut<'_>>,
    sink: &mut S,
) -> EidosResult<ComponentRunEntryInPlaceRowLabelReport> {
    if prev_row_end > row_start || row_end > runs.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run entry direct row label ranges overlap or exceed runs",
        });
    }
    let mut report = ComponentRunEntryInPlaceRowLabelReport {
        run_count: row_end.saturating_sub(row_start),
        previous_run_count: prev_row_end.saturating_sub(prev_row_start),
        ..ComponentRunEntryInPlaceRowLabelReport::default()
    };
    let (previous_area, current_area) = runs.split_at_mut(row_start);
    let previous_runs = &previous_area[prev_row_start..prev_row_end];
    let current_runs = &mut current_area[..row_end - row_start];
    let merge_gap = config.merge_gap as usize;

    if config.reuse_identical_previous_row
        && !current_runs.is_empty()
        && current_runs.len() == previous_runs.len()
    {
        report.same_candidate_row = true;
        let same = current_runs
            .iter()
            .zip(previous_runs.iter())
            .all(|(current, previous)| {
                current.component_x0() == previous.component_x0()
                    && current.component_x1() == previous.component_x1()
            });
        if same {
            report.same_hit_row = true;
            report.same_hit_run_count = current_runs.len();
            for (offset, (current, previous)) in current_runs
                .iter_mut()
                .zip(previous_runs.iter())
                .enumerate()
            {
                let prev_label = previous.component_label();
                let root = if let Some(stats) = stats.as_mut() {
                    let root = if parent[prev_label] == prev_label {
                        prev_label
                    } else {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(parent, prev_label)
                    };
                    let run_y = current.component_y();
                    let run_pixels = current
                        .component_x1()
                        .saturating_sub(current.component_x0());
                    stats.y1[root] = stats.y1[root].max(run_y.saturating_add(1));
                    stats.pixels[root] = stats.pixels[root].saturating_add(run_pixels);
                    report.bound_update_count = report.bound_update_count.saturating_add(1);
                    root
                } else {
                    prev_label
                };
                current.set_component_label(root);
                sink.run(ComponentRunLabelRunEvent {
                    run_index: row_start + offset,
                    y: current.component_y(),
                    x0: current.component_x0(),
                    x1: current.component_x1(),
                    label: root,
                    root: component_label_find_readonly(parent, root),
                });
            }
            return Ok(report);
        }
    }

    let mut prev_start = 0usize;
    for (offset, run) in current_runs.iter_mut().enumerate() {
        let run_x0 = run.component_x0();
        let run_x1 = run.component_x1();
        let mut root = usize::MAX;
        while prev_start < previous_runs.len()
            && previous_runs[prev_start]
                .component_x1()
                .saturating_add(merge_gap)
                < run_x0
        {
            prev_start += 1;
            report.previous_advance_count = report.previous_advance_count.saturating_add(1);
        }
        let mut prev_index = prev_start;
        while prev_index < previous_runs.len()
            && previous_runs[prev_index].component_x0() <= run_x1.saturating_add(merge_gap)
        {
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
            let prev = previous_runs[prev_index];
            if prev.component_x1().saturating_add(merge_gap) >= run_x0
                && run_x1.saturating_add(merge_gap) >= prev.component_x0()
            {
                report.overlap_count = report.overlap_count.saturating_add(1);
                let prev_label = prev.component_label();
                root = if root == usize::MAX {
                    if config.resolve_first_previous_label {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(parent, prev_label)
                    } else {
                        prev_label
                    }
                } else {
                    report.union_count = report.union_count.saturating_add(1);
                    report.find_count = report.find_count.saturating_add(1);
                    let current_root = component_label_find_readonly(parent, root);
                    let previous_root = cc_find(parent, prev_label);
                    if current_root != previous_root {
                        let (keep, drop) = if current_root < previous_root {
                            (current_root, previous_root)
                        } else {
                            (previous_root, current_root)
                        };
                        sink.union(ComponentRunLabelUnionEvent {
                            run_index: row_start + offset,
                            previous_run_index: prev_row_start + prev_index,
                            current_label: root,
                            previous_label: prev_label,
                            keep,
                            drop,
                        });
                    }
                    if let Some(stats) = stats.as_mut() {
                        cc_union_new_label_min_root_with_prev_root_stats(
                            parent,
                            stats.x0,
                            stats.y0,
                            stats.x1,
                            stats.y1,
                            stats.pixels,
                            root,
                            previous_root,
                        )
                    } else {
                        cc_union_new_label_min_root_with_prev_root(parent, root, previous_root)
                    }
                };
            }
            prev_index += 1;
        }
        let run_y = run.component_y();
        let run_x0 = run.component_x0();
        let run_x1 = run.component_x1();
        let run_pixels = run_x1.saturating_sub(run_x0);
        if root == usize::MAX {
            root = parent.len();
            parent.push(root);
            if let Some(stats) = stats.as_mut() {
                stats.x0.push(run_x0);
                stats.y0.push(run_y);
                stats.x1.push(run_x1);
                stats.y1.push(run_y.saturating_add(1));
                stats.pixels.push(run_pixels);
                report.bound_update_count = report.bound_update_count.saturating_add(1);
            }
            report.new_label_count = report.new_label_count.saturating_add(1);
        } else if let Some(stats) = stats.as_mut() {
            root = cc_find(parent, root);
            stats.x0[root] = stats.x0[root].min(run_x0);
            stats.y0[root] = stats.y0[root].min(run_y);
            stats.x1[root] = stats.x1[root].max(run_x1);
            stats.y1[root] = stats.y1[root].max(run_y.saturating_add(1));
            stats.pixels[root] = stats.pixels[root].saturating_add(run_pixels);
            report.bound_update_count = report.bound_update_count.saturating_add(1);
        }
        run.set_component_label(root);
        sink.run(ComponentRunLabelRunEvent {
            run_index: row_start + offset,
            y: run_y,
            x0: run_x0,
            x1: run_x1,
            label: root,
            root: component_label_find_readonly(parent, root),
        });
    }
    Ok(report)
}

impl ComponentRunEntrySplitBoundaryMerger {
    pub fn new(config: ComponentRunEntrySplitBoundaryMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntrySplitBoundaryMergeConfig {
        self.config
    }

    pub fn merge<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntrySplitBoundaryMergeArgs<'_, R>,
        _scratch: &mut ComponentRunEntrySplitBoundaryMergeScratch,
    ) -> EidosResult<ComponentRunEntrySplitBoundaryMergeReport> {
        if self.config.merge_bounds {
            let (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)) =
                (args.x0, args.y0, args.x1, args.y1, args.pixels)
            else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry split boundary bounds merge requires bounds arrays",
                });
            };
            merge_component_run_entry_split_boundary_impl(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                Some((x0, y0, x1, y1, pixels)),
            )
        } else {
            merge_component_run_entry_split_boundary_impl(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                None,
            )
        }
    }

    pub fn merge_root_areas<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntrySplitBoundaryMergeArgs<'_, R>,
        root_areas: &mut [usize],
    ) -> EidosResult<ComponentRunEntrySplitBoundaryMergeReport> {
        let _ = self.config;
        merge_component_run_entry_split_boundary_root_areas_impl(
            args.split_y,
            args.current_label_offset,
            args.runs,
            args.row_offsets,
            args.parent,
            root_areas,
        )
    }

    pub fn merge_with_events<R, S>(
        &self,
        args: ComponentRunEntrySplitBoundaryMergeArgs<'_, R>,
        _scratch: &mut ComponentRunEntrySplitBoundaryMergeScratch,
        sink: &mut S,
    ) -> EidosResult<ComponentRunEntrySplitBoundaryMergeReport>
    where
        R: ComponentRunSpanEntry,
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.merge(args, _scratch);
        }

        if self.config.merge_bounds {
            let (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)) =
                (args.x0, args.y0, args.x1, args.y1, args.pixels)
            else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry split boundary bounds merge requires bounds arrays",
                });
            };
            merge_component_run_entry_split_boundary_impl_with_events(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                Some((x0, y0, x1, y1, pixels)),
                sink,
            )
        } else {
            merge_component_run_entry_split_boundary_impl_with_events(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                None,
                sink,
            )
        }
    }
}

impl Default for ComponentRunEntrySplitBoundaryMerger {
    fn default() -> Self {
        Self::new(ComponentRunEntrySplitBoundaryMergeConfig::default())
    }
}

impl TraceComponentRunSplitBoundaryMerger {
    pub fn new(config: TraceComponentRunSplitBoundaryMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunSplitBoundaryMergeConfig {
        self.config
    }

    pub fn merge<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunSplitBoundaryMergeArgs<'_, R>,
        scratch: &mut TraceComponentRunSplitBoundaryMergeScratch,
    ) -> EidosResult<TraceComponentRunSplitBoundaryMergeReport> {
        ComponentRunEntrySplitBoundaryMerger::new(self.config).merge(args, &mut scratch.merge)
    }

    pub fn merge_with_events<R, S>(
        &self,
        args: TraceComponentRunSplitBoundaryMergeArgs<'_, R>,
        scratch: &mut TraceComponentRunSplitBoundaryMergeScratch,
        sink: &mut S,
    ) -> EidosResult<TraceComponentRunSplitBoundaryMergeReport>
    where
        R: ComponentRunSpanEntry,
        S: ComponentRunLabelEventSink,
    {
        ComponentRunEntrySplitBoundaryMerger::new(self.config).merge_with_events(
            args,
            &mut scratch.merge,
            sink,
        )
    }
}

impl Default for TraceComponentRunSplitBoundaryMerger {
    fn default() -> Self {
        Self::new(TraceComponentRunSplitBoundaryMergeConfig::default())
    }
}

impl TraceComponentRunSplitBoundaryMergeCleaner {
    pub fn new(config: TraceComponentRunSplitBoundaryMergeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunSplitBoundaryMergeCleanConfig {
        self.config
    }

    pub fn merge<R: ComponentRunSpanEntry>(
        &self,
        args: TraceComponentRunSplitBoundaryMergeCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunSplitBoundaryMergeCleanScratch,
    ) -> EidosResult<TraceComponentRunSplitBoundaryMergeCleanReport> {
        TraceComponentRunSplitBoundaryMerger::new(self.config).merge(args, &mut scratch.merge)
    }

    pub fn merge_with_events<R, S>(
        &self,
        args: TraceComponentRunSplitBoundaryMergeCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunSplitBoundaryMergeCleanScratch,
        sink: &mut S,
    ) -> EidosResult<TraceComponentRunSplitBoundaryMergeCleanReport>
    where
        R: ComponentRunSpanEntry,
        S: ComponentRunLabelEventSink,
    {
        TraceComponentRunSplitBoundaryMerger::new(self.config).merge_with_events(
            args,
            &mut scratch.merge,
            sink,
        )
    }
}

impl Default for TraceComponentRunSplitBoundaryMergeCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunSplitBoundaryMergeCleanConfig::default())
    }
}

impl ComponentRunEntryBoundsCollector {
    pub fn new(config: ComponentRunEntryBoundsCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryBoundsCollectConfig {
        self.config
    }

    pub fn collect<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryBoundsCollectArgs<'_, R>,
        scratch: &mut ComponentRunEntryBoundsCollectScratch,
    ) -> EidosResult<ComponentRunEntryBoundsCollectReport> {
        let _ = self.config;
        scratch.bounds.clear();
        scratch
            .bounds
            .reserve(args.runs.len().min(args.label_count));
        scratch.seen_slot.clear();
        scratch.seen_slot.resize(args.label_count, usize::MAX);

        for run in args.runs.iter_mut() {
            let label = run.component_label();
            if label >= args.parent.len() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry bounds label is outside parent table",
                });
            }
            let root = component_label_find_readonly(args.parent, label);
            if root >= args.label_count {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry bounds root is outside label count",
                });
            }
            run.set_component_label(root);
            let slot = scratch.seen_slot[root];
            let x0 = run.component_x0();
            let y0 = run.component_y();
            let x1 = run.component_x1();
            let y1 = y0.saturating_add(1);
            let pixels = x1.saturating_sub(x0);
            if slot == usize::MAX {
                scratch.seen_slot[root] = scratch.bounds.len();
                scratch.bounds.push(ComponentRunRootBounds {
                    root,
                    x0,
                    y0,
                    x1,
                    y1,
                    pixels,
                });
            } else {
                let bounds = &mut scratch.bounds[slot];
                bounds.x0 = bounds.x0.min(x0);
                bounds.y0 = bounds.y0.min(y0);
                bounds.x1 = bounds.x1.max(x1);
                bounds.y1 = bounds.y1.max(y1);
                bounds.pixels = bounds.pixels.saturating_add(pixels);
            }
        }

        Ok(ComponentRunEntryBoundsCollectReport {
            run_count: args.runs.len(),
            root_count: scratch.bounds.len(),
        })
    }
}

impl Default for ComponentRunEntryBoundsCollector {
    fn default() -> Self {
        Self::new(ComponentRunEntryBoundsCollectConfig::default())
    }
}

impl TraceComponentRunBoundsCollector {
    pub fn new(config: TraceComponentRunBoundsCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunBoundsCollectConfig {
        self.config
    }

    pub fn collect<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunBoundsCollectArgs<'_, R>,
        scratch: &mut TraceComponentRunBoundsCollectScratch,
    ) -> EidosResult<TraceComponentRunBoundsCollectReport> {
        let report = ComponentRunEntryBoundsCollector::new(self.config)
            .collect(args, &mut scratch.collect)?;
        scratch.bounds.clear();
        scratch.bounds.append(&mut scratch.collect.bounds);
        Ok(report)
    }
}

impl Default for TraceComponentRunBoundsCollector {
    fn default() -> Self {
        Self::new(TraceComponentRunBoundsCollectConfig::default())
    }
}

impl TraceComponentRunBoundsCollectCleaner {
    pub fn new(config: TraceComponentRunBoundsCollectCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunBoundsCollectCleanConfig {
        self.config
    }

    pub fn collect<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunBoundsCollectCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunBoundsCollectCleanScratch,
    ) -> EidosResult<TraceComponentRunBoundsCollectCleanReport> {
        TraceComponentRunBoundsCollector::new(self.config).collect(args, &mut scratch.collect)
    }

    pub fn collect_with_bounds<R, F>(
        &self,
        args: TraceComponentRunBoundsCollectCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunBoundsCollectCleanScratch,
        consume_bounds: F,
    ) -> EidosResult<TraceComponentRunBoundsCollectCleanReport>
    where
        R: ComponentRunSpanMutEntry,
        F: FnOnce(&TraceComponentRunBoundsCollectCleanReport, &[ComponentRunRootBounds]),
    {
        let report = self.collect(args, scratch)?;
        consume_bounds(&report, &scratch.collect.bounds);
        Ok(report)
    }
}

impl Default for TraceComponentRunBoundsCollectCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunBoundsCollectCleanConfig::default())
    }
}

impl ComponentRunEntryBorderTouchMarker {
    pub fn new(config: ComponentRunEntryBorderTouchMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryBorderTouchMarkConfig {
        self.config
    }

    pub fn mark<R: ComponentRunSpanMutEntry>(
        &self,
        args: ComponentRunEntryBorderTouchMarkArgs<'_, R>,
        _scratch: &mut ComponentRunEntryBorderTouchMarkScratch,
    ) -> EidosResult<ComponentRunEntryBorderTouchMarkReport> {
        let _ = self.config;
        if args.width == 0 || args.height == 0 {
            return Ok(ComponentRunEntryBorderTouchMarkReport {
                run_count: args.runs.len(),
                ..ComponentRunEntryBorderTouchMarkReport::default()
            });
        }

        let mut report = ComponentRunEntryBorderTouchMarkReport {
            run_count: args.runs.len(),
            ..ComponentRunEntryBorderTouchMarkReport::default()
        };
        for run in args.runs.iter_mut() {
            let label = run.component_label();
            if label >= args.parent.len() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry border touch label is outside parent table",
                });
            }
            let root = cc_find(args.parent, label);
            if root >= args.active.len() {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run entry border touch root is outside active table",
                });
            }
            run.set_component_label(root);
            if run.component_y() == 0
                || run.component_y().saturating_add(1) == args.height
                || run.component_x0() == 0
                || run.component_x1() == args.width
            {
                report.touched_run_count = report.touched_run_count.saturating_add(1);
                if args.active[root] == 0 {
                    args.active[root] = 1;
                    report.touched_label_count = report.touched_label_count.saturating_add(1);
                }
            }
        }
        Ok(report)
    }
}

impl Default for ComponentRunEntryBorderTouchMarker {
    fn default() -> Self {
        Self::new(ComponentRunEntryBorderTouchMarkConfig::default())
    }
}

impl TraceComponentRunBorderTouchMarker {
    pub fn new(config: TraceComponentRunBorderTouchMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunBorderTouchMarkConfig {
        self.config
    }

    pub fn mark<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunBorderTouchMarkArgs<'_, R>,
        scratch: &mut TraceComponentRunBorderTouchMarkScratch,
    ) -> EidosResult<TraceComponentRunBorderTouchMarkReport> {
        ComponentRunEntryBorderTouchMarker::new(self.config).mark(args, &mut scratch.mark)
    }
}

impl Default for TraceComponentRunBorderTouchMarker {
    fn default() -> Self {
        Self::new(TraceComponentRunBorderTouchMarkConfig::default())
    }
}

impl TraceComponentRunBorderTouchMarkCleaner {
    pub fn new(config: TraceComponentRunBorderTouchMarkCleanConfig) -> Self {
        Self {
            marker: TraceComponentRunBorderTouchMarker::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunBorderTouchMarkCleanConfig {
        self.marker.config()
    }

    pub fn mark<R: ComponentRunSpanMutEntry>(
        &self,
        args: TraceComponentRunBorderTouchMarkCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunBorderTouchMarkCleanScratch,
    ) -> EidosResult<TraceComponentRunBorderTouchMarkCleanReport> {
        self.marker.mark(args, scratch)
    }
}

impl Default for TraceComponentRunBorderTouchMarkCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunBorderTouchMarkConfig::default())
    }
}

impl ComponentBoundsMerger {
    pub fn new(config: ComponentBoundsMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundsMergeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentBoundsMergeArgs<'_>,
        _scratch: &mut ComponentBoundsMergeScratch,
    ) -> EidosResult<ComponentBoundsMergeReport> {
        let dst_label_count = args.dst_pixels.len();
        if args.dst_x0.len() < dst_label_count
            || args.dst_y0.len() < dst_label_count
            || args.dst_x1.len() < dst_label_count
            || args.dst_y1.len() < dst_label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component bounds merge destination arrays are inconsistent",
            });
        }
        if args.src_x0.len() < dst_label_count
            || args.src_y0.len() < dst_label_count
            || args.src_x1.len() < dst_label_count
            || args.src_y1.len() < dst_label_count
            || args.src_pixels.len() < dst_label_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component bounds merge source arrays are smaller than destination",
            });
        }
        if args
            .src_touched_roots
            .iter()
            .any(|&root| root >= dst_label_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component bounds merge touched root exceeds bounds arrays",
            });
        }

        let mut report = ComponentBoundsMergeReport::default();
        for root in args.src_touched_roots.iter().copied() {
            let src_pixels = args.src_pixels[root];
            report.pixels = report.pixels.saturating_add(src_pixels);
            report.merged_root_count += 1;
            if args.dst_pixels[root] == 0 {
                args.dst_touched_roots.push(root);
                args.dst_x0[root] = args.src_x0[root];
                args.dst_y0[root] = args.src_y0[root];
                args.dst_x1[root] = args.src_x1[root];
                args.dst_y1[root] = args.src_y1[root];
                args.dst_pixels[root] = src_pixels;
                report.new_root_count += 1;
            } else {
                args.dst_x0[root] = args.dst_x0[root].min(args.src_x0[root]);
                args.dst_y0[root] = args.dst_y0[root].min(args.src_y0[root]);
                args.dst_x1[root] = args.dst_x1[root].max(args.src_x1[root]);
                args.dst_y1[root] = args.dst_y1[root].max(args.src_y1[root]);
                args.dst_pixels[root] = args.dst_pixels[root].saturating_add(src_pixels);
            }
        }

        Ok(report)
    }
}

impl Default for ComponentBoundsMerger {
    fn default() -> Self {
        Self::new(ComponentBoundsMergeConfig)
    }
}

impl ComponentBoundsMergeCleaner {
    pub fn new(config: ComponentBoundsMergeCleanConfig) -> Self {
        Self {
            merger: ComponentBoundsMerger::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundsMergeCleanConfig {
        self.merger.config()
    }

    pub fn apply(
        &self,
        args: ComponentBoundsMergeCleanArgs<'_>,
        scratch: &mut ComponentBoundsMergeCleanScratch,
    ) -> EidosResult<ComponentBoundsMergeCleanReport> {
        self.merger.apply(args, scratch)
    }
}

impl Default for ComponentBoundsMergeCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundsMergeConfig)
    }
}

impl ComponentBoundsFilteredMerger {
    pub fn new(config: ComponentBoundsFilteredMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundsFilteredMergeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentBoundsFilteredMergeArgs<'_>,
        scratch: &mut ComponentBoundsFilteredMergeScratch,
    ) -> EidosResult<ComponentBoundsFilteredMergeReport> {
        scratch.merge_roots.clear();
        scratch
            .merge_roots
            .extend(args.src_touched_roots.iter().copied().filter(|&root| {
                root < args.dst_pixels.len()
                    && root < args.src_pixels.len()
                    && root < args.src_root_limit
                    && args.src_pixels[root] != 0
            }));
        let touched_start = args.dst_touched_roots.len();
        let merge_report = ComponentBoundsMerger::new(self.config).apply(
            ComponentBoundsMergeArgs {
                src_touched_roots: &scratch.merge_roots,
                src_x0: args.src_x0,
                src_y0: args.src_y0,
                src_x1: args.src_x1,
                src_y1: args.src_y1,
                src_pixels: args.src_pixels,
                dst_x0: args.dst_x0,
                dst_y0: args.dst_y0,
                dst_x1: args.dst_x1,
                dst_y1: args.dst_y1,
                dst_pixels: args.dst_pixels,
                dst_touched_roots: args.dst_touched_roots,
            },
            &mut scratch.merge,
        )?;
        let touched_end = args.dst_touched_roots.len();
        Ok(ComponentBoundsFilteredMergeReport {
            considered_root_count: args.src_touched_roots.len(),
            filtered_root_count: scratch.merge_roots.len(),
            merged_root_count: merge_report.merged_root_count,
            new_root_count: merge_report.new_root_count,
            pixels: merge_report.pixels,
            touched_start,
            touched_end,
        })
    }
}

impl Default for ComponentBoundsFilteredMerger {
    fn default() -> Self {
        Self::new(ComponentBoundsFilteredMergeConfig::default())
    }
}

impl ComponentBoundsFilteredMergeCleaner {
    pub fn new(config: ComponentBoundsFilteredMergeCleanConfig) -> Self {
        Self {
            merger: ComponentBoundsFilteredMerger::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundsFilteredMergeCleanConfig {
        self.merger.config()
    }

    pub fn apply(
        &self,
        args: ComponentBoundsFilteredMergeCleanArgs<'_>,
        scratch: &mut ComponentBoundsFilteredMergeCleanScratch,
    ) -> EidosResult<ComponentBoundsFilteredMergeCleanReport> {
        self.merger.apply(args, scratch)
    }
}

impl Default for ComponentBoundsFilteredMergeCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundsMergeConfig)
    }
}

impl ComponentRunOnlineLabeler {
    pub fn new(config: ComponentRunOnlineLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunOnlineLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunOnlineLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        scratch.current_row_runs.clear();
        let mut report = ComponentRunOnlineLabelReport {
            run_count: args.current_runs.len(),
            previous_run_count: args.previous_runs.len(),
            ..ComponentRunOnlineLabelReport::default()
        };
        if self.config.reuse_identical_previous_row
            && !args.current_runs.is_empty()
            && args.current_runs.len() == args.previous_runs.len()
        {
            report.same_candidate_row = true;
            let same = args.current_runs.iter().zip(args.previous_runs.iter()).all(
                |(current, previous)| {
                    current.start_x == previous.start_x && current.end_x == previous.end_x
                },
            );
            if same {
                report.same_hit_row = true;
                report.same_hit_run_count = args.current_runs.len();
                for (current, previous) in args.current_runs.iter_mut().zip(args.previous_runs) {
                    current.label = previous.label;
                    scratch.current_row_runs.push(*current);
                }
                return Ok(report);
            }
        }
        let mut prev_start = 0usize;
        for run in args.current_runs.iter_mut() {
            let mut root = usize::MAX;
            while prev_start < args.previous_runs.len()
                && args.previous_runs[prev_start]
                    .end_x
                    .saturating_add(self.config.merge_gap)
                    < run.start_x
            {
                prev_start += 1;
                report.previous_advance_count = report.previous_advance_count.saturating_add(1);
            }
            let mut prev_index = prev_start;
            while prev_index < args.previous_runs.len()
                && args.previous_runs[prev_index].start_x
                    <= run.end_x.saturating_add(self.config.merge_gap)
            {
                report.previous_scan_count = report.previous_scan_count.saturating_add(1);
                let prev = args.previous_runs[prev_index];
                if prev.end_x.saturating_add(self.config.merge_gap) >= run.start_x
                    && run.end_x.saturating_add(self.config.merge_gap) >= prev.start_x
                {
                    report.overlap_count = report.overlap_count.saturating_add(1);
                    root = if root == usize::MAX {
                        if self.config.resolve_first_previous_label {
                            report.find_count = report.find_count.saturating_add(1);
                            cc_find(args.parent, prev.label as usize)
                        } else {
                            prev.label as usize
                        }
                    } else {
                        report.union_count = report.union_count.saturating_add(1);
                        report.find_count = report.find_count.saturating_add(1);
                        cc_union_new_label_min_root(args.parent, root, prev.label as usize)
                    };
                }
                prev_index += 1;
            }
            if root == usize::MAX {
                root = args.parent.len();
                args.parent.push(root);
                report.new_label_count = report.new_label_count.saturating_add(1);
            }
            run.label = root as u32;
            scratch.current_row_runs.push(*run);
        }
        Ok(report)
    }
}

impl Default for ComponentRunOnlineLabeler {
    fn default() -> Self {
        Self::new(ComponentRunOnlineLabelConfig::default())
    }
}

impl ComponentRunOnlineBoundsLabeler {
    pub fn new(config: ComponentRunOnlineLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunOnlineLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunOnlineBoundsLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        let parent_len = args.parent.len();
        if args.x0.len() < parent_len
            || args.y0.len() < parent_len
            || args.x1.len() < parent_len
            || args.y1.len() < parent_len
            || args.pixels.len() < parent_len
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run online bounds label stats are smaller than parent labels",
            });
        }

        scratch.current_row_runs.clear();
        let mut report = ComponentRunOnlineLabelReport {
            run_count: args.current_runs.len(),
            previous_run_count: args.previous_runs.len(),
            ..ComponentRunOnlineLabelReport::default()
        };
        if self.config.reuse_identical_previous_row
            && !args.current_runs.is_empty()
            && args.current_runs.len() == args.previous_runs.len()
        {
            report.same_candidate_row = true;
            let same = args.current_runs.iter().zip(args.previous_runs.iter()).all(
                |(current, previous)| {
                    current.start_x == previous.start_x && current.end_x == previous.end_x
                },
            );
            if same {
                report.same_hit_row = true;
                report.same_hit_run_count = args.current_runs.len();
                for (current, previous) in args.current_runs.iter_mut().zip(args.previous_runs) {
                    let prev_label = previous.label as usize;
                    let root = if args.parent[prev_label] == prev_label {
                        prev_label
                    } else {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(args.parent, prev_label)
                    };
                    let pixels = current.end_x.saturating_sub(current.start_x) as usize;
                    args.y1[root] = (current.y as usize).saturating_add(1);
                    args.pixels[root] = args.pixels[root].saturating_add(pixels);
                    current.label = root as u32;
                    report.bound_update_count = report.bound_update_count.saturating_add(1);
                    scratch.current_row_runs.push(*current);
                }
                return Ok(report);
            }
        }
        let mut prev_start = 0usize;
        for run in args.current_runs.iter_mut() {
            let mut root = usize::MAX;
            while prev_start < args.previous_runs.len()
                && args.previous_runs[prev_start]
                    .end_x
                    .saturating_add(self.config.merge_gap)
                    < run.start_x
            {
                prev_start += 1;
                report.previous_advance_count = report.previous_advance_count.saturating_add(1);
            }
            let mut prev_index = prev_start;
            while prev_index < args.previous_runs.len()
                && args.previous_runs[prev_index].start_x
                    <= run.end_x.saturating_add(self.config.merge_gap)
            {
                report.previous_scan_count = report.previous_scan_count.saturating_add(1);
                let prev = args.previous_runs[prev_index];
                if prev.end_x.saturating_add(self.config.merge_gap) >= run.start_x
                    && run.end_x.saturating_add(self.config.merge_gap) >= prev.start_x
                {
                    report.overlap_count = report.overlap_count.saturating_add(1);
                    root = if root == usize::MAX {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(args.parent, prev.label as usize)
                    } else {
                        report.union_count = report.union_count.saturating_add(1);
                        report.find_count = report.find_count.saturating_add(1);
                        cc_union_new_label_min_root_with_stats(
                            args.parent,
                            args.x0,
                            args.y0,
                            args.x1,
                            args.y1,
                            args.pixels,
                            root,
                            prev.label as usize,
                        )
                    };
                }
                prev_index += 1;
            }

            let pixels = run.end_x.saturating_sub(run.start_x) as usize;
            let y = run.y as usize;
            if root == usize::MAX {
                root = args.parent.len();
                args.parent.push(root);
                args.x0.push(run.start_x as usize);
                args.y0.push(y);
                args.x1.push(run.end_x as usize);
                args.y1.push(y.saturating_add(1));
                args.pixels.push(pixels);
                report.new_label_count = report.new_label_count.saturating_add(1);
            } else {
                root = cc_find(args.parent, root);
                args.x0[root] = args.x0[root].min(run.start_x as usize);
                args.y0[root] = args.y0[root].min(y);
                args.x1[root] = args.x1[root].max(run.end_x as usize);
                args.y1[root] = args.y1[root].max(y.saturating_add(1));
                args.pixels[root] = args.pixels[root].saturating_add(pixels);
            }
            report.bound_update_count = report.bound_update_count.saturating_add(1);

            run.label = root as u32;
            scratch.current_row_runs.push(*run);
        }
        Ok(report)
    }

    pub fn apply_with_events<S>(
        &self,
        args: ComponentRunOnlineBoundsLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
        sink: &mut S,
    ) -> EidosResult<ComponentRunOnlineLabelReport>
    where
        S: ComponentRunLabelEventSink,
    {
        if !component_run_label_geometry_events_enabled() {
            return self.apply(args, scratch);
        }

        let parent_len = args.parent.len();
        if args.x0.len() < parent_len
            || args.y0.len() < parent_len
            || args.x1.len() < parent_len
            || args.y1.len() < parent_len
            || args.pixels.len() < parent_len
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run online bounds label stats are smaller than parent labels",
            });
        }

        scratch.current_row_runs.clear();
        let mut report = ComponentRunOnlineLabelReport {
            run_count: args.current_runs.len(),
            previous_run_count: args.previous_runs.len(),
            ..ComponentRunOnlineLabelReport::default()
        };
        if self.config.reuse_identical_previous_row
            && !args.current_runs.is_empty()
            && args.current_runs.len() == args.previous_runs.len()
        {
            report.same_candidate_row = true;
            let same = args.current_runs.iter().zip(args.previous_runs.iter()).all(
                |(current, previous)| {
                    current.start_x == previous.start_x && current.end_x == previous.end_x
                },
            );
            if same {
                report.same_hit_row = true;
                report.same_hit_run_count = args.current_runs.len();
                for (offset, (current, previous)) in args
                    .current_runs
                    .iter_mut()
                    .zip(args.previous_runs)
                    .enumerate()
                {
                    let prev_label = previous.label as usize;
                    let root = if args.parent[prev_label] == prev_label {
                        prev_label
                    } else {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(args.parent, prev_label)
                    };
                    let pixels = current.end_x.saturating_sub(current.start_x) as usize;
                    args.y1[root] = (current.y as usize).saturating_add(1);
                    args.pixels[root] = args.pixels[root].saturating_add(pixels);
                    current.label = root as u32;
                    report.bound_update_count = report.bound_update_count.saturating_add(1);
                    sink.run(ComponentRunLabelRunEvent {
                        run_index: offset,
                        y: current.y as usize,
                        x0: current.start_x as usize,
                        x1: current.end_x as usize,
                        label: root,
                        root,
                    });
                    scratch.current_row_runs.push(*current);
                }
                return Ok(report);
            }
        }
        let mut prev_start = 0usize;
        for (offset, run) in args.current_runs.iter_mut().enumerate() {
            let mut root = usize::MAX;
            while prev_start < args.previous_runs.len()
                && args.previous_runs[prev_start]
                    .end_x
                    .saturating_add(self.config.merge_gap)
                    < run.start_x
            {
                prev_start += 1;
                report.previous_advance_count = report.previous_advance_count.saturating_add(1);
            }
            let mut prev_index = prev_start;
            while prev_index < args.previous_runs.len()
                && args.previous_runs[prev_index].start_x
                    <= run.end_x.saturating_add(self.config.merge_gap)
            {
                report.previous_scan_count = report.previous_scan_count.saturating_add(1);
                let prev = args.previous_runs[prev_index];
                if prev.end_x.saturating_add(self.config.merge_gap) >= run.start_x
                    && run.end_x.saturating_add(self.config.merge_gap) >= prev.start_x
                {
                    report.overlap_count = report.overlap_count.saturating_add(1);
                    root = if root == usize::MAX {
                        report.find_count = report.find_count.saturating_add(1);
                        cc_find(args.parent, prev.label as usize)
                    } else {
                        report.union_count = report.union_count.saturating_add(1);
                        report.find_count = report.find_count.saturating_add(1);
                        let current_root = component_label_find_readonly(args.parent, root);
                        let previous_root = cc_find(args.parent, prev.label as usize);
                        if current_root != previous_root {
                            let (keep, drop) = if current_root < previous_root {
                                (current_root, previous_root)
                            } else {
                                (previous_root, current_root)
                            };
                            sink.union(ComponentRunLabelUnionEvent {
                                run_index: offset,
                                previous_run_index: prev_index,
                                current_label: root,
                                previous_label: prev.label as usize,
                                keep,
                                drop,
                            });
                        }
                        cc_union_new_label_min_root_with_prev_root_stats(
                            args.parent,
                            args.x0,
                            args.y0,
                            args.x1,
                            args.y1,
                            args.pixels,
                            root,
                            previous_root,
                        )
                    };
                }
                prev_index += 1;
            }

            let pixels = run.end_x.saturating_sub(run.start_x) as usize;
            let y = run.y as usize;
            if root == usize::MAX {
                root = args.parent.len();
                args.parent.push(root);
                args.x0.push(run.start_x as usize);
                args.y0.push(y);
                args.x1.push(run.end_x as usize);
                args.y1.push(y.saturating_add(1));
                args.pixels.push(pixels);
                report.new_label_count = report.new_label_count.saturating_add(1);
            } else {
                root = cc_find(args.parent, root);
                args.x0[root] = args.x0[root].min(run.start_x as usize);
                args.y0[root] = args.y0[root].min(y);
                args.x1[root] = args.x1[root].max(run.end_x as usize);
                args.y1[root] = args.y1[root].max(y.saturating_add(1));
                args.pixels[root] = args.pixels[root].saturating_add(pixels);
            }
            report.bound_update_count = report.bound_update_count.saturating_add(1);

            run.label = root as u32;
            sink.run(ComponentRunLabelRunEvent {
                run_index: offset,
                y,
                x0: run.start_x as usize,
                x1: run.end_x as usize,
                label: root,
                root: component_label_find_readonly(args.parent, root),
            });
            scratch.current_row_runs.push(*run);
        }
        Ok(report)
    }
}

impl Default for ComponentRunOnlineBoundsLabeler {
    fn default() -> Self {
        Self::new(ComponentRunOnlineLabelConfig::default())
    }
}

impl ComponentRunOnlineFreshLabeler {
    pub fn new(config: ComponentRunOnlineLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunOnlineLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunOnlineLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        scratch.current_row_runs.clear();
        let mut report = ComponentRunOnlineLabelReport {
            run_count: args.current_runs.len(),
            previous_run_count: args.previous_runs.len(),
            ..ComponentRunOnlineLabelReport::default()
        };
        let mut prev_start = 0usize;
        for run in args.current_runs.iter_mut() {
            let label = args.parent.len();
            args.parent.push(label);
            report.new_label_count = report.new_label_count.saturating_add(1);
            let mut root = label;
            while prev_start < args.previous_runs.len()
                && args.previous_runs[prev_start]
                    .end_x
                    .saturating_add(self.config.merge_gap)
                    < run.start_x
            {
                prev_start += 1;
                report.previous_advance_count = report.previous_advance_count.saturating_add(1);
            }
            let mut prev_index = prev_start;
            while prev_index < args.previous_runs.len()
                && args.previous_runs[prev_index].start_x
                    <= run.end_x.saturating_add(self.config.merge_gap)
            {
                report.previous_scan_count = report.previous_scan_count.saturating_add(1);
                let prev = args.previous_runs[prev_index];
                if prev.end_x.saturating_add(self.config.merge_gap) >= run.start_x
                    && run.end_x.saturating_add(self.config.merge_gap) >= prev.start_x
                {
                    report.overlap_count = report.overlap_count.saturating_add(1);
                    report.union_count = report.union_count.saturating_add(1);
                    report.find_count = report.find_count.saturating_add(1);
                    root = cc_union_new_label_min_root(args.parent, root, prev.label as usize);
                }
                prev_index += 1;
            }
            run.label = label as u32;
            scratch.current_row_runs.push(*run);
        }
        Ok(report)
    }
}

impl Default for ComponentRunOnlineFreshLabeler {
    fn default() -> Self {
        Self::new(ComponentRunOnlineLabelConfig::default())
    }
}

impl ComponentRunOnlineFreshBoundsLabeler {
    pub fn new(config: ComponentRunOnlineLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunOnlineLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunOnlineFreshBoundsLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        let parent_len = args.parent.len();
        if args.x0.len() < parent_len
            || args.y0.len() < parent_len
            || args.x1.len() < parent_len
            || args.y1.len() < parent_len
            || args.pixels.len() < parent_len
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run online fresh bounds label stats are smaller than parent labels",
            });
        }

        scratch.current_row_runs.clear();
        let mut report = ComponentRunOnlineLabelReport {
            run_count: args.current_runs.len(),
            previous_run_count: args.previous_runs.len(),
            ..ComponentRunOnlineLabelReport::default()
        };
        let mut prev_start = 0usize;
        for run in args.current_runs.iter_mut() {
            let label = args.parent.len();
            args.parent.push(label);
            args.x0.push(run.start_x as usize);
            args.y0.push(run.y as usize);
            args.x1.push(run.end_x as usize);
            args.y1.push((run.y as usize).saturating_add(1));
            args.pixels
                .push(run.end_x.saturating_sub(run.start_x) as usize);
            report.new_label_count = report.new_label_count.saturating_add(1);
            report.bound_update_count = report.bound_update_count.saturating_add(1);
            let mut root = label;
            while prev_start < args.previous_runs.len()
                && args.previous_runs[prev_start]
                    .end_x
                    .saturating_add(self.config.merge_gap)
                    < run.start_x
            {
                prev_start += 1;
                report.previous_advance_count = report.previous_advance_count.saturating_add(1);
            }
            let mut prev_index = prev_start;
            while prev_index < args.previous_runs.len()
                && args.previous_runs[prev_index].start_x
                    <= run.end_x.saturating_add(self.config.merge_gap)
            {
                report.previous_scan_count = report.previous_scan_count.saturating_add(1);
                let prev = args.previous_runs[prev_index];
                if prev.end_x.saturating_add(self.config.merge_gap) >= run.start_x
                    && run.end_x.saturating_add(self.config.merge_gap) >= prev.start_x
                {
                    report.overlap_count = report.overlap_count.saturating_add(1);
                    report.union_count = report.union_count.saturating_add(1);
                    report.find_count = report.find_count.saturating_add(1);
                    root = cc_union_new_label_min_root_with_stats(
                        args.parent,
                        args.x0,
                        args.y0,
                        args.x1,
                        args.y1,
                        args.pixels,
                        root,
                        prev.label as usize,
                    );
                }
                prev_index += 1;
            }
            run.label = label as u32;
            scratch.current_row_runs.push(*run);
        }
        Ok(report)
    }
}

impl Default for ComponentRunOnlineFreshBoundsLabeler {
    fn default() -> Self {
        Self::new(ComponentRunOnlineLabelConfig::default())
    }
}

impl ComponentRunBufferedRowLabeler {
    pub fn new(config: ComponentRunBufferedRowLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBufferedRowLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunBufferedRowLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        match self.config.mode {
            ComponentRunBufferedRowLabelMode::Reuse => {
                ComponentRunOnlineLabeler::new(self.config.online).apply(
                    ComponentRunOnlineLabelArgs {
                        current_runs: args.current_runs,
                        previous_runs: args.previous_runs,
                        parent: args.parent,
                    },
                    scratch,
                )
            }
            ComponentRunBufferedRowLabelMode::Fresh => {
                ComponentRunOnlineFreshLabeler::new(self.config.online).apply(
                    ComponentRunOnlineLabelArgs {
                        current_runs: args.current_runs,
                        previous_runs: args.previous_runs,
                        parent: args.parent,
                    },
                    scratch,
                )
            }
            ComponentRunBufferedRowLabelMode::ReuseBounds => {
                let (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)) =
                    (args.x0, args.y0, args.x1, args.y1, args.pixels)
                else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "component run buffered row bounds label requires bounds arrays",
                    });
                };
                ComponentRunOnlineBoundsLabeler::new(self.config.online).apply(
                    ComponentRunOnlineBoundsLabelArgs {
                        current_runs: args.current_runs,
                        previous_runs: args.previous_runs,
                        parent: args.parent,
                        x0,
                        y0,
                        x1,
                        y1,
                        pixels,
                    },
                    scratch,
                )
            }
            ComponentRunBufferedRowLabelMode::FreshBounds => {
                let (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)) =
                    (args.x0, args.y0, args.x1, args.y1, args.pixels)
                else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "component run buffered row fresh bounds label requires bounds arrays",
                    });
                };
                ComponentRunOnlineFreshBoundsLabeler::new(self.config.online).apply(
                    ComponentRunOnlineFreshBoundsLabelArgs {
                        current_runs: args.current_runs,
                        previous_runs: args.previous_runs,
                        parent: args.parent,
                        x0,
                        y0,
                        x1,
                        y1,
                        pixels,
                    },
                    scratch,
                )
            }
        }
    }
}

impl Default for ComponentRunBufferedRowLabeler {
    fn default() -> Self {
        Self::new(ComponentRunBufferedRowLabelConfig::default())
    }
}

impl ComponentRunWindowRowLabeler {
    pub fn new(config: ComponentRunBufferedRowLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBufferedRowLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunWindowRowLabelArgs<'_>,
        scratch: &mut ComponentRunOnlineLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        let row_index = args.y.saturating_sub(args.y_start);
        if row_index + 1 >= args.row_offsets.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run window row label row offsets are smaller than row index",
            });
        }
        let row_start = args.row_offsets[row_index].min(args.runs.len());
        let row_end = args.row_offsets[row_index + 1].min(args.runs.len());
        if row_start > row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run window row label offsets are not monotonic",
            });
        }

        args.current_runs.clear();
        args.current_runs
            .extend_from_slice(&args.runs[row_start..row_end]);
        let report = ComponentRunBufferedRowLabeler::new(self.config).apply(
            ComponentRunBufferedRowLabelArgs {
                current_runs: args.current_runs.as_mut_slice(),
                previous_runs: args.previous_runs.as_slice(),
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            scratch,
        )?;

        args.runs[row_start..row_end].copy_from_slice(args.current_runs.as_slice());
        args.previous_runs.clear();
        std::mem::swap(args.previous_runs, args.current_runs);
        Ok(report)
    }
}

impl Default for ComponentRunWindowRowLabeler {
    fn default() -> Self {
        Self::new(ComponentRunBufferedRowLabelConfig::default())
    }
}

impl ComponentRunInPlaceRowLabeler {
    pub fn new(config: ComponentRunBufferedRowLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBufferedRowLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunInPlaceRowLabelArgs<'_>,
        scratch: &mut ComponentRunInPlaceRowLabelScratch,
    ) -> EidosResult<ComponentRunOnlineLabelReport> {
        let row_index = args.y.saturating_sub(args.y_start);
        if row_index + 1 >= args.row_offsets.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run in-place row label row offsets are smaller than row index",
            });
        }
        let row_start = args.row_offsets[row_index].min(args.runs.len());
        let row_end = args.row_offsets[row_index + 1].min(args.runs.len());
        if row_start > row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run in-place row label offsets are not monotonic",
            });
        }
        let (prev_row_start, prev_row_end) = if row_index == 0 {
            (row_start, row_start)
        } else {
            (
                args.row_offsets[row_index - 1].min(args.runs.len()),
                args.row_offsets[row_index].min(args.runs.len()),
            )
        };
        if prev_row_start > prev_row_end {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run in-place row label previous offsets are not monotonic",
            });
        }

        scratch.current_runs.clear();
        scratch
            .current_runs
            .extend_from_slice(&args.runs[row_start..row_end]);
        scratch.previous_runs.clear();
        scratch
            .previous_runs
            .extend_from_slice(&args.runs[prev_row_start..prev_row_end]);

        let report = ComponentRunBufferedRowLabeler::new(self.config).apply(
            ComponentRunBufferedRowLabelArgs {
                current_runs: scratch.current_runs.as_mut_slice(),
                previous_runs: scratch.previous_runs.as_slice(),
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
            },
            &mut scratch.online,
        )?;

        args.runs[row_start..row_end].copy_from_slice(scratch.current_runs.as_slice());
        Ok(report)
    }
}

impl Default for ComponentRunInPlaceRowLabeler {
    fn default() -> Self {
        Self::new(ComponentRunBufferedRowLabelConfig::default())
    }
}

impl ComponentRunSplitBoundaryMerger {
    pub fn new(config: ComponentRunSplitBoundaryMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunSplitBoundaryMergeConfig {
        self.config
    }

    pub fn merge(
        &self,
        args: ComponentRunSplitBoundaryMergeArgs<'_>,
        _scratch: &mut ComponentRunSplitBoundaryMergeScratch,
    ) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
        if args.split_y == 0 || args.split_y + 1 >= args.row_offsets.len() {
            return Ok(ComponentRunSplitBoundaryMergeReport::default());
        }
        if self.config.merge_bounds {
            let (Some(x0), Some(y0), Some(x1), Some(y1), Some(pixels)) =
                (args.x0, args.y0, args.x1, args.y1, args.pixels)
            else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "component run split boundary bounds merge requires bounds arrays",
                });
            };
            merge_component_run_split_boundary_impl(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                Some((x0, y0, x1, y1, pixels)),
            )
        } else {
            merge_component_run_split_boundary_impl(
                args.split_y,
                args.current_label_offset,
                args.runs,
                args.row_offsets,
                args.parent,
                None,
            )
        }
    }
}

impl Default for ComponentRunSplitBoundaryMerger {
    fn default() -> Self {
        Self::new(ComponentRunSplitBoundaryMergeConfig::default())
    }
}

impl ComponentRunBorderTouchMarker {
    pub fn new(config: ComponentRunBorderTouchMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBorderTouchMarkConfig {
        self.config
    }

    pub fn mark(
        &self,
        args: ComponentRunBorderTouchMarkArgs<'_>,
        _scratch: &mut ComponentRunBorderTouchMarkScratch,
    ) -> EidosResult<ComponentRunBorderTouchMarkReport> {
        let _ = self.config;
        mark_component_run_border_touches(args)
    }
}

impl Default for ComponentRunBorderTouchMarker {
    fn default() -> Self {
        Self::new(ComponentRunBorderTouchMarkConfig)
    }
}

impl ComponentRunBorderTouchMarkCleaner {
    pub fn new(config: ComponentRunBorderTouchMarkCleanConfig) -> Self {
        Self {
            marker: ComponentRunBorderTouchMarker::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunBorderTouchMarkCleanConfig {
        self.marker.config()
    }

    pub fn mark(
        &self,
        args: ComponentRunBorderTouchMarkCleanArgs<'_>,
        scratch: &mut ComponentRunBorderTouchMarkCleanScratch,
    ) -> EidosResult<ComponentRunBorderTouchMarkCleanReport> {
        self.marker.mark(args, scratch)
    }
}

impl Default for ComponentRunBorderTouchMarkCleaner {
    fn default() -> Self {
        Self::new(ComponentRunBorderTouchMarkConfig)
    }
}

impl ComponentRunBoundsCollector {
    pub fn new(config: ComponentRunBoundsCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunBoundsCollectConfig {
        self.config
    }

    pub fn collect(
        &self,
        args: ComponentRunBoundsCollectArgs<'_>,
        scratch: &mut ComponentRunBoundsCollectScratch,
    ) -> EidosResult<ComponentRunBoundsCollectReport> {
        let _ = self.config;
        collect_component_run_bounds(args, scratch)
    }
}

impl Default for ComponentRunBoundsCollector {
    fn default() -> Self {
        Self::new(ComponentRunBoundsCollectConfig)
    }
}

impl ComponentRunSupportBitMarker {
    pub fn new(config: ComponentRunSupportBitMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunSupportBitMarkConfig {
        self.config
    }

    pub fn mark<R: ByteMaskRoiBounds>(
        &self,
        args: ComponentRunSupportBitMarkArgs<R>,
        _scratch: &mut ComponentRunSupportBitMarkScratch,
    ) -> ComponentRunSupportBitMarkReport {
        let _ = self.config;
        mark_component_run_support_bits(args)
    }
}

impl Default for ComponentRunSupportBitMarker {
    fn default() -> Self {
        Self::new(ComponentRunSupportBitMarkConfig)
    }
}

impl ComponentRunEntrySupportBitMarker {
    pub fn new(config: ComponentRunSupportBitMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunSupportBitMarkConfig {
        self.config
    }

    pub fn mark<Run, Roi>(
        &self,
        args: ComponentRunEntrySupportBitMarkArgs<Run, Roi>,
        scratch: &mut ComponentRunSupportBitMarkScratch,
    ) -> ComponentRunSupportBitMarkReport
    where
        Run: ComponentRunSpanEntry,
        Roi: ByteMaskRoiBounds,
    {
        ComponentRunSupportBitMarker::new(self.config).mark(
            ComponentRunSupportBitMarkArgs {
                run: args.run.to_component_run_span(),
                bbox: args.bbox,
                bits: args.bits,
            },
            scratch,
        )
    }
}

impl Default for ComponentRunEntrySupportBitMarker {
    fn default() -> Self {
        Self::new(ComponentRunSupportBitMarkConfig)
    }
}

impl TraceComponentRunSupportBitMarker {
    pub fn new(config: TraceComponentRunSupportBitMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunSupportBitMarkConfig {
        self.config
    }

    pub fn mark<Run, Roi>(
        &self,
        args: TraceComponentRunSupportBitMarkArgs<Run, Roi>,
        scratch: &mut TraceComponentRunSupportBitMarkScratch,
    ) -> TraceComponentRunSupportBitMarkReport
    where
        Run: ComponentRunSpanEntry,
        Roi: ByteMaskRoiBounds,
    {
        ComponentRunEntrySupportBitMarker::new(self.config).mark(args, &mut scratch.mark)
    }
}

impl Default for TraceComponentRunSupportBitMarker {
    fn default() -> Self {
        Self::new(ComponentRunSupportBitMarkConfig)
    }
}

impl TraceComponentRunSupportBitMarkCleaner {
    pub fn new(config: TraceComponentRunSupportBitMarkCleanConfig) -> Self {
        Self {
            marker: TraceComponentRunSupportBitMarker::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunSupportBitMarkCleanConfig {
        self.marker.config()
    }

    pub fn mark<Run, Roi>(
        &self,
        args: TraceComponentRunSupportBitMarkCleanArgs<Run, Roi>,
        scratch: &mut TraceComponentRunSupportBitMarkCleanScratch,
    ) -> TraceComponentRunSupportBitMarkCleanReport
    where
        Run: ComponentRunSpanEntry,
        Roi: ByteMaskRoiBounds,
    {
        self.marker.mark(args, scratch)
    }
}

impl Default for TraceComponentRunSupportBitMarkCleaner {
    fn default() -> Self {
        Self::new(ComponentRunSupportBitMarkConfig)
    }
}

impl ComponentRunEntrySupportBitsMarker {
    pub fn new(config: ComponentRunEntrySupportBitsMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntrySupportBitsMarkConfig {
        self.config
    }

    pub fn mark<Run>(
        &self,
        args: ComponentRunEntrySupportBitsMarkArgs<'_, Run>,
        _scratch: &mut ComponentRunEntrySupportBitsMarkScratch,
    ) -> EidosResult<ComponentRunEntrySupportBitsMarkReport>
    where
        Run: ComponentRunSpanEntry,
    {
        let _ = self.config;
        mark_component_run_entry_support_bits(args)
    }
}

impl Default for ComponentRunEntrySupportBitsMarker {
    fn default() -> Self {
        Self::new(ComponentRunEntrySupportBitsMarkConfig::default())
    }
}

impl TraceComponentRunSupportBitsMarker {
    pub fn new(config: TraceComponentRunSupportBitsMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunSupportBitsMarkConfig {
        self.config
    }

    pub fn mark<Run>(
        &self,
        args: TraceComponentRunSupportBitsMarkArgs<'_, Run>,
        scratch: &mut TraceComponentRunSupportBitsMarkScratch,
    ) -> EidosResult<TraceComponentRunSupportBitsMarkReport>
    where
        Run: ComponentRunSpanEntry,
    {
        ComponentRunEntrySupportBitsMarker::new(self.config).mark(args, &mut scratch.mark)
    }
}

impl Default for TraceComponentRunSupportBitsMarker {
    fn default() -> Self {
        Self::new(TraceComponentRunSupportBitsMarkConfig::default())
    }
}

impl TraceComponentRunSupportBitsMarkCleaner {
    pub fn new(config: TraceComponentRunSupportBitsMarkCleanConfig) -> Self {
        Self {
            marker: TraceComponentRunSupportBitsMarker::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunSupportBitsMarkCleanConfig {
        self.marker.config()
    }

    pub fn mark<Run>(
        &self,
        args: TraceComponentRunSupportBitsMarkCleanArgs<'_, Run>,
        scratch: &mut TraceComponentRunSupportBitsMarkCleanScratch,
    ) -> EidosResult<TraceComponentRunSupportBitsMarkCleanReport>
    where
        Run: ComponentRunSpanEntry,
    {
        self.marker.mark(args, scratch)
    }
}

impl Default for TraceComponentRunSupportBitsMarkCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunSupportBitsMarkConfig::default())
    }
}

type ComponentBoundsSlices<'a> = (
    &'a mut [usize],
    &'a mut [usize],
    &'a mut [usize],
    &'a mut [usize],
    &'a mut [usize],
);

fn merge_component_run_split_boundary_impl(
    split_y: usize,
    current_label_offset: usize,
    runs: &[ComponentRunSpan],
    row_offsets: &[usize],
    parent: &mut [usize],
    mut bounds: Option<ComponentBoundsSlices<'_>>,
) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_start = prev_end;
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    if prev_start > prev_end || curr_start > curr_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary row offsets are not monotonic",
        });
    }

    let mut report = ComponentRunSplitBoundaryMergeReport {
        current_run_count: curr_end.saturating_sub(curr_start),
        ..ComponentRunSplitBoundaryMergeReport::default()
    };
    let mut prev_start_index = prev_start;
    for run in runs[curr_start..curr_end].iter().copied() {
        while prev_start_index < prev_end && runs[prev_start_index].end_x < run.start_x {
            prev_start_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
        let mut prev_index = prev_start_index;
        let current_label = (run.label as usize).saturating_add(current_label_offset);
        while prev_index < prev_end && runs[prev_index].start_x <= run.end_x {
            let prev = runs[prev_index];
            if let Some((ref mut x0, ref mut y0, ref mut x1, ref mut y1, ref mut pixels)) = bounds {
                component_label_union_min_root_with_stats(
                    parent,
                    *x0,
                    *y0,
                    *x1,
                    *y1,
                    *pixels,
                    current_label,
                    prev.label as usize,
                );
            } else {
                component_label_union_min_root(parent, current_label, prev.label as usize);
            }
            report.union_count = report.union_count.saturating_add(1);
            prev_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
    }
    Ok(report)
}

fn merge_component_run_entry_split_boundary_impl<R: ComponentRunSpanEntry>(
    split_y: usize,
    current_label_offset: usize,
    runs: &[R],
    row_offsets: &[usize],
    parent: &mut [usize],
    mut bounds: Option<ComponentBoundsSlices<'_>>,
) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_start = prev_end;
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    if prev_start > prev_end || curr_start > curr_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary row offsets are not monotonic",
        });
    }

    let mut report = ComponentRunSplitBoundaryMergeReport {
        current_run_count: curr_end.saturating_sub(curr_start),
        ..ComponentRunSplitBoundaryMergeReport::default()
    };
    let mut prev_start_index = prev_start;
    for run in runs[curr_start..curr_end].iter().copied() {
        while prev_start_index < prev_end
            && runs[prev_start_index].component_x1() < run.component_x0()
        {
            prev_start_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
        let mut prev_index = prev_start_index;
        let current_label = run.component_label().saturating_add(current_label_offset);
        while prev_index < prev_end && runs[prev_index].component_x0() <= run.component_x1() {
            let prev = runs[prev_index];
            if let Some((ref mut x0, ref mut y0, ref mut x1, ref mut y1, ref mut pixels)) = bounds {
                component_label_union_min_root_with_stats(
                    parent,
                    *x0,
                    *y0,
                    *x1,
                    *y1,
                    *pixels,
                    current_label,
                    prev.component_label(),
                );
            } else {
                component_label_union_min_root(parent, current_label, prev.component_label());
            }
            report.union_count = report.union_count.saturating_add(1);
            prev_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
    }
    Ok(report)
}

fn merge_component_run_entry_split_boundary_root_areas_impl<R: ComponentRunSpanEntry>(
    split_y: usize,
    current_label_offset: usize,
    runs: &[R],
    row_offsets: &[usize],
    parent: &mut [usize],
    root_areas: &mut [usize],
) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
    if root_areas.len() < parent.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary root areas are shorter than parent labels",
        });
    }
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_start = prev_end;
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    if prev_start > prev_end || curr_start > curr_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary row offsets are not monotonic",
        });
    }

    let mut report = ComponentRunSplitBoundaryMergeReport {
        current_run_count: curr_end.saturating_sub(curr_start),
        ..ComponentRunSplitBoundaryMergeReport::default()
    };
    let mut prev_start_index = prev_start;
    for run in runs[curr_start..curr_end].iter().copied() {
        while prev_start_index < prev_end
            && runs[prev_start_index].component_x1() < run.component_x0()
        {
            prev_start_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
        let mut prev_index = prev_start_index;
        let current_label = run.component_label().saturating_add(current_label_offset);
        while prev_index < prev_end && runs[prev_index].component_x0() <= run.component_x1() {
            let current_root = cc_find(parent, current_label);
            let previous_root = cc_find(parent, runs[prev_index].component_label());
            if current_root != previous_root {
                let (keep, drop) = if current_root < previous_root {
                    (current_root, previous_root)
                } else {
                    (previous_root, current_root)
                };
                parent[drop] = keep;
                let dropped_area = std::mem::take(&mut root_areas[drop]);
                root_areas[keep] = root_areas[keep].saturating_add(dropped_area);
            }
            report.union_count = report.union_count.saturating_add(1);
            prev_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
    }
    Ok(report)
}

fn merge_component_run_entry_split_boundary_impl_with_events<
    R: ComponentRunSpanEntry,
    S: ComponentRunLabelEventSink,
>(
    split_y: usize,
    current_label_offset: usize,
    runs: &[R],
    row_offsets: &[usize],
    parent: &mut [usize],
    mut bounds: Option<ComponentBoundsSlices<'_>>,
    sink: &mut S,
) -> EidosResult<ComponentRunSplitBoundaryMergeReport> {
    let prev_start = row_offsets[split_y - 1].min(runs.len());
    let prev_end = row_offsets[split_y].min(runs.len());
    let curr_start = prev_end;
    let curr_end = row_offsets[split_y + 1].min(runs.len());
    if prev_start > prev_end || curr_start > curr_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run split boundary row offsets are not monotonic",
        });
    }

    let mut report = ComponentRunSplitBoundaryMergeReport {
        current_run_count: curr_end.saturating_sub(curr_start),
        ..ComponentRunSplitBoundaryMergeReport::default()
    };
    let mut prev_start_index = prev_start;
    for (current_offset, run) in runs[curr_start..curr_end].iter().copied().enumerate() {
        while prev_start_index < prev_end
            && runs[prev_start_index].component_x1() < run.component_x0()
        {
            prev_start_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
        let mut prev_index = prev_start_index;
        let current_label = run.component_label().saturating_add(current_label_offset);
        while prev_index < prev_end && runs[prev_index].component_x0() <= run.component_x1() {
            let prev = runs[prev_index];
            let previous_label = prev.component_label();
            let current_root = cc_find(parent, current_label);
            let previous_root = cc_find(parent, previous_label);
            if current_root != previous_root {
                let (keep, drop) = if current_root < previous_root {
                    (current_root, previous_root)
                } else {
                    (previous_root, current_root)
                };
                sink.union(ComponentRunLabelUnionEvent {
                    run_index: curr_start + current_offset,
                    previous_run_index: prev_index,
                    current_label,
                    previous_label,
                    keep,
                    drop,
                });
            }
            if let Some((ref mut x0, ref mut y0, ref mut x1, ref mut y1, ref mut pixels)) = bounds {
                component_label_union_min_root_with_stats_from_roots(
                    parent,
                    *x0,
                    *y0,
                    *x1,
                    *y1,
                    *pixels,
                    current_root,
                    previous_root,
                );
            } else {
                component_label_union_min_root_from_roots(parent, current_root, previous_root);
            }
            report.union_count = report.union_count.saturating_add(1);
            prev_index += 1;
            report.previous_scan_count = report.previous_scan_count.saturating_add(1);
        }
    }
    Ok(report)
}

fn collect_component_run_bounds(
    args: ComponentRunBoundsCollectArgs<'_>,
    scratch: &mut ComponentRunBoundsCollectScratch,
) -> EidosResult<ComponentRunBoundsCollectReport> {
    scratch.bounds.clear();
    scratch
        .bounds
        .reserve(args.runs.len().min(args.label_count));
    scratch.seen_slot.clear();
    scratch.seen_slot.resize(args.label_count, usize::MAX);

    for run in args.runs.iter_mut() {
        let label = run.label as usize;
        if label >= args.parent.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run bounds label is outside parent table",
            });
        }
        let root = component_label_find_readonly(args.parent, label);
        if root >= args.label_count {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run bounds root is outside label count",
            });
        }
        run.label = root as u32;
        let slot = scratch.seen_slot[root];
        let x0 = run.start_x as usize;
        let y0 = run.y as usize;
        let x1 = run.end_x as usize;
        let y1 = y0.saturating_add(1);
        let pixels = x1.saturating_sub(x0);
        if slot == usize::MAX {
            scratch.seen_slot[root] = scratch.bounds.len();
            scratch.bounds.push(ComponentRunRootBounds {
                root,
                x0,
                y0,
                x1,
                y1,
                pixels,
            });
        } else {
            let bounds = &mut scratch.bounds[slot];
            bounds.x0 = bounds.x0.min(x0);
            bounds.y0 = bounds.y0.min(y0);
            bounds.x1 = bounds.x1.max(x1);
            bounds.y1 = bounds.y1.max(y1);
            bounds.pixels = bounds.pixels.saturating_add(pixels);
        }
    }

    Ok(ComponentRunBoundsCollectReport {
        run_count: args.runs.len(),
        root_count: scratch.bounds.len(),
    })
}

fn mark_component_run_support_bits<R: ByteMaskRoiBounds>(
    args: ComponentRunSupportBitMarkArgs<R>,
) -> ComponentRunSupportBitMarkReport {
    let width = args.bbox.x1().saturating_sub(args.bbox.x0());
    let height = args.bbox.y1().saturating_sub(args.bbox.y0());
    if width == 0 || height == 0 {
        return ComponentRunSupportBitMarkReport {
            bits: args.bits,
            ..ComponentRunSupportBitMarkReport::default()
        };
    }

    let x_band = width.div_ceil(4).max(1);
    let y_band = height.div_ceil(4).max(1);
    let left_x1 = args.bbox.x0().saturating_add(x_band).min(args.bbox.x1());
    let right_x0 = args.bbox.x1().saturating_sub(x_band).max(args.bbox.x0());
    let top_y1 = args.bbox.y0().saturating_add(y_band).min(args.bbox.y1());
    let bottom_y0 = args.bbox.y1().saturating_sub(y_band).max(args.bbox.y0());
    let run_x0 = (args.run.start_x as usize).min(args.bbox.x1());
    let run_x1 = (args.run.end_x as usize).min(args.bbox.x1());
    let y = args.run.y as usize;

    let touches_left = run_x0 < left_x1;
    let touches_right = run_x1 > right_x0;
    let touches_top = y < top_y1;
    let touches_bottom = y.saturating_add(1) > bottom_y0;

    let mut bits = args.bits;
    if touches_top {
        bits |= 1 << 0;
    }
    if touches_bottom {
        bits |= 1 << 1;
    }
    if touches_left {
        bits |= 1 << 2;
    }
    if touches_right {
        bits |= 1 << 3;
    }
    if touches_top && touches_left {
        bits |= 1 << 4;
    }
    if touches_top && touches_right {
        bits |= 1 << 5;
    }
    if touches_bottom && touches_right {
        bits |= 1 << 6;
    }
    if touches_bottom && touches_left {
        bits |= 1 << 7;
    }

    ComponentRunSupportBitMarkReport {
        bits,
        touched_side_count: (bits & 0x0f).count_ones(),
        touched_corner_count: (bits >> 4).count_ones(),
    }
}

fn mark_component_run_entry_support_bits<Run: ComponentRunSpanEntry>(
    args: ComponentRunEntrySupportBitsMarkArgs<'_, Run>,
) -> EidosResult<ComponentRunEntrySupportBitsMarkReport> {
    let label_count = args.active_roots.len();
    if args.support_bits.len() < label_count
        || args.x0.len() < label_count
        || args.y0.len() < label_count
        || args.x1.len() < label_count
        || args.y1.len() < label_count
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run support bit marker component tables are smaller than active roots",
        });
    }

    let mut report = ComponentRunEntrySupportBitsMarkReport {
        run_count: args.runs.len(),
        active_root_count: args
            .active_roots
            .iter()
            .filter(|&&active| active != 0)
            .count(),
        ..ComponentRunEntrySupportBitsMarkReport::default()
    };

    for run in args.runs.iter().copied() {
        let root = run.component_label();
        if root >= label_count || args.active_roots[root] == 0 {
            continue;
        }

        let bbox = crate::ByteMaskRoi {
            x0: args.x0[root].min(args.frame_width),
            y0: args.y0[root].min(args.frame_height),
            x1: args.x1[root].min(args.frame_width),
            y1: args.y1[root].min(args.frame_height),
        };
        args.support_bits[root] = mark_component_run_support_bits(ComponentRunSupportBitMarkArgs {
            run: run.to_component_run_span(),
            bbox,
            bits: args.support_bits[root],
        })
        .bits;
        report.marked_run_count = report.marked_run_count.saturating_add(1);
    }

    Ok(report)
}

fn mark_component_run_border_touches(
    args: ComponentRunBorderTouchMarkArgs<'_>,
) -> EidosResult<ComponentRunBorderTouchMarkReport> {
    if args.width == 0 || args.height == 0 {
        return Ok(ComponentRunBorderTouchMarkReport {
            run_count: args.runs.len(),
            ..ComponentRunBorderTouchMarkReport::default()
        });
    }

    let mut report = ComponentRunBorderTouchMarkReport {
        run_count: args.runs.len(),
        ..ComponentRunBorderTouchMarkReport::default()
    };
    for run in args.runs.iter_mut() {
        let label = run.label as usize;
        if label >= args.parent.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run border touch label is outside parent table",
            });
        }
        let root = cc_find(args.parent, label);
        if root >= args.active.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run border touch root is outside active table",
            });
        }
        run.label = root as u32;
        if run.y == 0
            || run.y.saturating_add(1) as usize == args.height
            || run.start_x == 0
            || run.end_x as usize == args.width
        {
            report.touched_run_count = report.touched_run_count.saturating_add(1);
            if args.active[root] == 0 {
                args.active[root] = 1;
                report.touched_label_count = report.touched_label_count.saturating_add(1);
            }
        }
    }
    Ok(report)
}

#[inline]
pub fn component_label_find_readonly(parent: &[usize], mut index: usize) -> usize {
    if index >= parent.len() {
        return index;
    }
    while parent[index] != index {
        index = parent[index];
        if index >= parent.len() {
            return index;
        }
    }
    index
}

#[inline]
pub fn component_label_find_compressed_or_readonly(parent: &[usize], index: usize) -> usize {
    if index >= parent.len() {
        return index;
    }
    let root = parent[index];
    if root < parent.len() && parent[root] == root {
        root
    } else {
        component_label_find_readonly(parent, index)
    }
}

#[inline]
pub fn component_label_find_compress(parent: &mut [usize], index: usize) -> usize {
    cc_find(parent, index)
}

#[derive(Debug)]
pub struct TraceComponentLabelResolveArgs<'a> {
    pub parent: &'a [usize],
    pub label: usize,
}

#[derive(Debug)]
pub struct TraceComponentLabelCompressArgs<'a> {
    pub parent: &'a mut [usize],
    pub label: usize,
}

#[derive(Debug)]
pub struct TraceComponentLabelCompressAllArgs<'a> {
    pub parent: &'a mut [usize],
    pub label_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentLabelResolveConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentLabelResolveReport {
    pub root: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentLabelCompressAllReport {
    pub label_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentLabelResolveScratch;

pub struct TraceComponentLabelResolver {
    config: TraceComponentLabelResolveConfig,
}

pub type TraceComponentLabelResolveCleanArgs<'a> = TraceComponentLabelResolveArgs<'a>;
pub type TraceComponentLabelCompressCleanArgs<'a> = TraceComponentLabelCompressArgs<'a>;
pub type TraceComponentLabelCompressAllCleanArgs<'a> = TraceComponentLabelCompressAllArgs<'a>;
pub type TraceComponentLabelResolveCleanConfig = TraceComponentLabelResolveConfig;
pub type TraceComponentLabelResolveCleanReport = TraceComponentLabelResolveReport;
pub type TraceComponentLabelCompressAllCleanReport = TraceComponentLabelCompressAllReport;
pub type TraceComponentLabelResolveCleanScratch = TraceComponentLabelResolveScratch;

pub struct TraceComponentLabelResolveCleaner {
    resolver: TraceComponentLabelResolver,
}

#[derive(Debug)]
pub struct TraceComponentRunRootResolveArgs<'a, R> {
    pub runs: &'a mut [R],
    pub run_index: usize,
    pub parent: &'a [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootResolveConfig {
    pub run_labels_rooted: bool,
    pub parent_labels_compressed: bool,
    pub normalize_run_label: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootResolveReport {
    pub root: usize,
    pub label_updated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceComponentRunRootResolveScratch {
    label_resolve: TraceComponentLabelResolveScratch,
}

pub struct TraceComponentRunRootResolver {
    config: TraceComponentRunRootResolveConfig,
}

pub type TraceComponentRunRootResolveCleanArgs<'a, R> = TraceComponentRunRootResolveArgs<'a, R>;
pub type TraceComponentRunRootResolveCleanConfig = TraceComponentRunRootResolveConfig;
pub type TraceComponentRunRootResolveCleanReport = TraceComponentRunRootResolveReport;
pub type TraceComponentRunRootResolveCleanScratch = TraceComponentRunRootResolveScratch;

pub struct TraceComponentRunRootResolveCleaner {
    resolver: TraceComponentRunRootResolver,
}

impl TraceComponentLabelResolver {
    pub fn new(config: TraceComponentLabelResolveConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentLabelResolveConfig {
        self.config
    }

    pub fn find_readonly(
        &self,
        args: TraceComponentLabelResolveArgs<'_>,
        _scratch: &mut TraceComponentLabelResolveScratch,
    ) -> TraceComponentLabelResolveReport {
        let _ = self.config;
        TraceComponentLabelResolveReport {
            root: component_label_find_readonly(args.parent, args.label),
        }
    }

    pub fn find_compressed_or_readonly(
        &self,
        args: TraceComponentLabelResolveArgs<'_>,
        _scratch: &mut TraceComponentLabelResolveScratch,
    ) -> TraceComponentLabelResolveReport {
        let _ = self.config;
        TraceComponentLabelResolveReport {
            root: component_label_find_compressed_or_readonly(args.parent, args.label),
        }
    }

    pub fn find_compress(
        &self,
        args: TraceComponentLabelCompressArgs<'_>,
        _scratch: &mut TraceComponentLabelResolveScratch,
    ) -> TraceComponentLabelResolveReport {
        let _ = self.config;
        TraceComponentLabelResolveReport {
            root: component_label_find_compress(args.parent, args.label),
        }
    }

    pub fn compress_all(
        &self,
        args: TraceComponentLabelCompressAllArgs<'_>,
        scratch: &mut TraceComponentLabelResolveScratch,
    ) -> TraceComponentLabelCompressAllReport {
        let label_count = args.label_count.min(args.parent.len());
        for label in 0..label_count {
            let root = self
                .find_compress(
                    TraceComponentLabelCompressArgs {
                        parent: args.parent,
                        label,
                    },
                    scratch,
                )
                .root;
            args.parent[label] = root;
        }
        TraceComponentLabelCompressAllReport { label_count }
    }
}

impl Default for TraceComponentLabelResolver {
    fn default() -> Self {
        Self::new(TraceComponentLabelResolveConfig)
    }
}

impl TraceComponentLabelResolveCleaner {
    pub fn new(config: TraceComponentLabelResolveCleanConfig) -> Self {
        Self {
            resolver: TraceComponentLabelResolver::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentLabelResolveCleanConfig {
        self.resolver.config()
    }

    pub fn find_readonly(
        &self,
        args: TraceComponentLabelResolveCleanArgs<'_>,
        scratch: &mut TraceComponentLabelResolveCleanScratch,
    ) -> TraceComponentLabelResolveCleanReport {
        self.resolver.find_readonly(args, scratch)
    }

    pub fn find_compressed_or_readonly(
        &self,
        args: TraceComponentLabelResolveCleanArgs<'_>,
        scratch: &mut TraceComponentLabelResolveCleanScratch,
    ) -> TraceComponentLabelResolveCleanReport {
        self.resolver.find_compressed_or_readonly(args, scratch)
    }

    pub fn find_compress(
        &self,
        args: TraceComponentLabelCompressCleanArgs<'_>,
        scratch: &mut TraceComponentLabelResolveCleanScratch,
    ) -> TraceComponentLabelResolveCleanReport {
        self.resolver.find_compress(args, scratch)
    }

    pub fn compress_all(
        &self,
        args: TraceComponentLabelCompressAllCleanArgs<'_>,
        scratch: &mut TraceComponentLabelResolveCleanScratch,
    ) -> TraceComponentLabelCompressAllCleanReport {
        self.resolver.compress_all(args, scratch)
    }
}

impl Default for TraceComponentLabelResolveCleaner {
    fn default() -> Self {
        Self::new(TraceComponentLabelResolveConfig)
    }
}

impl TraceComponentRunRootResolver {
    pub fn new(config: TraceComponentRunRootResolveConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunRootResolveConfig {
        self.config
    }

    pub fn resolve<R>(
        &self,
        args: TraceComponentRunRootResolveArgs<'_, R>,
        scratch: &mut TraceComponentRunRootResolveScratch,
    ) -> TraceComponentRunRootResolveReport
    where
        R: ComponentRunSpanMutEntry,
    {
        let run = args.runs[args.run_index];
        let label = run.component_label();
        let root = if self.config.run_labels_rooted {
            label
        } else if self.config.parent_labels_compressed {
            TraceComponentLabelResolver::default()
                .find_compressed_or_readonly(
                    TraceComponentLabelResolveArgs {
                        parent: args.parent,
                        label,
                    },
                    &mut scratch.label_resolve,
                )
                .root
        } else {
            TraceComponentLabelResolver::default()
                .find_readonly(
                    TraceComponentLabelResolveArgs {
                        parent: args.parent,
                        label,
                    },
                    &mut scratch.label_resolve,
                )
                .root
        };
        let label_updated =
            self.config.normalize_run_label && !self.config.run_labels_rooted && label != root;
        if label_updated {
            args.runs[args.run_index].set_component_label(root);
        }
        TraceComponentRunRootResolveReport {
            root,
            label_updated,
        }
    }
}

impl Default for TraceComponentRunRootResolver {
    fn default() -> Self {
        Self::new(TraceComponentRunRootResolveConfig::default())
    }
}

impl TraceComponentRunRootResolveCleaner {
    pub fn new(config: TraceComponentRunRootResolveCleanConfig) -> Self {
        Self {
            resolver: TraceComponentRunRootResolver::new(config),
        }
    }

    pub fn config(&self) -> TraceComponentRunRootResolveCleanConfig {
        self.resolver.config()
    }

    pub fn resolve<R>(
        &self,
        args: TraceComponentRunRootResolveCleanArgs<'_, R>,
        scratch: &mut TraceComponentRunRootResolveCleanScratch,
    ) -> TraceComponentRunRootResolveCleanReport
    where
        R: ComponentRunSpanMutEntry,
    {
        self.resolver.resolve(args, scratch)
    }
}

impl Default for TraceComponentRunRootResolveCleaner {
    fn default() -> Self {
        Self::new(TraceComponentRunRootResolveConfig::default())
    }
}

#[inline]
pub fn component_label_union_min_root(parent: &mut [usize], a: usize, b: usize) {
    let root_a = cc_find(parent, a);
    let root_b = cc_find(parent, b);
    component_label_union_min_root_from_roots(parent, root_a, root_b);
}

#[inline]
fn component_label_union_min_root_from_roots(parent: &mut [usize], root_a: usize, root_b: usize) {
    if root_a < root_b {
        parent[root_b] = root_a;
    } else if root_b < root_a {
        parent[root_a] = root_b;
    }
}

#[inline]
pub fn component_label_union_new_label_min_root(
    parent: &mut [usize],
    root: usize,
    prev_label: usize,
) -> usize {
    cc_union_new_label_min_root(parent, root, prev_label)
}

#[inline]
#[allow(clippy::too_many_arguments)]
pub fn component_label_union_min_root_with_stats(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    a: usize,
    b: usize,
) {
    let root_a = cc_find(parent, a);
    let root_b = cc_find(parent, b);
    component_label_union_min_root_with_stats_from_roots(
        parent, x0, y0, x1, y1, pixels, root_a, root_b,
    );
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn component_label_union_min_root_with_stats_from_roots(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    root_a: usize,
    root_b: usize,
) {
    if root_a == root_b {
        return;
    }
    let (keep, drop) = if root_a < root_b {
        (root_a, root_b)
    } else {
        (root_b, root_a)
    };
    parent[drop] = keep;
    x0[keep] = x0[keep].min(x0[drop]);
    y0[keep] = y0[keep].min(y0[drop]);
    x1[keep] = x1[keep].max(x1[drop]);
    y1[keep] = y1[keep].max(y1[drop]);
    pixels[keep] = pixels[keep].saturating_add(pixels[drop]);
    pixels[drop] = 0;
}

#[inline]
#[allow(clippy::too_many_arguments)]
pub fn component_label_union_new_label_min_root_with_stats(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    root: usize,
    prev_label: usize,
) -> usize {
    cc_union_new_label_min_root_with_stats(parent, x0, y0, x1, y1, pixels, root, prev_label)
}

fn cc_find(parent: &mut [usize], mut index: usize) -> usize {
    let mut root = index;
    while parent[root] != root {
        root = parent[root];
    }
    while parent[index] != index {
        let next = parent[index];
        parent[index] = root;
        index = next;
    }
    root
}

fn cc_union_new_label_min_root(parent: &mut [usize], root: usize, prev_label: usize) -> usize {
    let root = if parent[root] == root {
        root
    } else {
        cc_find(parent, root)
    };
    let prev_root = cc_find(parent, prev_label);
    cc_union_new_label_min_root_with_prev_root(parent, root, prev_root)
}

fn cc_union_new_label_min_root_with_prev_root(
    parent: &mut [usize],
    root: usize,
    prev_root: usize,
) -> usize {
    if root == prev_root {
        return root;
    }
    if prev_root < root {
        parent[root] = prev_root;
        prev_root
    } else {
        parent[prev_root] = root;
        root
    }
}

fn cc_union_new_label_min_root_with_stats(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    root: usize,
    prev_label: usize,
) -> usize {
    let prev_root = cc_find(parent, prev_label);
    cc_union_new_label_min_root_with_prev_root_stats(
        parent, x0, y0, x1, y1, pixels, root, prev_root,
    )
}

#[allow(clippy::too_many_arguments)]
fn cc_union_new_label_min_root_with_prev_root_stats(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    root: usize,
    prev_root: usize,
) -> usize {
    if root == prev_root {
        return root;
    }
    let (keep, drop) = if prev_root < root {
        (prev_root, root)
    } else {
        (root, prev_root)
    };
    parent[drop] = keep;
    x0[keep] = x0[keep].min(x0[drop]);
    y0[keep] = y0[keep].min(y0[drop]);
    x1[keep] = x1[keep].max(x1[drop]);
    y1[keep] = y1[keep].max(y1[drop]);
    pixels[keep] = pixels[keep].saturating_add(pixels[drop]);
    pixels[drop] = 0;
    keep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_existing_runs_and_accumulates_bounds() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 99,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 99,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 8,
                end_x: 9,
                label: 99,
            },
        ];
        let row_offsets = vec![0, 1, 3];
        let mut scratch = ComponentRunLabelScratch::default();
        let report = ComponentRunLabeler::default()
            .apply(
                ComponentRunLabelArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 12,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(report.label_count, 3);
        assert_eq!(scratch.row_offsets, row_offsets);
        let root = scratch.parent[1];
        assert_eq!(root, 0);
        assert_eq!(scratch.x0[root], 1);
        assert_eq!(scratch.y0[root], 0);
        assert_eq!(scratch.x1[root], 5);
        assert_eq!(scratch.y1[root], 2);
        assert_eq!(scratch.pixels[root], 6);
        assert_eq!(scratch.pixels[1], 0);
    }

    #[test]
    fn labels_compact_runs_and_accumulates_bounds() {
        let source = [
            crate::BinaryRun {
                y: 0,
                start_x: 1,
                end_x: 4,
            },
            crate::BinaryRun {
                y: 1,
                start_x: 2,
                end_x: 5,
            },
            crate::BinaryRun {
                y: 2,
                start_x: 7,
                end_x: 9,
            },
        ];
        let mut compact = CompactRunImage::default();
        compact
            .rebuild_from_sorted_binary_runs(10, 3, source)
            .unwrap();
        let mut scratch = CompactRunComponentLabelScratch::default();
        let report = CompactRunComponentLabeler::default()
            .apply(
                CompactRunComponentLabelArgs {
                    runs: &compact,
                    width: 10,
                    height: 3,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            CompactRunComponentLabelReport {
                label_count: 3,
                run_count: 3,
            }
        );
        assert_eq!(scratch.label.row_offsets, [0, 1, 2, 3]);
        let root = scratch.label.parent[1];
        assert_eq!(root, 0);
        assert_eq!(scratch.label.x0[root], 1);
        assert_eq!(scratch.label.y0[root], 0);
        assert_eq!(scratch.label.x1[root], 5);
        assert_eq!(scratch.label.y1[root], 2);
        assert_eq!(scratch.label.pixels[root], 6);
    }

    #[test]
    fn labels_compact_entry_runs_and_accumulates_bounds() {
        let source = [
            crate::BinaryRun {
                y: 0,
                start_x: 1,
                end_x: 4,
            },
            crate::BinaryRun {
                y: 1,
                start_x: 2,
                end_x: 5,
            },
            crate::BinaryRun {
                y: 2,
                start_x: 7,
                end_x: 9,
            },
        ];
        let mut compact = CompactRunImage::default();
        compact
            .rebuild_from_sorted_binary_runs(10, 3, source)
            .unwrap();
        let mut scratch = CompactRunEntryComponentLabelScratch::<ExternalRun>::default();
        let report = CompactRunEntryComponentLabeler::default()
            .apply(
                CompactRunEntryComponentLabelArgs {
                    runs: &compact,
                    width: 10,
                    height: 3,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            CompactRunEntryComponentLabelReport {
                label_count: 3,
                run_count: 3,
            }
        );
        assert_eq!(scratch.row_offsets, [0, 1, 2, 3]);
        assert_eq!(
            scratch.runs,
            vec![
                ExternalRun {
                    y: 0,
                    x0: 1,
                    x1: 4,
                    label: 0,
                },
                ExternalRun {
                    y: 1,
                    x0: 2,
                    x1: 5,
                    label: 1,
                },
                ExternalRun {
                    y: 2,
                    x0: 7,
                    x1: 9,
                    label: 2,
                },
            ]
        );
        let root = scratch.parent[1];
        assert_eq!(root, 0);
        assert_eq!(scratch.x0[root], 1);
        assert_eq!(scratch.y0[root], 0);
        assert_eq!(scratch.x1[root], 5);
        assert_eq!(scratch.y1[root], 2);
        assert_eq!(scratch.pixels[root], 6);
    }

    #[test]
    fn trace_compact_run_component_labels_publish_destination_buffers() {
        let source = [
            crate::BinaryRun {
                y: 0,
                start_x: 1,
                end_x: 4,
            },
            crate::BinaryRun {
                y: 1,
                start_x: 2,
                end_x: 5,
            },
            crate::BinaryRun {
                y: 2,
                start_x: 7,
                end_x: 9,
            },
        ];
        let mut compact = CompactRunImage::default();
        compact
            .rebuild_from_sorted_binary_runs(10, 3, source)
            .unwrap();
        let mut parent = Vec::new();
        let mut labeled_runs = Vec::<ExternalRun>::new();
        let mut row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = TraceCompactRunComponentLabelPublishScratch::<ExternalRun>::default();

        let report = TraceCompactRunComponentLabelPublisher::default()
            .apply(
                TraceCompactRunComponentLabelPublishArgs {
                    runs: &compact,
                    width: 10,
                    height: 3,
                    parent: &mut parent,
                    labeled_runs: &mut labeled_runs,
                    row_offsets: &mut row_offsets,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceCompactRunComponentLabelPublishReport {
                label_count: 3,
                run_count: 3,
            }
        );
        assert_eq!(row_offsets, [0, 1, 2, 3]);
        let root = parent[1];
        assert_eq!(root, 0);
        assert_eq!(labeled_runs[1].label, 1);
        assert_eq!(x0[root], 1);
        assert_eq!(y0[root], 0);
        assert_eq!(x1[root], 5);
        assert_eq!(y1[root], 2);
        assert_eq!(pixels[root], 6);
    }

    #[test]
    fn trace_current_compact_run_component_labels_clear_row_scratch() {
        let source = [
            crate::BinaryRun {
                y: 0,
                start_x: 1,
                end_x: 4,
            },
            crate::BinaryRun {
                y: 1,
                start_x: 2,
                end_x: 5,
            },
            crate::BinaryRun {
                y: 2,
                start_x: 7,
                end_x: 9,
            },
        ];
        let mut compact = CompactRunImage::default();
        compact
            .rebuild_from_sorted_binary_runs(10, 3, source)
            .unwrap();
        let mut parent = Vec::new();
        let mut labeled_runs = Vec::<ExternalRun>::new();
        let mut row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = vec![ExternalRun {
            y: 9,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut current_runs = previous_runs.clone();
        let mut scratch =
            TraceCurrentCompactRunComponentLabelPublishScratch::<ExternalRun>::default();

        let report = TraceCurrentCompactRunComponentLabelPublisher::default()
            .apply(
                TraceCurrentCompactRunComponentLabelPublishArgs {
                    runs: &compact,
                    width: 10,
                    height: 3,
                    parent: &mut parent,
                    labeled_runs: &mut labeled_runs,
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

        assert_eq!(
            report,
            TraceCurrentCompactRunComponentLabelPublishReport {
                label_count: 3,
                run_count: 3,
            }
        );
        assert_eq!(row_offsets, [0, 1, 2, 3]);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn labels_runs_with_configured_merge_gap() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 4,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 1, 2];
        let mut scratch = ComponentRunLabelScratch::default();

        ComponentRunLabeler::new(ComponentRunLabelConfig { merge_gap: 1 })
            .apply(
                ComponentRunLabelArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 5,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(scratch.parent[1], 0);
        assert_eq!(scratch.x0[0], 1);
        assert_eq!(scratch.x1[0], 4);
        assert_eq!(scratch.pixels[0], 2);
    }

    #[test]
    fn online_labels_current_row_against_previous_row() {
        let previous_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 3,
                label: 0,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 8,
                end_x: 10,
                label: 1,
            },
        ];
        let mut current_runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 5,
                end_x: 6,
                label: 0,
            },
        ];
        let mut parent = vec![0, 1];
        let mut scratch = ComponentRunOnlineLabelScratch::default();

        let report = ComponentRunOnlineLabeler::default()
            .apply(
                ComponentRunOnlineLabelArgs {
                    current_runs: &mut current_runs,
                    previous_runs: &previous_runs,
                    parent: &mut parent,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(current_runs[0].label, 0);
        assert_eq!(current_runs[1].label, 2);
        assert_eq!(scratch.current_row_runs, current_runs);
        assert_eq!(report.new_label_count, 1);
    }

    #[test]
    fn buffered_row_labeler_dispatches_reuse_mode() {
        let previous_runs = vec![ComponentRunSpan {
            y: 0,
            start_x: 1,
            end_x: 4,
            label: 0,
        }];
        let mut current_runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 7,
                end_x: 8,
                label: 0,
            },
        ];
        let mut parent = vec![0];
        let mut scratch = ComponentRunOnlineLabelScratch::default();

        let report = ComponentRunBufferedRowLabeler::new(ComponentRunBufferedRowLabelConfig {
            mode: ComponentRunBufferedRowLabelMode::Reuse,
            ..ComponentRunBufferedRowLabelConfig::default()
        })
        .apply(
            ComponentRunBufferedRowLabelArgs {
                current_runs: &mut current_runs,
                previous_runs: &previous_runs,
                parent: &mut parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(current_runs[0].label, 0);
        assert_eq!(current_runs[1].label, 1);
        assert_eq!(report.new_label_count, 1);
        assert_eq!(scratch.current_row_runs, current_runs);
    }

    #[test]
    fn window_row_labeler_labels_row_offsets_and_carries_previous_row() {
        let mut runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 8,
                end_x: 9,
                label: 0,
            },
        ];
        let row_offsets = [0, 1, 3];
        let mut previous_runs = Vec::new();
        let mut current_runs = Vec::new();
        let mut parent = Vec::new();
        let mut scratch = ComponentRunOnlineLabelScratch::default();
        let labeler = ComponentRunWindowRowLabeler::default();

        let first = labeler
            .apply(
                ComponentRunWindowRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 0,
                    y_start: 0,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();
        let second = labeler
            .apply(
                ComponentRunWindowRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 1,
                    y_start: 0,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(first.new_label_count, 1);
        assert_eq!(second.new_label_count, 1);
        assert_eq!(runs[0].label, 0);
        assert_eq!(runs[1].label, 0);
        assert_eq!(runs[2].label, 1);
        assert_eq!(previous_runs, runs[1..3]);
    }

    #[test]
    fn in_place_row_labeler_labels_current_row_from_previous_offsets() {
        let mut runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 8,
                end_x: 9,
                label: 0,
            },
        ];
        let row_offsets = [0, 1, 3];
        let mut parent = Vec::new();
        let mut scratch = ComponentRunInPlaceRowLabelScratch::default();
        let labeler = ComponentRunInPlaceRowLabeler::default();

        labeler
            .apply(
                ComponentRunInPlaceRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 0,
                    y_start: 0,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();
        let report = labeler
            .apply(
                ComponentRunInPlaceRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 1,
                    y_start: 0,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.new_label_count, 1);
        assert_eq!(runs[0].label, 0);
        assert_eq!(runs[1].label, 0);
        assert_eq!(runs[2].label, 1);
    }

    #[test]
    fn in_place_row_labeler_updates_reused_bounds() {
        let mut runs = vec![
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
                label: 0,
            },
        ];
        let row_offsets = [0, 1, 2];
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = ComponentRunInPlaceRowLabelScratch::default();
        let labeler = ComponentRunInPlaceRowLabeler::new(ComponentRunBufferedRowLabelConfig {
            mode: ComponentRunBufferedRowLabelMode::ReuseBounds,
            ..ComponentRunBufferedRowLabelConfig::default()
        });

        labeler
            .apply(
                ComponentRunInPlaceRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 0,
                    y_start: 0,
                    parent: &mut parent,
                    x0: Some(&mut x0),
                    y0: Some(&mut y0),
                    x1: Some(&mut x1),
                    y1: Some(&mut y1),
                    pixels: Some(&mut pixels),
                },
                &mut scratch,
            )
            .unwrap();
        labeler
            .apply(
                ComponentRunInPlaceRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 1,
                    y_start: 0,
                    parent: &mut parent,
                    x0: Some(&mut x0),
                    y0: Some(&mut y0),
                    x1: Some(&mut x1),
                    y1: Some(&mut y1),
                    pixels: Some(&mut pixels),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[1].label, 0);
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 6);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 7);
    }

    #[test]
    fn split_boundary_merger_unions_overlapping_rows() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 8,
                end_x: 10,
                label: 1,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 6,
                label: 2,
            },
        ];
        let row_offsets = [0, 2, 3];
        let mut parent = vec![0, 1, 2];
        let mut scratch = ComponentRunSplitBoundaryMergeScratch;

        let report = ComponentRunSplitBoundaryMerger::default()
            .merge(
                ComponentRunSplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.current_run_count, 1);
        assert_eq!(report.union_count, 1);
        assert_eq!(component_label_find_readonly(&parent, 2), 0);
        assert_eq!(component_label_find_readonly(&parent, 1), 1);
    }

    #[test]
    fn split_boundary_merger_applies_current_label_offset_and_bounds() {
        let runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 6,
                label: 0,
            },
        ];
        let row_offsets = [0, 1, 2];
        let mut parent = vec![0, 1];
        let mut x0 = vec![1, 3];
        let mut y0 = vec![0, 1];
        let mut x1 = vec![4, 6];
        let mut y1 = vec![1, 2];
        let mut pixels = vec![3, 3];
        let mut scratch = ComponentRunSplitBoundaryMergeScratch;

        let report = ComponentRunSplitBoundaryMerger::new(ComponentRunSplitBoundaryMergeConfig {
            merge_bounds: true,
        })
        .merge(
            ComponentRunSplitBoundaryMergeArgs {
                split_y: 1,
                current_label_offset: 1,
                runs: &runs,
                row_offsets: &row_offsets,
                parent: &mut parent,
                x0: Some(&mut x0),
                y0: Some(&mut y0),
                x1: Some(&mut x1),
                y1: Some(&mut y1),
                pixels: Some(&mut pixels),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.union_count, 1);
        assert_eq!(parent[1], 0);
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 6);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 6);
    }

    #[test]
    fn split_boundary_merger_combines_root_areas_once() {
        let runs = vec![
            crate::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 5,
                label: 0,
            },
            crate::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 6,
                label: 1,
            },
        ];
        let row_offsets = [0, 1, 2];
        let mut parent = vec![0, 1];
        let mut root_areas = vec![300, 300];

        let report = ComponentRunEntrySplitBoundaryMerger::default()
            .merge_root_areas(
                ComponentRunEntrySplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut root_areas,
            )
            .unwrap();

        assert_eq!(report.union_count, 1);
        assert_eq!(parent, [0, 0]);
        assert_eq!(root_areas, [600, 0]);
    }

    #[test]
    fn border_touch_marker_compresses_labels_and_marks_exterior_components() {
        let mut runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 2,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 3,
                end_x: 6,
                label: 3,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 0,
                end_x: 2,
                label: 4,
            },
            ComponentRunSpan {
                y: 4,
                start_x: 7,
                end_x: 10,
                label: 5,
            },
        ];
        let mut parent = vec![0, 1, 1, 3, 4, 3];
        let mut active = vec![0; parent.len()];
        let mut scratch = ComponentRunBorderTouchMarkScratch;

        let report = ComponentRunBorderTouchMarker::default()
            .mark(
                ComponentRunBorderTouchMarkArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    active: &mut active,
                    width: 10,
                    height: 5,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 4);
        assert_eq!(report.touched_run_count, 3);
        assert_eq!(report.touched_label_count, 2);
        assert_eq!(runs[0].label, 1);
        assert_eq!(runs[1].label, 3);
        assert_eq!(runs[2].label, 4);
        assert_eq!(runs[3].label, 3);
        assert_eq!(active[1], 0);
        assert_eq!(active[3], 1);
        assert_eq!(active[4], 1);
    }

    #[test]
    fn border_touch_marker_rejects_labels_outside_parent_table() {
        let mut runs = vec![ComponentRunSpan {
            y: 0,
            start_x: 0,
            end_x: 2,
            label: 2,
        }];
        let mut parent = vec![0, 1];
        let mut active = vec![0; parent.len()];
        let mut scratch = ComponentRunBorderTouchMarkScratch;

        let err = ComponentRunBorderTouchMarker::default()
            .mark(
                ComponentRunBorderTouchMarkArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    active: &mut active,
                    width: 4,
                    height: 4,
                },
                &mut scratch,
            )
            .unwrap_err();

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    #[test]
    fn trace_component_label_resolver_finds_and_compresses_roots() {
        let mut parent = vec![0, 2, 2, 4, 4];
        let mut scratch = TraceComponentLabelResolveScratch;
        let resolver = TraceComponentLabelResolver::default();

        let readonly = resolver.find_readonly(
            TraceComponentLabelResolveArgs {
                parent: &parent,
                label: 1,
            },
            &mut scratch,
        );
        let compressed_or_readonly = resolver.find_compressed_or_readonly(
            TraceComponentLabelResolveArgs {
                parent: &parent,
                label: 3,
            },
            &mut scratch,
        );
        let compressed = resolver.find_compress(
            TraceComponentLabelCompressArgs {
                parent: &mut parent,
                label: 1,
            },
            &mut scratch,
        );

        assert_eq!(readonly, TraceComponentLabelResolveReport { root: 2 });
        assert_eq!(
            compressed_or_readonly,
            TraceComponentLabelResolveReport { root: 4 }
        );
        assert_eq!(compressed, TraceComponentLabelResolveReport { root: 2 });
        assert_eq!(parent[1], 2);
    }

    #[test]
    fn trace_component_label_resolver_compresses_parent_prefix() {
        let mut parent = vec![1, 2, 2, 4, 4];
        let mut scratch = TraceComponentLabelResolveScratch;

        let report = TraceComponentLabelResolver::default().compress_all(
            TraceComponentLabelCompressAllArgs {
                parent: &mut parent,
                label_count: 3,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            TraceComponentLabelCompressAllReport { label_count: 3 }
        );
        assert_eq!(parent, vec![2, 2, 2, 4, 4]);
    }

    #[test]
    fn trace_component_run_root_resolver_normalizes_unrooted_run_labels() {
        let parent = vec![0, 2, 2, 4, 4];
        let mut runs = vec![crate::ComponentRunRecord {
            y: 3,
            x0: 7,
            x1: 11,
            label: 3,
        }];
        let mut scratch = TraceComponentRunRootResolveScratch::default();

        let report = TraceComponentRunRootResolver::new(TraceComponentRunRootResolveConfig {
            run_labels_rooted: false,
            parent_labels_compressed: true,
            normalize_run_label: true,
        })
        .resolve(
            TraceComponentRunRootResolveArgs {
                runs: &mut runs,
                run_index: 0,
                parent: &parent,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            TraceComponentRunRootResolveReport {
                root: 4,
                label_updated: true,
            }
        );
        let resolved_label = runs[0].label;
        assert_eq!(resolved_label, 4);
    }

    #[test]
    fn trace_component_run_root_resolver_preserves_rooted_run_labels() {
        let parent = vec![0, 2, 2, 4, 4];
        let mut runs = vec![crate::ComponentRunRecord {
            y: 3,
            x0: 7,
            x1: 11,
            label: 3,
        }];
        let mut scratch = TraceComponentRunRootResolveScratch::default();

        let report = TraceComponentRunRootResolver::new(TraceComponentRunRootResolveConfig {
            run_labels_rooted: true,
            parent_labels_compressed: false,
            normalize_run_label: true,
        })
        .resolve(
            TraceComponentRunRootResolveArgs {
                runs: &mut runs,
                run_index: 0,
                parent: &parent,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            TraceComponentRunRootResolveReport {
                root: 3,
                label_updated: false,
            }
        );
        let rooted_label = runs[0].label;
        assert_eq!(rooted_label, 3);
    }

    #[test]
    fn bounds_collector_normalizes_labels_and_aggregates_root_bounds() {
        let mut runs = vec![
            ComponentRunSpan {
                y: 2,
                start_x: 4,
                end_x: 7,
                label: 2,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 1,
                end_x: 5,
                label: 1,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 8,
                end_x: 10,
                label: 3,
            },
        ];
        let parent = vec![0, 1, 1, 3];
        let mut scratch = ComponentRunBoundsCollectScratch::default();

        let report = ComponentRunBoundsCollector::default()
            .collect(
                ComponentRunBoundsCollectArgs {
                    runs: &mut runs,
                    parent: &parent,
                    label_count: parent.len(),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(report.root_count, 2);
        assert_eq!(runs[0].label, 1);
        assert_eq!(runs[1].label, 1);
        assert_eq!(runs[2].label, 3);
        assert_eq!(
            scratch.bounds,
            vec![
                ComponentRunRootBounds {
                    root: 1,
                    x0: 1,
                    y0: 2,
                    x1: 7,
                    y1: 4,
                    pixels: 7,
                },
                ComponentRunRootBounds {
                    root: 3,
                    x0: 8,
                    y0: 0,
                    x1: 10,
                    y1: 1,
                    pixels: 2,
                },
            ]
        );
    }

    #[test]
    fn trace_bounds_collector_normalizes_external_labels_and_aggregates_root_bounds() {
        let mut runs = vec![
            ExternalRun {
                y: 2,
                x0: 4,
                x1: 7,
                label: 2,
            },
            ExternalRun {
                y: 3,
                x0: 1,
                x1: 5,
                label: 1,
            },
            ExternalRun {
                y: 0,
                x0: 8,
                x1: 10,
                label: 3,
            },
        ];
        let parent = vec![0, 1, 1, 3];
        let mut scratch = TraceComponentRunBoundsCollectScratch::default();

        let report = TraceComponentRunBoundsCollector::default()
            .collect(
                TraceComponentRunBoundsCollectArgs {
                    runs: &mut runs,
                    parent: &parent,
                    label_count: parent.len(),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(report.root_count, 2);
        assert_eq!(runs[0].label, 1);
        assert_eq!(runs[1].label, 1);
        assert_eq!(runs[2].label, 3);
        assert_eq!(
            scratch.bounds,
            vec![
                ComponentRunRootBounds {
                    root: 1,
                    x0: 1,
                    y0: 2,
                    x1: 7,
                    y1: 4,
                    pixels: 7,
                },
                ComponentRunRootBounds {
                    root: 3,
                    x0: 8,
                    y0: 0,
                    x1: 10,
                    y1: 1,
                    pixels: 2,
                },
            ]
        );
    }

    #[test]
    fn clean_bounds_collector_exposes_bounds_without_scratch_leak() {
        let mut runs = vec![
            ExternalRun {
                y: 2,
                x0: 4,
                x1: 7,
                label: 2,
            },
            ExternalRun {
                y: 3,
                x0: 1,
                x1: 5,
                label: 1,
            },
        ];
        let parent = vec![0, 1, 1];
        let mut scratch = TraceComponentRunBoundsCollectCleanScratch::default();
        let mut observed_bounds = Vec::new();

        let report = TraceComponentRunBoundsCollectCleaner::default()
            .collect_with_bounds(
                TraceComponentRunBoundsCollectCleanArgs {
                    runs: &mut runs,
                    parent: &parent,
                    label_count: parent.len(),
                },
                &mut scratch,
                |_report, bounds| observed_bounds.extend_from_slice(bounds),
            )
            .unwrap();

        assert_eq!(report.run_count, 2);
        assert_eq!(report.root_count, 1);
        assert_eq!(runs[0].label, 1);
        assert_eq!(runs[1].label, 1);
        assert_eq!(
            observed_bounds,
            vec![ComponentRunRootBounds {
                root: 1,
                x0: 1,
                y0: 2,
                x1: 7,
                y1: 4,
                pixels: 7,
            }]
        );
    }

    #[test]
    fn bounds_collector_rejects_root_outside_label_count() {
        let mut runs = vec![ComponentRunSpan {
            y: 0,
            start_x: 1,
            end_x: 3,
            label: 2,
        }];
        let parent = vec![0, 1, 2];
        let mut scratch = ComponentRunBoundsCollectScratch::default();

        let err = ComponentRunBoundsCollector::default()
            .collect(
                ComponentRunBoundsCollectArgs {
                    runs: &mut runs,
                    parent: &parent,
                    label_count: 2,
                },
                &mut scratch,
            )
            .unwrap_err();

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    #[test]
    fn support_bit_marker_marks_sides_and_corners() {
        let mut scratch = ComponentRunSupportBitMarkScratch;
        let report = ComponentRunSupportBitMarker::default().mark(
            ComponentRunSupportBitMarkArgs {
                run: ComponentRunSpan {
                    y: 4,
                    start_x: 0,
                    end_x: 10,
                    label: 0,
                },
                bbox: crate::ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 10,
                    y1: 5,
                },
                bits: 0,
            },
            &mut scratch,
        );

        assert_eq!(report.bits & 0x0f, 0b1110);
        assert_eq!(report.bits >> 4, 0b1100);
        assert_eq!(report.touched_side_count, 3);
        assert_eq!(report.touched_corner_count, 2);
    }

    #[test]
    fn support_bit_marker_accepts_external_component_runs() {
        let mut scratch = ComponentRunSupportBitMarkScratch;
        let report = ComponentRunEntrySupportBitMarker::default().mark(
            ComponentRunEntrySupportBitMarkArgs {
                run: ExternalRun {
                    y: 4,
                    x0: 0,
                    x1: 10,
                    label: 0,
                },
                bbox: crate::ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 10,
                    y1: 5,
                },
                bits: 0,
            },
            &mut scratch,
        );

        assert_eq!(report.bits & 0x0f, 0b1110);
        assert_eq!(report.bits >> 4, 0b1100);
        assert_eq!(report.touched_side_count, 3);
        assert_eq!(report.touched_corner_count, 2);
    }

    #[test]
    fn trace_support_bit_marker_accepts_external_component_runs() {
        let mut scratch = TraceComponentRunSupportBitMarkScratch::default();
        let report = TraceComponentRunSupportBitMarker::default().mark(
            TraceComponentRunSupportBitMarkArgs {
                run: ExternalRun {
                    y: 4,
                    x0: 0,
                    x1: 10,
                    label: 0,
                },
                bbox: crate::ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 10,
                    y1: 5,
                },
                bits: 0,
            },
            &mut scratch,
        );

        assert_eq!(report.bits & 0x0f, 0b1110);
        assert_eq!(report.bits >> 4, 0b1100);
        assert_eq!(report.touched_side_count, 3);
        assert_eq!(report.touched_corner_count, 2);
    }

    #[test]
    fn support_bit_marker_preserves_bits_for_empty_bbox() {
        let mut scratch = ComponentRunSupportBitMarkScratch;
        let report = ComponentRunSupportBitMarker::default().mark(
            ComponentRunSupportBitMarkArgs {
                run: ComponentRunSpan {
                    y: 0,
                    start_x: 0,
                    end_x: 4,
                    label: 0,
                },
                bbox: crate::ByteMaskRoi {
                    x0: 2,
                    y0: 1,
                    x1: 2,
                    y1: 4,
                },
                bits: 0b1010_0101,
            },
            &mut scratch,
        );

        assert_eq!(report.bits, 0b1010_0101);
        assert_eq!(report.touched_side_count, 0);
        assert_eq!(report.touched_corner_count, 0);
    }

    #[test]
    fn support_bits_marker_marks_active_external_component_runs() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalRun {
                y: 4,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 10,
                label: 2,
            },
        ];
        let active_roots = vec![1, 1, 0];
        let x0 = vec![0, 0, 0];
        let y0 = vec![0, 0, 0];
        let x1 = vec![10, 10, 10];
        let y1 = vec![5, 5, 5];
        let mut support_bits = vec![0, 0, 0b1010_0101];
        let mut scratch = ComponentRunEntrySupportBitsMarkScratch;

        let report = ComponentRunEntrySupportBitsMarker::default()
            .mark(
                ComponentRunEntrySupportBitsMarkArgs {
                    runs: &runs,
                    active_roots: &active_roots,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    frame_width: 10,
                    frame_height: 5,
                    support_bits: &mut support_bits,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntrySupportBitsMarkReport {
                run_count: 3,
                active_root_count: 2,
                marked_run_count: 2,
            }
        );
        assert_eq!(support_bits[0] & 0x0f, 0b0101);
        assert_eq!(support_bits[0] >> 4, 0b0001);
        assert_eq!(support_bits[1] & 0x0f, 0b1010);
        assert_eq!(support_bits[1] >> 4, 0b0100);
        assert_eq!(support_bits[2], 0b1010_0101);
    }

    #[test]
    fn trace_support_bits_marker_marks_active_external_component_runs() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalRun {
                y: 4,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 10,
                label: 2,
            },
        ];
        let active_roots = vec![1, 1, 0];
        let x0 = vec![0, 0, 0];
        let y0 = vec![0, 0, 0];
        let x1 = vec![10, 10, 10];
        let y1 = vec![5, 5, 5];
        let mut support_bits = vec![0, 0, 0b1010_0101];
        let mut scratch = TraceComponentRunSupportBitsMarkScratch::default();

        let report = TraceComponentRunSupportBitsMarker::default()
            .mark(
                TraceComponentRunSupportBitsMarkArgs {
                    runs: &runs,
                    active_roots: &active_roots,
                    x0: &x0,
                    y0: &y0,
                    x1: &x1,
                    y1: &y1,
                    frame_width: 10,
                    frame_height: 5,
                    support_bits: &mut support_bits,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunSupportBitsMarkReport {
                run_count: 3,
                active_root_count: 2,
                marked_run_count: 2,
            }
        );
        assert_eq!(support_bits[0] & 0x0f, 0b0101);
        assert_eq!(support_bits[0] >> 4, 0b0001);
        assert_eq!(support_bits[1] & 0x0f, 0b1010);
        assert_eq!(support_bits[1] >> 4, 0b0100);
        assert_eq!(support_bits[2], 0b1010_0101);
    }

    #[test]
    fn support_bits_marker_rejects_short_component_tables() {
        let runs = vec![ExternalRun {
            y: 0,
            x0: 0,
            x1: 2,
            label: 0,
        }];
        let active_roots = vec![1, 1];
        let mut support_bits = vec![0, 0];
        let mut scratch = ComponentRunEntrySupportBitsMarkScratch;

        let err = ComponentRunEntrySupportBitsMarker::default()
            .mark(
                ComponentRunEntrySupportBitsMarkArgs {
                    runs: &runs,
                    active_roots: &active_roots,
                    x0: &[0],
                    y0: &[0, 0],
                    x1: &[2, 2],
                    y1: &[1, 1],
                    frame_width: 2,
                    frame_height: 1,
                    support_bits: &mut support_bits,
                },
                &mut scratch,
            )
            .unwrap_err();

        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    #[test]
    fn online_labels_identical_row_when_configured() {
        let previous_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 3,
                label: 4,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 8,
                end_x: 10,
                label: 7,
            },
        ];
        let mut current_runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 3,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 8,
                end_x: 10,
                label: 0,
            },
        ];
        let mut parent = (0..8).collect::<Vec<_>>();
        let mut scratch = ComponentRunOnlineLabelScratch::default();

        let report = ComponentRunOnlineLabeler::new(ComponentRunOnlineLabelConfig {
            reuse_identical_previous_row: true,
            ..ComponentRunOnlineLabelConfig::default()
        })
        .apply(
            ComponentRunOnlineLabelArgs {
                current_runs: &mut current_runs,
                previous_runs: &previous_runs,
                parent: &mut parent,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(current_runs[0].label, 4);
        assert_eq!(current_runs[1].label, 7);
        assert!(report.same_candidate_row);
        assert!(report.same_hit_row);
        assert_eq!(report.same_hit_run_count, 2);
        assert_eq!(report.previous_scan_count, 0);
    }

    #[test]
    fn online_bounds_labels_current_row_and_updates_stats() {
        let previous_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 6,
                end_x: 8,
                label: 1,
            },
        ];
        let mut current_runs = vec![ComponentRunSpan {
            y: 1,
            start_x: 3,
            end_x: 7,
            label: 0,
        }];
        let mut parent = vec![0, 1];
        let mut x0 = vec![1, 6];
        let mut y0 = vec![0, 0];
        let mut x1 = vec![4, 8];
        let mut y1 = vec![1, 1];
        let mut pixels = vec![3, 2];
        let mut scratch = ComponentRunOnlineLabelScratch::default();

        let report = ComponentRunOnlineBoundsLabeler::default()
            .apply(
                ComponentRunOnlineBoundsLabelArgs {
                    current_runs: &mut current_runs,
                    previous_runs: &previous_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(current_runs[0].label, 0);
        assert_eq!(parent[1], 0);
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 8);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 9);
        assert_eq!(pixels[1], 0);
        assert_eq!(scratch.current_row_runs, current_runs);
        assert_eq!(report.union_count, 1);
        assert_eq!(report.new_label_count, 0);
    }

    #[test]
    fn online_fresh_labels_store_new_label_and_union_parent() {
        let previous_runs = vec![ComponentRunSpan {
            y: 0,
            start_x: 1,
            end_x: 4,
            label: 0,
        }];
        let mut current_runs = vec![ComponentRunSpan {
            y: 1,
            start_x: 2,
            end_x: 5,
            label: 0,
        }];
        let mut parent = vec![0];
        let mut scratch = ComponentRunOnlineLabelScratch::default();

        let report = ComponentRunOnlineFreshLabeler::default()
            .apply(
                ComponentRunOnlineLabelArgs {
                    current_runs: &mut current_runs,
                    previous_runs: &previous_runs,
                    parent: &mut parent,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(current_runs[0].label, 1);
        assert_eq!(parent[1], 0);
        assert_eq!(report.new_label_count, 1);
        assert_eq!(report.union_count, 1);
    }

    #[test]
    fn online_fresh_bounds_labels_store_new_label_and_merge_stats() {
        let previous_runs = vec![ComponentRunSpan {
            y: 0,
            start_x: 1,
            end_x: 4,
            label: 0,
        }];
        let mut current_runs = vec![ComponentRunSpan {
            y: 1,
            start_x: 2,
            end_x: 6,
            label: 0,
        }];
        let mut parent = vec![0];
        let mut x0 = vec![1];
        let mut y0 = vec![0];
        let mut x1 = vec![4];
        let mut y1 = vec![1];
        let mut pixels = vec![3];
        let mut scratch = ComponentRunOnlineLabelScratch::default();

        let report = ComponentRunOnlineFreshBoundsLabeler::default()
            .apply(
                ComponentRunOnlineFreshBoundsLabelArgs {
                    current_runs: &mut current_runs,
                    previous_runs: &previous_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(current_runs[0].label, 1);
        assert_eq!(parent[1], 0);
        assert_eq!(x0[0], 1);
        assert_eq!(x1[0], 6);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 7);
        assert_eq!(pixels[1], 0);
        assert_eq!(report.bound_update_count, 1);
    }

    #[test]
    fn filtered_bounds_merge_keeps_reusable_merge_roots_and_touched_window() {
        let src_touched_roots = vec![0, 1, 4, 5];
        let src_x0 = vec![3, 1, 0, 9, 2, 7];
        let src_y0 = vec![4, 2, 0, 9, 1, 7];
        let src_x1 = vec![6, 5, 0, 9, 8, 9];
        let src_y1 = vec![7, 6, 0, 9, 3, 9];
        let src_pixels = vec![3, 0, 0, 9, 6, 2];
        let mut dst_x0 = vec![10; 6];
        let mut dst_y0 = vec![10; 6];
        let mut dst_x1 = vec![0; 6];
        let mut dst_y1 = vec![0; 6];
        let mut dst_pixels = vec![0; 6];
        dst_pixels[4] = 5;
        dst_x0[4] = 4;
        dst_y0[4] = 0;
        dst_x1[4] = 7;
        dst_y1[4] = 2;
        let mut dst_touched_roots = vec![2];
        let mut scratch = ComponentBoundsFilteredMergeScratch::default();

        let report = ComponentBoundsFilteredMerger::default()
            .apply(
                ComponentBoundsFilteredMergeArgs {
                    src_touched_roots: &src_touched_roots,
                    src_root_limit: 5,
                    src_x0: &src_x0,
                    src_y0: &src_y0,
                    src_x1: &src_x1,
                    src_y1: &src_y1,
                    src_pixels: &src_pixels,
                    dst_x0: &mut dst_x0,
                    dst_y0: &mut dst_y0,
                    dst_x1: &mut dst_x1,
                    dst_y1: &mut dst_y1,
                    dst_pixels: &mut dst_pixels,
                    dst_touched_roots: &mut dst_touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(scratch.merge_roots, vec![0, 4]);
        assert_eq!(dst_touched_roots, vec![2, 0]);
        assert_eq!((dst_x0[0], dst_y0[0], dst_x1[0], dst_y1[0]), (3, 4, 6, 7));
        assert_eq!((dst_x0[4], dst_y0[4], dst_x1[4], dst_y1[4]), (2, 0, 8, 3));
        assert_eq!(dst_pixels[0], 3);
        assert_eq!(dst_pixels[4], 11);
        assert_eq!(
            report,
            ComponentBoundsFilteredMergeReport {
                considered_root_count: 4,
                filtered_root_count: 2,
                merged_root_count: 2,
                new_root_count: 1,
                pixels: 9,
                touched_start: 1,
                touched_end: 2,
            }
        );
    }

    #[test]
    fn component_bounds_prepare_full_and_zeroed_modes() {
        let mut x0 = vec![99; 3];
        let mut y0 = vec![99; 3];
        let mut x1 = vec![99; 3];
        let mut y1 = vec![99; 3];
        let mut pixels = vec![99; 3];
        let mut touched_roots = vec![1, 2];
        let mut scratch = ComponentBoundsPrepareScratch;

        let report = ComponentBoundsPrepareCleaner::new(ComponentBoundsPrepareConfig {
            clear_touched_roots: true,
        })
        .prepare(
            ComponentBoundsPrepareArgs {
                label_count: 2,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                touched_roots: &mut touched_roots,
            },
            ComponentBoundsPrepareMode::Full {
                width: 10,
                height: 8,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundsPrepareReport {
                label_count: 2,
                reset_touched_count: 0,
            }
        );
        assert_eq!(x0, vec![10, 10]);
        assert_eq!(y0, vec![8, 8]);
        assert_eq!(x1, vec![0, 0]);
        assert_eq!(y1, vec![0, 0]);
        assert_eq!(pixels, vec![0, 0]);
        assert!(touched_roots.is_empty());

        ComponentBoundsPrepareCleaner::default().prepare(
            ComponentBoundsPrepareArgs {
                label_count: 3,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                touched_roots: &mut touched_roots,
            },
            ComponentBoundsPrepareMode::Zeroed,
            &mut scratch,
        );
        assert_eq!(x0, vec![10, 10, 0]);
        assert_eq!(y0, vec![8, 8, 0]);
        assert_eq!(x1, vec![0, 0, 0]);
        assert_eq!(y1, vec![0, 0, 0]);
        assert_eq!(pixels, vec![0, 0, 0]);
    }

    #[test]
    fn component_bounds_ensurer_extends_without_resetting_existing_bounds() {
        let mut x0 = vec![2, 4];
        let mut y0 = vec![1, 3];
        let mut x1 = vec![5, 8];
        let mut y1 = vec![2, 4];
        let mut pixels = vec![7, 9];
        let mut scratch = ComponentBoundsEnsureScratch;

        let report = ComponentBoundsEnsureCleaner::default().ensure(
            ComponentBoundsEnsureArgs {
                label_count: 4,
                width: 10,
                height: 8,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundsEnsureReport {
                label_count: 4,
                extended: true,
                previous_len: 2,
            }
        );
        assert_eq!(x0, vec![2, 4, 10, 10]);
        assert_eq!(y0, vec![1, 3, 8, 8]);
        assert_eq!(x1, vec![5, 8, 0, 0]);
        assert_eq!(y1, vec![2, 4, 0, 0]);
        assert_eq!(pixels, vec![7, 9, 0, 0]);

        let report = ComponentBoundsEnsureCleaner::default().ensure(
            ComponentBoundsEnsureArgs {
                label_count: 3,
                width: 12,
                height: 9,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundsEnsureReport {
                label_count: 3,
                extended: false,
                previous_len: 4,
            }
        );
        assert_eq!(x0, vec![2, 4, 10, 10]);
        assert_eq!(y0, vec![1, 3, 8, 8]);
        assert_eq!(x1, vec![5, 8, 0, 0]);
        assert_eq!(y1, vec![2, 4, 0, 0]);
        assert_eq!(pixels, vec![7, 9, 0, 0]);
    }

    #[test]
    fn component_bounds_prepare_lazy_resets_touched_pixels() {
        let mut x0 = vec![2, 4];
        let mut y0 = vec![1, 3];
        let mut x1 = vec![5, 8];
        let mut y1 = vec![2, 4];
        let mut pixels = vec![7, 9];
        let mut touched_roots = vec![1, 3];
        let mut scratch = ComponentBoundsPrepareScratch;

        let report = ComponentBoundsPrepareCleaner::default().prepare(
            ComponentBoundsPrepareArgs {
                label_count: 4,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                touched_roots: &mut touched_roots,
            },
            ComponentBoundsPrepareMode::LazyResetTouched,
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundsPrepareReport {
                label_count: 4,
                reset_touched_count: 1,
            }
        );
        assert_eq!(x0, vec![2, 4, 0, 0]);
        assert_eq!(y0, vec![1, 3, 0, 0]);
        assert_eq!(x1, vec![5, 8, 0, 0]);
        assert_eq!(y1, vec![2, 4, 0, 0]);
        assert_eq!(pixels, vec![7, 0, 0, 0]);
        assert_eq!(touched_roots, vec![1, 3]);
    }

    #[test]
    fn relabel_bounds_updates_runs_and_root_stats() {
        let mut runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 2,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 1,
                end_x: 4,
                label: 1,
            },
        ];
        let parent = vec![3, 3];
        let mut x0 = vec![0; 4];
        let mut y0 = vec![0; 4];
        let mut x1 = vec![0; 4];
        let mut y1 = vec![0; 4];
        let mut pixels = vec![0; 4];
        let mut touched_roots = Vec::new();
        let mut scratch = ComponentRunRelabelBoundsScratch;

        let report = ComponentRunRelabelBounds::default()
            .apply(
                ComponentRunRelabelBoundsArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &parent,
                    width: 8,
                    height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 3);
        assert_eq!(runs[1].label, 3);
        assert_eq!(x0[3], 1);
        assert_eq!(y0[3], 1);
        assert_eq!(x1[3], 5);
        assert_eq!(y1[3], 3);
        assert_eq!(pixels[3], 6);
        assert_eq!(touched_roots, vec![3]);
        assert_eq!(
            report,
            ComponentRunRelabelBoundsReport {
                run_count: 2,
                touched_root_count: 1,
                pixels: 6,
            }
        );
    }

    #[test]
    fn merges_component_bounds_for_touched_roots() {
        let mut dst_x0 = vec![0, 5, 0];
        let mut dst_y0 = vec![0, 4, 0];
        let mut dst_x1 = vec![0, 8, 0];
        let mut dst_y1 = vec![0, 6, 0];
        let mut dst_pixels = vec![0, 9, 0];
        let mut dst_touched_roots = vec![1];
        let mut scratch = ComponentBoundsMergeScratch;

        let report = ComponentBoundsMerger::default()
            .apply(
                ComponentBoundsMergeArgs {
                    src_touched_roots: &[0, 1],
                    src_x0: &[2, 3, 0],
                    src_y0: &[1, 2, 0],
                    src_x1: &[4, 9, 0],
                    src_y1: &[3, 7, 0],
                    src_pixels: &[4, 11, 0],
                    dst_x0: &mut dst_x0,
                    dst_y0: &mut dst_y0,
                    dst_x1: &mut dst_x1,
                    dst_y1: &mut dst_y1,
                    dst_pixels: &mut dst_pixels,
                    dst_touched_roots: &mut dst_touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentBoundsMergeReport {
                merged_root_count: 2,
                new_root_count: 1,
                pixels: 15,
            }
        );
        assert_eq!(dst_touched_roots, vec![1, 0]);
        assert_eq!(dst_x0, vec![2, 3, 0]);
        assert_eq!(dst_y0, vec![1, 2, 0]);
        assert_eq!(dst_x1, vec![4, 9, 0]);
        assert_eq!(dst_y1, vec![3, 7, 0]);
        assert_eq!(dst_pixels, vec![4, 20, 0]);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExternalRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl ComponentRunSpanEntry for ExternalRun {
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

    impl ComponentRunSpanMutEntry for ExternalRun {
        fn set_component_label(&mut self, label: usize) {
            self.label = label;
        }
    }

    impl ComponentRunSpanFromEntry for ExternalRun {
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
    fn root_relabeler_relabels_runs_and_publishes_packed_runs() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 4,
                x1: 7,
                label: 1,
            },
        ];
        let mut parent = vec![3, 4, 2, 3, 4];
        let mut packed_runs = Vec::new();
        let mut scratch = TraceComponentRunRootRelabelScratch::default();

        let report = TraceComponentRunRootRelabeler::default()
            .apply(
                TraceComponentRunRootRelabelArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &mut parent,
                    compress_parent: false,
                    labels_compressed: true,
                    frame_height: 8,
                    bounds: None,
                    packed_runs: Some(&mut packed_runs),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 3);
        assert_eq!(runs[1].label, 4);
        assert_eq!(
            packed_runs,
            vec![
                PackedComponentRun {
                    y: 1,
                    x0: 2,
                    x1: 5,
                    label: 3,
                },
                PackedComponentRun {
                    y: 2,
                    x0: 4,
                    x1: 7,
                    label: 4,
                },
            ]
        );
        assert_eq!(
            report,
            TraceComponentRunRootRelabelReport {
                run_count: 2,
                packed_run_count: 2,
                ..TraceComponentRunRootRelabelReport::default()
            }
        );
    }

    #[test]
    fn root_relabeler_can_compress_parent_and_collect_bounds() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
        ];
        let mut parent = vec![1, 1, 2];
        let mut x0 = vec![0; 3];
        let mut y0 = vec![0; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut touched_roots = Vec::new();
        let mut scratch = TraceComponentRunRootRelabelScratch::default();

        let report = TraceComponentRunRootRelabeler::default()
            .apply(
                TraceComponentRunRootRelabelArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &mut parent,
                    compress_parent: true,
                    labels_compressed: true,
                    frame_height: 8,
                    bounds: Some(TraceComponentRunRootRelabelBoundsArgs {
                        x0: &mut x0,
                        y0: &mut y0,
                        x1: &mut x1,
                        y1: &mut y1,
                        pixels: &mut pixels,
                        touched_roots: &mut touched_roots,
                    }),
                    packed_runs: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(parent, vec![1, 1, 2]);
        assert_eq!(runs[0].label, 1);
        assert_eq!(runs[1].label, 1);
        assert_eq!(touched_roots, vec![1]);
        assert_eq!(x0[1], 1);
        assert_eq!(y0[1], 1);
        assert_eq!(x1[1], 5);
        assert_eq!(y1[1], 3);
        assert_eq!(pixels[1], 6);
        assert_eq!(
            report,
            TraceComponentRunRootRelabelReport {
                run_count: 2,
                compressed_label_count: 3,
                touched_root_count: 1,
                pixels: 6,
                ..TraceComponentRunRootRelabelReport::default()
            }
        );
    }

    #[test]
    fn clean_root_relabeler_exposes_root_runs_without_scratch_leak() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
        ];
        let mut parent = vec![1, 1, 2];
        let mut x0 = vec![0; 3];
        let mut y0 = vec![0; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut touched_roots = Vec::new();
        let mut scratch = TraceComponentRunRootRelabelCleanScratch::default();
        let mut observed_spans = Vec::new();
        let mut observed_reset_roots = Vec::new();

        let report = TraceComponentRunRootRelabelCleanRelabeler::default()
            .apply_with_root_runs(
                TraceComponentRunRootRelabelCleanArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &mut parent,
                    compress_parent: true,
                    labels_compressed: true,
                    frame_height: 8,
                    bounds: Some(TraceComponentRunRootRelabelBoundsArgs {
                        x0: &mut x0,
                        y0: &mut y0,
                        x1: &mut x1,
                        y1: &mut y1,
                        pixels: &mut pixels,
                        touched_roots: &mut touched_roots,
                    }),
                    packed_runs: None,
                },
                &mut scratch,
                |_report, root_runs, reset_roots| {
                    observed_spans.extend(root_runs.iter().copied());
                    observed_reset_roots.extend(reset_roots.iter().copied());
                },
            )
            .unwrap();

        assert_eq!(runs[0].label, 1);
        assert_eq!(runs[1].label, 1);
        assert_eq!(touched_roots, vec![1]);
        assert_eq!(observed_reset_roots, vec![1]);
        assert_eq!(
            observed_spans,
            vec![
                ComponentRootRunSpan {
                    root: 1,
                    run_index: 0,
                    y: 1,
                    x0: 2,
                    x1: 5,
                },
                ComponentRootRunSpan {
                    root: 1,
                    run_index: 1,
                    y: 2,
                    x0: 1,
                    x1: 4,
                },
            ]
        );
        assert_eq!(
            report,
            TraceComponentRunRootRelabelCleanReport {
                run_count: 2,
                compressed_label_count: 3,
                touched_root_count: 1,
                pixels: 6,
                ..TraceComponentRunRootRelabelCleanReport::default()
            }
        );
    }

    #[test]
    fn root_chain_builder_links_runs_by_root_label() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 4,
                x1: 6,
                label: 1,
            },
            ExternalRun {
                y: 3,
                x0: 6,
                x1: 8,
                label: 5,
            },
        ];
        let mut heads = Vec::new();
        let mut tails = Vec::new();
        let mut next = Vec::new();
        let mut scratch = ComponentRunRootChainBuildScratch::default();

        let report = ComponentRunRootChainBuilder::default().build(
            ComponentRunRootChainBuildArgs {
                runs: &runs,
                label_count: 3,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentRunRootChainBuildReport {
                run_count: 4,
                linked_run_count: 3,
                skipped_run_count: 1,
                active_root_count: 2,
            }
        );
        assert_eq!(heads, vec![1, 0, usize::MAX]);
        assert_eq!(tails, vec![1, 2, usize::MAX]);
        assert_eq!(next, vec![2, usize::MAX, usize::MAX, usize::MAX]);
    }

    #[test]
    fn root_chain_builder_clears_previous_output() {
        let runs = vec![ExternalRun {
            y: 0,
            x0: 0,
            x1: 2,
            label: 0,
        }];
        let mut heads = vec![9, 9];
        let mut tails = vec![9, 9];
        let mut next = vec![9, 9, 9];
        let mut scratch = ComponentRunRootChainBuildScratch::default();

        ComponentRunRootChainBuilder::default().build(
            ComponentRunRootChainBuildArgs {
                runs: &runs,
                label_count: 1,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert_eq!(heads, vec![0]);
        assert_eq!(tails, vec![0]);
        assert_eq!(next, vec![usize::MAX]);
    }

    #[test]
    fn clean_root_chain_builder_links_runs_by_root_label() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 4,
                x1: 6,
                label: 1,
            },
        ];
        let mut heads = Vec::new();
        let mut tails = Vec::new();
        let mut next = Vec::new();
        let mut scratch = TraceComponentRunRootChainBuildCleanScratch::default();

        let report = TraceComponentRunRootChainBuildCleaner::default().build(
            TraceComponentRunRootChainBuildCleanArgs {
                runs: &runs,
                label_count: 2,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            TraceComponentRunRootChainBuildCleanReport {
                run_count: 3,
                linked_run_count: 3,
                skipped_run_count: 0,
                active_root_count: 2,
            }
        );
        assert_eq!(heads, vec![1, 0]);
        assert_eq!(tails, vec![1, 2]);
        assert_eq!(next, vec![2, usize::MAX, usize::MAX]);
    }

    #[test]
    fn maybe_root_chain_builder_owns_fast_chain_policy() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 2,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 4,
                label: 0,
            },
        ];
        let mut heads = Vec::new();
        let mut tails = Vec::new();
        let mut next = Vec::new();
        let mut scratch = TraceComponentRunRootChainBuildMaybeScratch::default();

        let report = TraceComponentRunRootChainBuildMaybeCleaner::new(
            TraceComponentRunRootChainBuildMaybeConfig {
                root_run_labels: true,
                relabel_bounds: true,
                relabel_chains: false,
                relabel_geom: false,
                relabel_extrema: false,
                post_compact: false,
                build_fast_chains: true,
            },
        )
        .build(
            TraceComponentRunRootChainBuildMaybeArgs {
                runs: &runs,
                label_count: 2,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert!(report.built);
        assert_eq!(report.build.linked_run_count, 2);
        assert_eq!(heads, vec![1, 0]);
        assert_eq!(tails, vec![1, 0]);
        assert_eq!(next, vec![usize::MAX, usize::MAX]);

        let skipped = TraceComponentRunRootChainBuildMaybeCleaner::new(
            TraceComponentRunRootChainBuildMaybeConfig {
                root_run_labels: true,
                relabel_bounds: true,
                relabel_chains: true,
                relabel_geom: false,
                relabel_extrema: false,
                post_compact: false,
                build_fast_chains: true,
            },
        )
        .build(
            TraceComponentRunRootChainBuildMaybeArgs {
                runs: &runs,
                label_count: 2,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert_eq!(
            skipped,
            TraceComponentRunRootChainBuildMaybeReport::default()
        );
    }

    #[test]
    fn ready_state_resolver_applies_relabel_and_prebuild_policy() {
        let mut geom = false;
        let mut chains = true;
        let mut extrema = true;
        let mut scratch = TraceComponentRunReadyStateResolveScratch;

        let geom_report =
            TraceComponentRunReadyStateResolver::new(TraceComponentRunReadyStateResolveConfig {
                relabel_geom: true,
                skip_geom_extrema_ready: true,
                ..TraceComponentRunReadyStateResolveConfig::default()
            })
            .resolve(
                TraceComponentRunReadyStateResolveArgs {
                    geom_ready: &mut geom,
                    chains_ready: &mut chains,
                    extrema_ready: &mut extrema,
                },
                &mut scratch,
            );
        assert_eq!(
            geom_report,
            TraceComponentRunReadyStateResolveReport {
                geom_ready: true,
                chains_ready: false,
                extrema_ready: false,
                prebuild: TraceComponentRunReadyStatePrebuild::None,
            }
        );

        let prebuild_report =
            TraceComponentRunReadyStateResolver::new(TraceComponentRunReadyStateResolveConfig {
                prebuild_geom: true,
                prebuild_chains: true,
                ..TraceComponentRunReadyStateResolveConfig::default()
            })
            .resolve(
                TraceComponentRunReadyStateResolveArgs {
                    geom_ready: &mut geom,
                    chains_ready: &mut chains,
                    extrema_ready: &mut extrema,
                },
                &mut scratch,
            );
        assert_eq!(
            prebuild_report.prebuild,
            TraceComponentRunReadyStatePrebuild::Geometry
        );

        let chain_report =
            TraceComponentRunReadyStateResolver::new(TraceComponentRunReadyStateResolveConfig {
                built_fast_chains: true,
                prebuild_geom: true,
                ..TraceComponentRunReadyStateResolveConfig::default()
            })
            .resolve(
                TraceComponentRunReadyStateResolveArgs {
                    geom_ready: &mut geom,
                    chains_ready: &mut chains,
                    extrema_ready: &mut extrema,
                },
                &mut scratch,
            );
        assert_eq!(
            chain_report,
            TraceComponentRunReadyStateResolveReport {
                geom_ready: false,
                chains_ready: true,
                extrema_ready: false,
                prebuild: TraceComponentRunReadyStatePrebuild::None,
            }
        );
    }

    #[test]
    fn touched_root_list_builder_collects_nonempty_roots() {
        let parent = [0, 1, 1, 3, 4];
        let pixels = [12, 0, 7, 3, 0];
        let mut touched = vec![99];
        let mut scratch = ComponentTouchedRootListBuildScratch;

        let report = ComponentTouchedRootListBuilder::new(ComponentTouchedRootListBuildConfig {
            clear_touched_roots: true,
        })
        .build(
            ComponentTouchedRootListBuildArgs {
                parent: &parent,
                pixels: &pixels,
                touched_roots: &mut touched,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentTouchedRootListBuildReport {
                label_count: 5,
                touched_root_count: 2,
                skipped_label_count: 3,
            }
        );
        assert_eq!(touched, [0, 3]);
    }

    #[test]
    fn touched_root_list_drainer_moves_roots() {
        let mut touched = vec![2, 5, 8];
        let mut scratch = ComponentTouchedRootListDrainScratch;

        let report = ComponentTouchedRootListDrainer::default().drain(
            ComponentTouchedRootListDrainArgs {
                touched_roots: &mut touched,
            },
            &mut scratch,
        );

        assert_eq!(report.touched_roots, [2, 5, 8]);
        assert!(touched.is_empty());
    }

    #[test]
    fn touched_root_list_refresher_reuses_valid_existing_roots() {
        let parent = [0, 1, 2, 2, 4];
        let pixels = [5, 0, 9, 7, 0];
        let mut touched = vec![0, 1, 2, 3, 9];
        let mut scratch = ComponentTouchedRootListRefreshScratch::default();

        let report =
            ComponentTouchedRootListRefresher::new(ComponentTouchedRootListRefreshConfig {
                build_from_bounds: true,
                reuse_existing: true,
            })
            .refresh(
                ComponentTouchedRootListRefreshArgs {
                    parent: &parent,
                    pixels: &pixels,
                    touched_roots: &mut touched,
                },
                &mut scratch,
            );

        assert_eq!(
            report,
            ComponentTouchedRootListRefreshReport {
                label_count: 5,
                touched_root_count: 2,
                skipped_label_count: 3,
                reused_existing: true,
                built_from_bounds: true,
            }
        );
        assert_eq!(touched, [0, 2]);
    }

    #[test]
    fn touched_root_list_refresher_rebuilds_or_clears_from_policy() {
        let parent = [0, 1, 1, 3];
        let pixels = [4, 0, 8, 1];
        let mut touched = vec![99];
        let mut scratch = ComponentTouchedRootListRefreshScratch::default();

        let rebuilt =
            ComponentTouchedRootListRefresher::new(ComponentTouchedRootListRefreshConfig {
                build_from_bounds: true,
                reuse_existing: false,
            })
            .refresh(
                ComponentTouchedRootListRefreshArgs {
                    parent: &parent,
                    pixels: &pixels,
                    touched_roots: &mut touched,
                },
                &mut scratch,
            );
        assert_eq!(rebuilt.touched_root_count, 2);
        assert_eq!(touched, [0, 3]);

        let cleared =
            ComponentTouchedRootListRefresher::new(ComponentTouchedRootListRefreshConfig {
                build_from_bounds: false,
                reuse_existing: true,
            })
            .refresh(
                ComponentTouchedRootListRefreshArgs {
                    parent: &parent,
                    pixels: &pixels,
                    touched_roots: &mut touched,
                },
                &mut scratch,
            );
        assert_eq!(
            cleared,
            ComponentTouchedRootListRefreshReport {
                label_count: 4,
                ..ComponentTouchedRootListRefreshReport::default()
            }
        );
        assert!(touched.is_empty());
    }

    #[test]
    fn root_chain_appender_links_single_run_indices() {
        let mut heads = vec![usize::MAX; 2];
        let mut tails = vec![usize::MAX; 2];
        let mut next = vec![usize::MAX; 3];
        let mut scratch = ComponentRunRootChainAppendScratch;
        let appender = ComponentRunRootChainAppender::default();

        let first = appender.append(
            ComponentRunRootChainAppendArgs {
                root: 1,
                run_index: 0,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );
        let second = appender.append(
            ComponentRunRootChainAppendArgs {
                root: 1,
                run_index: 2,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert_eq!(first, ComponentRunRootChainAppendReport { appended: true });
        assert_eq!(second, ComponentRunRootChainAppendReport { appended: true });
        assert_eq!(heads, vec![usize::MAX, 0]);
        assert_eq!(tails, vec![usize::MAX, 2]);
        assert_eq!(next, vec![2, usize::MAX, usize::MAX]);
    }

    #[test]
    fn root_span_chain_appender_links_offset_run_indices() {
        let root_runs = vec![
            ComponentRootRunSpan {
                root: 1,
                run_index: 0,
                y: 0,
                x0: 0,
                x1: 2,
            },
            ComponentRootRunSpan {
                root: 1,
                run_index: 2,
                y: 1,
                x0: 2,
                x1: 4,
            },
        ];
        let mut heads = vec![usize::MAX; 2];
        let mut tails = vec![usize::MAX; 2];
        let mut next = vec![usize::MAX; 5];
        let mut scratch = TraceComponentRootRunSpanChainAppendScratch::default();

        let report = TraceComponentRootRunSpanChainAppender::default().append(
            TraceComponentRootRunSpanChainAppendArgs {
                root_runs: &root_runs,
                run_index_offset: 1,
                no_run: usize::MAX,
                run_heads: &mut heads,
                run_tails: &mut tails,
                run_next: &mut next,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            TraceComponentRootRunSpanChainAppendReport {
                run_count: 2,
                appended_count: 2,
                skipped_count: 0,
            }
        );
        assert_eq!(heads, vec![usize::MAX, 1]);
        assert_eq!(tails, vec![usize::MAX, 3]);
        assert_eq!(next[1], 3);
        assert_eq!(next[3], usize::MAX);
    }

    #[test]
    fn trace_component_run_workspace_drainer_moves_component_buffers() {
        let mut packed_runs = vec![PackedComponentRun {
            y: 2,
            x0: 3,
            x1: 6,
            label: 1,
        }];
        let mut touched_roots = vec![1, 3];
        let mut root_run_heads = vec![0, 2];
        let mut root_run_tails = vec![1, 3];
        let mut root_run_next = vec![usize::MAX, 4];
        let mut scratch = TraceComponentRunWorkspaceDrainScratch;

        let report = TraceComponentRunWorkspaceDrainer::default().drain(
            TraceComponentRunWorkspaceDrainArgs {
                packed_runs: &mut packed_runs,
                touched_roots: &mut touched_roots,
                root_run_heads: &mut root_run_heads,
                root_run_tails: &mut root_run_tails,
                root_run_next: &mut root_run_next,
            },
            &mut scratch,
        );

        assert_eq!(report.packed_runs.len(), 1);
        assert_eq!(report.touched_roots, [1, 3]);
        assert_eq!(report.root_run_heads, [0, 2]);
        assert_eq!(report.root_run_tails, [1, 3]);
        assert_eq!(report.root_run_next, [usize::MAX, 4]);
        assert!(packed_runs.is_empty());
        assert!(touched_roots.is_empty());
        assert!(root_run_heads.is_empty());
        assert!(root_run_tails.is_empty());
        assert!(root_run_next.is_empty());
    }

    #[test]
    fn packed_appender_writes_component_run_with_supplied_root_label() {
        let run = ExternalRun {
            y: 4,
            x0: 7,
            x1: 11,
            label: 2,
        };
        let mut dst = Vec::new();
        let mut scratch = ComponentRunPackedAppendScratch;

        let report = ComponentRunPackedAppender::default().append(
            ComponentRunPackedAppendArgs {
                run,
                label: 9,
                dst: &mut dst,
            },
            &mut scratch,
        );

        assert_eq!(report, ComponentRunPackedAppendReport { appended: true });
        assert_eq!(
            dst,
            vec![PackedComponentRun {
                y: 4,
                x0: 7,
                x1: 11,
                label: 9,
            }]
        );
    }

    #[test]
    fn clean_packed_appender_writes_component_run_with_supplied_root_label() {
        let run = ExternalRun {
            y: 5,
            x0: 3,
            x1: 8,
            label: 2,
        };
        let mut dst = Vec::new();
        let mut scratch = TraceComponentRunPackedAppendCleanScratch::default();

        let report = TraceComponentRunPackedAppendCleaner::default().append(
            TraceComponentRunPackedAppendCleanArgs {
                run,
                label: 7,
                dst: &mut dst,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            TraceComponentRunPackedAppendCleanReport { appended: true }
        );
        assert_eq!(
            dst,
            vec![PackedComponentRun {
                y: 5,
                x0: 3,
                x1: 8,
                label: 7,
            }]
        );
    }

    #[test]
    fn packed_buffer_preparer_clears_and_reserves_for_target() {
        let mut packed_runs = vec![PackedComponentRun {
            y: 1,
            x0: 2,
            x1: 3,
            label: 4,
        }];
        let mut scratch = TraceComponentRunPackedBufferPrepareScratch;

        let report = TraceComponentRunPackedBufferPreparer::new(
            TraceComponentRunPackedBufferPrepareConfig {
                reserve_for_target: true,
                clear_when_not_reserving: false,
            },
        )
        .prepare(
            TraceComponentRunPackedBufferPrepareArgs {
                target_run_count: 8,
                packed_runs: &mut packed_runs,
            },
            &mut scratch,
        );

        assert!(packed_runs.is_empty());
        assert!(packed_runs.capacity() >= 8);
        assert_eq!(report.target_run_count, 8);
        assert!(report.cleared);
        assert!(report.reserved);
    }

    #[test]
    fn packed_workspace_prepare_refreshes_touched_roots_and_reserves() {
        let parent = vec![0, 0, 2, 2];
        let pixels = vec![3, 0, 7, 0];
        let mut touched_roots = vec![9];
        let mut packed_runs = Vec::new();
        let mut scratch = TraceComponentRunPackedWorkspacePrepareScratch::default();

        let report = TraceComponentRunPackedWorkspacePreparer::new(
            TraceComponentRunPackedWorkspacePrepareConfig {
                refresh_touched_roots: true,
                refresh_build_from_bounds: true,
                refresh_reuse_existing: false,
                reserve_for_target: true,
                clear_when_not_reserving: false,
            },
        )
        .prepare(
            TraceComponentRunPackedWorkspacePrepareArgs {
                parent: parent.as_slice(),
                pixels: pixels.as_slice(),
                touched_roots: &mut touched_roots,
                target_run_count: 6,
                packed_runs: &mut packed_runs,
            },
            &mut scratch,
        );

        assert_eq!(touched_roots, vec![0, 2]);
        assert_eq!(report.touched_roots.unwrap().touched_root_count, 2);
        assert!(report.packed.reserved);
        assert!(packed_runs.capacity() >= 6);
    }

    #[test]
    fn packed_workspace_prepare_can_only_clear_packed_runs() {
        let mut touched_roots = vec![2];
        let mut packed_runs = vec![PackedComponentRun {
            y: 1,
            x0: 2,
            x1: 3,
            label: 4,
        }];
        let mut scratch = TraceComponentRunPackedWorkspacePrepareScratch::default();

        let report = TraceComponentRunPackedWorkspacePreparer::new(
            TraceComponentRunPackedWorkspacePrepareConfig {
                refresh_touched_roots: false,
                refresh_build_from_bounds: false,
                refresh_reuse_existing: false,
                reserve_for_target: false,
                clear_when_not_reserving: true,
            },
        )
        .prepare(
            TraceComponentRunPackedWorkspacePrepareArgs {
                parent: &[],
                pixels: &[],
                touched_roots: &mut touched_roots,
                target_run_count: 0,
                packed_runs: &mut packed_runs,
            },
            &mut scratch,
        );

        assert_eq!(touched_roots, vec![2]);
        assert!(packed_runs.is_empty());
        assert!(report.touched_roots.is_none());
        assert!(report.packed.cleared);
    }

    #[test]
    fn root_scan_chains_and_collects_extrema_spans() {
        let mut runs = vec![
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
            ExternalRun {
                y: 3,
                x0: 2,
                x1: 5,
                label: 2,
            },
        ];
        let parent = vec![0, 1, 1];
        let mut run_heads = vec![usize::MAX; 3];
        let mut run_tails = vec![usize::MAX; 3];
        let mut run_next = vec![usize::MAX; 2];
        let mut packed_runs = Vec::new();
        let mut spans = Vec::new();
        let mut scratch = TraceComponentRunRootScanScratch::default();

        let report = TraceComponentRunRootScanner::new(TraceComponentRunRootScanConfig {
            run_labels_rooted: false,
            parent_labels_compressed: true,
            normalize_run_label: true,
            chain_runs: true,
            onepass_geom: false,
            scan_runs_only: true,
            firstpass_extrema: true,
            onepass_include_hull: false,
        })
        .scan(
            TraceComponentRunRootScanArgs {
                runs: &mut runs,
                parent: parent.as_slice(),
                label_count: 3,
                no_run: usize::MAX,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                run_next: &mut run_next,
                packed_runs: &mut packed_runs,
                spans: &mut spans,
            },
            &mut scratch,
        );

        assert_eq!(runs[1].label, 1);
        assert_eq!(run_heads[1], 0);
        assert_eq!(run_next[0], 1);
        assert_eq!(run_tails[1], 1);
        assert!(packed_runs.is_empty());
        assert_eq!(report.chained_count, 2);
        assert_eq!(report.span_count, 2);
        assert_eq!(
            spans,
            vec![
                TraceComponentRunRootScanSpan {
                    root: 1,
                    y: 2,
                    x0: 1,
                    x1: 4,
                    include_hull: false,
                },
                TraceComponentRunRootScanSpan {
                    root: 1,
                    y: 3,
                    x0: 2,
                    x1: 5,
                    include_hull: false,
                },
            ]
        );
    }

    #[test]
    fn root_scan_packs_when_not_scanning_existing_runs() {
        let mut runs = vec![ExternalRun {
            y: 4,
            x0: 3,
            x1: 8,
            label: 0,
        }];
        let parent = vec![0];
        let mut run_heads = vec![usize::MAX];
        let mut run_tails = vec![usize::MAX];
        let mut run_next = vec![usize::MAX];
        let mut packed_runs = Vec::new();
        let mut spans = Vec::new();
        let mut scratch = TraceComponentRunRootScanScratch::default();

        let report = TraceComponentRunRootScanner::new(TraceComponentRunRootScanConfig {
            run_labels_rooted: true,
            parent_labels_compressed: true,
            normalize_run_label: false,
            chain_runs: false,
            onepass_geom: false,
            scan_runs_only: false,
            firstpass_extrema: true,
            onepass_include_hull: false,
        })
        .scan(
            TraceComponentRunRootScanArgs {
                runs: &mut runs,
                parent: parent.as_slice(),
                label_count: 1,
                no_run: usize::MAX,
                run_heads: &mut run_heads,
                run_tails: &mut run_tails,
                run_next: &mut run_next,
                packed_runs: &mut packed_runs,
                spans: &mut spans,
            },
            &mut scratch,
        );

        assert_eq!(report.packed_count, 1);
        assert_eq!(report.span_count, 1);
        assert_eq!(
            packed_runs,
            vec![PackedComponentRun {
                y: 4,
                x0: 3,
                x1: 8,
                label: 0,
            }]
        );
    }

    #[test]
    fn root_bounds_scan_collects_new_roots_bounds_and_chains() {
        let mut runs = vec![
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
            ExternalRun {
                y: 4,
                x0: 3,
                x1: 8,
                label: 2,
            },
        ];
        let parent = vec![0, 1, 1];
        let mut active_roots = vec![0; 3];
        let mut touched_roots = Vec::new();
        let mut x0 = vec![usize::MAX; 3];
        let mut y0 = vec![usize::MAX; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut run_heads = vec![usize::MAX; 3];
        let mut run_tails = vec![usize::MAX; 3];
        let mut run_next = vec![usize::MAX; 2];
        let mut packed_runs = Vec::new();
        let mut new_roots = Vec::new();
        let mut spans = Vec::new();
        let mut scratch = TraceComponentRunRootBoundsScanScratch::default();

        let report =
            TraceComponentRunRootBoundsScanner::new(TraceComponentRunRootBoundsScanConfig {
                run_labels_rooted: false,
                parent_labels_compressed: true,
                normalize_run_label: true,
                chain_runs: true,
                onepass_geom: false,
                scan_runs_only: true,
                firstpass_extrema: true,
                onepass_include_hull: false,
            })
            .scan(
                TraceComponentRunRootBoundsScanArgs {
                    runs: &mut runs,
                    parent: parent.as_slice(),
                    label_count: 3,
                    no_run: usize::MAX,
                    active_roots: &mut active_roots,
                    touched_roots: &mut touched_roots,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    run_heads: &mut run_heads,
                    run_tails: &mut run_tails,
                    run_next: &mut run_next,
                    packed_runs: &mut packed_runs,
                    new_roots: &mut new_roots,
                    spans: &mut spans,
                },
                &mut scratch,
            );

        assert_eq!(runs[1].label, 1);
        assert_eq!(new_roots, vec![1]);
        assert_eq!(touched_roots, vec![1]);
        assert_eq!((x0[1], y0[1], x1[1], y1[1], pixels[1]), (1, 2, 8, 5, 8));
        assert_eq!(run_heads[1], 0);
        assert_eq!(run_next[0], 1);
        assert_eq!(run_tails[1], 1);
        assert!(packed_runs.is_empty());
        assert_eq!(report.new_root_count, 1);
        assert_eq!(report.chained_count, 2);
        assert_eq!(report.span_count, 2);
    }

    #[test]
    fn root_bounds_scan_packs_runs_and_returns_extrema_spans() {
        let mut runs = vec![ExternalRun {
            y: 6,
            x0: 5,
            x1: 10,
            label: 0,
        }];
        let parent = vec![0];
        let mut active_roots = vec![0; 1];
        let mut touched_roots = Vec::new();
        let mut x0 = vec![usize::MAX; 1];
        let mut y0 = vec![usize::MAX; 1];
        let mut x1 = vec![0; 1];
        let mut y1 = vec![0; 1];
        let mut pixels = vec![0; 1];
        let mut run_heads = vec![usize::MAX; 1];
        let mut run_tails = vec![usize::MAX; 1];
        let mut run_next = vec![usize::MAX; 1];
        let mut packed_runs = Vec::new();
        let mut new_roots = Vec::new();
        let mut spans = Vec::new();
        let mut scratch = TraceComponentRunRootBoundsScanScratch::default();

        let report =
            TraceComponentRunRootBoundsScanner::new(TraceComponentRunRootBoundsScanConfig {
                run_labels_rooted: true,
                parent_labels_compressed: true,
                normalize_run_label: false,
                chain_runs: false,
                onepass_geom: false,
                scan_runs_only: false,
                firstpass_extrema: true,
                onepass_include_hull: false,
            })
            .scan(
                TraceComponentRunRootBoundsScanArgs {
                    runs: &mut runs,
                    parent: parent.as_slice(),
                    label_count: 1,
                    no_run: usize::MAX,
                    active_roots: &mut active_roots,
                    touched_roots: &mut touched_roots,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    run_heads: &mut run_heads,
                    run_tails: &mut run_tails,
                    run_next: &mut run_next,
                    packed_runs: &mut packed_runs,
                    new_roots: &mut new_roots,
                    spans: &mut spans,
                },
                &mut scratch,
            );

        assert_eq!(new_roots, vec![0]);
        assert_eq!(report.packed_count, 1);
        assert_eq!(report.span_count, 1);
        assert_eq!(
            packed_runs,
            vec![PackedComponentRun {
                y: 6,
                x0: 5,
                x1: 10,
                label: 0,
            }]
        );
        assert_eq!(
            spans,
            vec![TraceComponentRunRootScanSpan {
                root: 0,
                y: 6,
                x0: 5,
                x1: 10,
                include_hull: false,
            }]
        );
    }

    #[test]
    fn full_label_fallback_workspace_prepare_refreshes_and_reserves() {
        let parent = vec![0, 1, 2];
        let pixels = vec![10, 0, 7];
        let mut touched_roots = vec![0, 2];
        let mut packed_runs = Vec::new();
        let mut scratch = TraceFullLabelFallbackWorkspacePrepareScratch::default();

        let report = TraceFullLabelFallbackWorkspacePreparer::default().prepare(
            TraceFullLabelFallbackWorkspacePrepareArgs {
                post_compact: true,
                inline_fused_runs: true,
                trace_use_post_compact_runs: true,
                frame_width: 320,
                frame_height: 240,
                run_count: 12,
                parent: parent.as_slice(),
                pixels: pixels.as_slice(),
                touched_roots: &mut touched_roots,
                packed_runs: &mut packed_runs,
            },
            &mut scratch,
        );

        assert!(report.refreshed_touched_roots);
        assert!(report.inline_fused_runs);
        assert!(report.packed.reserved);
        assert!(packed_runs.capacity() >= 12);
        assert!(touched_roots.is_empty());
    }

    #[test]
    fn clean_post_compacter_relabels_bounds_and_packs_runs() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 1,
            },
            ExternalRun {
                y: 2,
                x0: 4,
                x1: 7,
                label: 2,
            },
            ExternalRun {
                y: 3,
                x0: 1,
                x1: 4,
                label: 1,
            },
        ];
        let parent = vec![0, 0, 2];
        let mut x0 = vec![99];
        let mut y0 = vec![99];
        let mut x1 = vec![99];
        let mut y1 = vec![99];
        let mut pixels = vec![99];
        let mut touched_roots = vec![99];
        let mut packed_runs = vec![PackedComponentRun {
            y: 99,
            x0: 99,
            x1: 99,
            label: 99,
        }];
        let mut scratch = TraceComponentRunPostCompactCleanScratch::default();

        let report = TraceComponentRunPostCompactCleaner::default()
            .compact(
                TraceComponentRunPostCompactCleanArgs {
                    runs: &mut runs,
                    parent: &parent,
                    width: 10,
                    height: 8,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                    packed_runs: &mut packed_runs,
                },
                &mut scratch,
            )
            .expect("post compact should relabel valid runs");

        assert_eq!(
            report,
            TraceComponentRunPostCompactCleanReport {
                run_count: 3,
                label_count: 3,
                touched_root_count: 2,
                packed_run_count: 3,
            }
        );
        assert_eq!(
            runs.iter().map(|run| run.label).collect::<Vec<_>>(),
            vec![0, 2, 0]
        );
        assert_eq!(touched_roots, vec![0, 2]);
        assert_eq!(x0, vec![1, 10, 4]);
        assert_eq!(y0, vec![1, 8, 2]);
        assert_eq!(x1, vec![5, 0, 7]);
        assert_eq!(y1, vec![4, 0, 3]);
        assert_eq!(pixels, vec![6, 0, 3]);
        assert_eq!(
            packed_runs,
            vec![
                PackedComponentRun {
                    y: 1,
                    x0: 2,
                    x1: 5,
                    label: 0,
                },
                PackedComponentRun {
                    y: 2,
                    x0: 4,
                    x1: 7,
                    label: 2,
                },
                PackedComponentRun {
                    y: 3,
                    x0: 1,
                    x1: 4,
                    label: 0,
                },
            ]
        );
    }

    #[test]
    fn root_bounds_appender_initializes_and_extends_bounds() {
        let mut active = vec![0u8; 3];
        let mut touched = Vec::new();
        let mut x0 = vec![0; 3];
        let mut y0 = vec![0; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut scratch = ComponentRunRootBoundsAppendScratch;
        let appender = ComponentRunRootBoundsAppender::default();

        let first = appender.append(
            ComponentRunRootBoundsAppendArgs {
                root: 1,
                run: ExternalRun {
                    y: 4,
                    x0: 8,
                    x1: 12,
                    label: 99,
                },
                active_roots: &mut active,
                touched_roots: &mut touched,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );
        let second = appender.append(
            ComponentRunRootBoundsAppendArgs {
                root: 1,
                run: ExternalRun {
                    y: 2,
                    x0: 6,
                    x1: 15,
                    label: 99,
                },
                active_roots: &mut active,
                touched_roots: &mut touched,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );

        assert_eq!(
            first,
            ComponentRunRootBoundsAppendReport {
                appended: true,
                new_root: true,
                pixels: 4,
            }
        );
        assert_eq!(
            second,
            ComponentRunRootBoundsAppendReport {
                appended: true,
                new_root: false,
                pixels: 9,
            }
        );
        assert_eq!(active[1], 1);
        assert_eq!(touched, vec![1]);
        assert_eq!(x0[1], 6);
        assert_eq!(y0[1], 2);
        assert_eq!(x1[1], 15);
        assert_eq!(y1[1], 5);
        assert_eq!(pixels[1], 13);
    }

    #[test]
    fn clean_root_bounds_appender_initializes_and_extends_bounds() {
        let mut active = vec![0u8; 3];
        let mut touched = Vec::new();
        let mut x0 = vec![0; 3];
        let mut y0 = vec![0; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut scratch = TraceComponentRunRootBoundsAppendCleanScratch::default();
        let appender = TraceComponentRunRootBoundsAppendCleaner::default();

        let first = appender.append(
            TraceComponentRunRootBoundsAppendCleanArgs {
                root: 1,
                run: ExternalRun {
                    y: 4,
                    x0: 8,
                    x1: 12,
                    label: 99,
                },
                active_roots: &mut active,
                touched_roots: &mut touched,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );
        let second = appender.append(
            TraceComponentRunRootBoundsAppendCleanArgs {
                root: 1,
                run: ExternalRun {
                    y: 2,
                    x0: 6,
                    x1: 15,
                    label: 99,
                },
                active_roots: &mut active,
                touched_roots: &mut touched,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
            },
            &mut scratch,
        );

        assert_eq!(
            first,
            TraceComponentRunRootBoundsAppendCleanReport {
                appended: true,
                new_root: true,
                pixels: 4,
            }
        );
        assert_eq!(
            second,
            TraceComponentRunRootBoundsAppendCleanReport {
                appended: true,
                new_root: false,
                pixels: 9,
            }
        );
        assert_eq!(active[1], 1);
        assert_eq!(touched, vec![1]);
        assert_eq!(x0[1], 6);
        assert_eq!(y0[1], 2);
        assert_eq!(x1[1], 15);
        assert_eq!(y1[1], 5);
        assert_eq!(pixels[1], 13);
    }

    #[test]
    fn labels_external_component_runs_without_conversion() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 3,
                label: 9,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 4,
                label: 10,
            },
        ];
        let row_offsets = vec![0, 1, 2];
        let mut scratch = ComponentRunEntryFullLabelScratch::<ExternalRun>::default();

        let report = ComponentRunEntryFullLabeler::default()
            .apply(
                ComponentRunEntryFullLabelArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 5,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryFullLabelReport {
                label_count: 2,
                run_count: 2,
            }
        );
        assert_eq!(scratch.row_offsets, row_offsets);
        assert_eq!(
            scratch.runs,
            vec![
                ExternalRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalRun {
                    y: 1,
                    x0: 2,
                    x1: 4,
                    label: 1,
                },
            ]
        );
        assert_eq!(scratch.parent[1], 0);
        assert_eq!(scratch.x0[0], 1);
        assert_eq!(scratch.y0[0], 0);
        assert_eq!(scratch.x1[0], 4);
        assert_eq!(scratch.y1[0], 2);
        assert_eq!(scratch.pixels[0], 4);
    }

    #[test]
    fn labels_external_component_runs_into_destination_buffers() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 3,
                label: 9,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 4,
                label: 10,
            },
        ];
        let row_offsets = vec![0, 1, 2];
        let mut parent = vec![99];
        let mut labeled_runs = Vec::new();
        let mut labeled_row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = ComponentRunEntryFullLabelIntoScratch::<ExternalRun>::default();

        let report = ComponentRunEntryFullLabelInto::default()
            .apply(
                ComponentRunEntryFullLabelIntoArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 5,
                    height: 2,
                    parent: &mut parent,
                    labeled_runs: &mut labeled_runs,
                    labeled_row_offsets: &mut labeled_row_offsets,
                    x0: Some(&mut x0),
                    y0: Some(&mut y0),
                    x1: Some(&mut x1),
                    y1: Some(&mut y1),
                    pixels: Some(&mut pixels),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryFullLabelIntoReport {
                label_count: 2,
                run_count: 2,
            }
        );
        assert_eq!(labeled_row_offsets, row_offsets);
        assert_eq!(
            labeled_runs,
            vec![
                ExternalRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalRun {
                    y: 1,
                    x0: 2,
                    x1: 4,
                    label: 1,
                },
            ]
        );
        assert_eq!(parent[1], 0);
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 4);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 4);
    }

    #[test]
    fn trace_current_component_run_full_label_reuses_current_workspace() {
        let mut runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 3,
                label: 9,
            },
            ExternalRun {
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
        let mut previous_runs = vec![ExternalRun {
            y: 9,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut current_runs = previous_runs.clone();
        let mut scratch = TraceCurrentComponentRunFullLabelScratch::<ExternalRun>::default();

        let report = TraceCurrentComponentRunFullLabeler::default()
            .apply(
                TraceCurrentComponentRunFullLabelArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceCurrentComponentRunFullLabelReport {
                label_count: 2,
                run_count: 2,
            }
        );
        assert_eq!(row_offsets, vec![0, 1, 2]);
        assert_eq!(
            runs,
            vec![
                ExternalRun {
                    y: 0,
                    x0: 1,
                    x1: 3,
                    label: 0,
                },
                ExternalRun {
                    y: 1,
                    x0: 2,
                    x1: 4,
                    label: 1,
                },
            ]
        );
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
    fn trace_component_run_full_label_publishes_destination_buffers() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 3,
                label: 9,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 4,
                label: 10,
            },
        ];
        let row_offsets = vec![0, 1, 2];
        let mut parent = Vec::new();
        let mut labeled_runs = Vec::new();
        let mut labeled_row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = TraceComponentRunFullLabelPublishScratch::<ExternalRun>::default();

        let report = TraceComponentRunFullLabelPublisher::default()
            .apply(
                TraceComponentRunFullLabelPublishArgs {
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 5,
                    height: 2,
                    parent: &mut parent,
                    labeled_runs: &mut labeled_runs,
                    labeled_row_offsets: &mut labeled_row_offsets,
                    x0: Some(&mut x0),
                    y0: Some(&mut y0),
                    x1: Some(&mut x1),
                    y1: Some(&mut y1),
                    pixels: Some(&mut pixels),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunFullLabelPublishReport {
                label_count: 2,
                run_count: 2,
            }
        );
        assert_eq!(labeled_row_offsets, row_offsets);
        assert_eq!(labeled_runs[0].label, 0);
        assert_eq!(labeled_runs[1].label, 1);
        assert_eq!(parent[1], 0);
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 4);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 4);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExternalRowRun {
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl ComponentRowRunEntry for ExternalRowRun {
        fn new_component_row_run(x0: usize, x1: usize, label: usize) -> Self {
            Self { x0, x1, label }
        }

        fn row_x0(self) -> usize {
            self.x0
        }

        fn row_x1(self) -> usize {
            self.x1
        }

        fn row_label(self) -> usize {
            self.label
        }
    }

    #[test]
    fn online_appender_merges_external_previous_row_run_with_gap() {
        let previous_runs = vec![ExternalRowRun {
            x0: 1,
            x1: 3,
            label: 0,
        }];
        let mut current_runs = Vec::<ExternalRowRun>::new();
        let mut previous_start = 0usize;
        let mut parent = vec![0];
        let mut scratch = ComponentRowRunOnlineAppendScratch::default();

        let report = ComponentRowRunOnlineAppender::new(ComponentRowRunOnlineAppendConfig {
            merge_gap: 1,
            touching_merges: true,
        })
        .append(
            ComponentRowRunOnlineAppendArgs {
                x0: 4,
                x1: 6,
                previous_runs: &previous_runs,
                current_runs: &mut current_runs,
                previous_start: &mut previous_start,
                parent: &mut parent,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ComponentRowRunOnlineAppendReport {
                appended: true,
                label: 1,
                root: 0,
                previous_scan_count: 1,
                union_count: 1,
            }
        );
        assert_eq!(parent, vec![0, 0]);
        assert_eq!(
            scratch.unions,
            vec![ComponentLabelUnion { keep: 0, drop: 1 }]
        );
        assert_eq!(
            current_runs,
            vec![ExternalRowRun {
                x0: 4,
                x1: 6,
                label: 1,
            }]
        );
    }

    #[test]
    fn online_bounds_appender_can_keep_touching_runs_separate() {
        let previous_runs = vec![ExternalRowRun {
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let mut current_runs = Vec::<ExternalRowRun>::new();
        let mut previous_start = 0usize;
        let mut parent = vec![0];
        let mut x0 = vec![1];
        let mut y0 = vec![0];
        let mut x1 = vec![4];
        let mut y1 = vec![1];
        let mut pixels = vec![3];
        let mut scratch = ComponentRowRunOnlineBoundsAppendScratch::default();

        let report =
            ComponentRowRunOnlineBoundsAppender::new(ComponentRowRunOnlineBoundsAppendConfig {
                merge_gap: 0,
                touching_merges: false,
            })
            .append(
                ComponentRowRunOnlineBoundsAppendArgs {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    previous_runs: &previous_runs,
                    current_runs: &mut current_runs,
                    previous_start: &mut previous_start,
                    parent: &mut parent,
                    component_x0: &mut x0,
                    component_y0: &mut y0,
                    component_x1: &mut x1,
                    component_y1: &mut y1,
                    component_pixels: &mut pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRowRunOnlineBoundsAppendReport {
                appended: true,
                label: 1,
                root: 1,
                previous_scan_count: 1,
                union_count: 0,
            }
        );
        assert_eq!(parent, vec![0, 1]);
        assert!(scratch.unions.is_empty());
        assert_eq!(previous_start, 1);
        assert_eq!(x0, vec![1, 4]);
        assert_eq!(x1, vec![4, 7]);
        assert_eq!(pixels, vec![3, 3]);
    }

    #[test]
    fn online_bounds_appender_merges_external_previous_row_run() {
        let previous_runs = vec![ExternalRowRun {
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let mut current_runs = Vec::<ExternalRowRun>::new();
        let mut previous_start = 0usize;
        let mut parent = vec![0];
        let mut x0 = vec![1];
        let mut y0 = vec![0];
        let mut x1 = vec![4];
        let mut y1 = vec![1];
        let mut pixels = vec![3];
        let mut scratch = ComponentRowRunOnlineBoundsAppendScratch::default();

        let report = ComponentRowRunOnlineBoundsAppender::default()
            .append(
                ComponentRowRunOnlineBoundsAppendArgs {
                    y: 1,
                    x0: 3,
                    x1: 7,
                    previous_runs: &previous_runs,
                    current_runs: &mut current_runs,
                    previous_start: &mut previous_start,
                    parent: &mut parent,
                    component_x0: &mut x0,
                    component_y0: &mut y0,
                    component_x1: &mut x1,
                    component_y1: &mut y1,
                    component_pixels: &mut pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRowRunOnlineBoundsAppendReport {
                appended: true,
                label: 1,
                root: 0,
                previous_scan_count: 1,
                union_count: 1,
            }
        );
        assert_eq!(
            current_runs,
            vec![ExternalRowRun {
                x0: 3,
                x1: 7,
                label: 1,
            }]
        );
        assert_eq!(parent, vec![0, 0]);
        assert_eq!(
            scratch.unions,
            vec![ComponentLabelUnion { keep: 0, drop: 1 }]
        );
        assert_eq!(x0[0], 1);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 7);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 7);
    }

    #[test]
    fn online_packed_appender_labels_bounds_and_packed_run() {
        let previous_runs = Vec::<ExternalRowRun>::new();
        let mut current_runs = Vec::<ExternalRowRun>::new();
        let mut previous_start = 0usize;
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut packed_runs = Vec::new();
        let mut scratch = ComponentRowRunOnlinePackedAppendCleanScratch::default();

        let report = ComponentRowRunOnlinePackedAppendCleaner::default()
            .append(
                ComponentRowRunOnlinePackedAppendCleanArgs {
                    y: 2,
                    x0: 3,
                    x1: 7,
                    previous_runs: &previous_runs,
                    current_runs: &mut current_runs,
                    previous_start: &mut previous_start,
                    parent: &mut parent,
                    component_x0: &mut x0,
                    component_y0: &mut y0,
                    component_x1: &mut x1,
                    component_y1: &mut y1,
                    component_pixels: &mut pixels,
                    packed_runs: &mut packed_runs,
                },
                &mut scratch,
            )
            .unwrap();

        assert!(report.appended);
        assert_eq!(parent, vec![0]);
        assert_eq!(x0, vec![3]);
        assert_eq!(y0, vec![2]);
        assert_eq!(x1, vec![7]);
        assert_eq!(y1, vec![3]);
        assert_eq!(pixels, vec![4]);
        assert_eq!(
            packed_runs,
            vec![PackedComponentRun {
                y: 2,
                x0: 3,
                x1: 7,
                label: 0,
            }]
        );
    }

    #[test]
    fn online_bounds_appender_skips_empty_run() {
        let previous_runs = Vec::<ExternalRowRun>::new();
        let mut current_runs = Vec::<ExternalRowRun>::new();
        let mut previous_start = 0usize;
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = ComponentRowRunOnlineBoundsAppendScratch::default();

        let report = ComponentRowRunOnlineBoundsAppender::default()
            .append(
                ComponentRowRunOnlineBoundsAppendArgs {
                    y: 0,
                    x0: 4,
                    x1: 4,
                    previous_runs: &previous_runs,
                    current_runs: &mut current_runs,
                    previous_start: &mut previous_start,
                    parent: &mut parent,
                    component_x0: &mut x0,
                    component_y0: &mut y0,
                    component_x1: &mut x1,
                    component_y1: &mut y1,
                    component_pixels: &mut pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report, ComponentRowRunOnlineBoundsAppendReport::default());
        assert!(current_runs.is_empty());
        assert!(parent.is_empty());
        assert_eq!(previous_start, 0);
    }

    #[test]
    fn converts_external_run_entries_to_component_spans() {
        let run = ExternalRun {
            y: 7,
            x0: 3,
            x1: 11,
            label: 5,
        };

        let span = run.to_component_run_span();

        assert_eq!(
            span,
            ComponentRunSpan {
                y: 7,
                start_x: 3,
                end_x: 11,
                label: 5,
            }
        );
        assert_eq!(ExternalRun::from_component_run_span(span), run);
    }

    #[test]
    fn relabels_external_run_entries_and_updates_root_stats() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
        ];
        let parent = vec![3, 3];
        let mut x0 = vec![0; 4];
        let mut y0 = vec![0; 4];
        let mut x1 = vec![0; 4];
        let mut y1 = vec![0; 4];
        let mut pixels = vec![0; 4];
        let mut touched_roots = Vec::new();
        let mut scratch = ComponentRunEntryRelabelBoundsScratch;

        let report = ComponentRunEntryRelabelBounds::default()
            .apply(
                ComponentRunEntryRelabelBoundsArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &parent,
                    width: 8,
                    height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 3);
        assert_eq!(runs[1].label, 3);
        assert_eq!(x0[3], 1);
        assert_eq!(y0[3], 1);
        assert_eq!(x1[3], 5);
        assert_eq!(y1[3], 3);
        assert_eq!(pixels[3], 6);
        assert_eq!(touched_roots, vec![3]);
        assert_eq!(
            report,
            ComponentRunEntryRelabelBoundsReport {
                run_count: 2,
                touched_root_count: 1,
                pixels: 6,
            }
        );
    }

    #[test]
    fn relabels_external_run_entries_and_collects_root_runs() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
            ExternalRun {
                y: 9,
                x0: 6,
                x1: 8,
                label: 2,
            },
        ];
        let parent = vec![3, 3, 4];
        let mut x0 = vec![0; 5];
        let mut y0 = vec![0; 5];
        let mut x1 = vec![0; 5];
        let mut y1 = vec![0; 5];
        let mut pixels = vec![0; 5];
        let mut touched_roots = Vec::new();
        let mut scratch = ComponentRunEntryRelabelBoundsRunCollectScratch::default();

        let report = ComponentRunEntryRelabelBoundsRunCollector::default()
            .apply(
                ComponentRunEntryRelabelBoundsRunCollectArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &parent,
                    labels_compressed: true,
                    frame_height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 3);
        assert_eq!(runs[1].label, 3);
        assert_eq!(runs[2].label, 4);
        assert_eq!(touched_roots, vec![3, 4]);
        assert_eq!((x0[3], y0[3], x1[3], y1[3], pixels[3]), (1, 1, 5, 3, 6));
        assert_eq!((x0[4], y0[4], x1[4], y1[4], pixels[4]), (6, 9, 8, 10, 2));
        assert_eq!(
            scratch.root_runs,
            vec![
                ComponentRootRunSpan {
                    run_index: 0,
                    root: 3,
                    y: 1,
                    x0: 2,
                    x1: 5,
                },
                ComponentRootRunSpan {
                    run_index: 1,
                    root: 3,
                    y: 2,
                    x0: 1,
                    x1: 4,
                },
            ]
        );
        assert_eq!(
            report,
            ComponentRunEntryRelabelBoundsRunCollectReport {
                run_count: 3,
                touched_root_count: 2,
                emitted_run_count: 2,
                skipped_run_count: 1,
                pixels: 8,
            }
        );
    }

    #[test]
    fn trace_relabels_external_run_entries_and_collects_root_runs() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
            ExternalRun {
                y: 9,
                x0: 6,
                x1: 8,
                label: 2,
            },
        ];
        let parent = vec![3, 3, 4];
        let mut x0 = vec![0; 5];
        let mut y0 = vec![0; 5];
        let mut x1 = vec![0; 5];
        let mut y1 = vec![0; 5];
        let mut pixels = vec![0; 5];
        let mut touched_roots = Vec::new();
        let mut scratch = TraceComponentRunRelabelBoundsRunCollectScratch::default();

        let report = TraceComponentRunRelabelBoundsRunCollector::default()
            .apply(
                TraceComponentRunRelabelBoundsRunCollectArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &parent,
                    labels_compressed: true,
                    frame_height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 3);
        assert_eq!(runs[1].label, 3);
        assert_eq!(runs[2].label, 4);
        assert_eq!(touched_roots, vec![3, 4]);
        assert_eq!((x0[3], y0[3], x1[3], y1[3], pixels[3]), (1, 1, 5, 3, 6));
        assert_eq!((x0[4], y0[4], x1[4], y1[4], pixels[4]), (6, 9, 8, 10, 2));
        assert_eq!(
            scratch.root_runs,
            vec![
                ComponentRootRunSpan {
                    run_index: 0,
                    root: 3,
                    y: 1,
                    x0: 2,
                    x1: 5,
                },
                ComponentRootRunSpan {
                    run_index: 1,
                    root: 3,
                    y: 2,
                    x0: 1,
                    x1: 4,
                },
            ]
        );
        assert_eq!(
            report,
            TraceComponentRunRelabelBoundsRunCollectReport {
                run_count: 3,
                touched_root_count: 2,
                emitted_run_count: 2,
                skipped_run_count: 1,
                pixels: 8,
            }
        );
    }

    #[test]
    fn trace_span_collector_reports_touched_window_and_root_runs() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 5,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 1,
                x1: 4,
                label: 1,
            },
            ExternalRun {
                y: 9,
                x0: 6,
                x1: 8,
                label: 2,
            },
        ];
        let parent = vec![3, 3, 4];
        let mut x0 = vec![0; 5];
        let mut y0 = vec![0; 5];
        let mut x1 = vec![0; 5];
        let mut y1 = vec![0; 5];
        let mut pixels = vec![0; 5];
        let mut touched_roots = vec![1];
        let mut scratch = TraceComponentRunRelabelBoundsSpanCollectScratch::default();

        let report = TraceComponentRunRelabelBoundsSpanCollector::default()
            .apply(
                TraceComponentRunRelabelBoundsSpanCollectArgs {
                    runs: &mut runs,
                    label_offset: 0,
                    parent: &parent,
                    labels_compressed: true,
                    frame_height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(touched_roots, vec![1, 3, 4]);
        assert_eq!(
            report,
            TraceComponentRunRelabelBoundsSpanCollectReport {
                run_count: 3,
                touched_start: 1,
                touched_end: 3,
                touched_root_count: 2,
                emitted_run_count: 2,
                skipped_run_count: 1,
                pixels: 8,
                root_run_count: 2,
            }
        );
        assert_eq!(
            scratch.collect.root_runs,
            vec![
                ComponentRootRunSpan {
                    run_index: 0,
                    root: 3,
                    y: 1,
                    x0: 2,
                    x1: 5,
                },
                ComponentRootRunSpan {
                    run_index: 1,
                    root: 3,
                    y: 2,
                    x0: 1,
                    x1: 4,
                },
            ]
        );
    }

    #[test]
    fn frame_relabel_collector_clips_runs_and_keeps_original_indices() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 9,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 7,
                x1: 8,
                label: 1,
            },
            ExternalRun {
                y: 6,
                x0: 1,
                x1: 3,
                label: 1,
            },
        ];
        let mut parent = vec![2, 2, 2];
        let mut x0 = vec![0; 3];
        let mut y0 = vec![0; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut touched_roots = Vec::new();
        let mut scratch = ComponentRunEntryFrameRelabelBoundsRunCollectScratch::default();

        let report = ComponentRunEntryFrameRelabelBoundsRunCollector::default()
            .apply(
                ComponentRunEntryFrameRelabelBoundsRunCollectArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    labels_compressed: false,
                    width: 6,
                    height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 2);
        assert_eq!(runs[1].label, 1);
        assert_eq!(runs[2].label, 1);
        assert_eq!(parent[0], 2);
        assert_eq!(touched_roots, vec![2]);
        assert_eq!((x0[2], y0[2], x1[2], y1[2], pixels[2]), (2, 1, 6, 2, 4));
        assert_eq!(
            scratch.root_runs,
            vec![ComponentRootRunSpan {
                run_index: 0,
                root: 2,
                y: 1,
                x0: 2,
                x1: 6,
            }]
        );
        assert_eq!(
            report,
            ComponentRunEntryFrameRelabelBoundsRunCollectReport {
                run_count: 3,
                touched_root_count: 1,
                emitted_run_count: 1,
                skipped_run_count: 2,
                pixels: 4,
            }
        );
    }

    #[test]
    fn trace_frame_relabel_collector_clips_runs_and_keeps_original_indices() {
        let mut runs = vec![
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 9,
                label: 0,
            },
            ExternalRun {
                y: 2,
                x0: 7,
                x1: 8,
                label: 1,
            },
            ExternalRun {
                y: 6,
                x0: 1,
                x1: 3,
                label: 1,
            },
        ];
        let mut parent = vec![2, 2, 2];
        let mut x0 = vec![0; 3];
        let mut y0 = vec![0; 3];
        let mut x1 = vec![0; 3];
        let mut y1 = vec![0; 3];
        let mut pixels = vec![0; 3];
        let mut touched_roots = Vec::new();
        let mut scratch = TraceComponentRunFrameRelabelBoundsRunCollectScratch::default();

        let report = TraceComponentRunFrameRelabelBoundsRunCollector::default()
            .apply(
                TraceComponentRunFrameRelabelBoundsRunCollectArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    labels_compressed: false,
                    width: 6,
                    height: 4,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 2);
        assert_eq!(runs[1].label, 1);
        assert_eq!(runs[2].label, 1);
        assert_eq!(parent[0], 2);
        assert_eq!(touched_roots, vec![2]);
        assert_eq!((x0[2], y0[2], x1[2], y1[2], pixels[2]), (2, 1, 6, 2, 4));
        assert_eq!(
            scratch.root_runs,
            vec![ComponentRootRunSpan {
                run_index: 0,
                root: 2,
                y: 1,
                x0: 2,
                x1: 6,
            }]
        );
        assert_eq!(
            report,
            TraceComponentRunFrameRelabelBoundsRunCollectReport {
                run_count: 3,
                touched_root_count: 1,
                emitted_run_count: 1,
                skipped_run_count: 2,
                pixels: 4,
            }
        );
    }

    #[test]
    fn appends_external_run_band_with_label_and_row_offsets() {
        let mut dst_runs = vec![ExternalRun {
            y: 0,
            x0: 1,
            x1: 3,
            label: 1,
        }];
        let mut dst_parent = vec![0, 1];
        let mut dst_offsets = vec![0usize; 6];
        let mut src_runs = vec![
            ExternalRun {
                y: 2,
                x0: 0,
                x1: 2,
                label: 0,
            },
            ExternalRun {
                y: 3,
                x0: 4,
                x1: 5,
                label: 1,
            },
        ];
        let mut src_parent = vec![0, 0];
        let src_offsets = vec![0, 1, 2];

        let report = ComponentRunEntryBandAppender::default().append(
            ComponentRunEntryBandAppendArgs {
                dst_runs: &mut dst_runs,
                dst_parent: &mut dst_parent,
                dst_offsets: &mut dst_offsets,
                y_start: 2,
                src_runs: &mut src_runs,
                src_parent: &mut src_parent,
                src_offsets: &src_offsets,
            },
            &mut ComponentRunEntryBandAppendScratch,
        );

        assert_eq!(
            report,
            ComponentRunEntryBandAppendReport {
                appended_run_count: 2,
                appended_label_count: 2,
                updated_offset_count: 3,
                run_offset: 1,
                label_offset: 2,
            }
        );
        assert!(src_runs.is_empty());
        assert!(src_parent.is_empty());
        assert_eq!(dst_offsets, vec![0, 0, 1, 2, 3, 0]);
        assert_eq!(dst_parent, vec![0, 1, 2, 2]);
        assert_eq!(dst_runs[1].label, 2);
        assert_eq!(dst_runs[2].label, 3);
    }

    #[test]
    fn merges_external_run_bands_and_relabels_roots() {
        let mut dst_runs = vec![ExternalRun {
            y: 0,
            x0: 0,
            x1: 4,
            label: 0,
        }];
        let mut dst_parent = vec![0];
        let mut dst_offsets = vec![0usize, 1, 1, 1];
        let mut band1_runs = vec![ExternalRun {
            y: 1,
            x0: 2,
            x1: 6,
            label: 0,
        }];
        let mut band1_parent = vec![0];
        let band1_offsets = vec![0usize, 1];
        let mut band2_runs = vec![ExternalRun {
            y: 2,
            x0: 7,
            x1: 9,
            label: 0,
        }];
        let mut band2_parent = vec![0];
        let band2_offsets = vec![0usize, 1];
        let mut sources = [
            ComponentRunEntryBandMergeSource {
                y_start: 1,
                runs: &mut band1_runs,
                parent: &mut band1_parent,
                offsets: &band1_offsets,
            },
            ComponentRunEntryBandMergeSource {
                y_start: 2,
                runs: &mut band2_runs,
                parent: &mut band2_parent,
                offsets: &band2_offsets,
            },
        ];
        let mut scratch = ComponentRunEntryBandMergeScratch::default();

        let report = ComponentRunEntryBandMerger::default()
            .merge(
                ComponentRunEntryBandMergeArgs {
                    dst_runs: &mut dst_runs,
                    dst_parent: &mut dst_parent,
                    dst_offsets: &mut dst_offsets,
                    sources: &mut sources,
                    split_ys: &[1, 2],
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                    compress_labels: true,
                    relabel_runs_to_roots: true,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryBandMergeReport {
                appended_band_count: 2,
                appended_run_count: 2,
                appended_label_count: 2,
                split_merge_count: 2,
                split_union_count: 1,
                compressed_label_count: 3,
                relabeled_run_count: 3,
            }
        );
        assert!(band1_runs.is_empty());
        assert!(band1_parent.is_empty());
        assert!(band2_runs.is_empty());
        assert!(band2_parent.is_empty());
        assert_eq!(dst_offsets, vec![0, 1, 2, 3]);
        assert_eq!(dst_parent, vec![0, 0, 2]);
        assert_eq!(
            dst_runs.iter().map(|run| run.label).collect::<Vec<_>>(),
            vec![0, 0, 2]
        );
    }

    #[test]
    fn trace_merges_external_run_bands_and_relabels_roots() {
        let mut dst_runs = vec![ExternalRun {
            y: 0,
            x0: 0,
            x1: 4,
            label: 0,
        }];
        let mut dst_parent = vec![0];
        let mut dst_offsets = vec![0usize, 1, 1, 1];
        let mut band1_runs = vec![ExternalRun {
            y: 1,
            x0: 2,
            x1: 6,
            label: 0,
        }];
        let mut band1_parent = vec![0];
        let band1_offsets = vec![0usize, 1];
        let mut band2_runs = vec![ExternalRun {
            y: 2,
            x0: 7,
            x1: 9,
            label: 0,
        }];
        let mut band2_parent = vec![0];
        let band2_offsets = vec![0usize, 1];
        let mut sources = [
            ComponentRunEntryBandMergeSource {
                y_start: 1,
                runs: &mut band1_runs,
                parent: &mut band1_parent,
                offsets: &band1_offsets,
            },
            ComponentRunEntryBandMergeSource {
                y_start: 2,
                runs: &mut band2_runs,
                parent: &mut band2_parent,
                offsets: &band2_offsets,
            },
        ];
        let mut scratch = TraceComponentRunBandMergeScratch::default();

        let report = TraceComponentRunBandMerger::default()
            .merge(
                TraceComponentRunBandMergeArgs {
                    dst_runs: &mut dst_runs,
                    dst_parent: &mut dst_parent,
                    dst_offsets: &mut dst_offsets,
                    sources: &mut sources,
                    split_ys: &[1, 2],
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                    compress_labels: true,
                    relabel_runs_to_roots: true,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunBandMergeReport {
                appended_band_count: 2,
                appended_run_count: 2,
                appended_label_count: 2,
                split_merge_count: 2,
                split_union_count: 1,
                compressed_label_count: 3,
                relabeled_run_count: 3,
            }
        );
        assert_eq!(dst_offsets, vec![0, 1, 2, 3]);
        assert_eq!(
            dst_runs.iter().map(|run| run.label).collect::<Vec<_>>(),
            vec![0, 0, 2]
        );
    }

    #[test]
    fn labels_external_window_row_entries_and_rotates_row_buffers() {
        let mut runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 6,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 1, 2];
        let mut previous_runs = vec![ExternalRowRun {
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let mut current_runs = Vec::<ExternalRowRun>::new();
        let mut parent = vec![0];
        let mut scratch = ComponentRunEntryWindowRowLabelScratch::default();

        let report = ComponentRunEntryWindowRowLabeler::default()
            .apply(
                ComponentRunEntryWindowRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 1,
                    y_start: 0,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[1].label, 0);
        assert_eq!(parent, vec![0]);
        assert_eq!(
            previous_runs,
            vec![ExternalRowRun {
                x0: 2,
                x1: 6,
                label: 0,
            }]
        );
        assert!(current_runs.is_empty());
        assert_eq!(report.run_count, 1);
        assert_eq!(report.union_count, 0);
    }

    #[test]
    fn labels_external_in_place_row_entries() {
        let mut runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 6,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 1, 2];
        let mut parent = vec![0];
        let mut scratch = ComponentRunEntryInPlaceRowLabelScratch::default();

        let report = ComponentRunEntryInPlaceRowLabeler::default()
            .apply(
                ComponentRunEntryInPlaceRowLabelArgs {
                    runs: &mut runs,
                    row_offsets: &row_offsets,
                    y: 1,
                    y_start: 0,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[1].label, 0);
        assert_eq!(parent, vec![0]);
        assert_eq!(report.run_count, 1);
    }

    #[test]
    fn split_boundary_merges_external_run_entries() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 0,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 2, 3];
        let mut parent = vec![0, 1, 2];
        let mut scratch = ComponentRunEntrySplitBoundaryMergeScratch::default();

        let report = ComponentRunEntrySplitBoundaryMerger::default()
            .merge(
                ComponentRunEntrySplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(parent[2], 0);
        assert_eq!(parent[1], 1);
        assert_eq!(report.union_count, 1);
    }

    #[test]
    fn trace_split_boundary_merges_external_run_entries() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 0,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 2, 3];
        let mut parent = vec![0, 1, 2];
        let mut scratch = TraceComponentRunSplitBoundaryMergeScratch::default();

        let report = TraceComponentRunSplitBoundaryMerger::default()
            .merge(
                TraceComponentRunSplitBoundaryMergeArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(parent[2], 0);
        assert_eq!(parent[1], 1);
        assert_eq!(report.union_count, 1);
    }

    #[test]
    fn clean_trace_split_boundary_merges_external_run_entries() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 0,
                x0: 8,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 1,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 2, 3];
        let mut parent = vec![0, 1, 2];
        let mut scratch = TraceComponentRunSplitBoundaryMergeCleanScratch::default();

        let report = TraceComponentRunSplitBoundaryMergeCleaner::default()
            .merge(
                TraceComponentRunSplitBoundaryMergeCleanArgs {
                    split_y: 1,
                    current_label_offset: 0,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    parent: &mut parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(parent[2], 0);
        assert_eq!(parent[1], 1);
        assert_eq!(
            report,
            TraceComponentRunSplitBoundaryMergeCleanReport {
                current_run_count: 1,
                previous_scan_count: 1,
                union_count: 1,
            }
        );
    }

    #[test]
    fn collects_bounds_from_external_run_entries() {
        let mut runs = vec![
            ExternalRun {
                y: 0,
                x0: 1,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 1,
                x0: 2,
                x1: 6,
                label: 1,
            },
        ];
        let parent = vec![0, 0];
        let mut scratch = ComponentRunEntryBoundsCollectScratch::default();

        let report = ComponentRunEntryBoundsCollector::default()
            .collect(
                ComponentRunEntryBoundsCollectArgs {
                    runs: &mut runs,
                    parent: &parent,
                    label_count: 1,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 0);
        assert_eq!(runs[1].label, 0);
        assert_eq!(report.run_count, 2);
        assert_eq!(report.root_count, 1);
        assert_eq!(
            scratch.bounds,
            vec![ComponentRunRootBounds {
                root: 0,
                x0: 1,
                y0: 0,
                x1: 6,
                y1: 2,
                pixels: 7,
            }]
        );
    }

    #[test]
    fn online_label_profile_accumulates_row_reports() {
        let mut profile = ComponentRunOnlineLabelProfile::default();

        profile.observe_row(ComponentRunOnlineLabelReport {
            run_count: 0,
            previous_run_count: 2,
            same_candidate_row: true,
            same_hit_row: false,
            previous_advance_count: 1,
            previous_scan_count: 3,
            overlap_count: 0,
            union_count: 0,
            find_count: 1,
            new_label_count: 0,
            bound_update_count: 0,
            same_hit_run_count: 0,
        });
        profile.observe_row(ComponentRunOnlineLabelReport {
            run_count: 3,
            previous_run_count: 4,
            same_candidate_row: true,
            same_hit_row: true,
            previous_advance_count: 2,
            previous_scan_count: 5,
            overlap_count: 2,
            union_count: 1,
            find_count: 6,
            new_label_count: 2,
            bound_update_count: 3,
            same_hit_run_count: 3,
        });

        assert_eq!(profile.rows, 2);
        assert_eq!(profile.empty_rows, 1);
        assert_eq!(profile.row_runs, 3);
        assert_eq!(profile.prev_runs, 6);
        assert_eq!(profile.same_candidate_rows, 2);
        assert_eq!(profile.same_hit_rows, 1);
        assert_eq!(profile.same_hit_runs, 3);
        assert_eq!(profile.prev_advances, 3);
        assert_eq!(profile.prev_scans, 8);
        assert_eq!(profile.overlap_hits, 2);
        assert_eq!(profile.union_calls, 1);
        assert_eq!(profile.find_calls, 7);
        assert_eq!(profile.new_labels, 2);
        assert_eq!(profile.bound_updates, 3);
    }

    #[test]
    fn marks_border_touches_from_external_run_entries() {
        let mut runs = vec![
            ExternalRun {
                y: 0,
                x0: 2,
                x1: 5,
                label: 1,
            },
            ExternalRun {
                y: 2,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let mut parent = vec![0, 0, 2];
        let mut active = vec![0; 3];
        let mut scratch = ComponentRunEntryBorderTouchMarkScratch;

        let report = ComponentRunEntryBorderTouchMarker::default()
            .mark(
                ComponentRunEntryBorderTouchMarkArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    active: &mut active,
                    width: 8,
                    height: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 0);
        assert_eq!(runs[1].label, 2);
        assert_eq!(active, vec![1, 0, 0]);
        assert_eq!(
            report,
            ComponentRunEntryBorderTouchMarkReport {
                run_count: 2,
                touched_run_count: 1,
                touched_label_count: 1,
            }
        );
    }

    #[test]
    fn trace_marks_border_touches_from_external_run_entries() {
        let mut runs = vec![
            ExternalRun {
                y: 0,
                x0: 2,
                x1: 5,
                label: 1,
            },
            ExternalRun {
                y: 2,
                x0: 3,
                x1: 6,
                label: 2,
            },
        ];
        let mut parent = vec![0, 0, 2];
        let mut active = vec![0; 3];
        let mut scratch = TraceComponentRunBorderTouchMarkScratch::default();

        let report = TraceComponentRunBorderTouchMarker::default()
            .mark(
                TraceComponentRunBorderTouchMarkArgs {
                    runs: &mut runs,
                    parent: &mut parent,
                    active: &mut active,
                    width: 8,
                    height: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(runs[0].label, 0);
        assert_eq!(runs[1].label, 2);
        assert_eq!(active, vec![1, 0, 0]);
        assert_eq!(
            report,
            TraceComponentRunBorderTouchMarkReport {
                run_count: 2,
                touched_run_count: 1,
                touched_label_count: 1,
            }
        );
    }

    #[test]
    fn post_compact_maybe_skips_when_disabled() {
        let mut runs = vec![ExternalRun {
            y: 2,
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let parent = vec![0];
        let mut x0 = vec![usize::MAX];
        let mut y0 = vec![usize::MAX];
        let mut x1 = vec![0];
        let mut y1 = vec![0];
        let mut pixels = vec![0];
        let mut touched_roots = vec![7];
        let mut packed_runs = Vec::new();
        let mut scratch = TraceComponentRunPostCompactMaybeScratch::default();

        let report =
            TraceComponentRunPostCompactMaybe::new(TraceComponentRunPostCompactMaybeConfig {
                enabled: false,
            })
            .compact(
                TraceComponentRunPostCompactMaybeArgs {
                    runs: &mut runs,
                    parent: parent.as_slice(),
                    width: 8,
                    height: 6,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                    packed_runs: &mut packed_runs,
                },
                &mut scratch,
            )
            .unwrap();

        assert!(!report.compacted);
        assert_eq!(touched_roots, vec![7]);
        assert!(packed_runs.is_empty());
    }

    #[test]
    fn post_compact_maybe_compacts_when_enabled() {
        let mut runs = vec![ExternalRun {
            y: 2,
            x0: 1,
            x1: 4,
            label: 0,
        }];
        let parent = vec![0];
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut touched_roots = Vec::new();
        let mut packed_runs = Vec::new();
        let mut scratch = TraceComponentRunPostCompactMaybeScratch::default();

        let report =
            TraceComponentRunPostCompactMaybe::new(TraceComponentRunPostCompactMaybeConfig {
                enabled: true,
            })
            .compact(
                TraceComponentRunPostCompactMaybeArgs {
                    runs: &mut runs,
                    parent: parent.as_slice(),
                    width: 8,
                    height: 6,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    touched_roots: &mut touched_roots,
                    packed_runs: &mut packed_runs,
                },
                &mut scratch,
            )
            .unwrap();

        assert!(report.compacted);
        assert_eq!(report.compact.unwrap().packed_run_count, 1);
        assert_eq!(touched_roots, vec![0]);
        assert_eq!(packed_runs.len(), 1);
    }

    #[test]
    fn ready_state_finalizer_marks_bounds_and_returns_prebuild() {
        let mut geom_ready = false;
        let mut chains_ready = false;
        let mut extrema_ready = false;
        let mut bounds_ready = false;
        let mut scratch = TraceComponentRunReadyStateFinalizeScratch::default();

        let report =
            TraceComponentRunReadyStateFinalizer::new(TraceComponentRunReadyStateFinalizeConfig {
                prebuild_geom: true,
                mark_bounds_ready: true,
                ..TraceComponentRunReadyStateFinalizeConfig::default()
            })
            .finalize(
                TraceComponentRunReadyStateFinalizeArgs {
                    geom_ready: &mut geom_ready,
                    chains_ready: &mut chains_ready,
                    extrema_ready: &mut extrema_ready,
                    bounds_ready: &mut bounds_ready,
                },
                &mut scratch,
            );

        assert!(bounds_ready);
        assert!(report.bounds_ready);
        assert_eq!(
            report.resolve.prebuild,
            TraceComponentRunReadyStatePrebuild::Geometry
        );
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
    }

    #[test]
    fn raw_gap0_union_resolves_the_first_overlapping_label() {
        let mut parent = vec![0usize, 1, 2, 2];

        let root = cc_union_new_label_min_root(&mut parent, 3, 1);

        assert_eq!(root, 1);
        assert_eq!(component_label_find_readonly(&parent, 1), 1);
        assert_eq!(component_label_find_readonly(&parent, 2), 1);
        assert_eq!(component_label_find_readonly(&parent, 3), 1);
    }

    #[test]
    fn specialized_reuse_raw_gap0_matches_generic_row_labeling() {
        let runs = vec![
            ExternalRun {
                y: 0,
                x0: 0,
                x1: 4,
                label: 0,
            },
            ExternalRun {
                y: 0,
                x0: 6,
                x1: 10,
                label: 1,
            },
            ExternalRun {
                y: 0,
                x0: 12,
                x1: 16,
                label: 2,
            },
            ExternalRun {
                y: 1,
                x0: 1,
                x1: 3,
                label: 3,
            },
            ExternalRun {
                y: 1,
                x0: 4,
                x1: 7,
                label: 4,
            },
            ExternalRun {
                y: 1,
                x0: 13,
                x1: 15,
                label: 5,
            },
            ExternalRun {
                y: 1,
                x0: 20,
                x1: 22,
                label: 6,
            },
        ];
        let mut generic_runs = runs.clone();
        let mut specialized_runs = runs;
        let mut generic_parent = vec![0, 1, 2];
        let mut specialized_parent = generic_parent.clone();
        let labeler = ComponentRunEntryInPlaceRowLabeler::new(ComponentRunBufferedRowLabelConfig {
            mode: ComponentRunBufferedRowLabelMode::Reuse,
            online: ComponentRunOnlineLabelConfig {
                merge_gap: 0,
                reuse_identical_previous_row: true,
                resolve_first_previous_label: false,
            },
        });
        let mut scratch = ComponentRunEntryInPlaceRowLabelScratch::default();

        let generic_report = labeler
            .apply_ranges(
                ComponentRunEntryInPlaceRowLabelRangeArgs {
                    runs: &mut generic_runs,
                    row_start: 3,
                    row_end: 7,
                    prev_row_start: 0,
                    prev_row_end: 3,
                    parent: &mut generic_parent,
                    x0: None,
                    y0: None,
                    x1: None,
                    y1: None,
                    pixels: None,
                },
                &mut scratch,
            )
            .unwrap();
        let specialized_report = labeler
            .apply_ranges_reuse_raw_gap0(ComponentRunEntryInPlaceRowLabelRangeArgs {
                runs: &mut specialized_runs,
                row_start: 3,
                row_end: 7,
                prev_row_start: 0,
                prev_row_end: 3,
                parent: &mut specialized_parent,
                x0: None,
                y0: None,
                x1: None,
                y1: None,
                pixels: None,
            })
            .unwrap();
        assert_eq!(specialized_report, generic_report);
        assert_eq!(specialized_runs, generic_runs);
        assert_eq!(specialized_parent, generic_parent);
    }
}
