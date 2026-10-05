use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskHoleFillArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskHoleFillConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskHoleFillReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskHoleFillScratch {
    pub exterior: Vec<u8>,
    pub stack: Vec<usize>,
}

pub struct ByteMaskHoleFill {
    config: ByteMaskHoleFillConfig,
}

impl ByteMaskHoleFill {
    pub fn new(config: ByteMaskHoleFillConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskHoleFillConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskHoleFillArgs<'_>,
        scratch: &mut ByteMaskHoleFillScratch,
    ) -> EidosResult<ByteMaskHoleFillReport> {
        let pixels = args.width.saturating_mul(args.height);
        if args.mask.len() < pixels {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask hole fill source is smaller than dimensions",
            });
        }

        args.mask.resize(pixels, 0);
        if pixels == 0 || args.width == 0 || args.height == 0 {
            scratch.exterior.clear();
            scratch.stack.clear();
            return Ok(ByteMaskHoleFillReport { mask_pixels: 0 });
        }

        scratch.exterior.resize(pixels, 0);
        scratch.exterior.fill(0);
        scratch.stack.clear();

        push_border_background_pixels(args.width, args.height, args.mask, scratch);
        while let Some(index) = scratch.stack.pop() {
            let x = index % args.width;
            let y = index / args.width;
            let y0 = y.saturating_sub(1);
            let y1 = (y + 1).min(args.height - 1);
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(args.width - 1);
            for yy in y0..=y1 {
                let row = yy * args.width;
                for xx in x0..=x1 {
                    let next = row + xx;
                    if args.mask[next] == 0 && scratch.exterior[next] == 0 {
                        scratch.exterior[next] = 1;
                        scratch.stack.push(next);
                    }
                }
            }
        }

        let mut mask_pixels = 0usize;
        for index in 0..pixels {
            if args.mask[index] != 0 || scratch.exterior[index] == 0 {
                args.mask[index] = 255;
                mask_pixels += 1;
            }
        }

        Ok(ByteMaskHoleFillReport { mask_pixels })
    }
}

impl Default for ByteMaskHoleFill {
    fn default() -> Self {
        Self::new(ByteMaskHoleFillConfig)
    }
}

fn push_border_background_pixels(
    width: usize,
    height: usize,
    mask: &[u8],
    scratch: &mut ByteMaskHoleFillScratch,
) {
    for x in 0..width {
        push_background_pixel(x, mask, scratch);
        push_background_pixel((height - 1) * width + x, mask, scratch);
    }
    for y in 1..height.saturating_sub(1) {
        push_background_pixel(y * width, mask, scratch);
        push_background_pixel(y * width + width - 1, mask, scratch);
    }
}

fn push_background_pixel(index: usize, mask: &[u8], scratch: &mut ByteMaskHoleFillScratch) {
    if mask[index] == 0 && scratch.exterior[index] == 0 {
        scratch.exterior[index] = 1;
        scratch.stack.push(index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_enclosed_background_hole() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 255, 0, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        let mut scratch = ByteMaskHoleFillScratch::default();

        let report = ByteMaskHoleFill::default()
            .apply(
                ByteMaskHoleFillArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 3,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 15);
        assert!(mask.iter().all(|value| *value == 255));
    }

    #[test]
    fn preserves_background_connected_to_border() {
        let mut mask = vec![
            255, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        let mut scratch = ByteMaskHoleFillScratch::default();

        let report = ByteMaskHoleFill::default()
            .apply(
                ByteMaskHoleFillArgs {
                    mask: &mut mask,
                    width: 5,
                    height: 3,
                },
                &mut scratch,
            )
            .unwrap();

        assert_eq!(report.mask_pixels, 11);
        assert_eq!(mask[5], 0);
        assert_eq!(mask[6], 0);
        assert_eq!(mask[7], 0);
        assert_eq!(mask[8], 0);
    }
}
