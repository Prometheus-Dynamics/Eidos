use crate::{
    BinaryRun, ComponentRowRunOnlineBoundsAppendArgs, ComponentRowRunOnlineBoundsAppendConfig,
    ComponentRowRunOnlineBoundsAppendScratch, ComponentRowRunOnlineBoundsAppender,
    ComponentRowRunRecord, EidosResult, FastCellGridExactRunArgs, FastCellGridExactRunBuilder,
    FastCellGridExactRunConfig, FastCellGridExactRunScratch, PackedComponentRun,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::HalfOpenBoxU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastCellGridExactPackedComponentRunsConfig {
    pub exact_run: FastCellGridExactRunConfig,
    pub label: ComponentRowRunOnlineBoundsAppendConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastCellGridExactPackedComponentRunsReport {
    pub binary_runs: usize,
    pub packed_runs: usize,
}

#[allow(clippy::too_many_arguments)]
pub struct FastCellGridExactPackedComponentRunsArgs<'a> {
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
    pub binary_runs: &'a mut Vec<BinaryRun>,
    pub previous_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub current_runs: &'a mut Vec<ComponentRowRunRecord>,
    pub parent: &'a mut Vec<usize>,
    pub component_x0: &'a mut Vec<usize>,
    pub component_y0: &'a mut Vec<usize>,
    pub component_x1: &'a mut Vec<usize>,
    pub component_y1: &'a mut Vec<usize>,
    pub component_pixels: &'a mut Vec<usize>,
    pub packed_runs: &'a mut Vec<PackedComponentRun>,
}

#[derive(Default)]
pub struct FastCellGridExactPackedComponentRunBuilder;

pub type TraceFastCellGridExactPackedComponentRunsArgs<'a> =
    FastCellGridExactPackedComponentRunsArgs<'a>;
pub type TraceFastCellGridExactPackedComponentRunsConfig =
    FastCellGridExactPackedComponentRunsConfig;
pub type TraceFastCellGridExactPackedComponentRunsReport =
    FastCellGridExactPackedComponentRunsReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceFastCellGridExactPackedComponentRunsScratch {
    exact: FastCellGridExactRunScratch,
    label: ComponentRowRunOnlineBoundsAppendScratch,
}

#[derive(Default)]
pub struct TraceFastCellGridExactPackedComponentRunBuilder;

pub type TraceFastCellGridExactPackedComponentRunsCleanArgs<'a> =
    TraceFastCellGridExactPackedComponentRunsArgs<'a>;
pub type TraceFastCellGridExactPackedComponentRunsCleanConfig =
    TraceFastCellGridExactPackedComponentRunsConfig;
pub type TraceFastCellGridExactPackedComponentRunsCleanReport =
    TraceFastCellGridExactPackedComponentRunsReport;
pub type TraceFastCellGridExactPackedComponentRunsCleanScratch =
    TraceFastCellGridExactPackedComponentRunsScratch;

#[derive(Default)]
pub struct TraceFastCellGridExactPackedComponentRunCleaner;

impl FastCellGridExactPackedComponentRunBuilder {
    pub fn build_into(
        &self,
        mut args: FastCellGridExactPackedComponentRunsArgs<'_>,
        config: FastCellGridExactPackedComponentRunsConfig,
        exact_scratch: &mut FastCellGridExactRunScratch,
        label_scratch: &mut ComponentRowRunOnlineBoundsAppendScratch,
    ) -> EidosResult<FastCellGridExactPackedComponentRunsReport> {
        let exact = FastCellGridExactRunBuilder::new(config.exact_run)?;
        let mut binary_runs = core::mem::take(args.binary_runs);
        binary_runs.clear();
        exact.build_into(
            FastCellGridExactRunArgs {
                luma: args.luma,
                width: args.width,
                height: args.height,
                roi: args.roi,
                tile_backgrounds: args.tile_backgrounds,
                tile_ranges: args.tile_ranges,
                tile_mins: args.tile_mins,
                shifted_backgrounds: args.shifted_backgrounds,
                shifted_ranges: args.shifted_ranges,
                shifted_mins: args.shifted_mins,
                cell_mins: args.cell_mins,
                cell_maxs: args.cell_maxs,
            },
            exact_scratch,
            &mut binary_runs,
        );

        args.previous_runs.clear();
        let mut current_y = None;
        let mut previous_start = 0usize;
        let packed_start = args.packed_runs.len();
        let labeler = ComponentRowRunOnlineBoundsAppender::new(config.label);
        for run in binary_runs.iter().copied() {
            let y = run.y as usize;
            if current_y != Some(y) {
                if current_y.is_some() {
                    args.previous_runs.clear();
                    core::mem::swap(args.previous_runs, args.current_runs);
                }
                args.current_runs.clear();
                previous_start = 0;
                current_y = Some(y);
            }
            append_packed_labeled_run(
                &labeler,
                y,
                run.start_x as usize,
                run.end_x as usize,
                &mut previous_start,
                &mut args,
                label_scratch,
            )?;
        }
        if current_y.is_some() {
            args.previous_runs.clear();
            core::mem::swap(args.previous_runs, args.current_runs);
        }
        let binary_run_count = binary_runs.len();
        *args.binary_runs = binary_runs;
        Ok(FastCellGridExactPackedComponentRunsReport {
            binary_runs: binary_run_count,
            packed_runs: args.packed_runs.len().saturating_sub(packed_start),
        })
    }
}

impl TraceFastCellGridExactPackedComponentRunBuilder {
    pub fn build_into(
        &self,
        args: TraceFastCellGridExactPackedComponentRunsArgs<'_>,
        config: TraceFastCellGridExactPackedComponentRunsConfig,
        scratch: &mut TraceFastCellGridExactPackedComponentRunsScratch,
    ) -> EidosResult<TraceFastCellGridExactPackedComponentRunsReport> {
        FastCellGridExactPackedComponentRunBuilder.build_into(
            args,
            config,
            &mut scratch.exact,
            &mut scratch.label,
        )
    }
}

impl TraceFastCellGridExactPackedComponentRunCleaner {
    pub fn build_into(
        &self,
        args: TraceFastCellGridExactPackedComponentRunsCleanArgs<'_>,
        config: TraceFastCellGridExactPackedComponentRunsCleanConfig,
        scratch: &mut TraceFastCellGridExactPackedComponentRunsCleanScratch,
    ) -> EidosResult<TraceFastCellGridExactPackedComponentRunsCleanReport> {
        TraceFastCellGridExactPackedComponentRunBuilder.build_into(args, config, scratch)
    }
}

#[allow(clippy::too_many_arguments)]
fn append_packed_labeled_run(
    labeler: &ComponentRowRunOnlineBoundsAppender,
    y: usize,
    x0: usize,
    x1: usize,
    previous_start: &mut usize,
    args: &mut FastCellGridExactPackedComponentRunsArgs<'_>,
    scratch: &mut ComponentRowRunOnlineBoundsAppendScratch,
) -> EidosResult<()> {
    if x0 >= x1 || y > u16::MAX as usize || x1 > u16::MAX as usize {
        return Ok(());
    }
    if args.parent.len() > u32::MAX as usize {
        return Ok(());
    }
    let report = labeler.append(
        ComponentRowRunOnlineBoundsAppendArgs {
            y,
            x0,
            x1,
            previous_runs: args.previous_runs.as_slice(),
            current_runs: args.current_runs,
            previous_start,
            parent: args.parent,
            component_x0: args.component_x0,
            component_y0: args.component_y0,
            component_x1: args.component_x1,
            component_y1: args.component_y1,
            component_pixels: args.component_pixels,
        },
        scratch,
    )?;
    if report.appended {
        args.packed_runs.push(PackedComponentRun {
            y: y as u16,
            x0: x0 as u16,
            x1: x1 as u16,
            label: report.label as u32,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_exact_packed_component_runs_reject_invalid_exact_config() {
        let mut binary_runs = Vec::new();
        let mut previous_runs = Vec::new();
        let mut current_runs = Vec::new();
        let mut parent = Vec::new();
        let mut component_x0 = Vec::new();
        let mut component_y0 = Vec::new();
        let mut component_x1 = Vec::new();
        let mut component_y1 = Vec::new();
        let mut component_pixels = Vec::new();
        let mut packed_runs = Vec::new();
        let mut scratch = TraceFastCellGridExactPackedComponentRunsScratch::default();

        let err = TraceFastCellGridExactPackedComponentRunBuilder
            .build_into(
                TraceFastCellGridExactPackedComponentRunsArgs {
                    luma: &[],
                    width: 0,
                    height: 0,
                    roi: HalfOpenBoxU {
                        x0: 0,
                        y0: 0,
                        x1: 0,
                        y1: 0,
                    },
                    tile_backgrounds: &[],
                    tile_ranges: &[],
                    tile_mins: &[],
                    shifted_backgrounds: &[],
                    shifted_ranges: &[],
                    shifted_mins: &[],
                    cell_mins: &[],
                    cell_maxs: &[],
                    binary_runs: &mut binary_runs,
                    previous_runs: &mut previous_runs,
                    current_runs: &mut current_runs,
                    parent: &mut parent,
                    component_x0: &mut component_x0,
                    component_y0: &mut component_y0,
                    component_x1: &mut component_x1,
                    component_y1: &mut component_y1,
                    component_pixels: &mut component_pixels,
                    packed_runs: &mut packed_runs,
                },
                TraceFastCellGridExactPackedComponentRunsConfig {
                    exact_run: FastCellGridExactRunConfig {
                        mask_tile: 3,
                        ..FastCellGridExactRunConfig::default()
                    },
                    label: ComponentRowRunOnlineBoundsAppendConfig::default(),
                },
                &mut scratch,
            )
            .unwrap_err();

        assert!(matches!(
            err,
            crate::EidosError::InvalidFrameDescriptor { .. }
        ));
    }
}
