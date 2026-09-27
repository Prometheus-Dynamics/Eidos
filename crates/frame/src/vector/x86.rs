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

use super::{I16x, I32x, U8Kernel, U8x, sealed::Sealed};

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
    type I16 = Sse2I16;

    #[inline(always)]
    fn widen(self) -> [Sse2I16; 2] {
        unsafe {
            let zero = _mm_setzero_si128();
            [
                Sse2I16(_mm_unpacklo_epi8(self.0, zero)),
                Sse2I16(_mm_unpackhi_epi8(self.0, zero)),
            ]
        }
    }
    #[inline(always)]
    fn narrow_sat(parts: [Sse2I16; 2]) -> Self {
        Self(unsafe { _mm_packus_epi16(parts[0].0, parts[1].0) })
    }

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
    type I16 = Avx2I16;

    // Unpack and pack both work within each 128-bit half, so they are exact
    // inverses; the halves hold interleaved lanes, which lane-wise work on
    // registers widened the same way never observes.
    #[inline(always)]
    fn widen(self) -> [Avx2I16; 2] {
        unsafe {
            let zero = _mm256_setzero_si256();
            [
                Avx2I16(_mm256_unpacklo_epi8(self.0, zero)),
                Avx2I16(_mm256_unpackhi_epi8(self.0, zero)),
            ]
        }
    }
    #[inline(always)]
    fn narrow_sat(parts: [Avx2I16; 2]) -> Self {
        Self(unsafe { _mm256_packus_epi16(parts[0].0, parts[1].0) })
    }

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

#[derive(Clone, Copy)]
pub(super) struct Sse2I16(__m128i);
#[derive(Clone, Copy)]
pub(super) struct Sse2I32(__m128i);
#[derive(Clone, Copy)]
pub(super) struct Avx2I16(__m256i);
#[derive(Clone, Copy)]
pub(super) struct Avx2I32(__m256i);

impl Sealed for Sse2I16 {}
impl Sealed for Sse2I32 {}
impl Sealed for Avx2I16 {}
impl Sealed for Avx2I32 {}

// SAFETY (all methods below): these types are only reached by widening an
// `Sse2U8` / `Avx2U8`, which exist only inside the matching `run_*` entry.
impl I16x for Sse2I16 {
    type I32 = Sse2I32;

    #[inline(always)]
    fn splat(value: i16) -> Self {
        Self(unsafe { _mm_set1_epi16(value) })
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(unsafe { _mm_add_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(unsafe { _mm_sub_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(unsafe { _mm_mullo_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm_min_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm_max_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { _mm_srai_epi16::<N>(self.0) })
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(unsafe { _mm_slli_epi16::<N>(self.0) })
    }
    #[inline(always)]
    fn widen(self) -> [Sse2I32; 2] {
        unsafe {
            let sign = _mm_srai_epi16::<15>(self.0);
            [
                Sse2I32(_mm_unpacklo_epi16(self.0, sign)),
                Sse2I32(_mm_unpackhi_epi16(self.0, sign)),
            ]
        }
    }
    #[inline(always)]
    fn narrow_sat(parts: [Sse2I32; 2]) -> Self {
        Self(unsafe { _mm_packs_epi32(parts[0].0, parts[1].0) })
    }
}

impl I32x for Sse2I32 {
    #[inline(always)]
    fn splat(value: i32) -> Self {
        Self(unsafe { _mm_set1_epi32(value) })
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(unsafe { _mm_add_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(unsafe { _mm_sub_epi32(self.0, other.0) })
    }
    /// SSE2 has no 32-bit low multiply: multiply the even and odd lanes as
    /// 64-bit products and gather their low halves.
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        unsafe {
            let even = _mm_mul_epu32(self.0, other.0);
            let odd = _mm_mul_epu32(_mm_srli_epi64::<32>(self.0), _mm_srli_epi64::<32>(other.0));
            Self(_mm_unpacklo_epi32(
                _mm_shuffle_epi32::<0b00_00_10_00>(even),
                _mm_shuffle_epi32::<0b00_00_10_00>(odd),
            ))
        }
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        unsafe {
            let greater = _mm_cmpgt_epi32(self.0, other.0);
            Self(_mm_or_si128(
                _mm_and_si128(greater, other.0),
                _mm_andnot_si128(greater, self.0),
            ))
        }
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        unsafe {
            let greater = _mm_cmpgt_epi32(self.0, other.0);
            Self(_mm_or_si128(
                _mm_and_si128(greater, self.0),
                _mm_andnot_si128(greater, other.0),
            ))
        }
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { _mm_srai_epi32::<N>(self.0) })
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(unsafe { _mm_slli_epi32::<N>(self.0) })
    }
}

impl I16x for Avx2I16 {
    type I32 = Avx2I32;

    #[inline(always)]
    fn splat(value: i16) -> Self {
        Self(unsafe { _mm256_set1_epi16(value) })
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(unsafe { _mm256_add_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(unsafe { _mm256_sub_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(unsafe { _mm256_mullo_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm256_min_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm256_max_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { _mm256_srai_epi16::<N>(self.0) })
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(unsafe { _mm256_slli_epi16::<N>(self.0) })
    }
    #[inline(always)]
    fn widen(self) -> [Avx2I32; 2] {
        unsafe {
            let sign = _mm256_srai_epi16::<15>(self.0);
            [
                Avx2I32(_mm256_unpacklo_epi16(self.0, sign)),
                Avx2I32(_mm256_unpackhi_epi16(self.0, sign)),
            ]
        }
    }
    #[inline(always)]
    fn narrow_sat(parts: [Avx2I32; 2]) -> Self {
        Self(unsafe { _mm256_packs_epi32(parts[0].0, parts[1].0) })
    }
}

impl I32x for Avx2I32 {
    #[inline(always)]
    fn splat(value: i32) -> Self {
        Self(unsafe { _mm256_set1_epi32(value) })
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(unsafe { _mm256_add_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(unsafe { _mm256_sub_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(unsafe { _mm256_mullo_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm256_min_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm256_max_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { _mm256_srai_epi32::<N>(self.0) })
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(unsafe { _mm256_slli_epi32::<N>(self.0) })
    }
}
