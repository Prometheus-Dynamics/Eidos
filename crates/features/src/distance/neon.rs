#![allow(unsafe_code)]
//! Descriptor distances on NEON: `vcnt` byte popcounts for Hamming, two
//! 4-lane partials for L2 (separate multiplies and adds).
//!
//! The Hamming kernels serve every core class. They take eight rows a step
//! (32-byte rows) so the across-lane reductions and the top-two branch are
//! paid once per eight rows, load straight from the word slices, and keep
//! two short byte-accumulator chains for longer rows. They began as the
//! in-order (Cortex-A53/A55) variants and replaced the four-row defaults
//! when llvm-mca (2026-11-11, cycles per 16 loaded bytes) found them as
//! fast or faster on every class: 32-byte rows A55 9.25 -> 6.69, A53 9.75
//! -> 6.06, A76 2.26 either way; top two A55 8.75 -> 7.25, A53 10.0 -> 7.0,
//! A76 2.02 -> 1.95; other widths A55 7.0 -> 5.25, A53 13.0 -> 6.75, A76
//! 2.52 -> 1.77. A `udot` widening of the long-row kernel modelled the same
//! as `uadalp` and was removed (docs/accel/core-classes.md).

use core::arch::aarch64::{
    uint8x16_t, uint32x4_t, vaddlvq_u8, vaddq_f32, vaddq_u8, vaddvq_u32, vcntq_u8, vdupq_n_f32,
    vdupq_n_u8, vdupq_n_u32, veorq_u8, vld1q_f32, vld1q_u8, vminq_u32, vminvq_u32, vmulq_f32,
    vpadalq_u16, vpaddlq_u8, vpaddlq_u16, vpaddq_u8, vst1q_f32, vst1q_u32, vsubq_f32,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use super::combine8;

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

/// Four rows' counts folded to one `u32` lane per row: pairwise byte adds
/// across the four rows (at most 64 a byte), then widened twice.
#[target_feature(enable = "neon")]
#[inline]
fn fold4(c: [uint8x16_t; 4]) -> uint32x4_t {
    let pairs = vpaddq_u8(vpaddq_u8(c[0], c[1]), vpaddq_u8(c[2], c[3]));
    vpaddlq_u16(vpaddlq_u8(pairs))
}

pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    if !query.len().is_multiple_of(2) {
        return 0;
    }
    if query.len() == 4 {
        // SAFETY: NEON is part of the AArch64 baseline.
        return unsafe { hamming4(query, train, out) };
    }
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { hamming(query, train, out) };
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
#[target_feature(enable = "neon")]
unsafe fn hamming(query: &[u64], train: &[u64], out: &mut [u32]) {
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
            total = widen(total, vaddq_u8(a, b));
            v += n;
        }
        *distance = vaddvq_u32(total);
    }
}

#[target_feature(enable = "neon")]
#[inline]
fn widen(total: uint32x4_t, bytes: uint8x16_t) -> uint32x4_t {
    vpadalq_u16(total, vpaddlq_u8(bytes))
}

pub(crate) fn l2_to_all(query: &[f32], train: &[f32], out: &mut [f32]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { l2_neon(query, train, out) };
    out.len()
}

#[target_feature(enable = "neon")]
unsafe fn l2_neon(query: &[f32], train: &[f32], out: &mut [f32]) {
    let dims = query.len();
    let padded = |v: &[f32], i: usize| -> [f32; 8] {
        core::array::from_fn(|j| v.get(i + j).copied().unwrap_or(0.0))
    };
    let qp = query.as_ptr();
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * dims..(row + 1) * dims];
        let tp = t.as_ptr();
        let (mut lo, mut hi) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let mut i = 0;
        while i + 8 <= dims {
            // SAFETY: `i + 8 <= dims`, inside both `query` and `t`.
            let (q0, q1, t0, t1) = unsafe {
                (
                    vld1q_f32(qp.add(i)),
                    vld1q_f32(qp.add(i + 4)),
                    vld1q_f32(tp.add(i)),
                    vld1q_f32(tp.add(i + 4)),
                )
            };
            let (d0, d1) = (vsubq_f32(q0, t0), vsubq_f32(q1, t1));
            lo = vaddq_f32(lo, vmulq_f32(d0, d0));
            hi = vaddq_f32(hi, vmulq_f32(d1, d1));
            i += 8;
        }
        if i < dims {
            let (q8, t8) = (padded(query, i), padded(t, i));
            // SAFETY: the arrays hold 8 floats.
            let (q0, q1, t0, t1) = unsafe {
                (
                    vld1q_f32(q8.as_ptr()),
                    vld1q_f32(q8.as_ptr().add(4)),
                    vld1q_f32(t8.as_ptr()),
                    vld1q_f32(t8.as_ptr().add(4)),
                )
            };
            let (d0, d1) = (vsubq_f32(q0, t0), vsubq_f32(q1, t1));
            lo = vaddq_f32(lo, vmulq_f32(d0, d0));
            hi = vaddq_f32(hi, vmulq_f32(d1, d1));
        }
        let mut s = [0.0f32; 8];
        // SAFETY: `s` holds 8 floats.
        unsafe {
            vst1q_f32(s.as_mut_ptr(), lo);
            vst1q_f32(s.as_mut_ptr().add(4), hi);
        }
        *distance = combine8(s).sqrt();
    }
}

/// The two nearest four-word rows of `train` to a four-word `query`, as
/// `(distance, row)` pairs, nearest first, ties in row order: the same pairs
/// as counting every distance and scanning them (see `x86::top2_words4`).
/// Eight rows a step: their counts folded to two four-lane vectors, compared
/// with the second nearest via `vminq`/`vminvq`, one branch a step.
pub(crate) fn top2_words4(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { top2_words4_neon(query, train) }
}

/// The single nearest four-word row of `train` to a four-word `query`, as
/// `(distance, row)`, ties in row order.
pub(crate) fn top1_words4(query: &[u64], train: &[u64]) -> (u32, u32) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { top1_words4_neon(query, train) }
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
        if vminvq_u32(vminq_u32(lo, hi)) < top[1].0 {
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

#[target_feature(enable = "neon")]
unsafe fn top1_words4_neon(query: &[u64], train: &[u64]) -> (u32, u32) {
    assert!(query.len() >= 4);
    // SAFETY: four words are 32 bytes; AArch64 is little-endian.
    let (q0, q1) = unsafe {
        (
            vld1q_u8(query.as_ptr() as *const u8),
            vld1q_u8(query.as_ptr().add(2) as *const u8),
        )
    };
    let mut best = (u32::MAX, u32::MAX);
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
        if vminvq_u32(vminq_u32(lo, hi)) < best.0 {
            let mut lanes = [0u32; 8];
            // SAFETY: `lanes` holds eight `u32`.
            unsafe {
                vst1q_u32(lanes.as_mut_ptr(), lo);
                vst1q_u32(lanes.as_mut_ptr().add(4), hi);
            }
            for (k, &d) in lanes.iter().enumerate() {
                if d < best.0 {
                    best = (d, (row + k) as u32);
                }
            }
        }
        row += 8;
    }
    let mut rest = blocks.remainder().chunks_exact(4);
    for t in &mut rest {
        let c = row_counts(q0, q1, t.as_ptr() as *const u8);
        let d = u32::from(vaddlvq_u8(c));
        if d < best.0 {
            best = (d, row as u32);
        }
        row += 1;
    }
    best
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

    /// The kernels (`hamming4` for 32-byte rows, `hamming` otherwise; the
    /// same on every core class) against the scalar count, on every row count
    /// and tail. In the in-order lanes of scripts/ci-accel.sh this is the
    /// `neon64[inorder]` evidence.
    #[test]
    fn hamming_matches_scalar() {
        crate::accel::conform(
            "eidos.features.match",
            daedalus_accel::Backend::Neon64,
            || {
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
                        let done = hamming_to_all(&q, &t, &mut out);
                        assert!(done <= rows && (w == 4 || done == rows));
                        assert_eq!(out[..done], expect[..done], "w {w} rows {rows}");
                    }
                }
            },
        );
    }

    /// The top two against counting every distance and scanning in row order.
    #[test]
    fn top2_matches_a_full_scan() {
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
                let mut top = [(u32::MAX, u32::MAX); 2];
                for r in 0..rows {
                    let d = hamming_scalar(&q, &t[r * 4..r * 4 + 4]);
                    if d < top[1].0 {
                        if d < top[0].0 {
                            top = [(d, r as u32), top[0]];
                        } else {
                            top[1] = (d, r as u32);
                        }
                    }
                }
                assert_eq!(top2_words4(&q, &t), top, "rows {rows} seed {seed}");
            }
        }
    }
}
