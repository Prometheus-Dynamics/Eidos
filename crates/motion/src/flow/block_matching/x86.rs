#![allow(unsafe_code)]
//! x86_64 SSE2/AVX2 sum of absolute differences (`psadbw`) along one block row.

use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi64, _mm_cvtsi128_si64, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_sad_epu8, _mm_setzero_si128, _mm_srli_si128, _mm256_add_epi64, _mm256_castsi256_si128,
    _mm256_extracti128_si256, _mm256_loadu_si256, _mm256_sad_epu8, _mm256_setzero_si256,
};

/// `a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u32).sum()`.
#[inline]
pub(super) fn span_sad(a: &[u8], b: &[u8]) -> u32 {
    let n = a.len().min(b.len());
    if n >= 32 && eidos_core::x86_feature_detected!("avx2") {
        // SAFETY: AVX2 is present (checked above); slices hold `n` bytes.
        return unsafe { span_sad_avx2(&a[..n], &b[..n]) };
    }
    span_sad_sse2(&a[..n], &b[..n])
}

#[target_feature(enable = "avx2")]
unsafe fn span_sad_avx2(a: &[u8], b: &[u8]) -> u32 {
    let n = a.len();
    let (ap, bp) = (a.as_ptr(), b.as_ptr());
    let mut acc = _mm256_setzero_si256();
    let mut i = 0;
    while i + 32 <= n {
        // SAFETY: `i + 32 <= n`, inside both slices.
        unsafe {
            let x = _mm256_loadu_si256(ap.add(i) as *const __m256i);
            let y = _mm256_loadu_si256(bp.add(i) as *const __m256i);
            acc = _mm256_add_epi64(acc, _mm256_sad_epu8(x, y));
        }
        i += 32;
    }
    let sum128 = _mm_add_epi64(
        _mm256_castsi256_si128(acc),
        _mm256_extracti128_si256::<1>(acc),
    );
    let mut sum =
        (_mm_cvtsi128_si64(sum128) + _mm_cvtsi128_si64(_mm_srli_si128::<8>(sum128))) as u32;
    sum += span_sad_sse2(&a[i..], &b[i..]);
    sum
}

#[inline]
fn span_sad_sse2(a: &[u8], b: &[u8]) -> u32 {
    let n = a.len();
    let (ap, bp) = (a.as_ptr(), b.as_ptr());
    // SAFETY: SSE2 is the x86-64 baseline; all loads check `i + width <= n`.
    unsafe {
        let mut acc = _mm_setzero_si128();
        let mut i = 0;
        while i + 16 <= n {
            let x = _mm_loadu_si128(ap.add(i) as *const __m128i);
            let y = _mm_loadu_si128(bp.add(i) as *const __m128i);
            acc = _mm_add_epi64(acc, _mm_sad_epu8(x, y));
            i += 16;
        }
        if i + 8 <= n {
            let x = _mm_loadl_epi64(ap.add(i) as *const __m128i);
            let y = _mm_loadl_epi64(bp.add(i) as *const __m128i);
            acc = _mm_add_epi64(acc, _mm_sad_epu8(x, y));
            i += 8;
        }
        let mut sum = (_mm_cvtsi128_si64(acc) + _mm_cvtsi128_si64(_mm_srli_si128::<8>(acc))) as u32;
        for (&x, &y) in a[i..].iter().zip(&b[i..]) {
            sum += u32::from(x.abs_diff(y));
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn span_sad_x86_matches_scalar_at_every_tail() {
        let mut state = 0x9e37_79b9u32;
        let mut byte = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            match (state >> 28) % 4 {
                0 => 0,
                1 => 255,
                _ => (state >> 16) as u8,
            }
        };
        for n in (0..=72).chain([95, 127, 129, 257, 2049]) {
            for _ in 0..8 {
                let a: Vec<u8> = (0..n).map(|_| byte()).collect();
                let b: Vec<u8> = (0..n).map(|_| byte()).collect();
                let want: u32 = a
                    .iter()
                    .zip(&b)
                    .map(|(&x, &y)| u32::from(x.abs_diff(y)))
                    .sum();
                assert_eq!(span_sad(&a, &b), want, "length {n}");
            }
        }
    }
}
