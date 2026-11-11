#![allow(unsafe_code)]
//! Descriptor distances on NEON for the in-order Cortex-A53 and A55 (written
//! from their pipeline rules, not yet run on a board; see the CHANGELOG).
//!
//! The default kernels in `neon.rs` were tuned on the out-of-order A76. An
//! in-order core stalls on a long-latency across-lane reduction (`addv`,
//! `maxv`) and on a branch that waits for one, and it cannot hoist the next
//! step's loads over it. These variants take bigger steps so the reductions
//! and the branch are paid once per eight rows instead of once per four, load
//! straight from the word slices (no byte-array round trip), and keep the
//! reductions out of the row loop. The counts are the default kernels' bit
//! for bit.

use core::arch::aarch64::{
    uint8x16_t, uint32x4_t, vaddlvq_u8, vaddq_u8, vaddvq_u32, vcltq_u32, vcntq_u8, vdotq_u32,
    vdupq_n_u8, vdupq_n_u32, veorq_u8, vld1q_u8, vmaxvq_u32, vorrq_u32, vpadalq_u16, vpaddlq_u8,
    vpaddlq_u16, vpaddq_u8, vst1q_u32,
};

/// The byte popcounts of a row's two vectors against the query's, summed: at
/// most 16 a byte.
#[target_feature(enable = "neon")]
#[inline]
fn row_counts(q0: uint8x16_t, q1: uint8x16_t, t: *const u8) -> uint8x16_t {
    // SAFETY: the callers pass 32 readable bytes.
    unsafe {
        vaddq_u8(
            vcntq_u8(veorq_u8(q0, vld1q_u8(t))),
            vcntq_u8(veorq_u8(q1, vld1q_u8(t.add(16)))),
        )
    }
}

/// Four rows' counts folded to one `u32` lane per row (see
/// `neon::hamming4_neon`).
#[target_feature(enable = "neon")]
#[inline]
fn fold4(c: [uint8x16_t; 4]) -> uint32x4_t {
    let pairs = vpaddq_u8(vpaddq_u8(c[0], c[1]), vpaddq_u8(c[2], c[3]));
    vpaddlq_u16(vpaddlq_u8(pairs))
}

pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32], dot: bool) -> usize {
    if !query.len().is_multiple_of(2) {
        return 0;
    }
    if query.len() == 4 {
        // SAFETY: NEON is part of the AArch64 baseline.
        return unsafe { hamming4(query, train, out) };
    }
    if dot {
        // SAFETY: the caller checked `dotprod`.
        unsafe { hamming_dot(query, train, out) };
    } else {
        // SAFETY: NEON is part of the AArch64 baseline.
        unsafe { hamming(query, train, out) };
    }
    out.len()
}

/// 32-byte descriptors, eight train rows a step: all sixteen loads issued
/// ahead of the arithmetic, two independent four-row folds. Returns the rows
/// it counted (a multiple of four).
#[target_feature(enable = "neon")]
unsafe fn hamming4(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    assert!(query.len() == 4 && train.len() >= out.len() * 4);
    // SAFETY: four words are 32 bytes; AArch64 is little-endian.
    let (q0, q1) = unsafe {
        (
            vld1q_u8(query.as_ptr() as *const u8),
            vld1q_u8(query.as_ptr().add(2) as *const u8),
        )
    };
    let rows = out.len() / 4 * 4;
    let mut row = 0;
    while row + 8 <= rows {
        let t = train[row * 4..].as_ptr() as *const u8;
        // SAFETY: eight rows are 256 bytes inside `train` (asserted above);
        // `out[row..row + 8]` holds eight `u32`.
        unsafe {
            let lo = fold4([0, 1, 2, 3].map(|i| row_counts(q0, q1, t.add(i * 32))));
            let hi = fold4([4, 5, 6, 7].map(|i| row_counts(q0, q1, t.add(i * 32))));
            vst1q_u32(out.as_mut_ptr().add(row), lo);
            vst1q_u32(out.as_mut_ptr().add(row + 4), hi);
        }
        row += 8;
    }
    if row + 4 <= rows {
        let t = train[row * 4..].as_ptr() as *const u8;
        // SAFETY: as above, for four rows.
        unsafe {
            let sums = fold4([0, 1, 2, 3].map(|i| row_counts(q0, q1, t.add(i * 32))));
            vst1q_u32(out.as_mut_ptr().add(row), sums);
        }
        row += 4;
    }
    row
}

/// Vectors a byte accumulator may take before it is widened: two
/// accumulators of 15 popcount bytes (at most 8 each) sum to at most 240.
const BLOCK: usize = 30;

/// Any even word count, a row at a time: the row's vectors go to two byte
/// accumulators (a short dependency chain each), widened and added into a
/// `u32` lane vector every [`BLOCK`] vectors, and the lanes reduced once per
/// row.
macro_rules! general {
    ($name:ident, $features:literal, $widen:expr) => {
        #[target_feature(enable = $features)]
        unsafe fn $name(query: &[u64], train: &[u64], out: &mut [u32]) {
            let words = query.len();
            let vectors = words / 2;
            for (row, distance) in out.iter_mut().enumerate() {
                let t = &train[row * words..(row + 1) * words];
                let (qp, tp) = (query.as_ptr() as *const u8, t.as_ptr() as *const u8);
                let mut total = vdupq_n_u32(0);
                let mut v = 0;
                while v < vectors {
                    let n = (vectors - v).min(BLOCK);
                    let (mut a, mut b) = (vdupq_n_u8(0), vdupq_n_u8(0));
                    let mut k = 0;
                    while k + 2 <= n {
                        // SAFETY: vector `v + k + 1` is inside both slices.
                        unsafe {
                            let at = (v + k) * 16;
                            a = vaddq_u8(
                                a,
                                vcntq_u8(veorq_u8(vld1q_u8(qp.add(at)), vld1q_u8(tp.add(at)))),
                            );
                            let at = at + 16;
                            b = vaddq_u8(
                                b,
                                vcntq_u8(veorq_u8(vld1q_u8(qp.add(at)), vld1q_u8(tp.add(at)))),
                            );
                        }
                        k += 2;
                    }
                    if k < n {
                        // SAFETY: vector `v + k` is inside both slices.
                        unsafe {
                            let at = (v + k) * 16;
                            a = vaddq_u8(
                                a,
                                vcntq_u8(veorq_u8(vld1q_u8(qp.add(at)), vld1q_u8(tp.add(at)))),
                            );
                        }
                    }
                    total = $widen(total, vaddq_u8(a, b));
                    v += n;
                }
                *distance = vaddvq_u32(total);
            }
        }
    };
}

general!(hamming, "neon", widen);
general!(hamming_dot, "neon,dotprod", widen_dot);

#[target_feature(enable = "neon")]
#[inline]
fn widen(total: uint32x4_t, bytes: uint8x16_t) -> uint32x4_t {
    vpadalq_u16(total, vpaddlq_u8(bytes))
}

#[target_feature(enable = "neon,dotprod")]
#[inline]
fn widen_dot(total: uint32x4_t, bytes: uint8x16_t) -> uint32x4_t {
    vdotq_u32(total, bytes, vdupq_n_u8(1))
}

/// The two nearest four-word rows of `train` to a four-word `query` (see
/// `neon::top2_words4`), eight rows a step: their counts folded to two
/// four-lane vectors, compared with the second nearest at once, and a single
/// across-lane `maxv` and branch for the step.
pub(crate) fn top2_words4(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { top2_words4_neon(query, train) }
}

#[target_feature(enable = "neon")]
unsafe fn top2_words4_neon(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    const NONE: (u32, u32) = (u32::MAX, u32::MAX);
    assert!(query.len() >= 4);
    // SAFETY: four words are 32 bytes; AArch64 is little-endian.
    let (q0, q1) = unsafe {
        (
            vld1q_u8(query.as_ptr() as *const u8),
            vld1q_u8(query.as_ptr().add(2) as *const u8),
        )
    };
    let mut top = [NONE, NONE];
    let keep = |top: &mut [(u32, u32); 2], d: u32, row: usize| {
        if d < top[1].0 {
            if d < top[0].0 {
                top[1] = top[0];
                top[0] = (d, row as u32);
            } else {
                top[1] = (d, row as u32);
            }
        }
    };
    let mut blocks = train.chunks_exact(32);
    let mut row = 0;
    for block in &mut blocks {
        let t = block.as_ptr() as *const u8;
        // SAFETY: the block holds eight four-word rows (256 bytes).
        let (lo, hi) = unsafe {
            (
                fold4([0, 1, 2, 3].map(|i| row_counts(q0, q1, t.add(i * 32)))),
                fold4([4, 5, 6, 7].map(|i| row_counts(q0, q1, t.add(i * 32)))),
            )
        };
        let limit = vdupq_n_u32(top[1].0);
        let below = vorrq_u32(vcltq_u32(lo, limit), vcltq_u32(hi, limit));
        if vmaxvq_u32(below) != 0 {
            let mut lanes = [0u32; 8];
            // SAFETY: `lanes` holds eight `u32`.
            unsafe {
                vst1q_u32(lanes.as_mut_ptr(), lo);
                vst1q_u32(lanes.as_mut_ptr().add(4), hi);
            }
            for (k, &d) in lanes.iter().enumerate() {
                keep(&mut top, d, row + k);
            }
        }
        row += 8;
    }
    let mut rest = blocks.remainder().chunks_exact(4);
    for t in &mut rest {
        let c = row_counts(q0, q1, t.as_ptr() as *const u8);
        keep(&mut top, u32::from(vaddlvq_u8(c)), row);
        row += 1;
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distance::hamming_scalar;

    fn words(n: usize, seed: u64) -> Vec<u64> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            })
            .collect()
    }

    #[test]
    fn hamming_matches_scalar() {
        for dot in [false, true] {
            crate::accel::conform_in_order("eidos.features.match", dot, || {
                if dot && !frame_dotprod() {
                    return;
                }
                for &w in &[2usize, 4, 6, 8, 32, 62, 64, 66, 130] {
                    for &rows in &[1usize, 3, 4, 5, 8, 9, 13, 31] {
                        let q = words(w, 11 + w as u64);
                        let mut t = words(w * rows, 77 + rows as u64);
                        // Identical and complementary rows hit the byte-sum extremes.
                        t[..w].copy_from_slice(&q);
                        if rows > 1 {
                            for (d, s) in t[w..2 * w].iter_mut().zip(&q) {
                                *d = !*s;
                            }
                        }
                        let expect: Vec<u32> = (0..rows)
                            .map(|r| hamming_scalar(&q, &t[r * w..(r + 1) * w]))
                            .collect();
                        let mut out = vec![u32::MAX; rows];
                        let done = hamming_to_all(&q, &t, &mut out, dot);
                        assert!(done <= rows && (w == 4 || done == rows));
                        assert_eq!(out[..done], expect[..done], "w {w} rows {rows} dot {dot}");
                        // The dispatcher picks the in-order kernel under the forced class.
                        let mut routed = vec![u32::MAX; rows];
                        let done = crate::distance::neon::hamming_to_all(&q, &t, &mut routed);
                        assert_eq!(routed[..done], expect[..done], "routed w {w} rows {rows}");
                    }
                }
            });
        }
    }

    fn frame_dotprod() -> bool {
        eidos_frame::arm_core::dotprod()
    }

    #[test]
    fn top2_matches_the_default_kernel() {
        for rows in [1usize, 2, 7, 8, 9, 15, 16, 17, 100, 257] {
            for seed in 1..6u64 {
                let q = words(4, seed);
                let mut t = words(4 * rows, seed * 31 + rows as u64);
                if rows > 3 {
                    // Ties: the same row twice, one and two bits off.
                    t.copy_within(0..4, 12);
                    t[0] ^= 1;
                    t[13] ^= 2;
                }
                assert_eq!(
                    top2_words4(&q, &t),
                    crate::distance::neon::top2_words4_default(&q, &t),
                    "rows {rows} seed {seed}"
                );
            }
        }
    }
}
