#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{
    uint8x16_t, vceqq_u8, vdupq_n_u8, vget_lane_u64, vld1q_u8, vreinterpret_u64_u8,
    vreinterpretq_u16_u8, vshrn_n_u16,
};

pub(crate) fn next_foreground_run(row: &[u8], x: usize, width: usize) -> Option<(usize, usize)> {
    unsafe { next_foreground_run_neon(row, x, width.min(row.len())) }
}

#[inline(always)]
unsafe fn foreground_nibbles(bytes: uint8x16_t) -> u64 {
    let zero = vdupq_n_u8(0);
    let zero_nibbles = vshrn_n_u16::<4>(vreinterpretq_u16_u8(vceqq_u8(bytes, zero)));
    !vget_lane_u64::<0>(vreinterpret_u64_u8(zero_nibbles))
}

#[inline(always)]
fn first_nibble(mask: u64) -> usize {
    (mask.trailing_zeros() as usize) >> 2
}

unsafe fn next_foreground_run_neon(
    row: &[u8],
    mut x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    while x + 16 <= width {
        let foreground = foreground_nibbles(vld1q_u8(row.as_ptr().add(x)));
        if foreground == 0 {
            x += 16;
            continue;
        }

        let start_lane = first_nibble(foreground);
        let start = x + start_lane;
        let foreground_from_start = foreground & (!0u64 << (start_lane * 4));
        let zero_after_start = (!foreground_from_start) & (!0u64 << (start_lane * 4));
        if zero_after_start != 0 {
            return Some((start, x + first_nibble(zero_after_start)));
        }

        x += 16;
        while x + 16 <= width {
            let foreground = foreground_nibbles(vld1q_u8(row.as_ptr().add(x)));
            if foreground != u64::MAX {
                return Some((start, x + first_nibble(!foreground)));
            }
            x += 16;
        }

        let mut end = x;
        while end < width && row[end] != 0 {
            end += 1;
        }
        return Some((start, end));
    }
    next_foreground_run_scalar(row, x, width)
}

fn next_foreground_run_scalar(row: &[u8], mut x: usize, width: usize) -> Option<(usize, usize)> {
    while x < width && row[x] == 0 {
        x += 1;
    }
    if x == width {
        return None;
    }
    let start = x;
    while x < width && row[x] != 0 {
        x += 1;
    }
    Some((start, x))
}
