#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{float32x4_t, vaddq_f32, vdupq_n_f32, vld1q_f32, vmulq_f32, vst1q_f32};

pub(super) fn fill_linear_fixed_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
    wx: f32,
    wy: f32,
) -> usize {
    if !eidos_frame::neon_ready() {
        return 0;
    }
    unsafe { fill_linear_fixed_luma_row_neon(row0, row1, dst, dst_start_x, base_x, wx, wy) }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize, seed: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * seed + x / 3 * 17 + 11) & 0xff) as u8)
            .collect()
    }

    #[test]
    fn neon_linear_fixed_luma_row_matches_scalar_tail_widths() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.remap_linear",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.remap_linear",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.warp_affine_linear",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.warp_affine_linear",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.geometry.warp_perspective_linear",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.geometry.warp_perspective_linear",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            || {
                for width in [0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 17, 31, 32, 33, 65, 1920] {
                    let dst_start = 1;
                    let base_x = 4;
                    let wx = 0.375f32;
                    let wy = 0.625f32;
                    let row0 = row(width + dst_start + base_x as usize + 32, 11);
                    let row1 = row(width + dst_start + base_x as usize + 32, 13);
                    let mut actual = vec![0x7f; width];
                    let mut expected = actual.clone();
                    let written = fill_linear_fixed_luma_row(
                        &row0,
                        &row1,
                        &mut actual,
                        dst_start,
                        base_x,
                        wx,
                        wy,
                    );
                    for x in 0..written {
                        let sx = dst_start + x + base_x as usize;
                        let top = f32::from(row0[sx]) * (1.0 - wx) + f32::from(row0[sx + 1]) * wx;
                        let bottom =
                            f32::from(row1[sx]) * (1.0 - wx) + f32::from(row1[sx + 1]) * wx;
                        expected[x] = (top * (1.0 - wy) + bottom * wy + 0.5) as u8;
                    }
                    assert_eq!(actual, expected, "width {width}");
                }
            },
        );
    }
}
