#![allow(unsafe_code)]
//! Descriptor distances on NEON: `vcnt` byte popcounts for Hamming, two
//! 4-lane partials for L2 (separate multiplies and adds).

use core::arch::aarch64::{
    uint8x16_t, vaddlvq_u8, vaddq_f32, vaddq_u8, vaddvq_u16, vcltq_u32, vcntq_u8, vdupq_n_f32,
    vdupq_n_u8, vdupq_n_u32, veorq_u8, vld1q_f32, vld1q_u8, vmaxvq_u32, vmulq_f32, vpaddlq_u8,
    vpaddlq_u16, vpaddq_u8, vst1q_f32, vst1q_u32, vsubq_f32,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use super::combine8;

pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::hamming_to_all(
            query,
            train,
            out,
            eidos_frame::arm_core::in_order_dotprod(),
        );
    }
    hamming_default(query, train, out)
}

/// The default NEON Hamming kernel, without the in-order choice (the tests
/// call it directly).
fn hamming_default(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    if !query.len().is_multiple_of(2) {
        return 0;
    }
    if query.len() == 4 {
        // SAFETY: NEON is part of the AArch64 baseline.
        return unsafe { hamming4_neon(query, train, out) };
    }
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { hamming_neon(query, train, out) };
    out.len()
}

/// 32-byte descriptors (ORB), four train rows a step: each row's 32 byte
/// popcounts (`vcnt`, two vectors added: at most 16 a byte) are folded by
/// pairwise adds across the four rows (at most 64 a byte), then widened
/// twice to one `u32` lane per row. Returns the rows it counted (a multiple
/// of four).
#[target_feature(enable = "neon")]
unsafe fn hamming4_neon(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    let load = |words: &[u64]| -> uint8x16_t {
        debug_assert!(words.len() >= 2);
        // SAFETY: two words are 16 bytes, and AArch64 is little-endian, so
        // the bytes are each word's in order.
        unsafe { vld1q_u8(words.as_ptr() as *const u8) }
    };
    let (q0, q1) = (load(&query[..2]), load(&query[2..4]));
    let rows = out.len() / 4 * 4;
    let count = |row: usize| {
        let t = &train[row * 4..row * 4 + 4];
        vaddq_u8(
            vcntq_u8(veorq_u8(q0, load(&t[..2]))),
            vcntq_u8(veorq_u8(q1, load(&t[2..]))),
        )
    };
    for (block, distances) in out[..rows].chunks_exact_mut(4).enumerate() {
        let row = block * 4;
        let pairs = vpaddq_u8(
            vpaddq_u8(count(row), count(row + 1)),
            vpaddq_u8(count(row + 2), count(row + 3)),
        );
        let sums = vpaddlq_u16(vpaddlq_u8(pairs));
        // SAFETY: `distances` holds 4 `u32`.
        unsafe { vst1q_u32(distances.as_mut_ptr(), sums) };
    }
    rows
}

/// 16 bytes of `words` (two words) as a byte vector.
#[target_feature(enable = "neon")]
fn bytes16(words: &[u64]) -> core::arch::aarch64::uint8x16_t {
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&words[0].to_le_bytes());
    bytes[8..].copy_from_slice(&words[1].to_le_bytes());
    // SAFETY: `bytes` holds 16 bytes.
    unsafe { vld1q_u8(bytes.as_ptr()) }
}

#[target_feature(enable = "neon")]
unsafe fn hamming_neon(query: &[u64], train: &[u64], out: &mut [u32]) {
    let words = query.len();
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * words..(row + 1) * words];
        let mut sum = 0u32;
        // At most 8 pairs of words per byte accumulator (8 * 2 * 8 bits < 256).
        for (qc, tc) in query.chunks(16).zip(t.chunks(16)) {
            let mut counts = vdupq_n_u8(0);
            for (q2, t2) in qc.chunks_exact(2).zip(tc.chunks_exact(2)) {
                counts = vaddq_u8(counts, vcntq_u8(veorq_u8(bytes16(q2), bytes16(t2))));
            }
            sum += u32::from(vaddvq_u16(vpaddlq_u8(counts)));
        }
        *distance = sum;
    }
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
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * dims..(row + 1) * dims];
        let (mut lo, mut hi) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let mut i = 0;
        while i < dims {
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
            i += 8;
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
pub(crate) fn top2_words4(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::top2_words4(query, train);
    }
    top2_words4_default(query, train)
}

/// The default (out-of-order core) kernel of [`top2_words4`].
pub(crate) fn top2_words4_default(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { top2_words4_neon(query, train) }
}

#[target_feature(enable = "neon")]
unsafe fn top2_words4_neon(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    const NONE: (u32, u32) = (u32::MAX, u32::MAX);
    let load = |words: &[u64]| -> uint8x16_t {
        debug_assert!(words.len() >= 2);
        // SAFETY: two words are 16 bytes, and AArch64 is little-endian, so
        // the bytes are each word's in order.
        unsafe { vld1q_u8(words.as_ptr() as *const u8) }
    };
    let (q0, q1) = (load(&query[..2]), load(&query[2..4]));
    // Each byte of the sum is at most 16.
    let counts = |t: &[u64]| {
        vaddq_u8(
            vcntq_u8(veorq_u8(q0, load(&t[..2]))),
            vcntq_u8(veorq_u8(q1, load(&t[2..4]))),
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
    // Four rows a step: their counts summed pairwise into one lane each (at
    // most 64 per byte after two byte-pair sums, then widened), compared
    // with the second nearest at once; only a step with a row below it
    // updates the two, row by row in order as the one-row loop would.
    let mut blocks = train.chunks_exact(16);
    let mut row = 0;
    for block in &mut blocks {
        let pairs = vpaddq_u8(
            vpaddq_u8(counts(&block[..4]), counts(&block[4..8])),
            vpaddq_u8(counts(&block[8..12]), counts(&block[12..])),
        );
        let sums = vpaddlq_u16(vpaddlq_u8(pairs));
        if vmaxvq_u32(vcltq_u32(sums, vdupq_n_u32(top[1].0))) != 0 {
            let mut lanes = [0u32; 4];
            // SAFETY: `lanes` holds four `u32`.
            unsafe { vst1q_u32(lanes.as_mut_ptr(), sums) };
            for (k, &d) in lanes.iter().enumerate() {
                keep(&mut top, d, row + k);
            }
        }
        row += 4;
    }
    for t in blocks.remainder().chunks_exact(4) {
        keep(&mut top, u32::from(vaddlvq_u8(counts(t))), row);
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

    /// The default kernels (`hamming4_neon` for 32-byte rows, `hamming_neon`
    /// otherwise) against the scalar count, on every row count and tail.
    #[test]
    fn hamming_default_matches_scalar() {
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
                        let done = hamming_default(&q, &t, &mut out);
                        assert!(done <= rows && (w == 4 || done == rows));
                        assert_eq!(out[..done], expect[..done], "w {w} rows {rows}");
                    }
                }
            },
        );
    }
}
