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

use super::{F32x, I16x, I32Of, I32x, U8Kernel, U8x, sealed::Sealed};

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
    fn narrow_mask(parts: [Sse2I16; 2]) -> Self {
        Self(unsafe { _mm_packs_epi16(parts[0].0, parts[1].0) })
    }
    #[inline(always)]
    fn load2(src: &[u8]) -> [Self; 2] {
        assert!(src.len() >= 32);
        unsafe {
            let first = _mm_loadu_si128(src.as_ptr().cast());
            let second = _mm_loadu_si128(src[16..].as_ptr().cast());
            let low = _mm_set1_epi16(0x00FF);
            [
                Self(_mm_packus_epi16(
                    _mm_and_si128(first, low),
                    _mm_and_si128(second, low),
                )),
                Self(_mm_packus_epi16(
                    _mm_srli_epi16::<8>(first),
                    _mm_srli_epi16::<8>(second),
                )),
            ]
        }
    }
    #[inline(always)]
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        assert!(dst.len() >= 32);
        let [even, odd] = channels.map(|channel| channel.0);
        unsafe {
            _mm_storeu_si128(dst.as_mut_ptr().cast(), _mm_unpacklo_epi8(even, odd));
            _mm_storeu_si128(dst[16..].as_mut_ptr().cast(), _mm_unpackhi_epi8(even, odd));
        }
    }
    #[inline(always)]
    fn sum_abs_diff(self, other: Self) -> u32 {
        unsafe {
            let sums = _mm_sad_epu8(self.0, other.0);
            (_mm_cvtsi128_si32(sums) + _mm_extract_epi16::<4>(sums)) as u32
        }
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        Self(unsafe { _mm_shuffle_epi32::<0b00_01_10_11>(self.0) })
    }
    /// SSE2 has no byte shuffle: reverse the 32-bit words, then the 16-bit
    /// halves inside each word, then the bytes inside each half.
    #[inline(always)]
    fn reverse(self) -> Self {
        unsafe {
            let words = _mm_shuffle_epi32::<0b00_01_10_11>(self.0);
            let halves =
                _mm_shufflehi_epi16::<0b10_11_00_01>(_mm_shufflelo_epi16::<0b10_11_00_01>(words));
            Self(_mm_or_si128(
                _mm_slli_epi16::<8>(halves),
                _mm_srli_epi16::<8>(halves),
            ))
        }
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
    const FAST_CHANNEL_SPLIT: bool = true;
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
    // `widen` interleaves the two 128-bit halves: part 0 holds lanes 0..8
    // and 16..24, part 1 lanes 8..16 and 24..32. Wide buffers are assembled
    // the same way.
    #[inline(always)]
    fn load_i16_wide(src: &[i16]) -> [Avx2I16; 2] {
        assert!(src.len() >= 32);
        unsafe {
            let at = |offset: usize| _mm_loadu_si128(src[offset..].as_ptr().cast());
            [
                Avx2I16(_mm256_set_m128i(at(16), at(0))),
                Avx2I16(_mm256_set_m128i(at(24), at(8))),
            ]
        }
    }
    #[inline(always)]
    fn store_i16_wide(parts: [Avx2I16; 2], dst: &mut [i16]) {
        assert!(dst.len() >= 32);
        unsafe {
            let mut put = |offset: usize, value: __m128i| {
                _mm_storeu_si128(dst[offset..].as_mut_ptr().cast(), value);
            };
            put(0, _mm256_castsi256_si128(parts[0].0));
            put(16, _mm256_extracti128_si256::<1>(parts[0].0));
            put(8, _mm256_castsi256_si128(parts[1].0));
            put(24, _mm256_extracti128_si256::<1>(parts[1].0));
        }
    }
    // Widening twice keeps that per-half interleave: quarter [i][j] holds
    // lanes 8i + 4j .. +4 in its low half and the same plus 16 in its high.
    #[inline(always)]
    fn load_i32_wide(src: &[i32]) -> [[I32Of<Self>; 2]; 2] {
        assert!(src.len() >= 32);
        unsafe {
            let at = |offset: usize| _mm_loadu_si128(src[offset..].as_ptr().cast());
            let quarter = |low: usize| Avx2I32(_mm256_set_m128i(at(low + 16), at(low)));
            [[quarter(0), quarter(4)], [quarter(8), quarter(12)]]
        }
    }
    #[inline(always)]
    fn store_i32_wide(quarters: [[I32Of<Self>; 2]; 2], dst: &mut [i32]) {
        assert!(dst.len() >= 32);
        unsafe {
            for (index, register) in quarters.into_iter().flatten().enumerate() {
                let low = index * 4;
                _mm_storeu_si128(
                    dst[low..].as_mut_ptr().cast(),
                    _mm256_castsi256_si128(register.0),
                );
                _mm_storeu_si128(
                    dst[low + 16..].as_mut_ptr().cast(),
                    _mm256_extracti128_si256::<1>(register.0),
                );
            }
        }
    }
    #[inline(always)]
    fn narrow_mask(parts: [Avx2I16; 2]) -> Self {
        Self(unsafe { _mm256_packs_epi16(parts[0].0, parts[1].0) })
    }
    /// `pshufb` zeroes lanes whose index has the high bit set and wraps the
    /// rest; adding `0x70` with saturation maps indices of 16 and up there.
    #[inline(always)]
    fn lookup16(self, table: &[u8; 16]) -> Self {
        unsafe {
            let table = _mm256_broadcastsi128_si256(_mm_loadu_si128(table.as_ptr().cast()));
            let index = _mm256_adds_epu8(self.0, _mm256_set1_epi8(0x70));
            Self(_mm256_shuffle_epi8(table, index))
        }
    }
    /// Sixteen `lookup16` over the table's 16-byte slices: XOR with `16 * k`
    /// brings exactly the lanes whose high nibble is `k` below 16, and the
    /// shuffle zeroes the rest, so OR-ing the slices yields `table[lane]`.
    #[inline(always)]
    fn lookup256(self, table: &[u8; 256]) -> Self {
        let (slices, _) = table.as_chunks::<16>();
        let mut out = self.lookup16(&slices[0]);
        for (k, slice) in slices.iter().enumerate().skip(1) {
            out = out.or(self.xor(Self::splat(16 * k as u8)).lookup16(slice));
        }
        out
    }
    #[inline(always)]
    fn sum_abs_diff(self, other: Self) -> u32 {
        unsafe {
            let sums = _mm256_sad_epu8(self.0, other.0);
            let sums = _mm_add_epi64(
                _mm256_castsi256_si128(sums),
                _mm256_extracti128_si256::<1>(sums),
            );
            (_mm_cvtsi128_si32(sums) + _mm_extract_epi16::<4>(sums)) as u32
        }
    }
    /// Packing works per 128-bit half, so the 64-bit quarters come out as
    /// first-low, second-low, first-high, second-high and are reordered.
    #[inline(always)]
    fn load2(src: &[u8]) -> [Self; 2] {
        assert!(src.len() >= 64);
        unsafe {
            let first = _mm256_loadu_si256(src.as_ptr().cast());
            let second = _mm256_loadu_si256(src[32..].as_ptr().cast());
            let low = _mm256_set1_epi16(0x00FF);
            let even =
                _mm256_packus_epi16(_mm256_and_si256(first, low), _mm256_and_si256(second, low));
            let odd = _mm256_packus_epi16(
                _mm256_srli_epi16::<8>(first),
                _mm256_srli_epi16::<8>(second),
            );
            [
                Self(_mm256_permute4x64_epi64::<0b11_01_10_00>(even)),
                Self(_mm256_permute4x64_epi64::<0b11_01_10_00>(odd)),
            ]
        }
    }
    /// Unpacking also works per half: `low` holds pairs 0..8 and 16..24,
    /// `high` pairs 8..16 and 24..32.
    #[inline(always)]
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        assert!(dst.len() >= 64);
        let [even, odd] = channels.map(|channel| channel.0);
        unsafe {
            let low = _mm256_unpacklo_epi8(even, odd);
            let high = _mm256_unpackhi_epi8(even, odd);
            _mm256_storeu_si256(
                dst.as_mut_ptr().cast(),
                _mm256_permute2x128_si256::<0x20>(low, high),
            );
            _mm256_storeu_si256(
                dst[32..].as_mut_ptr().cast(),
                _mm256_permute2x128_si256::<0x31>(low, high),
            );
        }
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        Self(unsafe {
            _mm256_permutevar8x32_epi32(self.0, _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0))
        })
    }
    /// Reverse the bytes inside each 128-bit half, then swap the halves.
    #[inline(always)]
    fn reverse(self) -> Self {
        unsafe {
            let within = _mm256_shuffle_epi8(
                self.0,
                _mm256_setr_epi8(
                    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10,
                    9, 8, 7, 6, 5, 4, 3, 2, 1, 0,
                ),
            );
            Self(_mm256_permute4x64_epi64::<0b01_00_11_10>(within))
        }
    }
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        assert!(src.len() >= 96);
        let low = deinterleave3_16(&src[..48]);
        let high = deinterleave3_16(&src[48..96]);
        std::array::from_fn(|channel| {
            Self(unsafe { _mm256_set_m128i(high[channel], low[channel]) })
        })
    }
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        assert!(dst.len() >= 96);
        let (low, high): ([__m128i; 3], [__m128i; 3]) = unsafe {
            (
                channels.map(|channel| _mm256_castsi256_si128(channel.0)),
                channels.map(|channel| _mm256_extracti128_si256::<1>(channel.0)),
            )
        };
        interleave3_16(low, &mut dst[..48]);
        interleave3_16(high, &mut dst[48..96]);
    }
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        assert!(src.len() >= 128);
        let low = deinterleave4_16(&src[..64]);
        let high = deinterleave4_16(&src[64..128]);
        std::array::from_fn(|channel| {
            Self(unsafe { _mm256_set_m128i(high[channel], low[channel]) })
        })
    }
    #[inline(always)]
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        assert!(dst.len() >= 128);
        let (low, high): ([__m128i; 4], [__m128i; 4]) = unsafe {
            (
                channels.map(|channel| _mm256_castsi256_si128(channel.0)),
                channels.map(|channel| _mm256_extracti128_si256::<1>(channel.0)),
            )
        };
        interleave4_16(low, &mut dst[..64]);
        interleave4_16(high, &mut dst[64..128]);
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
    fn mul_high(self, other: Self) -> Self {
        Self(unsafe { _mm_mulhi_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        Self(unsafe { _mm_mulhi_epu16(self.0, other.0) })
    }
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> Sse2I32 {
        Sse2I32(unsafe { _mm_madd_epi16(self.0, other.0) })
    }
    const LANES: usize = 8;

    #[inline(always)]
    fn load(src: &[i16]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { _mm_loadu_si128(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i16]) {
        assert!(dst.len() >= 8);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { _mm_cmpeq_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { _mm_cmpgt_epi16(self.0, other.0) })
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
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe {
            _mm_or_si128(
                _mm_and_si128(mask.0, if_set.0),
                _mm_andnot_si128(mask.0, if_clear.0),
            )
        })
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(unsafe { _mm_set1_epi16(-1) })
    }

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
    type F32 = Sse2F32;
    const LANES: usize = 4;

    #[inline(always)]
    fn load(src: &[i32]) -> Self {
        assert!(src.len() >= 4);
        Self(unsafe { _mm_loadu_si128(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i32]) {
        assert!(dst.len() >= 4);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn to_f32(self) -> Sse2F32 {
        Sse2F32(unsafe { _mm_cvtepi32_ps(self.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { _mm_cmpeq_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { _mm_cmpgt_epi32(self.0, other.0) })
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
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe {
            _mm_or_si128(
                _mm_and_si128(mask.0, if_set.0),
                _mm_andnot_si128(mask.0, if_clear.0),
            )
        })
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(unsafe { _mm_set1_epi32(-1) })
    }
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
    fn mul_high(self, other: Self) -> Self {
        Self(unsafe { _mm256_mulhi_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        Self(unsafe { _mm256_mulhi_epu16(self.0, other.0) })
    }
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> Avx2I32 {
        Avx2I32(unsafe { _mm256_madd_epi16(self.0, other.0) })
    }
    const LANES: usize = 16;

    #[inline(always)]
    fn load(src: &[i16]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { _mm256_loadu_si256(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i16]) {
        assert!(dst.len() >= 16);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { _mm256_cmpeq_epi16(self.0, other.0) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { _mm256_cmpgt_epi16(self.0, other.0) })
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
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe {
            _mm256_or_si256(
                _mm256_and_si256(mask.0, if_set.0),
                _mm256_andnot_si256(mask.0, if_clear.0),
            )
        })
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(unsafe { _mm256_set1_epi16(-1) })
    }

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
    type F32 = Avx2F32;
    const LANES: usize = 8;

    #[inline(always)]
    fn load(src: &[i32]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { _mm256_loadu_si256(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i32]) {
        assert!(dst.len() >= 8);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().cast(), self.0) }
    }
    #[inline(always)]
    fn to_f32(self) -> Avx2F32 {
        Avx2F32(unsafe { _mm256_cvtepi32_ps(self.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { _mm256_cmpeq_epi32(self.0, other.0) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { _mm256_cmpgt_epi32(self.0, other.0) })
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
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe {
            _mm256_or_si256(
                _mm256_and_si256(mask.0, if_set.0),
                _mm256_andnot_si256(mask.0, if_clear.0),
            )
        })
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(unsafe { _mm256_set1_epi32(-1) })
    }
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

/// Byte shuffle masks that gather one channel of 16 packed three-byte pixels
/// from the three 16-byte source registers. Index 0x80 zeroes a lane, so the
/// three partial gathers combine with OR.
const DEINTERLEAVE3: [[[i8; 16]; 3]; 3] = {
    let mut masks = [[[-128i8; 16]; 3]; 3];
    let mut channel = 0;
    while channel < 3 {
        let mut pixel = 0;
        while pixel < 16 {
            let byte = pixel * 3 + channel;
            masks[channel][byte / 16][pixel] = (byte % 16) as i8;
            pixel += 1;
        }
        channel += 1;
    }
    masks
};

/// The inverse of [`DEINTERLEAVE3`]: for each 16-byte destination register,
/// which lane of each channel register lands in each byte.
const INTERLEAVE3: [[[i8; 16]; 3]; 3] = {
    let mut masks = [[[-128i8; 16]; 3]; 3];
    let mut byte = 0;
    while byte < 48 {
        masks[byte / 16][byte % 3][byte % 16] = (byte / 3) as i8;
        byte += 1;
    }
    masks
};

/// Groups each four-pixel register as `r0..r3 g0..g3 b0..b3 a0..a3`.
const GROUP4: [i8; 16] = [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15];

#[inline(always)]
fn shuffle_mask(mask: &[i8; 16]) -> __m128i {
    unsafe { _mm_loadu_si128(mask.as_ptr().cast()) }
}

// These helpers run only inside `run_avx2`, where SSSE3 (implied by AVX2) is
// available for `_mm_shuffle_epi8`.
#[inline(always)]
fn deinterleave3_16(src: &[u8]) -> [__m128i; 3] {
    unsafe {
        let parts = [0, 16, 32].map(|offset| _mm_loadu_si128(src[offset..].as_ptr().cast()));
        std::array::from_fn(|channel| {
            let masks = &DEINTERLEAVE3[channel];
            _mm_or_si128(
                _mm_or_si128(
                    _mm_shuffle_epi8(parts[0], shuffle_mask(&masks[0])),
                    _mm_shuffle_epi8(parts[1], shuffle_mask(&masks[1])),
                ),
                _mm_shuffle_epi8(parts[2], shuffle_mask(&masks[2])),
            )
        })
    }
}

#[inline(always)]
fn interleave3_16(channels: [__m128i; 3], dst: &mut [u8]) {
    unsafe {
        for (part, masks) in INTERLEAVE3.iter().enumerate() {
            let bytes = _mm_or_si128(
                _mm_or_si128(
                    _mm_shuffle_epi8(channels[0], shuffle_mask(&masks[0])),
                    _mm_shuffle_epi8(channels[1], shuffle_mask(&masks[1])),
                ),
                _mm_shuffle_epi8(channels[2], shuffle_mask(&masks[2])),
            );
            _mm_storeu_si128(dst[part * 16..].as_mut_ptr().cast(), bytes);
        }
    }
}

#[inline(always)]
fn deinterleave4_16(src: &[u8]) -> [__m128i; 4] {
    unsafe {
        let group = shuffle_mask(&GROUP4);
        // Each register holds four pixels grouped by channel as 32-bit words.
        let [p0, p1, p2, p3] = [0, 16, 32, 48]
            .map(|offset| _mm_shuffle_epi8(_mm_loadu_si128(src[offset..].as_ptr().cast()), group));
        // Transpose the 4x4 matrix of 32-bit words: word c of register p is
        // channel c of pixels 4p..4p+3.
        let t0 = _mm_unpacklo_epi32(p0, p1);
        let t1 = _mm_unpackhi_epi32(p0, p1);
        let t2 = _mm_unpacklo_epi32(p2, p3);
        let t3 = _mm_unpackhi_epi32(p2, p3);
        [
            _mm_unpacklo_epi64(t0, t2),
            _mm_unpackhi_epi64(t0, t2),
            _mm_unpacklo_epi64(t1, t3),
            _mm_unpackhi_epi64(t1, t3),
        ]
    }
}

#[inline(always)]
fn interleave4_16(channels: [__m128i; 4], dst: &mut [u8]) {
    unsafe {
        // The inverse transpose, then undo the per-pixel grouping. GROUP4 is
        // its own inverse (a 4x4 byte transpose).
        let group = shuffle_mask(&GROUP4);
        let t0 = _mm_unpacklo_epi32(channels[0], channels[1]);
        let t1 = _mm_unpackhi_epi32(channels[0], channels[1]);
        let t2 = _mm_unpacklo_epi32(channels[2], channels[3]);
        let t3 = _mm_unpackhi_epi32(channels[2], channels[3]);
        let pixels = [
            _mm_unpacklo_epi64(t0, t2),
            _mm_unpackhi_epi64(t0, t2),
            _mm_unpacklo_epi64(t1, t3),
            _mm_unpackhi_epi64(t1, t3),
        ];
        for (index, register) in pixels.into_iter().enumerate() {
            _mm_storeu_si128(
                dst[index * 16..].as_mut_ptr().cast(),
                _mm_shuffle_epi8(register, group),
            );
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sse2F32(__m128);

impl Sealed for Sse2F32 {}

// SAFETY (all methods): reached only from `Sse2I32::to_f32`, inside the
// matching `run_*` entry. Loads and stores check the slice length first.
impl F32x for Sse2F32 {
    type I32 = Sse2I32;
    const LANES: usize = 4;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        Self(unsafe { _mm_set1_ps(value) })
    }
    #[inline(always)]
    fn load(src: &[f32]) -> Self {
        assert!(src.len() >= 4);
        Self(unsafe { _mm_loadu_ps(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [f32]) {
        assert!(dst.len() >= 4);
        unsafe { _mm_storeu_ps(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(unsafe { _mm_add_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(unsafe { _mm_sub_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(unsafe { _mm_mul_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(unsafe { _mm_div_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        Self(unsafe { _mm_sqrt_ps(self.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm_min_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm_max_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn abs(self) -> Self {
        Self(unsafe { _mm_and_ps(self.0, _mm_castsi128_ps(_mm_set1_epi32(0x7FFF_FFFF))) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Sse2I32 {
        Sse2I32(unsafe { _mm_castps_si128(_mm_cmpeq_ps(self.0, other.0)) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Sse2I32 {
        Sse2I32(unsafe { _mm_castps_si128(_mm_cmpgt_ps(self.0, other.0)) })
    }
    #[inline(always)]
    fn ge_mask(self, other: Self) -> Sse2I32 {
        Sse2I32(unsafe { _mm_castps_si128(_mm_cmpge_ps(self.0, other.0)) })
    }
    #[inline(always)]
    fn select(mask: Sse2I32, if_set: Self, if_clear: Self) -> Self {
        unsafe {
            let mask = _mm_castsi128_ps(mask.0);
            Self(_mm_or_ps(
                _mm_and_ps(mask, if_set.0),
                _mm_andnot_ps(mask, if_clear.0),
            ))
        }
    }
    #[inline(always)]
    fn to_i32_trunc(self) -> Sse2I32 {
        Sse2I32(unsafe { _mm_cvttps_epi32(self.0) })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Avx2F32(__m256);

impl Sealed for Avx2F32 {}

// SAFETY (all methods): reached only from `Avx2I32::to_f32`, inside the
// matching `run_*` entry. Loads and stores check the slice length first.
impl F32x for Avx2F32 {
    type I32 = Avx2I32;
    const LANES: usize = 8;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        Self(unsafe { _mm256_set1_ps(value) })
    }
    #[inline(always)]
    fn load(src: &[f32]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { _mm256_loadu_ps(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [f32]) {
        assert!(dst.len() >= 8);
        unsafe { _mm256_storeu_ps(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(unsafe { _mm256_add_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(unsafe { _mm256_sub_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(unsafe { _mm256_mul_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(unsafe { _mm256_div_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        Self(unsafe { _mm256_sqrt_ps(self.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { _mm256_min_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { _mm256_max_ps(self.0, other.0) })
    }
    #[inline(always)]
    fn abs(self) -> Self {
        Self(unsafe { _mm256_and_ps(self.0, _mm256_castsi256_ps(_mm256_set1_epi32(0x7FFF_FFFF))) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Avx2I32 {
        Avx2I32(unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_EQ_OQ>(self.0, other.0)) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Avx2I32 {
        Avx2I32(unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GT_OQ>(self.0, other.0)) })
    }
    #[inline(always)]
    fn ge_mask(self, other: Self) -> Avx2I32 {
        Avx2I32(unsafe { _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(self.0, other.0)) })
    }
    #[inline(always)]
    fn select(mask: Avx2I32, if_set: Self, if_clear: Self) -> Self {
        unsafe {
            let mask = _mm256_castsi256_ps(mask.0);
            Self(_mm256_or_ps(
                _mm256_and_ps(mask, if_set.0),
                _mm256_andnot_ps(mask, if_clear.0),
            ))
        }
    }
    #[inline(always)]
    fn to_i32_trunc(self) -> Avx2I32 {
        Avx2I32(unsafe { _mm256_cvttps_epi32(self.0) })
    }
}
