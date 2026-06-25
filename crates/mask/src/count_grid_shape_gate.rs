#[derive(Clone, Copy, Debug)]
pub struct CountGridShapeGateArgs<'a> {
    pub counts: &'a [u8],
    pub cols: usize,
    pub min_col: usize,
    pub min_row: usize,
    pub max_col: usize,
    pub max_row: usize,
    pub row_col_counts: Option<CountGridShapeGateRowColCounts<'a>>,
}

#[derive(Clone, Copy, Debug)]
pub struct CountGridShapeGateRowColCounts<'a> {
    pub row_counts: &'a [usize],
    pub col_counts: &'a [usize],
    pub base_col: usize,
    pub base_row: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridShapeGateConfig {
    pub tile_threshold: u8,
    pub min_side_coverage_x100: usize,
    pub min_shape_sides: usize,
    pub min_corner_coverage_x100: usize,
    pub min_shape_corners: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountGridShapeGateReport {
    pub passes: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CountGridShapeGateScratch;

pub struct CountGridShapeGate {
    config: CountGridShapeGateConfig,
}

impl CountGridShapeGate {
    pub fn new(config: CountGridShapeGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CountGridShapeGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: CountGridShapeGateArgs<'_>,
        _scratch: &mut CountGridShapeGateScratch,
    ) -> CountGridShapeGateReport {
        CountGridShapeGateReport {
            passes: self.evaluate_passes(args),
        }
    }

    fn evaluate_passes(&self, args: CountGridShapeGateArgs<'_>) -> bool {
        let tile_w = args.max_col.saturating_sub(args.min_col) + 1;
        let tile_h = args.max_row.saturating_sub(args.min_row) + 1;
        if tile_w == 0 || tile_h == 0 {
            return false;
        }

        if self.config.min_shape_sides > 0 || self.config.min_side_coverage_x100 > 0 {
            let Some(row_col_counts) = args.row_col_counts else {
                return self.config.min_shape_sides == 0 && self.config.min_side_coverage_x100 == 0;
            };
            let local_top = args.min_row.saturating_sub(row_col_counts.base_row);
            let local_bottom = args.max_row.saturating_sub(row_col_counts.base_row);
            let local_left = args.min_col.saturating_sub(row_col_counts.base_col);
            let local_right = args.max_col.saturating_sub(row_col_counts.base_col);
            if local_top >= row_col_counts.row_counts.len()
                || local_bottom >= row_col_counts.row_counts.len()
                || local_left >= row_col_counts.col_counts.len()
                || local_right >= row_col_counts.col_counts.len()
            {
                return false;
            }
            let row_band = tile_h.min(2);
            let col_band = tile_w.min(2);
            let top_support = max_count_in_slice(
                row_col_counts.row_counts,
                local_top,
                local_top.saturating_add(row_band),
            );
            let bottom_support = max_count_in_slice(
                row_col_counts.row_counts,
                local_bottom.saturating_add(1).saturating_sub(row_band),
                local_bottom.saturating_add(1),
            );
            let left_support = max_count_in_slice(
                row_col_counts.col_counts,
                local_left,
                local_left.saturating_add(col_band),
            );
            let right_support = max_count_in_slice(
                row_col_counts.col_counts,
                local_right.saturating_add(1).saturating_sub(col_band),
                local_right.saturating_add(1),
            );
            let side_threshold = self.config.min_side_coverage_x100.max(1);
            let mut supported = 0usize;
            supported += usize::from(top_support.saturating_mul(100) >= tile_w * side_threshold);
            supported += usize::from(bottom_support.saturating_mul(100) >= tile_w * side_threshold);
            supported += usize::from(left_support.saturating_mul(100) >= tile_h * side_threshold);
            supported += usize::from(right_support.saturating_mul(100) >= tile_h * side_threshold);
            if supported < self.config.min_shape_sides.min(4) {
                return false;
            }
        }

        if self.config.min_shape_corners > 0 || self.config.min_corner_coverage_x100 > 0 {
            if args.counts.is_empty() || args.cols == 0 {
                return self.config.min_shape_corners == 0
                    && self.config.min_corner_coverage_x100 == 0;
            }
            let corner_w = tile_w.div_ceil(3).max(1);
            let corner_h = tile_h.div_ceil(3).max(1);
            let corner_threshold = self.config.min_corner_coverage_x100.max(1);
            let corner_area = corner_w.saturating_mul(corner_h);
            let corners = [
                count_active_tiles_in_rect(
                    args.counts,
                    args.cols,
                    args.min_col,
                    args.min_row,
                    args.min_col + corner_w,
                    args.min_row + corner_h,
                    self.config.tile_threshold,
                ),
                count_active_tiles_in_rect(
                    args.counts,
                    args.cols,
                    args.max_col + 1 - corner_w,
                    args.min_row,
                    args.max_col + 1,
                    args.min_row + corner_h,
                    self.config.tile_threshold,
                ),
                count_active_tiles_in_rect(
                    args.counts,
                    args.cols,
                    args.min_col,
                    args.max_row + 1 - corner_h,
                    args.min_col + corner_w,
                    args.max_row + 1,
                    self.config.tile_threshold,
                ),
                count_active_tiles_in_rect(
                    args.counts,
                    args.cols,
                    args.max_col + 1 - corner_w,
                    args.max_row + 1 - corner_h,
                    args.max_col + 1,
                    args.max_row + 1,
                    self.config.tile_threshold,
                ),
            ];
            let supported = corners
                .iter()
                .filter(|&&corner| corner.saturating_mul(100) >= corner_area * corner_threshold)
                .count();
            if supported < self.config.min_shape_corners.min(4) {
                return false;
            }
        }

        true
    }
}

impl Default for CountGridShapeGate {
    fn default() -> Self {
        Self::new(CountGridShapeGateConfig::default())
    }
}

fn max_count_in_slice(counts: &[usize], start: usize, end: usize) -> usize {
    counts[start.min(counts.len())..end.min(counts.len())]
        .iter()
        .copied()
        .max()
        .unwrap_or(0)
}

fn count_active_tiles_in_rect(
    counts: &[u8],
    cols: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    threshold: u8,
) -> usize {
    let mut active = 0usize;
    for ty in y0..y1 {
        let row = ty.saturating_mul(cols);
        for tx in x0..x1 {
            if row + tx < counts.len() && counts[row + tx] >= threshold {
                active += 1;
            }
        }
    }
    active
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_when_required_sides_have_support() {
        let gate = CountGridShapeGate::new(CountGridShapeGateConfig {
            min_side_coverage_x100: 75,
            min_shape_sides: 3,
            ..Default::default()
        });
        let mut scratch = CountGridShapeGateScratch;
        let report = gate.evaluate(
            CountGridShapeGateArgs {
                counts: &[],
                cols: 0,
                min_col: 2,
                min_row: 3,
                max_col: 5,
                max_row: 6,
                row_col_counts: Some(CountGridShapeGateRowColCounts {
                    row_counts: &[3, 0, 4, 3],
                    col_counts: &[4, 0, 3, 4],
                    base_col: 2,
                    base_row: 3,
                }),
            },
            &mut scratch,
        );

        assert!(report.passes);
    }

    #[test]
    fn rejects_when_too_few_corners_have_support() {
        let gate = CountGridShapeGate::new(CountGridShapeGateConfig {
            tile_threshold: 2,
            min_corner_coverage_x100: 100,
            min_shape_corners: 2,
            ..Default::default()
        });
        let counts = [
            2, 0, 0, //
            0, 0, 0, //
            0, 0, 0,
        ];
        let mut scratch = CountGridShapeGateScratch;
        let report = gate.evaluate(
            CountGridShapeGateArgs {
                counts: &counts,
                cols: 3,
                min_col: 0,
                min_row: 0,
                max_col: 2,
                max_row: 2,
                row_col_counts: None,
            },
            &mut scratch,
        );

        assert!(!report.passes);
    }
}
