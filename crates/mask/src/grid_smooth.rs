#[derive(Debug)]
pub struct GridMeanSmoothArgs<'a> {
    pub src: &'a [u32],
    pub dst: &'a mut [u32],
    pub cols: usize,
    pub rows: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridMeanSmoothConfig {
    pub radius: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridMeanSmoothReport {
    pub cell_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridMeanSmoothScratch;

pub struct GridMeanSmoother {
    config: GridMeanSmoothConfig,
}

impl GridMeanSmoother {
    pub fn new(config: GridMeanSmoothConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> GridMeanSmoothConfig {
        self.config
    }

    pub fn smooth(
        &self,
        args: GridMeanSmoothArgs<'_>,
        _scratch: &mut GridMeanSmoothScratch,
    ) -> GridMeanSmoothReport {
        let cols = args.cols;
        let rows = args.rows;
        let cells = cols
            .saturating_mul(rows)
            .min(args.src.len())
            .min(args.dst.len());
        if cols == 0 || rows == 0 || cells == 0 {
            return GridMeanSmoothReport::default();
        }

        if self.config.radius == 1
            && cells == cols.saturating_mul(rows)
            && args.src.len() >= cells
            && args.dst.len() >= cells
        {
            smooth_radius_one(args.src, args.dst, cols, rows);
            return GridMeanSmoothReport { cell_count: cells };
        }

        for ty in 0..rows {
            let y0 = ty.saturating_sub(self.config.radius);
            let y1 = ty.saturating_add(self.config.radius).min(rows - 1);
            for tx in 0..cols {
                let index = ty * cols + tx;
                if index >= cells {
                    return GridMeanSmoothReport { cell_count: cells };
                }
                let x0 = tx.saturating_sub(self.config.radius);
                let x1 = tx.saturating_add(self.config.radius).min(cols - 1);
                let mut sum = 0u32;
                let mut n = 0u32;
                for yy in y0..=y1 {
                    let row = yy * cols;
                    for xx in x0..=x1 {
                        let sample_index = row + xx;
                        if sample_index < args.src.len() {
                            sum = sum.saturating_add(args.src[sample_index]);
                            n = n.saturating_add(1);
                        }
                    }
                }
                args.dst[index] = (sum + n / 2) / n.max(1);
            }
        }

        GridMeanSmoothReport { cell_count: cells }
    }
}

#[inline(always)]
fn rounded_average(sum: u32, n: u32) -> u32 {
    (sum.saturating_add(n / 2)) / n
}

#[inline(always)]
fn sum2(a: u32, b: u32) -> u32 {
    a.saturating_add(b)
}

#[inline(always)]
fn sum3(a: u32, b: u32, c: u32) -> u32 {
    a.saturating_add(b).saturating_add(c)
}

fn smooth_radius_one(src: &[u32], dst: &mut [u32], cols: usize, rows: usize) {
    if rows == 1 {
        smooth_one_row(src, dst, cols, 0, 0);
        return;
    }

    smooth_two_rows(src, dst, cols, 0, cols, 0);
    for y in 1..rows - 1 {
        let row = y * cols;
        smooth_three_rows(src, dst, cols, row - cols, row, row + cols, row);
    }
    let row = (rows - 1) * cols;
    smooth_two_rows(src, dst, cols, row - cols, row, row);
}

pub(crate) fn smooth_radius_one_bounded_row(
    row_above: Option<&[u32]>,
    row: &[u32],
    row_below: Option<&[u32]>,
    dst: &mut [u32],
) {
    let cols = row.len().min(dst.len());
    if cols == 0 {
        return;
    }
    debug_assert!(row_above.is_none_or(|values| values.len() >= cols));
    debug_assert!(row_below.is_none_or(|values| values.len() >= cols));

    let vertical_rows = 1 + usize::from(row_above.is_some()) + usize::from(row_below.is_some());
    for x in 0..cols {
        let x0 = x.saturating_sub(1);
        let x1 = x.saturating_add(1).min(cols - 1);
        let mut sum = 0u32;
        for values in [row_above, Some(row), row_below].into_iter().flatten() {
            for &value in &values[x0..=x1] {
                sum = sum.saturating_add(value);
            }
        }
        let n = (vertical_rows * (x1 - x0 + 1)) as u32;
        dst[x] = rounded_average(sum, n);
    }
}

#[inline]
fn smooth_one_row(src: &[u32], dst: &mut [u32], cols: usize, src_row: usize, dst_row: usize) {
    if cols == 1 {
        dst[dst_row] = src[src_row];
        return;
    }

    dst[dst_row] = rounded_average(sum2(src[src_row], src[src_row + 1]), 2);
    for x in 1..cols - 1 {
        dst[dst_row + x] = rounded_average(
            sum3(src[src_row + x - 1], src[src_row + x], src[src_row + x + 1]),
            3,
        );
    }
    dst[dst_row + cols - 1] =
        rounded_average(sum2(src[src_row + cols - 2], src[src_row + cols - 1]), 2);
}

#[inline]
fn smooth_two_rows(
    src: &[u32],
    dst: &mut [u32],
    cols: usize,
    src_row0: usize,
    src_row1: usize,
    dst_row: usize,
) {
    if cols == 1 {
        dst[dst_row] = rounded_average(sum2(src[src_row0], src[src_row1]), 2);
        return;
    }

    dst[dst_row] = rounded_average(
        sum2(
            sum2(src[src_row0], src[src_row0 + 1]),
            sum2(src[src_row1], src[src_row1 + 1]),
        ),
        4,
    );
    for x in 1..cols - 1 {
        dst[dst_row + x] = rounded_average(
            sum2(
                sum3(
                    src[src_row0 + x - 1],
                    src[src_row0 + x],
                    src[src_row0 + x + 1],
                ),
                sum3(
                    src[src_row1 + x - 1],
                    src[src_row1 + x],
                    src[src_row1 + x + 1],
                ),
            ),
            6,
        );
    }
    let x = cols - 1;
    dst[dst_row + x] = rounded_average(
        sum2(
            sum2(src[src_row0 + x - 1], src[src_row0 + x]),
            sum2(src[src_row1 + x - 1], src[src_row1 + x]),
        ),
        4,
    );
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn smooth_three_rows(
    src: &[u32],
    dst: &mut [u32],
    cols: usize,
    src_row0: usize,
    src_row1: usize,
    src_row2: usize,
    dst_row: usize,
) {
    if cols == 1 {
        dst[dst_row] = rounded_average(sum3(src[src_row0], src[src_row1], src[src_row2]), 3);
        return;
    }

    dst[dst_row] = rounded_average(
        sum3(
            sum2(src[src_row0], src[src_row0 + 1]),
            sum2(src[src_row1], src[src_row1 + 1]),
            sum2(src[src_row2], src[src_row2 + 1]),
        ),
        6,
    );
    for x in 1..cols - 1 {
        dst[dst_row + x] = rounded_average(
            sum3(
                sum3(
                    src[src_row0 + x - 1],
                    src[src_row0 + x],
                    src[src_row0 + x + 1],
                ),
                sum3(
                    src[src_row1 + x - 1],
                    src[src_row1 + x],
                    src[src_row1 + x + 1],
                ),
                sum3(
                    src[src_row2 + x - 1],
                    src[src_row2 + x],
                    src[src_row2 + x + 1],
                ),
            ),
            9,
        );
    }
    let x = cols - 1;
    dst[dst_row + x] = rounded_average(
        sum3(
            sum2(src[src_row0 + x - 1], src[src_row0 + x]),
            sum2(src[src_row1 + x - 1], src[src_row1 + x]),
            sum2(src[src_row2 + x - 1], src[src_row2 + x]),
        ),
        6,
    );
}

impl Default for GridMeanSmoother {
    fn default() -> Self {
        Self::new(GridMeanSmoothConfig { radius: 1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooths_grid_with_rounded_edge_neighborhoods() {
        let src = [10, 20, 30, 40, 50, 60];
        let mut dst = [0u32; 6];
        let mut scratch = GridMeanSmoothScratch;

        let report = GridMeanSmoother::default().smooth(
            GridMeanSmoothArgs {
                src: &src,
                dst: &mut dst,
                cols: 3,
                rows: 2,
            },
            &mut scratch,
        );

        assert_eq!(report.cell_count, 6);
        assert_eq!(dst, [30, 35, 40, 30, 35, 40]);
    }

    #[test]
    fn supports_larger_radius() {
        let src = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut dst = [0u32; 9];
        let mut scratch = GridMeanSmoothScratch;

        GridMeanSmoother::new(GridMeanSmoothConfig { radius: 2 }).smooth(
            GridMeanSmoothArgs {
                src: &src,
                dst: &mut dst,
                cols: 3,
                rows: 3,
            },
            &mut scratch,
        );

        assert_eq!(dst, [5; 9]);
    }

    #[test]
    fn radius_one_specialization_matches_bounded_reference() {
        for rows in 1..=9 {
            for cols in 1..=11 {
                let src: Vec<u32> = (0..rows * cols)
                    .map(|index| {
                        if index % 13 == 0 {
                            u32::MAX
                        } else {
                            ((index * 7919 + rows * 101 + cols * 17) & 0xffff) as u32
                        }
                    })
                    .collect();
                let mut actual = vec![0; src.len()];
                smooth_radius_one(&src, &mut actual, cols, rows);

                let mut expected = vec![0; src.len()];
                for y in 0..rows {
                    for x in 0..cols {
                        let mut sum = 0u32;
                        let mut n = 0u32;
                        for yy in y.saturating_sub(1)..=(y + 1).min(rows - 1) {
                            for xx in x.saturating_sub(1)..=(x + 1).min(cols - 1) {
                                sum = sum.saturating_add(src[yy * cols + xx]);
                                n += 1;
                            }
                        }
                        expected[y * cols + x] = (sum.saturating_add(n / 2)) / n;
                    }
                }
                assert_eq!(actual, expected, "{cols}x{rows}");
            }
        }
    }
}
