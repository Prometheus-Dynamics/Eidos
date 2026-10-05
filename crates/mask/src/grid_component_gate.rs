use crate::{
    ComponentRunLabelArgs, ComponentRunLabelConfig, ComponentRunLabelScratch, ComponentRunLabeler,
    ComponentRunSpan, EidosResult, ThresholdRectCountArgs, ThresholdRectCountConfig,
    ThresholdRectCountScratch, ThresholdRectCounter,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct GridComponentBoxAreaGateArgs<'a> {
    pub active_labels: &'a mut Vec<u8>,
    pub parent: &'a [usize],
    pub x0: &'a [usize],
    pub y0: &'a [usize],
    pub x1: &'a [usize],
    pub y1: &'a [usize],
    pub pixels: &'a [usize],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridComponentBoxAreaGateConfig {
    pub min_box_area: usize,
    pub min_pixels: usize,
    pub min_fill_x1000: usize,
    pub max_aspect_x100: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridComponentBoxAreaGateReport {
    pub active_components: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridComponentBoxAreaGateScratch;

pub struct GridComponentBoxAreaGate {
    config: GridComponentBoxAreaGateConfig,
}

#[derive(Debug)]
pub struct DualGridDirectCellGateArgs<'a> {
    pub gray: &'a [u8],
    pub keep_cells: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_box_area: usize,
    pub min_component_cells: usize,
    pub min_fill_x1000: usize,
    pub max_aspect_x100: usize,
    pub halo_cells: usize,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellGateConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellGateReport {
    pub active_cell_count: usize,
    pub kept_cell_count: usize,
    pub component_count: usize,
    pub kept_component_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellGateScratch {
    pub seed_runs: Vec<ComponentRunSpan>,
    pub row_offsets: Vec<usize>,
    pub label: ComponentRunLabelScratch,
    pub active_labels: Vec<u8>,
    pub halo_cells: Vec<u8>,
    pub active: DualGridDirectCellActiveScratch,
    pub area_gate: GridComponentBoxAreaGateScratch,
}

pub struct DualGridDirectCellGate {
    config: DualGridDirectCellGateConfig,
}

pub type TraceDualGridDirectCellGateArgs<'a> = DualGridDirectCellGateArgs<'a>;
pub type TraceDualGridDirectCellGateConfig = DualGridDirectCellGateConfig;
pub type TraceDualGridDirectCellGateReport = DualGridDirectCellGateReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellGateScratch {
    gate: DualGridDirectCellGateScratch,
}

pub struct TraceDualGridDirectCellGate {
    config: TraceDualGridDirectCellGateConfig,
}

#[derive(Debug)]
pub struct TraceDualGridCellKeepDrainArgs<'a> {
    pub keep_cells: &'a mut Vec<u8>,
}

pub type TraceDualGridCellKeepDrainCleanArgs<'a> = TraceDualGridCellKeepDrainArgs<'a>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCellKeepDrainConfig;

pub type TraceDualGridCellKeepDrainCleanConfig = TraceDualGridCellKeepDrainConfig;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCellKeepDrainReport {
    pub keep_cells: Vec<u8>,
}

pub type TraceDualGridCellKeepDrainCleanReport = TraceDualGridCellKeepDrainReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridCellKeepDrainScratch;

pub type TraceDualGridCellKeepDrainCleanScratch = TraceDualGridCellKeepDrainScratch;

pub struct TraceDualGridCellKeepDrainer {
    config: TraceDualGridCellKeepDrainConfig,
}

pub struct TraceDualGridCellKeepDrainCleaner {
    drainer: TraceDualGridCellKeepDrainer,
}

#[derive(Debug)]
pub struct DualGridDirectCellActiveArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
    pub cell_x: usize,
    pub cell_y: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellActiveConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellActiveReport {
    pub active: bool,
    pub cutoff: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellActiveScratch {
    pub rect_count: ThresholdRectCountScratch,
}

pub struct DualGridDirectCellActiveChecker {
    config: DualGridDirectCellActiveConfig,
}

#[derive(Debug)]
pub struct DualGridDirectCellRowCostArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
    pub cell_y: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellRowCostConfig {
    pub base_weight: usize,
    pub active_weight: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellRowCostReport {
    pub cost: usize,
    pub cell_count: usize,
    pub active_cell_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridDirectCellRowCostScratch {
    pub active: DualGridDirectCellActiveScratch,
}

pub struct DualGridDirectCellRowCostScorer {
    config: DualGridDirectCellRowCostConfig,
}

pub type TraceDualGridDirectCellRowCostArgs<'a> = DualGridDirectCellRowCostArgs<'a>;
pub type TraceDualGridDirectCellRowCostConfig = DualGridDirectCellRowCostConfig;
pub type TraceDualGridDirectCellRowCostReport = DualGridDirectCellRowCostReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellRowCostScratch {
    row_cost: DualGridDirectCellRowCostScratch,
}

pub struct TraceDualGridDirectCellRowCostScorer {
    config: TraceDualGridDirectCellRowCostConfig,
}

pub type TraceDualGridDirectCellRowCostCleanArgs<'a> = TraceDualGridDirectCellRowCostArgs<'a>;
pub type TraceDualGridDirectCellRowCostCleanConfig = TraceDualGridDirectCellRowCostConfig;
pub type TraceDualGridDirectCellRowCostCleanReport = TraceDualGridDirectCellRowCostReport;
pub type TraceDualGridDirectCellRowCostCleanScratch = TraceDualGridDirectCellRowCostScratch;

pub struct TraceDualGridDirectCellRowCostCleaner {
    config: TraceDualGridDirectCellRowCostCleanConfig,
}

#[derive(Debug)]
pub struct TraceDualGridDirectCellAutoBandSplitArgs<'a> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellAutoBandSplitConfig {
    pub base_weight: usize,
    pub active_weight: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellAutoBandSplitReport<const N: usize> {
    pub splits: Option<[usize; N]>,
    pub total_cost: usize,
    pub row_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellAutoBandSplitScratch<const N: usize> {
    pub row_costs: Vec<usize>,
    pub row_cost: TraceDualGridDirectCellRowCostCleanScratch,
    pub split: eidos_geometry::WeightedAlignedBandSplitCleanScratch,
}

pub struct TraceDualGridDirectCellAutoBandSplitCleaner<const N: usize> {
    config: TraceDualGridDirectCellAutoBandSplitConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridDirectCellEqualBandSplitArgs<const N: usize> {
    pub height: usize,
    pub tile_size: usize,
    pub explicit_splits: Option<[usize; N]>,
}

pub type TraceDualGridDirectCellEqualBandSplitCleanArgs<const N: usize> =
    TraceDualGridDirectCellEqualBandSplitArgs<N>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellEqualBandSplitConfig;

pub type TraceDualGridDirectCellEqualBandSplitCleanConfig =
    TraceDualGridDirectCellEqualBandSplitConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridDirectCellEqualBandSplitReport<const N: usize> {
    pub splits: Option<[usize; N]>,
    pub source: TraceDualGridDirectCellBandSplitPlanSource,
}

impl<const N: usize> Default for TraceDualGridDirectCellEqualBandSplitReport<N> {
    fn default() -> Self {
        Self {
            splits: None,
            source: TraceDualGridDirectCellBandSplitPlanSource::None,
        }
    }
}

pub type TraceDualGridDirectCellEqualBandSplitCleanReport<const N: usize> =
    TraceDualGridDirectCellEqualBandSplitReport<N>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellEqualBandSplitScratch {
    equal: eidos_geometry::AlignedEqualBandSplitCleanScratch,
}

pub type TraceDualGridDirectCellEqualBandSplitCleanScratch =
    TraceDualGridDirectCellEqualBandSplitScratch;

pub struct TraceDualGridDirectCellEqualBandSplitter<const N: usize> {
    config: TraceDualGridDirectCellEqualBandSplitConfig,
}

pub struct TraceDualGridDirectCellEqualBandSplitCleaner<const N: usize> {
    splitter: TraceDualGridDirectCellEqualBandSplitter<N>,
}

#[derive(Debug)]
pub struct TraceDualGridDirectCellBandSplitPlanArgs<'a, const N: usize> {
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
    pub explicit_splits: Option<[usize; N]>,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
    pub cell_maxs: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellBandSplitPlanConfig {
    pub auto_split: bool,
    pub equal_fallback: bool,
    pub base_weight: usize,
    pub active_weight: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceDualGridDirectCellBandSplitPlanSource {
    #[default]
    None,
    Auto,
    Explicit,
    Equal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceDualGridDirectCellBandSplitPlanReport<const N: usize> {
    pub splits: Option<[usize; N]>,
    pub source: TraceDualGridDirectCellBandSplitPlanSource,
}

impl<const N: usize> Default for TraceDualGridDirectCellBandSplitPlanReport<N> {
    fn default() -> Self {
        Self {
            splits: None,
            source: TraceDualGridDirectCellBandSplitPlanSource::None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceDualGridDirectCellBandSplitPlanScratch<const N: usize> {
    auto: TraceDualGridDirectCellAutoBandSplitScratch<N>,
    equal: TraceDualGridDirectCellEqualBandSplitScratch,
}

pub struct TraceDualGridDirectCellBandSplitPlanner<const N: usize> {
    config: TraceDualGridDirectCellBandSplitPlanConfig,
}

pub type TraceDualGridDirectCellBandSplitPlanCleanArgs<'a, const N: usize> =
    TraceDualGridDirectCellBandSplitPlanArgs<'a, N>;
pub type TraceDualGridDirectCellBandSplitPlanCleanConfig =
    TraceDualGridDirectCellBandSplitPlanConfig;
pub type TraceDualGridDirectCellBandSplitPlanCleanReport<const N: usize> =
    TraceDualGridDirectCellBandSplitPlanReport<N>;
pub type TraceDualGridDirectCellBandSplitPlanCleanScratch<const N: usize> =
    TraceDualGridDirectCellBandSplitPlanScratch<N>;

pub struct TraceDualGridDirectCellBandSplitPlanCleaner<const N: usize> {
    planner: TraceDualGridDirectCellBandSplitPlanner<N>,
}

impl GridComponentBoxAreaGate {
    pub fn new(config: GridComponentBoxAreaGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> GridComponentBoxAreaGateConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: GridComponentBoxAreaGateArgs<'_>,
        _scratch: &mut GridComponentBoxAreaGateScratch,
    ) -> EidosResult<GridComponentBoxAreaGateReport> {
        let labels = args.pixels.len();
        if args.parent.len() < labels
            || args.x0.len() < labels
            || args.y0.len() < labels
            || args.x1.len() < labels
            || args.y1.len() < labels
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "grid component box area gate arrays are inconsistent",
            });
        }

        args.active_labels.resize(labels, 0);
        args.active_labels.fill(0);

        let mut active_components = 0usize;
        for label in 0..labels {
            if args.parent[label] != label || args.pixels[label] == 0 {
                continue;
            }
            let x0 = args.x0[label]
                .saturating_mul(args.cell_size)
                .min(args.width);
            let y0 = args.y0[label]
                .saturating_mul(args.cell_size)
                .min(args.height);
            let x1 = args.x1[label]
                .saturating_mul(args.cell_size)
                .min(args.width);
            let y1 = args.y1[label]
                .saturating_mul(args.cell_size)
                .min(args.height);
            let box_width = x1.saturating_sub(x0);
            let box_height = y1.saturating_sub(y0);
            let box_area = box_width.saturating_mul(box_height);
            let pixel_area = args.pixels[label]
                .saturating_mul(args.cell_size)
                .saturating_mul(args.cell_size);
            let fill_x1000 = if box_area == 0 {
                0
            } else {
                pixel_area.saturating_mul(1000) / box_area
            };
            let max_side = box_width.max(box_height);
            let min_side = box_width.min(box_height).max(1);
            let aspect_x100 = max_side.saturating_mul(100) / min_side;
            if box_area >= self.config.min_box_area
                && args.pixels[label] >= self.config.min_pixels
                && (self.config.min_fill_x1000 == 0 || fill_x1000 >= self.config.min_fill_x1000)
                && (self.config.max_aspect_x100 == 0 || aspect_x100 <= self.config.max_aspect_x100)
            {
                args.active_labels[label] = 1;
                active_components += 1;
            }
        }

        Ok(GridComponentBoxAreaGateReport { active_components })
    }
}

impl Default for GridComponentBoxAreaGate {
    fn default() -> Self {
        Self::new(GridComponentBoxAreaGateConfig::default())
    }
}

impl DualGridDirectCellGate {
    pub fn new(config: DualGridDirectCellGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridDirectCellGateConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: DualGridDirectCellGateArgs<'_>,
        scratch: &mut DualGridDirectCellGateScratch,
    ) -> EidosResult<DualGridDirectCellGateReport> {
        if args.tile_size == 0 || !args.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct cell gate tile size must be positive and even",
            });
        }
        if args.width == 0 || args.height == 0 {
            args.keep_cells.clear();
            return Ok(DualGridDirectCellGateReport::default());
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct cell gate gray source is smaller than dimensions",
            });
        }

        let shift = args.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        let cell_count = cells_x.saturating_mul(cells_y);
        args.keep_cells.resize(cell_count, 0);
        args.keep_cells.fill(0);
        if cells_x == 0 || cells_y == 0 {
            return Ok(DualGridDirectCellGateReport::default());
        }

        let tw = args.width.div_ceil(args.tile_size);
        let th = args.height.div_ceil(args.tile_size);
        let shifted_tw = (args.width + shift).div_ceil(args.tile_size);
        let shifted_th = (args.height + shift).div_ceil(args.tile_size);
        if args.tile_backgrounds.len() < tw.saturating_mul(th)
            || args.tile_ranges.len() < tw.saturating_mul(th)
            || args.tile_mins.len() < tw.saturating_mul(th)
            || args.shifted_backgrounds.len() < shifted_tw.saturating_mul(shifted_th)
            || args.shifted_ranges.len() < shifted_tw.saturating_mul(shifted_th)
            || args.shifted_mins.len() < shifted_tw.saturating_mul(shifted_th)
            || args.cell_mins.len() < cell_count
            || args.cell_maxs.len() < cell_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct cell gate grid arrays are smaller than dimensions",
            });
        }

        scratch.seed_runs.clear();
        scratch.row_offsets.resize(cells_y + 1, 0);
        let mut active_cell_count = 0usize;
        for cy in 0..cells_y {
            scratch.row_offsets[cy] = scratch.seed_runs.len();
            let cell_row_base = cy * cells_x;
            let mut cx = 0usize;
            while cx < cells_x {
                while cx < cells_x
                    && !dual_grid_direct_cell_active_unchecked(
                        DualGridDirectCellActiveArgs {
                            gray: args.gray,
                            width: args.width,
                            height: args.height,
                            tile_size: args.tile_size,
                            cell_x: cx,
                            cell_y: cy,
                            threshold: args.threshold,
                            min_range: args.min_range,
                            min_dark_pixels: args.min_dark_pixels,
                            min_mixed_cell_range: args.min_mixed_cell_range,
                            tile_backgrounds: args.tile_backgrounds,
                            tile_ranges: args.tile_ranges,
                            tile_mins: args.tile_mins,
                            shifted_backgrounds: args.shifted_backgrounds,
                            shifted_ranges: args.shifted_ranges,
                            shifted_mins: args.shifted_mins,
                            cell_mins: args.cell_mins,
                            cell_maxs: args.cell_maxs,
                        },
                        &mut scratch.active,
                    )
                    .active
                {
                    cx += 1;
                }
                if cx >= cells_x {
                    break;
                }
                let run_start = cx;
                while cx < cells_x
                    && dual_grid_direct_cell_active_unchecked(
                        DualGridDirectCellActiveArgs {
                            gray: args.gray,
                            width: args.width,
                            height: args.height,
                            tile_size: args.tile_size,
                            cell_x: cx,
                            cell_y: cy,
                            threshold: args.threshold,
                            min_range: args.min_range,
                            min_dark_pixels: args.min_dark_pixels,
                            min_mixed_cell_range: args.min_mixed_cell_range,
                            tile_backgrounds: args.tile_backgrounds,
                            tile_ranges: args.tile_ranges,
                            tile_mins: args.tile_mins,
                            shifted_backgrounds: args.shifted_backgrounds,
                            shifted_ranges: args.shifted_ranges,
                            shifted_mins: args.shifted_mins,
                            cell_mins: args.cell_mins,
                            cell_maxs: args.cell_maxs,
                        },
                        &mut scratch.active,
                    )
                    .active
                {
                    args.keep_cells[cell_row_base + cx] = 1;
                    active_cell_count += 1;
                    cx += 1;
                }
                scratch.seed_runs.push(ComponentRunSpan {
                    y: cy as u32,
                    start_x: run_start as u32,
                    end_x: cx as u32,
                    label: 0,
                });
            }
        }
        scratch.row_offsets[cells_y] = scratch.seed_runs.len();

        let label_report = ComponentRunLabeler::new(ComponentRunLabelConfig { merge_gap: 1 })
            .apply(
                ComponentRunLabelArgs {
                    runs: scratch.seed_runs.as_slice(),
                    row_offsets: scratch.row_offsets.as_slice(),
                    width: cells_x,
                    height: cells_y,
                },
                &mut scratch.label,
            )?;

        let area_report = GridComponentBoxAreaGate::new(GridComponentBoxAreaGateConfig {
            min_box_area: args.min_box_area,
            min_pixels: args.min_component_cells,
            min_fill_x1000: args.min_fill_x1000,
            max_aspect_x100: args.max_aspect_x100,
        })
        .apply(
            GridComponentBoxAreaGateArgs {
                active_labels: &mut scratch.active_labels,
                parent: scratch.label.parent.as_slice(),
                x0: scratch.label.x0.as_slice(),
                y0: scratch.label.y0.as_slice(),
                x1: scratch.label.x1.as_slice(),
                y1: scratch.label.y1.as_slice(),
                pixels: &scratch.label.pixels[..label_report.label_count],
                width: args.width,
                height: args.height,
                cell_size: shift,
            },
            &mut scratch.area_gate,
        )?;

        args.keep_cells.fill(0);
        let mut kept_cell_count = 0usize;
        for run in scratch.label.runs.iter().copied() {
            let root =
                crate::component_label_find_readonly(&scratch.label.parent, run.label as usize);
            if scratch.active_labels.get(root).copied().unwrap_or(0) == 0 {
                continue;
            }
            let row_base = (run.y as usize).saturating_mul(cells_x);
            for cx in run.start_x as usize..run.end_x as usize {
                if let Some(cell) = args.keep_cells.get_mut(row_base + cx)
                    && *cell == 0
                {
                    *cell = 1;
                    kept_cell_count += 1;
                }
            }
        }

        if args.halo_cells > 0 && kept_cell_count > 0 {
            scratch.halo_cells.clear();
            scratch.halo_cells.resize(cell_count, 0);
            let halo = args.halo_cells;
            for cy in 0..cells_y {
                let row_base = cy * cells_x;
                for cx in 0..cells_x {
                    if args.keep_cells[row_base + cx] == 0 {
                        continue;
                    }
                    let y0 = cy.saturating_sub(halo);
                    let y1 = cy.saturating_add(halo).saturating_add(1).min(cells_y);
                    let x0 = cx.saturating_sub(halo);
                    let x1 = cx.saturating_add(halo).saturating_add(1).min(cells_x);
                    for hy in y0..y1 {
                        let halo_base = hy * cells_x;
                        for hx in x0..x1 {
                            scratch.halo_cells[halo_base + hx] = 1;
                        }
                    }
                }
            }
            kept_cell_count = scratch
                .halo_cells
                .iter()
                .copied()
                .filter(|cell| *cell != 0)
                .count();
            args.keep_cells.copy_from_slice(&scratch.halo_cells);
        }

        Ok(DualGridDirectCellGateReport {
            active_cell_count,
            kept_cell_count,
            component_count: label_report.label_count,
            kept_component_count: area_report.active_components,
        })
    }
}

impl Default for DualGridDirectCellGate {
    fn default() -> Self {
        Self::new(DualGridDirectCellGateConfig)
    }
}

impl TraceDualGridDirectCellGate {
    pub fn new(config: TraceDualGridDirectCellGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellGateConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceDualGridDirectCellGateArgs<'_>,
        scratch: &mut TraceDualGridDirectCellGateScratch,
    ) -> EidosResult<TraceDualGridDirectCellGateReport> {
        DualGridDirectCellGate::new(self.config).apply(args, &mut scratch.gate)
    }
}

impl Default for TraceDualGridDirectCellGate {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellGateConfig::default())
    }
}

impl TraceDualGridCellKeepDrainer {
    pub fn new(config: TraceDualGridCellKeepDrainConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridCellKeepDrainConfig {
        self.config
    }

    pub fn drain(
        &self,
        args: TraceDualGridCellKeepDrainArgs<'_>,
        _scratch: &mut TraceDualGridCellKeepDrainScratch,
    ) -> TraceDualGridCellKeepDrainReport {
        TraceDualGridCellKeepDrainReport {
            keep_cells: core::mem::take(args.keep_cells),
        }
    }
}

impl Default for TraceDualGridCellKeepDrainer {
    fn default() -> Self {
        Self::new(TraceDualGridCellKeepDrainConfig)
    }
}

impl TraceDualGridCellKeepDrainCleaner {
    pub fn new(config: TraceDualGridCellKeepDrainCleanConfig) -> Self {
        Self {
            drainer: TraceDualGridCellKeepDrainer::new(config),
        }
    }

    pub fn config(&self) -> TraceDualGridCellKeepDrainCleanConfig {
        self.drainer.config()
    }

    pub fn drain(
        &self,
        args: TraceDualGridCellKeepDrainCleanArgs<'_>,
        scratch: &mut TraceDualGridCellKeepDrainCleanScratch,
    ) -> TraceDualGridCellKeepDrainCleanReport {
        self.drainer.drain(args, scratch)
    }
}

impl Default for TraceDualGridCellKeepDrainCleaner {
    fn default() -> Self {
        Self::new(TraceDualGridCellKeepDrainConfig)
    }
}

impl DualGridDirectCellActiveChecker {
    pub fn new(config: DualGridDirectCellActiveConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridDirectCellActiveConfig {
        self.config
    }

    pub fn check(
        &self,
        args: DualGridDirectCellActiveArgs<'_>,
        scratch: &mut DualGridDirectCellActiveScratch,
    ) -> EidosResult<DualGridDirectCellActiveReport> {
        if args.tile_size == 0 || !args.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct cell active tile size must be positive and even",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct cell active gray source is smaller than dimensions",
            });
        }
        let shift = args.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        let tw = args.width.div_ceil(args.tile_size);
        let th = args.height.div_ceil(args.tile_size);
        let shifted_tw = (args.width + shift).div_ceil(args.tile_size);
        let shifted_th = (args.height + shift).div_ceil(args.tile_size);
        let cell_count = cells_x.saturating_mul(cells_y);
        if args.cell_x >= cells_x || args.cell_y >= cells_y {
            return Ok(DualGridDirectCellActiveReport {
                active: false,
                cutoff: None,
            });
        }
        if args.tile_backgrounds.len() < tw.saturating_mul(th)
            || args.tile_ranges.len() < tw.saturating_mul(th)
            || args.tile_mins.len() < tw.saturating_mul(th)
            || args.shifted_backgrounds.len() < shifted_tw.saturating_mul(shifted_th)
            || args.shifted_ranges.len() < shifted_tw.saturating_mul(shifted_th)
            || args.shifted_mins.len() < shifted_tw.saturating_mul(shifted_th)
            || args.cell_mins.len() < cell_count
            || args.cell_maxs.len() < cell_count
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct cell active grid arrays are smaller than dimensions",
            });
        }

        Ok(dual_grid_direct_cell_active_unchecked(args, scratch))
    }
}

impl Default for DualGridDirectCellActiveChecker {
    fn default() -> Self {
        Self::new(DualGridDirectCellActiveConfig)
    }
}

impl DualGridDirectCellRowCostScorer {
    pub fn new(config: DualGridDirectCellRowCostConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridDirectCellRowCostConfig {
        self.config
    }

    pub fn score(
        &self,
        args: DualGridDirectCellRowCostArgs<'_>,
        scratch: &mut DualGridDirectCellRowCostScratch,
    ) -> EidosResult<DualGridDirectCellRowCostReport> {
        if args.tile_size == 0 || !args.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct row cost tile size must be positive and even",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct row cost gray source is smaller than dimensions",
            });
        }

        let shift = args.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let y0 = args.cell_y.saturating_mul(shift);
        if y0 >= args.height {
            return Ok(DualGridDirectCellRowCostReport::default());
        }

        let mut report = DualGridDirectCellRowCostReport {
            cost: cells_x.saturating_mul(self.config.base_weight),
            cell_count: cells_x,
            active_cell_count: 0,
        };
        let checker = DualGridDirectCellActiveChecker::default();
        for cell_x in 0..cells_x {
            let active = checker
                .check(
                    DualGridDirectCellActiveArgs {
                        gray: args.gray,
                        width: args.width,
                        height: args.height,
                        tile_size: args.tile_size,
                        cell_x,
                        cell_y: args.cell_y,
                        threshold: args.threshold,
                        min_range: args.min_range,
                        min_dark_pixels: args.min_dark_pixels,
                        min_mixed_cell_range: args.min_mixed_cell_range,
                        tile_backgrounds: args.tile_backgrounds,
                        tile_ranges: args.tile_ranges,
                        tile_mins: args.tile_mins,
                        shifted_backgrounds: args.shifted_backgrounds,
                        shifted_ranges: args.shifted_ranges,
                        shifted_mins: args.shifted_mins,
                        cell_mins: args.cell_mins,
                        cell_maxs: args.cell_maxs,
                    },
                    &mut scratch.active,
                )?
                .active;
            if active {
                report.active_cell_count = report.active_cell_count.saturating_add(1);
                report.cost = report.cost.saturating_add(self.config.active_weight);
            }
        }

        Ok(report)
    }
}

impl Default for DualGridDirectCellRowCostScorer {
    fn default() -> Self {
        Self::new(DualGridDirectCellRowCostConfig::default())
    }
}

impl TraceDualGridDirectCellRowCostScorer {
    pub fn new(config: TraceDualGridDirectCellRowCostConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellRowCostConfig {
        self.config
    }

    pub fn score(
        &self,
        args: TraceDualGridDirectCellRowCostArgs<'_>,
        scratch: &mut TraceDualGridDirectCellRowCostScratch,
    ) -> EidosResult<TraceDualGridDirectCellRowCostReport> {
        DualGridDirectCellRowCostScorer::new(self.config).score(args, &mut scratch.row_cost)
    }
}

impl Default for TraceDualGridDirectCellRowCostScorer {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellRowCostConfig::default())
    }
}

impl TraceDualGridDirectCellRowCostCleaner {
    pub fn new(config: TraceDualGridDirectCellRowCostCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellRowCostCleanConfig {
        self.config
    }

    pub fn score(
        &self,
        args: TraceDualGridDirectCellRowCostCleanArgs<'_>,
        scratch: &mut TraceDualGridDirectCellRowCostCleanScratch,
    ) -> EidosResult<TraceDualGridDirectCellRowCostCleanReport> {
        TraceDualGridDirectCellRowCostScorer::new(self.config).score(args, scratch)
    }
}

impl Default for TraceDualGridDirectCellRowCostCleaner {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellRowCostCleanConfig::default())
    }
}

impl<const N: usize> TraceDualGridDirectCellAutoBandSplitCleaner<N> {
    pub fn new(config: TraceDualGridDirectCellAutoBandSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellAutoBandSplitConfig {
        self.config
    }

    pub fn split(
        &self,
        args: TraceDualGridDirectCellAutoBandSplitArgs<'_>,
        scratch: &mut TraceDualGridDirectCellAutoBandSplitScratch<N>,
    ) -> EidosResult<TraceDualGridDirectCellAutoBandSplitReport<N>> {
        if args.tile_size == 0 || !args.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct auto split tile size must be positive and even",
            });
        }
        if args.gray.len() < args.width.saturating_mul(args.height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct auto split gray source is smaller than dimensions",
            });
        }

        let shift = args.tile_size / 2;
        let cells_x = args.width.div_ceil(shift);
        let cells_y = args.height.div_ceil(shift);
        if cells_x == 0 || cells_y <= N {
            scratch.row_costs.clear();
            return Ok(TraceDualGridDirectCellAutoBandSplitReport {
                splits: None,
                total_cost: 0,
                row_count: cells_y,
            });
        }

        scratch.row_costs.clear();
        scratch.row_costs.reserve(cells_y);
        let mut total_cost = 0usize;
        let row_scorer =
            TraceDualGridDirectCellRowCostCleaner::new(TraceDualGridDirectCellRowCostCleanConfig {
                base_weight: self.config.base_weight,
                active_weight: self.config.active_weight,
            });
        for cell_y in 0..cells_y {
            let report = row_scorer.score(
                TraceDualGridDirectCellRowCostCleanArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    tile_size: args.tile_size,
                    cell_y,
                    threshold: args.threshold,
                    min_range: args.min_range,
                    min_dark_pixels: args.min_dark_pixels,
                    min_mixed_cell_range: args.min_mixed_cell_range,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                },
                &mut scratch.row_cost,
            )?;
            total_cost = total_cost.saturating_add(report.cost);
            scratch.row_costs.push(report.cost);
        }

        if total_cost == 0 {
            return Ok(TraceDualGridDirectCellAutoBandSplitReport {
                splits: None,
                total_cost,
                row_count: cells_y,
            });
        }

        let splits = eidos_geometry::WeightedAlignedBandSplitCleaner::<N>::new(
            eidos_geometry::WeightedAlignedBandSplitCleanConfig { alignment: shift },
        )
        .split(
            eidos_geometry::WeightedAlignedBandSplitCleanArgs {
                row_costs: &scratch.row_costs,
                length: args.height,
            },
            &mut scratch.split,
        )
        .splits;

        Ok(TraceDualGridDirectCellAutoBandSplitReport {
            splits,
            total_cost,
            row_count: cells_y,
        })
    }
}

impl<const N: usize> Default for TraceDualGridDirectCellAutoBandSplitCleaner<N> {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellAutoBandSplitConfig::default())
    }
}

impl<const N: usize> TraceDualGridDirectCellEqualBandSplitter<N> {
    pub fn new(config: TraceDualGridDirectCellEqualBandSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellEqualBandSplitConfig {
        self.config
    }

    pub fn split(
        &self,
        args: TraceDualGridDirectCellEqualBandSplitArgs<N>,
        scratch: &mut TraceDualGridDirectCellEqualBandSplitScratch,
    ) -> EidosResult<TraceDualGridDirectCellEqualBandSplitReport<N>> {
        if args.tile_size == 0 || !args.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid equal band split tile size must be positive and even",
            });
        }
        if args.height == 0 {
            return Ok(TraceDualGridDirectCellEqualBandSplitReport::default());
        }
        if let Some(splits) = args.explicit_splits {
            return Ok(TraceDualGridDirectCellEqualBandSplitReport {
                splits: Some(splits),
                source: TraceDualGridDirectCellBandSplitPlanSource::Explicit,
            });
        }

        let splits = eidos_geometry::AlignedEqualBandSplitCleaner::<N>::new(
            eidos_geometry::AlignedEqualBandSplitCleanConfig {
                alignment: args.tile_size / 2,
            },
        )
        .split(
            eidos_geometry::AlignedEqualBandSplitCleanArgs {
                length: args.height,
            },
            &mut scratch.equal,
        )
        .splits;
        Ok(TraceDualGridDirectCellEqualBandSplitReport {
            splits,
            source: splits
                .map(|_| TraceDualGridDirectCellBandSplitPlanSource::Equal)
                .unwrap_or(TraceDualGridDirectCellBandSplitPlanSource::None),
        })
    }
}

impl<const N: usize> Default for TraceDualGridDirectCellEqualBandSplitter<N> {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellEqualBandSplitConfig)
    }
}

impl<const N: usize> TraceDualGridDirectCellEqualBandSplitCleaner<N> {
    pub fn new(config: TraceDualGridDirectCellEqualBandSplitCleanConfig) -> Self {
        Self {
            splitter: TraceDualGridDirectCellEqualBandSplitter::new(config),
        }
    }

    pub fn config(&self) -> TraceDualGridDirectCellEqualBandSplitCleanConfig {
        self.splitter.config()
    }

    pub fn split(
        &self,
        args: TraceDualGridDirectCellEqualBandSplitCleanArgs<N>,
        scratch: &mut TraceDualGridDirectCellEqualBandSplitCleanScratch,
    ) -> EidosResult<TraceDualGridDirectCellEqualBandSplitCleanReport<N>> {
        self.splitter.split(args, scratch)
    }
}

impl<const N: usize> Default for TraceDualGridDirectCellEqualBandSplitCleaner<N> {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellEqualBandSplitConfig)
    }
}

impl<const N: usize> TraceDualGridDirectCellBandSplitPlanner<N> {
    pub fn new(config: TraceDualGridDirectCellBandSplitPlanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridDirectCellBandSplitPlanConfig {
        self.config
    }

    pub fn plan(
        &self,
        args: TraceDualGridDirectCellBandSplitPlanArgs<'_, N>,
        scratch: &mut TraceDualGridDirectCellBandSplitPlanScratch<N>,
    ) -> EidosResult<TraceDualGridDirectCellBandSplitPlanReport<N>> {
        if args.tile_size == 0 || !args.tile_size.is_multiple_of(2) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "dual-grid direct split planner tile size must be positive and even",
            });
        }
        if args.width == 0 || args.height == 0 {
            return Ok(TraceDualGridDirectCellBandSplitPlanReport::default());
        }

        if self.config.auto_split {
            let auto_report = TraceDualGridDirectCellAutoBandSplitCleaner::<N>::new(
                TraceDualGridDirectCellAutoBandSplitConfig {
                    base_weight: self.config.base_weight,
                    active_weight: self.config.active_weight,
                },
            )
            .split(
                TraceDualGridDirectCellAutoBandSplitArgs {
                    gray: args.gray,
                    width: args.width,
                    height: args.height,
                    tile_size: args.tile_size,
                    threshold: args.threshold,
                    min_range: args.min_range,
                    min_dark_pixels: args.min_dark_pixels,
                    min_mixed_cell_range: args.min_mixed_cell_range,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                },
                &mut scratch.auto,
            )?;
            if let Some(splits) = auto_report.splits {
                return Ok(TraceDualGridDirectCellBandSplitPlanReport {
                    splits: Some(splits),
                    source: TraceDualGridDirectCellBandSplitPlanSource::Auto,
                });
            }
        }

        if !self.config.equal_fallback {
            return Ok(TraceDualGridDirectCellBandSplitPlanReport::default());
        }

        let equal = TraceDualGridDirectCellEqualBandSplitter::<N>::default().split(
            TraceDualGridDirectCellEqualBandSplitArgs {
                height: args.height,
                tile_size: args.tile_size,
                explicit_splits: args.explicit_splits,
            },
            &mut scratch.equal,
        )?;
        Ok(TraceDualGridDirectCellBandSplitPlanReport {
            splits: equal.splits,
            source: equal.source,
        })
    }
}

impl<const N: usize> Default for TraceDualGridDirectCellBandSplitPlanner<N> {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellBandSplitPlanConfig::default())
    }
}

impl<const N: usize> TraceDualGridDirectCellBandSplitPlanCleaner<N> {
    pub fn new(config: TraceDualGridDirectCellBandSplitPlanCleanConfig) -> Self {
        Self {
            planner: TraceDualGridDirectCellBandSplitPlanner::new(config),
        }
    }

    pub fn config(&self) -> TraceDualGridDirectCellBandSplitPlanCleanConfig {
        self.planner.config()
    }

    pub fn plan(
        &self,
        args: TraceDualGridDirectCellBandSplitPlanCleanArgs<'_, N>,
        scratch: &mut TraceDualGridDirectCellBandSplitPlanCleanScratch<N>,
    ) -> EidosResult<TraceDualGridDirectCellBandSplitPlanCleanReport<N>> {
        self.planner.plan(args, scratch)
    }
}

impl<const N: usize> Default for TraceDualGridDirectCellBandSplitPlanCleaner<N> {
    fn default() -> Self {
        Self::new(TraceDualGridDirectCellBandSplitPlanConfig::default())
    }
}

fn dual_grid_direct_cell_active_unchecked(
    args: DualGridDirectCellActiveArgs<'_>,
    scratch: &mut DualGridDirectCellActiveScratch,
) -> DualGridDirectCellActiveReport {
    let shift = args.tile_size / 2;
    let tw = args.width.div_ceil(args.tile_size);
    let shifted_tw = (args.width + shift).div_ceil(args.tile_size);
    let threshold_u32 = u32::from(args.threshold);
    let y0 = args.cell_y * shift;
    let tya = (y0 / args.tile_size).min(args.height.div_ceil(args.tile_size).saturating_sub(1));
    let tyb = ((y0 + shift) / args.tile_size).min(
        (args.height + shift)
            .div_ceil(args.tile_size)
            .saturating_sub(1),
    );
    let x0 = args.cell_x * shift;
    let txa = (x0 / args.tile_size).min(tw - 1);
    let txb = ((x0 + shift) / args.tile_size).min(shifted_tw - 1);
    let a_index = tya * tw + txa;
    let b_index = tyb * shifted_tw + txb;
    let a_bg = args.tile_backgrounds[a_index];
    let b_bg = args.shifted_backgrounds[b_index];
    if args.tile_ranges[a_index] < args.min_range
        || args.shifted_ranges[b_index] < args.min_range
        || a_bg < threshold_u32
        || b_bg < threshold_u32
    {
        return DualGridDirectCellActiveReport {
            active: false,
            cutoff: None,
        };
    }
    let cutoff = a_bg
        .saturating_sub(threshold_u32)
        .min(b_bg.saturating_sub(threshold_u32))
        .min(255) as u8;
    if args.tile_mins[a_index] > cutoff || args.shifted_mins[b_index] > cutoff {
        return DualGridDirectCellActiveReport {
            active: false,
            cutoff: Some(cutoff),
        };
    }
    let cell_stat_index = args
        .cell_y
        .saturating_mul(args.width.div_ceil(shift))
        .saturating_add(args.cell_x);
    let cell_min = args.cell_mins[cell_stat_index];
    if cell_min > cutoff {
        return DualGridDirectCellActiveReport {
            active: false,
            cutoff: Some(cutoff),
        };
    }
    let cell_max = args.cell_maxs[cell_stat_index];
    if cell_max > cutoff
        && args.min_mixed_cell_range != 0
        && cell_max.saturating_sub(cell_min) < args.min_mixed_cell_range
    {
        return DualGridDirectCellActiveReport {
            active: false,
            cutoff: Some(cutoff),
        };
    }
    let active = args.min_dark_pixels == 0
        || ThresholdRectCounter::new(ThresholdRectCountConfig {
            min_count: Some(args.min_dark_pixels),
        })
        .count(
            ThresholdRectCountArgs {
                gray: args.gray,
                stride: args.width,
                x0,
                x1: (x0 + shift).min(args.width),
                y0: args.cell_y.saturating_mul(shift),
                y1: args
                    .cell_y
                    .saturating_add(1)
                    .saturating_mul(shift)
                    .min(args.height),
                cutoff,
            },
            &mut scratch.rect_count,
        )
        .reached_min_count;
    DualGridDirectCellActiveReport {
        active,
        cutoff: Some(cutoff),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_root_components_by_scaled_box_area() {
        let mut active = vec![9, 9, 9];
        let mut scratch = GridComponentBoxAreaGateScratch;

        let report = GridComponentBoxAreaGate::new(GridComponentBoxAreaGateConfig {
            min_box_area: 128,
            ..GridComponentBoxAreaGateConfig::default()
        })
        .apply(
            GridComponentBoxAreaGateArgs {
                active_labels: &mut active,
                parent: &[0, 0, 2],
                x0: &[0, 1, 3],
                y0: &[0, 0, 1],
                x1: &[1, 2, 5],
                y1: &[1, 1, 3],
                pixels: &[1, 4, 5],
                width: 64,
                height: 64,
                cell_size: 8,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            GridComponentBoxAreaGateReport {
                active_components: 1
            }
        );
        assert_eq!(active, vec![0, 0, 1]);
    }

    #[test]
    fn builds_direct_cell_keep_grid_from_dual_grids() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut keep = Vec::new();
        let mut scratch = DualGridDirectCellGateScratch::default();

        let report = DualGridDirectCellGate::default()
            .apply(
                DualGridDirectCellGateArgs {
                    gray: gray.as_slice(),
                    keep_cells: &mut keep,
                    width,
                    height,
                    tile_size,
                    threshold: 6,
                    min_range: 11,
                    min_box_area: 1,
                    min_component_cells: 0,
                    min_fill_x1000: 0,
                    max_aspect_x100: 0,
                    halo_cells: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    tile_backgrounds: &vec![20; tw * th],
                    tile_ranges: &vec![11; tw * th],
                    tile_mins: &vec![0; tw * th],
                    shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                    shifted_ranges: &vec![11; shifted_tw * shifted_th],
                    shifted_mins: &vec![0; shifted_tw * shifted_th],
                    cell_mins: &vec![0; cells_x * cells_y],
                    cell_maxs: &vec![0; cells_x * cells_y],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridDirectCellGateReport {
                active_cell_count: cells_x * cells_y,
                kept_cell_count: cells_x * cells_y,
                component_count: 2,
                kept_component_count: 1,
            }
        );
        assert_eq!(keep, vec![1; cells_x * cells_y]);
    }

    #[test]
    fn trace_builds_direct_cell_keep_grid_from_dual_grids() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut keep = Vec::new();
        let mut scratch = TraceDualGridDirectCellGateScratch::default();

        let report = TraceDualGridDirectCellGate::default()
            .apply(
                TraceDualGridDirectCellGateArgs {
                    gray: gray.as_slice(),
                    keep_cells: &mut keep,
                    width,
                    height,
                    tile_size,
                    threshold: 6,
                    min_range: 11,
                    min_box_area: 1,
                    min_component_cells: 0,
                    min_fill_x1000: 0,
                    max_aspect_x100: 0,
                    halo_cells: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    tile_backgrounds: &vec![20; tw * th],
                    tile_ranges: &vec![11; tw * th],
                    tile_mins: &vec![0; tw * th],
                    shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                    shifted_ranges: &vec![11; shifted_tw * shifted_th],
                    shifted_mins: &vec![0; shifted_tw * shifted_th],
                    cell_mins: &vec![0; cells_x * cells_y],
                    cell_maxs: &vec![0; cells_x * cells_y],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceDualGridDirectCellGateReport {
                active_cell_count: cells_x * cells_y,
                kept_cell_count: cells_x * cells_y,
                component_count: 2,
                kept_component_count: 1,
            }
        );
        assert_eq!(keep, vec![1; cells_x * cells_y]);
    }

    #[test]
    fn trace_dual_grid_cell_keep_drainer_moves_keep_cells() {
        let mut keep = vec![0, 1, 1, 0];
        let mut scratch = TraceDualGridCellKeepDrainScratch;

        let report = TraceDualGridCellKeepDrainer::default().drain(
            TraceDualGridCellKeepDrainArgs {
                keep_cells: &mut keep,
            },
            &mut scratch,
        );

        assert_eq!(report.keep_cells, [0, 1, 1, 0]);
        assert!(keep.is_empty());
    }

    #[test]
    fn checks_single_direct_cell_activity() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut scratch = DualGridDirectCellActiveScratch::default();

        let report = DualGridDirectCellActiveChecker::default()
            .check(
                DualGridDirectCellActiveArgs {
                    gray: gray.as_slice(),
                    width,
                    height,
                    tile_size,
                    cell_x: 1,
                    cell_y: 0,
                    threshold: 6,
                    min_range: 11,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    tile_backgrounds: &vec![20; tw * th],
                    tile_ranges: &vec![11; tw * th],
                    tile_mins: &vec![0; tw * th],
                    shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                    shifted_ranges: &vec![11; shifted_tw * shifted_th],
                    shifted_mins: &vec![0; shifted_tw * shifted_th],
                    cell_mins: &vec![0; cells_x * cells_y],
                    cell_maxs: &vec![0; cells_x * cells_y],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            DualGridDirectCellActiveReport {
                active: true,
                cutoff: Some(14),
            }
        );
    }

    #[test]
    fn scores_direct_cell_row_cost_from_active_cells() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut scratch = DualGridDirectCellRowCostScratch::default();

        let report = DualGridDirectCellRowCostScorer::new(DualGridDirectCellRowCostConfig {
            base_weight: 2,
            active_weight: 5,
        })
        .score(
            DualGridDirectCellRowCostArgs {
                gray: gray.as_slice(),
                width,
                height,
                tile_size,
                cell_y: 0,
                threshold: 6,
                min_range: 11,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                tile_backgrounds: &vec![20; tw * th],
                tile_ranges: &vec![11; tw * th],
                tile_mins: &vec![0; tw * th],
                shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                shifted_ranges: &vec![11; shifted_tw * shifted_th],
                shifted_mins: &vec![0; shifted_tw * shifted_th],
                cell_mins: &vec![0; cells_x * cells_y],
                cell_maxs: &vec![0; cells_x * cells_y],
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report,
            DualGridDirectCellRowCostReport {
                cost: cells_x * 7,
                cell_count: cells_x,
                active_cell_count: cells_x,
            }
        );
    }

    #[test]
    fn trace_scores_direct_cell_row_cost_from_active_cells() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut scratch = TraceDualGridDirectCellRowCostScratch::default();

        let report =
            TraceDualGridDirectCellRowCostScorer::new(TraceDualGridDirectCellRowCostConfig {
                base_weight: 2,
                active_weight: 5,
            })
            .score(
                TraceDualGridDirectCellRowCostArgs {
                    gray: gray.as_slice(),
                    width,
                    height,
                    tile_size,
                    cell_y: 0,
                    threshold: 6,
                    min_range: 11,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    tile_backgrounds: &vec![20; tw * th],
                    tile_ranges: &vec![11; tw * th],
                    tile_mins: &vec![0; tw * th],
                    shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                    shifted_ranges: &vec![11; shifted_tw * shifted_th],
                    shifted_mins: &vec![0; shifted_tw * shifted_th],
                    cell_mins: &vec![0; cells_x * cells_y],
                    cell_maxs: &vec![0; cells_x * cells_y],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(
            report,
            TraceDualGridDirectCellRowCostReport {
                cost: cells_x * 7,
                cell_count: cells_x,
                active_cell_count: cells_x,
            }
        );
    }

    #[test]
    fn trace_auto_splits_direct_cell_rows_from_active_costs() {
        let width = 8usize;
        let height = 8usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut scratch = TraceDualGridDirectCellAutoBandSplitScratch::<1>::default();

        let report = TraceDualGridDirectCellAutoBandSplitCleaner::<1>::new(
            TraceDualGridDirectCellAutoBandSplitConfig {
                base_weight: 2,
                active_weight: 5,
            },
        )
        .split(
            TraceDualGridDirectCellAutoBandSplitArgs {
                gray: gray.as_slice(),
                width,
                height,
                tile_size,
                threshold: 6,
                min_range: 11,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                tile_backgrounds: &vec![20; tw * th],
                tile_ranges: &vec![11; tw * th],
                tile_mins: &vec![0; tw * th],
                shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                shifted_ranges: &vec![11; shifted_tw * shifted_th],
                shifted_mins: &vec![0; shifted_tw * shifted_th],
                cell_mins: &vec![0; cells_x * cells_y],
                cell_maxs: &vec![0; cells_x * cells_y],
            },
            &mut scratch,
        )
        .unwrap();

        let split = report.splits.expect("active rows should produce split")[0];
        assert_eq!(report.total_cost, cells_y * cells_x * 7);
        assert_eq!(report.row_count, cells_y);
        assert!(split > 0 && split < height);
    }

    #[test]
    fn trace_direct_cell_band_split_planner_uses_explicit_or_equal_splits() {
        let width = 8usize;
        let height = 32usize;
        let tile_size = 8usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let tile_backgrounds = vec![20; tw * th];
        let tile_ranges = vec![11; tw * th];
        let tile_mins = vec![0; tw * th];
        let shifted_backgrounds = vec![20; shifted_tw * shifted_th];
        let shifted_ranges = vec![11; shifted_tw * shifted_th];
        let shifted_mins = vec![0; shifted_tw * shifted_th];
        let cell_mins = vec![0; cells_x * cells_y];
        let cell_maxs = vec![0; cells_x * cells_y];
        let mut scratch = TraceDualGridDirectCellBandSplitPlanScratch::<3>::default();

        let explicit = TraceDualGridDirectCellBandSplitPlanner::<3>::new(
            TraceDualGridDirectCellBandSplitPlanConfig {
                equal_fallback: true,
                ..TraceDualGridDirectCellBandSplitPlanConfig::default()
            },
        )
        .plan(
            TraceDualGridDirectCellBandSplitPlanArgs {
                gray: gray.as_slice(),
                width,
                height,
                tile_size,
                threshold: 6,
                min_range: 11,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                explicit_splits: Some([4, 16, 24]),
                tile_backgrounds: tile_backgrounds.as_slice(),
                tile_ranges: tile_ranges.as_slice(),
                tile_mins: tile_mins.as_slice(),
                shifted_backgrounds: shifted_backgrounds.as_slice(),
                shifted_ranges: shifted_ranges.as_slice(),
                shifted_mins: shifted_mins.as_slice(),
                cell_mins: cell_mins.as_slice(),
                cell_maxs: cell_maxs.as_slice(),
            },
            &mut scratch,
        )
        .unwrap();
        assert_eq!(
            explicit,
            TraceDualGridDirectCellBandSplitPlanReport {
                splits: Some([4, 16, 24]),
                source: TraceDualGridDirectCellBandSplitPlanSource::Explicit,
            }
        );

        let equal = TraceDualGridDirectCellBandSplitPlanner::<3>::new(
            TraceDualGridDirectCellBandSplitPlanConfig {
                equal_fallback: true,
                ..TraceDualGridDirectCellBandSplitPlanConfig::default()
            },
        )
        .plan(
            TraceDualGridDirectCellBandSplitPlanArgs {
                gray: gray.as_slice(),
                width,
                height,
                tile_size,
                threshold: 6,
                min_range: 11,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
                explicit_splits: None,
                tile_backgrounds: tile_backgrounds.as_slice(),
                tile_ranges: tile_ranges.as_slice(),
                tile_mins: tile_mins.as_slice(),
                shifted_backgrounds: shifted_backgrounds.as_slice(),
                shifted_ranges: shifted_ranges.as_slice(),
                shifted_mins: shifted_mins.as_slice(),
                cell_mins: cell_mins.as_slice(),
                cell_maxs: cell_maxs.as_slice(),
            },
            &mut scratch,
        )
        .unwrap();
        assert_eq!(
            equal.source,
            TraceDualGridDirectCellBandSplitPlanSource::Equal
        );
        assert_eq!(equal.splits, Some([8, 16, 24]));
    }

    #[test]
    fn trace_direct_cell_equal_band_split_uses_explicit_or_equal_splits() {
        let mut scratch = TraceDualGridDirectCellEqualBandSplitScratch::default();

        let explicit = TraceDualGridDirectCellEqualBandSplitter::<3>::default()
            .split(
                TraceDualGridDirectCellEqualBandSplitArgs {
                    height: 32,
                    tile_size: 8,
                    explicit_splits: Some([4, 16, 24]),
                },
                &mut scratch,
            )
            .unwrap();
        assert_eq!(
            explicit,
            TraceDualGridDirectCellEqualBandSplitReport {
                splits: Some([4, 16, 24]),
                source: TraceDualGridDirectCellBandSplitPlanSource::Explicit,
            }
        );

        let equal = TraceDualGridDirectCellEqualBandSplitter::<3>::default()
            .split(
                TraceDualGridDirectCellEqualBandSplitArgs {
                    height: 32,
                    tile_size: 8,
                    explicit_splits: None,
                },
                &mut scratch,
            )
            .unwrap();
        assert_eq!(
            equal,
            TraceDualGridDirectCellEqualBandSplitReport {
                splits: Some([8, 16, 24]),
                source: TraceDualGridDirectCellBandSplitPlanSource::Equal,
            }
        );
    }

    #[test]
    fn direct_cell_gate_prunes_small_component_box() {
        let width = 8usize;
        let height = 4usize;
        let tile_size = 4usize;
        let shift = tile_size / 2;
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let tw = width.div_ceil(tile_size);
        let th = height.div_ceil(tile_size);
        let shifted_tw = (width + shift).div_ceil(tile_size);
        let shifted_th = (height + shift).div_ceil(tile_size);
        let gray = vec![0; width * height];
        let mut keep = Vec::new();
        let mut scratch = DualGridDirectCellGateScratch::default();

        let report = DualGridDirectCellGate::default()
            .apply(
                DualGridDirectCellGateArgs {
                    gray: gray.as_slice(),
                    keep_cells: &mut keep,
                    width,
                    height,
                    tile_size,
                    threshold: 6,
                    min_range: 11,
                    min_box_area: width * height + 1,
                    min_component_cells: 0,
                    min_fill_x1000: 0,
                    max_aspect_x100: 0,
                    halo_cells: 0,
                    min_dark_pixels: 0,
                    min_mixed_cell_range: 0,
                    tile_backgrounds: &vec![20; tw * th],
                    tile_ranges: &vec![11; tw * th],
                    tile_mins: &vec![0; tw * th],
                    shifted_backgrounds: &vec![20; shifted_tw * shifted_th],
                    shifted_ranges: &vec![11; shifted_tw * shifted_th],
                    shifted_mins: &vec![0; shifted_tw * shifted_th],
                    cell_mins: &vec![0; cells_x * cells_y],
                    cell_maxs: &vec![0; cells_x * cells_y],
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.active_cell_count, cells_x * cells_y);
        assert_eq!(report.kept_cell_count, 0);
        assert_eq!(report.component_count, 2);
        assert_eq!(report.kept_component_count, 0);
        assert_eq!(keep, vec![0; cells_x * cells_y]);
    }
}
