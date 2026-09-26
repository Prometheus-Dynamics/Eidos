//! SSE2 and AVX2 lane types.
//!
//! Values of these types exist only inside `run_sse2` / `run_avx2`, which
//! [`dispatch`] calls after runtime detection. That is what makes the
//! intrinsics in the safe trait methods sound; the methods are inlined into
//! those `target_feature` entry points.
#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use eidos_core::{CvBackendKind, X86Feature, detected_x86_features};

use super::{U8Kernel, U8x, sealed::Sealed};

pub(super) fn dispatch<K: U8Kernel>(kernel: K) -> Result<(K::Output, CvBackendKind), K> {
    let features = detected_x86_features();
    if features.supports(X86Feature::Avx2) {
        // SAFETY: AVX2 was detected at runtime.
        return Ok((unsafe { run_avx2(kernel) }, CvBackendKind::X86Avx2));
    }
    if features.supports(X86Feature::Sse2) {
        // SAFETY: SSE2 was detected at runtime.
        return Ok((unsafe { run_sse2(kernel) }, CvBackendKind::X86Sse2));
    }
    Err(kernel)
}

/// Runs `make()` on each detected x86 backend, for backend-equivalence tests.
#[cfg(test)]
pub(super) fn run_each<K: U8Kernel>(
    mut make: impl FnMut() -> K,
) -> Vec<(CvBackendKind, K::Output)> {
    let features = detected_x86_features();
    let mut results = Vec::new();
    if features.supports(X86Feature::Sse2) {
        // SAFETY: SSE2 was detected at runtime.
        results.push((CvBackendKind::X86Sse2, unsafe { run_sse2(make()) }));
    }
    if features.supports(X86Feature::Avx2) {
        // SAFETY: AVX2 was detected at runtime.
        results.push((CvBackendKind::X86Avx2, unsafe { run_avx2(make()) }));
    }
    results
}

#[target_feature(enable = "avx2")]
unsafe fn run_avx2<K: U8Kernel>(kernel: K) -> K::Output {
    kernel.run::<Avx2U8>()
}

#[target_feature(enable = "sse2")]
unsafe fn run_sse2<K: U8Kernel>(kernel: K) -> K::Output {
    kernel.run::<Sse2U8>()
}

#[derive(Clone, Copy)]
pub(super) struct Sse2U8(__m128i);

impl Sealed for Sse2U8 {}

// SAFETY (all methods): an `Sse2U8` only exists inside `run_sse2`, so SSE2 is
// available. Loads and stores check the slice length first.
impl U8x for Sse2U8 {
    const LANES: usize = 16;

    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { _mm_loadu_si128(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        assert!(dst.len() >= 16);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self(unsafe { _mm_set1_epi8(value as i8) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm_min_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm_max_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        Self(unsafe { _mm_adds_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        Self(unsafe { _mm_subs_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(unsafe { _mm_and_si128(self.0, other.0) })
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(unsafe { _mm_or_si128(self.0, other.0) })
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(unsafe { _mm_xor_si128(self.0, other.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { _mm_cmpeq_epi8(self.0, other.0) })
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe {
            _mm_or_si128(
                _mm_and_si128(mask.0, if_set.0),
                _mm_andnot_si128(mask.0, if_clear.0),
            )
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Avx2U8(__m256i);

impl Sealed for Avx2U8 {}

// SAFETY (all methods): an `Avx2U8` only exists inside `run_avx2`, so AVX2 is
// available. Loads and stores check the slice length first.
impl U8x for Avx2U8 {
    const LANES: usize = 32;

    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        assert!(src.len() >= 32);
        Self(unsafe { _mm256_loadu_si256(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        assert!(dst.len() >= 32);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self(unsafe { _mm256_set1_epi8(value as i8) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm256_min_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm256_max_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        Self(unsafe { _mm256_adds_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        Self(unsafe { _mm256_subs_epu8(self.0, other.0) })
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(unsafe { _mm256_and_si256(self.0, other.0) })
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(unsafe { _mm256_or_si256(self.0, other.0) })
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(unsafe { _mm256_xor_si256(self.0, other.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { _mm256_cmpeq_epi8(self.0, other.0) })
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe { _mm256_blendv_epi8(if_clear.0, if_set.0, mask.0) })
    }
}
