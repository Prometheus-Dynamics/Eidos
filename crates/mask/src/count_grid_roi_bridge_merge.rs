use crate::{ByteMaskRoi, ByteMaskRoiBounds};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridRoiBridgeMergeArgs<'a, R> {
    pub rois: Vec<R>,
    pub counts: &'a [u8],
    pub active: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridRoiBridgeMergeConfig {
    pub max_gap_pixels: usize,
    pub max_merged_frame_percent: usize,
    pub max_aspect_x10: usize,
    pub max_area_growth_x10: usize,
    pub bridge_min_count_per_cell: usize,
    pub bridge_min_active_percent: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiBridgeMergeReport {
    pub merged_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiBridgeMergeScratch {
    used: Vec<bool>,
    out: Vec<ByteMaskRoi>,
}

pub struct CountGridRoiBridgeMerger {
    config: CountGridRoiBridgeMergeConfig,
}

#[derive(Debug)]
pub struct CountGridRoiCellDensityFilterArgs<'a, R> {
    pub rois: Vec<R>,
    pub counts: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub tile_size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridRoiCellDensityFilterConfig {
    pub min_count_per_cell: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiCellDensityFilterReport {
    pub kept_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiCellDensityFilterScratch;

pub struct CountGridRoiCellDensityFilter {
    config: CountGridRoiCellDensityFilterConfig,
}

impl CountGridRoiBridgeMerger {
    pub fn new(config: CountGridRoiBridgeMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiBridgeMergeConfig {
        self.config
    }

    pub fn merge_into<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiBridgeMergeArgs<'_, R>,
        scratch: &mut CountGridRoiBridgeMergeScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridRoiBridgeMergeReport {
        dst.clear();
        dst.extend(args.rois.iter().map(byte_roi_from_bounds));
        if dst.len() <= 1 || args.tile_size == 0 || args.frame_width == 0 || args.frame_height == 0
        {
            return CountGridRoiBridgeMergeReport {
                merged_count: dst.len(),
            };
        }

        let cols = args.frame_width / args.tile_size;
        let rows = args.frame_height / args.tile_size;
        let cells = cols.saturating_mul(rows);
        if cols == 0 || rows == 0 || args.counts.len() < cells || args.active.len() < cells {
            return CountGridRoiBridgeMergeReport {
                merged_count: dst.len(),
            };
        }

        let frame_area = args.frame_width.saturating_mul(args.frame_height);
        let mut boxes = core::mem::take(dst);
        let mut changed = true;
        while changed {
            changed = false;
            scratch.used.clear();
            scratch.used.resize(boxes.len(), false);
            scratch.out.clear();
            for i in 0..boxes.len() {
                if scratch.used[i] {
                    continue;
                }
                let mut current = boxes[i];
                scratch.used[i] = true;
                for (j, other) in boxes.iter().copied().enumerate().skip(i + 1) {
                    if scratch.used[j] {
                        continue;
                    }
                    let Some(merged) = self.try_merge(
                        current,
                        other,
                        CountGridBridgeContext {
                            counts: args.counts,
                            active: args.active,
                            cols,
                            rows,
                            tile_size: args.tile_size,
                            frame_area,
                        },
                    ) else {
                        continue;
                    };
                    current = merged;
                    scratch.used[j] = true;
                    changed = true;
                }
                scratch.out.push(current);
            }
            core::mem::swap(&mut boxes, &mut scratch.out);
        }

        dst.extend(boxes);
        CountGridRoiBridgeMergeReport {
            merged_count: dst.len(),
        }
    }

    fn try_merge(
        &self,
        current: ByteMaskRoi,
        other: ByteMaskRoi,
        ctx: CountGridBridgeContext<'_>,
    ) -> Option<ByteMaskRoi> {
        let merged = roi_union(current, other);
        let merged_area = roi_area(merged);
        if merged_area.saturating_mul(100)
            > ctx
                .frame_area
                .saturating_mul(self.config.max_merged_frame_percent)
        {
            return None;
        }

        let width = merged.x1.saturating_sub(merged.x0);
        let height = merged.y1.saturating_sub(merged.y0);
        let min_side = width.min(height).max(1);
        let max_side = width.max(height);
        if max_side.saturating_mul(10) > min_side.saturating_mul(self.config.max_aspect_x10) {
            return None;
        }

        let before = roi_area(current)
            .saturating_add(roi_area(other))
            .saturating_sub(roi_intersection_area(current, other))
            .max(1);
        if merged_area.saturating_mul(10) > before.saturating_mul(self.config.max_area_growth_x10) {
            return None;
        }

        bridge_supported(current, other, self.config, ctx).then_some(merged)
    }
}

impl CountGridRoiCellDensityFilter {
    pub fn new(config: CountGridRoiCellDensityFilterConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiCellDensityFilterConfig {
        self.config
    }

    pub fn filter_into<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiCellDensityFilterArgs<'_, R>,
        _scratch: &mut CountGridRoiCellDensityFilterScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> CountGridRoiCellDensityFilterReport {
        dst.clear();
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
        let cells = cols.saturating_mul(rows);
        if cols == 0 || rows == 0 || args.counts.len() < cells {
            dst.extend(args.rois.iter().map(byte_roi_from_bounds));
            return CountGridRoiCellDensityFilterReport {
                kept_count: dst.len(),
            };
        }

        for roi in args.rois {
            let roi = byte_roi_from_bounds(&roi);
            let tx0 = (roi.x0 / args.tile_size).min(cols);
            let ty0 = (roi.y0 / args.tile_size).min(rows);
            let tx1 = roi.x1.div_ceil(args.tile_size).min(cols);
            let ty1 = roi.y1.div_ceil(args.tile_size).min(rows);
            let area = (tx1.saturating_sub(tx0) * ty1.saturating_sub(ty0)).max(1);
            let mut sum = 0usize;
            for ty in ty0..ty1 {
                let row = ty * cols;
                for tx in tx0..tx1 {
                    sum += usize::from(args.counts[row + tx]);
                }
            }
            if sum >= area.saturating_mul(self.config.min_count_per_cell) {
                dst.push(roi);
            }
        }

        CountGridRoiCellDensityFilterReport {
            kept_count: dst.len(),
        }
    }
}

impl Default for CountGridRoiCellDensityFilter {
    fn default() -> Self {
        Self::new(CountGridRoiCellDensityFilterConfig {
            min_count_per_cell: 1,
        })
    }
}

impl Default for CountGridRoiBridgeMerger {
    fn default() -> Self {
        Self::new(CountGridRoiBridgeMergeConfig {
            max_gap_pixels: 24,
            max_merged_frame_percent: 25,
            max_aspect_x10: 32,
            max_area_growth_x10: 42,
            bridge_min_count_per_cell: 4,
            bridge_min_active_percent: 4,
        })
    }
}

#[derive(Clone, Copy)]
struct CountGridBridgeContext<'a> {
    counts: &'a [u8],
    active: &'a [u8],
    cols: usize,
    rows: usize,
    tile_size: usize,
    frame_area: usize,
}

fn bridge_supported(
    a: ByteMaskRoi,
    b: ByteMaskRoi,
    config: CountGridRoiBridgeMergeConfig,
    ctx: CountGridBridgeContext<'_>,
) -> bool {
    let x_gap = interval_gap(a.x0, a.x1, b.x0, b.x1);
    let y_gap = interval_gap(a.y0, a.y1, b.y0, b.y1);
    let x_overlap = interval_overlap(a.x0, a.x1, b.x0, b.x1);
    let y_overlap = interval_overlap(a.y0, a.y1, b.y0, b.y1);

    if x_gap <= config.max_gap_pixels && y_overlap > 0 {
        let (x0, x1) = if a.x1 <= b.x0 {
            (a.x1, b.x0)
        } else if b.x1 <= a.x0 {
            (b.x1, a.x0)
        } else {
            (a.x0.max(b.x0), a.x1.min(b.x1))
        };
        if x1 > x0 {
            let density = bridge_density(x0, a.y0.max(b.y0), x1, a.y1.min(b.y1), ctx);
            if density.supports(config) {
                return true;
            }
        }
    }

    if y_gap <= config.max_gap_pixels && x_overlap > 0 {
        let (y0, y1) = if a.y1 <= b.y0 {
            (a.y1, b.y0)
        } else if b.y1 <= a.y0 {
            (b.y1, a.y0)
        } else {
            (a.y0.max(b.y0), a.y1.min(b.y1))
        };
        if y1 > y0 {
            let density = bridge_density(a.x0.max(b.x0), y0, a.x1.min(b.x1), y1, ctx);
            if density.supports(config) {
                return true;
            }
        }
    }

    false
}

#[derive(Clone, Copy)]
struct BridgeDensity {
    sum: usize,
    active: usize,
    area: usize,
}

impl BridgeDensity {
    fn supports(self, config: CountGridRoiBridgeMergeConfig) -> bool {
        self.sum >= self.area.saturating_mul(config.bridge_min_count_per_cell)
            && self.active.saturating_mul(100)
                >= self.area.saturating_mul(config.bridge_min_active_percent)
    }
}

fn bridge_density(
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    ctx: CountGridBridgeContext<'_>,
) -> BridgeDensity {
    let tx0 = (x0 / ctx.tile_size).min(ctx.cols);
    let ty0 = (y0 / ctx.tile_size).min(ctx.rows);
    let tx1 = x1.div_ceil(ctx.tile_size).min(ctx.cols);
    let ty1 = y1.div_ceil(ctx.tile_size).min(ctx.rows);
    let area = (tx1.saturating_sub(tx0) * ty1.saturating_sub(ty0)).max(1);
    let mut sum = 0usize;
    let mut active = 0usize;
    for ty in ty0..ty1 {
        let row = ty * ctx.cols;
        for tx in tx0..tx1 {
            let index = row + tx;
            sum += usize::from(ctx.counts[index]);
            active += usize::from(ctx.active[index] != 0);
        }
    }
    BridgeDensity { sum, active, area }
}

fn byte_roi_from_bounds<R: ByteMaskRoiBounds>(roi: &R) -> ByteMaskRoi {
    ByteMaskRoi {
        x0: roi.x0(),
        y0: roi.y0(),
        x1: roi.x1(),
        y1: roi.y1(),
    }
}

fn roi_area(roi: ByteMaskRoi) -> usize {
    roi.x1.saturating_sub(roi.x0) * roi.y1.saturating_sub(roi.y0)
}

fn roi_intersection_area(a: ByteMaskRoi, b: ByteMaskRoi) -> usize {
    a.x1.min(b.x1).saturating_sub(a.x0.max(b.x0)) * a.y1.min(b.y1).saturating_sub(a.y0.max(b.y0))
}

fn roi_union(a: ByteMaskRoi, b: ByteMaskRoi) -> ByteMaskRoi {
    ByteMaskRoi {
        x0: a.x0.min(b.x0),
        y0: a.y0.min(b.y0),
        x1: a.x1.max(b.x1),
        y1: a.y1.max(b.y1),
    }
}

fn interval_overlap(a0: usize, a1: usize, b0: usize, b1: usize) -> usize {
    a1.min(b1).saturating_sub(a0.max(b0))
}

fn interval_gap(a0: usize, a1: usize, b0: usize, b1: usize) -> usize {
    if a1 < b0 {
        b0 - a1
    } else {
        a0.saturating_sub(b1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_boxes_when_bridge_cells_are_supported() {
        let mut counts = vec![0; 8 * 4];
        let mut active = vec![0; 8 * 4];
        for index in [1, 2, 9, 10] {
            counts[index] = 4;
            active[index] = 1;
        }
        let mut dst = Vec::new();
        let mut scratch = CountGridRoiBridgeMergeScratch::default();

        let report = CountGridRoiBridgeMerger::default().merge_into(
            CountGridRoiBridgeMergeArgs {
                rois: vec![
                    ByteMaskRoi {
                        x0: 0,
                        y0: 0,
                        x1: 8,
                        y1: 16,
                    },
                    ByteMaskRoi {
                        x0: 24,
                        y0: 0,
                        x1: 32,
                        y1: 16,
                    },
                ],
                counts: &counts,
                active: &active,
                frame_width: 64,
                frame_height: 32,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.merged_count, 1);
        assert_eq!(
            dst,
            vec![ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 32,
                y1: 16,
            }]
        );
    }

    #[test]
    fn keeps_boxes_separate_when_bridge_has_no_active_cells() {
        let counts = vec![4; 8 * 4];
        let active = vec![0; 8 * 4];
        let mut dst = Vec::new();
        let mut scratch = CountGridRoiBridgeMergeScratch::default();

        let report = CountGridRoiBridgeMerger::default().merge_into(
            CountGridRoiBridgeMergeArgs {
                rois: vec![
                    ByteMaskRoi {
                        x0: 0,
                        y0: 0,
                        x1: 8,
                        y1: 8,
                    },
                    ByteMaskRoi {
                        x0: 24,
                        y0: 0,
                        x1: 32,
                        y1: 8,
                    },
                ],
                counts: &counts,
                active: &active,
                frame_width: 64,
                frame_height: 32,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.merged_count, 2);
    }

    #[test]
    fn filters_rois_by_count_per_covered_cell() {
        let counts = vec![6, 6, 0, 0];
        let mut dst = Vec::new();
        let mut scratch = CountGridRoiCellDensityFilterScratch;

        let report = CountGridRoiCellDensityFilter::new(CountGridRoiCellDensityFilterConfig {
            min_count_per_cell: 6,
        })
        .filter_into(
            CountGridRoiCellDensityFilterArgs {
                rois: vec![
                    ByteMaskRoi {
                        x0: 0,
                        y0: 0,
                        x1: 16,
                        y1: 8,
                    },
                    ByteMaskRoi {
                        x0: 16,
                        y0: 0,
                        x1: 32,
                        y1: 8,
                    },
                ],
                counts: &counts,
                frame_width: 32,
                frame_height: 8,
                tile_size: 8,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.kept_count, 1);
        assert_eq!(
            dst,
            vec![ByteMaskRoi {
                x0: 0,
                y0: 0,
                x1: 16,
                y1: 8,
            }]
        );
    }
}
