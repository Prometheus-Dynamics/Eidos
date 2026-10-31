//! AArch64 NEON row kernels.

#![allow(unsafe_code)]
// The `#[target_feature]` leaves call intrinsics without `unsafe` blocks; on
// 32-bit ARM those leaves have no target feature and the intrinsics are the
// `unsafe` armv7 shim.
#![cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]

#[cfg(target_arch = "arm")]
use crate::armv7::neon as neon_arch;
#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
use neon_arch::{
    uint8x16_t, vabdq_u8, vbslq_u8, vcgeq_u8, vdupq_n_u8, vextq_u8, vld1q_u8, vmaxq_u8, vminq_u8,
    vst1q_u8,
};

/// Number of byte lanes processed by the NEON Speckle leaf.
pub const U8_LANES: usize = 16;

#[derive(Clone, Copy)]
struct SpeckleSortedU8x16 {
    low: uint8x16_t,
    middle: uint8x16_t,
    high: uint8x16_t,
}

#[inline(always)]
unsafe fn load_speckle_u8x16(ptr: *const u8) -> uint8x16_t {
    unsafe { vld1q_u8(ptr) }
}

#[inline(always)]
unsafe fn load_speckle_neon_triple(
    ptr: *const u8,
    x: usize,
) -> (uint8x16_t, uint8x16_t, uint8x16_t) {
    let left = unsafe { load_speckle_u8x16(ptr.add(x - 1)) };
    let right = unsafe { load_speckle_u8x16(ptr.add(x + 1)) };
    // The direct loads overlap by fourteen bytes. Rotate the right vector so
    // its lane fourteen supplies the one high byte absent from `left`.
    let center = unsafe {
        let right_high = vextq_u8::<14>(right, right);
        vextq_u8::<1>(left, right_high)
    };
    (left, center, right)
}

#[inline(always)]
fn sort_speckle_triple_u8x16(a: uint8x16_t, b: uint8x16_t, c: uint8x16_t) -> SpeckleSortedU8x16 {
    unsafe {
        let low_pair = vminq_u8(a, b);
        let high_pair = vmaxq_u8(a, b);
        SpeckleSortedU8x16 {
            low: vminq_u8(low_pair, c),
            middle: vmaxq_u8(low_pair, vminq_u8(high_pair, c)),
            high: vmaxq_u8(high_pair, c),
        }
    }
}

#[inline(always)]
fn median_speckle_triple_u8x16(a: uint8x16_t, b: uint8x16_t, c: uint8x16_t) -> uint8x16_t {
    unsafe {
        let low_pair = vminq_u8(a, b);
        let high_pair = vmaxq_u8(a, b);
        vmaxq_u8(low_pair, vminq_u8(high_pair, c))
    }
}

#[inline(always)]
fn median_of_speckle_triples_u8x16(
    first: SpeckleSortedU8x16,
    second: SpeckleSortedU8x16,
    third: SpeckleSortedU8x16,
) -> uint8x16_t {
    unsafe {
        let max_low = vmaxq_u8(vmaxq_u8(first.low, second.low), third.low);
        let middle_middle = median_speckle_triple_u8x16(first.middle, second.middle, third.middle);
        let min_high = vminq_u8(vminq_u8(first.high, second.high), third.high);
        median_speckle_triple_u8x16(max_low, middle_middle, min_high)
    }
}

#[inline(always)]
fn select_speckle_u8x16(
    center: uint8x16_t,
    median: uint8x16_t,
    threshold: uint8x16_t,
) -> uint8x16_t {
    unsafe {
        vbslq_u8(
            vcgeq_u8(vabdq_u8(center, median), threshold),
            median,
            center,
        )
    }
}

/// Writes the complete 16-lane NEON interior of two adjacent Speckle rows.
///
/// # Safety
///
/// The caller must select this leaf only for an AArch64 target with NEON.
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline(never)]
pub unsafe fn speckle_3x3_row_pair_interior(
    rows: [&[u8]; 4],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
) -> usize {
    let width = super::speckle::clipped_width(rows, width, dst0.len(), dst1.len());
    let end = super::speckle::vector_interior_end(width, U8_LANES);
    let threshold = vdupq_n_u8(threshold);
    let mut x = usize::from(width != 0);
    while x < end {
        let (left0, center0, right0) = unsafe { load_speckle_neon_triple(rows[0].as_ptr(), x) };
        let sorted0 = sort_speckle_triple_u8x16(left0, center0, right0);
        let (left1, center1, right1) = unsafe { load_speckle_neon_triple(rows[1].as_ptr(), x) };
        let sorted1 = sort_speckle_triple_u8x16(left1, center1, right1);
        let (left2, center2, right2) = unsafe { load_speckle_neon_triple(rows[2].as_ptr(), x) };
        let sorted2 = sort_speckle_triple_u8x16(left2, center2, right2);

        let median0 = median_of_speckle_triples_u8x16(sorted0, sorted1, sorted2);
        unsafe {
            vst1q_u8(
                dst0.as_mut_ptr().add(x),
                select_speckle_u8x16(center1, median0, threshold),
            );
        }

        let (left3, center3, right3) = unsafe { load_speckle_neon_triple(rows[3].as_ptr(), x) };
        let sorted3 = sort_speckle_triple_u8x16(left3, center3, right3);
        let median1 = median_of_speckle_triples_u8x16(sorted1, sorted2, sorted3);
        unsafe {
            vst1q_u8(
                dst1.as_mut_ptr().add(x),
                select_speckle_u8x16(center2, median1, threshold),
            );
        }
        x += U8_LANES;
    }
    end
}

impl super::median5_backend::Median5Lanes for uint8x16_t {
    const LANES: usize = U8_LANES;

    #[inline(always)]
    unsafe fn load(ptr: *const u8) -> Self {
        unsafe { vld1q_u8(ptr) }
    }

    #[inline(always)]
    unsafe fn store(ptr: *mut u8, value: Self) {
        unsafe { vst1q_u8(ptr, value) }
    }

    #[inline(always)]
    fn min(self, other: Self) -> Self {
        unsafe { vminq_u8(self, other) }
    }

    #[inline(always)]
    fn max(self, other: Self) -> Self {
        unsafe { vmaxq_u8(self, other) }
    }
}

/// Writes two adjacent Median 5x5 rows with 16-lane NEON vectors.
///
/// # Safety
///
/// The caller must select this leaf only for an AArch64 target with NEON.
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline(never)]
pub unsafe fn median_5x5_row_pair(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) -> bool {
    unsafe { super::median5_backend::row_pair::<uint8x16_t>(rows, width, dst0, dst1, scratch) }
}

// Preserve the existing architecture-module facade while row ownership is
// migrated operation by operation.
pub use super::scalar::*;
