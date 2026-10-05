use super::HalfOpenBoxU;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct HalfOpenBoxMergeArgs {
    pub boxes: Vec<HalfOpenBoxU>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HalfOpenBoxMergeConfig {
    pub policy: HalfOpenBoxMergePolicy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HalfOpenBoxMergePolicy {
    Gap {
        gap: usize,
        max_frame_percent: usize,
    },
    CountGridStrict,
    CountGridHysteresis,
    CountGridHysteresisAxis24,
    CountGridHysteresisSmallUnion,
    CountGridHysteresisOverlap,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxMergeReport {
    pub boxes: Vec<HalfOpenBoxU>,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxMergeScratch {
    used: Vec<bool>,
    out: Vec<HalfOpenBoxU>,
}

pub struct HalfOpenBoxMergeFilter {
    config: HalfOpenBoxMergeConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxPrepareArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxPrepareConfig {
    pub min_area: usize,
    pub max_area: usize,
    pub split_size: usize,
    pub split_pad: usize,
}

#[derive(Debug)]
pub struct HalfOpenBoxStripeSplitArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HalfOpenBoxStripeSplitConfig {
    pub split_count: usize,
    pub min_area: usize,
    pub min_span: usize,
    pub overlap: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxStripeSplitReport {
    pub input_count: usize,
    pub output_count: usize,
    pub split_box_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxStripeSplitScratch;

pub struct HalfOpenBoxStripeSplitter {
    config: HalfOpenBoxStripeSplitConfig,
}

pub type HalfOpenBoxStripeSplitCleanArgs<'a> = HalfOpenBoxStripeSplitArgs<'a>;
pub type HalfOpenBoxStripeSplitCleanConfig = HalfOpenBoxStripeSplitConfig;
pub type HalfOpenBoxStripeSplitCleanReport = HalfOpenBoxStripeSplitReport;
pub type HalfOpenBoxStripeSplitCleanScratch = HalfOpenBoxStripeSplitScratch;

pub struct HalfOpenBoxStripeSplitCleaner {
    config: HalfOpenBoxStripeSplitCleanConfig,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxPrepareReport {
    pub input_count: usize,
    pub output_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxPrepareScratch;

pub struct HalfOpenBoxPreparer {
    config: HalfOpenBoxPrepareConfig,
}

pub type HalfOpenBoxPrepareCleanArgs<'a> = HalfOpenBoxPrepareArgs<'a>;
pub type HalfOpenBoxPrepareCleanConfig = HalfOpenBoxPrepareConfig;
pub type HalfOpenBoxPrepareCleanReport = HalfOpenBoxPrepareReport;
pub type HalfOpenBoxPrepareCleanScratch = HalfOpenBoxPrepareScratch;

pub struct HalfOpenBoxPrepareCleaner {
    preparer: HalfOpenBoxPreparer,
}

#[derive(Debug)]
pub struct HalfOpenBoxAreaThresholdArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaThresholdConfig {
    pub threshold: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaThresholdReport {
    pub above_threshold_count: usize,
    pub has_above_threshold: bool,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxAreaThresholdScratch;

pub struct HalfOpenBoxAreaThresholdGate {
    config: HalfOpenBoxAreaThresholdConfig,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaRangeGateArgs {
    pub bbox: HalfOpenBoxU,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaRangeGateConfig {
    pub enabled: bool,
    pub min_area: usize,
    pub max_area: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaRangeGateReport {
    pub area: usize,
    pub passed: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaRangeGateScratch;

pub struct HalfOpenBoxAreaRangeGate {
    config: HalfOpenBoxAreaRangeGateConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxAreaPartitionArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaPartitionConfig {
    pub large_area_threshold: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaPartitionReport {
    pub input_count: usize,
    pub small_count: usize,
    pub large_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxAreaPartitionScratch;

pub struct HalfOpenBoxAreaPartitioner {
    config: HalfOpenBoxAreaPartitionConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxExactDedupArgs {
    pub boxes: Vec<HalfOpenBoxU>,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxExactDedupReport {
    pub boxes: Vec<HalfOpenBoxU>,
    pub removed: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxExactDedupScratch {
    out: Vec<HalfOpenBoxU>,
}

#[derive(Default)]
pub struct HalfOpenBoxExactDeduper;

#[derive(Debug)]
pub struct HalfOpenBoxContainedChildPruneArgs {
    pub boxes: Vec<HalfOpenBoxU>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HalfOpenBoxContainedChildPruneConfig {
    pub parent_max_frame_percent: usize,
    pub child_intersection_percent: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxContainedChildPruneReport {
    pub boxes: Vec<HalfOpenBoxU>,
    pub removed: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxContainedChildPruneScratch {
    order: Vec<usize>,
    removed: Vec<bool>,
}

pub struct HalfOpenBoxContainedChildPruner {
    config: HalfOpenBoxContainedChildPruneConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxLargeParentPruneArgs {
    pub boxes: Vec<HalfOpenBoxU>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HalfOpenBoxLargeParentPruneConfig {
    pub parent_min_frame_percent: usize,
    pub child_intersection_percent: usize,
    pub min_children: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxLargeParentPruneReport {
    pub boxes: Vec<HalfOpenBoxU>,
    pub removed: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxLargeParentPruneScratch {
    keep: Vec<bool>,
}

pub struct HalfOpenBoxLargeParentPruner {
    config: HalfOpenBoxLargeParentPruneConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxOverlapDedupArgs {
    pub existing: Vec<HalfOpenBoxU>,
    pub candidate: HalfOpenBoxU,
}

#[derive(Debug)]
pub struct HalfOpenBoxOverlapDedupBatchArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HalfOpenBoxOverlapDedupConfig {
    pub overlap_percent: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxOverlapDedupReport {
    pub boxes: Vec<HalfOpenBoxU>,
    pub inserted: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxOverlapDedupBatchReport {
    pub input_count: usize,
    pub kept_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxOverlapDedupScratch {
    boxes: Vec<HalfOpenBoxU>,
}

pub struct HalfOpenBoxOverlapDeduper {
    config: HalfOpenBoxOverlapDedupConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxCoverMarkArgs<'a> {
    pub candidates: &'a [HalfOpenBoxU],
    pub cover_boxes: &'a [HalfOpenBoxU],
    pub width: usize,
    pub height: usize,
    pub marks: &'a mut [u8],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxCoverMarkConfig {
    pub min_cover_x100: usize,
    pub large_candidate_area: usize,
    pub large_candidate_cover_x100: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxCoverMarkReport {
    pub candidate_count: usize,
    pub cover_box_count: usize,
    pub marked_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxCoverMarkScratch;

pub struct HalfOpenBoxCoverMarker {
    config: HalfOpenBoxCoverMarkConfig,
}

pub type HalfOpenBoxCoverMarkCleanArgs<'a> = HalfOpenBoxCoverMarkArgs<'a>;
pub type HalfOpenBoxCoverMarkCleanConfig = HalfOpenBoxCoverMarkConfig;
pub type HalfOpenBoxCoverMarkCleanReport = HalfOpenBoxCoverMarkReport;
pub type HalfOpenBoxCoverMarkCleanScratch = HalfOpenBoxCoverMarkScratch;

pub struct HalfOpenBoxCoverMarkCleaner {
    config: HalfOpenBoxCoverMarkCleanConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxMarkFilterArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub marks: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxMarkFilterConfig {
    pub keep_marked: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxMarkFilterReport {
    pub input_count: usize,
    pub output_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxMarkFilterScratch;

pub struct HalfOpenBoxMarkFilter {
    config: HalfOpenBoxMarkFilterConfig,
}

pub type HalfOpenBoxMarkFilterCleanArgs<'a> = HalfOpenBoxMarkFilterArgs<'a>;
pub type HalfOpenBoxMarkFilterCleanConfig = HalfOpenBoxMarkFilterConfig;
pub type HalfOpenBoxMarkFilterCleanReport = HalfOpenBoxMarkFilterReport;
pub type HalfOpenBoxMarkFilterCleanScratch = HalfOpenBoxMarkFilterScratch;

pub struct HalfOpenBoxMarkFilterCleaner {
    config: HalfOpenBoxMarkFilterCleanConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxAreaBalancedSplitArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
}

#[derive(Debug)]
pub struct HalfOpenBoxTotalAreaArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxTotalAreaConfig {
    pub min_box_area: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxTotalAreaReport {
    pub total_area: usize,
    pub box_count: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxTotalAreaScratch;

pub struct HalfOpenBoxTotalAreaCalculator {
    config: HalfOpenBoxTotalAreaConfig,
}

#[derive(Debug)]
pub struct HalfOpenBoxParallelGateArgs<'a> {
    pub boxes: &'a [HalfOpenBoxU],
    pub worker_count: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxParallelGateConfig {
    pub enabled: bool,
    pub min_count: usize,
    pub min_total_area: usize,
    pub min_box_area: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxParallelGateReport {
    pub total_area: usize,
    pub should_parallel: bool,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxParallelGateScratch {
    total_area: HalfOpenBoxTotalAreaScratch,
}

pub struct HalfOpenBoxParallelGate {
    config: HalfOpenBoxParallelGateConfig,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaBalancedSplitConfig;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HalfOpenBoxAreaBalancedSplitReport {
    pub left: Option<(usize, usize)>,
    pub right: Option<(usize, usize)>,
    pub total_area: usize,
    pub split_index: usize,
}

#[derive(Debug, Default)]
pub struct HalfOpenBoxAreaBalancedSplitScratch;

pub struct HalfOpenBoxAreaBalancedSplitter {
    config: HalfOpenBoxAreaBalancedSplitConfig,
}

pub type HalfOpenBoxAreaBalancedSplitCleanArgs<'a> = HalfOpenBoxAreaBalancedSplitArgs<'a>;
pub type HalfOpenBoxAreaBalancedSplitCleanConfig = HalfOpenBoxAreaBalancedSplitConfig;
pub type HalfOpenBoxAreaBalancedSplitCleanReport = HalfOpenBoxAreaBalancedSplitReport;
pub type HalfOpenBoxAreaBalancedSplitCleanScratch = HalfOpenBoxAreaBalancedSplitScratch;

pub struct HalfOpenBoxAreaBalancedSplitCleaner {
    splitter: HalfOpenBoxAreaBalancedSplitter,
}

impl HalfOpenBoxPreparer {
    pub fn new(config: HalfOpenBoxPrepareConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxPrepareConfig {
        self.config
    }

    pub fn prepare_into(
        &self,
        args: HalfOpenBoxPrepareArgs<'_>,
        _scratch: &mut HalfOpenBoxPrepareScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxPrepareReport {
        dst.clear();
        for roi in args.boxes.iter().copied() {
            self.push_prepared(roi, args.width, args.height, dst);
        }
        HalfOpenBoxPrepareReport {
            input_count: args.boxes.len(),
            output_count: dst.len(),
        }
    }

    fn push_prepared(
        &self,
        roi: HalfOpenBoxU,
        width: usize,
        height: usize,
        dst: &mut Vec<HalfOpenBoxU>,
    ) {
        let x0 = roi.x0.min(width);
        let x1 = roi.x1.min(width);
        let y0 = roi.y0.min(height);
        let y1 = roi.y1.min(height);
        let box_width = x1.saturating_sub(x0);
        let box_height = y1.saturating_sub(y0);
        let area = box_width.saturating_mul(box_height);
        if box_width == 0
            || box_height == 0
            || area < self.config.min_area
            || (self.config.max_area > 0 && area > self.config.max_area)
        {
            return;
        }
        if self.config.split_size == 0
            || (box_width <= self.config.split_size && box_height <= self.config.split_size)
        {
            dst.push(HalfOpenBoxU { x0, y0, x1, y1 });
            return;
        }

        let mut ty = y0;
        while ty < y1 {
            let core_y1 = ty.saturating_add(self.config.split_size).min(y1);
            let mut tx = x0;
            while tx < x1 {
                let core_x1 = tx.saturating_add(self.config.split_size).min(x1);
                dst.push(HalfOpenBoxU {
                    x0: tx.saturating_sub(self.config.split_pad).max(x0),
                    y0: ty.saturating_sub(self.config.split_pad).max(y0),
                    x1: core_x1.saturating_add(self.config.split_pad).min(x1),
                    y1: core_y1.saturating_add(self.config.split_pad).min(y1),
                });
                if core_x1 == x1 {
                    break;
                }
                tx = core_x1;
            }
            if core_y1 == y1 {
                break;
            }
            ty = core_y1;
        }
    }
}

impl HalfOpenBoxPrepareCleaner {
    pub fn new(config: HalfOpenBoxPrepareCleanConfig) -> Self {
        Self {
            preparer: HalfOpenBoxPreparer::new(config),
        }
    }

    pub fn config(&self) -> HalfOpenBoxPrepareCleanConfig {
        self.preparer.config()
    }

    pub fn prepare_into(
        &self,
        args: HalfOpenBoxPrepareCleanArgs<'_>,
        scratch: &mut HalfOpenBoxPrepareCleanScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxPrepareCleanReport {
        self.preparer.prepare_into(args, scratch, dst)
    }
}

impl Default for HalfOpenBoxPreparer {
    fn default() -> Self {
        Self::new(HalfOpenBoxPrepareConfig::default())
    }
}

impl Default for HalfOpenBoxPrepareCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxPrepareCleanConfig::default())
    }
}

impl HalfOpenBoxStripeSplitter {
    pub fn new(config: HalfOpenBoxStripeSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxStripeSplitConfig {
        self.config
    }

    pub fn split_into(
        &self,
        args: HalfOpenBoxStripeSplitArgs<'_>,
        _scratch: &mut HalfOpenBoxStripeSplitScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxStripeSplitReport {
        dst.clear();
        let split_count = self.config.split_count.max(1);
        let min_split_span = split_count.saturating_mul(self.config.min_span);
        let mut split_box_count = 0usize;

        for roi in args.boxes.iter().copied() {
            let roi = roi.clamp_to_frame(args.width, args.height);
            let width = roi.x1.saturating_sub(roi.x0);
            let height = roi.y1.saturating_sub(roi.y0);
            if width == 0 || height == 0 {
                continue;
            }
            if width.saturating_mul(height) < self.config.min_area {
                dst.push(roi);
                continue;
            }

            if height >= min_split_span {
                split_box_count = split_box_count.saturating_add(1);
                for part in 0..split_count {
                    let core_y0 = roi.y0 + height.saturating_mul(part) / split_count;
                    let core_y1 = roi.y0 + height.saturating_mul(part + 1) / split_count;
                    if core_y1 <= core_y0 {
                        continue;
                    }
                    dst.push(HalfOpenBoxU {
                        x0: roi.x0,
                        y0: core_y0.saturating_sub(self.config.overlap).max(roi.y0),
                        x1: roi.x1,
                        y1: core_y1.saturating_add(self.config.overlap).min(roi.y1),
                    });
                }
            } else if width >= min_split_span {
                split_box_count = split_box_count.saturating_add(1);
                for part in 0..split_count {
                    let core_x0 = roi.x0 + width.saturating_mul(part) / split_count;
                    let core_x1 = roi.x0 + width.saturating_mul(part + 1) / split_count;
                    if core_x1 <= core_x0 {
                        continue;
                    }
                    dst.push(HalfOpenBoxU {
                        x0: core_x0.saturating_sub(self.config.overlap).max(roi.x0),
                        y0: roi.y0,
                        x1: core_x1.saturating_add(self.config.overlap).min(roi.x1),
                        y1: roi.y1,
                    });
                }
            } else {
                dst.push(roi);
            }
        }

        HalfOpenBoxStripeSplitReport {
            input_count: args.boxes.len(),
            output_count: dst.len(),
            split_box_count,
        }
    }
}

impl Default for HalfOpenBoxStripeSplitConfig {
    fn default() -> Self {
        Self {
            split_count: 2,
            min_area: 0,
            min_span: 1,
            overlap: 0,
        }
    }
}

impl Default for HalfOpenBoxStripeSplitter {
    fn default() -> Self {
        Self::new(HalfOpenBoxStripeSplitConfig::default())
    }
}

impl HalfOpenBoxStripeSplitCleaner {
    pub fn new(config: HalfOpenBoxStripeSplitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxStripeSplitCleanConfig {
        self.config
    }

    pub fn split_into(
        &self,
        args: HalfOpenBoxStripeSplitCleanArgs<'_>,
        scratch: &mut HalfOpenBoxStripeSplitCleanScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxStripeSplitCleanReport {
        HalfOpenBoxStripeSplitter::new(self.config).split_into(args, scratch, dst)
    }
}

impl Default for HalfOpenBoxStripeSplitCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxStripeSplitCleanConfig::default())
    }
}

impl HalfOpenBoxAreaThresholdGate {
    pub fn new(config: HalfOpenBoxAreaThresholdConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxAreaThresholdConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxAreaThresholdArgs<'_>,
        _scratch: &mut HalfOpenBoxAreaThresholdScratch,
    ) -> HalfOpenBoxAreaThresholdReport {
        let above_threshold_count = args
            .boxes
            .iter()
            .copied()
            .filter(|roi| roi.frame_clamped_area(args.width, args.height) > self.config.threshold)
            .count();

        HalfOpenBoxAreaThresholdReport {
            above_threshold_count,
            has_above_threshold: above_threshold_count > 0,
        }
    }
}

impl Default for HalfOpenBoxAreaThresholdGate {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaThresholdConfig::default())
    }
}

pub type HalfOpenBoxAreaThresholdCleanArgs<'a> = HalfOpenBoxAreaThresholdArgs<'a>;
pub type HalfOpenBoxAreaThresholdCleanConfig = HalfOpenBoxAreaThresholdConfig;
pub type HalfOpenBoxAreaThresholdCleanReport = HalfOpenBoxAreaThresholdReport;
pub type HalfOpenBoxAreaThresholdCleanScratch = HalfOpenBoxAreaThresholdScratch;

pub struct HalfOpenBoxAreaThresholdCleaner {
    gate: HalfOpenBoxAreaThresholdGate,
}

impl HalfOpenBoxAreaThresholdCleaner {
    pub fn new(config: HalfOpenBoxAreaThresholdCleanConfig) -> Self {
        Self {
            gate: HalfOpenBoxAreaThresholdGate::new(config),
        }
    }

    pub fn config(&self) -> HalfOpenBoxAreaThresholdCleanConfig {
        self.gate.config()
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxAreaThresholdCleanArgs<'_>,
        scratch: &mut HalfOpenBoxAreaThresholdCleanScratch,
    ) -> HalfOpenBoxAreaThresholdCleanReport {
        self.gate.evaluate(args, scratch)
    }
}

impl Default for HalfOpenBoxAreaThresholdCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaThresholdCleanConfig::default())
    }
}

impl HalfOpenBoxAreaRangeGate {
    pub fn new(config: HalfOpenBoxAreaRangeGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxAreaRangeGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxAreaRangeGateArgs,
        _scratch: &mut HalfOpenBoxAreaRangeGateScratch,
    ) -> HalfOpenBoxAreaRangeGateReport {
        let area = args.bbox.area();
        let passed = !self.config.enabled
            || ((self.config.min_area == 0 || area >= self.config.min_area)
                && (self.config.max_area == 0 || area <= self.config.max_area));
        HalfOpenBoxAreaRangeGateReport { area, passed }
    }
}

impl Default for HalfOpenBoxAreaRangeGate {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaRangeGateConfig::default())
    }
}

pub type HalfOpenBoxAreaRangeGateCleanArgs = HalfOpenBoxAreaRangeGateArgs;
pub type HalfOpenBoxAreaRangeGateCleanConfig = HalfOpenBoxAreaRangeGateConfig;
pub type HalfOpenBoxAreaRangeGateCleanReport = HalfOpenBoxAreaRangeGateReport;
pub type HalfOpenBoxAreaRangeGateCleanScratch = HalfOpenBoxAreaRangeGateScratch;

pub struct HalfOpenBoxAreaRangeGateCleaner {
    gate: HalfOpenBoxAreaRangeGate,
}

impl HalfOpenBoxAreaRangeGateCleaner {
    pub fn new(config: HalfOpenBoxAreaRangeGateCleanConfig) -> Self {
        Self {
            gate: HalfOpenBoxAreaRangeGate::new(config),
        }
    }

    pub fn config(&self) -> HalfOpenBoxAreaRangeGateCleanConfig {
        self.gate.config()
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxAreaRangeGateCleanArgs,
        scratch: &mut HalfOpenBoxAreaRangeGateCleanScratch,
    ) -> HalfOpenBoxAreaRangeGateCleanReport {
        self.gate.evaluate(args, scratch)
    }
}

impl Default for HalfOpenBoxAreaRangeGateCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaRangeGateCleanConfig::default())
    }
}

impl HalfOpenBoxAreaPartitioner {
    pub fn new(config: HalfOpenBoxAreaPartitionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxAreaPartitionConfig {
        self.config
    }

    pub fn partition_into(
        &self,
        args: HalfOpenBoxAreaPartitionArgs<'_>,
        _scratch: &mut HalfOpenBoxAreaPartitionScratch,
        small: &mut Vec<HalfOpenBoxU>,
        large: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxAreaPartitionReport {
        small.clear();
        large.clear();
        for roi in args.boxes.iter().copied() {
            if roi.frame_clamped_area(args.width, args.height) > self.config.large_area_threshold {
                large.push(roi);
            } else {
                small.push(roi);
            }
        }

        HalfOpenBoxAreaPartitionReport {
            input_count: args.boxes.len(),
            small_count: small.len(),
            large_count: large.len(),
        }
    }
}

impl Default for HalfOpenBoxAreaPartitioner {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaPartitionConfig::default())
    }
}

pub type HalfOpenBoxAreaPartitionCleanArgs<'a> = HalfOpenBoxAreaPartitionArgs<'a>;
pub type HalfOpenBoxAreaPartitionCleanConfig = HalfOpenBoxAreaPartitionConfig;
pub type HalfOpenBoxAreaPartitionCleanReport = HalfOpenBoxAreaPartitionReport;
pub type HalfOpenBoxAreaPartitionCleanScratch = HalfOpenBoxAreaPartitionScratch;

pub struct HalfOpenBoxAreaPartitionCleaner {
    partitioner: HalfOpenBoxAreaPartitioner,
}

impl HalfOpenBoxAreaPartitionCleaner {
    pub fn new(config: HalfOpenBoxAreaPartitionCleanConfig) -> Self {
        Self {
            partitioner: HalfOpenBoxAreaPartitioner::new(config),
        }
    }

    pub fn config(&self) -> HalfOpenBoxAreaPartitionCleanConfig {
        self.partitioner.config()
    }

    pub fn partition_into(
        &self,
        args: HalfOpenBoxAreaPartitionCleanArgs<'_>,
        scratch: &mut HalfOpenBoxAreaPartitionCleanScratch,
        small: &mut Vec<HalfOpenBoxU>,
        large: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxAreaPartitionCleanReport {
        self.partitioner.partition_into(args, scratch, small, large)
    }
}

impl Default for HalfOpenBoxAreaPartitionCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaPartitionCleanConfig::default())
    }
}

impl HalfOpenBoxTotalAreaCalculator {
    pub fn new(config: HalfOpenBoxTotalAreaConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxTotalAreaConfig {
        self.config
    }

    pub fn calculate(
        &self,
        args: HalfOpenBoxTotalAreaArgs<'_>,
        _scratch: &mut HalfOpenBoxTotalAreaScratch,
    ) -> HalfOpenBoxTotalAreaReport {
        let total_area = args
            .boxes
            .iter()
            .copied()
            .map(|roi| roi.area().max(self.config.min_box_area))
            .sum();
        HalfOpenBoxTotalAreaReport {
            total_area,
            box_count: args.boxes.len(),
        }
    }
}

impl Default for HalfOpenBoxTotalAreaCalculator {
    fn default() -> Self {
        Self::new(HalfOpenBoxTotalAreaConfig { min_box_area: 0 })
    }
}

impl HalfOpenBoxParallelGate {
    pub fn new(config: HalfOpenBoxParallelGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxParallelGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HalfOpenBoxParallelGateArgs<'_>,
        scratch: &mut HalfOpenBoxParallelGateScratch,
    ) -> HalfOpenBoxParallelGateReport {
        if !self.config.enabled || args.worker_count < 2 || args.boxes.len() < 2 {
            return HalfOpenBoxParallelGateReport::default();
        }
        if self.config.min_count == 0 && self.config.min_total_area == 0 {
            return HalfOpenBoxParallelGateReport {
                total_area: 0,
                should_parallel: true,
            };
        }
        if self.config.min_count > 0 && args.boxes.len() >= self.config.min_count {
            return HalfOpenBoxParallelGateReport {
                total_area: 0,
                should_parallel: true,
            };
        }

        let total_area = HalfOpenBoxTotalAreaCalculator::new(HalfOpenBoxTotalAreaConfig {
            min_box_area: self.config.min_box_area,
        })
        .calculate(
            HalfOpenBoxTotalAreaArgs { boxes: args.boxes },
            &mut scratch.total_area,
        )
        .total_area;

        HalfOpenBoxParallelGateReport {
            total_area,
            should_parallel: self.config.min_total_area > 0
                && total_area >= self.config.min_total_area,
        }
    }
}

impl Default for HalfOpenBoxParallelGate {
    fn default() -> Self {
        Self::new(HalfOpenBoxParallelGateConfig::default())
    }
}

impl HalfOpenBoxMergeFilter {
    pub fn new(config: HalfOpenBoxMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxMergeConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: HalfOpenBoxMergeArgs,
        scratch: &mut HalfOpenBoxMergeScratch,
    ) -> HalfOpenBoxMergeReport {
        let boxes = match self.config.policy {
            HalfOpenBoxMergePolicy::Gap {
                gap,
                max_frame_percent,
            } => merge_until_stable(args, scratch, |a, b, frame_area| {
                if !a.overlaps_with_gap(b, gap) {
                    return None;
                }
                let merged = a.union(b);
                (merged.area().saturating_mul(100) <= frame_area.saturating_mul(max_frame_percent))
                    .then_some(merged)
            }),
            HalfOpenBoxMergePolicy::CountGridStrict => {
                merge_countgrid(args, scratch, CountGridMergePolicy::Strict)
            }
            HalfOpenBoxMergePolicy::CountGridHysteresis => {
                merge_countgrid(args, scratch, CountGridMergePolicy::Hysteresis)
            }
            HalfOpenBoxMergePolicy::CountGridHysteresisAxis24 => {
                merge_countgrid(args, scratch, CountGridMergePolicy::HysteresisAxis24)
            }
            HalfOpenBoxMergePolicy::CountGridHysteresisSmallUnion => {
                merge_countgrid(args, scratch, CountGridMergePolicy::HysteresisSmallUnion)
            }
            HalfOpenBoxMergePolicy::CountGridHysteresisOverlap => {
                merge_countgrid(args, scratch, CountGridMergePolicy::HysteresisOverlap)
            }
        };
        HalfOpenBoxMergeReport { boxes }
    }
}

impl HalfOpenBoxContainedChildPruner {
    pub fn new(config: HalfOpenBoxContainedChildPruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxContainedChildPruneConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: HalfOpenBoxContainedChildPruneArgs,
        scratch: &mut HalfOpenBoxContainedChildPruneScratch,
    ) -> HalfOpenBoxContainedChildPruneReport {
        if args.boxes.len() <= 1 {
            return HalfOpenBoxContainedChildPruneReport {
                boxes: args.boxes,
                removed: 0,
            };
        }

        let frame_area = args.width.saturating_mul(args.height);
        scratch.order.clear();
        scratch.order.extend(0..args.boxes.len());
        scratch
            .order
            .sort_by_key(|&index| core::cmp::Reverse(args.boxes[index].area()));
        scratch.removed.clear();
        scratch.removed.resize(args.boxes.len(), false);

        for &child_index in scratch.order.iter().rev() {
            let child = args.boxes[child_index];
            let child_area = child.area();
            if child_area == 0 {
                scratch.removed[child_index] = true;
                continue;
            }
            for &parent_index in &scratch.order {
                if parent_index == child_index || scratch.removed[parent_index] {
                    continue;
                }
                let parent = args.boxes[parent_index];
                let parent_area = parent.area();
                if parent_area <= child_area
                    || parent_area.saturating_mul(100)
                        > frame_area.saturating_mul(self.config.parent_max_frame_percent)
                {
                    continue;
                }
                if child.intersection_area(parent).saturating_mul(100)
                    >= child_area.saturating_mul(self.config.child_intersection_percent)
                {
                    scratch.removed[child_index] = true;
                    break;
                }
            }
        }

        let removed = scratch.removed.iter().filter(|removed| **removed).count();
        let boxes = args
            .boxes
            .into_iter()
            .enumerate()
            .filter_map(|(index, b)| (!scratch.removed[index]).then_some(b))
            .collect();
        HalfOpenBoxContainedChildPruneReport { boxes, removed }
    }
}

impl Default for HalfOpenBoxContainedChildPruner {
    fn default() -> Self {
        Self::new(HalfOpenBoxContainedChildPruneConfig {
            parent_max_frame_percent: 25,
            child_intersection_percent: 85,
        })
    }
}

impl HalfOpenBoxLargeParentPruner {
    pub fn new(config: HalfOpenBoxLargeParentPruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxLargeParentPruneConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: HalfOpenBoxLargeParentPruneArgs,
        scratch: &mut HalfOpenBoxLargeParentPruneScratch,
    ) -> HalfOpenBoxLargeParentPruneReport {
        let frame_area = args.width.saturating_mul(args.height);
        scratch.keep.clear();
        scratch.keep.resize(args.boxes.len(), true);

        for (i, parent) in args.boxes.iter().copied().enumerate() {
            let parent_area = parent.area();
            if parent_area.saturating_mul(100)
                <= frame_area.saturating_mul(self.config.parent_min_frame_percent)
            {
                continue;
            }
            let mut children = 0usize;
            for (j, child) in args.boxes.iter().copied().enumerate() {
                let child_area = child.area();
                if i == j || child_area >= parent_area {
                    continue;
                }
                if parent.intersection_area(child).saturating_mul(100)
                    >= child_area.saturating_mul(self.config.child_intersection_percent)
                {
                    children += 1;
                    if children >= self.config.min_children {
                        scratch.keep[i] = false;
                        break;
                    }
                }
            }
        }

        let removed = scratch.keep.iter().filter(|keep| !**keep).count();
        let boxes = args
            .boxes
            .into_iter()
            .zip(scratch.keep.iter().copied())
            .filter_map(|(b, keep)| keep.then_some(b))
            .collect();
        HalfOpenBoxLargeParentPruneReport { boxes, removed }
    }
}

impl Default for HalfOpenBoxLargeParentPruner {
    fn default() -> Self {
        Self::new(HalfOpenBoxLargeParentPruneConfig {
            parent_min_frame_percent: 22,
            child_intersection_percent: 85,
            min_children: 4,
        })
    }
}

impl HalfOpenBoxOverlapDeduper {
    pub fn new(config: HalfOpenBoxOverlapDedupConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxOverlapDedupConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: HalfOpenBoxOverlapDedupArgs,
        _scratch: &mut HalfOpenBoxOverlapDedupScratch,
    ) -> HalfOpenBoxOverlapDedupReport {
        let candidate_area = args.candidate.area();
        if candidate_area == 0 {
            return HalfOpenBoxOverlapDedupReport {
                boxes: args.existing,
                inserted: false,
            };
        }
        for existing in args.existing.iter().copied() {
            let min_area = candidate_area.min(existing.area()).max(1);
            if args
                .candidate
                .intersection_area(existing)
                .saturating_mul(100)
                >= min_area.saturating_mul(self.config.overlap_percent)
            {
                return HalfOpenBoxOverlapDedupReport {
                    boxes: args.existing,
                    inserted: false,
                };
            }
        }

        let mut boxes = args.existing;
        boxes.push(args.candidate);
        HalfOpenBoxOverlapDedupReport {
            boxes,
            inserted: true,
        }
    }

    pub fn insert_in_place(
        &self,
        boxes: &mut Vec<HalfOpenBoxU>,
        candidate: HalfOpenBoxU,
        scratch: &mut HalfOpenBoxOverlapDedupScratch,
    ) -> bool {
        let report = self.apply(
            HalfOpenBoxOverlapDedupArgs {
                existing: core::mem::take(boxes),
                candidate,
            },
            scratch,
        );
        *boxes = report.boxes;
        report.inserted
    }

    pub fn dedup_into(
        &self,
        args: HalfOpenBoxOverlapDedupBatchArgs<'_>,
        scratch: &mut HalfOpenBoxOverlapDedupScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxOverlapDedupBatchReport {
        scratch.boxes.clear();
        for candidate in args.boxes.iter().copied() {
            if candidate.area() == 0 {
                continue;
            }
            let candidate_area = candidate.area();
            let overlaps_existing = scratch.boxes.iter().copied().any(|existing| {
                let min_area = candidate_area.min(existing.area()).max(1);
                candidate.intersection_area(existing).saturating_mul(100)
                    >= min_area.saturating_mul(self.config.overlap_percent)
            });
            if !overlaps_existing {
                scratch.boxes.push(candidate);
            }
        }

        dst.clear();
        dst.extend_from_slice(&scratch.boxes);
        HalfOpenBoxOverlapDedupBatchReport {
            input_count: args.boxes.len(),
            kept_count: dst.len(),
        }
    }

    pub fn dedup_in_place(
        &self,
        boxes: &mut Vec<HalfOpenBoxU>,
        scratch: &mut HalfOpenBoxOverlapDedupScratch,
    ) -> HalfOpenBoxOverlapDedupBatchReport {
        let input = core::mem::take(boxes);
        self.dedup_into(
            HalfOpenBoxOverlapDedupBatchArgs { boxes: &input },
            scratch,
            boxes,
        )
    }
}

impl Default for HalfOpenBoxOverlapDeduper {
    fn default() -> Self {
        Self::new(HalfOpenBoxOverlapDedupConfig {
            overlap_percent: 88,
        })
    }
}

impl HalfOpenBoxCoverMarker {
    pub fn new(config: HalfOpenBoxCoverMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxCoverMarkConfig {
        self.config
    }

    pub fn mark(
        &self,
        args: HalfOpenBoxCoverMarkArgs<'_>,
        _scratch: &mut HalfOpenBoxCoverMarkScratch,
    ) -> HalfOpenBoxCoverMarkReport {
        let mut marked_count = 0usize;
        for (candidate_index, candidate) in args.candidates.iter().copied().enumerate() {
            let candidate = candidate.clamp_to_frame(args.width, args.height);
            let candidate_area = candidate.area().max(1);
            let cover_x100 = if self.config.large_candidate_area > 0
                && candidate_area >= self.config.large_candidate_area
            {
                self.config
                    .large_candidate_cover_x100
                    .max(self.config.min_cover_x100)
            } else {
                self.config.min_cover_x100
            };

            for cover_box in args.cover_boxes.iter().copied() {
                let cover_box = cover_box.clamp_to_frame(args.width, args.height);
                if candidate.intersection_area(cover_box).saturating_mul(100)
                    < candidate_area.saturating_mul(cover_x100)
                {
                    continue;
                }
                if let Some(mark) = args.marks.get_mut(candidate_index)
                    && *mark == 0
                {
                    *mark = 1;
                    marked_count += 1;
                }
                break;
            }
        }

        HalfOpenBoxCoverMarkReport {
            candidate_count: args.candidates.len(),
            cover_box_count: args.cover_boxes.len(),
            marked_count,
        }
    }
}

impl Default for HalfOpenBoxCoverMarker {
    fn default() -> Self {
        Self::new(HalfOpenBoxCoverMarkConfig::default())
    }
}

impl HalfOpenBoxCoverMarkCleaner {
    pub fn new(config: HalfOpenBoxCoverMarkCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxCoverMarkCleanConfig {
        self.config
    }

    pub fn mark(
        &self,
        args: HalfOpenBoxCoverMarkCleanArgs<'_>,
        scratch: &mut HalfOpenBoxCoverMarkCleanScratch,
    ) -> HalfOpenBoxCoverMarkCleanReport {
        HalfOpenBoxCoverMarker::new(self.config).mark(args, scratch)
    }
}

impl Default for HalfOpenBoxCoverMarkCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxCoverMarkCleanConfig::default())
    }
}

impl HalfOpenBoxMarkFilter {
    pub fn new(config: HalfOpenBoxMarkFilterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxMarkFilterConfig {
        self.config
    }

    pub fn filter_into(
        &self,
        args: HalfOpenBoxMarkFilterArgs<'_>,
        _scratch: &mut HalfOpenBoxMarkFilterScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxMarkFilterReport {
        dst.clear();
        for (index, candidate) in args.boxes.iter().copied().enumerate() {
            let marked = args.marks.get(index).copied().unwrap_or(0) != 0;
            if marked == self.config.keep_marked {
                dst.push(candidate);
            }
        }

        HalfOpenBoxMarkFilterReport {
            input_count: args.boxes.len(),
            output_count: dst.len(),
        }
    }
}

impl Default for HalfOpenBoxMarkFilter {
    fn default() -> Self {
        Self::new(HalfOpenBoxMarkFilterConfig { keep_marked: false })
    }
}

impl HalfOpenBoxMarkFilterCleaner {
    pub fn new(config: HalfOpenBoxMarkFilterCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxMarkFilterCleanConfig {
        self.config
    }

    pub fn filter_into(
        &self,
        args: HalfOpenBoxMarkFilterCleanArgs<'_>,
        scratch: &mut HalfOpenBoxMarkFilterCleanScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> HalfOpenBoxMarkFilterCleanReport {
        HalfOpenBoxMarkFilter::new(self.config).filter_into(args, scratch, dst)
    }
}

impl Default for HalfOpenBoxMarkFilterCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxMarkFilterCleanConfig { keep_marked: false })
    }
}

impl Default for HalfOpenBoxMergeFilter {
    fn default() -> Self {
        Self::new(HalfOpenBoxMergeConfig {
            policy: HalfOpenBoxMergePolicy::CountGridHysteresis,
        })
    }
}

impl HalfOpenBoxAreaBalancedSplitter {
    pub fn new(config: HalfOpenBoxAreaBalancedSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HalfOpenBoxAreaBalancedSplitConfig {
        self.config
    }

    pub fn split(
        &self,
        args: HalfOpenBoxAreaBalancedSplitArgs<'_>,
        _scratch: &mut HalfOpenBoxAreaBalancedSplitScratch,
    ) -> HalfOpenBoxAreaBalancedSplitReport {
        let _ = self.config;
        match args.boxes.len() {
            0 => HalfOpenBoxAreaBalancedSplitReport::default(),
            1 => HalfOpenBoxAreaBalancedSplitReport {
                left: Some((0, 1)),
                total_area: args.boxes[0].area().max(1),
                split_index: 1,
                ..HalfOpenBoxAreaBalancedSplitReport::default()
            },
            len => {
                let total_area = args
                    .boxes
                    .iter()
                    .copied()
                    .map(|roi| roi.area().max(1))
                    .sum::<usize>();
                let target = total_area.div_ceil(2).max(1);
                let mut area = 0usize;
                let mut split = 1usize;
                for (index, roi) in args.boxes.iter().copied().enumerate().take(len - 1) {
                    area = area.saturating_add(roi.area().max(1));
                    if area >= target {
                        split = index + 1;
                        break;
                    }
                }
                HalfOpenBoxAreaBalancedSplitReport {
                    left: Some((0, split)),
                    right: Some((split, len)),
                    total_area,
                    split_index: split,
                }
            }
        }
    }
}

impl HalfOpenBoxAreaBalancedSplitCleaner {
    pub fn new(config: HalfOpenBoxAreaBalancedSplitCleanConfig) -> Self {
        Self {
            splitter: HalfOpenBoxAreaBalancedSplitter::new(config),
        }
    }

    pub fn config(&self) -> HalfOpenBoxAreaBalancedSplitCleanConfig {
        self.splitter.config()
    }

    pub fn split(
        &self,
        args: HalfOpenBoxAreaBalancedSplitCleanArgs<'_>,
        scratch: &mut HalfOpenBoxAreaBalancedSplitCleanScratch,
    ) -> HalfOpenBoxAreaBalancedSplitCleanReport {
        self.splitter.split(args, scratch)
    }
}

impl Default for HalfOpenBoxAreaBalancedSplitter {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaBalancedSplitConfig)
    }
}

impl Default for HalfOpenBoxAreaBalancedSplitCleaner {
    fn default() -> Self {
        Self::new(HalfOpenBoxAreaBalancedSplitConfig)
    }
}

impl HalfOpenBoxExactDeduper {
    pub fn apply(
        &self,
        args: HalfOpenBoxExactDedupArgs,
        scratch: &mut HalfOpenBoxExactDedupScratch,
    ) -> HalfOpenBoxExactDedupReport {
        if args.boxes.len() <= 1 {
            return HalfOpenBoxExactDedupReport {
                boxes: args.boxes,
                removed: 0,
            };
        }

        let original_len = args.boxes.len();
        scratch.out.clear();
        for b in args.boxes {
            if !scratch.out.contains(&b) {
                scratch.out.push(b);
            }
        }

        let boxes = core::mem::take(&mut scratch.out);
        HalfOpenBoxExactDedupReport {
            removed: original_len.saturating_sub(boxes.len()),
            boxes,
        }
    }
}

#[derive(Clone, Copy)]
enum CountGridMergePolicy {
    Strict,
    Hysteresis,
    HysteresisAxis24,
    HysteresisSmallUnion,
    HysteresisOverlap,
}

fn merge_countgrid(
    args: HalfOpenBoxMergeArgs,
    scratch: &mut HalfOpenBoxMergeScratch,
    policy: CountGridMergePolicy,
) -> Vec<HalfOpenBoxU> {
    merge_until_stable(args, scratch, |current, other, frame_area| {
        let merged = current.union(other);
        let merged_area = merged.area();
        let before = current
            .area()
            .saturating_add(other.area())
            .saturating_sub(current.intersection_area(other))
            .max(1);
        let width = merged.x1.saturating_sub(merged.x0);
        let height = merged.y1.saturating_sub(merged.y0);
        let min_side = width.min(height).max(1);
        let max_side = width.max(height);

        let accepted = match policy {
            CountGridMergePolicy::Strict => {
                current.overlaps_with_gap(other, 16)
                    && merged_area.saturating_mul(100) <= frame_area.saturating_mul(10)
                    && max_side.saturating_mul(10) <= min_side.saturating_mul(28)
                    && merged_area.saturating_mul(10) <= before.saturating_mul(27)
            }
            CountGridMergePolicy::Hysteresis => {
                current.overlaps_with_gap(other, 8)
                    && merged_area.saturating_mul(100) <= frame_area.saturating_mul(12)
                    && max_side.saturating_mul(10) <= min_side.saturating_mul(32)
                    && merged_area.saturating_mul(10) <= before.saturating_mul(34)
            }
            CountGridMergePolicy::HysteresisAxis24 => {
                let current_w = current.x1.saturating_sub(current.x0).max(1);
                let current_h = current.y1.saturating_sub(current.y0).max(1);
                let other_w = other.x1.saturating_sub(other.x0).max(1);
                let other_h = other.y1.saturating_sub(other.y0).max(1);
                let x_gap = interval_gap(current.x0, current.x1, other.x0, other.x1);
                let y_gap = interval_gap(current.y0, current.y1, other.y0, other.y1);
                let x_overlap = interval_overlap(current.x0, current.x1, other.x0, other.x1);
                let y_overlap = interval_overlap(current.y0, current.y1, other.y0, other.y1);
                let horizontal_bridge =
                    x_gap <= 24 && y_overlap.saturating_mul(100) >= current_h.min(other_h) * 60;
                let vertical_bridge =
                    y_gap <= 24 && x_overlap.saturating_mul(100) >= current_w.min(other_w) * 60;

                (horizontal_bridge || vertical_bridge)
                    && merged_area.saturating_mul(100) <= frame_area.saturating_mul(12)
                    && max_side.saturating_mul(10) <= min_side.saturating_mul(32)
                    && merged_area.saturating_mul(10) <= before.saturating_mul(42)
            }
            CountGridMergePolicy::HysteresisSmallUnion => {
                current.overlaps_with_gap(other, 32)
                    && merged_area.saturating_mul(100) <= frame_area.saturating_mul(3)
                    && max_side.saturating_mul(10) <= min_side.saturating_mul(32)
                    && merged_area.saturating_mul(10) <= before.saturating_mul(34)
            }
            CountGridMergePolicy::HysteresisOverlap => {
                let overlap = current.intersection_area(other);
                let min_area = current.area().min(other.area()).max(1);
                overlap > 0
                    && overlap.saturating_mul(100) >= min_area.saturating_mul(65)
                    && merged_area.saturating_mul(100) <= frame_area.saturating_mul(30)
                    && max_side.saturating_mul(10) <= min_side.saturating_mul(32)
                    && merged_area.saturating_mul(10) <= before.saturating_mul(34)
            }
        };

        accepted.then_some(merged)
    })
}

fn merge_until_stable(
    args: HalfOpenBoxMergeArgs,
    scratch: &mut HalfOpenBoxMergeScratch,
    mut merge_pair: impl FnMut(HalfOpenBoxU, HalfOpenBoxU, usize) -> Option<HalfOpenBoxU>,
) -> Vec<HalfOpenBoxU> {
    if args.boxes.len() <= 1 {
        return args.boxes;
    }
    let frame_area = args.width.saturating_mul(args.height);
    let mut boxes = args.boxes;
    let mut changed = true;
    while changed {
        changed = false;
        scratch.out.clear();
        scratch.used.clear();
        scratch.used.resize(boxes.len(), false);
        for i in 0..boxes.len() {
            if scratch.used[i] {
                continue;
            }
            let mut current = boxes[i];
            scratch.used[i] = true;
            for (j, other) in boxes.iter().copied().enumerate().skip(i + 1) {
                if scratch.used[j] {
                    continue;
                }
                let Some(merged) = merge_pair(current, other, frame_area) else {
                    continue;
                };
                current = merged;
                scratch.used[j] = true;
                changed = true;
            }
            scratch.out.push(current);
        }
        core::mem::swap(&mut boxes, &mut scratch.out);
    }
    boxes
}

fn interval_overlap(a0: usize, a1: usize, b0: usize, b1: usize) -> usize {
    a1.min(b1).saturating_sub(a0.max(b0))
}

fn interval_gap(a0: usize, a1: usize, b0: usize, b1: usize) -> usize {
    if a1 < b0 {
        b0 - a1
    } else {
        a0.saturating_sub(b1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_boxes_by_gap_with_frame_limit() {
        let mut scratch = HalfOpenBoxMergeScratch::default();
        let report = HalfOpenBoxMergeFilter::new(HalfOpenBoxMergeConfig {
            policy: HalfOpenBoxMergePolicy::Gap {
                gap: 4,
                max_frame_percent: 50,
            },
        })
        .apply(
            HalfOpenBoxMergeArgs {
                boxes: vec![
                    HalfOpenBoxU::new(1, 1, 5, 5).unwrap(),
                    HalfOpenBoxU::new(8, 1, 12, 5).unwrap(),
                    HalfOpenBoxU::new(70, 70, 80, 80).unwrap(),
                ],
                width: 100,
                height: 100,
            },
            &mut scratch,
        );

        assert_eq!(report.boxes.len(), 2);
        assert_eq!(report.boxes[0], HalfOpenBoxU::new(1, 1, 12, 5).unwrap());
    }

    #[test]
    fn strict_countgrid_rejects_high_aspect_merge() {
        let mut scratch = HalfOpenBoxMergeScratch::default();
        let report = HalfOpenBoxMergeFilter::new(HalfOpenBoxMergeConfig {
            policy: HalfOpenBoxMergePolicy::CountGridStrict,
        })
        .apply(
            HalfOpenBoxMergeArgs {
                boxes: vec![
                    HalfOpenBoxU::new(0, 0, 8, 8).unwrap(),
                    HalfOpenBoxU::new(20, 0, 28, 8).unwrap(),
                ],
                width: 100,
                height: 100,
            },
            &mut scratch,
        );

        assert_eq!(report.boxes.len(), 2);
    }

    #[test]
    fn prunes_children_mostly_inside_a_smaller_parent() {
        let mut scratch = HalfOpenBoxContainedChildPruneScratch::default();
        let report = HalfOpenBoxContainedChildPruner::default().apply(
            HalfOpenBoxContainedChildPruneArgs {
                boxes: vec![
                    HalfOpenBoxU::new(0, 0, 20, 20).unwrap(),
                    HalfOpenBoxU::new(2, 2, 8, 8).unwrap(),
                    HalfOpenBoxU::new(70, 70, 80, 80).unwrap(),
                ],
                width: 100,
                height: 100,
            },
            &mut scratch,
        );

        assert_eq!(report.removed, 1);
        assert_eq!(report.boxes.len(), 2);
        assert!(
            !report
                .boxes
                .contains(&HalfOpenBoxU::new(2, 2, 8, 8).unwrap())
        );
    }

    #[test]
    fn prunes_large_parent_with_enough_contained_children() {
        let mut scratch = HalfOpenBoxLargeParentPruneScratch::default();
        let report = HalfOpenBoxLargeParentPruner::default().apply(
            HalfOpenBoxLargeParentPruneArgs {
                boxes: vec![
                    HalfOpenBoxU::new(0, 0, 60, 60).unwrap(),
                    HalfOpenBoxU::new(2, 2, 8, 8).unwrap(),
                    HalfOpenBoxU::new(12, 2, 18, 8).unwrap(),
                    HalfOpenBoxU::new(2, 12, 8, 18).unwrap(),
                    HalfOpenBoxU::new(12, 12, 18, 18).unwrap(),
                ],
                width: 100,
                height: 100,
            },
            &mut scratch,
        );

        assert_eq!(report.removed, 1);
        assert_eq!(report.boxes.len(), 4);
        assert!(
            !report
                .boxes
                .contains(&HalfOpenBoxU::new(0, 0, 60, 60).unwrap())
        );
    }

    #[test]
    fn dedups_candidate_by_overlap_with_existing_box() {
        let mut scratch = HalfOpenBoxOverlapDedupScratch::default();
        let report = HalfOpenBoxOverlapDeduper::default().apply(
            HalfOpenBoxOverlapDedupArgs {
                existing: vec![HalfOpenBoxU::new(0, 0, 10, 10).unwrap()],
                candidate: HalfOpenBoxU::new(1, 1, 9, 9).unwrap(),
            },
            &mut scratch,
        );

        assert!(!report.inserted);
        assert_eq!(report.boxes.len(), 1);
    }

    #[test]
    fn insert_in_place_appends_only_non_overlapping_box() {
        let mut boxes = vec![HalfOpenBoxU::new(0, 0, 10, 10).unwrap()];
        let mut scratch = HalfOpenBoxOverlapDedupScratch::default();
        let deduper = HalfOpenBoxOverlapDeduper::default();

        assert!(!deduper.insert_in_place(
            &mut boxes,
            HalfOpenBoxU::new(1, 1, 9, 9).unwrap(),
            &mut scratch,
        ));
        assert_eq!(boxes, vec![HalfOpenBoxU::new(0, 0, 10, 10).unwrap()]);

        assert!(deduper.insert_in_place(
            &mut boxes,
            HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
            &mut scratch,
        ));
        assert_eq!(
            boxes,
            vec![
                HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
                HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
            ]
        );
    }

    #[test]
    fn batch_dedups_boxes_by_overlap_preserving_first_kept() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(1, 1, 9, 9).unwrap(),
            HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
            HalfOpenBoxU {
                x0: 30,
                y0: 30,
                x1: 30,
                y1: 31,
            },
        ];
        let mut scratch = HalfOpenBoxOverlapDedupScratch::default();
        let mut dst = Vec::new();

        let report = HalfOpenBoxOverlapDeduper::default().dedup_into(
            HalfOpenBoxOverlapDedupBatchArgs { boxes: &boxes },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.input_count, 4);
        assert_eq!(report.kept_count, 2);
        assert_eq!(
            dst,
            vec![
                HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
                HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
            ]
        );
    }

    #[test]
    fn in_place_overlap_dedup_rewrites_input_boxes() {
        let mut boxes = vec![
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(1, 1, 9, 9).unwrap(),
            HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
        ];
        let mut scratch = HalfOpenBoxOverlapDedupScratch::default();

        let report = HalfOpenBoxOverlapDeduper::default().dedup_in_place(&mut boxes, &mut scratch);

        assert_eq!(report.input_count, 3);
        assert_eq!(report.kept_count, 2);
        assert_eq!(
            boxes,
            vec![
                HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
                HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
            ]
        );
    }

    #[test]
    fn cover_marker_marks_candidates_by_cover_thresholds() {
        let candidates = [
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(20, 0, 40, 20).unwrap(),
            HalfOpenBoxU::new(50, 0, 60, 10).unwrap(),
        ];
        let cover_boxes = [
            HalfOpenBoxU::new(0, 0, 4, 10).unwrap(),
            HalfOpenBoxU::new(20, 0, 30, 20).unwrap(),
        ];
        let mut marks = [0u8; 3];
        let mut scratch = HalfOpenBoxCoverMarkScratch;

        let report = HalfOpenBoxCoverMarker::new(HalfOpenBoxCoverMarkConfig {
            min_cover_x100: 40,
            large_candidate_area: 300,
            large_candidate_cover_x100: 50,
        })
        .mark(
            HalfOpenBoxCoverMarkArgs {
                candidates: &candidates,
                cover_boxes: &cover_boxes,
                width: 100,
                height: 100,
                marks: &mut marks,
            },
            &mut scratch,
        );

        assert_eq!(report.candidate_count, 3);
        assert_eq!(report.cover_box_count, 2);
        assert_eq!(report.marked_count, 2);
        assert_eq!(marks, [1, 1, 0]);
    }

    #[test]
    fn mark_filter_keeps_unmarked_boxes_by_default() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(20, 20, 30, 30).unwrap(),
            HalfOpenBoxU::new(40, 40, 50, 50).unwrap(),
        ];
        let marks = [1u8, 0, 1];
        let mut dst = Vec::new();
        let mut scratch = HalfOpenBoxMarkFilterScratch;

        let report = HalfOpenBoxMarkFilter::default().filter_into(
            HalfOpenBoxMarkFilterArgs {
                boxes: &boxes,
                marks: &marks,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.input_count, 3);
        assert_eq!(report.output_count, 1);
        assert_eq!(dst, vec![HalfOpenBoxU::new(20, 20, 30, 30).unwrap()]);
    }

    #[test]
    fn prepares_boxes_by_filtering_clamping_and_splitting() {
        let boxes = [
            HalfOpenBoxU {
                x0: 1,
                y0: 1,
                x1: 1,
                y1: 5,
            },
            HalfOpenBoxU::new(2, 2, 6, 6).unwrap(),
            HalfOpenBoxU::new(0, 0, 9, 5).unwrap(),
        ];
        let mut scratch = HalfOpenBoxPrepareScratch;
        let mut dst = Vec::new();

        let report = HalfOpenBoxPreparer::new(HalfOpenBoxPrepareConfig {
            min_area: 4,
            max_area: 0,
            split_size: 4,
            split_pad: 1,
        })
        .prepare_into(
            HalfOpenBoxPrepareArgs {
                boxes: &boxes,
                width: 8,
                height: 5,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.input_count, 3);
        assert_eq!(report.output_count, 5);
        assert_eq!(dst[0], HalfOpenBoxU::new(2, 2, 6, 5).unwrap());
        assert_eq!(dst[1], HalfOpenBoxU::new(0, 0, 5, 5).unwrap());
        assert_eq!(
            dst.last().copied(),
            Some(HalfOpenBoxU::new(3, 3, 8, 5).unwrap())
        );
    }

    #[test]
    fn stripe_splitter_splits_tall_boxes_before_wide_boxes() {
        let boxes = [HalfOpenBoxU::new(0, 0, 12, 12).unwrap()];
        let mut scratch = HalfOpenBoxStripeSplitScratch;
        let mut dst = Vec::new();

        let report = HalfOpenBoxStripeSplitter::new(HalfOpenBoxStripeSplitConfig {
            split_count: 3,
            min_area: 16,
            min_span: 4,
            overlap: 1,
        })
        .split_into(
            HalfOpenBoxStripeSplitArgs {
                boxes: &boxes,
                width: 20,
                height: 20,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(
            report,
            HalfOpenBoxStripeSplitReport {
                input_count: 1,
                output_count: 3,
                split_box_count: 1,
            }
        );
        assert_eq!(
            dst,
            vec![
                HalfOpenBoxU::new(0, 0, 12, 5).unwrap(),
                HalfOpenBoxU::new(0, 3, 12, 9).unwrap(),
                HalfOpenBoxU::new(0, 7, 12, 12).unwrap(),
            ]
        );
    }

    #[test]
    fn stripe_splitter_splits_wide_boxes_when_height_is_too_short() {
        let boxes = [HalfOpenBoxU::new(0, 0, 12, 6).unwrap()];
        let mut scratch = HalfOpenBoxStripeSplitScratch;
        let mut dst = Vec::new();

        let report = HalfOpenBoxStripeSplitter::new(HalfOpenBoxStripeSplitConfig {
            split_count: 3,
            min_area: 16,
            min_span: 4,
            overlap: 1,
        })
        .split_into(
            HalfOpenBoxStripeSplitArgs {
                boxes: &boxes,
                width: 20,
                height: 20,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.output_count, 3);
        assert_eq!(report.split_box_count, 1);
        assert_eq!(
            dst,
            vec![
                HalfOpenBoxU::new(0, 0, 5, 6).unwrap(),
                HalfOpenBoxU::new(3, 0, 9, 6).unwrap(),
                HalfOpenBoxU::new(7, 0, 12, 6).unwrap(),
            ]
        );
    }

    #[test]
    fn stripe_splitter_clamps_and_keeps_small_boxes() {
        let boxes = [
            HalfOpenBoxU {
                x0: 8,
                y0: 8,
                x1: 16,
                y1: 16,
            },
            HalfOpenBoxU::new(1, 1, 3, 3).unwrap(),
        ];
        let mut scratch = HalfOpenBoxStripeSplitScratch;
        let mut dst = Vec::new();

        let report = HalfOpenBoxStripeSplitter::new(HalfOpenBoxStripeSplitConfig {
            split_count: 2,
            min_area: 16,
            min_span: 4,
            overlap: 2,
        })
        .split_into(
            HalfOpenBoxStripeSplitArgs {
                boxes: &boxes,
                width: 10,
                height: 10,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.input_count, 2);
        assert_eq!(report.output_count, 2);
        assert_eq!(report.split_box_count, 0);
        assert_eq!(
            dst,
            vec![
                HalfOpenBoxU::new(8, 8, 10, 10).unwrap(),
                HalfOpenBoxU::new(1, 1, 3, 3).unwrap(),
            ]
        );
    }

    #[test]
    fn area_threshold_gate_uses_frame_clamped_area() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 3, 3).unwrap(),
            HalfOpenBoxU::new(8, 8, 14, 14).unwrap(),
            HalfOpenBoxU::new(20, 20, 24, 24).unwrap(),
        ];
        let mut scratch = HalfOpenBoxAreaThresholdScratch;

        let report =
            HalfOpenBoxAreaThresholdGate::new(HalfOpenBoxAreaThresholdConfig { threshold: 8 })
                .evaluate(
                    HalfOpenBoxAreaThresholdArgs {
                        boxes: &boxes,
                        width: 10,
                        height: 10,
                    },
                    &mut scratch,
                );

        assert_eq!(report.above_threshold_count, 1);
        assert!(report.has_above_threshold);
    }

    #[test]
    fn area_range_gate_checks_single_box_area() {
        let bbox = HalfOpenBoxU::new(2, 3, 12, 8).unwrap();
        let mut scratch = HalfOpenBoxAreaRangeGateCleanScratch::default();
        let cleaner = HalfOpenBoxAreaRangeGateCleaner::new(HalfOpenBoxAreaRangeGateCleanConfig {
            enabled: true,
            min_area: 40,
            max_area: 60,
        });

        let report = cleaner.evaluate(HalfOpenBoxAreaRangeGateCleanArgs { bbox }, &mut scratch);

        assert_eq!(
            report,
            HalfOpenBoxAreaRangeGateCleanReport {
                area: 50,
                passed: true,
            }
        );
        assert!(
            !HalfOpenBoxAreaRangeGateCleaner::new(HalfOpenBoxAreaRangeGateCleanConfig {
                enabled: true,
                min_area: 51,
                max_area: 0,
            })
            .evaluate(HalfOpenBoxAreaRangeGateCleanArgs { bbox }, &mut scratch)
            .passed
        );
    }

    #[test]
    fn area_partitioner_splits_by_frame_clamped_area() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 3, 3).unwrap(),
            HalfOpenBoxU::new(8, 8, 14, 14).unwrap(),
            HalfOpenBoxU::new(0, 0, 5, 5).unwrap(),
        ];
        let mut small = Vec::new();
        let mut large = Vec::new();
        let mut scratch = HalfOpenBoxAreaPartitionScratch;

        let report = HalfOpenBoxAreaPartitioner::new(HalfOpenBoxAreaPartitionConfig {
            large_area_threshold: 10,
        })
        .partition_into(
            HalfOpenBoxAreaPartitionArgs {
                boxes: &boxes,
                width: 10,
                height: 10,
            },
            &mut scratch,
            &mut small,
            &mut large,
        );

        assert_eq!(report.input_count, 3);
        assert_eq!(report.small_count, 2);
        assert_eq!(report.large_count, 1);
        assert_eq!(
            small,
            vec![
                HalfOpenBoxU::new(0, 0, 3, 3).unwrap(),
                HalfOpenBoxU::new(8, 8, 14, 14).unwrap(),
            ]
        );
        assert_eq!(large, vec![HalfOpenBoxU::new(0, 0, 5, 5).unwrap()]);
    }

    #[test]
    fn area_balanced_split_handles_empty_and_single_boxes() {
        let mut scratch = HalfOpenBoxAreaBalancedSplitScratch;
        let empty = HalfOpenBoxAreaBalancedSplitter::default().split(
            HalfOpenBoxAreaBalancedSplitArgs { boxes: &[] },
            &mut scratch,
        );

        assert_eq!(empty, HalfOpenBoxAreaBalancedSplitReport::default());

        let one_box = [HalfOpenBoxU::new(0, 0, 4, 5).unwrap()];
        let single = HalfOpenBoxAreaBalancedSplitter::default().split(
            HalfOpenBoxAreaBalancedSplitArgs { boxes: &one_box },
            &mut scratch,
        );

        assert_eq!(single.left, Some((0, 1)));
        assert_eq!(single.right, None);
        assert_eq!(single.total_area, 20);
        assert_eq!(single.split_index, 1);
    }

    #[test]
    fn area_balanced_split_uses_cumulative_box_area() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 10, 10).unwrap(),
            HalfOpenBoxU::new(0, 0, 2, 5).unwrap(),
            HalfOpenBoxU::new(0, 0, 5, 4).unwrap(),
        ];
        let mut scratch = HalfOpenBoxAreaBalancedSplitScratch;

        let report = HalfOpenBoxAreaBalancedSplitter::default().split(
            HalfOpenBoxAreaBalancedSplitArgs { boxes: &boxes },
            &mut scratch,
        );

        assert_eq!(report.total_area, 130);
        assert_eq!(report.left, Some((0, 1)));
        assert_eq!(report.right, Some((1, 3)));
        assert_eq!(report.split_index, 1);
    }

    #[test]
    fn total_area_can_apply_minimum_per_box_area() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 4, 5).unwrap(),
            HalfOpenBoxU {
                x0: 2,
                y0: 2,
                x1: 2,
                y1: 7,
            },
            HalfOpenBoxU::new(10, 10, 11, 11).unwrap(),
        ];
        let mut scratch = HalfOpenBoxTotalAreaScratch;

        let report =
            HalfOpenBoxTotalAreaCalculator::new(HalfOpenBoxTotalAreaConfig { min_box_area: 1 })
                .calculate(HalfOpenBoxTotalAreaArgs { boxes: &boxes }, &mut scratch);

        assert_eq!(report.total_area, 22);
        assert_eq!(report.box_count, 3);
    }

    #[test]
    fn parallel_gate_uses_count_or_total_area_thresholds() {
        let boxes = [
            HalfOpenBoxU::new(0, 0, 3, 3).unwrap(),
            HalfOpenBoxU::new(10, 0, 12, 2).unwrap(),
        ];
        let mut scratch = HalfOpenBoxParallelGateScratch::default();

        let disabled = HalfOpenBoxParallelGate::new(HalfOpenBoxParallelGateConfig {
            enabled: false,
            min_count: 0,
            min_total_area: 0,
            min_box_area: 1,
        })
        .evaluate(
            HalfOpenBoxParallelGateArgs {
                boxes: &boxes,
                worker_count: 2,
            },
            &mut scratch,
        );
        let by_count = HalfOpenBoxParallelGate::new(HalfOpenBoxParallelGateConfig {
            enabled: true,
            min_count: 2,
            min_total_area: 0,
            min_box_area: 1,
        })
        .evaluate(
            HalfOpenBoxParallelGateArgs {
                boxes: &boxes,
                worker_count: 2,
            },
            &mut scratch,
        );
        let by_area = HalfOpenBoxParallelGate::new(HalfOpenBoxParallelGateConfig {
            enabled: true,
            min_count: 3,
            min_total_area: 12,
            min_box_area: 1,
        })
        .evaluate(
            HalfOpenBoxParallelGateArgs {
                boxes: &boxes,
                worker_count: 2,
            },
            &mut scratch,
        );

        assert!(!disabled.should_parallel);
        assert!(by_count.should_parallel);
        assert_eq!(by_area.total_area, 13);
        assert!(by_area.should_parallel);
    }

    #[test]
    fn dedups_exact_boxes_preserving_first_occurrence_order() {
        let mut scratch = HalfOpenBoxExactDedupScratch::default();
        let report = HalfOpenBoxExactDeduper.apply(
            HalfOpenBoxExactDedupArgs {
                boxes: vec![
                    HalfOpenBoxU::new(0, 0, 4, 4).unwrap(),
                    HalfOpenBoxU::new(10, 10, 12, 12).unwrap(),
                    HalfOpenBoxU::new(0, 0, 4, 4).unwrap(),
                    HalfOpenBoxU::new(2, 2, 6, 6).unwrap(),
                    HalfOpenBoxU::new(10, 10, 12, 12).unwrap(),
                ],
            },
            &mut scratch,
        );

        assert_eq!(report.removed, 2);
        assert_eq!(
            report.boxes,
            vec![
                HalfOpenBoxU::new(0, 0, 4, 4).unwrap(),
                HalfOpenBoxU::new(10, 10, 12, 12).unwrap(),
                HalfOpenBoxU::new(2, 2, 6, 6).unwrap(),
            ]
        );
    }
}
