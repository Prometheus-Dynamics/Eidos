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
}
