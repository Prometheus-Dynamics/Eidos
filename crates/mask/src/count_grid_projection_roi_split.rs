use crate::ByteMaskRoi;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridProjectionRoiSplitArgs<'a> {
    pub counts: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridProjectionRoiSplitConfig {
    pub mode: CountGridProjectionRoiSplitMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountGridProjectionRoiSplitMode {
    Gap16,
    CountGrid,
    CountGridHysteresis,
    CountGridHysteresisNoForce,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridProjectionRoiSplitReport {
    pub rois: Vec<ByteMaskRoi>,
    pub components: usize,
    pub output_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridProjectionRoiSplitScratch {
    split: eidos_geometry::ProjectionSplitBoxScratch,
}

pub struct CountGridProjectionRoiSplitter {
    config: CountGridProjectionRoiSplitConfig,
}

pub type CountGridProjectionRoiSplitCleanArgs<'a> = CountGridProjectionRoiSplitArgs<'a>;
pub type CountGridProjectionRoiSplitCleanConfig = CountGridProjectionRoiSplitConfig;
pub type CountGridProjectionRoiSplitCleanReport = CountGridProjectionRoiSplitReport;
pub type CountGridProjectionRoiSplitCleanScratch = CountGridProjectionRoiSplitScratch;

pub struct CountGridProjectionRoiSplitCleaner {
    splitter: CountGridProjectionRoiSplitter,
}

impl CountGridProjectionRoiSplitter {
    pub fn new(config: CountGridProjectionRoiSplitConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridProjectionRoiSplitConfig {
        self.config
    }

    pub fn split(
        &self,
        args: CountGridProjectionRoiSplitArgs<'_>,
        scratch: &mut CountGridProjectionRoiSplitScratch,
    ) -> CountGridProjectionRoiSplitReport {
        let cols = if args.tile_size == 0 {
            0
        } else {
            args.frame_width / args.tile_size
        };
        let rows = if args.tile_size == 0 {
            0
        } else {
            args.frame_height / args.tile_size
        };
        let mut rois = Vec::new();
        let report =
            eidos_geometry::ProjectionSplitBoxer::new(self.geometry_config(args.tile_size)).split(
                eidos_geometry::ProjectionSplitBoxArgs {
                    counts: args.counts,
                    cols,
                    rows,
                    width: args.frame_width,
                    height: args.frame_height,
                },
                &mut scratch.split,
                &mut rois,
            );

        CountGridProjectionRoiSplitReport {
            output_count: rois.len(),
            rois,
            components: report.components,
        }
    }

    fn geometry_config(&self, cell_size: usize) -> eidos_geometry::ProjectionSplitBoxConfig {
        match self.config.mode {
            CountGridProjectionRoiSplitMode::Gap16 => eidos_geometry::ProjectionSplitBoxConfig {
                active_threshold: 16,
                seed_threshold: None,
                cell_size,
                max_cells_wide: 20,
                max_cells_high: 20,
                max_cell_area: 220,
                max_depth: 8,
                pad: 4,
                split_mode: eidos_geometry::ProjectionSplitMode::BestValley {
                    valley_frac_num: 30,
                    valley_frac_den: 100,
                },
            },
            CountGridProjectionRoiSplitMode::CountGrid => {
                eidos_geometry::ProjectionSplitBoxConfig {
                    active_threshold: 20,
                    seed_threshold: None,
                    cell_size,
                    max_cells_wide: 16,
                    max_cells_high: 16,
                    max_cell_area: 180,
                    max_depth: 10,
                    pad: 8,
                    split_mode: eidos_geometry::ProjectionSplitMode::ForcedValley {
                        search_radius: 16,
                        max_ratio_num: 70,
                        max_ratio_den: 100,
                    },
                }
            }
            CountGridProjectionRoiSplitMode::CountGridHysteresis => {
                eidos_geometry::ProjectionSplitBoxConfig {
                    active_threshold: 16,
                    seed_threshold: Some(24),
                    cell_size,
                    max_cells_wide: 20,
                    max_cells_high: 20,
                    max_cell_area: 260,
                    max_depth: 10,
                    pad: 6,
                    split_mode: eidos_geometry::ProjectionSplitMode::ForcedValley {
                        search_radius: 20,
                        max_ratio_num: 75,
                        max_ratio_den: 100,
                    },
                }
            }
            CountGridProjectionRoiSplitMode::CountGridHysteresisNoForce => {
                eidos_geometry::ProjectionSplitBoxConfig {
                    active_threshold: 16,
                    seed_threshold: Some(24),
                    cell_size,
                    max_cells_wide: 24,
                    max_cells_high: 24,
                    max_cell_area: 360,
                    max_depth: 10,
                    pad: 6,
                    split_mode: eidos_geometry::ProjectionSplitMode::BestValley {
                        valley_frac_num: 75,
                        valley_frac_den: 100,
                    },
                }
            }
        }
    }
}

impl CountGridProjectionRoiSplitCleaner {
    pub fn new(config: CountGridProjectionRoiSplitCleanConfig) -> Self {
        Self {
            splitter: CountGridProjectionRoiSplitter::new(config),
        }
    }

    pub fn config(&self) -> CountGridProjectionRoiSplitCleanConfig {
        self.splitter.config()
    }

    pub fn split(
        &self,
        args: CountGridProjectionRoiSplitCleanArgs<'_>,
        scratch: &mut CountGridProjectionRoiSplitCleanScratch,
    ) -> CountGridProjectionRoiSplitCleanReport {
        self.splitter.split(args, scratch)
    }
}

impl Default for CountGridProjectionRoiSplitter {
    fn default() -> Self {
        Self::new(CountGridProjectionRoiSplitConfig {
            mode: CountGridProjectionRoiSplitMode::CountGridHysteresis,
        })
    }
}

impl Default for CountGridProjectionRoiSplitCleaner {
    fn default() -> Self {
        Self::new(CountGridProjectionRoiSplitCleanConfig {
            mode: CountGridProjectionRoiSplitMode::CountGridHysteresis,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_count_grid_projection_into_component_rois() {
        let counts = [
            24, 24, 0, 24, 24, //
            24, 24, 0, 24, 24, //
            24, 24, 0, 24, 24, //
        ];
        let mut scratch = CountGridProjectionRoiSplitScratch::default();
        let report = CountGridProjectionRoiSplitter::new(CountGridProjectionRoiSplitConfig {
            mode: CountGridProjectionRoiSplitMode::CountGrid,
        })
        .split(
            CountGridProjectionRoiSplitArgs {
                counts: &counts,
                frame_width: 40,
                frame_height: 24,
                tile_size: 8,
            },
            &mut scratch,
        );

        assert_eq!(report.components, 2);
        assert_eq!(report.output_count, 2);
    }

    #[test]
    fn hysteresis_mode_requires_seed_support() {
        let counts = [16, 16, 16, 16];
        let mut scratch = CountGridProjectionRoiSplitScratch::default();
        let report = CountGridProjectionRoiSplitter::new(CountGridProjectionRoiSplitConfig {
            mode: CountGridProjectionRoiSplitMode::CountGridHysteresis,
        })
        .split(
            CountGridProjectionRoiSplitArgs {
                counts: &counts,
                frame_width: 16,
                frame_height: 16,
                tile_size: 8,
            },
            &mut scratch,
        );

        assert_eq!(report.components, 0);
        assert_eq!(report.output_count, 0);
    }
}
