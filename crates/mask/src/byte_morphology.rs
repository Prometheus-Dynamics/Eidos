use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Debug)]
pub struct ByteMaskMorphologyArgs<'a> {
    pub mask: &'a mut Vec<u8>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteMaskMorphologyOp {
    Erode3x3,
    Dilate3x3,
    Open3x3,
    Majority3x3Ge5,
    CloseHorizontal5,
    CloseHorizontal5OnePass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteMaskMorphologyConfig {
    pub op: ByteMaskMorphologyOp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskMorphologyReport {
    pub mask_pixels: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteMaskMorphologyScratch {
    pub temp: Vec<u8>,
    pub temp_b: Vec<u8>,
}

pub struct ByteMaskMorphology {
    config: ByteMaskMorphologyConfig,
}

pub fn histogram_quantile_u8(histogram: &[u32; 256], total: usize, quantile: f32) -> u8 {
    if total == 0 {
        return 0;
    }
    let target = ((total as f32 - 1.0) * quantile).round().max(0.0) as u32;
    let mut cumulative = 0u32;
    for (value, count) in histogram.iter().copied().enumerate() {
        cumulative = cumulative.saturating_add(count);
        if cumulative > target {
            return value as u8;
        }
    }
    255
}

pub fn gaussian_blur3x3_u8(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    if src.len() < width.saturating_mul(height) || width == 0 || height == 0 {
        return Vec::new();
    }
    let mut dst = vec![0u8; width * height];
    for y in 0..height {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(height - 1);
        for x in 0..width {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(width - 1);
            let sum = u32::from(src[ym * width + xm])
                + u32::from(src[ym * width + x]) * 2
                + u32::from(src[ym * width + xp])
                + u32::from(src[y * width + xm]) * 2
                + u32::from(src[y * width + x]) * 4
                + u32::from(src[y * width + xp]) * 2
                + u32::from(src[yp * width + xm])
                + u32::from(src[yp * width + x]) * 2
                + u32::from(src[yp * width + xp]);
            dst[y * width + x] = ((sum + 8) >> 4) as u8;
        }
    }
    dst
}

pub fn close_binary_mask_3x3(mask: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut dilated = vec![0u8; mask.len()];
    for y in 0..height {
        for x in 0..width {
            let y_min = y.saturating_sub(1);
            let y_max = (y + 1).min(height - 1);
            let x_min = x.saturating_sub(1);
            let x_max = (x + 1).min(width - 1);
            let mut any = false;
            'scan: for ny in y_min..=y_max {
                for nx in x_min..=x_max {
                    if mask[ny * width + nx] != 0 {
                        any = true;
                        break 'scan;
                    }
                }
            }
            dilated[y * width + x] = u8::from(any);
        }
    }

    let mut closed = vec![0u8; mask.len()];
    if width < 3 || height < 3 {
        return dilated;
    }
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let mut all = true;
            'scan: for ny in y - 1..=y + 1 {
                for nx in x - 1..=x + 1 {
                    if dilated[ny * width + nx] == 0 {
                        all = false;
                        break 'scan;
                    }
                }
            }
            closed[y * width + x] = u8::from(all);
        }
    }
    closed
}

impl ByteMaskMorphology {
    pub fn new(config: ByteMaskMorphologyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ByteMaskMorphologyConfig {
        self.config
    }

    pub fn apply(
        &self,
        args: ByteMaskMorphologyArgs<'_>,
        scratch: &mut ByteMaskMorphologyScratch,
    ) -> EidosResult<ByteMaskMorphologyReport> {
        validate_args(&args)?;
        match self.config.op {
            ByteMaskMorphologyOp::Erode3x3 => {
                erode3x3(args.mask, args.width, args.height, scratch);
                Ok(ByteMaskMorphologyReport {
                    mask_pixels: count_mask_pixels(args.mask),
                })
            }
            ByteMaskMorphologyOp::Dilate3x3 => {
                let mask_pixels = dilate3x3(args.mask, args.width, args.height, scratch);
                Ok(ByteMaskMorphologyReport { mask_pixels })
            }
            ByteMaskMorphologyOp::Open3x3 => {
                erode3x3(args.mask, args.width, args.height, scratch);
                let mask_pixels = dilate3x3(args.mask, args.width, args.height, scratch);
                Ok(ByteMaskMorphologyReport { mask_pixels })
            }
            ByteMaskMorphologyOp::Majority3x3Ge5 => {
                let mask_pixels = majority3x3_ge5(args.mask, args.width, args.height, scratch);
                Ok(ByteMaskMorphologyReport { mask_pixels })
            }
            ByteMaskMorphologyOp::CloseHorizontal5 => {
                let mask_pixels = close_horizontal5(args.mask, args.width, args.height, scratch);
                Ok(ByteMaskMorphologyReport { mask_pixels })
            }
            ByteMaskMorphologyOp::CloseHorizontal5OnePass => {
                let mask_pixels =
                    close_horizontal5_onepass(args.mask, args.width, args.height, scratch);
                Ok(ByteMaskMorphologyReport { mask_pixels })
            }
        }
    }
}

fn validate_args(args: &ByteMaskMorphologyArgs<'_>) -> EidosResult<()> {
    let pixels = args.width.saturating_mul(args.height);
    if args.mask.len() < pixels {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "byte mask morphology source is smaller than dimensions",
        });
    }
    Ok(())
}

fn erode3x3(
    mask: &mut Vec<u8>,
    width: usize,
    height: usize,
    scratch: &mut ByteMaskMorphologyScratch,
) {
    let pixels = width.saturating_mul(height);
    scratch.temp.resize(pixels, 0);
    scratch.temp.fill(0);
    if width < 3 || height < 3 {
        mask.resize(pixels, 0);
        mask.fill(0);
        return;
    }

    for y in 1..height - 1 {
        let prev = (y - 1) * width;
        let row = y * width;
        let next = (y + 1) * width;
        for x in 1..width - 1 {
            scratch.temp[row + x] = mask[prev + x - 1]
                & mask[prev + x]
                & mask[prev + x + 1]
                & mask[row + x - 1]
                & mask[row + x]
                & mask[row + x + 1]
                & mask[next + x - 1]
                & mask[next + x]
                & mask[next + x + 1];
        }
    }
    core::mem::swap(mask, &mut scratch.temp);
}

fn dilate3x3(
    mask: &mut Vec<u8>,
    width: usize,
    height: usize,
    scratch: &mut ByteMaskMorphologyScratch,
) -> usize {
    let pixels = width.saturating_mul(height);
    scratch.temp.resize(pixels, 0);
    scratch.temp.fill(0);
    if width == 0 || height == 0 {
        mask.clear();
        return 0;
    }

    for y in 0..height {
        let y0 = y.saturating_sub(1) * width;
        let row = y * width;
        let y1 = (y + 1).min(height - 1) * width;
        for x in 0..width {
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(width - 1);
            scratch.temp[row + x] = mask[y0 + x0]
                | mask[y0 + x]
                | mask[y0 + x1]
                | mask[row + x0]
                | mask[row + x]
                | mask[row + x1]
                | mask[y1 + x0]
                | mask[y1 + x]
                | mask[y1 + x1];
        }
    }

    let mut mask_pixels = 0usize;
    mask.resize(pixels, 0);
    for index in 0..pixels {
        if scratch.temp[index] != 0 {
            mask[index] = 255;
            mask_pixels += 1;
        } else {
            mask[index] = 0;
        }
    }
    mask_pixels
}

fn majority3x3_ge5(
    mask: &mut Vec<u8>,
    width: usize,
    height: usize,
    scratch: &mut ByteMaskMorphologyScratch,
) -> usize {
    let pixels = width.saturating_mul(height);
    scratch.temp.resize(pixels, 0);
    scratch.temp.fill(0);
    if width == 0 || height == 0 {
        mask.clear();
        return 0;
    }

    let mut mask_pixels = 0usize;
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(height - 1);
        for x in 0..width {
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(width - 1);
            let mut count = 0u8;
            for yy in y0..=y1 {
                let row = yy * width;
                for xx in x0..=x1 {
                    count += u8::from(mask[row + xx] != 0);
                }
            }
            if count >= 5 {
                scratch.temp[y * width + x] = 255;
                mask_pixels += 1;
            }
        }
    }
    mask.resize(pixels, 0);
    mask.copy_from_slice(&scratch.temp);
    mask_pixels
}

fn close_horizontal5(
    mask: &mut Vec<u8>,
    width: usize,
    height: usize,
    scratch: &mut ByteMaskMorphologyScratch,
) -> usize {
    let pixels = width.saturating_mul(height);
    scratch.temp.resize(pixels, 0);
    scratch.temp_b.resize(pixels, 0);
    if width == 0 || height == 0 {
        mask.clear();
        return 0;
    }

    dilate_horizontal5(mask, &mut scratch.temp, width, height);
    erode_horizontal5(&scratch.temp, &mut scratch.temp_b, width, height);
    let mask_pixels = count_mask_pixels(&scratch.temp_b);
    mask.resize(pixels, 0);
    mask.copy_from_slice(&scratch.temp_b);
    mask_pixels
}

fn close_horizontal5_onepass(
    mask: &mut Vec<u8>,
    width: usize,
    height: usize,
    scratch: &mut ByteMaskMorphologyScratch,
) -> usize {
    let pixels = width.saturating_mul(height);
    scratch.temp.resize(pixels, 0);
    if width == 0 || height == 0 {
        mask.clear();
        return 0;
    }

    for y in 0..height {
        let row = y * width;
        if width < 9 {
            for x in 0..width {
                scratch.temp[row + x] = close_horizontal5_onepass_pixel(mask, row, width, x);
            }
            continue;
        }

        for x in 0..4 {
            scratch.temp[row + x] = close_horizontal5_onepass_pixel(mask, row, width, x);
        }
        let mut x = 4usize;
        while x < width - 4 {
            let r1 = mask[row + x + 1];
            let r12 = r1 | mask[row + x + 2];
            let r123 = r12 | mask[row + x + 3];
            let r1234 = r123 | mask[row + x + 4];
            let mut out = mask[row + x];
            out |= mask[row + x - 1] & r1234;
            out |= mask[row + x - 2] & r123;
            out |= mask[row + x - 3] & r12;
            out |= mask[row + x - 4] & r1;
            scratch.temp[row + x] = out;
            x += 1;
        }
        for x in width - 4..width {
            scratch.temp[row + x] = close_horizontal5_onepass_pixel(mask, row, width, x);
        }
    }

    let mask_pixels = count_mask_pixels(&scratch.temp);
    mask.resize(pixels, 0);
    mask.copy_from_slice(&scratch.temp);
    mask_pixels
}

fn close_horizontal5_onepass_pixel(src: &[u8], row: usize, width: usize, x: usize) -> u8 {
    let x0 = x.saturating_sub(2);
    let x1 = (x + 2).min(width - 1);
    let mut value = 255u8;
    for xx in x0..=x1 {
        let k0 = xx.saturating_sub(2);
        let k1 = (xx + 2).min(width - 1);
        let mut dilated = 0u8;
        for k in k0..=k1 {
            dilated |= src[row + k];
        }
        value &= dilated;
    }
    value
}

fn dilate_horizontal5(src: &[u8], dst: &mut [u8], width: usize, height: usize) {
    for y in 0..height {
        let row = y * width;
        for x in 0..width {
            let x0 = x.saturating_sub(2);
            let x1 = (x + 2).min(width - 1);
            let mut value = 0u8;
            for xx in x0..=x1 {
                value |= src[row + xx];
            }
            dst[row + x] = value;
        }
    }
}

fn erode_horizontal5(src: &[u8], dst: &mut [u8], width: usize, height: usize) {
    for y in 0..height {
        let row = y * width;
        for x in 0..width {
            let x0 = x.saturating_sub(2);
            let x1 = (x + 2).min(width - 1);
            let mut value = 255u8;
            for xx in x0..=x1 {
                value &= src[row + xx];
            }
            dst[row + x] = value;
        }
    }
}

fn count_mask_pixels(mask: &[u8]) -> usize {
    mask.iter().filter(|value| **value != 0).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erode3x3_keeps_only_full_interior_neighborhood() {
        let mut mask = vec![0u8; 5 * 5];
        for y in 1..4 {
            for x in 1..4 {
                mask[y * 5 + x] = 255;
            }
        }
        let mut scratch = ByteMaskMorphologyScratch::default();
        let report = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
            op: ByteMaskMorphologyOp::Erode3x3,
        })
        .apply(
            ByteMaskMorphologyArgs {
                mask: &mut mask,
                width: 5,
                height: 5,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 1);
        assert_eq!(mask[2 * 5 + 2], 255);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 1);
    }

    #[test]
    fn dilate3x3_expands_single_pixel() {
        let mut mask = vec![0u8; 5 * 5];
        mask[2 * 5 + 2] = 255;
        let mut scratch = ByteMaskMorphologyScratch::default();
        let report = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
            op: ByteMaskMorphologyOp::Dilate3x3,
        })
        .apply(
            ByteMaskMorphologyArgs {
                mask: &mut mask,
                width: 5,
                height: 5,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 9);
        for y in 1..4 {
            for x in 1..4 {
                assert_eq!(mask[y * 5 + x], 255);
            }
        }
    }

    #[test]
    fn majority3x3_ge5_keeps_pixels_with_five_neighbors() {
        let mut mask = vec![0u8; 3 * 3];
        mask[0] = 255;
        mask[1] = 255;
        mask[3] = 255;
        mask[4] = 255;
        mask[5] = 255;
        let mut scratch = ByteMaskMorphologyScratch::default();
        let report = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
            op: ByteMaskMorphologyOp::Majority3x3Ge5,
        })
        .apply(
            ByteMaskMorphologyArgs {
                mask: &mut mask,
                width: 3,
                height: 3,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 2);
        assert_eq!(mask[1], 255);
        assert_eq!(mask[4], 255);
        assert_eq!(mask.iter().filter(|value| **value != 0).count(), 2);
    }

    #[test]
    fn close_horizontal5_fills_small_horizontal_gaps() {
        let mut mask = vec![0u8; 9];
        mask[1] = 255;
        mask[6] = 255;
        let mut scratch = ByteMaskMorphologyScratch::default();
        let report = ByteMaskMorphology::new(ByteMaskMorphologyConfig {
            op: ByteMaskMorphologyOp::CloseHorizontal5,
        })
        .apply(
            ByteMaskMorphologyArgs {
                mask: &mut mask,
                width: 9,
                height: 1,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(report.mask_pixels, 9);
        assert_eq!(mask, vec![255; 9]);
    }

    #[test]
    fn close_horizontal5_onepass_matches_two_pass() {
        let source = vec![
            0, 255, 0, 0, 0, 255, 0, 0, 255, 0, 0, 0, 255, 0, 0, 255, 0, 0,
        ];
        let mut two_pass = source.clone();
        let mut one_pass = source;
        let mut scratch = ByteMaskMorphologyScratch::default();
        ByteMaskMorphology::new(ByteMaskMorphologyConfig {
            op: ByteMaskMorphologyOp::CloseHorizontal5,
        })
        .apply(
            ByteMaskMorphologyArgs {
                mask: &mut two_pass,
                width: 9,
                height: 2,
            },
            &mut scratch,
        )
        .unwrap();
        ByteMaskMorphology::new(ByteMaskMorphologyConfig {
            op: ByteMaskMorphologyOp::CloseHorizontal5OnePass,
        })
        .apply(
            ByteMaskMorphologyArgs {
                mask: &mut one_pass,
                width: 9,
                height: 2,
            },
            &mut scratch,
        )
        .unwrap();

        assert_eq!(one_pass, two_pass);
    }
}
