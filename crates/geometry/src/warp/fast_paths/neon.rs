#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::arch::aarch64::{
    float32x4_t, uint16x8_t, vaddq_f32, vaddq_u16, vcombine_u8, vdupq_n_f32, vdupq_n_u16,
    vget_high_u8, vget_low_u8, vld1q_f32, vld1q_u8, vmovl_u8, vmulq_f32, vqmovn_u16, vshrq_n_u16,
    vst1q_f32, vst1q_u8,
};

pub(super) fn fill_linear_half_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    unsafe { fill_linear_half_luma_row_neon(row0, row1, dst, dst_start_x, base_x) }
}

pub(super) fn fill_linear_half_packed4_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    unsafe { fill_linear_half_packed4_row_neon(row0, row1, dst, dst_start_x, base_x) }
}

pub(super) fn fill_linear_fixed_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
    wx: f32,
    wy: f32,
) -> usize {
    unsafe { fill_linear_fixed_luma_row_neon(row0, row1, dst, dst_start_x, base_x, wx, wy) }
}

unsafe fn fill_linear_half_luma_row_neon(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    let simd_len = dst.len() & !15;
    let round = vdupq_n_u16(2);
    let mut x = 0usize;
    while x < simd_len {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let sx = sx as usize;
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

unsafe fn fill_linear_half_packed4_row_neon(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    let dst_pixels = dst.len() / 4;
    let simd_pixels = dst_pixels & !3;
    let round = vdupq_n_u16(2);
    let mut x = 0usize;
    while x < simd_pixels {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let byte = sx as usize * 4;
        let a = vld1q_u8(row0.as_ptr().add(byte));
        let b = vld1q_u8(row0.as_ptr().add(byte + 4));
        let c = vld1q_u8(row1.as_ptr().add(byte));
        let d = vld1q_u8(row1.as_ptr().add(byte + 4));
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
        vst1q_u8(dst.as_mut_ptr().add(x * 4), vcombine_u8(lo, hi));
        x += 4;
    }
    x
}

unsafe fn fill_linear_fixed_luma_row_neon(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
    wx: f32,
    wy: f32,
) -> usize {
    let simd_len = dst.len() & !3;
    let inv_wx_scalar = 1.0 - wx;
    let inv_wy_scalar = 1.0 - wy;
    let wx = vdupq_n_f32(wx);
    let inv_wx = vdupq_n_f32(inv_wx_scalar);
    let wy = vdupq_n_f32(wy);
    let inv_wy = vdupq_n_f32(inv_wy_scalar);
    let half = vdupq_n_f32(0.5);
    let mut lanes = [0.0f32; 4];
    let mut x = 0usize;
    while x < simd_len {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let sx = sx as usize;
        let p00 = unsafe { load_u8x4_as_f32(row0.as_ptr().add(sx)) };
        let p10 = unsafe { load_u8x4_as_f32(row0.as_ptr().add(sx + 1)) };
        let p01 = unsafe { load_u8x4_as_f32(row1.as_ptr().add(sx)) };
        let p11 = unsafe { load_u8x4_as_f32(row1.as_ptr().add(sx + 1)) };
        let top = vaddq_f32(vmulq_f32(p00, inv_wx), vmulq_f32(p10, wx));
        let bottom = vaddq_f32(vmulq_f32(p01, inv_wx), vmulq_f32(p11, wx));
        let value = vaddq_f32(
            vaddq_f32(vmulq_f32(top, inv_wy), vmulq_f32(bottom, wy)),
            half,
        );
        vst1q_f32(lanes.as_mut_ptr(), value);
        dst[x] = lanes[0] as u8;
        dst[x + 1] = lanes[1] as u8;
        dst[x + 2] = lanes[2] as u8;
        dst[x + 3] = lanes[3] as u8;
        x += 4;
    }
    x
}

#[inline]
unsafe fn load_u8x4_as_f32(ptr: *const u8) -> float32x4_t {
    let values = [
        *ptr as f32,
        *ptr.add(1) as f32,
        *ptr.add(2) as f32,
        *ptr.add(3) as f32,
    ];
    vld1q_f32(values.as_ptr())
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
            let dst_start = 2;
            let base_x = 3;
            let row0 = row(width + dst_start + base_x as usize + 32, 5);
            let row1 = row(width + dst_start + base_x as usize + 32, 7);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = fill_linear_half_luma_row(&row0, &row1, &mut actual, dst_start, base_x);
            for x in 0..written {
                let sx = dst_start + x + base_x as usize;
                let sum = u16::from(row0[sx])
                    + u16::from(row0[sx + 1])
                    + u16::from(row1[sx])
                    + u16::from(row1[sx + 1]);
                expected[x] = ((sum + 2) >> 2) as u8;
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_linear_fixed_luma_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let dst_start = 1;
            let base_x = 4;
            let wx = 0.375f32;
            let wy = 0.625f32;
            let row0 = row(width + dst_start + base_x as usize + 32, 11);
            let row1 = row(width + dst_start + base_x as usize + 32, 13);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written =
                fill_linear_fixed_luma_row(&row0, &row1, &mut actual, dst_start, base_x, wx, wy);
            for x in 0..written {
                let sx = dst_start + x + base_x as usize;
                let top = f32::from(row0[sx]) * (1.0 - wx) + f32::from(row0[sx + 1]) * wx;
                let bottom = f32::from(row1[sx]) * (1.0 - wx) + f32::from(row1[sx + 1]) * wx;
                expected[x] = (top * (1.0 - wy) + bottom * wy + 0.5) as u8;
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn neon_linear_half_packed4_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let dst_start = 2;
            let base_x = 3;
            let source_pixels = width + dst_start + base_x as usize + 32;
            let row0 = row(source_pixels * 4, 17);
            let row1 = row(source_pixels * 4, 19);
            let mut actual = vec![0x7f; width * 4];
            let mut expected = actual.clone();
            let written =
                fill_linear_half_packed4_row(&row0, &row1, &mut actual, dst_start, base_x);
            for x in 0..written {
                let sx = dst_start + x + base_x as usize;
                let src = sx * 4;
                let dst = x * 4;
                for channel in 0..4 {
                    let sum = u16::from(row0[src + channel])
                        + u16::from(row0[src + 4 + channel])
                        + u16::from(row1[src + channel])
                        + u16::from(row1[src + 4 + channel]);
                    expected[dst + channel] = ((sum + 2) >> 2) as u8;
                }
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }
}
