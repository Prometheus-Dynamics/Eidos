use crate::{
    BinaryRun, CellStatsTileGridBuildArgs, CellStatsTileGridBuildConfig,
    CellStatsTileGridBuildScratch, CellStatsTileGridBuilder, ComponentRowRunOnlineAppendArgs,
    ComponentRowRunOnlineAppendConfig, ComponentRowRunOnlineAppendScratch,
    ComponentRowRunOnlineAppender, ComponentRowRunRecord, ComponentRunRecord, EidosResult,
    ImageCellGridStatsBuildArgs, ImageCellGridStatsBuildConfig, ImageCellGridStatsBuildScratch,
    ImageCellGridStatsBuilder, ImageTileGridStatsBuildArgs, ImageTileGridStatsBuildConfig,
    ImageTileGridStatsBuildScratch, ImageTileGridStatsBuilder, RunImage, ThresholdRectCountArgs,
    ThresholdRectCountConfig, ThresholdRectCountScratch, ThresholdRectCounter,
    component_label_find_compress,
};
use eidos_core::EidosError;
use eidos_geometry::HalfOpenBoxU;
use std::{cmp::min, time::Instant};

const DEFAULT_MASK_TILE: usize = 32;
const DEFAULT_COUNT_TILE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridMaskConfig {
    pub mask_tile: usize,
    pub count_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub background_radius: usize,
}

impl Default for FastCellGridMaskConfig {
    fn default() -> Self {
        Self {
            mask_tile: DEFAULT_MASK_TILE,
            count_tile: DEFAULT_COUNT_TILE,
            threshold: 6,
            min_range: 12,
            background_radius: 1,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FastCellGridMaskArgs<'a> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskReport {
    pub mask_pixels: usize,
    pub tile_cols: usize,
    pub tile_rows: usize,
    pub shifted_tile_cols: usize,
    pub shifted_tile_rows: usize,
    pub count_cols: usize,
    pub count_rows: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskScratch {
    pub tile_means: Vec<u32>,
    pub tile_backgrounds: Vec<u32>,
    pub tile_ranges: Vec<u8>,
    pub tile_mins: Vec<u8>,
    pub shifted_means: Vec<u32>,
    pub shifted_backgrounds: Vec<u32>,
    pub shifted_ranges: Vec<u8>,
    pub shifted_mins: Vec<u8>,
    pub count_grid: Vec<u8>,
    pub runs: RunImage,
    cell_active: Vec<u8>,
    cell_cutoffs: Vec<u8>,
    active_cell_indices: Vec<usize>,
}

pub trait BinaryRunEntry: Copy {
    fn from_binary_run(run: BinaryRun) -> Self;
}

impl BinaryRunEntry for BinaryRun {
    fn from_binary_run(run: BinaryRun) -> Self {
        run
    }
}

pub struct FastCellGridMaskBuilder {
    config: FastCellGridMaskConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualGridTileStatsBuildConfig {
    pub tile_size: usize,
    pub cell_size: usize,
    pub smooth_radius: usize,
}

impl Default for DualGridTileStatsBuildConfig {
    fn default() -> Self {
        Self {
            tile_size: DEFAULT_MASK_TILE,
            cell_size: 16,
            smooth_radius: 1,
        }
    }
}

#[derive(Debug)]
pub struct DualGridTileStatsImageBuildArgs<'a> {
    pub src: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub means: &'a mut Vec<u32>,
    pub backgrounds: &'a mut Vec<u32>,
    pub ranges: &'a mut Vec<u8>,
    pub mins: &'a mut Vec<u8>,
}

#[derive(Debug)]
pub struct DualGridTileStatsImagePairBuildArgs<'a> {
    pub src: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub regular_means: &'a mut Vec<u32>,
    pub regular_backgrounds: &'a mut Vec<u32>,
    pub regular_ranges: &'a mut Vec<u8>,
    pub regular_mins: &'a mut Vec<u8>,
    pub shifted_means: &'a mut Vec<u32>,
    pub shifted_backgrounds: &'a mut Vec<u32>,
    pub shifted_ranges: &'a mut Vec<u8>,
    pub shifted_mins: &'a mut Vec<u8>,
}

#[derive(Debug)]
pub struct DualGridTileStatsCellBuildArgs<'a> {
    pub src: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_sums: &'a mut Vec<u32>,
    pub cell_mins: &'a mut Vec<u8>,
    pub cell_maxs: &'a mut Vec<u8>,
    pub regular_means: &'a mut Vec<u32>,
    pub regular_backgrounds: &'a mut Vec<u32>,
    pub regular_ranges: &'a mut Vec<u8>,
    pub regular_mins: &'a mut Vec<u8>,
    pub shifted_means: &'a mut Vec<u32>,
    pub shifted_backgrounds: &'a mut Vec<u32>,
    pub shifted_ranges: &'a mut Vec<u8>,
    pub shifted_mins: &'a mut Vec<u8>,
    pub build_shifted: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DualGridTileStatsBuildReport {
    pub regular_tiles: usize,
    pub shifted_tiles: usize,
    pub cells: usize,
    pub cell_stats_us: u64,
    pub regular_grid_us: u64,
    pub shifted_grid_us: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DualGridTileStatsBuildScratch {
    pub image_regular: ImageTileGridStatsBuildScratch,
    pub image_shifted: ImageTileGridStatsBuildScratch,
    pub image_cells: ImageCellGridStatsBuildScratch,
    pub cell_regular: CellStatsTileGridBuildScratch,
    pub cell_shifted: CellStatsTileGridBuildScratch,
}

pub struct DualGridTileStatsBuilder {
    config: DualGridTileStatsBuildConfig,
}

pub type DualGridTileStatsBuildCleanConfig = DualGridTileStatsBuildConfig;
pub type DualGridTileStatsImageBuildCleanArgs<'a> = DualGridTileStatsImageBuildArgs<'a>;
pub type DualGridTileStatsImagePairBuildCleanArgs<'a> = DualGridTileStatsImagePairBuildArgs<'a>;
pub type DualGridTileStatsCellBuildCleanArgs<'a> = DualGridTileStatsCellBuildArgs<'a>;
pub type DualGridTileStatsBuildCleanReport = DualGridTileStatsBuildReport;
pub type DualGridTileStatsBuildCleanScratch = DualGridTileStatsBuildScratch;

pub struct DualGridTileStatsBuildCleaner {
    builder: DualGridTileStatsBuilder,
}

#[derive(Debug)]
pub struct FastCellGridMaskPublishArgs<'a, R> {
    pub source: &'a FastCellGridMaskScratch,
    pub tile_means: &'a mut Vec<u32>,
    pub tile_backgrounds: &'a mut Vec<u32>,
    pub tile_ranges: &'a mut Vec<u8>,
    pub tile_mins: &'a mut Vec<u8>,
    pub shifted_backgrounds: &'a mut Vec<u32>,
    pub shifted_ranges: &'a mut Vec<u8>,
    pub shifted_mins: &'a mut Vec<u8>,
    pub count_grid: &'a mut Vec<u8>,
    pub binary_runs: Option<&'a mut Vec<R>>,
    pub row_offsets: Option<&'a mut Vec<usize>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskPublishConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskPublishReport {
    pub run_count: usize,
    pub row_offset_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskPublishScratch;

pub struct FastCellGridMaskPublisher {
    config: FastCellGridMaskPublishConfig,
}

#[derive(Debug)]
pub struct FastCellGridMaskBuildPublishArgs<'a, R> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_means: &'a mut Vec<u32>,
    pub tile_backgrounds: &'a mut Vec<u32>,
    pub tile_ranges: &'a mut Vec<u8>,
    pub tile_mins: &'a mut Vec<u8>,
    pub shifted_backgrounds: &'a mut Vec<u32>,
    pub shifted_ranges: &'a mut Vec<u8>,
    pub shifted_mins: &'a mut Vec<u8>,
    pub count_grid: &'a mut Vec<u8>,
    pub binary_runs: Option<&'a mut Vec<R>>,
    pub row_offsets: Option<&'a mut Vec<usize>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskBuildPublishReport {
    pub mask_pixels: usize,
    pub tile_cols: usize,
    pub tile_rows: usize,
    pub shifted_tile_cols: usize,
    pub shifted_tile_rows: usize,
    pub count_cols: usize,
    pub count_rows: usize,
    pub run_count: usize,
    pub row_offset_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridMaskBuildPublishScratch {
    pub mask: FastCellGridMaskScratch,
    publish: FastCellGridMaskPublishScratch,
}

pub struct FastCellGridMaskBuildPublisher {
    config: FastCellGridMaskConfig,
}

pub type TraceFastCellGridMaskBuildPublishArgs<'a, R> = FastCellGridMaskBuildPublishArgs<'a, R>;
pub type TraceFastCellGridMaskBuildPublishConfig = FastCellGridMaskConfig;
pub type TraceFastCellGridMaskBuildPublishReport = FastCellGridMaskBuildPublishReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridMaskBuildPublishScratch {
    build_publish: FastCellGridMaskBuildPublishScratch,
}

pub struct TraceFastCellGridMaskBuildPublisher {
    config: TraceFastCellGridMaskBuildPublishConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridRoiConfig {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_mixed_cell_range: u8,
    pub min_cells: usize,
    pub pad: usize,
}

impl Default for FastCellGridRoiConfig {
    fn default() -> Self {
        Self {
            mask_tile: DEFAULT_MASK_TILE,
            threshold: 5,
            min_range: 10,
            min_mixed_cell_range: 0,
            min_cells: 1,
            pad: 16,
        }
    }
}

#[derive(Debug)]
pub struct FastCellGridRoiArgs<'a> {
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridRoiReport {
    pub active_cells: usize,
    pub components: usize,
    pub rois: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridRoiScratch {
    active: Vec<u8>,
    seen: Vec<u8>,
    stack: Vec<usize>,
}

pub struct FastCellGridRoiBuilder {
    config: FastCellGridRoiConfig,
}

pub type FastCellGridRoiCleanArgs<'a> = FastCellGridRoiArgs<'a>;
pub type FastCellGridRoiCleanConfig = FastCellGridRoiConfig;
pub type FastCellGridRoiCleanReport = FastCellGridRoiReport;
pub type FastCellGridRoiCleanScratch = FastCellGridRoiScratch;

pub struct FastCellGridRoiCleaner {
    builder: FastCellGridRoiBuilder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridComponentRoiConfig {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_bbox_area: usize,
    pub bridge_gap_cells: usize,
}

impl Default for FastCellGridComponentRoiConfig {
    fn default() -> Self {
        Self {
            mask_tile: DEFAULT_MASK_TILE,
            threshold: 5,
            min_range: 10,
            min_dark_pixels: 0,
            min_bbox_area: 0,
            bridge_gap_cells: 1,
        }
    }
}

#[derive(Debug)]
pub struct FastCellGridComponentRoiArgs<'a> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cell_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridComponentRoiReport {
    pub active_cells: usize,
    pub components: usize,
    pub rois: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridComponentRoiScratch {
    active: Vec<u8>,
    prev_runs: Vec<FastCellGridComponentRun>,
    curr_runs: Vec<FastCellGridComponentRun>,
    parent: Vec<usize>,
    x0: Vec<usize>,
    y0: Vec<usize>,
    x1: Vec<usize>,
    y1: Vec<usize>,
    cells: Vec<usize>,
}

pub struct FastCellGridComponentRoiBuilder {
    config: FastCellGridComponentRoiConfig,
}

pub type TraceFastCellGridComponentRoiArgs<'a> = FastCellGridComponentRoiArgs<'a>;
pub type TraceFastCellGridComponentRoiConfig = FastCellGridComponentRoiConfig;
pub type TraceFastCellGridComponentRoiReport = FastCellGridComponentRoiReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridComponentRoiScratch {
    component_roi: FastCellGridComponentRoiScratch,
}

pub struct TraceFastCellGridComponentRoiBuilder {
    component_roi: FastCellGridComponentRoiBuilder,
}

pub type TraceFastCellGridComponentRoiCleanArgs<'a> = TraceFastCellGridComponentRoiArgs<'a>;
pub type TraceFastCellGridComponentRoiCleanConfig = TraceFastCellGridComponentRoiConfig;
pub type TraceFastCellGridComponentRoiCleanReport = TraceFastCellGridComponentRoiReport;
pub type TraceFastCellGridComponentRoiCleanScratch = TraceFastCellGridComponentRoiScratch;

pub struct TraceFastCellGridComponentRoiCleaner {
    builder: TraceFastCellGridComponentRoiBuilder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridExactRunConfig {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_mixed_cell_range: u8,
    pub min_dark_pixels: usize,
    pub run_merge_gap: usize,
}

impl Default for FastCellGridExactRunConfig {
    fn default() -> Self {
        Self {
            mask_tile: DEFAULT_MASK_TILE,
            threshold: 5,
            min_range: 10,
            min_mixed_cell_range: 0,
            min_dark_pixels: 0,
            run_merge_gap: 0,
        }
    }
}

#[derive(Debug)]
pub struct FastCellGridExactRunArgs<'a> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub roi: HalfOpenBoxU,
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
pub struct FastCellGridExactRunReport {
    pub active_cells: usize,
    pub runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridExactRunScratch {
    active: Vec<u8>,
    cutoffs: Vec<u8>,
    active_indices: Vec<usize>,
}

pub struct FastCellGridExactRunBuilder {
    config: FastCellGridExactRunConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridActiveCellRunConfig {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
}

impl Default for FastCellGridActiveCellRunConfig {
    fn default() -> Self {
        Self {
            mask_tile: DEFAULT_MASK_TILE,
            threshold: 5,
            min_range: 10,
            min_dark_pixels: 1,
        }
    }
}

#[derive(Debug)]
pub struct FastCellGridActiveCellRunArgs<'a> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridActiveCellRunReport {
    pub active_cells: usize,
    pub runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridActiveCellRunScratch;

pub struct FastCellGridActiveCellRunBuilder {
    config: FastCellGridActiveCellRunConfig,
}

pub type TraceFastCellGridActiveCellRunArgs<'a> = FastCellGridActiveCellRunArgs<'a>;
pub type TraceFastCellGridActiveCellRunConfig = FastCellGridActiveCellRunConfig;
pub type TraceFastCellGridActiveCellRunReport = FastCellGridActiveCellRunReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridActiveCellRunScratch {
    active_run: FastCellGridActiveCellRunScratch,
}

pub struct TraceFastCellGridActiveCellRunBuilder {
    active_run: FastCellGridActiveCellRunBuilder,
}

pub type TraceFastCellGridActiveCellRunCleanArgs<'a> = TraceFastCellGridActiveCellRunArgs<'a>;
pub type TraceFastCellGridActiveCellRunCleanConfig = TraceFastCellGridActiveCellRunConfig;
pub type TraceFastCellGridActiveCellRunCleanReport = TraceFastCellGridActiveCellRunReport;
pub type TraceFastCellGridActiveCellRunCleanScratch = TraceFastCellGridActiveCellRunScratch;

pub struct TraceFastCellGridActiveCellRunCleaner {
    builder: TraceFastCellGridActiveCellRunBuilder,
}

#[derive(Debug)]
pub struct FastCellGridActiveCellComponentArgs<'a> {
    pub cell_runs: &'a [BinaryRun],
    pub cells_x: usize,
    pub cells_y: usize,
    pub cell_area: usize,
    pub parent: &'a mut Vec<usize>,
    pub previous_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub current_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub component_runs: &'a mut Vec<ComponentRunRecord>,
    pub x0: &'a mut Vec<usize>,
    pub y0: &'a mut Vec<usize>,
    pub x1: &'a mut Vec<usize>,
    pub y1: &'a mut Vec<usize>,
    pub pixels: &'a mut Vec<usize>,
    pub touched_roots: &'a mut Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridActiveCellComponentConfig {
    pub merge_gap: usize,
    pub touching_merges: bool,
}

impl Default for FastCellGridActiveCellComponentConfig {
    fn default() -> Self {
        Self {
            merge_gap: 1,
            touching_merges: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridActiveCellComponentReport {
    pub input_run_count: usize,
    pub component_run_count: usize,
    pub label_count: usize,
    pub touched_root_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridActiveCellComponentScratch {
    row_append: ComponentRowRunOnlineAppendScratch,
    seen_roots: Vec<u8>,
}

pub struct FastCellGridActiveCellComponentBuilder {
    config: FastCellGridActiveCellComponentConfig,
}

pub type FastCellGridActiveCellComponentCleanArgs<'a> = FastCellGridActiveCellComponentArgs<'a>;
pub type FastCellGridActiveCellComponentCleanConfig = FastCellGridActiveCellComponentConfig;
pub type FastCellGridActiveCellComponentCleanReport = FastCellGridActiveCellComponentReport;
pub type FastCellGridActiveCellComponentCleanScratch = FastCellGridActiveCellComponentScratch;

pub struct FastCellGridActiveCellComponentCleaner {
    builder: FastCellGridActiveCellComponentBuilder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridSelectedCellExactRunConfig {
    pub mask_tile: usize,
    pub threshold: u8,
    pub min_range: u8,
}

impl Default for FastCellGridSelectedCellExactRunConfig {
    fn default() -> Self {
        Self {
            mask_tile: DEFAULT_MASK_TILE,
            threshold: 5,
            min_range: 10,
        }
    }
}

#[derive(Debug)]
pub struct FastCellGridSelectedCellExactRunArgs<'a> {
    pub luma: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_runs: &'a [BinaryRun],
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridSelectedCellExactRunReport {
    pub cells: usize,
    pub runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridSelectedCellExactRunScratch {
    row_cells: Vec<FastCellGridSelectedCell>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FastCellGridSelectedCell {
    x0: u16,
    x1: u16,
    cutoff: u8,
}

pub struct FastCellGridSelectedCellExactRunBuilder {
    config: FastCellGridSelectedCellExactRunConfig,
}

pub type TraceFastCellGridSelectedCellExactRunArgs<'a> = FastCellGridSelectedCellExactRunArgs<'a>;
pub type TraceFastCellGridSelectedCellExactRunConfig = FastCellGridSelectedCellExactRunConfig;
pub type TraceFastCellGridSelectedCellExactRunReport = FastCellGridSelectedCellExactRunReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridSelectedCellExactRunScratch {
    selected_exact_run: FastCellGridSelectedCellExactRunScratch,
}

pub struct TraceFastCellGridSelectedCellExactRunBuilder {
    selected_exact_run: FastCellGridSelectedCellExactRunBuilder,
}

pub type TraceFastCellGridSelectedCellExactRunCleanArgs<'a> =
    TraceFastCellGridSelectedCellExactRunArgs<'a>;
pub type TraceFastCellGridSelectedCellExactRunCleanConfig =
    TraceFastCellGridSelectedCellExactRunConfig;
pub type TraceFastCellGridSelectedCellExactRunCleanReport =
    TraceFastCellGridSelectedCellExactRunReport;
pub type TraceFastCellGridSelectedCellExactRunCleanScratch =
    TraceFastCellGridSelectedCellExactRunScratch;

pub struct TraceFastCellGridSelectedCellExactRunCleaner {
    builder: TraceFastCellGridSelectedCellExactRunBuilder,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FastCellGridComponentRun {
    x0: usize,
    x1: usize,
    label: usize,
}

impl DualGridTileStatsBuilder {
    pub fn new(config: DualGridTileStatsBuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DualGridTileStatsBuildConfig {
        self.config
    }

    pub fn build_regular_from_image(
        &self,
        args: DualGridTileStatsImageBuildArgs<'_>,
        scratch: &mut DualGridTileStatsBuildScratch,
    ) -> EidosResult<DualGridTileStatsBuildReport> {
        let regular_start = Instant::now();
        let report = ImageTileGridStatsBuilder::new(ImageTileGridStatsBuildConfig {
            tile_size: self.config.tile_size,
            x_shift: 0,
            y_shift: 0,
            smooth_radius: self.config.smooth_radius,
        })
        .build(
            ImageTileGridStatsBuildArgs {
                src: args.src,
                width: args.width,
                height: args.height,
                means: args.means,
                backgrounds: args.backgrounds,
                ranges: args.ranges,
                mins: args.mins,
            },
            &mut scratch.image_regular,
        )?;
        Ok(DualGridTileStatsBuildReport {
            regular_tiles: report.tiles,
            shifted_tiles: 0,
            cells: 0,
            cell_stats_us: 0,
            regular_grid_us: elapsed_us_u64(regular_start),
            shifted_grid_us: 0,
        })
    }

    pub fn build_shifted_from_image(
        &self,
        args: DualGridTileStatsImageBuildArgs<'_>,
        scratch: &mut DualGridTileStatsBuildScratch,
    ) -> EidosResult<DualGridTileStatsBuildReport> {
        let shift = self.config.tile_size / 2;
        let shifted_start = Instant::now();
        let report = ImageTileGridStatsBuilder::new(ImageTileGridStatsBuildConfig {
            tile_size: self.config.tile_size,
            x_shift: shift,
            y_shift: shift,
            smooth_radius: self.config.smooth_radius,
        })
        .build(
            ImageTileGridStatsBuildArgs {
                src: args.src,
                width: args.width,
                height: args.height,
                means: args.means,
                backgrounds: args.backgrounds,
                ranges: args.ranges,
                mins: args.mins,
            },
            &mut scratch.image_shifted,
        )?;
        Ok(DualGridTileStatsBuildReport {
            regular_tiles: 0,
            shifted_tiles: report.tiles,
            cells: 0,
            cell_stats_us: 0,
            regular_grid_us: 0,
            shifted_grid_us: elapsed_us_u64(shifted_start),
        })
    }

    pub fn build_pair_from_image(
        &self,
        args: DualGridTileStatsImagePairBuildArgs<'_>,
        scratch: &mut DualGridTileStatsBuildScratch,
    ) -> EidosResult<DualGridTileStatsBuildReport> {
        let regular_report = self.build_regular_from_image(
            DualGridTileStatsImageBuildArgs {
                src: args.src,
                width: args.width,
                height: args.height,
                means: args.regular_means,
                backgrounds: args.regular_backgrounds,
                ranges: args.regular_ranges,
                mins: args.regular_mins,
            },
            scratch,
        )?;
        let shifted_report = self.build_shifted_from_image(
            DualGridTileStatsImageBuildArgs {
                src: args.src,
                width: args.width,
                height: args.height,
                means: args.shifted_means,
                backgrounds: args.shifted_backgrounds,
                ranges: args.shifted_ranges,
                mins: args.shifted_mins,
            },
            scratch,
        )?;
        Ok(DualGridTileStatsBuildReport {
            regular_tiles: regular_report.regular_tiles,
            shifted_tiles: shifted_report.shifted_tiles,
            cells: 0,
            cell_stats_us: 0,
            regular_grid_us: regular_report.regular_grid_us,
            shifted_grid_us: shifted_report.shifted_grid_us,
        })
    }

    pub fn build_from_cell_stats(
        &self,
        args: DualGridTileStatsCellBuildArgs<'_>,
        scratch: &mut DualGridTileStatsBuildScratch,
    ) -> EidosResult<DualGridTileStatsBuildReport> {
        let cell_start = Instant::now();
        let cell_report = ImageCellGridStatsBuilder::new(ImageCellGridStatsBuildConfig {
            cell_size: self.config.cell_size,
        })
        .build(
            ImageCellGridStatsBuildArgs {
                src: args.src,
                width: args.width,
                height: args.height,
                sums: args.cell_sums,
                mins: args.cell_mins,
                maxs: args.cell_maxs,
            },
            &mut scratch.image_cells,
        )?;
        let cell_stats_us = elapsed_us_u64(cell_start);

        let regular_start = Instant::now();
        let regular_tiles = self.build_from_cells(
            CellTileStatsBuildArgs {
                cell_sums: args.cell_sums,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                width: args.width,
                height: args.height,
                means: args.regular_means,
                backgrounds: args.regular_backgrounds,
                ranges: args.regular_ranges,
                mins: args.regular_mins,
                x_shift: 0,
                y_shift: 0,
            },
            &mut scratch.cell_regular,
        )?;
        let regular_grid_us = elapsed_us_u64(regular_start);
        let shifted_tiles = if args.build_shifted {
            let shift = self.config.tile_size / 2;
            let shifted_start = Instant::now();
            let shifted_tiles = self.build_from_cells(
                CellTileStatsBuildArgs {
                    cell_sums: args.cell_sums,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    width: args.width,
                    height: args.height,
                    means: args.shifted_means,
                    backgrounds: args.shifted_backgrounds,
                    ranges: args.shifted_ranges,
                    mins: args.shifted_mins,
                    x_shift: shift,
                    y_shift: shift,
                },
                &mut scratch.cell_shifted,
            )?;
            (shifted_tiles, elapsed_us_u64(shifted_start))
        } else {
            (0, 0)
        };

        Ok(DualGridTileStatsBuildReport {
            regular_tiles,
            shifted_tiles: shifted_tiles.0,
            cells: cell_report.cells,
            cell_stats_us,
            regular_grid_us,
            shifted_grid_us: shifted_tiles.1,
        })
    }

    fn build_from_cells(
        &self,
        args: CellTileStatsBuildArgs<'_>,
        scratch: &mut CellStatsTileGridBuildScratch,
    ) -> EidosResult<usize> {
        let cell_cols = args.width.div_ceil(self.config.cell_size);
        let report = CellStatsTileGridBuilder::new(CellStatsTileGridBuildConfig {
            tile_size: self.config.tile_size,
            cell_size: self.config.cell_size,
            x_shift: args.x_shift,
            y_shift: args.y_shift,
            smooth_radius: self.config.smooth_radius,
        })
        .build(
            CellStatsTileGridBuildArgs {
                cell_sums: args.cell_sums,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                cell_cols,
                width: args.width,
                height: args.height,
                means: args.means,
                backgrounds: args.backgrounds,
                ranges: args.ranges,
                mins: args.mins,
            },
            scratch,
        )?;
        Ok(report.tiles)
    }
}

fn elapsed_us_u64(start: Instant) -> u64 {
    start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64
}

impl Default for DualGridTileStatsBuilder {
    fn default() -> Self {
        Self::new(DualGridTileStatsBuildConfig::default())
    }
}

impl DualGridTileStatsBuildCleaner {
    pub fn new(config: DualGridTileStatsBuildCleanConfig) -> Self {
        Self {
            builder: DualGridTileStatsBuilder::new(config),
        }
    }

    pub fn config(&self) -> DualGridTileStatsBuildCleanConfig {
        self.builder.config()
    }

    pub fn build_regular_from_image(
        &self,
        args: DualGridTileStatsImageBuildCleanArgs<'_>,
        scratch: &mut DualGridTileStatsBuildCleanScratch,
    ) -> EidosResult<DualGridTileStatsBuildCleanReport> {
        self.builder.build_regular_from_image(args, scratch)
    }

    pub fn build_shifted_from_image(
        &self,
        args: DualGridTileStatsImageBuildCleanArgs<'_>,
        scratch: &mut DualGridTileStatsBuildCleanScratch,
    ) -> EidosResult<DualGridTileStatsBuildCleanReport> {
        self.builder.build_shifted_from_image(args, scratch)
    }

    pub fn build_pair_from_image(
        &self,
        args: DualGridTileStatsImagePairBuildCleanArgs<'_>,
        scratch: &mut DualGridTileStatsBuildCleanScratch,
    ) -> EidosResult<DualGridTileStatsBuildCleanReport> {
        self.builder.build_pair_from_image(args, scratch)
    }

    pub fn build_from_cell_stats(
        &self,
        args: DualGridTileStatsCellBuildCleanArgs<'_>,
        scratch: &mut DualGridTileStatsBuildCleanScratch,
    ) -> EidosResult<DualGridTileStatsBuildCleanReport> {
        self.builder.build_from_cell_stats(args, scratch)
    }
}

impl Default for DualGridTileStatsBuildCleaner {
    fn default() -> Self {
        Self::new(DualGridTileStatsBuildCleanConfig::default())
    }
}

struct CellTileStatsBuildArgs<'a> {
    cell_sums: &'a [u32],
    cell_mins: &'a [u8],
    cell_maxs: &'a [u8],
    width: usize,
    height: usize,
    means: &'a mut Vec<u32>,
    backgrounds: &'a mut Vec<u32>,
    ranges: &'a mut Vec<u8>,
    mins: &'a mut Vec<u8>,
    x_shift: usize,
    y_shift: usize,
}

impl FastCellGridMaskBuilder {
    pub fn new(config: FastCellGridMaskConfig) -> EidosResult<Self> {
        if config.mask_tile == 0 || config.count_tile == 0 || config.mask_tile % 2 != 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid mask tile configuration is invalid",
            });
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridMaskConfig {
        self.config
    }

    pub fn build_counts(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        scratch: &mut FastCellGridMaskScratch,
    ) -> EidosResult<FastCellGridMaskReport> {
        self.build_counts_with_args(
            FastCellGridMaskArgs {
                luma: gray,
                width,
                height,
            },
            scratch,
        )
    }

    pub fn build_counts_with_args(
        &self,
        args: FastCellGridMaskArgs<'_>,
        scratch: &mut FastCellGridMaskScratch,
    ) -> EidosResult<FastCellGridMaskReport> {
        self.prepare_grids(args.luma, args.width, args.height, scratch)?;
        let mask_pixels = self.emit_counts(args.luma, args.width, args.height, scratch);
        Ok(self.report(args.width, args.height, scratch, mask_pixels, 0))
    }

    pub fn build_counts_and_runs(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        scratch: &mut FastCellGridMaskScratch,
    ) -> EidosResult<FastCellGridMaskReport> {
        self.build_counts_and_runs_with_args(
            FastCellGridMaskArgs {
                luma: gray,
                width,
                height,
            },
            scratch,
        )
    }

    pub fn build_counts_and_runs_with_args(
        &self,
        args: FastCellGridMaskArgs<'_>,
        scratch: &mut FastCellGridMaskScratch,
    ) -> EidosResult<FastCellGridMaskReport> {
        if args.width > u32::MAX as usize || args.height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid mask dimensions exceed run image coordinates",
            });
        }
        self.prepare_grids(args.luma, args.width, args.height, scratch)?;
        let mut runs = Vec::new();
        let mask_pixels =
            self.emit_counts_and_runs(args.luma, args.width, args.height, scratch, &mut runs);
        scratch
            .runs
            .rebuild_from_sorted_runs(args.width as u32, args.height as u32, runs)?;
        Ok(self.report(
            args.width,
            args.height,
            scratch,
            mask_pixels,
            scratch.runs.runs().len(),
        ))
    }

    fn prepare_grids(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        scratch: &mut FastCellGridMaskScratch,
    ) -> EidosResult<()> {
        if gray.len() < width.saturating_mul(height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid mask source is smaller than dimensions",
            });
        }
        if width == 0 || height == 0 {
            scratch.count_grid.clear();
            scratch.runs.reset_dimensions(0, 0);
            return Ok(());
        }

        let mask_tile = self.config.mask_tile;
        let count_tile = self.config.count_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let count_cols = width / count_tile;
        let count_rows = height / count_tile;

        resize_clear(&mut scratch.tile_means, tw * th, 0);
        resize_clear(&mut scratch.tile_backgrounds, tw * th, 0);
        resize_clear(&mut scratch.tile_ranges, tw * th, 0);
        resize_clear(&mut scratch.tile_mins, tw * th, 0);
        resize_clear(&mut scratch.shifted_means, shifted_tw * shifted_th, 0);
        resize_clear(&mut scratch.shifted_backgrounds, shifted_tw * shifted_th, 0);
        resize_clear(&mut scratch.shifted_ranges, shifted_tw * shifted_th, 0);
        resize_clear(&mut scratch.shifted_mins, shifted_tw * shifted_th, 0);
        resize_clear(&mut scratch.count_grid, count_cols * count_rows, 0);

        self.build_grid_stats(
            gray,
            width,
            height,
            0,
            &mut scratch.tile_means,
            &mut scratch.tile_mins,
            &mut scratch.tile_ranges,
            tw,
            th,
        );
        smooth_backgrounds(
            &scratch.tile_means,
            &mut scratch.tile_backgrounds,
            tw,
            th,
            self.config.background_radius,
        );
        self.build_grid_stats(
            gray,
            width,
            height,
            shift,
            &mut scratch.shifted_means,
            &mut scratch.shifted_mins,
            &mut scratch.shifted_ranges,
            shifted_tw,
            shifted_th,
        );
        smooth_backgrounds(
            &scratch.shifted_means,
            &mut scratch.shifted_backgrounds,
            shifted_tw,
            shifted_th,
            self.config.background_radius,
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn build_grid_stats(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        origin_shift: usize,
        means: &mut [u32],
        mins: &mut [u8],
        ranges: &mut [u8],
        cols: usize,
        rows: usize,
    ) {
        let mask_tile = self.config.mask_tile;
        for ty in 0..rows {
            let padded_y0 = ty * mask_tile;
            let padded_y1 = min(padded_y0 + mask_tile, height + origin_shift);
            let y0 = padded_y0
                .saturating_sub(origin_shift)
                .min(height.saturating_sub(1));
            let y1 = padded_y1
                .saturating_sub(origin_shift)
                .max(y0 + 1)
                .min(height);
            for tx in 0..cols {
                let padded_x0 = tx * mask_tile;
                let padded_x1 = min(padded_x0 + mask_tile, width + origin_shift);
                let x0 = padded_x0
                    .saturating_sub(origin_shift)
                    .min(width.saturating_sub(1));
                let x1 = padded_x1
                    .saturating_sub(origin_shift)
                    .max(x0 + 1)
                    .min(width);
                let (sum, tile_min, tile_max) = tile_stats_u8(gray, width, x0, x1, y0, y1);
                let n = ((y1 - y0) * (x1 - x0)) as u32;
                let index = ty * cols + tx;
                means[index] = (sum + n / 2) / n.max(1);
                mins[index] = tile_min;
                ranges[index] = tile_max.saturating_sub(tile_min);
            }
        }
    }

    fn emit_counts(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        scratch: &mut FastCellGridMaskScratch,
    ) -> usize {
        let mask_tile = self.config.mask_tile;
        let count_tile = self.config.count_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let count_cols = width / count_tile;
        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;

        let mut y0 = 0usize;
        while y0 < height {
            let y1 = min(y0 + shift, height);
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            let mut x0 = 0usize;
            while x0 < width {
                let x1 = min(x0 + shift, width);
                if let Some(cutoff) = self.cell_cutoff(x0, tya, tyb, tw, shifted_tw, scratch) {
                    if x1 - x0 == shift && shift == 16 && count_tile == 8 {
                        let counts = count16_quads_le_u8(gray, width, x0, y0, cutoff);
                        let base = (y0 / count_tile) * count_cols + x0 / count_tile;
                        if base + count_cols + 1 < scratch.count_grid.len() {
                            scratch.count_grid[base] = counts[0];
                            scratch.count_grid[base + 1] = counts[1];
                            scratch.count_grid[base + count_cols] = counts[2];
                            scratch.count_grid[base + count_cols + 1] = counts[3];
                        }
                        mask_pixels += counts
                            .iter()
                            .map(|count| usize::from(*count))
                            .sum::<usize>();
                    } else {
                        let mut sy = y0;
                        while sy < y1 {
                            let ey = min(sy + count_tile, y1);
                            let count_y = sy / count_tile;
                            let mut sx = x0;
                            while sx < x1 {
                                let ex = min(sx + count_tile, x1);
                                let count = count_le_u8(gray, width, sx, ex, sy, ey, cutoff);
                                let index = count_y * count_cols + sx / count_tile;
                                if index < scratch.count_grid.len() {
                                    scratch.count_grid[index] = count as u8;
                                }
                                mask_pixels += usize::from(count);
                                sx += count_tile;
                            }
                            sy += count_tile;
                        }
                    }
                }
                x0 += shift;
            }
            y0 += shift;
        }
        let _ = threshold_u32;
        mask_pixels
    }

    fn emit_counts_and_runs(
        &self,
        gray: &[u8],
        width: usize,
        height: usize,
        scratch: &mut FastCellGridMaskScratch,
        runs: &mut Vec<BinaryRun>,
    ) -> usize {
        let mask_tile = self.config.mask_tile;
        let count_tile = self.config.count_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let count_cols = width / count_tile;
        let threshold_u32 = u32::from(self.config.threshold);
        let mut mask_pixels = 0usize;
        let cells_x = width.div_ceil(shift);
        resize_clear(&mut scratch.cell_active, cells_x, 0);
        resize_clear(&mut scratch.cell_cutoffs, cells_x, 0);
        runs.clear();

        let mut y0 = 0usize;
        let active_index_emit = fast_cell_grid_active_index_emit_enabled();
        while y0 < height {
            let y1 = min(y0 + shift, height);
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            scratch.cell_active.fill(0);
            if active_index_emit {
                scratch.active_cell_indices.clear();
            }

            let mut x0 = 0usize;
            let mut cell_index = 0usize;
            while x0 < width {
                if let Some(cutoff) = self.cell_cutoff(x0, tya, tyb, tw, shifted_tw, scratch) {
                    scratch.cell_active[cell_index] = 1;
                    scratch.cell_cutoffs[cell_index] = cutoff;
                    if active_index_emit {
                        scratch.active_cell_indices.push(cell_index);
                    }
                }
                x0 += shift;
                cell_index += 1;
            }

            if active_index_emit {
                for y in y0..y1 {
                    for active_pos in 0..scratch.active_cell_indices.len() {
                        let cell_index = scratch.active_cell_indices[active_pos];
                        let x0 = cell_index * shift;
                        let x1 = min(x0 + shift, width);
                        let cutoff = scratch.cell_cutoffs[cell_index];
                        mask_pixels += emit_fast_cell_count_run_for_cell(
                            gray, width, count_tile, count_cols, shift, x0, x1, y, cutoff, scratch,
                            runs,
                        );
                    }
                }
                y0 += shift;
                continue;
            }

            let skip_inactive_blocks = fast_cell_grid_skip_inactive_blocks_enabled();
            for y in y0..y1 {
                let mut cell_index = 0usize;
                while cell_index < cells_x {
                    if skip_inactive_blocks && scratch.cell_active[cell_index] == 0 {
                        let next_cell_index =
                            skip_zero_u8_blocks(scratch.cell_active.as_slice(), cell_index);
                        if next_cell_index > cell_index {
                            cell_index = next_cell_index;
                            continue;
                        }
                    }
                    let x0 = cell_index * shift;
                    let x1 = min(x0 + shift, width);
                    if scratch.cell_active[cell_index] != 0 {
                        let cutoff = scratch.cell_cutoffs[cell_index];
                        mask_pixels += emit_fast_cell_count_run_for_cell(
                            gray, width, count_tile, count_cols, shift, x0, x1, y, cutoff, scratch,
                            runs,
                        );
                    }
                    cell_index += 1;
                }
            }
            y0 += shift;
        }
        let _ = threshold_u32;
        mask_pixels
    }

    fn cell_cutoff(
        &self,
        x0: usize,
        tya: usize,
        tyb: usize,
        tw: usize,
        shifted_tw: usize,
        scratch: &FastCellGridMaskScratch,
    ) -> Option<u8> {
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let threshold_u32 = u32::from(self.config.threshold);
        let txa = min(x0 / mask_tile, tw - 1);
        let txb = min((x0 + shift) / mask_tile, shifted_tw - 1);
        let a_index = tya * tw + txa;
        let b_index = tyb * shifted_tw + txb;
        let a_bg = scratch.tile_backgrounds[a_index];
        let b_bg = scratch.shifted_backgrounds[b_index];
        if scratch.tile_ranges[a_index] < self.config.min_range
            || scratch.shifted_ranges[b_index] < self.config.min_range
            || a_bg < threshold_u32
            || b_bg < threshold_u32
        {
            return None;
        }
        let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
        if scratch.tile_mins[a_index] > cutoff || scratch.shifted_mins[b_index] > cutoff {
            return None;
        }
        Some(cutoff)
    }

    fn report(
        &self,
        width: usize,
        height: usize,
        scratch: &FastCellGridMaskScratch,
        mask_pixels: usize,
        run_count: usize,
    ) -> FastCellGridMaskReport {
        let mask_tile = self.config.mask_tile;
        let count_tile = self.config.count_tile;
        let shift = mask_tile / 2;
        FastCellGridMaskReport {
            mask_pixels,
            tile_cols: width.div_ceil(mask_tile),
            tile_rows: height.div_ceil(mask_tile),
            shifted_tile_cols: (width + shift).div_ceil(mask_tile),
            shifted_tile_rows: (height + shift).div_ceil(mask_tile),
            count_cols: width / count_tile,
            count_rows: height / count_tile,
            run_count: run_count.max(scratch.runs.runs().len()),
        }
    }
}

impl FastCellGridMaskPublisher {
    pub fn new(config: FastCellGridMaskPublishConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> FastCellGridMaskPublishConfig {
        self.config
    }

    pub fn publish<R: BinaryRunEntry>(
        &self,
        args: FastCellGridMaskPublishArgs<'_, R>,
        _scratch: &mut FastCellGridMaskPublishScratch,
    ) -> FastCellGridMaskPublishReport {
        let _ = self.config;
        args.tile_means.clone_from(&args.source.tile_means);
        args.tile_backgrounds
            .clone_from(&args.source.tile_backgrounds);
        args.tile_ranges.clone_from(&args.source.tile_ranges);
        args.tile_mins.clone_from(&args.source.tile_mins);
        args.shifted_backgrounds
            .clone_from(&args.source.shifted_backgrounds);
        args.shifted_ranges.clone_from(&args.source.shifted_ranges);
        args.shifted_mins.clone_from(&args.source.shifted_mins);
        args.count_grid.clone_from(&args.source.count_grid);

        let run_count = args.source.runs.runs().len();
        let row_offset_count = args.source.runs.row_offsets().len();
        if let Some(binary_runs) = args.binary_runs {
            binary_runs.clear();
            binary_runs.extend(
                args.source
                    .runs
                    .runs()
                    .iter()
                    .copied()
                    .map(R::from_binary_run),
            );
        }
        if let Some(row_offsets) = args.row_offsets {
            row_offsets.clear();
            row_offsets.extend_from_slice(args.source.runs.row_offsets());
        }

        FastCellGridMaskPublishReport {
            run_count,
            row_offset_count,
        }
    }
}

impl Default for FastCellGridMaskPublisher {
    fn default() -> Self {
        Self::new(FastCellGridMaskPublishConfig)
    }
}

impl FastCellGridMaskBuildPublisher {
    pub fn new(config: FastCellGridMaskConfig) -> EidosResult<Self> {
        FastCellGridMaskBuilder::new(config)?;
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridMaskConfig {
        self.config
    }

    pub fn build_publish<R: BinaryRunEntry>(
        &self,
        args: FastCellGridMaskBuildPublishArgs<'_, R>,
        scratch: &mut FastCellGridMaskBuildPublishScratch,
    ) -> EidosResult<FastCellGridMaskBuildPublishReport> {
        let publish_runs = args.binary_runs.is_some() || args.row_offsets.is_some();
        let builder = FastCellGridMaskBuilder::new(self.config)?;
        let build_report = if publish_runs {
            builder.build_counts_and_runs_with_args(
                FastCellGridMaskArgs {
                    luma: args.luma,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.mask,
            )?
        } else {
            builder.build_counts_with_args(
                FastCellGridMaskArgs {
                    luma: args.luma,
                    width: args.width,
                    height: args.height,
                },
                &mut scratch.mask,
            )?
        };
        let publish_report = FastCellGridMaskPublisher::default().publish(
            FastCellGridMaskPublishArgs {
                source: &scratch.mask,
                tile_means: args.tile_means,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                count_grid: args.count_grid,
                binary_runs: args.binary_runs,
                row_offsets: args.row_offsets,
            },
            &mut scratch.publish,
        );

        Ok(FastCellGridMaskBuildPublishReport {
            mask_pixels: build_report.mask_pixels,
            tile_cols: build_report.tile_cols,
            tile_rows: build_report.tile_rows,
            shifted_tile_cols: build_report.shifted_tile_cols,
            shifted_tile_rows: build_report.shifted_tile_rows,
            count_cols: build_report.count_cols,
            count_rows: build_report.count_rows,
            run_count: if publish_runs {
                publish_report.run_count
            } else {
                0
            },
            row_offset_count: if publish_runs {
                publish_report.row_offset_count
            } else {
                0
            },
        })
    }
}

impl Default for FastCellGridMaskBuildPublisher {
    fn default() -> Self {
        Self {
            config: FastCellGridMaskConfig::default(),
        }
    }
}

impl TraceFastCellGridMaskBuildPublisher {
    pub fn new(config: TraceFastCellGridMaskBuildPublishConfig) -> EidosResult<Self> {
        FastCellGridMaskBuildPublisher::new(config)?;
        Ok(Self { config })
    }

    pub fn config(&self) -> TraceFastCellGridMaskBuildPublishConfig {
        self.config
    }

    pub fn build_publish<R: BinaryRunEntry>(
        &self,
        args: TraceFastCellGridMaskBuildPublishArgs<'_, R>,
        scratch: &mut TraceFastCellGridMaskBuildPublishScratch,
    ) -> EidosResult<TraceFastCellGridMaskBuildPublishReport> {
        FastCellGridMaskBuildPublisher::new(self.config)?
            .build_publish(args, &mut scratch.build_publish)
    }
}

impl Default for TraceFastCellGridMaskBuildPublisher {
    fn default() -> Self {
        Self {
            config: TraceFastCellGridMaskBuildPublishConfig::default(),
        }
    }
}

impl FastCellGridRoiBuilder {
    pub fn new(config: FastCellGridRoiConfig) -> EidosResult<Self> {
        if config.mask_tile == 0 || config.mask_tile % 2 != 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid ROI mask tile configuration is invalid",
            });
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridRoiConfig {
        self.config
    }

    pub fn build_into(
        &self,
        args: FastCellGridRoiArgs<'_>,
        scratch: &mut FastCellGridRoiScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> FastCellGridRoiReport {
        dst.clear();
        let width = args.width;
        let height = args.height;
        if width == 0 || height == 0 {
            return FastCellGridRoiReport::default();
        }

        let shift = self.config.mask_tile / 2;
        let tw = width.div_ceil(self.config.mask_tile);
        let th = height.div_ceil(self.config.mask_tile);
        let shifted_tw = (width + shift).div_ceil(self.config.mask_tile);
        let shifted_th = (height + shift).div_ceil(self.config.mask_tile);
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let cells = cells_x.saturating_mul(cells_y);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return FastCellGridRoiReport::default();
        }

        scratch.active.resize(cells, 0);
        scratch.seen.resize(cells, 0);
        scratch.stack.clear();
        scratch.active[..cells].fill(0);
        scratch.seen[..cells].fill(0);

        let threshold_u32 = u32::from(self.config.threshold);
        let mut active_cells = 0usize;
        for cy in 0..cells_y {
            let y0 = cy * shift;
            let tya = min(y0 / self.config.mask_tile, th - 1);
            let tyb = min((y0 + shift) / self.config.mask_tile, shifted_th - 1);
            let row = cy * cells_x;
            for cx in 0..cells_x {
                let x0 = cx * shift;
                let txa = min(x0 / self.config.mask_tile, tw - 1);
                let txb = min((x0 + shift) / self.config.mask_tile, shifted_tw - 1);
                let a_index = tya * tw + txa;
                let b_index = tyb * shifted_tw + txb;
                let a_bg = args.tile_backgrounds[a_index];
                let b_bg = args.shifted_backgrounds[b_index];
                if args.tile_ranges[a_index] < self.config.min_range
                    || args.shifted_ranges[b_index] < self.config.min_range
                    || a_bg < threshold_u32
                    || b_bg < threshold_u32
                {
                    continue;
                }
                let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
                if args.tile_mins[a_index] > cutoff || args.shifted_mins[b_index] > cutoff {
                    continue;
                }
                let cell_index = row + cx;
                let cell_min = args.cell_mins.get(cell_index).copied().unwrap_or(u8::MAX);
                if cell_min > cutoff {
                    continue;
                }
                let cell_max = args.cell_maxs.get(cell_index).copied().unwrap_or(u8::MAX);
                if cell_max <= cutoff
                    || self.config.min_mixed_cell_range == 0
                    || cell_max.saturating_sub(cell_min) >= self.config.min_mixed_cell_range
                {
                    scratch.active[cell_index] = 1;
                    active_cells = active_cells.saturating_add(1);
                }
            }
        }

        let mut components = 0usize;
        for index in 0..cells {
            if scratch.active[index] == 0 || scratch.seen[index] != 0 {
                continue;
            }
            components = components.saturating_add(1);
            scratch.seen[index] = 1;
            scratch.stack.push(index);
            let mut min_x = index % cells_x;
            let mut max_x = min_x;
            let mut min_y = index / cells_x;
            let mut max_y = min_y;
            let mut count = 0usize;
            while let Some(current) = scratch.stack.pop() {
                count = count.saturating_add(1);
                let x = current % cells_x;
                let y = current / cells_x;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                if x > 0 {
                    self.push_active_neighbor(current - 1, scratch);
                }
                if x + 1 < cells_x {
                    self.push_active_neighbor(current + 1, scratch);
                }
                if y > 0 {
                    self.push_active_neighbor(current - cells_x, scratch);
                }
                if y + 1 < cells_y {
                    self.push_active_neighbor(current + cells_x, scratch);
                }
            }
            if count < self.config.min_cells {
                continue;
            }
            dst.push(HalfOpenBoxU {
                x0: min_x.saturating_mul(shift).saturating_sub(self.config.pad),
                y0: min_y.saturating_mul(shift).saturating_sub(self.config.pad),
                x1: (max_x + 1)
                    .saturating_mul(shift)
                    .saturating_add(self.config.pad)
                    .min(width),
                y1: (max_y + 1)
                    .saturating_mul(shift)
                    .saturating_add(self.config.pad)
                    .min(height),
            });
        }

        FastCellGridRoiReport {
            active_cells,
            components,
            rois: dst.len(),
        }
    }

    #[inline]
    fn push_active_neighbor(&self, index: usize, scratch: &mut FastCellGridRoiScratch) {
        if scratch.active[index] != 0 && scratch.seen[index] == 0 {
            scratch.seen[index] = 1;
            scratch.stack.push(index);
        }
    }
}

impl FastCellGridRoiCleaner {
    pub fn new(config: FastCellGridRoiCleanConfig) -> EidosResult<Self> {
        Ok(Self {
            builder: FastCellGridRoiBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> FastCellGridRoiCleanConfig {
        self.builder.config()
    }

    pub fn build_into(
        &self,
        args: FastCellGridRoiCleanArgs<'_>,
        scratch: &mut FastCellGridRoiCleanScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> FastCellGridRoiCleanReport {
        self.builder.build_into(args, scratch, dst)
    }
}

impl Default for FastCellGridRoiBuilder {
    fn default() -> Self {
        Self::new(FastCellGridRoiConfig::default())
            .expect("default fast cell grid ROI config should be valid")
    }
}

impl Default for FastCellGridRoiCleaner {
    fn default() -> Self {
        Self::new(FastCellGridRoiCleanConfig::default())
            .expect("default fast cell grid ROI clean config should be valid")
    }
}

impl FastCellGridComponentRoiBuilder {
    pub fn new(config: FastCellGridComponentRoiConfig) -> EidosResult<Self> {
        if config.mask_tile == 0 || config.mask_tile % 2 != 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid component ROI mask tile configuration is invalid",
            });
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridComponentRoiConfig {
        self.config
    }

    pub fn build_into(
        &self,
        args: FastCellGridComponentRoiArgs<'_>,
        scratch: &mut FastCellGridComponentRoiScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> FastCellGridComponentRoiReport {
        dst.clear();
        let width = args.width;
        let height = args.height;
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return FastCellGridComponentRoiReport::default();
        }

        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let cells = cells_x.saturating_mul(cells_y);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return FastCellGridComponentRoiReport::default();
        }

        scratch.active.resize(cells, 0);
        scratch.active[..cells].fill(0);
        scratch.prev_runs.clear();
        scratch.curr_runs.clear();
        scratch.parent.clear();
        scratch.x0.clear();
        scratch.y0.clear();
        scratch.x1.clear();
        scratch.y1.clear();
        scratch.cells.clear();

        let threshold_u32 = u32::from(self.config.threshold);
        let mut active_cells = 0usize;
        for cy in 0..cells_y {
            for cx in 0..cells_x {
                if self.cell_active(&args, cx, cy, threshold_u32) {
                    scratch.active[cy * cells_x + cx] = 1;
                    active_cells = active_cells.saturating_add(1);
                }
            }
        }

        for cy in 0..cells_y {
            scratch.curr_runs.clear();
            let mut prev_start = 0usize;
            let mut cx = 0usize;
            while cx < cells_x {
                while cx < cells_x && scratch.active[cy * cells_x + cx] == 0 {
                    cx += 1;
                }
                if cx >= cells_x {
                    break;
                }
                let run_start = cx;
                while cx < cells_x && scratch.active[cy * cells_x + cx] != 0 {
                    cx += 1;
                }
                let run_end = cx;
                let label = scratch.parent.len();
                scratch.parent.push(label);
                scratch.x0.push(run_start);
                scratch.y0.push(cy);
                scratch.x1.push(run_end);
                scratch.y1.push(cy + 1);
                scratch.cells.push(run_end.saturating_sub(run_start));
                let mut root = label;
                while prev_start < scratch.prev_runs.len()
                    && scratch.prev_runs[prev_start]
                        .x1
                        .saturating_add(self.config.bridge_gap_cells)
                        < run_start
                {
                    prev_start += 1;
                }
                let mut prev_index = prev_start;
                while prev_index < scratch.prev_runs.len()
                    && scratch.prev_runs[prev_index].x0
                        <= run_end.saturating_add(self.config.bridge_gap_cells)
                {
                    let prev = scratch.prev_runs[prev_index];
                    if prev.x1.saturating_add(self.config.bridge_gap_cells) >= run_start
                        && run_end.saturating_add(self.config.bridge_gap_cells) >= prev.x0
                    {
                        root = union_new_label_min_root_with_stats(
                            &mut scratch.parent,
                            &mut scratch.x0,
                            &mut scratch.y0,
                            &mut scratch.x1,
                            &mut scratch.y1,
                            &mut scratch.cells,
                            root,
                            prev.label,
                        );
                    }
                    prev_index += 1;
                }
                scratch.curr_runs.push(FastCellGridComponentRun {
                    x0: run_start,
                    x1: run_end,
                    label,
                });
            }
            scratch.prev_runs.clear();
            std::mem::swap(&mut scratch.prev_runs, &mut scratch.curr_runs);
        }

        let mut components = 0usize;
        for root in 0..scratch.parent.len() {
            if scratch.parent[root] != root || scratch.cells[root] == 0 {
                continue;
            }
            components = components.saturating_add(1);
            let roi = HalfOpenBoxU {
                x0: scratch.x0[root].saturating_mul(shift).min(width),
                y0: scratch.y0[root].saturating_mul(shift).min(height),
                x1: scratch.x1[root].saturating_mul(shift).min(width),
                y1: scratch.y1[root].saturating_mul(shift).min(height),
            };
            let area = roi_area(roi);
            if component_roi_prefilter(roi, area, width, height, self.config.min_bbox_area) {
                dst.push(roi);
            }
        }

        FastCellGridComponentRoiReport {
            active_cells,
            components,
            rois: dst.len(),
        }
    }

    fn cell_active(
        &self,
        args: &FastCellGridComponentRoiArgs<'_>,
        cx: usize,
        cy: usize,
        threshold_u32: u32,
    ) -> bool {
        let width = args.width;
        let height = args.height;
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let x0 = cx * shift;
        let y0 = cy * shift;
        let tya = min(y0 / mask_tile, th - 1);
        let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
        let txa = min(x0 / mask_tile, tw - 1);
        let txb = min((x0 + shift) / mask_tile, shifted_tw - 1);
        let a_index = tya * tw + txa;
        let b_index = tyb * shifted_tw + txb;
        let a_bg = args.tile_backgrounds[a_index];
        let b_bg = args.shifted_backgrounds[b_index];
        if args.tile_ranges[a_index] < self.config.min_range
            || args.shifted_ranges[b_index] < self.config.min_range
            || a_bg < threshold_u32
            || b_bg < threshold_u32
        {
            return false;
        }
        let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
        if args.tile_mins[a_index] > cutoff || args.shifted_mins[b_index] > cutoff {
            return false;
        }
        let cell_stat_index = cy * width.div_ceil(shift) + cx;
        let cell_min = args
            .cell_mins
            .get(cell_stat_index)
            .copied()
            .unwrap_or(u8::MAX);
        if cell_min > cutoff {
            return false;
        }
        if self.config.min_dark_pixels == 0 {
            return true;
        }
        ThresholdRectCounter::new(ThresholdRectCountConfig {
            min_count: Some(self.config.min_dark_pixels),
        })
        .count(
            ThresholdRectCountArgs {
                gray: args.luma,
                stride: width,
                x0,
                x1: min(x0 + shift, width),
                y0,
                y1: min(y0 + shift, height),
                cutoff,
            },
            &mut ThresholdRectCountScratch::default(),
        )
        .reached_min_count
    }
}

impl TraceFastCellGridComponentRoiBuilder {
    pub fn new(config: TraceFastCellGridComponentRoiConfig) -> EidosResult<Self> {
        Ok(Self {
            component_roi: FastCellGridComponentRoiBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> TraceFastCellGridComponentRoiConfig {
        self.component_roi.config()
    }

    pub fn build_into(
        &self,
        args: TraceFastCellGridComponentRoiArgs<'_>,
        scratch: &mut TraceFastCellGridComponentRoiScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> TraceFastCellGridComponentRoiReport {
        self.component_roi
            .build_into(args, &mut scratch.component_roi, dst)
    }
}

impl TraceFastCellGridComponentRoiCleaner {
    pub fn new(config: TraceFastCellGridComponentRoiCleanConfig) -> EidosResult<Self> {
        Ok(Self {
            builder: TraceFastCellGridComponentRoiBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> TraceFastCellGridComponentRoiCleanConfig {
        self.builder.config()
    }

    pub fn build_into(
        &self,
        args: TraceFastCellGridComponentRoiCleanArgs<'_>,
        scratch: &mut TraceFastCellGridComponentRoiCleanScratch,
        dst: &mut Vec<HalfOpenBoxU>,
    ) -> TraceFastCellGridComponentRoiCleanReport {
        self.builder.build_into(args, scratch, dst)
    }
}

impl Default for FastCellGridComponentRoiBuilder {
    fn default() -> Self {
        Self::new(FastCellGridComponentRoiConfig::default())
            .expect("default fast cell grid component ROI config should be valid")
    }
}

impl Default for TraceFastCellGridComponentRoiCleaner {
    fn default() -> Self {
        Self::new(TraceFastCellGridComponentRoiCleanConfig::default())
            .expect("default trace fast cell grid component ROI clean config should be valid")
    }
}

impl Default for TraceFastCellGridComponentRoiBuilder {
    fn default() -> Self {
        Self::new(TraceFastCellGridComponentRoiConfig::default())
            .expect("default trace fast cell grid component ROI config should be valid")
    }
}

impl FastCellGridExactRunBuilder {
    pub fn new(config: FastCellGridExactRunConfig) -> EidosResult<Self> {
        if config.mask_tile == 0 || config.mask_tile % 2 != 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid exact run mask tile configuration is invalid",
            });
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridExactRunConfig {
        self.config
    }

    pub fn build_into(
        &self,
        args: FastCellGridExactRunArgs<'_>,
        scratch: &mut FastCellGridExactRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> FastCellGridExactRunReport {
        let start_len = dst.len();
        let width = args.width;
        let height = args.height;
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return FastCellGridExactRunReport::default();
        }
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let cells_x = width.div_ceil(shift);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return FastCellGridExactRunReport::default();
        }

        let roi = HalfOpenBoxU {
            x0: args.roi.x0.min(width),
            y0: args.roi.y0.min(height),
            x1: args.roi.x1.min(width),
            y1: args.roi.y1.min(height),
        };
        if roi.x0 >= roi.x1 || roi.y0 >= roi.y1 {
            return FastCellGridExactRunReport::default();
        }

        scratch.active.resize(cells_x, 0);
        scratch.cutoffs.resize(cells_x, 0);
        let x_start_cell = roi.x0 / shift;
        let x_end_cell = roi.x1.div_ceil(shift).min(cells_x);
        let mut active_cells = 0usize;
        let mut y0 = (roi.y0 / shift) * shift;
        while y0 < roi.y1 {
            let band_y1 = min(y0 + shift, height);
            let row_y0 = y0.max(roi.y0);
            let row_y1 = band_y1.min(roi.y1);
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            let cell_row_base = (y0 / shift) * cells_x;
            scratch.active_indices.clear();
            for cell_index in x_start_cell..x_end_cell {
                let x0 = cell_index * shift;
                if let Some((cutoff, full_cell)) =
                    self.cell_cutoff(&args, cell_index, cell_row_base, x0, y0, tya, tyb)
                {
                    let has_evidence = self.config.min_dark_pixels == 0
                        || threshold_rect_reaches_min(
                            args.luma,
                            width,
                            x0,
                            min(x0 + shift, width),
                            y0,
                            band_y1,
                            cutoff,
                            self.config.min_dark_pixels,
                        );
                    if has_evidence {
                        scratch.active[cell_index] = if full_cell { 2 } else { 1 };
                        scratch.cutoffs[cell_index] = cutoff;
                        scratch.active_indices.push(cell_index);
                        active_cells = active_cells.saturating_add(1);
                    }
                }
            }

            for y in row_y0..row_y1 {
                let mut pending_valid = false;
                let mut pending_x0 = 0usize;
                let mut pending_x1 = 0usize;
                for &cell_index in &scratch.active_indices {
                    let x0 = (cell_index * shift).max(roi.x0);
                    let x1 = min(cell_index * shift + shift, width).min(roi.x1);
                    if scratch.active[cell_index] == 2 {
                        push_pending_binary_interval(
                            dst,
                            y,
                            x0,
                            x1,
                            self.config.run_merge_gap,
                            &mut pending_valid,
                            &mut pending_x0,
                            &mut pending_x1,
                        );
                    } else {
                        let cutoff = scratch.cutoffs[cell_index];
                        if x1 - x0 == shift && shift == 16 {
                            push_bitmask16_binary_intervals(
                                dst,
                                y,
                                x0,
                                bitmask16_le_u8_at(args.luma, width, x0, y, cutoff),
                                self.config.run_merge_gap,
                                &mut pending_valid,
                                &mut pending_x0,
                                &mut pending_x1,
                            );
                        } else {
                            push_partial_binary_intervals_le_u8(
                                args.luma,
                                width,
                                dst,
                                y,
                                x0,
                                x1,
                                cutoff,
                                self.config.run_merge_gap,
                                &mut pending_valid,
                                &mut pending_x0,
                                &mut pending_x1,
                            );
                        }
                    }
                }
                flush_pending_binary_run(
                    dst,
                    y,
                    &mut pending_valid,
                    &mut pending_x0,
                    &mut pending_x1,
                );
            }

            for &cell_index in &scratch.active_indices {
                scratch.active[cell_index] = 0;
                scratch.cutoffs[cell_index] = 0;
            }
            y0 += shift;
        }

        FastCellGridExactRunReport {
            active_cells,
            runs: dst.len().saturating_sub(start_len),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cell_cutoff(
        &self,
        args: &FastCellGridExactRunArgs<'_>,
        cell_index: usize,
        cell_row_base: usize,
        x0: usize,
        _y0: usize,
        tya: usize,
        tyb: usize,
    ) -> Option<(u8, bool)> {
        let width = args.width;
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let txa = min(x0 / mask_tile, tw - 1);
        let txb = min((x0 + shift) / mask_tile, shifted_tw - 1);
        let a_index = tya * tw + txa;
        let b_index = tyb * shifted_tw + txb;
        let a_bg = args.tile_backgrounds[a_index];
        let b_bg = args.shifted_backgrounds[b_index];
        let threshold_u32 = u32::from(self.config.threshold);
        if args.tile_ranges[a_index] < self.config.min_range
            || args.shifted_ranges[b_index] < self.config.min_range
            || a_bg < threshold_u32
            || b_bg < threshold_u32
        {
            return None;
        }
        let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
        if args.tile_mins[a_index] > cutoff || args.shifted_mins[b_index] > cutoff {
            return None;
        }
        let cell_stat_index = cell_row_base + cell_index;
        let cell_min = args
            .cell_mins
            .get(cell_stat_index)
            .copied()
            .unwrap_or(u8::MAX);
        if cell_min > cutoff {
            return None;
        }
        let cell_max = args
            .cell_maxs
            .get(cell_stat_index)
            .copied()
            .unwrap_or(u8::MAX);
        let full_cell = cell_max <= cutoff;
        if full_cell
            || self.config.min_mixed_cell_range == 0
            || cell_max.saturating_sub(cell_min) >= self.config.min_mixed_cell_range
        {
            Some((cutoff, full_cell))
        } else {
            None
        }
    }
}

impl Default for FastCellGridExactRunBuilder {
    fn default() -> Self {
        Self::new(FastCellGridExactRunConfig::default())
            .expect("default fast cell grid exact run config should be valid")
    }
}

impl FastCellGridActiveCellRunBuilder {
    pub fn new(config: FastCellGridActiveCellRunConfig) -> EidosResult<Self> {
        if config.mask_tile == 0 || config.mask_tile % 2 != 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid active cell run mask tile configuration is invalid",
            });
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridActiveCellRunConfig {
        self.config
    }

    pub fn build_into(
        &self,
        args: FastCellGridActiveCellRunArgs<'_>,
        _scratch: &mut FastCellGridActiveCellRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> FastCellGridActiveCellRunReport {
        dst.clear();
        let width = args.width;
        let height = args.height;
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return FastCellGridActiveCellRunReport::default();
        }
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return FastCellGridActiveCellRunReport::default();
        }

        let threshold_u32 = u32::from(self.config.threshold);
        let mut active_cells = 0usize;
        for cy in 0..cells_y {
            let y0 = cy * shift;
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            let mut cx = 0usize;
            while cx < cells_x {
                while cx < cells_x
                    && !self.cell_active(
                        &args,
                        cx,
                        cy,
                        shift,
                        tw,
                        tya,
                        shifted_tw,
                        tyb,
                        threshold_u32,
                    )
                {
                    cx += 1;
                }
                if cx >= cells_x {
                    break;
                }
                let run_start = cx;
                while cx < cells_x
                    && self.cell_active(
                        &args,
                        cx,
                        cy,
                        shift,
                        tw,
                        tya,
                        shifted_tw,
                        tyb,
                        threshold_u32,
                    )
                {
                    cx += 1;
                }
                let run_end = cx;
                active_cells = active_cells.saturating_add(run_end.saturating_sub(run_start));
                if cy <= u32::MAX as usize && run_end <= u32::MAX as usize {
                    dst.push(BinaryRun {
                        y: cy as u32,
                        start_x: run_start as u32,
                        end_x: run_end as u32,
                    });
                }
            }
        }

        FastCellGridActiveCellRunReport {
            active_cells,
            runs: dst.len(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cell_active(
        &self,
        args: &FastCellGridActiveCellRunArgs<'_>,
        cx: usize,
        cy: usize,
        shift: usize,
        tw: usize,
        tya: usize,
        shifted_tw: usize,
        tyb: usize,
        threshold_u32: u32,
    ) -> bool {
        let width = args.width;
        let height = args.height;
        let x0 = cx * shift;
        let y0 = cy * shift;
        let txa = min(x0 / self.config.mask_tile, tw - 1);
        let txb = min((x0 + shift) / self.config.mask_tile, shifted_tw - 1);
        let a_index = tya * tw + txa;
        let b_index = tyb * shifted_tw + txb;
        let a_bg = args.tile_backgrounds[a_index];
        let b_bg = args.shifted_backgrounds[b_index];
        if args.tile_ranges[a_index] < self.config.min_range
            || args.shifted_ranges[b_index] < self.config.min_range
            || a_bg < threshold_u32
            || b_bg < threshold_u32
        {
            return false;
        }
        let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
        if args.tile_mins[a_index] > cutoff || args.shifted_mins[b_index] > cutoff {
            return false;
        }
        self.config.min_dark_pixels == 0
            || threshold_rect_reaches_min(
                args.luma,
                width,
                x0,
                min(x0 + shift, width),
                y0,
                min(y0 + shift, height),
                cutoff,
                self.config.min_dark_pixels,
            )
    }
}

impl TraceFastCellGridActiveCellRunBuilder {
    pub fn new(config: TraceFastCellGridActiveCellRunConfig) -> EidosResult<Self> {
        Ok(Self {
            active_run: FastCellGridActiveCellRunBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> TraceFastCellGridActiveCellRunConfig {
        self.active_run.config()
    }

    pub fn build_into(
        &self,
        args: TraceFastCellGridActiveCellRunArgs<'_>,
        scratch: &mut TraceFastCellGridActiveCellRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> TraceFastCellGridActiveCellRunReport {
        self.active_run
            .build_into(args, &mut scratch.active_run, dst)
    }
}

impl TraceFastCellGridActiveCellRunCleaner {
    pub fn new(config: TraceFastCellGridActiveCellRunCleanConfig) -> EidosResult<Self> {
        Ok(Self {
            builder: TraceFastCellGridActiveCellRunBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> TraceFastCellGridActiveCellRunCleanConfig {
        self.builder.config()
    }

    pub fn build_into(
        &self,
        args: TraceFastCellGridActiveCellRunCleanArgs<'_>,
        scratch: &mut TraceFastCellGridActiveCellRunCleanScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> TraceFastCellGridActiveCellRunCleanReport {
        self.builder.build_into(args, scratch, dst)
    }
}

impl Default for FastCellGridActiveCellRunBuilder {
    fn default() -> Self {
        Self::new(FastCellGridActiveCellRunConfig::default())
            .expect("default fast cell grid active cell run config should be valid")
    }
}

impl Default for TraceFastCellGridActiveCellRunBuilder {
    fn default() -> Self {
        Self::new(TraceFastCellGridActiveCellRunConfig::default())
            .expect("default trace fast cell grid active cell run config should be valid")
    }
}

impl Default for TraceFastCellGridActiveCellRunCleaner {
    fn default() -> Self {
        Self::new(TraceFastCellGridActiveCellRunCleanConfig::default())
            .expect("default trace fast cell grid active cell run clean config should be valid")
    }
}

impl FastCellGridActiveCellComponentBuilder {
    pub fn new(config: FastCellGridActiveCellComponentConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> FastCellGridActiveCellComponentConfig {
        self.config
    }

    pub fn build_into(
        &self,
        args: FastCellGridActiveCellComponentArgs<'_>,
        scratch: &mut FastCellGridActiveCellComponentScratch,
    ) -> EidosResult<FastCellGridActiveCellComponentReport> {
        args.parent.clear();
        args.previous_runs.clear();
        args.current_runs.clear();
        args.component_runs.clear();
        args.touched_roots.clear();
        args.x0.clear();
        args.y0.clear();
        args.x1.clear();
        args.y1.clear();
        args.pixels.clear();

        let row_appender = ComponentRowRunOnlineAppender::new(ComponentRowRunOnlineAppendConfig {
            merge_gap: self.config.merge_gap,
            touching_merges: self.config.touching_merges,
        });
        let mut current_row = None;
        let mut previous_start = 0usize;
        for run in args.cell_runs.iter().copied() {
            let y = run.y as usize;
            let x0 = run.start_x as usize;
            let x1 = run.end_x as usize;
            if x0 >= x1 || y >= args.cells_y {
                continue;
            }
            if current_row != Some(y) {
                if let Some(previous_row) = current_row {
                    args.previous_runs.clear();
                    std::mem::swap(args.previous_runs, args.current_runs);
                    if y > previous_row.saturating_add(1) {
                        args.previous_runs.clear();
                    }
                }
                args.current_runs.clear();
                previous_start = 0;
                current_row = Some(y);
            }
            let report = row_appender.append(
                ComponentRowRunOnlineAppendArgs {
                    x0,
                    x1: x1.min(args.cells_x),
                    previous_runs: args.previous_runs.as_slice(),
                    current_runs: args.current_runs,
                    previous_start: &mut previous_start,
                    parent: args.parent,
                },
                &mut scratch.row_append,
            )?;
            if report.appended {
                args.component_runs.push(ComponentRunRecord {
                    y: y as u16,
                    x0: x0 as u16,
                    x1: x1.min(args.cells_x) as u16,
                    label: report.label as u32,
                });
            }
        }
        if current_row.is_some() {
            args.previous_runs.clear();
            std::mem::swap(args.previous_runs, args.current_runs);
        }

        let labels = args.parent.len();
        if labels == 0 {
            return Ok(FastCellGridActiveCellComponentReport {
                input_run_count: args.cell_runs.len(),
                ..FastCellGridActiveCellComponentReport::default()
            });
        }

        args.x0.resize(labels, args.cells_x);
        args.y0.resize(labels, args.cells_y);
        args.x1.resize(labels, 0);
        args.y1.resize(labels, 0);
        args.pixels.resize(labels, 0);
        scratch.seen_roots.resize(labels, 0);
        scratch.seen_roots[..labels].fill(0);

        for run in args.component_runs.iter_mut() {
            let root = component_label_find_compress(args.parent, run.label as usize);
            run.label = root as u32;
            let run_y = run.y as usize;
            let run_x0 = run.x0 as usize;
            let run_x1 = run.x1 as usize;
            if scratch.seen_roots[root] == 0 {
                scratch.seen_roots[root] = 1;
                args.touched_roots.push(root);
            }
            args.x0[root] = args.x0[root].min(run_x0);
            args.y0[root] = args.y0[root].min(run_y);
            args.x1[root] = args.x1[root].max(run_x1);
            args.y1[root] = args.y1[root].max(run_y.saturating_add(1));
            args.pixels[root] = args.pixels[root]
                .saturating_add(run_x1.saturating_sub(run_x0).saturating_mul(args.cell_area));
        }

        Ok(FastCellGridActiveCellComponentReport {
            input_run_count: args.cell_runs.len(),
            component_run_count: args.component_runs.len(),
            label_count: labels,
            touched_root_count: args.touched_roots.len(),
        })
    }
}

impl FastCellGridActiveCellComponentCleaner {
    pub fn new(config: FastCellGridActiveCellComponentCleanConfig) -> Self {
        Self {
            builder: FastCellGridActiveCellComponentBuilder::new(config),
        }
    }

    pub fn config(&self) -> FastCellGridActiveCellComponentCleanConfig {
        self.builder.config()
    }

    pub fn build_into(
        &self,
        args: FastCellGridActiveCellComponentCleanArgs<'_>,
        scratch: &mut FastCellGridActiveCellComponentCleanScratch,
    ) -> EidosResult<FastCellGridActiveCellComponentCleanReport> {
        self.builder.build_into(args, scratch)
    }
}

impl Default for FastCellGridActiveCellComponentBuilder {
    fn default() -> Self {
        Self::new(FastCellGridActiveCellComponentConfig::default())
    }
}

impl Default for FastCellGridActiveCellComponentCleaner {
    fn default() -> Self {
        Self::new(FastCellGridActiveCellComponentCleanConfig::default())
    }
}

impl FastCellGridSelectedCellExactRunBuilder {
    pub fn new(config: FastCellGridSelectedCellExactRunConfig) -> EidosResult<Self> {
        if config.mask_tile == 0 || config.mask_tile % 2 != 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fast cell grid selected cell exact run mask tile configuration is invalid",
            });
        }
        Ok(Self { config })
    }

    pub fn config(&self) -> FastCellGridSelectedCellExactRunConfig {
        self.config
    }

    pub fn build_into(
        &self,
        args: FastCellGridSelectedCellExactRunArgs<'_>,
        _scratch: &mut FastCellGridSelectedCellExactRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> FastCellGridSelectedCellExactRunReport {
        dst.clear();
        let width = args.width;
        let height = args.height;
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return FastCellGridSelectedCellExactRunReport::default();
        }
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return FastCellGridSelectedCellExactRunReport::default();
        }

        let mut cells = 0usize;
        for cell_run in args.cell_runs {
            let cy = cell_run.y as usize;
            let y0 = cy.saturating_mul(shift).min(height);
            let y1 = cy.saturating_add(1).saturating_mul(shift).min(height);
            if y0 >= y1 {
                continue;
            }
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            let cell_x0 = cell_run.start_x as usize;
            let cell_x1 = cell_run.end_x as usize;
            for y in y0..y1 {
                for cx in cell_x0..cell_x1 {
                    let Some(cutoff) = self.cell_cutoff(&args, cx, shift, tw, tya, shifted_tw, tyb)
                    else {
                        continue;
                    };
                    let x0 = cx.saturating_mul(shift).min(width);
                    let x1 = cx.saturating_add(1).saturating_mul(shift).min(width);
                    if x0 >= x1 {
                        continue;
                    }
                    if x1.saturating_sub(x0) == 16 {
                        let mut bits = bitmask16_le_u8_at(args.luma, width, x0, y, cutoff);
                        while bits != 0 {
                            let start = bits.trailing_zeros() as usize;
                            let shifted = bits >> start;
                            let len = (!shifted).trailing_zeros() as usize;
                            let end = (start + len).min(16);
                            push_or_extend_run(dst, y, x0 + start, x0 + end);
                            bits &= bits.wrapping_add(1u16 << start);
                        }
                    } else {
                        let row = y * width;
                        let mut x = x0;
                        while x < x1 {
                            while x < x1 && args.luma[row + x] > cutoff {
                                x += 1;
                            }
                            let run_start = x;
                            while x < x1 && args.luma[row + x] <= cutoff {
                                x += 1;
                            }
                            if run_start < x {
                                push_or_extend_run(dst, y, run_start, x);
                            }
                        }
                    }
                }
            }
            cells = cells.saturating_add(cell_x1.saturating_sub(cell_x0));
        }

        FastCellGridSelectedCellExactRunReport {
            cells,
            runs: dst.len(),
        }
    }

    pub fn build_row_major_into(
        &self,
        args: FastCellGridSelectedCellExactRunArgs<'_>,
        scratch: &mut FastCellGridSelectedCellExactRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> FastCellGridSelectedCellExactRunReport {
        dst.clear();
        let width = args.width;
        let height = args.height;
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return FastCellGridSelectedCellExactRunReport::default();
        }
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return FastCellGridSelectedCellExactRunReport::default();
        }

        let mut cells = 0usize;
        let cell_rows = height.div_ceil(shift);
        let mut run_index = 0usize;
        for cy in 0..cell_rows {
            while run_index < args.cell_runs.len() && args.cell_runs[run_index].y < cy as u32 {
                run_index += 1;
            }
            let row_start = run_index;
            let mut row_end = row_start;
            while row_end < args.cell_runs.len() && args.cell_runs[row_end].y == cy as u32 {
                row_end += 1;
            }
            if row_start == row_end {
                continue;
            }

            let y0 = cy.saturating_mul(shift).min(height);
            let y1 = cy.saturating_add(1).saturating_mul(shift).min(height);
            if y0 >= y1 {
                continue;
            }
            for cell_run in args.cell_runs[row_start..row_end].iter().copied() {
                cells = cells.saturating_add(
                    (cell_run.end_x as usize).saturating_sub(cell_run.start_x as usize),
                );
            }
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            scratch.row_cells.clear();
            for cell_run in args.cell_runs[row_start..row_end].iter().copied() {
                let cell_x0 = cell_run.start_x as usize;
                let cell_x1 = cell_run.end_x as usize;
                for cx in cell_x0..cell_x1 {
                    let Some(cutoff) = self.cell_cutoff(&args, cx, shift, tw, tya, shifted_tw, tyb)
                    else {
                        continue;
                    };
                    let x0 = cx.saturating_mul(shift).min(width);
                    let x1 = cx.saturating_add(1).saturating_mul(shift).min(width);
                    if x0 < x1 {
                        scratch.row_cells.push(FastCellGridSelectedCell {
                            x0: x0 as u16,
                            x1: x1 as u16,
                            cutoff,
                        });
                    }
                }
            }
            for y in y0..y1 {
                for cell in scratch.row_cells.iter().copied() {
                    let x0 = cell.x0 as usize;
                    let x1 = cell.x1 as usize;
                    let cutoff = cell.cutoff;
                    if x1.saturating_sub(x0) == 16 {
                        let mut bits = bitmask16_le_u8_at(args.luma, width, x0, y, cutoff);
                        while bits != 0 {
                            let start = bits.trailing_zeros() as usize;
                            let shifted = bits >> start;
                            let len = (!shifted).trailing_zeros() as usize;
                            let end = (start + len).min(16);
                            push_or_extend_run(dst, y, x0 + start, x0 + end);
                            bits &= bits.wrapping_add(1u16 << start);
                        }
                    } else {
                        let row = y * width;
                        let mut x = x0;
                        while x < x1 {
                            while x < x1 && args.luma[row + x] > cutoff {
                                x += 1;
                            }
                            let run_start = x;
                            while x < x1 && args.luma[row + x] <= cutoff {
                                x += 1;
                            }
                            if run_start < x {
                                push_or_extend_run(dst, y, run_start, x);
                            }
                        }
                    }
                }
            }
            run_index = row_end;
        }

        FastCellGridSelectedCellExactRunReport {
            cells,
            runs: dst.len(),
        }
    }

    pub fn build_row_major_component_runs_into(
        &self,
        args: FastCellGridSelectedCellExactRunArgs<'_>,
        scratch: &mut FastCellGridSelectedCellExactRunScratch,
        dst_runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
    ) -> (FastCellGridSelectedCellExactRunReport, usize) {
        dst_runs.clear();
        row_offsets.clear();
        let width = args.width;
        let height = args.height;
        row_offsets.resize(height.saturating_add(1), 0);
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return (FastCellGridSelectedCellExactRunReport::default(), 0);
        }
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return (FastCellGridSelectedCellExactRunReport::default(), 0);
        }

        let mut cells = 0usize;
        let mut mask_pixels = 0usize;
        let cell_rows = height.div_ceil(shift);
        let mut run_index = 0usize;
        let mut row_written = 0usize;
        for cy in 0..cell_rows {
            while row_written < cy.saturating_mul(shift).min(height) {
                row_offsets[row_written] = dst_runs.len();
                row_offsets[row_written + 1] = dst_runs.len();
                row_written += 1;
            }
            while run_index < args.cell_runs.len() && args.cell_runs[run_index].y < cy as u32 {
                run_index += 1;
            }
            let row_start = run_index;
            let mut row_end = row_start;
            while row_end < args.cell_runs.len() && args.cell_runs[row_end].y == cy as u32 {
                row_end += 1;
            }
            let y0 = cy.saturating_mul(shift).min(height);
            let y1 = cy.saturating_add(1).saturating_mul(shift).min(height);
            if row_start == row_end || y0 >= y1 {
                while row_written < y1 {
                    row_offsets[row_written] = dst_runs.len();
                    row_offsets[row_written + 1] = dst_runs.len();
                    row_written += 1;
                }
                run_index = row_end;
                continue;
            }

            for cell_run in args.cell_runs[row_start..row_end].iter().copied() {
                cells = cells.saturating_add(
                    (cell_run.end_x as usize).saturating_sub(cell_run.start_x as usize),
                );
            }
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            scratch.row_cells.clear();
            for cell_run in args.cell_runs[row_start..row_end].iter().copied() {
                let cell_x0 = cell_run.start_x as usize;
                let cell_x1 = cell_run.end_x as usize;
                for cx in cell_x0..cell_x1 {
                    let Some(cutoff) = self.cell_cutoff(&args, cx, shift, tw, tya, shifted_tw, tyb)
                    else {
                        continue;
                    };
                    let x0 = cx.saturating_mul(shift).min(width);
                    let x1 = cx.saturating_add(1).saturating_mul(shift).min(width);
                    if x0 < x1 {
                        scratch.row_cells.push(FastCellGridSelectedCell {
                            x0: x0 as u16,
                            x1: x1 as u16,
                            cutoff,
                        });
                    }
                }
            }
            for y in y0..y1 {
                row_offsets[y] = dst_runs.len();
                let mut pending: Option<(usize, usize)> = None;
                for cell in scratch.row_cells.iter().copied() {
                    let x0 = cell.x0 as usize;
                    let x1 = cell.x1 as usize;
                    let cutoff = cell.cutoff;
                    if x1.saturating_sub(x0) == 16 {
                        let mut bits = bitmask16_le_u8_at(args.luma, width, x0, y, cutoff);
                        while bits != 0 {
                            let start = bits.trailing_zeros() as usize;
                            let shifted = bits >> start;
                            let len = (!shifted).trailing_zeros() as usize;
                            let end = (start + len).min(16);
                            append_component_run_interval(
                                dst_runs,
                                y,
                                x0 + start,
                                x0 + end,
                                &mut pending,
                                &mut mask_pixels,
                            );
                            bits &= bits.wrapping_add(1u16 << start);
                        }
                    } else {
                        let row = y * width;
                        let mut x = x0;
                        while x < x1 {
                            while x < x1 && args.luma[row + x] > cutoff {
                                x += 1;
                            }
                            let run_start = x;
                            while x < x1 && args.luma[row + x] <= cutoff {
                                x += 1;
                            }
                            if run_start < x {
                                append_component_run_interval(
                                    dst_runs,
                                    y,
                                    run_start,
                                    x,
                                    &mut pending,
                                    &mut mask_pixels,
                                );
                            }
                        }
                    }
                }
                flush_component_run_interval(dst_runs, y, &mut pending, &mut mask_pixels);
                row_offsets[y + 1] = dst_runs.len();
                row_written = y + 1;
            }
            run_index = row_end;
        }
        while row_written < height {
            row_offsets[row_written] = dst_runs.len();
            row_offsets[row_written + 1] = dst_runs.len();
            row_written += 1;
        }

        (
            FastCellGridSelectedCellExactRunReport {
                cells,
                runs: dst_runs.len(),
            },
            mask_pixels,
        )
    }

    pub fn build_row_major_component_runs_with_row_callback_into<F>(
        &self,
        args: FastCellGridSelectedCellExactRunArgs<'_>,
        scratch: &mut FastCellGridSelectedCellExactRunScratch,
        dst_runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
        mut row_callback: F,
    ) -> EidosResult<(FastCellGridSelectedCellExactRunReport, usize)>
    where
        F: FnMut(usize, &mut [ComponentRunRecord], &[usize]) -> EidosResult<()>,
    {
        dst_runs.clear();
        row_offsets.clear();
        let width = args.width;
        let height = args.height;
        row_offsets.resize(height.saturating_add(1), 0);
        if width == 0 || height == 0 || args.luma.len() < width.saturating_mul(height) {
            return Ok((FastCellGridSelectedCellExactRunReport::default(), 0));
        }
        let mask_tile = self.config.mask_tile;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let regular_tiles = tw.saturating_mul(th);
        let shifted_tiles = shifted_tw.saturating_mul(shifted_th);
        if args.tile_backgrounds.len() < regular_tiles
            || args.tile_ranges.len() < regular_tiles
            || args.tile_mins.len() < regular_tiles
            || args.shifted_backgrounds.len() < shifted_tiles
            || args.shifted_ranges.len() < shifted_tiles
            || args.shifted_mins.len() < shifted_tiles
        {
            return Ok((FastCellGridSelectedCellExactRunReport::default(), 0));
        }

        let mut cells = 0usize;
        let mut mask_pixels = 0usize;
        let cell_rows = height.div_ceil(shift);
        let mut run_index = 0usize;
        let mut row_written = 0usize;
        for cy in 0..cell_rows {
            while row_written < cy.saturating_mul(shift).min(height) {
                row_offsets[row_written] = dst_runs.len();
                row_offsets[row_written + 1] = dst_runs.len();
                row_written += 1;
            }
            while run_index < args.cell_runs.len() && args.cell_runs[run_index].y < cy as u32 {
                run_index += 1;
            }
            let row_start = run_index;
            let mut row_end = row_start;
            while row_end < args.cell_runs.len() && args.cell_runs[row_end].y == cy as u32 {
                row_end += 1;
            }
            let y0 = cy.saturating_mul(shift).min(height);
            let y1 = cy.saturating_add(1).saturating_mul(shift).min(height);
            if row_start == row_end || y0 >= y1 {
                while row_written < y1 {
                    row_offsets[row_written] = dst_runs.len();
                    row_offsets[row_written + 1] = dst_runs.len();
                    row_written += 1;
                }
                run_index = row_end;
                continue;
            }

            for cell_run in args.cell_runs[row_start..row_end].iter().copied() {
                cells = cells.saturating_add(
                    (cell_run.end_x as usize).saturating_sub(cell_run.start_x as usize),
                );
            }
            let tya = min(y0 / mask_tile, th - 1);
            let tyb = min((y0 + shift) / mask_tile, shifted_th - 1);
            scratch.row_cells.clear();
            for cell_run in args.cell_runs[row_start..row_end].iter().copied() {
                let cell_x0 = cell_run.start_x as usize;
                let cell_x1 = cell_run.end_x as usize;
                for cx in cell_x0..cell_x1 {
                    let Some(cutoff) = self.cell_cutoff(&args, cx, shift, tw, tya, shifted_tw, tyb)
                    else {
                        continue;
                    };
                    let x0 = cx.saturating_mul(shift).min(width);
                    let x1 = cx.saturating_add(1).saturating_mul(shift).min(width);
                    if x0 < x1 {
                        scratch.row_cells.push(FastCellGridSelectedCell {
                            x0: x0 as u16,
                            x1: x1 as u16,
                            cutoff,
                        });
                    }
                }
            }
            for y in y0..y1 {
                row_offsets[y] = dst_runs.len();
                let mut pending: Option<(usize, usize)> = None;
                for cell in scratch.row_cells.iter().copied() {
                    let x0 = cell.x0 as usize;
                    let x1 = cell.x1 as usize;
                    let cutoff = cell.cutoff;
                    if x1.saturating_sub(x0) == 16 {
                        let mut bits = bitmask16_le_u8_at(args.luma, width, x0, y, cutoff);
                        while bits != 0 {
                            let start = bits.trailing_zeros() as usize;
                            let shifted = bits >> start;
                            let len = (!shifted).trailing_zeros() as usize;
                            let end = (start + len).min(16);
                            append_component_run_interval(
                                dst_runs,
                                y,
                                x0 + start,
                                x0 + end,
                                &mut pending,
                                &mut mask_pixels,
                            );
                            bits &= bits.wrapping_add(1u16 << start);
                        }
                    } else {
                        let row = y * width;
                        let mut x = x0;
                        while x < x1 {
                            while x < x1 && args.luma[row + x] > cutoff {
                                x += 1;
                            }
                            let run_start = x;
                            while x < x1 && args.luma[row + x] <= cutoff {
                                x += 1;
                            }
                            if run_start < x {
                                append_component_run_interval(
                                    dst_runs,
                                    y,
                                    run_start,
                                    x,
                                    &mut pending,
                                    &mut mask_pixels,
                                );
                            }
                        }
                    }
                }
                flush_component_run_interval(dst_runs, y, &mut pending, &mut mask_pixels);
                row_offsets[y + 1] = dst_runs.len();
                row_written = y + 1;
                if row_offsets[y] != row_offsets[y + 1] {
                    row_callback(y, dst_runs.as_mut_slice(), row_offsets.as_slice())?;
                }
            }
            run_index = row_end;
        }
        while row_written < height {
            row_offsets[row_written] = dst_runs.len();
            row_offsets[row_written + 1] = dst_runs.len();
            row_written += 1;
        }

        Ok((
            FastCellGridSelectedCellExactRunReport {
                cells,
                runs: dst_runs.len(),
            },
            mask_pixels,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn cell_cutoff(
        &self,
        args: &FastCellGridSelectedCellExactRunArgs<'_>,
        cx: usize,
        shift: usize,
        tw: usize,
        tya: usize,
        shifted_tw: usize,
        tyb: usize,
    ) -> Option<u8> {
        let x0 = cx * shift;
        let txa = min(x0 / self.config.mask_tile, tw - 1);
        let txb = min((x0 + shift) / self.config.mask_tile, shifted_tw - 1);
        let a_index = tya * tw + txa;
        let b_index = tyb * shifted_tw + txb;
        let a_bg = args.tile_backgrounds[a_index];
        let b_bg = args.shifted_backgrounds[b_index];
        let threshold_u32 = u32::from(self.config.threshold);
        if args.tile_ranges[a_index] < self.config.min_range
            || args.shifted_ranges[b_index] < self.config.min_range
            || a_bg < threshold_u32
            || b_bg < threshold_u32
        {
            return None;
        }
        let cutoff = min(a_bg - threshold_u32, b_bg - threshold_u32).min(255) as u8;
        if args.tile_mins[a_index] > cutoff || args.shifted_mins[b_index] > cutoff {
            return None;
        }
        Some(cutoff)
    }
}

fn append_component_run_interval(
    dst_runs: &mut Vec<ComponentRunRecord>,
    y: usize,
    x0: usize,
    x1: usize,
    pending: &mut Option<(usize, usize)>,
    mask_pixels: &mut usize,
) {
    if x0 >= x1 {
        return;
    }
    match *pending {
        Some((start, end)) if x0 <= end => {
            *pending = Some((start, end.max(x1)));
        }
        Some((start, end)) => {
            flush_component_run(dst_runs, y, start, end, mask_pixels);
            *pending = Some((x0, x1));
        }
        None => *pending = Some((x0, x1)),
    }
}

fn flush_component_run_interval(
    dst_runs: &mut Vec<ComponentRunRecord>,
    y: usize,
    pending: &mut Option<(usize, usize)>,
    mask_pixels: &mut usize,
) {
    if let Some((start, end)) = pending.take() {
        flush_component_run(dst_runs, y, start, end, mask_pixels);
    }
}

fn flush_component_run(
    dst_runs: &mut Vec<ComponentRunRecord>,
    y: usize,
    x0: usize,
    x1: usize,
    mask_pixels: &mut usize,
) {
    if x0 >= x1 {
        return;
    }
    *mask_pixels = mask_pixels.saturating_add(x1.saturating_sub(x0));
    dst_runs.push(ComponentRunRecord {
        y: y as u16,
        x0: x0 as u16,
        x1: x1 as u16,
        label: 0,
    });
}

impl TraceFastCellGridSelectedCellExactRunBuilder {
    pub fn new(config: TraceFastCellGridSelectedCellExactRunConfig) -> EidosResult<Self> {
        Ok(Self {
            selected_exact_run: FastCellGridSelectedCellExactRunBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> TraceFastCellGridSelectedCellExactRunConfig {
        self.selected_exact_run.config()
    }

    pub fn build_into(
        &self,
        args: TraceFastCellGridSelectedCellExactRunArgs<'_>,
        scratch: &mut TraceFastCellGridSelectedCellExactRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> TraceFastCellGridSelectedCellExactRunReport {
        self.selected_exact_run
            .build_into(args, &mut scratch.selected_exact_run, dst)
    }

    pub fn build_row_major_into(
        &self,
        args: TraceFastCellGridSelectedCellExactRunArgs<'_>,
        scratch: &mut TraceFastCellGridSelectedCellExactRunScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> TraceFastCellGridSelectedCellExactRunReport {
        self.selected_exact_run
            .build_row_major_into(args, &mut scratch.selected_exact_run, dst)
    }

    pub fn build_row_major_component_runs_into(
        &self,
        args: TraceFastCellGridSelectedCellExactRunArgs<'_>,
        scratch: &mut TraceFastCellGridSelectedCellExactRunScratch,
        dst_runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
    ) -> (TraceFastCellGridSelectedCellExactRunReport, usize) {
        self.selected_exact_run.build_row_major_component_runs_into(
            args,
            &mut scratch.selected_exact_run,
            dst_runs,
            row_offsets,
        )
    }
}

impl TraceFastCellGridSelectedCellExactRunCleaner {
    pub fn new(config: TraceFastCellGridSelectedCellExactRunCleanConfig) -> EidosResult<Self> {
        Ok(Self {
            builder: TraceFastCellGridSelectedCellExactRunBuilder::new(config)?,
        })
    }

    pub fn config(&self) -> TraceFastCellGridSelectedCellExactRunCleanConfig {
        self.builder.config()
    }

    pub fn build_into(
        &self,
        args: TraceFastCellGridSelectedCellExactRunCleanArgs<'_>,
        scratch: &mut TraceFastCellGridSelectedCellExactRunCleanScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> TraceFastCellGridSelectedCellExactRunCleanReport {
        self.builder.build_into(args, scratch, dst)
    }

    pub fn build_row_major_into(
        &self,
        args: TraceFastCellGridSelectedCellExactRunCleanArgs<'_>,
        scratch: &mut TraceFastCellGridSelectedCellExactRunCleanScratch,
        dst: &mut Vec<BinaryRun>,
    ) -> TraceFastCellGridSelectedCellExactRunCleanReport {
        self.builder.build_row_major_into(args, scratch, dst)
    }

    pub fn build_row_major_component_runs_into(
        &self,
        args: TraceFastCellGridSelectedCellExactRunCleanArgs<'_>,
        scratch: &mut TraceFastCellGridSelectedCellExactRunCleanScratch,
        dst_runs: &mut Vec<ComponentRunRecord>,
        row_offsets: &mut Vec<usize>,
    ) -> (TraceFastCellGridSelectedCellExactRunCleanReport, usize) {
        self.builder
            .build_row_major_component_runs_into(args, scratch, dst_runs, row_offsets)
    }
}

impl Default for FastCellGridSelectedCellExactRunBuilder {
    fn default() -> Self {
        Self::new(FastCellGridSelectedCellExactRunConfig::default())
            .expect("default fast cell grid selected cell exact run config should be valid")
    }
}

impl Default for TraceFastCellGridSelectedCellExactRunCleaner {
    fn default() -> Self {
        Self::new(TraceFastCellGridSelectedCellExactRunCleanConfig::default())
            .expect("default trace fast cell grid selected exact run clean config should be valid")
    }
}

impl Default for TraceFastCellGridSelectedCellExactRunBuilder {
    fn default() -> Self {
        Self::new(TraceFastCellGridSelectedCellExactRunConfig::default())
            .expect("default trace fast cell grid selected cell exact run config should be valid")
    }
}

fn resize_clear<T: Copy>(values: &mut Vec<T>, len: usize, value: T) {
    values.resize(len, value);
    values.fill(value);
}

fn component_roi_prefilter(
    bbox: HalfOpenBoxU,
    bbox_area: usize,
    frame_width: usize,
    frame_height: usize,
    min_bbox_area: usize,
) -> bool {
    if bbox_area < min_bbox_area {
        return false;
    }
    let center_x = (bbox.x0 + bbox.x1) as f32 * 0.5;
    let center_y = (bbox.y0 + bbox.y1) as f32 * 0.5;
    let width = frame_width as f32;
    let height = frame_height as f32;
    if center_y > height * 0.85 && bbox_area < 20_000 {
        return false;
    }
    if center_x < width * 0.15 && center_y < height * 0.12 && bbox_area < 3_000 {
        return false;
    }
    if bbox.x1 >= frame_width && center_x > width * 0.94 && bbox_area < 8_000 {
        return false;
    }
    true
}

fn roi_area(roi: HalfOpenBoxU) -> usize {
    roi.x1
        .saturating_sub(roi.x0)
        .saturating_mul(roi.y1.saturating_sub(roi.y0))
}

#[allow(clippy::too_many_arguments)]
fn emit_fast_cell_count_run_for_cell(
    gray: &[u8],
    width: usize,
    count_tile: usize,
    count_cols: usize,
    shift: usize,
    x0: usize,
    x1: usize,
    y: usize,
    cutoff: u8,
    scratch: &mut FastCellGridMaskScratch,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    if x1.saturating_sub(x0) == shift && shift == 16 && count_tile == 8 {
        let (left, right) = append_count16_row_runs_le_u8(gray, width, x0, y, cutoff, runs);
        let base = (y / count_tile) * count_cols + x0 / count_tile;
        if base + 1 < scratch.count_grid.len() {
            scratch.count_grid[base] = scratch.count_grid[base].saturating_add(left);
            scratch.count_grid[base + 1] = scratch.count_grid[base + 1].saturating_add(right);
        }
        usize::from(left) + usize::from(right)
    } else {
        append_count_partial_row_runs_le_u8(
            gray,
            width,
            x0,
            x1,
            y,
            cutoff,
            runs,
            &mut scratch.count_grid,
            count_cols,
            count_tile,
        )
    }
}

fn fast_cell_grid_active_index_emit_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE
        .get_or_init(|| env_bool_local_fast_cell_grid("FASTEDGE_FAST_CELL_GRID_ACTIVE_INDEX_EMIT"))
}

fn fast_cell_grid_skip_inactive_blocks_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        env_bool_local_fast_cell_grid("FASTEDGE_FAST_CELL_GRID_SKIP_INACTIVE_BLOCKS")
    })
}

#[cfg_attr(not(target_arch = "aarch64"), allow(dead_code))]
fn fast_cell_grid_bitmask16_neon_enabled() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| env_bool_local_fast_cell_grid("FASTEDGE_FAST_CELL_GRID_BITMASK16_NEON"))
}

fn env_bool_local_fast_cell_grid(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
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

fn find_root(parent: &mut [usize], index: usize) -> usize {
    let current = parent[index];
    if current == index {
        return index;
    }
    let root = find_root(parent, current);
    parent[index] = root;
    root
}

#[allow(clippy::too_many_arguments)]
fn union_new_label_min_root_with_stats(
    parent: &mut [usize],
    x0: &mut [usize],
    y0: &mut [usize],
    x1: &mut [usize],
    y1: &mut [usize],
    pixels: &mut [usize],
    root: usize,
    prev_label: usize,
) -> usize {
    let a = find_root(parent, root);
    let b = find_root(parent, prev_label);
    if a == b {
        return a;
    }
    let (keep, drop) = if a < b { (a, b) } else { (b, a) };
    parent[drop] = keep;
    x0[keep] = x0[keep].min(x0[drop]);
    y0[keep] = y0[keep].min(y0[drop]);
    x1[keep] = x1[keep].max(x1[drop]);
    y1[keep] = y1[keep].max(y1[drop]);
    pixels[keep] = pixels[keep].saturating_add(pixels[drop]);
    pixels[drop] = 0;
    keep
}

#[allow(clippy::too_many_arguments)]
fn threshold_rect_reaches_min(
    gray: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    cutoff: u8,
    min_dark_pixels: usize,
) -> bool {
    ThresholdRectCounter::new(ThresholdRectCountConfig {
        min_count: Some(min_dark_pixels),
    })
    .count(
        ThresholdRectCountArgs {
            gray,
            stride,
            x0,
            x1,
            y0,
            y1,
            cutoff,
        },
        &mut ThresholdRectCountScratch::default(),
    )
    .reached_min_count
}

#[allow(clippy::too_many_arguments)]
fn push_pending_binary_interval(
    dst: &mut Vec<BinaryRun>,
    y: usize,
    x0: usize,
    x1: usize,
    gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    if x0 >= x1 {
        return;
    }
    if *pending_valid && pending_x1.saturating_add(gap) >= x0 {
        *pending_x1 = (*pending_x1).max(x1);
        return;
    }
    flush_pending_binary_run(dst, y, pending_valid, pending_x0, pending_x1);
    *pending_valid = true;
    *pending_x0 = x0;
    *pending_x1 = x1;
}

fn flush_pending_binary_run(
    dst: &mut Vec<BinaryRun>,
    y: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    if *pending_valid {
        if y <= u32::MAX as usize && *pending_x1 <= u32::MAX as usize {
            dst.push(BinaryRun {
                y: y as u32,
                start_x: *pending_x0 as u32,
                end_x: *pending_x1 as u32,
            });
        }
        *pending_valid = false;
    }
}

#[allow(clippy::too_many_arguments)]
fn push_bitmask16_binary_intervals(
    dst: &mut Vec<BinaryRun>,
    y: usize,
    x0: usize,
    mut bits: u16,
    gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    if bits == 0 {
        return;
    }
    if bits == 0xffff {
        push_pending_binary_interval(
            dst,
            y,
            x0,
            x0 + 16,
            gap,
            pending_valid,
            pending_x0,
            pending_x1,
        );
        return;
    }
    while bits != 0 {
        let start = bits.trailing_zeros() as usize;
        let shifted = bits >> start;
        let len = (!shifted).trailing_zeros() as usize;
        let end = (start + len).min(16);
        push_pending_binary_interval(
            dst,
            y,
            x0 + start,
            x0 + end,
            gap,
            pending_valid,
            pending_x0,
            pending_x1,
        );
        bits &= bits.wrapping_add(1u16 << start);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_partial_binary_intervals_le_u8(
    gray: &[u8],
    stride: usize,
    dst: &mut Vec<BinaryRun>,
    y: usize,
    x0: usize,
    x1: usize,
    cutoff: u8,
    gap: usize,
    pending_valid: &mut bool,
    pending_x0: &mut usize,
    pending_x1: &mut usize,
) {
    let row = y * stride;
    let mut x = x0;
    while x < x1 {
        while x < x1 && gray[row + x] > cutoff {
            x += 1;
        }
        let run_start = x;
        while x < x1 && gray[row + x] <= cutoff {
            x += 1;
        }
        if run_start < x {
            push_pending_binary_interval(
                dst,
                y,
                run_start,
                x,
                gap,
                pending_valid,
                pending_x0,
                pending_x1,
            );
        }
    }
}

#[inline(always)]
#[allow(unsafe_code)]
fn bitmask16_le_u8_at(gray: &[u8], stride: usize, x0: usize, y: usize, cutoff: u8) -> u16 {
    let row = y * stride + x0;
    #[cfg(target_arch = "aarch64")]
    {
        if fast_cell_grid_bitmask16_neon_enabled() {
            return unsafe { bitmask16_le_u8_at_neon(gray, row, cutoff) };
        }
    }
    bitmask16_le_u8_at_scalar(gray, row, cutoff)
}

#[inline(always)]
fn bitmask16_le_u8_at_scalar(gray: &[u8], row: usize, cutoff: u8) -> u16 {
    let mut bits = 0u16;
    for dx in 0..16 {
        bits |= u16::from(gray[row + dx] <= cutoff) << dx;
    }
    bits
}

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
#[inline(always)]
unsafe fn bitmask16_le_u8_at_neon(gray: &[u8], row: usize, cutoff: u8) -> u16 {
    use std::arch::aarch64::*;

    let values = unsafe { vld1q_u8(gray.as_ptr().add(row)) };
    let maskv = unsafe { vcleq_u8(values, vdupq_n_u8(cutoff)) };
    let weights8 = unsafe { vcreate_u8(0x8040_2010_0804_0201) };
    let weights = unsafe { vcombine_u8(weights8, weights8) };
    let masked = unsafe { vandq_u8(maskv, weights) };
    let lo = unsafe { vaddv_u8(vget_low_u8(masked)) } as u16;
    let hi = unsafe { vaddv_u8(vget_high_u8(masked)) } as u16;
    lo | (hi << 8)
}

fn smooth_backgrounds(src: &[u32], dst: &mut [u32], cols: usize, rows: usize, radius: usize) {
    if cols == 0 || rows == 0 {
        return;
    }
    for ty in 0..rows {
        let y0 = ty.saturating_sub(radius);
        let y1 = min(ty + radius, rows - 1);
        for tx in 0..cols {
            let x0 = tx.saturating_sub(radius);
            let x1 = min(tx + radius, cols - 1);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += src[yy * cols + xx];
                    n += 1;
                }
            }
            dst[ty * cols + tx] = (sum + n / 2) / n.max(1);
        }
    }
}

fn tile_stats_u8(
    src: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> (u32, u8, u8) {
    let mut sum = 0u32;
    let mut mn = u8::MAX;
    let mut mx = 0u8;
    for y in y0..y1 {
        for x in x0..x1 {
            let value = src[y * stride + x];
            sum += u32::from(value);
            mn = mn.min(value);
            mx = mx.max(value);
        }
    }
    (sum, mn, mx)
}

fn count16_quads_le_u8(gray: &[u8], stride: usize, x0: usize, y0: usize, cutoff: u8) -> [u8; 4] {
    let mut counts = [0u8; 4];
    for dy in 0..16 {
        let row = (y0 + dy) * stride;
        for dx in 0..16 {
            if gray[row + x0 + dx] <= cutoff {
                let index = usize::from(dy >= 8) * 2 + usize::from(dx >= 8);
                counts[index] = counts[index].saturating_add(1);
            }
        }
    }
    counts
}

fn count_le_u8(
    gray: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    cutoff: u8,
) -> u8 {
    let mut count = 0u8;
    for y in y0..y1 {
        let row = y * stride;
        for x in x0..x1 {
            count = count.saturating_add(u8::from(gray[row + x] <= cutoff));
        }
    }
    count
}

fn append_count16_row_runs_le_u8(
    gray: &[u8],
    stride: usize,
    x0: usize,
    y: usize,
    cutoff: u8,
    runs: &mut Vec<BinaryRun>,
) -> (u8, u8) {
    let row = y * stride;
    let mut left = 0u8;
    let mut right = 0u8;
    let mut dx = 0usize;
    while dx < 16 {
        while dx < 16 && gray[row + x0 + dx] > cutoff {
            dx += 1;
        }
        let run_start = dx;
        while dx < 16 && gray[row + x0 + dx] <= cutoff {
            if dx < 8 {
                left += 1;
            } else {
                right += 1;
            }
            dx += 1;
        }
        if run_start < dx {
            push_or_extend_run(runs, y, x0 + run_start, x0 + dx);
        }
    }
    (left, right)
}

#[allow(clippy::too_many_arguments)]
fn append_count_partial_row_runs_le_u8(
    gray: &[u8],
    stride: usize,
    x0: usize,
    x1: usize,
    y: usize,
    cutoff: u8,
    runs: &mut Vec<BinaryRun>,
    count_grid: &mut [u8],
    count_cols: usize,
    count_tile: usize,
) -> usize {
    let row = y * stride;
    let count_y = y / count_tile;
    let mut count = 0usize;
    let mut x = x0;
    while x < x1 {
        while x < x1 && gray[row + x] > cutoff {
            x += 1;
        }
        let run_start = x;
        while x < x1 && gray[row + x] <= cutoff {
            let count_x = x / count_tile;
            let index = count_y * count_cols + count_x;
            if index < count_grid.len() {
                count_grid[index] = count_grid[index].saturating_add(1);
            }
            count += 1;
            x += 1;
        }
        if run_start < x {
            push_or_extend_run(runs, y, run_start, x);
        }
    }
    count
}

fn push_or_extend_run(runs: &mut Vec<BinaryRun>, y: usize, x0: usize, x1: usize) {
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
    runs.push(BinaryRun {
        y: y as u32,
        start_x: x0 as u32,
        end_x: x1 as u32,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_zero_u8_blocks_lands_on_next_active_value() {
        let mut values = vec![0u8; 96];
        values[70] = 1;

        assert_eq!(skip_zero_u8_blocks(&values, 0), 70);
        assert_eq!(skip_zero_u8_blocks(&values, 32), 70);
        assert_eq!(skip_zero_u8_blocks(&values, 71), values.len());
    }

    #[test]
    fn emits_count_grid_and_runs_for_dark_cell() {
        let width = 32usize;
        let height = 32usize;
        let mut gray = vec![220u8; width * height];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * width + x] = 20;
            }
        }

        let builder = FastCellGridMaskBuilder::new(FastCellGridMaskConfig {
            threshold: 6,
            min_range: 12,
            ..FastCellGridMaskConfig::default()
        })
        .unwrap();
        let mut scratch = FastCellGridMaskScratch::default();
        let report = builder
            .build_counts_and_runs(&gray, width, height, &mut scratch)
            .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.count_cols, 4);
        assert_eq!(report.count_rows, 4);
        assert_eq!(scratch.count_grid[0], 64);
        assert_eq!(scratch.count_grid[1], 0);
        assert_eq!(scratch.count_grid[4], 0);
        assert_eq!(scratch.count_grid[5], 0);
        assert_eq!(scratch.runs.runs().len(), 8);
        assert_eq!(
            scratch.runs.runs()[0],
            BinaryRun {
                y: 0,
                start_x: 0,
                end_x: 8,
            }
        );
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestBinaryRun {
        y: u32,
        x0: u32,
        x1: u32,
    }

    impl BinaryRunEntry for TestBinaryRun {
        fn from_binary_run(run: BinaryRun) -> Self {
            Self {
                y: run.y,
                x0: run.start_x,
                x1: run.end_x,
            }
        }
    }

    #[test]
    fn publishes_fast_cell_grid_outputs_and_external_runs() {
        let width = 32usize;
        let height = 32usize;
        let mut gray = vec![220u8; width * height];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * width + x] = 20;
            }
        }

        let builder = FastCellGridMaskBuilder::new(FastCellGridMaskConfig {
            threshold: 6,
            min_range: 12,
            ..FastCellGridMaskConfig::default()
        })
        .unwrap();
        let mut source = FastCellGridMaskScratch::default();
        builder
            .build_counts_and_runs(&gray, width, height, &mut source)
            .unwrap();

        let mut tile_means = Vec::new();
        let mut tile_backgrounds = Vec::new();
        let mut tile_ranges = Vec::new();
        let mut tile_mins = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut count_grid = Vec::new();
        let mut runs: Vec<TestBinaryRun> = Vec::new();
        let mut row_offsets = Vec::new();

        let report = FastCellGridMaskPublisher::default().publish(
            FastCellGridMaskPublishArgs {
                source: &source,
                tile_means: &mut tile_means,
                tile_backgrounds: &mut tile_backgrounds,
                tile_ranges: &mut tile_ranges,
                tile_mins: &mut tile_mins,
                shifted_backgrounds: &mut shifted_backgrounds,
                shifted_ranges: &mut shifted_ranges,
                shifted_mins: &mut shifted_mins,
                count_grid: &mut count_grid,
                binary_runs: Some(&mut runs),
                row_offsets: Some(&mut row_offsets),
            },
            &mut FastCellGridMaskPublishScratch,
        );

        assert_eq!(report.run_count, 8);
        assert_eq!(report.row_offset_count, height + 1);
        assert_eq!(count_grid, source.count_grid);
        assert_eq!(tile_backgrounds, source.tile_backgrounds);
        assert_eq!(runs[0], TestBinaryRun { y: 0, x0: 0, x1: 8 });
        assert_eq!(row_offsets, source.runs.row_offsets());
    }

    #[test]
    fn build_publisher_publishes_counts_without_runs() {
        let width = 32usize;
        let height = 32usize;
        let mut gray = vec![220u8; width * height];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * width + x] = 20;
            }
        }

        let mut scratch = FastCellGridMaskBuildPublishScratch::default();
        let mut tile_means = Vec::new();
        let mut tile_backgrounds = Vec::new();
        let mut tile_ranges = Vec::new();
        let mut tile_mins = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut count_grid = Vec::new();

        let report = FastCellGridMaskBuildPublisher::new(FastCellGridMaskConfig {
            threshold: 6,
            min_range: 12,
            ..FastCellGridMaskConfig::default()
        })
        .unwrap()
        .build_publish::<BinaryRun>(
            FastCellGridMaskBuildPublishArgs {
                luma: &gray,
                width,
                height,
                tile_means: &mut tile_means,
                tile_backgrounds: &mut tile_backgrounds,
                tile_ranges: &mut tile_ranges,
                tile_mins: &mut tile_mins,
                shifted_backgrounds: &mut shifted_backgrounds,
                shifted_ranges: &mut shifted_ranges,
                shifted_mins: &mut shifted_mins,
                count_grid: &mut count_grid,
                binary_runs: None,
                row_offsets: None,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 0);
        assert_eq!(report.row_offset_count, 0);
        assert_eq!(count_grid, scratch.mask.count_grid);
        assert_eq!(tile_backgrounds, scratch.mask.tile_backgrounds);
        assert_eq!(count_grid[0], 64);
    }

    #[test]
    fn build_publisher_publishes_counts_and_runs() {
        let width = 32usize;
        let height = 32usize;
        let mut gray = vec![220u8; width * height];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * width + x] = 20;
            }
        }

        let mut scratch = FastCellGridMaskBuildPublishScratch::default();
        let mut tile_means = Vec::new();
        let mut tile_backgrounds = Vec::new();
        let mut tile_ranges = Vec::new();
        let mut tile_mins = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut count_grid = Vec::new();
        let mut runs = Vec::<TestBinaryRun>::new();
        let mut row_offsets = Vec::new();

        let report = FastCellGridMaskBuildPublisher::new(FastCellGridMaskConfig {
            threshold: 6,
            min_range: 12,
            ..FastCellGridMaskConfig::default()
        })
        .unwrap()
        .build_publish(
            FastCellGridMaskBuildPublishArgs {
                luma: &gray,
                width,
                height,
                tile_means: &mut tile_means,
                tile_backgrounds: &mut tile_backgrounds,
                tile_ranges: &mut tile_ranges,
                tile_mins: &mut tile_mins,
                shifted_backgrounds: &mut shifted_backgrounds,
                shifted_ranges: &mut shifted_ranges,
                shifted_mins: &mut shifted_mins,
                count_grid: &mut count_grid,
                binary_runs: Some(&mut runs),
                row_offsets: Some(&mut row_offsets),
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 8);
        assert_eq!(report.row_offset_count, height + 1);
        assert_eq!(runs[0], TestBinaryRun { y: 0, x0: 0, x1: 8 });
        assert_eq!(row_offsets, scratch.mask.runs.row_offsets());
        assert_eq!(count_grid, scratch.mask.count_grid);
    }

    #[test]
    fn trace_fast_cell_grid_build_publisher_publishes_counts_and_runs() {
        let width = 32usize;
        let height = 32usize;
        let mut gray = vec![220u8; width * height];
        for y in 0..8 {
            for x in 0..8 {
                gray[y * width + x] = 20;
            }
        }

        let mut scratch = TraceFastCellGridMaskBuildPublishScratch::default();
        let mut tile_means = Vec::new();
        let mut tile_backgrounds = Vec::new();
        let mut tile_ranges = Vec::new();
        let mut tile_mins = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut count_grid = Vec::new();
        let mut runs = Vec::<TestBinaryRun>::new();
        let mut row_offsets = Vec::new();

        let report =
            TraceFastCellGridMaskBuildPublisher::new(TraceFastCellGridMaskBuildPublishConfig {
                threshold: 6,
                min_range: 12,
                ..TraceFastCellGridMaskBuildPublishConfig::default()
            })
            .unwrap()
            .build_publish(
                TraceFastCellGridMaskBuildPublishArgs {
                    luma: &gray,
                    width,
                    height,
                    tile_means: &mut tile_means,
                    tile_backgrounds: &mut tile_backgrounds,
                    tile_ranges: &mut tile_ranges,
                    tile_mins: &mut tile_mins,
                    shifted_backgrounds: &mut shifted_backgrounds,
                    shifted_ranges: &mut shifted_ranges,
                    shifted_mins: &mut shifted_mins,
                    count_grid: &mut count_grid,
                    binary_runs: Some(&mut runs),
                    row_offsets: Some(&mut row_offsets),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 64);
        assert_eq!(report.run_count, 8);
        assert_eq!(report.row_offset_count, height + 1);
        assert_eq!(runs[0], TestBinaryRun { y: 0, x0: 0, x1: 8 });
        assert_eq!(count_grid[0], 64);
        assert_eq!(row_offsets.len(), height + 1);
    }

    #[test]
    fn builds_rois_from_cached_fast_cell_grids() {
        let width = 64usize;
        let height = 64usize;
        let mask_tile = 32usize;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let mut tile_backgrounds = vec![80u32; tw * th];
        let mut tile_ranges = vec![20u8; tw * th];
        let mut tile_mins = vec![10u8; tw * th];
        let mut shifted_backgrounds = vec![80u32; shifted_tw * shifted_th];
        let mut shifted_ranges = vec![20u8; shifted_tw * shifted_th];
        let mut shifted_mins = vec![10u8; shifted_tw * shifted_th];
        let mut cell_mins = vec![u8::MAX; cells_x * cells_y];
        let mut cell_maxs = vec![0u8; cells_x * cells_y];
        for (x, y) in [(1usize, 1usize), (2, 1)] {
            let index = y * cells_x + x;
            cell_mins[index] = 10;
            cell_maxs[index] = 80;
        }
        let builder = FastCellGridRoiBuilder::new(FastCellGridRoiConfig {
            mask_tile,
            threshold: 5,
            min_range: 10,
            min_mixed_cell_range: 0,
            min_cells: 2,
            pad: 4,
        })
        .unwrap();
        let mut scratch = FastCellGridRoiScratch::default();
        let mut rois = Vec::new();

        let report = builder.build_into(
            FastCellGridRoiArgs {
                width,
                height,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
                cell_mins: &cell_mins,
                cell_maxs: &cell_maxs,
            },
            &mut scratch,
            &mut rois,
        );

        assert_eq!(report.active_cells, 2);
        assert_eq!(report.components, 1);
        assert_eq!(report.rois, 1);
        assert_eq!(
            rois,
            vec![HalfOpenBoxU {
                x0: 12,
                y0: 12,
                x1: 52,
                y1: 36,
            }]
        );

        tile_backgrounds.fill(0);
        tile_ranges.fill(0);
        tile_mins.fill(u8::MAX);
        shifted_backgrounds.fill(0);
        shifted_ranges.fill(0);
        shifted_mins.fill(u8::MAX);
        let report = builder.build_into(
            FastCellGridRoiArgs {
                width,
                height,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
                cell_mins: &cell_mins,
                cell_maxs: &cell_maxs,
            },
            &mut scratch,
            &mut rois,
        );
        assert_eq!(report.rois, 0);
        assert!(rois.is_empty());
    }

    #[test]
    fn builds_component_rois_from_cached_fast_cell_grids() {
        let width = 64usize;
        let height = 64usize;
        let mask_tile = 32usize;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let mut luma = vec![220u8; width * height];
        for y in 16..32 {
            for x in 16..48 {
                luma[y * width + x] = 20;
            }
        }
        let tile_backgrounds = vec![80u32; tw * th];
        let tile_ranges = vec![20u8; tw * th];
        let tile_mins = vec![10u8; tw * th];
        let shifted_backgrounds = vec![80u32; shifted_tw * shifted_th];
        let shifted_ranges = vec![20u8; shifted_tw * shifted_th];
        let shifted_mins = vec![10u8; shifted_tw * shifted_th];
        let mut cell_mins = vec![u8::MAX; cells_x * cells_y];
        for (x, y) in [(1usize, 1usize), (2, 1)] {
            cell_mins[y * cells_x + x] = 10;
        }

        let builder = FastCellGridComponentRoiBuilder::new(FastCellGridComponentRoiConfig {
            mask_tile,
            threshold: 5,
            min_range: 10,
            min_dark_pixels: 8,
            min_bbox_area: 128,
            bridge_gap_cells: 1,
        })
        .unwrap();
        let mut scratch = FastCellGridComponentRoiScratch::default();
        let mut rois = Vec::new();

        let report = builder.build_into(
            FastCellGridComponentRoiArgs {
                luma: &luma,
                width,
                height,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
                cell_mins: &cell_mins,
            },
            &mut scratch,
            &mut rois,
        );

        assert_eq!(report.active_cells, 2);
        assert_eq!(report.components, 1);
        assert_eq!(
            rois,
            vec![HalfOpenBoxU {
                x0: 16,
                y0: 16,
                x1: 48,
                y1: 32,
            }]
        );

        let strict_builder = FastCellGridComponentRoiBuilder::new(FastCellGridComponentRoiConfig {
            min_dark_pixels: 1_000,
            ..builder.config()
        })
        .unwrap();
        let report = strict_builder.build_into(
            FastCellGridComponentRoiArgs {
                luma: &luma,
                width,
                height,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
                cell_mins: &cell_mins,
            },
            &mut scratch,
            &mut rois,
        );
        assert_eq!(report.rois, 0);
        assert!(rois.is_empty());
    }

    #[test]
    fn emits_exact_runs_from_cached_fast_cell_grids() {
        let width = 32usize;
        let height = 32usize;
        let mask_tile = 32usize;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let cells_x = width.div_ceil(shift);
        let cells_y = height.div_ceil(shift);
        let mut luma = vec![220u8; width * height];
        for y in 0..4 {
            for x in 0..6 {
                luma[y * width + x] = 20;
            }
        }
        let tile_backgrounds = vec![80u32; tw * th];
        let tile_ranges = vec![20u8; tw * th];
        let tile_mins = vec![10u8; tw * th];
        let shifted_backgrounds = vec![80u32; shifted_tw * shifted_th];
        let shifted_ranges = vec![20u8; shifted_tw * shifted_th];
        let shifted_mins = vec![10u8; shifted_tw * shifted_th];
        let mut cell_mins = vec![u8::MAX; cells_x * cells_y];
        let mut cell_maxs = vec![0u8; cells_x * cells_y];
        cell_mins[0] = 10;
        cell_maxs[0] = 220;

        let builder = FastCellGridExactRunBuilder::new(FastCellGridExactRunConfig {
            mask_tile,
            threshold: 5,
            min_range: 10,
            min_mixed_cell_range: 0,
            min_dark_pixels: 4,
            run_merge_gap: 0,
        })
        .unwrap();
        let mut scratch = FastCellGridExactRunScratch::default();
        let mut runs = Vec::new();
        let report = builder.build_into(
            FastCellGridExactRunArgs {
                luma: &luma,
                width,
                height,
                roi: HalfOpenBoxU {
                    x0: 0,
                    y0: 0,
                    x1: 16,
                    y1: 16,
                },
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
                cell_mins: &cell_mins,
                cell_maxs: &cell_maxs,
            },
            &mut scratch,
            &mut runs,
        );

        assert_eq!(report.active_cells, 1);
        assert_eq!(report.runs, 4);
        assert_eq!(
            runs[0],
            BinaryRun {
                y: 0,
                start_x: 0,
                end_x: 6,
            }
        );
        assert_eq!(runs[3].y, 3);
    }

    #[test]
    fn emits_active_cell_runs_from_cached_fast_cell_grids() {
        let width = 64usize;
        let height = 64usize;
        let mask_tile = 32usize;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let mut luma = vec![220u8; width * height];
        for y in 16..32 {
            for x in 16..48 {
                luma[y * width + x] = 20;
            }
        }
        let tile_backgrounds = vec![80u32; tw * th];
        let tile_ranges = vec![20u8; tw * th];
        let tile_mins = vec![10u8; tw * th];
        let shifted_backgrounds = vec![80u32; shifted_tw * shifted_th];
        let shifted_ranges = vec![20u8; shifted_tw * shifted_th];
        let shifted_mins = vec![10u8; shifted_tw * shifted_th];

        let builder = FastCellGridActiveCellRunBuilder::new(FastCellGridActiveCellRunConfig {
            mask_tile,
            threshold: 5,
            min_range: 10,
            min_dark_pixels: 8,
        })
        .unwrap();
        let mut scratch = FastCellGridActiveCellRunScratch;
        let mut runs = Vec::new();
        let report = builder.build_into(
            FastCellGridActiveCellRunArgs {
                luma: &luma,
                width,
                height,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
            },
            &mut scratch,
            &mut runs,
        );

        assert_eq!(shift, 16);
        assert_eq!(report.active_cells, 2);
        assert_eq!(report.runs, 1);
        assert_eq!(
            runs,
            vec![BinaryRun {
                y: 1,
                start_x: 1,
                end_x: 3,
            }]
        );

        let strict_builder =
            FastCellGridActiveCellRunBuilder::new(FastCellGridActiveCellRunConfig {
                min_dark_pixels: 1_000,
                ..builder.config()
            })
            .unwrap();
        let report = strict_builder.build_into(
            FastCellGridActiveCellRunArgs {
                luma: &luma,
                width,
                height,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
            },
            &mut scratch,
            &mut runs,
        );
        assert_eq!(report.runs, 0);
        assert!(runs.is_empty());
    }

    #[test]
    fn labels_active_cell_runs_into_components_and_bounds() {
        let cell_runs = vec![
            BinaryRun {
                y: 1,
                start_x: 1,
                end_x: 3,
            },
            BinaryRun {
                y: 2,
                start_x: 2,
                end_x: 4,
            },
        ];
        let mut parent = Vec::new();
        let mut previous_runs = Vec::new();
        let mut current_runs = Vec::new();
        let mut component_runs = Vec::new();
        let mut x0 = Vec::new();
        let mut y0 = Vec::new();
        let mut x1 = Vec::new();
        let mut y1 = Vec::new();
        let mut pixels = Vec::new();
        let mut touched_roots = Vec::new();
        let mut scratch = FastCellGridActiveCellComponentScratch::default();

        let report = FastCellGridActiveCellComponentBuilder::default()
            .build_into(
                FastCellGridActiveCellComponentArgs {
                    cell_runs: &cell_runs,
                    cells_x: 8,
                    cells_y: 8,
                    cell_area: 16,
                    parent: &mut parent,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    component_runs: &mut component_runs,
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

        assert_eq!(report.input_run_count, 2);
        assert_eq!(report.component_run_count, 2);
        assert_eq!(report.touched_root_count, 1);
        let root = touched_roots[0];
        assert_eq!((x0[root], y0[root], x1[root], y1[root]), (1, 1, 4, 3));
        assert_eq!(pixels[root], 64);
        assert!(component_runs.iter().all(|run| run.label == root as u32));
    }

    #[test]
    fn emits_exact_runs_from_selected_cell_runs() {
        let width = 32usize;
        let height = 32usize;
        let mask_tile = 32usize;
        let shift = mask_tile / 2;
        let tw = width.div_ceil(mask_tile);
        let th = height.div_ceil(mask_tile);
        let shifted_tw = (width + shift).div_ceil(mask_tile);
        let shifted_th = (height + shift).div_ceil(mask_tile);
        let mut luma = vec![220u8; width * height];
        for y in 0..4 {
            for x in 0..6 {
                luma[y * width + x] = 20;
            }
        }
        let tile_backgrounds = vec![80u32; tw * th];
        let tile_ranges = vec![20u8; tw * th];
        let tile_mins = vec![10u8; tw * th];
        let shifted_backgrounds = vec![80u32; shifted_tw * shifted_th];
        let shifted_ranges = vec![20u8; shifted_tw * shifted_th];
        let shifted_mins = vec![10u8; shifted_tw * shifted_th];
        let cell_runs = vec![BinaryRun {
            y: 0,
            start_x: 0,
            end_x: 1,
        }];
        let builder =
            FastCellGridSelectedCellExactRunBuilder::new(FastCellGridSelectedCellExactRunConfig {
                mask_tile,
                threshold: 5,
                min_range: 10,
            })
            .unwrap();
        let mut scratch = FastCellGridSelectedCellExactRunScratch::default();
        let mut runs = Vec::new();
        let report = builder.build_into(
            FastCellGridSelectedCellExactRunArgs {
                luma: &luma,
                width,
                height,
                cell_runs: &cell_runs,
                tile_backgrounds: &tile_backgrounds,
                tile_ranges: &tile_ranges,
                tile_mins: &tile_mins,
                shifted_backgrounds: &shifted_backgrounds,
                shifted_ranges: &shifted_ranges,
                shifted_mins: &shifted_mins,
            },
            &mut scratch,
            &mut runs,
        );

        assert_eq!(report.cells, 1);
        assert_eq!(report.runs, 4);
        assert_eq!(
            runs[0],
            BinaryRun {
                y: 0,
                start_x: 0,
                end_x: 6,
            }
        );
        assert_eq!(runs[3].y, 3);
    }

    #[test]
    fn dual_grid_tile_stats_builds_regular_and_shifted_cell_grids() {
        let width = 48usize;
        let height = 40usize;
        let mut luma = vec![180u8; width * height];
        for y in 8..24 {
            for x in 6..30 {
                luma[y * width + x] = 40;
            }
        }
        let mut cell_sums = Vec::new();
        let mut cell_mins = Vec::new();
        let mut cell_maxs = Vec::new();
        let mut regular_means = Vec::new();
        let mut regular_backgrounds = Vec::new();
        let mut regular_ranges = Vec::new();
        let mut regular_mins = Vec::new();
        let mut shifted_means = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut scratch = DualGridTileStatsBuildScratch::default();

        let report = DualGridTileStatsBuilder::new(DualGridTileStatsBuildConfig {
            tile_size: 32,
            cell_size: 16,
            smooth_radius: 1,
        })
        .build_from_cell_stats(
            DualGridTileStatsCellBuildArgs {
                src: &luma,
                width,
                height,
                cell_sums: &mut cell_sums,
                cell_mins: &mut cell_mins,
                cell_maxs: &mut cell_maxs,
                regular_means: &mut regular_means,
                regular_backgrounds: &mut regular_backgrounds,
                regular_ranges: &mut regular_ranges,
                regular_mins: &mut regular_mins,
                shifted_means: &mut shifted_means,
                shifted_backgrounds: &mut shifted_backgrounds,
                shifted_ranges: &mut shifted_ranges,
                shifted_mins: &mut shifted_mins,
                build_shifted: true,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.cells, width.div_ceil(16) * height.div_ceil(16));
        assert_eq!(
            report.regular_tiles,
            width.div_ceil(32) * height.div_ceil(32)
        );
        assert_eq!(
            report.shifted_tiles,
            (width + 16).div_ceil(32) * (height + 16).div_ceil(32)
        );
        assert_eq!(regular_means.len(), report.regular_tiles);
        assert_eq!(shifted_means.len(), report.shifted_tiles);
        assert_eq!(cell_mins.iter().copied().min(), Some(40));
        assert_eq!(cell_maxs.iter().copied().max(), Some(180));
    }

    #[test]
    fn dual_grid_tile_stats_builds_regular_and_shifted_image_grids_together() {
        let width = 48usize;
        let height = 40usize;
        let mut luma = vec![180u8; width * height];
        for y in 8..24 {
            for x in 6..30 {
                luma[y * width + x] = 40;
            }
        }
        let mut regular_means = Vec::new();
        let mut regular_backgrounds = Vec::new();
        let mut regular_ranges = Vec::new();
        let mut regular_mins = Vec::new();
        let mut shifted_means = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut scratch = DualGridTileStatsBuildScratch::default();

        let report = DualGridTileStatsBuildCleaner::new(DualGridTileStatsBuildConfig {
            tile_size: 32,
            cell_size: 16,
            smooth_radius: 1,
        })
        .build_pair_from_image(
            DualGridTileStatsImagePairBuildArgs {
                src: &luma,
                width,
                height,
                regular_means: &mut regular_means,
                regular_backgrounds: &mut regular_backgrounds,
                regular_ranges: &mut regular_ranges,
                regular_mins: &mut regular_mins,
                shifted_means: &mut shifted_means,
                shifted_backgrounds: &mut shifted_backgrounds,
                shifted_ranges: &mut shifted_ranges,
                shifted_mins: &mut shifted_mins,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report.regular_tiles,
            width.div_ceil(32) * height.div_ceil(32)
        );
        assert_eq!(
            report.shifted_tiles,
            (width + 16).div_ceil(32) * (height + 16).div_ceil(32)
        );
        assert_eq!(regular_means.len(), report.regular_tiles);
        assert_eq!(shifted_means.len(), report.shifted_tiles);
        assert_eq!(regular_mins.iter().copied().min(), Some(40));
        assert_eq!(shifted_mins.iter().copied().min(), Some(40));
    }

    #[test]
    fn trace_fast_cell_grid_builders_reject_invalid_mask_tile() {
        assert!(
            TraceFastCellGridComponentRoiBuilder::new(TraceFastCellGridComponentRoiConfig {
                mask_tile: 3,
                ..TraceFastCellGridComponentRoiConfig::default()
            })
            .is_err()
        );
        assert!(
            TraceFastCellGridActiveCellRunBuilder::new(TraceFastCellGridActiveCellRunConfig {
                mask_tile: 3,
                ..TraceFastCellGridActiveCellRunConfig::default()
            })
            .is_err()
        );
        assert!(
            TraceFastCellGridSelectedCellExactRunBuilder::new(
                TraceFastCellGridSelectedCellExactRunConfig {
                    mask_tile: 3,
                    ..TraceFastCellGridSelectedCellExactRunConfig::default()
                }
            )
            .is_err()
        );
    }
}
