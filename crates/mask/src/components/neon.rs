#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::arch::aarch64::{
    uint8x16_t, vaddv_u8, vandq_u8, vceqq_u8, vdupq_n_u8, vget_high_u8, vget_low_u8, vld1q_u8,
    vmaxvq_u8, vminvq_u8,
};

const MOVEMASK_WEIGHTS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];

pub(crate) fn next_foreground_run(row: &[u8], x: usize, width: usize) -> Option<(usize, usize)> {
    unsafe { next_foreground_run_neon(row, x, width) }
}

unsafe fn zero_byte_mask(bytes: uint8x16_t) -> u32 {
    let zero = vdupq_n_u8(0);
    let eq_zero = vceqq_u8(bytes, zero);
    let weights = vld1q_u8(MOVEMASK_WEIGHTS.as_ptr());
    let weighted = vandq_u8(eq_zero, weights);
    let low = vaddv_u8(vget_low_u8(weighted)) as u32;
    let high = vaddv_u8(vget_high_u8(weighted)) as u32;
    low | (high << 8)
}

unsafe fn next_foreground_run_neon(
    row: &[u8],
    mut x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    while x + 16 <= width {
        let bytes: uint8x16_t = vld1q_u8(row.as_ptr().add(x));
        if vmaxvq_u8(bytes) == 0 {
            x += 16;
            continue;
        }

        let zero_mask = zero_byte_mask(bytes);
        let nonzero_mask = (!zero_mask) & 0xffff;
        let start_lane = nonzero_mask.trailing_zeros() as usize;
        let start = x + start_lane;
        let zero_after_start = zero_mask & (!0u32 << start_lane);
        if zero_after_start != 0 {
            let end = x + zero_after_start.trailing_zeros() as usize;
            return Some((start, end));
        }

        x += 16;
        while x + 16 <= width {
            let bytes: uint8x16_t = vld1q_u8(row.as_ptr().add(x));
            if vminvq_u8(bytes) == 0 {
                let zero_mask = zero_byte_mask(bytes);
                return Some((start, x + zero_mask.trailing_zeros() as usize));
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
