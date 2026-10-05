use crate::{
    ComponentRunSpanFromEntry, DualGridTileStatsBuildCleanConfig,
    DualGridTileStatsBuildCleanReport, DualGridTileStatsBuildCleanScratch,
    DualGridTileStatsBuildCleaner, DualGridTileStatsCellBuildCleanArgs,
    DualGridTileStatsImagePairBuildCleanArgs, EidosResult,
    TraceCountGridByteMaskMaterializeCleanArgs, TraceCountGridByteMaskMaterializeCleanConfig,
    TraceCountGridByteMaskMaterializeCleanScratch, TraceCountGridByteMaskMaterializeCleaner,
    TraceDualGridCachedThresholdCountEmitCleanArgs,
    TraceDualGridCachedThresholdCountEmitCleanConfig,
    TraceDualGridCachedThresholdCountEmitCleanReport,
    TraceDualGridCachedThresholdCountEmitCleanScratch,
    TraceDualGridCachedThresholdCountEmitCleaner,
    TraceDualGridCachedThresholdCountMaskEmitCleanArgs,
    TraceDualGridCachedThresholdCountMaskEmitCleanConfig,
    TraceDualGridCachedThresholdCountMaskEmitCleanScratch,
    TraceDualGridCachedThresholdCountMaskEmitCleaner,
    TraceDualGridCachedThresholdMaskEmitCleanArgs, TraceDualGridCachedThresholdMaskEmitCleanConfig,
    TraceDualGridCachedThresholdMaskEmitCleanScratch, TraceDualGridCachedThresholdMaskEmitCleaner,
    TraceDualGridCachedThresholdRunPublishCleanArgs,
    TraceDualGridCachedThresholdRunPublishCleanConfig,
    TraceDualGridCachedThresholdRunPublishCleanReport,
    TraceDualGridCachedThresholdRunPublishCleanScratch,
    TraceDualGridCachedThresholdRunPublishCleaner, TraceFastCellGridPrepareCleanArgs,
    TraceFastCellGridPrepareCleanConfig, TraceFastCellGridPrepareCleanScratch,
    TraceFastCellGridPrepareCleaner, TraceMaskMode,
    TraceRegularGridCachedThresholdMaskEmitCleanArgs,
    TraceRegularGridCachedThresholdMaskEmitCleanConfig,
    TraceRegularGridCachedThresholdMaskEmitCleanScratch,
    TraceRegularGridCachedThresholdMaskEmitCleaner,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub struct TraceFastCellGridBuildPrepareCleanArgs<'a, Run> {
    pub luma: &'a [u8],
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
    pub count_grid: &'a mut Vec<u8>,
    pub binary_runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub component_runs_ready: Option<&'a mut bool>,
    pub component_labels_ready: Option<&'a mut bool>,
    pub component_labels_rooted: Option<&'a mut bool>,
    pub component_bounds_ready: Option<&'a mut bool>,
    pub component_geom_ready: Option<&'a mut bool>,
    pub component_chains_ready: Option<&'a mut bool>,
    pub component_extrema_ready: Option<&'a mut bool>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceFastCellGridBuildPrepareCleanConfig {
    pub tile_size: usize,
    pub cell_size: usize,
    pub smooth_radius: usize,
    pub build_shifted: bool,
}

impl Default for TraceFastCellGridBuildPrepareCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 32,
            cell_size: 16,
            smooth_radius: 1,
            build_shifted: true,
        }
    }
}

pub type TraceFastCellGridBuildPrepareCleanReport = DualGridTileStatsBuildCleanReport;

#[derive(Debug, Default)]
pub struct TraceFastCellGridBuildPrepareCleanScratch {
    grid: DualGridTileStatsBuildCleanScratch,
    prepare: TraceFastCellGridPrepareCleanScratch,
}

#[derive(Clone, Copy, Debug)]
pub struct TraceFastCellGridBuildPrepareCleaner {
    config: TraceFastCellGridBuildPrepareCleanConfig,
}

impl TraceFastCellGridBuildPrepareCleaner {
    pub fn new(config: TraceFastCellGridBuildPrepareCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceFastCellGridBuildPrepareCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceFastCellGridBuildPrepareCleanArgs<'_, Run>,
        scratch: &mut TraceFastCellGridBuildPrepareCleanScratch,
    ) -> EidosResult<TraceFastCellGridBuildPrepareCleanReport> {
        let report = DualGridTileStatsBuildCleaner::new(DualGridTileStatsBuildCleanConfig {
            tile_size: self.config.tile_size,
            cell_size: self.config.cell_size,
            smooth_radius: self.config.smooth_radius,
        })
        .build_from_cell_stats(
            DualGridTileStatsCellBuildCleanArgs {
                src: args.luma,
                width: args.width,
                height: args.height,
                cell_sums: args.cell_sums,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
                regular_means: args.regular_means,
                regular_backgrounds: args.regular_backgrounds,
                regular_ranges: args.regular_ranges,
                regular_mins: args.regular_mins,
                shifted_means: args.shifted_means,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                build_shifted: self.config.build_shifted,
            },
            &mut scratch.grid,
        )?;

        TraceFastCellGridPrepareCleaner::new(TraceFastCellGridPrepareCleanConfig).apply(
            TraceFastCellGridPrepareCleanArgs {
                count_grid: args.count_grid,
                binary_runs: args.binary_runs,
                row_offsets: args.row_offsets,
                cache_ready: args.cache_ready,
                cached_mask_pixels: args.cached_mask_pixels,
                component_runs_ready: args.component_runs_ready,
                component_labels_ready: args.component_labels_ready,
                component_labels_rooted: args.component_labels_rooted,
                component_bounds_ready: args.component_bounds_ready,
                component_geom_ready: args.component_geom_ready,
                component_chains_ready: args.component_chains_ready,
                component_extrema_ready: args.component_extrema_ready,
            },
            &mut scratch.prepare,
        );

        Ok(report)
    }
}

pub struct TraceFastCellGridPrepareCountEmitCleanArgs<'a, Run> {
    pub luma: &'a [u8],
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
    pub count_grid: &'a mut Vec<u8>,
    pub binary_runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub component_runs_ready: &'a mut bool,
    pub component_labels_ready: &'a mut bool,
    pub component_labels_rooted: &'a mut bool,
    pub component_bounds_ready: &'a mut bool,
    pub component_geom_ready: &'a mut bool,
    pub component_chains_ready: &'a mut bool,
    pub component_extrema_ready: &'a mut bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceFastCellGridPrepareCountEmitCleanConfig {
    pub mask_tile_size: usize,
    pub count_tile_size: usize,
    pub cell_size: usize,
    pub smooth_radius: usize,
    pub build_shifted: bool,
    pub emit_counts: bool,
    pub threshold: u8,
    pub min_range: u8,
    pub min_dark_pixels: usize,
    pub min_mixed_cell_range: u8,
}

impl Default for TraceFastCellGridPrepareCountEmitCleanConfig {
    fn default() -> Self {
        Self {
            mask_tile_size: 32,
            count_tile_size: 8,
            cell_size: 16,
            smooth_radius: 1,
            build_shifted: true,
            emit_counts: false,
            threshold: 6,
            min_range: 12,
            min_dark_pixels: 0,
            min_mixed_cell_range: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceFastCellGridPrepareCountEmitCleanReport {
    pub prepare: TraceFastCellGridBuildPrepareCleanReport,
    pub count_emit: Option<TraceDualGridCachedThresholdCountEmitCleanReport>,
    pub mask_pixels: usize,
}

#[derive(Debug, Default)]
pub struct TraceFastCellGridPrepareCountEmitCleanScratch {
    prepare: TraceFastCellGridBuildPrepareCleanScratch,
    count_emit: TraceDualGridCachedThresholdCountEmitCleanScratch,
}

#[derive(Clone, Copy, Debug)]
pub struct TraceFastCellGridPrepareCountEmitCleaner {
    config: TraceFastCellGridPrepareCountEmitCleanConfig,
}

impl TraceFastCellGridPrepareCountEmitCleaner {
    pub fn new(config: TraceFastCellGridPrepareCountEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceFastCellGridPrepareCountEmitCleanConfig {
        self.config
    }

    pub fn apply<Run>(
        &self,
        args: TraceFastCellGridPrepareCountEmitCleanArgs<'_, Run>,
        scratch: &mut TraceFastCellGridPrepareCountEmitCleanScratch,
    ) -> EidosResult<TraceFastCellGridPrepareCountEmitCleanReport> {
        let prepare =
            TraceFastCellGridBuildPrepareCleaner::new(TraceFastCellGridBuildPrepareCleanConfig {
                tile_size: self.config.mask_tile_size,
                cell_size: self.config.cell_size,
                smooth_radius: self.config.smooth_radius,
                build_shifted: self.config.build_shifted,
            })
            .apply(
                TraceFastCellGridBuildPrepareCleanArgs {
                    luma: args.luma,
                    width: args.width,
                    height: args.height,
                    cell_sums: args.cell_sums,
                    cell_mins: args.cell_mins,
                    cell_maxs: args.cell_maxs,
                    regular_means: args.regular_means,
                    regular_backgrounds: args.regular_backgrounds,
                    regular_ranges: args.regular_ranges,
                    regular_mins: args.regular_mins,
                    shifted_means: args.shifted_means,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    count_grid: args.count_grid,
                    binary_runs: args.binary_runs,
                    row_offsets: args.row_offsets,
                    cache_ready: args.cache_ready,
                    cached_mask_pixels: args.cached_mask_pixels,
                    component_runs_ready: Some(args.component_runs_ready),
                    component_labels_ready: Some(args.component_labels_ready),
                    component_labels_rooted: Some(args.component_labels_rooted),
                    component_bounds_ready: Some(args.component_bounds_ready),
                    component_geom_ready: Some(args.component_geom_ready),
                    component_chains_ready: Some(args.component_chains_ready),
                    component_extrema_ready: Some(args.component_extrema_ready),
                },
                &mut scratch.prepare,
            )?;

        let count_emit = if self.config.emit_counts {
            Some(
                TraceDualGridCachedThresholdCountEmitCleaner::new(
                    TraceDualGridCachedThresholdCountEmitCleanConfig {
                        tile_size: self.config.mask_tile_size,
                        count_tile_size: self.config.count_tile_size,
                        threshold: self.config.threshold,
                        min_range: self.config.min_range,
                        min_dark_pixels: self.config.min_dark_pixels,
                        min_mixed_cell_range: self.config.min_mixed_cell_range,
                    },
                )
                .emit(
                    TraceDualGridCachedThresholdCountEmitCleanArgs {
                        gray: args.luma,
                        counts: args.count_grid,
                        width: args.width,
                        height: args.height,
                        tile_backgrounds: args.regular_backgrounds.as_slice(),
                        tile_ranges: args.regular_ranges.as_slice(),
                        tile_mins: args.regular_mins.as_slice(),
                        shifted_backgrounds: args.shifted_backgrounds.as_slice(),
                        shifted_ranges: args.shifted_ranges.as_slice(),
                        shifted_mins: args.shifted_mins.as_slice(),
                        cell_mins: args.cell_mins.as_slice(),
                        cell_maxs: args.cell_maxs.as_slice(),
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                        component_runs_ready: Some(args.component_runs_ready),
                        component_labels_ready: Some(args.component_labels_ready),
                        component_labels_rooted: Some(args.component_labels_rooted),
                        component_bounds_ready: Some(args.component_bounds_ready),
                        component_geom_ready: Some(args.component_geom_ready),
                        component_chains_ready: Some(args.component_chains_ready),
                        component_extrema_ready: Some(args.component_extrema_ready),
                    },
                    &mut scratch.count_emit,
                )?,
            )
        } else {
            None
        };
        let mask_pixels = count_emit.as_ref().map_or(0, |report| report.mask_pixels);
        Ok(TraceFastCellGridPrepareCountEmitCleanReport {
            prepare,
            count_emit,
            mask_pixels,
        })
    }
}

pub struct TraceDualGridImageCountMaskCleanArgs<'a> {
    pub luma: &'a [u8],
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a mut Vec<u8>,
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
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceDualGridImageCountMaskCleanConfig {
    pub mask_tile_size: usize,
    pub count_tile_size: usize,
    pub cell_size: usize,
    pub smooth_radius: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

impl Default for TraceDualGridImageCountMaskCleanConfig {
    fn default() -> Self {
        Self {
            mask_tile_size: 32,
            count_tile_size: 8,
            cell_size: 16,
            smooth_radius: 1,
            threshold: 6,
            min_range: 12,
            parallel: false,
            parallel_min_pixels: 640 * 720,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceDualGridImageCountMaskCleanReport {
    pub tile_report: DualGridTileStatsBuildCleanReport,
    pub mask_pixels: usize,
}

#[derive(Debug, Default)]
pub struct TraceDualGridImageCountMaskCleanScratch {
    grid: DualGridTileStatsBuildCleanScratch,
    emit: TraceDualGridCachedThresholdCountMaskEmitCleanScratch,
}

#[derive(Clone, Copy, Debug)]
pub struct TraceDualGridImageCountMaskCleaner {
    config: TraceDualGridImageCountMaskCleanConfig,
}

impl TraceDualGridImageCountMaskCleaner {
    pub fn new(config: TraceDualGridImageCountMaskCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceDualGridImageCountMaskCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceDualGridImageCountMaskCleanArgs<'_>,
        scratch: &mut TraceDualGridImageCountMaskCleanScratch,
    ) -> EidosResult<TraceDualGridImageCountMaskCleanReport> {
        let tile_report = DualGridTileStatsBuildCleaner::new(DualGridTileStatsBuildCleanConfig {
            tile_size: self.config.mask_tile_size,
            cell_size: self.config.cell_size,
            smooth_radius: self.config.smooth_radius,
        })
        .build_pair_from_image(
            DualGridTileStatsImagePairBuildCleanArgs {
                src: args.luma,
                width: args.width,
                height: args.height,
                regular_means: args.regular_means,
                regular_backgrounds: args.regular_backgrounds,
                regular_ranges: args.regular_ranges,
                regular_mins: args.regular_mins,
                shifted_means: args.shifted_means,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
            },
            &mut scratch.grid,
        )?;
        let mask_pixels = TraceDualGridCachedThresholdCountMaskEmitCleaner::new(
            TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
                tile_size: self.config.mask_tile_size,
                count_tile_size: self.config.count_tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                parallel: self.config.parallel,
                parallel_min_pixels: self.config.parallel_min_pixels,
            },
        )
        .emit(
            TraceDualGridCachedThresholdCountMaskEmitCleanArgs {
                gray: args.luma,
                mask: args.mask,
                counts: args.counts,
                width: args.width,
                height: args.height,
                tile_backgrounds: args.regular_backgrounds,
                tile_ranges: args.regular_ranges,
                tile_mins: args.regular_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cache_ready: args.cache_ready,
                cached_mask_pixels: args.cached_mask_pixels,
            },
            &mut scratch.emit,
        )?
        .mask_pixels;

        Ok(TraceDualGridImageCountMaskCleanReport {
            tile_report,
            mask_pixels,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceCachedGridMaskCountEmitMode {
    RegularMask,
    DualMask,
    DualCountMask,
}

pub struct TraceCachedGridMaskCountEmitCleanArgs<'a> {
    pub gray: &'a [u8],
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceCachedGridMaskCountEmitCleanConfig {
    pub mode: TraceCachedGridMaskCountEmitMode,
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceCachedGridMaskCountEmitCleanReport {
    pub handled: bool,
    pub mask_pixels: usize,
}

#[derive(Debug, Default)]
pub struct TraceCachedGridMaskCountEmitCleanScratch {
    regular_mask: TraceRegularGridCachedThresholdMaskEmitCleanScratch,
    dual_mask: TraceDualGridCachedThresholdMaskEmitCleanScratch,
    dual_count_mask: TraceDualGridCachedThresholdCountMaskEmitCleanScratch,
}

#[derive(Clone, Copy, Debug)]
pub struct TraceCachedGridMaskCountEmitCleaner {
    config: TraceCachedGridMaskCountEmitCleanConfig,
}

pub struct TraceCachedGridMaskCountRunEmitCleanArgs<'a, Run> {
    pub gray: &'a [u8],
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a mut Vec<u8>,
    pub active_counts: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub tile_backgrounds: &'a [u32],
    pub tile_ranges: &'a [u8],
    pub tile_mins: &'a [u8],
    pub shifted_backgrounds: &'a [u32],
    pub shifted_ranges: &'a [u8],
    pub shifted_mins: &'a [u8],
    pub active_cells: Option<&'a [u8]>,
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub runs_ready: &'a mut bool,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: &'a mut bool,
    pub chains_ready: &'a mut bool,
    pub extrema_ready: &'a mut bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceCachedGridMaskCountRunEmitCleanConfig {
    pub mask_only: bool,
    pub single_grid: bool,
    pub fused_mask_runs: bool,
    pub tile_size: usize,
    pub count_tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub parallel: bool,
    pub parallel_min_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceCachedGridMaskCountRunEmitCleanReport {
    pub mask_pixels: usize,
    pub emitted_runs: bool,
    pub count_emit: Option<TraceCachedGridMaskCountEmitCleanReport>,
    pub run_publish: Option<TraceDualGridCachedThresholdRunPublishCleanReport>,
}

#[derive(Debug)]
pub struct TraceCachedGridMaskCountRunEmitCleanScratch<Run> {
    count_emit: TraceCachedGridMaskCountEmitCleanScratch,
    run_publish: TraceDualGridCachedThresholdRunPublishCleanScratch<Run>,
}

impl<Run> Default for TraceCachedGridMaskCountRunEmitCleanScratch<Run> {
    fn default() -> Self {
        Self {
            count_emit: TraceCachedGridMaskCountEmitCleanScratch::default(),
            run_publish: TraceDualGridCachedThresholdRunPublishCleanScratch::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TraceCachedGridMaskCountRunEmitCleaner {
    config: TraceCachedGridMaskCountRunEmitCleanConfig,
}

impl TraceCachedGridMaskCountEmitCleaner {
    pub fn new(config: TraceCachedGridMaskCountEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCachedGridMaskCountEmitCleanConfig {
        self.config
    }

    pub fn emit(
        &self,
        args: TraceCachedGridMaskCountEmitCleanArgs<'_>,
        scratch: &mut TraceCachedGridMaskCountEmitCleanScratch,
    ) -> EidosResult<TraceCachedGridMaskCountEmitCleanReport> {
        let mask_pixels = match self.config.mode {
            TraceCachedGridMaskCountEmitMode::RegularMask => {
                args.counts.clear();
                TraceRegularGridCachedThresholdMaskEmitCleaner::new(
                    TraceRegularGridCachedThresholdMaskEmitCleanConfig {
                        tile_size: self.config.tile_size,
                        threshold: self.config.threshold,
                        min_range: self.config.min_range,
                    },
                )
                .emit(
                    TraceRegularGridCachedThresholdMaskEmitCleanArgs {
                        gray: args.gray,
                        mask: args.mask,
                        width: args.width,
                        height: args.height,
                        tile_backgrounds: args.tile_backgrounds,
                        tile_ranges: args.tile_ranges,
                        tile_mins: args.tile_mins,
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.regular_mask,
                )?
                .mask_pixels
            }
            TraceCachedGridMaskCountEmitMode::DualMask => {
                args.counts.clear();
                TraceDualGridCachedThresholdMaskEmitCleaner::new(
                    TraceDualGridCachedThresholdMaskEmitCleanConfig {
                        tile_size: self.config.tile_size,
                        threshold: self.config.threshold,
                        min_range: self.config.min_range,
                        parallel: self.config.parallel,
                        parallel_min_pixels: self.config.parallel_min_pixels,
                    },
                )
                .emit(
                    TraceDualGridCachedThresholdMaskEmitCleanArgs {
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
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.dual_mask,
                )?
                .mask_pixels
            }
            TraceCachedGridMaskCountEmitMode::DualCountMask => {
                TraceDualGridCachedThresholdCountMaskEmitCleaner::new(
                    TraceDualGridCachedThresholdCountMaskEmitCleanConfig {
                        tile_size: self.config.tile_size,
                        count_tile_size: self.config.count_tile_size,
                        threshold: self.config.threshold,
                        min_range: self.config.min_range,
                        parallel: self.config.parallel,
                        parallel_min_pixels: self.config.parallel_min_pixels,
                    },
                )
                .emit(
                    TraceDualGridCachedThresholdCountMaskEmitCleanArgs {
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
                        cache_ready: args.cache_ready,
                        cached_mask_pixels: args.cached_mask_pixels,
                    },
                    &mut scratch.dual_count_mask,
                )?
                .mask_pixels
            }
        };
        Ok(TraceCachedGridMaskCountEmitCleanReport {
            handled: true,
            mask_pixels,
        })
    }

    pub fn emit_if_cached_grids_ready(
        &self,
        args: TraceCachedGridMaskCountEmitCleanArgs<'_>,
        scratch: &mut TraceCachedGridMaskCountEmitCleanScratch,
    ) -> EidosResult<TraceCachedGridMaskCountEmitCleanReport> {
        if !self.cached_grids_ready(&args) {
            return Ok(TraceCachedGridMaskCountEmitCleanReport {
                handled: false,
                mask_pixels: 0,
            });
        }
        self.emit(args, scratch)
    }

    fn cached_grids_ready(&self, args: &TraceCachedGridMaskCountEmitCleanArgs<'_>) -> bool {
        let Some(_) = args.width.checked_mul(args.height) else {
            return false;
        };
        if self.config.tile_size == 0 {
            return false;
        }
        let regular_cols = args.width.div_ceil(self.config.tile_size);
        let regular_rows = args.height.div_ceil(self.config.tile_size);
        let regular_cells = regular_cols.saturating_mul(regular_rows);
        if args.tile_backgrounds.len() < regular_cells
            || args.tile_ranges.len() < regular_cells
            || args.tile_mins.len() < regular_cells
        {
            return false;
        }
        if self.config.mode == TraceCachedGridMaskCountEmitMode::RegularMask {
            return true;
        }

        let shift = self.config.tile_size / 2;
        let shifted_cols = (args.width + shift).div_ceil(self.config.tile_size);
        let shifted_rows = (args.height + shift).div_ceil(self.config.tile_size);
        let shifted_cells = shifted_cols.saturating_mul(shifted_rows);
        args.shifted_backgrounds.len() >= shifted_cells
            && args.shifted_ranges.len() >= shifted_cells
            && args.shifted_mins.len() >= shifted_cells
    }
}

impl TraceCachedGridMaskCountRunEmitCleaner {
    pub fn new(config: TraceCachedGridMaskCountRunEmitCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCachedGridMaskCountRunEmitCleanConfig {
        self.config
    }

    pub fn emit<Run>(
        &self,
        args: TraceCachedGridMaskCountRunEmitCleanArgs<'_, Run>,
        scratch: &mut TraceCachedGridMaskCountRunEmitCleanScratch<Run>,
    ) -> EidosResult<TraceCachedGridMaskCountRunEmitCleanReport>
    where
        Run: ComponentRunSpanFromEntry + Copy,
    {
        let pixels = args.width * args.height;
        args.active_counts.clear();
        if self.config.mask_only {
            args.counts.clear();
        }
        args.mask.resize(pixels, 0);
        args.mask.fill(0);

        if self.config.fused_mask_runs {
            let report = TraceDualGridCachedThresholdRunPublishCleaner::new(
                TraceDualGridCachedThresholdRunPublishCleanConfig {
                    tile_size: self.config.tile_size,
                    threshold: self.config.threshold,
                    min_range: self.config.min_range,
                    merge_gap: 0,
                    clear_cache_before_publish: false,
                },
            )
            .apply(
                TraceDualGridCachedThresholdRunPublishCleanArgs {
                    gray: args.gray,
                    mask: Some(args.mask.as_mut_slice()),
                    active_cells: None,
                    width: args.width,
                    height: args.height,
                    tile_backgrounds: args.tile_backgrounds,
                    tile_ranges: args.tile_ranges,
                    tile_mins: args.tile_mins,
                    shifted_backgrounds: args.shifted_backgrounds,
                    shifted_ranges: args.shifted_ranges,
                    shifted_mins: args.shifted_mins,
                    cell_mins: None,
                    cell_maxs: None,
                    runs: args.runs,
                    row_offsets: args.row_offsets,
                    cache_ready: None,
                    cached_mask_pixels: None,
                    runs_ready: Some(args.runs_ready),
                    labels_ready: Some(args.labels_ready),
                    labels_rooted: Some(args.labels_rooted),
                    bounds_ready: Some(args.bounds_ready),
                    geom_ready: Some(args.geom_ready),
                    chains_ready: Some(args.chains_ready),
                    extrema_ready: Some(args.extrema_ready),
                },
                &mut scratch.run_publish,
            )?;
            *args.cache_ready = true;
            *args.cached_mask_pixels = report.mask_pixels;
            return Ok(TraceCachedGridMaskCountRunEmitCleanReport {
                mask_pixels: report.mask_pixels,
                emitted_runs: true,
                count_emit: None,
                run_publish: Some(report),
            });
        }

        *args.runs_ready = false;
        *args.labels_ready = false;
        *args.labels_rooted = false;
        *args.bounds_ready = false;
        *args.geom_ready = false;
        *args.chains_ready = false;
        *args.extrema_ready = false;

        let mode = if self.config.mask_only && self.config.single_grid {
            TraceCachedGridMaskCountEmitMode::RegularMask
        } else if self.config.mask_only {
            TraceCachedGridMaskCountEmitMode::DualMask
        } else {
            TraceCachedGridMaskCountEmitMode::DualCountMask
        };
        let report =
            TraceCachedGridMaskCountEmitCleaner::new(TraceCachedGridMaskCountEmitCleanConfig {
                mode,
                tile_size: self.config.tile_size,
                count_tile_size: self.config.count_tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                parallel: self.config.parallel,
                parallel_min_pixels: self.config.parallel_min_pixels,
            })
            .emit(
                TraceCachedGridMaskCountEmitCleanArgs {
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
                    cache_ready: args.cache_ready,
                    cached_mask_pixels: args.cached_mask_pixels,
                },
                &mut scratch.count_emit,
            )?;
        Ok(TraceCachedGridMaskCountRunEmitCleanReport {
            mask_pixels: report.mask_pixels,
            emitted_runs: false,
            count_emit: Some(report),
            run_publish: None,
        })
    }
}

pub struct TraceCachedGridRunPublishCleanArgs<'a, Run> {
    pub gray: &'a [u8],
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
    pub runs: &'a mut Vec<Run>,
    pub row_offsets: &'a mut Vec<usize>,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub labels_ready: &'a mut bool,
    pub labels_rooted: &'a mut bool,
    pub bounds_ready: &'a mut bool,
    pub geom_ready: &'a mut bool,
    pub chains_ready: &'a mut bool,
    pub extrema_ready: &'a mut bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceCachedGridRunPublishCleanConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub min_range: u8,
    pub merge_gap: usize,
    pub clear_cache_before_publish: bool,
}

impl Default for TraceCachedGridRunPublishCleanConfig {
    fn default() -> Self {
        Self {
            tile_size: 32,
            threshold: 6,
            min_range: 12,
            merge_gap: 0,
            clear_cache_before_publish: true,
        }
    }
}

pub type TraceCachedGridRunPublishCleanReport = TraceDualGridCachedThresholdRunPublishCleanReport;

#[derive(Debug)]
pub struct TraceCachedGridRunPublishCleanScratch<Run> {
    publish: TraceDualGridCachedThresholdRunPublishCleanScratch<Run>,
}

impl<Run> Default for TraceCachedGridRunPublishCleanScratch<Run> {
    fn default() -> Self {
        Self {
            publish: TraceDualGridCachedThresholdRunPublishCleanScratch::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TraceCachedGridRunPublishCleaner {
    config: TraceCachedGridRunPublishCleanConfig,
}

impl TraceCachedGridRunPublishCleaner {
    pub fn new(config: TraceCachedGridRunPublishCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceCachedGridRunPublishCleanConfig {
        self.config
    }

    pub fn publish<Run>(
        &self,
        args: TraceCachedGridRunPublishCleanArgs<'_, Run>,
        scratch: &mut TraceCachedGridRunPublishCleanScratch<Run>,
    ) -> EidosResult<TraceCachedGridRunPublishCleanReport>
    where
        Run: ComponentRunSpanFromEntry + Copy,
    {
        TraceDualGridCachedThresholdRunPublishCleaner::new(
            TraceDualGridCachedThresholdRunPublishCleanConfig {
                tile_size: self.config.tile_size,
                threshold: self.config.threshold,
                min_range: self.config.min_range,
                merge_gap: self.config.merge_gap,
                clear_cache_before_publish: self.config.clear_cache_before_publish,
            },
        )
        .apply(
            TraceDualGridCachedThresholdRunPublishCleanArgs {
                gray: args.gray,
                mask: None,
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
                runs: args.runs,
                row_offsets: args.row_offsets,
                cache_ready: Some(args.cache_ready),
                cached_mask_pixels: Some(args.cached_mask_pixels),
                runs_ready: None,
                labels_ready: Some(args.labels_ready),
                labels_rooted: Some(args.labels_rooted),
                bounds_ready: Some(args.bounds_ready),
                geom_ready: Some(args.geom_ready),
                chains_ready: Some(args.chains_ready),
                extrema_ready: Some(args.extrema_ready),
            },
            &mut scratch.publish,
        )
    }
}

pub struct TraceMaskModeByteMaskMaterializeCleanArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub cell_size: usize,
    pub cache_ready: &'a mut bool,
    pub cached_mask_pixels: &'a mut usize,
    pub mode: TraceMaskMode,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceMaskModeByteMaskMaterializeCleanConfig;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceMaskModeByteMaskMaterializeCleanReport {
    pub handled: bool,
    pub mask_pixels: usize,
}

#[derive(Debug, Default)]
pub struct TraceMaskModeByteMaskMaterializeCleanScratch {
    count_grid: TraceCountGridByteMaskMaterializeCleanScratch,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TraceMaskModeByteMaskMaterializeCleaner {
    config: TraceMaskModeByteMaskMaterializeCleanConfig,
}

impl TraceMaskModeByteMaskMaterializeCleaner {
    pub fn new(config: TraceMaskModeByteMaskMaterializeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceMaskModeByteMaskMaterializeCleanConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: TraceMaskModeByteMaskMaterializeCleanArgs<'_>,
        scratch: &mut TraceMaskModeByteMaskMaterializeCleanScratch,
    ) -> EidosResult<TraceMaskModeByteMaskMaterializeCleanReport> {
        if let Some(threshold) = args.mode.count_threshold() {
            let report = TraceCountGridByteMaskMaterializeCleaner::new(
                TraceCountGridByteMaskMaterializeCleanConfig { threshold },
            )
            .apply(
                TraceCountGridByteMaskMaterializeCleanArgs {
                    mask: args.mask,
                    counts: args.counts,
                    width: args.width,
                    height: args.height,
                    cell_size: args.cell_size,
                    cache_ready: args.cache_ready,
                    cached_mask_pixels: args.cached_mask_pixels,
                },
                &mut scratch.count_grid,
            )?;
            return Ok(TraceMaskModeByteMaskMaterializeCleanReport {
                handled: true,
                mask_pixels: report.mask_pixels,
            });
        }
        if (matches!(args.mode, TraceMaskMode::FullFastedge)
            || args.mode.is_fastedge_fused_compact())
            && *args.cache_ready
        {
            return Ok(TraceMaskModeByteMaskMaterializeCleanReport {
                handled: true,
                mask_pixels: *args.cached_mask_pixels,
            });
        }
        Ok(TraceMaskModeByteMaskMaterializeCleanReport {
            handled: false,
            mask_pixels: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BinaryTraceRun;

    fn cached_grid_fixture() -> Vec<u8> {
        vec![
            30, 1, 2, 30, 3, 4, 30, 5, //
            1, 1, 30, 30, 2, 2, 2, 30,
        ]
    }

    #[test]
    fn fast_cell_grid_build_prepare_builds_grids_and_clears_cached_runs() {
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
        let mut count_grid = vec![7, 8, 9];
        let mut binary_runs = vec![BinaryTraceRun { y: 1, x0: 2, x1: 3 }];
        let mut row_offsets = vec![1, 2, 3];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 99;
        let mut component_runs_ready = true;
        let mut component_labels_ready = true;
        let mut component_labels_rooted = true;
        let mut component_bounds_ready = true;
        let mut component_geom_ready = true;
        let mut component_chains_ready = true;
        let mut component_extrema_ready = true;
        let mut scratch = TraceFastCellGridBuildPrepareCleanScratch::default();

        let report =
            TraceFastCellGridBuildPrepareCleaner::new(TraceFastCellGridBuildPrepareCleanConfig {
                tile_size: 32,
                cell_size: 16,
                smooth_radius: 1,
                build_shifted: true,
            })
            .apply(
                TraceFastCellGridBuildPrepareCleanArgs {
                    luma: &luma,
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
                    count_grid: &mut count_grid,
                    binary_runs: &mut binary_runs,
                    row_offsets: &mut row_offsets,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    component_runs_ready: Some(&mut component_runs_ready),
                    component_labels_ready: Some(&mut component_labels_ready),
                    component_labels_rooted: Some(&mut component_labels_rooted),
                    component_bounds_ready: Some(&mut component_bounds_ready),
                    component_geom_ready: Some(&mut component_geom_ready),
                    component_chains_ready: Some(&mut component_chains_ready),
                    component_extrema_ready: Some(&mut component_extrema_ready),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.cells, width.div_ceil(16) * height.div_ceil(16));
        assert_eq!(regular_means.len(), report.regular_tiles);
        assert_eq!(shifted_means.len(), report.shifted_tiles);
        assert_eq!(cell_mins.iter().copied().min(), Some(40));
        assert_eq!(cell_maxs.iter().copied().max(), Some(180));
        assert!(count_grid.is_empty());
        assert!(binary_runs.is_empty());
        assert!(row_offsets.is_empty());
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 0);
        assert!(!component_runs_ready);
        assert!(!component_labels_ready);
        assert!(!component_labels_rooted);
        assert!(!component_bounds_ready);
        assert!(!component_geom_ready);
        assert!(!component_chains_ready);
        assert!(!component_extrema_ready);
    }

    #[test]
    fn fast_cell_grid_prepare_count_emit_builds_grids_and_optionally_emits_counts() {
        let width = 48usize;
        let height = 40usize;
        let mut gray = vec![180u8; width * height];
        for y in 8..24 {
            for x in 6..30 {
                gray[y * width + x] = 40;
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
        let mut count_grid = Vec::new();
        let mut binary_runs = vec![BinaryTraceRun { y: 3, x0: 1, x1: 4 }];
        let mut row_offsets = vec![1, 2, 3];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 77;
        let mut component_runs_ready = true;
        let mut component_labels_ready = true;
        let mut component_labels_rooted = true;
        let mut component_bounds_ready = true;
        let mut component_geom_ready = true;
        let mut component_chains_ready = true;
        let mut component_extrema_ready = true;
        let mut scratch = TraceFastCellGridPrepareCountEmitCleanScratch::default();

        let report = TraceFastCellGridPrepareCountEmitCleaner::new(
            TraceFastCellGridPrepareCountEmitCleanConfig {
                mask_tile_size: 32,
                count_tile_size: 8,
                cell_size: 16,
                smooth_radius: 0,
                build_shifted: true,
                emit_counts: true,
                threshold: 5,
                min_range: 1,
                min_dark_pixels: 0,
                min_mixed_cell_range: 0,
            },
        )
        .apply(
            TraceFastCellGridPrepareCountEmitCleanArgs {
                luma: &gray,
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
                count_grid: &mut count_grid,
                binary_runs: &mut binary_runs,
                row_offsets: &mut row_offsets,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                component_runs_ready: &mut component_runs_ready,
                component_labels_ready: &mut component_labels_ready,
                component_labels_rooted: &mut component_labels_rooted,
                component_bounds_ready: &mut component_bounds_ready,
                component_geom_ready: &mut component_geom_ready,
                component_chains_ready: &mut component_chains_ready,
                component_extrema_ready: &mut component_extrema_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(
            report.prepare.cells,
            width.div_ceil(16) * height.div_ceil(16)
        );
        assert_eq!(
            report.count_emit.map(|count| count.mask_pixels),
            Some(report.mask_pixels)
        );
        assert!(report.mask_pixels > 0);
        assert_eq!(cached_mask_pixels, report.mask_pixels);
        assert!(!cache_ready);
        assert!(!count_grid.is_empty());
        assert!(binary_runs.is_empty());
        assert!(row_offsets.is_empty());
        assert!(!component_runs_ready);
        assert!(!component_labels_ready);
        assert!(!component_labels_rooted);
        assert!(!component_bounds_ready);
        assert!(!component_geom_ready);
        assert!(!component_chains_ready);
        assert!(!component_extrema_ready);
    }

    #[test]
    fn dual_grid_image_count_mask_builds_grids_and_emits_counts() {
        let gray = cached_grid_fixture();
        let mut mask = Vec::new();
        let mut counts = Vec::new();
        let mut regular_means = Vec::new();
        let mut regular_backgrounds = Vec::new();
        let mut regular_ranges = Vec::new();
        let mut regular_mins = Vec::new();
        let mut shifted_means = Vec::new();
        let mut shifted_backgrounds = Vec::new();
        let mut shifted_ranges = Vec::new();
        let mut shifted_mins = Vec::new();
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceDualGridImageCountMaskCleanScratch::default();

        let report =
            TraceDualGridImageCountMaskCleaner::new(TraceDualGridImageCountMaskCleanConfig {
                mask_tile_size: 4,
                count_tile_size: 2,
                cell_size: 4,
                smooth_radius: 0,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: usize::MAX,
            })
            .apply(
                TraceDualGridImageCountMaskCleanArgs {
                    luma: &gray,
                    mask: &mut mask,
                    counts: &mut counts,
                    width: 8,
                    height: 2,
                    regular_means: &mut regular_means,
                    regular_backgrounds: &mut regular_backgrounds,
                    regular_ranges: &mut regular_ranges,
                    regular_mins: &mut regular_mins,
                    shifted_means: &mut shifted_means,
                    shifted_backgrounds: &mut shifted_backgrounds,
                    shifted_ranges: &mut shifted_ranges,
                    shifted_mins: &mut shifted_mins,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, cached_mask_pixels);
        assert_eq!(report.tile_report.regular_tiles, regular_means.len());
        assert_eq!(report.tile_report.shifted_tiles, shifted_means.len());
        assert!(cache_ready);
        assert_eq!(mask.len(), gray.len());
        assert_eq!(counts.len(), 4);
        assert!(report.mask_pixels > 0);
    }

    #[test]
    fn cached_grid_mask_count_emit_dispatches_dual_count_mask_mode() {
        let gray = cached_grid_fixture();
        let mut mask = vec![9u8; 1];
        let mut counts = vec![9u8; 1];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceCachedGridMaskCountEmitCleanScratch::default();

        let report =
            TraceCachedGridMaskCountEmitCleaner::new(TraceCachedGridMaskCountEmitCleanConfig {
                mode: TraceCachedGridMaskCountEmitMode::DualCountMask,
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            })
            .emit(
                TraceCachedGridMaskCountEmitCleanArgs {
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
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert!(report.handled);
        assert_eq!(cached_mask_pixels, 10);
        assert!(cache_ready);
        assert_eq!(counts, vec![3, 1, 4, 2]);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0
            ]
        );
    }

    #[test]
    fn cached_grid_mask_count_run_emit_dispatches_count_mask_and_resets_component_state() {
        let gray = cached_grid_fixture();
        let mut mask = vec![9u8; 1];
        let mut counts = vec![9u8; 1];
        let mut active_counts = vec![1, 2, 3];
        let mut runs = vec![crate::ComponentRunRecord {
            y: 0,
            x0: 1,
            x1: 2,
            label: 0,
        }];
        let mut row_offsets = vec![1, 2, 3];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut runs_ready = true;
        let mut labels_ready = true;
        let mut labels_rooted = true;
        let mut bounds_ready = true;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch =
            TraceCachedGridMaskCountRunEmitCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceCachedGridMaskCountRunEmitCleaner::new(
            TraceCachedGridMaskCountRunEmitCleanConfig {
                mask_only: false,
                single_grid: false,
                fused_mask_runs: false,
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: usize::MAX,
            },
        )
        .emit(
            TraceCachedGridMaskCountRunEmitCleanArgs {
                gray: &gray,
                mask: &mut mask,
                counts: &mut counts,
                active_counts: &mut active_counts,
                width: 8,
                height: 2,
                tile_backgrounds: &[20, 20],
                tile_ranges: &[2, 2],
                tile_mins: &[0, 0],
                shifted_backgrounds: &[20, 20, 20],
                shifted_ranges: &[2, 2, 2],
                shifted_mins: &[0, 0, 0],
                active_cells: None,
                runs: &mut runs,
                row_offsets: &mut row_offsets,
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                runs_ready: &mut runs_ready,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
                geom_ready: &mut geom_ready,
                chains_ready: &mut chains_ready,
                extrema_ready: &mut extrema_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert!(!report.emitted_runs);
        assert!(report.count_emit.is_some());
        assert!(report.run_publish.is_none());
        assert!(active_counts.is_empty());
        assert_eq!(cached_mask_pixels, 10);
        assert!(cache_ready);
        assert!(!runs_ready);
        assert!(!labels_ready);
        assert!(!labels_rooted);
        assert!(!bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
        assert_eq!(counts, vec![3, 1, 4, 2]);
        assert_eq!(
            mask,
            vec![
                0, 255, 255, 0, 255, 255, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0
            ]
        );
    }

    #[test]
    fn cached_grid_run_publish_emits_runs_and_resets_label_state() {
        let gray = cached_grid_fixture();
        let mut runs = vec![crate::ComponentRunRecord {
            y: 9,
            x0: 1,
            x1: 2,
            label: 0,
        }];
        let mut row_offsets = vec![7, 8, 9];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 99;
        let mut labels_ready = true;
        let mut labels_rooted = true;
        let mut bounds_ready = true;
        let mut geom_ready = true;
        let mut chains_ready = true;
        let mut extrema_ready = true;
        let mut scratch =
            TraceCachedGridRunPublishCleanScratch::<crate::ComponentRunRecord>::default();

        let report = TraceCachedGridRunPublishCleaner::new(TraceCachedGridRunPublishCleanConfig {
            tile_size: 4,
            threshold: 5,
            min_range: 1,
            merge_gap: 0,
            clear_cache_before_publish: true,
        })
        .publish(
            TraceCachedGridRunPublishCleanArgs {
                gray: &gray,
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
                cache_ready: &mut cache_ready,
                cached_mask_pixels: &mut cached_mask_pixels,
                labels_ready: &mut labels_ready,
                labels_rooted: &mut labels_rooted,
                bounds_ready: &mut bounds_ready,
                geom_ready: &mut geom_ready,
                chains_ready: &mut chains_ready,
                extrema_ready: &mut extrema_ready,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, cached_mask_pixels);
        assert_eq!(report.run_count, runs.len());
        assert!(report.run_count > 0);
        assert_eq!(row_offsets.len(), 3);
        assert!(!cache_ready);
        assert!(!labels_ready);
        assert!(!labels_rooted);
        assert!(!bounds_ready);
        assert!(!geom_ready);
        assert!(!chains_ready);
        assert!(!extrema_ready);
    }

    #[test]
    fn cached_grid_mask_count_emit_dispatches_regular_mask_mode_and_clears_counts() {
        let gray = cached_grid_fixture();
        let mut mask = vec![9u8; 1];
        let mut counts = vec![7, 8, 9];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceCachedGridMaskCountEmitCleanScratch::default();

        let report =
            TraceCachedGridMaskCountEmitCleaner::new(TraceCachedGridMaskCountEmitCleanConfig {
                mode: TraceCachedGridMaskCountEmitMode::RegularMask,
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            })
            .emit(
                TraceCachedGridMaskCountEmitCleanArgs {
                    gray: &gray,
                    mask: &mut mask,
                    counts: &mut counts,
                    width: 8,
                    height: 2,
                    tile_backgrounds: &[20, 20],
                    tile_ranges: &[2, 2],
                    tile_mins: &[0, 0],
                    shifted_backgrounds: &[],
                    shifted_ranges: &[],
                    shifted_mins: &[],
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 10);
        assert!(report.handled);
        assert_eq!(cached_mask_pixels, 10);
        assert!(cache_ready);
        assert!(counts.is_empty());
    }

    #[test]
    fn cached_grid_mask_count_emit_reports_unhandled_when_cached_grids_are_missing() {
        let gray = cached_grid_fixture();
        let mut mask = vec![9u8; 1];
        let mut counts = vec![7, 8, 9];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceCachedGridMaskCountEmitCleanScratch::default();

        let report =
            TraceCachedGridMaskCountEmitCleaner::new(TraceCachedGridMaskCountEmitCleanConfig {
                mode: TraceCachedGridMaskCountEmitMode::DualMask,
                tile_size: 4,
                count_tile_size: 2,
                threshold: 5,
                min_range: 1,
                parallel: false,
                parallel_min_pixels: 1,
            })
            .emit_if_cached_grids_ready(
                TraceCachedGridMaskCountEmitCleanArgs {
                    gray: &gray,
                    mask: &mut mask,
                    counts: &mut counts,
                    width: 8,
                    height: 2,
                    tile_backgrounds: &[20, 20],
                    tile_ranges: &[2, 2],
                    tile_mins: &[0, 0],
                    shifted_backgrounds: &[],
                    shifted_ranges: &[],
                    shifted_mins: &[],
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                },
                &mut scratch,
            )
            .unwrap();

        assert!(!report.handled);
        assert_eq!(report.mask_pixels, 0);
        assert_eq!(mask, vec![9]);
        assert_eq!(counts, vec![7, 8, 9]);
        assert!(!cache_ready);
        assert_eq!(cached_mask_pixels, 0);
    }

    #[test]
    fn materializes_count_grid_trace_mode() {
        let mut mask = Vec::new();
        let counts = [0, 8, 24, 7];
        let mut cache_ready = false;
        let mut cached_mask_pixels = 0;
        let mut scratch = TraceMaskModeByteMaskMaterializeCleanScratch::default();

        let report = TraceMaskModeByteMaskMaterializeCleaner::default()
            .apply(
                TraceMaskModeByteMaskMaterializeCleanArgs {
                    mask: &mut mask,
                    counts: &counts,
                    width: 4,
                    height: 1,
                    cell_size: 1,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    mode: TraceMaskMode::TreeCountGe8,
                },
                &mut scratch,
            )
            .expect("materialize");

        assert!(report.handled);
        assert_eq!(report.mask_pixels, 2);
        assert_eq!(cached_mask_pixels, 2);
        assert!(cache_ready);
        assert_eq!(mask, [0, 255, 255, 0]);
    }

    #[test]
    fn returns_cached_fastedge_mask_pixels() {
        let mut mask = Vec::new();
        let counts = [];
        let mut cache_ready = true;
        let mut cached_mask_pixels = 17;
        let mut scratch = TraceMaskModeByteMaskMaterializeCleanScratch::default();

        let report = TraceMaskModeByteMaskMaterializeCleaner::default()
            .apply(
                TraceMaskModeByteMaskMaterializeCleanArgs {
                    mask: &mut mask,
                    counts: &counts,
                    width: 0,
                    height: 0,
                    cell_size: 1,
                    cache_ready: &mut cache_ready,
                    cached_mask_pixels: &mut cached_mask_pixels,
                    mode: TraceMaskMode::FullFastedge,
                },
                &mut scratch,
            )
            .expect("cache");

        assert!(report.handled);
        assert_eq!(report.mask_pixels, 17);
    }
}
