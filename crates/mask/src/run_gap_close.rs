use crate::{
    ByteMaskRoiBounds, ComponentRunSpan, ComponentRunSpanEntry, ComponentRunSpanFromEntry,
    EidosResult, TraceCurrentByteMaskRoiRunPublishArgs, TraceCurrentByteMaskRoiRunPublishScratch,
    TraceCurrentByteMaskRoiRunPublisher, TraceCurrentByteMaskRunPublishArgs,
    TraceCurrentByteMaskRunPublishScratch, TraceCurrentByteMaskRunPublisher,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ComponentRunGapCloseArgs<'a> {
    pub runs: &'a mut Vec<ComponentRunSpan>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug)]
pub struct ComponentRunEntryGapCloseArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunGapCloseConfig {
    pub max_gap: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunGapCloseReport {
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunGapCloseScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
}

pub type ComponentRunEntryGapCloseConfig = ComponentRunGapCloseConfig;
pub type ComponentRunEntryGapCloseReport = ComponentRunGapCloseReport;
pub type TraceForegroundRunGapCloseConfig = ComponentRunEntryGapCloseConfig;
pub type TraceForegroundRunGapCloseReport = ComponentRunEntryGapCloseReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryGapCloseScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
}

impl<R> Default for ComponentRunEntryGapCloseScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
        }
    }
}

pub struct ComponentRunGapCloser {
    config: ComponentRunGapCloseConfig,
}

pub struct ComponentRunEntryGapCloser {
    config: ComponentRunEntryGapCloseConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceForegroundRunGapCloseScratch<R> {
    close: ComponentRunEntryGapCloseScratch<R>,
}

impl<R> Default for TraceForegroundRunGapCloseScratch<R> {
    fn default() -> Self {
        Self {
            close: ComponentRunEntryGapCloseScratch::default(),
        }
    }
}

#[derive(Debug)]
pub struct TraceForegroundRunGapCloseArgs<'a, R> {
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
    pub width: usize,
    pub height: usize,
}

pub struct TraceForegroundRunGapCloser {
    config: TraceForegroundRunGapCloseConfig,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskGapClosePublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskGapClosePublishConfig {
    pub max_gap: usize,
    pub foreground_is_nonzero: bool,
}

impl Default for TraceCurrentByteMaskGapClosePublishConfig {
    fn default() -> Self {
        Self {
            max_gap: 0,
            foreground_is_nonzero: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskGapClosePublishReport {
    pub source_mask_pixels: usize,
    pub source_run_count: usize,
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskGapClosePublishScratch<R> {
    publish: TraceCurrentByteMaskRunPublishScratch<R>,
    close: TraceForegroundRunGapCloseScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskGapClosePublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceCurrentByteMaskRunPublishScratch::default(),
            close: TraceForegroundRunGapCloseScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskGapClosePublisher {
    config: TraceCurrentByteMaskGapClosePublishConfig,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskRoiGapClosePublishArgs<'a, R, Roi> {
    pub mask: &'a mut Vec<u8>,
    pub rois: &'a [Roi],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

pub type TraceCurrentByteMaskRoiGapClosePublishConfig = TraceCurrentByteMaskGapClosePublishConfig;
pub type TraceCurrentByteMaskRoiGapClosePublishReport = TraceCurrentByteMaskGapClosePublishReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskRoiGapClosePublishScratch<R> {
    publish: TraceCurrentByteMaskRoiRunPublishScratch<R>,
    close: TraceForegroundRunGapCloseScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskRoiGapClosePublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceCurrentByteMaskRoiRunPublishScratch::default(),
            close: TraceForegroundRunGapCloseScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskRoiGapClosePublisher {
    config: TraceCurrentByteMaskRoiGapClosePublishConfig,
}

impl ComponentRunGapCloser {
    pub fn new(config: ComponentRunGapCloseConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunGapCloseConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ComponentRunGapCloseArgs<'_>,
        scratch: &mut ComponentRunGapCloseScratch,
    ) -> EidosResult<ComponentRunGapCloseReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run gap close dimensions exceed run coordinates",
            });
        }
        if args.row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run gap close row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());
            let mut active = false;
            let mut x0 = 0usize;
            let mut x1 = 0usize;
            for run in args.runs[row_start..row_end].iter().copied() {
                let run_x0 = run.start_x as usize;
                let run_x1 = run.end_x as usize;
                if run_x0 >= run_x1 {
                    continue;
                }
                if !active {
                    x0 = run_x0;
                    x1 = run_x1;
                    active = true;
                    continue;
                }
                if run_x0.saturating_sub(x1) <= self.config.max_gap {
                    x1 = x1.max(run_x1);
                } else {
                    push_unlabeled_run(&mut scratch.runs, y, x0, x1);
                    x0 = run_x0;
                    x1 = run_x1;
                }
            }
            if active {
                push_unlabeled_run(&mut scratch.runs, y, x0, x1.min(args.width));
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        args.runs.clear();
        args.runs.extend_from_slice(&scratch.runs);
        args.row_offsets.resize(args.height + 1, 0);
        args.row_offsets
            .copy_from_slice(&scratch.row_offsets[..args.height + 1]);

        Ok(ComponentRunGapCloseReport {
            run_count: args.runs.len(),
        })
    }
}

impl ComponentRunEntryGapCloser {
    pub fn new(config: ComponentRunEntryGapCloseConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryGapCloseConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: ComponentRunEntryGapCloseArgs<'_, R>,
        scratch: &mut ComponentRunEntryGapCloseScratch<R>,
    ) -> EidosResult<ComponentRunEntryGapCloseReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry gap close dimensions exceed run coordinates",
            });
        }
        if args.row_offsets.len() < args.height.saturating_add(1) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run entry gap close row offsets are smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            let row_start = args.row_offsets[y].min(args.runs.len());
            let row_end = args.row_offsets[y + 1].min(args.runs.len());
            let mut active = false;
            let mut x0 = 0usize;
            let mut x1 = 0usize;
            for run in args.runs[row_start..row_end].iter().copied() {
                let run_x0 = run.component_x0();
                let run_x1 = run.component_x1();
                if run_x0 >= run_x1 {
                    continue;
                }
                if !active {
                    x0 = run_x0;
                    x1 = run_x1;
                    active = true;
                    continue;
                }
                if run_x0.saturating_sub(x1) <= self.config.max_gap {
                    x1 = x1.max(run_x1);
                } else {
                    push_unlabeled_entry_run(&mut scratch.runs, y, x0, x1);
                    x0 = run_x0;
                    x1 = run_x1;
                }
            }
            if active {
                push_unlabeled_entry_run(&mut scratch.runs, y, x0, x1.min(args.width));
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        args.runs.clear();
        args.runs.extend_from_slice(&scratch.runs);
        args.row_offsets.resize(args.height + 1, 0);
        args.row_offsets
            .copy_from_slice(&scratch.row_offsets[..args.height + 1]);

        Ok(ComponentRunEntryGapCloseReport {
            run_count: args.runs.len(),
        })
    }
}

impl Default for ComponentRunEntryGapCloser {
    fn default() -> Self {
        Self::new(ComponentRunEntryGapCloseConfig::default())
    }
}

impl TraceForegroundRunGapCloser {
    pub fn new(config: TraceForegroundRunGapCloseConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceForegroundRunGapCloseConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceForegroundRunGapCloseArgs<'_, R>,
        scratch: &mut TraceForegroundRunGapCloseScratch<R>,
    ) -> EidosResult<TraceForegroundRunGapCloseReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        ComponentRunEntryGapCloser::new(ComponentRunEntryGapCloseConfig {
            max_gap: self.config.max_gap,
        })
        .apply(
            ComponentRunEntryGapCloseArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.close,
        )
    }
}

impl Default for TraceForegroundRunGapCloser {
    fn default() -> Self {
        Self::new(TraceForegroundRunGapCloseConfig::default())
    }
}

impl TraceCurrentByteMaskGapClosePublisher {
    pub fn new(config: TraceCurrentByteMaskGapClosePublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskGapClosePublishConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceCurrentByteMaskGapClosePublishArgs<'_, R>,
        scratch: &mut TraceCurrentByteMaskGapClosePublishScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskGapClosePublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let publish_report = TraceCurrentByteMaskRunPublisher.apply(
            TraceCurrentByteMaskRunPublishArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
                foreground_is_nonzero: self.config.foreground_is_nonzero,
                runs: &mut *args.runs,
                row_offsets: &mut *args.row_offsets,
            },
            &mut scratch.publish,
        )?;

        let close_report = TraceForegroundRunGapCloser::new(TraceForegroundRunGapCloseConfig {
            max_gap: self.config.max_gap,
        })
        .apply(
            TraceForegroundRunGapCloseArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.close,
        )?;

        Ok(TraceCurrentByteMaskGapClosePublishReport {
            source_mask_pixels: publish_report.mask_pixels,
            source_run_count: publish_report.run_count,
            mask_pixels: component_entry_run_pixels(args.runs.as_slice()),
            run_count: close_report.run_count,
        })
    }
}

impl Default for TraceCurrentByteMaskGapClosePublisher {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskGapClosePublishConfig::default())
    }
}

impl TraceCurrentByteMaskRoiGapClosePublisher {
    pub fn new(config: TraceCurrentByteMaskRoiGapClosePublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskRoiGapClosePublishConfig {
        self.config
    }

    pub fn apply<R, Roi>(
        &self,
        args: TraceCurrentByteMaskRoiGapClosePublishArgs<'_, R, Roi>,
        scratch: &mut TraceCurrentByteMaskRoiGapClosePublishScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskRoiGapClosePublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let publish_report = TraceCurrentByteMaskRoiRunPublisher.apply(
            TraceCurrentByteMaskRoiRunPublishArgs {
                mask: args.mask,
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

        let close_report = TraceForegroundRunGapCloser::new(TraceForegroundRunGapCloseConfig {
            max_gap: self.config.max_gap,
        })
        .apply(
            TraceForegroundRunGapCloseArgs {
                runs: args.runs,
                row_offsets: args.row_offsets,
                width: args.width,
                height: args.height,
            },
            &mut scratch.close,
        )?;

        Ok(TraceCurrentByteMaskRoiGapClosePublishReport {
            source_mask_pixels: publish_report.mask_pixels,
            source_run_count: publish_report.run_count,
            mask_pixels: component_entry_run_pixels(args.runs.as_slice()),
            run_count: close_report.run_count,
        })
    }
}

impl Default for TraceCurrentByteMaskRoiGapClosePublisher {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskRoiGapClosePublishConfig::default())
    }
}

fn component_entry_run_pixels<R>(runs: &[R]) -> usize
where
    R: ComponentRunSpanEntry,
{
    runs.iter()
        .copied()
        .map(|run| run.component_x1().saturating_sub(run.component_x0()))
        .sum()
}

fn push_unlabeled_run(runs: &mut Vec<ComponentRunSpan>, y: usize, x0: usize, x1: usize) {
    if x0 >= x1 {
        return;
    }
    runs.push(ComponentRunSpan {
        y: y as u32,
        start_x: x0 as u32,
        end_x: x1 as u32,
        label: runs.len() as u32,
    });
}

fn push_unlabeled_entry_run<R>(runs: &mut Vec<R>, y: usize, x0: usize, x1: usize)
where
    R: ComponentRunSpanFromEntry,
{
    if x0 >= x1 {
        return;
    }
    runs.push(R::from_component_run_span(ComponentRunSpan {
        y: y as u32,
        start_x: x0 as u32,
        end_x: x1 as u32,
        label: runs.len() as u32,
    }));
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

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestRoi {
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
    }

    impl ByteMaskRoiBounds for TestRoi {
        fn x0(&self) -> usize {
            self.x0
        }

        fn y0(&self) -> usize {
            self.y0
        }

        fn x1(&self) -> usize {
            self.x1
        }

        fn y1(&self) -> usize {
            self.y1
        }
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
    fn merges_same_row_runs_with_small_gap() {
        let mut runs = vec![
            ComponentRunSpan {
                y: 0,
                start_x: 1,
                end_x: 3,
                label: 7,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 5,
                end_x: 7,
                label: 8,
            },
            ComponentRunSpan {
                y: 0,
                start_x: 11,
                end_x: 12,
                label: 9,
            },
        ];
        let mut row_offsets = vec![0, 3];
        let mut scratch = ComponentRunGapCloseScratch::default();
        let report = ComponentRunGapCloser::new(ComponentRunGapCloseConfig { max_gap: 2 })
            .apply(
                ComponentRunGapCloseArgs {
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    width: 16,
                    height: 1,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 2);
        assert_eq!(row_offsets, vec![0, 2]);
        assert_eq!(
            runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 7,
                    label: 0
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 11,
                    end_x: 12,
                    label: 1
                },
            ]
        );
    }

    #[test]
    fn preserves_empty_rows() {
        let mut runs = vec![ComponentRunSpan {
            y: 1,
            start_x: 2,
            end_x: 4,
            label: 3,
        }];
        let mut row_offsets = vec![0, 0, 1];
        let mut scratch = ComponentRunGapCloseScratch::default();
        ComponentRunGapCloser::new(ComponentRunGapCloseConfig { max_gap: 1 })
            .apply(
                ComponentRunGapCloseArgs {
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                    width: 8,
                    height: 2,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(row_offsets, vec![0, 0, 1]);
        assert_eq!(runs[0].y, 1);
        assert_eq!(runs[0].label, 0);
    }

    #[test]
    fn closes_external_component_run_gaps_without_conversion() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 1,
                x1: 3,
                label: 7,
            },
            ExternalComponentRun {
                y: 0,
                x0: 5,
                x1: 7,
                label: 8,
            },
            ExternalComponentRun {
                y: 0,
                x0: 11,
                x1: 12,
                label: 9,
            },
        ];
        let mut row_offsets = vec![0, 3];
        let mut scratch = ComponentRunEntryGapCloseScratch::default();

        let report =
            ComponentRunEntryGapCloser::new(ComponentRunEntryGapCloseConfig { max_gap: 2 })
                .apply(
                    ComponentRunEntryGapCloseArgs {
                        runs: &mut runs,
                        row_offsets: &mut row_offsets,
                        width: 16,
                        height: 1,
                    },
                    &mut scratch,
                )
                .unwrap();

        assert_eq!(report.run_count, 2);
        assert_eq!(row_offsets, vec![0, 2]);
        assert_eq!(
            runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 7,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 11,
                    x1: 12,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn trace_foreground_run_gap_close_merges_destination_runs() {
        let mut runs = vec![
            ExternalComponentRun {
                y: 0,
                x0: 1,
                x1: 3,
                label: 7,
            },
            ExternalComponentRun {
                y: 0,
                x0: 5,
                x1: 7,
                label: 8,
            },
            ExternalComponentRun {
                y: 0,
                x0: 11,
                x1: 12,
                label: 9,
            },
        ];
        let mut row_offsets = vec![0, 3];
        let mut scratch = TraceForegroundRunGapCloseScratch::default();

        let report =
            TraceForegroundRunGapCloser::new(TraceForegroundRunGapCloseConfig { max_gap: 2 })
                .apply(
                    TraceForegroundRunGapCloseArgs {
                        runs: &mut runs,
                        row_offsets: &mut row_offsets,
                        width: 16,
                        height: 1,
                    },
                    &mut scratch,
                )
                .unwrap();

        assert_eq!(report.run_count, 2);
        assert_eq!(row_offsets, vec![0, 2]);
        assert_eq!(runs[0].x0, 1);
        assert_eq!(runs[0].x1, 7);
        assert_eq!(runs[0].label, 0);
        assert_eq!(runs[1].x0, 11);
        assert_eq!(runs[1].x1, 12);
        assert_eq!(runs[1].label, 1);
    }

    #[test]
    fn trace_current_byte_mask_gap_close_publishes_and_merges_runs() {
        let width = 12;
        let height = 1;
        let mut mask = vec![0; width * height];
        mask[1..3].fill(255);
        mask[5..7].fill(255);
        mask[10..11].fill(255);
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut scratch =
            TraceCurrentByteMaskGapClosePublishScratch::<ExternalComponentRun>::default();

        let report =
            TraceCurrentByteMaskGapClosePublisher::new(TraceCurrentByteMaskGapClosePublishConfig {
                max_gap: 2,
                foreground_is_nonzero: true,
            })
            .apply(
                TraceCurrentByteMaskGapClosePublishArgs {
                    mask: &mut mask,
                    width,
                    height,
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceCurrentByteMaskGapClosePublishReport {
                source_mask_pixels: 5,
                source_run_count: 3,
                mask_pixels: 7,
                run_count: 2,
            }
        );
        assert_eq!(row_offsets, vec![0, 2]);
        assert_eq!(
            runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 1,
                    x1: 7,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 10,
                    x1: 11,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn trace_current_byte_mask_roi_gap_close_clips_publishes_and_merges_runs() {
        let width = 12;
        let height = 1;
        let mut mask = vec![0; width * height];
        mask[1..3].fill(255);
        mask[5..7].fill(255);
        mask[10..11].fill(255);
        let rois = [TestRoi {
            x0: 0,
            y0: 0,
            x1: 8,
            y1: 1,
        }];
        let mut runs = Vec::new();
        let mut row_offsets = Vec::new();
        let mut scratch =
            TraceCurrentByteMaskRoiGapClosePublishScratch::<ExternalComponentRun>::default();

        let report = TraceCurrentByteMaskRoiGapClosePublisher::new(
            TraceCurrentByteMaskRoiGapClosePublishConfig {
                max_gap: 2,
                foreground_is_nonzero: true,
            },
        )
        .apply(
            TraceCurrentByteMaskRoiGapClosePublishArgs {
                mask: &mut mask,
                rois: rois.as_slice(),
                width,
                height,
                pad: 0,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceCurrentByteMaskRoiGapClosePublishReport {
                source_mask_pixels: 4,
                source_run_count: 2,
                mask_pixels: 6,
                run_count: 1,
            }
        );
        assert_eq!(row_offsets, vec![0, 1]);
        assert_eq!(
            runs,
            vec![ExternalComponentRun {
                y: 0,
                x0: 1,
                x1: 7,
                label: 0,
            }]
        );
    }
}
