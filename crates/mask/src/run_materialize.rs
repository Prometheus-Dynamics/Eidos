//! Crate-private helpers of the kept run families (run gap close,
//! bitmask runs), restored from dev; not part of the public API.
#![allow(unused_imports)]
use crate::*;
use eidos_core::EidosError;
use eidos_core::prelude::*;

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

#[derive(Debug)]
pub struct TraceCurrentByteMaskRunPublishArgs<'a, R> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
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

pub type TraceCurrentByteMaskRoiRunPublishReport = TraceByteMaskRoiRunPublishReport;

pub struct TraceByteMaskRoiRunPublisher;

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

pub type TraceCurrentByteMaskRunPublishReport = TraceByteMaskRunPublishReport;

pub struct TraceByteMaskRunPublisher;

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

#[derive(Debug)]
pub struct TraceByteMaskRunPublishArgs<'a, R> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub foreground_is_nonzero: bool,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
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

pub type TraceByteMaskRoiRunPublishReport = ByteMaskEntryRoiComponentRunPublishReport;

pub type ByteMaskEntryRoiComponentRunPublishConfig = ByteMaskRoiComponentRunMaterializeConfig;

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

pub type TraceByteMaskRunPublishReport = ByteMaskEntryComponentRunPublishReport;

pub type ByteMaskEntryComponentRunPublishConfig = ByteMaskComponentRunMaterializeConfig;

#[derive(Debug)]
pub struct ByteMaskEntryComponentRunPublishArgs<'a, R> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

pub struct ByteMaskEntryRoiComponentRunPublisher {
    config: ByteMaskEntryRoiComponentRunPublishConfig,
}

impl ByteMaskEntryRoiComponentRunPublisher {
    pub fn new(config: ByteMaskEntryRoiComponentRunPublishConfig) -> Self {
        Self { config }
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

pub struct ByteMaskEntryComponentRunPublisher {
    config: ByteMaskEntryComponentRunPublishConfig,
}

impl ByteMaskEntryComponentRunPublisher {
    pub fn new(config: ByteMaskEntryComponentRunPublishConfig) -> Self {
        Self { config }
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

pub type ByteMaskEntryRoiComponentRunPublishReport = ByteMaskRoiComponentRunMaterializeReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiComponentRunMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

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

pub type ByteMaskEntryComponentRunPublishReport = ByteMaskComponentRunMaterializeReport;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRunMaterializeConfig {
    pub foreground_is_nonzero: bool,
}

pub type ByteMaskEntryRoiComponentRunMaterializeArgs<'a, R> =
    ByteMaskRoiComponentRunMaterializeArgs<'a, R>;

pub type ByteMaskEntryComponentRunMaterializeConfig = ByteMaskComponentRunMaterializeConfig;

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskEntryComponentRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

pub struct ByteMaskEntryRoiComponentRunMaterializer {
    config: ByteMaskEntryRoiComponentRunMaterializeConfig,
}

impl ByteMaskEntryRoiComponentRunMaterializer {
    pub fn new(config: ByteMaskEntryRoiComponentRunMaterializeConfig) -> Self {
        Self { config }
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

pub struct ByteMaskEntryComponentRunMaterializer {
    config: ByteMaskEntryComponentRunMaterializeConfig,
}

impl ByteMaskEntryComponentRunMaterializer {
    pub fn new(config: ByteMaskEntryComponentRunMaterializeConfig) -> Self {
        Self { config }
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiComponentRunMaterializeScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    intervals: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiComponentRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRunMaterializeScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskComponentRunMaterializeReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskRoiComponentRunMaterializeArgs<'a, R> {
    pub mask: &'a [u8],
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
}

pub type ByteMaskEntryRoiComponentRunMaterializeConfig = ByteMaskRoiComponentRunMaterializeConfig;

pub type ByteMaskEntryRoiComponentRunMaterializeReport = ByteMaskRoiComponentRunMaterializeReport;

pub type ByteMaskEntryComponentRunMaterializeReport = ByteMaskComponentRunMaterializeReport;

#[derive(Clone, Copy, Debug)]
pub struct ByteMaskComponentRunMaterializeArgs<'a> {
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

pub struct ByteMaskRoiComponentRunMaterializer {
    config: ByteMaskRoiComponentRunMaterializeConfig,
}

impl ByteMaskRoiComponentRunMaterializer {
    pub fn new(config: ByteMaskRoiComponentRunMaterializeConfig) -> Self {
        Self { config }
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

pub struct ByteMaskComponentRunMaterializer {
    config: ByteMaskComponentRunMaterializeConfig,
}

impl ByteMaskComponentRunMaterializer {
    pub fn new(config: ByteMaskComponentRunMaterializeConfig) -> Self {
        Self { config }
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

pub(crate) fn append_mask_interval_component_runs(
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

pub(crate) fn append_mask_row_component_runs(
    row: &[u8],
    y: usize,
    foreground_is_nonzero: bool,
    runs: &mut Vec<ComponentRunSpan>,
) -> usize {
    append_mask_interval_component_runs(row, y, 0, foreground_is_nonzero, runs)
}

#[inline(always)]
pub(crate) fn is_foreground(value: u8, foreground_is_nonzero: bool) -> bool {
    if foreground_is_nonzero {
        value != 0
    } else {
        value == 0
    }
}
