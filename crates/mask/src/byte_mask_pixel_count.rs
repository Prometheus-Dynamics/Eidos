use crate::EidosResult;
use eidos_core::EidosError;

#[derive(Debug)]
pub struct ByteMaskPixelCountArgs<'a> {
    pub mask: &'a [u8],
    pub stride: usize,
    pub x0: usize,
    pub y0: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskPixelCountConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskPixelCountReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskPixelCountScratch;

pub struct ByteMaskPixelCounter {
    config: ByteMaskPixelCountConfig,
}

impl ByteMaskPixelCounter {
    pub fn new(config: ByteMaskPixelCountConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskPixelCountConfig {
        self.config
    }

    pub fn count(
        &self,
        args: ByteMaskPixelCountArgs<'_>,
        _scratch: &mut ByteMaskPixelCountScratch,
    ) -> EidosResult<ByteMaskPixelCountReport> {
        if args.width == 0 || args.height == 0 {
            return Ok(ByteMaskPixelCountReport::default());
        }
        let end_y = args.y0.saturating_add(args.height);
        let end_x = args.x0.saturating_add(args.width);
        let last_row = end_y
            .checked_sub(1)
            .and_then(|y| y.checked_mul(args.stride))
            .and_then(|row| row.checked_add(end_x))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "byte mask pixel count bounds overflow",
            })?;
        if end_x > args.stride || last_row > args.mask.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask pixel count source is smaller than ROI",
            });
        }

        let mut mask_pixels = 0usize;
        for y in args.y0..end_y {
            let start = y * args.stride + args.x0;
            let row = &args.mask[start..start + args.width];
            mask_pixels += count_nonzero_row(row);
        }
        Ok(ByteMaskPixelCountReport { mask_pixels })
    }
}

impl Default for ByteMaskPixelCounter {
    fn default() -> Self {
        Self::new(ByteMaskPixelCountConfig)
    }
}

#[allow(unsafe_code)]
#[inline(always)]
fn count_nonzero_row(row: &[u8]) -> usize {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        return unsafe { count_nonzero_row_neon(row) };
    }

    #[allow(unreachable_code)]
    row.iter().filter(|value| **value != 0).count()
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64"),
    target_feature(enable = "neon")
)]
#[cfg_attr(
    all(feature = "neon", target_arch = "arm"),
    allow(unsafe_op_in_unsafe_fn)
)]
unsafe fn count_nonzero_row_neon(row: &[u8]) -> usize {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let mut count = 0usize;
    let mut x = 0usize;
    while x + 16 <= row.len() {
        let values = unsafe { vld1q_u8(row.as_ptr().add(x)) };
        count += (vaddlvq_u8(values) as usize) / 255;
        x += 16;
    }
    while x < row.len() {
        count += usize::from(row[x] != 0);
        x += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_nonzero_pixels_in_strided_roi() {
        let mask = [0, 255, 0, 0, 0, 0, 255, 255, 0, 0, 255, 0, 255, 255, 0];
        let mut scratch = ByteMaskPixelCountScratch;

        let report = ByteMaskPixelCounter::default()
            .count(
                ByteMaskPixelCountArgs {
                    mask: &mask,
                    stride: 5,
                    x0: 1,
                    y0: 1,
                    width: 3,
                    height: 2,
                },
                &mut scratch,
            )
            .expect("count");

        assert_eq!(report.mask_pixels, 4);
    }

    #[test]
    fn rejects_roi_outside_mask_storage() {
        let mut scratch = ByteMaskPixelCountScratch;
        let result = ByteMaskPixelCounter::default().count(
            ByteMaskPixelCountArgs {
                mask: &[0; 8],
                stride: 4,
                x0: 2,
                y0: 1,
                width: 3,
                height: 1,
            },
            &mut scratch,
        );

        assert!(result.is_err());
    }
}
