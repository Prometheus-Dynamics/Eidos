use crate::{ByteMaskRoi, ByteMaskRoiBounds, EidosResult};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskRoiRefineArgs<'a, R> {
    pub rois: &'a [R],
    pub mask: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiRefineConfig {
    pub pad: usize,
    pub split_gap: usize,
    pub low_gap_x100: usize,
    pub min_mask_pixels: usize,
    pub min_density_x1000: usize,
    pub max_density_x1000: usize,
    pub max_depth: usize,
    pub split: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiRefineReport {
    pub roi_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRoiRefineScratch {
    pub row_counts: Vec<usize>,
    pub col_counts: Vec<usize>,
}

pub struct ByteMaskRoiRefiner {
    config: ByteMaskRoiRefineConfig,
}

impl ByteMaskRoiRefiner {
    pub fn new(config: ByteMaskRoiRefineConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRoiRefineConfig {
        self.config
    }

    pub fn refine_into<R: ByteMaskRoiBounds>(
        &self,
        args: ByteMaskRoiRefineArgs<'_, R>,
        scratch: &mut ByteMaskRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) -> EidosResult<ByteMaskRoiRefineReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask ROI refine source is smaller than dimensions",
            });
        }

        let start_count = dst.len();
        for roi in args.rois {
            self.refine_one(
                ByteMaskRoi {
                    x0: roi.x0(),
                    y0: roi.y0(),
                    x1: roi.x1(),
                    y1: roi.y1(),
                },
                args.mask,
                args.width,
                args.height,
                0,
                scratch,
                dst,
            );
        }

        Ok(ByteMaskRoiRefineReport {
            roi_count: dst.len().saturating_sub(start_count),
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn refine_one(
        &self,
        roi: ByteMaskRoi,
        mask: &[u8],
        frame_width: usize,
        frame_height: usize,
        depth: usize,
        scratch: &mut ByteMaskRoiRefineScratch,
        dst: &mut Vec<ByteMaskRoi>,
    ) {
        let x0 = roi.x0.min(frame_width);
        let x1 = roi.x1.min(frame_width);
        let y0 = roi.y0.min(frame_height);
        let y1 = roi.y1.min(frame_height);
        let width = x1.saturating_sub(x0);
        let height = y1.saturating_sub(y0);
        if width == 0 || height == 0 {
            return;
        }

        scratch.row_counts.resize(height, 0);
        scratch.col_counts.resize(width, 0);
        scratch.row_counts[..height].fill(0);
        scratch.col_counts[..width].fill(0);

        let mut active = 0usize;
        let mut min_x = x1;
        let mut max_x = x0;
        let mut min_y = y1;
        let mut max_y = y0;
        for y in y0..y1 {
            let row_offset = y * frame_width;
            let local_y = y - y0;
            for x in x0..x1 {
                if mask[row_offset + x] == 0 {
                    continue;
                }
                active += 1;
                scratch.row_counts[local_y] += 1;
                scratch.col_counts[x - x0] += 1;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }

        if active < self.config.min_mask_pixels || min_x > max_x || min_y > max_y {
            return;
        }

        let trimmed = ByteMaskRoi {
            x0: min_x.saturating_sub(self.config.pad).max(x0),
            y0: min_y.saturating_sub(self.config.pad).max(y0),
            x1: (max_x + 1).saturating_add(self.config.pad).min(x1),
            y1: (max_y + 1).saturating_add(self.config.pad).min(y1),
        };
        let trimmed_area = roi_area(trimmed);
        if trimmed_area == 0 {
            return;
        }
        if self.config.min_density_x1000 > 0
            && active.saturating_mul(1000)
                < trimmed_area.saturating_mul(self.config.min_density_x1000)
        {
            return;
        }
        if self.config.max_density_x1000 > 0
            && active.saturating_mul(1000)
                > trimmed_area.saturating_mul(self.config.max_density_x1000)
        {
            return;
        }

        if self.config.split
            && depth < self.config.max_depth
            && let Some((left, right)) = self.choose_split(
                &scratch.row_counts,
                &scratch.col_counts,
                x0,
                y0,
                trimmed,
                active,
            )
        {
            self.refine_one(
                left,
                mask,
                frame_width,
                frame_height,
                depth + 1,
                scratch,
                dst,
            );
            self.refine_one(
                right,
                mask,
                frame_width,
                frame_height,
                depth + 1,
                scratch,
                dst,
            );
            return;
        }

        dst.push(trimmed);
    }

    fn choose_split(
        &self,
        row_counts: &[usize],
        col_counts: &[usize],
        base_x: usize,
        base_y: usize,
        trimmed: ByteMaskRoi,
        active: usize,
    ) -> Option<(ByteMaskRoi, ByteMaskRoi)> {
        let x_gap = best_empty_gap(
            col_counts,
            trimmed.x0.saturating_sub(base_x),
            trimmed.x1.saturating_sub(base_x),
            self.config.split_gap,
        )
        .or_else(|| {
            best_low_support_gap(
                col_counts,
                trimmed.x0.saturating_sub(base_x),
                trimmed.x1.saturating_sub(base_x),
                self.config.split_gap,
                trimmed.y1.saturating_sub(trimmed.y0),
                self.config.low_gap_x100,
            )
        });
        let y_gap = best_empty_gap(
            row_counts,
            trimmed.y0.saturating_sub(base_y),
            trimmed.y1.saturating_sub(base_y),
            self.config.split_gap,
        )
        .or_else(|| {
            best_low_support_gap(
                row_counts,
                trimmed.y0.saturating_sub(base_y),
                trimmed.y1.saturating_sub(base_y),
                self.config.split_gap,
                trimmed.x1.saturating_sub(trimmed.x0),
                self.config.low_gap_x100,
            )
        });

        match (x_gap, y_gap) {
            (Some(x), Some(y)) => {
                if x.1 >= y.1 {
                    self.split_x(col_counts, base_x, trimmed, active, x.0)
                } else {
                    self.split_y(row_counts, base_y, trimmed, active, y.0)
                }
            }
            (Some(x), None) => self.split_x(col_counts, base_x, trimmed, active, x.0),
            (None, Some(y)) => self.split_y(row_counts, base_y, trimmed, active, y.0),
            (None, None) => None,
        }
    }

    fn split_x(
        &self,
        col_counts: &[usize],
        base_x: usize,
        roi: ByteMaskRoi,
        active: usize,
        split_local_x: usize,
    ) -> Option<(ByteMaskRoi, ByteMaskRoi)> {
        let split_x = base_x + split_local_x;
        if split_x <= roi.x0 + self.config.pad || split_x + self.config.pad >= roi.x1 {
            return None;
        }
        let left_active = sum_counts(
            col_counts,
            roi.x0.saturating_sub(base_x),
            split_local_x.min(col_counts.len()),
        );
        let right_active = active.saturating_sub(left_active);
        if left_active < self.config.min_mask_pixels || right_active < self.config.min_mask_pixels {
            return None;
        }
        Some((
            ByteMaskRoi {
                x0: roi.x0,
                y0: roi.y0,
                x1: split_x.saturating_add(self.config.pad).min(roi.x1),
                y1: roi.y1,
            },
            ByteMaskRoi {
                x0: split_x.saturating_sub(self.config.pad).max(roi.x0),
                y0: roi.y0,
                x1: roi.x1,
                y1: roi.y1,
            },
        ))
    }

    fn split_y(
        &self,
        row_counts: &[usize],
        base_y: usize,
        roi: ByteMaskRoi,
        active: usize,
        split_local_y: usize,
    ) -> Option<(ByteMaskRoi, ByteMaskRoi)> {
        let split_y = base_y + split_local_y;
        if split_y <= roi.y0 + self.config.pad || split_y + self.config.pad >= roi.y1 {
            return None;
        }
        let top_active = sum_counts(
            row_counts,
            roi.y0.saturating_sub(base_y),
            split_local_y.min(row_counts.len()),
        );
        let bottom_active = active.saturating_sub(top_active);
        if top_active < self.config.min_mask_pixels || bottom_active < self.config.min_mask_pixels {
            return None;
        }
        Some((
            ByteMaskRoi {
                x0: roi.x0,
                y0: roi.y0,
                x1: roi.x1,
                y1: split_y.saturating_add(self.config.pad).min(roi.y1),
            },
            ByteMaskRoi {
                x0: roi.x0,
                y0: split_y.saturating_sub(self.config.pad).max(roi.y0),
                x1: roi.x1,
                y1: roi.y1,
            },
        ))
    }
}

impl Default for ByteMaskRoiRefiner {
    fn default() -> Self {
        Self::new(ByteMaskRoiRefineConfig::default())
    }
}

fn roi_area(roi: ByteMaskRoi) -> usize {
    roi.x1
        .saturating_sub(roi.x0)
        .saturating_mul(roi.y1.saturating_sub(roi.y0))
}

pub fn best_empty_gap(
    counts: &[usize],
    start: usize,
    end: usize,
    min_gap: usize,
) -> Option<(usize, usize)> {
    let mut best_mid = 0usize;
    let mut best_width = 0usize;
    let mut cursor = start.min(counts.len());
    let end = end.min(counts.len());
    while cursor < end {
        while cursor < end && counts[cursor] != 0 {
            cursor += 1;
        }
        let gap_start = cursor;
        while cursor < end && counts[cursor] == 0 {
            cursor += 1;
        }
        let gap_width = cursor.saturating_sub(gap_start);
        if gap_width >= min_gap && gap_width > best_width {
            best_width = gap_width;
            best_mid = gap_start + gap_width / 2;
        }
    }
    if best_width == 0 {
        None
    } else {
        Some((best_mid, best_width))
    }
}

pub fn best_low_support_gap(
    counts: &[usize],
    start: usize,
    end: usize,
    min_gap: usize,
    span: usize,
    low_gap_x100: usize,
) -> Option<(usize, usize)> {
    if low_gap_x100 == 0 || span == 0 {
        return None;
    }
    let max_count = span.saturating_mul(low_gap_x100).div_ceil(100);
    let mut best_mid = 0usize;
    let mut best_width = 0usize;
    let mut best_sum = usize::MAX;
    let mut cursor = start.min(counts.len());
    let end = end.min(counts.len());
    while cursor < end {
        while cursor < end && counts[cursor] > max_count {
            cursor += 1;
        }
        let gap_start = cursor;
        let mut gap_sum = 0usize;
        while cursor < end && counts[cursor] <= max_count {
            gap_sum = gap_sum.saturating_add(counts[cursor]);
            cursor += 1;
        }
        let gap_width = cursor.saturating_sub(gap_start);
        if gap_width >= min_gap
            && (gap_width > best_width || (gap_width == best_width && gap_sum < best_sum))
        {
            best_width = gap_width;
            best_sum = gap_sum;
            best_mid = gap_start + gap_width / 2;
        }
    }
    if best_width == 0 {
        None
    } else {
        Some((best_mid, best_width))
    }
}

pub fn sum_counts(counts: &[usize], start: usize, end: usize) -> usize {
    counts[start.min(counts.len())..end.min(counts.len())]
        .iter()
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_roi_to_active_mask_pixels_with_padding() {
        let mut mask = vec![0u8; 8 * 6];
        for y in 2..4 {
            for x in 3..6 {
                mask[y * 8 + x] = 255;
            }
        }
        let rois = [ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 8,
            y1: 6,
        }];
        let mut scratch = ByteMaskRoiRefineScratch::default();
        let mut dst = Vec::new();

        let report = ByteMaskRoiRefiner::new(ByteMaskRoiRefineConfig {
            pad: 1,
            min_mask_pixels: 1,
            ..ByteMaskRoiRefineConfig::default()
        })
        .refine_into(
            ByteMaskRoiRefineArgs {
                rois: &rois,
                mask: &mask,
                width: 8,
                height: 6,
            },
            &mut scratch,
            &mut dst,
        )
        .unwrap();

        assert_eq!(report.roi_count, 1);
        assert_eq!(
            dst,
            vec![ByteMaskRoi {
                x0: 2,
                y0: 1,
                x1: 7,
                y1: 5,
            }]
        );
    }

    #[test]
    fn splits_trimmed_roi_on_empty_projection_gap() {
        let mut mask = vec![0u8; 10 * 4];
        for y in 1..3 {
            for x in 1..3 {
                mask[y * 10 + x] = 255;
            }
            for x in 7..9 {
                mask[y * 10 + x] = 255;
            }
        }
        let rois = [ByteMaskRoi {
            x0: 0,
            y0: 0,
            x1: 10,
            y1: 4,
        }];
        let mut scratch = ByteMaskRoiRefineScratch::default();
        let mut dst = Vec::new();

        let report = ByteMaskRoiRefiner::new(ByteMaskRoiRefineConfig {
            split: true,
            split_gap: 2,
            min_mask_pixels: 2,
            max_depth: 1,
            ..ByteMaskRoiRefineConfig::default()
        })
        .refine_into(
            ByteMaskRoiRefineArgs {
                rois: &rois,
                mask: &mask,
                width: 10,
                height: 4,
            },
            &mut scratch,
            &mut dst,
        )
        .unwrap();

        assert_eq!(report.roi_count, 2);
        assert_eq!(
            dst,
            vec![
                ByteMaskRoi {
                    x0: 1,
                    y0: 1,
                    x1: 3,
                    y1: 3,
                },
                ByteMaskRoi {
                    x0: 7,
                    y0: 1,
                    x1: 9,
                    y1: 3,
                },
            ]
        );
    }
}
