use crate::{
    ComponentRunByteMaskMaterializeArgs, ComponentRunByteMaskMaterializeConfig,
    ComponentRunByteMaskMaterializeScratch, ComponentRunByteMaskMaterializer, ComponentRunSpan,
    ComponentRunSpanEntry, ComponentRunSpanFromEntry, EidosResult,
    TraceCurrentByteMaskRunPublishArgs, TraceCurrentByteMaskRunPublishScratch,
    TraceCurrentByteMaskRunPublisher, TraceCurrentComponentRunForegroundPublishArgs,
    TraceCurrentComponentRunForegroundPublishScratch, TraceCurrentComponentRunForegroundPublisher,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunMorphologyArgs<'a> {
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentRunEntryMorphologyArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentRunMorphologyOp {
    Open3x3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunMorphologyConfig {
    pub op: ComponentRunMorphologyOp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMorphologyReport {
    pub run_count: usize,
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMorphologyScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    eroded_runs: Vec<ComponentRunSpan>,
    eroded_row_offsets: Vec<usize>,
    prev_runs: Vec<ComponentRunSpan>,
    curr_runs: Vec<ComponentRunSpan>,
    dilate_sources: Vec<ComponentRunSpan>,
}

pub type ComponentRunEntryMorphologyConfig = ComponentRunMorphologyConfig;
pub type ComponentRunEntryMorphologyReport = ComponentRunMorphologyReport;
pub type ComponentRunEntryMorphologyPublishConfig = ComponentRunMorphologyConfig;
pub type ComponentRunEntryMorphologyPublishReport = ComponentRunMorphologyReport;
pub type TraceComponentRunMorphologyPublishConfig = ComponentRunMorphologyConfig;
pub type TraceComponentRunMorphologyPublishReport = ComponentRunMorphologyReport;

#[derive(Debug)]
pub struct ComponentRunEntryMorphologyPublishArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct TraceComponentRunMorphologyPublishArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryMorphologyScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    input_runs: Vec<ComponentRunSpan>,
    morphology: ComponentRunMorphologyScratch,
}

impl<R> Default for ComponentRunEntryMorphologyScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            input_runs: Vec::new(),
            morphology: ComponentRunMorphologyScratch::default(),
        }
    }
}

pub struct ComponentRunMorphology {
    config: ComponentRunMorphologyConfig,
}

pub struct ComponentRunEntryMorphology {
    config: ComponentRunEntryMorphologyConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryMorphologyPublishScratch<R> {
    source_runs: Vec<R>,
    source_row_offsets: Vec<usize>,
    morphology: ComponentRunEntryMorphologyScratch<R>,
}

impl<R> Default for ComponentRunEntryMorphologyPublishScratch<R> {
    fn default() -> Self {
        Self {
            source_runs: Vec::new(),
            source_row_offsets: Vec::new(),
            morphology: ComponentRunEntryMorphologyScratch::default(),
        }
    }
}

pub struct ComponentRunEntryMorphologyPublisher {
    config: ComponentRunEntryMorphologyPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceComponentRunMorphologyPublishScratch<R> {
    publish: ComponentRunEntryMorphologyPublishScratch<R>,
}

impl<R> Default for TraceComponentRunMorphologyPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ComponentRunEntryMorphologyPublishScratch::default(),
        }
    }
}

pub struct TraceComponentRunMorphologyPublisher {
    config: TraceComponentRunMorphologyPublishConfig,
}

#[derive(Debug)]
pub struct ComponentRunMorphologyMaskArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryMorphologyMaskArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunMorphologyMaskConfig {
    pub op: ComponentRunMorphologyOp,
    pub active_value: u8,
    pub inactive_value: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMorphologyMaskReport {
    pub run_count: usize,
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunMorphologyMaskScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    morphology: ComponentRunMorphologyScratch,
    materialize: ComponentRunByteMaskMaterializeScratch,
}

pub type ComponentRunEntryMorphologyMaskConfig = ComponentRunMorphologyMaskConfig;
pub type ComponentRunEntryMorphologyMaskReport = ComponentRunMorphologyMaskReport;
pub type ComponentRunEntryMorphologyMaskPublishConfig = ComponentRunMorphologyMaskConfig;
pub type ComponentRunEntryMorphologyMaskPublishReport = ComponentRunMorphologyMaskReport;
pub type TraceComponentRunMorphologyMaskPublishConfig = ComponentRunMorphologyMaskConfig;
pub type TraceComponentRunMorphologyMaskPublishReport = ComponentRunMorphologyMaskReport;

#[derive(Debug)]
pub struct ComponentRunEntryMorphologyMaskPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct TraceComponentRunMorphologyMaskPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryMorphologyMaskScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    morphology: ComponentRunEntryMorphologyScratch<R>,
    materialize: ComponentRunByteMaskMaterializeScratch,
}

impl<R> Default for ComponentRunEntryMorphologyMaskScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            morphology: ComponentRunEntryMorphologyScratch::default(),
            materialize: ComponentRunByteMaskMaterializeScratch,
        }
    }
}

pub struct ComponentRunMorphologyMaskBuilder {
    config: ComponentRunMorphologyMaskConfig,
}

pub struct ComponentRunEntryMorphologyMaskBuilder {
    config: ComponentRunEntryMorphologyMaskConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryMorphologyMaskPublishScratch<R> {
    source_runs: Vec<R>,
    source_row_offsets: Vec<usize>,
    morphology: ComponentRunEntryMorphologyMaskScratch<R>,
}

impl<R> Default for ComponentRunEntryMorphologyMaskPublishScratch<R> {
    fn default() -> Self {
        Self {
            source_runs: Vec::new(),
            source_row_offsets: Vec::new(),
            morphology: ComponentRunEntryMorphologyMaskScratch::default(),
        }
    }
}

pub struct ComponentRunEntryMorphologyMaskPublisher {
    config: ComponentRunEntryMorphologyMaskPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceComponentRunMorphologyMaskPublishScratch<R> {
    publish: ComponentRunEntryMorphologyMaskPublishScratch<R>,
}

impl<R> Default for TraceComponentRunMorphologyMaskPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ComponentRunEntryMorphologyMaskPublishScratch::default(),
        }
    }
}

pub struct TraceComponentRunMorphologyMaskPublisher {
    config: TraceComponentRunMorphologyMaskPublishConfig,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskOpen3ForegroundPublishArgs<'a, R, RowRun> {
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskOpen3ForegroundPublishConfig {
    pub materialize_mask: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskOpen3ForegroundPublishReport {
    pub mask_pixels: usize,
    pub mask_ready: bool,
    pub run_count: usize,
    pub active_components: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskOpen3ForegroundPublishScratch<R> {
    run_publish: TraceCurrentByteMaskRunPublishScratch<R>,
    morphology: TraceComponentRunMorphologyPublishScratch<R>,
    morphology_mask: TraceComponentRunMorphologyMaskPublishScratch<R>,
    foreground: TraceCurrentComponentRunForegroundPublishScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskOpen3ForegroundPublishScratch<R> {
    fn default() -> Self {
        Self {
            run_publish: TraceCurrentByteMaskRunPublishScratch::default(),
            morphology: TraceComponentRunMorphologyPublishScratch::default(),
            morphology_mask: TraceComponentRunMorphologyMaskPublishScratch::default(),
            foreground: TraceCurrentComponentRunForegroundPublishScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskOpen3ForegroundPublisher {
    config: TraceCurrentByteMaskOpen3ForegroundPublishConfig,
}

impl ComponentRunMorphology {
    pub fn new(config: ComponentRunMorphologyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunMorphologyConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunMorphologyArgs<'_>,
        scratch: &mut ComponentRunMorphologyScratch,
    ) -> EidosResult<ComponentRunMorphologyReport> {
        validate_args(&args)?;
        match self.config.op {
            ComponentRunMorphologyOp::Open3x3 => open3x3(args, scratch),
        }
    }
}

impl ComponentRunEntryMorphology {
    pub fn new(config: ComponentRunEntryMorphologyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryMorphologyConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryMorphologyArgs<'_, R>,
        scratch: &mut ComponentRunEntryMorphologyScratch<R>,
    ) -> EidosResult<ComponentRunEntryMorphologyReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        scratch.input_runs.clear();
        scratch.input_runs.extend(
            args.runs
                .iter()
                .copied()
                .map(ComponentRunSpanEntry::to_component_run_span),
        );

        let report =
            ComponentRunMorphology::new(ComponentRunMorphologyConfig { op: self.config.op })
                .apply(
                    ComponentRunMorphologyArgs {
                        runs: scratch.input_runs.as_slice(),
                        row_offsets: args.row_offsets,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.morphology,
                )?;

        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .morphology
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.morphology.row_offsets.as_slice());

        Ok(report)
    }
}

impl ComponentRunEntryMorphologyPublisher {
    pub fn new(config: ComponentRunEntryMorphologyPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryMorphologyPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryMorphologyPublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryMorphologyPublishScratch<R>,
    ) -> EidosResult<ComponentRunEntryMorphologyPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        scratch.source_runs.clear();
        scratch.source_runs.extend(args.runs.iter().copied());
        scratch.source_row_offsets.clear();
        scratch
            .source_row_offsets
            .extend_from_slice(args.row_offsets.as_slice());

        let report = ComponentRunEntryMorphology::new(ComponentRunEntryMorphologyConfig {
            op: self.config.op,
        })
        .apply(
            ComponentRunEntryMorphologyArgs {
                runs: scratch.source_runs.as_slice(),
                row_offsets: scratch.source_row_offsets.as_slice(),
                width: args.width,
                height: args.height,
            },
            &mut scratch.morphology,
        )?;

        args.runs.clear();
        args.runs.extend(scratch.morphology.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.morphology.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ComponentRunEntryMorphologyPublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryMorphologyPublishConfig {
            op: ComponentRunMorphologyOp::Open3x3,
        })
    }
}

impl TraceComponentRunMorphologyPublisher {
    pub fn new(config: TraceComponentRunMorphologyPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunMorphologyPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceComponentRunMorphologyPublishArgs<'_, R>,
        scratch: &mut TraceComponentRunMorphologyPublishScratch<R>,
    ) -> EidosResult<TraceComponentRunMorphologyPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        ComponentRunEntryMorphologyPublisher::new(self.config).apply(
            ComponentRunEntryMorphologyPublishArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceComponentRunMorphologyPublisher {
    fn default() -> Self {
        Self::new(TraceComponentRunMorphologyPublishConfig {
            op: ComponentRunMorphologyOp::Open3x3,
        })
    }
}

impl Default for ComponentRunEntryMorphology {
    fn default() -> Self {
        Self::new(ComponentRunEntryMorphologyConfig {
            op: ComponentRunMorphologyOp::Open3x3,
        })
    }
}

impl ComponentRunMorphologyMaskBuilder {
    pub fn new(config: ComponentRunMorphologyMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunMorphologyMaskConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunMorphologyMaskArgs<'_>,
        scratch: &mut ComponentRunMorphologyMaskScratch,
    ) -> EidosResult<ComponentRunMorphologyMaskReport> {
        let morph_report =
            ComponentRunMorphology::new(ComponentRunMorphologyConfig { op: self.config.op })
                .apply(
                    ComponentRunMorphologyArgs {
                        runs: args.runs,
                        row_offsets: args.row_offsets,
                        width: args.width,
                        height: args.height,
                    },
                    &mut scratch.morphology,
                )?;
        scratch.runs.clear();
        scratch
            .runs
            .extend_from_slice(scratch.morphology.runs.as_slice());
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.morphology.row_offsets.as_slice());

        let materialize_report =
            ComponentRunByteMaskMaterializer::new(ComponentRunByteMaskMaterializeConfig {
                clamp_to_frame: true,
                active_value: self.config.active_value,
                inactive_value: self.config.inactive_value,
            })
            .apply(
                ComponentRunByteMaskMaterializeArgs {
                    mask: args.mask,
                    runs: scratch.runs.as_slice(),
                    width: args.width,
                    height: args.height,
                    active_labels: None,
                },
                &mut scratch.materialize,
            )?;

        Ok(ComponentRunMorphologyMaskReport {
            run_count: morph_report.run_count,
            mask_pixels: materialize_report.mask_pixels,
        })
    }
}

impl ComponentRunEntryMorphologyMaskBuilder {
    pub fn new(config: ComponentRunEntryMorphologyMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryMorphologyMaskConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryMorphologyMaskArgs<'_, R>,
        scratch: &mut ComponentRunEntryMorphologyMaskScratch<R>,
    ) -> EidosResult<ComponentRunEntryMorphologyMaskReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let morph_report = ComponentRunEntryMorphology::new(ComponentRunEntryMorphologyConfig {
            op: self.config.op,
        })
        .apply(
            ComponentRunEntryMorphologyArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.morphology,
        )?;
        scratch.runs.clear();
        scratch
            .runs
            .extend_from_slice(scratch.morphology.runs.as_slice());
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.morphology.row_offsets.as_slice());

        let materialize_report =
            ComponentRunByteMaskMaterializer::new(ComponentRunByteMaskMaterializeConfig {
                clamp_to_frame: true,
                active_value: self.config.active_value,
                inactive_value: self.config.inactive_value,
            })
            .apply(
                ComponentRunByteMaskMaterializeArgs {
                    mask: args.mask,
                    runs: scratch.morphology.morphology.runs.as_slice(),
                    width: args.width,
                    height: args.height,
                    active_labels: None,
                },
                &mut scratch.materialize,
            )?;

        Ok(ComponentRunEntryMorphologyMaskReport {
            run_count: morph_report.run_count,
            mask_pixels: materialize_report.mask_pixels,
        })
    }
}

impl ComponentRunEntryMorphologyMaskPublisher {
    pub fn new(config: ComponentRunEntryMorphologyMaskPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryMorphologyMaskPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryMorphologyMaskPublishArgs<'_, R>,
        scratch: &mut ComponentRunEntryMorphologyMaskPublishScratch<R>,
    ) -> EidosResult<ComponentRunEntryMorphologyMaskPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        scratch.source_runs.clear();
        scratch.source_runs.extend(args.runs.iter().copied());
        scratch.source_row_offsets.clear();
        scratch
            .source_row_offsets
            .extend_from_slice(args.row_offsets.as_slice());

        let report =
            ComponentRunEntryMorphologyMaskBuilder::new(ComponentRunEntryMorphologyMaskConfig {
                op: self.config.op,
                active_value: self.config.active_value,
                inactive_value: self.config.inactive_value,
            })
            .apply(
                ComponentRunEntryMorphologyMaskArgs {
                    mask: args.mask,
                    runs: scratch.source_runs.as_slice(),
                    row_offsets: scratch.source_row_offsets.as_slice(),
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.morphology,
            )?;

        args.runs.clear();
        args.runs.extend(scratch.morphology.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.morphology.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for ComponentRunEntryMorphologyMaskPublisher {
    fn default() -> Self {
        Self::new(ComponentRunEntryMorphologyMaskPublishConfig {
            op: ComponentRunMorphologyOp::Open3x3,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

impl TraceComponentRunMorphologyMaskPublisher {
    pub fn new(config: TraceComponentRunMorphologyMaskPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceComponentRunMorphologyMaskPublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceComponentRunMorphologyMaskPublishArgs<'_, R>,
        scratch: &mut TraceComponentRunMorphologyMaskPublishScratch<R>,
    ) -> EidosResult<TraceComponentRunMorphologyMaskPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        ComponentRunEntryMorphologyMaskPublisher::new(self.config).apply(
            ComponentRunEntryMorphologyMaskPublishArgs {
                mask: args.mask,
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceComponentRunMorphologyMaskPublisher {
    fn default() -> Self {
        Self::new(TraceComponentRunMorphologyMaskPublishConfig {
            op: ComponentRunMorphologyOp::Open3x3,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

impl TraceCurrentByteMaskOpen3ForegroundPublisher {
    pub fn new(config: TraceCurrentByteMaskOpen3ForegroundPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskOpen3ForegroundPublishConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentByteMaskOpen3ForegroundPublishArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentByteMaskOpen3ForegroundPublishScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskOpen3ForegroundPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        let width = args.width;
        let height = args.height;
        let pixels = width.saturating_mul(height);
        if width < 3 || height < 3 || pixels == 0 {
            if self.config.materialize_mask {
                args.mask.resize(pixels, 0);
                args.mask.fill(0);
            }
            args.active_labels.clear();
            args.published_runs.clear();
            return Ok(TraceCurrentByteMaskOpen3ForegroundPublishReport {
                mask_ready: self.config.materialize_mask,
                ..TraceCurrentByteMaskOpen3ForegroundPublishReport::default()
            });
        }

        TraceCurrentByteMaskRunPublisher.apply(
            TraceCurrentByteMaskRunPublishArgs {
                mask: &mut *args.mask,
                width,
                height,
                foreground_is_nonzero: true,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.run_publish,
        )?;

        let mask_pixels = if self.config.materialize_mask {
            TraceComponentRunMorphologyMaskPublisher::default()
                .apply(
                    TraceComponentRunMorphologyMaskPublishArgs {
                        mask: &mut *args.mask,
                        runs: &mut *args.runs,
                        row_offsets: &mut *args.row_offsets,
                        width,
                        height,
                    },
                    &mut scratch.morphology_mask,
                )?
                .mask_pixels
        } else {
            TraceComponentRunMorphologyPublisher::default().apply(
                TraceComponentRunMorphologyPublishArgs {
                    runs: &mut *args.runs,
                    row_offsets: &mut *args.row_offsets,
                    width,
                    height,
                },
                &mut scratch.morphology,
            )?;
            0
        };

        let foreground = TraceCurrentComponentRunForegroundPublisher::default().apply(
            TraceCurrentComponentRunForegroundPublishArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width,
                height,
                parent: args.parent,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: args.pixels,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
                active_labels: args.active_labels,
                published_runs: args.published_runs,
            },
            &mut scratch.foreground,
        )?;

        Ok(TraceCurrentByteMaskOpen3ForegroundPublishReport {
            mask_pixels: if self.config.materialize_mask {
                mask_pixels
            } else {
                foreground.mask_pixels
            },
            mask_ready: self.config.materialize_mask,
            run_count: foreground.run_count,
            active_components: foreground.active_components,
        })
    }
}

impl Default for TraceCurrentByteMaskOpen3ForegroundPublisher {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskOpen3ForegroundPublishConfig {
            materialize_mask: true,
        })
    }
}

impl Default for ComponentRunEntryMorphologyMaskBuilder {
    fn default() -> Self {
        Self::new(ComponentRunEntryMorphologyMaskConfig {
            op: ComponentRunMorphologyOp::Open3x3,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

impl Default for ComponentRunMorphologyMaskBuilder {
    fn default() -> Self {
        Self::new(ComponentRunMorphologyMaskConfig {
            op: ComponentRunMorphologyOp::Open3x3,
            active_value: 255,
            inactive_value: 0,
        })
    }
}

fn validate_args(args: &ComponentRunMorphologyArgs<'_>) -> EidosResult<()> {
    if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run morphology dimensions exceed run coordinates",
        });
    }
    if args.row_offsets.len() < args.height.saturating_add(1) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run morphology row offsets are smaller than dimensions",
        });
    }
    if args.row_offsets[args.height] > args.runs.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component run morphology row offsets exceed run count",
        });
    }
    Ok(())
}

fn open3x3(
    args: ComponentRunMorphologyArgs<'_>,
    scratch: &mut ComponentRunMorphologyScratch,
) -> EidosResult<ComponentRunMorphologyReport> {
    scratch.runs.clear();
    scratch.row_offsets.resize(args.height + 1, 0);
    if args.width < 3 || args.height < 3 || args.width.saturating_mul(args.height) == 0 {
        scratch.row_offsets.fill(0);
        return Ok(ComponentRunMorphologyReport::default());
    }

    erode3x3(args, scratch);
    dilate3x3(args.width, args.height, scratch);

    let mask_pixels = scratch
        .runs
        .iter()
        .map(|run| run.end_x.saturating_sub(run.start_x) as usize)
        .sum();
    Ok(ComponentRunMorphologyReport {
        run_count: scratch.runs.len(),
        mask_pixels,
    })
}

fn erode3x3(args: ComponentRunMorphologyArgs<'_>, scratch: &mut ComponentRunMorphologyScratch) {
    scratch.eroded_runs.clear();
    scratch.eroded_row_offsets.resize(args.height + 1, 0);
    for y in 0..args.height {
        scratch.eroded_row_offsets[y] = scratch.eroded_runs.len();
        if y == 0 || y + 1 >= args.height {
            continue;
        }
        scratch.prev_runs.clear();
        scratch.curr_runs.clear();
        let prev = row_runs(args.runs, args.row_offsets, y - 1);
        let curr = row_runs(args.runs, args.row_offsets, y);
        let next = row_runs(args.runs, args.row_offsets, y + 1);
        intersect_runs(prev, curr, &mut scratch.prev_runs);
        intersect_runs(&scratch.prev_runs, next, &mut scratch.curr_runs);
        for run in scratch.curr_runs.iter().copied() {
            let x0 = (run.start_x as usize).saturating_add(1);
            let x1 = (run.end_x as usize).saturating_sub(1).min(args.width);
            push_unlabeled_run(&mut scratch.eroded_runs, y, x0, x1);
        }
    }
    scratch.eroded_row_offsets[args.height] = scratch.eroded_runs.len();
}

fn dilate3x3(width: usize, height: usize, scratch: &mut ComponentRunMorphologyScratch) {
    scratch.runs.clear();
    scratch.row_offsets.resize(height + 1, 0);
    for y in 0..height {
        scratch.row_offsets[y] = scratch.runs.len();
        scratch.dilate_sources.clear();
        let source_y0 = y.saturating_sub(1);
        let source_y1 = (y + 1).min(height - 1);
        for source_y in source_y0..=source_y1 {
            for run in row_runs(&scratch.eroded_runs, &scratch.eroded_row_offsets, source_y) {
                scratch.dilate_sources.push(ComponentRunSpan {
                    y: y as u32,
                    start_x: run.start_x.saturating_sub(1),
                    end_x: run.end_x.saturating_add(1).min(width as u32),
                    label: 0,
                });
            }
        }
        if scratch.dilate_sources.is_empty() {
            continue;
        }
        scratch
            .dilate_sources
            .sort_unstable_by_key(|run| run.start_x);
        let mut x0 = scratch.dilate_sources[0].start_x as usize;
        let mut x1 = scratch.dilate_sources[0].end_x as usize;
        for run in scratch.dilate_sources.iter().copied().skip(1) {
            let run_x0 = run.start_x as usize;
            let run_x1 = run.end_x as usize;
            if run_x0 <= x1 {
                x1 = x1.max(run_x1);
            } else {
                push_unlabeled_run(&mut scratch.runs, y, x0, x1);
                x0 = run_x0;
                x1 = run_x1;
            }
        }
        push_unlabeled_run(&mut scratch.runs, y, x0, x1);
    }
    scratch.row_offsets[height] = scratch.runs.len();
}

fn row_runs<'a>(
    runs: &'a [ComponentRunSpan],
    row_offsets: &[usize],
    y: usize,
) -> &'a [ComponentRunSpan] {
    &runs[row_offsets[y]..row_offsets[y + 1]]
}

fn intersect_runs(a: &[ComponentRunSpan], b: &[ComponentRunSpan], dst: &mut Vec<ComponentRunSpan>) {
    dst.clear();
    let mut ai = 0usize;
    let mut bi = 0usize;
    while ai < a.len() && bi < b.len() {
        let ar = a[ai];
        let br = b[bi];
        let x0 = ar.start_x.max(br.start_x);
        let x1 = ar.end_x.min(br.end_x);
        if x0 < x1 {
            dst.push(ComponentRunSpan {
                y: ar.y,
                start_x: x0,
                end_x: x1,
                label: 0,
            });
        }
        if ar.end_x < br.end_x {
            ai += 1;
        } else {
            bi += 1;
        }
    }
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

    #[test]
    fn opens_component_runs_with_3x3_kernel() {
        let runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 1,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 1,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 7,
                end_x: 8,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 0, 1, 2, 4, 4, 4];
        let mut scratch = ComponentRunMorphologyScratch::default();

        let report = ComponentRunMorphology::new(ComponentRunMorphologyConfig {
            op: ComponentRunMorphologyOp::Open3x3,
        })
        .apply(
            ComponentRunMorphologyArgs {
                runs: &runs,
                row_offsets: &row_offsets,
                width: 8,
                height: 6,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 1,
                    start_x: 1,
                    end_x: 6,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 2,
                    start_x: 1,
                    end_x: 6,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 3,
                    start_x: 1,
                    end_x: 6,
                    label: 0,
                },
            ]
        );
        assert_eq!(scratch.row_offsets, vec![0, 0, 1, 2, 3, 3, 3]);
        assert_eq!(
            report,
            ComponentRunMorphologyReport {
                run_count: 3,
                mask_pixels: 15,
            }
        );
    }

    #[test]
    fn opens_external_component_runs_with_3x3_kernel() {
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 7,
                x1: 8,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 0, 1, 2, 4, 4, 4];
        let mut scratch = ComponentRunEntryMorphologyScratch::default();

        let report = ComponentRunEntryMorphology::new(ComponentRunEntryMorphologyConfig {
            op: ComponentRunMorphologyOp::Open3x3,
        })
        .apply(
            ComponentRunEntryMorphologyArgs {
                runs: &runs,
                row_offsets: &row_offsets,
                width: 8,
                height: 6,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            scratch.runs,
            vec![
                ExternalComponentRun {
                    y: 1,
                    x0: 1,
                    x1: 6,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 2,
                    x0: 1,
                    x1: 6,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 3,
                    x0: 1,
                    x1: 6,
                    label: 0,
                },
            ]
        );
        assert_eq!(scratch.row_offsets, vec![0, 0, 1, 2, 3, 3, 3]);
        assert_eq!(
            report,
            ComponentRunEntryMorphologyReport {
                run_count: 3,
                mask_pixels: 15,
            }
        );
    }

    #[test]
    fn trace_component_run_morphology_publishes_opened_runs() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 7,
                x1: 8,
                label: 0,
            },
        ];
        let mut row_offsets = vec![0, 0, 1, 2, 4, 4, 4];
        let mut scratch = TraceComponentRunMorphologyPublishScratch::default();

        let report = TraceComponentRunMorphologyPublisher::default()
            .apply(
                TraceComponentRunMorphologyPublishArgs {
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    width: 8,
                    height: 6,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunMorphologyPublishReport {
                run_count: 3,
                mask_pixels: 15,
            }
        );
        assert_eq!(row_offsets, vec![0, 0, 1, 2, 3, 3, 3]);
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].x0, 1);
        assert_eq!(runs[0].x1, 6);
    }

    #[test]
    fn opens_component_runs_and_materializes_mask() {
        let runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 1,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 1,
                end_x: 6,
                label: 0,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 7,
                end_x: 8,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 0, 1, 2, 4, 4, 4];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunMorphologyMaskScratch::default();

        let report = ComponentRunMorphologyMaskBuilder::default()
            .apply(
                ComponentRunMorphologyMaskArgs {
                    mask: &mut mask,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 8,
                    height: 6,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunMorphologyMaskReport {
                run_count: 3,
                mask_pixels: 15,
            }
        );
        assert_eq!(scratch.row_offsets, vec![0, 0, 1, 2, 3, 3, 3]);
        assert_eq!(mask.iter().filter(|value| **value == 255).count(), 15);
        assert_eq!(mask[1 + 8], 255);
        assert_eq!(mask[7 + 3 * 8], 0);
    }

    #[test]
    fn opens_external_component_runs_and_materializes_mask() {
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 7,
                x1: 8,
                label: 0,
            },
        ];
        let row_offsets = vec![0, 0, 1, 2, 4, 4, 4];
        let mut mask = Vec::new();
        let mut scratch = ComponentRunEntryMorphologyMaskScratch::default();

        let report = ComponentRunEntryMorphologyMaskBuilder::default()
            .apply(
                ComponentRunEntryMorphologyMaskArgs {
                    mask: &mut mask,
                    runs: &runs,
                    row_offsets: &row_offsets,
                    width: 8,
                    height: 6,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ComponentRunEntryMorphologyMaskReport {
                run_count: 3,
                mask_pixels: 15,
            }
        );
        assert_eq!(scratch.row_offsets, vec![0, 0, 1, 2, 3, 3, 3]);
        assert_eq!(mask.iter().filter(|value| **value == 255).count(), 15);
        assert_eq!(mask[1 + 8], 255);
        assert_eq!(mask[7 + 3 * 8], 0);
    }

    #[test]
    fn trace_component_run_morphology_mask_publishes_runs_and_mask() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 1,
                x1: 6,
                label: 0,
            },
            ExternalComponentRun {
                y: 3,
                x0: 7,
                x1: 8,
                label: 0,
            },
        ];
        let mut row_offsets = vec![0, 0, 1, 2, 4, 4, 4];
        let mut mask = Vec::new();
        let mut scratch = TraceComponentRunMorphologyMaskPublishScratch::default();

        let report = TraceComponentRunMorphologyMaskPublisher::default()
            .apply(
                TraceComponentRunMorphologyMaskPublishArgs {
                    mask: &mut mask,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    width: 8,
                    height: 6,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceComponentRunMorphologyMaskPublishReport {
                run_count: 3,
                mask_pixels: 15,
            }
        );
        assert_eq!(row_offsets, vec![0, 0, 1, 2, 3, 3, 3]);
        assert_eq!(runs.len(), 3);
        assert_eq!(mask.iter().filter(|value| **value == 255).count(), 15);
        assert_eq!(mask[1 + 8], 255);
        assert_eq!(mask[7 + 3 * 8], 0);
    }

    #[test]
    fn trace_current_byte_mask_open3_foreground_materializes_mask_and_runs() {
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
        let mut previous_runs = Vec::<ExternalComponentRun>::new();
        let mut current_runs = Vec::<ExternalComponentRun>::new();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut scratch =
            TraceCurrentByteMaskOpen3ForegroundPublishScratch::<ExternalComponentRun>::default();

        let report = TraceCurrentByteMaskOpen3ForegroundPublisher::default()
            .apply(
                TraceCurrentByteMaskOpen3ForegroundPublishArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceCurrentByteMaskOpen3ForegroundPublishReport {
                mask_pixels: 9,
                mask_ready: true,
                run_count: 3,
                active_components: 1,
            }
        );
        assert_eq!(mask.iter().filter(|value| **value == 255).count(), 9);
        assert_eq!(mask[4], 0);
        assert_eq!(published_runs.len(), 3);
        assert_eq!(published_runs[0].x0, 1);
        assert_eq!(published_runs[0].x1, 4);
    }

    #[test]
    fn trace_current_byte_mask_open3_foreground_can_publish_runs_only() {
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
        let mut previous_runs = Vec::<ExternalComponentRun>::new();
        let mut current_runs = Vec::<ExternalComponentRun>::new();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut scratch =
            TraceCurrentByteMaskOpen3ForegroundPublishScratch::<ExternalComponentRun>::default();

        let report = TraceCurrentByteMaskOpen3ForegroundPublisher::new(
            TraceCurrentByteMaskOpen3ForegroundPublishConfig {
                materialize_mask: false,
            },
        )
        .apply(
            TraceCurrentByteMaskOpen3ForegroundPublishArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceCurrentByteMaskOpen3ForegroundPublishReport {
                mask_pixels: 9,
                mask_ready: false,
                run_count: 3,
                active_components: 1,
            }
        );
        assert_eq!(mask[4], 255);
        assert_eq!(published_runs.len(), 3);
    }
}
