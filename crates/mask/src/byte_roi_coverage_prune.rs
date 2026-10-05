use crate::{ByteMaskRoi, ByteMaskRoiBounds};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskRoiCoveragePruneArgs<'a, R> {
    pub rois: &'a [R],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteMaskRoiCoveragePruneMode {
    Pixels,
    Tiles { tile_size: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskRoiCoveragePruneConfig {
    pub cover_x100: usize,
    pub min_area: usize,
    pub mode: ByteMaskRoiCoveragePruneMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiCoveragePruneReport {
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiCoveragePruneScratch {
    pub coverage: Vec<u32>,
    pub order: Vec<usize>,
    pub keep: Vec<u8>,
    pub stamp: u32,
}

pub struct ByteMaskRoiCoveragePruner {
    config: ByteMaskRoiCoveragePruneConfig,
}

impl ByteMaskRoiCoveragePruner {
    pub fn new(config: ByteMaskRoiCoveragePruneConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRoiCoveragePruneConfig {
        self.config
    }

    pub fn prune_into<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskRoiCoveragePruneArgs<'_, R>,
        scratch: &mut ByteMaskRoiCoveragePruneScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> ByteMaskRoiCoveragePruneReport {
        dst.clear();
        if args.rois.len() <= 1 || self.config.cover_x100 == 0 {
            dst.extend(args.rois.iter().map(|roi| ByteMaskRoi {
                x0: roi.x0(),
                y0: roi.y0(),
                x1: roi.x1(),
                y1: roi.y1(),
            }));
            return ByteMaskRoiCoveragePruneReport {
                kept_count: dst.len(),
            };
        }

        match self.config.mode {
            ByteMaskRoiCoveragePruneMode::Pixels => self.prune_pixels(args, scratch, dst),
            ByteMaskRoiCoveragePruneMode::Tiles { tile_size } => {
                self.prune_tiles(args, tile_size, scratch, dst)
            }
        }
    }

    fn prune_pixels<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskRoiCoveragePruneArgs<'_, R>,
        scratch: &mut ByteMaskRoiCoveragePruneScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> ByteMaskRoiCoveragePruneReport {
        let pixel_count = args.width.saturating_mul(args.height);
        if scratch.coverage.len() < pixel_count {
            scratch.coverage.resize(pixel_count, 0);
        }
        advance_stamp(scratch);
        prepare_order(args.rois, scratch);

        for index in scratch.order.iter().copied() {
            let roi = clamp_roi(&args.rois[index], args.width, args.height);
            let area = roi_area(roi);
            if area == 0 {
                continue;
            }

            let mut covered = 0usize;
            for y in roi.y0..roi.y1 {
                let row = y * args.width;
                for x in roi.x0..roi.x1 {
                    covered += usize::from(scratch.coverage[row + x] == scratch.stamp);
                }
            }

            if area >= self.config.min_area
                && covered.saturating_mul(100) >= area.saturating_mul(self.config.cover_x100)
            {
                continue;
            }

            scratch.keep[index] = 1;
            for y in roi.y0..roi.y1 {
                let row = y * args.width;
                for x in roi.x0..roi.x1 {
                    scratch.coverage[row + x] = scratch.stamp;
                }
            }
        }

        push_kept(args.rois, scratch, dst)
    }

    fn prune_tiles<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskRoiCoveragePruneArgs<'_, R>,
        tile_size: usize,
        scratch: &mut ByteMaskRoiCoveragePruneScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> ByteMaskRoiCoveragePruneReport {
        if tile_size == 0 {
            dst.extend(args.rois.iter().map(|roi| ByteMaskRoi {
                x0: roi.x0(),
                y0: roi.y0(),
                x1: roi.x1(),
                y1: roi.y1(),
            }));
            return ByteMaskRoiCoveragePruneReport {
                kept_count: dst.len(),
            };
        }
        let cols = args.width.div_ceil(tile_size);
        let rows = args.height.div_ceil(tile_size);
        let cell_count = cols.saturating_mul(rows);
        if cols == 0 || rows == 0 {
            dst.extend(args.rois.iter().map(|roi| ByteMaskRoi {
                x0: roi.x0(),
                y0: roi.y0(),
                x1: roi.x1(),
                y1: roi.y1(),
            }));
            return ByteMaskRoiCoveragePruneReport {
                kept_count: dst.len(),
            };
        }
        if scratch.coverage.len() < cell_count {
            scratch.coverage.resize(cell_count, 0);
        }
        advance_stamp(scratch);
        prepare_order(args.rois, scratch);

        for index in scratch.order.iter().copied() {
            let roi = clamp_roi(&args.rois[index], args.width, args.height);
            let pixel_area = roi_area(roi);
            if pixel_area == 0 {
                continue;
            }
            let tx0 = (roi.x0 / tile_size).min(cols);
            let ty0 = (roi.y0 / tile_size).min(rows);
            let tx1 = roi.x1.div_ceil(tile_size).min(cols);
            let ty1 = roi.y1.div_ceil(tile_size).min(rows);
            if tx0 >= tx1 || ty0 >= ty1 {
                continue;
            }
            let cell_area = tx1
                .saturating_sub(tx0)
                .saturating_mul(ty1.saturating_sub(ty0));

            let mut covered = 0usize;
            for ty in ty0..ty1 {
                let row = ty * cols;
                for tx in tx0..tx1 {
                    covered += usize::from(scratch.coverage[row + tx] == scratch.stamp);
                }
            }

            if pixel_area >= self.config.min_area
                && covered.saturating_mul(100) >= cell_area.saturating_mul(self.config.cover_x100)
            {
                continue;
            }

            scratch.keep[index] = 1;
            for ty in ty0..ty1 {
                let row = ty * cols;
                for tx in tx0..tx1 {
                    scratch.coverage[row + tx] = scratch.stamp;
                }
            }
        }

        push_kept(args.rois, scratch, dst)
    }
}

fn advance_stamp(scratch: &mut ByteMaskRoiCoveragePruneScratch) {
    scratch.stamp = scratch.stamp.wrapping_add(1);
    if scratch.stamp == 0 {
        scratch.coverage.fill(0);
        scratch.stamp = 1;
    }
}

fn prepare_order<R: ByteMaskRoiBounds>(rois: &[R], scratch: &mut ByteMaskRoiCoveragePruneScratch) {
    scratch.order.clear();
    scratch.order.extend(0..rois.len());
    scratch.order.sort_unstable_by(|&a, &b| {
        roi_area(ByteMaskRoi {
            x0: rois[a].x0(),
            y0: rois[a].y0(),
            x1: rois[a].x1(),
            y1: rois[a].y1(),
        })
        .cmp(&roi_area(ByteMaskRoi {
            x0: rois[b].x0(),
            y0: rois[b].y0(),
            x1: rois[b].x1(),
            y1: rois[b].y1(),
        }))
        .then_with(|| a.cmp(&b))
    });
    scratch.keep.clear();
    scratch.keep.resize(rois.len(), 0);
}

fn push_kept<R: ByteMaskRoiBounds>(
    rois: &[R],
    scratch: &ByteMaskRoiCoveragePruneScratch,
    dst: &mut Vec<ByteMaskRoi>,
) -> ByteMaskRoiCoveragePruneReport {
    dst.reserve(rois.len());
    for (index, roi) in rois.iter().enumerate() {
        if scratch.keep[index] != 0 {
            dst.push(ByteMaskRoi {
                x0: roi.x0(),
                y0: roi.y0(),
                x1: roi.x1(),
                y1: roi.y1(),
            });
        }
    }
    ByteMaskRoiCoveragePruneReport {
        kept_count: dst.len(),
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
    fn prunes_rois_covered_by_smaller_pixel_rois() {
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
                x1: 8,
                y1: 8,
            },
        ];
        let mut scratch = ByteMaskRoiCoveragePruneScratch::default();
        let mut dst = Vec::new();

        let report = ByteMaskRoiCoveragePruner::new(ByteMaskRoiCoveragePruneConfig {
            cover_x100: 25,
            min_area: 1,
            mode: ByteMaskRoiCoveragePruneMode::Pixels,
        })
        .prune_into(
            ByteMaskRoiCoveragePruneArgs {
                rois: &rois,
                width: 8,
                height: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.kept_count, 1);
        assert_eq!(dst, vec![rois[0]]);
    }

    #[test]
    fn prunes_rois_covered_by_smaller_tile_rois() {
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
        let mut scratch = ByteMaskRoiCoveragePruneScratch::default();
        let mut dst = Vec::new();

        ByteMaskRoiCoveragePruner::new(ByteMaskRoiCoveragePruneConfig {
            cover_x100: 25,
            min_area: 1,
            mode: ByteMaskRoiCoveragePruneMode::Tiles { tile_size: 8 },
        })
        .prune_into(
            ByteMaskRoiCoveragePruneArgs {
                rois: &rois,
                width: 16,
                height: 16,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(dst, vec![rois[0]]);
    }
}
