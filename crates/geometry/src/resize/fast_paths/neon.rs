#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{
    uint8x16x2_t, uint8x16x3_t, uint32x4x2_t, vaddq_u16, vcombine_u8, vdupq_n_u16, vget_high_u8,
    vget_low_u8, vld2q_u8, vld2q_u32, vld3q_u8, vmovl_u8, vshrn_n_u16, vst1q_u8, vst1q_u32,
    vst3q_u8, vuzp1q_u8,
};

pub(super) fn resize_nearest_half_row_u8(src: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_frame::neon_ready() {
        return 0;
    }
    unsafe { resize_nearest_half_row_u8_neon(src, dst) }
}

pub(super) fn resize_nearest_half_row_packed4(src: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_frame::neon_ready() {
        return 0;
    }
    unsafe { resize_nearest_half_row_packed4_neon(src, dst) }
}

pub(super) fn resize_nearest_half_row_rgb3(src: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_frame::neon_ready() {
        return 0;
    }
    unsafe { resize_nearest_half_row_rgb3_neon(src, dst) }
}

pub(super) fn resize_area_half_row_u8(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_frame::neon_ready() {
        return 0;
    }
    unsafe { resize_area_half_row_u8_neon(row0, row1, dst) }
}

unsafe fn resize_nearest_half_row_u8_neon(src: &[u8], dst: &mut [u8]) -> usize {
    let simd_len = dst.len() & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values: uint8x16x2_t = vld2q_u8(src.as_ptr().add(x * 2));
        vst1q_u8(dst.as_mut_ptr().add(x), values.0);
        x += 16;
    }
    x
}

unsafe fn resize_area_half_row_u8_neon(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> usize {
    let simd_len = dst.len() & !15;
    let round = vdupq_n_u16(2);
    let mut x = 0usize;
    while x < simd_len {
        let top: uint8x16x2_t = vld2q_u8(row0.as_ptr().add(x * 2));
        let bottom: uint8x16x2_t = vld2q_u8(row1.as_ptr().add(x * 2));

        let lo = vaddq_u16(
            vaddq_u16(vmovl_u8(vget_low_u8(top.0)), vmovl_u8(vget_low_u8(top.1))),
            vaddq_u16(
                vmovl_u8(vget_low_u8(bottom.0)),
                vmovl_u8(vget_low_u8(bottom.1)),
            ),
        );
        let hi = vaddq_u16(
            vaddq_u16(vmovl_u8(vget_high_u8(top.0)), vmovl_u8(vget_high_u8(top.1))),
            vaddq_u16(
                vmovl_u8(vget_high_u8(bottom.0)),
                vmovl_u8(vget_high_u8(bottom.1)),
            ),
        );
        let out = vcombine_u8(
            vshrn_n_u16::<2>(vaddq_u16(lo, round)),
            vshrn_n_u16::<2>(vaddq_u16(hi, round)),
        );
        vst1q_u8(dst.as_mut_ptr().add(x), out);
        x += 16;
    }
    x
}

unsafe fn resize_nearest_half_row_rgb3_neon(src: &[u8], dst: &mut [u8]) -> usize {
    let dst_pixels = dst.len() / 3;
    let simd_pixels = dst_pixels & !15;
    let mut x = 0usize;
    while x < simd_pixels {
        let first: uint8x16x3_t = vld3q_u8(src.as_ptr().add(x * 6));
        let second: uint8x16x3_t = vld3q_u8(src.as_ptr().add(x * 6 + 48));
        let out = uint8x16x3_t(
            vuzp1q_u8(first.0, second.0),
            vuzp1q_u8(first.1, second.1),
            vuzp1q_u8(first.2, second.2),
        );
        vst3q_u8(dst.as_mut_ptr().add(x * 3), out);
        x += 16;
    }
    x
}

unsafe fn resize_nearest_half_row_packed4_neon(src: &[u8], dst: &mut [u8]) -> usize {
    let dst_pixels = dst.len() / 4;
    let simd_pixels = dst_pixels & !3;
    let mut x = 0usize;
    while x < simd_pixels {
        let values: uint32x4x2_t = vld2q_u32(src.as_ptr().add(x * 8) as *const u32);
        vst1q_u32(dst.as_mut_ptr().add(x * 4) as *mut u32, values.0);
        x += 4;
    }
    x
}
