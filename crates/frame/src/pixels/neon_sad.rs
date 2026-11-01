#![allow(unsafe_code)]
//! Row sums of absolute differences on NEON for the in-order Cortex-A53 and
//! A55 (written from their pipeline rules, not yet run on a board).
//!
//! The default kernels (`neon_impl/overlay_median.rs`) reduce every 16 bytes
//! with `uaddlv` and add the result to a scalar: four instructions per 16
//! bytes, one of them a long-latency across-lane reduction the next step
//! cannot overlap on an in-order core. These keep the sums in vector
//! accumulators and reduce once per row: `uabd` + `uadalp` into 16-bit lanes
//! (A53 and A55), or `uabd` + `udot` against ones into 32-bit lanes (A55),
//! two instructions per 16 bytes. The sums are exact integers, so the results
//! are the default kernels' bit for bit.

use core::arch::aarch64::{
    uint8x16_t, uint16x8_t, uint32x4_t, vabdq_u8, vaddq_u32, vaddvq_u32, vdotq_u32, vdupq_n_u8,
    vdupq_n_u16, vdupq_n_u32, vld1q_u8, vpadalq_u8, vpadalq_u16, vuzp1q_u8,
};

/// Steps a pair of 16-bit accumulators takes before they are widened: each
/// step adds at most 2 * 255 to a lane.
const U16_STEPS: usize = 128;

/// Steps a 32-bit accumulator takes before it is folded into the total: each
/// step adds at most 4 * 255 to a lane.
const U32_STEPS: usize = 1 << 21;

/// `sum |current - prev|` over the shorter of the two rows.
pub(super) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8], dot: bool) -> u64 {
    let len = prev.len().min(current.len());
    let steps = len / 32;
    // SAFETY: NEON is part of the AArch64 baseline, and `dot` says dotprod
    // was detected; `steps * 32` bytes of both rows are in bounds.
    let head = unsafe {
        if dot {
            native_dot(prev, current, steps)
        } else {
            native_pairwise(prev, current, steps)
        }
    };
    head + tail(&prev[steps * 32..len], &current[steps * 32..len])
}

/// The sum over the even bytes of rows of `2 * width` bytes (the luma of a
/// two-byte pixel).
pub(super) fn sum_abs_diff_luma_strided2_row(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dot: bool,
) -> u64 {
    let len = width.min(prev.len() / 2).min(current.len() / 2);
    let steps = len / 32;
    // SAFETY: as above; a step reads 64 bytes of each row.
    let head = unsafe {
        if dot {
            strided_dot(prev, current, steps)
        } else {
            strided_pairwise(prev, current, steps)
        }
    };
    let tail = (steps * 32..len)
        .map(|x| u64::from(current[x * 2].abs_diff(prev[x * 2])))
        .sum::<u64>();
    head + tail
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

macro_rules! dotted {
    ($name:ident, $diffs:ident, $stride:expr) => {
        /// `uabd` + `udot` against ones into two 32-bit accumulators, folded
        /// into 64 bits every [`U32_STEPS`] steps.
        #[target_feature(enable = "neon,dotprod")]
        unsafe fn $name(prev: &[u8], current: &[u8], steps: usize) -> u64 {
            let ones = vdupq_n_u8(1);
            let (mut total, mut done) = (0u64, 0);
            while done < steps {
                let block = (steps - done).min(U32_STEPS);
                let (mut a, mut b): (uint32x4_t, uint32x4_t) = (vdupq_n_u32(0), vdupq_n_u32(0));
                for step in done..done + block {
                    // SAFETY: step `step` is inside both rows.
                    let [d0, d1] = unsafe {
                        $diffs(
                            prev.as_ptr().add(step * $stride),
                            current.as_ptr().add(step * $stride),
                        )
                    };
                    a = vdotq_u32(a, d0, ones);
                    b = vdotq_u32(b, d1, ones);
                }
                total += u64::from(vaddvq_u32(vaddq_u32(a, b)));
                done += block;
            }
            total
        }
    };
}

pairwise!(native_pairwise, diffs, 32);
dotted!(native_dot, diffs, 32);
pairwise!(strided_pairwise, diffs_strided, 64);
dotted!(strided_dot, diffs_strided, 64);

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

    fn check_native(dot: bool) -> Result<(), String> {
        // Lengths around the 32-byte step and past several 16-bit blocks.
        for len in (0..140).chain([4095, 4096, 4097, 8192 + 31, 20_000]) {
            let (p, c) = rows(len, len as u32);
            let extremes = (vec![0u8; len], vec![255u8; len]);
            for (p, c) in [(&p, &c), (&extremes.0, &extremes.1), (&c, &p)] {
                let (want, got) = (oracle(p, c), sum_abs_diff_native_row(p, c, dot));
                if got != want {
                    return Err(format!("len {len} dot {dot}: {got} against {want}"));
                }
                let strided = |p: &[u8], c: &[u8]| {
                    let (p2, c2): (Vec<u8>, Vec<u8>) = p
                        .iter()
                        .zip(c)
                        .flat_map(|(a, b)| [(*a, *b), (0, 255)])
                        .unzip();
                    (sum_abs_diff_luma_strided2_row(len, &p2, &c2, dot), want)
                };
                let (got, want) = strided(p, c);
                if got != want {
                    return Err(format!("strided len {len} dot {dot}: {got} against {want}"));
                }
            }
        }
        Ok(())
    }

    /// The `a53` (16-bit pairwise) and `a55` (`udot`) variants against the
    /// scalar sum, recorded as conformance evidence for the inventory.
    #[test]
    fn native_sums_match_the_scalar_oracle() {
        use daedalus_accel::{Backend, Evidence, Ext, conform_with};
        let a53 = Evidence::new("eidos.frame.luma_difference_rows", Backend::Neon64).variant("a53");
        if !conform_with(a53, || check_native(false)) {
            check_native(false).unwrap();
        }
        let a55 = Evidence::new("eidos.frame.luma_difference_rows", Backend::Neon64)
            .variant("a55")
            .extensions(&[Ext::Dotprod]);
        if !conform_with(a55, || check_native(true)) {
            // No dotprod in this process: the variant is not run.
            assert!(!eidos_core_dot());
        }
    }

    #[test]
    fn strided_sums_match_the_scalar_oracle() {
        let dotprod = eidos_core_dot();
        for width in (0..140).chain([2049, 4097, 10_000]) {
            let (p, c) = rows(width * 2, width as u32);
            let want: u64 = (0..width)
                .map(|x| u64::from(c[x * 2].abs_diff(p[x * 2])))
                .sum();
            assert_eq!(sum_abs_diff_luma_strided2_row(width, &p, &c, false), want);
            if dotprod {
                assert_eq!(sum_abs_diff_luma_strided2_row(width, &p, &c, true), want);
            }
            // All-differing bytes at the 16-bit block bound.
            let (z, f) = (vec![0u8; width * 2], vec![255u8; width * 2]);
            let max: u64 = width as u64 * 255;
            assert_eq!(sum_abs_diff_luma_strided2_row(width, &z, &f, false), max);
            if dotprod {
                assert_eq!(sum_abs_diff_luma_strided2_row(width, &z, &f, true), max);
            }
        }
    }

    fn eidos_core_dot() -> bool {
        crate::arm_core::dotprod()
    }
}
