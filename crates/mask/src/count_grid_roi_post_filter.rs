use crate::{
    ByteMaskRoi, CountGridRoiBridgeMergeArgs, CountGridRoiBridgeMergeScratch,
    CountGridRoiBridgeMerger, CountGridRoiCellDensityFilter, CountGridRoiCellDensityFilterArgs,
    CountGridRoiCellDensityFilterConfig, CountGridRoiCellDensityFilterScratch, EidosResult,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::{
    HalfOpenBoxContainedChildPruneArgs, HalfOpenBoxContainedChildPruneConfig,
    HalfOpenBoxContainedChildPruneScratch, HalfOpenBoxContainedChildPruner,
    HalfOpenBoxExactDedupArgs, HalfOpenBoxExactDedupScratch, HalfOpenBoxExactDeduper,
    HalfOpenBoxLargeParentPruneArgs, HalfOpenBoxLargeParentPruneScratch,
    HalfOpenBoxLargeParentPruner, HalfOpenBoxMergeArgs, HalfOpenBoxMergeConfig,
    HalfOpenBoxMergeFilter, HalfOpenBoxMergePolicy, HalfOpenBoxMergeScratch,
};

#[derive(Debug)]
pub struct CountGridRoiPostFilterArgs<'a> {
    pub rois: Vec<ByteMaskRoi>,
    pub counts: Option<&'a [u8]>,
    pub active: Option<&'a [u8]>,
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridRoiPostFilterConfig {
    pub mode: CountGridRoiPostFilterMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountGridRoiPostFilterMode {
    Gap16,
    CountGrid,
    CountGridHysteresis,
    CountGridHysteresisAxisDensity6,
    CountGridHysteresisSupportSmallUnion,
    CountGridHysteresisSupportSmallUnionOverlap,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiPostFilterReport {
    pub rois: Vec<ByteMaskRoi>,
    pub input_count: usize,
    pub output_count: usize,
}

#[derive(Debug, Default)]
pub struct CountGridRoiPostFilterScratch {
    contained: HalfOpenBoxContainedChildPruneScratch,
    large_parent: HalfOpenBoxLargeParentPruneScratch,
    dedup: HalfOpenBoxExactDedupScratch,
    merge: HalfOpenBoxMergeScratch,
    bridge: CountGridRoiBridgeMergeScratch,
    density: CountGridRoiCellDensityFilterScratch,
    tmp: Vec<ByteMaskRoi>,
}

pub struct CountGridRoiPostFilter {
    config: CountGridRoiPostFilterConfig,
}

pub type CountGridRoiPostFilterCleanArgs<'a> = CountGridRoiPostFilterArgs<'a>;
pub type CountGridRoiPostFilterCleanConfig = CountGridRoiPostFilterConfig;
pub type CountGridRoiPostFilterCleanReport = CountGridRoiPostFilterReport;
pub type CountGridRoiPostFilterCleanScratch = CountGridRoiPostFilterScratch;

pub struct CountGridRoiPostFilterCleaner {
    filter: CountGridRoiPostFilter,
}

impl CountGridRoiPostFilter {
    pub fn new(config: CountGridRoiPostFilterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiPostFilterConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: CountGridRoiPostFilterArgs<'_>,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> EidosResult<CountGridRoiPostFilterReport> {
        let input_count = args.rois.len();
        let rois = match self.config.mode {
            CountGridRoiPostFilterMode::Gap16 => {
                self.filter_gap16(args.rois, args.frame_width, args.frame_height, scratch)
            }
            CountGridRoiPostFilterMode::CountGrid => {
                self.filter_count_grid(args.rois, args.frame_width, args.frame_height, scratch)
            }
            CountGridRoiPostFilterMode::CountGridHysteresis => self.filter_count_grid_hysteresis(
                args.rois,
                args.frame_width,
                args.frame_height,
                scratch,
            ),
            CountGridRoiPostFilterMode::CountGridHysteresisAxisDensity6 => {
                self.filter_count_grid_hysteresis_axis_density6(args, scratch)
            }
            CountGridRoiPostFilterMode::CountGridHysteresisSupportSmallUnion => {
                self.filter_count_grid_hysteresis_support_small_union(args, scratch, false)
            }
            CountGridRoiPostFilterMode::CountGridHysteresisSupportSmallUnionOverlap => {
                self.filter_count_grid_hysteresis_support_small_union(args, scratch, true)
            }
        };
        Ok(CountGridRoiPostFilterReport {
            output_count: rois.len(),
            rois,
            input_count,
        })
    }

    fn filter_gap16(
        &self,
        mut rois: Vec<ByteMaskRoi>,
        width: usize,
        height: usize,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        rois = self.drop_large_parent_boxes(rois, width, height, scratch);
        rois = self.remove_contained_child_boxes(rois, width, height, 100, scratch);
        rois.retain(|b| b.area() >= 512);
        rois = expand_boxes(rois, width, height, 2);
        rois = self.merge_boxes_by_policy(
            rois,
            width,
            height,
            HalfOpenBoxMergePolicy::Gap {
                gap: 16,
                max_frame_percent: 12,
            },
            scratch,
        );
        rois = self.remove_contained_child_boxes(rois, width, height, 100, scratch);
        self.dedupe_boxes(rois, scratch)
    }

    fn filter_count_grid(
        &self,
        mut rois: Vec<ByteMaskRoi>,
        width: usize,
        height: usize,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        rois = self.dedupe_boxes(rois, scratch);
        rois = self.remove_contained_child_boxes(rois, width, height, 50, scratch);
        rois = self.merge_boxes_by_policy(
            rois,
            width,
            height,
            HalfOpenBoxMergePolicy::CountGridStrict,
            scratch,
        );
        rois = self.remove_contained_child_boxes(rois, width, height, 50, scratch);
        self.dedupe_boxes(rois, scratch)
    }

    fn filter_count_grid_hysteresis(
        &self,
        mut rois: Vec<ByteMaskRoi>,
        width: usize,
        height: usize,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        rois = self.dedupe_boxes(rois, scratch);
        rois = self.remove_contained_child_boxes(rois, width, height, 50, scratch);
        rois = self.merge_boxes_by_policy(
            rois,
            width,
            height,
            HalfOpenBoxMergePolicy::CountGridHysteresis,
            scratch,
        );
        rois = self.remove_contained_child_boxes(rois, width, height, 50, scratch);
        self.dedupe_boxes(rois, scratch)
    }

    fn filter_count_grid_hysteresis_axis_density6(
        &self,
        args: CountGridRoiPostFilterArgs<'_>,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        let CountGridRoiPostFilterArgs {
            rois,
            counts,
            active: _,
            frame_width,
            frame_height,
            tile_size,
        } = args;
        let mut rois = self.dedupe_boxes(rois, scratch);
        rois = self.remove_contained_child_boxes(rois, frame_width, frame_height, 50, scratch);
        rois = self.merge_boxes_by_policy(
            rois,
            frame_width,
            frame_height,
            HalfOpenBoxMergePolicy::CountGridHysteresis,
            scratch,
        );
        rois = self.merge_boxes_by_policy(
            rois,
            frame_width,
            frame_height,
            HalfOpenBoxMergePolicy::CountGridHysteresisAxis24,
            scratch,
        );
        rois = self.remove_contained_child_boxes(rois, frame_width, frame_height, 50, scratch);
        rois = self.filter_count_grid_density6(
            rois,
            CountGridRoiPostFilterGridArgs {
                counts,
                active: None,
                frame_width,
                frame_height,
                tile_size,
            },
            scratch,
        );
        self.dedupe_boxes(rois, scratch)
    }

    fn filter_count_grid_hysteresis_support_small_union(
        &self,
        args: CountGridRoiPostFilterArgs<'_>,
        scratch: &mut CountGridRoiPostFilterScratch,
        overlap_merge: bool,
    ) -> Vec<ByteMaskRoi> {
        let CountGridRoiPostFilterArgs {
            rois,
            counts,
            active,
            frame_width,
            frame_height,
            tile_size,
        } = args;
        let mut rois = self.dedupe_boxes(rois, scratch);
        rois = self.remove_contained_child_boxes(rois, frame_width, frame_height, 50, scratch);
        let grid = CountGridRoiPostFilterGridArgs {
            counts,
            active,
            frame_width,
            frame_height,
            tile_size,
        };
        rois = self.supported_merge_count_grid_hysteresis(rois, grid, scratch);
        rois = self.merge_boxes_by_policy(
            rois,
            frame_width,
            frame_height,
            HalfOpenBoxMergePolicy::CountGridHysteresisSmallUnion,
            scratch,
        );
        if overlap_merge {
            rois = self.merge_boxes_by_policy(
                rois,
                frame_width,
                frame_height,
                HalfOpenBoxMergePolicy::CountGridHysteresisOverlap,
                scratch,
            );
        }
        rois = self.remove_contained_child_boxes(rois, frame_width, frame_height, 50, scratch);
        self.dedupe_boxes(rois, scratch)
    }

    fn dedupe_boxes(
        &self,
        rois: Vec<ByteMaskRoi>,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        HalfOpenBoxExactDeduper
            .apply(
                HalfOpenBoxExactDedupArgs { boxes: rois },
                &mut scratch.dedup,
            )
            .boxes
    }

    fn remove_contained_child_boxes(
        &self,
        rois: Vec<ByteMaskRoi>,
        width: usize,
        height: usize,
        parent_max_frame_percent: usize,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        HalfOpenBoxContainedChildPruner::new(HalfOpenBoxContainedChildPruneConfig {
            parent_max_frame_percent,
            child_intersection_percent: 85,
        })
        .apply(
            HalfOpenBoxContainedChildPruneArgs {
                boxes: rois,
                width,
                height,
            },
            &mut scratch.contained,
        )
        .boxes
    }

    fn drop_large_parent_boxes(
        &self,
        rois: Vec<ByteMaskRoi>,
        width: usize,
        height: usize,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        HalfOpenBoxLargeParentPruner::default()
            .apply(
                HalfOpenBoxLargeParentPruneArgs {
                    boxes: rois,
                    width,
                    height,
                },
                &mut scratch.large_parent,
            )
            .boxes
    }

    fn merge_boxes_by_policy(
        &self,
        rois: Vec<ByteMaskRoi>,
        width: usize,
        height: usize,
        policy: HalfOpenBoxMergePolicy,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        HalfOpenBoxMergeFilter::new(HalfOpenBoxMergeConfig { policy })
            .apply(
                HalfOpenBoxMergeArgs {
                    boxes: rois,
                    width,
                    height,
                },
                &mut scratch.merge,
            )
            .boxes
    }

    fn supported_merge_count_grid_hysteresis(
        &self,
        rois: Vec<ByteMaskRoi>,
        args: CountGridRoiPostFilterGridArgs<'_>,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        let mut merged = core::mem::take(&mut scratch.tmp);
        CountGridRoiBridgeMerger::default().merge_into(
            CountGridRoiBridgeMergeArgs {
                rois,
                counts: args.counts.unwrap_or(&[]),
                active: args.active.unwrap_or(&[]),
                frame_width: args.frame_width,
                frame_height: args.frame_height,
                tile_size: args.tile_size,
            },
            &mut scratch.bridge,
            &mut merged,
        );
        let out = core::mem::take(&mut merged);
        scratch.tmp = merged;
        out
    }

    fn filter_count_grid_density6(
        &self,
        rois: Vec<ByteMaskRoi>,
        args: CountGridRoiPostFilterGridArgs<'_>,
        scratch: &mut CountGridRoiPostFilterScratch,
    ) -> Vec<ByteMaskRoi> {
        let mut filtered = core::mem::take(&mut scratch.tmp);
        CountGridRoiCellDensityFilter::new(CountGridRoiCellDensityFilterConfig {
            min_count_per_cell: 6,
        })
        .filter_into(
            CountGridRoiCellDensityFilterArgs {
                rois,
                counts: args.counts.unwrap_or(&[]),
                frame_width: args.frame_width,
                frame_height: args.frame_height,
                tile_size: args.tile_size,
            },
            &mut scratch.density,
            &mut filtered,
        );
        let out = core::mem::take(&mut filtered);
        scratch.tmp = filtered;
        out
    }
}

#[derive(Clone, Copy, Debug)]
struct CountGridRoiPostFilterGridArgs<'a> {
    counts: Option<&'a [u8]>,
    active: Option<&'a [u8]>,
    frame_width: usize,
    frame_height: usize,
    tile_size: usize,
}

impl CountGridRoiPostFilterCleaner {
    pub fn new(config: CountGridRoiPostFilterCleanConfig) -> Self {
        Self {
            filter: CountGridRoiPostFilter::new(config),
        }
    }

    pub fn config(&self) -> CountGridRoiPostFilterCleanConfig {
        self.filter.config()
    }

    pub fn apply(
        &self,
        args: CountGridRoiPostFilterCleanArgs<'_>,
        scratch: &mut CountGridRoiPostFilterCleanScratch,
    ) -> EidosResult<CountGridRoiPostFilterCleanReport> {
        self.filter.apply(args, scratch)
    }
}

impl Default for CountGridRoiPostFilter {
    fn default() -> Self {
        Self::new(CountGridRoiPostFilterConfig {
            mode: CountGridRoiPostFilterMode::CountGridHysteresis,
        })
    }
}

impl Default for CountGridRoiPostFilterCleaner {
    fn default() -> Self {
        Self::new(CountGridRoiPostFilterCleanConfig {
            mode: CountGridRoiPostFilterMode::CountGridHysteresis,
        })
    }
}

fn expand_boxes(
    rois: Vec<ByteMaskRoi>,
    width: usize,
    height: usize,
    pad: usize,
) -> Vec<ByteMaskRoi> {
    rois.into_iter()
        .filter_map(|b| ByteMaskRoi::clamp_with_pad(b.x0, b.y0, b.x1, b.y1, width, height, pad))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_grid_mode_dedupes_and_merges_strict_boxes() {
        let rois = vec![
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 24,
                y1: 24,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 24,
                y1: 24,
            },
            ByteMaskRoi {
                x0: 22,
                y0: 3,
                x1: 46,
                y1: 27,
            },
        ];
        let mut scratch = CountGridRoiPostFilterScratch::default();
        let report = CountGridRoiPostFilter::new(CountGridRoiPostFilterConfig {
            mode: CountGridRoiPostFilterMode::CountGrid,
        })
        .apply(
            CountGridRoiPostFilterArgs {
                rois,
                counts: None,
                active: None,
                frame_width: 128,
                frame_height: 128,
                tile_size: 8,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.input_count, 3);
        assert_eq!(report.output_count, 1);
        assert_eq!(
            report.rois[0],
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 46,
                y1: 27,
            }
        );
    }

    #[test]
    fn axis_density_mode_filters_unsupported_count_grid_boxes() {
        let rois = vec![
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 16,
            },
            ByteMaskRoi {
                x0: 48,
                y0: 0,
                x1: 64,
                y1: 16,
            },
        ];
        let counts = vec![6, 0, 0, 0, 0, 0, 0, 0];
        let mut scratch = CountGridRoiPostFilterScratch::default();
        let report = CountGridRoiPostFilter::new(CountGridRoiPostFilterConfig {
            mode: CountGridRoiPostFilterMode::CountGridHysteresisAxisDensity6,
        })
        .apply(
            CountGridRoiPostFilterArgs {
                rois,
                counts: Some(&counts),
                active: None,
                frame_width: 64,
                frame_height: 32,
                tile_size: 16,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.output_count, 1);
        assert_eq!(
            report.rois[0],
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 16,
            }
        );
    }
}
