#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::arch::aarch64::{
    uint16x8_t, vaddq_u16, vcombine_u8, vdupq_n_u16, vget_high_u8, vget_low_u8, vld1q_u8, vmovl_u8,
    vqmovn_u16, vshrq_n_u16, vst1q_u8,
};

pub(super) fn fill_linear_half_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    sx0: usize,
) -> usize {
    unsafe { fill_linear_half_luma_row_neon(row0, row1, dst, sx0) }
}

unsafe fn fill_linear_half_luma_row_neon(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    sx0: usize,
) -> usize {
    let simd_len = dst.len() & !15;
    let round = vdupq_n_u16(2);
    let mut x = 0usize;
    while x < simd_len {
        let sx = sx0 + x;
        let a = vld1q_u8(row0.as_ptr().add(sx));
        let b = vld1q_u8(row0.as_ptr().add(sx + 1));
        let c = vld1q_u8(row1.as_ptr().add(sx));
        let d = vld1q_u8(row1.as_ptr().add(sx + 1));
        let lo = avg4_u8x8(
            vget_low_u8(a),
            vget_low_u8(b),
            vget_low_u8(c),
            vget_low_u8(d),
            round,
        );
        let hi = avg4_u8x8(
            vget_high_u8(a),
            vget_high_u8(b),
            vget_high_u8(c),
            vget_high_u8(d),
            round,
        );
        vst1q_u8(dst.as_mut_ptr().add(x), vcombine_u8(lo, hi));
        x += 16;
    }
    x
}

#[inline]
unsafe fn avg4_u8x8(
    a: std::arch::aarch64::uint8x8_t,
    b: std::arch::aarch64::uint8x8_t,
    c: std::arch::aarch64::uint8x8_t,
    d: std::arch::aarch64::uint8x8_t,
    round: uint16x8_t,
) -> std::arch::aarch64::uint8x8_t {
    let sum = vaddq_u16(
        vaddq_u16(vmovl_u8(a), vmovl_u8(b)),
        vaddq_u16(vmovl_u8(c), vmovl_u8(d)),
    );
    vqmovn_u16(vshrq_n_u16(vaddq_u16(sum, round), 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize, seed: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * seed + x / 3 * 17 + 11) & 0xff) as u8)
            .collect()
    }

    #[test]
    fn neon_linear_half_luma_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let sx0 = 5;
            let row0 = row(width + sx0 + 32, 5);
            let row1 = row(width + sx0 + 32, 7);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = fill_linear_half_luma_row(&row0, &row1, &mut actual, sx0);
            for x in 0..written {
                let sx = sx0 + x;
                let sum = u16::from(row0[sx])
                    + u16::from(row0[sx + 1])
                    + u16::from(row1[sx])
                    + u16::from(row1[sx + 1]);
                expected[x] = ((sum + 2) >> 2) as u8;
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }
}
