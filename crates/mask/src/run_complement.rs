use crate::{
    ComponentRunByteMaskMaterializeArgs, ComponentRunByteMaskMaterializeScratch,
    ComponentRunByteMaskMaterializer, ComponentRunEntryFilterMaterializeScratch,
    ComponentRunExteriorMarkArgs, ComponentRunExteriorMarkReport, ComponentRunExteriorMarkScratch,
    ComponentRunExteriorMarker, ComponentRunFilterConfig, ComponentRunFilterMaterializeArgs,
    ComponentRunFilterMaterializeScratch, ComponentRunFilterMaterializer, ComponentRunLabelArgs,
    ComponentRunLabelScratch, ComponentRunLabeler, ComponentRunSpan, ComponentRunSpanEntry,
    ComponentRunSpanFromEntry, ComponentRunSpanMutEntry, EidosResult,
    TraceComponentRunBorderTouchMarkArgs, TraceComponentRunBorderTouchMarkScratch,
    TraceComponentRunBorderTouchMarker, TraceCurrentByteMaskRunComponentsPublishArgs,
    TraceCurrentByteMaskRunComponentsPublishConfig,
    TraceCurrentByteMaskRunComponentsPublishScratch, TraceCurrentByteMaskRunComponentsPublisher,
    TraceCurrentByteMaskRunPublishArgs, TraceCurrentByteMaskRunPublishScratch,
    TraceCurrentByteMaskRunPublisher, component_label_find_readonly,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunComplementLabelArgs<'a> {
    pub foreground_runs: &'a [ComponentRunSpan],
    pub foreground_row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunComplementLabelConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunComplementLabelReport {
    pub label_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunComplementLabelScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub label: ComponentRunLabelScratch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryLabelScratch<R> {
    pub parent: Vec<usize>,
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
}

impl<R> Default for ComponentRunEntryLabelScratch<R> {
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
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryComplementLabelScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub label: ComponentRunEntryLabelScratch<R>,
}

impl<R> Default for ComponentRunEntryComplementLabelScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            label: ComponentRunEntryLabelScratch::default(),
        }
    }
}

pub struct ComponentRunComplementLabeler {
    config: ComponentRunComplementLabelConfig,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunInteriorFillLabelArgs<'a> {
    pub background_runs: &'a [ComponentRunSpan],
    pub background_row_offsets: &'a [usize],
    pub external_labels: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillLabelConfig {
    pub external_labels_by_run_index: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillLabelReport {
    pub label_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillLabelScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub label: ComponentRunLabelScratch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryInteriorFillLabelScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub label: ComponentRunEntryLabelScratch<R>,
}

impl<R> Default for ComponentRunEntryInteriorFillLabelScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            label: ComponentRunEntryLabelScratch::default(),
        }
    }
}

pub struct ComponentRunInteriorFillLabeler {
    config: ComponentRunInteriorFillLabelConfig,
}

#[derive(Debug)]
pub struct ComponentRunInteriorFillMaskArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub background_runs: &'a [ComponentRunSpan],
    pub background_row_offsets: &'a [usize],
    pub external_labels: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillMaskConfig {
    pub filter: Option<ComponentRunFilterConfig>,
    pub external_labels_by_run_index: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillMaskReport {
    pub external_runs: usize,
    pub label_count: usize,
    pub run_count: usize,
    pub mask_pixels: usize,
    pub kept_components: usize,
    pub kept_runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunInteriorFillMaskScratch {
    pub exterior: ComponentRunExteriorMarkScratch,
    pub fill: ComponentRunInteriorFillLabelScratch,
    pub materialize: ComponentRunByteMaskMaterializeScratch,
    pub filter_materialize: ComponentRunFilterMaterializeScratch,
}

pub struct ComponentRunInteriorFillMaskBuilder {
    config: ComponentRunInteriorFillMaskConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryInteriorFillMaskArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub background_runs: &'a [R],
    pub background_row_offsets: &'a [usize],
    pub external_labels: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryInteriorFillMaskPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub background_runs: &'a [R],
    pub background_row_offsets: &'a [usize],
    pub external_labels: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
    pub exterior_active: Option<&'a mut Vec<u8>>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

#[derive(Debug)]
pub struct TraceBackgroundRunInteriorFillPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub background_runs: &'a [R],
    pub background_row_offsets: &'a [usize],
    pub external_labels: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
    pub exterior_active: Option<&'a mut Vec<u8>>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

pub type ComponentRunEntryInteriorFillMaskConfig = ComponentRunInteriorFillMaskConfig;
pub type ComponentRunEntryInteriorFillMaskReport = ComponentRunInteriorFillMaskReport;
pub type ComponentRunEntryInteriorFillMaskPublishConfig = ComponentRunInteriorFillMaskConfig;
pub type ComponentRunEntryInteriorFillMaskPublishReport = ComponentRunInteriorFillMaskReport;
pub type TraceBackgroundRunInteriorFillConfig = ComponentRunInteriorFillMaskConfig;
pub type TraceBackgroundRunInteriorFillReport = ComponentRunInteriorFillMaskReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryInteriorFillMaskScratch<R> {
    pub exterior: ComponentRunExteriorMarkScratch,
    pub fill: ComponentRunEntryInteriorFillLabelScratch<R>,
    pub materialize: ComponentRunByteMaskMaterializeScratch,
    pub filter_materialize: ComponentRunEntryFilterMaterializeScratch<R>,
    span_runs: Vec<ComponentRunSpan>,
    span: ComponentRunInteriorFillMaskScratch,
}

impl<R> Default for ComponentRunEntryInteriorFillMaskScratch<R> {
    fn default() -> Self {
        Self {
            exterior: ComponentRunExteriorMarkScratch::default(),
            fill: ComponentRunEntryInteriorFillLabelScratch::default(),
            materialize: ComponentRunByteMaskMaterializeScratch,
            filter_materialize: ComponentRunEntryFilterMaterializeScratch::default(),
            span_runs: Vec::new(),
            span: ComponentRunInteriorFillMaskScratch::default(),
        }
    }
}

pub struct ComponentRunEntryInteriorFillMaskBuilder {
    config: ComponentRunEntryInteriorFillMaskConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryInteriorFillMaskPublishScratch<R> {
    fill: ComponentRunEntryInteriorFillMaskScratch<R>,
}

impl<R> Default for ComponentRunEntryInteriorFillMaskPublishScratch<R> {
    fn default() -> Self {
        Self {
            fill: ComponentRunEntryInteriorFillMaskScratch::default(),
        }
    }
}

pub struct ComponentRunEntryInteriorFillMaskPublisher {
    config: ComponentRunEntryInteriorFillMaskPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceBackgroundRunInteriorFillScratch<R> {
    fill: ComponentRunEntryInteriorFillMaskPublishScratch<R>,
}

impl<R> Default for TraceBackgroundRunInteriorFillScratch<R> {
    fn default() -> Self {
        Self {
            fill: ComponentRunEntryInteriorFillMaskPublishScratch::default(),
        }
    }
}

pub struct TraceBackgroundRunInteriorFillPublisher {
    config: TraceBackgroundRunInteriorFillConfig,
}

#[derive(Debug)]
pub struct TraceCurrentBackgroundRunInteriorFillArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub external_labels: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
    pub exterior_active: Option<&'a mut Vec<u8>>,
    pub filled_runs: &'a mut Vec<R>,
    pub parent: &'a mut Vec<usize>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

pub type TraceCurrentBackgroundRunInteriorFillConfig = TraceBackgroundRunInteriorFillConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceCurrentBackgroundRunInteriorFillReport {
    pub fill: TraceBackgroundRunInteriorFillReport,
    pub mask_ready: bool,
    pub mask_pixels_cached: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentBackgroundRunInteriorFillScratch<R> {
    fill: TraceBackgroundRunInteriorFillScratch<R>,
}

impl<R> Default for TraceCurrentBackgroundRunInteriorFillScratch<R> {
    fn default() -> Self {
        Self {
            fill: TraceBackgroundRunInteriorFillScratch::default(),
        }
    }
}

pub struct TraceCurrentBackgroundRunInteriorFiller {
    config: TraceCurrentBackgroundRunInteriorFillConfig,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskBackgroundInteriorFillArgs<'a, R> {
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
    pub exterior_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
}

pub type TraceCurrentByteMaskBackgroundInteriorFillConfig =
    TraceCurrentBackgroundRunInteriorFillConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskBackgroundInteriorFillReport {
    pub run_count: usize,
    pub fill: TraceBackgroundRunInteriorFillReport,
    pub mask_ready: bool,
    pub mask_pixels_cached: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskBackgroundInteriorFillScratch<R> {
    run_publish: TraceCurrentByteMaskRunPublishScratch<R>,
    fill: TraceCurrentBackgroundRunInteriorFillScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskBackgroundInteriorFillScratch<R> {
    fn default() -> Self {
        Self {
            run_publish: TraceCurrentByteMaskRunPublishScratch::default(),
            fill: TraceCurrentBackgroundRunInteriorFillScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskBackgroundInteriorFiller {
    config: TraceCurrentByteMaskBackgroundInteriorFillConfig,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskBorderBackgroundInteriorFillArgs<'a, R, RowRun> {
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
    pub border_active: &'a mut Vec<u8>,
    pub active_labels: &'a mut Vec<u8>,
}

pub type TraceCurrentByteMaskBorderBackgroundInteriorFillConfig =
    TraceCurrentBackgroundRunInteriorFillConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskBorderBackgroundInteriorFillReport {
    pub background_labels: usize,
    pub border_components: usize,
    pub fill: TraceBackgroundRunInteriorFillReport,
    pub mask_ready: bool,
    pub mask_pixels_cached: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskBorderBackgroundInteriorFillScratch<R> {
    components: TraceCurrentByteMaskRunComponentsPublishScratch<R>,
    border_touch: TraceComponentRunBorderTouchMarkScratch,
    fill: TraceCurrentBackgroundRunInteriorFillScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskBorderBackgroundInteriorFillScratch<R> {
    fn default() -> Self {
        Self {
            components: TraceCurrentByteMaskRunComponentsPublishScratch::default(),
            border_touch: TraceComponentRunBorderTouchMarkScratch::default(),
            fill: TraceCurrentBackgroundRunInteriorFillScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskBorderBackgroundInteriorFiller {
    config: TraceCurrentByteMaskBorderBackgroundInteriorFillConfig,
}

#[derive(Debug)]
pub struct ComponentRunComplementInteriorFillMaskArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub foreground_runs: &'a [ComponentRunSpan],
    pub foreground_row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunComplementInteriorFillMaskConfig {
    pub filter: Option<ComponentRunFilterConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunComplementInteriorFillMaskReport {
    pub background_labels: usize,
    pub background_runs: usize,
    pub external_components: usize,
    pub filled_labels: usize,
    pub filled_runs: usize,
    pub mask_pixels: usize,
    pub kept_components: usize,
    pub kept_runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunComplementInteriorFillMaskScratch {
    pub complement: ComponentRunComplementLabelScratch,
    pub external_labels: Vec<u8>,
    pub fill_mask: ComponentRunInteriorFillMaskScratch,
}

pub struct ComponentRunComplementInteriorFillMaskBuilder {
    config: ComponentRunComplementInteriorFillMaskConfig,
}

#[derive(Debug)]
pub struct ComponentRunEntryComplementInteriorFillMaskArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub foreground_runs: &'a [R],
    pub foreground_row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryComplementInteriorFillMaskPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub foreground_runs: &'a [R],
    pub foreground_row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub background_runs: &'a mut Vec<R>,
    pub background_row_offsets: &'a mut Vec<usize>,
    pub background_parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<R>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

#[derive(Debug)]
pub struct TraceForegroundRunInteriorFillPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub foreground_runs: &'a [R],
    pub foreground_row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub background_runs: &'a mut Vec<R>,
    pub background_row_offsets: &'a mut Vec<usize>,
    pub background_parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<R>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

pub type ComponentRunEntryComplementInteriorFillMaskConfig =
    ComponentRunComplementInteriorFillMaskConfig;
pub type ComponentRunEntryComplementInteriorFillMaskReport =
    ComponentRunComplementInteriorFillMaskReport;
pub type ComponentRunEntryComplementInteriorFillMaskPublishConfig =
    ComponentRunComplementInteriorFillMaskConfig;
pub type ComponentRunEntryComplementInteriorFillMaskPublishReport =
    ComponentRunComplementInteriorFillMaskReport;
pub type TraceForegroundRunInteriorFillConfig = ComponentRunComplementInteriorFillMaskConfig;
pub type TraceForegroundRunInteriorFillReport = ComponentRunComplementInteriorFillMaskReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryComplementInteriorFillMaskScratch<R> {
    pub complement: ComponentRunEntryComplementLabelScratch<R>,
    pub external_labels: Vec<u8>,
    pub fill_mask: ComponentRunEntryInteriorFillMaskScratch<R>,
    span_runs: Vec<ComponentRunSpan>,
    span: ComponentRunComplementInteriorFillMaskScratch,
}

impl<R> Default for ComponentRunEntryComplementInteriorFillMaskScratch<R> {
    fn default() -> Self {
        Self {
            complement: ComponentRunEntryComplementLabelScratch::default(),
            external_labels: Vec::new(),
            fill_mask: ComponentRunEntryInteriorFillMaskScratch::default(),
            span_runs: Vec::new(),
            span: ComponentRunComplementInteriorFillMaskScratch::default(),
        }
    }
}

pub struct ComponentRunEntryComplementInteriorFillMaskBuilder {
    config: ComponentRunEntryComplementInteriorFillMaskConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryComplementInteriorFillMaskPublishScratch<R> {
    fill: ComponentRunEntryComplementInteriorFillMaskScratch<R>,
}

impl<R> Default for ComponentRunEntryComplementInteriorFillMaskPublishScratch<R> {
    fn default() -> Self {
        Self {
            fill: ComponentRunEntryComplementInteriorFillMaskScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunInteriorFillScratch<R> {
    fill: ComponentRunEntryComplementInteriorFillMaskScratch<R>,
}

impl<R> Default for TraceForegroundRunInteriorFillScratch<R> {
    fn default() -> Self {
        Self {
            fill: ComponentRunEntryComplementInteriorFillMaskScratch::default(),
        }
    }
}

pub struct ComponentRunEntryComplementInteriorFillMaskPublisher {
    config: ComponentRunEntryComplementInteriorFillMaskPublishConfig,
}

pub struct TraceForegroundRunInteriorFillPublisher {
    config: TraceForegroundRunInteriorFillConfig,
}

#[derive(Debug)]
pub struct TraceCurrentForegroundRunInteriorFillArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
    pub parent: &'a mut Vec<usize>,
    pub external_labels: &'a mut Vec<u8>,
    pub filled_runs: &'a mut Vec<R>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub active_labels: &'a mut Vec<u8>,
}

pub type TraceCurrentForegroundRunInteriorFillConfig = TraceForegroundRunInteriorFillConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceCurrentForegroundRunInteriorFillReport {
    pub fill: TraceForegroundRunInteriorFillReport,
    pub mask_ready: bool,
    pub mask_pixels_cached: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentForegroundRunInteriorFillScratch<R> {
    fill: TraceForegroundRunInteriorFillScratch<R>,
}

impl<R> Default for TraceCurrentForegroundRunInteriorFillScratch<R> {
    fn default() -> Self {
        Self {
            fill: TraceForegroundRunInteriorFillScratch::default(),
        }
    }
}

pub struct TraceCurrentForegroundRunInteriorFiller {
    config: TraceCurrentForegroundRunInteriorFillConfig,
}

impl ComponentRunComplementLabeler {
    pub fn new(config: ComponentRunComplementLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunComplementLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunComplementLabelArgs<'_>,
        scratch: &mut ComponentRunComplementLabelScratch,
    ) -> EidosResult<ComponentRunComplementLabelReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run complement dimensions exceed run coordinates",
            });
        }
        if args.foreground_row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run complement row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row_start = args.foreground_row_offsets[y].min(args.foreground_runs.len());
            let row_end = args.foreground_row_offsets[y + 1].min(args.foreground_runs.len());
            if row_start > row_end {
                continue;
            }

            let mut x = 0usize;
            for run in args.foreground_runs[row_start..row_end].iter().copied() {
                let x0 = (run.start_x as usize).min(args.width);
                let x1 = (run.end_x as usize).min(args.width);
                if x < x0 {
                    push_unlabeled_run(&mut scratch.runs, y, x, x0);
                }
                x = x.max(x1);
            }
            if x < args.width {
                push_unlabeled_run(&mut scratch.runs, y, x, args.width);
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        let report = ComponentRunLabeler::default().apply(
            ComponentRunLabelArgs {
                runs: scratch.runs.as_slice(),
                row_offsets: scratch.row_offsets.as_slice(),
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        Ok(ComponentRunComplementLabelReport {
            label_count: report.label_count,
            run_count: report.run_count,
        })
    }
}

impl Default for ComponentRunComplementLabeler {
    fn default() -> Self {
        Self::new(ComponentRunComplementLabelConfig)
    }
}

impl ComponentRunInteriorFillLabeler {
    pub fn new(config: ComponentRunInteriorFillLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunInteriorFillLabelConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunInteriorFillLabelArgs<'_>,
        scratch: &mut ComponentRunInteriorFillLabelScratch,
    ) -> EidosResult<ComponentRunInteriorFillLabelReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run interior fill dimensions exceed run coordinates",
            });
        }
        if args.background_row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run interior fill row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row_start = args.background_row_offsets[y].min(args.background_runs.len());
            let row_end = args.background_row_offsets[y + 1].min(args.background_runs.len());
            if row_start > row_end {
                continue;
            }

            let mut x = 0usize;
            for (offset, run) in args.background_runs[row_start..row_end]
                .iter()
                .copied()
                .enumerate()
            {
                let label = if self.config.external_labels_by_run_index {
                    row_start + offset
                } else {
                    run.label as usize
                };
                if args.external_labels.get(label).copied().unwrap_or(0) == 0 {
                    continue;
                }
                let x0 = (run.start_x as usize).min(args.width);
                let x1 = (run.end_x as usize).min(args.width);
                if x < x0 {
                    push_unlabeled_run(&mut scratch.runs, y, x, x0);
                }
                x = x.max(x1);
            }
            if x < args.width {
                push_unlabeled_run(&mut scratch.runs, y, x, args.width);
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        let report = ComponentRunLabeler::default().apply(
            ComponentRunLabelArgs {
                runs: scratch.runs.as_slice(),
                row_offsets: scratch.row_offsets.as_slice(),
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        Ok(ComponentRunInteriorFillLabelReport {
            label_count: report.label_count,
            run_count: report.run_count,
        })
    }
}

impl Default for ComponentRunInteriorFillLabeler {
    fn default() -> Self {
        Self::new(ComponentRunInteriorFillLabelConfig::default())
    }
}

impl ComponentRunInteriorFillMaskBuilder {
    pub fn new(config: ComponentRunInteriorFillMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunInteriorFillMaskConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunInteriorFillMaskArgs<'_>,
        scratch: &mut ComponentRunInteriorFillMaskScratch,
    ) -> EidosResult<ComponentRunInteriorFillMaskReport> {
        let exterior_report = if args.external_labels.is_some() {
            scratch.exterior.active.clear();
            ComponentRunExteriorMarkReport::default()
        } else {
            ComponentRunExteriorMarker::default().apply(
                ComponentRunExteriorMarkArgs {
                    runs: args.background_runs,
                    row_offsets: args.background_row_offsets,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.exterior,
            )?
        };
        let external_labels = args
            .external_labels
            .unwrap_or(scratch.exterior.active.as_slice());
        let external_labels_by_run_index =
            args.external_labels.is_none() || self.config.external_labels_by_run_index;

        let fill_report =
            ComponentRunInteriorFillLabeler::new(ComponentRunInteriorFillLabelConfig {
                external_labels_by_run_index,
            })
            .apply(
                ComponentRunInteriorFillLabelArgs {
                    background_runs: args.background_runs,
                    background_row_offsets: args.background_row_offsets,
                    external_labels,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.fill,
            )?;

        let label_scratch = &scratch.fill.label;
        let (mask_pixels, kept_components, kept_runs) = if let Some(filter) = self.config.filter {
            let report = ComponentRunFilterMaterializer::default().apply_configured_filter(
                ComponentRunFilterMaterializeArgs {
                    mask: args.mask,
                    runs: label_scratch.runs.as_slice(),
                    component_x0: label_scratch.x0.as_slice(),
                    component_y0: label_scratch.y0.as_slice(),
                    component_x1: label_scratch.x1.as_slice(),
                    component_y1: label_scratch.y1.as_slice(),
                    component_pixels: &label_scratch.pixels[..fill_report.label_count],
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.filter_materialize,
                filter,
            )?;
            (report.mask_pixels, report.kept_components, report.kept_runs)
        } else {
            let report = ComponentRunByteMaskMaterializer::default().apply(
                ComponentRunByteMaskMaterializeArgs {
                    mask: args.mask,
                    runs: label_scratch.runs.as_slice(),
                    width: args.width,
                    height: args.height,
                    active_labels: None,
                },
                &mut scratch.materialize,
            )?;
            (
                report.mask_pixels,
                fill_report.label_count,
                report.run_count,
            )
        };

        Ok(ComponentRunInteriorFillMaskReport {
            external_runs: exterior_report.external_runs,
            label_count: fill_report.label_count,
            run_count: fill_report.run_count,
            mask_pixels,
            kept_components,
            kept_runs,
        })
    }
}

impl Default for ComponentRunInteriorFillMaskBuilder {
    fn default() -> Self {
        Self::new(ComponentRunInteriorFillMaskConfig::default())
    }
}

impl ComponentRunEntryInteriorFillMaskBuilder {
    pub fn new(config: ComponentRunEntryInteriorFillMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryInteriorFillMaskConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryInteriorFillMaskArgs<'_, R>,
        scratch: &mut ComponentRunEntryInteriorFillMaskScratch<R>,
    ) -> EidosResult<ComponentRunEntryInteriorFillMaskReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        scratch.span_runs.clear();
        scratch.span_runs.extend(
            args.background_runs
                .iter()
                .copied()
                .map(ComponentRunSpanEntry::to_component_run_span),
        );

        let report = ComponentRunInteriorFillMaskBuilder::new(self.config).apply(
            ComponentRunInteriorFillMaskArgs {
                mask: args.mask,
                background_runs: scratch.span_runs.as_slice(),
                background_row_offsets: args.background_row_offsets,
                external_labels: args.external_labels,
                width: args.width,
                height: args.height,
            },
            &mut scratch.span,
        )?;

        scratch.exterior = scratch.span.exterior.clone();
        copy_entry_interior_fill_label(&scratch.span.fill, &mut scratch.fill);
        scratch.materialize = scratch.span.materialize.clone();
        copy_entry_filter_materialize(
            &scratch.span.filter_materialize,
            &mut scratch.filter_materialize,
        );

        Ok(report)
    }
}

impl Default for ComponentRunEntryInteriorFillMaskBuilder {
    fn default() -> Self {
        Self::new(ComponentRunEntryInteriorFillMaskConfig::default())
    }
}

impl ComponentRunEntryInteriorFillMaskPublisher {
    pub fn new(config: ComponentRunEntryInteriorFillMaskPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryInteriorFillMaskPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryInteriorFillMaskPublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryInteriorFillMaskPublishScratch<R>,
    ) -> EidosResult<ComponentRunEntryInteriorFillMaskPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let filter_enabled = self.config.filter.is_some();
        let report = ComponentRunEntryInteriorFillMaskBuilder::new(self.config).apply(
            ComponentRunEntryInteriorFillMaskArgs {
                mask: args.mask,
                background_runs: args.background_runs,
                background_row_offsets: args.background_row_offsets,
                external_labels: args.external_labels,
                width: args.width,
                height: args.height,
            },
            &mut scratch.fill,
        )?;

        if let Some(exterior_active) = args.exterior_active {
            exterior_active.clear();
            exterior_active.extend_from_slice(&scratch.fill.exterior.active);
        }

        let label_scratch = &scratch.fill.fill.label;
        args.parent.clear();
        args.parent.extend_from_slice(&label_scratch.parent);
        args.x0.clear();
        args.x0.extend_from_slice(&label_scratch.x0);
        args.y0.clear();
        args.y0.extend_from_slice(&label_scratch.y0);
        args.x1.clear();
        args.x1.extend_from_slice(&label_scratch.x1);
        args.y1.clear();
        args.y1.extend_from_slice(&label_scratch.y1);
        args.pixels.clear();
        args.pixels.extend_from_slice(&label_scratch.pixels);

        args.active_labels.clear();
        args.filled_runs.clear();
        if filter_enabled {
            args.active_labels
                .extend_from_slice(scratch.fill.filter_materialize.active_labels.as_slice());
            args.filled_runs
                .extend(scratch.fill.filter_materialize.kept_runs.iter().copied());
        } else {
            args.active_labels.resize(report.label_count, 1);
            args.filled_runs.extend(label_scratch.runs.iter().copied());
        }

        Ok(report)
    }
}

impl Default for ComponentRunEntryInteriorFillMaskPublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryInteriorFillMaskPublishConfig::default())
    }
}

impl TraceBackgroundRunInteriorFillPublisher {
    pub fn new(config: TraceBackgroundRunInteriorFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceBackgroundRunInteriorFillConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceBackgroundRunInteriorFillPublishArgs<'_, R>,
        scratch: &mut TraceBackgroundRunInteriorFillScratch<R>,
    ) -> EidosResult<TraceBackgroundRunInteriorFillReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        ComponentRunEntryInteriorFillMaskPublisher::new(self.config).apply(
            ComponentRunEntryInteriorFillMaskPublishArgs {
                mask: args.mask,
                background_runs: args.background_runs,
                background_row_offsets: args.background_row_offsets,
                external_labels: args.external_labels,
                width: args.width,
                height: args.height,
                exterior_active: args.exterior_active,
                filled_runs: args.filled_runs,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                active_labels: args.active_labels,
            },
            &mut scratch.fill,
        )
    }
}

impl Default for TraceBackgroundRunInteriorFillPublisher {
    fn default() -> Self {
        Self::new(TraceBackgroundRunInteriorFillConfig::default())
    }
}

impl TraceCurrentBackgroundRunInteriorFiller {
    pub fn new(config: TraceCurrentBackgroundRunInteriorFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentBackgroundRunInteriorFillConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceCurrentBackgroundRunInteriorFillArgs<'_, R>,
        scratch: &mut TraceCurrentBackgroundRunInteriorFillScratch<R>,
    ) -> EidosResult<TraceCurrentBackgroundRunInteriorFillReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let fill = TraceBackgroundRunInteriorFillPublisher::new(self.config).apply(
            TraceBackgroundRunInteriorFillPublishArgs {
                mask: args.mask,
                background_runs: args.runs,
                background_row_offsets: args.row_offsets,
                external_labels: args.external_labels,
                width: args.width,
                height: args.height,
                exterior_active: args.exterior_active,
                filled_runs: args.filled_runs,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                active_labels: args.active_labels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceCurrentBackgroundRunInteriorFillReport {
            fill,
            mask_ready: true,
            mask_pixels_cached: fill.mask_pixels,
        })
    }
}

impl Default for TraceCurrentBackgroundRunInteriorFiller {
    fn default() -> Self {
        Self::new(TraceCurrentBackgroundRunInteriorFillConfig::default())
    }
}

impl TraceCurrentByteMaskBackgroundInteriorFiller {
    pub fn new(config: TraceCurrentByteMaskBackgroundInteriorFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskBackgroundInteriorFillConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceCurrentByteMaskBackgroundInteriorFillArgs<'_, R>,
        scratch: &mut TraceCurrentByteMaskBackgroundInteriorFillScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskBackgroundInteriorFillReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let run_report = TraceCurrentByteMaskRunPublisher.apply(
            TraceCurrentByteMaskRunPublishArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                foreground_is_nonzero: false,
                runs: args.runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.run_publish,
        )?;

        let fill = TraceCurrentBackgroundRunInteriorFiller::new(self.config).apply(
            TraceCurrentBackgroundRunInteriorFillArgs {
                mask: args.mask,
                runs: args.runs.as_slice(),
                row_offsets: args.row_offsets.as_slice(),
                external_labels: None,
                width: args.width,
                height: args.height,
                exterior_active: Some(args.exterior_active),
                filled_runs: args.filled_runs,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                active_labels: args.active_labels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceCurrentByteMaskBackgroundInteriorFillReport {
            run_count: run_report.run_count,
            fill: fill.fill,
            mask_ready: fill.mask_ready,
            mask_pixels_cached: fill.mask_pixels_cached,
        })
    }
}

impl Default for TraceCurrentByteMaskBackgroundInteriorFiller {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskBackgroundInteriorFillConfig::default())
    }
}

impl TraceCurrentByteMaskBorderBackgroundInteriorFiller {
    pub fn new(config: TraceCurrentByteMaskBorderBackgroundInteriorFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskBorderBackgroundInteriorFillConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentByteMaskBorderBackgroundInteriorFillArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentByteMaskBorderBackgroundInteriorFillScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskBorderBackgroundInteriorFillReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + ComponentRunSpanMutEntry,
    {
        let labels = TraceCurrentByteMaskRunComponentsPublisher::new(
            TraceCurrentByteMaskRunComponentsPublishConfig {
                foreground_is_nonzero: false,
            },
        )
        .apply(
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
            &mut scratch.components,
        )?
        .label_count;

        args.border_active.resize(labels, 0);
        args.border_active[..labels].fill(0);
        let border_report = TraceComponentRunBorderTouchMarker::default().mark(
            TraceComponentRunBorderTouchMarkArgs {
                runs: args.runs.as_mut_slice(),
                parent: args.parent.as_mut_slice(),
                active: args.border_active.as_mut_slice(),
                width: args.width,
                height: args.height,
            },
            &mut scratch.border_touch,
        )?;

        let fill = TraceCurrentBackgroundRunInteriorFiller::new(self.config).apply(
            TraceCurrentBackgroundRunInteriorFillArgs {
                mask: args.mask,
                runs: args.runs.as_slice(),
                row_offsets: args.row_offsets.as_slice(),
                external_labels: Some(args.border_active.as_slice()),
                width: args.width,
                height: args.height,
                exterior_active: None,
                filled_runs: args.filled_runs,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                active_labels: args.active_labels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceCurrentByteMaskBorderBackgroundInteriorFillReport {
            background_labels: labels,
            border_components: border_report.touched_label_count,
            fill: fill.fill,
            mask_ready: fill.mask_ready,
            mask_pixels_cached: fill.mask_pixels_cached,
        })
    }
}

impl Default for TraceCurrentByteMaskBorderBackgroundInteriorFiller {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskBorderBackgroundInteriorFillConfig::default())
    }
}

impl ComponentRunComplementInteriorFillMaskBuilder {
    pub fn new(config: ComponentRunComplementInteriorFillMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunComplementInteriorFillMaskConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunComplementInteriorFillMaskArgs<'_>,
        scratch: &mut ComponentRunComplementInteriorFillMaskScratch,
    ) -> EidosResult<ComponentRunComplementInteriorFillMaskReport> {
        let complement_report = ComponentRunComplementLabeler::default().apply(
            ComponentRunComplementLabelArgs {
                foreground_runs: args.foreground_runs,
                foreground_row_offsets: args.foreground_row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.complement,
        )?;

        scratch
            .external_labels
            .resize(complement_report.label_count, 0);
        scratch.external_labels[..complement_report.label_count].fill(0);
        for run in scratch.complement.label.runs.iter().copied() {
            let root = component_label_find_readonly(
                scratch.complement.label.parent.as_slice(),
                run.label as usize,
            );
            if run.y == 0
                || run.y as usize + 1 == args.height
                || run.start_x == 0
                || run.end_x as usize == args.width
            {
                scratch.external_labels[root] = 1;
            }
        }
        let external_components = scratch
            .external_labels
            .iter()
            .take(complement_report.label_count)
            .map(|value| usize::from(*value != 0))
            .sum();

        let fill_report =
            ComponentRunInteriorFillMaskBuilder::new(ComponentRunInteriorFillMaskConfig {
                filter: self.config.filter,
                external_labels_by_run_index: false,
            })
            .apply(
                ComponentRunInteriorFillMaskArgs {
                    mask: args.mask,
                    background_runs: scratch.complement.label.runs.as_slice(),
                    background_row_offsets: scratch.complement.label.row_offsets.as_slice(),
                    external_labels: Some(
                        &scratch.external_labels[..complement_report.label_count],
                    ),
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.fill_mask,
            )?;

        Ok(ComponentRunComplementInteriorFillMaskReport {
            background_labels: complement_report.label_count,
            background_runs: complement_report.run_count,
            external_components,
            filled_labels: fill_report.label_count,
            filled_runs: fill_report.run_count,
            mask_pixels: fill_report.mask_pixels,
            kept_components: fill_report.kept_components,
            kept_runs: fill_report.kept_runs,
        })
    }
}

impl Default for ComponentRunComplementInteriorFillMaskBuilder {
    fn default() -> Self {
        Self::new(ComponentRunComplementInteriorFillMaskConfig::default())
    }
}

impl ComponentRunEntryComplementInteriorFillMaskBuilder {
    pub fn new(config: ComponentRunEntryComplementInteriorFillMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryComplementInteriorFillMaskConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryComplementInteriorFillMaskArgs<'_, R>,
        scratch: &mut ComponentRunEntryComplementInteriorFillMaskScratch<R>,
    ) -> EidosResult<ComponentRunEntryComplementInteriorFillMaskReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        scratch.span_runs.clear();
        scratch.span_runs.extend(
            args.foreground_runs
                .iter()
                .copied()
                .map(ComponentRunSpanEntry::to_component_run_span),
        );

        let report = ComponentRunComplementInteriorFillMaskBuilder::new(self.config).apply(
            ComponentRunComplementInteriorFillMaskArgs {
                mask: args.mask,
                foreground_runs: scratch.span_runs.as_slice(),
                foreground_row_offsets: args.foreground_row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.span,
        )?;

        copy_entry_complement_label(&scratch.span.complement, &mut scratch.complement);
        scratch.external_labels.clear();
        scratch
            .external_labels
            .extend_from_slice(&scratch.span.external_labels);
        copy_entry_interior_fill_mask(&scratch.span.fill_mask, &mut scratch.fill_mask);

        Ok(report)
    }
}

impl Default for ComponentRunEntryComplementInteriorFillMaskBuilder {
    fn default() -> Self {
        Self::new(ComponentRunEntryComplementInteriorFillMaskConfig::default())
    }
}

impl ComponentRunEntryComplementInteriorFillMaskPublisher {
    pub fn new(config: ComponentRunEntryComplementInteriorFillMaskPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryComplementInteriorFillMaskPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryComplementInteriorFillMaskPublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryComplementInteriorFillMaskPublishScratch<R>,
    ) -> EidosResult<ComponentRunEntryComplementInteriorFillMaskPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let filter_enabled = self.config.filter.is_some();
        let report = ComponentRunEntryComplementInteriorFillMaskBuilder::new(self.config).apply(
            ComponentRunEntryComplementInteriorFillMaskArgs {
                mask: args.mask,
                foreground_runs: args.foreground_runs,
                foreground_row_offsets: args.foreground_row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.fill,
        )?;

        let background = &scratch.fill.complement.label;
        args.background_runs.clear();
        args.background_runs.extend(background.runs.iter().copied());
        args.background_row_offsets.clear();
        args.background_row_offsets
            .extend_from_slice(background.row_offsets.as_slice());
        args.background_parent.clear();
        args.background_parent
            .extend_from_slice(background.parent.as_slice());
        args.external_labels.clear();
        args.external_labels
            .extend_from_slice(scratch.fill.external_labels.as_slice());

        let fill = &scratch.fill.fill_mask.fill.label;
        args.x0.clear();
        args.x0.extend_from_slice(fill.x0.as_slice());
        args.y0.clear();
        args.y0.extend_from_slice(fill.y0.as_slice());
        args.x1.clear();
        args.x1.extend_from_slice(fill.x1.as_slice());
        args.y1.clear();
        args.y1.extend_from_slice(fill.y1.as_slice());
        args.pixels.clear();
        args.pixels.extend_from_slice(fill.pixels.as_slice());

        args.active_labels.clear();
        args.filled_runs.clear();
        if filter_enabled {
            args.active_labels.extend_from_slice(
                scratch
                    .fill
                    .fill_mask
                    .filter_materialize
                    .active_labels
                    .as_slice(),
            );
            args.filled_runs.extend(
                scratch
                    .fill
                    .fill_mask
                    .filter_materialize
                    .kept_runs
                    .iter()
                    .copied(),
            );
        } else {
            args.active_labels.resize(report.filled_labels, 1);
            args.filled_runs.extend(fill.runs.iter().copied());
        }

        Ok(report)
    }
}

impl Default for ComponentRunEntryComplementInteriorFillMaskPublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryComplementInteriorFillMaskPublishConfig::default())
    }
}

impl TraceForegroundRunInteriorFillPublisher {
    pub fn new(config: TraceForegroundRunInteriorFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceForegroundRunInteriorFillConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceForegroundRunInteriorFillPublishArgs<'_, R>,
        scratch: &mut TraceForegroundRunInteriorFillScratch<R>,
    ) -> EidosResult<TraceForegroundRunInteriorFillReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let mut publish_scratch = ComponentRunEntryComplementInteriorFillMaskPublishScratch {
            fill: core::mem::take(&mut scratch.fill),
        };
        let report = ComponentRunEntryComplementInteriorFillMaskPublisher::new(self.config).apply(
            ComponentRunEntryComplementInteriorFillMaskPublishArgs {
                mask: args.mask,
                foreground_runs: args.foreground_runs,
                foreground_row_offsets: args.foreground_row_offsets,
                width: args.width,
                height: args.height,
                background_runs: args.background_runs,
                background_row_offsets: args.background_row_offsets,
                background_parent: args.background_parent,
                external_labels: args.external_labels,
                filled_runs: args.filled_runs,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                active_labels: args.active_labels,
            },
            &mut publish_scratch,
        );
        scratch.fill = publish_scratch.fill;
        report
    }
}

impl Default for TraceForegroundRunInteriorFillPublisher {
    fn default() -> Self {
        Self::new(TraceForegroundRunInteriorFillConfig::default())
    }
}

impl TraceCurrentForegroundRunInteriorFiller {
    pub fn new(config: TraceCurrentForegroundRunInteriorFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentForegroundRunInteriorFillConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceCurrentForegroundRunInteriorFillArgs<'_, R>,
        scratch: &mut TraceCurrentForegroundRunInteriorFillScratch<R>,
    ) -> EidosResult<TraceCurrentForegroundRunInteriorFillReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let source_runs = core::mem::take(args.runs);
        let source_row_offsets = core::mem::take(args.row_offsets);
        let fill = TraceForegroundRunInteriorFillPublisher::new(self.config).apply(
            TraceForegroundRunInteriorFillPublishArgs {
                mask: args.mask,
                foreground_runs: source_runs.as_slice(),
                foreground_row_offsets: source_row_offsets.as_slice(),
                width: args.width,
                height: args.height,
                background_runs: args.runs,
                background_row_offsets: args.row_offsets,
                background_parent: args.parent,
                external_labels: args.external_labels,
                filled_runs: args.filled_runs,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                active_labels: args.active_labels,
            },
            &mut scratch.fill,
        )?;

        Ok(TraceCurrentForegroundRunInteriorFillReport {
            fill,
            mask_ready: true,
            mask_pixels_cached: fill.mask_pixels,
        })
    }
}

impl Default for TraceCurrentForegroundRunInteriorFiller {
    fn default() -> Self {
        Self::new(TraceCurrentForegroundRunInteriorFillConfig::default())
    }
}

fn copy_entry_label<R: ComponentRunSpanFromEntry>(
    source: &ComponentRunLabelScratch,
    target: &mut ComponentRunEntryLabelScratch<R>,
) {
    target.parent.clear();
    target.parent.extend_from_slice(&source.parent);
    target.runs.clear();
    target
        .runs
        .extend(source.runs.iter().copied().map(R::from_component_run_span));
    target.row_offsets.clear();
    target.row_offsets.extend_from_slice(&source.row_offsets);
    target.x0.clear();
    target.x0.extend_from_slice(&source.x0);
    target.y0.clear();
    target.y0.extend_from_slice(&source.y0);
    target.x1.clear();
    target.x1.extend_from_slice(&source.x1);
    target.y1.clear();
    target.y1.extend_from_slice(&source.y1);
    target.pixels.clear();
    target.pixels.extend_from_slice(&source.pixels);
}

fn copy_entry_complement_label<R: ComponentRunSpanFromEntry>(
    source: &ComponentRunComplementLabelScratch,
    target: &mut ComponentRunEntryComplementLabelScratch<R>,
) {
    target.runs.clear();
    target
        .runs
        .extend(source.runs.iter().copied().map(R::from_component_run_span));
    target.row_offsets.clear();
    target.row_offsets.extend_from_slice(&source.row_offsets);
    copy_entry_label(&source.label, &mut target.label);
}

fn copy_entry_interior_fill_label<R: ComponentRunSpanFromEntry>(
    source: &ComponentRunInteriorFillLabelScratch,
    target: &mut ComponentRunEntryInteriorFillLabelScratch<R>,
) {
    target.runs.clear();
    target
        .runs
        .extend(source.runs.iter().copied().map(R::from_component_run_span));
    target.row_offsets.clear();
    target.row_offsets.extend_from_slice(&source.row_offsets);
    copy_entry_label(&source.label, &mut target.label);
}

fn copy_entry_filter_materialize<R: ComponentRunSpanFromEntry>(
    source: &ComponentRunFilterMaterializeScratch,
    target: &mut ComponentRunEntryFilterMaterializeScratch<R>,
) {
    target.active_labels.clear();
    target
        .active_labels
        .extend_from_slice(&source.active_labels);
    target.kept_runs.clear();
    target.kept_runs.extend(
        source
            .kept_runs
            .iter()
            .copied()
            .map(R::from_component_run_span),
    );
}

fn copy_entry_interior_fill_mask<R: ComponentRunSpanFromEntry>(
    source: &ComponentRunInteriorFillMaskScratch,
    target: &mut ComponentRunEntryInteriorFillMaskScratch<R>,
) {
    target.exterior = source.exterior.clone();
    copy_entry_interior_fill_label(&source.fill, &mut target.fill);
    target.materialize = source.materialize.clone();
    copy_entry_filter_materialize(&source.filter_materialize, &mut target.filter_materialize);
}

fn push_unlabeled_run(runs: &mut Vec<ComponentRunSpan>, y: usize, x0: usize, x1: usize) {
    if x0 >= x1 {
        return;
    }
    runs.push(ComponentRunSpan {
        y: y as u32,
        start_x: x0 as u32,
        end_x: x1 as u32,
        label: 0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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

    impl ComponentRunSpanMutEntry for ExternalComponentRun {
        fn set_component_label(&mut self, label: usize) {
            self.label = label;
        }
    }

    #[test]
    fn builds_and_labels_complement_runs() {
        let foreground_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 3,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 4,
                end_x: 5,
                label: 0,
            },
        ];
        let foreground_row_offsets = vec![0, 1, 3];
        let mut scratch = ComponentRunComplementLabelScratch::default();

        let report = ComponentRunComplementLabeler::default()
            .apply(
                ComponentRunComplementLabelArgs {
                    foreground_runs: &foreground_runs,
                    foreground_row_offsets: &foreground_row_offsets,
                    width: 5,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(scratch.label.row_offsets, vec![0, 2, 3]);
        assert_eq!(
            scratch
                .label
                .runs
                .iter()
                .map(|run| (run.y, run.start_x, run.end_x))
                .collect::<Vec<_>>(),
            vec![(0, 0, 1), (0, 3, 5), (1, 2, 4)]
        );
        assert_eq!(
            scratch.label.parent[scratch.label.runs[0].label as usize],
            0
        );
        assert_eq!(
            scratch.label.parent[scratch.label.runs[1].label as usize],
            1
        );
        assert_eq!(
            scratch.label.parent[scratch.label.runs[2].label as usize],
            1
        );
    }

    #[test]
    fn builds_and_labels_interior_fill_runs_from_external_background() {
        let background_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 4,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 5,
                label: 1,
            },
        ];
        let background_row_offsets = vec![0, 2, 4];
        let external_labels = vec![1, 0];
        let mut scratch = ComponentRunInteriorFillLabelScratch::default();

        let report = ComponentRunInteriorFillLabeler::default()
            .apply(
                ComponentRunInteriorFillLabelArgs {
                    background_runs: &background_runs,
                    background_row_offsets: &background_row_offsets,
                    external_labels: &external_labels,
                    width: 5,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 2);
        assert_eq!(
            scratch
                .label
                .runs
                .iter()
                .map(|run| (run.y, run.start_x, run.end_x))
                .collect::<Vec<_>>(),
            vec![(0, 1, 4), (1, 2, 5)]
        );
        assert_eq!(
            scratch.label.parent[scratch.label.runs[1].label as usize],
            0
        );
    }

    #[test]
    fn builds_interior_fill_runs_from_external_background_run_indices() {
        let background_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 1,
                label: 7,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 4,
                end_x: 5,
                label: 7,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 2,
                label: 8,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 5,
                label: 8,
            },
        ];
        let background_row_offsets = vec![0, 2, 4];
        let external_labels = vec![1, 0, 1, 0];
        let mut scratch = ComponentRunInteriorFillLabelScratch::default();

        let report = ComponentRunInteriorFillLabeler::new(ComponentRunInteriorFillLabelConfig {
            external_labels_by_run_index: true,
        })
        .apply(
            ComponentRunInteriorFillLabelArgs {
                background_runs: &background_runs,
                background_row_offsets: &background_row_offsets,
                external_labels: &external_labels,
                width: 5,
                height: 2,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.run_count, 2);
        assert_eq!(
            scratch
                .label
                .runs
                .iter()
                .map(|run| (run.y, run.start_x, run.end_x))
                .collect::<Vec<_>>(),
            vec![(0, 1, 5), (1, 2, 5)]
        );
    }

    #[test]
    fn fills_mask_interior_from_exterior_background_runs() {
        let background_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 5,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 2,
                end_x: 4,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 5,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 5,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 4,
                start_x: 0,
                end_x: 6,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 3, 6, 8, 9];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunInteriorFillMaskScratch::default();

        let report = ComponentRunInteriorFillMaskBuilder::default()
            .apply(
                ComponentRunInteriorFillMaskArgs {
                    mask: &mut mask,
                    background_runs: &background_runs,
                    background_row_offsets: &background_row_offsets,
                    external_labels: None,
                    width: 6,
                    height: 5,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.external_runs, 8);
        assert_eq!(report.mask_pixels, 12);
        assert_eq!(
            mask,
            vec![
                0, 0, 0, 0, 0, 0, //
                0, 255, 255, 255, 255, 0, //
                0, 255, 255, 255, 255, 0, //
                0, 255, 255, 255, 255, 0, //
                0, 0, 0, 0, 0, 0,
            ]
        );
    }

    #[test]
    fn fills_entry_mask_interior_from_exterior_background_runs() {
        let background_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 2,
                x1: 4,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 4,
                x0: 0,
                x1: 6,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 3, 6, 8, 9];
        let mut mask = Vec::new();
        let mut scratch =
            ComponentRunEntryInteriorFillMaskScratch::<ExternalComponentRun>::default();

        let report = ComponentRunEntryInteriorFillMaskBuilder::default()
            .apply(
                ComponentRunEntryInteriorFillMaskArgs {
                    mask: &mut mask,
                    background_runs: &background_runs,
                    background_row_offsets: &background_row_offsets,
                    external_labels: None,
                    width: 6,
                    height: 5,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.external_runs, 8);
        assert_eq!(report.mask_pixels, 12);
        assert_eq!(
            scratch
                .fill
                .label
                .runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 5), (2, 1, 5), (3, 1, 5)]
        );
        assert_eq!(
            mask,
            vec![
                0, 0, 0, 0, 0, 0, //
                0, 255, 255, 255, 255, 0, //
                0, 255, 255, 255, 255, 0, //
                0, 255, 255, 255, 255, 0, //
                0, 0, 0, 0, 0, 0,
            ]
        );
    }

    #[test]
    fn publishes_entry_mask_interior_fill_outputs_into_destination_buffers() {
        let background_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 2,
                x1: 4,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 4,
                x0: 0,
                x1: 6,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 3, 6, 8, 9];
        let mut mask = Vec::new();
        let mut exterior_active = vec![9];
        let mut filled_runs = vec![ExternalComponentRun {
            y: 99,
            x0: 1,
            x1: 2,
            label: 3,
        }];
        let mut parent = vec![9];
        let mut x0 = vec![9];
        let mut y0 = vec![9];
        let mut x1 = vec![9];
        let mut y1 = vec![9];
        let mut pixels = vec![9];
        let mut active_labels = vec![9];
        let mut scratch = ComponentRunEntryInteriorFillMaskPublishScratch::default();

        let report = ComponentRunEntryInteriorFillMaskPublisher::default()
            .apply(
                ComponentRunEntryInteriorFillMaskPublishArgs {
                    mask: &mut mask,
                    background_runs: &background_runs,
                    background_row_offsets: &background_row_offsets,
                    external_labels: None,
                    width: 6,
                    height: 5,
                    exterior_active: Some(&mut exterior_active),
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    active_labels: &mut active_labels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.external_runs, 8);
        assert_eq!(report.mask_pixels, 12);
        assert_eq!(active_labels, vec![1; report.label_count]);
        assert_eq!(
            filled_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 5), (2, 1, 5), (3, 1, 5)]
        );
        assert_eq!(parent.len(), report.label_count);
        assert_eq!(x0, vec![1; report.label_count]);
        assert_eq!(x1, vec![5; report.label_count]);
        assert_eq!(y0.len(), report.label_count);
        assert_eq!(y1.len(), report.label_count);
        assert_eq!(pixels.iter().sum::<usize>(), 12);
        assert!(exterior_active.iter().any(|&active| active != 0));
    }

    #[test]
    fn trace_background_run_interior_fill_publishes_destination_buffers() {
        let background_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 2,
                x1: 4,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 4,
                x0: 0,
                x1: 6,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 3, 6, 8, 9];
        let mut mask = Vec::new();
        let mut exterior_active = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut scratch = TraceBackgroundRunInteriorFillScratch::default();

        let report = TraceBackgroundRunInteriorFillPublisher::default()
            .apply(
                TraceBackgroundRunInteriorFillPublishArgs {
                    mask: &mut mask,
                    background_runs: &background_runs,
                    background_row_offsets: &background_row_offsets,
                    external_labels: None,
                    width: 6,
                    height: 5,
                    exterior_active: Some(&mut exterior_active),
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    active_labels: &mut active_labels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.external_runs, 8);
        assert_eq!(report.mask_pixels, 12);
        assert_eq!(active_labels, vec![1; report.label_count]);
        assert_eq!(
            filled_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 5), (2, 1, 5), (3, 1, 5)]
        );
        assert_eq!(parent.len(), report.label_count);
        assert_eq!(x0, vec![1; report.label_count]);
        assert_eq!(x1, vec![5; report.label_count]);
        assert!(exterior_active.iter().any(|&active| active != 0));
    }

    #[test]
    fn publishes_filtered_entry_mask_interior_fill_outputs() {
        let background_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 7,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 3,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 6,
                x1: 7,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 3,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 6,
                x1: 7,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 7,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 4, 7, 8];
        let mut mask = Vec::new();
        let mut exterior_active = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut scratch = ComponentRunEntryInteriorFillMaskPublishScratch::default();

        let report = ComponentRunEntryInteriorFillMaskPublisher::new(
            ComponentRunEntryInteriorFillMaskPublishConfig {
                filter: Some(ComponentRunFilterConfig::MinArea(
                    crate::ComponentRunMinAreaFilterConfig { min_area: 2 },
                )),
                external_labels_by_run_index: false,
            },
        )
        .apply(
            ComponentRunEntryInteriorFillMaskPublishArgs {
                mask: &mut mask,
                background_runs: &background_runs,
                background_row_offsets: &background_row_offsets,
                external_labels: None,
                width: 7,
                height: 4,
                exterior_active: Some(&mut exterior_active),
                filled_runs: &mut filled_runs,
                parent: &mut parent,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.label_count, 4);
        assert_eq!(report.kept_components, 2);
        assert_eq!(report.mask_pixels, 3);
        assert_eq!(active_labels.iter().filter(|&&label| label != 0).count(), 2);
        assert_eq!(filled_runs.len(), report.kept_runs);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 3);
    }

    #[test]
    fn filters_filled_mask_components_by_min_area() {
        let background_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 7,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 3,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 6,
                end_x: 7,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 3,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 6,
                end_x: 7,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 0,
                end_x: 7,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 4, 7, 8];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunInteriorFillMaskScratch::default();

        let report = ComponentRunInteriorFillMaskBuilder::new(ComponentRunInteriorFillMaskConfig {
            filter: Some(ComponentRunFilterConfig::MinArea(
                crate::ComponentRunMinAreaFilterConfig { min_area: 2 },
            )),
            external_labels_by_run_index: false,
        })
        .apply(
            ComponentRunInteriorFillMaskArgs {
                mask: &mut mask,
                background_runs: &background_runs,
                background_row_offsets: &background_row_offsets,
                external_labels: None,
                width: 7,
                height: 4,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.label_count, 4);
        assert_eq!(report.kept_components, 2);
        assert_eq!(report.mask_pixels, 3);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 3);
    }

    #[test]
    fn fills_mask_interior_from_supplied_external_component_labels() {
        let background_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 4,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 1,
                end_x: 4,
                label: 1,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 0,
                end_x: 5,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 3, 4, 5];
        let external_labels = vec![1, 0];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunInteriorFillMaskScratch::default();

        let report = ComponentRunInteriorFillMaskBuilder::new(ComponentRunInteriorFillMaskConfig {
            filter: None,
            external_labels_by_run_index: false,
        })
        .apply(
            ComponentRunInteriorFillMaskArgs {
                mask: &mut mask,
                background_runs: &background_runs,
                background_row_offsets: &background_row_offsets,
                external_labels: Some(&external_labels),
                width: 5,
                height: 4,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.external_runs, 0);
        assert_eq!(report.mask_pixels, 8);
        assert_eq!(
            mask,
            vec![
                0, 0, 0, 0, 0, //
                0, 255, 255, 255, 0, //
                255, 255, 255, 255, 255, //
                0, 0, 0, 0, 0,
            ]
        );
    }

    #[test]
    fn fills_mask_interior_from_foreground_runs() {
        let foreground_runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 0,
                end_x: 1,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 4,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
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
                y: 3,
                start_x: 0,
                end_x: 5,
                label: 0,
            },
        ];
        let foreground_row_offsets = vec![0, 1, 3, 5, 6];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunComplementInteriorFillMaskScratch::default();

        let report = ComponentRunComplementInteriorFillMaskBuilder::default()
            .apply(
                ComponentRunComplementInteriorFillMaskArgs {
                    mask: &mut mask,
                    foreground_runs: &foreground_runs,
                    foreground_row_offsets: &foreground_row_offsets,
                    width: 5,
                    height: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.background_labels, 2);
        assert_eq!(report.external_components, 0);
        assert_eq!(
            mask.iter().filter(|value| **value != 0).count(),
            report.mask_pixels
        );
        assert!(mask.iter().all(|value| *value == 255));
    }

    #[test]
    fn fills_entry_mask_interior_from_foreground_runs() {
        let foreground_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 5,
                label: 0,
            },
        ];
        let foreground_row_offsets = vec![0, 1, 3, 5, 6];
        let mut mask = Vec::new();
        let mut scratch =
            ComponentRunEntryComplementInteriorFillMaskScratch::<ExternalComponentRun>::default();

        let report = ComponentRunEntryComplementInteriorFillMaskBuilder::default()
            .apply(
                ComponentRunEntryComplementInteriorFillMaskArgs {
                    mask: &mut mask,
                    foreground_runs: &foreground_runs,
                    foreground_row_offsets: &foreground_row_offsets,
                    width: 5,
                    height: 4,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.background_labels, 2);
        assert_eq!(report.external_components, 0);
        assert_eq!(report.mask_pixels, 20);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 20);
        assert_eq!(
            scratch
                .complement
                .label
                .runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 4), (2, 1, 4)]
        );
        assert_eq!(scratch.fill_mask.filter_materialize.kept_runs.len(), 0);
        assert!(mask.iter().all(|value| *value == 255));
    }

    #[test]
    fn publishes_entry_complement_interior_fill_outputs_into_destination_buffers() {
        let foreground_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 5,
                label: 0,
            },
        ];
        let foreground_row_offsets = vec![0, 1, 3, 5, 6];
        let mut mask = Vec::new();
        let mut background_runs = Vec::new();
        let mut background_row_offsets = vec![9];
        let mut background_parent = vec![9];
        let mut external_labels = vec![9];
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut scratch = ComponentRunEntryComplementInteriorFillMaskPublishScratch::default();

        let report = ComponentRunEntryComplementInteriorFillMaskPublisher::new(
            ComponentRunEntryComplementInteriorFillMaskPublishConfig {
                filter: Some(ComponentRunFilterConfig::MinArea(
                    crate::ComponentRunMinAreaFilterConfig { min_area: 1 },
                )),
            },
        )
        .apply(
            ComponentRunEntryComplementInteriorFillMaskPublishArgs {
                mask: &mut mask,
                foreground_runs: &foreground_runs,
                foreground_row_offsets: &foreground_row_offsets,
                width: 5,
                height: 4,
                background_runs: &mut background_runs,
                background_row_offsets: &mut background_row_offsets,
                background_parent: &mut background_parent,
                external_labels: &mut external_labels,
                filled_runs: &mut filled_runs,
                x0: &mut x0,
                y0: &mut y0,
                x1: &mut x1,
                y1: &mut y1,
                pixels: &mut pixels,
                active_labels: &mut active_labels,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.background_labels, 2);
        assert_eq!(report.external_components, 0);
        assert_eq!(report.mask_pixels, 5);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 5);
        assert_eq!(background_row_offsets, vec![0, 0, 1, 2, 2]);
        assert_eq!(
            background_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 4), (2, 1, 4)]
        );
        assert_eq!(background_parent.len(), report.background_labels);
        assert_eq!(external_labels.len(), report.background_labels);
        assert_eq!(filled_runs.len(), report.kept_runs);
        assert_eq!(
            active_labels.iter().filter(|&&label| label != 0).count(),
            report.kept_components
        );
        assert!(!pixels.is_empty());
    }

    #[test]
    fn trace_foreground_interior_fill_publishes_destination_buffers() {
        let foreground_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 5,
                label: 0,
            },
        ];
        let foreground_row_offsets = vec![0, 1, 3, 5, 6];
        let mut mask = Vec::new();
        let mut background_runs = Vec::new();
        let mut background_row_offsets = vec![9];
        let mut background_parent = vec![9];
        let mut external_labels = vec![9];
        let mut filled_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut scratch = TraceForegroundRunInteriorFillScratch::default();

        let report =
            TraceForegroundRunInteriorFillPublisher::new(TraceForegroundRunInteriorFillConfig {
                filter: Some(ComponentRunFilterConfig::MinArea(
                    crate::ComponentRunMinAreaFilterConfig { min_area: 1 },
                )),
            })
            .apply(
                TraceForegroundRunInteriorFillPublishArgs {
                    mask: &mut mask,
                    foreground_runs: &foreground_runs,
                    foreground_row_offsets: &foreground_row_offsets,
                    width: 5,
                    height: 4,
                    background_runs: &mut background_runs,
                    background_row_offsets: &mut background_row_offsets,
                    background_parent: &mut background_parent,
                    external_labels: &mut external_labels,
                    filled_runs: &mut filled_runs,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    active_labels: &mut active_labels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.background_labels, 2);
        assert_eq!(report.mask_pixels, 5);
        assert_eq!(background_row_offsets, vec![0, 0, 1, 2, 2]);
        assert_eq!(
            background_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 4), (2, 1, 4)]
        );
        assert_eq!(filled_runs.len(), report.kept_runs);
        assert_eq!(
            active_labels.iter().filter(|&&label| label != 0).count(),
            report.kept_components
        );
        assert!(!pixels.is_empty());
    }

    #[test]
    fn trace_current_background_run_interior_fill_reports_cache_state() {
        let background_runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 5,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 0,
                x1: 6,
                label: 0,
            },
        ];
        let background_row_offsets = vec![0, 1, 3, 5, 6];
        let mut mask = Vec::new();
        let mut exterior_active = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut active_labels = Vec::new();
        let mut scratch = TraceCurrentBackgroundRunInteriorFillScratch::default();

        let report = TraceCurrentBackgroundRunInteriorFiller::default()
            .apply(
                TraceCurrentBackgroundRunInteriorFillArgs {
                    mask: &mut mask,
                    runs: &background_runs,
                    row_offsets: &background_row_offsets,
                    external_labels: None,
                    width: 6,
                    height: 4,
                    exterior_active: Some(&mut exterior_active),
                    filled_runs: &mut filled_runs,
                    parent: &mut parent,
                    x0: &mut x0,
                    y0: &mut y0,
                    x1: &mut x1,
                    y1: &mut y1,
                    pixels: &mut pixels,
                    active_labels: &mut active_labels,
                },
                &mut scratch,
            )
            .unwrap();

        assert!(report.mask_ready);
        assert_eq!(report.mask_pixels_cached, report.fill.mask_pixels);
        assert_eq!(report.mask_pixels_cached, 8);
        assert_eq!(
            filled_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 5), (2, 1, 5)]
        );
    }

    #[test]
    fn trace_current_byte_mask_background_interior_fill_publishes_cache_state() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 255, 255, 255,
            255, 255, 255, 255,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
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
        let mut scratch =
            TraceCurrentByteMaskBackgroundInteriorFillScratch::<ExternalComponentRun>::default();

        let report = TraceCurrentByteMaskBackgroundInteriorFiller::default()
            .apply(
                TraceCurrentByteMaskBackgroundInteriorFillArgs {
                    mask: &mut mask,
                    width: 6,
                    height: 4,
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 2);
        assert!(report.mask_ready);
        assert_eq!(report.mask_pixels_cached, 24);
        assert_eq!(
            filled_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(0, 0, 6), (1, 0, 6), (2, 0, 6), (3, 0, 6)]
        );
        assert_eq!(row_offsets, vec![0, 0, 1, 2, 2]);
    }

    #[test]
    fn trace_current_byte_mask_border_background_interior_fill_filters_interior_components() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 255, 255, 255,
            255, 255, 255, 255,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut filled_runs = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<ExternalComponentRun>::new();
        let mut current_runs = Vec::<ExternalComponentRun>::new();
        let mut border_active = Vec::new();
        let mut active_labels = Vec::new();
        let mut scratch = TraceCurrentByteMaskBorderBackgroundInteriorFillScratch::<
            ExternalComponentRun,
        >::default();

        let report = TraceCurrentByteMaskBorderBackgroundInteriorFiller::new(
            TraceCurrentByteMaskBorderBackgroundInteriorFillConfig {
                filter: Some(ComponentRunFilterConfig::Shape(
                    crate::ComponentShapeKeepConfig {
                        min_keep_area: 1,
                        low_density_area: 4096,
                        strict_density_x1000: 1000,
                        skinny_aspect_x100: 1000,
                        aspect_min_area: 1024,
                        shape_density_x1000: 1000,
                        shape_aspect_x100: 1000,
                        shape_max_box_area: 100,
                        shape_min_side: 1,
                        shape_min_max_side: 1,
                    },
                )),
                external_labels_by_run_index: false,
            },
        )
        .apply(
            TraceCurrentByteMaskBorderBackgroundInteriorFillArgs {
                mask: &mut mask,
                width: 6,
                height: 4,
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.background_labels, 2);
        assert_eq!(report.border_components, 0);
        assert!(report.mask_ready);
        assert_eq!(report.mask_pixels_cached, 6);
        assert_eq!(
            filled_runs
                .iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(0, 0, 6)]
        );
    }

    #[test]
    fn trace_current_foreground_run_interior_fill_reuses_current_run_workspace() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 0,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 1,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 4,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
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
        let mut scratch = TraceCurrentForegroundRunInteriorFillScratch::default();

        let report = TraceCurrentForegroundRunInteriorFiller::new(
            TraceCurrentForegroundRunInteriorFillConfig {
                filter: Some(ComponentRunFilterConfig::MinArea(
                    crate::ComponentRunMinAreaFilterConfig { min_area: 1 },
                )),
            },
        )
        .apply(
            TraceCurrentForegroundRunInteriorFillArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert!(report.mask_ready);
        assert_eq!(report.mask_pixels_cached, report.fill.mask_pixels);
        assert_eq!(row_offsets, vec![0, 0, 1, 2, 2]);
        assert_eq!(
            runs.iter()
                .map(|run| (run.y, run.x0, run.x1))
                .collect::<Vec<_>>(),
            vec![(1, 1, 4), (2, 1, 4)]
        );
        assert_eq!(filled_runs.len(), report.fill.kept_runs);
    }
}
