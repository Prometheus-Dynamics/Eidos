use crate::{ByteMaskRoi, ByteMaskRoiBounds};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridRoiShapePruneArgs<'a, R> {
    pub rois: &'a [R],
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiShapePruneConfig {
    pub min_frame_area_x10000: usize,
    pub min_density_x1000: usize,
    pub max_aspect_x100: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiShapePruneReport {
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiShapePruneScratch;

pub struct CountGridRoiShapePruner {
    config: CountGridRoiShapePruneConfig,
}

impl CountGridRoiShapePruner {
    pub fn new(config: CountGridRoiShapePruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiShapePruneConfig {
        self.config
    }

    pub fn prune_into<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiShapePruneArgs<'_, R>,
        _scratch: &mut CountGridRoiShapePruneScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridRoiShapePruneReport {
        dst.clear();
        if args.rois.is_empty()
            || (self.config.min_frame_area_x10000 == 0
                && self.config.min_density_x1000 == 0
                && self.config.max_aspect_x100 == 0)
        {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiShapePruneReport {
                kept_count: dst.len(),
            };
        }
        if args.tile_size == 0
            || args.cols == 0
            || args.rows == 0
            || args.counts.len() < args.cols.saturating_mul(args.rows)
        {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiShapePruneReport {
                kept_count: dst.len(),
            };
        }

        let frame_area = args.frame_width.saturating_mul(args.frame_height).max(1);
        for roi in args.rois {
            let roi = clamp_roi(roi, args.frame_width, args.frame_height);
            let width = roi.x1.saturating_sub(roi.x0);
            let height = roi.y1.saturating_sub(roi.y0);
            let area = width.saturating_mul(height);
            if area == 0 {
                continue;
            }
            if self.config.min_frame_area_x10000 > 0
                && area.saturating_mul(10_000)
                    < frame_area.saturating_mul(self.config.min_frame_area_x10000)
            {
                continue;
            }
            if self.config.max_aspect_x100 > 0 {
                let min_side = width.min(height).max(1);
                let max_side = width.max(height);
                if max_side.saturating_mul(100)
                    > min_side.saturating_mul(self.config.max_aspect_x100)
                {
                    continue;
                }
            }
            if self.config.min_density_x1000 > 0 {
                let tx0 = (roi.x0 / args.tile_size).min(args.cols);
                let ty0 = (roi.y0 / args.tile_size).min(args.rows);
                let tx1 = roi.x1.div_ceil(args.tile_size).min(args.cols);
                let ty1 = roi.y1.div_ceil(args.tile_size).min(args.rows);
                if tx0 >= tx1 || ty0 >= ty1 {
                    continue;
                }
                let mut evidence = 0usize;
                for ty in ty0..ty1 {
                    let row = ty * args.cols;
                    for tx in tx0..tx1 {
                        evidence += usize::from(args.counts[row + tx]);
                    }
                }
                if evidence.saturating_mul(1000)
                    < area.saturating_mul(self.config.min_density_x1000)
                {
                    continue;
                }
            }
            dst.push(roi);
        }

        CountGridRoiShapePruneReport {
            kept_count: dst.len(),
        }
    }
}

impl Default for CountGridRoiShapePruner {
    fn default() -> Self {
        Self::new(CountGridRoiShapePruneConfig::default())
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

fn clamp_roi<R: ByteMaskRoiBounds>(roi: &R, width: usize, height: usize) -> ByteMaskRoi {
    ByteMaskRoi {
        x0: roi.x0().min(width),
        y0: roi.y0().min(height),
        x1: roi.x1().min(width),
        y1: roi.y1().min(height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prunes_rois_by_aspect_and_frame_area() {
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 4,
                y1: 4,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 20,
                y1: 2,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 20,
                y1: 20,
            },
        ];
        let counts = vec![1; 25];
        let mut scratch = CountGridRoiShapePruneScratch;
        let mut dst = Vec::new();

        let report = CountGridRoiShapePruner::new(CountGridRoiShapePruneConfig {
            min_frame_area_x10000: 500,
            min_density_x1000: 0,
            max_aspect_x100: 300,
        })
        .prune_into(
            CountGridRoiShapePruneArgs {
                rois: &rois,
                counts: &counts,
                cols: 5,
                rows: 5,
                frame_width: 40,
                frame_height: 40,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.kept_count, 1);
        assert_eq!(dst, vec![rois[2]]);
    }

    #[test]
    fn prunes_rois_by_count_grid_density() {
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 8,
            },
            ByteMaskRoi {
                x0: 8,
                y0: 0,
                x1: 16,
                y1: 8,
            },
        ];
        let counts = [
            1, 64, //
        ];
        let mut scratch = CountGridRoiShapePruneScratch;
        let mut dst = Vec::new();

        CountGridRoiShapePruner::new(CountGridRoiShapePruneConfig {
            min_frame_area_x10000: 0,
            min_density_x1000: 500,
            max_aspect_x100: 0,
        })
        .prune_into(
            CountGridRoiShapePruneArgs {
                rois: &rois,
                counts: &counts,
                cols: 2,
                rows: 1,
                frame_width: 16,
                frame_height: 8,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(dst, vec![rois[1]]);
    }
}
