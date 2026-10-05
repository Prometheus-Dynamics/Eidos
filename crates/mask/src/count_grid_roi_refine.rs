use crate::{
    ByteMaskRoi, ByteMaskRoiBounds, CountGridShapeGate, CountGridShapeGateArgs,
    CountGridShapeGateConfig, CountGridShapeGateRowColCounts, CountGridShapeGateScratch,
    EidosResult, best_empty_gap, best_low_support_gap, sum_counts,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct CountGridRoiRefineArgs<'a, R> {
    pub rois: &'a [R],
    pub counts: &'a [u8],
    pub cols: usize,
    pub rows: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountGridRoiRefineConfig {
    pub tile_size: usize,
    pub threshold: u8,
    pub pad: usize,
    pub split_gap_pixels: usize,
    pub low_gap_x100: usize,
    pub min_evidence: usize,
    pub min_tiles: usize,
    pub min_density_x1000: usize,
    pub max_density_x1000: usize,
    pub max_aspect_x100: usize,
    pub min_side_coverage_x100: usize,
    pub min_shape_sides: usize,
    pub min_corner_coverage_x100: usize,
    pub min_shape_corners: usize,
    pub max_depth: usize,
    pub split: bool,
}

impl Default for CountGridRoiRefineConfig {
    fn default() -> Self {
        Self {
            tile_size: 1,
            threshold: 1,
            pad: 0,
            split_gap_pixels: 0,
            low_gap_x100: 0,
            min_evidence: 0,
            min_tiles: 0,
            min_density_x1000: 0,
            max_density_x1000: 0,
            max_aspect_x100: 0,
            min_side_coverage_x100: 0,
            min_shape_sides: 0,
            min_corner_coverage_x100: 0,
            min_shape_corners: 0,
            max_depth: 0,
            split: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiRefineReport {
    pub roi_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridRoiRefineScratch {
    pub row_counts: Vec<usize>,
    pub col_counts: Vec<usize>,
}

pub struct CountGridRoiRefiner {
    config: CountGridRoiRefineConfig,
}

#[derive(Clone, Copy)]
struct GridFrame {
    cols: usize,
    rows: usize,
    frame_width: usize,
    frame_height: usize,
}

impl CountGridRoiRefiner {
    pub fn new(config: CountGridRoiRefineConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridRoiRefineConfig {
        self.config
    }

    pub fn refine_into<R: ByteMaskRoiBounds>(
        &self,
        args: CountGridRoiRefineArgs<'_, R>,
        scratch: &mut CountGridRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<CountGridRoiRefineReport> {
        let tile_count = args.cols.saturating_mul(args.rows);
        if args.counts.len() < tile_count {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "count grid ROI refine source is smaller than dimensions",
            });
        }
        if args.cols == 0 || args.rows == 0 || self.config.tile_size == 0 {
            return Ok(CountGridRoiRefineReport::default());
        }

        let start_count = dst.len();
        let frame = GridFrame {
            cols: args.cols,
            rows: args.rows,
            frame_width: args.frame_width,
            frame_height: args.frame_height,
        };
        for roi in args.rois {
            self.refine_one(
                ByteMaskRoi {
                    x0: roi.x0(),
                    y0: roi.y0(),
                    x1: roi.x1(),
                    y1: roi.y1(),
                },
                args.counts,
                frame,
                0,
                scratch,
                dst,
            );
        }

        Ok(CountGridRoiRefineReport {
            roi_count: dst.len().saturating_sub(start_count),
        })
    }

    fn refine_one(
        &self,
        roi: ByteMaskRoi,
        counts: &[u8],
        frame: GridFrame,
        depth: usize,
        scratch: &mut CountGridRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) {
        let tile_size = self.config.tile_size;
        let tx0 = (roi.x0 / tile_size).min(frame.cols);
        let ty0 = (roi.y0 / tile_size).min(frame.rows);
        let tx1 = roi.x1.saturating_add(tile_size - 1) / tile_size;
        let ty1 = roi.y1.saturating_add(tile_size - 1) / tile_size;
        let tx1 = tx1.min(frame.cols);
        let ty1 = ty1.min(frame.rows);
        let tile_w = tx1.saturating_sub(tx0);
        let tile_h = ty1.saturating_sub(ty0);
        if tile_w == 0 || tile_h == 0 {
            return;
        }

        scratch.row_counts.resize(tile_h, 0);
        scratch.col_counts.resize(tile_w, 0);
        scratch.row_counts[..tile_h].fill(0);
        scratch.col_counts[..tile_w].fill(0);

        let mut active_tiles = 0usize;
        let mut evidence = 0usize;
        let mut min_tx = tx1;
        let mut max_tx = tx0;
        let mut min_ty = ty1;
        let mut max_ty = ty0;
        for ty in ty0..ty1 {
            let local_y = ty - ty0;
            let row_offset = ty * frame.cols;
            for tx in tx0..tx1 {
                let count = usize::from(counts[row_offset + tx]);
                if count < usize::from(self.config.threshold) {
                    continue;
                }
                active_tiles += 1;
                evidence += count;
                scratch.row_counts[local_y] += 1;
                scratch.col_counts[tx - tx0] += 1;
                min_tx = min_tx.min(tx);
                max_tx = max_tx.max(tx);
                min_ty = min_ty.min(ty);
                max_ty = max_ty.max(ty);
            }
        }

        if active_tiles < self.config.min_tiles
            || evidence < self.config.min_evidence
            || min_tx > max_tx
            || min_ty > max_ty
        {
            return;
        }
        let trimmed_tile_w = max_tx - min_tx + 1;
        let trimmed_tile_h = max_ty - min_ty + 1;
        if self.config.max_aspect_x100 > 0
            && (trimmed_tile_w.saturating_mul(100)
                > trimmed_tile_h.saturating_mul(self.config.max_aspect_x100)
                || trimmed_tile_h.saturating_mul(100)
                    > trimmed_tile_w.saturating_mul(self.config.max_aspect_x100))
        {
            return;
        }
        let tile_area_pixels = trimmed_tile_w
            .saturating_mul(trimmed_tile_h)
            .saturating_mul(tile_size)
            .saturating_mul(tile_size);
        if self.config.min_density_x1000 > 0
            && evidence.saturating_mul(1000)
                < tile_area_pixels.saturating_mul(self.config.min_density_x1000)
        {
            return;
        }
        if self.config.max_density_x1000 > 0
            && evidence.saturating_mul(1000)
                > tile_area_pixels.saturating_mul(self.config.max_density_x1000)
        {
            return;
        }
        if !self.shape_gate_passes(
            counts,
            frame.cols,
            min_tx,
            min_ty,
            max_tx,
            max_ty,
            Some((&scratch.row_counts, &scratch.col_counts, tx0, ty0)),
        ) {
            return;
        }

        let trimmed = ByteMaskRoi {
            x0: min_tx
                .saturating_mul(tile_size)
                .saturating_sub(self.config.pad)
                .max(roi.x0),
            y0: min_ty
                .saturating_mul(tile_size)
                .saturating_sub(self.config.pad)
                .max(roi.y0),
            x1: (max_tx + 1)
                .saturating_mul(tile_size)
                .saturating_add(self.config.pad)
                .min(roi.x1)
                .min(frame.frame_width),
            y1: (max_ty + 1)
                .saturating_mul(tile_size)
                .saturating_add(self.config.pad)
                .min(roi.y1)
                .min(frame.frame_height),
        };
        if roi_area(trimmed) == 0 {
            return;
        }

        if self.config.split
            && depth < self.config.max_depth
            && let Some((left, right)) = self.choose_split(
                &scratch.row_counts,
                &scratch.col_counts,
                tx0,
                ty0,
                min_tx,
                min_ty,
                max_tx,
                max_ty,
            )
        {
            self.refine_one(left, counts, frame, depth + 1, scratch, dst);
            self.refine_one(right, counts, frame, depth + 1, scratch, dst);
            return;
        }
        dst.push(trimmed);
    }

    #[allow(clippy::too_many_arguments)]
    fn choose_split(
        &self,
        row_counts: &[usize],
        col_counts: &[usize],
        base_tx: usize,
        base_ty: usize,
        min_tx: usize,
        min_ty: usize,
        max_tx: usize,
        max_ty: usize,
    ) -> Option<(ByteMaskRoi, ByteMaskRoi)> {
        let gap_tiles = self
            .config
            .split_gap_pixels
            .saturating_add(self.config.tile_size - 1)
            / self.config.tile_size;
        let gap_tiles = gap_tiles.max(1);
        let local_x0 = min_tx.saturating_sub(base_tx);
        let local_x1 = max_tx.saturating_sub(base_tx) + 1;
        let local_y0 = min_ty.saturating_sub(base_ty);
        let local_y1 = max_ty.saturating_sub(base_ty) + 1;
        let tile_h = max_ty.saturating_sub(min_ty) + 1;
        let tile_w = max_tx.saturating_sub(min_tx) + 1;
        let x_gap = best_empty_gap(col_counts, local_x0, local_x1, gap_tiles).or_else(|| {
            best_low_support_gap(
                col_counts,
                local_x0,
                local_x1,
                gap_tiles,
                tile_h,
                self.config.low_gap_x100,
            )
        });
        let y_gap = best_empty_gap(row_counts, local_y0, local_y1, gap_tiles).or_else(|| {
            best_low_support_gap(
                row_counts,
                local_y0,
                local_y1,
                gap_tiles,
                tile_w,
                self.config.low_gap_x100,
            )
        });
        let x_split = x_gap.map(|(offset, _)| base_tx + offset);
        let y_split = y_gap.map(|(offset, _)| base_ty + offset);
        match (x_split, y_split) {
            (Some(x), Some(y)) => {
                let left_count = sum_counts(col_counts, local_x0, x.saturating_sub(base_tx));
                let right_count = sum_counts(col_counts, x.saturating_sub(base_tx), local_x1);
                let top_count = sum_counts(row_counts, local_y0, y.saturating_sub(base_ty));
                let bottom_count = sum_counts(row_counts, y.saturating_sub(base_ty), local_y1);
                let x_balance = left_count.min(right_count);
                let y_balance = top_count.min(bottom_count);
                if x_balance >= y_balance {
                    self.split_x(min_tx, min_ty, max_tx, max_ty, x)
                } else {
                    self.split_y(min_tx, min_ty, max_tx, max_ty, y)
                }
            }
            (Some(x), None) => self.split_x(min_tx, min_ty, max_tx, max_ty, x),
            (None, Some(y)) => self.split_y(min_tx, min_ty, max_tx, max_ty, y),
            (None, None) => None,
        }
    }

    fn split_x(
        &self,
        min_tx: usize,
        min_ty: usize,
        max_tx: usize,
        max_ty: usize,
        split_tx: usize,
    ) -> Option<(ByteMaskRoi, ByteMaskRoi)> {
        if split_tx <= min_tx || split_tx > max_tx {
            return None;
        }
        Some((
            ByteMaskRoi {
                x0: min_tx * self.config.tile_size,
                y0: min_ty * self.config.tile_size,
                x1: split_tx * self.config.tile_size,
                y1: (max_ty + 1) * self.config.tile_size,
            },
            ByteMaskRoi {
                x0: split_tx * self.config.tile_size,
                y0: min_ty * self.config.tile_size,
                x1: (max_tx + 1) * self.config.tile_size,
                y1: (max_ty + 1) * self.config.tile_size,
            },
        ))
    }

    fn split_y(
        &self,
        min_tx: usize,
        min_ty: usize,
        max_tx: usize,
        max_ty: usize,
        split_ty: usize,
    ) -> Option<(ByteMaskRoi, ByteMaskRoi)> {
        if split_ty <= min_ty || split_ty > max_ty {
            return None;
        }
        Some((
            ByteMaskRoi {
                x0: min_tx * self.config.tile_size,
                y0: min_ty * self.config.tile_size,
                x1: (max_tx + 1) * self.config.tile_size,
                y1: split_ty * self.config.tile_size,
            },
            ByteMaskRoi {
                x0: min_tx * self.config.tile_size,
                y0: split_ty * self.config.tile_size,
                x1: (max_tx + 1) * self.config.tile_size,
                y1: (max_ty + 1) * self.config.tile_size,
            },
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn shape_gate_passes(
        &self,
        counts: &[u8],
        cols: usize,
        min_tx: usize,
        min_ty: usize,
        max_tx: usize,
        max_ty: usize,
        row_col_counts: Option<(&[usize], &[usize], usize, usize)>,
    ) -> bool {
        let row_col_counts = row_col_counts.map(|(row_counts, col_counts, base_tx, base_ty)| {
            CountGridShapeGateRowColCounts {
                row_counts,
                col_counts,
                base_col: base_tx,
                base_row: base_ty,
            }
        });
        let mut scratch = CountGridShapeGateScratch;
        CountGridShapeGate::new(CountGridShapeGateConfig {
            tile_threshold: self.config.threshold,
            min_side_coverage_x100: self.config.min_side_coverage_x100,
            min_shape_sides: self.config.min_shape_sides,
            min_corner_coverage_x100: self.config.min_corner_coverage_x100,
            min_shape_corners: self.config.min_shape_corners,
        })
        .evaluate(
            CountGridShapeGateArgs {
                counts,
                cols,
                min_col: min_tx,
                min_row: min_ty,
                max_col: max_tx,
                max_row: max_ty,
                row_col_counts,
            },
            &mut scratch,
        )
        .passes
    }
}

impl Default for CountGridRoiRefiner {
    fn default() -> Self {
        Self::new(CountGridRoiRefineConfig::default())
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
    fn trims_roi_to_active_count_tiles() {
        let counts = [
            0, 0, 0, 0, //
            0, 2, 2, 0, //
            0, 2, 2, 0, //
            0, 0, 0, 0,
        ];
        let rois = [ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 32,
            y1: 32,
        }];
        let mut scratch = CountGridRoiRefineScratch::default();
        let mut dst = Vec::new();

        let report = CountGridRoiRefiner::new(CountGridRoiRefineConfig {
            tile_size: 8,
            threshold: 2,
            pad: 2,
            min_evidence: 1,
            min_tiles: 1,
            ..CountGridRoiRefineConfig::default()
        })
        .refine_into(
            CountGridRoiRefineArgs {
                rois: &rois,
                counts: &counts,
                cols: 4,
                rows: 4,
                frame_width: 32,
                frame_height: 32,
            },
            &mut scratch,
            &mut dst,
        )
        .unwrap();

        assert_eq!(report.roi_count, 1);
        assert_eq!(
            dst,
            vec![ByteMaskRoi {
                x0: 6,
                y0: 6,
                x1: 26,
                y1: 26,
            }]
        );
    }

    #[test]
    fn splits_count_grid_roi_on_projection_gap() {
        let counts = [
            0, 0, 0, 0, 0, //
            2, 2, 0, 2, 2, //
            2, 2, 0, 2, 2, //
        ];
        let rois = [ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 40,
            y1: 24,
        }];
        let mut scratch = CountGridRoiRefineScratch::default();
        let mut dst = Vec::new();

        CountGridRoiRefiner::new(CountGridRoiRefineConfig {
            tile_size: 8,
            threshold: 2,
            split: true,
            split_gap_pixels: 8,
            min_evidence: 2,
            min_tiles: 1,
            max_depth: 1,
            ..CountGridRoiRefineConfig::default()
        })
        .refine_into(
            CountGridRoiRefineArgs {
                rois: &rois,
                counts: &counts,
                cols: 5,
                rows: 3,
                frame_width: 40,
                frame_height: 24,
            },
            &mut scratch,
            &mut dst,
        )
        .unwrap();

        assert_eq!(
            dst,
            vec![
                ByteMaskRoi {
                    x0: 0,
                    y0: 8,
                    x1: 16,
                    y1: 24,
                },
                ByteMaskRoi {
                    x0: 24,
                    y0: 8,
                    x1: 40,
                    y1: 24,
                },
            ]
        );
    }
}
