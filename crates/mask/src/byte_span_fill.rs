use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskSpanFillArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub cached_mask_pixels: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskSpanFillConfig {
    pub max_gap: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskSpanFillReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskSpanFillScratch;

pub struct ByteMaskSpanFill {
    config: ByteMaskSpanFillConfig,
}

#[derive(Debug)]
pub struct ByteMaskHorizontalGapFillArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub cached_mask_pixels: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskHorizontalGapFillConfig {
    pub max_gap: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskHorizontalGapFillReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskHorizontalGapFillScratch;

pub struct ByteMaskHorizontalGapFill {
    config: ByteMaskHorizontalGapFillConfig,
}

impl ByteMaskSpanFill {
    pub fn new(config: ByteMaskSpanFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskSpanFillConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskSpanFillArgs<'_>,
        _scratch: &mut ByteMaskSpanFillScratch,
    ) -> EidosResult<ByteMaskSpanFillReport> {
        validate_args(&args)?;
        let pixels = args.width.saturating_mul(args.height);
        if pixels == 0 || self.config.max_gap == 0 {
            return Ok(ByteMaskSpanFillReport {
                mask_pixels: args
                    .cached_mask_pixels
                    .unwrap_or_else(|| count_mask_pixels(args.mask)),
            });
        }

        let mut mask_pixels = args
            .cached_mask_pixels
            .unwrap_or_else(|| count_mask_pixels(args.mask));
        fill_horizontal_gaps(
            args.mask,
            args.width,
            args.height,
            self.config.max_gap,
            &mut mask_pixels,
        );
        fill_vertical_gaps(
            args.mask,
            args.width,
            args.height,
            self.config.max_gap,
            &mut mask_pixels,
        );
        Ok(ByteMaskSpanFillReport { mask_pixels })
    }
}

impl ByteMaskHorizontalGapFill {
    pub fn new(config: ByteMaskHorizontalGapFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskHorizontalGapFillConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskHorizontalGapFillArgs<'_>,
        _scratch: &mut ByteMaskHorizontalGapFillScratch,
    ) -> EidosResult<ByteMaskHorizontalGapFillReport> {
        validate_horizontal_args(&args)?;
        let pixels = args.width.saturating_mul(args.height);
        if pixels == 0 || self.config.max_gap == 0 {
            return Ok(ByteMaskHorizontalGapFillReport {
                mask_pixels: args
                    .cached_mask_pixels
                    .unwrap_or_else(|| count_mask_pixels(args.mask)),
            });
        }

        let mut mask_pixels = args
            .cached_mask_pixels
            .unwrap_or_else(|| count_mask_pixels(args.mask));
        fill_horizontal_gaps(
            args.mask,
            args.width,
            args.height,
            self.config.max_gap,
            &mut mask_pixels,
        );
        Ok(ByteMaskHorizontalGapFillReport { mask_pixels })
    }
}

fn validate_args(args: &ByteMaskSpanFillArgs<'_>) -> EidosResult<()> {
    let pixels = args.width.saturating_mul(args.height);
    if args.mask.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "byte mask span fill source is smaller than dimensions",
        });
    }
    Ok(())
}

fn validate_horizontal_args(args: &ByteMaskHorizontalGapFillArgs<'_>) -> EidosResult<()> {
    let pixels = args.width.saturating_mul(args.height);
    if args.mask.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "byte mask horizontal gap fill source is smaller than dimensions",
        });
    }
    Ok(())
}

fn fill_horizontal_gaps(
    mask: &mut [u8],
    width: usize,
    height: usize,
    max_gap: usize,
    mask_pixels: &mut usize,
) {
    for y in 0..height {
        let row = y * width;
        let mut x = 0usize;
        let mut prev_end = None::<usize>;
        loop {
            let next = {
                let row_mask = &mask[row..row + width];
                next_mask_run(row_mask, &mut x)
            };
            let Some((x0, x1)) = next else {
                break;
            };
            if let Some(end) = prev_end {
                let gap = x0.saturating_sub(end);
                if gap > 0 && gap <= max_gap {
                    mask[row + end..row + x0].fill(255);
                    *mask_pixels += gap;
                }
            }
            prev_end = Some(x1);
        }
    }
}

fn fill_vertical_gaps(
    mask: &mut [u8],
    width: usize,
    height: usize,
    max_gap: usize,
    mask_pixels: &mut usize,
) {
    for x in 0..width {
        let mut y = 0usize;
        let mut prev_end = None::<usize>;
        while y < height {
            while y < height && mask[y * width + x] == 0 {
                y += 1;
            }
            if y >= height {
                break;
            }
            let y0 = y;
            while y < height && mask[y * width + x] != 0 {
                y += 1;
            }
            let y1 = y;
            if let Some(end) = prev_end {
                let gap = y0.saturating_sub(end);
                if gap > 0 && gap <= max_gap {
                    for fill_y in end..y0 {
                        mask[fill_y * width + x] = 255;
                    }
                    *mask_pixels += gap;
                }
            }
            prev_end = Some(y1);
        }
    }
}

fn next_mask_run(row: &[u8], x: &mut usize) -> Option<(usize, usize)> {
    while *x < row.len() && row[*x] == 0 {
        *x += 1;
    }
    if *x >= row.len() {
        return None;
    }
    let x0 = *x;
    while *x < row.len() && row[*x] != 0 {
        *x += 1;
    }
    Some((x0, *x))
}

fn count_mask_pixels(mask: &[u8]) -> usize {
    mask.iter().filter(|value| **value != 0).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_horizontal_and_vertical_gaps_within_limit() {
        let mut mask = vec![0u8; 5 * 5];
        mask[2 * 5] = 255;
        mask[2 * 5 + 2] = 255;
        mask[5 + 4] = 255;
        mask[3 * 5 + 4] = 255;
        let mut scratch = ByteMaskSpanFillScratch;
        let report = ByteMaskSpanFill::new(ByteMaskSpanFillConfig { max_gap: 1 })
            .apply(
                ByteMaskSpanFillArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 5,
                    cached_mask_pixels: Some(4),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(mask[2 * 5 + 1], 255);
        assert_eq!(mask[2 * 5 + 4], 255);
        assert_eq!(report.mask_pixels, 6);
    }

    #[test]
    fn leaves_larger_gaps_unfilled() {
        let mut mask = vec![0u8; 5];
        mask[0] = 255;
        mask[3] = 255;
        let mut scratch = ByteMaskSpanFillScratch;
        let report = ByteMaskSpanFill::new(ByteMaskSpanFillConfig { max_gap: 1 })
            .apply(
                ByteMaskSpanFillArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 1,
                    cached_mask_pixels: None,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(mask, vec![255, 0, 0, 255, 0]);
        assert_eq!(report.mask_pixels, 2);
    }

    #[test]
    fn fills_only_horizontal_gaps() {
        let mut mask = vec![0u8; 5 * 5];
        mask[2 * 5] = 255;
        mask[2 * 5 + 2] = 255;
        mask[5 + 4] = 255;
        mask[3 * 5 + 4] = 255;
        let mut scratch = ByteMaskHorizontalGapFillScratch;
        let report = ByteMaskHorizontalGapFill::new(ByteMaskHorizontalGapFillConfig { max_gap: 1 })
            .apply(
                ByteMaskHorizontalGapFillArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 5,
                    cached_mask_pixels: Some(4),
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(mask[2 * 5 + 1], 255);
        assert_eq!(mask[2 * 5 + 4], 0);
        assert_eq!(report.mask_pixels, 5);
    }
}
