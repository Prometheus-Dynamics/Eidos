#![allow(unsafe_code)]
//! Descriptor distances on x86: the POPCNT instruction for Hamming, SSE2
//! (two 4-lane partials) for L2.
//!
//! Eidos's backend labels have no POPCNT tier; the Hamming kernel reports
//! `X86Sse41`, the generation POPCNT ships with, and runs only where the
//! CPU has both.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    _mm_add_ps, _mm_loadu_ps, _mm_mul_ps, _mm_setzero_ps, _mm_storeu_ps, _mm_sub_ps, _popcnt32,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    _mm_add_ps, _mm_loadu_ps, _mm_mul_ps, _mm_setzero_ps, _mm_storeu_ps, _mm_sub_ps, _popcnt64,
};

use super::combine8;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn hamming_to_all(
    query: &[u64],
    train: &[u64],
    out: &mut [u32],
) -> (usize, CvBackendKind) {
    if !(eidos_core::x86_feature_detected!("popcnt")
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse41))
    {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: POPCNT is available (checked above).
    unsafe { hamming_popcnt(query, train, out) };
    (out.len(), CvBackendKind::X86Sse41)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "popcnt")]
fn count(word: u64) -> u32 {
    _popcnt64(word as i64) as u32
}

#[cfg(target_arch = "x86")]
#[target_feature(enable = "popcnt")]
fn count(word: u64) -> u32 {
    (_popcnt32(word as u32 as i32) + _popcnt32((word >> 32) as u32 as i32)) as u32
}

#[target_feature(enable = "popcnt")]
unsafe fn hamming_popcnt(query: &[u64], train: &[u64], out: &mut [u32]) {
    let words = query.len();
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * words..(row + 1) * words];
        let mut sum = 0;
        for (q, t) in query.iter().zip(t) {
            sum += count(q ^ t);
        }
        *distance = sum;
    }
}

pub(crate) fn l2_to_all(query: &[f32], train: &[f32], out: &mut [f32]) -> (usize, CvBackendKind) {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: SSE2 is available (checked above).
    unsafe { l2_sse2(query, train, out) };
    (out.len(), CvBackendKind::X86Sse2)
}

#[target_feature(enable = "sse2")]
unsafe fn l2_sse2(query: &[f32], train: &[f32], out: &mut [f32]) {
    let dims = query.len();
    let padded = |v: &[f32], i: usize| -> [f32; 8] {
        core::array::from_fn(|j| v.get(i + j).copied().unwrap_or(0.0))
    };
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * dims..(row + 1) * dims];
        let (mut lo, mut hi) = (_mm_setzero_ps(), _mm_setzero_ps());
        let mut i = 0;
        while i < dims {
            let (q8, t8) = (padded(query, i), padded(t, i));
            // SAFETY: the arrays hold 8 floats.
            let (q0, q1, t0, t1) = unsafe {
                (
                    _mm_loadu_ps(q8.as_ptr()),
                    _mm_loadu_ps(q8.as_ptr().add(4)),
                    _mm_loadu_ps(t8.as_ptr()),
                    _mm_loadu_ps(t8.as_ptr().add(4)),
                )
            };
            let (d0, d1) = (_mm_sub_ps(q0, t0), _mm_sub_ps(q1, t1));
            lo = _mm_add_ps(lo, _mm_mul_ps(d0, d0));
            hi = _mm_add_ps(hi, _mm_mul_ps(d1, d1));
            i += 8;
        }
        let mut s = [0.0f32; 8];
        // SAFETY: `s` holds 8 floats.
        unsafe {
            _mm_storeu_ps(s.as_mut_ptr(), lo);
            _mm_storeu_ps(s.as_mut_ptr().add(4), hi);
        }
        *distance = combine8(s).sqrt();
    }
}

/// The two nearest rows of `train` (four words each) to a four-word
/// `query`, as `(distance, row)` pairs, nearest first, ties in row order.
/// The same pairs as counting every distance and scanning them, without the
/// distance array. `None` where POPCNT is missing.
pub(crate) fn top2_words4(query: &[u64], train: &[u64]) -> Option<[(u32, u32); 2]> {
    if !(eidos_core::x86_feature_detected!("popcnt")
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse41))
    {
        return None;
    }
    // SAFETY: POPCNT is available (checked above).
    Some(unsafe { top2_words4_popcnt(query, train) })
}

#[target_feature(enable = "popcnt")]
unsafe fn top2_words4_popcnt(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    const NONE: (u32, u32) = (u32::MAX, u32::MAX);
    let (mut first, mut second) = (NONE, NONE);
    for (row, t) in train.chunks_exact(4).enumerate() {
        let d = count(query[0] ^ t[0])
            + count(query[1] ^ t[1])
            + count(query[2] ^ t[2])
            + count(query[3] ^ t[3]);
        if d < second.0 {
            if d < first.0 {
                second = first;
                first = (d, row as u32);
            } else {
                second = (d, row as u32);
            }
        }
    }
    [first, second]
}
