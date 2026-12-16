#![allow(unsafe_code)]
//! Row sums of absolute differences on NEON, the kernel for every core class.
//!
//! The sums stay in vector accumulators and are reduced once per row:
//! `uabd` + `uadalp` into 16-bit lanes, two instructions per 16 bytes. The
//! former default reduced every 16 bytes with `uaddlv` into a scalar, a
//! long-latency across-lane step the next one waits on. llvm-mca
//! (2026-11-11, cycles per 16 loaded bytes, contiguous / strided rows):
//! Cortex-A55 16.0 / 14.0 against 4.75 / 4.38 here, A53 25.0 / 16.5
//! against 4.75 / 4.00, A76 5.1 / 4.05 against 1.51 / 1.63. A `udot`
//! against ones form modelled no better than this one on any class and was
//! removed (docs/accel/core-classes.md). The sums are exact integers.

use core::arch::aarch64::{
    uint8x16_t, uint16x8_t, vabdq_u8, vaddlvq_u8, vaddvq_u32, vdupq_n_u16, vdupq_n_u32, vld1q_u8,
    vpadalq_u8, vpadalq_u16, vuzp1q_u8,
};

/// Steps a pair of 16-bit accumulators takes before they are widened: each
/// step adds at most 2 * 255 to a lane.
const U16_STEPS: usize = 128;

/// `sum |current - prev|` over the shorter of the two rows.
pub(super) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    let steps = len / 32;
    let mut done = steps * 32;
    // SAFETY: NEON is part of the AArch64 baseline; `steps * 32` bytes of
    // both rows are in bounds, and the 16-byte step below reads `done..done + 16`.
    let mut sum = unsafe { native_pairwise(prev, current, steps) };
    if len - done >= 16 {
        sum += unsafe {
            let (p, c) = (
                vld1q_u8(prev.as_ptr().add(done)),
                vld1q_u8(current.as_ptr().add(done)),
            );
            u64::from(vaddlvq_u8(vabdq_u8(c, p)))
        };
        done += 16;
    }
    sum + tail(&prev[done..len], &current[done..len])
}

/// The sum over the even bytes of rows of `2 * width` bytes (the luma of a
/// two-byte pixel).
pub(super) fn sum_abs_diff_luma_strided2_row(width: usize, prev: &[u8], current: &[u8]) -> u64 {
    let len = width.min(prev.len() / 2).min(current.len() / 2);
    let steps = len / 32;
    let mut done = steps * 32;
    // SAFETY: as above; a step reads 64 bytes of each row, the 16-pixel step
    // below bytes `2 * done..2 * done + 32`.
    let mut sum = unsafe { strided_pairwise(prev, current, steps) };
    if len - done >= 16 {
        sum += unsafe {
            let at = done * 2;
            let luma = |r: &[u8]| {
                vuzp1q_u8(
                    vld1q_u8(r.as_ptr().add(at)),
                    vld1q_u8(r.as_ptr().add(at + 16)),
                )
            };
            u64::from(vaddlvq_u8(vabdq_u8(luma(current), luma(prev))))
        };
        done += 16;
    }
    let tail = (done..len)
        .map(|x| u64::from(current[x * 2].abs_diff(prev[x * 2])))
        .sum::<u64>();
    sum + tail
}

fn tail(prev: &[u8], current: &[u8]) -> u64 {
    prev.iter()
        .zip(current)
        .map(|(p, c)| u64::from(c.abs_diff(*p)))
        .sum()
}

/// Two vectors' absolute differences, from the loads of `at` and `at + 16`.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn diffs(prev: *const u8, current: *const u8) -> [uint8x16_t; 2] {
    // SAFETY: the caller guarantees 32 readable bytes behind each pointer.
    unsafe {
        let (p0, p1) = (vld1q_u8(prev), vld1q_u8(prev.add(16)));
        let (c0, c1) = (vld1q_u8(current), vld1q_u8(current.add(16)));
        [vabdq_u8(c0, p0), vabdq_u8(c1, p1)]
    }
}

/// The even bytes of 64 bytes, as two vectors' worth of 32 luma values.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn diffs_strided(prev: *const u8, current: *const u8) -> [uint8x16_t; 2] {
    // SAFETY: the caller guarantees 64 readable bytes behind each pointer.
    unsafe {
        let load = |p: *const u8, at: usize| vld1q_u8(p.add(at));
        let luma = |p: *const u8, at: usize| vuzp1q_u8(load(p, at), load(p, at + 16));
        [
            vabdq_u8(luma(current, 0), luma(prev, 0)),
            vabdq_u8(luma(current, 32), luma(prev, 32)),
        ]
    }
}

macro_rules! pairwise {
    ($name:ident, $diffs:ident, $stride:expr) => {
        /// `uabd` + `uadalp` into two 16-bit accumulators, widened to 32 bits
        /// every [`U16_STEPS`] steps.
        #[target_feature(enable = "neon")]
        unsafe fn $name(prev: &[u8], current: &[u8], steps: usize) -> u64 {
            let (mut total, mut done) = (vdupq_n_u32(0), 0);
            while done < steps {
                let block = (steps - done).min(U16_STEPS);
                let (mut a, mut b): (uint16x8_t, uint16x8_t) = (vdupq_n_u16(0), vdupq_n_u16(0));
                for step in done..done + block {
                    // SAFETY: step `step` is inside both rows.
                    let [d0, d1] = unsafe {
                        $diffs(
                            prev.as_ptr().add(step * $stride),
                            current.as_ptr().add(step * $stride),
                        )
                    };
                    a = vpadalq_u8(a, d0);
                    b = vpadalq_u8(b, d1);
                }
                total = vpadalq_u16(vpadalq_u16(total, a), b);
                done += block;
            }
            u64::from(vaddvq_u32(total))
        }
    };
}

pairwise!(native_pairwise, diffs, 32);
pairwise!(strided_pairwise, diffs_strided, 64);

#[cfg(test)]
mod tests {
    use super::*;

    fn oracle(prev: &[u8], current: &[u8]) -> u64 {
        tail(prev, current)
    }

    fn rows(len: usize, seed: u32) -> (Vec<u8>, Vec<u8>) {
        let f = |k: u32| {
            (0..len)
                .map(|i| ((i as u32).wrapping_mul(k).wrapping_add(seed) >> 3) as u8)
                .collect::<Vec<u8>>()
        };
        (f(2_654_435_761), f(40_503))
    }

    fn check_native() -> Result<(), String> {
        // Lengths around the 16- and 32-byte steps and past several 16-bit blocks.
        for len in (0..140).chain([4095, 4096, 4097, 8192 + 31, 8192 + 47, 20_000]) {
            let (p, c) = rows(len, len as u32);
            let extremes = (vec![0u8; len], vec![255u8; len]);
            for (p, c) in [(&p, &c), (&extremes.0, &extremes.1), (&c, &p)] {
                let (want, got) = (oracle(p, c), sum_abs_diff_native_row(p, c));
                if got != want {
                    return Err(format!("len {len}: {got} against {want}"));
                }
                let (p2, c2): (Vec<u8>, Vec<u8>) = p
                    .iter()
                    .zip(c)
                    .flat_map(|(a, b)| [(*a, *b), (0, 255)])
                    .unzip();
                let got = sum_abs_diff_luma_strided2_row(len, &p2, &c2);
                if got != want {
                    return Err(format!("strided len {len}: {got} against {want}"));
                }
            }
        }
        Ok(())
    }

    /// The kernel (the same on every core class) against the scalar sum,
    /// recorded as NEON64 conformance evidence for the inventory (as the
    /// in-order cell in the in-order lanes of scripts/ci-accel.sh).
    #[test]
    fn native_sums_match_the_scalar_oracle() {
        crate::accel::conform(
            "eidos.frame.luma_difference_rows",
            daedalus_accel::Backend::Neon64,
            || check_native().unwrap(),
        );
    }

    #[test]
    fn strided_sums_match_the_scalar_oracle() {
        for width in (0..140).chain([2049, 4097, 10_000]) {
            let (p, c) = rows(width * 2, width as u32);
            let want: u64 = (0..width)
                .map(|x| u64::from(c[x * 2].abs_diff(p[x * 2])))
                .sum();
            assert_eq!(sum_abs_diff_luma_strided2_row(width, &p, &c), want);
            // All-differing bytes at the 16-bit block bound.
            let (z, f) = (vec![0u8; width * 2], vec![255u8; width * 2]);
            assert_eq!(
                sum_abs_diff_luma_strided2_row(width, &z, &f),
                width as u64 * 255
            );
        }
    }
}
