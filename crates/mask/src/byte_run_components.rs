use crate::{
    ComponentRunSpan, ComponentRunSpanEntry, ComponentRunSpanFromEntry, EidosResult,
    TraceLabeledComponentRunPublishArgs, TraceLabeledComponentRunPublishScratch,
    TraceLabeledComponentRunPublisher,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskRunComponentsArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

pub type ByteMaskEntryRunComponentsArgs<'a> = ByteMaskRunComponentsArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRunComponentsConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRunComponentsReport {
    pub label_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRunComponentsScratch {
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

pub type ByteMaskEntryRunComponentsConfig = ByteMaskRunComponentsConfig;
pub type ByteMaskEntryRunComponentsReport = ByteMaskRunComponentsReport;
pub type ByteMaskEntryRunComponentsPublishConfig = ByteMaskRunComponentsConfig;
pub type ByteMaskEntryRunComponentsPublishReport = ByteMaskRunComponentsReport;
pub type TraceByteMaskRunComponentsPublishConfig = ByteMaskRunComponentsConfig;
pub type TraceByteMaskRunComponentsPublishReport = ByteMaskRunComponentsReport;
pub type TraceCurrentByteMaskRunComponentsPublishConfig = TraceByteMaskRunComponentsPublishConfig;
pub type TraceCurrentByteMaskRunComponentsPublishReport = TraceByteMaskRunComponentsPublishReport;

#[derive(Debug)]
pub struct ByteMaskEntryRunComponentsPublishArgs<'a, R> {
    pub mask: &'a [u8],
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
}

#[derive(Debug)]
pub struct TraceByteMaskRunComponentsPublishArgs<'a, R> {
    pub mask: &'a [u8],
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
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskRunComponentsPublishArgs<'a, R, RowRun> {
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteMaskEntryRunComponentsScratch<R> {
    pub parent: Vec<usize>,
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub x0: Vec<usize>,
    pub y0: Vec<usize>,
    pub x1: Vec<usize>,
    pub y1: Vec<usize>,
    pub pixels: Vec<usize>,
    components: ByteMaskRunComponentsScratch,
}

impl<R> Default for ByteMaskEntryRunComponentsScratch<R> {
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
            components: ByteMaskRunComponentsScratch::default(),
        }
    }
}

pub struct ByteMaskRunComponents {
    config: ByteMaskRunComponentsConfig,
}

pub struct ByteMaskEntryRunComponents {
    config: ByteMaskEntryRunComponentsConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteMaskEntryRunComponentsPublishScratch<R> {
    components: ByteMaskEntryRunComponentsScratch<R>,
}

impl<R> Default for ByteMaskEntryRunComponentsPublishScratch<R> {
    fn default() -> Self {
        Self {
            components: ByteMaskEntryRunComponentsScratch::default(),
        }
    }
}

pub struct ByteMaskEntryRunComponentsPublisher {
    config: ByteMaskEntryRunComponentsPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceByteMaskRunComponentsPublishScratch<R> {
    publish: ByteMaskEntryRunComponentsPublishScratch<R>,
}

impl<R> Default for TraceByteMaskRunComponentsPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: ByteMaskEntryRunComponentsPublishScratch::default(),
        }
    }
}

pub struct TraceByteMaskRunComponentsPublisher {
    config: TraceByteMaskRunComponentsPublishConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskRunComponentsPublishScratch<R> {
    publish: TraceByteMaskRunComponentsPublishScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskRunComponentsPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: TraceByteMaskRunComponentsPublishScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskRunComponentsPublisher {
    config: TraceCurrentByteMaskRunComponentsPublishConfig,
}

#[derive(Debug)]
pub struct TraceCurrentByteMaskForegroundComponentsPublishArgs<'a, R, RowRun> {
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskForegroundComponentsPublishConfig {
    pub foreground_is_nonzero: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceCurrentByteMaskForegroundComponentsPublishReport {
    pub label_count: usize,
    pub source_run_count: usize,
    pub mask_pixels: usize,
    pub active_components: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceCurrentByteMaskForegroundComponentsPublishScratch<R> {
    components: TraceCurrentByteMaskRunComponentsPublishScratch<R>,
    publish: TraceLabeledComponentRunPublishScratch<R>,
}

impl<R> Default for TraceCurrentByteMaskForegroundComponentsPublishScratch<R> {
    fn default() -> Self {
        Self {
            components: TraceCurrentByteMaskRunComponentsPublishScratch::default(),
            publish: TraceLabeledComponentRunPublishScratch::default(),
        }
    }
}

pub struct TraceCurrentByteMaskForegroundComponentsPublisher {
    config: TraceCurrentByteMaskForegroundComponentsPublishConfig,
}

impl ByteMaskRunComponents {
    pub fn new(config: ByteMaskRunComponentsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRunComponentsConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskRunComponentsArgs<'_>,
        scratch: &mut ByteMaskRunComponentsScratch,
    ) -> EidosResult<ByteMaskRunComponentsReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask run components dimensions exceed run coordinates",
            });
        }
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask run components source is smaller than dimensions",
            });
        }

        scratch.parent.clear();
        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        scratch.prev_runs.clear();
        scratch.curr_runs.clear();

        for y in 0..args.height {
            scratch.row_offsets[y] = scratch.runs.len();
            scratch.curr_runs.clear();
            let row = &args.mask[y * args.width..(y + 1) * args.width];
            let mut x = 0usize;
            let mut prev_start = 0usize;
            while let Some((x0, x1)) = next_mask_run(row, &mut x, self.config.foreground_is_nonzero)
            {
                let label = scratch.parent.len();
                scratch.parent.push(label);
                while prev_start < scratch.prev_runs.len()
                    && scratch.prev_runs[prev_start].end_x < x0 as u32
                {
                    prev_start += 1;
                }
                let mut prev_index = prev_start;
                while prev_index < scratch.prev_runs.len()
                    && scratch.prev_runs[prev_index].start_x <= x1 as u32
                {
                    let prev = scratch.prev_runs[prev_index];
                    if prev.end_x >= x0 as u32 && x1 as u32 >= prev.start_x {
                        cc_union(&mut scratch.parent, label, prev.label as usize);
                    }
                    prev_index += 1;
                }
                let run = ComponentRunSpan {
                    y: y as u32,
                    start_x: x0 as u32,
                    end_x: x1 as u32,
                    label: label as u32,
                };
                scratch.curr_runs.push(run);
                scratch.runs.push(run);
            }
            scratch.prev_runs.clear();
            core::mem::swap(&mut scratch.prev_runs, &mut scratch.curr_runs);
        }
        scratch.row_offsets[args.height] = scratch.runs.len();

        let labels = scratch.parent.len();
        scratch.x0.resize(labels, args.width);
        scratch.y0.resize(labels, args.height);
        scratch.x1.resize(labels, 0);
        scratch.y1.resize(labels, 0);
        scratch.pixels.resize(labels, 0);
        scratch.x0[..labels].fill(args.width);
        scratch.y0[..labels].fill(args.height);
        scratch.x1[..labels].fill(0);
        scratch.y1[..labels].fill(0);
        scratch.pixels[..labels].fill(0);

        for run_index in 0..scratch.runs.len() {
            let run = scratch.runs[run_index];
            let root = cc_find(&mut scratch.parent, run.label as usize);
            scratch.runs[run_index].label = root as u32;
            scratch.x0[root] = scratch.x0[root].min(run.start_x as usize);
            scratch.y0[root] = scratch.y0[root].min(run.y as usize);
            scratch.x1[root] = scratch.x1[root].max(run.end_x as usize);
            scratch.y1[root] = scratch.y1[root].max(run.y as usize + 1);
            scratch.pixels[root] += (run.end_x - run.start_x) as usize;
        }

        Ok(ByteMaskRunComponentsReport {
            label_count: labels,
            run_count: scratch.runs.len(),
        })
    }
}

impl ByteMaskEntryRunComponents {
    pub fn new(config: ByteMaskEntryRunComponentsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskEntryRunComponentsConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: ByteMaskEntryRunComponentsArgs<'_>,
        scratch: &mut ByteMaskEntryRunComponentsScratch<R>,
    ) -> EidosResult<ByteMaskEntryRunComponentsReport> {
        let report =
            ByteMaskRunComponents::new(self.config).apply(args, &mut scratch.components)?;

        scratch.parent.clear();
        scratch.parent.extend_from_slice(&scratch.components.parent);
        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .components
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(&scratch.components.row_offsets);
        scratch.x0.clear();
        scratch.x0.extend_from_slice(&scratch.components.x0);
        scratch.y0.clear();
        scratch.y0.extend_from_slice(&scratch.components.y0);
        scratch.x1.clear();
        scratch.x1.extend_from_slice(&scratch.components.x1);
        scratch.y1.clear();
        scratch.y1.extend_from_slice(&scratch.components.y1);
        scratch.pixels.clear();
        scratch.pixels.extend_from_slice(&scratch.components.pixels);

        Ok(report)
    }
}

impl ByteMaskEntryRunComponentsPublisher {
    pub fn new(config: ByteMaskEntryRunComponentsPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskEntryRunComponentsPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry + Copy>(
        &self,
        args: ByteMaskEntryRunComponentsPublishArgs<'_, R>,
        scratch: &mut ByteMaskEntryRunComponentsPublishScratch<R>,
    ) -> EidosResult<ByteMaskEntryRunComponentsPublishReport> {
        let report = ByteMaskEntryRunComponents::new(self.config).apply(
            ByteMaskEntryRunComponentsArgs {
                mask: args.mask,
                width: args.width,
                height: args.height,
            },
            &mut scratch.components,
        )?;

        let labels = report.label_count;
        args.parent.clear();
        args.parent
            .extend_from_slice(scratch.components.parent.as_slice());
        args.runs.clear();
        args.runs.extend(scratch.components.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.components.row_offsets.as_slice());
        args.x0.resize(labels, args.width);
        args.y0.resize(labels, args.height);
        args.x1.resize(labels, 0);
        args.y1.resize(labels, 0);
        args.pixels.resize(labels, 0);
        args.x0[..labels].copy_from_slice(&scratch.components.x0[..labels]);
        args.y0[..labels].copy_from_slice(&scratch.components.y0[..labels]);
        args.x1[..labels].copy_from_slice(&scratch.components.x1[..labels]);
        args.y1[..labels].copy_from_slice(&scratch.components.y1[..labels]);
        args.pixels[..labels].copy_from_slice(&scratch.components.pixels[..labels]);

        Ok(report)
    }
}

impl Default for ByteMaskEntryRunComponentsPublisher {
    fn default() -> Self {
        Self::new(ByteMaskEntryRunComponentsPublishConfig::default())
    }
}

impl TraceByteMaskRunComponentsPublisher {
    pub fn new(config: TraceByteMaskRunComponentsPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskRunComponentsPublishConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry + Copy>(
        &self,
        args: TraceByteMaskRunComponentsPublishArgs<'_, R>,
        scratch: &mut TraceByteMaskRunComponentsPublishScratch<R>,
    ) -> EidosResult<TraceByteMaskRunComponentsPublishReport> {
        ByteMaskEntryRunComponentsPublisher::new(ByteMaskEntryRunComponentsPublishConfig {
            foreground_is_nonzero: self.config.foreground_is_nonzero,
        })
        .apply(
            ByteMaskEntryRunComponentsPublishArgs {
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
            },
            &mut scratch.publish,
        )
    }
}

impl Default for TraceByteMaskRunComponentsPublisher {
    fn default() -> Self {
        Self::new(TraceByteMaskRunComponentsPublishConfig::default())
    }
}

impl TraceCurrentByteMaskRunComponentsPublisher {
    pub fn new(config: TraceCurrentByteMaskRunComponentsPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskRunComponentsPublishConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentByteMaskRunComponentsPublishArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentByteMaskRunComponentsPublishScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskRunComponentsPublishReport>
    where
        R: ComponentRunSpanFromEntry + Copy,
    {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            args.mask.resize(pixels, 0);
        }
        let report = TraceByteMaskRunComponentsPublisher::new(self.config).apply(
            TraceByteMaskRunComponentsPublishArgs {
                mask: args.mask.as_slice(),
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
            },
            &mut scratch.publish,
        )?;
        args.previous_runs.clear();
        args.current_runs.clear();
        Ok(report)
    }
}

impl Default for TraceCurrentByteMaskRunComponentsPublisher {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskRunComponentsPublishConfig::default())
    }
}

impl TraceCurrentByteMaskForegroundComponentsPublisher {
    pub fn new(config: TraceCurrentByteMaskForegroundComponentsPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCurrentByteMaskForegroundComponentsPublishConfig {
        self.config
    }

    pub fn apply<R, RowRun>(
        &self,
        args: TraceCurrentByteMaskForegroundComponentsPublishArgs<'_, R, RowRun>,
        scratch: &mut TraceCurrentByteMaskForegroundComponentsPublishScratch<R>,
    ) -> EidosResult<TraceCurrentByteMaskForegroundComponentsPublishReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry + Copy,
    {
        let components = TraceCurrentByteMaskRunComponentsPublisher::new(
            TraceCurrentByteMaskRunComponentsPublishConfig {
                foreground_is_nonzero: self.config.foreground_is_nonzero,
            },
        )
        .apply(
            TraceCurrentByteMaskRunComponentsPublishArgs {
                mask: &mut *args.mask,
                width: args.width,
                height: args.height,
                parent: args.parent,
                runs: &mut *args.runs,
                row_offsets: args.row_offsets,
                x0: args.x0,
                y0: args.y0,
                x1: args.x1,
                y1: args.y1,
                pixels: &mut *args.pixels,
                previous_runs: args.previous_runs,
                current_runs: args.current_runs,
            },
            &mut scratch.components,
        )?;

        let published = TraceLabeledComponentRunPublisher::default().apply(
            TraceLabeledComponentRunPublishArgs {
                runs: args.runs.as_slice(),
                component_pixels: &args.pixels[..components.label_count],
                active_labels: args.active_labels,
                published_runs: args.published_runs,
            },
            &mut scratch.publish,
        )?;

        Ok(TraceCurrentByteMaskForegroundComponentsPublishReport {
            label_count: components.label_count,
            source_run_count: components.run_count,
            mask_pixels: published.mask_pixels,
            active_components: published.active_components,
            run_count: published.run_count,
        })
    }
}

impl Default for TraceCurrentByteMaskForegroundComponentsPublisher {
    fn default() -> Self {
        Self::new(TraceCurrentByteMaskForegroundComponentsPublishConfig::default())
    }
}

impl Default for ByteMaskEntryRunComponents {
    fn default() -> Self {
        Self::new(ByteMaskEntryRunComponentsConfig::default())
    }
}

fn next_mask_run(row: &[u8], x: &mut usize, foreground_is_nonzero: bool) -> Option<(usize, usize)> {
    while *x < row.len() && ((row[*x] != 0) != foreground_is_nonzero) {
        *x += 1;
    }
    if *x >= row.len() {
        return None;
    }
    let x0 = *x;
    while *x < row.len() && ((row[*x] != 0) == foreground_is_nonzero) {
        *x += 1;
    }
    Some((x0, *x))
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

fn cc_union(parent: &mut [usize], a: usize, b: usize) {
    let root_a = cc_find(parent, a);
    let root_b = cc_find(parent, b);
    if root_a != root_b {
        parent[root_b] = root_a;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_connected_foreground_runs_and_bounds() {
        let mask = vec![255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0];
        let mut scratch = ByteMaskRunComponentsScratch::default();
        let report = ByteMaskRunComponents::new(ByteMaskRunComponentsConfig {
            foreground_is_nonzero: true,
        })
        .apply(
            ByteMaskRunComponentsArgs {
                mask: &mask,
                width: 5,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(report.label_count, 3);
        assert_eq!(scratch.row_offsets, vec![0, 1, 2, 3]);
        let root = scratch.runs[1].label as usize;
        assert_eq!(scratch.runs[2].label as usize, root);
        assert_eq!(scratch.x0[root], 0);
        assert_eq!(scratch.y0[root], 0);
        assert_eq!(scratch.x1[root], 2);
        assert_eq!(scratch.y1[root], 3);
        assert_eq!(scratch.pixels[root], 5);
    }

    #[test]
    fn labels_zero_runs_when_foreground_is_zero() {
        let mask = vec![255, 0, 0, 255];
        let mut scratch = ByteMaskRunComponentsScratch::default();
        let report = ByteMaskRunComponents::new(ByteMaskRunComponentsConfig {
            foreground_is_nonzero: false,
        })
        .apply(
            ByteMaskRunComponentsArgs {
                mask: &mask,
                width: 4,
                height: 1,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.run_count, 1);
        assert_eq!(scratch.runs[0].start_x, 1);
        assert_eq!(scratch.runs[0].end_x, 3);
        assert_eq!(scratch.pixels[scratch.runs[0].label as usize], 2);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExternalComponentRun {
        y: u32,
        x0: u32,
        x1: u32,
        label: u32,
    }

    impl ComponentRunSpanFromEntry for ExternalComponentRun {
        fn from_component_run_span(run: ComponentRunSpan) -> Self {
            Self {
                y: run.y,
                x0: run.start_x,
                x1: run.end_x,
                label: run.label,
            }
        }
    }

    impl ComponentRunSpanEntry for ExternalComponentRun {
        fn component_y(self) -> usize {
            self.y as usize
        }

        fn component_x0(self) -> usize {
            self.x0 as usize
        }

        fn component_x1(self) -> usize {
            self.x1 as usize
        }

        fn component_label(self) -> usize {
            self.label as usize
        }
    }

    #[test]
    fn labels_external_foreground_runs_and_bounds() {
        let mask = vec![255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0];
        let mut scratch = ByteMaskEntryRunComponentsScratch::<ExternalComponentRun>::default();
        let report = ByteMaskEntryRunComponents::new(ByteMaskEntryRunComponentsConfig {
            foreground_is_nonzero: true,
        })
        .apply(
            ByteMaskEntryRunComponentsArgs {
                mask: &mask,
                width: 5,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(report.label_count, 3);
        assert_eq!(scratch.row_offsets, vec![0, 1, 2, 3]);
        let root = scratch.runs[1].label as usize;
        assert_eq!(scratch.runs[2].label as usize, root);
        assert_eq!(scratch.runs[1].x0, 0);
        assert_eq!(scratch.runs[1].x1, 2);
        assert_eq!(scratch.x0[root], 0);
        assert_eq!(scratch.y0[root], 0);
        assert_eq!(scratch.x1[root], 2);
        assert_eq!(scratch.y1[root], 3);
        assert_eq!(scratch.pixels[root], 5);
    }

    #[test]
    fn trace_byte_mask_run_components_publishes_labels_and_bounds() {
        let mask = vec![255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0];
        let mut parent = Vec::new();
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch =
            TraceByteMaskRunComponentsPublishScratch::<ExternalComponentRun>::default();

        let report =
            TraceByteMaskRunComponentsPublisher::new(TraceByteMaskRunComponentsPublishConfig {
                foreground_is_nonzero: true,
            })
            .apply(
                TraceByteMaskRunComponentsPublishArgs {
                    mask: &mask,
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.run_count, 3);
        assert_eq!(row_offsets, vec![0, 1, 2, 3]);
        let root = runs[1].label as usize;
        assert_eq!(runs[2].label as usize, root);
        assert_eq!(parent[root], root);
        assert_eq!(x0[root], 0);
        assert_eq!(y0[root], 0);
        assert_eq!(x1[root], 2);
        assert_eq!(y1[root], 3);
        assert_eq!(pixels[root], 5);
    }

    #[test]
    fn trace_current_byte_mask_run_components_resizes_and_clears_row_scratch() {
        let mut mask = vec![255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0];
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
        let mut scratch =
            TraceCurrentByteMaskRunComponentsPublishScratch::<ExternalComponentRun>::default();

        let report = TraceCurrentByteMaskRunComponentsPublisher::new(
            TraceCurrentByteMaskRunComponentsPublishConfig {
                foreground_is_nonzero: true,
            },
        )
        .apply(
            TraceCurrentByteMaskRunComponentsPublishArgs {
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

        assert_eq!(mask.len(), 20);
        assert_eq!(report.run_count, 3);
        assert_eq!(row_offsets, vec![0, 1, 2, 3, 3]);
        assert!(previous_runs.is_empty());
        assert!(current_runs.is_empty());
    }

    #[test]
    fn trace_current_byte_mask_foreground_components_publishes_active_runs() {
        let mut mask = vec![255, 0, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0];
        let mut parent = Vec::new();
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut previous_runs = Vec::<ExternalComponentRun>::new();
        let mut current_runs = Vec::<ExternalComponentRun>::new();
        let mut active_labels = Vec::new();
        let mut published_runs = Vec::new();
        let mut scratch = TraceCurrentByteMaskForegroundComponentsPublishScratch::<
            ExternalComponentRun,
        >::default();

        let report = TraceCurrentByteMaskForegroundComponentsPublisher::new(
            TraceCurrentByteMaskForegroundComponentsPublishConfig {
                foreground_is_nonzero: true,
            },
        )
        .apply(
            TraceCurrentByteMaskForegroundComponentsPublishArgs {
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
                published_runs: &mut published_runs,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceCurrentByteMaskForegroundComponentsPublishReport {
                label_count: 3,
                source_run_count: 3,
                mask_pixels: 5,
                active_components: 1,
                run_count: 3,
            }
        );
        assert_eq!(published_runs, runs);
        assert_eq!(active_labels, vec![0, 0, 1]);
    }
}
