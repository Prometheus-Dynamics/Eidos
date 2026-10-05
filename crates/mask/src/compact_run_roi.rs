use crate::{ByteMaskRoi, ByteMaskRoiBounds, CompactRunImage};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CompactRunRoiStatsArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiStatsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiStatsReport {
    pub bounds: Option<ByteMaskRoi>,
    pub pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiStatsScratch;

pub struct CompactRunRoiStatsCollector {
    config: CompactRunRoiStatsConfig,
}

#[derive(Debug)]
pub struct CompactRunForegroundRoiArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunForegroundRoiConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunForegroundRoiReport {
    pub bounds: Option<ByteMaskRoi>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunForegroundRoiScratch;

pub struct CompactRunForegroundRoiFinder {
    config: CompactRunForegroundRoiConfig,
}

pub type CompactRunForegroundRoiCleanArgs<'a> = CompactRunForegroundRoiArgs<'a>;
pub type CompactRunForegroundRoiCleanConfig = CompactRunForegroundRoiConfig;
pub type CompactRunForegroundRoiCleanReport = CompactRunForegroundRoiReport;
pub type CompactRunForegroundRoiCleanScratch = CompactRunForegroundRoiScratch;

pub struct CompactRunForegroundRoiCleaner {
    finder: CompactRunForegroundRoiFinder,
}

#[derive(Debug)]
pub struct CompactRunRoiLptOrderArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub rois: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactRunRoiLptWeightMode {
    Area,
    DynamicWork,
    ForegroundPixels,
    RunWeight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactRunRoiLptOrderConfig {
    pub weight_mode: CompactRunRoiLptWeightMode,
    pub tie_break: CompactRunRoiLptTieBreak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactRunRoiLptTieBreak {
    AreaThenYThenX,
    AreaThenYThenSerpentineX,
    XThenY,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiLptOrderReport {
    pub roi_count: usize,
    pub total_weight: usize,
    pub total_mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiLptOrderScratch {
    stats: CompactRunRoiStatsScratch,
}

pub struct CompactRunRoiLptOrderBuilder {
    config: CompactRunRoiLptOrderConfig,
}

pub type CompactRunRoiLptOrderCleanArgs<'a, R> = CompactRunRoiLptOrderArgs<'a, R>;
pub type CompactRunRoiLptOrderCleanConfig = CompactRunRoiLptOrderConfig;
pub type CompactRunRoiLptOrderCleanReport = CompactRunRoiLptOrderReport;
pub type CompactRunRoiLptOrderCleanScratch = CompactRunRoiLptOrderScratch;

pub struct CompactRunRoiLptOrderCleaner {
    config: CompactRunRoiLptOrderCleanConfig,
}

#[derive(Debug)]
pub struct CompactRunRoiLptTwoWayAssignArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub rois: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactRunRoiLptTwoWayAssignConfig {
    pub weight_mode: CompactRunRoiLptWeightMode,
    pub tie_break: CompactRunRoiLptTieBreak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiLptTwoWayAssignReport {
    pub left_count: usize,
    pub right_count: usize,
    pub left_load: usize,
    pub right_load: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiLptTwoWayAssignScratch {
    order: CompactRunRoiLptOrderScratch,
}

pub struct CompactRunRoiLptTwoWayAssigner {
    config: CompactRunRoiLptTwoWayAssignConfig,
}

pub type CompactRunRoiLptTwoWayAssignCleanArgs<'a, R> = CompactRunRoiLptTwoWayAssignArgs<'a, R>;
pub type CompactRunRoiLptTwoWayAssignCleanConfig = CompactRunRoiLptTwoWayAssignConfig;
pub type CompactRunRoiLptTwoWayAssignCleanReport = CompactRunRoiLptTwoWayAssignReport;
pub type CompactRunRoiLptTwoWayAssignCleanScratch = CompactRunRoiLptTwoWayAssignScratch;

pub struct CompactRunRoiLptTwoWayAssignCleaner {
    config: CompactRunRoiLptTwoWayAssignCleanConfig,
}

#[derive(Debug)]
pub struct CompactRunRoiLptNWayAssignArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub rois: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
    pub worker_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactRunRoiLptNWayAssignConfig {
    pub weight_mode: CompactRunRoiLptWeightMode,
    pub tie_break: CompactRunRoiLptTieBreak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiLptNWayAssignReport {
    pub worker_count: usize,
    pub roi_count: usize,
    pub total_weight: usize,
    pub total_mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiLptNWayAssignScratch {
    order: CompactRunRoiLptOrderScratch,
    loads: Vec<usize>,
}

pub struct CompactRunRoiLptNWayAssigner {
    config: CompactRunRoiLptNWayAssignConfig,
}

pub type CompactRunRoiLptNWayAssignCleanArgs<'a, R> = CompactRunRoiLptNWayAssignArgs<'a, R>;
pub type CompactRunRoiLptNWayAssignCleanConfig = CompactRunRoiLptNWayAssignConfig;
pub type CompactRunRoiLptNWayAssignCleanReport = CompactRunRoiLptNWayAssignReport;
pub type CompactRunRoiLptNWayAssignCleanScratch = CompactRunRoiLptNWayAssignScratch;

pub struct CompactRunRoiLptNWayAssignCleaner {
    config: CompactRunRoiLptNWayAssignCleanConfig,
}

#[derive(Debug)]
pub struct AreaRoiLptOrderArgs<'a, R> {
    pub rois: &'a [R],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaRoiLptOrderConfig {
    pub tie_break: CompactRunRoiLptTieBreak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AreaRoiLptOrderReport {
    pub roi_count: usize,
    pub total_weight: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AreaRoiLptOrderScratch {
    inner: CompactRunRoiLptOrderScratch,
    empty_runs: CompactRunImage,
    mask_pixels: Vec<usize>,
}

pub struct AreaRoiLptOrderBuilder {
    config: AreaRoiLptOrderConfig,
}

pub type AreaRoiLptOrderCleanArgs<'a, R> = AreaRoiLptOrderArgs<'a, R>;
pub type AreaRoiLptOrderCleanConfig = AreaRoiLptOrderConfig;
pub type AreaRoiLptOrderCleanReport = AreaRoiLptOrderReport;
pub type AreaRoiLptOrderCleanScratch = AreaRoiLptOrderScratch;

pub struct AreaRoiLptOrderCleaner {
    config: AreaRoiLptOrderCleanConfig,
}

#[derive(Debug)]
pub struct AreaRoiLptTwoWayAssignArgs<'a, R> {
    pub rois: &'a [R],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaRoiLptTwoWayAssignConfig {
    pub tie_break: CompactRunRoiLptTieBreak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AreaRoiLptTwoWayAssignReport {
    pub left_count: usize,
    pub right_count: usize,
    pub left_load: usize,
    pub right_load: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AreaRoiLptTwoWayAssignScratch {
    inner: CompactRunRoiLptTwoWayAssignScratch,
    empty_runs: CompactRunImage,
}

pub struct AreaRoiLptTwoWayAssigner {
    config: AreaRoiLptTwoWayAssignConfig,
}

pub type AreaRoiLptTwoWayAssignCleanArgs<'a, R> = AreaRoiLptTwoWayAssignArgs<'a, R>;
pub type AreaRoiLptTwoWayAssignCleanConfig = AreaRoiLptTwoWayAssignConfig;
pub type AreaRoiLptTwoWayAssignCleanReport = AreaRoiLptTwoWayAssignReport;
pub type AreaRoiLptTwoWayAssignCleanScratch = AreaRoiLptTwoWayAssignScratch;

pub struct AreaRoiLptTwoWayAssignCleaner {
    config: AreaRoiLptTwoWayAssignCleanConfig,
}

#[derive(Debug)]
pub struct AreaRoiLptNWayAssignArgs<'a, R> {
    pub rois: &'a [R],
    pub worker_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaRoiLptNWayAssignConfig {
    pub tie_break: CompactRunRoiLptTieBreak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AreaRoiLptNWayAssignReport {
    pub worker_count: usize,
    pub roi_count: usize,
    pub total_weight: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AreaRoiLptNWayAssignScratch {
    inner: CompactRunRoiLptNWayAssignScratch,
    empty_runs: CompactRunImage,
}

pub struct AreaRoiLptNWayAssigner {
    config: AreaRoiLptNWayAssignConfig,
}

pub type AreaRoiLptNWayAssignCleanArgs<'a, R> = AreaRoiLptNWayAssignArgs<'a, R>;
pub type AreaRoiLptNWayAssignCleanConfig = AreaRoiLptNWayAssignConfig;
pub type AreaRoiLptNWayAssignCleanReport = AreaRoiLptNWayAssignReport;
pub type AreaRoiLptNWayAssignCleanScratch = AreaRoiLptNWayAssignScratch;

pub struct AreaRoiLptNWayAssignCleaner {
    config: AreaRoiLptNWayAssignCleanConfig,
}

#[derive(Debug)]
pub struct CompactRunRoiTraceSelectArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
    pub min_pixels: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactRunRoiTraceSelectConfig {
    pub crop_foreground: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiTraceSelectReport {
    pub roi: Option<ByteMaskRoi>,
    pub pixels: usize,
    pub accepted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiTraceSelectScratch {
    stats: CompactRunRoiStatsScratch,
    min_pixels: CompactRunRoiMinPixelsScratch,
}

pub struct CompactRunRoiTraceSelector {
    config: CompactRunRoiTraceSelectConfig,
}

impl CompactRunRoiStatsCollector {
    pub fn new(config: CompactRunRoiStatsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiStatsConfig {
        self.config
    }

    pub fn collect<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiStatsArgs<'_, R>,
        _scratch: &mut CompactRunRoiStatsScratch,
    ) -> CompactRunRoiStatsReport {
        let x0 = args.roi.x0().min(args.frame_width);
        let x1 = args.roi.x1().min(args.frame_width);
        let y0 = args.roi.y0().min(args.frame_height);
        let y1 = args
            .roi
            .y1()
            .min(args.frame_height)
            .min(args.runs.height() as usize);
        if x0 >= x1 || y0 >= y1 {
            return CompactRunRoiStatsReport::default();
        }

        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let mut min_x = x1;
        let mut max_x = x0;
        let mut min_y = y1;
        let mut max_y = y0;
        let mut pixels = 0usize;
        let mut run_count = 0usize;

        for y in y0..y1 {
            let row_runs = &all_runs[row_offsets[y]..row_offsets[y + 1]];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            for run in &row_runs[first..] {
                let run_x0 = run.start_x as usize;
                if run_x0 >= x1 {
                    break;
                }
                let clipped_x0 = run_x0.max(x0);
                let clipped_x1 = (run.end_x as usize).min(x1);
                if clipped_x0 >= clipped_x1 {
                    continue;
                }
                min_x = min_x.min(clipped_x0);
                max_x = max_x.max(clipped_x1);
                min_y = min_y.min(y);
                max_y = max_y.max(y.saturating_add(1));
                pixels = pixels.saturating_add(clipped_x1 - clipped_x0);
                run_count = run_count.saturating_add(1);
            }
        }

        CompactRunRoiStatsReport {
            bounds: (pixels > 0 && min_x < max_x && min_y < max_y).then_some(ByteMaskRoi {
                x0: min_x,
                y0: min_y,
                x1: max_x,
                y1: max_y,
            }),
            pixels,
            run_count,
        }
    }
}

impl Default for CompactRunRoiStatsCollector {
    fn default() -> Self {
        Self::new(CompactRunRoiStatsConfig)
    }
}

impl CompactRunForegroundRoiFinder {
    pub fn new(config: CompactRunForegroundRoiConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunForegroundRoiConfig {
        self.config
    }

    pub fn find(
        &self,
        args: CompactRunForegroundRoiArgs<'_>,
        _scratch: &mut CompactRunForegroundRoiScratch,
    ) -> CompactRunForegroundRoiReport {
        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let max_rows = args.frame_height.min(args.runs.height() as usize);
        let mut x0 = args.frame_width;
        let mut y0 = args.frame_height;
        let mut x1 = 0usize;
        let mut y1 = 0usize;
        for y in 0..max_rows {
            let start = row_offsets[y];
            let end = row_offsets[y + 1];
            if start == end {
                continue;
            }
            y0 = y0.min(y);
            y1 = y.saturating_add(1);
            for run in &all_runs[start..end] {
                x0 = x0.min(run.start_x as usize);
                x1 = x1.max(run.end_x as usize);
            }
        }

        CompactRunForegroundRoiReport {
            bounds: (x0 < x1 && y0 < y1).then_some(ByteMaskRoi {
                x0: x0.min(args.frame_width),
                y0: y0.min(args.frame_height),
                x1: x1.min(args.frame_width),
                y1: y1.min(args.frame_height),
            }),
        }
    }
}

impl Default for CompactRunForegroundRoiFinder {
    fn default() -> Self {
        Self::new(CompactRunForegroundRoiConfig)
    }
}

impl CompactRunForegroundRoiCleaner {
    pub fn new(config: CompactRunForegroundRoiCleanConfig) -> Self {
        Self {
            finder: CompactRunForegroundRoiFinder::new(config),
        }
    }

    pub fn config(&self) -> CompactRunForegroundRoiCleanConfig {
        self.finder.config()
    }

    pub fn find(
        &self,
        args: CompactRunForegroundRoiCleanArgs<'_>,
        scratch: &mut CompactRunForegroundRoiCleanScratch,
    ) -> CompactRunForegroundRoiCleanReport {
        self.finder.find(args, scratch)
    }
}

impl Default for CompactRunForegroundRoiCleaner {
    fn default() -> Self {
        Self::new(CompactRunForegroundRoiConfig)
    }
}

impl CompactRunRoiLptOrderBuilder {
    pub fn new(config: CompactRunRoiLptOrderConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiLptOrderConfig {
        self.config
    }

    pub fn build_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptOrderArgs<'_, R>,
        scratch: &mut CompactRunRoiLptOrderScratch,
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
        mask_pixels: &mut Vec<usize>,
    ) -> CompactRunRoiLptOrderReport {
        order.clear();
        order.extend(0..args.rois.len());
        weights.clear();
        weights.resize(args.rois.len(), 0);
        mask_pixels.clear();
        mask_pixels.resize(args.rois.len(), 0);

        let stats = CompactRunRoiStatsCollector::default();
        let mut total_weight = 0usize;
        let mut total_mask_pixels = 0usize;
        for (index, roi) in args.rois.iter().enumerate() {
            let area = roi_area_from_bounds(roi);
            let weight = match self.config.weight_mode {
                CompactRunRoiLptWeightMode::Area => area,
                CompactRunRoiLptWeightMode::DynamicWork
                | CompactRunRoiLptWeightMode::ForegroundPixels
                | CompactRunRoiLptWeightMode::RunWeight => {
                    let roi = ByteMaskRoi {
                        x0: roi.x0(),
                        y0: roi.y0(),
                        x1: roi.x1(),
                        y1: roi.y1(),
                    };
                    let report = stats.collect(
                        CompactRunRoiStatsArgs {
                            runs: args.runs,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            roi,
                        },
                        &mut scratch.stats,
                    );
                    mask_pixels[index] = report.pixels;
                    total_mask_pixels = total_mask_pixels.saturating_add(report.pixels);
                    match self.config.weight_mode {
                        CompactRunRoiLptWeightMode::DynamicWork => report
                            .run_count
                            .saturating_mul(16)
                            .saturating_add(report.pixels / 256)
                            .saturating_add(area / 4096),
                        CompactRunRoiLptWeightMode::ForegroundPixels => report.pixels.max(1),
                        CompactRunRoiLptWeightMode::RunWeight => report
                            .run_count
                            .saturating_mul(256)
                            .saturating_add(report.pixels / 32)
                            .max(1),
                        CompactRunRoiLptWeightMode::Area => unreachable!(),
                    }
                }
            };
            weights[index] = weight;
            total_weight = total_weight.saturating_add(weight);
        }

        order.sort_unstable_by(|a, b| {
            let base = weights[*b].cmp(&weights[*a]);
            if base != core::cmp::Ordering::Equal {
                return base;
            }
            match self.config.tie_break {
                CompactRunRoiLptTieBreak::AreaThenYThenX => roi_area_from_bounds(&args.rois[*b])
                    .cmp(&roi_area_from_bounds(&args.rois[*a]))
                    .then_with(|| args.rois[*a].y0().cmp(&args.rois[*b].y0()))
                    .then_with(|| args.rois[*a].x0().cmp(&args.rois[*b].x0())),
                CompactRunRoiLptTieBreak::AreaThenYThenSerpentineX => {
                    let area_order = roi_area_from_bounds(&args.rois[*b])
                        .cmp(&roi_area_from_bounds(&args.rois[*a]));
                    if area_order != core::cmp::Ordering::Equal {
                        return area_order;
                    }
                    let ay = args.rois[*a].y0();
                    let by = args.rois[*b].y0();
                    if ay != by {
                        return ay.cmp(&by);
                    }
                    let row_height = args.rois[*a].y1().saturating_sub(args.rois[*a].y0()).max(1);
                    if (ay / row_height) & 1 == 1 {
                        args.rois[*b].x0().cmp(&args.rois[*a].x0())
                    } else {
                        args.rois[*a].x0().cmp(&args.rois[*b].x0())
                    }
                }
                CompactRunRoiLptTieBreak::XThenY => args.rois[*a]
                    .x0()
                    .cmp(&args.rois[*b].x0())
                    .then_with(|| args.rois[*a].y0().cmp(&args.rois[*b].y0())),
            }
        });

        CompactRunRoiLptOrderReport {
            roi_count: args.rois.len(),
            total_weight,
            total_mask_pixels,
        }
    }
}

impl Default for CompactRunRoiLptOrderBuilder {
    fn default() -> Self {
        Self::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl CompactRunRoiLptOrderCleaner {
    pub fn new(config: CompactRunRoiLptOrderCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiLptOrderCleanConfig {
        self.config
    }

    pub fn build_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptOrderCleanArgs<'_, R>,
        scratch: &mut CompactRunRoiLptOrderCleanScratch,
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
        mask_pixels: &mut Vec<usize>,
    ) -> CompactRunRoiLptOrderCleanReport {
        CompactRunRoiLptOrderBuilder::new(self.config).build_into(
            args,
            scratch,
            order,
            weights,
            mask_pixels,
        )
    }
}

impl Default for CompactRunRoiLptOrderCleaner {
    fn default() -> Self {
        Self::new(CompactRunRoiLptOrderCleanConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl CompactRunRoiLptTwoWayAssigner {
    pub fn new(config: CompactRunRoiLptTwoWayAssignConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiLptTwoWayAssignConfig {
        self.config
    }

    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptTwoWayAssignArgs<'_, R>,
        scratch: &mut CompactRunRoiLptTwoWayAssignScratch,
        left: &mut Vec<usize>,
        right: &mut Vec<usize>,
        order: &mut Vec<usize>,
    ) -> CompactRunRoiLptTwoWayAssignReport {
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();
        self.assign_with_weights_into(
            args,
            scratch,
            left,
            right,
            order,
            &mut weights,
            &mut mask_pixels,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assign_with_weights_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptTwoWayAssignArgs<'_, R>,
        scratch: &mut CompactRunRoiLptTwoWayAssignScratch,
        left: &mut Vec<usize>,
        right: &mut Vec<usize>,
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
        mask_pixels: &mut Vec<usize>,
    ) -> CompactRunRoiLptTwoWayAssignReport {
        left.clear();
        right.clear();
        order.clear();
        CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: self.config.weight_mode,
            tie_break: self.config.tie_break,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: args.runs,
                rois: args.rois,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.order,
            order,
            weights,
            mask_pixels,
        );

        let mut loads = [0usize, 0usize];
        for index in order.iter().copied() {
            let worker_index = if loads[0] <= loads[1] { 0 } else { 1 };
            if worker_index == 0 {
                left.push(index);
            } else {
                right.push(index);
            }
            loads[worker_index] = loads[worker_index].saturating_add(weights[index]);
        }

        CompactRunRoiLptTwoWayAssignReport {
            left_count: left.len(),
            right_count: right.len(),
            left_load: loads[0],
            right_load: loads[1],
        }
    }
}

impl Default for CompactRunRoiLptTwoWayAssigner {
    fn default() -> Self {
        Self::new(CompactRunRoiLptTwoWayAssignConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl CompactRunRoiLptTwoWayAssignCleaner {
    pub fn new(config: CompactRunRoiLptTwoWayAssignCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiLptTwoWayAssignCleanConfig {
        self.config
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptTwoWayAssignCleanArgs<'_, R>,
        scratch: &mut CompactRunRoiLptTwoWayAssignCleanScratch,
        left: &mut Vec<usize>,
        right: &mut Vec<usize>,
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
        mask_pixels: &mut Vec<usize>,
    ) -> CompactRunRoiLptTwoWayAssignCleanReport {
        CompactRunRoiLptTwoWayAssigner::new(self.config).assign_with_weights_into(
            args,
            scratch,
            left,
            right,
            order,
            weights,
            mask_pixels,
        )
    }
}

impl Default for CompactRunRoiLptTwoWayAssignCleaner {
    fn default() -> Self {
        Self::new(CompactRunRoiLptTwoWayAssignCleanConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl CompactRunRoiLptNWayAssigner {
    pub fn new(config: CompactRunRoiLptNWayAssignConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiLptNWayAssignConfig {
        self.config
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptNWayAssignArgs<'_, R>,
        scratch: &mut CompactRunRoiLptNWayAssignScratch,
        assignments: &mut [Vec<usize>],
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
        mask_pixels: &mut Vec<usize>,
    ) -> CompactRunRoiLptNWayAssignReport {
        for assignment in assignments.iter_mut() {
            assignment.clear();
        }
        order.clear();
        weights.clear();
        mask_pixels.clear();
        let worker_count = args.worker_count.min(assignments.len());
        if worker_count == 0 {
            return CompactRunRoiLptNWayAssignReport::default();
        }

        let order_report = CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: self.config.weight_mode,
            tie_break: self.config.tie_break,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: args.runs,
                rois: args.rois,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.order,
            order,
            weights,
            mask_pixels,
        );

        scratch.loads.resize(worker_count, 0);
        scratch.loads.fill(0);
        for roi_index in order.iter().copied() {
            let worker_index = min_load_index(&scratch.loads);
            assignments[worker_index].push(roi_index);
            scratch.loads[worker_index] =
                scratch.loads[worker_index].saturating_add(weights[roi_index]);
        }

        CompactRunRoiLptNWayAssignReport {
            worker_count,
            roi_count: args.rois.len(),
            total_weight: order_report.total_weight,
            total_mask_pixels: order_report.total_mask_pixels,
        }
    }
}

impl Default for CompactRunRoiLptNWayAssigner {
    fn default() -> Self {
        Self::new(CompactRunRoiLptNWayAssignConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl CompactRunRoiLptNWayAssignCleaner {
    pub fn new(config: CompactRunRoiLptNWayAssignCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiLptNWayAssignCleanConfig {
        self.config
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiLptNWayAssignCleanArgs<'_, R>,
        scratch: &mut CompactRunRoiLptNWayAssignCleanScratch,
        assignments: &mut [Vec<usize>],
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
        mask_pixels: &mut Vec<usize>,
    ) -> CompactRunRoiLptNWayAssignCleanReport {
        CompactRunRoiLptNWayAssigner::new(self.config).assign_into(
            args,
            scratch,
            assignments,
            order,
            weights,
            mask_pixels,
        )
    }
}

impl Default for CompactRunRoiLptNWayAssignCleaner {
    fn default() -> Self {
        Self::new(CompactRunRoiLptNWayAssignCleanConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl AreaRoiLptOrderBuilder {
    pub fn new(config: AreaRoiLptOrderConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaRoiLptOrderConfig {
        self.config
    }

    pub fn build_into<R: ByteMaskRoiBounds>(
        &self,
        args: AreaRoiLptOrderArgs<'_, R>,
        scratch: &mut AreaRoiLptOrderScratch,
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
    ) -> AreaRoiLptOrderReport {
        let report = CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: self.config.tie_break,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: &scratch.empty_runs,
                rois: args.rois,
                frame_width: usize::MAX,
                frame_height: usize::MAX,
            },
            &mut scratch.inner,
            order,
            weights,
            &mut scratch.mask_pixels,
        );
        AreaRoiLptOrderReport {
            roi_count: report.roi_count,
            total_weight: report.total_weight,
        }
    }
}

impl Default for AreaRoiLptOrderBuilder {
    fn default() -> Self {
        Self::new(AreaRoiLptOrderConfig {
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl AreaRoiLptOrderCleaner {
    pub fn new(config: AreaRoiLptOrderCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaRoiLptOrderCleanConfig {
        self.config
    }

    pub fn build_into<R: ByteMaskRoiBounds>(
        &self,
        args: AreaRoiLptOrderCleanArgs<'_, R>,
        scratch: &mut AreaRoiLptOrderCleanScratch,
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
    ) -> AreaRoiLptOrderCleanReport {
        AreaRoiLptOrderBuilder::new(self.config).build_into(args, scratch, order, weights)
    }
}

impl Default for AreaRoiLptOrderCleaner {
    fn default() -> Self {
        Self::new(AreaRoiLptOrderCleanConfig {
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl AreaRoiLptTwoWayAssigner {
    pub fn new(config: AreaRoiLptTwoWayAssignConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaRoiLptTwoWayAssignConfig {
        self.config
    }

    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: AreaRoiLptTwoWayAssignArgs<'_, R>,
        scratch: &mut AreaRoiLptTwoWayAssignScratch,
        left: &mut Vec<usize>,
        right: &mut Vec<usize>,
        order: &mut Vec<usize>,
    ) -> AreaRoiLptTwoWayAssignReport {
        let report = CompactRunRoiLptTwoWayAssigner::new(CompactRunRoiLptTwoWayAssignConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: self.config.tie_break,
        })
        .assign_into(
            CompactRunRoiLptTwoWayAssignArgs {
                runs: &scratch.empty_runs,
                rois: args.rois,
                frame_width: usize::MAX,
                frame_height: usize::MAX,
            },
            &mut scratch.inner,
            left,
            right,
            order,
        );
        AreaRoiLptTwoWayAssignReport {
            left_count: report.left_count,
            right_count: report.right_count,
            left_load: report.left_load,
            right_load: report.right_load,
        }
    }
}

impl Default for AreaRoiLptTwoWayAssigner {
    fn default() -> Self {
        Self::new(AreaRoiLptTwoWayAssignConfig {
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl AreaRoiLptTwoWayAssignCleaner {
    pub fn new(config: AreaRoiLptTwoWayAssignCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaRoiLptTwoWayAssignCleanConfig {
        self.config
    }

    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: AreaRoiLptTwoWayAssignCleanArgs<'_, R>,
        scratch: &mut AreaRoiLptTwoWayAssignCleanScratch,
        left: &mut Vec<usize>,
        right: &mut Vec<usize>,
        order: &mut Vec<usize>,
    ) -> AreaRoiLptTwoWayAssignCleanReport {
        AreaRoiLptTwoWayAssigner::new(self.config).assign_into(args, scratch, left, right, order)
    }
}

impl Default for AreaRoiLptTwoWayAssignCleaner {
    fn default() -> Self {
        Self::new(AreaRoiLptTwoWayAssignCleanConfig {
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl AreaRoiLptNWayAssigner {
    pub fn new(config: AreaRoiLptNWayAssignConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaRoiLptNWayAssignConfig {
        self.config
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: AreaRoiLptNWayAssignArgs<'_, R>,
        scratch: &mut AreaRoiLptNWayAssignScratch,
        assignments: &mut [Vec<usize>],
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
    ) -> AreaRoiLptNWayAssignReport {
        let mut mask_pixels = Vec::new();
        let report = CompactRunRoiLptNWayAssigner::new(CompactRunRoiLptNWayAssignConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: self.config.tie_break,
        })
        .assign_into(
            CompactRunRoiLptNWayAssignArgs {
                runs: &scratch.empty_runs,
                rois: args.rois,
                frame_width: usize::MAX,
                frame_height: usize::MAX,
                worker_count: args.worker_count,
            },
            &mut scratch.inner,
            assignments,
            order,
            weights,
            &mut mask_pixels,
        );
        AreaRoiLptNWayAssignReport {
            worker_count: report.worker_count,
            roi_count: report.roi_count,
            total_weight: report.total_weight,
        }
    }
}

impl Default for AreaRoiLptNWayAssigner {
    fn default() -> Self {
        Self::new(AreaRoiLptNWayAssignConfig {
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl AreaRoiLptNWayAssignCleaner {
    pub fn new(config: AreaRoiLptNWayAssignCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> AreaRoiLptNWayAssignCleanConfig {
        self.config
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assign_into<R: ByteMaskRoiBounds>(
        &self,
        args: AreaRoiLptNWayAssignCleanArgs<'_, R>,
        scratch: &mut AreaRoiLptNWayAssignCleanScratch,
        assignments: &mut [Vec<usize>],
        order: &mut Vec<usize>,
        weights: &mut Vec<usize>,
    ) -> AreaRoiLptNWayAssignCleanReport {
        AreaRoiLptNWayAssigner::new(self.config).assign_into(
            args,
            scratch,
            assignments,
            order,
            weights,
        )
    }
}

impl Default for AreaRoiLptNWayAssignCleaner {
    fn default() -> Self {
        Self::new(AreaRoiLptNWayAssignCleanConfig {
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
    }
}

impl CompactRunRoiTraceSelector {
    pub fn new(config: CompactRunRoiTraceSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiTraceSelectConfig {
        self.config
    }

    pub fn select<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiTraceSelectArgs<'_, R>,
        scratch: &mut CompactRunRoiTraceSelectScratch,
    ) -> CompactRunRoiTraceSelectReport {
        let roi = ByteMaskRoi {
            x0: args.roi.x0(),
            y0: args.roi.y0(),
            x1: args.roi.x1(),
            y1: args.roi.y1(),
        };
        if self.config.crop_foreground {
            let stats = CompactRunRoiStatsCollector::default().collect(
                CompactRunRoiStatsArgs {
                    runs: args.runs,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    roi,
                },
                &mut scratch.stats,
            );
            if stats.pixels < args.min_pixels {
                return CompactRunRoiTraceSelectReport {
                    roi: stats.bounds,
                    pixels: stats.pixels,
                    accepted: false,
                };
            }
            return CompactRunRoiTraceSelectReport {
                roi: stats.bounds,
                pixels: stats.pixels,
                accepted: stats.bounds.is_some(),
            };
        }

        if args.min_pixels > 0 {
            let report = CompactRunRoiMinPixelsChecker::default().check(
                CompactRunRoiMinPixelsArgs {
                    runs: args.runs,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    roi,
                    min_pixels: args.min_pixels,
                },
                &mut scratch.min_pixels,
            );
            if !report.reaches_min_pixels {
                return CompactRunRoiTraceSelectReport {
                    roi: Some(roi),
                    pixels: report.pixels,
                    accepted: false,
                };
            }
            return CompactRunRoiTraceSelectReport {
                roi: Some(roi),
                pixels: report.pixels,
                accepted: true,
            };
        }

        CompactRunRoiTraceSelectReport {
            roi: Some(roi),
            pixels: 0,
            accepted: true,
        }
    }
}

impl Default for CompactRunRoiTraceSelector {
    fn default() -> Self {
        Self::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: false,
        })
    }
}

#[derive(Debug)]
pub struct CompactRunRoiMinPixelsArgs<'a, R> {
    pub runs: &'a CompactRunImage,
    pub frame_width: usize,
    pub frame_height: usize,
    pub roi: R,
    pub min_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiMinPixelsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiMinPixelsReport {
    pub reaches_min_pixels: bool,
    pub pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiMinPixelsScratch;

pub struct CompactRunRoiMinPixelsChecker {
    config: CompactRunRoiMinPixelsConfig,
}

impl CompactRunRoiMinPixelsChecker {
    pub fn new(config: CompactRunRoiMinPixelsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiMinPixelsConfig {
        self.config
    }

    pub fn check<R: ByteMaskRoiBounds>(
        &self,
        args: CompactRunRoiMinPixelsArgs<'_, R>,
        _scratch: &mut CompactRunRoiMinPixelsScratch,
    ) -> CompactRunRoiMinPixelsReport {
        let x0 = args.roi.x0().min(args.frame_width);
        let x1 = args.roi.x1().min(args.frame_width);
        let y0 = args.roi.y0().min(args.frame_height);
        let y1 = args
            .roi
            .y1()
            .min(args.frame_height)
            .min(args.runs.height() as usize);
        if x0 >= x1 || y0 >= y1 {
            return CompactRunRoiMinPixelsReport::default();
        }

        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let mut pixels = 0usize;
        for y in y0..y1 {
            let row_runs = &all_runs[row_offsets[y]..row_offsets[y + 1]];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            for run in &row_runs[first..] {
                let run_x0 = run.start_x as usize;
                if run_x0 >= x1 {
                    break;
                }
                let clipped_x0 = run_x0.max(x0);
                let clipped_x1 = (run.end_x as usize).min(x1);
                pixels = pixels.saturating_add(clipped_x1.saturating_sub(clipped_x0));
                if pixels >= args.min_pixels {
                    return CompactRunRoiMinPixelsReport {
                        reaches_min_pixels: true,
                        pixels,
                    };
                }
            }
        }

        CompactRunRoiMinPixelsReport {
            reaches_min_pixels: false,
            pixels,
        }
    }
}

impl Default for CompactRunRoiMinPixelsChecker {
    fn default() -> Self {
        Self::new(CompactRunRoiMinPixelsConfig)
    }
}

fn roi_area_from_bounds<R: ByteMaskRoiBounds>(roi: &R) -> usize {
    roi.x1()
        .saturating_sub(roi.x0())
        .saturating_mul(roi.y1().saturating_sub(roi.y0()))
}

fn min_load_index(loads: &[usize]) -> usize {
    let mut best = 0usize;
    for index in 1..loads.len() {
        if loads[index] < loads[best] {
            best = index;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RowRun;

    #[test]
    fn collects_bounds_pixels_and_run_count_for_clipped_roi() {
        let mut runs = CompactRunImage::new(12, 4);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 1,
            end_x: 4,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 2,
            end_x: 8,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 7,
            end_x: 10,
        });
        runs.begin_row(3);
        runs.finish_rows();
        let mut scratch = CompactRunRoiStatsScratch;

        let report = CompactRunRoiStatsCollector::default().collect(
            CompactRunRoiStatsArgs {
                runs: &runs,
                frame_width: 12,
                frame_height: 4,
                roi: ByteMaskRoi {
                    x0: 3,
                    y0: 0,
                    x1: 9,
                    y1: 3,
                },
            },
            &mut scratch,
        );

        assert_eq!(
            report.bounds,
            Some(ByteMaskRoi {
                x0: 3,
                y0: 0,
                x1: 9,
                y1: 3,
            })
        );
        assert_eq!(report.pixels, 8);
        assert_eq!(report.run_count, 3);
    }

    #[test]
    fn checks_min_pixels_with_early_success() {
        let mut runs = CompactRunImage::new(8, 2);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 1,
            end_x: 4,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 2,
        });
        runs.finish_rows();
        let mut scratch = CompactRunRoiMinPixelsScratch;

        let report = CompactRunRoiMinPixelsChecker::default().check(
            CompactRunRoiMinPixelsArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 2,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 8,
                    y1: 2,
                },
                min_pixels: 4,
            },
            &mut scratch,
        );

        assert!(report.reaches_min_pixels);
        assert!(report.pixels >= 4);
    }

    #[test]
    fn lpt_order_uses_foreground_pixels_and_area_tiebreaks() {
        let mut runs = CompactRunImage::new(12, 4);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 3,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 2,
        });
        runs.push_run_reserved(RowRun {
            start_x: 8,
            end_x: 10,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 6,
            end_x: 9,
        });
        runs.begin_row(3);
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 4,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 6,
                y0: 1,
                x1: 11,
                y1: 3,
            },
            ByteMaskRoi {
                x0: 10,
                y0: 0,
                x1: 12,
                y1: 1,
            },
        ];
        let mut scratch = CompactRunRoiLptOrderScratch::default();
        let mut order = Vec::new();
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();

        let report = CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::ForegroundPixels,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 12,
                frame_height: 4,
            },
            &mut scratch,
            &mut order,
            &mut weights,
            &mut mask_pixels,
        );

        assert_eq!(report.roi_count, 3);
        assert_eq!(weights, vec![5, 5, 1]);
        assert_eq!(mask_pixels, vec![5, 5, 0]);
        assert_eq!(order, vec![1, 0, 2]);
    }

    #[test]
    fn lpt_order_can_weight_by_run_count_plus_pixels() {
        let mut runs = CompactRunImage::new(12, 3);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 8,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 9,
            end_x: 10,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 9,
            end_x: 10,
        });
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 1,
            },
            ByteMaskRoi {
                x0: 8,
                y0: 0,
                x1: 11,
                y1: 3,
            },
        ];
        let mut scratch = CompactRunRoiLptOrderScratch::default();
        let mut order = Vec::new();
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();

        CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::RunWeight,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 12,
                frame_height: 3,
            },
            &mut scratch,
            &mut order,
            &mut weights,
            &mut mask_pixels,
        );

        assert_eq!(mask_pixels, vec![8, 2]);
        assert_eq!(weights, vec![256, 512]);
        assert_eq!(order, vec![1, 0]);
    }

    #[test]
    fn lpt_order_can_use_area_weight_with_x_then_y_tiebreaks() {
        let mut runs = CompactRunImage::new(12, 3);
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 5,
                y0: 0,
                x1: 7,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 3,
                y0: 1,
                x1: 8,
                y1: 3,
            },
            ByteMaskRoi {
                x0: 1,
                y0: 1,
                x1: 3,
                y1: 3,
            },
        ];
        let mut scratch = CompactRunRoiLptOrderScratch::default();
        let mut order = Vec::new();
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();

        CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: CompactRunRoiLptTieBreak::XThenY,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 12,
                frame_height: 3,
            },
            &mut scratch,
            &mut order,
            &mut weights,
            &mut mask_pixels,
        );

        assert_eq!(weights, vec![4, 10, 4]);
        assert_eq!(mask_pixels, vec![0, 0, 0]);
        assert_eq!(order, vec![1, 2, 0]);
    }

    #[test]
    fn lpt_order_can_use_area_weight_with_serpentine_x_tiebreaks() {
        let mut runs = CompactRunImage::new(12, 4);
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 1,
                y0: 2,
                x1: 3,
                y1: 4,
            },
            ByteMaskRoi {
                x0: 5,
                y0: 2,
                x1: 7,
                y1: 4,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 2,
                y1: 2,
            },
        ];
        let mut scratch = CompactRunRoiLptOrderScratch::default();
        let mut order = Vec::new();
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();

        CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenSerpentineX,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 12,
                frame_height: 4,
            },
            &mut scratch,
            &mut order,
            &mut weights,
            &mut mask_pixels,
        );

        assert_eq!(weights, vec![4, 4, 4]);
        assert_eq!(order, vec![2, 1, 0]);
    }

    #[test]
    fn lpt_two_way_assignment_balances_ordered_roi_loads() {
        let mut runs = CompactRunImage::new(16, 4);
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 8,
                y0: 0,
                x1: 12,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 12,
                y0: 0,
                x1: 14,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 14,
                y0: 0,
                x1: 15,
                y1: 2,
            },
        ];
        let mut scratch = CompactRunRoiLptTwoWayAssignScratch::default();
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut order = Vec::new();

        let report = CompactRunRoiLptTwoWayAssigner::new(CompactRunRoiLptTwoWayAssignConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
        .assign_into(
            CompactRunRoiLptTwoWayAssignArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 16,
                frame_height: 4,
            },
            &mut scratch,
            &mut left,
            &mut right,
            &mut order,
        );

        assert_eq!(order, vec![0, 1, 2, 3]);
        assert_eq!(left, vec![0]);
        assert_eq!(right, vec![1, 2, 3]);
        assert_eq!(report.left_load, 16);
        assert_eq!(report.right_load, 14);
        assert_eq!(report.left_count, 1);
        assert_eq!(report.right_count, 3);
    }

    #[test]
    fn lpt_n_way_assignment_balances_ordered_roi_loads() {
        let mut runs = CompactRunImage::new(16, 4);
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 6,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 6,
                y0: 0,
                x1: 11,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 2,
                x1: 3,
                y1: 4,
            },
            ByteMaskRoi {
                x0: 12,
                y0: 0,
                x1: 14,
                y1: 1,
            },
        ];
        let mut scratch = CompactRunRoiLptNWayAssignScratch::default();
        let mut assignments = vec![Vec::new(), Vec::new(), Vec::new()];
        let mut order = Vec::new();
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();

        let report = CompactRunRoiLptNWayAssigner::new(CompactRunRoiLptNWayAssignConfig {
            weight_mode: CompactRunRoiLptWeightMode::Area,
            tie_break: CompactRunRoiLptTieBreak::AreaThenYThenX,
        })
        .assign_into(
            CompactRunRoiLptNWayAssignArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 16,
                frame_height: 4,
                worker_count: 3,
            },
            &mut scratch,
            &mut assignments,
            &mut order,
            &mut weights,
            &mut mask_pixels,
        );

        assert_eq!(report.worker_count, 3);
        assert_eq!(report.roi_count, 4);
        assert_eq!(order, vec![0, 1, 2, 3]);
        assert_eq!(weights, vec![12, 10, 6, 2]);
        assert_eq!(assignments[0], vec![0]);
        assert_eq!(assignments[1], vec![1]);
        assert_eq!(assignments[2], vec![2, 3]);
    }

    #[test]
    fn lpt_order_can_use_dynamic_work_weight_with_x_then_y_tiebreaks() {
        let mut runs = CompactRunImage::new(12, 3);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 3,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 8,
            end_x: 9,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 8,
            end_x: 9,
        });
        runs.finish_rows();
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 4,
                y1: 1,
            },
            ByteMaskRoi {
                x0: 7,
                y0: 0,
                x1: 10,
                y1: 3,
            },
        ];
        let mut scratch = CompactRunRoiLptOrderScratch::default();
        let mut order = Vec::new();
        let mut weights = Vec::new();
        let mut mask_pixels = Vec::new();

        CompactRunRoiLptOrderBuilder::new(CompactRunRoiLptOrderConfig {
            weight_mode: CompactRunRoiLptWeightMode::DynamicWork,
            tie_break: CompactRunRoiLptTieBreak::XThenY,
        })
        .build_into(
            CompactRunRoiLptOrderArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 12,
                frame_height: 3,
            },
            &mut scratch,
            &mut order,
            &mut weights,
            &mut mask_pixels,
        );

        assert_eq!(mask_pixels, vec![3, 2]);
        assert_eq!(weights, vec![16, 32]);
        assert_eq!(order, vec![1, 0]);
    }

    #[test]
    fn trace_selector_crops_to_foreground_and_enforces_min_pixels() {
        let mut runs = CompactRunImage::new(12, 4);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 1,
            end_x: 3,
        });
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 4,
            end_x: 8,
        });
        runs.begin_row(2);
        runs.begin_row(3);
        runs.finish_rows();
        let mut scratch = CompactRunRoiTraceSelectScratch::default();

        let report = CompactRunRoiTraceSelector::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: true,
        })
        .select(
            CompactRunRoiTraceSelectArgs {
                runs: &runs,
                frame_width: 12,
                frame_height: 4,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 10,
                    y1: 3,
                },
                min_pixels: 5,
            },
            &mut scratch,
        );

        assert!(report.accepted);
        assert_eq!(report.pixels, 6);
        assert_eq!(
            report.roi,
            Some(ByteMaskRoi {
                x0: 1,
                y0: 0,
                x1: 8,
                y1: 2,
            })
        );
    }

    #[test]
    fn trace_selector_rejects_uncropped_roi_below_min_pixels() {
        let mut runs = CompactRunImage::new(8, 2);
        runs.begin_row(0);
        runs.push_run_reserved(RowRun {
            start_x: 0,
            end_x: 2,
        });
        runs.begin_row(1);
        runs.finish_rows();
        let mut scratch = CompactRunRoiTraceSelectScratch::default();

        let report = CompactRunRoiTraceSelector::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: false,
        })
        .select(
            CompactRunRoiTraceSelectArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 2,
                roi: ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 8,
                    y1: 2,
                },
                min_pixels: 3,
            },
            &mut scratch,
        );

        assert!(!report.accepted);
        assert_eq!(report.pixels, 2);
        assert_eq!(
            report.roi,
            Some(ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 2,
            })
        );
    }

    #[test]
    fn finds_foreground_bounds_for_compact_runs() {
        let mut runs = CompactRunImage::new(12, 5);
        runs.begin_row(0);
        runs.begin_row(1);
        runs.push_run_reserved(RowRun {
            start_x: 4,
            end_x: 7,
        });
        runs.begin_row(2);
        runs.push_run_reserved(RowRun {
            start_x: 2,
            end_x: 9,
        });
        runs.begin_row(3);
        runs.begin_row(4);
        runs.push_run_reserved(RowRun {
            start_x: 5,
            end_x: 11,
        });
        runs.finish_rows();
        let mut scratch = CompactRunForegroundRoiScratch;

        let report = CompactRunForegroundRoiFinder::default().find(
            CompactRunForegroundRoiArgs {
                runs: &runs,
                frame_width: 10,
                frame_height: 4,
            },
            &mut scratch,
        );

        assert_eq!(
            report.bounds,
            Some(ByteMaskRoi {
                x0: 2,
                y0: 1,
                x1: 9,
                y1: 3,
            })
        );
    }

    #[test]
    fn foreground_bounds_returns_none_for_empty_runs() {
        let mut runs = CompactRunImage::new(8, 2);
        runs.finish_rows();
        let mut scratch = CompactRunForegroundRoiScratch;

        let report = CompactRunForegroundRoiFinder::default().find(
            CompactRunForegroundRoiArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 2,
            },
            &mut scratch,
        );

        assert_eq!(report.bounds, None);
    }

    #[test]
    fn area_lpt_two_way_assigns_rois_by_area_without_compact_runs() {
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 10,
                y1: 10,
            },
            ByteMaskRoi {
                x0: 12,
                y0: 0,
                x1: 17,
                y1: 10,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 12,
                x1: 5,
                y1: 17,
            },
        ];
        let mut scratch = AreaRoiLptTwoWayAssignScratch::default();
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut order = Vec::new();

        let report = AreaRoiLptTwoWayAssigner::default().assign_into(
            AreaRoiLptTwoWayAssignArgs { rois: &rois },
            &mut scratch,
            &mut left,
            &mut right,
            &mut order,
        );

        assert_eq!(order, vec![0, 1, 2]);
        assert_eq!(left, vec![0]);
        assert_eq!(right, vec![1, 2]);
        assert_eq!(report.left_load, 100);
        assert_eq!(report.right_load, 75);
    }

    #[test]
    fn area_lpt_order_sorts_rois_without_compact_runs() {
        let rois = [
            ByteMaskRoi {
                x0: 10,
                y0: 0,
                x1: 14,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 6,
                y1: 3,
            },
            ByteMaskRoi {
                x0: 2,
                y0: 4,
                x1: 5,
                y1: 7,
            },
        ];
        let mut scratch = AreaRoiLptOrderScratch::default();
        let mut order = Vec::new();
        let mut weights = Vec::new();

        let report = AreaRoiLptOrderBuilder::default().build_into(
            AreaRoiLptOrderArgs { rois: &rois },
            &mut scratch,
            &mut order,
            &mut weights,
        );

        assert_eq!(order, vec![1, 2, 0]);
        assert_eq!(weights, vec![8, 18, 9]);
        assert_eq!(report.roi_count, 3);
        assert_eq!(report.total_weight, 35);
    }

    #[test]
    fn area_lpt_nway_assigns_rois_to_lightest_worker() {
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 8,
            },
            ByteMaskRoi {
                x0: 9,
                y0: 0,
                x1: 15,
                y1: 8,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 9,
                x1: 4,
                y1: 13,
            },
            ByteMaskRoi {
                x0: 5,
                y0: 9,
                x1: 8,
                y1: 12,
            },
        ];
        let mut scratch = AreaRoiLptNWayAssignScratch::default();
        let mut assignments = vec![Vec::new(), Vec::new(), Vec::new()];
        let mut order = Vec::new();
        let mut weights = Vec::new();

        let report = AreaRoiLptNWayAssigner::default().assign_into(
            AreaRoiLptNWayAssignArgs {
                rois: &rois,
                worker_count: assignments.len(),
            },
            &mut scratch,
            &mut assignments,
            &mut order,
            &mut weights,
        );

        assert_eq!(order, vec![0, 1, 2, 3]);
        assert_eq!(weights, vec![64, 48, 16, 9]);
        assert_eq!(assignments, vec![vec![0], vec![1], vec![2, 3]]);
        assert_eq!(report.worker_count, 3);
        assert_eq!(report.total_weight, 137);
    }
}
