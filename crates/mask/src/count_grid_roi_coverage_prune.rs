use crate::{ByteMaskRoi, ByteMaskRoiBounds};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridRoiCoveragePruneArgs<'a, R> {
    pub rois: &'a [R],
    pub counts: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridRoiCoveragePruneConfig {
    pub cover_x100: usize,
    pub min_area: usize,
    pub active_threshold: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiCoveragePruneReport {
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiCoveragePruneScratch {
    pub active_tiles: Vec<u8>,
    pub coverage: Vec<u32>,
    pub order: Vec<usize>,
    pub keep: Vec<u8>,
    pub stamp: u32,
}

pub struct CountGridRoiCoveragePruner {
    config: CountGridRoiCoveragePruneConfig,
}

impl CountGridRoiCoveragePruner {
    pub fn new(config: CountGridRoiCoveragePruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiCoveragePruneConfig {
        self.config
    }

    pub fn prune_into<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiCoveragePruneArgs<'_, R>,
        scratch: &mut CountGridRoiCoveragePruneScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridRoiCoveragePruneReport {
        dst.clear();
        if args.rois.len() <= 1 || self.config.cover_x100 == 0 {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiCoveragePruneReport {
                kept_count: dst.len(),
            };
        }
        if args.tile_size == 0 {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiCoveragePruneReport {
                kept_count: dst.len(),
            };
        }

        let cols = args.width.div_ceil(args.tile_size);
        let rows = args.height.div_ceil(args.tile_size);
        let cell_count = cols.saturating_mul(rows);
        if cols == 0 || rows == 0 || args.counts.len() < cell_count || cell_count == 0 {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiCoveragePruneReport {
                kept_count: dst.len(),
            };
        }

        scratch.active_tiles.resize(cell_count, 0);
        scratch.active_tiles[..cell_count].fill(0);
        for (active, &count) in scratch
            .active_tiles
            .iter_mut()
            .zip(args.counts.iter())
            .take(cell_count)
        {
            *active = u8::from(count >= self.config.active_threshold);
        }

        if scratch.coverage.len() < cell_count {
            scratch.coverage.resize(cell_count, 0);
        }
        scratch.stamp = scratch.stamp.wrapping_add(1);
        if scratch.stamp == 0 {
            scratch.coverage.fill(0);
            scratch.stamp = 1;
        }

        scratch.order.clear();
        scratch.order.extend(0..args.rois.len());
        scratch.order.sort_unstable_by(|&a, &b| {
            roi_area(byte_roi_from_bounds(&args.rois[a]))
                .cmp(&roi_area(byte_roi_from_bounds(&args.rois[b])))
                .then_with(|| a.cmp(&b))
        });
        scratch.keep.clear();
        scratch.keep.resize(args.rois.len(), 0);

        for index in scratch.order.iter().copied() {
            let roi = clamp_roi(&args.rois[index], args.width, args.height);
            let pixel_area = roi_area(roi);
            if pixel_area == 0 {
                continue;
            }
            let tx0 = (roi.x0 / args.tile_size).min(cols);
            let ty0 = (roi.y0 / args.tile_size).min(rows);
            let tx1 = roi.x1.div_ceil(args.tile_size).min(cols);
            let ty1 = roi.y1.div_ceil(args.tile_size).min(rows);
            if tx0 >= tx1 || ty0 >= ty1 {
                continue;
            }

            let mut active_tiles = 0usize;
            let mut covered_tiles = 0usize;
            for ty in ty0..ty1 {
                let row = ty * cols;
                for tx in tx0..tx1 {
                    let tile_index = row + tx;
                    if scratch.active_tiles[tile_index] == 0 {
                        continue;
                    }
                    active_tiles += 1;
                    covered_tiles += usize::from(scratch.coverage[tile_index] == scratch.stamp);
                }
            }
            if active_tiles == 0 {
                continue;
            }
            if pixel_area >= self.config.min_area
                && covered_tiles.saturating_mul(100)
                    >= active_tiles.saturating_mul(self.config.cover_x100)
            {
                continue;
            }

            scratch.keep[index] = 1;
            for ty in ty0..ty1 {
                let row = ty * cols;
                for tx in tx0..tx1 {
                    let tile_index = row + tx;
                    if scratch.active_tiles[tile_index] != 0 {
                        scratch.coverage[tile_index] = scratch.stamp;
                    }
                }
            }
        }

        dst.reserve(args.rois.len());
        for (index, roi) in args.rois.iter().enumerate() {
            if scratch.keep[index] != 0 {
                dst.push(byte_roi_from_bounds(roi));
            }
        }

        CountGridRoiCoveragePruneReport {
            kept_count: dst.len(),
        }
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

fn roi_area(roi: ByteMaskRoi) -> usize {
    roi.x1
        .saturating_sub(roi.x0)
        .saturating_mul(roi.y1.saturating_sub(roi.y0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prunes_roi_when_active_count_tiles_are_already_covered() {
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 8,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 16,
            },
        ];
        let counts = [
            1, 0, //
            0, 0,
        ];
        let mut scratch = CountGridRoiCoveragePruneScratch::default();
        let mut dst = Vec::new();

        let report = CountGridRoiCoveragePruner::new(CountGridRoiCoveragePruneConfig {
            cover_x100: 100,
            min_area: 1,
            active_threshold: 1,
        })
        .prune_into(
            CountGridRoiCoveragePruneArgs {
                rois: &rois,
                counts: &counts,
                width: 16,
                height: 16,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.kept_count, 1);
        assert_eq!(dst, vec![rois[0]]);
    }

    #[test]
    fn keeps_larger_roi_when_it_has_uncovered_active_count_tiles() {
        let rois = [
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 8,
                y1: 8,
            },
            ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 16,
            },
        ];
        let counts = [
            1, 0, //
            0, 1,
        ];
        let mut scratch = CountGridRoiCoveragePruneScratch::default();
        let mut dst = Vec::new();

        CountGridRoiCoveragePruner::new(CountGridRoiCoveragePruneConfig {
            cover_x100: 100,
            min_area: 1,
            active_threshold: 1,
        })
        .prune_into(
            CountGridRoiCoveragePruneArgs {
                rois: &rois,
                counts: &counts,
                width: 16,
                height: 16,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(dst, rois);
    }
}
