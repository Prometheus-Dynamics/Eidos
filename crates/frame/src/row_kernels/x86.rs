//! Explicit x86 Speckle row kernels.
//!
//! Selection is deliberately separate from execution: an operation plan
//! detects x86 features once, stores the returned function pointer, and calls
//! a leaf without per-row or per-pixel feature detection.

#![allow(unsafe_code)]

use super::Speckle3x3RowPairInteriorKernel;
use eidos_core::X86FeatureSet;

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_max_epu8, _mm_min_epu8,
    _mm_or_si128, _mm_set1_epi8, _mm_slli_si128, _mm_srli_si128, _mm_storeu_si128, _mm_subs_epu8,
    _mm_xor_si128, _mm256_and_si256, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_max_epu8,
    _mm256_min_epu8, _mm256_set1_epi8, _mm256_storeu_si256, _mm256_subs_epu8, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_max_epu8, _mm_min_epu8,
    _mm_or_si128, _mm_set1_epi8, _mm_slli_si128, _mm_srli_si128, _mm_storeu_si128, _mm_subs_epu8,
    _mm_xor_si128, _mm256_and_si256, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_max_epu8,
    _mm256_min_epu8, _mm256_set1_epi8, _mm256_storeu_si256, _mm256_subs_epu8, _mm256_xor_si256,
};

#[derive(Clone, Copy)]
struct SpeckleSortedM128 {
    low: __m128i,
    middle: __m128i,
    high: __m128i,
}

#[derive(Clone, Copy)]
struct SpeckleSortedM256 {
    low: __m256i,
    middle: __m256i,
    high: __m256i,
}

/// Chooses the strongest Speckle leaf from features captured by an operation
/// plan. This function performs no detection itself.
#[must_use]
pub const fn select_speckle_3x3_row_pair_interior(
    features: X86FeatureSet,
) -> Option<Speckle3x3RowPairInteriorKernel> {
    if features.avx2 {
        Some(speckle_3x3_row_pair_interior_avx2)
    } else if features.sse2 {
        Some(speckle_3x3_row_pair_interior_sse2)
    } else {
        None
    }
}

#[inline(always)]
unsafe fn load_speckle_m128(ptr: *const u8) -> __m128i {
    unsafe { _mm_loadu_si128(ptr.cast()) }
}

#[inline(always)]
unsafe fn load_speckle_sse2_triple(ptr: *const u8, x: usize) -> (__m128i, __m128i, __m128i) {
    let left = unsafe { load_speckle_m128(ptr.add(x - 1)) };
    let right = unsafe { load_speckle_m128(ptr.add(x + 1)) };
    // SSE2 has no PALIGNR. Two byte shifts recover the one missing high
    // center byte from right lane fourteen while retaining two loads per row.
    let center = unsafe {
        _mm_or_si128(
            _mm_srli_si128::<1>(left),
            _mm_slli_si128::<15>(_mm_srli_si128::<14>(right)),
        )
    };
    (left, center, right)
}

#[inline(always)]
fn sort_speckle_triple_m128(a: __m128i, b: __m128i, c: __m128i) -> SpeckleSortedM128 {
    unsafe {
        let low_pair = _mm_min_epu8(a, b);
        let high_pair = _mm_max_epu8(a, b);
        SpeckleSortedM128 {
            low: _mm_min_epu8(low_pair, c),
            middle: _mm_max_epu8(low_pair, _mm_min_epu8(high_pair, c)),
            high: _mm_max_epu8(high_pair, c),
        }
    }
}

#[inline(always)]
fn median_speckle_triple_m128(a: __m128i, b: __m128i, c: __m128i) -> __m128i {
    unsafe {
        let low_pair = _mm_min_epu8(a, b);
        let high_pair = _mm_max_epu8(a, b);
        _mm_max_epu8(low_pair, _mm_min_epu8(high_pair, c))
    }
}

#[inline(always)]
fn median_of_speckle_triples_m128(
    first: SpeckleSortedM128,
    second: SpeckleSortedM128,
    third: SpeckleSortedM128,
) -> __m128i {
    unsafe {
        let max_low = _mm_max_epu8(_mm_max_epu8(first.low, second.low), third.low);
        let middle_middle = median_speckle_triple_m128(first.middle, second.middle, third.middle);
        let min_high = _mm_min_epu8(_mm_min_epu8(first.high, second.high), third.high);
        median_speckle_triple_m128(max_low, middle_middle, min_high)
    }
}

#[inline(always)]
fn select_speckle_m128(center: __m128i, median: __m128i, threshold: __m128i) -> __m128i {
    unsafe {
        let difference = _mm_or_si128(_mm_subs_epu8(center, median), _mm_subs_epu8(median, center));
        let replace = _mm_cmpeq_epi8(_mm_max_epu8(difference, threshold), difference);
        _mm_xor_si128(
            center,
            _mm_and_si128(replace, _mm_xor_si128(center, median)),
        )
    }
}

/// Writes the complete 16-lane SSE2 interior of two adjacent Speckle rows.
///
/// # Safety
///
/// The caller must have established SSE2 support before selecting this leaf.
#[target_feature(enable = "sse2")]
#[inline(never)]
pub unsafe fn speckle_3x3_row_pair_interior_sse2(
    rows: [&[u8]; 4],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
) -> usize {
    const LANES: usize = 16;

    let width = super::speckle::clipped_width(rows, width, dst0.len(), dst1.len());
    let end = super::speckle::vector_interior_end(width, LANES);
    let threshold = _mm_set1_epi8(threshold as i8);
    let mut x = usize::from(width != 0);
    while x < end {
        let (left0, center0, right0) = unsafe { load_speckle_sse2_triple(rows[0].as_ptr(), x) };
        let sorted0 = sort_speckle_triple_m128(left0, center0, right0);
        let (left1, center1, right1) = unsafe { load_speckle_sse2_triple(rows[1].as_ptr(), x) };
        let sorted1 = sort_speckle_triple_m128(left1, center1, right1);
        let (left2, center2, right2) = unsafe { load_speckle_sse2_triple(rows[2].as_ptr(), x) };
        let sorted2 = sort_speckle_triple_m128(left2, center2, right2);

        let median0 = median_of_speckle_triples_m128(sorted0, sorted1, sorted2);
        unsafe {
            _mm_storeu_si128(
                dst0.as_mut_ptr().add(x).cast(),
                select_speckle_m128(center1, median0, threshold),
            );
        }

        let (left3, center3, right3) = unsafe { load_speckle_sse2_triple(rows[3].as_ptr(), x) };
        let sorted3 = sort_speckle_triple_m128(left3, center3, right3);
        let median1 = median_of_speckle_triples_m128(sorted1, sorted2, sorted3);
        unsafe {
            _mm_storeu_si128(
                dst1.as_mut_ptr().add(x).cast(),
                select_speckle_m128(center2, median1, threshold),
            );
        }
        x += LANES;
    }
    end
}

#[inline(always)]
unsafe fn load_speckle_m256(ptr: *const u8) -> __m256i {
    unsafe { _mm256_loadu_si256(ptr.cast()) }
}

#[inline(always)]
fn sort_speckle_triple_m256(a: __m256i, b: __m256i, c: __m256i) -> SpeckleSortedM256 {
    unsafe {
        let low_pair = _mm256_min_epu8(a, b);
        let high_pair = _mm256_max_epu8(a, b);
        SpeckleSortedM256 {
            low: _mm256_min_epu8(low_pair, c),
            middle: _mm256_max_epu8(low_pair, _mm256_min_epu8(high_pair, c)),
            high: _mm256_max_epu8(high_pair, c),
        }
    }
}

#[inline(always)]
fn median_speckle_triple_m256(a: __m256i, b: __m256i, c: __m256i) -> __m256i {
    unsafe {
        let low_pair = _mm256_min_epu8(a, b);
        let high_pair = _mm256_max_epu8(a, b);
        _mm256_max_epu8(low_pair, _mm256_min_epu8(high_pair, c))
    }
}

#[inline(always)]
fn median_of_speckle_triples_m256(
    first: SpeckleSortedM256,
    second: SpeckleSortedM256,
    third: SpeckleSortedM256,
) -> __m256i {
    unsafe {
        let max_low = _mm256_max_epu8(_mm256_max_epu8(first.low, second.low), third.low);
        let middle_middle = median_speckle_triple_m256(first.middle, second.middle, third.middle);
        let min_high = _mm256_min_epu8(_mm256_min_epu8(first.high, second.high), third.high);
        median_speckle_triple_m256(max_low, middle_middle, min_high)
    }
}

#[inline(always)]
fn select_speckle_m256(center: __m256i, median: __m256i, threshold: __m256i) -> __m256i {
    unsafe {
        let difference = _mm256_xor_si256(
            _mm256_subs_epu8(center, median),
            _mm256_subs_epu8(median, center),
        );
        let replace = _mm256_cmpeq_epi8(_mm256_max_epu8(difference, threshold), difference);
        _mm256_xor_si256(
            center,
            _mm256_and_si256(replace, _mm256_xor_si256(center, median)),
        )
    }
}

/// Writes the complete 32-lane AVX2 interior of two adjacent Speckle rows.
///
/// # Safety
///
/// The caller must have established AVX2 support before selecting this leaf.
#[target_feature(enable = "avx2")]
#[inline(never)]
pub unsafe fn speckle_3x3_row_pair_interior_avx2(
    rows: [&[u8]; 4],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
) -> usize {
    const LANES: usize = 32;

    let width = super::speckle::clipped_width(rows, width, dst0.len(), dst1.len());
    let end = super::speckle::vector_interior_end(width, LANES);
    let threshold = _mm256_set1_epi8(threshold as i8);
    let mut x = usize::from(width != 0);
    while x < end {
        let left0 = unsafe { load_speckle_m256(rows[0].as_ptr().add(x - 1)) };
        let center0 = unsafe { load_speckle_m256(rows[0].as_ptr().add(x)) };
        let right0 = unsafe { load_speckle_m256(rows[0].as_ptr().add(x + 1)) };
        let sorted0 = sort_speckle_triple_m256(left0, center0, right0);
        let left1 = unsafe { load_speckle_m256(rows[1].as_ptr().add(x - 1)) };
        let center1 = unsafe { load_speckle_m256(rows[1].as_ptr().add(x)) };
        let right1 = unsafe { load_speckle_m256(rows[1].as_ptr().add(x + 1)) };
        let sorted1 = sort_speckle_triple_m256(left1, center1, right1);
        let left2 = unsafe { load_speckle_m256(rows[2].as_ptr().add(x - 1)) };
        let center2 = unsafe { load_speckle_m256(rows[2].as_ptr().add(x)) };
        let right2 = unsafe { load_speckle_m256(rows[2].as_ptr().add(x + 1)) };
        let sorted2 = sort_speckle_triple_m256(left2, center2, right2);

        let median0 = median_of_speckle_triples_m256(sorted0, sorted1, sorted2);
        unsafe {
            _mm256_storeu_si256(
                dst0.as_mut_ptr().add(x).cast(),
                select_speckle_m256(center1, median0, threshold),
            );
        }

        let left3 = unsafe { load_speckle_m256(rows[3].as_ptr().add(x - 1)) };
        let center3 = unsafe { load_speckle_m256(rows[3].as_ptr().add(x)) };
        let right3 = unsafe { load_speckle_m256(rows[3].as_ptr().add(x + 1)) };
        let sorted3 = sort_speckle_triple_m256(left3, center3, right3);
        let median1 = median_of_speckle_triples_m256(sorted1, sorted2, sorted3);
        unsafe {
            _mm256_storeu_si256(
                dst1.as_mut_ptr().add(x).cast(),
                select_speckle_m256(center2, median1, threshold),
            );
        }
        x += LANES;
    }
    end
}

impl super::median5_backend::Median5Lanes for __m128i {
    const LANES: usize = 16;

    #[inline(always)]
    unsafe fn load(ptr: *const u8) -> Self {
        unsafe { _mm_loadu_si128(ptr.cast()) }
    }

    #[inline(always)]
    unsafe fn store(ptr: *mut u8, value: Self) {
        unsafe { _mm_storeu_si128(ptr.cast(), value) }
    }

    #[inline(always)]
    fn min(self, other: Self) -> Self {
        unsafe { _mm_min_epu8(self, other) }
    }

    #[inline(always)]
    fn max(self, other: Self) -> Self {
        unsafe { _mm_max_epu8(self, other) }
    }
}

impl super::median5_backend::Median5Lanes for __m256i {
    const LANES: usize = 32;

    #[inline(always)]
    unsafe fn load(ptr: *const u8) -> Self {
        unsafe { _mm256_loadu_si256(ptr.cast()) }
    }

    #[inline(always)]
    unsafe fn store(ptr: *mut u8, value: Self) {
        unsafe { _mm256_storeu_si256(ptr.cast(), value) }
    }

    #[inline(always)]
    fn min(self, other: Self) -> Self {
        unsafe { _mm256_min_epu8(self, other) }
    }

    #[inline(always)]
    fn max(self, other: Self) -> Self {
        unsafe { _mm256_max_epu8(self, other) }
    }
}

/// Writes two adjacent Median 5x5 rows with 16-lane SSE2 vectors.
///
/// # Safety
///
/// SSE2 must be available.
#[target_feature(enable = "sse2")]
#[inline(never)]
pub unsafe fn median_5x5_row_pair_sse2(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) -> bool {
    unsafe { super::median5_backend::row_pair::<__m128i>(rows, width, dst0, dst1, scratch) }
}

/// Writes two adjacent Median 5x5 rows with 32-lane AVX2 vectors.
///
/// # Safety
///
/// AVX2 must be available.
#[target_feature(enable = "avx2")]
#[inline(never)]
pub unsafe fn median_5x5_row_pair_avx2(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) -> bool {
    unsafe { super::median5_backend::row_pair::<__m256i>(rows, width, dst0, dst1, scratch) }
}
