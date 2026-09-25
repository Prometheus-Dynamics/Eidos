#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use super::GaussianBlendLinearMode;
use std::arch::aarch64::{
    int16x8_t, vaddq_s16, vaddq_u16, vandq_s16, vdupq_n_s16, vdupq_n_u16, vld1_u8, vld1q_u16,
    vmaxq_s16, vminq_s16, vmovl_u8, vqmovn_u16, vreinterpretq_s16_u16, vreinterpretq_u16_s16,
    vshlq_n_s16, vshlq_n_u16, vshrq_n_s16, vshrq_n_u16, vst1_u8, vsubq_s16,
};

pub(crate) fn blend_gaussian_3x3_linear_row(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    mode: GaussianBlendLinearMode,
) -> bool {
    let len = row.len().min(row0.len()).min(row1.len()).min(row2.len());
    unsafe { blend_gaussian_3x3_linear_row_neon(&mut row[..len], row0, row1, row2, mode) };
    true
}

unsafe fn blend_gaussian_3x3_linear_row_neon(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    mode: GaussianBlendLinearMode,
) {
    let len = row.len();
    let zero = vdupq_n_s16(0);
    let max = vdupq_n_s16(255);
    let round_blur = vdupq_n_u16(8);
    let mut x = 0usize;
    while x + 8 <= len {
        let original = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(row.as_ptr().add(x))));
        let r0 = vld1q_u16(row0.as_ptr().add(x));
        let r1 = vld1q_u16(row1.as_ptr().add(x));
        let r2 = vld1q_u16(row2.as_ptr().add(x));
        let blur = vreinterpretq_s16_u16(vshrq_n_u16::<4>(vaddq_u16(
            vaddq_u16(r0, r2),
            vaddq_u16(vshlq_n_u16::<1>(r1), round_blur),
        )));
        let value = match mode {
            GaussianBlendLinearMode::UnsharpAmount050 => {
                let three_original = vaddq_s16(vshlq_n_s16::<1>(original), original);
                round_shift_ties_even_positive_1(vmaxq_s16(vsubq_s16(three_original, blur), zero))
            }
            GaussianBlendLinearMode::UnsharpAmount075 => {
                let seven_original = vsubq_s16(vshlq_n_s16::<3>(original), original);
                let three_blur = vaddq_s16(vshlq_n_s16::<1>(blur), blur);
                round_shift_ties_even_positive_2(vmaxq_s16(
                    vsubq_s16(seven_original, three_blur),
                    zero,
                ))
            }
            GaussianBlendLinearMode::UnsharpAmount100 | GaussianBlendLinearMode::HighBoost20 => {
                vmaxq_s16(vsubq_s16(vshlq_n_s16::<1>(original), blur), zero)
            }
            GaussianBlendLinearMode::HighBoost15 => {
                let three_original = vaddq_s16(vshlq_n_s16::<1>(original), original);
                round_shift_ties_even_positive_1(vmaxq_s16(vsubq_s16(three_original, blur), zero))
            }
        };
        let value = vminq_s16(value, max);
        vst1_u8(
            row.as_mut_ptr().add(x),
            vqmovn_u16(vreinterpretq_u16_s16(value)),
        );
        x += 8;
    }
    while x < len {
        let blurred = (row0[x] + 2 * row1[x] + row2[x] + 8) >> 4;
        row[x] = super::blend_gaussian_linear_value(u16::from(row[x]), blurred, mode);
        x += 1;
    }
}

#[inline(always)]
unsafe fn round_shift_ties_even_positive_1(value: int16x8_t) -> int16x8_t {
    let tie = vandq_s16(vshrq_n_s16::<1>(value), vdupq_n_s16(1));
    vshrq_n_s16::<1>(vaddq_s16(value, tie))
}

#[inline(always)]
unsafe fn round_shift_ties_even_positive_2(value: int16x8_t) -> int16x8_t {
    let one = vdupq_n_s16(1);
    let tie = vandq_s16(vshrq_n_s16::<2>(value), one);
    vshrq_n_s16::<2>(vaddq_s16(vaddq_s16(value, one), tie))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 37 + x / 3 * 11 + 5) & 0xff) as u8)
            .collect()
    }

    fn u16_row(width: usize, seed: usize) -> Vec<u16> {
        (0..width)
            .map(|x| ((x * seed + x / 5 * 13 + 17) & 0xff) as u16)
            .collect()
    }

    #[test]
    fn neon_blend_gaussian_linear_row_matches_scalar_tail_widths() {
        for mode in [
            GaussianBlendLinearMode::UnsharpAmount050,
            GaussianBlendLinearMode::UnsharpAmount075,
            GaussianBlendLinearMode::UnsharpAmount100,
            GaussianBlendLinearMode::HighBoost15,
            GaussianBlendLinearMode::HighBoost20,
        ] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
                let mut actual = row(width);
                let mut expected = actual.clone();
                let row0 = u16_row(width, 3);
                let row1 = u16_row(width, 5);
                let row2 = u16_row(width, 7);

                assert!(blend_gaussian_3x3_linear_row(
                    &mut actual,
                    &row0,
                    &row1,
                    &row2,
                    mode,
                ));

                for x in 0..width {
                    let blurred = ((row0[x] + 2 * row1[x] + row2[x] + 8) >> 4) as u16;
                    expected[x] = super::super::gaussian_blend::blend_gaussian_linear_value(
                        u16::from(expected[x]),
                        blurred,
                        mode,
                    );
                }
                assert_eq!(actual, expected, "width {width}");
            }
        }
    }
}
