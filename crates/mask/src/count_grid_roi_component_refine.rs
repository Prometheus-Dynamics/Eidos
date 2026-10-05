use crate::{
    ByteMaskRoi, ByteMaskRoiBounds, CountGridComponent, CountGridComponentCollectArgs,
    CountGridComponentCollectConfig, CountGridComponentCollectScratch, CountGridComponentCollector,
    CountGridComponentRoiGate, CountGridComponentRoiGateArgs, CountGridComponentRoiGateConfig,
    CountGridComponentRoiGateScratch,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridRoiComponentRefineArgs<'a, R> {
    pub rois: &'a [R],
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridRoiComponentRefineConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub bridge_one_inactive_tile: bool,
    pub gate: CountGridComponentRoiGateConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiComponentRefineReport {
    pub input_count: usize,
    pub component_count: usize,
    pub output_count: usize,
}

#[derive(Debug, Default)]
pub struct CountGridRoiComponentRefineScratch {
    pub collect: CountGridComponentCollectScratch,
    pub gate: CountGridComponentRoiGateScratch,
    pub components: Vec<CountGridComponent>,
    dedup: eidos_geometry::HalfOpenBoxOverlapDedupScratch,
}

pub struct CountGridRoiComponentRefiner {
    config: CountGridRoiComponentRefineConfig,
}

impl CountGridRoiComponentRefiner {
    pub fn new(config: CountGridRoiComponentRefineConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiComponentRefineConfig {
        self.config
    }

    pub fn refine_into<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiComponentRefineArgs<'_, R>,
        scratch: &mut CountGridRoiComponentRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridRoiComponentRefineReport {
        dst.clear();
        let input_count = args.rois.len();
        let tile_count = args.cols.saturating_mul(args.rows);
        if self.config.tile_size == 0
            || args.cols == 0
            || args.rows == 0
            || args.counts.len() < tile_count
        {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiComponentRefineReport {
                input_count,
                component_count: 0,
                output_count: dst.len(),
            };
        }

        let collector = CountGridComponentCollector::new(CountGridComponentCollectConfig {
            threshold: self.config.threshold,
            bridge_one_inactive_tile: self.config.bridge_one_inactive_tile,
        });
        let gate = CountGridComponentRoiGate::new(self.config.gate);
        let deduper = eidos_geometry::HalfOpenBoxOverlapDeduper::default();
        let mut component_count = 0usize;

        for roi in args.rois {
            let source_roi = byte_roi_from_bounds(roi);
            let tx0 = (source_roi.x0 / self.config.tile_size).min(args.cols);
            let ty0 = (source_roi.y0 / self.config.tile_size).min(args.rows);
            let tx1 = source_roi.x1.div_ceil(self.config.tile_size).min(args.cols);
            let ty1 = source_roi.y1.div_ceil(self.config.tile_size).min(args.rows);
            if tx0 >= tx1 || ty0 >= ty1 {
                continue;
            }

            scratch.components.clear();
            let report = collector.collect_into(
                CountGridComponentCollectArgs {
                    counts: args.counts,
                    active_mask: None,
                    cols: args.cols,
                    rows: args.rows,
                    col0: tx0,
                    row0: ty0,
                    col1: tx1,
                    row1: ty1,
                },
                &mut scratch.collect,
                &mut scratch.components,
            );
            component_count = component_count.saturating_add(report.component_count);

            for component in scratch.components.iter().copied() {
                if let Some(roi) = gate
                    .evaluate(
                        CountGridComponentRoiGateArgs {
                            source_roi,
                            component,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            tile_size: self.config.tile_size,
                        },
                        &mut scratch.gate,
                    )
                    .roi
                {
                    deduper.insert_in_place(dst, roi, &mut scratch.dedup);
                }
            }
        }

        deduper.dedup_in_place(dst, &mut scratch.dedup);
        CountGridRoiComponentRefineReport {
            input_count,
            component_count,
            output_count: dst.len(),
        }
    }
}

impl Default for CountGridRoiComponentRefiner {
    fn default() -> Self {
        Self::new(CountGridRoiComponentRefineConfig {
            tile_size: 8,
            threshold: 1,
            bridge_one_inactive_tile: false,
            gate: CountGridComponentRoiGateConfig::default(),
        })
    }
}

fn byte_roi_from_bounds<R: ByteMaskRoiBounds>(roi: &R) -> ByteMaskRoi {
    ByteMaskRoi {
        x0: roi.x0(),
        y0: roi.y0(),
        x1: roi.x1(),
        y1: roi.y1(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refines_each_input_roi_to_count_grid_component_rois() {
        let counts = [
            24, 24, 0, 0, //
            24, 24, 0, 0, //
            0, 0, 24, 24, //
            0, 0, 24, 24,
        ];
        let input = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 16,
            },
            ByteMaskRoi {
                x0: 16,
                y0: 16,
                x1: 32,
                y1: 32,
            },
        ];
        let mut scratch = CountGridRoiComponentRefineScratch::default();
        let mut out = Vec::new();
        let report = CountGridRoiComponentRefiner::new(CountGridRoiComponentRefineConfig {
            tile_size: 8,
            threshold: 24,
            bridge_one_inactive_tile: false,
            gate: CountGridComponentRoiGateConfig {
                pad: 2,
                min_tiles: 1,
                min_evidence: 1,
                ..Default::default()
            },
        })
        .refine_into(
            CountGridRoiComponentRefineArgs {
                rois: &input,
                counts: &counts,
                cols: 4,
                rows: 4,
                frame_width: 32,
                frame_height: 32,
            },
            &mut scratch,
            &mut out,
        );

        assert_eq!(report.input_count, 2);
        assert_eq!(report.component_count, 2);
        assert_eq!(report.output_count, 2);
        assert_eq!(
            out,
            vec![
                ByteMaskRoi {
                    x0: 0,
                    y0: 0,
                    x1: 16,
                    y1: 16,
                },
                ByteMaskRoi {
                    x0: 16,
                    y0: 16,
                    x1: 32,
                    y1: 32,
                }
            ]
        );
    }

    #[test]
    fn preserves_input_rois_when_count_grid_is_invalid() {
        let input = [ByteMaskRoi {
            x0: 2,
            y0: 4,
            x1: 10,
            y1: 12,
        }];
        let mut scratch = CountGridRoiComponentRefineScratch::default();
        let mut out = Vec::new();
        let report = CountGridRoiComponentRefiner::default().refine_into(
            CountGridRoiComponentRefineArgs {
                rois: &input,
                counts: &[],
                cols: 4,
                rows: 4,
                frame_width: 32,
                frame_height: 32,
            },
            &mut scratch,
            &mut out,
        );

        assert_eq!(report.output_count, 1);
        assert_eq!(out, input);
    }
}
