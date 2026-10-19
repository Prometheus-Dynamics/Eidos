#![allow(unsafe_code)]
//! Descriptor distances on NEON: `vcnt` byte popcounts for Hamming, two
//! 4-lane partials for L2 (separate multiplies and adds).

use core::arch::aarch64::{
    vaddq_f32, vaddq_u8, vaddvq_u16, vcntq_u8, vdupq_n_f32, vdupq_n_u8, veorq_u8, vld1q_f32,
    vld1q_u8, vmulq_f32, vpaddlq_u8, vst1q_f32, vsubq_f32,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use super::combine8;

pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    if !query.len().is_multiple_of(2) {
        return 0;
    }
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { hamming_neon(query, train, out) };
    out.len()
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
