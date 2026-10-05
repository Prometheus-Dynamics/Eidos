use crate::{
    ByteMaskRoi, ByteMaskRoiBounds, ByteMaskRoiCoveragePruneArgs, ByteMaskRoiCoveragePruneConfig,
    ByteMaskRoiCoveragePruneMode, ByteMaskRoiCoveragePruneScratch, ByteMaskRoiCoveragePruner,
    ByteMaskRoiRefineArgs, ByteMaskRoiRefineConfig, ByteMaskRoiRefineScratch, ByteMaskRoiRefiner,
    CountGridComponentRoiGateConfig, CountGridRoiComponentRefineArgs,
    CountGridRoiComponentRefineConfig, CountGridRoiComponentRefineScratch,
    CountGridRoiComponentRefiner, CountGridRoiCoveragePruneArgs, CountGridRoiCoveragePruneConfig,
    CountGridRoiCoveragePruneScratch, CountGridRoiCoveragePruner, CountGridRoiRefineArgs,
    CountGridRoiRefineConfig, CountGridRoiRefineScratch, CountGridRoiRefiner,
    CountGridShapeGateConfig, EidosResult,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TraceRoiRefineMode {
    #[default]
    None,
    Trim,
    TrimSplit,
    TileTrim,
    TileTrimSplit,
    TileCc,
    TileCcGap,
}

impl TraceRoiRefineMode {
    pub fn enabled(self) -> bool {
        !matches!(self, Self::None)
    }

    pub fn uses_tile_counts(self) -> bool {
        matches!(
            self,
            Self::TileTrim | Self::TileTrimSplit | Self::TileCc | Self::TileCcGap
        )
    }

    fn uses_component_refine(self) -> bool {
        matches!(self, Self::TileCc | Self::TileCcGap)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceRoiRefineConfig {
    pub mode: TraceRoiRefineMode,
    pub tile_size: usize,
    pub pad: usize,
    pub split_gap: usize,
    pub low_gap_x100: usize,
    pub min_mask_pixels: usize,
    pub min_density_x1000: usize,
    pub max_density_x1000: usize,
    pub max_depth: usize,
    pub tile_threshold: u8,
    pub min_tiles: usize,
    pub max_aspect_x100: usize,
    pub min_side_coverage_x100: usize,
    pub min_shape_sides: usize,
    pub min_corner_coverage_x100: usize,
    pub min_shape_corners: usize,
}

impl Default for TraceRoiRefineConfig {
    fn default() -> Self {
        Self {
            mode: TraceRoiRefineMode::None,
            tile_size: 1,
            pad: 0,
            split_gap: 0,
            low_gap_x100: 0,
            min_mask_pixels: 0,
            min_density_x1000: 0,
            max_density_x1000: 0,
            max_depth: 0,
            tile_threshold: 1,
            min_tiles: 0,
            max_aspect_x100: 0,
            min_side_coverage_x100: 0,
            min_shape_sides: 0,
            min_corner_coverage_x100: 0,
            min_shape_corners: 0,
        }
    }
}

#[derive(Debug)]
pub struct TraceRoiRefineArgs<'a, R> {
    pub rois: &'a [R],
    pub mask: &'a [u8],
    pub counts: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceRoiRefineReport {
    pub input_count: usize,
    pub roi_count: usize,
}

#[derive(Debug, Default)]
pub struct TraceRoiRefineScratch {
    pub row_counts: Vec<usize>,
    pub col_counts: Vec<usize>,
    pub mask_rois: Vec<ByteMaskRoi>,
    pub count_rois: Vec<ByteMaskRoi>,
    pub count_component_refine: CountGridRoiComponentRefineScratch,
    dedup: eidos_geometry::HalfOpenBoxOverlapDedupScratch,
}

pub struct TraceRoiRefiner {
    config: TraceRoiRefineConfig,
}

impl TraceRoiRefiner {
    pub fn new(config: TraceRoiRefineConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceRoiRefineConfig {
        self.config
    }

    pub fn refine_into<R: ByteMaskRoiBounds>(
        &self,
        args: TraceRoiRefineArgs<'_, R>,
        scratch: &mut TraceRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<TraceRoiRefineReport> {
        let input_count = args.rois.len();
        dst.clear();
        if !self.config.mode.enabled() {
            extend_rois(args.rois, dst);
            return Ok(TraceRoiRefineReport {
                input_count,
                roi_count: dst.len(),
            });
        }

        if self.config.mode.uses_component_refine() {
            self.refine_from_count_components(args, scratch, dst);
        } else if self.config.mode.uses_tile_counts() {
            self.refine_from_counts_trim(args, scratch, dst)?;
        } else {
            self.refine_from_mask(args, scratch, dst)?;
        }

        Ok(TraceRoiRefineReport {
            input_count,
            roi_count: dst.len(),
        })
    }

    fn refine_from_mask<R: ByteMaskRoiBounds>(
        &self,
        args: TraceRoiRefineArgs<'_, R>,
        scratch: &mut TraceRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<()> {
        let mut refine_scratch = ByteMaskRoiRefineScratch {
            row_counts: core::mem::take(&mut scratch.row_counts),
            col_counts: core::mem::take(&mut scratch.col_counts),
        };
        scratch.mask_rois.clear();
        ByteMaskRoiRefiner::new(ByteMaskRoiRefineConfig {
            pad: self.config.pad,
            split_gap: self.config.split_gap,
            low_gap_x100: self.config.low_gap_x100,
            min_mask_pixels: self.config.min_mask_pixels,
            min_density_x1000: self.config.min_density_x1000,
            max_density_x1000: self.config.max_density_x1000,
            max_depth: self.config.max_depth,
            split: self.config.mode == TraceRoiRefineMode::TrimSplit,
        })
        .refine_into(
            ByteMaskRoiRefineArgs {
                rois: args.rois,
                mask: args.mask,
                width: args.frame_width,
                height: args.frame_height,
            },
            &mut refine_scratch,
            &mut scratch.mask_rois,
        )?;
        scratch.row_counts = refine_scratch.row_counts;
        scratch.col_counts = refine_scratch.col_counts;
        append_deduped(&scratch.mask_rois, dst, &mut scratch.dedup);
        Ok(())
    }

    fn refine_from_counts_trim<R: ByteMaskRoiBounds>(
        &self,
        args: TraceRoiRefineArgs<'_, R>,
        scratch: &mut TraceRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<()> {
        let cols = args.frame_width / self.config.tile_size.max(1);
        let rows = args.frame_height / self.config.tile_size.max(1);
        if self.config.tile_size == 0 || cols == 0 || rows == 0 {
            extend_rois(args.rois, dst);
            return Ok(());
        }
        if args.counts.len() < cols.saturating_mul(rows) {
            extend_rois(args.rois, dst);
            return Ok(());
        }

        let mut refine_scratch = CountGridRoiRefineScratch {
            row_counts: core::mem::take(&mut scratch.row_counts),
            col_counts: core::mem::take(&mut scratch.col_counts),
        };
        scratch.count_rois.clear();
        CountGridRoiRefiner::new(CountGridRoiRefineConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.tile_threshold,
            pad: self.config.pad,
            split_gap_pixels: self.config.split_gap,
            low_gap_x100: self.config.low_gap_x100,
            min_evidence: self.config.min_mask_pixels,
            min_tiles: self.config.min_tiles,
            min_density_x1000: self.config.min_density_x1000,
            max_density_x1000: self.config.max_density_x1000,
            max_aspect_x100: self.config.max_aspect_x100,
            min_side_coverage_x100: self.config.min_side_coverage_x100,
            min_shape_sides: self.config.min_shape_sides,
            min_corner_coverage_x100: self.config.min_corner_coverage_x100,
            min_shape_corners: self.config.min_shape_corners,
            max_depth: self.config.max_depth,
            split: self.config.mode == TraceRoiRefineMode::TileTrimSplit,
        })
        .refine_into(
            CountGridRoiRefineArgs {
                rois: args.rois,
                counts: args.counts,
                cols,
                rows,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut refine_scratch,
            &mut scratch.count_rois,
        )?;
        scratch.row_counts = refine_scratch.row_counts;
        scratch.col_counts = refine_scratch.col_counts;
        append_deduped(&scratch.count_rois, dst, &mut scratch.dedup);
        Ok(())
    }

    fn refine_from_count_components<R: ByteMaskRoiBounds>(
        &self,
        args: TraceRoiRefineArgs<'_, R>,
        scratch: &mut TraceRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) {
        let cols = args.frame_width / self.config.tile_size.max(1);
        let rows = args.frame_height / self.config.tile_size.max(1);
        CountGridRoiComponentRefiner::new(CountGridRoiComponentRefineConfig {
            tile_size: self.config.tile_size,
            threshold: self.config.tile_threshold,
            bridge_one_inactive_tile: self.config.mode == TraceRoiRefineMode::TileCcGap,
            gate: CountGridComponentRoiGateConfig {
                pad: self.config.pad,
                min_tiles: self.config.min_tiles,
                min_evidence: self.config.min_mask_pixels,
                min_density_x1000: self.config.min_density_x1000,
                max_density_x1000: self.config.max_density_x1000,
                max_aspect_x100: self.config.max_aspect_x100,
                shape: CountGridShapeGateConfig {
                    tile_threshold: self.config.tile_threshold,
                    min_side_coverage_x100: self.config.min_side_coverage_x100,
                    min_shape_sides: self.config.min_shape_sides,
                    min_corner_coverage_x100: self.config.min_corner_coverage_x100,
                    min_shape_corners: self.config.min_shape_corners,
                },
            },
        })
        .refine_into(
            CountGridRoiComponentRefineArgs {
                rois: args.rois,
                counts: args.counts,
                cols,
                rows,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.count_component_refine,
            dst,
        );
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceRoiCoveragePruneMode {
    Pixels,
    Tiles {
        tile_size: usize,
    },
    CountGrid {
        tile_size: usize,
        active_threshold: u8,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceRoiCoveragePruneConfig {
    pub cover_x100: usize,
    pub min_area: usize,
    pub mode: TraceRoiCoveragePruneMode,
}

#[derive(Debug)]
pub struct TraceRoiCoveragePruneArgs<'a, R> {
    pub rois: &'a [R],
    pub counts: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TraceRoiCoveragePruneReport {
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TraceRoiCoveragePruneScratch {
    pub coverage_prune: ByteMaskRoiCoveragePruneScratch,
    pub coverage_rois: Vec<ByteMaskRoi>,
    pub count_coverage_prune: CountGridRoiCoveragePruneScratch,
    pub count_coverage_rois: Vec<ByteMaskRoi>,
}

pub struct TraceRoiCoveragePruner {
    config: TraceRoiCoveragePruneConfig,
}

impl TraceRoiCoveragePruner {
    pub fn new(config: TraceRoiCoveragePruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceRoiCoveragePruneConfig {
        self.config
    }

    pub fn prune_into<R: ByteMaskRoiBounds>(
        &self,
        args: TraceRoiCoveragePruneArgs<'_, R>,
        scratch: &mut TraceRoiCoveragePruneScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> TraceRoiCoveragePruneReport {
        dst.clear();
        match self.config.mode {
            TraceRoiCoveragePruneMode::Pixels | TraceRoiCoveragePruneMode::Tiles { .. } => {
                let mode = match self.config.mode {
                    TraceRoiCoveragePruneMode::Pixels => ByteMaskRoiCoveragePruneMode::Pixels,
                    TraceRoiCoveragePruneMode::Tiles { tile_size } => {
                        ByteMaskRoiCoveragePruneMode::Tiles { tile_size }
                    }
                    TraceRoiCoveragePruneMode::CountGrid { .. } => unreachable!(),
                };
                scratch.coverage_rois.clear();
                ByteMaskRoiCoveragePruner::new(ByteMaskRoiCoveragePruneConfig {
                    cover_x100: self.config.cover_x100,
                    min_area: self.config.min_area,
                    mode,
                })
                .prune_into(
                    ByteMaskRoiCoveragePruneArgs {
                        rois: args.rois,
                        width: args.frame_width,
                        height: args.frame_height,
                    },
                    &mut scratch.coverage_prune,
                    &mut scratch.coverage_rois,
                );
                dst.extend(scratch.coverage_rois.iter().copied());
            }
            TraceRoiCoveragePruneMode::CountGrid {
                tile_size,
                active_threshold,
            } => {
                scratch.count_coverage_rois.clear();
                CountGridRoiCoveragePruner::new(CountGridRoiCoveragePruneConfig {
                    cover_x100: self.config.cover_x100,
                    min_area: self.config.min_area,
                    active_threshold,
                })
                .prune_into(
                    CountGridRoiCoveragePruneArgs {
                        rois: args.rois,
                        counts: args.counts,
                        width: args.frame_width,
                        height: args.frame_height,
                        tile_size,
                    },
                    &mut scratch.count_coverage_prune,
                    &mut scratch.count_coverage_rois,
                );
                dst.extend(scratch.count_coverage_rois.iter().copied());
            }
        }
        TraceRoiCoveragePruneReport {
            kept_count: dst.len(),
        }
    }
}

fn extend_rois<R: ByteMaskRoiBounds>(rois: &[R], dst: &mut Vec<ByteMaskRoi>) {
    dst.extend(rois.iter().map(|roi| ByteMaskRoi {
        x0: roi.x0(),
        y0: roi.y0(),
        x1: roi.x1(),
        y1: roi.y1(),
    }));
}

fn append_deduped(
    rois: &[ByteMaskRoi],
    dst: &mut Vec<ByteMaskRoi>,
    scratch: &mut eidos_geometry::HalfOpenBoxOverlapDedupScratch,
) {
    let deduper = eidos_geometry::HalfOpenBoxOverlapDeduper::default();
    for roi in rois.iter().copied() {
        deduper.insert_in_place(dst, roi, scratch);
    }
    deduper.dedup_in_place(dst, scratch);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roi(x0: usize, y0: usize, x1: usize, y1: usize) -> ByteMaskRoi {
        ByteMaskRoi { x0, y0, x1, y1 }
    }

    #[test]
    fn trace_roi_refiner_passes_disabled_rois_through() {
        let rois = [roi(1, 2, 5, 7)];
        let mut scratch = TraceRoiRefineScratch::default();
        let mut dst = Vec::new();

        let report = TraceRoiRefiner::new(TraceRoiRefineConfig::default())
            .refine_into(
                TraceRoiRefineArgs {
                    rois: &rois,
                    mask: &[],
                    counts: &[],
                    frame_width: 8,
                    frame_height: 8,
                },
                &mut scratch,
                &mut dst,
            )
            .unwrap();

        assert_eq!(report.roi_count, 1);
        assert_eq!(dst, rois);
    }

    #[test]
    fn trace_roi_refiner_trims_from_byte_mask() {
        let mut mask = vec![0; 8 * 8];
        for y in 3..6 {
            for x in 2..5 {
                mask[y * 8 + x] = 255;
            }
        }
        let mut config = TraceRoiRefineConfig {
            mode: TraceRoiRefineMode::Trim,
            min_mask_pixels: 1,
            ..TraceRoiRefineConfig::default()
        };
        config.tile_size = 2;
        let mut scratch = TraceRoiRefineScratch::default();
        let mut dst = Vec::new();

        TraceRoiRefiner::new(config)
            .refine_into(
                TraceRoiRefineArgs {
                    rois: &[roi(0, 0, 8, 8)],
                    mask: &mask,
                    counts: &[],
                    frame_width: 8,
                    frame_height: 8,
                },
                &mut scratch,
                &mut dst,
            )
            .unwrap();

        assert_eq!(dst, [roi(2, 3, 5, 6)]);
    }

    #[test]
    fn trace_roi_coverage_pruner_drops_redundant_pixel_rois() {
        let rois = [roi(0, 0, 4, 4), roi(0, 0, 4, 4), roi(4, 4, 8, 8)];
        let mut scratch = TraceRoiCoveragePruneScratch::default();
        let mut dst = Vec::new();

        let report = TraceRoiCoveragePruner::new(TraceRoiCoveragePruneConfig {
            cover_x100: 90,
            min_area: 1,
            mode: TraceRoiCoveragePruneMode::Pixels,
        })
        .prune_into(
            TraceRoiCoveragePruneArgs {
                rois: &rois,
                counts: &[],
                frame_width: 8,
                frame_height: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.kept_count, 2);
        assert_eq!(dst, [roi(0, 0, 4, 4), roi(4, 4, 8, 8)]);
    }
}
