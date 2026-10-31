use crate::EidosResult;
use eidos_core::EidosError;
use eidos_geometry::HalfOpenBoxU;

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

pub type TraceByteMaskPixelCountArgs<'a> = ByteMaskPixelCountArgs<'a>;
pub type TraceByteMaskPixelCountConfig = ByteMaskPixelCountConfig;
pub type TraceByteMaskPixelCountReport = ByteMaskPixelCountReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceByteMaskPixelCountScratch {
    count: ByteMaskPixelCountScratch,
}

pub struct TraceByteMaskPixelCounter {
    config: TraceByteMaskPixelCountConfig,
}

pub type TraceByteMaskPixelCountCleanArgs<'a> = TraceByteMaskPixelCountArgs<'a>;
pub type TraceByteMaskPixelCountCleanConfig = TraceByteMaskPixelCountConfig;
pub type TraceByteMaskPixelCountCleanReport = TraceByteMaskPixelCountReport;
pub type TraceByteMaskPixelCountCleanScratch = TraceByteMaskPixelCountScratch;

pub struct TraceByteMaskPixelCountCleaner {
    counter: TraceByteMaskPixelCounter,
}

#[derive(Debug)]
pub struct ByteMaskRingSupportArgs<'a> {
    pub mask: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
    pub bbox: HalfOpenBoxU,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskRingSupportConfig {
    pub min_pad: usize,
    pub pad_divisor: usize,
    pub side_min_divisor: usize,
}

impl Default for ByteMaskRingSupportConfig {
    fn default() -> Self {
        Self {
            min_pad: 2,
            pad_divisor: 3,
            side_min_divisor: 4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRingSupportReport {
    pub supported_sides: usize,
    pub mask_pixels: usize,
    pub side_pixels: [usize; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskRingSupportScratch {
    count: TraceByteMaskPixelCountCleanScratch,
}

pub struct ByteMaskRingSupportCounter {
    config: ByteMaskRingSupportConfig,
}

pub type TraceByteMaskRingSupportArgs<'a> = ByteMaskRingSupportArgs<'a>;
pub type TraceByteMaskRingSupportConfig = ByteMaskRingSupportConfig;
pub type TraceByteMaskRingSupportReport = ByteMaskRingSupportReport;
pub type TraceByteMaskRingSupportScratch = ByteMaskRingSupportScratch;
pub type TraceByteMaskRingSupportCleanArgs<'a> = TraceByteMaskRingSupportArgs<'a>;
pub type TraceByteMaskRingSupportCleanConfig = TraceByteMaskRingSupportConfig;
pub type TraceByteMaskRingSupportCleanReport = TraceByteMaskRingSupportReport;
pub type TraceByteMaskRingSupportCleanScratch = TraceByteMaskRingSupportScratch;

pub struct TraceByteMaskRingSupportCleaner {
    counter: ByteMaskRingSupportCounter,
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

impl TraceByteMaskPixelCounter {
    pub fn new(config: TraceByteMaskPixelCountConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> TraceByteMaskPixelCountConfig {
        self.config
    }

    pub fn count(
        &self,
        args: TraceByteMaskPixelCountArgs<'_>,
        scratch: &mut TraceByteMaskPixelCountScratch,
    ) -> EidosResult<TraceByteMaskPixelCountReport> {
        ByteMaskPixelCounter::new(self.config).count(args, &mut scratch.count)
    }
}

impl Default for TraceByteMaskPixelCounter {
    fn default() -> Self {
        Self::new(ByteMaskPixelCountConfig)
    }
}

impl TraceByteMaskPixelCountCleaner {
    pub fn new(config: TraceByteMaskPixelCountCleanConfig) -> Self {
        Self {
            counter: TraceByteMaskPixelCounter::new(config),
        }
    }

    pub fn config(&self) -> TraceByteMaskPixelCountCleanConfig {
        self.counter.config()
    }

    pub fn count(
        &self,
        args: TraceByteMaskPixelCountCleanArgs<'_>,
        scratch: &mut TraceByteMaskPixelCountCleanScratch,
    ) -> EidosResult<TraceByteMaskPixelCountCleanReport> {
        self.counter.count(args, scratch)
    }
}

impl Default for TraceByteMaskPixelCountCleaner {
    fn default() -> Self {
        Self::new(ByteMaskPixelCountConfig)
    }
}

impl ByteMaskRingSupportCounter {
    pub fn new(config: ByteMaskRingSupportConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskRingSupportConfig {
        self.config
    }

    pub fn count(
        &self,
        args: ByteMaskRingSupportArgs<'_>,
        scratch: &mut ByteMaskRingSupportScratch,
    ) -> EidosResult<ByteMaskRingSupportReport> {
        if args.mask.len() < args.frame_width.saturating_mul(args.frame_height) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "byte mask ring support source is smaller than frame",
            });
        }
        let width = args.bbox.x1.saturating_sub(args.bbox.x0);
        let height = args.bbox.y1.saturating_sub(args.bbox.y0);
        if width == 0 || height == 0 || args.frame_width == 0 || args.frame_height == 0 {
            return Ok(ByteMaskRingSupportReport::default());
        }
        let min_side = width.min(height).max(1);
        let pad = (min_side / self.config.pad_divisor.max(1)).max(self.config.min_pad);
        let side_min = (min_side / self.config.side_min_divisor.max(1)).max(1);
        let outer = HalfOpenBoxU {
            x0: args.bbox.x0.saturating_sub(pad),
            y0: args.bbox.y0.saturating_sub(pad),
            x1: args.bbox.x1.saturating_add(pad).min(args.frame_width),
            y1: args.bbox.y1.saturating_add(pad).min(args.frame_height),
        };

        let mut count_side_pixels = |x0: usize, y0: usize, x1: usize, y1: usize| {
            let x0 = x0.min(args.frame_width);
            let x1 = x1.min(args.frame_width);
            let y0 = y0.min(args.frame_height);
            let y1 = y1.min(args.frame_height);
            if x0 >= x1 || y0 >= y1 {
                return Ok(0);
            }
            TraceByteMaskPixelCountCleaner::default()
                .count(
                    TraceByteMaskPixelCountCleanArgs {
                        mask: args.mask,
                        stride: args.frame_width,
                        x0,
                        y0,
                        width: x1.saturating_sub(x0),
                        height: y1.saturating_sub(y0),
                    },
                    &mut scratch.count,
                )
                .map(|report| report.mask_pixels)
        };

        let side_pixels = [
            count_side_pixels(outer.x0, outer.y0, outer.x1, args.bbox.y0.min(outer.y1))?,
            count_side_pixels(outer.x0, args.bbox.y1.max(outer.y0), outer.x1, outer.y1)?,
            count_side_pixels(
                outer.x0,
                args.bbox.y0,
                args.bbox.x0.min(outer.x1),
                args.bbox.y1,
            )?,
            count_side_pixels(
                args.bbox.x1.max(outer.x0),
                args.bbox.y0,
                outer.x1,
                args.bbox.y1,
            )?,
        ];

        Ok(ByteMaskRingSupportReport {
            supported_sides: side_pixels
                .iter()
                .filter(|&&count| count >= side_min)
                .count(),
            mask_pixels: side_pixels.iter().sum(),
            side_pixels,
        })
    }
}

impl Default for ByteMaskRingSupportCounter {
    fn default() -> Self {
        Self::new(ByteMaskRingSupportConfig::default())
    }
}

impl TraceByteMaskRingSupportCleaner {
    pub fn new(config: TraceByteMaskRingSupportCleanConfig) -> Self {
        Self {
            counter: ByteMaskRingSupportCounter::new(config),
        }
    }

    pub fn config(&self) -> TraceByteMaskRingSupportCleanConfig {
        self.counter.config()
    }

    pub fn count(
        &self,
        args: TraceByteMaskRingSupportCleanArgs<'_>,
        scratch: &mut TraceByteMaskRingSupportCleanScratch,
    ) -> EidosResult<TraceByteMaskRingSupportCleanReport> {
        self.counter.count(args, scratch)
    }
}

impl Default for TraceByteMaskRingSupportCleaner {
    fn default() -> Self {
        Self::new(ByteMaskRingSupportConfig::default())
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
    fn trace_counts_nonzero_pixels_in_strided_roi() {
        let mask = [0, 255, 0, 0, 0, 0, 255, 255, 0, 0, 255, 0, 255, 255, 0];
        let mut scratch = TraceByteMaskPixelCountScratch::default();

        let report = TraceByteMaskPixelCounter::default()
            .count(
                TraceByteMaskPixelCountArgs {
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

    #[test]
    fn ring_support_counts_pixels_on_four_sides() {
        let mut mask = vec![0u8; 10 * 10];
        for x in 1..9 {
            mask[10 + x] = 255;
            mask[8 * 10 + x] = 255;
        }
        for y in 3..7 {
            mask[y * 10 + 1] = 255;
            mask[y * 10 + 8] = 255;
        }
        let mut scratch = ByteMaskRingSupportScratch::default();

        let report = ByteMaskRingSupportCounter::default()
            .count(
                ByteMaskRingSupportArgs {
                    mask: &mask,
                    frame_width: 10,
                    frame_height: 10,
                    bbox: HalfOpenBoxU {
                        x0: 3,
                        y0: 3,
                        x1: 7,
                        y1: 7,
                    },
                },
                &mut scratch,
            )
            .expect("ring support should count a valid frame");

        assert_eq!(report.supported_sides, 4);
        assert_eq!(report.side_pixels, [8, 8, 4, 4]);
        assert_eq!(report.mask_pixels, 24);
    }
}
