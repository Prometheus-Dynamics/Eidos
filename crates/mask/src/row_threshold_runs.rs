use crate::run_label::{
    ComponentRunEntryInPlaceRowLabelRangeArgs, ComponentRunEntryInPlaceRowLabelReport,
    ComponentRunLabelEventSink,
};
use crate::{
    ByteMaskRoiBounds, ComponentRowRunEntry, ComponentRunBufferedRowLabelConfig,
    ComponentRunBufferedRowLabelMode, ComponentRunEntryFullLabelArgs,
    ComponentRunEntryFullLabelScratch, ComponentRunEntryFullLabeler,
    ComponentRunEntryInPlaceRowLabelArgs, ComponentRunEntryInPlaceRowLabelScratch,
    ComponentRunEntryInPlaceRowLabeler, ComponentRunEntryWindowRowLabelArgs,
    ComponentRunEntryWindowRowLabelScratch, ComponentRunEntryWindowRowLabeler, ComponentRunSpan,
    ComponentRunSpanEntry, ComponentRunSpanFromEntry, ComponentRunSpanMutEntry, EidosResult,
};
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
use core::arch::aarch64 as neon_arch;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;
#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
use eidos_frame::armv7::neon as neon_arch;

#[derive(Debug)]
pub struct RowThresholdRunMarkArgs<'a> {
    pub row: &'a [u8],
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub cutoff: u8,
    pub mask_row: Option<&'a mut [u8]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdRunMarkConfig {
    pub merge_gap: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdRunMarkReport {
    pub run_count: usize,
    pub pixel_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdRunMarkScratch;

pub struct RowThresholdRunMarker {
    config: RowThresholdRunMarkConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IsolatedMixedCellFilterConfig {
    min_range: u8,
    support_range: u8,
    support_count: usize,
    radius: usize,
}

#[derive(Debug)]
pub struct DualGridRoiThresholdRunBuildArgs<'a, R> {
    pub gray: &'a [u8],
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
    pub pad: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Debug)]
pub struct DualGridEntryRoiThresholdRunPublishArgs<'a, Run, Roi> {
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
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridRoiThresholdRunBuildConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridRoiThresholdRunBuildReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridRoiThresholdRunBuildScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    intervals: Vec<(usize, usize)>,
    row_marker: RowThresholdRunMarkScratch,
}

pub type DualGridEntryRoiThresholdRunBuildArgs<'a, R> = DualGridRoiThresholdRunBuildArgs<'a, R>;
pub type DualGridEntryRoiThresholdRunBuildConfig = DualGridRoiThresholdRunBuildConfig;
pub type DualGridEntryRoiThresholdRunBuildReport = DualGridRoiThresholdRunBuildReport;
pub type DualGridEntryRoiThresholdRunPublishConfig = DualGridRoiThresholdRunBuildConfig;
pub type DualGridEntryRoiThresholdRunPublishReport = DualGridRoiThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryRoiThresholdRunBuildScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    threshold: DualGridRoiThresholdRunBuildScratch,
}

impl<R> Default for DualGridEntryRoiThresholdRunBuildScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            threshold: DualGridRoiThresholdRunBuildScratch::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryRoiThresholdRunPublishScratch<R> {
    build: DualGridEntryRoiThresholdRunBuildScratch<R>,
}

impl<R> Default for DualGridEntryRoiThresholdRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            build: DualGridEntryRoiThresholdRunBuildScratch::default(),
        }
    }
}

pub struct DualGridRoiThresholdRunBuilder {
    config: DualGridRoiThresholdRunBuildConfig,
}

pub struct DualGridEntryRoiThresholdRunBuilder {
    config: DualGridEntryRoiThresholdRunBuildConfig,
}

pub struct DualGridEntryRoiThresholdRunPublisher {
    config: DualGridEntryRoiThresholdRunPublishConfig,
}

pub type TraceDualGridRoiThresholdRunPublishArgs<'a, Run, Roi> =
    DualGridEntryRoiThresholdRunPublishArgs<'a, Run, Roi>;
pub type TraceDualGridRoiThresholdRunPublishConfig = DualGridEntryRoiThresholdRunPublishConfig;
pub type TraceDualGridRoiThresholdRunPublishReport = DualGridEntryRoiThresholdRunPublishReport;
pub type TraceDualGridRoiThresholdRunPublishCleanArgs<'a, Run, Roi> =
    TraceDualGridRoiThresholdRunPublishArgs<'a, Run, Roi>;
pub type TraceDualGridRoiThresholdRunPublishCleanConfig = TraceDualGridRoiThresholdRunPublishConfig;
pub type TraceDualGridRoiThresholdRunPublishCleanReport = TraceDualGridRoiThresholdRunPublishReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridRoiThresholdRunPublishScratch<R> {
    publish: DualGridEntryRoiThresholdRunPublishScratch<R>,
}

pub type TraceDualGridRoiThresholdRunPublishCleanScratch<R> =
    TraceDualGridRoiThresholdRunPublishScratch<R>;

impl<R> Default for TraceDualGridRoiThresholdRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            publish: DualGridEntryRoiThresholdRunPublishScratch::default(),
        }
    }
}

pub struct TraceDualGridRoiThresholdRunPublisher {
    config: TraceDualGridRoiThresholdRunPublishConfig,
}

pub struct TraceDualGridRoiThresholdRunPublishCleaner {
    publisher: TraceDualGridRoiThresholdRunPublisher,
}

#[derive(Debug)]
pub struct DualGridThresholdRunBuildArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub active_cells: Option<&'a [u8]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

pub type DualGridEntryThresholdRunBuildArgs<'a> = DualGridThresholdRunBuildArgs<'a>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridThresholdRunBuildConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub merge_gap: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub count_pixels: bool,
}

impl DualGridThresholdRunBuildConfig {
    pub fn full_label_config(self) -> TraceDualGridThresholdFullLabelConfig {
        TraceDualGridThresholdFullLabelConfig {
            tile_size: self.tile_size,
            threshold: self.threshold,
            min_range: self.min_range,
            merge_gap: self.merge_gap,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
            count_pixels: self.count_pixels,
        }
    }

    pub fn two_band_config(self) -> TraceDualGridThresholdTwoBandRunPublishConfig {
        self
    }

    pub fn roi_cell_config(self) -> TraceDualGridRoiCellThresholdRunPublishConfig {
        TraceDualGridRoiCellThresholdRunPublishConfig {
            tile_size: self.tile_size,
            threshold: self.threshold,
            min_range: self.min_range,
            merge_gap: self.merge_gap,
            min_dark_pixels: self.min_dark_pixels,
            min_mixed_cell_range: self.min_mixed_cell_range,
            count_pixels: self.count_pixels,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridThresholdRunBuildReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCell {
    pub index: u16,
    pub x0: u16,
    pub x1: u16,
    pub cutoff: u8,
    pub full_cell: bool,
    pub group_len: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridThresholdRunBuildScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub active_cells: Vec<ThresholdActiveCell>,
    row_marker: RowThresholdRunMarkScratch,
}

pub type DualGridEntryThresholdRunBuildConfig = DualGridThresholdRunBuildConfig;
pub type DualGridEntryThresholdRunBuildReport = DualGridThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryThresholdRunBuildScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub active_cells: Vec<ThresholdActiveCell>,
    threshold: DualGridThresholdRunBuildScratch,
}

impl<R> Default for DualGridEntryThresholdRunBuildScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            active_cells: Vec::new(),
            threshold: DualGridThresholdRunBuildScratch::default(),
        }
    }
}

pub struct DualGridThresholdRunBuilder {
    config: DualGridThresholdRunBuildConfig,
}

pub struct DualGridEntryThresholdRunBuilder {
    config: DualGridEntryThresholdRunBuildConfig,
}

#[derive(Debug)]
pub struct DualGridEntryThresholdFullLabelArgs<'a, R> {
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
}

pub type DualGridEntryThresholdFullLabelConfig = DualGridThresholdRunBuildConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridEntryThresholdFullLabelReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub label_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryThresholdFullLabelScratch<R> {
    pub threshold: DualGridEntryThresholdRunBuildScratch<R>,
    pub label: ComponentRunEntryFullLabelScratch<R>,
}

impl<R> Default for DualGridEntryThresholdFullLabelScratch<R> {
    fn default() -> Self {
        Self {
            threshold: DualGridEntryThresholdRunBuildScratch::default(),
            label: ComponentRunEntryFullLabelScratch::default(),
        }
    }
}

pub struct DualGridEntryThresholdFullLabeler {
    config: DualGridEntryThresholdFullLabelConfig,
}

#[derive(Debug)]
pub struct TraceDualGridThresholdFullLabelArgs<'a, R> {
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
}

pub type TraceDualGridThresholdFullLabelConfig = DualGridEntryThresholdFullLabelConfig;
pub type TraceDualGridThresholdFullLabelReport = DualGridEntryThresholdFullLabelReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridThresholdFullLabelScratch<R> {
    full_label: DualGridEntryThresholdFullLabelScratch<R>,
}

impl<R> Default for TraceDualGridThresholdFullLabelScratch<R> {
    fn default() -> Self {
        Self {
            full_label: DualGridEntryThresholdFullLabelScratch::default(),
        }
    }
}

pub struct TraceDualGridThresholdFullLabeler {
    config: TraceDualGridThresholdFullLabelConfig,
}

#[derive(Debug)]
pub struct TraceDualGridThresholdRunPublishArgs<'a, R> {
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
}

pub type TraceDualGridThresholdRunPublishConfig = DualGridEntryThresholdRunBuildConfig;
pub type TraceDualGridThresholdRunPublishReport = DualGridEntryThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridThresholdRunPublishScratch<R> {
    threshold: DualGridEntryThresholdRunBuildScratch<R>,
}

impl<R> Default for TraceDualGridThresholdRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            threshold: DualGridEntryThresholdRunBuildScratch::default(),
        }
    }
}

pub struct TraceDualGridThresholdRunPublisher {
    config: TraceDualGridThresholdRunPublishConfig,
}

#[derive(Debug)]
pub struct TraceDualGridThresholdTwoBandRunPublishArgs<'a, R> {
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
}

pub type TraceDualGridThresholdTwoBandRunPublishConfig = TraceDualGridThresholdRunPublishConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridThresholdTwoBandRunPublishReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridThresholdTwoBandRunPublishScratch<R> {
    top: TraceDualGridThresholdRunPublishScratch<R>,
    bottom: TraceDualGridThresholdRunPublishScratch<R>,
}

impl<R> Default for TraceDualGridThresholdTwoBandRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            top: TraceDualGridThresholdRunPublishScratch::default(),
            bottom: TraceDualGridThresholdRunPublishScratch::default(),
        }
    }
}

pub struct TraceDualGridThresholdTwoBandRunPublisher {
    config: TraceDualGridThresholdTwoBandRunPublishConfig,
}

#[derive(Debug)]
pub struct TraceDualGridRoiCellThresholdRunPublishArgs<'a, R, Roi> {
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
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

pub type TraceDualGridRoiCellThresholdRunPublishConfig =
    DualGridEntryRoiCellThresholdRunBuildConfig;
pub type TraceDualGridRoiCellThresholdRunPublishReport =
    DualGridEntryRoiCellThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridRoiCellThresholdRunPublishScratch<R> {
    roi_cell: DualGridEntryRoiCellThresholdRunBuildScratch<R>,
}

impl<R> Default for TraceDualGridRoiCellThresholdRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            roi_cell: DualGridEntryRoiCellThresholdRunBuildScratch::default(),
        }
    }
}

pub struct TraceDualGridRoiCellThresholdRunPublisher {
    config: TraceDualGridRoiCellThresholdRunPublishConfig,
}

#[derive(Debug)]
pub struct DualGridEntryThresholdWindowLabelArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridEntryThresholdWindowLabelConfig {
    pub run: DualGridThresholdRunBuildConfig,
    pub label: ComponentRunBufferedRowLabelConfig,
}

impl Default for DualGridEntryThresholdWindowLabelConfig {
    fn default() -> Self {
        Self {
            run: DualGridThresholdRunBuildConfig {
                tile_size: 16,
                threshold: 0,
                min_range: 0,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: false,
            },
            label: ComponentRunBufferedRowLabelConfig::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridEntryThresholdWindowLabelReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub label_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryThresholdWindowLabelScratch<R, W> {
    pub threshold: DualGridEntryThresholdRunBuildScratch<R>,
    pub label: ComponentRunEntryWindowRowLabelScratch,
    pub previous_runs: Vec<W>,
    pub current_runs: Vec<W>,
}

impl<R, W> Default for DualGridEntryThresholdWindowLabelScratch<R, W> {
    fn default() -> Self {
        Self {
            threshold: DualGridEntryThresholdRunBuildScratch::default(),
            label: ComponentRunEntryWindowRowLabelScratch::default(),
            previous_runs: Vec::new(),
            current_runs: Vec::new(),
        }
    }
}

pub struct DualGridEntryThresholdWindowLabeler {
    config: DualGridEntryThresholdWindowLabelConfig,
}

#[derive(Debug)]
pub struct ThresholdActiveCellSelectArgs<'a> {
    pub width: usize,
    pub height: usize,
    pub cell_row: usize,
    pub active_cells: Option<&'a [u8]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThresholdActiveCellSelectConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_mixed_cell_range: u8,
    pub pack_full_spans: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellSelectReport {
    pub active_cell_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellSelectScratch {
    pub active_cells: Vec<ThresholdActiveCell>,
}

pub struct ThresholdActiveCellSelector {
    config: ThresholdActiveCellSelectConfig,
}

#[derive(Debug)]
pub struct ThresholdActiveCellGroupArgs<'a> {
    pub active_cells: &'a mut [ThresholdActiveCell],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellGroupConfig {
    pub quad_partial_cells: bool,
    pub quad_partial_max: usize,
    pub quad_partial_min: usize,
    pub pair_partial_cells: bool,
    pub pair_any_partial_cells: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellGroupReport {
    pub group_count: usize,
    pub grouped_cell_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellGroupScratch;

pub struct ThresholdActiveCellGrouper {
    config: ThresholdActiveCellGroupConfig,
}

#[derive(Debug)]
pub struct ThresholdActiveCellRowRunEmitArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub y: usize,
    pub active_cells: &'a [ThresholdActiveCell],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellRowRunEmitConfig {
    pub merge_gap: usize,
    pub skip_pixel_count: bool,
    pub profile_emit: bool,
    pub fill_run_gaps: bool,
    pub single8_bitmask: bool,
    pub auto_group_max: usize,
    pub group_same_cutoff: bool,
}

impl ThresholdActiveCellRowRunEmitConfig {
    pub fn with_env_gates(merge_gap: usize, skip_pixel_count: bool, profile_emit: bool) -> Self {
        Self {
            merge_gap,
            skip_pixel_count,
            profile_emit,
            fill_run_gaps: row_threshold_fill_run_gaps_enabled(),
            single8_bitmask: row_threshold_single8_bitmask_enabled(),
            auto_group_max: active_cell_auto_group_max(),
            group_same_cutoff: row_threshold_group_same_cutoff_enabled(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThresholdActiveCellRowRunEmitReport {
    pub run_count: usize,
    pub pixel_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
    pub support_filter_dropped_runs: usize,
    pub support_filter_dropped_pixels: usize,
    pub slab_clear_us: f64,
    pub slab_cell_fill_us: f64,
    pub slab_bit_read_us: f64,
    pub slab_run_push_us: f64,
    pub slab_profile_us: f64,
    pub slab_cell_fill_unaccounted_us: f64,
    pub slab_scan_us: f64,
    pub emit_profile: ThresholdActiveCellBandRunEmitProfile,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellRowRunEmitScratch {
    pub runs: Vec<ComponentRunSpan>,
    row_marker: RowThresholdRunMarkScratch,
}

pub struct ThresholdActiveCellRowRunEmitter {
    config: ThresholdActiveCellRowRunEmitConfig,
}

#[derive(Debug)]
pub struct ThresholdActiveCellBandRunBuildArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub active_cells: Option<&'a [u8]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThresholdActiveCellBandRunBuildConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_mixed_cell_range: u8,
    pub min_dark_pixels: usize,
    pub pack_full_spans: bool,
    pub merge_gap: usize,
    pub group: ThresholdActiveCellGroupConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThresholdActiveCellBandRunBuildReport {
    pub run_count: usize,
    pub pre_filter_run_count: usize,
    pub support_filter_dropped_runs: usize,
    pub support_filter_dropped_pixels: usize,
    pub row_count: usize,
    pub active_cell_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
    pub mask_pixel_count: usize,
    pub slab_clear_us: f64,
    pub slab_cell_fill_us: f64,
    pub slab_bit_read_us: f64,
    pub slab_run_push_us: f64,
    pub slab_profile_us: f64,
    pub slab_cell_fill_unaccounted_us: f64,
    pub slab_scan_us: f64,
    pub emit_profile: ThresholdActiveCellBandRunEmitProfile,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellBandRunEmitProfile {
    pub band_rows: usize,
    pub active_cells: usize,
    pub full_cells: usize,
    pub partial_cells: usize,
    pub max_active_cells: usize,
    pub dispatch_full: usize,
    pub dispatch_quad3: usize,
    pub dispatch_quad4: usize,
    pub dispatch_oct: usize,
    pub dispatch_pair_same: usize,
    pub dispatch_pair_any: usize,
    pub dispatch_single_partial: usize,
    pub dispatch_cached_mask: usize,
    pub planned_bands: usize,
    pub planned_active_cells: usize,
    pub planned_row_runs: usize,
    pub slab_vec_bands: usize,
    pub slab_vec_active_cells: usize,
    pub slab_vec_row_runs: usize,
    pub slab_vec_row_capacity_hint_total: usize,
    pub slab_vec_row_capacity_hint_max: usize,
    pub slab_vec_row_reserve_rows: usize,
    pub slab_vec_row_reserve_extra: usize,
    pub slab_vec_row_capacity_growth_rows: usize,
    pub slab_vec_row_capacity_growth_extra: usize,
    pub slab_bitset_bands: usize,
    pub slab_bitset_active_cells: usize,
    pub slab_bitset_row_runs: usize,
    pub band_bucket_0_32_bands: usize,
    pub band_bucket_0_32_active_cells: usize,
    pub band_bucket_0_32_row_runs: usize,
    pub band_bucket_33_64_bands: usize,
    pub band_bucket_33_64_active_cells: usize,
    pub band_bucket_33_64_row_runs: usize,
    pub band_bucket_65_96_bands: usize,
    pub band_bucket_65_96_active_cells: usize,
    pub band_bucket_65_96_row_runs: usize,
    pub band_bucket_97_128_bands: usize,
    pub band_bucket_97_128_active_cells: usize,
    pub band_bucket_97_128_row_runs: usize,
    pub band_bucket_129_plus_bands: usize,
    pub band_bucket_129_plus_active_cells: usize,
    pub band_bucket_129_plus_row_runs: usize,
    pub group_probe_attempts: usize,
    pub group_probe_successes: usize,
    pub single_bitmask16_rows: usize,
    pub single_bitmask8_rows: usize,
    pub single_marker_rows: usize,
    pub single_marker_runs: usize,
    pub single_marker_pixels: usize,
    pub grouped_mask_rows: usize,
    pub grouped_zero_masks: usize,
    pub grouped_full_masks: usize,
    pub grouped_mixed_masks: usize,
    pub single16_zero_masks: usize,
    pub single16_full_masks: usize,
    pub single16_mixed_masks: usize,
    pub raw_zero_masks: usize,
    pub raw_full_masks: usize,
    pub raw_mixed_masks: usize,
    pub popcnt_le4_masks: usize,
    pub row_runs: usize,
    pub max_row_runs: usize,
    pub rows_over_32_runs: usize,
}

impl ThresholdActiveCellBandRunEmitProfile {
    pub fn add_assign(&mut self, other: Self) {
        self.band_rows = self.band_rows.saturating_add(other.band_rows);
        self.active_cells = self.active_cells.saturating_add(other.active_cells);
        self.full_cells = self.full_cells.saturating_add(other.full_cells);
        self.partial_cells = self.partial_cells.saturating_add(other.partial_cells);
        self.max_active_cells = self.max_active_cells.max(other.max_active_cells);
        self.dispatch_full = self.dispatch_full.saturating_add(other.dispatch_full);
        self.dispatch_quad3 = self.dispatch_quad3.saturating_add(other.dispatch_quad3);
        self.dispatch_quad4 = self.dispatch_quad4.saturating_add(other.dispatch_quad4);
        self.dispatch_oct = self.dispatch_oct.saturating_add(other.dispatch_oct);
        self.dispatch_pair_same = self
            .dispatch_pair_same
            .saturating_add(other.dispatch_pair_same);
        self.dispatch_pair_any = self
            .dispatch_pair_any
            .saturating_add(other.dispatch_pair_any);
        self.dispatch_single_partial = self
            .dispatch_single_partial
            .saturating_add(other.dispatch_single_partial);
        self.dispatch_cached_mask = self
            .dispatch_cached_mask
            .saturating_add(other.dispatch_cached_mask);
        self.planned_bands = self.planned_bands.saturating_add(other.planned_bands);
        self.planned_active_cells = self
            .planned_active_cells
            .saturating_add(other.planned_active_cells);
        self.planned_row_runs = self.planned_row_runs.saturating_add(other.planned_row_runs);
        self.slab_vec_bands = self.slab_vec_bands.saturating_add(other.slab_vec_bands);
        self.slab_vec_active_cells = self
            .slab_vec_active_cells
            .saturating_add(other.slab_vec_active_cells);
        self.slab_vec_row_runs = self
            .slab_vec_row_runs
            .saturating_add(other.slab_vec_row_runs);
        self.slab_vec_row_capacity_hint_total = self
            .slab_vec_row_capacity_hint_total
            .saturating_add(other.slab_vec_row_capacity_hint_total);
        self.slab_vec_row_capacity_hint_max = self
            .slab_vec_row_capacity_hint_max
            .max(other.slab_vec_row_capacity_hint_max);
        self.slab_vec_row_reserve_rows = self
            .slab_vec_row_reserve_rows
            .saturating_add(other.slab_vec_row_reserve_rows);
        self.slab_vec_row_reserve_extra = self
            .slab_vec_row_reserve_extra
            .saturating_add(other.slab_vec_row_reserve_extra);
        self.slab_vec_row_capacity_growth_rows = self
            .slab_vec_row_capacity_growth_rows
            .saturating_add(other.slab_vec_row_capacity_growth_rows);
        self.slab_vec_row_capacity_growth_extra = self
            .slab_vec_row_capacity_growth_extra
            .saturating_add(other.slab_vec_row_capacity_growth_extra);
        self.slab_bitset_bands = self
            .slab_bitset_bands
            .saturating_add(other.slab_bitset_bands);
        self.slab_bitset_active_cells = self
            .slab_bitset_active_cells
            .saturating_add(other.slab_bitset_active_cells);
        self.slab_bitset_row_runs = self
            .slab_bitset_row_runs
            .saturating_add(other.slab_bitset_row_runs);
        self.band_bucket_0_32_bands = self
            .band_bucket_0_32_bands
            .saturating_add(other.band_bucket_0_32_bands);
        self.band_bucket_0_32_active_cells = self
            .band_bucket_0_32_active_cells
            .saturating_add(other.band_bucket_0_32_active_cells);
        self.band_bucket_0_32_row_runs = self
            .band_bucket_0_32_row_runs
            .saturating_add(other.band_bucket_0_32_row_runs);
        self.band_bucket_33_64_bands = self
            .band_bucket_33_64_bands
            .saturating_add(other.band_bucket_33_64_bands);
        self.band_bucket_33_64_active_cells = self
            .band_bucket_33_64_active_cells
            .saturating_add(other.band_bucket_33_64_active_cells);
        self.band_bucket_33_64_row_runs = self
            .band_bucket_33_64_row_runs
            .saturating_add(other.band_bucket_33_64_row_runs);
        self.band_bucket_65_96_bands = self
            .band_bucket_65_96_bands
            .saturating_add(other.band_bucket_65_96_bands);
        self.band_bucket_65_96_active_cells = self
            .band_bucket_65_96_active_cells
            .saturating_add(other.band_bucket_65_96_active_cells);
        self.band_bucket_65_96_row_runs = self
            .band_bucket_65_96_row_runs
            .saturating_add(other.band_bucket_65_96_row_runs);
        self.band_bucket_97_128_bands = self
            .band_bucket_97_128_bands
            .saturating_add(other.band_bucket_97_128_bands);
        self.band_bucket_97_128_active_cells = self
            .band_bucket_97_128_active_cells
            .saturating_add(other.band_bucket_97_128_active_cells);
        self.band_bucket_97_128_row_runs = self
            .band_bucket_97_128_row_runs
            .saturating_add(other.band_bucket_97_128_row_runs);
        self.band_bucket_129_plus_bands = self
            .band_bucket_129_plus_bands
            .saturating_add(other.band_bucket_129_plus_bands);
        self.band_bucket_129_plus_active_cells = self
            .band_bucket_129_plus_active_cells
            .saturating_add(other.band_bucket_129_plus_active_cells);
        self.band_bucket_129_plus_row_runs = self
            .band_bucket_129_plus_row_runs
            .saturating_add(other.band_bucket_129_plus_row_runs);
        self.group_probe_attempts = self
            .group_probe_attempts
            .saturating_add(other.group_probe_attempts);
        self.group_probe_successes = self
            .group_probe_successes
            .saturating_add(other.group_probe_successes);
        self.single_bitmask16_rows = self
            .single_bitmask16_rows
            .saturating_add(other.single_bitmask16_rows);
        self.single_bitmask8_rows = self
            .single_bitmask8_rows
            .saturating_add(other.single_bitmask8_rows);
        self.single_marker_rows = self
            .single_marker_rows
            .saturating_add(other.single_marker_rows);
        self.single_marker_runs = self
            .single_marker_runs
            .saturating_add(other.single_marker_runs);
        self.single_marker_pixels = self
            .single_marker_pixels
            .saturating_add(other.single_marker_pixels);
        self.grouped_mask_rows = self
            .grouped_mask_rows
            .saturating_add(other.grouped_mask_rows);
        self.grouped_zero_masks = self
            .grouped_zero_masks
            .saturating_add(other.grouped_zero_masks);
        self.grouped_full_masks = self
            .grouped_full_masks
            .saturating_add(other.grouped_full_masks);
        self.grouped_mixed_masks = self
            .grouped_mixed_masks
            .saturating_add(other.grouped_mixed_masks);
        self.single16_zero_masks = self
            .single16_zero_masks
            .saturating_add(other.single16_zero_masks);
        self.single16_full_masks = self
            .single16_full_masks
            .saturating_add(other.single16_full_masks);
        self.single16_mixed_masks = self
            .single16_mixed_masks
            .saturating_add(other.single16_mixed_masks);
        self.raw_zero_masks = self.raw_zero_masks.saturating_add(other.raw_zero_masks);
        self.raw_full_masks = self.raw_full_masks.saturating_add(other.raw_full_masks);
        self.raw_mixed_masks = self.raw_mixed_masks.saturating_add(other.raw_mixed_masks);
        self.popcnt_le4_masks = self.popcnt_le4_masks.saturating_add(other.popcnt_le4_masks);
        self.row_runs = self.row_runs.saturating_add(other.row_runs);
        self.max_row_runs = self.max_row_runs.max(other.max_row_runs);
        self.rows_over_32_runs = self
            .rows_over_32_runs
            .saturating_add(other.rows_over_32_runs);
    }

    pub fn observe_mask16(&mut self, bits: u16) {
        self.observe_bits(u64::from(bits), 16);
    }

    pub fn observe_bits(&mut self, bits: u64, bit_count: usize) {
        let bit_count = bit_count.min(64);
        let masked = bits & bit_mask_u64(bit_count);
        if masked == 0 {
            self.raw_zero_masks = self.raw_zero_masks.saturating_add(1);
        } else if masked == bit_mask_u64(bit_count) {
            self.raw_full_masks = self.raw_full_masks.saturating_add(1);
        } else {
            self.raw_mixed_masks = self.raw_mixed_masks.saturating_add(1);
            if masked.count_ones() <= 4 {
                self.popcnt_le4_masks = self.popcnt_le4_masks.saturating_add(1);
            }
        }
    }

    pub fn observe_grouped_bits(&mut self, bits: u64, bit_count: usize) {
        self.grouped_mask_rows = self.grouped_mask_rows.saturating_add(1);
        let bit_count = bit_count.min(64);
        let masked = bits & bit_mask_u64(bit_count);
        if masked == 0 {
            self.grouped_zero_masks = self.grouped_zero_masks.saturating_add(1);
        } else if masked == bit_mask_u64(bit_count) {
            self.grouped_full_masks = self.grouped_full_masks.saturating_add(1);
        } else {
            self.grouped_mixed_masks = self.grouped_mixed_masks.saturating_add(1);
        }
        self.observe_bits(bits, bit_count);
    }

    pub fn observe_single16_bits(&mut self, bits: u16) {
        self.single_bitmask16_rows = self.single_bitmask16_rows.saturating_add(1);
        if bits == 0 {
            self.single16_zero_masks = self.single16_zero_masks.saturating_add(1);
        } else if bits == u16::MAX {
            self.single16_full_masks = self.single16_full_masks.saturating_add(1);
        } else {
            self.single16_mixed_masks = self.single16_mixed_masks.saturating_add(1);
        }
        self.observe_mask16(bits);
    }

    pub fn observe_quad_group(&mut self, group_len: usize) {
        if group_len >= 5 {
            self.dispatch_oct = self.dispatch_oct.saturating_add(1);
        } else if group_len == 4 {
            self.dispatch_quad4 = self.dispatch_quad4.saturating_add(1);
        } else {
            self.dispatch_quad3 = self.dispatch_quad3.saturating_add(1);
        }
    }

    pub fn observe_pregroup(&mut self, group_len: usize) {
        match group_len {
            0 | 1 => {
                self.dispatch_single_partial = self.dispatch_single_partial.saturating_add(1);
            }
            2 => {
                self.dispatch_pair_any = self.dispatch_pair_any.saturating_add(1);
            }
            3 => {
                self.dispatch_quad3 = self.dispatch_quad3.saturating_add(1);
            }
            4 => {
                self.dispatch_quad4 = self.dispatch_quad4.saturating_add(1);
            }
            _ => {
                self.dispatch_oct = self.dispatch_oct.saturating_add(1);
            }
        }
    }

    pub fn observe_row_runs(&mut self, row_run_count: usize) {
        self.row_runs = self.row_runs.saturating_add(row_run_count);
        self.max_row_runs = self.max_row_runs.max(row_run_count);
        if row_run_count > 32 {
            self.rows_over_32_runs = self.rows_over_32_runs.saturating_add(1);
        }
    }

    pub fn observe_band_bucket(&mut self, active_cell_count: usize, row_run_count: usize) {
        if active_cell_count <= 32 {
            self.band_bucket_0_32_bands = self.band_bucket_0_32_bands.saturating_add(1);
            self.band_bucket_0_32_active_cells = self
                .band_bucket_0_32_active_cells
                .saturating_add(active_cell_count);
            self.band_bucket_0_32_row_runs =
                self.band_bucket_0_32_row_runs.saturating_add(row_run_count);
        } else if active_cell_count <= 64 {
            self.band_bucket_33_64_bands = self.band_bucket_33_64_bands.saturating_add(1);
            self.band_bucket_33_64_active_cells = self
                .band_bucket_33_64_active_cells
                .saturating_add(active_cell_count);
            self.band_bucket_33_64_row_runs = self
                .band_bucket_33_64_row_runs
                .saturating_add(row_run_count);
        } else if active_cell_count <= 96 {
            self.band_bucket_65_96_bands = self.band_bucket_65_96_bands.saturating_add(1);
            self.band_bucket_65_96_active_cells = self
                .band_bucket_65_96_active_cells
                .saturating_add(active_cell_count);
            self.band_bucket_65_96_row_runs = self
                .band_bucket_65_96_row_runs
                .saturating_add(row_run_count);
        } else if active_cell_count <= 128 {
            self.band_bucket_97_128_bands = self.band_bucket_97_128_bands.saturating_add(1);
            self.band_bucket_97_128_active_cells = self
                .band_bucket_97_128_active_cells
                .saturating_add(active_cell_count);
            self.band_bucket_97_128_row_runs = self
                .band_bucket_97_128_row_runs
                .saturating_add(row_run_count);
        } else {
            self.band_bucket_129_plus_bands = self.band_bucket_129_plus_bands.saturating_add(1);
            self.band_bucket_129_plus_active_cells = self
                .band_bucket_129_plus_active_cells
                .saturating_add(active_cell_count);
            self.band_bucket_129_plus_row_runs = self
                .band_bucket_129_plus_row_runs
                .saturating_add(row_run_count);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellBandRunBuildScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub active_cells: Vec<ThresholdActiveCell>,
    support_filtered_runs: Vec<ComponentRunSpan>,
    support_filtered_row_offsets: Vec<usize>,
    selector: ThresholdActiveCellSelectScratch,
    group: ThresholdActiveCellGroupScratch,
    row_emit: ThresholdActiveCellRowRunEmitScratch,
}

pub struct ThresholdActiveCellBandRunBuilder {
    config: ThresholdActiveCellBandRunBuildConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellPackedWordMaskReport {
    pub row_count: usize,
    pub active_cell_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
    pub plan_op_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdActiveCellPackedWordMaskScratch {
    selector: ThresholdActiveCellSelectScratch,
    group: ThresholdActiveCellGroupScratch,
    plan: Vec<PackedPlannedActiveCellRowEmit>,
    bitmask: RowThresholdBitmask16Scratch,
    wide: RowThresholdBitmaskWideScratch,
    rolling: ThresholdRollingBandScratch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TaggedCellStatsRow {
    tag: usize,
    sums: Vec<u32>,
    mins: Vec<u8>,
    maxs: Vec<u8>,
}

impl Default for TaggedCellStatsRow {
    fn default() -> Self {
        Self {
            tag: usize::MAX,
            sums: Vec::new(),
            mins: Vec::new(),
            maxs: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TaggedRawGridRow {
    tag: usize,
    means: Vec<u32>,
    mins: Vec<u8>,
    ranges: Vec<u8>,
}

const ROLLING_CELL_ROW_COUNT: usize = 7;
const ROLLING_RAW_GRID_ROW_COUNT: usize = 3;

impl Default for TaggedRawGridRow {
    fn default() -> Self {
        Self {
            tag: usize::MAX,
            means: Vec::new(),
            mins: Vec::new(),
            ranges: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ThresholdRollingBandScratch {
    cell_rows: Vec<TaggedCellStatsRow>,
    regular_rows: Vec<TaggedRawGridRow>,
    shifted_rows: Vec<TaggedRawGridRow>,
    regular_background: Vec<u32>,
    shifted_background: Vec<u32>,
    regular_background_tag: usize,
    shifted_background_tag: usize,
}

struct ThresholdActiveCellRollingRowSelectArgs<'a> {
    width: usize,
    height: usize,
    cell_row: usize,
    active_cells: Option<&'a [u8]>,
    tile_backgrounds: &'a [u32],
    tile_ranges: &'a [u8],
    tile_mins: &'a [u8],
    shifted_backgrounds: &'a [u32],
    shifted_ranges: &'a [u8],
    shifted_mins: &'a [u8],
    cell_rows: &'a [TaggedCellStatsRow],
}

pub struct ThresholdActiveCellPackedWordMaskBuilder {
    config: ThresholdActiveCellBandRunBuildConfig,
}

pub type ThresholdActiveCellBandEntryRunBuildArgs<'a> = ThresholdActiveCellBandRunBuildArgs<'a>;
pub type ThresholdActiveCellBandEntryRunBuildConfig = ThresholdActiveCellBandRunBuildConfig;
pub type ThresholdActiveCellBandEntryRunBuildReport = ThresholdActiveCellBandRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThresholdActiveCellBandEntryRunBuildScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub active_cells: Vec<ThresholdActiveCell>,
    band: ThresholdActiveCellBandRunBuildScratch,
}

impl<R> Default for ThresholdActiveCellBandEntryRunBuildScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            active_cells: Vec::new(),
            band: ThresholdActiveCellBandRunBuildScratch::default(),
        }
    }
}

pub struct ThresholdActiveCellBandEntryRunBuilder {
    config: ThresholdActiveCellBandEntryRunBuildConfig,
}

#[derive(Debug)]
pub struct ThresholdActiveCellBandEntryRunLabelArgs<'a, R> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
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
    pub active_cells_out: Option<&'a mut Vec<ThresholdActiveCell>>,
    pub parent: &'a mut Vec<usize>,
    pub x0: Option<&'a mut Vec<usize>>,
    pub y0: Option<&'a mut Vec<usize>>,
    pub x1: Option<&'a mut Vec<usize>>,
    pub y1: Option<&'a mut Vec<usize>>,
    pub pixels: Option<&'a mut Vec<usize>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThresholdActiveCellBandEntryRunLabelStrategy {
    #[default]
    Window,
    InPlace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThresholdActiveCellBandEntryRunLabelConfig {
    pub run: ThresholdActiveCellBandEntryRunBuildConfig,
    pub label: ComponentRunBufferedRowLabelConfig,
    pub strategy: ThresholdActiveCellBandEntryRunLabelStrategy,
}

impl Default for ThresholdActiveCellBandEntryRunLabelConfig {
    fn default() -> Self {
        Self {
            run: ThresholdActiveCellBandEntryRunBuildConfig {
                tile_size: 16,
                threshold: 0,
                min_range: 0,
                min_mixed_cell_range: 0,
                min_dark_pixels: 0,
                pack_full_spans: false,
                merge_gap: 0,
                group: ThresholdActiveCellGroupConfig::default(),
            },
            label: ComponentRunBufferedRowLabelConfig::default(),
            strategy: ThresholdActiveCellBandEntryRunLabelStrategy::Window,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThresholdActiveCellBandEntryRunLabelReport {
    pub mask_pixels: usize,
    pub run_count: usize,
    pub pre_filter_run_count: usize,
    pub support_filter_dropped_runs: usize,
    pub support_filter_dropped_pixels: usize,
    pub row_count: usize,
    pub active_cell_count: usize,
    pub full_cell_count: usize,
    pub partial_cell_count: usize,
    pub label_count: usize,
    pub same_candidate_rows: usize,
    pub same_hit_rows: usize,
    pub same_hit_runs: usize,
    pub label_new_count: usize,
    pub label_union_count: usize,
    pub label_find_count: usize,
    pub label_previous_scan_count: usize,
    pub label_overlap_count: usize,
    pub label_bound_update_count: usize,
    pub empty_active_band_skip_count: usize,
    pub empty_active_row_skip_count: usize,
    pub select_us: f64,
    pub row_emit_us: f64,
    pub row_label_us: f64,
    pub slab_clear_us: f64,
    pub slab_cell_fill_us: f64,
    pub slab_bit_read_us: f64,
    pub slab_run_push_us: f64,
    pub slab_profile_us: f64,
    pub slab_cell_fill_unaccounted_us: f64,
    pub slab_scan_us: f64,
    pub emit_profile: ThresholdActiveCellBandRunEmitProfile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThresholdActiveCellBandEntryRunLabelScratch<R, W> {
    pub run: ThresholdActiveCellBandEntryRunBuildScratch<R>,
    pub in_place_label: ComponentRunEntryInPlaceRowLabelScratch,
    pub window_label: ComponentRunEntryWindowRowLabelScratch,
    pub previous_runs: Vec<W>,
    pub current_runs: Vec<W>,
    stream_support_prev_prev_runs: Vec<R>,
    stream_support_prev_runs: Vec<R>,
    stream_support_curr_runs: Vec<R>,
    slab_rows: Vec<Vec<R>>,
    slab_pending: Vec<Option<(usize, usize)>>,
    planned_row_emit_ops: Vec<PlannedActiveCellRowEmit>,
    packed_planned_row_emit_ops: Vec<PackedPlannedActiveCellRowEmit>,
    #[cfg(feature = "threshold-substage-timing")]
    packed_plan_probe_ops: Vec<PackedPlannedActiveCellRowEmit>,
    slab_words: Vec<u64>,
    slab_dirty_words: Vec<(usize, usize)>,
    slab_row_nonzero: Vec<u8>,
    slab_dirty_shape: Option<(usize, usize)>,
}

impl<R, W> Default for ThresholdActiveCellBandEntryRunLabelScratch<R, W> {
    fn default() -> Self {
        Self {
            run: ThresholdActiveCellBandEntryRunBuildScratch::default(),
            in_place_label: ComponentRunEntryInPlaceRowLabelScratch::default(),
            window_label: ComponentRunEntryWindowRowLabelScratch::default(),
            previous_runs: Vec::new(),
            current_runs: Vec::new(),
            stream_support_prev_prev_runs: Vec::new(),
            stream_support_prev_runs: Vec::new(),
            stream_support_curr_runs: Vec::new(),
            slab_rows: Vec::new(),
            slab_pending: Vec::new(),
            planned_row_emit_ops: Vec::new(),
            packed_planned_row_emit_ops: Vec::new(),
            #[cfg(feature = "threshold-substage-timing")]
            packed_plan_probe_ops: Vec::new(),
            slab_words: Vec::new(),
            slab_dirty_words: Vec::new(),
            slab_row_nonzero: Vec::new(),
            slab_dirty_shape: None,
        }
    }
}

fn add_row_label_report(
    report: &mut ThresholdActiveCellBandEntryRunLabelReport,
    label_report: ComponentRunEntryInPlaceRowLabelReport,
) {
    report.same_candidate_rows = report
        .same_candidate_rows
        .saturating_add(usize::from(label_report.same_candidate_row));
    report.same_hit_rows = report
        .same_hit_rows
        .saturating_add(usize::from(label_report.same_hit_row));
    report.same_hit_runs = report
        .same_hit_runs
        .saturating_add(label_report.same_hit_run_count);
    if !row_threshold_label_op_counters_enabled() {
        return;
    }
    report.label_new_count = report
        .label_new_count
        .saturating_add(label_report.new_label_count);
    report.label_union_count = report
        .label_union_count
        .saturating_add(label_report.union_count);
    report.label_find_count = report
        .label_find_count
        .saturating_add(label_report.find_count);
    report.label_previous_scan_count = report
        .label_previous_scan_count
        .saturating_add(label_report.previous_scan_count);
    report.label_overlap_count = report
        .label_overlap_count
        .saturating_add(label_report.overlap_count);
    report.label_bound_update_count = report
        .label_bound_update_count
        .saturating_add(label_report.bound_update_count);
}

pub struct ThresholdActiveCellBandEntryRunLabeler {
    config: ThresholdActiveCellBandEntryRunLabelConfig,
}

#[derive(Debug)]
pub struct DualGridRoiCellThresholdRunBuildArgs<'a, R> {
    pub gray: &'a [u8],
    pub rois: &'a [R],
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridRoiCellThresholdRunBuildConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub merge_gap: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub count_pixels: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridRoiCellThresholdRunBuildReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridRoiCellThresholdRunBuildScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub active_cells: Vec<u8>,
    threshold: DualGridThresholdRunBuildScratch,
}

pub struct DualGridRoiCellThresholdRunBuilder {
    config: DualGridRoiCellThresholdRunBuildConfig,
}

pub type DualGridEntryRoiCellThresholdRunBuildArgs<'a, R> =
    DualGridRoiCellThresholdRunBuildArgs<'a, R>;
pub type DualGridEntryRoiCellThresholdRunBuildConfig = DualGridRoiCellThresholdRunBuildConfig;
pub type DualGridEntryRoiCellThresholdRunBuildReport = DualGridRoiCellThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryRoiCellThresholdRunBuildScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    pub active_cells: Vec<u8>,
    threshold: DualGridRoiCellThresholdRunBuildScratch,
}

impl<R> Default for DualGridEntryRoiCellThresholdRunBuildScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            active_cells: Vec::new(),
            threshold: DualGridRoiCellThresholdRunBuildScratch::default(),
        }
    }
}

pub struct DualGridEntryRoiCellThresholdRunBuilder {
    config: DualGridEntryRoiCellThresholdRunBuildConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdRunBuildArgs<'a> {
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdRunBuildConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub merge_gap: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdRunBuildReport {
    pub mask_pixels: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdRunBuildScratch {
    pub runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    active: Vec<u8>,
    cutoffs: Vec<u8>,
    active_cells: Vec<u8>,
    supported_active_cells: Vec<u8>,
    cell_cutoffs: Vec<u8>,
    row_marker: RowThresholdRunMarkScratch,
}

pub struct DualGridCachedThresholdRunBuilder {
    config: DualGridCachedThresholdRunBuildConfig,
}

pub type DualGridEntryCachedThresholdRunBuildArgs<'a> = DualGridCachedThresholdRunBuildArgs<'a>;
pub type DualGridEntryCachedThresholdRunBuildConfig = DualGridCachedThresholdRunBuildConfig;
pub type DualGridEntryCachedThresholdRunBuildReport = DualGridCachedThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualGridEntryCachedThresholdRunBuildScratch<R> {
    pub runs: Vec<R>,
    pub row_offsets: Vec<usize>,
    threshold: DualGridCachedThresholdRunBuildScratch,
}

impl<R> Default for DualGridEntryCachedThresholdRunBuildScratch<R> {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            row_offsets: Vec::new(),
            threshold: DualGridCachedThresholdRunBuildScratch::default(),
        }
    }
}

pub struct DualGridEntryCachedThresholdRunBuilder {
    config: DualGridEntryCachedThresholdRunBuildConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdMaskEmitArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub mask_y_offset: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Debug)]
pub struct DualGridCachedThresholdMaskEmitFullArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdMaskEmitConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdMaskEmitReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdMaskEmitFullConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

impl Default for DualGridCachedThresholdMaskEmitFullConfig {
    fn default() -> Self {
        Self {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            parallel: false,
            parallel_min_pixels: 640 * 720,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdMaskEmitFullReport {
    pub mask_pixels: usize,
    pub split_y: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdMaskEmitScratch {
    row_marker: RowThresholdRunMarkScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdMaskEmitFullScratch {
    top: DualGridCachedThresholdMaskEmitScratch,
    bottom: DualGridCachedThresholdMaskEmitScratch,
}

pub struct DualGridCachedThresholdMaskEmitter {
    config: DualGridCachedThresholdMaskEmitConfig,
}

pub struct DualGridCachedThresholdMaskFullEmitter {
    config: DualGridCachedThresholdMaskEmitFullConfig,
}

#[derive(Debug)]
pub struct RegularGridCachedThresholdMaskEmitArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegularGridCachedThresholdMaskEmitConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegularGridCachedThresholdMaskEmitReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegularGridCachedThresholdMaskEmitScratch {
    row_marker: RowThresholdRunMarkScratch,
}

pub struct RegularGridCachedThresholdMaskEmitter {
    config: RegularGridCachedThresholdMaskEmitConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdCountMaskEmitArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub counts: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub count_row_offset: usize,
    pub mask_y_offset: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Debug)]
pub struct DualGridCachedThresholdCountMaskEmitFullArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub counts: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountMaskEmitConfig {
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountMaskEmitReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountMaskEmitFullConfig {
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

impl Default for DualGridCachedThresholdCountMaskEmitFullConfig {
    fn default() -> Self {
        Self {
            tile_size: 16,
            count_tile_size: 8,
            threshold: 6,
            min_range: 11,
            parallel: false,
            parallel_min_pixels: 640 * 720,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountMaskEmitFullReport {
    pub mask_pixels: usize,
    pub split_y: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountMaskEmitScratch {
    quad_mask: ThresholdQuad16MaskEmitScratch,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountMaskEmitFullScratch {
    top: DualGridCachedThresholdCountMaskEmitScratch,
    bottom: DualGridCachedThresholdCountMaskEmitScratch,
}

pub struct DualGridCachedThresholdCountMaskEmitter {
    config: DualGridCachedThresholdCountMaskEmitConfig,
}

pub struct DualGridCachedThresholdCountMaskFullEmitter {
    config: DualGridCachedThresholdCountMaskEmitFullConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdCountRangeEmitArgs<'a> {
    pub gray: &'a [u8],
    pub counts: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub y_start: usize,
    pub y_end: usize,
    pub count_row_offset: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountRangeEmitConfig {
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountRangeEmitReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountRangeEmitScratch {
    rect_count: ThresholdRectCountScratch,
    quad_count: ThresholdQuad16CountScratch,
}

pub struct DualGridCachedThresholdCountRangeEmitter {
    config: DualGridCachedThresholdCountRangeEmitConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdCountBandsEmitArgs<'a> {
    pub gray: &'a [u8],
    pub counts: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub band_mod: usize,
    pub band_stride: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

pub type DualGridCachedThresholdCountBandsEmitConfig = DualGridCachedThresholdCountRangeEmitConfig;
pub type DualGridCachedThresholdCountBandsEmitReport = DualGridCachedThresholdCountRangeEmitReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountBandsEmitScratch {
    range: DualGridCachedThresholdCountRangeEmitScratch,
}

pub struct DualGridCachedThresholdCountBandsEmitter {
    config: DualGridCachedThresholdCountBandsEmitConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdWorkSplitEstimateArgs<'a> {
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdWorkSplitEstimateConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdWorkSplitEstimateReport {
    pub split_y: usize,
    pub candidate_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdWorkSplitEstimateScratch;

pub struct DualGridCachedThresholdWorkSplitEstimator {
    config: DualGridCachedThresholdWorkSplitEstimateConfig,
}

#[derive(Debug)]
pub struct DualGridCachedThresholdCountEmitArgs<'a> {
    pub gray: &'a [u8],
    pub counts: &'a mut [u8],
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountEmitConfig {
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountEmitReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridCachedThresholdCountEmitScratch {
    rect_count: ThresholdRectCountScratch,
}

pub struct DualGridCachedThresholdCountEmitter {
    config: DualGridCachedThresholdCountEmitConfig,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdRunPublishArgs<'a, R> {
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
    pub runs: &'a mut Vec<R>,
    pub row_offsets: &'a mut Vec<usize>,
}

pub type TraceDualGridCachedThresholdRunPublishConfig = DualGridEntryCachedThresholdRunBuildConfig;
pub type TraceDualGridCachedThresholdRunPublishReport = DualGridEntryCachedThresholdRunBuildReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdRunPublishScratch<R> {
    run_build: DualGridEntryCachedThresholdRunBuildScratch<R>,
}

impl<R> Default for TraceDualGridCachedThresholdRunPublishScratch<R> {
    fn default() -> Self {
        Self {
            run_build: DualGridEntryCachedThresholdRunBuildScratch::default(),
        }
    }
}

pub struct TraceDualGridCachedThresholdRunPublisher {
    config: TraceDualGridCachedThresholdRunPublishConfig,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdMaskEmitArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

pub type TraceDualGridCachedThresholdMaskEmitConfig = DualGridCachedThresholdMaskEmitFullConfig;
pub type TraceDualGridCachedThresholdMaskEmitReport = DualGridCachedThresholdMaskEmitFullReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdMaskEmitScratch {
    full_emit: DualGridCachedThresholdMaskEmitFullScratch,
}

pub struct TraceDualGridCachedThresholdMaskEmitter {
    config: TraceDualGridCachedThresholdMaskEmitConfig,
}

#[derive(Debug)]
pub struct TraceRegularGridCachedThresholdMaskEmitArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
}

pub type TraceRegularGridCachedThresholdMaskEmitConfig = RegularGridCachedThresholdMaskEmitConfig;
pub type TraceRegularGridCachedThresholdMaskEmitReport = RegularGridCachedThresholdMaskEmitReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceRegularGridCachedThresholdMaskEmitScratch {
    regular_emit: RegularGridCachedThresholdMaskEmitScratch,
}

pub struct TraceRegularGridCachedThresholdMaskEmitter {
    config: TraceRegularGridCachedThresholdMaskEmitConfig,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdCountMaskEmitArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut [u8],
    pub counts: &'a mut [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

pub type TraceDualGridCachedThresholdCountMaskEmitConfig =
    DualGridCachedThresholdCountMaskEmitFullConfig;
pub type TraceDualGridCachedThresholdCountMaskEmitReport =
    DualGridCachedThresholdCountMaskEmitFullReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountMaskEmitScratch {
    full_emit: DualGridCachedThresholdCountMaskEmitFullScratch,
}

pub struct TraceDualGridCachedThresholdCountMaskEmitter {
    config: TraceDualGridCachedThresholdCountMaskEmitConfig,
}

#[derive(Debug)]
pub struct TraceDualGridCachedThresholdCountEmitArgs<'a> {
    pub gray: &'a [u8],
    pub counts: &'a mut [u8],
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
}

pub type TraceDualGridCachedThresholdCountEmitConfig = DualGridCachedThresholdCountEmitConfig;
pub type TraceDualGridCachedThresholdCountEmitReport = DualGridCachedThresholdCountEmitReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCachedThresholdCountEmitScratch {
    count_emit: DualGridCachedThresholdCountEmitScratch,
}

pub struct TraceDualGridCachedThresholdCountEmitter {
    config: TraceDualGridCachedThresholdCountEmitConfig,
}

#[derive(Debug)]
pub struct RowThresholdBitmask16Args<'a> {
    pub row: &'a [u8],
    pub x0: usize,
    pub cutoff: u8,
}

#[derive(Debug)]
pub struct RowThresholdBitmask16FrameArgs<'a> {
    pub gray: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16Config;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16Report {
    pub bits: u16,
    pub pixel_count: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16Scratch;

pub struct RowThresholdBitmask16Reader {
    config: RowThresholdBitmask16Config,
}

pub type TraceRowThresholdBitmask16Args<'a> = RowThresholdBitmask16Args<'a>;
pub type TraceRowThresholdBitmask16FrameArgs<'a> = RowThresholdBitmask16FrameArgs<'a>;
pub type TraceRowThresholdBitmask16Config = RowThresholdBitmask16Config;
pub type TraceRowThresholdBitmask16Report = RowThresholdBitmask16Report;
pub type TraceRowThresholdBitmask16CleanArgs<'a> = TraceRowThresholdBitmask16Args<'a>;
pub type TraceRowThresholdBitmask16FrameCleanArgs<'a> = TraceRowThresholdBitmask16FrameArgs<'a>;
pub type TraceRowThresholdBitmask16CleanConfig = TraceRowThresholdBitmask16Config;
pub type TraceRowThresholdBitmask16CleanReport = TraceRowThresholdBitmask16Report;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceRowThresholdBitmask16Scratch {
    read: RowThresholdBitmask16Scratch,
}

pub type TraceRowThresholdBitmask16CleanScratch = TraceRowThresholdBitmask16Scratch;

pub struct TraceRowThresholdBitmask16Reader {
    config: TraceRowThresholdBitmask16Config,
}

pub struct TraceRowThresholdBitmask16CleanReader {
    reader: TraceRowThresholdBitmask16Reader,
}

#[derive(Debug)]
pub struct RowThresholdBitmask32SameCutoffArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoff: u8,
}

#[derive(Debug)]
pub struct RowThresholdBitmask32CutoffsArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoff0: u8,
    pub cutoff1: u8,
}

#[derive(Debug)]
pub struct RowThresholdBitmask64SameCutoffArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoff: u8,
    pub count: usize,
}

#[derive(Debug)]
pub struct RowThresholdBitmask64CutoffsArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoffs: [u8; 4],
    pub count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask32Report {
    pub bits: u32,
    pub pixel_count: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask64Report {
    pub bits: u64,
    pub pixel_count: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmaskWideScratch {
    bitmask16: RowThresholdBitmask16Scratch,
}

pub struct RowThresholdBitmaskWideReader {
    bitmask16: RowThresholdBitmask16Reader,
}

#[derive(Debug)]
pub struct RowThresholdBitmask16FillArgs<'a> {
    pub gray: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
    pub rows: usize,
    pub cutoff: u8,
    pub dst_stride: usize,
    pub dst_offset: usize,
    pub dst: &'a mut [u16],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowThresholdBitmask16FillConfig {
    pub fill_gap: crate::BitmaskRunGap,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16FillReport {
    pub row_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16FillScratch {
    bitmask: RowThresholdBitmask16Scratch,
}

pub struct RowThresholdBitmask16Filler {
    config: RowThresholdBitmask16FillConfig,
}

#[derive(Debug)]
pub struct ThresholdRectCountArgs<'a> {
    pub gray: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub x1: usize,
    pub y0: usize,
    pub y1: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdRectCountConfig {
    pub min_count: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdRectCountReport {
    pub count: usize,
    pub reached_min_count: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdRectCountScratch {
    bitmask: RowThresholdBitmask16Scratch,
}

pub struct ThresholdRectCounter {
    config: ThresholdRectCountConfig,
}

#[derive(Debug)]
pub struct ThresholdRectMaskEmitArgs<'a> {
    pub src: &'a [u8],
    pub dst: &'a mut [u8],
    pub stride: usize,
    pub x0: usize,
    pub x1: usize,
    pub y0: usize,
    pub y1: usize,
    pub dst_y_start: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdRectMaskEmitConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdRectMaskEmitReport {
    pub pixel_count: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdRectMaskEmitScratch;

pub struct ThresholdRectMaskEmitter {
    config: ThresholdRectMaskEmitConfig,
}

#[derive(Debug)]
pub struct ThresholdQuad16MaskEmitArgs<'a> {
    pub src: &'a [u8],
    pub dst: &'a mut [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
    pub dst_y_start: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16MaskEmitConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16MaskEmitReport {
    pub counts: [u16; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16MaskEmitScratch;

pub struct ThresholdQuad16MaskEmitter {
    config: ThresholdQuad16MaskEmitConfig,
}

#[derive(Debug)]
pub struct ThresholdQuad16CountArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16CountConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16CountReport {
    pub counts: [u16; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16CountScratch;

pub struct ThresholdQuad16Counter {
    config: ThresholdQuad16CountConfig,
}

#[derive(Debug)]
pub struct ThresholdQuad16StatsArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16StatsConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThresholdQuad16StatsReport {
    pub counts: [u16; 4],
    pub sums: [u16; 4],
    pub mins: [u8; 4],
    pub maxs: [u8; 4],
}

impl Default for ThresholdQuad16StatsReport {
    fn default() -> Self {
        Self {
            counts: [0; 4],
            sums: [0; 4],
            mins: [u8::MAX; 4],
            maxs: [0; 4],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThresholdQuad16StatsScratch;

pub struct ThresholdQuad16StatsCollector {
    config: ThresholdQuad16StatsConfig,
}

#[derive(Debug)]
pub struct TileRectStatsArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub x1: usize,
    pub y0: usize,
    pub y1: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileRectStatsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileRectStatsReport {
    pub sum: u32,
    pub min: u8,
    pub max: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TileRectStatsScratch;

pub struct TileRectStatsCollector {
    config: TileRectStatsConfig,
}

#[derive(Debug)]
pub struct ImageTileGridStatsBuildArgs<'a> {
    pub src: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub means: &'a mut Vec<u32>,
    pub backgrounds: &'a mut Vec<u32>,
    pub ranges: &'a mut Vec<u8>,
    pub mins: &'a mut Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageTileGridStatsBuildConfig {
    pub tile_size: usize,
    pub x_shift: usize,
    pub y_shift: usize,
    pub smooth_radius: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageTileGridStatsBuildReport {
    pub cols: usize,
    pub rows: usize,
    pub tiles: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageTileGridStatsBuildScratch {
    tile_stats: TileRectStatsScratch,
    smooth: crate::GridMeanSmoothScratch,
}

pub struct ImageTileGridStatsBuilder {
    config: ImageTileGridStatsBuildConfig,
}

pub type ImageTileGridStatsBuildCleanArgs<'a> = ImageTileGridStatsBuildArgs<'a>;
pub type ImageTileGridStatsBuildCleanConfig = ImageTileGridStatsBuildConfig;
pub type ImageTileGridStatsBuildCleanReport = ImageTileGridStatsBuildReport;
pub type ImageTileGridStatsBuildCleanScratch = ImageTileGridStatsBuildScratch;

pub struct ImageTileGridStatsBuildCleaner {
    builder: ImageTileGridStatsBuilder,
}

#[derive(Debug)]
pub struct ImageCellGridStatsBuildArgs<'a> {
    pub src: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub sums: &'a mut Vec<u32>,
    pub mins: &'a mut Vec<u8>,
    pub maxs: &'a mut Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageCellGridStatsBuildConfig {
    pub cell_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageCellGridStatsBuildReport {
    pub cols: usize,
    pub rows: usize,
    pub cells: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageCellGridStatsBuildScratch {
    tile_stats: TileRectStatsScratch,
}

pub struct ImageCellGridStatsBuilder {
    config: ImageCellGridStatsBuildConfig,
}

pub type ImageCellGridStatsBuildCleanArgs<'a> = ImageCellGridStatsBuildArgs<'a>;
pub type ImageCellGridStatsBuildCleanConfig = ImageCellGridStatsBuildConfig;
pub type ImageCellGridStatsBuildCleanReport = ImageCellGridStatsBuildReport;
pub type ImageCellGridStatsBuildCleanScratch = ImageCellGridStatsBuildScratch;

pub struct ImageCellGridStatsBuildCleaner {
    builder: ImageCellGridStatsBuilder,
}

#[derive(Debug)]
pub struct CellStatsTileGridBuildArgs<'a> {
    pub cell_sums: &'a [u32],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
    pub cell_cols: usize,
    pub width: usize,
    pub height: usize,
    pub means: &'a mut Vec<u32>,
    pub backgrounds: &'a mut Vec<u32>,
    pub ranges: &'a mut Vec<u8>,
    pub mins: &'a mut Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellStatsTileGridBuildConfig {
    pub tile_size: usize,
    pub cell_size: usize,
    pub x_shift: usize,
    pub y_shift: usize,
    pub smooth_radius: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellStatsTileGridBuildReport {
    pub cols: usize,
    pub rows: usize,
    pub tiles: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellStatsTileGridBuildScratch {
    smooth: crate::GridMeanSmoothScratch,
}

pub struct CellStatsTileGridBuilder {
    config: CellStatsTileGridBuildConfig,
}

pub type CellStatsTileGridBuildCleanArgs<'a> = CellStatsTileGridBuildArgs<'a>;
pub type CellStatsTileGridBuildCleanConfig = CellStatsTileGridBuildConfig;
pub type CellStatsTileGridBuildCleanReport = CellStatsTileGridBuildReport;
pub type CellStatsTileGridBuildCleanScratch = CellStatsTileGridBuildScratch;

pub struct CellStatsTileGridBuildCleaner {
    builder: CellStatsTileGridBuilder,
}

#[derive(Debug)]
pub struct Tile8StatsArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8StatsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8StatsReport {
    pub sum: u32,
    pub min: u8,
    pub max: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tile8StatsScratch {
    rect: TileRectStatsScratch,
}

pub struct Tile8StatsCollector {
    config: Tile8StatsConfig,
}

#[derive(Debug)]
pub struct Tile8PairStatsArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairStatsConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairStatsReport {
    pub sums: [u16; 2],
    pub mins: [u8; 2],
    pub maxs: [u8; 2],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairStatsScratch {
    rect: TileRectStatsScratch,
}

pub struct Tile8PairStatsCollector {
    config: Tile8PairStatsConfig,
}

#[derive(Debug)]
pub struct Tile8SumArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8SumConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8SumReport {
    pub sum: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tile8SumScratch {
    stats: Tile8StatsScratch,
}

pub struct Tile8SumCollector {
    config: Tile8SumConfig,
}

#[derive(Debug)]
pub struct Tile8PairSumArgs<'a> {
    pub src: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairSumConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairSumReport {
    pub sums: [u16; 2],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairSumScratch {
    stats: Tile8PairStatsScratch,
}

pub struct Tile8PairSumCollector {
    config: Tile8PairSumConfig,
}

impl RowThresholdRunMarker {
    pub fn new(config: RowThresholdRunMarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RowThresholdRunMarkConfig {
        self.config
    }

    pub fn mark<F>(
        &self,
        args: RowThresholdRunMarkArgs<'_>,
        _scratch: &mut RowThresholdRunMarkScratch,
        mut emit: F,
    ) -> RowThresholdRunMarkReport
    where
        F: FnMut(usize, usize, usize),
    {
        let row_len = args.row.len();
        let x0 = args.x0.min(row_len);
        let x1 = args.x1.min(row_len);
        let mut mask_row = args.mask_row;
        let mut report = RowThresholdRunMarkReport::default();
        let mut x = x0;
        let mut pending_start = usize::MAX;
        let mut pending_end = 0usize;
        if mask_row.is_none() && x1.saturating_sub(x0) == 16 && x0.saturating_add(16) <= row_len {
            let bits = RowThresholdBitmask16Reader::default()
                .read(
                    RowThresholdBitmask16Args {
                        row: args.row,
                        x0,
                        cutoff: args.cutoff,
                    },
                    &mut RowThresholdBitmask16Scratch,
                )
                .bits;
            report.pixel_count = bits.count_ones() as usize;
            let mut masked = u64::from(bits);
            while masked != 0 {
                let start = masked.trailing_zeros() as usize;
                let ones = (masked >> start).trailing_ones() as usize;
                let end = start.saturating_add(ones).min(16);
                let run_start = x0 + start;
                let run_end = x0 + end;
                if pending_start != usize::MAX
                    && pending_end.saturating_add(self.config.merge_gap) >= run_start
                {
                    pending_end = pending_end.max(run_end);
                } else {
                    if pending_start != usize::MAX {
                        emit(args.y, pending_start, pending_end);
                        report.run_count = report.run_count.saturating_add(1);
                    }
                    pending_start = run_start;
                    pending_end = run_end;
                }
                masked &= !bit_mask_u64(end);
            }
            if pending_start != usize::MAX {
                emit(args.y, pending_start, pending_end);
                report.run_count = report.run_count.saturating_add(1);
            }
            return report;
        }
        while x < x1 {
            while x < x1 && args.row[x] > args.cutoff {
                x += 1;
            }
            let run_start = x;
            while x < x1 && args.row[x] <= args.cutoff {
                if let Some(mask) = mask_row.as_deref_mut()
                    && x < mask.len()
                {
                    mask[x] = 255;
                }
                report.pixel_count = report.pixel_count.saturating_add(1);
                x += 1;
            }
            if run_start >= x {
                continue;
            }
            if pending_start != usize::MAX
                && pending_end.saturating_add(self.config.merge_gap) >= run_start
            {
                pending_end = pending_end.max(x);
            } else {
                if pending_start != usize::MAX {
                    emit(args.y, pending_start, pending_end);
                    report.run_count = report.run_count.saturating_add(1);
                }
                pending_start = run_start;
                pending_end = x;
            }
        }
        if pending_start != usize::MAX {
            emit(args.y, pending_start, pending_end);
            report.run_count = report.run_count.saturating_add(1);
        }
        report
    }
}

impl DualGridRoiThresholdRunBuilder {
    pub fn new(config: DualGridRoiThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridRoiThresholdRunBuildConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: DualGridRoiThresholdRunBuildArgs<'_, R>,
        scratch: &mut DualGridRoiThresholdRunBuildScratch,
    ) -> EidosResult<DualGridRoiThresholdRunBuildReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid ROI threshold run builder dimensions exceed run coordinates",
            });
        }
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid ROI threshold run builder tile size is smaller than two",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid ROI threshold run builder gray source is smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        if args.rois.is_empty() || args.width == 0 || args.height == 0 {
            scratch.row_offsets.fill(0);
            return Ok(DualGridRoiThresholdRunBuildReport::default());
        }

        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        let tile_cells = tile_cols.saturating_mul(tile_rows);
        let shifted_cells = shifted_tile_cols.saturating_mul(shifted_tile_rows);
        if args.tile_backgrounds.len() < tile_cells
            || args.tile_ranges.len() < tile_cells
            || args.tile_mins.len() < tile_cells
            || args.shifted_backgrounds.len() < shifted_cells
            || args.shifted_ranges.len() < shifted_cells
            || args.shifted_mins.len() < shifted_cells
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid ROI threshold run builder grid arrays are smaller than dimensions",
            });
        }

        let mut mask_pixels = 0usize;
        let threshold_u32 = u32::from(self.config.threshold);
        let row_marker = RowThresholdRunMarker::default();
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
            let cell_y0 = (y / shift) * shift;
            let tile_y = (cell_y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((cell_y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let row_start = y * args.width;
            let row = &args.gray[row_start..row_start + args.width];
            let mut active = false;
            let mut clip_x0 = 0usize;
            let mut clip_x1 = 0usize;
            for interval_index in 0..scratch.intervals.len() {
                let (x0, x1) = scratch.intervals[interval_index];
                if !active {
                    clip_x0 = x0;
                    clip_x1 = x1;
                    active = true;
                } else if x0 <= clip_x1 {
                    clip_x1 = clip_x1.max(x1);
                } else {
                    mask_pixels += self.append_interval_runs(
                        &args,
                        row,
                        y,
                        clip_x0,
                        clip_x1,
                        tile_y,
                        shifted_tile_y,
                        threshold_u32,
                        &row_marker,
                        scratch,
                    );
                    clip_x0 = x0;
                    clip_x1 = x1;
                }
            }
            if active {
                mask_pixels += self.append_interval_runs(
                    &args,
                    row,
                    y,
                    clip_x0,
                    clip_x1,
                    tile_y,
                    shifted_tile_y,
                    threshold_u32,
                    &row_marker,
                    scratch,
                );
            }
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(DualGridRoiThresholdRunBuildReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn append_interval_runs<R: ByteMaskRoiBounds>(
        &self,
        args: &DualGridRoiThresholdRunBuildArgs<'_, R>,
        row: &[u8],
        y: usize,
        x0: usize,
        x1: usize,
        tile_y: usize,
        shifted_tile_y: usize,
        threshold_u32: u32,
        row_marker: &RowThresholdRunMarker,
        scratch: &mut DualGridRoiThresholdRunBuildScratch,
    ) -> usize {
        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let width = row.len();
        let tile_cols = width.div_ceil(tile_size);
        let shifted_tile_cols = (width + shift).div_ceil(tile_size);
        let mut mask_pixels = 0usize;
        let mut x = x0;
        while x < x1 {
            let cell_x0 = (x / shift) * shift;
            let cell_x1 = (cell_x0 + shift).min(width).min(x1);
            let tile_x = (cell_x0 / tile_size).min(tile_cols - 1);
            let shifted_tile_x = ((cell_x0 + shift) / tile_size).min(shifted_tile_cols - 1);
            let tile_index = tile_y * tile_cols + tile_x;
            let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
            let tile_bg = args.tile_backgrounds[tile_index];
            let shifted_bg = args.shifted_backgrounds[shifted_index];
            if args.tile_ranges[tile_index] >= self.config.min_range
                && args.shifted_ranges[shifted_index] >= self.config.min_range
                && tile_bg >= threshold_u32
                && shifted_bg >= threshold_u32
            {
                let cutoff = tile_bg
                    .saturating_sub(threshold_u32)
                    .min(shifted_bg.saturating_sub(threshold_u32))
                    .min(255) as u8;
                if args.tile_mins[tile_index] <= cutoff
                    && args.shifted_mins[shifted_index] <= cutoff
                {
                    let report = row_marker.mark(
                        RowThresholdRunMarkArgs {
                            row,
                            y,
                            x0: x,
                            x1: cell_x1,
                            cutoff,
                            mask_row: None,
                        },
                        &mut scratch.row_marker,
                        |y, x0, x1| push_or_extend_component_run(&mut scratch.runs, y, x0, x1),
                    );
                    mask_pixels = mask_pixels.saturating_add(report.pixel_count);
                }
            }
            x = cell_x1;
        }
        mask_pixels
    }
}

impl Default for DualGridRoiThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridRoiThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl DualGridEntryRoiThresholdRunBuilder {
    pub fn new(config: DualGridEntryRoiThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryRoiThresholdRunBuildConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: DualGridEntryRoiThresholdRunBuildArgs<'_, Roi>,
        scratch: &mut DualGridEntryRoiThresholdRunBuildScratch<Run>,
    ) -> EidosResult<DualGridEntryRoiThresholdRunBuildReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let report =
            DualGridRoiThresholdRunBuilder::new(self.config).apply(args, &mut scratch.threshold)?;

        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .threshold
                .runs
                .iter()
                .copied()
                .map(Run::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.threshold.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for DualGridEntryRoiThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridEntryRoiThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl DualGridEntryRoiThresholdRunPublisher {
    pub fn new(config: DualGridEntryRoiThresholdRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryRoiThresholdRunPublishConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: DualGridEntryRoiThresholdRunPublishArgs<'_, Run, Roi>,
        scratch: &mut DualGridEntryRoiThresholdRunPublishScratch<Run>,
    ) -> EidosResult<DualGridEntryRoiThresholdRunPublishReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        let report = DualGridEntryRoiThresholdRunBuilder::new(self.config).apply(
            DualGridEntryRoiThresholdRunBuildArgs {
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
            },
            &mut scratch.build,
        )?;

        args.runs.clear();
        args.runs.append(&mut scratch.build.runs);
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.build.row_offsets.as_slice());

        Ok(report)
    }
}

impl Default for DualGridEntryRoiThresholdRunPublisher {
    fn default() -> Self {
        Self::new(DualGridEntryRoiThresholdRunPublishConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl TraceDualGridRoiThresholdRunPublisher {
    pub fn new(config: TraceDualGridRoiThresholdRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridRoiThresholdRunPublishConfig {
        self.config
    }

    pub fn apply<Run, Roi>(
        &self,
        args: TraceDualGridRoiThresholdRunPublishArgs<'_, Run, Roi>,
        scratch: &mut TraceDualGridRoiThresholdRunPublishScratch<Run>,
    ) -> EidosResult<TraceDualGridRoiThresholdRunPublishReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        DualGridEntryRoiThresholdRunPublisher::new(self.config).apply(args, &mut scratch.publish)
    }
}

impl Default for TraceDualGridRoiThresholdRunPublisher {
    fn default() -> Self {
        Self::new(TraceDualGridRoiThresholdRunPublishConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl TraceDualGridRoiThresholdRunPublishCleaner {
    pub fn new(config: TraceDualGridRoiThresholdRunPublishCleanConfig) -> Self {
        Self {
            publisher: TraceDualGridRoiThresholdRunPublisher::new(config),
        }
    }

    pub fn config(&self) -> TraceDualGridRoiThresholdRunPublishCleanConfig {
        self.publisher.config()
    }

    pub fn apply<Run, Roi>(
        &self,
        args: TraceDualGridRoiThresholdRunPublishCleanArgs<'_, Run, Roi>,
        scratch: &mut TraceDualGridRoiThresholdRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceDualGridRoiThresholdRunPublishCleanReport>
    where
        Run: ComponentRunSpanFromEntry,
        Roi: ByteMaskRoiBounds,
    {
        self.publisher.apply(args, scratch)
    }
}

impl Default for TraceDualGridRoiThresholdRunPublishCleaner {
    fn default() -> Self {
        Self::new(TraceDualGridRoiThresholdRunPublishCleanConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

fn push_or_extend_component_run(runs: &mut Vec<ComponentRunSpan>, y: usize, x0: usize, x1: usize) {
    if x0 >= x1 {
        return;
    }
    if let Some(last) = runs.last_mut()
        && last.y == y as u32
        && last.end_x as usize >= x0
    {
        last.end_x = last.end_x.max(x1 as u32);
        return;
    }
    runs.push(ComponentRunSpan {
        y: y as u32,
        start_x: x0 as u32,
        end_x: x1 as u32,
        label: runs.len() as u32,
    });
}

fn push_pending_component_run(
    runs: &mut Vec<ComponentRunSpan>,
    y: usize,
    x0: usize,
    x1: usize,
    merge_gap: usize,
    pending: &mut Option<(usize, usize)>,
) {
    if x0 >= x1 {
        return;
    }
    if let Some((pending_x0, pending_x1)) = pending.as_mut() {
        if pending_x1.saturating_add(merge_gap) >= x0 {
            *pending_x1 = (*pending_x1).max(x1);
            return;
        }
        push_or_extend_component_run(runs, y, *pending_x0, *pending_x1);
    }
    *pending = Some((x0, x1));
}

fn flush_pending_component_run(
    runs: &mut Vec<ComponentRunSpan>,
    y: usize,
    pending: &mut Option<(usize, usize)>,
) {
    if let Some((x0, x1)) = pending.take() {
        push_or_extend_component_run(runs, y, x0, x1);
    }
}

#[inline(always)]
fn push_component_run_entry<R: ComponentRunSpanFromEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
) {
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

#[inline(always)]
fn push_pending_component_run_entry<R: ComponentRunSpanFromEntry>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    x1: usize,
    merge_gap: usize,
    pending: &mut Option<(usize, usize)>,
) {
    if x0 >= x1 {
        return;
    }
    if let Some((pending_x0, pending_x1)) = pending.as_mut() {
        if pending_x1.saturating_add(merge_gap) >= x0 {
            *pending_x1 = (*pending_x1).max(x1);
            return;
        }
        push_component_run_entry(runs, y, *pending_x0, *pending_x1);
    }
    *pending = Some((x0, x1));
}

#[inline(always)]
fn flush_pending_component_run_entry<R: ComponentRunSpanFromEntry>(
    runs: &mut Vec<R>,
    y: usize,
    pending: &mut Option<(usize, usize)>,
) {
    if let Some((x0, x1)) = pending.take() {
        push_component_run_entry(runs, y, x0, x1);
    }
}

fn push_bitmask16_component_runs(
    runs: &mut Vec<ComponentRunSpan>,
    y: usize,
    x0: usize,
    bits: u16,
    merge_gap: usize,
    skip_pixel_count: bool,
    fill_run_gaps: bool,
    pending: &mut Option<(usize, usize)>,
) -> usize {
    push_bitmask_component_runs(
        runs,
        y,
        x0,
        u64::from(bits),
        16,
        merge_gap,
        skip_pixel_count,
        fill_run_gaps,
        pending,
    )
}

#[inline(always)]
fn push_bitmask16_component_run_entries<R: ComponentRunSpanFromEntry + Copy>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u16,
    merge_gap: usize,
    skip_pixel_count: bool,
    fill_run_gaps: bool,
    pending: &mut Option<(usize, usize)>,
) -> usize {
    if bits == 0 {
        return 0;
    }
    if bits == u16::MAX {
        push_pending_component_run_entry(runs, y, x0, x0 + 16, merge_gap, pending);
        return if skip_pixel_count { 0 } else { 16 };
    }
    let pixel_count = if skip_pixel_count {
        0
    } else {
        bits.count_ones() as usize
    };
    let masked = if fill_run_gaps && merge_gap > 0 {
        fill_short_internal_bit_gaps(u64::from(bits), 16, merge_gap) as u16
    } else {
        bits
    };
    push_bitmask8_lut_component_run_entries(runs, y, x0, (masked & 0xff) as u8, merge_gap, pending);
    push_bitmask8_lut_component_run_entries(
        runs,
        y,
        x0 + 8,
        (masked >> 8) as u8,
        merge_gap,
        pending,
    );
    pixel_count
}

#[inline(always)]
fn push_bitmask8_lut_component_run_entries<R: ComponentRunSpanFromEntry + Copy>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u8,
    merge_gap: usize,
    pending: &mut Option<(usize, usize)>,
) {
    let (packed_runs, run_count) = bitmask8_run_lut(bits);
    let base_label = runs.len();
    let mut completed = None::<[R; 4]>;
    let mut completed_len = 0usize;
    for run_index in 0..usize::from(run_count) {
        let packed = ((packed_runs >> (run_index * 8)) & 0xff) as usize;
        let start = packed >> 4;
        let len = (packed & 0x0f) + 1;
        let run_x0 = x0 + start;
        let run_x1 = run_x0 + len;
        if let Some((pending_x0, pending_x1)) = pending.as_mut() {
            if pending_x1.saturating_add(merge_gap) >= run_x0 {
                *pending_x1 = (*pending_x1).max(run_x1);
                continue;
            }

            let entry = R::from_component_run_span(ComponentRunSpan {
                y: y as u32,
                start_x: *pending_x0 as u32,
                end_x: *pending_x1 as u32,
                label: (base_label + completed_len) as u32,
            });
            if let Some(entries) = completed.as_mut() {
                entries[completed_len] = entry;
            } else {
                completed = Some([entry; 4]);
            }
            completed_len += 1;
        }
        *pending = Some((run_x0, run_x1));
    }
    if let Some(entries) = completed {
        runs.extend_from_slice(&entries[..completed_len]);
    }
}

const fn build_bitmask8_run_lut() -> [(u32, u8); 256] {
    let mut table = [(0u32, 0u8); 256];
    let mut mask = 0usize;
    while mask < 256 {
        let mut bits = mask as u8;
        let mut packed_runs = 0u32;
        let mut run_count = 0usize;
        while bits != 0 {
            let mut start = 0usize;
            while start < 8 && (bits & (1u8 << start)) == 0 {
                start += 1;
            }
            let mut end = start;
            while end < 8 && (bits & (1u8 << end)) != 0 {
                end += 1;
            }
            let len = end - start;
            packed_runs |= (((start as u32) << 4) | ((len - 1) as u32)) << (run_count * 8);
            let mut clear = start;
            while clear < end {
                bits &= !(1u8 << clear);
                clear += 1;
            }
            run_count += 1;
        }
        table[mask] = (packed_runs, run_count as u8);
        mask += 1;
    }
    table
}

static BITMASK8_RUN_LUT: [(u32, u8); 256] = build_bitmask8_run_lut();

#[inline(always)]
fn bitmask8_run_lut(bits: u8) -> (u32, u8) {
    BITMASK8_RUN_LUT[usize::from(bits)]
}

fn push_bitmask_component_runs(
    runs: &mut Vec<ComponentRunSpan>,
    y: usize,
    x0: usize,
    bits: u64,
    bit_count: usize,
    merge_gap: usize,
    skip_pixel_count: bool,
    fill_run_gaps: bool,
    pending: &mut Option<(usize, usize)>,
) -> usize {
    let bit_count = bit_count.min(64);
    let original_masked = bits & bit_mask_u64(bit_count);
    let pixel_count = if skip_pixel_count {
        0
    } else {
        original_masked.count_ones() as usize
    };
    if original_masked == 0 {
        return pixel_count;
    }
    let full_mask = bit_mask_u64(bit_count);
    if original_masked == full_mask {
        push_pending_component_run(runs, y, x0, x0 + bit_count, merge_gap, pending);
        return pixel_count;
    }
    let mut masked = if fill_run_gaps && merge_gap > 0 {
        fill_short_internal_bit_gaps(original_masked, bit_count, merge_gap)
    } else {
        original_masked
    };
    while masked != 0 {
        let start = masked.trailing_zeros() as usize;
        let ones = (masked >> start).trailing_ones() as usize;
        let end = start.saturating_add(ones).min(bit_count);
        push_pending_component_run(runs, y, x0 + start, x0 + end, merge_gap, pending);
        masked &= !bit_mask_u64(end);
    }
    pixel_count
}

#[inline(always)]
fn push_bitmask_component_run_entries_lut8_chunks<R: ComponentRunSpanFromEntry + Copy>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    bit_count: usize,
    merge_gap: usize,
    skip_pixel_count: bool,
    pending: &mut Option<(usize, usize)>,
) -> usize {
    let bit_count = bit_count.min(64);
    let original_masked = bits & bit_mask_u64(bit_count);
    let pixel_count = if skip_pixel_count {
        0
    } else {
        original_masked.count_ones() as usize
    };
    if original_masked == 0 {
        return pixel_count;
    }
    let full_mask = bit_mask_u64(bit_count);
    if original_masked == full_mask {
        push_pending_component_run_entry(runs, y, x0, x0 + bit_count, merge_gap, pending);
        return pixel_count;
    }
    let chunk_count = bit_count / 8;
    for chunk_index in 0..chunk_count {
        let chunk_bits = ((original_masked >> (chunk_index * 8)) & 0xff) as u8;
        if chunk_bits != 0 {
            push_bitmask8_lut_component_run_entries(
                runs,
                y,
                x0 + chunk_index * 8,
                chunk_bits,
                merge_gap,
                pending,
            );
        }
    }
    pixel_count
}

#[inline(always)]
fn push_bitmask_component_run_entries<R: ComponentRunSpanFromEntry + Copy>(
    runs: &mut Vec<R>,
    y: usize,
    x0: usize,
    bits: u64,
    bit_count: usize,
    merge_gap: usize,
    skip_pixel_count: bool,
    fill_run_gaps: bool,
    pending: &mut Option<(usize, usize)>,
) -> usize {
    if grouped_lut_emit_enabled()
        && !fill_run_gaps
        && bit_count <= 64
        && bit_count.is_multiple_of(8)
        && bit_count > 16
    {
        return push_bitmask_component_run_entries_lut8_chunks(
            runs,
            y,
            x0,
            bits,
            bit_count,
            merge_gap,
            skip_pixel_count,
            pending,
        );
    }
    let bit_count = bit_count.min(64);
    let original_masked = bits & bit_mask_u64(bit_count);
    let pixel_count = if skip_pixel_count {
        0
    } else {
        original_masked.count_ones() as usize
    };
    if original_masked == 0 {
        return pixel_count;
    }
    let full_mask = bit_mask_u64(bit_count);
    if original_masked == full_mask {
        push_pending_component_run_entry(runs, y, x0, x0 + bit_count, merge_gap, pending);
        return pixel_count;
    }
    let mut masked = if fill_run_gaps && merge_gap > 0 {
        fill_short_internal_bit_gaps(original_masked, bit_count, merge_gap)
    } else {
        original_masked
    };
    while masked != 0 {
        let start = masked.trailing_zeros() as usize;
        let ones = (masked >> start).trailing_ones() as usize;
        let end = start.saturating_add(ones).min(bit_count);
        push_pending_component_run_entry(runs, y, x0 + start, x0 + end, merge_gap, pending);
        masked &= !bit_mask_u64(end);
    }
    pixel_count
}

#[inline(always)]
fn bit_mask_u64(bit_count: usize) -> u64 {
    if bit_count >= 64 {
        u64::MAX
    } else {
        (1u64 << bit_count) - 1
    }
}

fn fill_short_internal_bit_gaps(bits: u64, bit_count: usize, max_gap: usize) -> u64 {
    let bit_count = bit_count.min(64);
    if bits == 0 || max_gap == 0 || bit_count == 0 {
        return bits & bit_mask_u64(bit_count);
    }
    let mut filled = bits & bit_mask_u64(bit_count);
    let mut pos = 0usize;
    while pos < bit_count {
        while pos < bit_count && ((filled >> pos) & 1) != 0 {
            pos += 1;
        }
        let gap_start = pos;
        while pos < bit_count && ((filled >> pos) & 1) == 0 {
            pos += 1;
        }
        let gap_len = pos.saturating_sub(gap_start);
        if gap_start > 0 && pos < bit_count && gap_len <= max_gap {
            filled |= bit_mask_u64(gap_len) << gap_start;
        }
    }
    filled & bit_mask_u64(bit_count)
}

fn read_bitmask8_scalar(row: &[u8], x0: usize, cutoff: u8) -> u8 {
    let mut bits = 0u8;
    for dx in 0..8 {
        if row[x0 + dx] <= cutoff {
            bits |= 1u8 << dx;
        }
    }
    bits
}

#[allow(unsafe_code)]
fn read_grouped_active_cell_bits(
    row: &[u8],
    cells: &[ThresholdActiveCell],
    group_len: usize,
) -> Option<(u64, usize)> {
    let spec = grouped_active_cell_bits_spec(row.len(), cells, group_len)?;
    Some(read_grouped_active_cell_bits_with_spec(row, cells, spec))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GroupedActiveCellBitsSpec {
    count: usize,
    x0: usize,
    bit_count: usize,
    all_eight_wide: bool,
}

fn grouped_active_cell_bits_spec(
    row_len: usize,
    cells: &[ThresholdActiveCell],
    group_len: usize,
) -> Option<GroupedActiveCellBitsSpec> {
    let first = *cells.first()?;
    let count = group_len.min(cells.len()).min(8);
    if count < 2 || first.full_cell {
        return None;
    }
    let x0 = usize::from(first.x0);
    let mut expected_x0 = x0;
    let mut all_eight_wide = true;
    for cell in cells.iter().copied().take(count) {
        let cell_x0 = usize::from(cell.x0);
        let cell_x1 = usize::from(cell.x1);
        if cell.full_cell || cell_x0 != expected_x0 || cell_x0 >= cell_x1 {
            return None;
        }
        let width = cell_x1.saturating_sub(cell_x0);
        all_eight_wide &= width == 8;
        expected_x0 = cell_x1;
    }
    if expected_x0 > row_len {
        return None;
    }
    let bit_count = expected_x0.saturating_sub(x0);
    if bit_count > 64 {
        return None;
    }

    Some(GroupedActiveCellBitsSpec {
        count,
        x0,
        bit_count,
        all_eight_wide,
    })
}

#[allow(unsafe_code)]
fn read_grouped_active_cell_bits_with_spec(
    row: &[u8],
    cells: &[ThresholdActiveCell],
    spec: GroupedActiveCellBitsSpec,
) -> (u64, usize) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready()
        && spec.all_eight_wide
        && spec.x0.saturating_add(spec.count.div_ceil(2) * 16) <= row.len()
    {
        return unsafe { read_grouped_active_cell_bits_neon(row, spec.x0, &cells[..spec.count]) };
    }

    #[cfg(not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )))]
    let _ = spec.all_eight_wide;

    read_grouped_active_cell_bits_scalar(row, spec.x0, &cells[..spec.count], spec.bit_count)
}

fn read_grouped_active_cell_bits_scalar(
    row: &[u8],
    x0: usize,
    cells: &[ThresholdActiveCell],
    bit_count: usize,
) -> (u64, usize) {
    let mut bits = 0u64;
    for cell in cells.iter().copied() {
        let cell_x0 = usize::from(cell.x0);
        let cell_x1 = usize::from(cell.x1).min(row.len());
        for x in cell_x0..cell_x1 {
            if row[x] <= cell.cutoff {
                bits |= 1u64 << x.saturating_sub(x0);
            }
        }
    }
    (bits, bit_count)
}

#[inline(always)]
#[allow(unsafe_code)]
fn read_bitmask16_bits_prechecked(
    reader: &RowThresholdBitmask16Reader,
    row: &[u8],
    x0: usize,
    cutoff: u8,
    scratch: &mut RowThresholdBitmask16Scratch,
) -> u16 {
    debug_assert!(x0.saturating_add(16) <= row.len());
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        let _ = scratch;
        return unsafe { reader.read_bits_neon_aarch64(row, x0, cutoff) };
    }

    reader.read_bits(RowThresholdBitmask16Args { row, x0, cutoff }, scratch)
}

#[inline(always)]
fn row_span16_has_threshold_pixel(row: &[u8], x0: usize, cutoff: u8) -> bool {
    debug_assert!(x0.saturating_add(16) <= row.len());
    let base = &row[x0..x0 + 16];
    base[0] <= cutoff
        || base[1] <= cutoff
        || base[2] <= cutoff
        || base[3] <= cutoff
        || base[4] <= cutoff
        || base[5] <= cutoff
        || base[6] <= cutoff
        || base[7] <= cutoff
        || base[8] <= cutoff
        || base[9] <= cutoff
        || base[10] <= cutoff
        || base[11] <= cutoff
        || base[12] <= cutoff
        || base[13] <= cutoff
        || base[14] <= cutoff
        || base[15] <= cutoff
}

#[inline(always)]
#[allow(unsafe_code)]
fn read_same_cutoff_bits_u64_prechecked(
    reader: &RowThresholdBitmaskWideReader,
    gray: &[u8],
    row_base: usize,
    x0: usize,
    cutoff: u8,
    count: usize,
    scratch: &mut RowThresholdBitmaskWideScratch,
) -> u64 {
    debug_assert!((2..=4).contains(&count));
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        let _ = reader;
        let _ = scratch;
        let start = row_base + x0;
        debug_assert!(start.saturating_add(count * 16) <= gray.len());
        if row_threshold_unroll_same_cutoff_bits_enabled() {
            return unsafe {
                read_same_cutoff_bits_u64_neon_aarch64_unrolled(gray, start, cutoff, count)
            };
        }
        return unsafe { read_same_cutoff_bits_u64_neon_aarch64(gray, start, cutoff, count) };
    }

    reader.read_same_cutoff_bits_u64(
        RowThresholdBitmask64SameCutoffArgs {
            gray,
            row_base,
            x0,
            cutoff,
            count,
        },
        scratch,
    )
}

fn active_cell_auto_group_max() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        crate::env_knob::parse::<usize>("EIDOS_ACTIVE_CELL_AUTO_GROUP_MAX")
            .unwrap_or(0)
            .min(8)
    })
}

fn row_threshold_label_op_counters_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_LABEL_OP_COUNTERS"))
}

fn row_threshold_pending_merge_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_ROW_PENDING_MERGE"))
}

fn row_threshold_group_same_cutoff_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_ROW_GROUP_SAME_CUTOFF"))
}

fn grouped_lut_emit_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_GROUPED_LUT_EMIT"))
}

#[cfg_attr(
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )),
    allow(dead_code)
)]
fn row_threshold_unroll_same_cutoff_bits_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_UNROLL_SAME_CUTOFF_BITS"))
}

#[cfg_attr(
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )),
    allow(dead_code)
)]
fn row_threshold_movemask_addv_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_MOVEMASK_ADDV"))
}

fn row_threshold_v207_span16_zero_precheck_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        env_bool_local_row_threshold_default("FASTEDGE_V207_SPAN16_ZERO_PRECHECK", true)
    })
}

fn cached_threshold_solid_active_cells_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        env_bool_local_row_threshold("FASTEDGE_CACHED_THRESHOLD_SOLID_ACTIVE_CELLS")
    })
}

fn cell_stats_regular_copy_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_CELL_STATS_REGULAR_COPY"))
}

fn cached_threshold_solid_partial_row_min_ones() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        crate::env_knob::parse::<usize>("FASTEDGE_CACHED_THRESHOLD_SOLID_PARTIAL_ROW_MIN_ONES")
            .unwrap_or(0)
            .min(16)
    })
}

fn cached_active_cell_support_filter_enabled() -> bool {
    env_bool_local_row_threshold("FASTEDGE_CACHED_ACTIVE_CELL_SUPPORT_FILTER")
}

fn cached_active_cell_support_gap() -> usize {
    env_usize_local("FASTEDGE_CACHED_ACTIVE_CELL_SUPPORT_GAP", 1).min(4)
}

fn cached_active_cell_support_radius() -> usize {
    env_usize_local("FASTEDGE_CACHED_ACTIVE_CELL_SUPPORT_RADIUS", 1).clamp(1, 4)
}

fn cached_active_cell_support_require_both() -> bool {
    crate::env_knob::truthy("FASTEDGE_CACHED_ACTIVE_CELL_SUPPORT_BOTH").unwrap_or(false)
}

fn cached_threshold_vertical_bit_support_enabled() -> bool {
    env_bool_local_row_threshold("EIDOS_RUN_SUPPORT_BIT_PREFILTER")
}

fn has_active_cell_neighbor_in_rows(
    active_cells: &[u8],
    cells_x: usize,
    cells_y: usize,
    cell_row: usize,
    cell_x: usize,
    gap: usize,
    radius: usize,
    forward: bool,
) -> bool {
    for step in 1..=radius {
        let Some(neighbor_row) = (if forward {
            cell_row.checked_add(step).filter(|row| *row < cells_y)
        } else {
            cell_row.checked_sub(step)
        }) else {
            break;
        };
        let x0 = cell_x.saturating_sub(gap);
        let x1 = cell_x.saturating_add(gap).saturating_add(1).min(cells_x);
        let row_base = neighbor_row.saturating_mul(cells_x);
        if active_cells[row_base + x0..row_base + x1]
            .iter()
            .any(|value| *value != 0)
        {
            return true;
        }
    }
    false
}

fn expand_support_bits_by_gap(bits: u16, gap: usize) -> u16 {
    let mut expanded = bits;
    for _ in 0..gap.min(4) {
        expanded |= expanded.wrapping_shl(1);
        expanded |= expanded >> 1;
    }
    expanded
}

#[allow(clippy::too_many_arguments)]
fn vertical_support_bits_for_row_cell(
    gray: &[u8],
    width: usize,
    height: usize,
    y: usize,
    x0: usize,
    cutoff: u8,
    gap: usize,
    radius: usize,
    forward: bool,
) -> u16 {
    let mut support = 0u16;
    let reader = RowThresholdBitmask16Reader::default();
    for step in 1..=radius {
        let Some(neighbor_y) = (if forward {
            y.checked_add(step).filter(|row| *row < height)
        } else {
            y.checked_sub(step)
        }) else {
            break;
        };
        let row_start = neighbor_y.saturating_mul(width);
        let row_end = row_start.saturating_add(width).min(gray.len());
        if row_start >= row_end || x0.saturating_add(16) > row_end.saturating_sub(row_start) {
            continue;
        }
        support |= reader.read_bits(
            RowThresholdBitmask16Args {
                row: &gray[row_start..row_end],
                x0,
                cutoff,
            },
            &mut RowThresholdBitmask16Scratch,
        );
    }
    expand_support_bits_by_gap(support, gap)
}

fn push_component_runs_from_bits(
    bits: u16,
    y: usize,
    x0: usize,
    merge_gap: usize,
    runs: &mut Vec<ComponentRunSpan>,
    pending: &mut Option<(usize, usize)>,
) -> usize {
    let mut pixel_count = 0usize;
    let mut masked = u64::from(bits);
    while masked != 0 {
        let start = masked.trailing_zeros() as usize;
        let ones = (masked >> start).trailing_ones() as usize;
        let end = start.saturating_add(ones).min(16);
        let run_start = x0 + start;
        let run_end = x0 + end;
        pixel_count = pixel_count.saturating_add(run_end.saturating_sub(run_start));
        if merge_gap == 0 {
            push_or_extend_component_run(runs, y, run_start, run_end);
        } else {
            push_pending_component_run(runs, y, run_start, run_end, merge_gap, pending);
        }
        masked &= !(((1u64 << ones) - 1) << start);
    }
    pixel_count
}

fn row_threshold_fill_run_gaps_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_FILL_RUN_GAPS"))
}

fn row_threshold_single8_bitmask_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SINGLE8_BITMASK"))
}

fn threshold_active_cell_skip_inactive_blocks_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SKIP_INACTIVE_CELL_BLOCKS"))
}

fn skip_zero_u8_blocks(values: &[u8], mut index: usize) -> usize {
    const BLOCK: usize = 32;
    let len = values.len();
    while index + BLOCK <= len {
        if values[index..index + BLOCK].iter().any(|value| *value != 0) {
            break;
        }
        index += BLOCK;
    }
    while index < len && values[index] == 0 {
        index += 1;
    }
    index
}

fn auto_group_active_cell_count(cells: &[ThresholdActiveCell], max_count: usize) -> usize {
    let Some(first) = cells.first().copied() else {
        return 0;
    };
    if max_count < 2 || first.full_cell {
        return 0;
    }
    let mut count = 1usize;
    let mut expected_x0 = usize::from(first.x1);
    while count < max_count.min(cells.len()) {
        let cell = cells[count];
        let cell_x0 = usize::from(cell.x0);
        let cell_x1 = usize::from(cell.x1);
        if cell.full_cell || cell_x0 != expected_x0 || cell_x1.saturating_sub(cell_x0) != 8 {
            break;
        }
        count += 1;
        expected_x0 = cell_x1;
    }
    if count >= 2 { count } else { 0 }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn read_grouped_active_cell_bits_neon(
    row: &[u8],
    x0: usize,
    cells: &[ThresholdActiveCell],
) -> (u64, usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let count = cells.len().min(8);
    let bit_count = count * 8;
    let mut bits = 0u64;

    let mut chunk = 0usize;
    while chunk < count {
        let remaining = count - chunk;
        let lane_count = remaining.min(2);
        let row_offset = x0 + chunk * 8;
        let values = unsafe { vld1q_u8(row.as_ptr().add(row_offset)) };
        let cutoff0 = cells[chunk].cutoff;
        let cutoff1 = if lane_count > 1 {
            cells[chunk + 1].cutoff
        } else {
            0
        };
        let cutv = if lane_count > 1 && cutoff0 != cutoff1 {
            unsafe { vcombine_u8(vdup_n_u8(cutoff0), vdup_n_u8(cutoff1)) }
        } else {
            unsafe { vdupq_n_u8(cutoff0) }
        };
        let maskv = unsafe { vcleq_u8(values, cutv) };
        let mut chunk_bits = unsafe { neon_movemask16_u8(maskv) } as u64;
        if lane_count == 1 {
            chunk_bits &= 0xff;
        }
        bits |= chunk_bits << (chunk * 8);
        chunk += lane_count;
    }

    (bits & bit_mask_u64(bit_count), bit_count)
}

impl Default for RowThresholdRunMarker {
    fn default() -> Self {
        Self::new(RowThresholdRunMarkConfig::default())
    }
}

impl DualGridThresholdRunBuilder {
    pub fn new(config: DualGridThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridThresholdRunBuildConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: DualGridThresholdRunBuildArgs<'_>,
        scratch: &mut DualGridThresholdRunBuildScratch,
    ) -> EidosResult<DualGridThresholdRunBuildReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid threshold run builder dimensions exceed run coordinates",
            });
        }
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid threshold run builder tile size is smaller than two",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid threshold run builder y range is outside the frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid threshold run builder gray source is smaller than dimensions",
            });
        }
        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.cell_mins.len() < cells_x.saturating_mul(cells_y)
            || args.cell_maxs.len() < cells_x.saturating_mul(cells_y)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid threshold run builder grid arrays are smaller than dimensions",
            });
        }
        if let Some(active_cells) = args.active_cells
            && active_cells.len() < cells_x.saturating_mul(cells_y)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid threshold run builder active-cell mask is smaller than dimensions",
            });
        }

        scratch.runs.clear();
        scratch
            .row_offsets
            .resize(args.y_end.saturating_sub(args.y_start) + 1, 0);
        let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
            merge_gap: self.config.merge_gap,
        });
        let threshold_u32 = u32::from(self.config.threshold);
        let low_contrast_full_filter = low_contrast_full_active_support_filter_config();
        let mut mask_pixels = 0usize;
        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = (y0 + shift).min(args.y_end);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let cell_row = y0 / shift;
            let cell_row_base = cell_row * cells_x;
            scratch.active_cells.clear();

            let mut x0 = 0usize;
            let mut cell_index = 0usize;
            while x0 < args.width {
                let cell_stat_index = cell_row_base + cell_index;
                if let Some(active_cells) = args.active_cells
                    && active_cells[cell_stat_index] == 0
                {
                    x0 += shift;
                    cell_index += 1;
                    continue;
                }
                let tile_x = (x0 / tile_size).min(tile_cols - 1);
                let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                let tile_index = tile_y * tile_cols + tile_x;
                let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                let tile_bg = args.tile_backgrounds[tile_index];
                let shifted_bg = args.shifted_backgrounds[shifted_index];
                if args.tile_ranges[tile_index] >= self.config.min_range
                    && args.shifted_ranges[shifted_index] >= self.config.min_range
                    && tile_bg >= threshold_u32
                    && shifted_bg >= threshold_u32
                {
                    let cutoff = tile_bg
                        .saturating_sub(threshold_u32)
                        .min(shifted_bg.saturating_sub(threshold_u32))
                        .min(255) as u8;
                    if args.tile_mins[tile_index] <= cutoff
                        && args.shifted_mins[shifted_index] <= cutoff
                    {
                        let cell_min = args.cell_mins[cell_stat_index];
                        let cell_max = args.cell_maxs[cell_stat_index];
                        let full_cell = cell_max <= cutoff;
                        let cell_range = cell_max.saturating_sub(cell_min);
                        if full_cell
                            && let Some(filter) = low_contrast_full_filter
                            && cell_range < filter.min_range
                            && !has_active_dark_cell_neighbor_support(
                                filter,
                                args.cell_mins,
                                args.cell_maxs,
                                cells_x,
                                cells_y,
                                cell_row,
                                cell_index,
                                cutoff,
                            )
                        {
                            x0 += shift;
                            cell_index += 1;
                            continue;
                        }
                        let has_range = full_cell
                            || self.config.min_mixed_cell_range == 0
                            || cell_range >= self.config.min_mixed_cell_range;
                        if cell_min <= cutoff
                            && has_range
                            && (self.config.min_dark_pixels == 0
                                || count_rect_threshold_pixels(
                                    args.gray,
                                    args.width,
                                    x0,
                                    (x0 + shift).min(args.width),
                                    y0,
                                    (y0 + shift).min(args.height),
                                    cutoff,
                                    self.config.min_dark_pixels,
                                ))
                        {
                            scratch.active_cells.push(ThresholdActiveCell {
                                index: cell_index as u16,
                                x0: x0 as u16,
                                x1: (x0 + shift).min(args.width) as u16,
                                cutoff,
                                full_cell,
                                group_len: 1,
                            });
                        }
                    }
                }
                x0 += shift;
                cell_index += 1;
            }

            for y in y0..y1 {
                scratch.row_offsets[y - args.y_start] = scratch.runs.len();
                let row_base = y * args.width;
                let row = &args.gray[row_base..row_base + args.width];
                let row_pending_merge = row_threshold_pending_merge_enabled();
                let row_group_same_cutoff =
                    row_pending_merge && row_threshold_group_same_cutoff_enabled();
                let solid_active_cells = cached_threshold_solid_active_cells_enabled();
                let mut pending = None::<(usize, usize)>;
                let bit_reader = RowThresholdBitmask16Reader::default();
                let mut bit_scratch = RowThresholdBitmask16Scratch;
                let wide_reader = RowThresholdBitmaskWideReader::default();
                let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
                let mut cell_pos = 0usize;
                while cell_pos < scratch.active_cells.len() {
                    let cell = scratch.active_cells[cell_pos];
                    let x0 = usize::from(cell.x0);
                    let x1 = usize::from(cell.x1).min(args.width);
                    if solid_active_cells {
                        push_pending_component_run(
                            &mut scratch.runs,
                            y,
                            x0,
                            x1,
                            self.config.merge_gap,
                            &mut pending,
                        );
                        if self.config.count_pixels {
                            mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0));
                        }
                        cell_pos += 1;
                        continue;
                    }
                    if cell.full_cell {
                        if row_pending_merge {
                            push_pending_component_run(
                                &mut scratch.runs,
                                y,
                                x0,
                                x1,
                                self.config.merge_gap,
                                &mut pending,
                            );
                        } else {
                            push_or_extend_component_run(&mut scratch.runs, y, x0, x1);
                        }
                        if self.config.count_pixels {
                            mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0));
                        }
                        cell_pos += 1;
                    } else {
                        if row_group_same_cutoff && x1.saturating_sub(x0) == 16 {
                            let mut group_count = 1usize;
                            while group_count < 4
                                && cell_pos + group_count < scratch.active_cells.len()
                            {
                                let next = scratch.active_cells[cell_pos + group_count];
                                let next_x0 = usize::from(next.x0);
                                let next_x1 = usize::from(next.x1).min(args.width);
                                if next.full_cell
                                    || next.cutoff != cell.cutoff
                                    || next_x0 != x0.saturating_add(group_count * 16)
                                    || next_x1.saturating_sub(next_x0) != 16
                                {
                                    break;
                                }
                                group_count += 1;
                            }
                            if group_count > 1 {
                                let bits_report = wide_reader.read_same_cutoff_u64(
                                    RowThresholdBitmask64SameCutoffArgs {
                                        gray: args.gray,
                                        row_base,
                                        x0,
                                        cutoff: cell.cutoff,
                                        count: group_count,
                                    },
                                    &mut wide_scratch,
                                );
                                if self.config.count_pixels {
                                    mask_pixels = mask_pixels
                                        .saturating_add(usize::from(bits_report.pixel_count));
                                }
                                push_bitmask_component_runs(
                                    &mut scratch.runs,
                                    y,
                                    x0,
                                    bits_report.bits,
                                    group_count * 16,
                                    self.config.merge_gap,
                                    true,
                                    row_threshold_fill_run_gaps_enabled(),
                                    &mut pending,
                                );
                                cell_pos += group_count;
                                continue;
                            }
                        }
                        if x1.saturating_sub(x0) == 16 {
                            let bitmask_report = bit_reader.read(
                                RowThresholdBitmask16Args {
                                    row,
                                    x0,
                                    cutoff: cell.cutoff,
                                },
                                &mut bit_scratch,
                            );
                            if self.config.count_pixels {
                                mask_pixels = mask_pixels
                                    .saturating_add(usize::from(bitmask_report.pixel_count));
                            }
                            if row_pending_merge {
                                push_bitmask16_component_runs(
                                    &mut scratch.runs,
                                    y,
                                    x0,
                                    bitmask_report.bits,
                                    self.config.merge_gap,
                                    true,
                                    row_threshold_fill_run_gaps_enabled(),
                                    &mut pending,
                                );
                            } else {
                                let mut cell_pending = None::<(usize, usize)>;
                                push_bitmask16_component_runs(
                                    &mut scratch.runs,
                                    y,
                                    x0,
                                    bitmask_report.bits,
                                    self.config.merge_gap,
                                    true,
                                    row_threshold_fill_run_gaps_enabled(),
                                    &mut cell_pending,
                                );
                                flush_pending_component_run(
                                    &mut scratch.runs,
                                    y,
                                    &mut cell_pending,
                                );
                            }
                            cell_pos += 1;
                            continue;
                        }
                        let report = row_marker.mark(
                            RowThresholdRunMarkArgs {
                                row,
                                y,
                                x0,
                                x1,
                                cutoff: cell.cutoff,
                                mask_row: None,
                            },
                            &mut scratch.row_marker,
                            |y, x0, x1| {
                                if row_pending_merge {
                                    push_pending_component_run(
                                        &mut scratch.runs,
                                        y,
                                        x0,
                                        x1,
                                        self.config.merge_gap,
                                        &mut pending,
                                    );
                                } else {
                                    push_or_extend_component_run(&mut scratch.runs, y, x0, x1);
                                }
                            },
                        );
                        if self.config.count_pixels {
                            mask_pixels = mask_pixels.saturating_add(report.pixel_count);
                        }
                        cell_pos += 1;
                    }
                }
                if row_pending_merge {
                    flush_pending_component_run(&mut scratch.runs, y, &mut pending);
                }
            }
            y0 += shift;
        }
        scratch.row_offsets[args.y_end - args.y_start] = scratch.runs.len();
        Ok(DualGridThresholdRunBuildReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for DualGridThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl DualGridEntryThresholdRunBuilder {
    pub fn new(config: DualGridEntryThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryThresholdRunBuildConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: DualGridEntryThresholdRunBuildArgs<'_>,
        scratch: &mut DualGridEntryThresholdRunBuildScratch<R>,
    ) -> EidosResult<DualGridEntryThresholdRunBuildReport> {
        let report =
            DualGridThresholdRunBuilder::new(self.config).apply(args, &mut scratch.threshold)?;

        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .threshold
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.threshold.row_offsets.as_slice());
        scratch.active_cells.clear();
        scratch
            .active_cells
            .extend_from_slice(scratch.threshold.active_cells.as_slice());

        Ok(report)
    }
}

impl Default for DualGridEntryThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridEntryThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl DualGridEntryThresholdFullLabeler {
    pub fn new(config: DualGridEntryThresholdFullLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryThresholdFullLabelConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        mut args: DualGridEntryThresholdFullLabelArgs<'_, R>,
        scratch: &mut DualGridEntryThresholdFullLabelScratch<R>,
    ) -> EidosResult<DualGridEntryThresholdFullLabelReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        let run_report = DualGridEntryThresholdRunBuilder::new(self.config).apply(
            DualGridEntryThresholdRunBuildArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: 0,
                y_end: args.height,
                active_cells: args.active_cells,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.threshold,
        )?;

        let label_report = ComponentRunEntryFullLabeler::default().apply(
            ComponentRunEntryFullLabelArgs {
                runs: scratch.threshold.runs.as_slice(),
                row_offsets: scratch.threshold.row_offsets.as_slice(),
                width: args.width,
                height: args.height,
            },
            &mut scratch.label,
        )?;

        args.runs.clear();
        args.runs.extend(scratch.label.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.label.row_offsets.as_slice());
        args.parent.clear();
        args.parent
            .extend_from_slice(scratch.label.parent.as_slice());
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

        Ok(DualGridEntryThresholdFullLabelReport {
            mask_pixels: run_report.mask_pixels,
            run_count: run_report.run_count,
            label_count: label_report.label_count,
        })
    }
}

impl Default for DualGridEntryThresholdFullLabeler {
    fn default() -> Self {
        Self::new(DualGridEntryThresholdFullLabelConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl TraceDualGridThresholdFullLabeler {
    pub fn new(config: TraceDualGridThresholdFullLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridThresholdFullLabelConfig {
        self.config
    }

    pub fn apply<R>(
        &self,
        args: TraceDualGridThresholdFullLabelArgs<'_, R>,
        scratch: &mut TraceDualGridThresholdFullLabelScratch<R>,
    ) -> EidosResult<TraceDualGridThresholdFullLabelReport>
    where
        R: ComponentRunSpanEntry + ComponentRunSpanFromEntry,
    {
        DualGridEntryThresholdFullLabeler::new(self.config).apply(
            DualGridEntryThresholdFullLabelArgs {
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
            &mut scratch.full_label,
        )
    }
}

impl Default for TraceDualGridThresholdFullLabeler {
    fn default() -> Self {
        Self::new(TraceDualGridThresholdFullLabelConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl TraceDualGridThresholdRunPublisher {
    pub fn new(config: TraceDualGridThresholdRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridThresholdRunPublishConfig {
        self.config
    }

    pub fn publish<R: ComponentRunSpanFromEntry + Copy>(
        &self,
        args: TraceDualGridThresholdRunPublishArgs<'_, R>,
        scratch: &mut TraceDualGridThresholdRunPublishScratch<R>,
    ) -> EidosResult<TraceDualGridThresholdRunPublishReport> {
        let report = DualGridEntryThresholdRunBuilder::new(self.config).apply(
            DualGridEntryThresholdRunBuildArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: args.y_start,
                y_end: args.y_end,
                active_cells: args.active_cells_source,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.threshold,
        )?;
        args.runs.clear();
        args.runs.extend(scratch.threshold.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.threshold.row_offsets.as_slice());
        args.active_cells.clear();
        args.active_cells
            .extend_from_slice(scratch.threshold.active_cells.as_slice());
        Ok(report)
    }
}

impl Default for TraceDualGridThresholdRunPublisher {
    fn default() -> Self {
        Self::new(TraceDualGridThresholdRunPublishConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl TraceDualGridThresholdTwoBandRunPublisher {
    pub fn new(config: TraceDualGridThresholdTwoBandRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridThresholdTwoBandRunPublishConfig {
        self.config
    }

    pub fn publish<R: ComponentRunSpanFromEntry + Copy + Send>(
        &self,
        args: TraceDualGridThresholdTwoBandRunPublishArgs<'_, R>,
        scratch: &mut TraceDualGridThresholdTwoBandRunPublishScratch<R>,
    ) -> EidosResult<TraceDualGridThresholdTwoBandRunPublishReport> {
        #[cfg(feature = "rayon")]
        let (top_report, bottom_report) = rayon::join(
            || {
                TraceDualGridThresholdRunPublisher::new(self.config).publish(
                    TraceDualGridThresholdRunPublishArgs {
                        gray: args.gray,
                        width: args.width,
                        height: args.height,
                        y_start: 0,
                        y_end: args.split_y,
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
                    &mut scratch.top,
                )
            },
            || {
                TraceDualGridThresholdRunPublisher::new(self.config).publish(
                    TraceDualGridThresholdRunPublishArgs {
                        gray: args.gray,
                        width: args.width,
                        height: args.height,
                        y_start: args.split_y,
                        y_end: args.height,
                        active_cells_source: args.active_cells_source,
                        tile_backgrounds: args.tile_backgrounds,
                        tile_ranges: args.tile_ranges,
                        tile_mins: args.tile_mins,
                        shifted_backgrounds: args.shifted_backgrounds,
                        shifted_ranges: args.shifted_ranges,
                        shifted_mins: args.shifted_mins,
                        cell_mins: args.cell_mins,
                        cell_maxs: args.cell_maxs,
                        runs: args.spill_runs,
                        row_offsets: args.spill_row_offsets,
                        active_cells: args.spill_active_cells,
                    },
                    &mut scratch.bottom,
                )
            },
        );
        #[cfg(not(feature = "rayon"))]
        let (top_report, bottom_report) = {
            let top = TraceDualGridThresholdRunPublisher::new(self.config).publish(
                TraceDualGridThresholdRunPublishArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: 0,
                    y_end: args.split_y,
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
                &mut scratch.top,
            );
            let bottom = TraceDualGridThresholdRunPublisher::new(self.config).publish(
                TraceDualGridThresholdRunPublishArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    y_start: args.split_y,
                    y_end: args.height,
                    active_cells_source: args.active_cells_source,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    runs: args.spill_runs,
                    row_offsets: args.spill_row_offsets,
                    active_cells: args.spill_active_cells,
                },
                &mut scratch.bottom,
            );
            (top, bottom)
        };

        let top_report = top_report?;
        let bottom_report = bottom_report?;
        let top_len = args.runs.len();
        args.runs.append(args.spill_runs);
        args.row_offsets.resize(args.height + 1, 0);
        for index in 1..args.spill_row_offsets.len() {
            args.row_offsets[args.split_y + index] = top_len + args.spill_row_offsets[index];
        }
        Ok(TraceDualGridThresholdTwoBandRunPublishReport {
            mask_pixels: top_report
                .mask_pixels
                .saturating_add(bottom_report.mask_pixels),
            run_count: args.runs.len(),
        })
    }
}

impl Default for TraceDualGridThresholdTwoBandRunPublisher {
    fn default() -> Self {
        Self::new(TraceDualGridThresholdTwoBandRunPublishConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl TraceDualGridRoiCellThresholdRunPublisher {
    pub fn new(config: TraceDualGridRoiCellThresholdRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridRoiCellThresholdRunPublishConfig {
        self.config
    }

    pub fn publish<R, Run>(
        &self,
        args: TraceDualGridRoiCellThresholdRunPublishArgs<'_, Run, R>,
        scratch: &mut TraceDualGridRoiCellThresholdRunPublishScratch<Run>,
    ) -> EidosResult<TraceDualGridRoiCellThresholdRunPublishReport>
    where
        R: ByteMaskRoiBounds,
        Run: ComponentRunSpanFromEntry + Copy,
    {
        let report = DualGridEntryRoiCellThresholdRunBuilder::new(self.config).apply(
            DualGridEntryRoiCellThresholdRunBuildArgs {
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
            },
            &mut scratch.roi_cell,
        )?;
        args.runs.clear();
        args.runs.extend(scratch.roi_cell.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.roi_cell.row_offsets.as_slice());
        Ok(report)
    }
}

impl Default for TraceDualGridRoiCellThresholdRunPublisher {
    fn default() -> Self {
        Self::new(TraceDualGridRoiCellThresholdRunPublishConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl DualGridEntryThresholdWindowLabeler {
    pub fn new(config: DualGridEntryThresholdWindowLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryThresholdWindowLabelConfig {
        self.config
    }

    pub fn apply<R, W>(
        &self,
        mut args: DualGridEntryThresholdWindowLabelArgs<'_, R>,
        scratch: &mut DualGridEntryThresholdWindowLabelScratch<R, W>,
    ) -> EidosResult<DualGridEntryThresholdWindowLabelReport>
    where
        R: ComponentRunSpanMutEntry + ComponentRunSpanFromEntry,
        W: ComponentRowRunEntry,
    {
        let run_report = DualGridEntryThresholdRunBuilder::new(self.config.run).apply(
            DualGridEntryThresholdRunBuildArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: args.y_start,
                y_end: args.y_end,
                active_cells: args.active_cells,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.threshold,
        )?;

        args.runs.clear();
        args.runs.extend(scratch.threshold.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.threshold.row_offsets.as_slice());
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
        scratch.previous_runs.clear();
        scratch.current_runs.clear();

        let row_count = args.y_end.saturating_sub(args.y_start);
        for row_index in 0..row_count {
            let y = args.y_start.saturating_add(row_index);
            let row_end = args
                .row_offsets
                .get(row_index + 1)
                .copied()
                .unwrap_or(args.runs.len())
                .min(args.runs.len());
            ComponentRunEntryWindowRowLabeler::new(self.config.label).apply(
                ComponentRunEntryWindowRowLabelArgs {
                    runs: &mut args.runs[..row_end],
                    row_offsets: args.row_offsets.as_slice(),
                    y,
                    y_start: args.y_start,
                    previous_runs: &mut scratch.previous_runs,
                    current_runs: &mut scratch.current_runs,
                    parent: args.parent,
                    x0: args.x0.as_deref_mut(),
                    y0: args.y0.as_deref_mut(),
                    x1: args.x1.as_deref_mut(),
                    y1: args.y1.as_deref_mut(),
                    pixels: args.pixels.as_deref_mut(),
                },
                &mut scratch.label,
            )?;
        }

        Ok(DualGridEntryThresholdWindowLabelReport {
            mask_pixels: run_report.mask_pixels,
            run_count: run_report.run_count,
            label_count: args.parent.len(),
        })
    }
}

impl Default for DualGridEntryThresholdWindowLabeler {
    fn default() -> Self {
        Self::new(DualGridEntryThresholdWindowLabelConfig::default())
    }
}

impl ThresholdActiveCellSelector {
    pub fn new(config: ThresholdActiveCellSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellSelectConfig {
        self.config
    }

    pub fn select(
        &self,
        args: ThresholdActiveCellSelectArgs<'_>,
        scratch: &mut ThresholdActiveCellSelectScratch,
    ) -> EidosResult<ThresholdActiveCellSelectReport> {
        scratch.active_cells.clear();
        let (_, report) = self.select_append(args, &mut scratch.active_cells)?;
        Ok(report)
    }

    fn select_rolling_row<const TRACK_REPORT: bool>(
        &self,
        args: ThresholdActiveCellRollingRowSelectArgs<'_>,
        scratch: &mut ThresholdActiveCellSelectScratch,
    ) -> EidosResult<ThresholdActiveCellSelectReport> {
        scratch.active_cells.clear();
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling threshold active-cell selector tile size is smaller than two",
            });
        }
        let shift = self.config.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        if args.width > u16::MAX as usize || cells_x > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling threshold active-cell selector dimensions exceed packed cell coordinates",
            });
        }
        if args.cell_row >= cells_y {
            return Ok(ThresholdActiveCellSelectReport::default());
        }
        let tile_cols = args.width.div_ceil(self.config.tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(self.config.tile_size);
        if args.tile_backgrounds.len() < tile_cols
            || args.tile_ranges.len() < tile_cols
            || args.tile_mins.len() < tile_cols
            || args.shifted_backgrounds.len() < shifted_tile_cols
            || args.shifted_ranges.len() < shifted_tile_cols
            || args.shifted_mins.len() < shifted_tile_cols
            || args
                .active_cells
                .is_some_and(|active| active.len() < cells_x)
            || rolling_cell_stats_row(args.cell_rows, args.cell_row, cells_x).is_none()
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling threshold active-cell selector inputs are smaller than row dimensions",
            });
        }

        let isolated_filter = isolated_mixed_cell_filter_config();
        let isolated_full_filter = isolated_full_cell_filter_config();
        let low_contrast_full_filter = low_contrast_full_active_support_filter_config();
        let active_cell_source = args.active_cells;
        let skip_inactive_blocks =
            active_cell_source.is_some() && threshold_active_cell_skip_inactive_blocks_enabled();
        let current_stats = rolling_cell_stats_row(args.cell_rows, args.cell_row, cells_x)
            .expect("validated rolling cell row");
        let mut report = ThresholdActiveCellSelectReport::default();
        let mut cell_index = 0usize;
        while cell_index < cells_x {
            if let Some(active) = active_cell_source {
                if skip_inactive_blocks && active[cell_index] == 0 {
                    let next_cell_index = skip_zero_u8_blocks(active, cell_index);
                    if next_cell_index > cell_index {
                        cell_index = next_cell_index;
                        continue;
                    }
                }
                if active[cell_index] == 0 {
                    cell_index += 1;
                    continue;
                }
            }
            let tile_col = (cell_index / 2).min(tile_cols.saturating_sub(1));
            let shifted_tile_col = cell_index
                .div_ceil(2)
                .min(shifted_tile_cols.saturating_sub(1));
            let tile_background = args.tile_backgrounds[tile_col];
            let shifted_background = args.shifted_backgrounds[shifted_tile_col];
            if args.tile_ranges[tile_col] < self.config.min_range
                || args.shifted_ranges[shifted_tile_col] < self.config.min_range
                || tile_background < u32::from(self.config.threshold)
                || shifted_background < u32::from(self.config.threshold)
            {
                cell_index += 1;
                continue;
            }

            let cutoff = tile_background
                .saturating_sub(u32::from(self.config.threshold))
                .min(shifted_background.saturating_sub(u32::from(self.config.threshold)))
                .min(u32::from(u8::MAX)) as u8;
            if args.tile_mins[tile_col] > cutoff || args.shifted_mins[shifted_tile_col] > cutoff {
                cell_index += 1;
                continue;
            }
            let cell_min = current_stats.mins[cell_index];
            if cell_min > cutoff {
                cell_index += 1;
                continue;
            }
            let cell_max = current_stats.maxs[cell_index];
            let full_cell = cell_max <= cutoff;
            let cell_range = cell_max.saturating_sub(cell_min);
            if full_cell {
                if let Some(filter) = isolated_full_filter
                    && cell_range < filter.min_range
                    && !has_mixed_cell_neighbor_support_rolling(
                        filter,
                        args.cell_rows,
                        cells_x,
                        cells_y,
                        args.cell_row,
                        cell_index,
                    )
                {
                    cell_index += 1;
                    continue;
                }
                if let Some(filter) = low_contrast_full_filter
                    && cell_range < filter.min_range
                    && !has_active_dark_cell_neighbor_support_rolling(
                        filter,
                        args.cell_rows,
                        cells_x,
                        cells_y,
                        args.cell_row,
                        cell_index,
                        cutoff,
                    )
                {
                    cell_index += 1;
                    continue;
                }
            } else {
                if cell_range < self.config.min_mixed_cell_range {
                    cell_index += 1;
                    continue;
                }
                if let Some(filter) = isolated_filter
                    && cell_range < filter.min_range
                    && !has_mixed_cell_neighbor_support_rolling(
                        filter,
                        args.cell_rows,
                        cells_x,
                        cells_y,
                        args.cell_row,
                        cell_index,
                    )
                {
                    cell_index += 1;
                    continue;
                }
            }

            let x0 = cell_index * shift;
            if cached_threshold_solid_active_cells_enabled() {
                if let Some(last) = scratch.active_cells.last_mut()
                    && last.full_cell
                    && usize::from(last.cutoff) == cell_index
                {
                    last.cutoff = (cell_index + 1) as u8;
                    last.x1 = (x0 + shift).min(args.width) as u16;
                    cell_index += 1;
                    continue;
                }
                scratch.active_cells.push(ThresholdActiveCell {
                    index: cell_index as u16,
                    x0: x0 as u16,
                    x1: (x0 + shift).min(args.width) as u16,
                    cutoff: (cell_index + 1) as u8,
                    full_cell: true,
                    group_len: 1,
                });
                if TRACK_REPORT {
                    if full_cell {
                        report.full_cell_count = report.full_cell_count.saturating_add(1);
                    } else {
                        report.partial_cell_count = report.partial_cell_count.saturating_add(1);
                    }
                }
                cell_index += 1;
                continue;
            }
            if self.config.pack_full_spans && full_cell {
                if let Some(last) = scratch.active_cells.last_mut()
                    && last.full_cell
                    && usize::from(last.cutoff) == cell_index
                {
                    last.cutoff = (cell_index + 1) as u8;
                    last.x1 = (x0 + shift).min(args.width) as u16;
                    cell_index += 1;
                    continue;
                }
                scratch.active_cells.push(ThresholdActiveCell {
                    index: cell_index as u16,
                    x0: x0 as u16,
                    x1: (x0 + shift).min(args.width) as u16,
                    cutoff: (cell_index + 1) as u8,
                    full_cell: true,
                    group_len: 1,
                });
                if TRACK_REPORT {
                    report.full_cell_count = report.full_cell_count.saturating_add(1);
                }
                cell_index += 1;
                continue;
            }

            scratch.active_cells.push(ThresholdActiveCell {
                index: cell_index as u16,
                x0: x0 as u16,
                x1: (x0 + shift).min(args.width) as u16,
                cutoff,
                full_cell,
                group_len: 1,
            });
            if TRACK_REPORT {
                if full_cell {
                    report.full_cell_count = report.full_cell_count.saturating_add(1);
                } else {
                    report.partial_cell_count = report.partial_cell_count.saturating_add(1);
                }
            }
            cell_index += 1;
        }
        if TRACK_REPORT {
            report.active_cell_count = scratch.active_cells.len();
        }
        Ok(report)
    }

    pub fn select_append(
        &self,
        args: ThresholdActiveCellSelectArgs<'_>,
        active_cells: &mut Vec<ThresholdActiveCell>,
    ) -> EidosResult<(core::ops::Range<usize>, ThresholdActiveCellSelectReport)> {
        let start = active_cells.len();
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell selector tile size is smaller than two",
            });
        }
        let shift = self.config.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        if args.width > u16::MAX as usize || cells_x > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell selector dimensions exceed packed cell coordinates",
            });
        }
        if args.cell_row >= cells_y {
            return Ok((start..start, ThresholdActiveCellSelectReport::default()));
        }

        let tile_cols = args.width.div_ceil(self.config.tile_size);
        let tile_rows = args.height.div_ceil(self.config.tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(self.config.tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(self.config.tile_size);
        let tile_cells = tile_cols.saturating_mul(tile_rows);
        let shifted_cells = shifted_tile_cols.saturating_mul(shifted_tile_rows);
        let cell_count = cells_x.saturating_mul(cells_y);
        if args.tile_backgrounds.len() < tile_cells
            || args.tile_ranges.len() < tile_cells
            || args.tile_mins.len() < tile_cells
            || args.shifted_backgrounds.len() < shifted_cells
            || args.shifted_ranges.len() < shifted_cells
            || args.shifted_mins.len() < shifted_cells
            || args.cell_mins.len() < cell_count
            || args.cell_maxs.len() < cell_count
            || args
                .active_cells
                .is_some_and(|active| active.len() < cell_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell selector inputs are smaller than grid dimensions",
            });
        }

        let isolated_filter = isolated_mixed_cell_filter_config();
        let isolated_full_filter = isolated_full_cell_filter_config();
        let low_contrast_full_filter = low_contrast_full_active_support_filter_config();
        if self.config.tile_size == 16
            && self.config.threshold == 6
            && self.config.min_range == 11
            && self.config.min_mixed_cell_range == 10
            && !self.config.pack_full_spans
            && isolated_filter.is_none()
            && isolated_full_filter.is_none()
            && low_contrast_full_filter.is_none()
            && !cached_threshold_solid_active_cells_enabled()
        {
            return select_threshold_active_cells_default16_append(args, active_cells);
        }
        let tile_row = (args.cell_row / 2).min(tile_rows.saturating_sub(1));
        let shifted_tile_row = args
            .cell_row
            .div_ceil(2)
            .min(shifted_tile_rows.saturating_sub(1));
        let cell_row_base = args.cell_row * cells_x;
        let active_cell_source = args.active_cells;
        let skip_inactive_blocks =
            active_cell_source.is_some() && threshold_active_cell_skip_inactive_blocks_enabled();
        let mut report = ThresholdActiveCellSelectReport::default();
        let mut cell_index = 0usize;
        while cell_index < cells_x {
            if let Some(active) = active_cell_source {
                if skip_inactive_blocks && active[cell_row_base + cell_index] == 0 {
                    let row_active = &active[cell_row_base..cell_row_base + cells_x];
                    let next_cell_index = skip_zero_u8_blocks(row_active, cell_index);
                    if next_cell_index > cell_index {
                        cell_index = next_cell_index;
                        continue;
                    }
                }
                if active[cell_row_base + cell_index] == 0 {
                    cell_index += 1;
                    continue;
                }
            }
            let tile_col = (cell_index / 2).min(tile_cols.saturating_sub(1));
            let shifted_tile_col = cell_index
                .div_ceil(2)
                .min(shifted_tile_cols.saturating_sub(1));
            let tile_index = tile_row * tile_cols + tile_col;
            let shifted_index = shifted_tile_row * shifted_tile_cols + shifted_tile_col;
            let tile_background = args.tile_backgrounds[tile_index];
            let shifted_background = args.shifted_backgrounds[shifted_index];
            if args.tile_ranges[tile_index] < self.config.min_range
                || args.shifted_ranges[shifted_index] < self.config.min_range
                || tile_background < u32::from(self.config.threshold)
                || shifted_background < u32::from(self.config.threshold)
            {
                cell_index += 1;
                continue;
            }

            let cutoff = tile_background
                .saturating_sub(u32::from(self.config.threshold))
                .min(shifted_background.saturating_sub(u32::from(self.config.threshold)))
                .min(u32::from(u8::MAX)) as u8;
            if args.tile_mins[tile_index] > cutoff || args.shifted_mins[shifted_index] > cutoff {
                cell_index += 1;
                continue;
            }
            let cell_stat_index = cell_row_base + cell_index;
            let cell_min = args.cell_mins[cell_stat_index];
            if cell_min > cutoff {
                cell_index += 1;
                continue;
            }
            let cell_max = args.cell_maxs[cell_stat_index];
            let full_cell = cell_max <= cutoff;
            let cell_range = cell_max.saturating_sub(cell_min);
            if full_cell {
                if let Some(filter) = isolated_full_filter
                    && cell_range < filter.min_range
                    && !has_mixed_cell_neighbor_support(
                        filter,
                        args.cell_mins,
                        args.cell_maxs,
                        cells_x,
                        cells_y,
                        args.cell_row,
                        cell_index,
                    )
                {
                    cell_index += 1;
                    continue;
                }
                if let Some(filter) = low_contrast_full_filter
                    && cell_range < filter.min_range
                    && !has_active_dark_cell_neighbor_support(
                        filter,
                        args.cell_mins,
                        args.cell_maxs,
                        cells_x,
                        cells_y,
                        args.cell_row,
                        cell_index,
                        cutoff,
                    )
                {
                    cell_index += 1;
                    continue;
                }
            } else {
                if cell_range < self.config.min_mixed_cell_range {
                    cell_index += 1;
                    continue;
                }
                if let Some(filter) = isolated_filter
                    && cell_range < filter.min_range
                    && !has_mixed_cell_neighbor_support(
                        filter,
                        args.cell_mins,
                        args.cell_maxs,
                        cells_x,
                        cells_y,
                        args.cell_row,
                        cell_index,
                    )
                {
                    cell_index += 1;
                    continue;
                }
            }
            let x0 = cell_index * shift;
            if cached_threshold_solid_active_cells_enabled() {
                if active_cells.len() > start
                    && let Some(last) = active_cells.last_mut()
                    && last.full_cell
                    && usize::from(last.cutoff) == cell_index
                {
                    last.cutoff = (cell_index + 1) as u8;
                    last.x1 = (x0 + shift).min(args.width) as u16;
                    cell_index += 1;
                    continue;
                }
                active_cells.push(ThresholdActiveCell {
                    index: cell_index as u16,
                    x0: x0 as u16,
                    x1: (x0 + shift).min(args.width) as u16,
                    cutoff: (cell_index + 1) as u8,
                    full_cell: true,
                    group_len: 1,
                });
                if full_cell {
                    report.full_cell_count = report.full_cell_count.saturating_add(1);
                } else {
                    report.partial_cell_count = report.partial_cell_count.saturating_add(1);
                }
                cell_index += 1;
                continue;
            }
            if self.config.pack_full_spans && full_cell {
                if active_cells.len() > start
                    && let Some(last) = active_cells.last_mut()
                    && last.full_cell
                    && usize::from(last.cutoff) == cell_index
                {
                    last.cutoff = (cell_index + 1) as u8;
                    last.x1 = (x0 + shift).min(args.width) as u16;
                    cell_index += 1;
                    continue;
                }
                active_cells.push(ThresholdActiveCell {
                    index: cell_index as u16,
                    x0: x0 as u16,
                    x1: (x0 + shift).min(args.width) as u16,
                    cutoff: (cell_index + 1) as u8,
                    full_cell: true,
                    group_len: 1,
                });
                report.full_cell_count = report.full_cell_count.saturating_add(1);
                cell_index += 1;
                continue;
            }

            active_cells.push(ThresholdActiveCell {
                index: cell_index as u16,
                x0: x0 as u16,
                x1: (x0 + shift).min(args.width) as u16,
                cutoff,
                full_cell,
                group_len: 1,
            });
            if full_cell {
                report.full_cell_count = report.full_cell_count.saturating_add(1);
            } else {
                report.partial_cell_count = report.partial_cell_count.saturating_add(1);
            }
            cell_index += 1;
        }
        let end = active_cells.len();
        report.active_cell_count = end.saturating_sub(start);
        Ok((start..end, report))
    }
}

fn select_threshold_active_cells_default16_append(
    args: ThresholdActiveCellSelectArgs<'_>,
    active_cells: &mut Vec<ThresholdActiveCell>,
) -> EidosResult<(core::ops::Range<usize>, ThresholdActiveCellSelectReport)> {
    let start = active_cells.len();
    const TILE_SIZE: usize = 16;
    const SHIFT: usize = 8;
    const THRESHOLD: u32 = 6;
    const MIN_RANGE: u8 = 11;
    const MIN_MIXED_CELL_RANGE: u8 = 10;

    let cells_x = args.width.div_ceil(SHIFT);
    let cells_y = args.height.div_ceil(SHIFT);
    if args.cell_row >= cells_y {
        return Ok((start..start, ThresholdActiveCellSelectReport::default()));
    }

    let tile_cols = args.width.div_ceil(TILE_SIZE);
    let tile_rows = args.height.div_ceil(TILE_SIZE);
    let shifted_tile_cols = (args.width + SHIFT).div_ceil(TILE_SIZE);
    let shifted_tile_rows = (args.height + SHIFT).div_ceil(TILE_SIZE);
    let tile_row = (args.cell_row / 2).min(tile_rows.saturating_sub(1));
    let shifted_tile_row = args
        .cell_row
        .div_ceil(2)
        .min(shifted_tile_rows.saturating_sub(1));
    let cell_row_base = args.cell_row * cells_x;
    let active_cell_source = args.active_cells;
    let mut report = ThresholdActiveCellSelectReport::default();

    active_cells.reserve(cells_x.min(64));
    for cell_index in 0..cells_x {
        if let Some(active) = active_cell_source
            && active[cell_row_base + cell_index] == 0
        {
            continue;
        }
        let tile_col = (cell_index / 2).min(tile_cols.saturating_sub(1));
        let shifted_tile_col = cell_index
            .div_ceil(2)
            .min(shifted_tile_cols.saturating_sub(1));
        let tile_index = tile_row * tile_cols + tile_col;
        let shifted_index = shifted_tile_row * shifted_tile_cols + shifted_tile_col;

        if args.tile_ranges[tile_index] < MIN_RANGE
            || args.shifted_ranges[shifted_index] < MIN_RANGE
        {
            continue;
        }
        let tile_background = args.tile_backgrounds[tile_index];
        let shifted_background = args.shifted_backgrounds[shifted_index];
        if tile_background < THRESHOLD || shifted_background < THRESHOLD {
            continue;
        }

        let cutoff = tile_background
            .saturating_sub(THRESHOLD)
            .min(shifted_background.saturating_sub(THRESHOLD))
            .min(u32::from(u8::MAX)) as u8;
        if args.tile_mins[tile_index] > cutoff || args.shifted_mins[shifted_index] > cutoff {
            continue;
        }

        let cell_stat_index = cell_row_base + cell_index;
        let cell_min = args.cell_mins[cell_stat_index];
        if cell_min > cutoff {
            continue;
        }
        let cell_max = args.cell_maxs[cell_stat_index];
        let full_cell = cell_max <= cutoff;
        let cell_range = cell_max.saturating_sub(cell_min);
        if !full_cell && cell_range < MIN_MIXED_CELL_RANGE {
            continue;
        }

        let x0 = cell_index * SHIFT;
        active_cells.push(ThresholdActiveCell {
            index: cell_index as u16,
            x0: x0 as u16,
            x1: (x0 + SHIFT).min(args.width) as u16,
            cutoff,
            full_cell,
            group_len: 1,
        });
        if full_cell {
            report.full_cell_count = report.full_cell_count.saturating_add(1);
        } else {
            report.partial_cell_count = report.partial_cell_count.saturating_add(1);
        }
    }

    let end = active_cells.len();
    report.active_cell_count = end.saturating_sub(start);
    Ok((start..end, report))
}

impl Default for ThresholdActiveCellSelector {
    fn default() -> Self {
        Self::new(ThresholdActiveCellSelectConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            min_mixed_cell_range: 0,
            pack_full_spans: false,
        })
    }
}

fn isolated_mixed_cell_filter_config() -> Option<IsolatedMixedCellFilterConfig> {
    static VALUE: eidos_core::sync::OnceLock<Option<IsolatedMixedCellFilterConfig>> =
        eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        let min_range = env_u8_local("EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE", 0);
        if min_range == 0 {
            return None;
        }
        Some(IsolatedMixedCellFilterConfig {
            min_range,
            support_range: env_u8_local("EIDOS_ISOLATED_MIXED_CELL_SUPPORT_RANGE", min_range),
            support_count: env_usize_local("EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT", 1).max(1),
            radius: env_usize_local("EIDOS_ISOLATED_MIXED_CELL_RADIUS", 1).clamp(1, 2),
        })
    })
}

fn isolated_full_cell_filter_config() -> Option<IsolatedMixedCellFilterConfig> {
    static VALUE: eidos_core::sync::OnceLock<Option<IsolatedMixedCellFilterConfig>> =
        eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        let min_range = env_u8_local("EIDOS_ISOLATED_FULL_CELL_MIN_RANGE", 0);
        if min_range == 0 {
            return None;
        }
        Some(IsolatedMixedCellFilterConfig {
            min_range,
            support_range: env_u8_local("EIDOS_ISOLATED_FULL_CELL_SUPPORT_RANGE", min_range),
            support_count: env_usize_local("EIDOS_ISOLATED_FULL_CELL_SUPPORT_COUNT", 1).max(1),
            radius: env_usize_local("EIDOS_ISOLATED_FULL_CELL_RADIUS", 1).clamp(1, 2),
        })
    })
}

fn low_contrast_full_active_support_filter_config() -> Option<IsolatedMixedCellFilterConfig> {
    static VALUE: eidos_core::sync::OnceLock<Option<IsolatedMixedCellFilterConfig>> =
        eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        let min_range = env_u8_local("EIDOS_LOW_CONTRAST_FULL_CELL_MIN_RANGE", 0);
        if min_range == 0 {
            return None;
        }
        Some(IsolatedMixedCellFilterConfig {
            min_range,
            support_range: env_u8_local("EIDOS_LOW_CONTRAST_FULL_CELL_SUPPORT_RANGE", min_range),
            support_count: env_usize_local("EIDOS_LOW_CONTRAST_FULL_CELL_SUPPORT_COUNT", 1).max(1),
            radius: env_usize_local("EIDOS_LOW_CONTRAST_FULL_CELL_RADIUS", 1).clamp(1, 2),
        })
    })
}

fn env_u8_local(name: &str, default: u8) -> u8 {
    crate::env_knob::parse::<u8>(name).unwrap_or(default)
}

fn has_mixed_cell_neighbor_support(
    config: IsolatedMixedCellFilterConfig,
    cell_mins: &[u8],
    cell_maxs: &[u8],
    cells_x: usize,
    cells_y: usize,
    cell_row: usize,
    cell_col: usize,
) -> bool {
    let row0 = cell_row.saturating_sub(config.radius);
    let row1 = cell_row
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_y);
    let col0 = cell_col.saturating_sub(config.radius);
    let col1 = cell_col
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_x);
    let mut support_count = 0usize;
    for row in row0..row1 {
        let row_base = row.saturating_mul(cells_x);
        for col in col0..col1 {
            if row == cell_row && col == cell_col {
                continue;
            }
            let index = row_base + col;
            let Some((&cell_min, &cell_max)) = cell_mins.get(index).zip(cell_maxs.get(index))
            else {
                continue;
            };
            if cell_max.saturating_sub(cell_min) >= config.support_range {
                support_count += 1;
                if support_count >= config.support_count {
                    return true;
                }
            }
        }
    }
    false
}

fn has_active_dark_cell_neighbor_support(
    config: IsolatedMixedCellFilterConfig,
    cell_mins: &[u8],
    cell_maxs: &[u8],
    cells_x: usize,
    cells_y: usize,
    cell_row: usize,
    cell_col: usize,
    cutoff: u8,
) -> bool {
    let row0 = cell_row.saturating_sub(config.radius);
    let row1 = cell_row
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_y);
    let col0 = cell_col.saturating_sub(config.radius);
    let col1 = cell_col
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_x);
    let mut support_count = 0usize;
    for row in row0..row1 {
        let row_base = row.saturating_mul(cells_x);
        for col in col0..col1 {
            if row == cell_row && col == cell_col {
                continue;
            }
            let index = row_base + col;
            let Some((&cell_min, &cell_max)) = cell_mins.get(index).zip(cell_maxs.get(index))
            else {
                continue;
            };
            if cell_min <= cutoff && cell_max.saturating_sub(cell_min) >= config.support_range {
                support_count += 1;
                if support_count >= config.support_count {
                    return true;
                }
            }
        }
    }
    false
}

fn rolling_cell_stats_row(
    rows: &[TaggedCellStatsRow],
    cell_row: usize,
    cells_x: usize,
) -> Option<&TaggedCellStatsRow> {
    debug_assert_eq!(rows.len(), ROLLING_CELL_ROW_COUNT);
    let row = rows.get(cell_row % ROLLING_CELL_ROW_COUNT)?;
    (row.tag == cell_row && row.mins.len() >= cells_x && row.maxs.len() >= cells_x).then_some(row)
}

fn has_mixed_cell_neighbor_support_rolling(
    config: IsolatedMixedCellFilterConfig,
    cell_rows: &[TaggedCellStatsRow],
    cells_x: usize,
    cells_y: usize,
    cell_row: usize,
    cell_col: usize,
) -> bool {
    let row0 = cell_row.saturating_sub(config.radius);
    let row1 = cell_row
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_y);
    let col0 = cell_col.saturating_sub(config.radius);
    let col1 = cell_col
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_x);
    let mut support_count = 0usize;
    for row in row0..row1 {
        let Some(stats) = rolling_cell_stats_row(cell_rows, row, cells_x) else {
            continue;
        };
        for col in col0..col1 {
            if row == cell_row && col == cell_col {
                continue;
            }
            if stats.maxs[col].saturating_sub(stats.mins[col]) >= config.support_range {
                support_count += 1;
                if support_count >= config.support_count {
                    return true;
                }
            }
        }
    }
    false
}

fn has_active_dark_cell_neighbor_support_rolling(
    config: IsolatedMixedCellFilterConfig,
    cell_rows: &[TaggedCellStatsRow],
    cells_x: usize,
    cells_y: usize,
    cell_row: usize,
    cell_col: usize,
    cutoff: u8,
) -> bool {
    let row0 = cell_row.saturating_sub(config.radius);
    let row1 = cell_row
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_y);
    let col0 = cell_col.saturating_sub(config.radius);
    let col1 = cell_col
        .saturating_add(config.radius)
        .saturating_add(1)
        .min(cells_x);
    let mut support_count = 0usize;
    for row in row0..row1 {
        let Some(stats) = rolling_cell_stats_row(cell_rows, row, cells_x) else {
            continue;
        };
        for col in col0..col1 {
            if row == cell_row && col == cell_col {
                continue;
            }
            let cell_min = stats.mins[col];
            let cell_max = stats.maxs[col];
            if cell_min <= cutoff && cell_max.saturating_sub(cell_min) >= config.support_range {
                support_count += 1;
                if support_count >= config.support_count {
                    return true;
                }
            }
        }
    }
    false
}

impl ThresholdActiveCellGrouper {
    pub fn new(config: ThresholdActiveCellGroupConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellGroupConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ThresholdActiveCellGroupArgs<'_>,
        _scratch: &mut ThresholdActiveCellGroupScratch,
    ) -> EidosResult<ThresholdActiveCellGroupReport> {
        let mut active_index = 0usize;
        let mut group_count = 0usize;
        let mut grouped_cell_count = 0usize;
        while active_index < args.active_cells.len() {
            let cell = args.active_cells[active_index];
            let mut group_len = 1usize;
            if !cell.full_cell {
                if self.config.quad_partial_cells {
                    while group_len < self.config.quad_partial_max
                        && active_index + group_len < args.active_cells.len()
                    {
                        let next = args.active_cells[active_index + group_len];
                        if next.full_cell
                            || usize::from(next.index)
                                != usize::from(cell.index).saturating_add(group_len)
                        {
                            break;
                        }
                        group_len += 1;
                    }
                    if group_len < self.config.quad_partial_min {
                        group_len = 1;
                    }
                }
                if group_len == 1
                    && self.config.pair_partial_cells
                    && active_index + 1 < args.active_cells.len()
                {
                    let next = args.active_cells[active_index + 1];
                    if !next.full_cell
                        && next.index == cell.index.saturating_add(1)
                        && (self.config.pair_any_partial_cells || next.cutoff == cell.cutoff)
                    {
                        group_len = 2;
                    }
                }
            }

            args.active_cells[active_index].group_len = group_len as u8;
            for offset in 1..group_len {
                args.active_cells[active_index + offset].group_len = 0;
            }
            group_count += 1;
            grouped_cell_count += group_len;
            active_index += group_len;
        }

        Ok(ThresholdActiveCellGroupReport {
            group_count,
            grouped_cell_count,
        })
    }
}

impl Default for ThresholdActiveCellGrouper {
    fn default() -> Self {
        Self::new(ThresholdActiveCellGroupConfig::default())
    }
}

impl ThresholdActiveCellRowRunEmitter {
    pub fn new(config: ThresholdActiveCellRowRunEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellRowRunEmitConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ThresholdActiveCellRowRunEmitArgs<'_>,
        scratch: &mut ThresholdActiveCellRowRunEmitScratch,
    ) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
        scratch.runs.clear();
        emit_threshold_active_cell_row_runs(
            self.config,
            args,
            &mut scratch.row_marker,
            &mut scratch.runs,
        )
    }

    pub fn apply_into(
        &self,
        args: ThresholdActiveCellRowRunEmitArgs<'_>,
        runs: &mut Vec<ComponentRunSpan>,
        scratch: &mut ThresholdActiveCellRowRunEmitScratch,
    ) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
        emit_threshold_active_cell_row_runs(self.config, args, &mut scratch.row_marker, runs)
    }
}

fn emit_threshold_active_cell_row_runs(
    config: ThresholdActiveCellRowRunEmitConfig,
    args: ThresholdActiveCellRowRunEmitArgs<'_>,
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    runs: &mut Vec<ComponentRunSpan>,
) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
    if args.width > u32::MAX as usize || args.y > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell row run emitter dimensions exceed run coordinates",
        });
    }
    let row_base = args.y.saturating_mul(args.width);
    let row_end = row_base.saturating_add(args.width);
    if args.gray.len() < row_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell row run emitter gray source is smaller than row",
        });
    }

    let run_start = runs.len();
    let row = &args.gray[row_base..row_end];
    let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
        merge_gap: config.merge_gap,
    });
    let bitmask_reader = RowThresholdBitmask16Reader::default();
    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
    let wide_reader = RowThresholdBitmaskWideReader::default();
    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
    let mut report = ThresholdActiveCellRowRunEmitReport::default();
    if config.profile_emit {
        report.emit_profile.band_rows = 1;
        report.emit_profile.active_cells = args.active_cells.len();
        report.emit_profile.max_active_cells = args.active_cells.len();
    }
    let mut pending = None::<(usize, usize)>;
    let auto_group_max = active_cell_auto_group_max();
    let row_group_same_cutoff = row_threshold_group_same_cutoff_enabled();
    let mut cell_pos = 0usize;
    while cell_pos < args.active_cells.len() {
        let cell = args.active_cells[cell_pos];
        let x0 = usize::from(cell.x0).min(args.width);
        let x1 = usize::from(cell.x1).min(args.width);
        if x0 >= x1 {
            cell_pos += 1;
            continue;
        }
        if cell.full_cell {
            report.full_cell_count = report.full_cell_count.saturating_add(1);
            push_pending_component_run(runs, args.y, x0, x1, config.merge_gap, &mut pending);
            cell_pos += 1;
            continue;
        }
        if row_group_same_cutoff && x1.saturating_sub(x0) == 16 {
            let mut group_count = 1usize;
            while group_count < 4 && cell_pos + group_count < args.active_cells.len() {
                let next = args.active_cells[cell_pos + group_count];
                let next_x0 = usize::from(next.x0).min(args.width);
                let next_x1 = usize::from(next.x1).min(args.width);
                if next.full_cell
                    || next.cutoff != cell.cutoff
                    || next_x0 != x0.saturating_add(group_count * 16)
                    || next_x1.saturating_sub(next_x0) != 16
                {
                    break;
                }
                group_count += 1;
            }
            if group_count > 1 {
                let bits = wide_reader.read_same_cutoff_bits_u64(
                    RowThresholdBitmask64SameCutoffArgs {
                        gray: args.gray,
                        row_base,
                        x0,
                        cutoff: cell.cutoff,
                        count: group_count,
                    },
                    &mut wide_scratch,
                );
                report.partial_cell_count = report.partial_cell_count.saturating_add(group_count);
                if bits != 0 {
                    report.pixel_count =
                        report
                            .pixel_count
                            .saturating_add(push_bitmask_component_runs(
                                runs,
                                args.y,
                                x0,
                                bits,
                                group_count * 16,
                                config.merge_gap,
                                config.skip_pixel_count,
                                config.fill_run_gaps,
                                &mut pending,
                            ));
                }
                cell_pos += group_count;
                continue;
            }
        }
        let group_len = usize::from(cell.group_len);
        if group_len > 1
            && let Some((bits, bit_count)) =
                read_grouped_active_cell_bits(row, &args.active_cells[cell_pos..], group_len)
        {
            report.partial_cell_count = report.partial_cell_count.saturating_add(group_len);
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask_component_runs(
                            runs,
                            args.y,
                            x0,
                            bits,
                            bit_count,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += group_len;
            continue;
        }
        if auto_group_max >= 2
            && let auto_group_len =
                auto_group_active_cell_count(&args.active_cells[cell_pos..], auto_group_max)
            && auto_group_len > 1
            && let Some((bits, bit_count)) =
                read_grouped_active_cell_bits(row, &args.active_cells[cell_pos..], auto_group_len)
        {
            report.partial_cell_count = report.partial_cell_count.saturating_add(auto_group_len);
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask_component_runs(
                            runs,
                            args.y,
                            x0,
                            bits,
                            bit_count,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += auto_group_len;
            continue;
        }
        report.partial_cell_count = report.partial_cell_count.saturating_add(1);
        let span = x1.saturating_sub(x0);
        if span == 16 && x0.saturating_add(16) <= row.len() {
            let bits = bitmask_reader.read_bits(
                RowThresholdBitmask16Args {
                    row,
                    x0,
                    cutoff: cell.cutoff,
                },
                &mut bitmask_scratch,
            );
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask16_component_runs(
                            runs,
                            args.y,
                            x0,
                            bits,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += 1;
            continue;
        }
        if config.single8_bitmask && span == 8 && x0.saturating_add(8) <= row.len() {
            let bits = if x0.saturating_add(16) <= row.len() {
                bitmask_reader.read_bits(
                    RowThresholdBitmask16Args {
                        row,
                        x0,
                        cutoff: cell.cutoff,
                    },
                    &mut bitmask_scratch,
                ) as u64
                    & 0xff
            } else {
                read_bitmask8_scalar(row, x0, cell.cutoff) as u64
            };
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask_component_runs(
                            runs,
                            args.y,
                            x0,
                            bits,
                            8,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += 1;
            continue;
        }
        let mark_report = row_marker.mark(
            RowThresholdRunMarkArgs {
                row,
                y: args.y,
                x0,
                x1,
                cutoff: cell.cutoff,
                mask_row: None,
            },
            row_marker_scratch,
            |y, start_x, end_x| {
                push_pending_component_run(runs, y, start_x, end_x, config.merge_gap, &mut pending);
            },
        );
        if !config.skip_pixel_count {
            report.pixel_count = report.pixel_count.saturating_add(mark_report.pixel_count);
        }
        cell_pos += 1;
    }
    flush_pending_component_run(runs, args.y, &mut pending);
    report.run_count = runs.len().saturating_sub(run_start);
    if config.profile_emit {
        report.emit_profile.observe_row_runs(report.run_count);
    }
    Ok(report)
}

fn emit_threshold_active_cell_row_run_entries<R: ComponentRunSpanFromEntry + Copy>(
    config: ThresholdActiveCellRowRunEmitConfig,
    args: ThresholdActiveCellRowRunEmitArgs<'_>,
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    runs: &mut Vec<R>,
) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
    if args.width > u32::MAX as usize || args.y > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell row run entry emitter dimensions exceed run coordinates",
        });
    }
    let row_base = args.y.saturating_mul(args.width);
    let row_end = row_base.saturating_add(args.width);
    if args.gray.len() < row_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell row run entry emitter gray source is smaller than row",
        });
    }

    let run_start = runs.len();
    let row = &args.gray[row_base..row_end];
    let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
        merge_gap: config.merge_gap,
    });
    let bitmask_reader = RowThresholdBitmask16Reader::default();
    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
    let wide_reader = RowThresholdBitmaskWideReader::default();
    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
    let mut report = ThresholdActiveCellRowRunEmitReport::default();
    let mut pending = None::<(usize, usize)>;
    let auto_group_max = active_cell_auto_group_max();
    let row_group_same_cutoff = row_threshold_group_same_cutoff_enabled();
    let mut cell_pos = 0usize;
    while cell_pos < args.active_cells.len() {
        let cell = args.active_cells[cell_pos];
        let x0 = usize::from(cell.x0).min(args.width);
        let x1 = usize::from(cell.x1).min(args.width);
        if x0 >= x1 {
            cell_pos += 1;
            continue;
        }
        if cell.full_cell {
            report.full_cell_count = report.full_cell_count.saturating_add(1);
            if config.profile_emit {
                report.emit_profile.full_cells = report.emit_profile.full_cells.saturating_add(1);
                report.emit_profile.dispatch_full =
                    report.emit_profile.dispatch_full.saturating_add(1);
            }
            push_pending_component_run_entry(runs, args.y, x0, x1, config.merge_gap, &mut pending);
            cell_pos += 1;
            continue;
        }
        if row_group_same_cutoff && x1.saturating_sub(x0) == 16 {
            let mut group_count = 1usize;
            while group_count < 4 && cell_pos + group_count < args.active_cells.len() {
                let next = args.active_cells[cell_pos + group_count];
                let next_x0 = usize::from(next.x0).min(args.width);
                let next_x1 = usize::from(next.x1).min(args.width);
                if next.full_cell
                    || next.cutoff != cell.cutoff
                    || next_x0 != x0.saturating_add(group_count * 16)
                    || next_x1.saturating_sub(next_x0) != 16
                {
                    break;
                }
                group_count += 1;
            }
            if group_count > 1 {
                if config.profile_emit {
                    report.emit_profile.dispatch_pair_same =
                        report.emit_profile.dispatch_pair_same.saturating_add(1);
                }
                let bits = wide_reader.read_same_cutoff_bits_u64(
                    RowThresholdBitmask64SameCutoffArgs {
                        gray: args.gray,
                        row_base,
                        x0,
                        cutoff: cell.cutoff,
                        count: group_count,
                    },
                    &mut wide_scratch,
                );
                if config.profile_emit {
                    report
                        .emit_profile
                        .observe_grouped_bits(bits, group_count.saturating_mul(16));
                }
                report.partial_cell_count = report.partial_cell_count.saturating_add(group_count);
                if bits != 0 {
                    report.pixel_count =
                        report
                            .pixel_count
                            .saturating_add(push_bitmask_component_run_entries(
                                runs,
                                args.y,
                                x0,
                                bits,
                                group_count * 16,
                                config.merge_gap,
                                config.skip_pixel_count,
                                config.fill_run_gaps,
                                &mut pending,
                            ));
                }
                cell_pos += group_count;
                continue;
            }
        }
        let group_len = usize::from(cell.group_len);
        if group_len > 1
            && let Some((bits, bit_count)) =
                read_grouped_active_cell_bits(row, &args.active_cells[cell_pos..], group_len)
        {
            if config.profile_emit {
                report.emit_profile.observe_pregroup(group_len);
            }
            report.partial_cell_count = report.partial_cell_count.saturating_add(group_len);
            if config.profile_emit {
                report.emit_profile.observe_grouped_bits(bits, bit_count);
            }
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask_component_run_entries(
                            runs,
                            args.y,
                            x0,
                            bits,
                            bit_count,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += group_len;
            continue;
        }
        if auto_group_max >= 2
            && let auto_group_len =
                auto_group_active_cell_count(&args.active_cells[cell_pos..], auto_group_max)
            && auto_group_len > 1
            && let Some((bits, bit_count)) =
                read_grouped_active_cell_bits(row, &args.active_cells[cell_pos..], auto_group_len)
        {
            if config.profile_emit {
                report.emit_profile.observe_pregroup(auto_group_len);
            }
            report.partial_cell_count = report.partial_cell_count.saturating_add(auto_group_len);
            if config.profile_emit {
                report.emit_profile.observe_grouped_bits(bits, bit_count);
            }
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask_component_run_entries(
                            runs,
                            args.y,
                            x0,
                            bits,
                            bit_count,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += auto_group_len;
            continue;
        }
        report.partial_cell_count = report.partial_cell_count.saturating_add(1);
        if config.profile_emit {
            report.emit_profile.partial_cells = report.emit_profile.partial_cells.saturating_add(1);
            report.emit_profile.dispatch_single_partial = report
                .emit_profile
                .dispatch_single_partial
                .saturating_add(1);
        }
        let span = x1.saturating_sub(x0);
        if span == 16 && x0.saturating_add(16) <= row.len() {
            let bits = bitmask_reader.read_bits(
                RowThresholdBitmask16Args {
                    row,
                    x0,
                    cutoff: cell.cutoff,
                },
                &mut bitmask_scratch,
            );
            if config.profile_emit {
                report.emit_profile.observe_single16_bits(bits);
            }
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask16_component_run_entries(
                            runs,
                            args.y,
                            x0,
                            bits,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += 1;
            continue;
        }
        if config.single8_bitmask && span == 8 && x0.saturating_add(8) <= row.len() {
            let bits = if x0.saturating_add(16) <= row.len() {
                bitmask_reader.read_bits(
                    RowThresholdBitmask16Args {
                        row,
                        x0,
                        cutoff: cell.cutoff,
                    },
                    &mut bitmask_scratch,
                ) as u64
                    & 0xff
            } else {
                read_bitmask8_scalar(row, x0, cell.cutoff) as u64
            };
            if config.profile_emit {
                report.emit_profile.observe_bits(bits, 8);
            }
            if bits != 0 {
                report.pixel_count =
                    report
                        .pixel_count
                        .saturating_add(push_bitmask_component_run_entries(
                            runs,
                            args.y,
                            x0,
                            bits,
                            8,
                            config.merge_gap,
                            config.skip_pixel_count,
                            config.fill_run_gaps,
                            &mut pending,
                        ));
            }
            cell_pos += 1;
            continue;
        }
        let mark_report = row_marker.mark(
            RowThresholdRunMarkArgs {
                row,
                y: args.y,
                x0,
                x1,
                cutoff: cell.cutoff,
                mask_row: None,
            },
            row_marker_scratch,
            |y, start_x, end_x| {
                push_pending_component_run_entry(
                    runs,
                    y,
                    start_x,
                    end_x,
                    config.merge_gap,
                    &mut pending,
                );
            },
        );
        if !config.skip_pixel_count {
            report.pixel_count = report.pixel_count.saturating_add(mark_report.pixel_count);
        }
        cell_pos += 1;
    }
    flush_pending_component_run_entry(runs, args.y, &mut pending);
    report.run_count = runs.len().saturating_sub(run_start);
    if config.profile_emit {
        report.emit_profile.partial_cells = report
            .emit_profile
            .partial_cells
            .max(report.partial_cell_count);
        report.emit_profile.observe_row_runs(report.run_count);
    }
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn emit_threshold_active_cell_slab_run_entries<
    R: ComponentRunSpanFromEntry + ComponentRunSpanEntry,
>(
    config: ThresholdActiveCellRowRunEmitConfig,
    support_filter: Option<RunSupportFilterConfig>,
    gray: &[u8],
    width: usize,
    y_start: usize,
    y_end: usize,
    active_cells: &[ThresholdActiveCell],
    band_y_start: usize,
    row_offsets: &mut [usize],
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    slab_rows: &mut Vec<Vec<R>>,
    slab_pending: &mut Vec<Option<(usize, usize)>>,
    runs: &mut Vec<R>,
) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
    if width > u32::MAX as usize || y_end > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell slab emitter dimensions exceed run coordinates",
        });
    }
    if y_start > y_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell slab emitter y range is invalid",
        });
    }
    validate_slab_gray_rows(gray, width, y_end)?;
    let row_count = y_end.saturating_sub(y_start);
    let mut report = ThresholdActiveCellRowRunEmitReport::default();
    let slab_clear_start = row_threshold_profile_start(config.profile_emit);
    slab_rows.resize_with(row_count, Vec::new);
    let row_capacity_hint = active_cells
        .len()
        .saturating_div(threshold_active_cell_slab_row_cap_divisor())
        .max(16);
    let mut row_reserved_capacities = [0usize; 64];
    let track_row_capacity = config.profile_emit && row_count <= row_reserved_capacities.len();
    if track_row_capacity {
        report.emit_profile.slab_vec_row_capacity_hint_total = report
            .emit_profile
            .slab_vec_row_capacity_hint_total
            .saturating_add(row_capacity_hint.saturating_mul(row_count));
        report.emit_profile.slab_vec_row_capacity_hint_max = report
            .emit_profile
            .slab_vec_row_capacity_hint_max
            .max(row_capacity_hint);
    }
    for (row_index, row) in slab_rows.iter_mut().take(row_count).enumerate() {
        row.clear();
        let capacity_before = row.capacity();
        if row.capacity() < row_capacity_hint {
            if track_row_capacity {
                report.emit_profile.slab_vec_row_reserve_rows = report
                    .emit_profile
                    .slab_vec_row_reserve_rows
                    .saturating_add(1);
                report.emit_profile.slab_vec_row_reserve_extra = report
                    .emit_profile
                    .slab_vec_row_reserve_extra
                    .saturating_add(row_capacity_hint.saturating_sub(capacity_before));
            }
            row.reserve(row_capacity_hint - row.capacity());
        }
        if track_row_capacity {
            row_reserved_capacities[row_index] = row.capacity();
        }
    }
    slab_pending.clear();
    slab_pending.resize(row_count, None);
    row_threshold_profile_add(&mut report.slab_clear_us, slab_clear_start);

    let bitmask_reader = RowThresholdBitmask16Reader::default();
    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
    let wide_reader = RowThresholdBitmaskWideReader::default();
    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
    let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
        merge_gap: config.merge_gap,
    });
    let auto_group_max = active_cell_auto_group_max();
    let row_group_same_cutoff = row_threshold_group_same_cutoff_enabled();
    let span16_zero_precheck = row_threshold_v207_span16_zero_precheck_enabled();
    let profile_slab_fill_detail =
        config.profile_emit && row_threshold_slab_fill_detail_timers_enabled();
    if config.profile_emit {
        let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
        report.emit_profile.band_rows = row_count;
        report.emit_profile.active_cells = active_cells.len();
        report.emit_profile.max_active_cells = active_cells.len();
        row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
    }

    let slab_cell_fill_start = row_threshold_profile_start(config.profile_emit);
    let mut cell_pos = 0usize;
    while cell_pos < active_cells.len() {
        let cell = active_cells[cell_pos];
        if cell.group_len == 0 {
            cell_pos += 1;
            continue;
        }
        let x0 = usize::from(cell.x0).min(width);
        let x1 = usize::from(cell.x1).min(width);
        if x0 >= x1 {
            cell_pos += 1;
            continue;
        }
        if cell.full_cell {
            report.full_cell_count = report.full_cell_count.saturating_add(row_count);
            if config.profile_emit {
                let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
                report.emit_profile.full_cells = report.emit_profile.full_cells.saturating_add(1);
                report.emit_profile.dispatch_full =
                    report.emit_profile.dispatch_full.saturating_add(1);
                row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
            }
            let run_push_start = row_threshold_profile_start(profile_slab_fill_detail);
            for row_index in 0..row_count {
                let y = y_start + row_index;
                push_pending_component_run_entry(
                    &mut slab_rows[row_index],
                    y,
                    x0,
                    x1,
                    config.merge_gap,
                    &mut slab_pending[row_index],
                );
            }
            row_threshold_profile_add(&mut report.slab_run_push_us, run_push_start);
            cell_pos += 1;
            continue;
        }

        let mut grouped = None::<(
            usize,
            usize,
            bool,
            Option<u64>,
            Option<GroupedActiveCellBitsSpec>,
        )>;
        if row_group_same_cutoff && x1.saturating_sub(x0) == 16 {
            let mut group_count = 1usize;
            while group_count < 4 && cell_pos + group_count < active_cells.len() {
                let next = active_cells[cell_pos + group_count];
                let next_x0 = usize::from(next.x0).min(width);
                let next_x1 = usize::from(next.x1).min(width);
                if next.full_cell
                    || next.cutoff != cell.cutoff
                    || next_x0 != x0.saturating_add(group_count * 16)
                    || next_x1.saturating_sub(next_x0) != 16
                {
                    break;
                }
                group_count += 1;
            }
            if group_count > 1 {
                grouped = Some((group_count, group_count * 16, true, None, None));
            }
        }
        if grouped.is_none() {
            let group_len = usize::from(cell.group_len);
            let group_probe = if group_len > 1 {
                if config.profile_emit {
                    report.emit_profile.group_probe_attempts =
                        report.emit_profile.group_probe_attempts.saturating_add(1);
                }
                let bit_read_start = row_threshold_profile_start(profile_slab_fill_detail);
                let group_probe = read_grouped_active_cell_bits_spec_for_first_row(
                    gray,
                    width,
                    y_start,
                    &active_cells[cell_pos..],
                    group_len,
                );
                row_threshold_profile_add(&mut report.slab_bit_read_us, bit_read_start);
                group_probe
            } else {
                None
            };
            if let Some((first_bits, spec)) = group_probe {
                if config.profile_emit {
                    report.emit_profile.group_probe_successes =
                        report.emit_profile.group_probe_successes.saturating_add(1);
                }
                grouped = Some((
                    spec.count,
                    spec.bit_count,
                    false,
                    Some(first_bits),
                    Some(spec),
                ));
            }
        }
        if grouped.is_none()
            && auto_group_max >= 2
            && let auto_group_len =
                auto_group_active_cell_count(&active_cells[cell_pos..], auto_group_max)
            && auto_group_len > 1
        {
            if config.profile_emit {
                report.emit_profile.group_probe_attempts =
                    report.emit_profile.group_probe_attempts.saturating_add(1);
            }
            let bit_read_start = row_threshold_profile_start(profile_slab_fill_detail);
            let group_probe = read_grouped_active_cell_bits_spec_for_first_row(
                gray,
                width,
                y_start,
                &active_cells[cell_pos..],
                auto_group_len,
            );
            row_threshold_profile_add(&mut report.slab_bit_read_us, bit_read_start);
            if let Some((first_bits, spec)) = group_probe {
                if config.profile_emit {
                    report.emit_profile.group_probe_successes =
                        report.emit_profile.group_probe_successes.saturating_add(1);
                }
                grouped = Some((
                    spec.count,
                    spec.bit_count,
                    false,
                    Some(first_bits),
                    Some(spec),
                ));
            }
        }

        if let Some((group_count, bit_count, same_cutoff, first_group_bits, group_spec)) = grouped {
            report.partial_cell_count = report
                .partial_cell_count
                .saturating_add(group_count.saturating_mul(row_count));
            if config.profile_emit {
                let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
                report.emit_profile.partial_cells = report
                    .emit_profile
                    .partial_cells
                    .saturating_add(group_count);
                if same_cutoff {
                    report.emit_profile.dispatch_pair_same =
                        report.emit_profile.dispatch_pair_same.saturating_add(1);
                } else {
                    report.emit_profile.observe_pregroup(group_count);
                }
                row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
            }
            for row_index in 0..row_count {
                let y = y_start + row_index;
                let row_base = y * width;
                let bit_read_start = row_threshold_profile_start(profile_slab_fill_detail);
                let bits = if same_cutoff {
                    read_same_cutoff_bits_u64_prechecked(
                        &wide_reader,
                        gray,
                        row_base,
                        x0,
                        cell.cutoff,
                        group_count,
                        &mut wide_scratch,
                    )
                } else if row_index == 0 {
                    first_group_bits.unwrap_or_else(|| {
                        let row = slab_gray_row(gray, width, y);
                        read_grouped_active_cell_bits(row, &active_cells[cell_pos..], group_count)
                            .map(|(bits, _)| bits)
                            .unwrap_or(0)
                    })
                } else {
                    let row = slab_gray_row(gray, width, y);
                    group_spec
                        .map(|spec| {
                            read_grouped_active_cell_bits_with_spec(
                                row,
                                &active_cells[cell_pos..],
                                spec,
                            )
                            .0
                        })
                        .unwrap_or_else(|| {
                            read_grouped_active_cell_bits(
                                row,
                                &active_cells[cell_pos..],
                                group_count,
                            )
                            .map(|(bits, _)| bits)
                            .unwrap_or(0)
                        })
                };
                row_threshold_profile_add(&mut report.slab_bit_read_us, bit_read_start);
                if config.profile_emit {
                    let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
                    report.emit_profile.observe_grouped_bits(bits, bit_count);
                    row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
                }
                if bits != 0 {
                    let run_push_start = row_threshold_profile_start(profile_slab_fill_detail);
                    let pushed_pixels = push_bitmask_component_run_entries(
                        &mut slab_rows[row_index],
                        y,
                        x0,
                        bits,
                        bit_count,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut slab_pending[row_index],
                    );
                    row_threshold_profile_add(&mut report.slab_run_push_us, run_push_start);
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            cell_pos += group_count;
            continue;
        }

        let span = x1.saturating_sub(x0);
        report.partial_cell_count = report.partial_cell_count.saturating_add(row_count);
        if config.profile_emit {
            let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
            report.emit_profile.partial_cells = report.emit_profile.partial_cells.saturating_add(1);
            report.emit_profile.dispatch_single_partial = report
                .emit_profile
                .dispatch_single_partial
                .saturating_add(1);
            row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
        }
        for row_index in 0..row_count {
            let y = y_start + row_index;
            let row = slab_gray_row(gray, width, y);
            if span == 16 && x0.saturating_add(16) <= row.len() {
                let bit_read_start = row_threshold_profile_start(profile_slab_fill_detail);
                if span16_zero_precheck && !row_span16_has_threshold_pixel(row, x0, cell.cutoff) {
                    row_threshold_profile_add(&mut report.slab_bit_read_us, bit_read_start);
                    if config.profile_emit {
                        let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
                        report.emit_profile.observe_single16_bits(0);
                        row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
                    }
                    continue;
                }
                let bits = read_bitmask16_bits_prechecked(
                    &bitmask_reader,
                    row,
                    x0,
                    cell.cutoff,
                    &mut bitmask_scratch,
                );
                row_threshold_profile_add(&mut report.slab_bit_read_us, bit_read_start);
                if config.profile_emit {
                    let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
                    report.emit_profile.observe_single16_bits(bits);
                    row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
                }
                if bits != 0 {
                    let run_push_start = row_threshold_profile_start(profile_slab_fill_detail);
                    let pushed_pixels = push_bitmask16_component_run_entries(
                        &mut slab_rows[row_index],
                        y,
                        x0,
                        bits,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut slab_pending[row_index],
                    );
                    row_threshold_profile_add(&mut report.slab_run_push_us, run_push_start);
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            } else if config.single8_bitmask && span == 8 && x0.saturating_add(8) <= row.len() {
                if config.profile_emit {
                    report.emit_profile.single_bitmask8_rows =
                        report.emit_profile.single_bitmask8_rows.saturating_add(1);
                }
                let bit_read_start = row_threshold_profile_start(profile_slab_fill_detail);
                let bits = if x0.saturating_add(16) <= row.len() {
                    u64::from(read_bitmask16_bits_prechecked(
                        &bitmask_reader,
                        row,
                        x0,
                        cell.cutoff,
                        &mut bitmask_scratch,
                    )) & 0xff
                } else {
                    u64::from(read_bitmask8_scalar(row, x0, cell.cutoff))
                };
                row_threshold_profile_add(&mut report.slab_bit_read_us, bit_read_start);
                if config.profile_emit {
                    let profile_start = row_threshold_profile_start(profile_slab_fill_detail);
                    report.emit_profile.observe_bits(bits, 8);
                    row_threshold_profile_add(&mut report.slab_profile_us, profile_start);
                }
                if bits != 0 {
                    let run_push_start = row_threshold_profile_start(profile_slab_fill_detail);
                    let pushed_pixels = push_bitmask_component_run_entries(
                        &mut slab_rows[row_index],
                        y,
                        x0,
                        bits,
                        8,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut slab_pending[row_index],
                    );
                    row_threshold_profile_add(&mut report.slab_run_push_us, run_push_start);
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            } else {
                if config.profile_emit {
                    report.emit_profile.single_marker_rows =
                        report.emit_profile.single_marker_rows.saturating_add(1);
                }
                let mark_report = row_marker.mark(
                    RowThresholdRunMarkArgs {
                        row,
                        y,
                        x0,
                        x1,
                        cutoff: cell.cutoff,
                        mask_row: None,
                    },
                    row_marker_scratch,
                    |y, start_x, end_x| {
                        push_pending_component_run_entry(
                            &mut slab_rows[row_index],
                            y,
                            start_x,
                            end_x,
                            config.merge_gap,
                            &mut slab_pending[row_index],
                        );
                    },
                );
                if !config.skip_pixel_count {
                    report.pixel_count = report.pixel_count.saturating_add(mark_report.pixel_count);
                }
                if config.profile_emit {
                    report.emit_profile.single_marker_runs = report
                        .emit_profile
                        .single_marker_runs
                        .saturating_add(mark_report.run_count);
                    report.emit_profile.single_marker_pixels = report
                        .emit_profile
                        .single_marker_pixels
                        .saturating_add(mark_report.pixel_count);
                }
            }
        }
        cell_pos += 1;
    }
    row_threshold_profile_add(&mut report.slab_cell_fill_us, slab_cell_fill_start);
    if profile_slab_fill_detail {
        report.slab_cell_fill_unaccounted_us = (report.slab_cell_fill_us
            - report.slab_bit_read_us
            - report.slab_run_push_us
            - report.slab_profile_us)
            .max(0.0);
    }

    let slab_scan_start = row_threshold_profile_start(config.profile_emit);
    let mut pre_filter_run_count = 0usize;
    for row_index in 0..row_count {
        let y = y_start + row_index;
        flush_pending_component_run_entry(
            &mut slab_rows[row_index],
            y,
            &mut slab_pending[row_index],
        );
        if track_row_capacity {
            let reserved_capacity = row_reserved_capacities[row_index];
            let current_capacity = slab_rows[row_index].capacity();
            if current_capacity > reserved_capacity {
                report.emit_profile.slab_vec_row_capacity_growth_rows = report
                    .emit_profile
                    .slab_vec_row_capacity_growth_rows
                    .saturating_add(1);
                report.emit_profile.slab_vec_row_capacity_growth_extra = report
                    .emit_profile
                    .slab_vec_row_capacity_growth_extra
                    .saturating_add(current_capacity.saturating_sub(reserved_capacity));
            }
        }
        pre_filter_run_count = pre_filter_run_count.saturating_add(slab_rows[row_index].len());
        if config.profile_emit {
            report
                .emit_profile
                .observe_row_runs(slab_rows[row_index].len());
        }
    }
    let run_start = runs.len();
    if pre_filter_run_count > 0 {
        runs.reserve(pre_filter_run_count);
    }
    if let Some(filter_config) = support_filter {
        let first_offset = y_start.saturating_sub(band_y_start);
        if first_offset < row_offsets.len() {
            row_offsets[first_offset] = runs.len();
        }
        for row_index in 0..row_count {
            let y = y_start + row_index;
            let offset_index = y.saturating_sub(band_y_start);
            let empty: &[R] = &[];
            let prev = if row_index == 0 {
                empty
            } else {
                slab_rows[row_index - 1].as_slice()
            };
            let next = if row_index + 1 >= row_count {
                empty
            } else {
                slab_rows[row_index + 1].as_slice()
            };
            let support_report = append_supported_component_run_entries(
                filter_config,
                prev,
                slab_rows[row_index].as_slice(),
                next,
                runs,
            );
            report.support_filter_dropped_runs = report
                .support_filter_dropped_runs
                .saturating_add(support_report.dropped_runs);
            report.support_filter_dropped_pixels = report
                .support_filter_dropped_pixels
                .saturating_add(support_report.dropped_pixels);
            if offset_index + 1 < row_offsets.len() {
                row_offsets[offset_index + 1] = runs.len();
            }
        }
        report.run_count = pre_filter_run_count;
        if config.profile_emit {
            report.emit_profile.slab_vec_bands =
                report.emit_profile.slab_vec_bands.saturating_add(1);
            report.emit_profile.slab_vec_active_cells = report
                .emit_profile
                .slab_vec_active_cells
                .saturating_add(active_cells.len());
            report.emit_profile.slab_vec_row_runs = report
                .emit_profile
                .slab_vec_row_runs
                .saturating_add(report.run_count);
        }
        row_threshold_profile_add(&mut report.slab_scan_us, slab_scan_start);
        return Ok(report);
    }
    if threshold_active_cell_slab_bulk_drain_rows_enabled() {
        append_slab_rows_bulk(
            y_start,
            band_y_start,
            row_offsets,
            slab_rows.as_mut_slice(),
            runs,
        );
        report.run_count = runs.len().saturating_sub(run_start);
        if config.profile_emit {
            report.emit_profile.slab_vec_bands =
                report.emit_profile.slab_vec_bands.saturating_add(1);
            report.emit_profile.slab_vec_active_cells = report
                .emit_profile
                .slab_vec_active_cells
                .saturating_add(active_cells.len());
            report.emit_profile.slab_vec_row_runs = report
                .emit_profile
                .slab_vec_row_runs
                .saturating_add(report.run_count);
        }
        row_threshold_profile_add(&mut report.slab_scan_us, slab_scan_start);
        return Ok(report);
    }
    let first_offset = y_start.saturating_sub(band_y_start);
    if first_offset < row_offsets.len() {
        row_offsets[first_offset] = runs.len();
    }
    for row_index in 0..row_count {
        let y = y_start + row_index;
        let offset_index = y.saturating_sub(band_y_start);
        runs.append(&mut slab_rows[row_index]);
        if offset_index + 1 < row_offsets.len() {
            row_offsets[offset_index + 1] = runs.len();
        }
    }
    report.run_count = runs.len().saturating_sub(run_start);
    if config.profile_emit {
        report.emit_profile.slab_vec_bands = report.emit_profile.slab_vec_bands.saturating_add(1);
        report.emit_profile.slab_vec_active_cells = report
            .emit_profile
            .slab_vec_active_cells
            .saturating_add(active_cells.len());
        report.emit_profile.slab_vec_row_runs = report
            .emit_profile
            .slab_vec_row_runs
            .saturating_add(report.run_count);
    }
    row_threshold_profile_add(&mut report.slab_scan_us, slab_scan_start);
    Ok(report)
}

fn append_slab_rows_bulk<R: ComponentRunSpanEntry>(
    y_start: usize,
    band_y_start: usize,
    row_offsets: &mut [usize],
    slab_rows: &mut [Vec<R>],
    runs: &mut Vec<R>,
) {
    let first_offset = y_start.saturating_sub(band_y_start);
    if first_offset < row_offsets.len() {
        row_offsets[first_offset] = runs.len();
    }
    for (row_index, row) in slab_rows.iter_mut().enumerate() {
        let y = y_start + row_index;
        let offset_index = y.saturating_sub(band_y_start);
        if !row.is_empty() {
            runs.extend_from_slice(row.as_slice());
            row.clear();
        }
        if offset_index + 1 < row_offsets.len() {
            row_offsets[offset_index + 1] = runs.len();
        }
    }
}

fn validate_slab_gray_rows(gray: &[u8], width: usize, y_end: usize) -> EidosResult<()> {
    let Some(required_len) = y_end.checked_mul(width) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell slab emitter gray row range overflows",
        });
    };
    if required_len > gray.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell slab emitter gray source is smaller than row range",
        });
    }
    Ok(())
}

#[inline(always)]
fn slab_gray_row(gray: &[u8], width: usize, y: usize) -> &[u8] {
    let start = y * width;
    &gray[start..start + width]
}

#[allow(clippy::too_many_arguments)]
fn emit_threshold_active_cell_slab_bitset_run_entries<R: ComponentRunSpanFromEntry>(
    config: ThresholdActiveCellRowRunEmitConfig,
    gray: &[u8],
    width: usize,
    y_start: usize,
    y_end: usize,
    active_cells: &[ThresholdActiveCell],
    band_y_start: usize,
    row_offsets: &mut [usize],
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    slab_words: &mut Vec<u64>,
    slab_dirty_words: &mut Vec<(usize, usize)>,
    slab_row_nonzero: &mut Vec<u8>,
    slab_dirty_shape: &mut Option<(usize, usize)>,
    runs: &mut Vec<R>,
) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
    if width > u32::MAX as usize || y_end > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell slab bitset emitter dimensions exceed run coordinates",
        });
    }
    if y_start > y_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell slab bitset emitter y range is invalid",
        });
    }
    validate_slab_gray_rows(gray, width, y_end)?;
    let row_count = y_end.saturating_sub(y_start);
    let words_per_row = width.div_ceil(64);
    let word_count = row_count.saturating_mul(words_per_row);
    let dirty_scan = threshold_active_cell_slab_bitset_dirty_scan_enabled();
    let mut report = ThresholdActiveCellRowRunEmitReport::default();
    let slab_clear_start = row_threshold_profile_start(config.profile_emit);
    if dirty_scan {
        let can_reuse_dirty = *slab_dirty_shape == Some((row_count, words_per_row))
            && slab_words.len() == word_count
            && slab_dirty_words.len() == row_count;
        if can_reuse_dirty {
            for (row_index, (dirty_start, dirty_end)) in
                slab_dirty_words.iter().copied().enumerate()
            {
                let dirty_start = dirty_start.min(words_per_row);
                let dirty_end = dirty_end.min(words_per_row);
                if dirty_start < dirty_end {
                    let row_word_start = row_index.saturating_mul(words_per_row);
                    slab_words[row_word_start + dirty_start..row_word_start + dirty_end].fill(0);
                }
            }
            slab_dirty_words.fill((words_per_row, 0));
        } else {
            slab_words.clear();
            slab_words.resize(word_count, 0);
            slab_dirty_words.clear();
            slab_dirty_words.resize(row_count, (words_per_row, 0));
        }
        *slab_dirty_shape = Some((row_count, words_per_row));
    } else {
        slab_words.clear();
        slab_words.resize(word_count, 0);
        *slab_dirty_shape = None;
    }
    let nonzero_row_scan = threshold_active_cell_slab_bitset_nonzero_rows_enabled();
    if nonzero_row_scan {
        slab_row_nonzero.clear();
        slab_row_nonzero.resize(row_count, 0);
    }
    row_threshold_profile_add(&mut report.slab_clear_us, slab_clear_start);
    let scan_all_rows = threshold_active_cell_slab_bitset_scan_all_rows_enabled();
    let fast_scan = threshold_active_cell_slab_bitset_fast_scan_enabled();
    let bitmask_reader = RowThresholdBitmask16Reader::default();
    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
    let wide_reader = RowThresholdBitmaskWideReader::default();
    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
    let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
        merge_gap: config.merge_gap,
    });
    let auto_group_max = config.auto_group_max;
    let row_group_same_cutoff = config.group_same_cutoff;
    let profile_slab_fill_detail =
        config.profile_emit && row_threshold_slab_fill_detail_timers_enabled();
    let full_template_enabled = !dirty_scan;
    let mut full_template = Vec::<u64>::new();
    let mut has_full_template = false;
    if config.profile_emit {
        report.emit_profile.band_rows = row_count;
        report.emit_profile.active_cells = active_cells.len();
        report.emit_profile.max_active_cells = active_cells.len();
    }

    let slab_cell_fill_start = row_threshold_profile_start(config.profile_emit);
    let mut cell_pos = 0usize;
    while cell_pos < active_cells.len() {
        let cell = active_cells[cell_pos];
        if cell.group_len == 0 {
            cell_pos += 1;
            continue;
        }
        let x0 = usize::from(cell.x0).min(width);
        let x1 = usize::from(cell.x1).min(width);
        if x0 >= x1 {
            cell_pos += 1;
            continue;
        }
        if cell.full_cell {
            if full_template_enabled {
                if full_template.is_empty() {
                    full_template.resize(words_per_row, 0);
                }
                set_slab_bit_range(full_template.as_mut_slice(), x0, x1);
                has_full_template = true;
                report.full_cell_count = report.full_cell_count.saturating_add(row_count);
                if config.profile_emit {
                    report.emit_profile.full_cells =
                        report.emit_profile.full_cells.saturating_add(1);
                    report.emit_profile.dispatch_full =
                        report.emit_profile.dispatch_full.saturating_add(1);
                }
                cell_pos += 1;
                continue;
            }
            report.full_cell_count = report.full_cell_count.saturating_add(row_count);
            if config.profile_emit {
                report.emit_profile.full_cells = report.emit_profile.full_cells.saturating_add(1);
                report.emit_profile.dispatch_full =
                    report.emit_profile.dispatch_full.saturating_add(1);
            }
            for row_index in 0..row_count {
                let row_word_start = row_index.saturating_mul(words_per_row);
                set_slab_bit_range(
                    &mut slab_words[row_word_start..row_word_start + words_per_row],
                    x0,
                    x1,
                );
                if dirty_scan {
                    note_slab_dirty_words(slab_dirty_words.as_mut_slice(), row_index, x0, x1);
                }
                if nonzero_row_scan {
                    slab_row_nonzero[row_index] = 1;
                }
            }
            cell_pos += 1;
            continue;
        }

        let mut grouped = None::<(
            usize,
            usize,
            bool,
            Option<u64>,
            Option<GroupedActiveCellBitsSpec>,
        )>;
        if row_group_same_cutoff && x1.saturating_sub(x0) == 16 {
            let mut group_count = 1usize;
            while group_count < 4 && cell_pos + group_count < active_cells.len() {
                let next = active_cells[cell_pos + group_count];
                let next_x0 = usize::from(next.x0).min(width);
                let next_x1 = usize::from(next.x1).min(width);
                if next.full_cell
                    || next.cutoff != cell.cutoff
                    || next_x0 != x0.saturating_add(group_count * 16)
                    || next_x1.saturating_sub(next_x0) != 16
                {
                    break;
                }
                group_count += 1;
            }
            if group_count > 1 {
                grouped = Some((group_count, group_count * 16, true, None, None));
            }
        }
        if grouped.is_none() {
            let group_len = usize::from(cell.group_len);
            if group_len > 1
                && let Some((first_bits, spec)) = read_grouped_active_cell_bits_spec_for_first_row(
                    gray,
                    width,
                    y_start,
                    &active_cells[cell_pos..],
                    group_len,
                )
            {
                grouped = Some((
                    spec.count,
                    spec.bit_count,
                    false,
                    Some(first_bits),
                    Some(spec),
                ));
            }
        }
        if grouped.is_none()
            && auto_group_max >= 2
            && let auto_group_len =
                auto_group_active_cell_count(&active_cells[cell_pos..], auto_group_max)
            && auto_group_len > 1
            && let Some((first_bits, spec)) = read_grouped_active_cell_bits_spec_for_first_row(
                gray,
                width,
                y_start,
                &active_cells[cell_pos..],
                auto_group_len,
            )
        {
            grouped = Some((
                spec.count,
                spec.bit_count,
                false,
                Some(first_bits),
                Some(spec),
            ));
        }

        if let Some((group_count, bit_count, same_cutoff, first_group_bits, group_spec)) = grouped {
            report.partial_cell_count = report
                .partial_cell_count
                .saturating_add(group_count.saturating_mul(row_count));
            if config.profile_emit {
                report.emit_profile.partial_cells = report
                    .emit_profile
                    .partial_cells
                    .saturating_add(group_count);
                if same_cutoff {
                    report.emit_profile.dispatch_pair_same =
                        report.emit_profile.dispatch_pair_same.saturating_add(1);
                } else {
                    report.emit_profile.observe_pregroup(group_count);
                }
            }
            for row_index in 0..row_count {
                let y = y_start + row_index;
                let row_base = y.saturating_mul(width);
                let bits = if same_cutoff {
                    read_same_cutoff_bits_u64_prechecked(
                        &wide_reader,
                        gray,
                        row_base,
                        x0,
                        cell.cutoff,
                        group_count,
                        &mut wide_scratch,
                    )
                } else if row_index == 0 {
                    first_group_bits.unwrap_or_else(|| {
                        let row = &gray[row_base..row_base + width];
                        read_grouped_active_cell_bits(row, &active_cells[cell_pos..], group_count)
                            .map(|(bits, _)| bits)
                            .unwrap_or(0)
                    })
                } else {
                    let row = &gray[row_base..row_base + width];
                    group_spec
                        .map(|spec| {
                            read_grouped_active_cell_bits_with_spec(
                                row,
                                &active_cells[cell_pos..],
                                spec,
                            )
                            .0
                        })
                        .unwrap_or_else(|| {
                            read_grouped_active_cell_bits(
                                row,
                                &active_cells[cell_pos..],
                                group_count,
                            )
                            .map(|(bits, _)| bits)
                            .unwrap_or(0)
                        })
                };
                if config.profile_emit {
                    report.emit_profile.observe_grouped_bits(bits, bit_count);
                }
                if bits != 0 && !config.skip_pixel_count {
                    report.pixel_count = report
                        .pixel_count
                        .saturating_add(bits.count_ones() as usize);
                }
                if bits != 0 {
                    let row_word_start = row_index.saturating_mul(words_per_row);
                    or_slab_group_bits16(
                        &mut slab_words[row_word_start..row_word_start + words_per_row],
                        x0,
                        bits,
                        bit_count,
                    );
                    if dirty_scan {
                        note_slab_dirty_words(
                            slab_dirty_words.as_mut_slice(),
                            row_index,
                            x0,
                            x0.saturating_add(bit_count),
                        );
                    }
                    if nonzero_row_scan {
                        slab_row_nonzero[row_index] = 1;
                    }
                }
            }
            cell_pos += group_count;
            continue;
        }

        let span = x1.saturating_sub(x0);
        report.partial_cell_count = report.partial_cell_count.saturating_add(row_count);
        if config.profile_emit {
            report.emit_profile.partial_cells = report.emit_profile.partial_cells.saturating_add(1);
            report.emit_profile.dispatch_single_partial = report
                .emit_profile
                .dispatch_single_partial
                .saturating_add(1);
        }
        for row_index in 0..row_count {
            let y = y_start + row_index;
            let row_base = y.saturating_mul(width);
            let row_word_start = row_index.saturating_mul(words_per_row);
            let row_words = &mut slab_words[row_word_start..row_word_start + words_per_row];
            let row = &gray[row_base..row_base + width];
            if span == 16 && x0.saturating_add(16) <= row.len() {
                let mask16 = read_bitmask16_bits_prechecked(
                    &bitmask_reader,
                    row,
                    x0,
                    cell.cutoff,
                    &mut bitmask_scratch,
                );
                let bits = u64::from(mask16);
                if config.profile_emit {
                    report.emit_profile.observe_single16_bits(mask16);
                }
                if bits != 0 && !config.skip_pixel_count {
                    report.pixel_count = report
                        .pixel_count
                        .saturating_add(bits.count_ones() as usize);
                }
                if bits != 0 {
                    or_slab_bits16(row_words, x0, mask16);
                    if dirty_scan {
                        note_slab_dirty_words(
                            slab_dirty_words.as_mut_slice(),
                            row_index,
                            x0,
                            x0.saturating_add(16),
                        );
                    }
                    if nonzero_row_scan {
                        slab_row_nonzero[row_index] = 1;
                    }
                }
            } else if config.single8_bitmask && span == 8 && x0.saturating_add(8) <= row.len() {
                let bits = if x0.saturating_add(16) <= row.len() {
                    u64::from(read_bitmask16_bits_prechecked(
                        &bitmask_reader,
                        row,
                        x0,
                        cell.cutoff,
                        &mut bitmask_scratch,
                    )) & 0xff
                } else {
                    u64::from(read_bitmask8_scalar(row, x0, cell.cutoff))
                };
                if config.profile_emit {
                    report.emit_profile.observe_bits(bits, 8);
                }
                if bits != 0 && !config.skip_pixel_count {
                    report.pixel_count = report
                        .pixel_count
                        .saturating_add(bits.count_ones() as usize);
                }
                if bits != 0 {
                    or_slab_bits(row_words, x0, bits, 8);
                    if dirty_scan {
                        note_slab_dirty_words(
                            slab_dirty_words.as_mut_slice(),
                            row_index,
                            x0,
                            x0.saturating_add(8),
                        );
                    }
                    if nonzero_row_scan {
                        slab_row_nonzero[row_index] = 1;
                    }
                }
            } else {
                let mark_report = row_marker.mark(
                    RowThresholdRunMarkArgs {
                        row,
                        y,
                        x0,
                        x1,
                        cutoff: cell.cutoff,
                        mask_row: None,
                    },
                    row_marker_scratch,
                    |_, start_x, end_x| {
                        set_slab_bit_range(row_words, start_x, end_x);
                        if dirty_scan {
                            note_slab_dirty_words(
                                slab_dirty_words.as_mut_slice(),
                                row_index,
                                start_x,
                                end_x,
                            );
                        }
                        if nonzero_row_scan {
                            slab_row_nonzero[row_index] = 1;
                        }
                    },
                );
                if !config.skip_pixel_count {
                    report.pixel_count = report.pixel_count.saturating_add(mark_report.pixel_count);
                }
            }
        }
        cell_pos += 1;
    }
    if has_full_template {
        for row_index in 0..row_count {
            let row_word_start = row_index.saturating_mul(words_per_row);
            let row_words = &mut slab_words[row_word_start..row_word_start + words_per_row];
            for (word, full_word) in row_words.iter_mut().zip(full_template.iter().copied()) {
                *word |= full_word;
            }
            if nonzero_row_scan {
                slab_row_nonzero[row_index] = 1;
            }
        }
    }
    row_threshold_profile_add(&mut report.slab_cell_fill_us, slab_cell_fill_start);
    if profile_slab_fill_detail {
        report.slab_cell_fill_unaccounted_us = (report.slab_cell_fill_us
            - report.slab_bit_read_us
            - report.slab_run_push_us
            - report.slab_profile_us)
            .max(0.0);
    }

    let run_start = runs.len();
    let first_offset = y_start.saturating_sub(band_y_start);
    if first_offset < row_offsets.len() {
        row_offsets[first_offset] = runs.len();
    }
    let slab_scan_start = row_threshold_profile_start(config.profile_emit);
    for row_index in 0..row_count {
        let y = y_start + row_index;
        let offset_index = y.saturating_sub(band_y_start);
        let row_run_start = runs.len();
        let row_word_start = row_index.saturating_mul(words_per_row);
        let row_words = &slab_words[row_word_start..row_word_start + words_per_row];
        let mut pending = None;
        if dirty_scan {
            let (dirty_start, dirty_end) = slab_dirty_words
                .get(row_index)
                .copied()
                .unwrap_or((words_per_row, 0));
            let dirty_start = dirty_start.min(words_per_row);
            let dirty_end = dirty_end.min(words_per_row);
            if dirty_start < dirty_end {
                if fast_scan {
                    scan_slab_bitset_row_into_runs_fast(
                        &row_words[dirty_start..dirty_end],
                        dirty_start,
                        width,
                        y,
                        config.merge_gap,
                        &mut pending,
                        runs,
                    );
                } else {
                    scan_slab_bitset_row_into_runs(
                        &row_words[dirty_start..dirty_end],
                        dirty_start,
                        width,
                        y,
                        config.merge_gap,
                        &mut pending,
                        runs,
                    );
                }
                flush_pending_component_run_entry(runs, y, &mut pending);
            }
        } else if nonzero_row_scan {
            if slab_row_nonzero.get(row_index).copied().unwrap_or(0) != 0 {
                if fast_scan {
                    scan_slab_bitset_row_into_runs_fast(
                        row_words,
                        0,
                        width,
                        y,
                        config.merge_gap,
                        &mut pending,
                        runs,
                    );
                } else {
                    scan_slab_bitset_row_into_runs(
                        row_words,
                        0,
                        width,
                        y,
                        config.merge_gap,
                        &mut pending,
                        runs,
                    );
                }
                flush_pending_component_run_entry(runs, y, &mut pending);
            }
        } else if scan_all_rows || row_words.iter().any(|word| *word != 0) {
            if fast_scan {
                scan_slab_bitset_row_into_runs_fast(
                    row_words,
                    0,
                    width,
                    y,
                    config.merge_gap,
                    &mut pending,
                    runs,
                );
            } else {
                scan_slab_bitset_row_into_runs(
                    row_words,
                    0,
                    width,
                    y,
                    config.merge_gap,
                    &mut pending,
                    runs,
                );
            }
            flush_pending_component_run_entry(runs, y, &mut pending);
        }
        if offset_index + 1 < row_offsets.len() {
            row_offsets[offset_index + 1] = runs.len();
        }
        if config.profile_emit {
            report
                .emit_profile
                .observe_row_runs(runs.len().saturating_sub(row_run_start));
        }
    }
    row_threshold_profile_add(&mut report.slab_scan_us, slab_scan_start);
    report.run_count = runs.len().saturating_sub(run_start);
    if config.profile_emit {
        report.emit_profile.slab_bitset_bands =
            report.emit_profile.slab_bitset_bands.saturating_add(1);
        report.emit_profile.slab_bitset_active_cells = report
            .emit_profile
            .slab_bitset_active_cells
            .saturating_add(active_cells.len());
        report.emit_profile.slab_bitset_row_runs = report
            .emit_profile
            .slab_bitset_row_runs
            .saturating_add(report.run_count);
        report
            .emit_profile
            .observe_band_bucket(active_cells.len(), report.run_count);
    }
    Ok(report)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlannedActiveCellRowEmit {
    Full {
        x0: u32,
        x1: u32,
    },
    SameCutoffGroup {
        x0: u32,
        cutoff: u8,
        group_count: u8,
        bit_count: u8,
    },
    Grouped {
        x0: u32,
        cell_start: u32,
        count: u8,
        bit_count: u8,
        all_eight_wide: bool,
        first_bits: u64,
    },
    Single16 {
        x0: u32,
        cutoff: u8,
    },
    Single8 {
        x0: u32,
        cutoff: u8,
        read16: bool,
    },
    SingleMarker {
        x0: u32,
        x1: u32,
        cutoff: u8,
    },
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PackedPlannedActiveCellRowEmit {
    meta: u64,
    payload: u64,
}

impl PackedPlannedActiveCellRowEmit {
    const TAG_SHIFT: u32 = 32;
    const DATA_SHIFT: u32 = 35;

    #[inline(always)]
    fn pack(op: PlannedActiveCellRowEmit) -> Self {
        let (tag, x0, data, payload) = match op {
            PlannedActiveCellRowEmit::Full { x0, x1 } => (0, x0, 0, u64::from(x1)),
            PlannedActiveCellRowEmit::SameCutoffGroup {
                x0,
                cutoff,
                group_count,
                bit_count,
            } => (
                1,
                x0,
                u64::from(cutoff) | (u64::from(group_count) << 8) | (u64::from(bit_count) << 16),
                0,
            ),
            PlannedActiveCellRowEmit::Grouped {
                x0,
                cell_start,
                count,
                bit_count,
                all_eight_wide,
                first_bits,
            } => {
                assert!(cell_start <= u16::MAX as u32);
                assert!((1..=8).contains(&count));
                assert!((1..=64).contains(&bit_count));
                let data = u64::from(cell_start)
                    | (u64::from(count - 1) << 16)
                    | (u64::from(bit_count - 1) << 19)
                    | (u64::from(all_eight_wide) << 25);
                (2, x0, data, first_bits)
            }
            PlannedActiveCellRowEmit::Single16 { x0, cutoff } => (3, x0, u64::from(cutoff), 0),
            PlannedActiveCellRowEmit::Single8 { x0, cutoff, read16 } => {
                (4, x0, u64::from(cutoff) | (u64::from(read16) << 8), 0)
            }
            PlannedActiveCellRowEmit::SingleMarker { x0, x1, cutoff } => {
                (5, x0, u64::from(cutoff), u64::from(x1))
            }
        };
        Self {
            meta: u64::from(x0) | (tag << Self::TAG_SHIFT) | (data << Self::DATA_SHIFT),
            payload,
        }
    }

    #[cfg(test)]
    #[inline(always)]
    fn unpack(self) -> PlannedActiveCellRowEmit {
        let x0 = self.meta as u32;
        let tag = ((self.meta >> Self::TAG_SHIFT) & 0x7) as u8;
        let data = self.meta >> Self::DATA_SHIFT;
        match tag {
            0 => PlannedActiveCellRowEmit::Full {
                x0,
                x1: self.payload as u32,
            },
            1 => PlannedActiveCellRowEmit::SameCutoffGroup {
                x0,
                cutoff: data as u8,
                group_count: (data >> 8) as u8,
                bit_count: (data >> 16) as u8,
            },
            2 => PlannedActiveCellRowEmit::Grouped {
                x0,
                cell_start: (data & 0xffff) as u32,
                count: (((data >> 16) & 0x7) + 1) as u8,
                bit_count: (((data >> 19) & 0x3f) + 1) as u8,
                all_eight_wide: ((data >> 25) & 1) != 0,
                first_bits: self.payload,
            },
            3 => PlannedActiveCellRowEmit::Single16 {
                x0,
                cutoff: data as u8,
            },
            4 => PlannedActiveCellRowEmit::Single8 {
                x0,
                cutoff: data as u8,
                read16: ((data >> 8) & 1) != 0,
            },
            5 => PlannedActiveCellRowEmit::SingleMarker {
                x0,
                x1: self.payload as u32,
                cutoff: data as u8,
            },
            _ => unreachable!("invalid packed planned-row operation tag"),
        }
    }
}

trait PlannedActiveCellRowEmitPlan {
    fn reset_for(&mut self, capacity: usize);
    fn push_op(&mut self, op: PlannedActiveCellRowEmit);
}

impl PlannedActiveCellRowEmitPlan for Vec<PlannedActiveCellRowEmit> {
    #[inline(always)]
    fn reset_for(&mut self, capacity: usize) {
        self.clear();
        if self.capacity() < capacity {
            self.reserve(capacity - self.capacity());
        }
    }

    #[inline(always)]
    fn push_op(&mut self, op: PlannedActiveCellRowEmit) {
        self.push(op);
    }
}

impl PlannedActiveCellRowEmitPlan for Vec<PackedPlannedActiveCellRowEmit> {
    #[inline(always)]
    fn reset_for(&mut self, capacity: usize) {
        self.clear();
        if self.capacity() < capacity {
            self.reserve(capacity - self.capacity());
        }
    }

    #[inline(always)]
    fn push_op(&mut self, op: PlannedActiveCellRowEmit) {
        self.push(PackedPlannedActiveCellRowEmit::pack(op));
    }
}

fn planned_emit_u32(value: usize) -> u32 {
    debug_assert!(value <= u32::MAX as usize);
    value as u32
}

fn planned_emit_u8(value: usize) -> u8 {
    debug_assert!(value <= u8::MAX as usize);
    value as u8
}

#[allow(clippy::too_many_arguments)]
fn prepare_planned_active_cell_row_emit_plan<P: PlannedActiveCellRowEmitPlan>(
    config: ThresholdActiveCellRowRunEmitConfig,
    gray: &[u8],
    width: usize,
    y_start: usize,
    active_cells: &[ThresholdActiveCell],
    plan: &mut P,
    report: &mut ThresholdActiveCellRowRunEmitReport,
) {
    plan.reset_for(active_cells.len());
    let auto_group_max = config.auto_group_max;
    let row_group_same_cutoff = config.group_same_cutoff;

    let mut cell_pos = 0usize;
    while cell_pos < active_cells.len() {
        let cell = active_cells[cell_pos];
        if cell.group_len == 0 {
            cell_pos += 1;
            continue;
        }
        let x0 = usize::from(cell.x0).min(width);
        let x1 = usize::from(cell.x1).min(width);
        if x0 >= x1 {
            cell_pos += 1;
            continue;
        }
        if cell.full_cell {
            plan.push_op(PlannedActiveCellRowEmit::Full {
                x0: planned_emit_u32(x0),
                x1: planned_emit_u32(x1),
            });
            if config.profile_emit {
                report.emit_profile.full_cells = report.emit_profile.full_cells.saturating_add(1);
                report.emit_profile.dispatch_full =
                    report.emit_profile.dispatch_full.saturating_add(1);
            }
            cell_pos += 1;
            continue;
        }

        let mut grouped = None::<(
            usize,
            usize,
            bool,
            Option<u64>,
            Option<GroupedActiveCellBitsSpec>,
        )>;
        if row_group_same_cutoff && x1.saturating_sub(x0) == 16 {
            let mut group_count = 1usize;
            while group_count < 4 && cell_pos + group_count < active_cells.len() {
                let next = active_cells[cell_pos + group_count];
                let next_x0 = usize::from(next.x0).min(width);
                let next_x1 = usize::from(next.x1).min(width);
                if next.full_cell
                    || next.cutoff != cell.cutoff
                    || next_x0 != x0.saturating_add(group_count * 16)
                    || next_x1.saturating_sub(next_x0) != 16
                {
                    break;
                }
                group_count += 1;
            }
            if group_count > 1 {
                grouped = Some((group_count, group_count * 16, true, None, None));
            }
        }
        if grouped.is_none() {
            let group_len = usize::from(cell.group_len);
            if group_len > 1
                && let Some((first_bits, spec)) = read_grouped_active_cell_bits_spec_for_first_row(
                    gray,
                    width,
                    y_start,
                    &active_cells[cell_pos..],
                    group_len,
                )
            {
                grouped = Some((
                    spec.count,
                    spec.bit_count,
                    false,
                    Some(first_bits),
                    Some(spec),
                ));
            }
        }
        if grouped.is_none()
            && auto_group_max >= 2
            && let auto_group_len =
                auto_group_active_cell_count(&active_cells[cell_pos..], auto_group_max)
            && auto_group_len > 1
            && let Some((first_bits, spec)) = read_grouped_active_cell_bits_spec_for_first_row(
                gray,
                width,
                y_start,
                &active_cells[cell_pos..],
                auto_group_len,
            )
        {
            grouped = Some((
                spec.count,
                spec.bit_count,
                false,
                Some(first_bits),
                Some(spec),
            ));
        }

        if let Some((group_count, bit_count, same_cutoff, first_group_bits, group_spec)) = grouped {
            if same_cutoff {
                plan.push_op(PlannedActiveCellRowEmit::SameCutoffGroup {
                    x0: planned_emit_u32(x0),
                    cutoff: cell.cutoff,
                    group_count: planned_emit_u8(group_count),
                    bit_count: planned_emit_u8(bit_count),
                });
            } else if let (Some(first_bits), Some(spec)) = (first_group_bits, group_spec) {
                plan.push_op(PlannedActiveCellRowEmit::Grouped {
                    x0: planned_emit_u32(x0),
                    cell_start: planned_emit_u32(cell_pos),
                    count: planned_emit_u8(spec.count),
                    bit_count: planned_emit_u8(spec.bit_count),
                    all_eight_wide: spec.all_eight_wide,
                    first_bits,
                });
            } else {
                push_planned_single_emit_op(
                    plan,
                    x0,
                    x1,
                    cell.cutoff,
                    width,
                    config.single8_bitmask,
                );
                cell_pos += 1;
                continue;
            }
            if config.profile_emit {
                report.emit_profile.partial_cells = report
                    .emit_profile
                    .partial_cells
                    .saturating_add(group_count);
                if same_cutoff {
                    report.emit_profile.dispatch_pair_same =
                        report.emit_profile.dispatch_pair_same.saturating_add(1);
                } else {
                    report.emit_profile.observe_pregroup(group_count);
                }
            }
            cell_pos += group_count;
            continue;
        }

        push_planned_single_emit_op(plan, x0, x1, cell.cutoff, width, config.single8_bitmask);
        if config.profile_emit {
            report.emit_profile.partial_cells = report.emit_profile.partial_cells.saturating_add(1);
            report.emit_profile.dispatch_single_partial = report
                .emit_profile
                .dispatch_single_partial
                .saturating_add(1);
        }
        cell_pos += 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_planned_active_cell_row_entries<R: ComponentRunSpanFromEntry + Copy>(
    config: ThresholdActiveCellRowRunEmitConfig,
    gray: &[u8],
    width: usize,
    active_cells: &[ThresholdActiveCell],
    plan: &[PlannedActiveCellRowEmit],
    y: usize,
    row_index: usize,
    bitmask_reader: &RowThresholdBitmask16Reader,
    bitmask_scratch: &mut RowThresholdBitmask16Scratch,
    wide_reader: &RowThresholdBitmaskWideReader,
    wide_scratch: &mut RowThresholdBitmaskWideScratch,
    row_marker: &RowThresholdRunMarker,
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    runs: &mut Vec<R>,
    report: &mut ThresholdActiveCellRowRunEmitReport,
) {
    let row_base = y.saturating_mul(width);
    let row = &gray[row_base..row_base + width];
    let row_run_start = runs.len();
    let mut pending = None::<(usize, usize)>;
    for op in plan.iter() {
        match op {
            PlannedActiveCellRowEmit::Full { x0, x1 } => {
                let x0 = *x0 as usize;
                let x1 = *x1 as usize;
                push_pending_component_run_entry(runs, y, x0, x1, config.merge_gap, &mut pending);
            }
            PlannedActiveCellRowEmit::SameCutoffGroup {
                x0,
                cutoff,
                group_count,
                bit_count,
            } => {
                let x0 = *x0 as usize;
                let group_count = *group_count as usize;
                let bit_count = *bit_count as usize;
                let bits = read_same_cutoff_bits_u64_prechecked(
                    wide_reader,
                    gray,
                    row_base,
                    x0,
                    *cutoff,
                    group_count,
                    wide_scratch,
                );
                if config.profile_emit {
                    report.emit_profile.observe_grouped_bits(bits, bit_count);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        bit_count,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            PlannedActiveCellRowEmit::Grouped {
                x0,
                cell_start,
                count,
                bit_count,
                all_eight_wide,
                first_bits,
            } => {
                let x0 = *x0 as usize;
                let cell_start = *cell_start as usize;
                let bit_count = *bit_count as usize;
                let spec = GroupedActiveCellBitsSpec {
                    count: *count as usize,
                    x0,
                    bit_count,
                    all_eight_wide: *all_eight_wide,
                };
                let bits = if row_index == 0 {
                    *first_bits
                } else {
                    read_grouped_active_cell_bits_with_spec(row, &active_cells[cell_start..], spec)
                        .0
                };
                if config.profile_emit {
                    report.emit_profile.observe_grouped_bits(bits, bit_count);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        bit_count,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            PlannedActiveCellRowEmit::Single16 { x0, cutoff } => {
                let x0 = *x0 as usize;
                let bits = read_bitmask16_bits_prechecked(
                    bitmask_reader,
                    row,
                    x0,
                    *cutoff,
                    bitmask_scratch,
                );
                if config.profile_emit {
                    report.emit_profile.observe_single16_bits(bits);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask16_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            PlannedActiveCellRowEmit::Single8 { x0, cutoff, read16 } => {
                let x0 = *x0 as usize;
                let bits = if *read16 {
                    u64::from(read_bitmask16_bits_prechecked(
                        bitmask_reader,
                        row,
                        x0,
                        *cutoff,
                        bitmask_scratch,
                    )) & 0xff
                } else {
                    u64::from(read_bitmask8_scalar(row, x0, *cutoff))
                };
                if config.profile_emit {
                    report.emit_profile.observe_bits(bits, 8);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        8,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            PlannedActiveCellRowEmit::SingleMarker { x0, x1, cutoff } => {
                let x0 = *x0 as usize;
                let x1 = *x1 as usize;
                let mark_report = row_marker.mark(
                    RowThresholdRunMarkArgs {
                        row,
                        y,
                        x0,
                        x1,
                        cutoff: *cutoff,
                        mask_row: None,
                    },
                    row_marker_scratch,
                    |y, start_x, end_x| {
                        push_pending_component_run_entry(
                            runs,
                            y,
                            start_x,
                            end_x,
                            config.merge_gap,
                            &mut pending,
                        );
                    },
                );
                if !config.skip_pixel_count {
                    report.pixel_count = report.pixel_count.saturating_add(mark_report.pixel_count);
                }
            }
        }
    }
    flush_pending_component_run_entry(runs, y, &mut pending);
    if config.profile_emit {
        report
            .emit_profile
            .observe_row_runs(runs.len().saturating_sub(row_run_start));
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_packed_planned_active_cell_row_entries<R: ComponentRunSpanFromEntry + Copy>(
    config: ThresholdActiveCellRowRunEmitConfig,
    gray: &[u8],
    width: usize,
    active_cells: &[ThresholdActiveCell],
    plan: &[PackedPlannedActiveCellRowEmit],
    y: usize,
    row_index: usize,
    bitmask_reader: &RowThresholdBitmask16Reader,
    bitmask_scratch: &mut RowThresholdBitmask16Scratch,
    wide_reader: &RowThresholdBitmaskWideReader,
    wide_scratch: &mut RowThresholdBitmaskWideScratch,
    row_marker: &RowThresholdRunMarker,
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    runs: &mut Vec<R>,
    report: &mut ThresholdActiveCellRowRunEmitReport,
) {
    let row_base = y.saturating_mul(width);
    let row = &gray[row_base..row_base + width];
    let row_run_start = runs.len();
    let mut pending = None::<(usize, usize)>;
    for op in plan.iter() {
        let meta = op.meta;
        let x0 = meta as u32 as usize;
        match (meta >> PackedPlannedActiveCellRowEmit::TAG_SHIFT) & 0x7 {
            0 => {
                let x1 = op.payload as u32 as usize;
                push_pending_component_run_entry(runs, y, x0, x1, config.merge_gap, &mut pending);
            }
            1 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                let cutoff = data as u8;
                let group_count = ((data >> 8) & 0xff) as usize;
                let bit_count = ((data >> 16) & 0xff) as usize;
                let bits = read_same_cutoff_bits_u64_prechecked(
                    wide_reader,
                    gray,
                    row_base,
                    x0,
                    cutoff,
                    group_count,
                    wide_scratch,
                );
                if config.profile_emit {
                    report.emit_profile.observe_grouped_bits(bits, bit_count);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        bit_count,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            2 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                let cell_start = (data & 0xffff) as usize;
                let count = ((data >> 16) & 0x7) as usize + 1;
                let bit_count = ((data >> 19) & 0x3f) as usize + 1;
                let spec = GroupedActiveCellBitsSpec {
                    count,
                    x0,
                    bit_count,
                    all_eight_wide: ((data >> 25) & 1) != 0,
                };
                let bits = if row_index == 0 {
                    op.payload
                } else {
                    read_grouped_active_cell_bits_with_spec(row, &active_cells[cell_start..], spec)
                        .0
                };
                if config.profile_emit {
                    report.emit_profile.observe_grouped_bits(bits, bit_count);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        bit_count,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            3 => {
                let cutoff = (meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT) as u8;
                let bits = read_bitmask16_bits_prechecked(
                    bitmask_reader,
                    row,
                    x0,
                    cutoff,
                    bitmask_scratch,
                );
                if config.profile_emit {
                    report.emit_profile.observe_single16_bits(bits);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask16_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            4 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                let cutoff = data as u8;
                let bits = if ((data >> 8) & 1) != 0 {
                    u64::from(read_bitmask16_bits_prechecked(
                        bitmask_reader,
                        row,
                        x0,
                        cutoff,
                        bitmask_scratch,
                    )) & 0xff
                } else {
                    u64::from(read_bitmask8_scalar(row, x0, cutoff))
                };
                if config.profile_emit {
                    report.emit_profile.observe_bits(bits, 8);
                }
                if bits != 0 {
                    let pushed_pixels = push_bitmask_component_run_entries(
                        runs,
                        y,
                        x0,
                        bits,
                        8,
                        config.merge_gap,
                        config.skip_pixel_count,
                        config.fill_run_gaps,
                        &mut pending,
                    );
                    report.pixel_count = report.pixel_count.saturating_add(pushed_pixels);
                }
            }
            5 => {
                let x1 = op.payload as u32 as usize;
                let cutoff = (meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT) as u8;
                let mark_report = row_marker.mark(
                    RowThresholdRunMarkArgs {
                        row,
                        y,
                        x0,
                        x1,
                        cutoff,
                        mask_row: None,
                    },
                    row_marker_scratch,
                    |y, start_x, end_x| {
                        push_pending_component_run_entry(
                            runs,
                            y,
                            start_x,
                            end_x,
                            config.merge_gap,
                            &mut pending,
                        );
                    },
                );
                if !config.skip_pixel_count {
                    report.pixel_count = report.pixel_count.saturating_add(mark_report.pixel_count);
                }
            }
            _ => unreachable!("invalid packed planned-row operation tag"),
        }
    }
    flush_pending_component_run_entry(runs, y, &mut pending);
    if config.profile_emit {
        report
            .emit_profile
            .observe_row_runs(runs.len().saturating_sub(row_run_start));
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_packed_planned_active_cell_row_words(
    gray: &[u8],
    width: usize,
    active_cells: &[ThresholdActiveCell],
    plan: &[PackedPlannedActiveCellRowEmit],
    y: usize,
    row_index: usize,
    bitmask_reader: &RowThresholdBitmask16Reader,
    bitmask_scratch: &mut RowThresholdBitmask16Scratch,
    wide_reader: &RowThresholdBitmaskWideReader,
    wide_scratch: &mut RowThresholdBitmaskWideScratch,
    row_words: &mut [u64],
) {
    let row_base = y.saturating_mul(width);
    let row = &gray[row_base..row_base + width];
    for op in plan {
        let meta = op.meta;
        let x0 = meta as u32 as usize;
        match (meta >> PackedPlannedActiveCellRowEmit::TAG_SHIFT) & 0x7 {
            0 => set_slab_bit_range(row_words, x0, op.payload as u32 as usize),
            1 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                let group_count = ((data >> 8) & 0xff) as usize;
                let bit_count = ((data >> 16) & 0xff) as usize;
                let bits = read_same_cutoff_bits_u64_prechecked(
                    wide_reader,
                    gray,
                    row_base,
                    x0,
                    data as u8,
                    group_count,
                    wide_scratch,
                );
                or_slab_group_bits16(row_words, x0, bits, bit_count);
            }
            2 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                let cell_start = (data & 0xffff) as usize;
                let bit_count = ((data >> 19) & 0x3f) as usize + 1;
                let spec = GroupedActiveCellBitsSpec {
                    count: ((data >> 16) & 0x7) as usize + 1,
                    x0,
                    bit_count,
                    all_eight_wide: ((data >> 25) & 1) != 0,
                };
                let bits = if row_index == 0 {
                    op.payload
                } else {
                    read_grouped_active_cell_bits_with_spec(row, &active_cells[cell_start..], spec)
                        .0
                };
                or_slab_group_bits16(row_words, x0, bits, bit_count);
            }
            3 => {
                let cutoff = (meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT) as u8;
                let bits = read_bitmask16_bits_prechecked(
                    bitmask_reader,
                    row,
                    x0,
                    cutoff,
                    bitmask_scratch,
                );
                or_slab_bits16(row_words, x0, bits);
            }
            4 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                let cutoff = data as u8;
                let bits = if ((data >> 8) & 1) != 0 {
                    u64::from(read_bitmask16_bits_prechecked(
                        bitmask_reader,
                        row,
                        x0,
                        cutoff,
                        bitmask_scratch,
                    )) & 0xff
                } else {
                    u64::from(read_bitmask8_scalar(row, x0, cutoff))
                };
                or_slab_bits(row_words, x0, bits, 8);
            }
            5 => {
                let x1 = (op.payload as u32 as usize).min(width);
                let cutoff = (meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT) as u8;
                let mut x = x0.min(x1);
                while x < x1 {
                    while x < x1 && row[x] > cutoff {
                        x += 1;
                    }
                    let start = x;
                    while x < x1 && row[x] <= cutoff {
                        x += 1;
                    }
                    set_slab_bit_range(row_words, start, x);
                }
            }
            _ => unreachable!("invalid packed planned-row operation tag"),
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "threshold-substage-timing")]
#[inline(never)]
fn probe_packed_planned_active_cell_row_masks(
    gray: &[u8],
    width: usize,
    active_cells: &[ThresholdActiveCell],
    plan: &[PackedPlannedActiveCellRowEmit],
    y: usize,
    row_index: usize,
    seed: u64,
) -> u64 {
    let row_base = y.saturating_mul(width);
    let row = &gray[row_base..row_base + width];
    let bitmask_reader = RowThresholdBitmask16Reader::default();
    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
    let wide_reader = RowThresholdBitmaskWideReader::default();
    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
    let mut checksum = seed;

    for op in plan {
        let meta = op.meta;
        let x0 = meta as u32 as usize;
        let bits = match (meta >> PackedPlannedActiveCellRowEmit::TAG_SHIFT) & 0x7 {
            0 => op.payload,
            1 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                read_same_cutoff_bits_u64_prechecked(
                    &wide_reader,
                    gray,
                    row_base,
                    x0,
                    data as u8,
                    ((data >> 8) & 0xff) as usize,
                    &mut wide_scratch,
                )
            }
            2 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                if row_index == 0 {
                    op.payload
                } else {
                    let cell_start = (data & 0xffff) as usize;
                    let spec = GroupedActiveCellBitsSpec {
                        count: ((data >> 16) & 0x7) as usize + 1,
                        x0,
                        bit_count: ((data >> 19) & 0x3f) as usize + 1,
                        all_eight_wide: ((data >> 25) & 1) != 0,
                    };
                    read_grouped_active_cell_bits_with_spec(row, &active_cells[cell_start..], spec)
                        .0
                }
            }
            3 => u64::from(read_bitmask16_bits_prechecked(
                &bitmask_reader,
                row,
                x0,
                (meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT) as u8,
                &mut bitmask_scratch,
            )),
            4 => {
                let data = meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT;
                if ((data >> 8) & 1) != 0 {
                    u64::from(read_bitmask16_bits_prechecked(
                        &bitmask_reader,
                        row,
                        x0,
                        data as u8,
                        &mut bitmask_scratch,
                    )) & 0xff
                } else {
                    u64::from(read_bitmask8_scalar(row, x0, data as u8))
                }
            }
            5 => {
                let x1 = op.payload as u32 as usize;
                let cutoff = (meta >> PackedPlannedActiveCellRowEmit::DATA_SHIFT) as u8;
                row[x0..x1].iter().fold(0u64, |value, pixel| {
                    value.rotate_left(1) ^ u64::from(*pixel <= cutoff)
                })
            }
            _ => unreachable!("invalid packed planned-row operation tag"),
        };
        checksum = checksum.rotate_left(7) ^ bits ^ meta;
    }
    checksum
}

#[allow(clippy::too_many_arguments)]
fn emit_threshold_active_cell_planned_row_run_entries<R: ComponentRunSpanFromEntry + Copy>(
    config: ThresholdActiveCellRowRunEmitConfig,
    gray: &[u8],
    width: usize,
    y_start: usize,
    y_end: usize,
    active_cells: &[ThresholdActiveCell],
    band_y_start: usize,
    row_offsets: &mut [usize],
    row_marker_scratch: &mut RowThresholdRunMarkScratch,
    plan_scratch: &mut Vec<PlannedActiveCellRowEmit>,
    runs: &mut Vec<R>,
) -> EidosResult<ThresholdActiveCellRowRunEmitReport> {
    if width > u32::MAX as usize || y_end > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell planned row emitter dimensions exceed run coordinates",
        });
    }
    if y_start > y_end {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "threshold active-cell planned row emitter y range is invalid",
        });
    }
    validate_slab_gray_rows(gray, width, y_end)?;
    let row_count = y_end.saturating_sub(y_start);
    let run_start = runs.len();
    let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
        merge_gap: config.merge_gap,
    });
    let mut report = ThresholdActiveCellRowRunEmitReport::default();
    let plan = plan_scratch;

    let slab_cell_fill_start = row_threshold_profile_start(config.profile_emit);
    prepare_planned_active_cell_row_emit_plan(
        config,
        gray,
        width,
        y_start,
        active_cells,
        plan,
        &mut report,
    );

    let bitmask_reader = RowThresholdBitmask16Reader::default();
    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
    let wide_reader = RowThresholdBitmaskWideReader::default();
    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
    for row_index in 0..row_count {
        let y = y_start + row_index;
        let offset_index = y.saturating_sub(band_y_start);
        if offset_index < row_offsets.len() {
            row_offsets[offset_index] = runs.len();
        }
        emit_planned_active_cell_row_entries(
            config,
            gray,
            width,
            active_cells,
            plan,
            y,
            row_index,
            &bitmask_reader,
            &mut bitmask_scratch,
            &wide_reader,
            &mut wide_scratch,
            &row_marker,
            row_marker_scratch,
            runs,
            &mut report,
        );
        if offset_index + 1 < row_offsets.len() {
            row_offsets[offset_index + 1] = runs.len();
        }
    }
    row_threshold_profile_add(&mut report.slab_cell_fill_us, slab_cell_fill_start);
    report.run_count = runs.len().saturating_sub(run_start);
    if config.profile_emit {
        report.emit_profile.band_rows = row_count;
        report.emit_profile.active_cells = active_cells.len();
        report.emit_profile.max_active_cells = active_cells.len();
        report.emit_profile.planned_bands = report.emit_profile.planned_bands.saturating_add(1);
        report.emit_profile.planned_active_cells = report
            .emit_profile
            .planned_active_cells
            .saturating_add(active_cells.len());
        report.emit_profile.planned_row_runs = report
            .emit_profile
            .planned_row_runs
            .saturating_add(report.run_count);
        report.emit_profile.slab_vec_bands = report.emit_profile.slab_vec_bands.saturating_add(1);
        report.emit_profile.slab_vec_active_cells = report
            .emit_profile
            .slab_vec_active_cells
            .saturating_add(active_cells.len());
        report.emit_profile.slab_vec_row_runs = report
            .emit_profile
            .slab_vec_row_runs
            .saturating_add(report.run_count);
        report
            .emit_profile
            .observe_band_bucket(active_cells.len(), report.run_count);
    }
    Ok(report)
}

fn push_planned_single_emit_op<P: PlannedActiveCellRowEmitPlan>(
    plan: &mut P,
    x0: usize,
    x1: usize,
    cutoff: u8,
    width: usize,
    single8_bitmask: bool,
) {
    let span = x1.saturating_sub(x0);
    if span == 16 && x0.saturating_add(16) <= width {
        plan.push_op(PlannedActiveCellRowEmit::Single16 {
            x0: planned_emit_u32(x0),
            cutoff,
        });
    } else if single8_bitmask && span == 8 && x0.saturating_add(8) <= width {
        plan.push_op(PlannedActiveCellRowEmit::Single8 {
            x0: planned_emit_u32(x0),
            cutoff,
            read16: x0.saturating_add(16) <= width,
        });
    } else {
        plan.push_op(PlannedActiveCellRowEmit::SingleMarker {
            x0: planned_emit_u32(x0),
            x1: planned_emit_u32(x1),
            cutoff,
        });
    }
}

fn should_use_planned_active_cell_emit(
    active_cells: &[ThresholdActiveCell],
    width: usize,
    single8_bitmask: bool,
    hybrid_max_active: usize,
    bitmaskable_max_active: usize,
) -> bool {
    let active_len = active_cells.len();
    if hybrid_max_active > 0 && active_len <= hybrid_max_active {
        return true;
    }
    bitmaskable_max_active > hybrid_max_active
        && active_len <= bitmaskable_max_active
        && active_cell_band_is_bitmaskable(active_cells, width, single8_bitmask)
}

fn active_cell_band_is_bitmaskable(
    active_cells: &[ThresholdActiveCell],
    width: usize,
    single8_bitmask: bool,
) -> bool {
    active_cells.iter().all(|cell| {
        if cell.group_len == 0 || cell.full_cell {
            return true;
        }
        let x0 = usize::from(cell.x0).min(width);
        let x1 = usize::from(cell.x1).min(width);
        let span = x1.saturating_sub(x0);
        span == 16 || (single8_bitmask && span == 8)
    })
}

fn note_slab_dirty_words(
    dirty_words: &mut [(usize, usize)],
    row_index: usize,
    x0: usize,
    x1: usize,
) {
    if x0 >= x1 {
        return;
    }
    let Some((start, end)) = dirty_words.get_mut(row_index) else {
        return;
    };
    let word_start = x0 / 64;
    let word_end = (x1 - 1) / 64 + 1;
    *start = (*start).min(word_start);
    *end = (*end).max(word_end);
}

fn set_slab_bit_range(row_words: &mut [u64], x0: usize, x1: usize) {
    if x0 >= x1 {
        return;
    }
    let mut x = x0;
    while x < x1 {
        let word_index = x / 64;
        if word_index >= row_words.len() {
            break;
        }
        let bit_index = x % 64;
        let take = (64 - bit_index).min(x1 - x);
        row_words[word_index] |= bit_mask_u64(take) << bit_index;
        x += take;
    }
}

fn or_slab_bits(row_words: &mut [u64], x0: usize, bits: u64, bit_count: usize) {
    let bit_count = bit_count.min(64);
    if bit_count == 0 {
        return;
    }
    let masked = bits & bit_mask_u64(bit_count);
    if masked == 0 {
        return;
    }
    let word_index = x0 / 64;
    if word_index >= row_words.len() {
        return;
    }
    let bit_index = x0 % 64;
    row_words[word_index] |= masked << bit_index;
    if bit_index + bit_count > 64 && word_index + 1 < row_words.len() {
        row_words[word_index + 1] |= masked >> (64 - bit_index);
    }
}

#[inline(always)]
fn or_slab_bits16(row_words: &mut [u64], x0: usize, bits: u16) {
    if bits == 0 {
        return;
    }
    let word_index = x0 / 64;
    if word_index >= row_words.len() {
        return;
    }
    let bit_index = x0 % 64;
    let masked = u64::from(bits);
    row_words[word_index] |= masked << bit_index;
    if bit_index > 48 && word_index + 1 < row_words.len() {
        row_words[word_index + 1] |= masked >> (64 - bit_index);
    }
}

#[inline(always)]
fn or_slab_group_bits16(row_words: &mut [u64], x0: usize, bits: u64, bit_count: usize) {
    let masked = match bit_count {
        16 => {
            or_slab_bits16(row_words, x0, bits as u16);
            return;
        }
        32 => bits & 0xffff_ffff,
        48 => bits & 0xffff_ffff_ffff,
        64 => bits,
        _ => {
            or_slab_bits(row_words, x0, bits, bit_count);
            return;
        }
    };
    if masked == 0 {
        return;
    }
    let word_index = x0 / 64;
    if word_index >= row_words.len() {
        return;
    }
    let bit_index = x0 % 64;
    row_words[word_index] |= masked << bit_index;
    if bit_index + bit_count > 64 && word_index + 1 < row_words.len() {
        row_words[word_index + 1] |= masked >> (64 - bit_index);
    }
}

fn scan_slab_bitset_row_into_runs<R: ComponentRunSpanFromEntry>(
    row_words: &[u64],
    first_word_index: usize,
    width: usize,
    y: usize,
    merge_gap: usize,
    pending: &mut Option<(usize, usize)>,
    runs: &mut Vec<R>,
) {
    for (local_word_index, word) in row_words.iter().copied().enumerate() {
        let word_index = first_word_index.saturating_add(local_word_index);
        let word_x0 = word_index * 64;
        if word_x0 >= width {
            break;
        }
        let valid_bits = (width - word_x0).min(64);
        let mut masked = word & bit_mask_u64(valid_bits);
        while masked != 0 {
            let start = masked.trailing_zeros() as usize;
            let ones = (masked >> start).trailing_ones() as usize;
            let end = (start + ones).min(valid_bits);
            push_pending_component_run_entry(
                runs,
                y,
                word_x0 + start,
                word_x0 + end,
                merge_gap,
                pending,
            );
            masked &= !(bit_mask_u64(ones) << start);
        }
    }
}

fn scan_slab_bitset_row_into_runs_fast<R: ComponentRunSpanFromEntry>(
    row_words: &[u64],
    first_word_index: usize,
    width: usize,
    y: usize,
    merge_gap: usize,
    pending: &mut Option<(usize, usize)>,
    runs: &mut Vec<R>,
) {
    for (local_word_index, word) in row_words.iter().copied().enumerate() {
        if word == 0 {
            continue;
        }
        let word_index = first_word_index.saturating_add(local_word_index);
        let word_x0 = word_index * 64;
        if word_x0 >= width {
            break;
        }
        let valid_bits = width - word_x0;
        let valid_bits = valid_bits.min(64);
        let mut masked = if valid_bits == 64 {
            word
        } else {
            word & bit_mask_u64(valid_bits)
        };
        while masked != 0 {
            let start = masked.trailing_zeros() as usize;
            let ones = (masked >> start).trailing_ones() as usize;
            let end = (start + ones).min(valid_bits);
            push_pending_component_run_entry(
                runs,
                y,
                word_x0 + start,
                word_x0 + end,
                merge_gap,
                pending,
            );
            masked &= !(bit_mask_u64(ones) << start);
        }
    }
}

fn read_grouped_active_cell_bits_spec_for_first_row(
    gray: &[u8],
    width: usize,
    y: usize,
    cells: &[ThresholdActiveCell],
    group_len: usize,
) -> Option<(u64, GroupedActiveCellBitsSpec)> {
    let row_base = y.checked_mul(width)?;
    let row_end = row_base.checked_add(width)?;
    if row_end > gray.len() {
        return None;
    }
    let row = &gray[row_base..row_end];
    let spec = grouped_active_cell_bits_spec(row.len(), cells, group_len)?;
    let bits = read_grouped_active_cell_bits_with_spec(row, cells, spec);
    Some((bits.0, spec))
}

impl Default for ThresholdActiveCellRowRunEmitter {
    fn default() -> Self {
        Self::new(ThresholdActiveCellRowRunEmitConfig::default())
    }
}

impl ThresholdActiveCellBandRunBuilder {
    pub fn new(config: ThresholdActiveCellBandRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellBandRunBuildConfig {
        self.config
    }

    pub fn build(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        scratch: &mut ThresholdActiveCellBandRunBuildScratch,
    ) -> EidosResult<ThresholdActiveCellBandRunBuildReport> {
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell band run builder tile size is smaller than two",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell band run builder row range is outside frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell band run builder gray source is smaller than frame",
            });
        }

        scratch.runs.clear();
        scratch.active_cells.clear();
        scratch
            .row_offsets
            .resize(args.y_end.saturating_sub(args.y_start) + 1, 0);
        let shift = self.config.tile_size / 2;
        let selector = ThresholdActiveCellSelector::new(ThresholdActiveCellSelectConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.threshold,
            min_range: self.config.min_range,
            min_mixed_cell_range: self.config.min_mixed_cell_range,
            pack_full_spans: self.config.pack_full_spans,
        });
        let grouper = ThresholdActiveCellGrouper::new(self.config.group);
        let row_emitter = ThresholdActiveCellRowRunEmitter::new(
            ThresholdActiveCellRowRunEmitConfig::with_env_gates(
                self.config.merge_gap,
                direct_skip_run_mask_pixel_counts_enabled(),
                false,
            ),
        );

        let mut report = ThresholdActiveCellBandRunBuildReport::default();
        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = y0.saturating_add(shift).min(args.y_end);
            let cell_row = y0 / shift;
            let select_report = selector.select(
                ThresholdActiveCellSelectArgs {
                    width: args.width,
                    height: args.height,
                    cell_row,
                    active_cells: args.active_cells,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                },
                &mut scratch.selector,
            )?;
            if self.config.min_dark_pixels > 0 {
                scratch.selector.active_cells.retain(|cell| {
                    count_rect_threshold_pixels(
                        args.gray,
                        args.width,
                        usize::from(cell.x0),
                        usize::from(cell.x1).min(args.width),
                        y0,
                        y1,
                        cell.cutoff,
                        self.config.min_dark_pixels,
                    )
                });
            }
            if self.config.group.quad_partial_cells || self.config.group.pair_partial_cells {
                let _ = grouper.apply(
                    ThresholdActiveCellGroupArgs {
                        active_cells: scratch.selector.active_cells.as_mut_slice(),
                    },
                    &mut scratch.group,
                )?;
            }
            report.active_cell_count = report
                .active_cell_count
                .saturating_add(select_report.active_cell_count);
            report.full_cell_count = report
                .full_cell_count
                .saturating_add(select_report.full_cell_count);
            report.partial_cell_count = report
                .partial_cell_count
                .saturating_add(select_report.partial_cell_count);
            scratch
                .active_cells
                .extend_from_slice(scratch.selector.active_cells.as_slice());

            if scratch.selector.active_cells.is_empty() {
                for y in y0..y1 {
                    scratch.row_offsets[y - args.y_start] = scratch.runs.len();
                    report.row_count = report.row_count.saturating_add(1);
                }
                y0 = y1;
                continue;
            }

            for y in y0..y1 {
                scratch.row_offsets[y - args.y_start] = scratch.runs.len();
                let row_report = row_emitter.apply_into(
                    ThresholdActiveCellRowRunEmitArgs {
                        gray: args.gray,
                        width: args.width,
                        y,
                        active_cells: scratch.selector.active_cells.as_slice(),
                    },
                    &mut scratch.runs,
                    &mut scratch.row_emit,
                )?;
                report.mask_pixel_count = report
                    .mask_pixel_count
                    .saturating_add(row_report.pixel_count);
                report.slab_clear_us += row_report.slab_clear_us;
                report.slab_cell_fill_us += row_report.slab_cell_fill_us;
                report.slab_bit_read_us += row_report.slab_bit_read_us;
                report.slab_run_push_us += row_report.slab_run_push_us;
                report.slab_profile_us += row_report.slab_profile_us;
                report.slab_cell_fill_unaccounted_us += row_report.slab_cell_fill_unaccounted_us;
                report.slab_scan_us += row_report.slab_scan_us;
                report.emit_profile.add_assign(row_report.emit_profile);
                report.row_count = report.row_count.saturating_add(1);
            }

            y0 = y1;
        }
        scratch.row_offsets[args.y_end - args.y_start] = scratch.runs.len();
        report.pre_filter_run_count = scratch.runs.len();
        if let Some(filter_config) = run_support_filter_config() {
            let filter_report = filter_runs_by_vertical_support(
                filter_config,
                args.y_start,
                args.y_end,
                &mut scratch.runs,
                &mut scratch.row_offsets,
                &mut scratch.support_filtered_runs,
                &mut scratch.support_filtered_row_offsets,
            );
            report.support_filter_dropped_runs = filter_report.dropped_runs;
            report.support_filter_dropped_pixels = filter_report.dropped_pixels;
        }
        report.run_count = scratch.runs.len();
        Ok(report)
    }
}

fn reset_rolling_band_scratch(scratch: &mut ThresholdRollingBandScratch) {
    scratch
        .cell_rows
        .resize_with(ROLLING_CELL_ROW_COUNT, TaggedCellStatsRow::default);
    scratch
        .regular_rows
        .resize_with(ROLLING_RAW_GRID_ROW_COUNT, TaggedRawGridRow::default);
    scratch
        .shifted_rows
        .resize_with(ROLLING_RAW_GRID_ROW_COUNT, TaggedRawGridRow::default);
    for row in &mut scratch.cell_rows {
        row.tag = usize::MAX;
    }
    for row in &mut scratch.regular_rows {
        row.tag = usize::MAX;
    }
    for row in &mut scratch.shifted_rows {
        row.tag = usize::MAX;
    }
    scratch.regular_background_tag = usize::MAX;
    scratch.shifted_background_tag = usize::MAX;
}

fn ensure_rolling_cell_row(
    gray: &[u8],
    width: usize,
    height: usize,
    cell_cols: usize,
    cell_row: usize,
    scratch: &mut ThresholdRollingBandScratch,
) {
    debug_assert_eq!(scratch.cell_rows.len(), ROLLING_CELL_ROW_COUNT);
    let slot = cell_row % ROLLING_CELL_ROW_COUNT;
    if scratch.cell_rows[slot].tag == cell_row {
        return;
    }
    let row = &mut scratch.cell_rows[slot];
    row.sums.resize(cell_cols, 0);
    row.mins.resize(cell_cols, 0);
    row.maxs.resize(cell_cols, 0);
    fill_cell16_stats_rolling_row(
        gray,
        width,
        height,
        cell_row,
        row.sums.as_mut_slice(),
        row.mins.as_mut_slice(),
        row.maxs.as_mut_slice(),
    );
    row.tag = cell_row;
}

#[cfg_attr(
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    allow(unsafe_code)
)]
fn fill_cell16_stats_rolling_row(
    src: &[u8],
    width: usize,
    height: usize,
    cell_row: usize,
    sums: &mut [u32],
    mins: &mut [u8],
    maxs: &mut [u8],
) {
    const CELL: usize = 16;
    let y0 = cell_row * CELL;
    let y1 = (y0 + CELL).min(height);

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        let mut cx = 0usize;
        while cx + 3 < sums.len() && cx * CELL + CELL * 4 <= width {
            let stats = unsafe { neon_four_cell16_stats_u8(src, width, cx * CELL, y0, y1) };
            for (offset, (sum, min_value, max_value)) in stats.into_iter().enumerate() {
                sums[cx + offset] = sum;
                mins[cx + offset] = min_value;
                maxs[cx + offset] = max_value;
            }
            cx += 4;
        }
        if cx + 1 < sums.len() && cx * CELL + CELL * 2 <= width {
            let ((sum0, min0, max0), (sum1, min1, max1)) =
                unsafe { neon_two_cell16_stats_u8(src, width, cx * CELL, y0, y1) };
            sums[cx] = sum0;
            mins[cx] = min0;
            maxs[cx] = max0;
            sums[cx + 1] = sum1;
            mins[cx + 1] = min1;
            maxs[cx + 1] = max1;
            cx += 2;
        }
        while cx < sums.len() {
            let x0 = cx * CELL;
            let x1 = (x0 + CELL).min(width);
            let (sum, min_value, max_value) =
                unsafe { neon_tile_stats_u8(src, width, x0, x1, y0, y1) };
            sums[cx] = sum;
            mins[cx] = min_value;
            maxs[cx] = max_value;
            cx += 1;
        }
        return;
    }

    for cx in 0..sums.len() {
        let x0 = cx * CELL;
        let x1 = (x0 + CELL).min(width);
        let mut sum = 0u32;
        let mut min_value = u8::MAX;
        let mut max_value = 0u8;
        for y in y0..y1 {
            for &value in &src[y * width + x0..y * width + x1] {
                sum = sum.saturating_add(u32::from(value));
                min_value = min_value.min(value);
                max_value = max_value.max(value);
            }
        }
        sums[cx] = sum;
        mins[cx] = min_value;
        maxs[cx] = max_value;
    }
}

fn ensure_rolling_raw_grid_row(
    width: usize,
    height: usize,
    shifted: bool,
    cols: usize,
    grid_row: usize,
    scratch: &mut ThresholdRollingBandScratch,
) {
    const CELL: usize = 16;
    const TILE: usize = 32;
    let cell_rows = &scratch.cell_rows;
    let rows = if shifted {
        &mut scratch.shifted_rows
    } else {
        &mut scratch.regular_rows
    };
    debug_assert_eq!(rows.len(), ROLLING_RAW_GRID_ROW_COUNT);
    let slot = grid_row % ROLLING_RAW_GRID_ROW_COUNT;
    if rows[slot].tag == grid_row {
        return;
    }
    let raw = &mut rows[slot];
    raw.means.resize(cols, 0);
    raw.mins.resize(cols, 0);
    raw.ranges.resize(cols, 0);
    let pad = usize::from(shifted) * CELL;
    let padded_y0 = grid_row * TILE;
    let padded_y1 = (padded_y0 + TILE).min(height + pad);
    let y0 = padded_y0.saturating_sub(pad);
    let y1 = padded_y1.saturating_sub(pad).max(y0 + 1).min(height);
    let cy0 = y0 / CELL;
    let cy1 = y1.div_ceil(CELL);
    for tx in 0..cols {
        let padded_x0 = tx * TILE;
        let padded_x1 = (padded_x0 + TILE).min(width + pad);
        let x0 = padded_x0.saturating_sub(pad);
        let x1 = padded_x1.saturating_sub(pad).max(x0 + 1).min(width);
        let cx0 = x0 / CELL;
        let cx1 = x1.div_ceil(CELL);
        if y1 - y0 == TILE && x1 - x0 == TILE && cy1 == cy0 + 2 && cx1 == cx0 + 2 {
            let row0 = &cell_rows[cy0 % ROLLING_CELL_ROW_COUNT];
            let row1 = &cell_rows[(cy0 + 1) % ROLLING_CELL_ROW_COUNT];
            debug_assert_eq!(row0.tag, cy0);
            debug_assert_eq!(row1.tag, cy0 + 1);
            let sum = row0.sums[cx0]
                .saturating_add(row0.sums[cx0 + 1])
                .saturating_add(row1.sums[cx0])
                .saturating_add(row1.sums[cx0 + 1]);
            let min_value = row0.mins[cx0]
                .min(row0.mins[cx0 + 1])
                .min(row1.mins[cx0])
                .min(row1.mins[cx0 + 1]);
            let max_value = row0.maxs[cx0]
                .max(row0.maxs[cx0 + 1])
                .max(row1.maxs[cx0])
                .max(row1.maxs[cx0 + 1]);
            raw.means[tx] = (sum + 512) >> 10;
            raw.mins[tx] = min_value;
            raw.ranges[tx] = max_value.saturating_sub(min_value);
            continue;
        }
        let mut sum = 0u32;
        let mut min_value = u8::MAX;
        let mut max_value = 0u8;
        for cy in cy0..cy1 {
            let cell = &cell_rows[cy % ROLLING_CELL_ROW_COUNT];
            debug_assert_eq!(cell.tag, cy);
            for cx in cx0..cx1 {
                sum = sum.saturating_add(cell.sums[cx]);
                min_value = min_value.min(cell.mins[cx]);
                max_value = max_value.max(cell.maxs[cx]);
            }
        }
        let n = ((x1 - x0) * (y1 - y0)) as u32;
        raw.means[tx] = (sum + n / 2) / n.max(1);
        raw.mins[tx] = min_value;
        raw.ranges[tx] = max_value.saturating_sub(min_value);
    }
    raw.tag = grid_row;
}

fn ensure_smoothed_rolling_grid_row(
    width: usize,
    height: usize,
    shifted: bool,
    cols: usize,
    rows: usize,
    grid_row: usize,
    scratch: &mut ThresholdRollingBandScratch,
) {
    let cached_tag = if shifted {
        scratch.shifted_background_tag
    } else {
        scratch.regular_background_tag
    };
    if cached_tag == grid_row {
        return;
    }
    let row_start = grid_row.saturating_sub(1);
    let row_end = grid_row.saturating_add(2).min(rows);
    for raw_row in row_start..row_end {
        ensure_rolling_raw_grid_row(width, height, shifted, cols, raw_row, scratch);
    }
    let raw_rows = if shifted {
        &scratch.shifted_rows
    } else {
        &scratch.regular_rows
    };
    debug_assert_eq!(raw_rows.len(), ROLLING_RAW_GRID_ROW_COUNT);
    let above = (grid_row > 0).then(|| {
        raw_rows[(grid_row - 1) % ROLLING_RAW_GRID_ROW_COUNT]
            .means
            .as_slice()
    });
    let current = raw_rows[grid_row % ROLLING_RAW_GRID_ROW_COUNT]
        .means
        .as_slice();
    let below = (grid_row + 1 < rows).then(|| {
        raw_rows[(grid_row + 1) % ROLLING_RAW_GRID_ROW_COUNT]
            .means
            .as_slice()
    });
    let background = if shifted {
        &mut scratch.shifted_background
    } else {
        &mut scratch.regular_background
    };
    background.resize(cols, 0);
    crate::grid_smooth::smooth_radius_one_bounded_row(
        above,
        current,
        below,
        background.as_mut_slice(),
    );
    if shifted {
        scratch.shifted_background_tag = grid_row;
    } else {
        scratch.regular_background_tag = grid_row;
    }
}

impl ThresholdActiveCellPackedWordMaskBuilder {
    pub fn new(config: ThresholdActiveCellBandRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellBandRunBuildConfig {
        self.config
    }

    pub fn build(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        output: &mut crate::BitMaskImage,
        scratch: &mut ThresholdActiveCellPackedWordMaskScratch,
    ) -> EidosResult<ThresholdActiveCellPackedWordMaskReport> {
        self.build_internal(args, output, scratch, false)
    }

    pub fn build_local_band_for_ccl(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        output: &mut crate::BitMaskImage,
        scratch: &mut ThresholdActiveCellPackedWordMaskScratch,
    ) -> EidosResult<ThresholdActiveCellPackedWordMaskReport> {
        self.build_internal(args, output, scratch, true)
    }

    pub fn build_rolling_local_band_for_ccl(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        output: &mut crate::BitMaskImage,
        scratch: &mut ThresholdActiveCellPackedWordMaskScratch,
    ) -> EidosResult<ThresholdActiveCellPackedWordMaskReport> {
        self.build_rolling_local_band_for_ccl_internal::<true>(args, output, scratch)
    }

    pub fn build_rolling_local_band_for_ccl_reportless(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        output: &mut crate::BitMaskImage,
        scratch: &mut ThresholdActiveCellPackedWordMaskScratch,
    ) -> EidosResult<()> {
        self.build_rolling_local_band_for_ccl_internal::<false>(args, output, scratch)
            .map(|_| ())
    }

    fn build_rolling_local_band_for_ccl_internal<const TRACK_REPORT: bool>(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        output: &mut crate::BitMaskImage,
        scratch: &mut ThresholdActiveCellPackedWordMaskScratch,
    ) -> EidosResult<ThresholdActiveCellPackedWordMaskReport> {
        const CELL: usize = 16;
        const TILE: usize = 32;
        if self.config.tile_size != TILE {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling packed word mask builder currently requires 32-pixel tiles",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling packed word mask builder row range is outside frame",
            });
        }
        if !args.y_start.is_multiple_of(CELL)
            || (args.y_end != args.height && !args.y_end.is_multiple_of(CELL))
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling packed word mask builder requires 16-row-aligned bands",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling packed word mask builder gray source is smaller than frame",
            });
        }
        let cell_cols = args.width.div_ceil(CELL);
        let cell_rows = args.height.div_ceil(CELL);
        let cell_count = cell_cols.saturating_mul(cell_rows);
        if args
            .active_cells
            .is_some_and(|active| active.len() < cell_count)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "rolling packed word mask builder active mask is smaller than cell grid",
            });
        }
        output.reset_dimensions(
            args.width as u32,
            args.y_end.saturating_sub(args.y_start) as u32,
        );
        if args.width == 0 || args.height == 0 || args.y_start == args.y_end {
            return Ok(ThresholdActiveCellPackedWordMaskReport::default());
        }

        reset_rolling_band_scratch(&mut scratch.rolling);
        let regular_cols = args.width.div_ceil(TILE);
        let regular_rows = args.height.div_ceil(TILE);
        let shifted_cols = (args.width + CELL).div_ceil(TILE);
        let shifted_rows = (args.height + CELL).div_ceil(TILE);
        let selector = ThresholdActiveCellSelector::new(ThresholdActiveCellSelectConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.threshold,
            min_range: self.config.min_range,
            min_mixed_cell_range: self.config.min_mixed_cell_range,
            pack_full_spans: self.config.pack_full_spans,
        });
        let grouper = ThresholdActiveCellGrouper::new(self.config.group);
        let emit_config =
            ThresholdActiveCellRowRunEmitConfig::with_env_gates(self.config.merge_gap, true, false);
        let bitmask_reader = RowThresholdBitmask16Reader::default();
        let wide_reader = RowThresholdBitmaskWideReader::default();
        let mut report = ThresholdActiveCellPackedWordMaskReport::default();

        let slab_start = args.y_start / CELL;
        let slab_end = args.y_end.div_ceil(CELL).min(cell_rows);
        for slab_row in slab_start..slab_end {
            let context_start = slab_row.saturating_sub(3);
            let context_end = slab_row.saturating_add(4).min(cell_rows);
            for cell_row in context_start..context_end {
                ensure_rolling_cell_row(
                    args.gray,
                    args.width,
                    args.height,
                    cell_cols,
                    cell_row,
                    &mut scratch.rolling,
                );
            }

            let regular_row = (slab_row / 2).min(regular_rows - 1);
            let shifted_row = slab_row.div_ceil(2).min(shifted_rows - 1);
            ensure_smoothed_rolling_grid_row(
                args.width,
                args.height,
                false,
                regular_cols,
                regular_rows,
                regular_row,
                &mut scratch.rolling,
            );
            ensure_smoothed_rolling_grid_row(
                args.width,
                args.height,
                true,
                shifted_cols,
                shifted_rows,
                shifted_row,
                &mut scratch.rolling,
            );

            let cell_slot = slab_row % ROLLING_CELL_ROW_COUNT;
            debug_assert_eq!(scratch.rolling.cell_rows[cell_slot].tag, slab_row);
            let active_row = args
                .active_cells
                .map(|active| &active[slab_row * cell_cols..slab_row * cell_cols + cell_cols]);
            let regular_slot = regular_row % ROLLING_RAW_GRID_ROW_COUNT;
            let shifted_slot = shifted_row % ROLLING_RAW_GRID_ROW_COUNT;
            let regular_raw = &scratch.rolling.regular_rows[regular_slot];
            let shifted_raw = &scratch.rolling.shifted_rows[shifted_slot];
            let select = selector.select_rolling_row::<TRACK_REPORT>(
                ThresholdActiveCellRollingRowSelectArgs {
                    width: args.width,
                    height: args.height,
                    cell_row: slab_row,
                    active_cells: active_row,
                    tile_backgrounds: scratch.rolling.regular_background.as_slice(),
                    tile_ranges: regular_raw.ranges.as_slice(),
                    tile_mins: regular_raw.mins.as_slice(),
                    shifted_backgrounds: scratch.rolling.shifted_background.as_slice(),
                    shifted_ranges: shifted_raw.ranges.as_slice(),
                    shifted_mins: shifted_raw.mins.as_slice(),
                    cell_rows: scratch.rolling.cell_rows.as_slice(),
                },
                &mut scratch.selector,
            )?;

            let y0 = slab_row * CELL;
            let y1 = (y0 + CELL).min(args.y_end).min(args.height);
            if self.config.min_dark_pixels > 0 {
                scratch.selector.active_cells.retain(|cell| {
                    count_rect_threshold_pixels(
                        args.gray,
                        args.width,
                        usize::from(cell.x0),
                        usize::from(cell.x1).min(args.width),
                        y0,
                        y1,
                        cell.cutoff,
                        self.config.min_dark_pixels,
                    )
                });
            }
            if self.config.group.quad_partial_cells || self.config.group.pair_partial_cells {
                grouper.apply(
                    ThresholdActiveCellGroupArgs {
                        active_cells: scratch.selector.active_cells.as_mut_slice(),
                    },
                    &mut scratch.group,
                )?;
            }

            let active_cells = scratch.selector.active_cells.as_slice();
            let mut plan_report = ThresholdActiveCellRowRunEmitReport::default();
            prepare_planned_active_cell_row_emit_plan(
                emit_config,
                args.gray,
                args.width,
                y0,
                active_cells,
                &mut scratch.plan,
                &mut plan_report,
            );
            if TRACK_REPORT {
                report.active_cell_count = report
                    .active_cell_count
                    .saturating_add(select.active_cell_count);
                report.full_cell_count = report
                    .full_cell_count
                    .saturating_add(select.full_cell_count);
                report.partial_cell_count = report
                    .partial_cell_count
                    .saturating_add(select.partial_cell_count);
                report.plan_op_count = report.plan_op_count.saturating_add(scratch.plan.len());
            }
            for (local_row_index, y) in (y0.max(args.y_start)..y1).enumerate() {
                emit_packed_planned_active_cell_row_words(
                    args.gray,
                    args.width,
                    active_cells,
                    scratch.plan.as_slice(),
                    y,
                    local_row_index,
                    &bitmask_reader,
                    &mut scratch.bitmask,
                    &wide_reader,
                    &mut scratch.wide,
                    output.row_words_mut(y - args.y_start),
                );
                if TRACK_REPORT {
                    report.row_count = report.row_count.saturating_add(1);
                }
            }
        }
        Ok(report)
    }

    fn build_internal(
        &self,
        args: ThresholdActiveCellBandRunBuildArgs<'_>,
        output: &mut crate::BitMaskImage,
        scratch: &mut ThresholdActiveCellPackedWordMaskScratch,
        local_band_output: bool,
    ) -> EidosResult<ThresholdActiveCellPackedWordMaskReport> {
        if self.config.tile_size < 2 || !self.config.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed word mask builder tile size is not positive and even",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed word mask builder row range is outside frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed word mask builder gray source is smaller than frame",
            });
        }
        if local_band_output {
            output.reset_dimensions(
                args.width as u32,
                args.y_end.saturating_sub(args.y_start) as u32,
            );
        } else {
            output.reset_dimensions(args.width as u32, args.height as u32);
        }
        let selector = ThresholdActiveCellSelector::new(ThresholdActiveCellSelectConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.threshold,
            min_range: self.config.min_range,
            min_mixed_cell_range: self.config.min_mixed_cell_range,
            pack_full_spans: self.config.pack_full_spans,
        });
        let grouper = ThresholdActiveCellGrouper::new(self.config.group);
        let emit_config =
            ThresholdActiveCellRowRunEmitConfig::with_env_gates(self.config.merge_gap, true, false);
        let bitmask_reader = RowThresholdBitmask16Reader::default();
        let wide_reader = RowThresholdBitmaskWideReader::default();
        let shift = self.config.tile_size / 2;
        let mut report = ThresholdActiveCellPackedWordMaskReport::default();

        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = y0.saturating_add(shift).min(args.y_end);
            let select = selector.select(
                ThresholdActiveCellSelectArgs {
                    width: args.width,
                    height: args.height,
                    cell_row: y0 / shift,
                    active_cells: args.active_cells,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                },
                &mut scratch.selector,
            )?;
            if self.config.min_dark_pixels > 0 {
                scratch.selector.active_cells.retain(|cell| {
                    count_rect_threshold_pixels(
                        args.gray,
                        args.width,
                        usize::from(cell.x0),
                        usize::from(cell.x1).min(args.width),
                        y0,
                        y1,
                        cell.cutoff,
                        self.config.min_dark_pixels,
                    )
                });
            }
            if self.config.group.quad_partial_cells || self.config.group.pair_partial_cells {
                grouper.apply(
                    ThresholdActiveCellGroupArgs {
                        active_cells: scratch.selector.active_cells.as_mut_slice(),
                    },
                    &mut scratch.group,
                )?;
            }

            let active_cells = scratch.selector.active_cells.as_slice();
            let mut plan_report = ThresholdActiveCellRowRunEmitReport::default();
            prepare_planned_active_cell_row_emit_plan(
                emit_config,
                args.gray,
                args.width,
                y0,
                active_cells,
                &mut scratch.plan,
                &mut plan_report,
            );
            report.active_cell_count = report
                .active_cell_count
                .saturating_add(select.active_cell_count);
            report.full_cell_count = report
                .full_cell_count
                .saturating_add(select.full_cell_count);
            report.partial_cell_count = report
                .partial_cell_count
                .saturating_add(select.partial_cell_count);
            report.plan_op_count = report.plan_op_count.saturating_add(scratch.plan.len());
            for (local_row_index, y) in (y0..y1).enumerate() {
                let output_y = if local_band_output {
                    y.saturating_sub(args.y_start)
                } else {
                    y
                };
                let row_words = output.row_words_mut(output_y);
                emit_packed_planned_active_cell_row_words(
                    args.gray,
                    args.width,
                    active_cells,
                    scratch.plan.as_slice(),
                    y,
                    local_row_index,
                    &bitmask_reader,
                    &mut scratch.bitmask,
                    &wide_reader,
                    &mut scratch.wide,
                    row_words,
                );
                report.row_count = report.row_count.saturating_add(1);
            }
            y0 = y1;
        }
        Ok(report)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RunSupportFilterConfig {
    min_len: usize,
    keep_len: usize,
    gap: usize,
    vertical_radius: usize,
    clip_overlap: bool,
    clip_pad: usize,
    min_overlap: usize,
    require_both_sides: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RunSupportFilterReport {
    dropped_runs: usize,
    dropped_pixels: usize,
}

fn run_support_filter_config() -> Option<RunSupportFilterConfig> {
    if !crate::env_knob::truthy("EIDOS_RUN_SUPPORT_FILTER").unwrap_or(false) {
        return None;
    }
    Some(RunSupportFilterConfig {
        min_len: env_usize_local("EIDOS_RUN_SUPPORT_MIN_LEN", 3),
        keep_len: env_usize_local("EIDOS_RUN_SUPPORT_KEEP_LEN", 8),
        gap: env_usize_local("EIDOS_RUN_SUPPORT_GAP", 1),
        vertical_radius: env_usize_local("EIDOS_RUN_SUPPORT_RADIUS", 1).clamp(1, 4),
        clip_overlap: env_bool_local_row_threshold("EIDOS_RUN_SUPPORT_CLIP_OVERLAP"),
        clip_pad: env_usize_local("EIDOS_RUN_SUPPORT_CLIP_PAD", 1).min(16),
        min_overlap: env_usize_local("EIDOS_RUN_SUPPORT_MIN_OVERLAP", 2).max(1),
        require_both_sides: crate::env_knob::truthy("EIDOS_RUN_SUPPORT_BOTH").unwrap_or(false),
    })
}

fn env_usize_local(name: &str, default: usize) -> usize {
    crate::env_knob::parse::<usize>(name).unwrap_or(default)
}

fn filter_runs_by_vertical_support(
    config: RunSupportFilterConfig,
    y_start: usize,
    y_end: usize,
    runs: &mut Vec<ComponentRunSpan>,
    row_offsets: &mut Vec<usize>,
    filtered_runs: &mut Vec<ComponentRunSpan>,
    filtered_row_offsets: &mut Vec<usize>,
) -> RunSupportFilterReport {
    let row_count = y_end.saturating_sub(y_start);
    if row_count == 0 || runs.is_empty() {
        return RunSupportFilterReport::default();
    }
    if config.vertical_radius == 1 && !config.clip_overlap {
        return filter_runs_by_vertical_support_radius1(
            config,
            y_end.saturating_sub(y_start),
            runs,
            row_offsets,
            filtered_runs,
            filtered_row_offsets,
        );
    }
    filtered_runs.clear();
    filtered_row_offsets.clear();
    filtered_row_offsets.resize(row_count + 1, 0);
    let original_run_count = runs.len();
    let mut dropped_pixels = 0usize;
    let mut prev_intervals = Vec::<(usize, usize)>::new();
    let mut next_intervals = Vec::<(usize, usize)>::new();
    let mut clipped_intervals = Vec::<(usize, usize)>::new();

    for row_index in 0..row_count {
        filtered_row_offsets[row_index] = filtered_runs.len();
        let row_start = row_offsets
            .get(row_index)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        let row_end = row_offsets
            .get(row_index + 1)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        if row_start >= row_end {
            continue;
        }
        for run in runs[row_start..row_end].iter().copied() {
            let len = (run.end_x as usize).saturating_sub(run.start_x as usize);
            if config.clip_overlap {
                if len >= config.min_len {
                    prev_intervals.clear();
                    next_intervals.clear();
                    clipped_intervals.clear();
                    collect_supported_neighbor_intervals_in_rows(
                        runs.as_slice(),
                        row_offsets.as_slice(),
                        row_index,
                        row_count,
                        run,
                        config,
                        false,
                        &mut prev_intervals,
                    );
                    collect_supported_neighbor_intervals_in_rows(
                        runs.as_slice(),
                        row_offsets.as_slice(),
                        row_index,
                        row_count,
                        run,
                        config,
                        true,
                        &mut next_intervals,
                    );
                    if config.require_both_sides {
                        intersect_supported_intervals(
                            &prev_intervals,
                            &next_intervals,
                            config.clip_pad,
                            run,
                            &mut clipped_intervals,
                        );
                    } else {
                        clipped_intervals.extend_from_slice(prev_intervals.as_slice());
                        clipped_intervals.extend_from_slice(next_intervals.as_slice());
                        clipped_intervals.sort_unstable_by_key(|interval| interval.0);
                        merge_supported_intervals(&mut clipped_intervals);
                    }
                    let mut kept_pixels = 0usize;
                    for (x0, x1) in clipped_intervals.iter().copied() {
                        if x0 >= x1 {
                            continue;
                        }
                        kept_pixels = kept_pixels.saturating_add(x1.saturating_sub(x0));
                        filtered_runs.push(ComponentRunSpan {
                            y: run.y,
                            start_x: x0.min(u32::MAX as usize) as u32,
                            end_x: x1.min(u32::MAX as usize) as u32,
                            label: filtered_runs.len() as u32,
                        });
                    }
                    dropped_pixels = dropped_pixels.saturating_add(len.saturating_sub(kept_pixels));
                } else {
                    dropped_pixels = dropped_pixels.saturating_add(len);
                }
                continue;
            }
            let keep = len >= config.keep_len
                || (len >= config.min_len && {
                    let prev_hit = has_supported_neighbor_run_in_rows(
                        runs.as_slice(),
                        row_offsets.as_slice(),
                        row_index,
                        row_count,
                        run,
                        config.gap,
                        config.vertical_radius,
                        false,
                    );
                    let next_hit = has_supported_neighbor_run_in_rows(
                        runs.as_slice(),
                        row_offsets.as_slice(),
                        row_index,
                        row_count,
                        run,
                        config.gap,
                        config.vertical_radius,
                        true,
                    );
                    if config.require_both_sides {
                        prev_hit && next_hit
                    } else {
                        prev_hit || next_hit
                    }
                });
            if keep {
                filtered_runs.push(ComponentRunSpan {
                    label: filtered_runs.len() as u32,
                    ..run
                });
            } else {
                dropped_pixels = dropped_pixels
                    .saturating_add((run.end_x as usize).saturating_sub(run.start_x as usize));
            }
        }
    }
    filtered_row_offsets[row_count] = filtered_runs.len();
    if filtered_runs.len() == runs.len() {
        return RunSupportFilterReport::default();
    }
    let dropped_runs = original_run_count.saturating_sub(filtered_runs.len());
    core::mem::swap(runs, filtered_runs);
    core::mem::swap(row_offsets, filtered_row_offsets);
    RunSupportFilterReport {
        dropped_runs,
        dropped_pixels,
    }
}

fn filter_runs_by_vertical_support_radius1(
    config: RunSupportFilterConfig,
    row_count: usize,
    runs: &mut Vec<ComponentRunSpan>,
    row_offsets: &mut Vec<usize>,
    filtered_runs: &mut Vec<ComponentRunSpan>,
    filtered_row_offsets: &mut Vec<usize>,
) -> RunSupportFilterReport {
    filtered_runs.clear();
    filtered_row_offsets.clear();
    filtered_row_offsets.resize(row_count + 1, 0);
    let original_run_count = runs.len();
    let mut dropped_pixels = 0usize;

    for row_index in 0..row_count {
        filtered_row_offsets[row_index] = filtered_runs.len();
        let row_start = row_offsets
            .get(row_index)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        let row_end = row_offsets
            .get(row_index + 1)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        if row_start >= row_end {
            continue;
        }

        let (prev_start, prev_end) = if row_index == 0 {
            (0, 0)
        } else {
            let start = row_offsets
                .get(row_index - 1)
                .copied()
                .unwrap_or(runs.len())
                .min(runs.len());
            let end = row_offsets
                .get(row_index)
                .copied()
                .unwrap_or(start)
                .min(runs.len());
            (start, end)
        };
        let (next_start, next_end) = if row_index + 1 >= row_count {
            (0, 0)
        } else {
            let start = row_offsets
                .get(row_index + 1)
                .copied()
                .unwrap_or(runs.len())
                .min(runs.len());
            let end = row_offsets
                .get(row_index + 2)
                .copied()
                .unwrap_or(start)
                .min(runs.len());
            (start, end)
        };
        let prev_row = &runs[prev_start..prev_end];
        let next_row = &runs[next_start..next_end];
        let mut prev_cursor = 0usize;
        let mut next_cursor = 0usize;

        for run in runs[row_start..row_end].iter().copied() {
            let len = (run.end_x as usize).saturating_sub(run.start_x as usize);
            let keep = len >= config.keep_len
                || (len >= config.min_len && {
                    let prev_hit = has_supported_neighbor_span_run_from(
                        prev_row,
                        &mut prev_cursor,
                        run,
                        config.gap,
                    );
                    let next_hit = has_supported_neighbor_span_run_from(
                        next_row,
                        &mut next_cursor,
                        run,
                        config.gap,
                    );
                    if config.require_both_sides {
                        prev_hit && next_hit
                    } else {
                        prev_hit || next_hit
                    }
                });
            if keep {
                filtered_runs.push(ComponentRunSpan {
                    label: filtered_runs.len() as u32,
                    ..run
                });
            } else {
                dropped_pixels = dropped_pixels.saturating_add(len);
            }
        }
    }
    filtered_row_offsets[row_count] = filtered_runs.len();
    if filtered_runs.len() == runs.len() {
        return RunSupportFilterReport::default();
    }
    let dropped_runs = original_run_count.saturating_sub(filtered_runs.len());
    core::mem::swap(runs, filtered_runs);
    core::mem::swap(row_offsets, filtered_row_offsets);
    RunSupportFilterReport {
        dropped_runs,
        dropped_pixels,
    }
}

fn has_supported_neighbor_span_run_from(
    row: &[ComponentRunSpan],
    cursor: &mut usize,
    run: ComponentRunSpan,
    gap: usize,
) -> bool {
    let x0 = run.start_x as usize;
    let x1 = run.end_x as usize;
    while *cursor < row.len() && (row[*cursor].end_x as usize).saturating_add(gap) < x0 {
        *cursor += 1;
    }
    if *cursor >= row.len() {
        return false;
    }
    let candidate = row[*cursor];
    candidate.start_x as usize <= x1.saturating_add(gap)
        && (candidate.end_x as usize).saturating_add(gap) >= x0
}

fn has_supported_neighbor_run(row: &[ComponentRunSpan], run: ComponentRunSpan, gap: usize) -> bool {
    let x0 = run.start_x as usize;
    let x1 = run.end_x as usize;
    for candidate in row.iter().copied() {
        let candidate_x0 = candidate.start_x as usize;
        let candidate_x1 = candidate.end_x as usize;
        if candidate_x0 > x1.saturating_add(gap) {
            return false;
        }
        if candidate_x1.saturating_add(gap) >= x0 && x1.saturating_add(gap) >= candidate_x0 {
            return true;
        }
    }
    false
}

fn has_supported_neighbor_run_in_rows(
    runs: &[ComponentRunSpan],
    row_offsets: &[usize],
    row_index: usize,
    row_count: usize,
    run: ComponentRunSpan,
    gap: usize,
    radius: usize,
    forward: bool,
) -> bool {
    for step in 1..=radius {
        let Some(neighbor_row) = (if forward {
            row_index.checked_add(step).filter(|row| *row < row_count)
        } else {
            row_index.checked_sub(step)
        }) else {
            break;
        };
        let start = row_offsets
            .get(neighbor_row)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        let end = row_offsets
            .get(neighbor_row + 1)
            .copied()
            .unwrap_or(start)
            .min(runs.len());
        if start < end && has_supported_neighbor_run(&runs[start..end], run, gap) {
            return true;
        }
    }
    false
}

fn collect_supported_neighbor_intervals_in_rows(
    runs: &[ComponentRunSpan],
    row_offsets: &[usize],
    row_index: usize,
    row_count: usize,
    run: ComponentRunSpan,
    config: RunSupportFilterConfig,
    forward: bool,
    intervals: &mut Vec<(usize, usize)>,
) {
    for step in 1..=config.vertical_radius {
        let Some(neighbor_row) = (if forward {
            row_index.checked_add(step).filter(|row| *row < row_count)
        } else {
            row_index.checked_sub(step)
        }) else {
            break;
        };
        let start = row_offsets
            .get(neighbor_row)
            .copied()
            .unwrap_or(runs.len())
            .min(runs.len());
        let end = row_offsets
            .get(neighbor_row + 1)
            .copied()
            .unwrap_or(start)
            .min(runs.len());
        if start < end {
            collect_supported_neighbor_intervals(
                &runs[start..end],
                run,
                config.gap,
                config.clip_pad,
                config.min_overlap,
                intervals,
            );
        }
    }
    intervals.sort_unstable_by_key(|interval| interval.0);
    merge_supported_intervals(intervals);
}

fn collect_supported_neighbor_intervals(
    row: &[ComponentRunSpan],
    run: ComponentRunSpan,
    gap: usize,
    pad: usize,
    min_overlap: usize,
    intervals: &mut Vec<(usize, usize)>,
) {
    let x0 = run.start_x as usize;
    let x1 = run.end_x as usize;
    for candidate in row.iter().copied() {
        let candidate_x0 = candidate.start_x as usize;
        let candidate_x1 = candidate.end_x as usize;
        if candidate_x0 > x1.saturating_add(gap) {
            return;
        }
        let support_x0 = x0.max(candidate_x0.saturating_sub(gap));
        let support_x1 = x1.min(candidate_x1.saturating_add(gap));
        if support_x1.saturating_sub(support_x0) >= min_overlap {
            intervals.push((
                support_x0.saturating_sub(pad).max(x0),
                support_x1.saturating_add(pad).min(x1),
            ));
        }
    }
}

fn intersect_supported_intervals(
    prev: &[(usize, usize)],
    next: &[(usize, usize)],
    pad: usize,
    run: ComponentRunSpan,
    out: &mut Vec<(usize, usize)>,
) {
    let run_x0 = run.start_x as usize;
    let run_x1 = run.end_x as usize;
    let mut i = 0usize;
    let mut j = 0usize;
    while i < prev.len() && j < next.len() {
        let x0 = prev[i].0.max(next[j].0);
        let x1 = prev[i].1.min(next[j].1);
        if x0 < x1 {
            out.push((
                x0.saturating_sub(pad).max(run_x0),
                x1.saturating_add(pad).min(run_x1),
            ));
        }
        if prev[i].1 < next[j].1 {
            i += 1;
        } else {
            j += 1;
        }
    }
    merge_supported_intervals(out);
}

fn merge_supported_intervals(intervals: &mut Vec<(usize, usize)>) {
    if intervals.len() <= 1 {
        return;
    }
    let mut write = 0usize;
    for read in 1..intervals.len() {
        if intervals[write].1 >= intervals[read].0 {
            intervals[write].1 = intervals[write].1.max(intervals[read].1);
        } else {
            write += 1;
            intervals[write] = intervals[read];
        }
    }
    intervals.truncate(write + 1);
}

fn append_supported_component_run_entries<R: ComponentRunSpanEntry>(
    config: RunSupportFilterConfig,
    prev: &[R],
    row: &[R],
    next: &[R],
    out: &mut Vec<R>,
) -> RunSupportFilterReport {
    if row.is_empty() {
        return RunSupportFilterReport::default();
    }
    let mut dropped_runs = 0usize;
    let mut dropped_pixels = 0usize;
    let mut prev_cursor = 0usize;
    let mut next_cursor = 0usize;
    for run in row.iter().copied() {
        let len = run.component_x1().saturating_sub(run.component_x0());
        let keep = len >= config.keep_len
            || (len >= config.min_len && {
                let prev_hit =
                    has_supported_neighbor_entry_run_from(prev, &mut prev_cursor, run, config.gap);
                let next_hit =
                    has_supported_neighbor_entry_run_from(next, &mut next_cursor, run, config.gap);
                if config.require_both_sides {
                    prev_hit && next_hit
                } else {
                    prev_hit || next_hit
                }
            });
        if keep {
            out.push(run);
        } else {
            dropped_runs = dropped_runs.saturating_add(1);
            dropped_pixels = dropped_pixels.saturating_add(len);
        }
    }
    RunSupportFilterReport {
        dropped_runs,
        dropped_pixels,
    }
}

fn has_supported_neighbor_entry_run_from<R: ComponentRunSpanEntry>(
    row: &[R],
    cursor: &mut usize,
    run: R,
    gap: usize,
) -> bool {
    let x0 = run.component_x0();
    let x1 = run.component_x1();
    while *cursor < row.len() && row[*cursor].component_x1().saturating_add(gap) < x0 {
        *cursor += 1;
    }
    if *cursor >= row.len() {
        return false;
    }
    let candidate = row[*cursor];
    candidate.component_x0() <= x1.saturating_add(gap)
        && candidate.component_x1().saturating_add(gap) >= x0
}

impl Default for ThresholdActiveCellBandRunBuilder {
    fn default() -> Self {
        Self::new(ThresholdActiveCellBandRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            min_mixed_cell_range: 0,
            min_dark_pixels: 0,
            pack_full_spans: false,
            merge_gap: 0,
            group: ThresholdActiveCellGroupConfig::default(),
        })
    }
}

impl ThresholdActiveCellBandEntryRunBuilder {
    pub fn new(config: ThresholdActiveCellBandEntryRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellBandEntryRunBuildConfig {
        self.config
    }

    pub fn build<R: ComponentRunSpanFromEntry>(
        &self,
        args: ThresholdActiveCellBandEntryRunBuildArgs<'_>,
        scratch: &mut ThresholdActiveCellBandEntryRunBuildScratch<R>,
    ) -> EidosResult<ThresholdActiveCellBandEntryRunBuildReport> {
        let report =
            ThresholdActiveCellBandRunBuilder::new(self.config).build(args, &mut scratch.band)?;
        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .band
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.band.row_offsets.as_slice());
        scratch.active_cells.clear();
        scratch
            .active_cells
            .extend_from_slice(scratch.band.active_cells.as_slice());
        Ok(report)
    }
}

impl Default for ThresholdActiveCellBandEntryRunBuilder {
    fn default() -> Self {
        Self::new(ThresholdActiveCellBandEntryRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            min_mixed_cell_range: 0,
            min_dark_pixels: 0,
            pack_full_spans: false,
            merge_gap: 0,
            group: ThresholdActiveCellGroupConfig::default(),
        })
    }
}

impl ThresholdActiveCellBandEntryRunLabeler {
    pub fn new(config: ThresholdActiveCellBandEntryRunLabelConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdActiveCellBandEntryRunLabelConfig {
        self.config
    }

    pub fn build_label<R, W>(
        &self,
        mut args: ThresholdActiveCellBandEntryRunLabelArgs<'_, R>,
        scratch: &mut ThresholdActiveCellBandEntryRunLabelScratch<R, W>,
    ) -> EidosResult<ThresholdActiveCellBandEntryRunLabelReport>
    where
        R: ComponentRunSpanMutEntry + ComponentRunSpanFromEntry,
        W: ComponentRowRunEntry,
    {
        if threshold_active_cell_stream_label_rows_enabled()
            && self.config.strategy == ThresholdActiveCellBandEntryRunLabelStrategy::InPlace
            && (run_support_filter_config().is_none()
                || threshold_active_cell_stream_support_filter_enabled())
        {
            let mut sink = ();
            return self.build_label_streaming_with_events(args, scratch, &mut sink);
        }

        let run_report = ThresholdActiveCellBandRunBuilder::new(self.config.run).build(
            ThresholdActiveCellBandEntryRunBuildArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: args.y_start,
                y_end: args.y_end,
                active_cells: args.active_cells,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.run.band,
        )?;

        args.runs.clear();
        args.runs.extend(
            scratch
                .run
                .band
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.run.band.row_offsets.as_slice());
        if let Some(active_cells_out) = args.active_cells_out.as_deref_mut() {
            active_cells_out.clear();
            active_cells_out.extend_from_slice(scratch.run.band.active_cells.as_slice());
        }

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

        scratch.previous_runs.clear();
        scratch.current_runs.clear();

        let row_count = args.y_end.saturating_sub(args.y_start);
        for row_index in 0..row_count {
            let y = args.y_start.saturating_add(row_index);
            let row_end = args
                .row_offsets
                .get(row_index + 1)
                .copied()
                .unwrap_or(args.runs.len())
                .min(args.runs.len());
            let row_start = args
                .row_offsets
                .get(row_index)
                .copied()
                .unwrap_or(row_end)
                .min(args.runs.len());
            let (prev_row_start, prev_row_end) = if row_index == 0 {
                (row_start, row_start)
            } else {
                (
                    args.row_offsets
                        .get(row_index - 1)
                        .copied()
                        .unwrap_or(row_start)
                        .min(args.runs.len()),
                    row_start,
                )
            };
            if row_start == row_end && prev_row_start == prev_row_end {
                continue;
            }
            let runs_through_current_row = &mut args.runs[..row_end];
            match self.config.strategy {
                ThresholdActiveCellBandEntryRunLabelStrategy::Window => {
                    ComponentRunEntryWindowRowLabeler::new(self.config.label).apply(
                        ComponentRunEntryWindowRowLabelArgs {
                            runs: runs_through_current_row,
                            row_offsets: args.row_offsets.as_slice(),
                            y,
                            y_start: args.y_start,
                            previous_runs: &mut scratch.previous_runs,
                            current_runs: &mut scratch.current_runs,
                            parent: args.parent,
                            x0: args.x0.as_deref_mut(),
                            y0: args.y0.as_deref_mut(),
                            x1: args.x1.as_deref_mut(),
                            y1: args.y1.as_deref_mut(),
                            pixels: args.pixels.as_deref_mut(),
                        },
                        &mut scratch.window_label,
                    )?;
                }
                ThresholdActiveCellBandEntryRunLabelStrategy::InPlace => {
                    ComponentRunEntryInPlaceRowLabeler::new(self.config.label).apply(
                        ComponentRunEntryInPlaceRowLabelArgs {
                            runs: runs_through_current_row,
                            row_offsets: args.row_offsets.as_slice(),
                            y,
                            y_start: args.y_start,
                            parent: args.parent,
                            x0: args.x0.as_deref_mut(),
                            y0: args.y0.as_deref_mut(),
                            x1: args.x1.as_deref_mut(),
                            y1: args.y1.as_deref_mut(),
                            pixels: args.pixels.as_deref_mut(),
                        },
                        &mut scratch.in_place_label,
                    )?;
                }
            }
        }

        Ok(ThresholdActiveCellBandEntryRunLabelReport {
            mask_pixels: run_report.mask_pixel_count,
            run_count: args.runs.len(),
            pre_filter_run_count: run_report.pre_filter_run_count,
            support_filter_dropped_runs: run_report.support_filter_dropped_runs,
            support_filter_dropped_pixels: run_report.support_filter_dropped_pixels,
            row_count: run_report.row_count,
            active_cell_count: run_report.active_cell_count,
            full_cell_count: run_report.full_cell_count,
            partial_cell_count: run_report.partial_cell_count,
            label_count: args.parent.len(),
            same_candidate_rows: 0,
            same_hit_rows: 0,
            same_hit_runs: 0,
            label_new_count: 0,
            label_union_count: 0,
            label_find_count: 0,
            label_previous_scan_count: 0,
            label_overlap_count: 0,
            label_bound_update_count: 0,
            empty_active_band_skip_count: 0,
            empty_active_row_skip_count: 0,
            select_us: 0.0,
            row_emit_us: 0.0,
            row_label_us: 0.0,
            slab_clear_us: run_report.slab_clear_us,
            slab_cell_fill_us: run_report.slab_cell_fill_us,
            slab_bit_read_us: run_report.slab_bit_read_us,
            slab_run_push_us: run_report.slab_run_push_us,
            slab_profile_us: run_report.slab_profile_us,
            slab_cell_fill_unaccounted_us: run_report.slab_cell_fill_unaccounted_us,
            slab_scan_us: run_report.slab_scan_us,
            emit_profile: run_report.emit_profile,
        })
    }

    pub fn build_label_with_events<R, W, S>(
        &self,
        args: ThresholdActiveCellBandEntryRunLabelArgs<'_, R>,
        scratch: &mut ThresholdActiveCellBandEntryRunLabelScratch<R, W>,
        sink: &mut S,
    ) -> EidosResult<ThresholdActiveCellBandEntryRunLabelReport>
    where
        R: ComponentRunSpanMutEntry + ComponentRunSpanFromEntry,
        W: ComponentRowRunEntry,
        S: ComponentRunLabelEventSink,
    {
        if threshold_active_cell_stream_label_rows_enabled()
            && self.config.strategy == ThresholdActiveCellBandEntryRunLabelStrategy::InPlace
            && (run_support_filter_config().is_none()
                || threshold_active_cell_stream_support_filter_enabled())
        {
            return self.build_label_streaming_with_events(args, scratch, sink);
        }

        self.build_label(args, scratch)
    }

    fn build_label_streaming_with_events<R, W, S>(
        &self,
        mut args: ThresholdActiveCellBandEntryRunLabelArgs<'_, R>,
        scratch: &mut ThresholdActiveCellBandEntryRunLabelScratch<R, W>,
        sink: &mut S,
    ) -> EidosResult<ThresholdActiveCellBandEntryRunLabelReport>
    where
        R: ComponentRunSpanMutEntry + ComponentRunSpanFromEntry,
        W: ComponentRowRunEntry,
        S: ComponentRunLabelEventSink,
    {
        let run_config = self.config.run;
        if run_config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell streaming labeler tile size is smaller than two",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell streaming labeler row range is outside frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "threshold active-cell streaming labeler gray source is smaller than frame",
            });
        }

        args.runs.clear();
        args.row_offsets
            .resize(args.y_end.saturating_sub(args.y_start) + 1, 0);
        args.parent.clear();
        if let Some(active_cells_out) = args.active_cells_out.as_deref_mut() {
            active_cells_out.clear();
        }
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

        let selector = ThresholdActiveCellSelector::new(ThresholdActiveCellSelectConfig {
            tile_size: run_config.tile_size,
            threshold: run_config.threshold,
            min_range: run_config.min_range,
            min_mixed_cell_range: run_config.min_mixed_cell_range,
            pack_full_spans: run_config.pack_full_spans,
        });
        let grouper = ThresholdActiveCellGrouper::new(run_config.group);
        let profile_row_stages = threshold_active_cell_stream_profile_enabled();
        let profile_emit_detail = threshold_active_cell_emit_detail_profile_enabled();
        #[cfg(feature = "threshold-substage-timing")]
        let packed_mask_probe_iters = threshold_active_cell_packed_mask_probe_iters();
        #[cfg(feature = "threshold-substage-timing")]
        let packed_replay_probe_iters = threshold_active_cell_packed_replay_probe_iters();
        #[cfg(feature = "threshold-substage-timing")]
        let packed_plan_probe_iters = threshold_active_cell_packed_plan_probe_iters();
        #[cfg(feature = "threshold-substage-timing")]
        let packed_word_probe_iters = threshold_active_cell_packed_word_probe_iters();
        #[cfg(feature = "threshold-substage-timing")]
        let packed_word_verify = threshold_active_cell_packed_word_verify_enabled();
        let row_emit_config = ThresholdActiveCellRowRunEmitConfig::with_env_gates(
            run_config.merge_gap,
            direct_skip_run_mask_pixel_counts_enabled(),
            profile_emit_detail,
        );
        let row_labeler = ComponentRunEntryInPlaceRowLabeler::new(self.config.label);
        let stream_support_filter = threshold_active_cell_stream_support_filter_enabled()
            .then(run_support_filter_config)
            .flatten();
        let use_range_label = direct_label_range_apply_enabled() && core::mem::size_of::<S>() == 0;
        let use_known_label_ranges = use_range_label && direct_fused_known_label_ranges_enabled();
        let online_label = self.config.label.online;
        let use_specialized_known_label = use_known_label_ranges
            && direct_specialized_known_label_enabled()
            && self.config.label.mode == ComponentRunBufferedRowLabelMode::Reuse
            && online_label.merge_gap == 0
            && online_label.reuse_identical_previous_row
            && !online_label.resolve_first_previous_label
            && args.x0.is_none()
            && args.y0.is_none()
            && args.x1.is_none()
            && args.y1.is_none()
            && args.pixels.is_none();
        let group_partial_cells =
            run_config.group.quad_partial_cells || run_config.group.pair_partial_cells;
        let select_directly_into_output = args.active_cells_out.is_some()
            && stream_support_filter.is_none()
            && run_config.min_dark_pixels == 0;
        if stream_support_filter.is_some() {
            scratch.stream_support_prev_prev_runs.clear();
            scratch.stream_support_prev_runs.clear();
            scratch.stream_support_curr_runs.clear();
        }

        let shift = run_config.tile_size / 2;
        let mut report = ThresholdActiveCellBandEntryRunLabelReport::default();
        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = y0.saturating_add(shift).min(args.y_end);
            let cell_row = y0 / shift;
            let select_start = row_threshold_profile_start(profile_row_stages);
            let select_args = ThresholdActiveCellSelectArgs {
                width: args.width,
                height: args.height,
                cell_row,
                active_cells: args.active_cells,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            };
            let mut direct_active_range = None;
            let select_report = if select_directly_into_output {
                let active_cells_out = args
                    .active_cells_out
                    .as_deref_mut()
                    .expect("direct active-cell selection requires output storage");
                let (range, report) = selector.select_append(select_args, active_cells_out)?;
                if group_partial_cells {
                    let _ = grouper.apply(
                        ThresholdActiveCellGroupArgs {
                            active_cells: &mut active_cells_out[range.clone()],
                        },
                        &mut scratch.run.band.group,
                    )?;
                }
                direct_active_range = Some(range);
                report
            } else {
                let report = selector.select(select_args, &mut scratch.run.band.selector)?;
                if run_config.min_dark_pixels > 0 {
                    scratch.run.band.selector.active_cells.retain(|cell| {
                        count_rect_threshold_pixels(
                            args.gray,
                            args.width,
                            usize::from(cell.x0),
                            usize::from(cell.x1).min(args.width),
                            y0,
                            y1,
                            cell.cutoff,
                            run_config.min_dark_pixels,
                        )
                    });
                }
                if run_config.group.quad_partial_cells || run_config.group.pair_partial_cells {
                    let _ = grouper.apply(
                        ThresholdActiveCellGroupArgs {
                            active_cells: scratch.run.band.selector.active_cells.as_mut_slice(),
                        },
                        &mut scratch.run.band.group,
                    )?;
                }
                if let Some(active_cells_out) = args.active_cells_out.as_deref_mut() {
                    active_cells_out
                        .extend_from_slice(scratch.run.band.selector.active_cells.as_slice());
                }
                report
            };

            report.active_cell_count = report
                .active_cell_count
                .saturating_add(select_report.active_cell_count);
            report.full_cell_count = report
                .full_cell_count
                .saturating_add(select_report.full_cell_count);
            report.partial_cell_count = report
                .partial_cell_count
                .saturating_add(select_report.partial_cell_count);
            let active_cells_for_band = if let Some(range) = direct_active_range.as_ref() {
                let active_cells_out = args
                    .active_cells_out
                    .as_ref()
                    .expect("direct active-cell selection requires output storage");
                &active_cells_out[range.clone()]
            } else {
                scratch.run.band.selector.active_cells.as_slice()
            };
            row_threshold_profile_add(&mut report.select_us, select_start);

            if let Some(filter_config) = stream_support_filter
                && threshold_active_cell_slab_support_filter_enabled()
                && threshold_active_cell_slab_emit_rows_enabled()
            {
                let emit_start = row_threshold_profile_start(profile_row_stages);
                let slab_report = emit_threshold_active_cell_slab_run_entries(
                    row_emit_config,
                    Some(filter_config),
                    args.gray,
                    args.width,
                    y0,
                    y1,
                    active_cells_for_band,
                    args.y_start,
                    args.row_offsets.as_mut_slice(),
                    &mut scratch.run.band.row_emit.row_marker,
                    &mut scratch.slab_rows,
                    &mut scratch.slab_pending,
                    args.runs,
                )?;
                row_threshold_profile_add(&mut report.row_emit_us, emit_start);
                report.mask_pixels = report.mask_pixels.saturating_add(slab_report.pixel_count);
                report.pre_filter_run_count = report
                    .pre_filter_run_count
                    .saturating_add(slab_report.run_count);
                if profile_row_stages {
                    report.slab_clear_us += slab_report.slab_clear_us;
                    report.slab_cell_fill_us += slab_report.slab_cell_fill_us;
                    report.slab_bit_read_us += slab_report.slab_bit_read_us;
                    report.slab_run_push_us += slab_report.slab_run_push_us;
                    report.slab_profile_us += slab_report.slab_profile_us;
                    report.slab_cell_fill_unaccounted_us +=
                        slab_report.slab_cell_fill_unaccounted_us;
                    report.slab_scan_us += slab_report.slab_scan_us;
                    report.emit_profile.add_assign(slab_report.emit_profile);
                }
                report.support_filter_dropped_runs = report
                    .support_filter_dropped_runs
                    .saturating_add(slab_report.support_filter_dropped_runs);
                report.support_filter_dropped_pixels = report
                    .support_filter_dropped_pixels
                    .saturating_add(slab_report.support_filter_dropped_pixels);
                report.row_count = report.row_count.saturating_add(y1.saturating_sub(y0));
                let label_start = row_threshold_profile_start(profile_row_stages);
                for y in y0..y1 {
                    let row_index = y.saturating_sub(args.y_start);
                    let row_end = args
                        .row_offsets
                        .get(row_index + 1)
                        .copied()
                        .unwrap_or(args.runs.len())
                        .min(args.runs.len());
                    let row_start = args
                        .row_offsets
                        .get(row_index)
                        .copied()
                        .unwrap_or(row_end)
                        .min(row_end);
                    if row_start < row_end {
                        let label_report =
                            if use_range_label && row_index + 1 < args.row_offsets.len() {
                                let (prev_row_start, prev_row_end) = if row_index == 0 {
                                    (row_start, row_start)
                                } else {
                                    (
                                        args.row_offsets[row_index - 1].min(args.runs.len()),
                                        args.row_offsets[row_index].min(args.runs.len()),
                                    )
                                };
                                let label_args = ComponentRunEntryInPlaceRowLabelRangeArgs {
                                    runs: args.runs.as_mut_slice(),
                                    row_start,
                                    row_end,
                                    prev_row_start,
                                    prev_row_end,
                                    parent: args.parent,
                                    x0: args.x0.as_deref_mut(),
                                    y0: args.y0.as_deref_mut(),
                                    x1: args.x1.as_deref_mut(),
                                    y1: args.y1.as_deref_mut(),
                                    pixels: args.pixels.as_deref_mut(),
                                };
                                row_labeler.apply_ranges(label_args, &mut scratch.in_place_label)?
                            } else {
                                apply_in_place_row_label_maybe_events(
                                    &row_labeler,
                                    ComponentRunEntryInPlaceRowLabelArgs {
                                        runs: args.runs.as_mut_slice(),
                                        row_offsets: args.row_offsets.as_slice(),
                                        y,
                                        y_start: args.y_start,
                                        parent: args.parent,
                                        x0: args.x0.as_deref_mut(),
                                        y0: args.y0.as_deref_mut(),
                                        x1: args.x1.as_deref_mut(),
                                        y1: args.y1.as_deref_mut(),
                                        pixels: args.pixels.as_deref_mut(),
                                    },
                                    &mut scratch.in_place_label,
                                    sink,
                                )?
                            };
                        add_row_label_report(&mut report, label_report);
                    }
                }
                row_threshold_profile_add(&mut report.row_label_us, label_start);
                y0 = y1;
                continue;
            }

            if stream_support_filter.is_none() && threshold_active_cell_slab_bitset_rows_enabled() {
                if threshold_active_cell_empty_band_skip_enabled()
                    && active_cells_for_band.is_empty()
                {
                    skip_empty_active_cell_band(
                        args.row_offsets.as_mut_slice(),
                        args.runs.len(),
                        args.y_start,
                        y0,
                        y1,
                        &mut report,
                    );
                    y0 = y1;
                    continue;
                }
                let emit_start = row_threshold_profile_start(profile_row_stages);
                let hybrid_max_active = threshold_active_cell_slab_bitset_hybrid_max_active_cells();
                let bitmaskable_max_active =
                    threshold_active_cell_planned_bitmaskable_max_active_cells();
                let use_planned_active_cell_emit = should_use_planned_active_cell_emit(
                    active_cells_for_band,
                    args.width,
                    row_emit_config.single8_bitmask,
                    hybrid_max_active,
                    bitmaskable_max_active,
                );
                if use_planned_active_cell_emit
                    && threshold_active_cell_fuse_planned_row_label_enabled()
                {
                    let row_count = y1.saturating_sub(y0);
                    let run_start = args.runs.len();
                    let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
                        merge_gap: row_emit_config.merge_gap,
                    });
                    let mut planned_report = ThresholdActiveCellRowRunEmitReport::default();
                    let use_packed_plan16 = threshold_active_cell_packed_plan16_enabled()
                        && active_cells_for_band.len() <= u16::MAX as usize;
                    if use_packed_plan16 {
                        prepare_planned_active_cell_row_emit_plan(
                            row_emit_config,
                            args.gray,
                            args.width,
                            y0,
                            active_cells_for_band,
                            &mut scratch.packed_planned_row_emit_ops,
                            &mut planned_report,
                        );
                        #[cfg(feature = "threshold-substage-timing")]
                        if packed_plan_probe_iters != 0 {
                            let mut probe_report = ThresholdActiveCellRowRunEmitReport::default();
                            let mut checksum = 0usize;
                            for _ in 0..packed_plan_probe_iters {
                                prepare_planned_active_cell_row_emit_plan(
                                    row_emit_config,
                                    core::hint::black_box(args.gray),
                                    args.width,
                                    y0,
                                    active_cells_for_band,
                                    &mut scratch.packed_plan_probe_ops,
                                    &mut probe_report,
                                );
                                checksum = checksum
                                    .wrapping_add(scratch.packed_plan_probe_ops.len())
                                    .wrapping_add(probe_report.pixel_count)
                                    .wrapping_add(probe_report.partial_cell_count);
                            }
                            core::hint::black_box(checksum);
                        }
                    } else {
                        prepare_planned_active_cell_row_emit_plan(
                            row_emit_config,
                            args.gray,
                            args.width,
                            y0,
                            active_cells_for_band,
                            &mut scratch.planned_row_emit_ops,
                            &mut planned_report,
                        );
                    }
                    row_threshold_profile_add(&mut report.row_emit_us, emit_start);

                    let bitmask_reader = RowThresholdBitmask16Reader::default();
                    let mut bitmask_scratch = RowThresholdBitmask16Scratch;
                    let wide_reader = RowThresholdBitmaskWideReader::default();
                    let mut wide_scratch = RowThresholdBitmaskWideScratch::default();
                    let mut previous_label_row_start = 0usize;
                    let mut previous_label_row_end = 0usize;
                    for local_row_index in 0..row_count {
                        let y = y0 + local_row_index;
                        let row_index = y.saturating_sub(args.y_start);
                        let row_start = args.runs.len();
                        if row_index < args.row_offsets.len() {
                            args.row_offsets[row_index] = row_start;
                        }
                        let row_emit_start = row_threshold_profile_start(profile_row_stages);
                        if use_packed_plan16 {
                            emit_packed_planned_active_cell_row_entries(
                                row_emit_config,
                                args.gray,
                                args.width,
                                active_cells_for_band,
                                scratch.packed_planned_row_emit_ops.as_slice(),
                                y,
                                local_row_index,
                                &bitmask_reader,
                                &mut bitmask_scratch,
                                &wide_reader,
                                &mut wide_scratch,
                                &row_marker,
                                &mut scratch.run.band.row_emit.row_marker,
                                args.runs,
                                &mut planned_report,
                            );
                        } else {
                            emit_planned_active_cell_row_entries(
                                row_emit_config,
                                args.gray,
                                args.width,
                                active_cells_for_band,
                                scratch.planned_row_emit_ops.as_slice(),
                                y,
                                local_row_index,
                                &bitmask_reader,
                                &mut bitmask_scratch,
                                &wide_reader,
                                &mut wide_scratch,
                                &row_marker,
                                &mut scratch.run.band.row_emit.row_marker,
                                args.runs,
                                &mut planned_report,
                            );
                        }
                        row_threshold_profile_add(&mut report.row_emit_us, row_emit_start);
                        let row_end = args.runs.len();
                        if row_index + 1 < args.row_offsets.len() {
                            args.row_offsets[row_index + 1] = row_end;
                        }

                        let label_start = row_threshold_profile_start(profile_row_stages);
                        if row_start < row_end {
                            let label_report = if use_known_label_ranges
                                && row_index + 1 < args.row_offsets.len()
                            {
                                let (prev_row_start, prev_row_end) = if row_index == 0 {
                                    (row_start, row_start)
                                } else if local_row_index == 0 {
                                    (
                                        args.row_offsets[row_index - 1].min(row_start),
                                        args.row_offsets[row_index].min(row_start),
                                    )
                                } else {
                                    (previous_label_row_start, previous_label_row_end)
                                };
                                if use_specialized_known_label {
                                    row_labeler.apply_ranges_reuse_raw_gap0(
                                        ComponentRunEntryInPlaceRowLabelRangeArgs {
                                            runs: args.runs.as_mut_slice(),
                                            row_start,
                                            row_end,
                                            prev_row_start,
                                            prev_row_end,
                                            parent: args.parent,
                                            x0: None,
                                            y0: None,
                                            x1: None,
                                            y1: None,
                                            pixels: None,
                                        },
                                    )?
                                } else {
                                    row_labeler.apply_ranges(
                                        ComponentRunEntryInPlaceRowLabelRangeArgs {
                                            runs: args.runs.as_mut_slice(),
                                            row_start,
                                            row_end,
                                            prev_row_start,
                                            prev_row_end,
                                            parent: args.parent,
                                            x0: args.x0.as_deref_mut(),
                                            y0: args.y0.as_deref_mut(),
                                            x1: args.x1.as_deref_mut(),
                                            y1: args.y1.as_deref_mut(),
                                            pixels: args.pixels.as_deref_mut(),
                                        },
                                        &mut scratch.in_place_label,
                                    )?
                                }
                            } else {
                                apply_in_place_row_label_maybe_events(
                                    &row_labeler,
                                    ComponentRunEntryInPlaceRowLabelArgs {
                                        runs: args.runs.as_mut_slice(),
                                        row_offsets: args.row_offsets.as_slice(),
                                        y,
                                        y_start: args.y_start,
                                        parent: args.parent,
                                        x0: args.x0.as_deref_mut(),
                                        y0: args.y0.as_deref_mut(),
                                        x1: args.x1.as_deref_mut(),
                                        y1: args.y1.as_deref_mut(),
                                        pixels: args.pixels.as_deref_mut(),
                                    },
                                    &mut scratch.in_place_label,
                                    sink,
                                )?
                            };
                            add_row_label_report(&mut report, label_report);
                        }
                        row_threshold_profile_add(&mut report.row_label_us, label_start);
                        previous_label_row_start = row_start;
                        previous_label_row_end = row_end;
                    }

                    #[cfg(feature = "threshold-substage-timing")]
                    if use_packed_plan16 && packed_mask_probe_iters != 0 {
                        let mut checksum = 0x9e37_79b9_7f4a_7c15u64;
                        for iteration in 0..packed_mask_probe_iters {
                            for local_row_index in 0..row_count {
                                checksum = core::hint::black_box(
                                    probe_packed_planned_active_cell_row_masks(
                                        core::hint::black_box(args.gray),
                                        args.width,
                                        active_cells_for_band,
                                        scratch.packed_planned_row_emit_ops.as_slice(),
                                        y0 + local_row_index,
                                        local_row_index,
                                        checksum ^ iteration as u64,
                                    ),
                                );
                            }
                        }
                        core::hint::black_box(checksum);
                    }

                    #[cfg(feature = "threshold-substage-timing")]
                    if use_packed_plan16 && packed_replay_probe_iters != 0 {
                        let band_run_count = args.runs.len().saturating_sub(run_start);
                        let mut probe_runs = Vec::<R>::with_capacity(band_run_count);
                        let mut probe_report = ThresholdActiveCellRowRunEmitReport::default();
                        let probe_bitmask_reader = RowThresholdBitmask16Reader::default();
                        let mut probe_bitmask_scratch = RowThresholdBitmask16Scratch;
                        let probe_wide_reader = RowThresholdBitmaskWideReader::default();
                        let mut probe_wide_scratch = RowThresholdBitmaskWideScratch::default();
                        let probe_row_marker =
                            RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
                                merge_gap: row_emit_config.merge_gap,
                            });
                        let mut probe_row_marker_scratch = RowThresholdRunMarkScratch;
                        let mut checksum = 0usize;
                        for _ in 0..packed_replay_probe_iters {
                            probe_runs.clear();
                            for local_row_index in 0..row_count {
                                emit_packed_planned_active_cell_row_entries(
                                    row_emit_config,
                                    args.gray,
                                    args.width,
                                    active_cells_for_band,
                                    scratch.packed_planned_row_emit_ops.as_slice(),
                                    y0 + local_row_index,
                                    local_row_index,
                                    &probe_bitmask_reader,
                                    &mut probe_bitmask_scratch,
                                    &probe_wide_reader,
                                    &mut probe_wide_scratch,
                                    &probe_row_marker,
                                    &mut probe_row_marker_scratch,
                                    &mut probe_runs,
                                    &mut probe_report,
                                );
                            }
                            checksum ^= core::hint::black_box(probe_runs.len());
                        }
                        core::hint::black_box(checksum);
                    }

                    #[cfg(feature = "threshold-substage-timing")]
                    if use_packed_plan16 && (packed_word_probe_iters != 0 || packed_word_verify) {
                        let words_per_row = args.width.div_ceil(64);
                        scratch.slab_words.resize(words_per_row, 0);
                        let word_bitmask_reader = RowThresholdBitmask16Reader::default();
                        let mut word_bitmask_scratch = RowThresholdBitmask16Scratch;
                        let word_wide_reader = RowThresholdBitmaskWideReader::default();
                        let mut word_wide_scratch = RowThresholdBitmaskWideScratch::default();

                        if packed_word_verify {
                            let mut word_runs =
                                Vec::<R>::with_capacity(args.runs.len().saturating_sub(run_start));
                            for local_row_index in 0..row_count {
                                scratch.slab_words.fill(0);
                                let y = y0 + local_row_index;
                                emit_packed_planned_active_cell_row_words(
                                    args.gray,
                                    args.width,
                                    active_cells_for_band,
                                    scratch.packed_planned_row_emit_ops.as_slice(),
                                    y,
                                    local_row_index,
                                    &word_bitmask_reader,
                                    &mut word_bitmask_scratch,
                                    &word_wide_reader,
                                    &mut word_wide_scratch,
                                    scratch.slab_words.as_mut_slice(),
                                );
                                let mut pending = None;
                                scan_slab_bitset_row_into_runs(
                                    scratch.slab_words.as_slice(),
                                    0,
                                    args.width,
                                    y,
                                    row_emit_config.merge_gap,
                                    &mut pending,
                                    &mut word_runs,
                                );
                                flush_pending_component_run_entry(&mut word_runs, y, &mut pending);
                            }
                            let direct_runs = &args.runs[run_start..];
                            if direct_runs.len() != word_runs.len()
                                || direct_runs.iter().zip(&word_runs).any(|(direct, word)| {
                                    direct.component_y() != word.component_y()
                                        || direct.component_x0() != word.component_x0()
                                        || direct.component_x1() != word.component_x1()
                                })
                            {
                                return Err(EidosError::InvalidFrameDescriptor {
                                    reason: "packed word shadow differs from direct run replay",
                                });
                            }
                        }

                        let mut checksum = 0u64;
                        for _ in 0..packed_word_probe_iters {
                            for local_row_index in 0..row_count {
                                scratch.slab_words.fill(0);
                                emit_packed_planned_active_cell_row_words(
                                    core::hint::black_box(args.gray),
                                    args.width,
                                    active_cells_for_band,
                                    scratch.packed_planned_row_emit_ops.as_slice(),
                                    y0 + local_row_index,
                                    local_row_index,
                                    &word_bitmask_reader,
                                    &mut word_bitmask_scratch,
                                    &word_wide_reader,
                                    &mut word_wide_scratch,
                                    scratch.slab_words.as_mut_slice(),
                                );
                                for word in scratch.slab_words.iter().copied() {
                                    checksum = checksum.rotate_left(7) ^ word;
                                }
                            }
                        }
                        core::hint::black_box(checksum);
                    }

                    planned_report.run_count = args.runs.len().saturating_sub(run_start);
                    if row_emit_config.profile_emit {
                        planned_report.emit_profile.band_rows = row_count;
                        planned_report.emit_profile.active_cells = active_cells_for_band.len();
                        planned_report.emit_profile.max_active_cells = active_cells_for_band.len();
                        planned_report.emit_profile.planned_bands =
                            planned_report.emit_profile.planned_bands.saturating_add(1);
                        planned_report.emit_profile.planned_active_cells = planned_report
                            .emit_profile
                            .planned_active_cells
                            .saturating_add(active_cells_for_band.len());
                        planned_report.emit_profile.planned_row_runs = planned_report
                            .emit_profile
                            .planned_row_runs
                            .saturating_add(planned_report.run_count);
                        planned_report.emit_profile.slab_vec_bands =
                            planned_report.emit_profile.slab_vec_bands.saturating_add(1);
                        planned_report.emit_profile.slab_vec_active_cells = planned_report
                            .emit_profile
                            .slab_vec_active_cells
                            .saturating_add(active_cells_for_band.len());
                        planned_report.emit_profile.slab_vec_row_runs = planned_report
                            .emit_profile
                            .slab_vec_row_runs
                            .saturating_add(planned_report.run_count);
                        planned_report.emit_profile.observe_band_bucket(
                            active_cells_for_band.len(),
                            planned_report.run_count,
                        );
                    }
                    report.mask_pixels = report
                        .mask_pixels
                        .saturating_add(planned_report.pixel_count);
                    report.pre_filter_run_count = report
                        .pre_filter_run_count
                        .saturating_add(planned_report.run_count);
                    if profile_row_stages {
                        report.slab_clear_us += planned_report.slab_clear_us;
                        report.slab_cell_fill_us += planned_report.slab_cell_fill_us;
                        report.slab_bit_read_us += planned_report.slab_bit_read_us;
                        report.slab_run_push_us += planned_report.slab_run_push_us;
                        report.slab_profile_us += planned_report.slab_profile_us;
                        report.slab_cell_fill_unaccounted_us +=
                            planned_report.slab_cell_fill_unaccounted_us;
                        report.slab_scan_us += planned_report.slab_scan_us;
                    }
                    if row_emit_config.profile_emit {
                        report.emit_profile.add_assign(planned_report.emit_profile);
                    }
                    report.row_count = report.row_count.saturating_add(row_count);
                    y0 = y1;
                    continue;
                }

                let slab_report = if use_planned_active_cell_emit {
                    emit_threshold_active_cell_planned_row_run_entries(
                        row_emit_config,
                        args.gray,
                        args.width,
                        y0,
                        y1,
                        active_cells_for_band,
                        args.y_start,
                        args.row_offsets.as_mut_slice(),
                        &mut scratch.run.band.row_emit.row_marker,
                        &mut scratch.planned_row_emit_ops,
                        args.runs,
                    )?
                } else {
                    emit_threshold_active_cell_slab_bitset_run_entries(
                        row_emit_config,
                        args.gray,
                        args.width,
                        y0,
                        y1,
                        active_cells_for_band,
                        args.y_start,
                        args.row_offsets.as_mut_slice(),
                        &mut scratch.run.band.row_emit.row_marker,
                        &mut scratch.slab_words,
                        &mut scratch.slab_dirty_words,
                        &mut scratch.slab_row_nonzero,
                        &mut scratch.slab_dirty_shape,
                        args.runs,
                    )?
                };
                row_threshold_profile_add(&mut report.row_emit_us, emit_start);
                report.mask_pixels = report.mask_pixels.saturating_add(slab_report.pixel_count);
                report.pre_filter_run_count = report
                    .pre_filter_run_count
                    .saturating_add(slab_report.run_count);
                if profile_row_stages {
                    report.slab_clear_us += slab_report.slab_clear_us;
                    report.slab_cell_fill_us += slab_report.slab_cell_fill_us;
                    report.slab_bit_read_us += slab_report.slab_bit_read_us;
                    report.slab_run_push_us += slab_report.slab_run_push_us;
                    report.slab_profile_us += slab_report.slab_profile_us;
                    report.slab_cell_fill_unaccounted_us +=
                        slab_report.slab_cell_fill_unaccounted_us;
                    report.slab_scan_us += slab_report.slab_scan_us;
                    report.emit_profile.add_assign(slab_report.emit_profile);
                }
                report.row_count = report.row_count.saturating_add(y1.saturating_sub(y0));
                let label_start = row_threshold_profile_start(profile_row_stages);
                for y in y0..y1 {
                    let row_index = y.saturating_sub(args.y_start);
                    let row_end = args
                        .row_offsets
                        .get(row_index + 1)
                        .copied()
                        .unwrap_or(args.runs.len())
                        .min(args.runs.len());
                    let row_start = args
                        .row_offsets
                        .get(row_index)
                        .copied()
                        .unwrap_or(row_end)
                        .min(row_end);
                    if row_start < row_end {
                        let label_report =
                            if use_range_label && row_index + 1 < args.row_offsets.len() {
                                let (prev_row_start, prev_row_end) = if row_index == 0 {
                                    (row_start, row_start)
                                } else {
                                    (
                                        args.row_offsets[row_index - 1].min(args.runs.len()),
                                        args.row_offsets[row_index].min(args.runs.len()),
                                    )
                                };
                                row_labeler.apply_ranges(
                                    ComponentRunEntryInPlaceRowLabelRangeArgs {
                                        runs: args.runs.as_mut_slice(),
                                        row_start,
                                        row_end,
                                        prev_row_start,
                                        prev_row_end,
                                        parent: args.parent,
                                        x0: args.x0.as_deref_mut(),
                                        y0: args.y0.as_deref_mut(),
                                        x1: args.x1.as_deref_mut(),
                                        y1: args.y1.as_deref_mut(),
                                        pixels: args.pixels.as_deref_mut(),
                                    },
                                    &mut scratch.in_place_label,
                                )?
                            } else {
                                apply_in_place_row_label_maybe_events(
                                    &row_labeler,
                                    ComponentRunEntryInPlaceRowLabelArgs {
                                        runs: args.runs.as_mut_slice(),
                                        row_offsets: args.row_offsets.as_slice(),
                                        y,
                                        y_start: args.y_start,
                                        parent: args.parent,
                                        x0: args.x0.as_deref_mut(),
                                        y0: args.y0.as_deref_mut(),
                                        x1: args.x1.as_deref_mut(),
                                        y1: args.y1.as_deref_mut(),
                                        pixels: args.pixels.as_deref_mut(),
                                    },
                                    &mut scratch.in_place_label,
                                    sink,
                                )?
                            };
                        add_row_label_report(&mut report, label_report);
                    }
                }
                row_threshold_profile_add(&mut report.row_label_us, label_start);
                y0 = y1;
                continue;
            }

            if stream_support_filter.is_none() && threshold_active_cell_slab_emit_rows_enabled() {
                let emit_start = row_threshold_profile_start(profile_row_stages);
                let slab_report = emit_threshold_active_cell_slab_run_entries(
                    row_emit_config,
                    None,
                    args.gray,
                    args.width,
                    y0,
                    y1,
                    active_cells_for_band,
                    args.y_start,
                    args.row_offsets.as_mut_slice(),
                    &mut scratch.run.band.row_emit.row_marker,
                    &mut scratch.slab_rows,
                    &mut scratch.slab_pending,
                    args.runs,
                )?;
                row_threshold_profile_add(&mut report.row_emit_us, emit_start);
                report.mask_pixels = report.mask_pixels.saturating_add(slab_report.pixel_count);
                report.pre_filter_run_count = report
                    .pre_filter_run_count
                    .saturating_add(slab_report.run_count);
                if profile_row_stages {
                    report.slab_clear_us += slab_report.slab_clear_us;
                    report.slab_cell_fill_us += slab_report.slab_cell_fill_us;
                    report.slab_bit_read_us += slab_report.slab_bit_read_us;
                    report.slab_run_push_us += slab_report.slab_run_push_us;
                    report.slab_profile_us += slab_report.slab_profile_us;
                    report.slab_cell_fill_unaccounted_us +=
                        slab_report.slab_cell_fill_unaccounted_us;
                    report.slab_scan_us += slab_report.slab_scan_us;
                    report.emit_profile.add_assign(slab_report.emit_profile);
                }
                report.row_count = report.row_count.saturating_add(y1.saturating_sub(y0));
                let label_start = row_threshold_profile_start(profile_row_stages);
                for y in y0..y1 {
                    let row_index = y.saturating_sub(args.y_start);
                    let row_end = args
                        .row_offsets
                        .get(row_index + 1)
                        .copied()
                        .unwrap_or(args.runs.len())
                        .min(args.runs.len());
                    let row_start = args
                        .row_offsets
                        .get(row_index)
                        .copied()
                        .unwrap_or(row_end)
                        .min(row_end);
                    if row_start < row_end {
                        let label_report =
                            if use_range_label && row_index + 1 < args.row_offsets.len() {
                                let (prev_row_start, prev_row_end) = if row_index == 0 {
                                    (row_start, row_start)
                                } else {
                                    (
                                        args.row_offsets[row_index - 1].min(args.runs.len()),
                                        args.row_offsets[row_index].min(args.runs.len()),
                                    )
                                };
                                row_labeler.apply_ranges(
                                    ComponentRunEntryInPlaceRowLabelRangeArgs {
                                        runs: args.runs.as_mut_slice(),
                                        row_start,
                                        row_end,
                                        prev_row_start,
                                        prev_row_end,
                                        parent: args.parent,
                                        x0: args.x0.as_deref_mut(),
                                        y0: args.y0.as_deref_mut(),
                                        x1: args.x1.as_deref_mut(),
                                        y1: args.y1.as_deref_mut(),
                                        pixels: args.pixels.as_deref_mut(),
                                    },
                                    &mut scratch.in_place_label,
                                )?
                            } else {
                                apply_in_place_row_label_maybe_events(
                                    &row_labeler,
                                    ComponentRunEntryInPlaceRowLabelArgs {
                                        runs: args.runs.as_mut_slice(),
                                        row_offsets: args.row_offsets.as_slice(),
                                        y,
                                        y_start: args.y_start,
                                        parent: args.parent,
                                        x0: args.x0.as_deref_mut(),
                                        y0: args.y0.as_deref_mut(),
                                        x1: args.x1.as_deref_mut(),
                                        y1: args.y1.as_deref_mut(),
                                        pixels: args.pixels.as_deref_mut(),
                                    },
                                    &mut scratch.in_place_label,
                                    sink,
                                )?
                            };
                        add_row_label_report(&mut report, label_report);
                    }
                }
                row_threshold_profile_add(&mut report.row_label_us, label_start);
                y0 = y1;
                continue;
            }

            for y in y0..y1 {
                let row_index = y.saturating_sub(args.y_start);
                if let Some(filter_config) = stream_support_filter {
                    scratch.stream_support_curr_runs.clear();
                    if !active_cells_for_band.is_empty() {
                        let emit_start = row_threshold_profile_start(profile_row_stages);
                        let row_report = emit_threshold_active_cell_row_run_entries(
                            row_emit_config,
                            ThresholdActiveCellRowRunEmitArgs {
                                gray: args.gray,
                                width: args.width,
                                y,
                                active_cells: active_cells_for_band,
                            },
                            &mut scratch.run.band.row_emit.row_marker,
                            &mut scratch.stream_support_curr_runs,
                        )?;
                        row_threshold_profile_add(&mut report.row_emit_us, emit_start);
                        report.mask_pixels =
                            report.mask_pixels.saturating_add(row_report.pixel_count);
                        report.pre_filter_run_count = report
                            .pre_filter_run_count
                            .saturating_add(row_report.run_count);
                        if profile_row_stages {
                            report.slab_clear_us += row_report.slab_clear_us;
                            report.slab_cell_fill_us += row_report.slab_cell_fill_us;
                            report.slab_bit_read_us += row_report.slab_bit_read_us;
                            report.slab_run_push_us += row_report.slab_run_push_us;
                            report.slab_profile_us += row_report.slab_profile_us;
                            report.slab_cell_fill_unaccounted_us +=
                                row_report.slab_cell_fill_unaccounted_us;
                            report.slab_scan_us += row_report.slab_scan_us;
                            report.emit_profile.add_assign(row_report.emit_profile);
                        }
                    }
                    if y > args.y_start {
                        let prev_y = y - 1;
                        let prev_row_index = prev_y.saturating_sub(args.y_start);
                        args.row_offsets[prev_row_index] = args.runs.len();
                        let before = args.runs.len();
                        let support_report = append_supported_component_run_entries(
                            filter_config,
                            scratch.stream_support_prev_prev_runs.as_slice(),
                            scratch.stream_support_prev_runs.as_slice(),
                            scratch.stream_support_curr_runs.as_slice(),
                            args.runs,
                        );
                        report.support_filter_dropped_runs = report
                            .support_filter_dropped_runs
                            .saturating_add(support_report.dropped_runs);
                        report.support_filter_dropped_pixels = report
                            .support_filter_dropped_pixels
                            .saturating_add(support_report.dropped_pixels);
                        args.row_offsets[prev_row_index + 1] = args.runs.len();
                        if before < args.runs.len() {
                            let label_start = row_threshold_profile_start(profile_row_stages);
                            let label_report = apply_in_place_row_label_maybe_events(
                                &row_labeler,
                                ComponentRunEntryInPlaceRowLabelArgs {
                                    runs: args.runs.as_mut_slice(),
                                    row_offsets: args.row_offsets.as_slice(),
                                    y: prev_y,
                                    y_start: args.y_start,
                                    parent: args.parent,
                                    x0: args.x0.as_deref_mut(),
                                    y0: args.y0.as_deref_mut(),
                                    x1: args.x1.as_deref_mut(),
                                    y1: args.y1.as_deref_mut(),
                                    pixels: args.pixels.as_deref_mut(),
                                },
                                &mut scratch.in_place_label,
                                sink,
                            )?;
                            row_threshold_profile_add(&mut report.row_label_us, label_start);
                            add_row_label_report(&mut report, label_report);
                        }
                    }
                    scratch.stream_support_prev_prev_runs.clear();
                    core::mem::swap(
                        &mut scratch.stream_support_prev_prev_runs,
                        &mut scratch.stream_support_prev_runs,
                    );
                    core::mem::swap(
                        &mut scratch.stream_support_prev_runs,
                        &mut scratch.stream_support_curr_runs,
                    );
                    report.row_count = report.row_count.saturating_add(1);
                } else {
                    args.row_offsets[row_index] = args.runs.len();
                    if !active_cells_for_band.is_empty() {
                        let emit_start = row_threshold_profile_start(profile_row_stages);
                        let row_report = emit_threshold_active_cell_row_run_entries(
                            row_emit_config,
                            ThresholdActiveCellRowRunEmitArgs {
                                gray: args.gray,
                                width: args.width,
                                y,
                                active_cells: active_cells_for_band,
                            },
                            &mut scratch.run.band.row_emit.row_marker,
                            args.runs,
                        )?;
                        row_threshold_profile_add(&mut report.row_emit_us, emit_start);
                        report.mask_pixels =
                            report.mask_pixels.saturating_add(row_report.pixel_count);
                        report.pre_filter_run_count = report
                            .pre_filter_run_count
                            .saturating_add(row_report.run_count);
                        if profile_row_stages {
                            report.slab_clear_us += row_report.slab_clear_us;
                            report.slab_cell_fill_us += row_report.slab_cell_fill_us;
                            report.slab_bit_read_us += row_report.slab_bit_read_us;
                            report.slab_run_push_us += row_report.slab_run_push_us;
                            report.slab_profile_us += row_report.slab_profile_us;
                            report.slab_cell_fill_unaccounted_us +=
                                row_report.slab_cell_fill_unaccounted_us;
                            report.slab_scan_us += row_report.slab_scan_us;
                            report.emit_profile.add_assign(row_report.emit_profile);
                        }
                    }
                    args.row_offsets[row_index + 1] = args.runs.len();
                    report.row_count = report.row_count.saturating_add(1);
                    let row_end = args.runs.len();
                    let row_start = args.row_offsets[row_index].min(row_end);
                    if row_start < row_end {
                        let label_start = row_threshold_profile_start(profile_row_stages);
                        let label_report = apply_in_place_row_label_maybe_events(
                            &row_labeler,
                            ComponentRunEntryInPlaceRowLabelArgs {
                                runs: args.runs.as_mut_slice(),
                                row_offsets: args.row_offsets.as_slice(),
                                y,
                                y_start: args.y_start,
                                parent: args.parent,
                                x0: args.x0.as_deref_mut(),
                                y0: args.y0.as_deref_mut(),
                                x1: args.x1.as_deref_mut(),
                                y1: args.y1.as_deref_mut(),
                                pixels: args.pixels.as_deref_mut(),
                            },
                            &mut scratch.in_place_label,
                            sink,
                        )?;
                        row_threshold_profile_add(&mut report.row_label_us, label_start);
                        add_row_label_report(&mut report, label_report);
                    }
                }
            }
            y0 = y1;
        }
        if let Some(filter_config) = stream_support_filter {
            let row_count = args.y_end.saturating_sub(args.y_start);
            if row_count > 0 {
                let prev_y = args.y_end - 1;
                let prev_row_index = row_count - 1;
                args.row_offsets[prev_row_index] = args.runs.len();
                let before = args.runs.len();
                let support_report = append_supported_component_run_entries(
                    filter_config,
                    scratch.stream_support_prev_prev_runs.as_slice(),
                    scratch.stream_support_prev_runs.as_slice(),
                    &[],
                    args.runs,
                );
                report.support_filter_dropped_runs = report
                    .support_filter_dropped_runs
                    .saturating_add(support_report.dropped_runs);
                report.support_filter_dropped_pixels = report
                    .support_filter_dropped_pixels
                    .saturating_add(support_report.dropped_pixels);
                args.row_offsets[prev_row_index + 1] = args.runs.len();
                if before < args.runs.len() {
                    let label_start = row_threshold_profile_start(profile_row_stages);
                    let label_report = apply_in_place_row_label_maybe_events(
                        &row_labeler,
                        ComponentRunEntryInPlaceRowLabelArgs {
                            runs: args.runs.as_mut_slice(),
                            row_offsets: args.row_offsets.as_slice(),
                            y: prev_y,
                            y_start: args.y_start,
                            parent: args.parent,
                            x0: args.x0.as_deref_mut(),
                            y0: args.y0.as_deref_mut(),
                            x1: args.x1.as_deref_mut(),
                            y1: args.y1.as_deref_mut(),
                            pixels: args.pixels.as_deref_mut(),
                        },
                        &mut scratch.in_place_label,
                        sink,
                    )?;
                    row_threshold_profile_add(&mut report.row_label_us, label_start);
                    add_row_label_report(&mut report, label_report);
                }
            }
        }
        args.row_offsets[args.y_end - args.y_start] = args.runs.len();
        report.run_count = args.runs.len();
        report.label_count = args.parent.len();
        Ok(report)
    }
}

fn threshold_active_cell_stream_label_rows_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_STREAM_LABEL_ROWS"))
}

fn threshold_active_cell_stream_support_filter_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_STREAM_SUPPORT_FILTER"))
}

fn threshold_active_cell_slab_emit_rows_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        env_bool_local_row_threshold_default("FASTEDGE_DIRECT_SLAB_EMIT_ROWS", true)
    })
}

fn threshold_active_cell_slab_support_filter_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_SUPPORT_FILTER"))
}

fn threshold_active_cell_slab_bitset_rows_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_BITSET_ROWS"))
}

fn threshold_active_cell_fuse_planned_row_label_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_FUSE_PLANNED_ROW_LABEL"))
}

fn threshold_active_cell_packed_plan16_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_PACKED_PLAN16"))
}

#[cfg(feature = "threshold-substage-timing")]
fn threshold_active_cell_packed_mask_probe_iters() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_PACKED_MASK_PROBE_ITERS", 0).min(10_000))
}

#[cfg(feature = "threshold-substage-timing")]
fn threshold_active_cell_packed_replay_probe_iters() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE
        .get_or_init(|| env_usize_local("FASTEDGE_DIRECT_PACKED_REPLAY_PROBE_ITERS", 0).min(10_000))
}

#[cfg(feature = "threshold-substage-timing")]
fn threshold_active_cell_packed_plan_probe_iters() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_PACKED_PLAN_PROBE_ITERS", 0).min(10_000))
}

#[cfg(feature = "threshold-substage-timing")]
fn threshold_active_cell_packed_word_probe_iters() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_PACKED_WORD_PROBE_ITERS", 0).min(10_000))
}

#[cfg(feature = "threshold-substage-timing")]
fn threshold_active_cell_packed_word_verify_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_PACKED_WORD_VERIFY"))
}

fn direct_specialized_known_label_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SPECIALIZED_KNOWN_LABEL"))
}

fn threshold_active_cell_slab_bitset_dirty_scan_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_BITSET_DIRTY_SCAN"))
}

fn threshold_active_cell_slab_bitset_nonzero_rows_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_BITSET_NONZERO_ROWS"))
}

fn threshold_active_cell_slab_bitset_scan_all_rows_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_BITSET_SCAN_ALL_ROWS"))
}

fn threshold_active_cell_slab_bitset_fast_scan_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_BITSET_FAST_SCAN"))
}

fn threshold_active_cell_slab_bitset_hybrid_max_active_cells() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_SLAB_BITSET_HYBRID_MAX_ACTIVE_CELLS", 0))
}

fn threshold_active_cell_planned_bitmaskable_max_active_cells() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE
        .get_or_init(|| env_usize_local("FASTEDGE_DIRECT_PLANNED_BITMASKABLE_MAX_ACTIVE_CELLS", 0))
}

fn threshold_active_cell_slab_row_cap_divisor() -> usize {
    static VALUE: eidos_core::sync::OnceLock<usize> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_usize_local("FASTEDGE_DIRECT_SLAB_ROW_CAP_DIV", 8).max(1))
}

fn threshold_active_cell_slab_bulk_drain_rows_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        env_bool_local_row_threshold_default("FASTEDGE_DIRECT_SLAB_BULK_DRAIN_ROWS", true)
    })
}

fn direct_label_range_apply_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_LABEL_RANGE_APPLY"))
}

fn skip_empty_active_cell_band(
    row_offsets: &mut [usize],
    run_len: usize,
    y_start: usize,
    y0: usize,
    y1: usize,
    report: &mut ThresholdActiveCellBandEntryRunLabelReport,
) {
    let offset_start = y0.saturating_sub(y_start);
    let offset_end = y1
        .saturating_sub(y_start)
        .min(row_offsets.len().saturating_sub(1));
    if offset_start <= offset_end && offset_start < row_offsets.len() {
        for offset in &mut row_offsets[offset_start..=offset_end] {
            *offset = run_len;
        }
    }
    let rows = y1.saturating_sub(y0);
    report.row_count = report.row_count.saturating_add(rows);
    report.empty_active_band_skip_count = report.empty_active_band_skip_count.saturating_add(1);
    report.empty_active_row_skip_count = report.empty_active_row_skip_count.saturating_add(rows);
}

fn threshold_active_cell_empty_band_skip_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SKIP_EMPTY_ACTIVE_BANDS"))
}

fn threshold_active_cell_stream_profile_enabled() -> bool {
    env_bool_local_row_threshold("FASTEDGE_DIRECT_PROFILE")
        || env_bool_local_row_threshold("FASTEDGE_DIRECT_ROW_STAGE_PROFILE")
}

fn threshold_active_cell_emit_detail_profile_enabled() -> bool {
    env_bool_local_row_threshold("FASTEDGE_DIRECT_PROFILE")
        || env_bool_local_row_threshold("FASTEDGE_DIRECT_EMIT_DETAIL_PROFILE")
}

fn row_threshold_slab_fill_detail_timers_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SLAB_FILL_DETAIL_TIMERS"))
}

fn row_threshold_profile_start(enabled: bool) -> Option<eidos_core::time::Instant> {
    enabled.then(eidos_core::time::Instant::now)
}

fn row_threshold_profile_add(total_us: &mut f64, start: Option<eidos_core::time::Instant>) {
    if let Some(start) = start {
        *total_us += start.elapsed().as_secs_f64() * 1_000_000.0;
    }
}

fn apply_in_place_row_label_maybe_events<R, S>(
    row_labeler: &ComponentRunEntryInPlaceRowLabeler,
    args: ComponentRunEntryInPlaceRowLabelArgs<'_, R>,
    scratch: &mut ComponentRunEntryInPlaceRowLabelScratch,
    sink: &mut S,
) -> EidosResult<crate::run_label::ComponentRunEntryInPlaceRowLabelReport>
where
    R: ComponentRunSpanMutEntry,
    S: ComponentRunLabelEventSink,
{
    if core::mem::size_of::<S>() == 0 {
        row_labeler.apply(args, scratch)
    } else {
        row_labeler.apply_with_events(args, scratch, sink)
    }
}

fn direct_skip_run_mask_pixel_counts_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE
        .get_or_init(|| env_bool_local_row_threshold("FASTEDGE_DIRECT_SKIP_RUN_MASK_PIXEL_COUNTS"))
}

fn direct_fused_known_label_ranges_enabled() -> bool {
    static VALUE: eidos_core::sync::OnceLock<bool> = eidos_core::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        env_bool_local_row_threshold_default("FASTEDGE_DIRECT_FUSED_KNOWN_LABEL_RANGES", true)
    })
}

fn env_bool_local_row_threshold(name: &str) -> bool {
    crate::env_knob::truthy(name).unwrap_or(false)
}

fn env_bool_local_row_threshold_default(name: &str, default: bool) -> bool {
    crate::env_knob::truthy(name).unwrap_or(default)
}

impl Default for ThresholdActiveCellBandEntryRunLabeler {
    fn default() -> Self {
        Self::new(ThresholdActiveCellBandEntryRunLabelConfig::default())
    }
}

impl DualGridRoiCellThresholdRunBuilder {
    pub fn new(config: DualGridRoiCellThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridRoiCellThresholdRunBuildConfig {
        self.config
    }

    pub fn apply<R: ByteMaskRoiBounds>(
        &self,
        args: DualGridRoiCellThresholdRunBuildArgs<'_, R>,
        scratch: &mut DualGridRoiCellThresholdRunBuildScratch,
    ) -> EidosResult<DualGridRoiCellThresholdRunBuildReport> {
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid ROI cell threshold run builder tile size is smaller than two",
            });
        }
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid ROI cell threshold run builder dimensions exceed run coordinates",
            });
        }
        let shift = self.config.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        scratch
            .active_cells
            .resize(cells_x.saturating_mul(cells_y), 0);
        scratch.active_cells.fill(0);

        for roi in args.rois.iter() {
            let x0 = roi.x0().saturating_sub(args.pad).min(args.width);
            let x1 = roi.x1().saturating_add(args.pad).min(args.width);
            let y0 = roi.y0().saturating_sub(args.pad).min(args.height);
            let y1 = roi.y1().saturating_add(args.pad).min(args.height);
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            let cell_x0 = (x0 / shift).min(cells_x);
            let cell_x1 = x1.saturating_add(shift - 1).div_ceil(shift).min(cells_x);
            let cell_y0 = (y0 / shift).min(cells_y);
            let cell_y1 = y1.saturating_add(shift - 1).div_ceil(shift).min(cells_y);
            if cell_x0 >= cell_x1 || cell_y0 >= cell_y1 {
                continue;
            }
            for cell_y in cell_y0..cell_y1 {
                let row = cell_y * cells_x;
                scratch.active_cells[row + cell_x0..row + cell_x1].fill(1);
            }
        }

        let builder = DualGridThresholdRunBuilder::new(DualGridThresholdRunBuildConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.threshold,
            min_range: self.config.min_range,
            merge_gap: self.config.merge_gap,
            min_dark_pixels: self.config.min_dark_pixels,
            min_mixed_cell_range: self.config.min_mixed_cell_range,
            count_pixels: self.config.count_pixels,
        });
        let report = builder.apply(
            DualGridThresholdRunBuildArgs {
                gray: args.gray,
                width: args.width,
                height: args.height,
                y_start: 0,
                y_end: args.height,
                active_cells: Some(&scratch.active_cells),
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            &mut scratch.threshold,
        )?;

        scratch.runs.clear();
        scratch.runs.extend(scratch.threshold.runs.iter().copied());
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(&scratch.threshold.row_offsets);
        Ok(DualGridRoiCellThresholdRunBuildReport {
            mask_pixels: report.mask_pixels,
            run_count: report.run_count,
        })
    }
}

impl Default for DualGridRoiCellThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridRoiCellThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl DualGridEntryRoiCellThresholdRunBuilder {
    pub fn new(config: DualGridEntryRoiCellThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryRoiCellThresholdRunBuildConfig {
        self.config
    }

    pub fn apply<R, Run>(
        &self,
        args: DualGridEntryRoiCellThresholdRunBuildArgs<'_, R>,
        scratch: &mut DualGridEntryRoiCellThresholdRunBuildScratch<Run>,
    ) -> EidosResult<DualGridEntryRoiCellThresholdRunBuildReport>
    where
        R: ByteMaskRoiBounds,
        Run: ComponentRunSpanFromEntry,
    {
        let report = DualGridRoiCellThresholdRunBuilder::new(self.config)
            .apply(args, &mut scratch.threshold)?;
        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .threshold
                .runs
                .iter()
                .copied()
                .map(Run::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.threshold.row_offsets.as_slice());
        scratch.active_cells.clear();
        scratch
            .active_cells
            .extend_from_slice(scratch.threshold.active_cells.as_slice());
        Ok(report)
    }
}

impl Default for DualGridEntryRoiCellThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridEntryRoiCellThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: false,
        })
    }
}

impl DualGridCachedThresholdRunBuilder {
    pub fn new(config: DualGridCachedThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdRunBuildConfig {
        self.config
    }

    pub fn apply(
        &self,
        mut args: DualGridCachedThresholdRunBuildArgs<'_>,
        scratch: &mut DualGridCachedThresholdRunBuildScratch,
    ) -> EidosResult<DualGridCachedThresholdRunBuildReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold run builder dimensions exceed run coordinates",
            });
        }
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold run builder tile size is smaller than two",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold run builder gray source is smaller than dimensions",
            });
        }
        if let Some(mask) = args.mask.as_deref()
            && mask.len() < args.width.saturating_mul(args.height)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold run builder mask output is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 {
            scratch.runs.clear();
            scratch.row_offsets.resize(args.height + 1, 0);
            scratch.row_offsets.fill(0);
            return Ok(DualGridCachedThresholdRunBuildReport::default());
        }

        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        if let Some(active_cells) = args.active_cells
            && active_cells.len() < cells_x.saturating_mul(cells_y)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold run builder active-cell scope is smaller than dimensions",
            });
        }
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold run builder grid arrays are smaller than dimensions",
            });
        }
        let cell_count = cells_x.saturating_mul(cells_y);
        let cell_stats = match (args.cell_mins, args.cell_maxs) {
            (Some(cell_mins), Some(cell_maxs)) => {
                if cell_mins.len() < cell_count || cell_maxs.len() < cell_count {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "dual-grid cached threshold run builder cell stats are smaller than dimensions",
                    });
                }
                Some((cell_mins, cell_maxs))
            }
            _ => None,
        };
        scratch.runs.clear();
        scratch.row_offsets.resize(args.height + 1, 0);
        scratch.active.resize(cells_x, 0);
        scratch.cutoffs.resize(cells_x, 0);
        let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig {
            merge_gap: self.config.merge_gap,
        });
        let threshold_u32 = u32::from(self.config.threshold);
        let active_cell_support_filter = cached_active_cell_support_filter_enabled();
        let vertical_bit_support_filter = cached_threshold_vertical_bit_support_enabled();
        let vertical_bit_gap = run_support_filter_config()
            .map(|config| config.gap)
            .unwrap_or_else(cached_active_cell_support_gap);
        let vertical_bit_radius = run_support_filter_config()
            .map(|config| config.vertical_radius)
            .unwrap_or_else(cached_active_cell_support_radius);
        let vertical_bit_require_both = run_support_filter_config()
            .map(|config| config.require_both_sides)
            .unwrap_or_else(cached_active_cell_support_require_both);
        if active_cell_support_filter {
            scratch.active_cells.resize(cell_count, 0);
            scratch.supported_active_cells.resize(cell_count, 0);
            scratch.cell_cutoffs.resize(cell_count, 0);
            scratch.active_cells.fill(0);
            scratch.supported_active_cells.fill(0);
            scratch.cell_cutoffs.fill(0);
            for cell_row in 0..cells_y {
                let y0 = cell_row.saturating_mul(shift);
                let tile_y = (y0 / tile_size).min(tile_rows - 1);
                let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
                let cell_row_base = cell_row.saturating_mul(cells_x);
                let mut x0 = 0usize;
                let mut cell_index = 0usize;
                while x0 < args.width {
                    if let Some(active_cells) = args.active_cells
                        && active_cells[cell_row_base + cell_index] == 0
                    {
                        x0 += shift;
                        cell_index += 1;
                        continue;
                    }
                    let tile_x = (x0 / tile_size).min(tile_cols - 1);
                    let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                    let tile_index = tile_y * tile_cols + tile_x;
                    let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                    let tile_bg = args.tile_backgrounds[tile_index];
                    let shifted_bg = args.shifted_backgrounds[shifted_index];
                    if args.tile_ranges[tile_index] >= self.config.min_range
                        && args.shifted_ranges[shifted_index] >= self.config.min_range
                        && tile_bg >= threshold_u32
                        && shifted_bg >= threshold_u32
                    {
                        let cutoff = tile_bg
                            .saturating_sub(threshold_u32)
                            .min(shifted_bg.saturating_sub(threshold_u32))
                            .min(255) as u8;
                        if args.tile_mins[tile_index] <= cutoff
                            && args.shifted_mins[shifted_index] <= cutoff
                        {
                            scratch.active_cells[cell_row_base + cell_index] = 1;
                            scratch.cell_cutoffs[cell_row_base + cell_index] = cutoff;
                        }
                    }
                    x0 += shift;
                    cell_index += 1;
                }
            }
            let gap = cached_active_cell_support_gap();
            let radius = cached_active_cell_support_radius();
            let require_both = cached_active_cell_support_require_both();
            for cell_row in 0..cells_y {
                let row_base = cell_row.saturating_mul(cells_x);
                for cell_x in 0..cells_x {
                    let index = row_base + cell_x;
                    if scratch.active_cells[index] == 0 {
                        continue;
                    }
                    let prev_hit = cell_row == 0
                        || has_active_cell_neighbor_in_rows(
                            scratch.active_cells.as_slice(),
                            cells_x,
                            cells_y,
                            cell_row,
                            cell_x,
                            gap,
                            radius,
                            false,
                        );
                    let next_hit = cell_row + 1 >= cells_y
                        || has_active_cell_neighbor_in_rows(
                            scratch.active_cells.as_slice(),
                            cells_x,
                            cells_y,
                            cell_row,
                            cell_x,
                            gap,
                            radius,
                            true,
                        );
                    let keep = if require_both {
                        prev_hit && next_hit
                    } else {
                        prev_hit || next_hit
                    };
                    if keep {
                        scratch.supported_active_cells[index] = 1;
                    }
                }
            }
        }
        let mut mask_pixels = 0usize;
        let mut y0 = 0usize;
        while y0 < args.height {
            let y1 = (y0 + shift).min(args.height);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let cell_row = y0 / shift;
            let cell_row_base = cell_row.saturating_mul(cells_x);
            scratch.active.fill(0);
            if active_cell_support_filter {
                scratch.active.copy_from_slice(
                    &scratch.supported_active_cells[cell_row_base..cell_row_base + cells_x],
                );
                scratch
                    .cutoffs
                    .copy_from_slice(&scratch.cell_cutoffs[cell_row_base..cell_row_base + cells_x]);
            } else {
                let mut x0 = 0usize;
                let mut cell_index = 0usize;
                while x0 < args.width {
                    if let Some(active_cells) = args.active_cells
                        && active_cells[cell_row_base + cell_index] == 0
                    {
                        x0 += shift;
                        cell_index += 1;
                        continue;
                    }
                    let tile_x = (x0 / tile_size).min(tile_cols - 1);
                    let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                    let tile_index = tile_y * tile_cols + tile_x;
                    let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                    let tile_bg = args.tile_backgrounds[tile_index];
                    let shifted_bg = args.shifted_backgrounds[shifted_index];
                    if args.tile_ranges[tile_index] >= self.config.min_range
                        && args.shifted_ranges[shifted_index] >= self.config.min_range
                        && tile_bg >= threshold_u32
                        && shifted_bg >= threshold_u32
                    {
                        let cutoff = tile_bg
                            .saturating_sub(threshold_u32)
                            .min(shifted_bg.saturating_sub(threshold_u32))
                            .min(255) as u8;
                        if args.tile_mins[tile_index] <= cutoff
                            && args.shifted_mins[shifted_index] <= cutoff
                        {
                            scratch.active[cell_index] = 1;
                            scratch.cutoffs[cell_index] = cutoff;
                        }
                    }
                    x0 += shift;
                    cell_index += 1;
                }
            }

            for y in y0..y1 {
                scratch.row_offsets[y] = scratch.runs.len();
                let row_base = y * args.width;
                let row = &args.gray[row_base..row_base + args.width];
                let mut pending = None::<(usize, usize)>;
                let solid_active_cells = cached_threshold_solid_active_cells_enabled();
                let solid_partial_row_min_ones = cached_threshold_solid_partial_row_min_ones();
                let mut x0 = 0usize;
                let mut cell_index = 0usize;
                while x0 < args.width {
                    let x1 = (x0 + shift).min(args.width);
                    if scratch.active[cell_index] != 0 {
                        let full_cell = cell_stats
                            .and_then(|(cell_mins, cell_maxs)| {
                                let cell_stat_index = cell_row_base.saturating_add(cell_index);
                                let cell_min = cell_mins.get(cell_stat_index).copied()?;
                                let cell_max = cell_maxs.get(cell_stat_index).copied()?;
                                Some(
                                    cell_min <= scratch.cutoffs[cell_index]
                                        && cell_max <= scratch.cutoffs[cell_index],
                                )
                            })
                            .unwrap_or(false);
                        if solid_active_cells {
                            if let Some(mask) = args.mask.as_deref_mut() {
                                let row_start = y * args.width;
                                mask[row_start + x0..row_start + x1].fill(255);
                            }
                            push_pending_component_run(
                                &mut scratch.runs,
                                y,
                                x0,
                                x1,
                                self.config.merge_gap,
                                &mut pending,
                            );
                            mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0));
                            x0 = x1;
                            cell_index += 1;
                            continue;
                        }
                        if full_cell {
                            if let Some(mask) = args.mask.as_deref_mut() {
                                let row_start = y * args.width;
                                mask[row_start + x0..row_start + x1].fill(255);
                            }
                            push_pending_component_run(
                                &mut scratch.runs,
                                y,
                                x0,
                                x1,
                                self.config.merge_gap,
                                &mut pending,
                            );
                            mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0));
                            x0 = x1;
                            cell_index += 1;
                            continue;
                        }
                        if solid_partial_row_min_ones > 0 {
                            let cell_width = x1.saturating_sub(x0);
                            let mut dark_pixels = 0usize;
                            for value in row[x0..x1].iter().copied() {
                                dark_pixels += usize::from(value <= scratch.cutoffs[cell_index]);
                            }
                            if dark_pixels >= solid_partial_row_min_ones.min(cell_width) {
                                if let Some(mask) = args.mask.as_deref_mut() {
                                    let row_start = y * args.width;
                                    mask[row_start + x0..row_start + x1].fill(255);
                                }
                                push_pending_component_run(
                                    &mut scratch.runs,
                                    y,
                                    x0,
                                    x1,
                                    self.config.merge_gap,
                                    &mut pending,
                                );
                                mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0));
                                x0 = x1;
                                cell_index += 1;
                                continue;
                            }
                        }
                        if vertical_bit_support_filter
                            && args.mask.is_none()
                            && x1.saturating_sub(x0) == 16
                            && x0.saturating_add(16) <= row.len()
                        {
                            let bits = RowThresholdBitmask16Reader::default().read_bits(
                                RowThresholdBitmask16Args {
                                    row,
                                    x0,
                                    cutoff: scratch.cutoffs[cell_index],
                                },
                                &mut RowThresholdBitmask16Scratch,
                            );
                            let prev_bits = vertical_support_bits_for_row_cell(
                                args.gray,
                                args.width,
                                args.height,
                                y,
                                x0,
                                scratch.cutoffs[cell_index],
                                vertical_bit_gap,
                                vertical_bit_radius,
                                false,
                            );
                            let next_bits = vertical_support_bits_for_row_cell(
                                args.gray,
                                args.width,
                                args.height,
                                y,
                                x0,
                                scratch.cutoffs[cell_index],
                                vertical_bit_gap,
                                vertical_bit_radius,
                                true,
                            );
                            let supported_bits = if vertical_bit_require_both {
                                bits & prev_bits & next_bits
                            } else {
                                bits & (prev_bits | next_bits)
                            };
                            mask_pixels =
                                mask_pixels.saturating_add(push_component_runs_from_bits(
                                    supported_bits,
                                    y,
                                    x0,
                                    self.config.merge_gap,
                                    &mut scratch.runs,
                                    &mut pending,
                                ));
                            x0 = x1;
                            cell_index += 1;
                            continue;
                        }
                        if args.mask.is_none()
                            && x1.saturating_sub(x0) == 8
                            && x0.saturating_add(8) <= row.len()
                        {
                            let bits = read_bitmask8_scalar(row, x0, scratch.cutoffs[cell_index]);
                            if bits != 0 {
                                mask_pixels =
                                    mask_pixels.saturating_add(push_bitmask_component_runs(
                                        &mut scratch.runs,
                                        y,
                                        x0,
                                        u64::from(bits),
                                        8,
                                        self.config.merge_gap,
                                        false,
                                        row_threshold_fill_run_gaps_enabled(),
                                        &mut pending,
                                    ));
                            }
                            x0 = x1;
                            cell_index += 1;
                            continue;
                        }
                        let mask_row = args.mask.as_deref_mut().map(|mask| {
                            let row_start = y * args.width;
                            &mut mask[row_start..row_start + args.width]
                        });
                        let report = row_marker.mark(
                            RowThresholdRunMarkArgs {
                                row,
                                y,
                                x0,
                                x1,
                                cutoff: scratch.cutoffs[cell_index],
                                mask_row,
                            },
                            &mut scratch.row_marker,
                            |y, x0, x1| {
                                if self.config.merge_gap == 0 {
                                    push_or_extend_component_run(&mut scratch.runs, y, x0, x1);
                                } else {
                                    push_pending_component_run(
                                        &mut scratch.runs,
                                        y,
                                        x0,
                                        x1,
                                        self.config.merge_gap,
                                        &mut pending,
                                    );
                                }
                            },
                        );
                        mask_pixels = mask_pixels.saturating_add(report.pixel_count);
                    }
                    x0 = x1;
                    cell_index += 1;
                }
                flush_pending_component_run(&mut scratch.runs, y, &mut pending);
            }
            y0 = y1;
        }
        scratch.row_offsets[args.height] = scratch.runs.len();
        Ok(DualGridCachedThresholdRunBuildReport {
            mask_pixels,
            run_count: scratch.runs.len(),
        })
    }
}

impl Default for DualGridCachedThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
        })
    }
}

impl DualGridEntryCachedThresholdRunBuilder {
    pub fn new(config: DualGridEntryCachedThresholdRunBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridEntryCachedThresholdRunBuildConfig {
        self.config
    }

    pub fn apply<R: ComponentRunSpanFromEntry>(
        &self,
        args: DualGridEntryCachedThresholdRunBuildArgs<'_>,
        scratch: &mut DualGridEntryCachedThresholdRunBuildScratch<R>,
    ) -> EidosResult<DualGridEntryCachedThresholdRunBuildReport> {
        let report = DualGridCachedThresholdRunBuilder::new(self.config)
            .apply(args, &mut scratch.threshold)?;
        scratch.runs.clear();
        scratch.runs.extend(
            scratch
                .threshold
                .runs
                .iter()
                .copied()
                .map(R::from_component_run_span),
        );
        scratch.row_offsets.clear();
        scratch
            .row_offsets
            .extend_from_slice(scratch.threshold.row_offsets.as_slice());
        Ok(report)
    }
}

impl Default for DualGridEntryCachedThresholdRunBuilder {
    fn default() -> Self {
        Self::new(DualGridEntryCachedThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
        })
    }
}

impl TraceDualGridCachedThresholdRunPublisher {
    pub fn new(config: TraceDualGridCachedThresholdRunPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdRunPublishConfig {
        self.config
    }

    pub fn publish<R: ComponentRunSpanFromEntry + Copy>(
        &self,
        args: TraceDualGridCachedThresholdRunPublishArgs<'_, R>,
        scratch: &mut TraceDualGridCachedThresholdRunPublishScratch<R>,
    ) -> EidosResult<TraceDualGridCachedThresholdRunPublishReport> {
        let report = DualGridEntryCachedThresholdRunBuilder::new(self.config).apply(
            DualGridEntryCachedThresholdRunBuildArgs {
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
            },
            &mut scratch.run_build,
        )?;
        args.runs.clear();
        args.runs.extend(scratch.run_build.runs.iter().copied());
        args.row_offsets.clear();
        args.row_offsets
            .extend_from_slice(scratch.run_build.row_offsets.as_slice());
        Ok(report)
    }
}

impl Default for TraceDualGridCachedThresholdRunPublisher {
    fn default() -> Self {
        Self::new(TraceDualGridCachedThresholdRunPublishConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
            merge_gap: 0,
        })
    }
}

impl DualGridCachedThresholdMaskEmitter {
    pub fn new(config: DualGridCachedThresholdMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdMaskEmitArgs<'_>,
        scratch: &mut DualGridCachedThresholdMaskEmitScratch,
    ) -> EidosResult<DualGridCachedThresholdMaskEmitReport> {
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold mask emitter tile size is smaller than two",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold mask emitter y range is outside the frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold mask emitter gray source is smaller than dimensions",
            });
        }
        let mask_rows = args.y_end.saturating_sub(args.mask_y_offset);
        if args.mask.len() < mask_rows.saturating_mul(args.width) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold mask emitter mask output is smaller than y range",
            });
        }
        if args.width == 0 || args.height == 0 || args.y_start == args.y_end {
            return Ok(DualGridCachedThresholdMaskEmitReport::default());
        }

        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold mask emitter grid arrays are smaller than dimensions",
            });
        }

        let row_marker = RowThresholdRunMarker::default();
        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;
        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = (y0 + shift).min(args.y_end);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let mut x0 = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                let tile_x = (x0 / tile_size).min(tile_cols - 1);
                let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                let tile_index = tile_y * tile_cols + tile_x;
                let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                let tile_bg = args.tile_backgrounds[tile_index];
                let shifted_bg = args.shifted_backgrounds[shifted_index];
                if args.tile_ranges[tile_index] >= self.config.min_range
                    && args.shifted_ranges[shifted_index] >= self.config.min_range
                    && tile_bg >= threshold_u32
                    && shifted_bg >= threshold_u32
                {
                    let cutoff = tile_bg
                        .saturating_sub(threshold_u32)
                        .min(shifted_bg.saturating_sub(threshold_u32))
                        .min(255) as u8;
                    if args.tile_mins[tile_index] <= cutoff
                        && args.shifted_mins[shifted_index] <= cutoff
                    {
                        for y in y0..y1 {
                            let row_base = y * args.width;
                            let mask_row_base = (y - args.mask_y_offset) * args.width;
                            let report = row_marker.mark(
                                RowThresholdRunMarkArgs {
                                    row: &args.gray[row_base..row_base + args.width],
                                    y,
                                    x0,
                                    x1,
                                    cutoff,
                                    mask_row: Some(
                                        &mut args.mask[mask_row_base..mask_row_base + args.width],
                                    ),
                                },
                                &mut scratch.row_marker,
                                |_, _, _| {},
                            );
                            mask_pixels = mask_pixels.saturating_add(report.pixel_count);
                        }
                    }
                }
                x0 += shift;
            }
            y0 += shift;
        }
        Ok(DualGridCachedThresholdMaskEmitReport { mask_pixels })
    }
}

impl Default for DualGridCachedThresholdMaskEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdMaskEmitConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl DualGridCachedThresholdMaskFullEmitter {
    pub fn new(config: DualGridCachedThresholdMaskEmitFullConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdMaskEmitFullConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdMaskEmitFullArgs<'_>,
        scratch: &mut DualGridCachedThresholdMaskEmitFullScratch,
    ) -> EidosResult<DualGridCachedThresholdMaskEmitFullReport> {
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full mask emitter tile configuration is invalid",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full mask emitter gray source is smaller than dimensions",
            });
        }
        if args.mask.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full mask emitter output is smaller than dimensions",
            });
        }

        let shift = self.config.tile_size / 2;
        let split_y = ((args.height / 2) / shift) * shift;
        let should_split = self.config.parallel
            && args.width.saturating_mul(args.height) >= self.config.parallel_min_pixels
            && split_y != 0
            && split_y < args.height;
        if should_split {
            let split_mask = split_y * args.width;
            let (mask_top, mask_bottom) = args.mask.split_at_mut(split_mask);
            #[cfg(feature = "rayon")]
            let (top_pixels, bottom_pixels) = rayon::join(
                || {
                    self.emit_range(
                        args.gray,
                        args.width,
                        args.height,
                        0,
                        split_y,
                        0,
                        mask_top,
                        args.tile_backgrounds,
                        args.tile_ranges,
                        args.tile_mins,
                        args.shifted_backgrounds,
                        args.shifted_ranges,
                        args.shifted_mins,
                        &mut scratch.top,
                    )
                },
                || {
                    self.emit_range(
                        args.gray,
                        args.width,
                        args.height,
                        split_y,
                        args.height,
                        split_y,
                        mask_bottom,
                        args.tile_backgrounds,
                        args.tile_ranges,
                        args.tile_mins,
                        args.shifted_backgrounds,
                        args.shifted_ranges,
                        args.shifted_mins,
                        &mut scratch.bottom,
                    )
                },
            );
            #[cfg(not(feature = "rayon"))]
            let (top_pixels, bottom_pixels) = (
                self.emit_range(
                    args.gray,
                    args.width,
                    args.height,
                    0,
                    split_y,
                    0,
                    mask_top,
                    args.tile_backgrounds,
                    args.tile_ranges,
                    args.tile_mins,
                    args.shifted_backgrounds,
                    args.shifted_ranges,
                    args.shifted_mins,
                    &mut scratch.top,
                ),
                self.emit_range(
                    args.gray,
                    args.width,
                    args.height,
                    split_y,
                    args.height,
                    split_y,
                    mask_bottom,
                    args.tile_backgrounds,
                    args.tile_ranges,
                    args.tile_mins,
                    args.shifted_backgrounds,
                    args.shifted_ranges,
                    args.shifted_mins,
                    &mut scratch.bottom,
                ),
            );
            return Ok(DualGridCachedThresholdMaskEmitFullReport {
                mask_pixels: top_pixels?.saturating_add(bottom_pixels?),
                split_y: Some(split_y),
            });
        }

        Ok(DualGridCachedThresholdMaskEmitFullReport {
            mask_pixels: self.emit_range(
                args.gray,
                args.width,
                args.height,
                0,
                args.height,
                0,
                args.mask,
                args.tile_backgrounds,
                args.tile_ranges,
                args.tile_mins,
                args.shifted_backgrounds,
                args.shifted_ranges,
                args.shifted_mins,
                &mut scratch.top,
            )?,
            split_y: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_range(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        y_start: usize,
        y_end: usize,
        mask_y_offset: usize,
        mask: &mut [u8],
        tile_backgrounds: &[u32],
        tile_ranges: &[u8],
        tile_mins: &[u8],
        shifted_backgrounds: &[u32],
        shifted_ranges: &[u8],
        shifted_mins: &[u8],
        scratch: &mut DualGridCachedThresholdMaskEmitScratch,
    ) -> EidosResult<usize> {
        DualGridCachedThresholdMaskEmitter::new(DualGridCachedThresholdMaskEmitConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.threshold,
            min_range: self.config.min_range,
        })
        .emit(
            DualGridCachedThresholdMaskEmitArgs {
                gray,
                mask,
                width,
                height,
                y_start,
                y_end,
                mask_y_offset,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
            },
            scratch,
        )
        .map(|report| report.mask_pixels)
    }
}

impl Default for DualGridCachedThresholdMaskFullEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdMaskEmitFullConfig::default())
    }
}

impl RegularGridCachedThresholdMaskEmitter {
    pub fn new(config: RegularGridCachedThresholdMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RegularGridCachedThresholdMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: RegularGridCachedThresholdMaskEmitArgs<'_>,
        scratch: &mut RegularGridCachedThresholdMaskEmitScratch,
    ) -> EidosResult<RegularGridCachedThresholdMaskEmitReport> {
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "regular-grid cached threshold mask emitter tile size is smaller than two",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "regular-grid cached threshold mask emitter gray source is smaller than dimensions",
            });
        }
        if args.mask.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "regular-grid cached threshold mask emitter output is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 {
            return Ok(RegularGridCachedThresholdMaskEmitReport::default());
        }

        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "regular-grid cached threshold mask emitter grid arrays are smaller than dimensions",
            });
        }

        let row_marker = RowThresholdRunMarker::default();
        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;
        let mut y0 = 0usize;
        while y0 < args.height {
            let y1 = (y0 + shift).min(args.height);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let mut x0 = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                let tile_x = (x0 / tile_size).min(tile_cols - 1);
                let index = tile_y * tile_cols + tile_x;
                let background = args.tile_backgrounds[index];
                if args.tile_ranges[index] >= self.config.min_range && background >= threshold_u32 {
                    let cutoff = background.saturating_sub(threshold_u32).min(255) as u8;
                    if args.tile_mins[index] <= cutoff {
                        for y in y0..y1 {
                            let row_base = y * args.width;
                            let report = row_marker.mark(
                                RowThresholdRunMarkArgs {
                                    row: &args.gray[row_base..row_base + args.width],
                                    y,
                                    x0,
                                    x1,
                                    cutoff,
                                    mask_row: Some(&mut args.mask[row_base..row_base + args.width]),
                                },
                                &mut scratch.row_marker,
                                |_, _, _| {},
                            );
                            mask_pixels = mask_pixels.saturating_add(report.pixel_count);
                        }
                    }
                }
                x0 += shift;
            }
            y0 += shift;
        }
        Ok(RegularGridCachedThresholdMaskEmitReport { mask_pixels })
    }
}

impl Default for RegularGridCachedThresholdMaskEmitter {
    fn default() -> Self {
        Self::new(RegularGridCachedThresholdMaskEmitConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl TraceDualGridCachedThresholdMaskEmitter {
    pub fn new(config: TraceDualGridCachedThresholdMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceDualGridCachedThresholdMaskEmitArgs<'_>,
        scratch: &mut TraceDualGridCachedThresholdMaskEmitScratch,
    ) -> EidosResult<TraceDualGridCachedThresholdMaskEmitReport> {
        DualGridCachedThresholdMaskFullEmitter::new(self.config).emit(
            DualGridCachedThresholdMaskEmitFullArgs {
                gray: args.gray,
                mask: args.mask,
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
            },
            &mut scratch.full_emit,
        )
    }
}

impl Default for TraceDualGridCachedThresholdMaskEmitter {
    fn default() -> Self {
        Self::new(TraceDualGridCachedThresholdMaskEmitConfig::default())
    }
}

impl TraceRegularGridCachedThresholdMaskEmitter {
    pub fn new(config: TraceRegularGridCachedThresholdMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceRegularGridCachedThresholdMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceRegularGridCachedThresholdMaskEmitArgs<'_>,
        scratch: &mut TraceRegularGridCachedThresholdMaskEmitScratch,
    ) -> EidosResult<TraceRegularGridCachedThresholdMaskEmitReport> {
        RegularGridCachedThresholdMaskEmitter::new(self.config).emit(
            RegularGridCachedThresholdMaskEmitArgs {
                gray: args.gray,
                mask: args.mask,
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
            },
            &mut scratch.regular_emit,
        )
    }
}

impl Default for TraceRegularGridCachedThresholdMaskEmitter {
    fn default() -> Self {
        Self::new(TraceRegularGridCachedThresholdMaskEmitConfig {
            tile_size: 16,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl DualGridCachedThresholdCountMaskFullEmitter {
    pub fn new(config: DualGridCachedThresholdCountMaskEmitFullConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdCountMaskEmitFullConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdCountMaskEmitFullArgs<'_>,
        scratch: &mut DualGridCachedThresholdCountMaskEmitFullScratch,
    ) -> EidosResult<DualGridCachedThresholdCountMaskEmitFullReport> {
        if self.config.tile_size < 2 || self.config.count_tile_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full count/mask emitter tile configuration is invalid",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full count/mask emitter gray source is smaller than dimensions",
            });
        }
        if args.mask.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full count/mask emitter mask output is smaller than dimensions",
            });
        }

        let count_cols = args.width / self.config.count_tile_size;
        let count_rows = args.height / self.config.count_tile_size;
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold full count/mask emitter count output is smaller than dimensions",
            });
        }

        let shift = self.config.tile_size / 2;
        let split_y = ((args.height / 2) / shift) * shift;
        let should_split = self.config.parallel
            && args.width.saturating_mul(args.height) >= self.config.parallel_min_pixels
            && split_y != 0
            && split_y < args.height;

        if should_split {
            let split_count = (split_y / self.config.count_tile_size) * count_cols;
            let split_mask = split_y * args.width;
            let (counts_top, counts_bottom) = args.counts.split_at_mut(split_count);
            let (mask_top, mask_bottom) = args.mask.split_at_mut(split_mask);
            #[cfg(feature = "rayon")]
            let (top_pixels, bottom_pixels) = rayon::join(
                || {
                    self.emit_range(
                        args.gray,
                        args.width,
                        args.height,
                        0,
                        split_y,
                        0,
                        0,
                        counts_top,
                        mask_top,
                        args.tile_backgrounds,
                        args.tile_ranges,
                        args.tile_mins,
                        args.shifted_backgrounds,
                        args.shifted_ranges,
                        args.shifted_mins,
                        &mut scratch.top,
                    )
                },
                || {
                    self.emit_range(
                        args.gray,
                        args.width,
                        args.height,
                        split_y,
                        args.height,
                        split_y / self.config.count_tile_size,
                        split_y,
                        counts_bottom,
                        mask_bottom,
                        args.tile_backgrounds,
                        args.tile_ranges,
                        args.tile_mins,
                        args.shifted_backgrounds,
                        args.shifted_ranges,
                        args.shifted_mins,
                        &mut scratch.bottom,
                    )
                },
            );
            #[cfg(not(feature = "rayon"))]
            let (top_pixels, bottom_pixels) = (
                self.emit_range(
                    args.gray,
                    args.width,
                    args.height,
                    0,
                    split_y,
                    0,
                    0,
                    counts_top,
                    mask_top,
                    args.tile_backgrounds,
                    args.tile_ranges,
                    args.tile_mins,
                    args.shifted_backgrounds,
                    args.shifted_ranges,
                    args.shifted_mins,
                    &mut scratch.top,
                ),
                self.emit_range(
                    args.gray,
                    args.width,
                    args.height,
                    split_y,
                    args.height,
                    split_y / self.config.count_tile_size,
                    split_y,
                    counts_bottom,
                    mask_bottom,
                    args.tile_backgrounds,
                    args.tile_ranges,
                    args.tile_mins,
                    args.shifted_backgrounds,
                    args.shifted_ranges,
                    args.shifted_mins,
                    &mut scratch.bottom,
                ),
            );

            return Ok(DualGridCachedThresholdCountMaskEmitFullReport {
                mask_pixels: top_pixels?.saturating_add(bottom_pixels?),
                split_y: Some(split_y),
            });
        }

        Ok(DualGridCachedThresholdCountMaskEmitFullReport {
            mask_pixels: self.emit_range(
                args.gray,
                args.width,
                args.height,
                0,
                args.height,
                0,
                0,
                args.counts,
                args.mask,
                args.tile_backgrounds,
                args.tile_ranges,
                args.tile_mins,
                args.shifted_backgrounds,
                args.shifted_ranges,
                args.shifted_mins,
                &mut scratch.top,
            )?,
            split_y: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_range(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        y_start: usize,
        y_end: usize,
        count_row_offset: usize,
        mask_y_offset: usize,
        counts: &mut [u8],
        mask: &mut [u8],
        tile_backgrounds: &[u32],
        tile_ranges: &[u8],
        tile_mins: &[u8],
        shifted_backgrounds: &[u32],
        shifted_ranges: &[u8],
        shifted_mins: &[u8],
        scratch: &mut DualGridCachedThresholdCountMaskEmitScratch,
    ) -> EidosResult<usize> {
        DualGridCachedThresholdCountMaskEmitter::new(DualGridCachedThresholdCountMaskEmitConfig {
            tile_size: self.config.tile_size,
            count_tile_size: self.config.count_tile_size,
            threshold: self.config.threshold,
            min_range: self.config.min_range,
        })
        .emit(
            DualGridCachedThresholdCountMaskEmitArgs {
                gray,
                mask,
                counts,
                width,
                height,
                y_start,
                y_end,
                count_row_offset,
                mask_y_offset,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
            },
            scratch,
        )
        .map(|report| report.mask_pixels)
    }
}

impl Default for DualGridCachedThresholdCountMaskFullEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdCountMaskEmitFullConfig::default())
    }
}

impl DualGridCachedThresholdCountMaskEmitter {
    pub fn new(config: DualGridCachedThresholdCountMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdCountMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdCountMaskEmitArgs<'_>,
        scratch: &mut DualGridCachedThresholdCountMaskEmitScratch,
    ) -> EidosResult<DualGridCachedThresholdCountMaskEmitReport> {
        if self.config.tile_size < 2 || self.config.count_tile_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count/mask emitter tile configuration is invalid",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count/mask emitter y range is outside the frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count/mask emitter gray source is smaller than dimensions",
            });
        }
        let mask_rows = args.y_end.saturating_sub(args.mask_y_offset);
        if args.mask.len() < mask_rows.saturating_mul(args.width) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count/mask emitter mask output is smaller than y range",
            });
        }
        if args.width == 0 || args.height == 0 || args.y_start == args.y_end {
            return Ok(DualGridCachedThresholdCountMaskEmitReport::default());
        }

        let tile_size = self.config.tile_size;
        let count_tile_size = self.config.count_tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let count_cols = args.width / count_tile_size;
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count/mask emitter grid arrays are smaller than dimensions",
            });
        }
        let count_rows = args
            .y_end
            .saturating_sub(args.count_row_offset * count_tile_size)
            / count_tile_size;
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count/mask emitter count output is smaller than y range",
            });
        }

        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;
        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = (y0 + shift).min(args.y_end);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let mut x0 = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                let tile_x = (x0 / tile_size).min(tile_cols - 1);
                let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                let tile_index = tile_y * tile_cols + tile_x;
                let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                let tile_bg = args.tile_backgrounds[tile_index];
                let shifted_bg = args.shifted_backgrounds[shifted_index];
                if args.tile_ranges[tile_index] >= self.config.min_range
                    && args.shifted_ranges[shifted_index] >= self.config.min_range
                    && tile_bg >= threshold_u32
                    && shifted_bg >= threshold_u32
                {
                    let cutoff = tile_bg
                        .saturating_sub(threshold_u32)
                        .min(shifted_bg.saturating_sub(threshold_u32))
                        .min(255) as u8;
                    if args.tile_mins[tile_index] <= cutoff
                        && args.shifted_mins[shifted_index] <= cutoff
                    {
                        if x1 - x0 == shift && y1 - y0 == shift && shift == count_tile_size * 2 {
                            let report = ThresholdQuad16MaskEmitter::default().emit(
                                ThresholdQuad16MaskEmitArgs {
                                    src: args.gray,
                                    dst: args.mask,
                                    stride: args.width,
                                    x0,
                                    y0,
                                    dst_y_start: args.mask_y_offset,
                                    cutoff,
                                },
                                &mut scratch.quad_mask,
                            );
                            let base = (y0 / count_tile_size - args.count_row_offset) * count_cols
                                + x0 / count_tile_size;
                            args.counts[base] = report.counts[0] as u8;
                            args.counts[base + 1] = report.counts[1] as u8;
                            args.counts[base + count_cols] = report.counts[2] as u8;
                            args.counts[base + count_cols + 1] = report.counts[3] as u8;
                            mask_pixels = mask_pixels.saturating_add(
                                report.counts.iter().map(|count| *count as usize).sum(),
                            );
                        } else {
                            let mut sy = y0;
                            while sy < y1 {
                                let ey = (sy + count_tile_size).min(y1);
                                let count_y = sy / count_tile_size - args.count_row_offset;
                                let mut sx = x0;
                                while sx < x1 {
                                    let ex = (sx + count_tile_size).min(x1);
                                    let count = mark_count_tile_threshold_mask(
                                        args.gray,
                                        args.mask,
                                        args.width,
                                        sx,
                                        ex,
                                        sy,
                                        ey,
                                        args.mask_y_offset,
                                        cutoff,
                                    );
                                    args.counts[count_y * count_cols + sx / count_tile_size] =
                                        count;
                                    mask_pixels = mask_pixels.saturating_add(usize::from(count));
                                    sx += count_tile_size;
                                }
                                sy += count_tile_size;
                            }
                        }
                    }
                }
                x0 += shift;
            }
            y0 += shift;
        }
        Ok(DualGridCachedThresholdCountMaskEmitReport { mask_pixels })
    }
}

impl Default for DualGridCachedThresholdCountMaskEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdCountMaskEmitConfig {
            tile_size: 16,
            count_tile_size: 8,
            threshold: 0,
            min_range: 0,
        })
    }
}

impl DualGridCachedThresholdCountRangeEmitter {
    pub fn new(config: DualGridCachedThresholdCountRangeEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdCountRangeEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdCountRangeEmitArgs<'_>,
        scratch: &mut DualGridCachedThresholdCountRangeEmitScratch,
    ) -> EidosResult<DualGridCachedThresholdCountRangeEmitReport> {
        if self.config.tile_size < 2 || self.config.count_tile_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count range emitter tile configuration is invalid",
            });
        }
        if args.y_start > args.y_end || args.y_end > args.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count range emitter y range is outside the frame",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count range emitter gray source is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 || args.y_start == args.y_end {
            return Ok(DualGridCachedThresholdCountRangeEmitReport::default());
        }

        let tile_size = self.config.tile_size;
        let count_tile_size = self.config.count_tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let count_cols = args.width / count_tile_size;
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count range emitter grid arrays are smaller than dimensions",
            });
        }
        let count_rows = args
            .y_end
            .div_ceil(count_tile_size)
            .saturating_sub(args.count_row_offset);
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count range emitter count output is smaller than y range",
            });
        }

        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;
        let mut y0 = args.y_start;
        while y0 < args.y_end {
            let y1 = (y0 + shift).min(args.height).min(args.y_end);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let mut x0 = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                let tile_x = (x0 / tile_size).min(tile_cols - 1);
                let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                let tile_index = tile_y * tile_cols + tile_x;
                let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                let tile_bg = args.tile_backgrounds[tile_index];
                let shifted_bg = args.shifted_backgrounds[shifted_index];
                if args.tile_ranges[tile_index] >= self.config.min_range
                    && args.shifted_ranges[shifted_index] >= self.config.min_range
                    && tile_bg >= threshold_u32
                    && shifted_bg >= threshold_u32
                {
                    let cutoff = tile_bg
                        .saturating_sub(threshold_u32)
                        .min(shifted_bg.saturating_sub(threshold_u32))
                        .min(255) as u8;
                    if args.tile_mins[tile_index] <= cutoff
                        && args.shifted_mins[shifted_index] <= cutoff
                    {
                        if x1 - x0 == shift && y1 - y0 == shift && shift == count_tile_size * 2 {
                            let report = ThresholdQuad16Counter::default().count(
                                ThresholdQuad16CountArgs {
                                    src: args.gray,
                                    stride: args.width,
                                    x0,
                                    y0,
                                    cutoff,
                                },
                                &mut scratch.quad_count,
                            );
                            let base = (y0 / count_tile_size - args.count_row_offset) * count_cols
                                + x0 / count_tile_size;
                            args.counts[base] = report.counts[0] as u8;
                            args.counts[base + 1] = report.counts[1] as u8;
                            args.counts[base + count_cols] = report.counts[2] as u8;
                            args.counts[base + count_cols + 1] = report.counts[3] as u8;
                            mask_pixels = mask_pixels.saturating_add(
                                report.counts.iter().map(|count| *count as usize).sum(),
                            );
                        } else {
                            let mut sy = y0;
                            while sy < y1 {
                                let ey = (sy + count_tile_size).min(y1);
                                let count_y = sy / count_tile_size - args.count_row_offset;
                                let mut sx = x0;
                                while sx < x1 {
                                    let ex = (sx + count_tile_size).min(x1);
                                    let report = ThresholdRectCounter::default().count(
                                        ThresholdRectCountArgs {
                                            gray: args.gray,
                                            stride: args.width,
                                            x0: sx,
                                            x1: ex,
                                            y0: sy,
                                            y1: ey,
                                            cutoff,
                                        },
                                        &mut scratch.rect_count,
                                    );
                                    args.counts[count_y * count_cols + sx / count_tile_size] =
                                        report.count.min(u8::MAX as usize) as u8;
                                    mask_pixels = mask_pixels.saturating_add(report.count);
                                    sx += count_tile_size;
                                }
                                sy += count_tile_size;
                            }
                        }
                    }
                }
                x0 += shift;
            }
            y0 += shift;
        }
        Ok(DualGridCachedThresholdCountRangeEmitReport { mask_pixels })
    }
}

impl Default for DualGridCachedThresholdCountRangeEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdCountRangeEmitConfig {
            tile_size: 16,
            count_tile_size: 8,
            threshold: 6,
            min_range: 11,
        })
    }
}

impl DualGridCachedThresholdCountBandsEmitter {
    pub fn new(config: DualGridCachedThresholdCountBandsEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdCountBandsEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdCountBandsEmitArgs<'_>,
        scratch: &mut DualGridCachedThresholdCountBandsEmitScratch,
    ) -> EidosResult<DualGridCachedThresholdCountBandsEmitReport> {
        if self.config.tile_size < 2 || self.config.count_tile_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count bands emitter tile configuration is invalid",
            });
        }
        let shift = self.config.tile_size / 2;
        let step = args.band_stride.max(1).saturating_mul(shift);
        if step == 0 {
            return Ok(DualGridCachedThresholdCountBandsEmitReport::default());
        }

        let range_emitter = DualGridCachedThresholdCountRangeEmitter::new(self.config);
        let mut mask_pixels = 0usize;
        let mut y0 = args.band_mod.saturating_mul(shift);
        while y0 < args.height {
            let y1 = (y0 + shift).min(args.height);
            let report = range_emitter.emit(
                DualGridCachedThresholdCountRangeEmitArgs {
                    gray: args.gray,
                    counts: &mut *args.counts,
                    width: args.width,
                    height: args.height,
                    y_start: y0,
                    y_end: y1,
                    count_row_offset: 0,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                },
                &mut scratch.range,
            )?;
            mask_pixels = mask_pixels.saturating_add(report.mask_pixels);
            y0 = y0.saturating_add(step);
        }

        Ok(DualGridCachedThresholdCountBandsEmitReport { mask_pixels })
    }
}

impl Default for DualGridCachedThresholdCountBandsEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdCountBandsEmitConfig {
            tile_size: 16,
            count_tile_size: 8,
            threshold: 6,
            min_range: 11,
        })
    }
}

impl DualGridCachedThresholdWorkSplitEstimator {
    pub fn new(config: DualGridCachedThresholdWorkSplitEstimateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdWorkSplitEstimateConfig {
        self.config
    }

    pub fn estimate(
        &self,
        args: DualGridCachedThresholdWorkSplitEstimateArgs<'_>,
        _scratch: &mut DualGridCachedThresholdWorkSplitEstimateScratch,
    ) -> EidosResult<DualGridCachedThresholdWorkSplitEstimateReport> {
        if self.config.tile_size < 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold work split estimator tile size is smaller than two",
            });
        }
        if args.width == 0 || args.height == 0 {
            return Ok(DualGridCachedThresholdWorkSplitEstimateReport::default());
        }

        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold work split estimator grid arrays are smaller than dimensions",
            });
        }

        let threshold_u32 = u32::from(self.config.threshold);
        let mut total = 0usize;
        let mut y0 = 0usize;
        while y0 < args.height {
            let y1 = (y0 + shift).min(args.height);
            let row_pixels = y1 - y0;
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let mut x0 = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                if self.cell_is_candidate(&args, tile_y, shifted_tile_y, x0, threshold_u32) {
                    total = total.saturating_add((x1 - x0).saturating_mul(row_pixels));
                }
                x0 += shift;
            }
            y0 += shift;
        }

        let fallback = ((args.height / 2) / shift) * shift;
        if total == 0 {
            return Ok(DualGridCachedThresholdWorkSplitEstimateReport {
                split_y: fallback,
                candidate_pixels: 0,
            });
        }

        let half = total.div_ceil(2);
        let mut acc = 0usize;
        let mut y0 = 0usize;
        while y0 < args.height {
            let y1 = (y0 + shift).min(args.height);
            let row_pixels = y1 - y0;
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let mut row_weight = 0usize;
            let mut x0 = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                if self.cell_is_candidate(&args, tile_y, shifted_tile_y, x0, threshold_u32) {
                    row_weight = row_weight.saturating_add((x1 - x0).saturating_mul(row_pixels));
                }
                x0 += shift;
            }
            acc = acc.saturating_add(row_weight);
            if acc >= half {
                return Ok(DualGridCachedThresholdWorkSplitEstimateReport {
                    split_y: y1.min(args.height),
                    candidate_pixels: total,
                });
            }
            y0 += shift;
        }

        Ok(DualGridCachedThresholdWorkSplitEstimateReport {
            split_y: fallback,
            candidate_pixels: total,
        })
    }

    fn cell_is_candidate(
        &self,
        args: &DualGridCachedThresholdWorkSplitEstimateArgs<'_>,
        tile_y: usize,
        shifted_tile_y: usize,
        x0: usize,
        threshold_u32: u32,
    ) -> bool {
        let tile_size = self.config.tile_size;
        let shift = tile_size / 2;
        let tile_cols = args.width.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let tile_x = (x0 / tile_size).min(tile_cols - 1);
        let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
        let tile_index = tile_y * tile_cols + tile_x;
        let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
        let tile_bg = args.tile_backgrounds[tile_index];
        let shifted_bg = args.shifted_backgrounds[shifted_index];
        if args.tile_ranges[tile_index] < self.config.min_range
            || args.shifted_ranges[shifted_index] < self.config.min_range
            || tile_bg < threshold_u32
            || shifted_bg < threshold_u32
        {
            return false;
        }
        let cutoff = tile_bg
            .saturating_sub(threshold_u32)
            .min(shifted_bg.saturating_sub(threshold_u32))
            .min(255) as u8;
        args.tile_mins[tile_index] <= cutoff && args.shifted_mins[shifted_index] <= cutoff
    }
}

impl Default for DualGridCachedThresholdWorkSplitEstimator {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdWorkSplitEstimateConfig {
            tile_size: 16,
            threshold: 6,
            min_range: 11,
        })
    }
}

impl DualGridCachedThresholdCountEmitter {
    pub fn new(config: DualGridCachedThresholdCountEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridCachedThresholdCountEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: DualGridCachedThresholdCountEmitArgs<'_>,
        scratch: &mut DualGridCachedThresholdCountEmitScratch,
    ) -> EidosResult<DualGridCachedThresholdCountEmitReport> {
        if self.config.tile_size < 2 || self.config.count_tile_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count emitter tile configuration is invalid",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count emitter gray source is smaller than dimensions",
            });
        }
        let tile_size = self.config.tile_size;
        let count_tile_size = self.config.count_tile_size;
        let shift = tile_size / 2;
        let count_cols = args.width / count_tile_size;
        let count_rows = args.height / count_tile_size;
        if args.counts.len() < count_cols.saturating_mul(count_rows) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count emitter output is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 || count_cols == 0 || count_rows == 0 {
            return Ok(DualGridCachedThresholdCountEmitReport::default());
        }

        let tile_cols = args.width.div_ceil(tile_size);
        let tile_rows = args.height.div_ceil(tile_size);
        let shifted_tile_cols = (args.width + shift).div_ceil(tile_size);
        let shifted_tile_rows = (args.height + shift).div_ceil(tile_size);
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        if args.tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
            || args.tile_mins.len() < tile_cols.saturating_mul(tile_rows)
            || args.shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
            || args.cell_mins.len() < cells_x.saturating_mul(cells_y)
            || args.cell_maxs.len() < cells_x.saturating_mul(cells_y)
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid cached threshold count emitter grid arrays are smaller than dimensions",
            });
        }

        args.counts.fill(0);
        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;
        let mut y0 = 0usize;
        while y0 < args.height {
            let y1 = (y0 + shift).min(args.height);
            let tile_y = (y0 / tile_size).min(tile_rows - 1);
            let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
            let cell_row_base = (y0 / shift) * cells_x;
            let count_y = y0 / count_tile_size;
            if count_y >= count_rows {
                break;
            }

            let mut x0 = 0usize;
            let mut cell_x = 0usize;
            while x0 < args.width {
                let x1 = (x0 + shift).min(args.width);
                let count_x = x0 / count_tile_size;
                if count_x >= count_cols {
                    break;
                }
                let tile_x = (x0 / tile_size).min(tile_cols - 1);
                let shifted_tile_x = ((x0 + shift) / tile_size).min(shifted_tile_cols - 1);
                let tile_index = tile_y * tile_cols + tile_x;
                let shifted_index = shifted_tile_y * shifted_tile_cols + shifted_tile_x;
                let tile_bg = args.tile_backgrounds[tile_index];
                let shifted_bg = args.shifted_backgrounds[shifted_index];
                if args.tile_ranges[tile_index] >= self.config.min_range
                    && args.shifted_ranges[shifted_index] >= self.config.min_range
                    && tile_bg >= threshold_u32
                    && shifted_bg >= threshold_u32
                {
                    let cutoff = tile_bg
                        .saturating_sub(threshold_u32)
                        .min(shifted_bg.saturating_sub(threshold_u32))
                        .min(255) as u8;
                    if args.tile_mins[tile_index] <= cutoff
                        && args.shifted_mins[shifted_index] <= cutoff
                    {
                        let cell_index = cell_row_base + cell_x;
                        let cell_min = args.cell_mins[cell_index];
                        if cell_min <= cutoff {
                            let cell_max = args.cell_maxs[cell_index];
                            let count = if cell_max <= cutoff {
                                x1.saturating_sub(x0).saturating_mul(y1 - y0)
                            } else if self.config.min_mixed_cell_range == 0
                                || cell_max.saturating_sub(cell_min)
                                    >= self.config.min_mixed_cell_range
                            {
                                let report = ThresholdRectCounter::new(ThresholdRectCountConfig {
                                    min_count: (self.config.min_dark_pixels > 0)
                                        .then_some(self.config.min_dark_pixels),
                                })
                                .count(
                                    ThresholdRectCountArgs {
                                        gray: args.gray,
                                        stride: args.width,
                                        x0,
                                        x1,
                                        y0,
                                        y1,
                                        cutoff,
                                    },
                                    &mut scratch.rect_count,
                                );
                                if self.config.min_dark_pixels == 0 || report.reached_min_count {
                                    report.count
                                } else {
                                    0
                                }
                            } else {
                                0
                            };
                            if count > 0 {
                                args.counts[count_y * count_cols + count_x] =
                                    count.min(u8::MAX as usize) as u8;
                                mask_pixels = mask_pixels.saturating_add(count);
                            }
                        }
                    }
                }
                x0 += shift;
                cell_x += 1;
            }
            y0 += shift;
        }

        Ok(DualGridCachedThresholdCountEmitReport { mask_pixels })
    }
}

impl Default for DualGridCachedThresholdCountEmitter {
    fn default() -> Self {
        Self::new(DualGridCachedThresholdCountEmitConfig {
            tile_size: 16,
            count_tile_size: 8,
            threshold: 6,
            min_range: 11,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
        })
    }
}

impl TraceDualGridCachedThresholdCountMaskEmitter {
    pub fn new(config: TraceDualGridCachedThresholdCountMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdCountMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceDualGridCachedThresholdCountMaskEmitArgs<'_>,
        scratch: &mut TraceDualGridCachedThresholdCountMaskEmitScratch,
    ) -> EidosResult<TraceDualGridCachedThresholdCountMaskEmitReport> {
        DualGridCachedThresholdCountMaskFullEmitter::new(self.config).emit(
            DualGridCachedThresholdCountMaskEmitFullArgs {
                gray: args.gray,
                mask: args.mask,
                counts: args.counts,
                width: args.width,
                height: args.height,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
            },
            &mut scratch.full_emit,
        )
    }
}

impl Default for TraceDualGridCachedThresholdCountMaskEmitter {
    fn default() -> Self {
        Self::new(TraceDualGridCachedThresholdCountMaskEmitConfig::default())
    }
}

impl TraceDualGridCachedThresholdCountEmitter {
    pub fn new(config: TraceDualGridCachedThresholdCountEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCachedThresholdCountEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceDualGridCachedThresholdCountEmitArgs<'_>,
        scratch: &mut TraceDualGridCachedThresholdCountEmitScratch,
    ) -> EidosResult<TraceDualGridCachedThresholdCountEmitReport> {
        DualGridCachedThresholdCountEmitter::new(self.config).emit(
            DualGridCachedThresholdCountEmitArgs {
                gray: args.gray,
                counts: args.counts,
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
            &mut scratch.count_emit,
        )
    }
}

impl Default for TraceDualGridCachedThresholdCountEmitter {
    fn default() -> Self {
        Self::new(TraceDualGridCachedThresholdCountEmitConfig {
            tile_size: 16,
            count_tile_size: 8,
            threshold: 6,
            min_range: 11,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn mark_count_tile_threshold_mask(
    gray: &[u8],
    mask: &mut [u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    mask_y_offset: usize,
    cutoff: u8,
) -> u8 {
    let mut count = 0u8;
    for y in y0..y1 {
        let src_row = y * stride;
        let dst_row = (y - mask_y_offset) * stride;
        for x in x0..x1 {
            if gray[src_row + x] <= cutoff {
                mask[dst_row + x] = 255;
                count = count.saturating_add(1);
            }
        }
    }
    count
}

#[allow(clippy::too_many_arguments)]
fn count_rect_threshold_pixels(
    gray: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    cutoff: u8,
    min_count: usize,
) -> bool {
    let mut count = 0usize;
    for y in y0..y1 {
        let row_base = y.saturating_mul(stride);
        for x in x0..x1 {
            if gray[row_base + x] <= cutoff {
                count += 1;
                if count >= min_count {
                    return true;
                }
            }
        }
    }
    false
}

impl RowThresholdBitmask16Reader {
    pub fn new(config: RowThresholdBitmask16Config) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RowThresholdBitmask16Config {
        self.config
    }

    #[allow(unsafe_code)]
    pub fn read(
        &self,
        args: RowThresholdBitmask16Args<'_>,
        _scratch: &mut RowThresholdBitmask16Scratch,
    ) -> RowThresholdBitmask16Report {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready() && args.x0.saturating_add(16) <= args.row.len() {
            return unsafe { self.read_neon_aarch64(args.row, args.x0, args.cutoff) };
        }

        let mut bits = 0u16;
        for dx in 0..16 {
            let x = args.x0 + dx;
            if x < args.row.len() && args.row[x] <= args.cutoff {
                bits |= 1u16 << dx;
            }
        }
        RowThresholdBitmask16Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    pub fn read_frame(
        &self,
        args: RowThresholdBitmask16FrameArgs<'_>,
        scratch: &mut RowThresholdBitmask16Scratch,
    ) -> RowThresholdBitmask16Report {
        let row_start = args.y.saturating_mul(args.stride);
        if row_start >= args.gray.len() {
            return RowThresholdBitmask16Report::default();
        }
        let row_end = row_start.saturating_add(args.stride).min(args.gray.len());
        self.read(
            RowThresholdBitmask16Args {
                row: &args.gray[row_start..row_end],
                x0: args.x0,
                cutoff: args.cutoff,
            },
            scratch,
        )
    }

    #[allow(unsafe_code)]
    pub fn read_bits(
        &self,
        args: RowThresholdBitmask16Args<'_>,
        _scratch: &mut RowThresholdBitmask16Scratch,
    ) -> u16 {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready() && args.x0.saturating_add(16) <= args.row.len() {
            return unsafe { self.read_bits_neon_aarch64(args.row, args.x0, args.cutoff) };
        }

        let mut bits = 0u16;
        for dx in 0..16 {
            let x = args.x0 + dx;
            if x < args.row.len() && args.row[x] <= args.cutoff {
                bits |= 1u16 << dx;
            }
        }
        bits
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[allow(unsafe_code)]
    unsafe fn read_neon_aarch64(
        &self,
        row: &[u8],
        x0: usize,
        cutoff: u8,
    ) -> RowThresholdBitmask16Report {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        use core::arch::aarch64::*;
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        use eidos_frame::armv7::neon::*;

        let values = unsafe { vld1q_u8(row.as_ptr().add(x0)) };
        let maskv = unsafe { vcleq_u8(values, vdupq_n_u8(cutoff)) };
        let bits = unsafe { neon_movemask16_u8(maskv) };
        RowThresholdBitmask16Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[allow(unsafe_code)]
    unsafe fn read_bits_neon_aarch64(&self, row: &[u8], x0: usize, cutoff: u8) -> u16 {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        use core::arch::aarch64::*;
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        use eidos_frame::armv7::neon::*;

        let values = unsafe { vld1q_u8(row.as_ptr().add(x0)) };
        let maskv = unsafe { vcleq_u8(values, vdupq_n_u8(cutoff)) };
        unsafe { neon_movemask16_u8(maskv) }
    }
}

impl Default for RowThresholdBitmask16Reader {
    fn default() -> Self {
        Self::new(RowThresholdBitmask16Config)
    }
}

impl TraceRowThresholdBitmask16Reader {
    pub fn new(config: TraceRowThresholdBitmask16Config) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceRowThresholdBitmask16Config {
        self.config
    }

    pub fn read(
        &self,
        args: TraceRowThresholdBitmask16Args<'_>,
        scratch: &mut TraceRowThresholdBitmask16Scratch,
    ) -> TraceRowThresholdBitmask16Report {
        RowThresholdBitmask16Reader::new(self.config).read(args, &mut scratch.read)
    }

    pub fn read_frame(
        &self,
        args: TraceRowThresholdBitmask16FrameArgs<'_>,
        scratch: &mut TraceRowThresholdBitmask16Scratch,
    ) -> TraceRowThresholdBitmask16Report {
        RowThresholdBitmask16Reader::new(self.config).read_frame(args, &mut scratch.read)
    }
}

impl Default for TraceRowThresholdBitmask16Reader {
    fn default() -> Self {
        Self::new(RowThresholdBitmask16Config)
    }
}

impl TraceRowThresholdBitmask16CleanReader {
    pub fn new(config: TraceRowThresholdBitmask16CleanConfig) -> Self {
        Self {
            reader: TraceRowThresholdBitmask16Reader::new(config),
        }
    }

    pub fn config(&self) -> TraceRowThresholdBitmask16CleanConfig {
        self.reader.config()
    }

    pub fn read(
        &self,
        args: TraceRowThresholdBitmask16CleanArgs<'_>,
        scratch: &mut TraceRowThresholdBitmask16CleanScratch,
    ) -> TraceRowThresholdBitmask16CleanReport {
        self.reader.read(args, scratch)
    }

    pub fn read_frame(
        &self,
        args: TraceRowThresholdBitmask16FrameCleanArgs<'_>,
        scratch: &mut TraceRowThresholdBitmask16CleanScratch,
    ) -> TraceRowThresholdBitmask16CleanReport {
        self.reader.read_frame(args, scratch)
    }
}

impl Default for TraceRowThresholdBitmask16CleanReader {
    fn default() -> Self {
        Self::new(RowThresholdBitmask16Config)
    }
}

impl RowThresholdBitmaskWideReader {
    pub fn new() -> Self {
        Self {
            bitmask16: RowThresholdBitmask16Reader::default(),
        }
    }

    pub fn read_same_cutoff_u32(
        &self,
        args: RowThresholdBitmask32SameCutoffArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask32Report {
        let bits0 = self.read_chunk(args.gray, args.row_base, args.x0, args.cutoff, scratch);
        let bits1 = self.read_chunk(
            args.gray,
            args.row_base,
            args.x0.saturating_add(16),
            args.cutoff,
            scratch,
        );
        let bits = u32::from(bits0) | (u32::from(bits1) << 16);
        RowThresholdBitmask32Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    pub fn read_cutoffs_u32(
        &self,
        args: RowThresholdBitmask32CutoffsArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask32Report {
        let bits0 = self.read_chunk(args.gray, args.row_base, args.x0, args.cutoff0, scratch);
        let bits1 = self.read_chunk(
            args.gray,
            args.row_base,
            args.x0.saturating_add(16),
            args.cutoff1,
            scratch,
        );
        let bits = u32::from(bits0) | (u32::from(bits1) << 16);
        RowThresholdBitmask32Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    #[allow(unsafe_code)]
    pub fn read_same_cutoff_u64(
        &self,
        args: RowThresholdBitmask64SameCutoffArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask64Report {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready()
            && args.count > 1
            && args.count <= 4
            && args
                .row_base
                .saturating_add(args.x0)
                .saturating_add(args.count * 16)
                <= args.gray.len()
        {
            return unsafe {
                read_same_cutoff_u64_neon_aarch64(
                    args.gray,
                    args.row_base + args.x0,
                    args.cutoff,
                    args.count,
                )
            };
        }

        let mut bits = 0u64;
        for index in 0..args.count.min(4) {
            bits |= u64::from(self.read_chunk(
                args.gray,
                args.row_base,
                args.x0.saturating_add(index * 16),
                args.cutoff,
                scratch,
            )) << (index * 16);
        }
        RowThresholdBitmask64Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(bits),
        }
    }

    #[allow(unsafe_code)]
    pub fn read_same_cutoff_bits_u64(
        &self,
        args: RowThresholdBitmask64SameCutoffArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> u64 {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready()
            && args.count > 1
            && args.count <= 4
            && args
                .row_base
                .saturating_add(args.x0)
                .saturating_add(args.count * 16)
                <= args.gray.len()
        {
            if row_threshold_unroll_same_cutoff_bits_enabled() {
                return unsafe {
                    read_same_cutoff_bits_u64_neon_aarch64_unrolled(
                        args.gray,
                        args.row_base + args.x0,
                        args.cutoff,
                        args.count,
                    )
                };
            }
            return unsafe {
                read_same_cutoff_bits_u64_neon_aarch64(
                    args.gray,
                    args.row_base + args.x0,
                    args.cutoff,
                    args.count,
                )
            };
        }

        let mut bits = 0u64;
        for index in 0..args.count.min(4) {
            bits |= u64::from(self.read_chunk(
                args.gray,
                args.row_base,
                args.x0.saturating_add(index * 16),
                args.cutoff,
                scratch,
            )) << (index * 16);
        }
        bits
    }

    pub fn read_cutoffs_u64(
        &self,
        args: RowThresholdBitmask64CutoffsArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask64Report {
        let mut bits = 0u64;
        for (index, cutoff) in args
            .cutoffs
            .iter()
            .copied()
            .enumerate()
            .take(args.count.min(4))
        {
            bits |= u64::from(self.read_chunk(
                args.gray,
                args.row_base,
                args.x0.saturating_add(index * 16),
                cutoff,
                scratch,
            )) << (index * 16);
        }
        RowThresholdBitmask64Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(bits),
        }
    }

    fn read_chunk(
        &self,
        gray: &[u8],
        row_base: usize,
        x0: usize,
        cutoff: u8,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> u16 {
        if row_base >= gray.len() {
            return 0;
        }
        self.bitmask16
            .read(
                RowThresholdBitmask16Args {
                    row: &gray[row_base..],
                    x0,
                    cutoff,
                },
                &mut scratch.bitmask16,
            )
            .bits
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn read_same_cutoff_u64_neon_aarch64(
    gray: &[u8],
    start: usize,
    cutoff: u8,
    count: usize,
) -> RowThresholdBitmask64Report {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let cutv = unsafe { vdupq_n_u8(cutoff) };
    let mut bits = 0u64;
    for index in 0..count.min(4) {
        let values = unsafe { vld1q_u8(gray.as_ptr().add(start + index * 16)) };
        let maskv = unsafe { vcleq_u8(values, cutv) };
        bits |= u64::from(unsafe { neon_movemask16_u8(maskv) }) << (index * 16);
    }
    RowThresholdBitmask64Report {
        bits,
        pixel_count: row_threshold_bit_count_u8(bits),
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn read_same_cutoff_bits_u64_neon_aarch64(
    gray: &[u8],
    start: usize,
    cutoff: u8,
    count: usize,
) -> u64 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let cutv = unsafe { vdupq_n_u8(cutoff) };
    let mut bits = 0u64;
    for index in 0..count.min(4) {
        let values = unsafe { vld1q_u8(gray.as_ptr().add(start + index * 16)) };
        let maskv = unsafe { vcleq_u8(values, cutv) };
        bits |= u64::from(unsafe { neon_movemask16_u8(maskv) }) << (index * 16);
    }
    bits
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn read_same_cutoff_bits_u64_neon_aarch64_unrolled(
    gray: &[u8],
    start: usize,
    cutoff: u8,
    count: usize,
) -> u64 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let cutv = unsafe { vdupq_n_u8(cutoff) };
    let values0 = unsafe { vld1q_u8(gray.as_ptr().add(start)) };
    let mask0 = unsafe { vcleq_u8(values0, cutv) };
    let mut bits = u64::from(unsafe { neon_movemask16_u8(mask0) });
    if count <= 1 {
        return bits;
    }

    let values1 = unsafe { vld1q_u8(gray.as_ptr().add(start + 16)) };
    let mask1 = unsafe { vcleq_u8(values1, cutv) };
    bits |= u64::from(unsafe { neon_movemask16_u8(mask1) }) << 16;
    if count <= 2 {
        return bits;
    }

    let values2 = unsafe { vld1q_u8(gray.as_ptr().add(start + 32)) };
    let mask2 = unsafe { vcleq_u8(values2, cutv) };
    bits |= u64::from(unsafe { neon_movemask16_u8(mask2) }) << 32;
    if count <= 3 {
        return bits;
    }

    let values3 = unsafe { vld1q_u8(gray.as_ptr().add(start + 48)) };
    let mask3 = unsafe { vcleq_u8(values3, cutv) };
    bits | (u64::from(unsafe { neon_movemask16_u8(mask3) }) << 48)
}

#[inline(always)]
fn row_threshold_bit_count_u8(bits: u64) -> u8 {
    if direct_skip_run_mask_pixel_counts_enabled() {
        0
    } else {
        bits.count_ones() as u8
    }
}

impl Default for RowThresholdBitmaskWideReader {
    fn default() -> Self {
        Self::new()
    }
}

impl RowThresholdBitmask16Filler {
    pub fn new(config: RowThresholdBitmask16FillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RowThresholdBitmask16FillConfig {
        self.config
    }

    #[allow(unsafe_code)]
    pub fn fill(
        &self,
        args: RowThresholdBitmask16FillArgs<'_>,
        scratch: &mut RowThresholdBitmask16FillScratch,
    ) -> RowThresholdBitmask16FillReport {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready() && args.x0.saturating_add(16) <= args.stride {
            return unsafe { self.fill_neon_aarch64(args) };
        }

        let reader = RowThresholdBitmask16Reader::default();
        let mut report = RowThresholdBitmask16FillReport::default();
        for dy in 0..args.rows {
            let dst_index = dy
                .saturating_mul(args.dst_stride)
                .saturating_add(args.dst_offset);
            if dst_index >= args.dst.len() {
                break;
            }
            let row_start = args.y0.saturating_add(dy).saturating_mul(args.stride);
            if row_start >= args.gray.len() {
                break;
            }
            let row_end = row_start.saturating_add(args.stride).min(args.gray.len());
            let bits = reader
                .read(
                    RowThresholdBitmask16Args {
                        row: &args.gray[row_start..row_end],
                        x0: args.x0,
                        cutoff: args.cutoff,
                    },
                    &mut scratch.bitmask,
                )
                .bits;
            args.dst[dst_index] = match self.config.fill_gap {
                crate::BitmaskRunGap::None => bits,
                crate::BitmaskRunGap::FillOne => crate::fill_bitmask16_gap1(bits),
                crate::BitmaskRunGap::FillTwo => crate::fill_bitmask16_gap2(bits),
            };
            report.row_count = report.row_count.saturating_add(1);
        }
        report
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[allow(unsafe_code)]
    unsafe fn fill_neon_aarch64(
        &self,
        args: RowThresholdBitmask16FillArgs<'_>,
    ) -> RowThresholdBitmask16FillReport {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        use core::arch::aarch64::*;
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        use eidos_frame::armv7::neon::*;

        let mut report = RowThresholdBitmask16FillReport::default();
        let cutv = unsafe { vdupq_n_u8(args.cutoff) };
        for dy in 0..args.rows {
            let dst_index = dy
                .saturating_mul(args.dst_stride)
                .saturating_add(args.dst_offset);
            if dst_index >= args.dst.len() {
                break;
            }
            let row = args
                .y0
                .saturating_add(dy)
                .saturating_mul(args.stride)
                .saturating_add(args.x0);
            if row.saturating_add(16) > args.gray.len() {
                break;
            }
            let values = unsafe { vld1q_u8(args.gray.as_ptr().add(row)) };
            let maskv = unsafe { vcleq_u8(values, cutv) };
            let bits = unsafe { neon_movemask16_u8(maskv) };
            args.dst[dst_index] = match self.config.fill_gap {
                crate::BitmaskRunGap::None => bits,
                crate::BitmaskRunGap::FillOne => crate::fill_bitmask16_gap1(bits),
                crate::BitmaskRunGap::FillTwo => crate::fill_bitmask16_gap2(bits),
            };
            report.row_count = report.row_count.saturating_add(1);
        }
        report
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn neon_movemask16_u8(maskv: neon_arch::uint8x16_t) -> u16 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    if row_threshold_movemask_addv_enabled() {
        return unsafe { neon_movemask16_u8_addv(maskv) };
    }

    let weights8 = unsafe { vcreate_u8(0x8040_2010_0804_0201) };
    let weights = unsafe { vcombine_u8(weights8, weights8) };
    let masked = unsafe { vandq_u8(maskv, weights) };
    let pair16 = unsafe { vpaddlq_u8(masked) };
    let pair32 = unsafe { vpaddlq_u16(pair16) };
    let pair64 = unsafe { vpaddlq_u32(pair32) };
    let lo = unsafe { vgetq_lane_u64::<0>(pair64) as u16 };
    let hi = unsafe { vgetq_lane_u64::<1>(pair64) as u16 };
    lo | (hi << 8)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn neon_movemask16_u8_addv(maskv: neon_arch::uint8x16_t) -> u16 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let weights8 = unsafe { vcreate_u8(0x8040_2010_0804_0201) };
    let weights = unsafe { vcombine_u8(weights8, weights8) };
    let masked = unsafe { vandq_u8(maskv, weights) };
    let lo = unsafe { vaddv_u8(vget_low_u8(masked)) } as u16;
    let hi = unsafe { vaddv_u8(vget_high_u8(masked)) } as u16;
    lo | (hi << 8)
}

impl Default for RowThresholdBitmask16Filler {
    fn default() -> Self {
        Self::new(RowThresholdBitmask16FillConfig {
            fill_gap: crate::BitmaskRunGap::None,
        })
    }
}

impl Default for RowThresholdBitmask16FillConfig {
    fn default() -> Self {
        Self {
            fill_gap: crate::BitmaskRunGap::None,
        }
    }
}

impl ThresholdRectCounter {
    pub fn new(config: ThresholdRectCountConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdRectCountConfig {
        self.config
    }

    pub fn count(
        &self,
        args: ThresholdRectCountArgs<'_>,
        scratch: &mut ThresholdRectCountScratch,
    ) -> ThresholdRectCountReport {
        if self.config.min_count == Some(0) {
            return ThresholdRectCountReport {
                reached_min_count: true,
                ..ThresholdRectCountReport::default()
            };
        }
        let reader = RowThresholdBitmask16Reader::default();
        let mut count = 0usize;
        let width = args.x1.saturating_sub(args.x0);
        for y in args.y0..args.y1 {
            let row_start = y.saturating_mul(args.stride);
            if row_start >= args.gray.len() {
                break;
            }
            let row_end = row_start.saturating_add(args.stride).min(args.gray.len());
            let row = &args.gray[row_start..row_end];
            if width == 16 {
                count = count.saturating_add(usize::from(
                    reader
                        .read(
                            RowThresholdBitmask16Args {
                                row,
                                x0: args.x0,
                                cutoff: args.cutoff,
                            },
                            &mut scratch.bitmask,
                        )
                        .pixel_count,
                ));
            } else {
                let x0 = args.x0.min(row.len());
                let x1 = args.x1.min(row.len());
                for x in x0..x1 {
                    count = count.saturating_add(usize::from(row[x] <= args.cutoff));
                }
            }
            if self
                .config
                .min_count
                .is_some_and(|min_count| count >= min_count)
            {
                return ThresholdRectCountReport {
                    count,
                    reached_min_count: true,
                };
            }
        }
        ThresholdRectCountReport {
            count,
            reached_min_count: false,
        }
    }
}

impl Default for ThresholdRectCounter {
    fn default() -> Self {
        Self::new(ThresholdRectCountConfig::default())
    }
}

impl ThresholdRectMaskEmitter {
    pub fn new(config: ThresholdRectMaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdRectMaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: ThresholdRectMaskEmitArgs<'_>,
        _scratch: &mut ThresholdRectMaskEmitScratch,
    ) -> ThresholdRectMaskEmitReport {
        let mut count = 0u16;
        for y in args.y0..args.y1 {
            let src_row = y.saturating_mul(args.stride);
            let Some(dst_y) = y.checked_sub(args.dst_y_start) else {
                continue;
            };
            let dst_row = dst_y.saturating_mul(args.stride);
            if src_row >= args.src.len() || dst_row >= args.dst.len() {
                break;
            }
            let src_row_end = src_row.saturating_add(args.stride).min(args.src.len());
            let dst_row_end = dst_row.saturating_add(args.stride).min(args.dst.len());
            let x0 = args
                .x0
                .min(src_row_end - src_row)
                .min(dst_row_end - dst_row);
            let x1 = args
                .x1
                .min(src_row_end - src_row)
                .min(dst_row_end - dst_row);
            for x in x0..x1 {
                if args.src[src_row + x] <= args.cutoff {
                    args.dst[dst_row + x] = 255;
                    count = count.saturating_add(1);
                }
            }
        }
        ThresholdRectMaskEmitReport { pixel_count: count }
    }
}

impl Default for ThresholdRectMaskEmitter {
    fn default() -> Self {
        Self::new(ThresholdRectMaskEmitConfig)
    }
}

impl ThresholdQuad16MaskEmitter {
    pub fn new(config: ThresholdQuad16MaskEmitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdQuad16MaskEmitConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: ThresholdQuad16MaskEmitArgs<'_>,
        _scratch: &mut ThresholdQuad16MaskEmitScratch,
    ) -> ThresholdQuad16MaskEmitReport {
        let mut counts = [0u16; 4];
        for dy in 0..16 {
            let src_row = args.y0.saturating_add(dy).saturating_mul(args.stride);
            let Some(dst_y) = args.y0.saturating_add(dy).checked_sub(args.dst_y_start) else {
                continue;
            };
            let dst_row = dst_y.saturating_mul(args.stride);
            if src_row >= args.src.len() || dst_row >= args.dst.len() {
                break;
            }
            let src_row_end = src_row.saturating_add(args.stride).min(args.src.len());
            let dst_row_end = dst_row.saturating_add(args.stride).min(args.dst.len());
            let max_dx = 16
                .min(src_row_end.saturating_sub(src_row).saturating_sub(args.x0))
                .min(dst_row_end.saturating_sub(dst_row).saturating_sub(args.x0));
            let offset = if dy < 8 { 0 } else { 2 };
            for dx in 0..max_dx {
                if args.src[src_row + args.x0 + dx] <= args.cutoff {
                    args.dst[dst_row + args.x0 + dx] = 255;
                    counts[offset + usize::from(dx >= 8)] =
                        counts[offset + usize::from(dx >= 8)].saturating_add(1);
                }
            }
        }
        ThresholdQuad16MaskEmitReport { counts }
    }
}

impl Default for ThresholdQuad16MaskEmitter {
    fn default() -> Self {
        Self::new(ThresholdQuad16MaskEmitConfig)
    }
}

impl ThresholdQuad16Counter {
    pub fn new(config: ThresholdQuad16CountConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdQuad16CountConfig {
        self.config
    }

    pub fn count(
        &self,
        args: ThresholdQuad16CountArgs<'_>,
        _scratch: &mut ThresholdQuad16CountScratch,
    ) -> ThresholdQuad16CountReport {
        let mut counts = [0u16; 4];
        for dy in 0..16 {
            let row = args.y0.saturating_add(dy).saturating_mul(args.stride);
            if row >= args.src.len() {
                break;
            }
            let row_end = row.saturating_add(args.stride).min(args.src.len());
            let max_dx = 16.min(row_end.saturating_sub(row).saturating_sub(args.x0));
            let offset = if dy < 8 { 0 } else { 2 };
            for dx in 0..max_dx {
                if args.src[row + args.x0 + dx] <= args.cutoff {
                    counts[offset + usize::from(dx >= 8)] =
                        counts[offset + usize::from(dx >= 8)].saturating_add(1);
                }
            }
        }
        ThresholdQuad16CountReport { counts }
    }
}

impl Default for ThresholdQuad16Counter {
    fn default() -> Self {
        Self::new(ThresholdQuad16CountConfig)
    }
}

impl ThresholdQuad16StatsCollector {
    pub fn new(config: ThresholdQuad16StatsConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ThresholdQuad16StatsConfig {
        self.config
    }

    pub fn collect(
        &self,
        args: ThresholdQuad16StatsArgs<'_>,
        _scratch: &mut ThresholdQuad16StatsScratch,
    ) -> ThresholdQuad16StatsReport {
        let mut report = ThresholdQuad16StatsReport::default();
        for dy in 0..16 {
            let row = args.y0.saturating_add(dy).saturating_mul(args.stride);
            if row >= args.src.len() {
                break;
            }
            let row_end = row.saturating_add(args.stride).min(args.src.len());
            let max_dx = 16.min(row_end.saturating_sub(row).saturating_sub(args.x0));
            let quadrant_y = usize::from(dy >= 8) * 2;
            for dx in 0..max_dx {
                let quadrant = quadrant_y + usize::from(dx >= 8);
                let value = args.src[row + args.x0 + dx];
                report.counts[quadrant] =
                    report.counts[quadrant].saturating_add(u16::from(value <= args.cutoff));
                report.sums[quadrant] = report.sums[quadrant].saturating_add(u16::from(value));
                report.mins[quadrant] = report.mins[quadrant].min(value);
                report.maxs[quadrant] = report.maxs[quadrant].max(value);
            }
        }
        report
    }
}

impl Default for ThresholdQuad16StatsCollector {
    fn default() -> Self {
        Self::new(ThresholdQuad16StatsConfig)
    }
}

impl TileRectStatsCollector {
    pub fn new(config: TileRectStatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> TileRectStatsConfig {
        self.config
    }

    pub fn collect(
        &self,
        args: TileRectStatsArgs<'_>,
        _scratch: &mut TileRectStatsScratch,
    ) -> TileRectStatsReport {
        let _ = self.config;
        let mut report = TileRectStatsReport {
            min: u8::MAX,
            ..TileRectStatsReport::default()
        };
        for y in args.y0..args.y1 {
            let row = y.saturating_mul(args.stride);
            if row >= args.src.len() {
                break;
            }
            let row_end = row.saturating_add(args.stride).min(args.src.len());
            let x0 = args.x0.min(row_end - row);
            let x1 = args.x1.min(row_end - row);
            for x in x0..x1 {
                let value = args.src[row + x];
                report.sum = report.sum.saturating_add(u32::from(value));
                report.min = report.min.min(value);
                report.max = report.max.max(value);
            }
        }
        report
    }
}

impl Default for TileRectStatsCollector {
    fn default() -> Self {
        Self::new(TileRectStatsConfig)
    }
}

impl ImageTileGridStatsBuilder {
    pub fn new(config: ImageTileGridStatsBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ImageTileGridStatsBuildConfig {
        self.config
    }

    pub fn build(
        &self,
        args: ImageTileGridStatsBuildArgs<'_>,
        scratch: &mut ImageTileGridStatsBuildScratch,
    ) -> EidosResult<ImageTileGridStatsBuildReport> {
        if self.config.tile_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image tile grid stats builder tile size is zero",
            });
        }
        if args.src.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image tile grid stats builder source is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 {
            args.means.clear();
            args.backgrounds.clear();
            args.ranges.clear();
            args.mins.clear();
            return Ok(ImageTileGridStatsBuildReport::default());
        }

        let tile_size = self.config.tile_size;
        let cols = (args.width + self.config.x_shift).div_ceil(tile_size);
        let rows = (args.height + self.config.y_shift).div_ceil(tile_size);
        let tiles = cols.saturating_mul(rows);
        args.means.resize(tiles, 0);
        args.backgrounds.resize(tiles, 0);
        args.ranges.resize(tiles, 0);
        args.mins.resize(tiles, 0);

        for ty in 0..rows {
            let padded_y0 = ty * tile_size;
            let padded_y1 = (padded_y0 + tile_size).min(args.height + self.config.y_shift);
            let y0 = padded_y0
                .saturating_sub(self.config.y_shift)
                .min(args.height.saturating_sub(1));
            let y1 = padded_y1
                .saturating_sub(self.config.y_shift)
                .max(y0 + 1)
                .min(args.height);
            for tx in 0..cols {
                let padded_x0 = tx * tile_size;
                let padded_x1 = (padded_x0 + tile_size).min(args.width + self.config.x_shift);
                let x0 = padded_x0
                    .saturating_sub(self.config.x_shift)
                    .min(args.width.saturating_sub(1));
                let x1 = padded_x1
                    .saturating_sub(self.config.x_shift)
                    .max(x0 + 1)
                    .min(args.width);
                let stats = TileRectStatsCollector::default().collect(
                    TileRectStatsArgs {
                        src: args.src,
                        stride: args.width,
                        x0,
                        x1,
                        y0,
                        y1,
                    },
                    &mut scratch.tile_stats,
                );
                let n = ((y1 - y0) * (x1 - x0)) as u32;
                let index = ty * cols + tx;
                args.means[index] = (stats.sum + n / 2) / n.max(1);
                args.mins[index] = stats.min;
                args.ranges[index] = stats.max.saturating_sub(stats.min);
            }
        }

        crate::GridMeanSmoother::new(crate::GridMeanSmoothConfig {
            radius: self.config.smooth_radius,
        })
        .smooth(
            crate::GridMeanSmoothArgs {
                src: args.means,
                dst: args.backgrounds,
                cols,
                rows,
            },
            &mut scratch.smooth,
        );

        Ok(ImageTileGridStatsBuildReport { cols, rows, tiles })
    }
}

impl ImageTileGridStatsBuildCleaner {
    pub fn new(config: ImageTileGridStatsBuildCleanConfig) -> Self {
        Self {
            builder: ImageTileGridStatsBuilder::new(config),
        }
    }

    pub fn config(&self) -> ImageTileGridStatsBuildCleanConfig {
        self.builder.config()
    }

    pub fn build(
        &self,
        args: ImageTileGridStatsBuildCleanArgs<'_>,
        scratch: &mut ImageTileGridStatsBuildCleanScratch,
    ) -> EidosResult<ImageTileGridStatsBuildCleanReport> {
        self.builder.build(args, scratch)
    }
}

impl Default for ImageTileGridStatsBuilder {
    fn default() -> Self {
        Self::new(ImageTileGridStatsBuildConfig {
            tile_size: 16,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: 1,
        })
    }
}

impl Default for ImageTileGridStatsBuildCleaner {
    fn default() -> Self {
        Self::new(ImageTileGridStatsBuildCleanConfig {
            tile_size: 16,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: 1,
        })
    }
}

impl ImageCellGridStatsBuilder {
    pub fn new(config: ImageCellGridStatsBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ImageCellGridStatsBuildConfig {
        self.config
    }

    pub fn build(
        &self,
        args: ImageCellGridStatsBuildArgs<'_>,
        scratch: &mut ImageCellGridStatsBuildScratch,
    ) -> EidosResult<ImageCellGridStatsBuildReport> {
        if self.config.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image cell grid stats builder cell size is zero",
            });
        }
        if args.src.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image cell grid stats builder source is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 {
            args.sums.clear();
            args.mins.clear();
            args.maxs.clear();
            return Ok(ImageCellGridStatsBuildReport::default());
        }

        let cell_size = self.config.cell_size;
        let cols = args.width.div_ceil(cell_size);
        let rows = args.height.div_ceil(cell_size);
        let cells = cols.saturating_mul(rows);
        args.sums.resize(cells, 0);
        args.mins.resize(cells, 0);
        args.maxs.resize(cells, 0);

        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready() && cell_size == 16 {
            fill_cell16_stats_neon(
                args.src,
                args.width,
                args.height,
                cols,
                args.sums,
                args.mins,
                args.maxs,
            );
            return Ok(ImageCellGridStatsBuildReport { cols, rows, cells });
        }

        for cy in 0..rows {
            let y0 = cy * cell_size;
            let y1 = (y0 + cell_size).min(args.height);
            for cx in 0..cols {
                let x0 = cx * cell_size;
                let x1 = (x0 + cell_size).min(args.width);
                let stats = TileRectStatsCollector::default().collect(
                    TileRectStatsArgs {
                        src: args.src,
                        stride: args.width,
                        x0,
                        x1,
                        y0,
                        y1,
                    },
                    &mut scratch.tile_stats,
                );
                let index = cy * cols + cx;
                args.sums[index] = stats.sum;
                args.mins[index] = stats.min;
                args.maxs[index] = stats.max;
            }
        }

        Ok(ImageCellGridStatsBuildReport { cols, rows, cells })
    }

    pub fn build_row_range(
        &self,
        args: ImageCellGridStatsBuildArgs<'_>,
        y_start: usize,
        y_end: usize,
        scratch: &mut ImageCellGridStatsBuildScratch,
    ) -> EidosResult<ImageCellGridStatsBuildReport> {
        if self.config.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image cell grid stats builder cell size is zero",
            });
        }
        if y_start > y_end
            || y_end > args.height
            || !y_start.is_multiple_of(self.config.cell_size)
            || (y_end != args.height && !y_end.is_multiple_of(self.config.cell_size))
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image cell grid stats builder row range is not cell aligned",
            });
        }
        if args.src.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image cell grid stats builder source is smaller than dimensions",
            });
        }
        if args.width == 0 || args.height == 0 {
            args.sums.clear();
            args.mins.clear();
            args.maxs.clear();
            return Ok(ImageCellGridStatsBuildReport::default());
        }

        let cell_size = self.config.cell_size;
        let cols = args.width.div_ceil(cell_size);
        let rows = args.height.div_ceil(cell_size);
        let cells = cols.saturating_mul(rows);
        args.sums.resize(cells, 0);
        args.mins.resize(cells, 0);
        args.maxs.resize(cells, 0);
        let row_start = y_start / cell_size;
        let row_end = y_end.div_ceil(cell_size).min(rows);

        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready() && cell_size == 16 {
            fill_cell16_stats_neon_range(
                args.src,
                args.width,
                args.height,
                cols,
                row_start,
                row_end,
                args.sums,
                args.mins,
                args.maxs,
            );
            return Ok(ImageCellGridStatsBuildReport { cols, rows, cells });
        }

        for cy in row_start..row_end {
            let y0 = cy * cell_size;
            let y1 = (y0 + cell_size).min(args.height);
            for cx in 0..cols {
                let x0 = cx * cell_size;
                let x1 = (x0 + cell_size).min(args.width);
                let stats = TileRectStatsCollector::default().collect(
                    TileRectStatsArgs {
                        src: args.src,
                        stride: args.width,
                        x0,
                        x1,
                        y0,
                        y1,
                    },
                    &mut scratch.tile_stats,
                );
                let index = cy * cols + cx;
                args.sums[index] = stats.sum;
                args.mins[index] = stats.min;
                args.maxs[index] = stats.max;
            }
        }

        Ok(ImageCellGridStatsBuildReport { cols, rows, cells })
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
fn fill_cell16_stats_neon(
    src: &[u8],
    width: usize,
    height: usize,
    cell_cols: usize,
    cell_sums: &mut [u32],
    cell_mins: &mut [u8],
    cell_maxs: &mut [u8],
) {
    const CELL: usize = 16;

    let cell_rows = height.div_ceil(CELL);
    fill_cell16_stats_neon_range(
        src, width, height, cell_cols, 0, cell_rows, cell_sums, cell_mins, cell_maxs,
    );
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
fn fill_cell16_stats_neon_range(
    src: &[u8],
    width: usize,
    height: usize,
    cell_cols: usize,
    row_start: usize,
    row_end: usize,
    cell_sums: &mut [u32],
    cell_mins: &mut [u8],
    cell_maxs: &mut [u8],
) {
    const CELL: usize = 16;

    for cy in row_start..row_end {
        let y0 = cy * CELL;
        let y1 = (y0 + CELL).min(height);
        let row_base = cy * cell_cols;
        let mut cx = 0usize;
        while cx + 3 < cell_cols && cx * CELL + CELL * 4 <= width {
            let stats = unsafe { neon_four_cell16_stats_u8(src, width, cx * CELL, y0, y1) };
            let index = row_base + cx;
            for (offset, (sum, cell_min, cell_max)) in stats.into_iter().enumerate() {
                cell_sums[index + offset] = sum;
                cell_mins[index + offset] = cell_min;
                cell_maxs[index + offset] = cell_max;
            }
            cx += 4;
        }
        if cx + 1 < cell_cols && cx * CELL + CELL * 2 <= width {
            let ((sum0, min0, max0), (sum1, min1, max1)) =
                unsafe { neon_two_cell16_stats_u8(src, width, cx * CELL, y0, y1) };
            let index = row_base + cx;
            cell_sums[index] = sum0;
            cell_mins[index] = min0;
            cell_maxs[index] = max0;
            cell_sums[index + 1] = sum1;
            cell_mins[index + 1] = min1;
            cell_maxs[index + 1] = max1;
            cx += 2;
        }
        while cx < cell_cols {
            let x0 = cx * CELL;
            let x1 = (x0 + CELL).min(width);
            let (sum, cell_min, cell_max) =
                unsafe { neon_tile_stats_u8(src, width, x0, x1, y0, y1) };
            let index = row_base + cx;
            cell_sums[index] = sum;
            cell_mins[index] = cell_min;
            cell_maxs[index] = cell_max;
            cx += 1;
        }
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code, unsafe_op_in_unsafe_fn)]
#[inline(always)]
unsafe fn neon_tile_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> (u32, u8, u8) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    if x1 - x0 == 16 {
        let mut sum_acc = vdupq_n_u16(0);
        let mut min_acc = vdupq_n_u8(u8::MAX);
        let mut max_acc = vdupq_n_u8(0);
        let mut y = y0;
        while y + 4 <= y1 {
            let base0 = src.as_ptr().add(y * stride + x0);
            let base1 = src.as_ptr().add((y + 1) * stride + x0);
            let base2 = src.as_ptr().add((y + 2) * stride + x0);
            let base3 = src.as_ptr().add((y + 3) * stride + x0);
            let v0 = vld1q_u8(base0);
            let v1 = vld1q_u8(base1);
            let v2 = vld1q_u8(base2);
            let v3 = vld1q_u8(base3);
            sum_acc = vpadalq_u8(sum_acc, v0);
            sum_acc = vpadalq_u8(sum_acc, v1);
            sum_acc = vpadalq_u8(sum_acc, v2);
            sum_acc = vpadalq_u8(sum_acc, v3);
            min_acc = vminq_u8(min_acc, vminq_u8(vminq_u8(v0, v1), vminq_u8(v2, v3)));
            max_acc = vmaxq_u8(max_acc, vmaxq_u8(vmaxq_u8(v0, v1), vmaxq_u8(v2, v3)));
            y += 4;
        }
        while y < y1 {
            let v = vld1q_u8(src.as_ptr().add(y * stride + x0));
            sum_acc = vpadalq_u8(sum_acc, v);
            min_acc = vminq_u8(min_acc, v);
            max_acc = vmaxq_u8(max_acc, v);
            y += 1;
        }
        return (
            vaddlvq_u16(sum_acc) as u32,
            vminvq_u8(min_acc),
            vmaxvq_u8(max_acc),
        );
    }

    let mut sum = 0u32;
    let mut min_value = u8::MAX;
    let mut max_value = 0u8;
    let mut x = x0;
    while x + 16 <= x1 {
        let mut sum_acc = vdupq_n_u16(0);
        let mut min_acc = vdupq_n_u8(u8::MAX);
        let mut max_acc = vdupq_n_u8(0);
        for y in y0..y1 {
            let v = vld1q_u8(src.as_ptr().add(y * stride + x));
            sum_acc = vpadalq_u8(sum_acc, v);
            min_acc = vminq_u8(min_acc, v);
            max_acc = vmaxq_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlvq_u16(sum_acc) as u32);
        min_value = min_value.min(vminvq_u8(min_acc));
        max_value = max_value.max(vmaxvq_u8(max_acc));
        x += 16;
    }
    while x + 8 <= x1 {
        let mut sum_acc = vdup_n_u16(0);
        let mut min_acc = vdup_n_u8(u8::MAX);
        let mut max_acc = vdup_n_u8(0);
        for y in y0..y1 {
            let v = vld1_u8(src.as_ptr().add(y * stride + x));
            sum_acc = vpadal_u8(sum_acc, v);
            min_acc = vmin_u8(min_acc, v);
            max_acc = vmax_u8(max_acc, v);
        }
        sum = sum.saturating_add(vaddlv_u16(sum_acc) as u32);
        min_value = min_value.min(vminv_u8(min_acc));
        max_value = max_value.max(vmaxv_u8(max_acc));
        x += 8;
    }
    while x < x1 {
        for y in y0..y1 {
            let value = src[y * stride + x];
            sum = sum.saturating_add(u32::from(value));
            min_value = min_value.min(value);
            max_value = max_value.max(value);
        }
        x += 1;
    }
    (sum, min_value, max_value)
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code, unsafe_op_in_unsafe_fn)]
#[inline(always)]
unsafe fn neon_four_cell16_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    y1: usize,
) -> [(u32, u8, u8); 4] {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let mut sum_acc0 = vdupq_n_u16(0);
    let mut sum_acc1 = vdupq_n_u16(0);
    let mut sum_acc2 = vdupq_n_u16(0);
    let mut sum_acc3 = vdupq_n_u16(0);
    let mut min_acc0 = vdupq_n_u8(u8::MAX);
    let mut min_acc1 = vdupq_n_u8(u8::MAX);
    let mut min_acc2 = vdupq_n_u8(u8::MAX);
    let mut min_acc3 = vdupq_n_u8(u8::MAX);
    let mut max_acc0 = vdupq_n_u8(0);
    let mut max_acc1 = vdupq_n_u8(0);
    let mut max_acc2 = vdupq_n_u8(0);
    let mut max_acc3 = vdupq_n_u8(0);
    let mut y = y0;
    while y + 2 <= y1 {
        let base0 = src.as_ptr().add(y * stride + x0);
        let base1 = src.as_ptr().add((y + 1) * stride + x0);
        let v00 = vld1q_u8(base0);
        let v01 = vld1q_u8(base0.add(16));
        let v02 = vld1q_u8(base0.add(32));
        let v03 = vld1q_u8(base0.add(48));
        let v10 = vld1q_u8(base1);
        let v11 = vld1q_u8(base1.add(16));
        let v12 = vld1q_u8(base1.add(32));
        let v13 = vld1q_u8(base1.add(48));
        sum_acc0 = vpadalq_u8(sum_acc0, v00);
        sum_acc0 = vpadalq_u8(sum_acc0, v10);
        sum_acc1 = vpadalq_u8(sum_acc1, v01);
        sum_acc1 = vpadalq_u8(sum_acc1, v11);
        sum_acc2 = vpadalq_u8(sum_acc2, v02);
        sum_acc2 = vpadalq_u8(sum_acc2, v12);
        sum_acc3 = vpadalq_u8(sum_acc3, v03);
        sum_acc3 = vpadalq_u8(sum_acc3, v13);
        min_acc0 = vminq_u8(min_acc0, vminq_u8(v00, v10));
        min_acc1 = vminq_u8(min_acc1, vminq_u8(v01, v11));
        min_acc2 = vminq_u8(min_acc2, vminq_u8(v02, v12));
        min_acc3 = vminq_u8(min_acc3, vminq_u8(v03, v13));
        max_acc0 = vmaxq_u8(max_acc0, vmaxq_u8(v00, v10));
        max_acc1 = vmaxq_u8(max_acc1, vmaxq_u8(v01, v11));
        max_acc2 = vmaxq_u8(max_acc2, vmaxq_u8(v02, v12));
        max_acc3 = vmaxq_u8(max_acc3, vmaxq_u8(v03, v13));
        y += 2;
    }
    while y < y1 {
        let base = src.as_ptr().add(y * stride + x0);
        let v0 = vld1q_u8(base);
        let v1 = vld1q_u8(base.add(16));
        let v2 = vld1q_u8(base.add(32));
        let v3 = vld1q_u8(base.add(48));
        sum_acc0 = vpadalq_u8(sum_acc0, v0);
        sum_acc1 = vpadalq_u8(sum_acc1, v1);
        sum_acc2 = vpadalq_u8(sum_acc2, v2);
        sum_acc3 = vpadalq_u8(sum_acc3, v3);
        min_acc0 = vminq_u8(min_acc0, v0);
        min_acc1 = vminq_u8(min_acc1, v1);
        min_acc2 = vminq_u8(min_acc2, v2);
        min_acc3 = vminq_u8(min_acc3, v3);
        max_acc0 = vmaxq_u8(max_acc0, v0);
        max_acc1 = vmaxq_u8(max_acc1, v1);
        max_acc2 = vmaxq_u8(max_acc2, v2);
        max_acc3 = vmaxq_u8(max_acc3, v3);
        y += 1;
    }
    [
        (
            vaddlvq_u16(sum_acc0) as u32,
            vminvq_u8(min_acc0),
            vmaxvq_u8(max_acc0),
        ),
        (
            vaddlvq_u16(sum_acc1) as u32,
            vminvq_u8(min_acc1),
            vmaxvq_u8(max_acc1),
        ),
        (
            vaddlvq_u16(sum_acc2) as u32,
            vminvq_u8(min_acc2),
            vmaxvq_u8(max_acc2),
        ),
        (
            vaddlvq_u16(sum_acc3) as u32,
            vminvq_u8(min_acc3),
            vmaxvq_u8(max_acc3),
        ),
    ]
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code, unsafe_op_in_unsafe_fn)]
#[inline(always)]
unsafe fn neon_two_cell16_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    y0: usize,
    y1: usize,
) -> ((u32, u8, u8), (u32, u8, u8)) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let mut sum_acc0 = vdupq_n_u16(0);
    let mut sum_acc1 = vdupq_n_u16(0);
    let mut min_acc0 = vdupq_n_u8(u8::MAX);
    let mut min_acc1 = vdupq_n_u8(u8::MAX);
    let mut max_acc0 = vdupq_n_u8(0);
    let mut max_acc1 = vdupq_n_u8(0);
    let mut y = y0;
    while y + 4 <= y1 {
        let base0 = src.as_ptr().add(y * stride + x0);
        let base1 = src.as_ptr().add((y + 1) * stride + x0);
        let base2 = src.as_ptr().add((y + 2) * stride + x0);
        let base3 = src.as_ptr().add((y + 3) * stride + x0);
        let v00 = vld1q_u8(base0);
        let v01 = vld1q_u8(base0.add(16));
        let v10 = vld1q_u8(base1);
        let v11 = vld1q_u8(base1.add(16));
        let v20 = vld1q_u8(base2);
        let v21 = vld1q_u8(base2.add(16));
        let v30 = vld1q_u8(base3);
        let v31 = vld1q_u8(base3.add(16));
        sum_acc0 = vpadalq_u8(sum_acc0, v00);
        sum_acc1 = vpadalq_u8(sum_acc1, v01);
        sum_acc0 = vpadalq_u8(sum_acc0, v10);
        sum_acc1 = vpadalq_u8(sum_acc1, v11);
        sum_acc0 = vpadalq_u8(sum_acc0, v20);
        sum_acc1 = vpadalq_u8(sum_acc1, v21);
        sum_acc0 = vpadalq_u8(sum_acc0, v30);
        sum_acc1 = vpadalq_u8(sum_acc1, v31);
        min_acc0 = vminq_u8(min_acc0, vminq_u8(vminq_u8(v00, v10), vminq_u8(v20, v30)));
        min_acc1 = vminq_u8(min_acc1, vminq_u8(vminq_u8(v01, v11), vminq_u8(v21, v31)));
        max_acc0 = vmaxq_u8(max_acc0, vmaxq_u8(vmaxq_u8(v00, v10), vmaxq_u8(v20, v30)));
        max_acc1 = vmaxq_u8(max_acc1, vmaxq_u8(vmaxq_u8(v01, v11), vmaxq_u8(v21, v31)));
        y += 4;
    }
    while y < y1 {
        let base = src.as_ptr().add(y * stride + x0);
        let v0 = vld1q_u8(base);
        let v1 = vld1q_u8(base.add(16));
        sum_acc0 = vpadalq_u8(sum_acc0, v0);
        sum_acc1 = vpadalq_u8(sum_acc1, v1);
        min_acc0 = vminq_u8(min_acc0, v0);
        min_acc1 = vminq_u8(min_acc1, v1);
        max_acc0 = vmaxq_u8(max_acc0, v0);
        max_acc1 = vmaxq_u8(max_acc1, v1);
        y += 1;
    }
    (
        (
            vaddlvq_u16(sum_acc0) as u32,
            vminvq_u8(min_acc0),
            vmaxvq_u8(max_acc0),
        ),
        (
            vaddlvq_u16(sum_acc1) as u32,
            vminvq_u8(min_acc1),
            vmaxvq_u8(max_acc1),
        ),
    )
}

impl ImageCellGridStatsBuildCleaner {
    pub fn new(config: ImageCellGridStatsBuildCleanConfig) -> Self {
        Self {
            builder: ImageCellGridStatsBuilder::new(config),
        }
    }

    pub fn config(&self) -> ImageCellGridStatsBuildCleanConfig {
        self.builder.config()
    }

    pub fn build(
        &self,
        args: ImageCellGridStatsBuildCleanArgs<'_>,
        scratch: &mut ImageCellGridStatsBuildCleanScratch,
    ) -> EidosResult<ImageCellGridStatsBuildCleanReport> {
        self.builder.build(args, scratch)
    }
}

impl Default for ImageCellGridStatsBuilder {
    fn default() -> Self {
        Self::new(ImageCellGridStatsBuildConfig { cell_size: 16 })
    }
}

impl Default for ImageCellGridStatsBuildCleaner {
    fn default() -> Self {
        Self::new(ImageCellGridStatsBuildCleanConfig { cell_size: 16 })
    }
}

impl CellStatsTileGridBuilder {
    pub fn new(config: CellStatsTileGridBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CellStatsTileGridBuildConfig {
        self.config
    }

    pub fn build(
        &self,
        args: CellStatsTileGridBuildArgs<'_>,
        scratch: &mut CellStatsTileGridBuildScratch,
    ) -> EidosResult<CellStatsTileGridBuildReport> {
        if self.config.tile_size == 0 || self.config.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "cell-stats tile grid builder tile or cell size is zero",
            });
        }
        if args.width == 0 || args.height == 0 {
            args.means.clear();
            args.backgrounds.clear();
            args.ranges.clear();
            args.mins.clear();
            return Ok(CellStatsTileGridBuildReport::default());
        }
        let cell_rows = args.height.div_ceil(self.config.cell_size);
        let cells = args.cell_cols.saturating_mul(cell_rows);
        if args.cell_sums.len() < cells
            || args.cell_mins.len() < cells
            || args.cell_maxs.len() < cells
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "cell-stats tile grid builder cell arrays are smaller than dimensions",
            });
        }

        let tile_size = self.config.tile_size;
        let cols = (args.width + self.config.x_shift).div_ceil(tile_size);
        let rows = (args.height + self.config.y_shift).div_ceil(tile_size);
        let tiles = cols.saturating_mul(rows);
        args.means.resize(tiles, 0);
        args.backgrounds.resize(tiles, 0);
        args.ranges.resize(tiles, 0);
        args.mins.resize(tiles, 0);

        if cell_stats_regular_copy_enabled()
            && self.config.x_shift == 0
            && self.config.y_shift == 0
            && self.config.tile_size == self.config.cell_size
        {
            copy_regular_tile_stats_from_cells(
                args.cell_sums,
                args.cell_mins,
                args.cell_maxs,
                args.cell_cols,
                args.width,
                args.height,
                self.config.cell_size,
                args.means,
                args.ranges,
                args.mins,
            );
            crate::GridMeanSmoother::new(crate::GridMeanSmoothConfig {
                radius: self.config.smooth_radius,
            })
            .smooth(
                crate::GridMeanSmoothArgs {
                    src: args.means,
                    dst: args.backgrounds,
                    cols,
                    rows,
                },
                &mut scratch.smooth,
            );
            return Ok(CellStatsTileGridBuildReport { cols, rows, tiles });
        }

        for ty in 0..rows {
            let padded_y0 = ty * tile_size;
            let padded_y1 = (padded_y0 + tile_size).min(args.height + self.config.y_shift);
            let y0 = padded_y0
                .saturating_sub(self.config.y_shift)
                .min(args.height.saturating_sub(1));
            let y1 = padded_y1
                .saturating_sub(self.config.y_shift)
                .max(y0 + 1)
                .min(args.height);
            for tx in 0..cols {
                let padded_x0 = tx * tile_size;
                let padded_x1 = (padded_x0 + tile_size).min(args.width + self.config.x_shift);
                let x0 = padded_x0
                    .saturating_sub(self.config.x_shift)
                    .min(args.width.saturating_sub(1));
                let x1 = padded_x1
                    .saturating_sub(self.config.x_shift)
                    .max(x0 + 1)
                    .min(args.width);
                let (sum, min_value, max_value, n) = self.merged_cell_stats(&args, x0, x1, y0, y1);
                let index = ty * cols + tx;
                args.means[index] = (sum + n / 2) / n.max(1);
                args.mins[index] = min_value;
                args.ranges[index] = max_value.saturating_sub(min_value);
            }
        }

        crate::GridMeanSmoother::new(crate::GridMeanSmoothConfig {
            radius: self.config.smooth_radius,
        })
        .smooth(
            crate::GridMeanSmoothArgs {
                src: args.means,
                dst: args.backgrounds,
                cols,
                rows,
            },
            &mut scratch.smooth,
        );

        Ok(CellStatsTileGridBuildReport { cols, rows, tiles })
    }

    pub fn build_row_range(
        &self,
        args: CellStatsTileGridBuildArgs<'_>,
        row_start: usize,
        row_end: usize,
        scratch: &mut CellStatsTileGridBuildScratch,
    ) -> EidosResult<CellStatsTileGridBuildReport> {
        if self.config.tile_size == 0 || self.config.cell_size == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "cell-stats tile grid builder tile or cell size is zero",
            });
        }
        if args.width == 0 || args.height == 0 {
            args.means.clear();
            args.backgrounds.clear();
            args.ranges.clear();
            args.mins.clear();
            return Ok(CellStatsTileGridBuildReport::default());
        }
        let cell_rows = args.height.div_ceil(self.config.cell_size);
        let cells = args.cell_cols.saturating_mul(cell_rows);
        if args.cell_sums.len() < cells
            || args.cell_mins.len() < cells
            || args.cell_maxs.len() < cells
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "cell-stats tile grid builder cell arrays are smaller than dimensions",
            });
        }

        let tile_size = self.config.tile_size;
        let cols = (args.width + self.config.x_shift).div_ceil(tile_size);
        let rows = (args.height + self.config.y_shift).div_ceil(tile_size);
        if row_start > row_end || row_end > rows {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "cell-stats tile grid builder row range is outside grid",
            });
        }
        let tiles = cols.saturating_mul(rows);
        args.means.resize(tiles, 0);
        args.backgrounds.resize(tiles, 0);
        args.ranges.resize(tiles, 0);
        args.mins.resize(tiles, 0);

        let mean_row_start = row_start.saturating_sub(self.config.smooth_radius);
        let mean_row_end = row_end.saturating_add(self.config.smooth_radius).min(rows);
        for ty in mean_row_start..mean_row_end {
            let padded_y0 = ty * tile_size;
            let padded_y1 = (padded_y0 + tile_size).min(args.height + self.config.y_shift);
            let y0 = padded_y0
                .saturating_sub(self.config.y_shift)
                .min(args.height.saturating_sub(1));
            let y1 = padded_y1
                .saturating_sub(self.config.y_shift)
                .max(y0 + 1)
                .min(args.height);
            for tx in 0..cols {
                let padded_x0 = tx * tile_size;
                let padded_x1 = (padded_x0 + tile_size).min(args.width + self.config.x_shift);
                let x0 = padded_x0
                    .saturating_sub(self.config.x_shift)
                    .min(args.width.saturating_sub(1));
                let x1 = padded_x1
                    .saturating_sub(self.config.x_shift)
                    .max(x0 + 1)
                    .min(args.width);
                let (sum, min_value, max_value, n) = self.merged_cell_stats(&args, x0, x1, y0, y1);
                let index = ty * cols + tx;
                args.means[index] = (sum + n / 2) / n.max(1);
                args.mins[index] = min_value;
                args.ranges[index] = max_value.saturating_sub(min_value);
            }
        }

        crate::GridMeanSmoother::new(crate::GridMeanSmoothConfig {
            radius: self.config.smooth_radius,
        })
        .smooth(
            crate::GridMeanSmoothArgs {
                src: args.means,
                dst: args.backgrounds,
                cols,
                rows,
            },
            &mut scratch.smooth,
        );

        Ok(CellStatsTileGridBuildReport { cols, rows, tiles })
    }

    fn merged_cell_stats(
        &self,
        args: &CellStatsTileGridBuildArgs<'_>,
        x0: usize,
        x1: usize,
        y0: usize,
        y1: usize,
    ) -> (u32, u8, u8, u32) {
        let cell_size = self.config.cell_size;
        let cx0 = x0 / cell_size;
        let cx1 = x1.div_ceil(cell_size);
        let cy0 = y0 / cell_size;
        let cy1 = y1.div_ceil(cell_size);
        let mut sum = 0u32;
        let mut min_value = u8::MAX;
        let mut max_value = 0u8;
        let mut n = 0u32;
        for cy in cy0..cy1 {
            let cell_y0 = cy * cell_size;
            let cell_y1 = (cell_y0 + cell_size).min(args.height);
            for cx in cx0..cx1 {
                let cell_x0 = cx * cell_size;
                let cell_x1 = (cell_x0 + cell_size).min(args.width);
                let index = cy * args.cell_cols + cx;
                sum = sum.saturating_add(args.cell_sums[index]);
                min_value = min_value.min(args.cell_mins[index]);
                max_value = max_value.max(args.cell_maxs[index]);
                n = n.saturating_add(((cell_x1 - cell_x0) * (cell_y1 - cell_y0)) as u32);
            }
        }
        (sum, min_value, max_value, n)
    }
}

#[allow(clippy::too_many_arguments)]
fn copy_regular_tile_stats_from_cells(
    cell_sums: &[u32],
    cell_mins: &[u8],
    cell_maxs: &[u8],
    cell_cols: usize,
    width: usize,
    height: usize,
    cell_size: usize,
    means: &mut [u32],
    ranges: &mut [u8],
    mins: &mut [u8],
) {
    let rows = height.div_ceil(cell_size);
    let cols = width.div_ceil(cell_size);
    for cy in 0..rows {
        let y0 = cy * cell_size;
        let y1 = (y0 + cell_size).min(height);
        for cx in 0..cols {
            let x0 = cx * cell_size;
            let x1 = (x0 + cell_size).min(width);
            let cell_index = cy * cell_cols + cx;
            let out_index = cy * cols + cx;
            let n = ((x1 - x0) * (y1 - y0)) as u32;
            let min_value = cell_mins[cell_index];
            let max_value = cell_maxs[cell_index];
            means[out_index] = (cell_sums[cell_index] + n / 2) / n.max(1);
            mins[out_index] = min_value;
            ranges[out_index] = max_value.saturating_sub(min_value);
        }
    }
}

impl CellStatsTileGridBuildCleaner {
    pub fn new(config: CellStatsTileGridBuildCleanConfig) -> Self {
        Self {
            builder: CellStatsTileGridBuilder::new(config),
        }
    }

    pub fn config(&self) -> CellStatsTileGridBuildCleanConfig {
        self.builder.config()
    }

    pub fn build(
        &self,
        args: CellStatsTileGridBuildCleanArgs<'_>,
        scratch: &mut CellStatsTileGridBuildCleanScratch,
    ) -> EidosResult<CellStatsTileGridBuildCleanReport> {
        self.builder.build(args, scratch)
    }
}

impl Default for CellStatsTileGridBuilder {
    fn default() -> Self {
        Self::new(CellStatsTileGridBuildConfig {
            tile_size: 16,
            cell_size: 16,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: 1,
        })
    }
}

impl Default for CellStatsTileGridBuildCleaner {
    fn default() -> Self {
        Self::new(CellStatsTileGridBuildCleanConfig {
            tile_size: 16,
            cell_size: 16,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: 1,
        })
    }
}

impl Tile8StatsCollector {
    pub fn new(config: Tile8StatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8StatsConfig {
        self.config
    }

    pub fn collect(
        &self,
        args: Tile8StatsArgs<'_>,
        scratch: &mut Tile8StatsScratch,
    ) -> Tile8StatsReport {
        let _ = self.config;
        let report = TileRectStatsCollector::default().collect(
            TileRectStatsArgs {
                src: args.src,
                stride: args.stride,
                x0: args.x0,
                x1: args.x0.saturating_add(8),
                y0: args.y0,
                y1: args.y0.saturating_add(8),
            },
            &mut scratch.rect,
        );
        Tile8StatsReport {
            sum: report.sum,
            min: report.min,
            max: report.max,
        }
    }
}

impl Default for Tile8StatsCollector {
    fn default() -> Self {
        Self::new(Tile8StatsConfig)
    }
}

impl Tile8PairStatsCollector {
    pub fn new(config: Tile8PairStatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8PairStatsConfig {
        self.config
    }

    pub fn collect(
        &self,
        args: Tile8PairStatsArgs<'_>,
        scratch: &mut Tile8PairStatsScratch,
    ) -> Tile8PairStatsReport {
        let _ = self.config;
        let collector = TileRectStatsCollector::default();
        let left = collector.collect(
            TileRectStatsArgs {
                src: args.src,
                stride: args.stride,
                x0: args.x0,
                x1: args.x0.saturating_add(8),
                y0: args.y0,
                y1: args.y0.saturating_add(8),
            },
            &mut scratch.rect,
        );
        let right = collector.collect(
            TileRectStatsArgs {
                src: args.src,
                stride: args.stride,
                x0: args.x0.saturating_add(8),
                x1: args.x0.saturating_add(16),
                y0: args.y0,
                y1: args.y0.saturating_add(8),
            },
            &mut scratch.rect,
        );
        Tile8PairStatsReport {
            sums: [left.sum as u16, right.sum as u16],
            mins: [left.min, right.min],
            maxs: [left.max, right.max],
        }
    }
}

impl Default for Tile8PairStatsCollector {
    fn default() -> Self {
        Self::new(Tile8PairStatsConfig)
    }
}

impl Tile8SumCollector {
    pub fn new(config: Tile8SumConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8SumConfig {
        self.config
    }

    pub fn sum(&self, args: Tile8SumArgs<'_>, scratch: &mut Tile8SumScratch) -> Tile8SumReport {
        let _ = self.config;
        let report = Tile8StatsCollector::default().collect(
            Tile8StatsArgs {
                src: args.src,
                stride: args.stride,
                x0: args.x0,
                y0: args.y0,
            },
            &mut scratch.stats,
        );
        Tile8SumReport {
            sum: report.sum as u16,
        }
    }
}

impl Default for Tile8SumCollector {
    fn default() -> Self {
        Self::new(Tile8SumConfig)
    }
}

impl Tile8PairSumCollector {
    pub fn new(config: Tile8PairSumConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8PairSumConfig {
        self.config
    }

    pub fn sum(
        &self,
        args: Tile8PairSumArgs<'_>,
        scratch: &mut Tile8PairSumScratch,
    ) -> Tile8PairSumReport {
        let _ = self.config;
        let report = Tile8PairStatsCollector::default().collect(
            Tile8PairStatsArgs {
                src: args.src,
                stride: args.stride,
                x0: args.x0,
                y0: args.y0,
            },
            &mut scratch.stats,
        );
        Tile8PairSumReport { sums: report.sums }
    }
}

impl Default for Tile8PairSumCollector {
    fn default() -> Self {
        Self::new(Tile8PairSumConfig)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_zero_u8_blocks_lands_on_next_active_value() {
        let mut values = vec![0u8; 96];
        values[65] = 1;

        assert_eq!(skip_zero_u8_blocks(&values, 0), 65);
        assert_eq!(skip_zero_u8_blocks(&values, 32), 65);
        assert_eq!(skip_zero_u8_blocks(&values, 66), values.len());
    }

    #[test]
    fn emits_threshold_runs_and_counts_source_pixels() {
        let row = [9, 1, 2, 9, 3, 9];
        let mut runs = Vec::new();
        let mut scratch = RowThresholdRunMarkScratch;

        let report = RowThresholdRunMarker::default().mark(
            RowThresholdRunMarkArgs {
                row: &row,
                y: 2,
                x0: 0,
                x1: row.len(),
                cutoff: 3,
                mask_row: None,
            },
            &mut scratch,
            |y, x0, x1| runs.push((y, x0, x1)),
        );

        assert_eq!(runs, vec![(2, 1, 3), (2, 4, 5)]);
        assert_eq!(report.run_count, 2);
        assert_eq!(report.pixel_count, 3);
    }

    #[test]
    fn merges_runs_with_configured_gap_and_marks_mask() {
        let row = [1, 9, 2, 9, 9, 3];
        let mut mask = [0u8; 6];
        let mut runs = Vec::new();
        let mut scratch = RowThresholdRunMarkScratch;

        let report = RowThresholdRunMarker::new(RowThresholdRunMarkConfig { merge_gap: 1 }).mark(
            RowThresholdRunMarkArgs {
                row: &row,
                y: 0,
                x0: 0,
                x1: row.len(),
                cutoff: 3,
                mask_row: Some(&mut mask),
            },
            &mut scratch,
            |_, x0, x1| runs.push((x0, x1)),
        );

        assert_eq!(runs, vec![(0, 3), (5, 6)]);
        assert_eq!(mask, [255, 0, 255, 0, 0, 255]);
        assert_eq!(report.pixel_count, 3);
    }

    #[test]
    fn reads_threshold_bitmask16() {
        let row = [0, 9, 1, 9, 2, 9, 3, 9, 4, 9, 5, 9, 6, 9, 7, 9, 8];
        let mut scratch = RowThresholdBitmask16Scratch;

        let report = RowThresholdBitmask16Reader::default().read(
            RowThresholdBitmask16Args {
                row: &row,
                x0: 1,
                cutoff: 4,
            },
            &mut scratch,
        );

        assert_eq!(report.bits, 0b1010_1010);
        assert_eq!(report.pixel_count, 4);
    }

    #[test]
    fn trace_reads_threshold_bitmask16() {
        let row = [0, 9, 1, 9, 2, 9, 3, 9, 4, 9, 5, 9, 6, 9, 7, 9, 8];
        let mut scratch = TraceRowThresholdBitmask16Scratch::default();

        let report = TraceRowThresholdBitmask16Reader::default().read(
            TraceRowThresholdBitmask16Args {
                row: &row,
                x0: 1,
                cutoff: 4,
            },
            &mut scratch,
        );

        assert_eq!(report.bits, 0b1010_1010);
        assert_eq!(report.pixel_count, 4);
    }

    #[test]
    fn fills_strided_threshold_bitmask16_rows() {
        let gray = [
            1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9,
            1, 9, 1,
        ];
        let mut dst = [0u16; 5];
        let mut scratch = RowThresholdBitmask16FillScratch::default();

        let report = RowThresholdBitmask16Filler::new(RowThresholdBitmask16FillConfig {
            fill_gap: crate::BitmaskRunGap::FillOne,
        })
        .fill(
            RowThresholdBitmask16FillArgs {
                gray: &gray,
                stride: 16,
                x0: 0,
                y0: 0,
                rows: 2,
                cutoff: 1,
                dst_stride: 2,
                dst_offset: 1,
                dst: &mut dst,
            },
            &mut scratch,
        );

        assert_eq!(report.row_count, 2);
        assert_eq!(dst[1], crate::fill_bitmask16_gap1(0b0101_0101_0101_0101));
        assert_eq!(dst[3], crate::fill_bitmask16_gap1(0b1010_1010_1010_1010));
    }

    #[test]
    fn reads_threshold_bitmask32_same_cutoff() {
        let gray: Vec<u8> = (0..40).collect();
        let mut scratch = RowThresholdBitmaskWideScratch::default();

        let report = RowThresholdBitmaskWideReader::default().read_same_cutoff_u32(
            RowThresholdBitmask32SameCutoffArgs {
                gray: &gray,
                row_base: 0,
                x0: 0,
                cutoff: 3,
            },
            &mut scratch,
        );

        assert_eq!(report.bits, 0b1111);
        assert_eq!(report.pixel_count, 4);
    }

    #[test]
    fn reads_threshold_bitmask32_with_two_cutoffs() {
        let gray: Vec<u8> = (0..40).collect();
        let mut scratch = RowThresholdBitmaskWideScratch::default();

        let report = RowThresholdBitmaskWideReader::default().read_cutoffs_u32(
            RowThresholdBitmask32CutoffsArgs {
                gray: &gray,
                row_base: 0,
                x0: 0,
                cutoff0: 1,
                cutoff1: 18,
            },
            &mut scratch,
        );

        assert_eq!(report.bits, 0b11 | (0b111 << 16));
        assert_eq!(report.pixel_count, 5);
    }

    #[test]
    fn reads_threshold_bitmask64_limited_count_and_bounds() {
        let gray: Vec<u8> = (0..40).collect();
        let mut scratch = RowThresholdBitmaskWideScratch::default();

        let report = RowThresholdBitmaskWideReader::default().read_same_cutoff_u64(
            RowThresholdBitmask64SameCutoffArgs {
                gray: &gray,
                row_base: 0,
                x0: 0,
                cutoff: 20,
                count: 2,
            },
            &mut scratch,
        );
        assert_eq!(report.bits, u64::from(u16::MAX) | (0b1_1111u64 << 16));
        assert_eq!(report.pixel_count, 21);

        let out = RowThresholdBitmaskWideReader::default().read_cutoffs_u64(
            RowThresholdBitmask64CutoffsArgs {
                gray: &gray,
                row_base: gray.len(),
                x0: 0,
                cutoffs: [255; 4],
                count: 4,
            },
            &mut scratch,
        );
        assert_eq!(out, RowThresholdBitmask64Report::default());
    }

    #[test]
    fn counts_threshold_rect_until_minimum_is_reached() {
        let gray = [1, 9, 2, 9, 3, 9, 4, 9, 9, 1, 9, 2, 9, 3, 9, 4];
        let mut scratch = ThresholdRectCountScratch::default();

        let report = ThresholdRectCounter::new(ThresholdRectCountConfig { min_count: Some(3) })
            .count(
                ThresholdRectCountArgs {
                    gray: &gray,
                    stride: 8,
                    x0: 0,
                    x1: 8,
                    y0: 0,
                    y1: 2,
                    cutoff: 3,
                },
                &mut scratch,
            );

        assert!(report.reached_min_count);
        assert_eq!(report.count, 3);
    }

    #[test]
    fn counts_threshold_rect_exactly_without_minimum() {
        let gray = [1, 9, 2, 9, 3, 9, 4, 9, 9, 1, 9, 2, 9, 3, 9, 4];
        let mut scratch = ThresholdRectCountScratch::default();

        let report = ThresholdRectCounter::new(ThresholdRectCountConfig { min_count: None }).count(
            ThresholdRectCountArgs {
                gray: &gray,
                stride: 8,
                x0: 0,
                x1: 8,
                y0: 0,
                y1: 2,
                cutoff: 3,
            },
            &mut scratch,
        );

        assert!(!report.reached_min_count);
        assert_eq!(report.count, 6);
    }

    #[test]
    fn emits_threshold_rect_mask_and_count() {
        let src = [9, 1, 2, 9, 3, 9, 4, 9, 1, 9, 2, 9, 3, 9, 4, 9];
        let mut dst = [0u8; 8];
        let mut scratch = ThresholdRectMaskEmitScratch;

        let report = ThresholdRectMaskEmitter::default().emit(
            ThresholdRectMaskEmitArgs {
                src: &src,
                dst: &mut dst,
                stride: 8,
                x0: 1,
                x1: 7,
                y0: 1,
                y1: 2,
                dst_y_start: 1,
                cutoff: 3,
            },
            &mut scratch,
        );

        assert_eq!(report.pixel_count, 2);
        assert_eq!(dst, [0, 0, 255, 0, 255, 0, 0, 0]);
    }

    #[test]
    fn emits_threshold_quad16_mask_and_counts_quadrants() {
        let mut src = vec![9u8; 16 * 16];
        for y in 0..8 {
            src[y * 16] = 1;
        }
        for y in 0..8 {
            src[y * 16 + 8] = 1;
            src[y * 16 + 9] = 1;
        }
        for y in 8..16 {
            src[y * 16] = 1;
            src[y * 16 + 1] = 1;
            src[y * 16 + 2] = 1;
        }
        for y in 8..16 {
            src[y * 16 + 8] = 1;
            src[y * 16 + 9] = 1;
            src[y * 16 + 10] = 1;
            src[y * 16 + 11] = 1;
        }
        let mut dst = vec![0u8; 16 * 16];
        let mut scratch = ThresholdQuad16MaskEmitScratch;

        let report = ThresholdQuad16MaskEmitter::default().emit(
            ThresholdQuad16MaskEmitArgs {
                src: &src,
                dst: &mut dst,
                stride: 16,
                x0: 0,
                y0: 0,
                dst_y_start: 0,
                cutoff: 1,
            },
            &mut scratch,
        );

        assert_eq!(report.counts, [8, 16, 24, 32]);
        assert_eq!(dst.iter().filter(|&&value| value == 255).count(), 80);
    }

    #[test]
    fn counts_threshold_quad16_quadrants_without_mask() {
        let mut src = vec![9u8; 16 * 16];
        for y in 0..8 {
            src[y * 16] = 1;
        }
        for y in 0..8 {
            src[y * 16 + 8] = 1;
            src[y * 16 + 9] = 1;
        }
        for y in 8..16 {
            src[y * 16] = 1;
            src[y * 16 + 1] = 1;
            src[y * 16 + 2] = 1;
        }
        for y in 8..16 {
            src[y * 16 + 8] = 1;
            src[y * 16 + 9] = 1;
            src[y * 16 + 10] = 1;
            src[y * 16 + 11] = 1;
        }
        let mut scratch = ThresholdQuad16CountScratch;

        let report = ThresholdQuad16Counter::default().count(
            ThresholdQuad16CountArgs {
                src: &src,
                stride: 16,
                x0: 0,
                y0: 0,
                cutoff: 1,
            },
            &mut scratch,
        );

        assert_eq!(report.counts, [8, 16, 24, 32]);
    }

    #[test]
    fn collects_threshold_quad16_stats() {
        let mut src = vec![9u8; 16 * 16];
        for y in 0..8 {
            src[y * 16] = 1;
        }
        for y in 0..8 {
            src[y * 16 + 8] = 2;
            src[y * 16 + 9] = 2;
        }
        for y in 8..16 {
            src[y * 16] = 3;
            src[y * 16 + 1] = 3;
            src[y * 16 + 2] = 3;
        }
        for y in 8..16 {
            src[y * 16 + 8] = 4;
            src[y * 16 + 9] = 4;
            src[y * 16 + 10] = 4;
            src[y * 16 + 11] = 4;
        }
        let mut scratch = ThresholdQuad16StatsScratch;

        let report = ThresholdQuad16StatsCollector::default().collect(
            ThresholdQuad16StatsArgs {
                src: &src,
                stride: 16,
                x0: 0,
                y0: 0,
                cutoff: 3,
            },
            &mut scratch,
        );

        assert_eq!(report.counts, [8, 16, 24, 0]);
        assert_eq!(report.mins, [1, 2, 3, 4]);
        assert_eq!(report.maxs, [9, 9, 9, 9]);
        assert_eq!(report.sums[0], 8 + 9 * 56);
    }

    #[test]
    fn builds_dual_grid_roi_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 8,
            y1: 2,
        }];
        let mut scratch = DualGridRoiThresholdRunBuildScratch::default();
        let report = DualGridRoiThresholdRunBuilder::new(DualGridRoiThresholdRunBuildConfig {
            tile_size: 4,
            threshold: 5,
            min_range: 1,
        })
        .apply(
            DualGridRoiThresholdRunBuildArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridRoiThresholdRunBuildReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(scratch.row_offsets, [0, 3, 5]);
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 6,
                    label: 1,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 7,
                    end_x: 8,
                    label: 2,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 0,
                    end_x: 2,
                    label: 3,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 4,
                    end_x: 7,
                    label: 4,
                },
            ]
        );
    }

    #[test]
    fn builds_dual_grid_external_roi_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 8,
            y1: 2,
        }];
        let mut scratch =
            DualGridEntryRoiThresholdRunBuildScratch::<ExternalComponentRun>::default();
        let report =
            DualGridEntryRoiThresholdRunBuilder::new(DualGridEntryRoiThresholdRunBuildConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            })
            .apply(
                DualGridEntryRoiThresholdRunBuildArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridEntryRoiThresholdRunBuildReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(scratch.row_offsets, [0, 3, 5]);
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
                    x1: 6,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 7,
                    x1: 8,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 3,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 4,
                },
            ]
        );
    }

    #[test]
    fn trace_publishes_dual_grid_external_roi_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let rois = [crate::ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 8,
            y1: 2,
        }];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut scratch =
            TraceDualGridRoiThresholdRunPublishScratch::<ExternalComponentRun>::default();
        let report =
            TraceDualGridRoiThresholdRunPublisher::new(TraceDualGridRoiThresholdRunPublishConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            })
            .apply(
                TraceDualGridRoiThresholdRunPublishArgs {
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
                    runs: &mut runs,
                    row_offsets: &mut row_offsets,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert_eq!(report.run_count, 5);
        assert_eq!(row_offsets, [0, 3, 5]);
        assert_eq!(runs.len(), 5);
    }

    #[test]
    fn groups_threshold_active_cells_for_partial_runs() {
        let mut cells = vec![
            ThresholdActiveCell {
                index: 0,
                x0: 0,
                x1: 8,
                cutoff: 10,
                full_cell: false,
                group_len: 1,
            },
            ThresholdActiveCell {
                index: 1,
                x0: 8,
                x1: 16,
                cutoff: 11,
                full_cell: false,
                group_len: 1,
            },
            ThresholdActiveCell {
                index: 2,
                x0: 16,
                x1: 24,
                cutoff: 11,
                full_cell: false,
                group_len: 1,
            },
            ThresholdActiveCell {
                index: 3,
                x0: 24,
                x1: 32,
                cutoff: 11,
                full_cell: true,
                group_len: 1,
            },
        ];
        let mut scratch = ThresholdActiveCellGroupScratch;

        let report = ThresholdActiveCellGrouper::new(ThresholdActiveCellGroupConfig {
            quad_partial_cells: true,
            quad_partial_max: 4,
            quad_partial_min: 2,
            pair_partial_cells: true,
            pair_any_partial_cells: true,
        })
        .apply(
            ThresholdActiveCellGroupArgs {
                active_cells: cells.as_mut_slice(),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ThresholdActiveCellGroupReport {
                group_count: 2,
                grouped_cell_count: 4,
            }
        );
        assert_eq!(
            cells.iter().map(|cell| cell.group_len).collect::<Vec<_>>(),
            vec![3, 0, 0, 1]
        );
    }

    #[test]
    fn selects_threshold_active_cells_from_dual_grids() {
        let mut scratch = ThresholdActiveCellSelectScratch::default();

        let report = ThresholdActiveCellSelector::new(ThresholdActiveCellSelectConfig {
            tile_size: 16,
            threshold: 6,
            min_range: 11,
            min_mixed_cell_range: 10,
            pack_full_spans: false,
        })
        .select(
            ThresholdActiveCellSelectArgs {
                width: 24,
                height: 8,
                cell_row: 0,
                active_cells: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[11, 11],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[18, 18, 18],
                shifted_ranges: &[11, 11, 11],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[1, 1, 1],
                cell_maxs: &[5, 20, 9],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ThresholdActiveCellSelectReport {
                active_cell_count: 3,
                full_cell_count: 2,
                partial_cell_count: 1,
            }
        );
        assert_eq!(
            scratch.active_cells,
            vec![
                ThresholdActiveCell {
                    index: 0,
                    x0: 0,
                    x1: 8,
                    cutoff: 12,
                    full_cell: true,
                    group_len: 1,
                },
                ThresholdActiveCell {
                    index: 1,
                    x0: 8,
                    x1: 16,
                    cutoff: 12,
                    full_cell: false,
                    group_len: 1,
                },
                ThresholdActiveCell {
                    index: 2,
                    x0: 16,
                    x1: 24,
                    cutoff: 12,
                    full_cell: true,
                    group_len: 1,
                },
            ]
        );
    }

    #[test]
    fn packs_full_threshold_active_cell_spans() {
        let mut scratch = ThresholdActiveCellSelectScratch::default();

        let report = ThresholdActiveCellSelector::new(ThresholdActiveCellSelectConfig {
            tile_size: 16,
            threshold: 6,
            min_range: 11,
            min_mixed_cell_range: 10,
            pack_full_spans: true,
        })
        .select(
            ThresholdActiveCellSelectArgs {
                width: 24,
                height: 8,
                cell_row: 0,
                active_cells: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[11, 11],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[18, 18, 18],
                shifted_ranges: &[11, 11, 11],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[1, 1, 1],
                cell_maxs: &[5, 5, 5],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ThresholdActiveCellSelectReport {
                active_cell_count: 1,
                full_cell_count: 1,
                partial_cell_count: 0,
            }
        );
        assert_eq!(
            scratch.active_cells,
            vec![ThresholdActiveCell {
                index: 0,
                x0: 0,
                x1: 24,
                cutoff: 3,
                full_cell: true,
                group_len: 1,
            }]
        );
    }

    #[test]
    fn builds_dual_grid_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut scratch = DualGridThresholdRunBuildScratch::default();
        let report = DualGridThresholdRunBuilder::new(DualGridThresholdRunBuildConfig {
            tile_size: 4,
            threshold: 5,
            min_range: 1,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: true,
        })
        .apply(
            DualGridThresholdRunBuildArgs {
                gray: &gray,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                active_cells: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridThresholdRunBuildReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(scratch.row_offsets, [0, 3, 5]);
        assert_eq!(scratch.active_cells.len(), 4);
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 6,
                    label: 1,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 7,
                    end_x: 8,
                    label: 2,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 0,
                    end_x: 2,
                    label: 3,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 4,
                    end_x: 7,
                    label: 4,
                },
            ]
        );
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct ExternalComponentRun {
        y: u32,
        x0: u32,
        x1: u32,
        label: u32,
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

    impl ComponentRunSpanMutEntry for ExternalComponentRun {
        fn set_component_label(&mut self, label: usize) {
            self.label = label as u32;
        }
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
    fn builds_dual_grid_external_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut scratch = DualGridEntryThresholdRunBuildScratch::<ExternalComponentRun>::default();
        let report = DualGridEntryThresholdRunBuilder::new(DualGridEntryThresholdRunBuildConfig {
            tile_size: 4,
            threshold: 5,
            min_range: 1,
            merge_gap: 0,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
            count_pixels: true,
        })
        .apply(
            DualGridEntryThresholdRunBuildArgs {
                gray: &gray,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                active_cells: None,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                cell_mins: &[0, 0, 0, 0],
                cell_maxs: &[30, 30, 30, 30],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridEntryThresholdRunBuildReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(scratch.row_offsets, [0, 3, 5]);
        assert_eq!(scratch.active_cells.len(), 4);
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
                    x1: 6,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 7,
                    x1: 8,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 3,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 4,
                },
            ]
        );
    }

    #[test]
    fn publishes_two_band_dual_grid_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut spill_runs = Vec::<ExternalComponentRun>::new();
        let mut spill_row_offsets = Vec::new();
        let mut spill_active_cells = Vec::new();
        let mut scratch =
            TraceDualGridThresholdTwoBandRunPublishScratch::<ExternalComponentRun>::default();

        let report = TraceDualGridThresholdTwoBandRunPublisher::new(
            TraceDualGridThresholdTwoBandRunPublishConfig {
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
            TraceDualGridThresholdTwoBandRunPublishArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceDualGridThresholdTwoBandRunPublishReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(row_offsets, [0, 3, 5]);
        assert!(spill_runs.is_empty());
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
                    x1: 6,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 7,
                    x1: 8,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn builds_and_labels_dual_grid_external_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = DualGridEntryThresholdFullLabelScratch::<ExternalComponentRun>::default();

        let report =
            DualGridEntryThresholdFullLabeler::new(DualGridEntryThresholdFullLabelConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            })
            .apply(
                DualGridEntryThresholdFullLabelArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridEntryThresholdFullLabelReport {
                mask_pixels: 10,
                run_count: 5,
                label_count: 5,
            }
        );
        assert_eq!(row_offsets, [0, 3, 5]);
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
                    x1: 6,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 7,
                    x1: 8,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 3,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 4,
                },
            ]
        );
        assert_eq!(parent, [0, 1, 1, 0, 1]);
        assert_eq!(x0[0], 0);
        assert_eq!(y0[0], 0);
        assert_eq!(x1[0], 3);
        assert_eq!(y1[0], 2);
        assert_eq!(pixels[0], 4);
        assert_eq!(x0[1], 4);
        assert_eq!(y0[1], 0);
        assert_eq!(x1[1], 8);
        assert_eq!(y1[1], 2);
        assert_eq!(pixels[1], 6);
    }

    #[test]
    fn trace_dual_grid_threshold_runs_publish_destination_buffers() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut scratch =
            TraceDualGridThresholdRunPublishScratch::<ExternalComponentRun>::default();

        let report =
            TraceDualGridThresholdRunPublisher::new(TraceDualGridThresholdRunPublishConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            })
            .publish(
                TraceDualGridThresholdRunPublishArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceDualGridThresholdRunPublishReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(row_offsets, [0, 3, 5]);
        assert_eq!(active_cells.len(), 4);
        assert_eq!(runs.len(), 5);
    }

    #[test]
    fn trace_dual_grid_threshold_full_label_publishes_labels_and_bounds() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = TraceDualGridThresholdFullLabelScratch::<ExternalComponentRun>::default();

        let report =
            TraceDualGridThresholdFullLabeler::new(TraceDualGridThresholdFullLabelConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            })
            .apply(
                TraceDualGridThresholdFullLabelArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceDualGridThresholdFullLabelReport {
                mask_pixels: 10,
                run_count: 5,
                label_count: 5,
            }
        );
        assert_eq!(row_offsets, [0, 3, 5]);
        assert_eq!(parent, [0, 1, 1, 0, 1]);
        assert_eq!(x0[..2], [0, 4]);
        assert_eq!(y0[..2], [0, 0]);
        assert_eq!(x1[..2], [3, 8]);
        assert_eq!(y1[..2], [2, 2]);
        assert_eq!(pixels[..2], [4, 6]);
    }

    #[test]
    fn trace_dual_grid_roi_cell_threshold_runs_publish_destination_buffers() {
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
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut scratch =
            TraceDualGridRoiCellThresholdRunPublishScratch::<ExternalComponentRun>::default();

        let report = TraceDualGridRoiCellThresholdRunPublisher::new(
            TraceDualGridRoiCellThresholdRunPublishConfig {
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
            TraceDualGridRoiCellThresholdRunPublishArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceDualGridRoiCellThresholdRunPublishReport {
                mask_pixels: 6,
                run_count: 3,
            }
        );
        assert_eq!(row_offsets, [0, 2, 3]);
        assert_eq!(runs.len(), 3);
    }

    #[test]
    fn builds_and_window_labels_dual_grid_external_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = DualGridEntryThresholdWindowLabelScratch::<
            ExternalComponentRun,
            ExternalRowRun,
        >::default();

        let report =
            DualGridEntryThresholdWindowLabeler::new(DualGridEntryThresholdWindowLabelConfig {
                run: DualGridThresholdRunBuildConfig {
                    tile_size: 4,
                    threshold: 5,
                    min_range: 1,
                    merge_gap: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    count_pixels: false,
                },
                label: ComponentRunBufferedRowLabelConfig {
                    mode: crate::ComponentRunBufferedRowLabelMode::ReuseBounds,
                    ..ComponentRunBufferedRowLabelConfig::default()
                },
            })
            .apply(
                DualGridEntryThresholdWindowLabelArgs {
                    gray: &gray,
                    width: 8,
                    height: 2,
                    y_start: 0,
                    y_end: 2,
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridEntryThresholdWindowLabelReport {
                mask_pixels: 0,
                run_count: 5,
                label_count: 3,
            }
        );
        assert_eq!(row_offsets, [0, 3, 5]);
        assert_eq!(
            runs.iter().map(|run| run.label).collect::<Vec<_>>(),
            vec![0, 1, 2, 0, 1]
        );
        assert_eq!(parent, [0, 1, 1]);
        assert_eq!(x0[0], 0);
        assert_eq!(x1[0], 3);
        assert_eq!(pixels[0], 4);
        assert_eq!(x0[1], 4);
        assert_eq!(x1[1], 8);
        assert_eq!(pixels[1], 6);
    }

    #[test]
    fn builds_dual_grid_cached_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut scratch = DualGridCachedThresholdRunBuildScratch::default();
        let report =
            DualGridCachedThresholdRunBuilder::new(DualGridCachedThresholdRunBuildConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
            })
            .apply(
                DualGridCachedThresholdRunBuildArgs {
                    gray: &gray,
                    mask: Some(&mut mask),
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdRunBuildReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
        assert_eq!(scratch.row_offsets, [0, 3, 5]);
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 6,
                    label: 1,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 7,
                    end_x: 8,
                    label: 2,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 0,
                    end_x: 2,
                    label: 3,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 4,
                    end_x: 7,
                    label: 4,
                },
            ]
        );
    }

    #[test]
    fn builds_dual_grid_entry_cached_threshold_runs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut scratch =
            DualGridEntryCachedThresholdRunBuildScratch::<ExternalComponentRun>::default();
        let report = DualGridEntryCachedThresholdRunBuilder::new(
            DualGridEntryCachedThresholdRunBuildConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
            },
        )
        .apply(
            DualGridEntryCachedThresholdRunBuildArgs {
                gray: &gray,
                mask: Some(&mut mask),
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridEntryCachedThresholdRunBuildReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
        assert_eq!(scratch.row_offsets, [0, 3, 5]);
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
                    x1: 6,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 7,
                    x1: 8,
                    label: 2,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 2,
                    label: 3,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 4,
                },
            ]
        );
    }

    #[test]
    fn trace_dual_grid_cached_threshold_runs_publish_destination_buffers() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut scratch =
            TraceDualGridCachedThresholdRunPublishScratch::<ExternalComponentRun>::default();

        let report = TraceDualGridCachedThresholdRunPublisher::new(
            TraceDualGridCachedThresholdRunPublishConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
            },
        )
        .publish(
            TraceDualGridCachedThresholdRunPublishArgs {
                gray: &gray,
                mask: Some(&mut mask),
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceDualGridCachedThresholdRunPublishReport {
                mask_pixels: 10,
                run_count: 5,
            }
        );
        assert_eq!(row_offsets, [0, 3, 5]);
        assert_eq!(runs.len(), 5);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn emits_dual_grid_cached_threshold_mask_range() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; 8];
        let mut scratch = DualGridCachedThresholdMaskEmitScratch::default();
        let report =
            DualGridCachedThresholdMaskEmitter::new(DualGridCachedThresholdMaskEmitConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            })
            .emit(
                DualGridCachedThresholdMaskEmitArgs {
                    gray: &gray,
                    mask: &mut mask,
                    width: 8,
                    height: 2,
                    y_start: 1,
                    y_end: 2,
                    mask_y_offset: 1,
                    tile_backgrounds: &[20, 20],
                    tile_ranges: &[2, 2],
                    tile_mins: &[0, 0],
                    shifted_backgrounds: &[20, 20, 20],
                    shifted_ranges: &[2, 2, 2],
                    shifted_mins: &[0, 0, 0],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdMaskEmitReport { mask_pixels: 5 }
        );
        assert_eq!(mask, vec![255, 255, 0, 0, 255, 255, 255, 0]);
    }

    #[test]
    fn emits_full_dual_grid_cached_threshold_mask_with_split() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30, //
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut scratch = DualGridCachedThresholdMaskEmitFullScratch::default();
        let report = DualGridCachedThresholdMaskFullEmitter::new(
            DualGridCachedThresholdMaskEmitFullConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                parallel: true,
                parallel_min_pixels: 1,
            },
        )
        .emit(
            DualGridCachedThresholdMaskEmitFullArgs {
                gray: &gray,
                mask: &mut mask,
                width: 8,
                height: 4,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20, 20, 20, 20],
                shifted_ranges: &[2, 2, 2, 2, 2, 2],
                shifted_mins: &[0, 0, 0, 0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdMaskEmitFullReport {
                mask_pixels: 20,
                split_y: Some(2),
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0, //
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn trace_dual_grid_cached_threshold_mask_emits_full_mask() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut scratch = TraceDualGridCachedThresholdMaskEmitScratch::default();

        let report = TraceDualGridCachedThresholdMaskEmitter::new(
            TraceDualGridCachedThresholdMaskEmitConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            },
        )
        .emit(
            TraceDualGridCachedThresholdMaskEmitArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceDualGridCachedThresholdMaskEmitReport {
                mask_pixels: 10,
                split_y: None,
            }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn emits_regular_grid_cached_threshold_mask() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut scratch = RegularGridCachedThresholdMaskEmitScratch::default();
        let report =
            RegularGridCachedThresholdMaskEmitter::new(RegularGridCachedThresholdMaskEmitConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            })
            .emit(
                RegularGridCachedThresholdMaskEmitArgs {
                    gray: &gray,
                    mask: &mut mask,
                    width: 8,
                    height: 2,
                    tile_backgrounds: &[20, 20],
                    tile_ranges: &[2, 2],
                    tile_mins: &[0, 0],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            RegularGridCachedThresholdMaskEmitReport { mask_pixels: 10 }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn trace_regular_grid_cached_threshold_mask_emits_destination_mask() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut scratch = TraceRegularGridCachedThresholdMaskEmitScratch::default();

        let report = TraceRegularGridCachedThresholdMaskEmitter::new(
            TraceRegularGridCachedThresholdMaskEmitConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            },
        )
        .emit(
            TraceRegularGridCachedThresholdMaskEmitArgs {
                gray: &gray,
                mask: &mut mask,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceRegularGridCachedThresholdMaskEmitReport { mask_pixels: 10 }
        );
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn emits_dual_grid_cached_threshold_counts_and_mask() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut counts = vec![0u8; 4];
        let mut scratch = DualGridCachedThresholdCountMaskEmitScratch::default();
        let report = DualGridCachedThresholdCountMaskEmitter::new(
            DualGridCachedThresholdCountMaskEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
            },
        )
        .emit(
            DualGridCachedThresholdCountMaskEmitArgs {
                gray: &gray,
                mask: &mut mask,
                counts: &mut counts,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                count_row_offset: 0,
                mask_y_offset: 0,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountMaskEmitReport { mask_pixels: 10 }
        );
        assert_eq!(counts, vec![3, 1, 4, 2]);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn emits_full_dual_grid_cached_threshold_counts_and_mask_with_split() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30, //
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut counts = vec![0u8; 8];
        let mut scratch = DualGridCachedThresholdCountMaskEmitFullScratch::default();
        let report = DualGridCachedThresholdCountMaskFullEmitter::new(
            DualGridCachedThresholdCountMaskEmitFullConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: true,
                parallel_min_pixels: 1,
            },
        )
        .emit(
            DualGridCachedThresholdCountMaskEmitFullArgs {
                gray: &gray,
                mask: &mut mask,
                counts: &mut counts,
                width: 8,
                height: 4,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20, 20, 20, 20],
                shifted_ranges: &[2, 2, 2, 2, 2, 2],
                shifted_mins: &[0, 0, 0, 0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountMaskEmitFullReport {
                mask_pixels: 20,
                split_y: Some(2),
            }
        );
        assert_eq!(counts, vec![3, 1, 4, 2, 3, 1, 4, 2]);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0, //
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn trace_dual_grid_cached_threshold_count_mask_emits_outputs() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut mask = vec![0u8; gray.len()];
        let mut counts = vec![0u8; 4];
        let mut scratch = TraceDualGridCachedThresholdCountMaskEmitScratch::default();

        let report = TraceDualGridCachedThresholdCountMaskEmitter::new(
            TraceDualGridCachedThresholdCountMaskEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountMaskEmitArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceDualGridCachedThresholdCountMaskEmitReport {
                mask_pixels: 10,
                split_y: None,
            }
        );
        assert_eq!(counts, vec![3, 1, 4, 2]);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, //
                255, 255, 0, 0, 255, 255, 255, 0,
            ]
        );
    }

    #[test]
    fn emits_dual_grid_cached_threshold_count_range() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut counts = vec![0u8; 4];
        let mut scratch = DualGridCachedThresholdCountRangeEmitScratch::default();
        let report = DualGridCachedThresholdCountRangeEmitter::new(
            DualGridCachedThresholdCountRangeEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
            },
        )
        .emit(
            DualGridCachedThresholdCountRangeEmitArgs {
                gray: &gray,
                counts: &mut counts,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                count_row_offset: 0,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountRangeEmitReport { mask_pixels: 10 }
        );
        assert_eq!(counts, vec![3, 1, 4, 2]);
    }

    #[test]
    fn emits_dual_grid_cached_threshold_count_range_with_offset_rows() {
        let gray = vec![
            30, 30, 30, 30, 30, 30, 30, 30, //
            30, 30, 30, 30, 30, 30, 30, 30, //
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ];
        let mut counts = vec![0u8; 4];
        let mut scratch = DualGridCachedThresholdCountRangeEmitScratch::default();
        let report = DualGridCachedThresholdCountRangeEmitter::new(
            DualGridCachedThresholdCountRangeEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
            },
        )
        .emit(
            DualGridCachedThresholdCountRangeEmitArgs {
                gray: &gray,
                counts: &mut counts,
                width: 8,
                height: 4,
                y_start: 2,
                y_end: 4,
                count_row_offset: 1,
                tile_backgrounds: &[20, 20, 20, 20],
                tile_ranges: &[2, 2, 2, 2],
                tile_mins: &[0, 0, 0, 0],
                shifted_backgrounds: &[20, 20, 20, 20, 20, 20],
                shifted_ranges: &[2, 2, 2, 2, 2, 2],
                shifted_mins: &[0, 0, 0, 0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountRangeEmitReport { mask_pixels: 10 }
        );
        assert_eq!(counts, vec![3, 1, 4, 2]);
    }

    #[test]
    fn emits_dual_grid_cached_threshold_count_bands() {
        let gray = vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30, //
            30, 30, 30, 30, 30, 30, 30, 30, //
            30, 30, 30, 30, 30, 30, 30, 30,
        ];
        let mut counts = vec![0u8; 8];
        let mut scratch = DualGridCachedThresholdCountBandsEmitScratch::default();
        let report = DualGridCachedThresholdCountBandsEmitter::new(
            DualGridCachedThresholdCountBandsEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
            },
        )
        .emit(
            DualGridCachedThresholdCountBandsEmitArgs {
                gray: &gray,
                counts: &mut counts,
                width: 8,
                height: 4,
                band_mod: 0,
                band_stride: 2,
                tile_backgrounds: &[20, 20, 20, 20],
                tile_ranges: &[2, 2, 2, 2],
                tile_mins: &[0, 0, 0, 0],
                shifted_backgrounds: &[20, 20, 20, 20, 20, 20],
                shifted_ranges: &[2, 2, 2, 2, 2, 2],
                shifted_mins: &[0, 0, 0, 0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountBandsEmitReport { mask_pixels: 10 }
        );
        assert_eq!(counts, vec![3, 1, 4, 2, 0, 0, 0, 0]);
    }

    #[test]
    fn estimates_dual_grid_cached_threshold_work_split() {
        let mut scratch = DualGridCachedThresholdWorkSplitEstimateScratch;
        let report = DualGridCachedThresholdWorkSplitEstimator::new(
            DualGridCachedThresholdWorkSplitEstimateConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
            },
        )
        .estimate(
            DualGridCachedThresholdWorkSplitEstimateArgs {
                width: 8,
                height: 4,
                tile_backgrounds: &[20, 20, 20, 20],
                tile_ranges: &[2, 2, 2, 2],
                tile_mins: &[0, 0, 0, 0],
                shifted_backgrounds: &[20, 20, 20, 20, 20, 20],
                shifted_ranges: &[2, 2, 2, 2, 2, 2],
                shifted_mins: &[0, 0, 0, 0, 0, 0],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdWorkSplitEstimateReport {
                split_y: 2,
                candidate_pixels: 32,
            }
        );
    }

    #[test]
    fn emits_dual_grid_cached_threshold_counts_only() {
        let gray = vec![
            1, 2, 30, 30, //
            3, 4, 30, 30, //
            30, 30, 1, 30, //
            30, 30, 30, 2,
        ];
        let mut counts = vec![99u8; 4];
        let mut scratch = DualGridCachedThresholdCountEmitScratch::default();

        let report =
            DualGridCachedThresholdCountEmitter::new(DualGridCachedThresholdCountEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
            })
            .emit(
                DualGridCachedThresholdCountEmitArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountEmitReport { mask_pixels: 6 }
        );
        assert_eq!(counts, vec![4, 0, 0, 2]);
    }

    #[test]
    fn trace_dual_grid_cached_threshold_counts_emit_destination_counts() {
        let gray = vec![
            1, 2, 30, 30, //
            3, 4, 30, 30, //
            30, 30, 1, 30, //
            30, 30, 30, 2,
        ];
        let mut counts = vec![99u8; 4];
        let mut scratch = TraceDualGridCachedThresholdCountEmitScratch::default();

        let report = TraceDualGridCachedThresholdCountEmitter::new(
            TraceDualGridCachedThresholdCountEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountEmitArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            TraceDualGridCachedThresholdCountEmitReport { mask_pixels: 6 }
        );
        assert_eq!(counts, vec![4, 0, 0, 2]);
    }

    #[test]
    fn emits_dual_grid_cached_threshold_counts_with_min_dark_gate() {
        let gray = vec![
            1, 30, 30, 30, //
            30, 2, 30, 30, //
            30, 30, 1, 30, //
            30, 30, 30, 2,
        ];
        let mut counts = vec![0u8; 4];
        let mut scratch = DualGridCachedThresholdCountEmitScratch::default();

        let report =
            DualGridCachedThresholdCountEmitter::new(DualGridCachedThresholdCountEmitConfig {
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                min_dark_pixels: 2,
                min_mixed_cell_range: 1,
            })
            .emit(
                DualGridCachedThresholdCountEmitArgs {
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
                    cell_maxs: &[30, 30, 30, 30],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridCachedThresholdCountEmitReport { mask_pixels: 4 }
        );
        assert_eq!(counts, vec![2, 0, 0, 2]);
    }

    #[test]
    fn builds_dual_grid_roi_cell_threshold_runs() {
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
        let mut scratch = DualGridRoiCellThresholdRunBuildScratch::default();
        let report =
            DualGridRoiCellThresholdRunBuilder::new(DualGridRoiCellThresholdRunBuildConfig {
                tile_size: 4,
                threshold: 5,
                min_range: 1,
                merge_gap: 0,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                count_pixels: true,
            })
            .apply(
                DualGridRoiCellThresholdRunBuildArgs {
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
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridRoiCellThresholdRunBuildReport {
                mask_pixels: 6,
                run_count: 3,
            }
        );
        assert_eq!(scratch.active_cells, [0, 0, 1, 1]);
        assert_eq!(scratch.row_offsets, [0, 2, 3]);
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 6,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 7,
                    end_x: 8,
                    label: 1,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 4,
                    end_x: 7,
                    label: 2,
                },
            ]
        );
    }

    #[test]
    fn builds_dual_grid_entry_roi_cell_threshold_runs() {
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
        let mut scratch =
            DualGridEntryRoiCellThresholdRunBuildScratch::<ExternalComponentRun>::default();
        let report = DualGridEntryRoiCellThresholdRunBuilder::new(
            DualGridEntryRoiCellThresholdRunBuildConfig {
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
            DualGridEntryRoiCellThresholdRunBuildArgs {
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
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridEntryRoiCellThresholdRunBuildReport {
                mask_pixels: 6,
                run_count: 3,
            }
        );
        assert_eq!(scratch.active_cells, [0, 0, 1, 1]);
        assert_eq!(scratch.row_offsets, [0, 2, 3]);
        assert_eq!(
            scratch.runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 4,
                    x1: 6,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 0,
                    x0: 7,
                    x1: 8,
                    label: 1,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 4,
                    x1: 7,
                    label: 2,
                },
            ]
        );
    }

    #[test]
    fn emits_threshold_active_cell_row_runs() {
        let gray = vec![
            9, 1, 2, 9, 3, 4, 9, 5, //
            8, 8, 8, 8, 1, 9, 2, 3,
        ];
        let active_cells = [
            ThresholdActiveCell {
                index: 0,
                x0: 0,
                x1: 4,
                cutoff: 2,
                full_cell: false,
                group_len: 1,
            },
            ThresholdActiveCell {
                index: 1,
                x0: 4,
                x1: 8,
                cutoff: 0,
                full_cell: true,
                group_len: 1,
            },
        ];
        let mut scratch = ThresholdActiveCellRowRunEmitScratch::default();

        let report = ThresholdActiveCellRowRunEmitter::default()
            .apply(
                ThresholdActiveCellRowRunEmitArgs {
                    gray: &gray,
                    width: 8,
                    y: 0,
                    active_cells: &active_cells,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            ThresholdActiveCellRowRunEmitReport {
                run_count: 2,
                pixel_count: 2,
                full_cell_count: 1,
                partial_cell_count: 1,
                support_filter_dropped_runs: 0,
                support_filter_dropped_pixels: 0,
                slab_clear_us: 0.0,
                slab_cell_fill_us: 0.0,
                slab_bit_read_us: 0.0,
                slab_run_push_us: 0.0,
                slab_profile_us: 0.0,
                slab_cell_fill_unaccounted_us: 0.0,
                slab_scan_us: 0.0,
                emit_profile: ThresholdActiveCellBandRunEmitProfile::default(),
            }
        );
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 1,
                    end_x: 3,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 0,
                    start_x: 4,
                    end_x: 8,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn emits_threshold_active_cell_row_runs_with_gap_merge() {
        let gray = vec![1, 9, 2, 9, 3, 9, 9, 9];
        let active_cells = [ThresholdActiveCell {
            index: 0,
            x0: 0,
            x1: 6,
            cutoff: 3,
            full_cell: false,
            group_len: 1,
        }];
        let mut scratch = ThresholdActiveCellRowRunEmitScratch::default();

        let report = ThresholdActiveCellRowRunEmitter::new(
            ThresholdActiveCellRowRunEmitConfig::with_env_gates(1, false, true),
        )
        .apply(
            ThresholdActiveCellRowRunEmitArgs {
                gray: &gray,
                width: 8,
                y: 0,
                active_cells: &active_cells,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.run_count, 1);
        assert_eq!(
            scratch.runs,
            vec![ComponentRunSpan {
                y: 0,
                start_x: 0,
                end_x: 5,
                label: 0,
            }]
        );
    }

    #[test]
    fn builds_threshold_active_cell_band_runs() {
        let gray = vec![
            9, 1, 2, 9, 3, 4, 9, 5, //
            8, 8, 8, 8, 1, 9, 2, 3,
        ];
        let mut scratch = ThresholdActiveCellBandRunBuildScratch::default();

        let report =
            ThresholdActiveCellBandRunBuilder::new(ThresholdActiveCellBandRunBuildConfig {
                tile_size: 16,
                threshold: 6,
                min_range: 11,
                min_mixed_cell_range: 10,
                min_dark_pixels: 0,
                pack_full_spans: false,
                merge_gap: 1,
                group: ThresholdActiveCellGroupConfig::default(),
            })
            .build(
                ThresholdActiveCellBandRunBuildArgs {
                    gray: &gray,
                    width: 8,
                    height: 2,
                    y_start: 0,
                    y_end: 2,
                    active_cells: None,
                    tile_backgrounds: &[20],
                    tile_ranges: &[11],
                    tile_mins: &[0],
                    shifted_backgrounds: &[18, 18],
                    shifted_ranges: &[11, 11],
                    shifted_mins: &[0, 0],
                    cell_mins: &[1],
                    cell_maxs: &[20],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.row_count, 2);
        assert_eq!(report.active_cell_count, 1);
        assert_eq!(scratch.row_offsets, [0, 1, 2]);
        assert_eq!(
            scratch.runs,
            vec![
                ComponentRunSpan {
                    y: 0,
                    start_x: 0,
                    end_x: 8,
                    label: 0,
                },
                ComponentRunSpan {
                    y: 1,
                    start_x: 0,
                    end_x: 8,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn builds_threshold_active_cell_band_entry_runs() {
        let gray = vec![
            9, 1, 2, 9, 3, 4, 9, 5, //
            8, 8, 8, 8, 1, 9, 2, 3,
        ];
        let mut scratch =
            ThresholdActiveCellBandEntryRunBuildScratch::<ExternalComponentRun>::default();

        let report = ThresholdActiveCellBandEntryRunBuilder::new(
            ThresholdActiveCellBandEntryRunBuildConfig {
                tile_size: 16,
                threshold: 6,
                min_range: 11,
                min_mixed_cell_range: 10,
                min_dark_pixels: 0,
                pack_full_spans: false,
                merge_gap: 1,
                group: ThresholdActiveCellGroupConfig::default(),
            },
        )
        .build(
            ThresholdActiveCellBandEntryRunBuildArgs {
                gray: &gray,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                active_cells: None,
                tile_backgrounds: &[20],
                tile_ranges: &[11],
                tile_mins: &[0],
                shifted_backgrounds: &[18, 18],
                shifted_ranges: &[11, 11],
                shifted_mins: &[0, 0],
                cell_mins: &[1],
                cell_maxs: &[20],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.row_count, 2);
        assert_eq!(report.active_cell_count, 1);
        assert_eq!(scratch.row_offsets, [0, 1, 2]);
        assert_eq!(scratch.active_cells.len(), 1);
        assert_eq!(
            scratch.runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 0,
                    x1: 8,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 8,
                    label: 1,
                },
            ]
        );
    }

    #[test]
    fn builds_and_labels_threshold_active_cell_band_entry_runs() {
        let gray = vec![
            9, 1, 2, 9, 3, 4, 9, 5, //
            8, 8, 8, 8, 1, 9, 2, 3,
        ];
        let mut runs = Vec::<ExternalComponentRun>::new();
        let mut row_offsets = Vec::new();
        let mut active_cells = Vec::new();
        let mut parent = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut scratch = ThresholdActiveCellBandEntryRunLabelScratch::<
            ExternalComponentRun,
            ExternalRowRun,
        >::default();

        let report = ThresholdActiveCellBandEntryRunLabeler::new(
            ThresholdActiveCellBandEntryRunLabelConfig {
                run: ThresholdActiveCellBandEntryRunBuildConfig {
                    tile_size: 16,
                    threshold: 6,
                    min_range: 11,
                    min_mixed_cell_range: 10,
                    min_dark_pixels: 0,
                    pack_full_spans: false,
                    merge_gap: 1,
                    group: ThresholdActiveCellGroupConfig::default(),
                },
                label: ComponentRunBufferedRowLabelConfig {
                    mode: crate::ComponentRunBufferedRowLabelMode::ReuseBounds,
                    ..ComponentRunBufferedRowLabelConfig::default()
                },
                strategy: ThresholdActiveCellBandEntryRunLabelStrategy::InPlace,
            },
        )
        .build_label(
            ThresholdActiveCellBandEntryRunLabelArgs {
                gray: &gray,
                width: 8,
                height: 2,
                y_start: 0,
                y_end: 2,
                active_cells: None,
                tile_backgrounds: &[20],
                tile_ranges: &[11],
                tile_mins: &[0],
                shifted_backgrounds: &[18, 18],
                shifted_ranges: &[11, 11],
                shifted_mins: &[0, 0],
                cell_mins: &[1],
                cell_maxs: &[20],
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                active_cells_out: Some(&mut active_cells),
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

        assert_eq!(report.run_count, 2);
        assert_eq!(report.row_count, 2);
        assert_eq!(report.active_cell_count, 1);
        assert_eq!(report.label_count, 1);
        assert_eq!(row_offsets, [0, 1, 2]);
        assert_eq!(active_cells.len(), 1);
        assert_eq!(
            runs,
            vec![
                ExternalComponentRun {
                    y: 0,
                    x0: 0,
                    x1: 8,
                    label: 0,
                },
                ExternalComponentRun {
                    y: 1,
                    x0: 0,
                    x1: 8,
                    label: 0,
                },
            ]
        );
        assert_eq!(parent, [0]);
        assert_eq!(x0, [0]);
        assert_eq!(y0, [0]);
        assert_eq!(x1, [8]);
        assert_eq!(y1, [2]);
        assert_eq!(pixels, [16]);
    }

    #[test]
    fn collects_unthresholded_rect_stats() {
        let gray = [9, 1, 2, 8, 3, 7, 4, 6, 5, 5, 6, 4];
        let mut scratch = TileRectStatsScratch;

        let report = TileRectStatsCollector::default().collect(
            TileRectStatsArgs {
                src: &gray,
                stride: 4,
                x0: 1,
                x1: 4,
                y0: 0,
                y1: 3,
            },
            &mut scratch,
        );

        assert_eq!(report.sum, 43);
        assert_eq!(report.min, 1);
        assert_eq!(report.max, 8);
    }

    #[test]
    fn builds_image_tile_grid_stats() {
        let gray = vec![
            1, 2, 3, 4, //
            5, 6, 7, 8, //
            9, 10, 11, 12, //
            13, 14, 15, 16,
        ];
        let mut means = Vec::new();
        let mut backgrounds = Vec::new();
        let mut ranges = Vec::new();
        let mut mins = Vec::new();
        let mut scratch = ImageTileGridStatsBuildScratch::default();

        let report = ImageTileGridStatsBuilder::new(ImageTileGridStatsBuildConfig {
            tile_size: 2,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: 0,
        })
        .build(
            ImageTileGridStatsBuildArgs {
                src: &gray,
                width: 4,
                height: 4,
                means: &mut means,
                backgrounds: &mut backgrounds,
                ranges: &mut ranges,
                mins: &mut mins,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            ImageTileGridStatsBuildReport {
                cols: 2,
                rows: 2,
                tiles: 4,
            }
        );
        assert_eq!(means, vec![4, 6, 12, 14]);
        assert_eq!(backgrounds, means);
        assert_eq!(mins, vec![1, 3, 9, 11]);
        assert_eq!(ranges, vec![5, 5, 5, 5]);

        let shifted = ImageTileGridStatsBuilder::new(ImageTileGridStatsBuildConfig {
            tile_size: 2,
            x_shift: 1,
            y_shift: 1,
            smooth_radius: 0,
        })
        .build(
            ImageTileGridStatsBuildArgs {
                src: &gray,
                width: 4,
                height: 4,
                means: &mut means,
                backgrounds: &mut backgrounds,
                ranges: &mut ranges,
                mins: &mut mins,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(shifted.cols, 3);
        assert_eq!(shifted.rows, 3);
        assert_eq!(means[0], 1);
        assert_eq!(mins[0], 1);
        assert_eq!(ranges[0], 0);
    }

    #[test]
    fn builds_cell_grid_and_cell_stats_tile_grid() {
        let gray = vec![
            1, 2, 3, 4, //
            5, 6, 7, 8, //
            9, 10, 11, 12, //
            13, 14, 15, 16,
        ];
        let mut sums = Vec::new();
        let mut cell_mins = Vec::new();
        let mut cell_maxs = Vec::new();
        let mut cell_scratch = ImageCellGridStatsBuildScratch::default();

        let cell_report =
            ImageCellGridStatsBuilder::new(ImageCellGridStatsBuildConfig { cell_size: 2 })
                .build(
                    ImageCellGridStatsBuildArgs {
                        src: &gray,
                        width: 4,
                        height: 4,
                        sums: &mut sums,
                        mins: &mut cell_mins,
                        maxs: &mut cell_maxs,
                    },
                    &mut cell_scratch,
                )
                .unwrap();

        assert_eq!(
            cell_report,
            ImageCellGridStatsBuildReport {
                cols: 2,
                rows: 2,
                cells: 4,
            }
        );
        assert_eq!(sums, vec![14, 22, 46, 54]);
        assert_eq!(cell_mins, vec![1, 3, 9, 11]);
        assert_eq!(cell_maxs, vec![6, 8, 14, 16]);

        let mut means = Vec::new();
        let mut backgrounds = Vec::new();
        let mut ranges = Vec::new();
        let mut mins = Vec::new();
        let mut tile_scratch = CellStatsTileGridBuildScratch::default();
        let tile_report = CellStatsTileGridBuilder::new(CellStatsTileGridBuildConfig {
            tile_size: 4,
            cell_size: 2,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: 0,
        })
        .build(
            CellStatsTileGridBuildArgs {
                cell_sums: &sums,
                cell_mins: &cell_mins,
                cell_maxs: &cell_maxs,
                cell_cols: 2,
                width: 4,
                height: 4,
                means: &mut means,
                backgrounds: &mut backgrounds,
                ranges: &mut ranges,
                mins: &mut mins,
            },
            &mut tile_scratch,
        )
        .unwrap();

        assert_eq!(
            tile_report,
            CellStatsTileGridBuildReport {
                cols: 1,
                rows: 1,
                tiles: 1,
            }
        );
        assert_eq!(means, vec![9]);
        assert_eq!(backgrounds, means);
        assert_eq!(mins, vec![1]);
        assert_eq!(ranges, vec![15]);
    }

    #[test]
    fn collects_tile8_stats_and_sum() {
        let mut gray = vec![0u8; 10 * 10];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * 10 + x] = (x + y) as u8;
            }
        }
        let mut stats_scratch = Tile8StatsScratch::default();
        let mut sum_scratch = Tile8SumScratch::default();

        let stats = Tile8StatsCollector::default().collect(
            Tile8StatsArgs {
                src: &gray,
                stride: 10,
                x0: 0,
                y0: 0,
            },
            &mut stats_scratch,
        );
        let sum = Tile8SumCollector::default().sum(
            Tile8SumArgs {
                src: &gray,
                stride: 10,
                x0: 0,
                y0: 0,
            },
            &mut sum_scratch,
        );

        assert_eq!(stats.sum, 448);
        assert_eq!(sum.sum, 448);
        assert_eq!(stats.min, 0);
        assert_eq!(stats.max, 14);
    }

    #[test]
    fn threshold_active_cell_band_emit_profile_accumulates_observations() {
        let mut profile = ThresholdActiveCellBandRunEmitProfile::default();

        profile.observe_single16_bits(0);
        profile.observe_single16_bits(u16::MAX);
        profile.observe_single16_bits(0b1011);
        profile.observe_grouped_bits(0b1111, 8);
        profile.observe_mask16(0b1111_1111_0000_1111);
        profile.observe_quad_group(3);
        profile.observe_quad_group(4);
        profile.observe_quad_group(5);
        profile.observe_pregroup(1);
        profile.observe_pregroup(2);
        profile.observe_pregroup(3);
        profile.observe_pregroup(4);
        profile.observe_pregroup(8);
        profile.observe_row_runs(12);
        profile.observe_row_runs(40);

        assert_eq!(profile.single_bitmask16_rows, 3);
        assert_eq!(profile.single16_zero_masks, 1);
        assert_eq!(profile.single16_full_masks, 1);
        assert_eq!(profile.single16_mixed_masks, 1);
        assert_eq!(profile.grouped_mask_rows, 1);
        assert_eq!(profile.grouped_mixed_masks, 1);
        assert_eq!(profile.raw_zero_masks, 1);
        assert_eq!(profile.raw_full_masks, 1);
        assert_eq!(profile.raw_mixed_masks, 3);
        assert_eq!(profile.popcnt_le4_masks, 2);
        assert_eq!(profile.dispatch_single_partial, 1);
        assert_eq!(profile.dispatch_pair_any, 1);
        assert_eq!(profile.dispatch_quad3, 2);
        assert_eq!(profile.dispatch_quad4, 2);
        assert_eq!(profile.dispatch_oct, 2);
        assert_eq!(profile.row_runs, 52);
        assert_eq!(profile.max_row_runs, 40);
        assert_eq!(profile.rows_over_32_runs, 1);
    }

    #[test]
    fn packed_planned_row_emit_is_16_bytes_and_roundtrips() {
        assert_eq!(core::mem::size_of::<PackedPlannedActiveCellRowEmit>(), 16);
        assert_eq!(core::mem::align_of::<PackedPlannedActiveCellRowEmit>(), 8);
        let ops = [
            PlannedActiveCellRowEmit::Full { x0: 7, x1: 71 },
            PlannedActiveCellRowEmit::SameCutoffGroup {
                x0: 19,
                cutoff: 203,
                group_count: 4,
                bit_count: 64,
            },
            PlannedActiveCellRowEmit::Grouped {
                x0: 29,
                cell_start: u16::MAX as u32,
                count: 8,
                bit_count: 64,
                all_eight_wide: true,
                first_bits: 0xfedc_ba98_7654_3210,
            },
            PlannedActiveCellRowEmit::Single16 {
                x0: u32::MAX - 32,
                cutoff: 17,
            },
            PlannedActiveCellRowEmit::Single8 {
                x0: 43,
                cutoff: 91,
                read16: true,
            },
            PlannedActiveCellRowEmit::SingleMarker {
                x0: 47,
                x1: u32::MAX - 1,
                cutoff: 127,
            },
        ];
        for op in ops {
            assert_eq!(PackedPlannedActiveCellRowEmit::pack(op).unpack(), op);
        }
    }

    #[test]
    #[should_panic]
    fn packed_planned_row_emit_rejects_large_group_index() {
        let _ = PackedPlannedActiveCellRowEmit::pack(PlannedActiveCellRowEmit::Grouped {
            x0: 0,
            cell_start: u16::MAX as u32 + 1,
            count: 2,
            bit_count: 16,
            all_eight_wide: true,
            first_bits: 0,
        });
    }

    #[test]
    fn packed_planned_row_replay_matches_unpacked_across_eight_rows() {
        let width = 96usize;
        let gray: Vec<u8> = (0..width * 8)
            .map(|index| ((index * 29 + index / width * 7 + 11) % 251) as u8)
            .collect();
        let active_cells = [
            ThresholdActiveCell {
                x0: 40,
                x1: 48,
                cutoff: 73,
                group_len: 1,
                ..ThresholdActiveCell::default()
            },
            ThresholdActiveCell {
                x0: 48,
                x1: 56,
                cutoff: 137,
                group_len: 1,
                ..ThresholdActiveCell::default()
            },
        ];
        let plan = vec![
            PlannedActiveCellRowEmit::Full { x0: 0, x1: 4 },
            PlannedActiveCellRowEmit::SameCutoffGroup {
                x0: 8,
                cutoff: 103,
                group_count: 2,
                bit_count: 32,
            },
            PlannedActiveCellRowEmit::Grouped {
                x0: 40,
                cell_start: 0,
                count: 2,
                bit_count: 16,
                all_eight_wide: true,
                first_bits: 0x5a5a,
            },
            PlannedActiveCellRowEmit::Single16 {
                x0: 56,
                cutoff: 149,
            },
            PlannedActiveCellRowEmit::Single8 {
                x0: 72,
                cutoff: 89,
                read16: true,
            },
            PlannedActiveCellRowEmit::SingleMarker {
                x0: 80,
                x1: 95,
                cutoff: 121,
            },
        ];
        let packed_plan: Vec<_> = plan
            .iter()
            .copied()
            .map(PackedPlannedActiveCellRowEmit::pack)
            .collect();
        let config = ThresholdActiveCellRowRunEmitConfig {
            merge_gap: 2,
            skip_pixel_count: false,
            profile_emit: true,
            fill_run_gaps: false,
            single8_bitmask: true,
            auto_group_max: 4,
            group_same_cutoff: true,
        };
        let bitmask_reader = RowThresholdBitmask16Reader::default();
        let wide_reader = RowThresholdBitmaskWideReader::default();
        let row_marker = RowThresholdRunMarker::new(RowThresholdRunMarkConfig { merge_gap: 2 });
        let mut unpacked_runs = Vec::<crate::ComponentRunRecord>::new();
        let mut packed_runs = Vec::<crate::ComponentRunRecord>::new();
        let mut word_runs = Vec::<crate::ComponentRunRecord>::new();
        let mut unpacked_report = ThresholdActiveCellRowRunEmitReport::default();
        let mut packed_report = ThresholdActiveCellRowRunEmitReport::default();
        let mut unpacked_bitmask_scratch = RowThresholdBitmask16Scratch;
        let mut packed_bitmask_scratch = RowThresholdBitmask16Scratch;
        let mut unpacked_wide_scratch = RowThresholdBitmaskWideScratch::default();
        let mut packed_wide_scratch = RowThresholdBitmaskWideScratch::default();
        let mut unpacked_marker_scratch = RowThresholdRunMarkScratch;
        let mut packed_marker_scratch = RowThresholdRunMarkScratch;
        let mut word_bitmask_scratch = RowThresholdBitmask16Scratch;
        let mut word_wide_scratch = RowThresholdBitmaskWideScratch::default();
        let mut row_words = vec![0u64; width.div_ceil(64)];

        for y in 0..8 {
            emit_planned_active_cell_row_entries(
                config,
                gray.as_slice(),
                width,
                active_cells.as_slice(),
                plan.as_slice(),
                y,
                y,
                &bitmask_reader,
                &mut unpacked_bitmask_scratch,
                &wide_reader,
                &mut unpacked_wide_scratch,
                &row_marker,
                &mut unpacked_marker_scratch,
                &mut unpacked_runs,
                &mut unpacked_report,
            );
            emit_packed_planned_active_cell_row_entries(
                config,
                gray.as_slice(),
                width,
                active_cells.as_slice(),
                packed_plan.as_slice(),
                y,
                y,
                &bitmask_reader,
                &mut packed_bitmask_scratch,
                &wide_reader,
                &mut packed_wide_scratch,
                &row_marker,
                &mut packed_marker_scratch,
                &mut packed_runs,
                &mut packed_report,
            );
            row_words.fill(0);
            emit_packed_planned_active_cell_row_words(
                gray.as_slice(),
                width,
                active_cells.as_slice(),
                packed_plan.as_slice(),
                y,
                y,
                &bitmask_reader,
                &mut word_bitmask_scratch,
                &wide_reader,
                &mut word_wide_scratch,
                row_words.as_mut_slice(),
            );
            let mut pending = None;
            scan_slab_bitset_row_into_runs(
                row_words.as_slice(),
                0,
                width,
                y,
                config.merge_gap,
                &mut pending,
                &mut word_runs,
            );
            flush_pending_component_run_entry(&mut word_runs, y, &mut pending);
        }

        assert_eq!(packed_runs, unpacked_runs);
        assert_eq!(word_runs, unpacked_runs);
        assert_eq!(packed_report, unpacked_report);
    }

    #[test]
    fn bitmask_gap_eight_components_match_production_run_topology() {
        use alloc::collections::BTreeMap;

        const WIDTH: usize = 64;
        const HEIGHT: usize = 12;
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut rows = [0u64; HEIGHT];
        for row in &mut rows {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *row = state & state.rotate_left(11) & 0x7fff_ffff_ffff_fffe;
        }

        let mut image = crate::BitMaskImage::new(WIDTH as u32, HEIGHT as u32);
        image.words.copy_from_slice(&rows);

        for merge_gap in [1, 2] {
            let mut runs = Vec::<crate::ComponentRunRecord>::new();
            let mut row_offsets = [0usize; HEIGHT + 1];
            for (y, bits) in rows.into_iter().enumerate() {
                row_offsets[y] = runs.len();
                let mut pending = None;
                push_bitmask_component_run_entries(
                    &mut runs,
                    y,
                    0,
                    bits,
                    WIDTH,
                    merge_gap,
                    true,
                    false,
                    &mut pending,
                );
                flush_pending_component_run_entry(&mut runs, y, &mut pending);
                row_offsets[y + 1] = runs.len();
            }

            let labeler = crate::ComponentRunEntryInPlaceRowLabeler::new(
                crate::ComponentRunBufferedRowLabelConfig {
                    mode: crate::ComponentRunBufferedRowLabelMode::Reuse,
                    online: crate::ComponentRunOnlineLabelConfig {
                        merge_gap: 0,
                        reuse_identical_previous_row: true,
                        resolve_first_previous_label: false,
                    },
                },
            );
            let mut parent = Vec::new();
            for y in 0..HEIGHT {
                let row_start = row_offsets[y];
                let row_end = row_offsets[y + 1];
                let prev_row_start = if y == 0 {
                    row_start
                } else {
                    row_offsets[y - 1]
                };
                labeler
                    .apply_ranges_reuse_raw_gap0(ComponentRunEntryInPlaceRowLabelRangeArgs {
                        runs: runs.as_mut_slice(),
                        row_start,
                        row_end,
                        prev_row_start,
                        prev_row_end: row_start,
                        parent: &mut parent,
                        x0: None,
                        y0: None,
                        x1: None,
                        y1: None,
                        pixels: None,
                    })
                    .unwrap();
            }

            let mut production = BTreeMap::<usize, (u32, u32, u32, u32, u32)>::new();
            for run in runs {
                let root = crate::component_label_find_readonly(&parent, run.label as usize);
                let entry = production.entry(root).or_insert((
                    0,
                    run.x0 as u32,
                    run.y as u32,
                    run.x1.saturating_sub(1) as u32,
                    run.y as u32,
                ));
                entry.0 += u32::from(run.x1 - run.x0);
                entry.1 = entry.1.min(run.x0 as u32);
                entry.2 = entry.2.min(run.y as u32);
                entry.3 = entry.3.max(run.x1.saturating_sub(1) as u32);
                entry.4 = entry.4.max(run.y as u32);
            }
            let mut production = production.into_values().collect::<Vec<_>>();
            production.sort_unstable();

            let mut ccl = crate::ConnectedComponents::with_connectivity(crate::Connectivity::Eight);
            let mut online = ccl
                .apply_bitmask_without_label_image_with_component_filter_and_run_merge_gap(
                    &image,
                    crate::ComponentFilterConfig::default(),
                    merge_gap,
                )
                .unwrap()
                .items
                .iter()
                .map(|component| {
                    (
                        component.area,
                        component.min_x,
                        component.min_y,
                        component.max_x,
                        component.max_y,
                    )
                })
                .collect::<Vec<_>>();
            online.sort_unstable();

            assert_eq!(online, production, "merge_gap={merge_gap}");
        }
    }

    #[test]
    fn collects_tile8_pair_stats_and_sums() {
        let mut gray = vec![0u8; 16 * 8];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * 16 + x] = 1;
                gray[y * 16 + 8 + x] = 2 + x as u8;
            }
        }
        let mut stats_scratch = Tile8PairStatsScratch::default();
        let mut sum_scratch = Tile8PairSumScratch::default();

        let stats = Tile8PairStatsCollector::default().collect(
            Tile8PairStatsArgs {
                src: &gray,
                stride: 16,
                x0: 0,
                y0: 0,
            },
            &mut stats_scratch,
        );
        let sums = Tile8PairSumCollector::default().sum(
            Tile8PairSumArgs {
                src: &gray,
                stride: 16,
                x0: 0,
                y0: 0,
            },
            &mut sum_scratch,
        );

        assert_eq!(stats.sums, [64, 352]);
        assert_eq!(sums.sums, [64, 352]);
        assert_eq!(stats.mins, [1, 2]);
        assert_eq!(stats.maxs, [1, 9]);
    }

    #[test]
    fn threshold_run_config_derives_matching_publish_configs() {
        let config = DualGridThresholdRunBuildConfig {
            tile_size: 16,
            threshold: 9,
            min_range: 3,
            merge_gap: 2,
            min_dark_pixels: 7,
            min_mixed_cell_range: 4,
            count_pixels: true,
        };

        let full_label = config.full_label_config();
        let two_band = config.two_band_config();
        let roi_cell = config.roi_cell_config();

        assert_eq!(full_label.tile_size, config.tile_size);
        assert_eq!(full_label.threshold, config.threshold);
        assert_eq!(full_label.min_range, config.min_range);
        assert_eq!(full_label.merge_gap, config.merge_gap);
        assert_eq!(full_label.min_dark_pixels, config.min_dark_pixels);
        assert_eq!(full_label.min_mixed_cell_range, config.min_mixed_cell_range);
        assert_eq!(full_label.count_pixels, config.count_pixels);

        assert_eq!(two_band, config);
        assert_eq!(roi_cell.tile_size, config.tile_size);
        assert_eq!(roi_cell.threshold, config.threshold);
        assert_eq!(roi_cell.min_range, config.min_range);
        assert_eq!(roi_cell.merge_gap, config.merge_gap);
        assert_eq!(roi_cell.min_dark_pixels, config.min_dark_pixels);
        assert_eq!(roi_cell.min_mixed_cell_range, config.min_mixed_cell_range);
        assert_eq!(roi_cell.count_pixels, config.count_pixels);
    }

    #[test]
    fn rolling_local_bands_match_materialized_dual_grids_exactly() {
        const FILTER_CHILD: &str = "EIDOS_ROLLING_FILTER_DIFFERENTIAL_CHILD";
        let filter_child = std::env::var_os(FILTER_CHILD).is_some();
        if filter_child {
            assert_eq!(
                isolated_mixed_cell_filter_config(),
                Some(IsolatedMixedCellFilterConfig {
                    min_range: 14,
                    support_range: 12,
                    support_count: 2,
                    radius: 2,
                })
            );
            assert_eq!(
                isolated_full_cell_filter_config(),
                Some(IsolatedMixedCellFilterConfig {
                    min_range: 12,
                    support_range: 12,
                    support_count: 1,
                    radius: 1,
                })
            );
            assert_eq!(
                low_contrast_full_active_support_filter_config(),
                Some(IsolatedMixedCellFilterConfig {
                    min_range: 12,
                    support_range: 12,
                    support_count: 1,
                    radius: 1,
                })
            );
        }
        let dimensions: [(usize, usize); 13] = [
            (1, 1),
            (15, 17),
            (16, 31),
            (17, 32),
            (31, 33),
            (32, 47),
            (33, 48),
            (47, 63),
            (48, 64),
            (63, 65),
            (64, 79),
            (65, 81),
            (97, 96),
        ];
        let configs = [
            ThresholdActiveCellBandRunBuildConfig {
                tile_size: 32,
                threshold: 6,
                min_range: 11,
                min_mixed_cell_range: 10,
                min_dark_pixels: 0,
                pack_full_spans: false,
                merge_gap: 1,
                group: ThresholdActiveCellGroupConfig::default(),
            },
            ThresholdActiveCellBandRunBuildConfig {
                tile_size: 32,
                threshold: 5,
                min_range: 8,
                min_mixed_cell_range: 4,
                min_dark_pixels: 2,
                pack_full_spans: true,
                merge_gap: 2,
                group: ThresholdActiveCellGroupConfig {
                    quad_partial_cells: true,
                    quad_partial_max: 8,
                    quad_partial_min: 3,
                    pair_partial_cells: true,
                    pair_any_partial_cells: true,
                },
            },
        ];

        for (case_index, (width, height)) in dimensions.into_iter().enumerate() {
            let mut state = 0x9e37_79b9u32 ^ (case_index as u32).wrapping_mul(0x85eb_ca6b);
            let gray = (0..width * height)
                .map(|index| {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    let random = state as u8;
                    let x = index % width.max(1);
                    let y = index / width.max(1);
                    let cell_pattern = x / 16 + 2 * (y / 16) + case_index;
                    if cell_pattern % 7 == 0 {
                        8 + (cell_pattern % 3) as u8
                    } else if cell_pattern % 7 == 1 {
                        20 + u8::from((x + y).is_multiple_of(2)) * 10
                    } else if (y + x) % 11 < 3 {
                        random / 5
                    } else {
                        random
                    }
                })
                .collect::<Vec<_>>();
            let cell_cols = width.div_ceil(16);
            let cell_rows = height.div_ceil(16);
            let active = (0..cell_cols * cell_rows)
                .map(|index| u8::from((index + case_index) % 4 != 0))
                .collect::<Vec<_>>();

            let mut cell_sums = Vec::new();
            let mut cell_mins = Vec::new();
            let mut cell_maxs = Vec::new();
            ImageCellGridStatsBuilder::new(ImageCellGridStatsBuildConfig { cell_size: 16 })
                .build(
                    ImageCellGridStatsBuildArgs {
                        src: &gray,
                        width,
                        height,
                        sums: &mut cell_sums,
                        mins: &mut cell_mins,
                        maxs: &mut cell_maxs,
                    },
                    &mut ImageCellGridStatsBuildScratch::default(),
                )
                .unwrap();
            let mut regular_means = Vec::new();
            let mut regular_backgrounds = Vec::new();
            let mut regular_ranges = Vec::new();
            let mut regular_mins = Vec::new();
            CellStatsTileGridBuilder::new(CellStatsTileGridBuildConfig {
                tile_size: 32,
                cell_size: 16,
                x_shift: 0,
                y_shift: 0,
                smooth_radius: 1,
            })
            .build(
                CellStatsTileGridBuildArgs {
                    cell_sums: &cell_sums,
                    cell_mins: &cell_mins,
                    cell_maxs: &cell_maxs,
                    cell_cols,
                    width,
                    height,
                    means: &mut regular_means,
                    backgrounds: &mut regular_backgrounds,
                    ranges: &mut regular_ranges,
                    mins: &mut regular_mins,
                },
                &mut CellStatsTileGridBuildScratch::default(),
            )
            .unwrap();
            let mut shifted_means = Vec::new();
            let mut shifted_backgrounds = Vec::new();
            let mut shifted_ranges = Vec::new();
            let mut shifted_mins = Vec::new();
            CellStatsTileGridBuilder::new(CellStatsTileGridBuildConfig {
                tile_size: 32,
                cell_size: 16,
                x_shift: 16,
                y_shift: 16,
                smooth_radius: 1,
            })
            .build(
                CellStatsTileGridBuildArgs {
                    cell_sums: &cell_sums,
                    cell_mins: &cell_mins,
                    cell_maxs: &cell_maxs,
                    cell_cols,
                    width,
                    height,
                    means: &mut shifted_means,
                    backgrounds: &mut shifted_backgrounds,
                    ranges: &mut shifted_ranges,
                    mins: &mut shifted_mins,
                },
                &mut CellStatsTileGridBuildScratch::default(),
            )
            .unwrap();

            let mut bands = Vec::new();
            for y_start in (0..height).step_by(16) {
                for slab_count in 1..=3 {
                    let y_end = (y_start + slab_count * 16).min(height);
                    bands.push((y_start, y_end));
                }
            }
            bands.sort_unstable();
            bands.dedup();

            for config in configs {
                let builder = ThresholdActiveCellPackedWordMaskBuilder::new(config);
                for active_cells in [None, Some(active.as_slice())] {
                    for &(y_start, y_end) in &bands {
                        let make_args = || ThresholdActiveCellBandRunBuildArgs {
                            gray: &gray,
                            width,
                            height,
                            y_start,
                            y_end,
                            active_cells,
                            tile_backgrounds: &regular_backgrounds,
                            tile_ranges: &regular_ranges,
                            tile_mins: &regular_mins,
                            shifted_backgrounds: &shifted_backgrounds,
                            shifted_ranges: &shifted_ranges,
                            shifted_mins: &shifted_mins,
                            cell_mins: &cell_mins,
                            cell_maxs: &cell_maxs,
                        };
                        let mut expected = crate::BitMaskImage::default();
                        let expected_report = builder
                            .build_local_band_for_ccl(
                                make_args(),
                                &mut expected,
                                &mut ThresholdActiveCellPackedWordMaskScratch::default(),
                            )
                            .unwrap();
                        let mut actual = crate::BitMaskImage::default();
                        let actual_report = builder
                            .build_rolling_local_band_for_ccl(
                                make_args(),
                                &mut actual,
                                &mut ThresholdActiveCellPackedWordMaskScratch::default(),
                            )
                            .unwrap();

                        assert_eq!(
                            actual_report,
                            expected_report,
                            "report {width}x{height} band {y_start}..{y_end} active={} grouped={}",
                            active_cells.is_some(),
                            config.group.quad_partial_cells,
                        );
                        assert_eq!(actual.width(), expected.width());
                        assert_eq!(actual.height(), expected.height());
                        for y in 0..actual.height() {
                            assert_eq!(
                                actual.row_words(y),
                                expected.row_words(y),
                                "words {width}x{height} band {y_start}..{y_end} row {y} active={} grouped={}",
                                active_cells.is_some(),
                                config.group.quad_partial_cells,
                            );
                        }
                    }
                }
            }
        }

        // The enabled-filter differential sets the knobs in a child; without
        // `std` the knobs always take their defaults, so it runs with std only.
        if cfg!(feature = "std") && !filter_child {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("row_threshold_runs::tests::rolling_local_bands_match_materialized_dual_grids_exactly")
                .arg("--exact")
                .arg("--nocapture")
                .env(FILTER_CHILD, "1")
                .env("EIDOS_LOW_CONTRAST_FULL_CELL_MIN_RANGE", "12")
                .env("EIDOS_LOW_CONTRAST_FULL_CELL_SUPPORT_RANGE", "12")
                .env("EIDOS_LOW_CONTRAST_FULL_CELL_SUPPORT_COUNT", "1")
                .env("EIDOS_LOW_CONTRAST_FULL_CELL_RADIUS", "1")
                .env("EIDOS_ISOLATED_MIXED_CELL_MIN_RANGE", "14")
                .env("EIDOS_ISOLATED_MIXED_CELL_SUPPORT_RANGE", "12")
                .env("EIDOS_ISOLATED_MIXED_CELL_SUPPORT_COUNT", "2")
                .env("EIDOS_ISOLATED_MIXED_CELL_RADIUS", "2")
                .env("EIDOS_ISOLATED_FULL_CELL_MIN_RANGE", "12")
                .env("EIDOS_ISOLATED_FULL_CELL_SUPPORT_RANGE", "12")
                .env("EIDOS_ISOLATED_FULL_CELL_SUPPORT_COUNT", "1")
                .env("EIDOS_ISOLATED_FULL_CELL_RADIUS", "1")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "enabled-filter differential child failed\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr),
            );
        }
    }

    #[test]
    fn rolling_local_band_rejects_unsupported_geometry_clearly() {
        let builder = ThresholdActiveCellPackedWordMaskBuilder::new(
            ThresholdActiveCellBandRunBuilder::default().config(),
        );
        let args = ThresholdActiveCellBandRunBuildArgs {
            gray: &[0; 32],
            width: 1,
            height: 32,
            y_start: 0,
            y_end: 16,
            active_cells: None,
            tile_backgrounds: &[],
            tile_ranges: &[],
            tile_mins: &[],
            shifted_backgrounds: &[],
            shifted_ranges: &[],
            shifted_mins: &[],
            cell_mins: &[],
            cell_maxs: &[],
        };
        let error = builder
            .build_rolling_local_band_for_ccl(
                args,
                &mut crate::BitMaskImage::default(),
                &mut ThresholdActiveCellPackedWordMaskScratch::default(),
            )
            .unwrap_err();
        assert!(format!("{error}").contains("32-pixel tiles"));
    }
}
