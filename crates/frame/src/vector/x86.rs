//! SSE2 and AVX2 lane types.
//!
//! Values of these types exist only inside `run_sse2` / `run_avx2`, which
//! [`dispatch`] calls after detection (at run time with `std`, from the
//! target's compile-time features without it). That is what makes the
//! intrinsics in the safe trait methods sound; the methods are inlined into
//! those `target_feature` entry points.
#![allow(unsafe_code)]

#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

use eidos_core::{CvBackendKind, X86Feature, detected_x86_features};

use super::{
    F32Of, F32x, F64x, I16x, I32Of, I32x, TileRows, U8Kernel, U8x, sealed::Sealed, unzip4,
};

/// The AVX2 backend also needs FMA for an exact [`F32x::mul_add`]. Every
/// AVX2 processor has it (Haswell, Excavator, Zen and later); a machine
/// that hides it, such as a restricted VM, runs the SSE2 backend instead.
fn avx2_with_fma() -> bool {
    detected_x86_features().supports(X86Feature::Avx2) && eidos_core::x86_feature_detected!("fma")
}

pub(super) fn dispatch<K: U8Kernel>(kernel: K) -> Result<(K::Output, CvBackendKind), K> {
    let features = detected_x86_features();
    if avx2_with_fma() {
        // SAFETY: AVX2 and FMA were detected (see the module doc).
        return Ok((unsafe { run_avx2(kernel) }, CvBackendKind::X86Avx2));
    }
    if features.supports(X86Feature::Sse2) {
        // SAFETY: SSE2 was detected (see the module doc).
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
        // SAFETY: SSE2 was detected (see the module doc).
        results.push((CvBackendKind::X86Sse2, unsafe { run_sse2(make()) }));
    }
    if avx2_with_fma() {
        // SAFETY: AVX2 and FMA were detected (see the module doc).
        results.push((CvBackendKind::X86Avx2, unsafe { run_avx2(make()) }));
    }
    results
}

#[target_feature(enable = "avx2,fma")]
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
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        let [even, odd] = sse2_unzip(a.0, b.0);
        [Self(even), Self(odd)]
    }
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            [
                Self(_mm_unpacklo_epi8(a.0, b.0)),
                Self(_mm_unpackhi_epi8(a.0, b.0)),
            ]
        }
    }
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [Sse2I16; 2] {
        unsafe {
            let low = _mm_set1_epi16(0x00FF);
            [
                Sse2I16(_mm_add_epi16(
                    _mm_and_si128(self.0, low),
                    _mm_srli_epi16::<8>(self.0),
                )),
                Sse2I16(_mm_add_epi16(
                    _mm_and_si128(next.0, low),
                    _mm_srli_epi16::<8>(next.0),
                )),
            ]
        }
    }
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        let mut planes = [
            Self::load(src).0,
            Self::load(&src[16..]).0,
            Self::load(&src[32..]).0,
        ];
        for _ in 0..4 {
            planes = sse2_cascade3(planes);
        }
        [Self(planes[0]), Self(planes[1]), Self(planes[2])]
    }
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        let mut bytes = [channels[0].0, channels[1].0, channels[2].0];
        for _ in 0..4 {
            bytes = sse2_uncascade3(bytes);
        }
        Self(bytes[0]).store(dst);
        Self(bytes[1]).store(&mut dst[16..]);
        Self(bytes[2]).store(&mut dst[32..]);
    }
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        unzip4(src)
    }
    #[inline(always)]
    fn any(self) -> bool {
        unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_setzero_si128())) != 0xFFFF }
    }
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let zero = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_setzero_si128())) };
        let set = !zero & 0xFFFF;
        (set != 0).then(|| set.trailing_zeros() as usize)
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
    #[inline(always)]
    fn zip_quads(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            [
                Self(_mm_unpacklo_epi32(a.0, b.0)),
                Self(_mm_unpackhi_epi32(a.0, b.0)),
            ]
        }
    }
    #[inline(always)]
    fn unzip_quads(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let (a, b) = (_mm_castsi128_ps(a.0), _mm_castsi128_ps(b.0));
            [
                Self(_mm_castps_si128(_mm_shuffle_ps::<0b10_00_10_00>(a, b))),
                Self(_mm_castps_si128(_mm_shuffle_ps::<0b11_01_11_01>(a, b))),
            ]
        }
    }
    #[inline(always)]
    fn concat_shift<const K: usize>(a: Self, b: Self) -> Self {
        Self(sse2_concat_shift(a.0, b.0, K))
    }
    #[inline(always)]
    fn concat_shift_back<const K: usize>(a: Self, b: Self) -> Self {
        assert!(K <= 16, "concat shift past the register");
        Self(sse2_concat_shift(a.0, b.0, 16 - K))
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
    fn to_i32_bits(self) -> Sse2I32 {
        Sse2I32(self.0)
    }
    #[inline(always)]
    fn from_i32_bits(bits: Sse2I32) -> Self {
        Self(bits.0)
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
    #[inline(always)]
    fn popcount(self) -> Self {
        unsafe {
            let m55 = _mm_set1_epi8(0x55);
            let m33 = _mm_set1_epi8(0x33);
            let m0f = _mm_set1_epi8(0x0F);
            let x = _mm_sub_epi8(self.0, _mm_and_si128(_mm_srli_epi16::<1>(self.0), m55));
            let x = _mm_add_epi8(
                _mm_and_si128(x, m33),
                _mm_and_si128(_mm_srli_epi16::<2>(x), m33),
            );
            Self(_mm_and_si128(_mm_add_epi8(x, _mm_srli_epi16::<4>(x)), m0f))
        }
    }
    #[inline(always)]
    fn store_u16(self, dst: &mut [u16]) {
        assert!(dst.len() >= 16);
        unsafe {
            let zero = _mm_setzero_si128();
            let lo = _mm_unpacklo_epi8(self.0, zero);
            let hi = _mm_unpackhi_epi8(self.0, zero);
            _mm_storeu_si128(dst.as_mut_ptr().cast(), lo);
            _mm_storeu_si128(dst.as_mut_ptr().add(8).cast(), hi);
        }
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
        [
            Avx2I16(load_split(&src[..8], &src[16..24])),
            Avx2I16(load_split(&src[8..16], &src[24..32])),
        ]
    }
    #[inline(always)]
    fn store_i16_wide(parts: [Avx2I16; 2], dst: &mut [i16]) {
        assert!(dst.len() >= 32);
        let (low, high) = dst.split_at_mut(16);
        store_split(parts[0].0, &mut low[..8], &mut high[..8]);
        store_split(parts[1].0, &mut low[8..], &mut high[8..]);
    }
    // Widening twice keeps that per-half interleave: quarter [i][j] holds
    // lanes 8i + 4j .. +4 in its low half and the same plus 16 in its high.
    #[inline(always)]
    fn load_i32_wide(src: &[i32]) -> [[I32Of<Self>; 2]; 2] {
        assert!(src.len() >= 32);
        [
            [
                Avx2I32(load_split(&src[..4], &src[16..20])),
                Avx2I32(load_split(&src[4..8], &src[20..24])),
            ],
            [
                Avx2I32(load_split(&src[8..12], &src[24..28])),
                Avx2I32(load_split(&src[12..16], &src[28..32])),
            ],
        ]
    }
    #[inline(always)]
    fn store_i32_wide(quarters: [[I32Of<Self>; 2]; 2], dst: &mut [i32]) {
        assert!(dst.len() >= 32);
        let [[q0, q1], [q2, q3]] = quarters;
        let (low, high) = dst.split_at_mut(16);
        store_split(q0.0, &mut low[..4], &mut high[..4]);
        store_split(q1.0, &mut low[4..8], &mut high[4..8]);
        store_split(q2.0, &mut low[8..12], &mut high[8..12]);
        store_split(q3.0, &mut low[12..16], &mut high[12..16]);
    }
    #[inline(always)]
    fn load_f32_wide(src: &[f32]) -> [[F32Of<Self>; 2]; 2] {
        assert!(src.len() >= 32);
        [
            [
                Avx2F32(cast_ps(load_split(&src[..4], &src[16..20]))),
                Avx2F32(cast_ps(load_split(&src[4..8], &src[20..24]))),
            ],
            [
                Avx2F32(cast_ps(load_split(&src[8..12], &src[24..28]))),
                Avx2F32(cast_ps(load_split(&src[12..16], &src[28..32]))),
            ],
        ]
    }
    #[inline(always)]
    fn store_f32_wide(quarters: [[F32Of<Self>; 2]; 2], dst: &mut [f32]) {
        assert!(dst.len() >= 32);
        let [[q0, q1], [q2, q3]] = quarters;
        let (low, high) = dst.split_at_mut(16);
        store_split(cast_si(q0.0), &mut low[..4], &mut high[..4]);
        store_split(cast_si(q1.0), &mut low[4..8], &mut high[4..8]);
        store_split(cast_si(q2.0), &mut low[8..12], &mut high[8..12]);
        store_split(cast_si(q3.0), &mut low[12..16], &mut high[12..16]);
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
    /// a-low, b-low, a-high, b-high and are reordered.
    #[inline(always)]
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let low = _mm256_set1_epi16(0x00FF);
            let even = _mm256_packus_epi16(_mm256_and_si256(a.0, low), _mm256_and_si256(b.0, low));
            let odd = _mm256_packus_epi16(_mm256_srli_epi16::<8>(a.0), _mm256_srli_epi16::<8>(b.0));
            [
                Self(_mm256_permute4x64_epi64::<0b11_01_10_00>(even)),
                Self(_mm256_permute4x64_epi64::<0b11_01_10_00>(odd)),
            ]
        }
    }
    /// Unpacking also works per half: `low` holds pairs 0..8 and 16..24,
    /// `high` pairs 8..16 and 24..32.
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let low = _mm256_unpacklo_epi8(a.0, b.0);
            let high = _mm256_unpackhi_epi8(a.0, b.0);
            [
                Self(_mm256_permute2x128_si256::<0x20>(low, high)),
                Self(_mm256_permute2x128_si256::<0x31>(low, high)),
            ]
        }
    }
    /// `pmaddubsw` with ones sums pairs within each 128-bit half; the widened
    /// order wants the low halves of `self` and `next` in part 0.
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [Avx2I16; 2] {
        unsafe {
            let ones = _mm256_set1_epi8(1);
            let (a, b) = (
                _mm256_maddubs_epi16(self.0, ones),
                _mm256_maddubs_epi16(next.0, ones),
            );
            [
                Avx2I16(_mm256_permute2x128_si256::<0x20>(a, b)),
                Avx2I16(_mm256_permute2x128_si256::<0x31>(a, b)),
            ]
        }
    }
    #[inline(always)]
    fn any(self) -> bool {
        unsafe { _mm256_testz_si256(self.0, self.0) == 0 }
    }
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let zero =
            unsafe { _mm256_movemask_epi8(_mm256_cmpeq_epi8(self.0, _mm256_setzero_si256())) };
        let set = !(zero as u32);
        (set != 0).then(|| set.trailing_zeros() as usize)
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        Self(unsafe {
            _mm256_permutevar8x32_epi32(self.0, _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0))
        })
    }
    /// In-half `pshufb` gathers: each output 128-bit half draws from two
    /// or three source halves, which five half permutes line up.
    #[inline(always)]
    fn reverse_triples([r0, r1, r2]: [Self; 3]) -> [Self; 3] {
        unsafe {
            let (r0, r1, r2) = (r0.0, r1.0, r2.0);
            // Halves named by their 16-byte chunk of the 96-byte block.
            let chunks_45 = r2;
            let chunks_54 = _mm256_permute2x128_si256::<0x01>(r2, r2);
            let chunks_31 = _mm256_permute2x128_si256::<0x31>(r1, r0);
            let chunks_42 = _mm256_permute2x128_si256::<0x20>(r2, r1);
            let chunks_10 = _mm256_permute2x128_si256::<0x01>(r0, r0);
            let chunks_21 = _mm256_permute2x128_si256::<0x30>(r1, r0);
            [
                Self(_mm256_or_si256(
                    gather_halves(chunks_45, chunks_54, &REVERSE_TRIPLES[0]),
                    _mm256_shuffle_epi8(r1, mask256(&REVERSE_TRIPLES[0][2])),
                )),
                Self(gather_halves(chunks_31, chunks_42, &REVERSE_TRIPLES[1])),
                Self(_mm256_or_si256(
                    gather_halves(chunks_10, chunks_21, &REVERSE_TRIPLES[2]),
                    _mm256_shuffle_epi8(r0, mask256(&REVERSE_TRIPLES[2][2])),
                )),
            ]
        }
    }
    /// Unpacking works per 128-bit half, so the halves are reordered as in
    /// [`U8x::zip`].
    #[inline(always)]
    fn zip_quads(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let low = _mm256_unpacklo_epi32(a.0, b.0);
            let high = _mm256_unpackhi_epi32(a.0, b.0);
            [
                Self(_mm256_permute2x128_si256::<0x20>(low, high)),
                Self(_mm256_permute2x128_si256::<0x31>(low, high)),
            ]
        }
    }
    /// `shufps` picks even and odd groups per half (`a` then `b`), and a
    /// 64-bit permute puts the halves' `a` groups first.
    #[inline(always)]
    fn unzip_quads(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let (a, b) = (_mm256_castsi256_ps(a.0), _mm256_castsi256_ps(b.0));
            let even = _mm256_castps_si256(_mm256_shuffle_ps::<0b10_00_10_00>(a, b));
            let odd = _mm256_castps_si256(_mm256_shuffle_ps::<0b11_01_11_01>(a, b));
            [
                Self(_mm256_permute4x64_epi64::<0b11_01_10_00>(even)),
                Self(_mm256_permute4x64_epi64::<0b11_01_10_00>(odd)),
            ]
        }
    }
    /// One round of half permutes pairs the 16-byte halves of rows `i` and
    /// `16 + i`, then four rounds of in-half unpacks transpose each 16x16
    /// quarter: 128 unpacks and 32 permutes instead of 160 of each through
    /// [`U8x::zip`] (1.6x faster on Zen 3). The 32 registers do not fit
    /// the register file; [`U8x::transpose_tile`] avoids that.
    #[inline(always)]
    fn transpose(rows: &mut [Self; 32]) {
        unsafe {
            let mut low = [_mm256_setzero_si256(); 16];
            let mut high = [_mm256_setzero_si256(); 16];
            for index in 0..16 {
                low[index] = _mm256_permute2x128_si256::<0x20>(rows[index].0, rows[16 + index].0);
                high[index] = _mm256_permute2x128_si256::<0x31>(rows[index].0, rows[16 + index].0);
            }
            let low = transpose_halves_16(low);
            for index in 0..16 {
                rows[index] = Self(low[index]);
            }
            let high = transpose_halves_16(high);
            for index in 0..16 {
                rows[16 + index] = Self(high[index]);
            }
        }
    }
    /// Each 16-column half of the tile is read as 128-bit row halves that
    /// pair rows `i` and `16 + i` in one register, transposed per 128-bit
    /// half and stored: the half inserts replace the permute round, and
    /// only 16 registers are ever live.
    #[inline(always)]
    fn transpose_tile(src: &[u8], src_rows: TileRows, dst: &mut [u8], dst_rows: TileRows) {
        src_rows.check(32, 32, src.len());
        dst_rows.check(32, 32, dst.len());
        for column in [0, 16] {
            let mut pairs = [unsafe { _mm256_setzero_si256() }; 16];
            for (index, pair) in pairs.iter_mut().enumerate() {
                // SAFETY: `check` proved all 32 rows of 32 bytes inside
                // `src`, and `column + 16 <= 32`.
                *pair = unsafe {
                    let top = src.as_ptr().add(src_rows.offset(index) + column);
                    let bottom = src.as_ptr().add(src_rows.offset(16 + index) + column);
                    _mm256_loadu2_m128i(bottom.cast(), top.cast())
                };
            }
            let rows = transpose_halves_16(pairs);
            for (index, row) in rows.iter().enumerate() {
                // SAFETY: as for the loads, in `dst`.
                unsafe {
                    let at = dst.as_mut_ptr().add(dst_rows.offset(column + index));
                    _mm256_storeu_si256(at.cast(), *row);
                }
            }
        }
    }
    /// Two in-half unpack rounds transpose the 4x4 blocks, one half
    /// permute round swaps the off-diagonal ones: 24 shuffles instead of
    /// 48 through [`U8x::zip_quads`].
    #[inline(always)]
    fn transpose_quads(rows: &mut [Self; 8]) {
        unsafe {
            let r = [
                rows[0].0, rows[1].0, rows[2].0, rows[3].0, rows[4].0, rows[5].0, rows[6].0,
                rows[7].0,
            ];
            let t = [
                _mm256_unpacklo_epi32(r[0], r[1]),
                _mm256_unpackhi_epi32(r[0], r[1]),
                _mm256_unpacklo_epi32(r[2], r[3]),
                _mm256_unpackhi_epi32(r[2], r[3]),
                _mm256_unpacklo_epi32(r[4], r[5]),
                _mm256_unpackhi_epi32(r[4], r[5]),
                _mm256_unpacklo_epi32(r[6], r[7]),
                _mm256_unpackhi_epi32(r[6], r[7]),
            ];
            // `u[k]` holds column `k` of rows 0..4 (low half) and column
            // `k + 4` (high half); `u[4 + k]` the same of rows 4..8.
            let u = [
                _mm256_unpacklo_epi64(t[0], t[2]),
                _mm256_unpackhi_epi64(t[0], t[2]),
                _mm256_unpacklo_epi64(t[1], t[3]),
                _mm256_unpackhi_epi64(t[1], t[3]),
                _mm256_unpacklo_epi64(t[4], t[6]),
                _mm256_unpackhi_epi64(t[4], t[6]),
                _mm256_unpacklo_epi64(t[5], t[7]),
                _mm256_unpackhi_epi64(t[5], t[7]),
            ];
            for column in 0..4 {
                rows[column] = Self(_mm256_permute2x128_si256::<0x20>(u[column], u[4 + column]));
                rows[4 + column] =
                    Self(_mm256_permute2x128_si256::<0x31>(u[column], u[4 + column]));
            }
        }
    }
    #[inline(always)]
    fn concat_shift<const K: usize>(a: Self, b: Self) -> Self {
        Self(avx2_concat_shift(a.0, b.0, K))
    }
    #[inline(always)]
    fn concat_shift_back<const K: usize>(a: Self, b: Self) -> Self {
        assert!(K <= 32, "concat shift past the register");
        Self(avx2_concat_shift(a.0, b.0, 32 - K))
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
        let [l0, l1, l2] = deinterleave3_16(&src[..48]);
        let [h0, h1, h2] = deinterleave3_16(&src[48..96]);
        unsafe {
            [
                Self(_mm256_set_m128i(h0, l0)),
                Self(_mm256_set_m128i(h1, l1)),
                Self(_mm256_set_m128i(h2, l2)),
            ]
        }
    }
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        assert!(dst.len() >= 96);
        let [c0, c1, c2] = channels;
        let (low, high) = unsafe {
            (
                [
                    _mm256_castsi256_si128(c0.0),
                    _mm256_castsi256_si128(c1.0),
                    _mm256_castsi256_si128(c2.0),
                ],
                [
                    _mm256_extracti128_si256::<1>(c0.0),
                    _mm256_extracti128_si256::<1>(c1.0),
                    _mm256_extracti128_si256::<1>(c2.0),
                ],
            )
        };
        interleave3_16(low, &mut dst[..48]);
        interleave3_16(high, &mut dst[48..96]);
    }
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        assert!(src.len() >= 128);
        let [l0, l1, l2, l3] = deinterleave4_16(&src[..64]);
        let [h0, h1, h2, h3] = deinterleave4_16(&src[64..128]);
        unsafe {
            [
                Self(_mm256_set_m128i(h0, l0)),
                Self(_mm256_set_m128i(h1, l1)),
                Self(_mm256_set_m128i(h2, l2)),
                Self(_mm256_set_m128i(h3, l3)),
            ]
        }
    }

    #[inline(always)]
    fn to_i32_bits(self) -> Avx2I32 {
        Avx2I32(self.0)
    }
    #[inline(always)]
    fn from_i32_bits(bits: Avx2I32) -> Self {
        Self(bits.0)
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
    #[inline(always)]
    fn popcount(self) -> Self {
        unsafe {
            let lut = _mm256_setr_epi8(
                0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3,
                2, 3, 3, 4,
            );
            let low_mask = _mm256_set1_epi8(0x0F);
            let lo = _mm256_shuffle_epi8(lut, _mm256_and_si256(self.0, low_mask));
            let hi = _mm256_shuffle_epi8(
                lut,
                _mm256_and_si256(_mm256_srli_epi16::<4>(self.0), low_mask),
            );
            Self(_mm256_add_epi8(lo, hi))
        }
    }
    #[inline(always)]
    fn store_u16(self, dst: &mut [u16]) {
        assert!(dst.len() >= 32);
        unsafe {
            let lo = _mm256_cvtepu8_epi16(_mm256_castsi256_si128(self.0));
            let hi = _mm256_cvtepu8_epi16(_mm256_extracti128_si256::<1>(self.0));
            _mm256_storeu_si256(dst.as_mut_ptr().cast(), lo);
            _mm256_storeu_si256(dst.as_mut_ptr().add(16).cast(), hi);
        }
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
    fn load_u16(src: &[u16]) -> Self {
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
    fn saturating_add(self, other: Self) -> Self {
        Self(unsafe { _mm_adds_epi16(self.0, other.0) })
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
    fn min_lane(self) -> i16 {
        unsafe {
            let a = _mm_min_epi16(self.0, _mm_srli_si128::<8>(self.0));
            let b = _mm_min_epi16(a, _mm_srli_si128::<4>(a));
            let c = _mm_min_epi16(b, _mm_srli_si128::<2>(b));
            _mm_cvtsi128_si32(c) as i16
        }
    }
    #[inline(always)]
    fn load_u8(src: &[u8]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe {
            _mm_unpacklo_epi8(_mm_loadl_epi64(src.as_ptr().cast()), _mm_setzero_si128())
        })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { _mm_srai_epi16::<N>(self.0) })
    }
    #[inline(always)]
    fn shr_logical<const N: i32>(self) -> Self {
        Self(unsafe { _mm_srli_epi16::<N>(self.0) })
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

    /// Four `movq` windows paired by `punpcklqdq`, split into even and odd
    /// words by `shufps`. SSE2 has no per-lane 64-bit shift, so a window
    /// that moved back (only at a plane's end) takes the portable reads.
    #[inline(always)]
    fn gather_pairs<const STEP: u32>(data: &[u8], offsets: Self) -> [Self; 2] {
        let last = super::window_last(data.len(), STEP);
        let mut starts = [0u32; 4];
        unsafe { _mm_storeu_si128(starts.as_mut_ptr().cast(), offsets.0) };
        if starts.iter().any(|&offset| offset > last) {
            let (mut left, mut right) = ([0i32; 4], [0i32; 4]);
            for ((left, right), &offset) in left.iter_mut().zip(&mut right).zip(&starts) {
                let (word, _) = super::read_window(data, offset, last);
                *left = word as i32;
                *right = (word >> (8 * STEP)) as i32;
            }
            return [Self::load(&left), Self::load(&right)];
        }
        unsafe {
            // SAFETY: every offset is at most `data.len() - 8`.
            let low = window_pair(data, starts[0], starts[1]);
            let high = window_pair(data, starts[2], starts[3]);
            let right = if STEP == 4 {
                sse2_words::<0b11_01_11_01>(low, high)
            } else {
                let count = _mm_cvtsi32_si128(8 * STEP as i32);
                sse2_words::<0b10_00_10_00>(_mm_srl_epi64(low, count), _mm_srl_epi64(high, count))
            };
            [Self(sse2_words::<0b10_00_10_00>(low, high)), Self(right)]
        }
    }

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
    fn load_bytes(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { _mm_loadu_si128(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store_bytes(self, dst: &mut [u8]) {
        assert!(dst.len() >= 16);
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
    fn load_u16(src: &[u16]) -> Self {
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
    fn saturating_add(self, other: Self) -> Self {
        Self(unsafe { _mm256_adds_epi16(self.0, other.0) })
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
    fn min_lane(self) -> i16 {
        unsafe {
            let half = _mm_min_epi16(
                _mm256_castsi256_si128(self.0),
                _mm256_extracti128_si256::<1>(self.0),
            );
            Sse2I16(half).min_lane()
        }
    }
    #[inline(always)]
    fn load_u8(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { _mm256_cvtepu8_epi16(_mm_loadu_si128(src.as_ptr().cast())) })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { _mm256_srai_epi16::<N>(self.0) })
    }
    #[inline(always)]
    fn shr_logical<const N: i32>(self) -> Self {
        Self(unsafe { _mm256_srli_epi16::<N>(self.0) })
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
    fn load_bytes(src: &[u8]) -> Self {
        assert!(src.len() >= 32);
        Self(unsafe { _mm256_loadu_si256(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store_bytes(self, dst: &mut [u8]) {
        assert!(dst.len() >= 32);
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
    /// Eight `movq` windows paired by `punpcklqdq` into two registers of
    /// four, shifted by `vpsrlvq` only where a window moved back, then split
    /// into even and odd words by `shufps` and a 64-bit permute.
    #[inline(always)]
    fn gather_pairs<const STEP: u32>(data: &[u8], offsets: Self) -> [Self; 2] {
        let last = super::window_last(data.len(), STEP);
        unsafe {
            let start = _mm256_min_epu32(offsets.0, _mm256_set1_epi32(last as i32));
            let mut starts = [0u32; 8];
            _mm256_storeu_si256(starts.as_mut_ptr().cast(), start);
            // SAFETY: every start is at most `data.len() - 8`.
            let mut low = _mm256_set_m128i(
                window_pair(data, starts[2], starts[3]),
                window_pair(data, starts[0], starts[1]),
            );
            let mut high = _mm256_set_m128i(
                window_pair(data, starts[6], starts[7]),
                window_pair(data, starts[4], starts[5]),
            );
            let back = _mm256_sub_epi32(offsets.0, start);
            if _mm256_testz_si256(back, back) == 0 {
                let bits = _mm256_slli_epi32::<3>(_mm256_min_epu32(back, _mm256_set1_epi32(8)));
                low = _mm256_srlv_epi64(low, _mm256_cvtepu32_epi64(_mm256_castsi256_si128(bits)));
                high = _mm256_srlv_epi64(
                    high,
                    _mm256_cvtepu32_epi64(_mm256_extracti128_si256::<1>(bits)),
                );
            }
            let right = if STEP == 4 {
                avx2_words::<0b11_01_11_01>(low, high)
            } else {
                let count = _mm_cvtsi32_si128(8 * STEP as i32);
                avx2_words::<0b10_00_10_00>(
                    _mm256_srl_epi64(low, count),
                    _mm256_srl_epi64(high, count),
                )
            };
            [Self(avx2_words::<0b10_00_10_00>(low, high)), Self(right)]
        }
    }
    #[inline(always)]
    fn gather_le32(data: &[u8], offsets: Self) -> Self {
        let last = super::word_last(data.len());
        unsafe {
            let start = _mm256_min_epu32(offsets.0, _mm256_set1_epi32(last as i32));
            let mut starts = [0u32; 8];
            _mm256_storeu_si256(starts.as_mut_ptr().cast(), start);
            let base = data.as_ptr();
            // SAFETY: `last = data.len() - 4`, so every 4-byte unaligned load
            // stays inside `data`.
            let l0 = core::ptr::read_unaligned(base.add(starts[0] as usize).cast::<i32>());
            let l1 = core::ptr::read_unaligned(base.add(starts[1] as usize).cast::<i32>());
            let l2 = core::ptr::read_unaligned(base.add(starts[2] as usize).cast::<i32>());
            let l3 = core::ptr::read_unaligned(base.add(starts[3] as usize).cast::<i32>());
            let l4 = core::ptr::read_unaligned(base.add(starts[4] as usize).cast::<i32>());
            let l5 = core::ptr::read_unaligned(base.add(starts[5] as usize).cast::<i32>());
            let l6 = core::ptr::read_unaligned(base.add(starts[6] as usize).cast::<i32>());
            let l7 = core::ptr::read_unaligned(base.add(starts[7] as usize).cast::<i32>());
            Self(_mm256_setr_epi32(l0, l1, l2, l3, l4, l5, l6, l7))
        }
    }
    #[inline(always)]
    fn store_u8_clamped(self, dst: &mut [u8]) {
        assert!(dst.len() >= 8);
        unsafe {
            let p16 = _mm256_packs_epi32(self.0, self.0);
            let ordered = _mm256_permute4x64_epi64::<0b11_01_10_00>(p16);
            let lo = _mm256_castsi256_si128(ordered);
            let p8 = _mm_packus_epi16(lo, lo);
            _mm_storel_epi64(dst.as_mut_ptr().cast(), p8);
        }
    }
    #[inline(always)]
    fn gather_u32(table: &[u32], idx: Self) -> Self {
        check_indices(idx.0, table.len());
        // SAFETY: every index is inside the table.
        Self(unsafe { _mm256_i32gather_epi32::<4>(table.as_ptr().cast(), idx.0) })
    }
    /// Gathers the 32-bit word that starts at each entry, moved back to
    /// stay inside the table, then shifts the entry down.
    #[inline(always)]
    fn gather_u16(table: &[u16], idx: Self) -> Self {
        if table.len() < 2 {
            return scalar_gather_u16(table, idx);
        }
        check_indices(idx.0, table.len());
        unsafe {
            let last_start = (table.len().min(1 << 31) - 2) as i32;
            let start = _mm256_min_epu32(idx.0, _mm256_set1_epi32(last_start));
            // SAFETY: `start + 1 < table.len()`, so both entries are inside.
            let words = _mm256_i32gather_epi32::<2>(table.as_ptr().cast(), start);
            let shift = _mm256_slli_epi32::<4>(_mm256_sub_epi32(idx.0, start));
            Self(_mm256_and_si256(
                _mm256_srlv_epi32(words, shift),
                _mm256_set1_epi32(0xFFFF),
            ))
        }
    }
}

/// The 8-byte windows at `first` and `second` of `data`, in one register.
/// The caller proves both windows lie inside `data`.
#[inline(always)]
unsafe fn window_pair(data: &[u8], first: u32, second: u32) -> __m128i {
    debug_assert!(first as usize + 8 <= data.len() && second as usize + 8 <= data.len());
    // SAFETY: the caller proves both windows lie inside `data`.
    unsafe {
        _mm_unpacklo_epi64(
            _mm_loadl_epi64(data.as_ptr().add(first as usize).cast()),
            _mm_loadl_epi64(data.as_ptr().add(second as usize).cast()),
        )
    }
}

/// The 32-bit words `shufps` selects with `SELECT` from `low` then `high`.
#[inline(always)]
fn sse2_words<const SELECT: i32>(low: __m128i, high: __m128i) -> __m128i {
    unsafe {
        _mm_castps_si128(_mm_shuffle_ps::<SELECT>(
            _mm_castsi128_ps(low),
            _mm_castsi128_ps(high),
        ))
    }
}

/// The 32-bit words `shufps` selects with `SELECT` from each 128-bit half of
/// `low` then `high`, put in lane order by a 64-bit permute: the even
/// (`0b10_00_10_00`) or odd (`0b11_01_11_01`) words of eight windows.
#[inline(always)]
fn avx2_words<const SELECT: i32>(low: __m256i, high: __m256i) -> __m256i {
    unsafe {
        let words = _mm256_shuffle_ps::<SELECT>(cast_ps(low), cast_ps(high));
        _mm256_permute4x64_epi64::<0b11_01_10_00>(cast_si(words))
    }
}

/// Panics unless every lane of `idx` is in `0..len`. The comparison is
/// unsigned, so negative lanes fail too.
#[inline(always)]
fn check_indices(idx: __m256i, len: usize) {
    assert!(len > 0, "gather from an empty table");
    let last = len.min(1 << 31) - 1;
    let inside = unsafe {
        let clamped = _mm256_min_epu32(idx, _mm256_set1_epi32(last as i32));
        _mm256_movemask_epi8(_mm256_cmpeq_epi32(clamped, idx))
    };
    assert!(inside == -1, "gather index out of range");
}

/// The portable gather, for tables too short for a whole word.
#[inline(always)]
fn scalar_gather_u16(table: &[u16], idx: Avx2I32) -> Avx2I32 {
    let mut lanes = [0i32; 8];
    idx.store(&mut lanes);
    for lane in &mut lanes {
        *lane = i32::from(table[usize::try_from(*lane).unwrap_or(usize::MAX)]);
    }
    Avx2I32::load(&lanes)
}

/// [`U8x::concat_shift`] by `k` bytes on SSE2, which has no `palignr`:
/// `a` shifted down, OR `b` shifted up. `k` is a constant after inlining,
/// so the match folds to one arm.
#[inline(always)]
fn sse2_concat_shift(a: __m128i, b: __m128i, k: usize) -> __m128i {
    macro_rules! arms {
        ($($k:literal)*) => {
            match k {
                0 => a,
                $($k => unsafe {
                    _mm_or_si128(_mm_srli_si128::<$k>(a), _mm_slli_si128::<{ 16 - $k }>(b))
                },)*
                16 => b,
                _ => panic!("concat shift past the register"),
            }
        };
    }
    arms!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
}

/// [`U8x::concat_shift`] by `k` bytes on AVX2. `palignr` shifts within
/// each 128-bit half, so it runs on `a`'s halves against the register of
/// `a`'s high and `b`'s low half, which carries the bytes that cross.
#[inline(always)]
fn avx2_concat_shift(a: __m256i, b: __m256i, k: usize) -> __m256i {
    macro_rules! arms {
        ($($low:literal)*; $($high:literal)*) => {
            match k {
                0 => a,
                16 => unsafe { _mm256_permute2x128_si256::<0x21>(a, b) },
                32 => b,
                $($low => unsafe {
                    _mm256_alignr_epi8::<$low>(_mm256_permute2x128_si256::<0x21>(a, b), a)
                },)*
                $($high => unsafe {
                    _mm256_alignr_epi8::<{ $high - 16 }>(b, _mm256_permute2x128_si256::<0x21>(a, b))
                },)*
                _ => panic!("concat shift past the register"),
            }
        };
    }
    arms!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31)
}

/// Transposes the 16x16 byte matrix in each 128-bit half of `rows`
/// independently, by four rounds of in-half unpacks (perfect shuffles of
/// rows `i` and `i + 8`), written out so every value stays in a register.
#[inline(always)]
fn transpose_halves_16(rows: [__m256i; 16]) -> [__m256i; 16] {
    let rows = unpack_round(&rows);
    let rows = unpack_round(&rows);
    let rows = unpack_round(&rows);
    unpack_round(&rows)
}

/// One perfect shuffle of 16 registers per 128-bit half: rows `i` and
/// `i + 8` interleave into rows `2i` and `2i + 1`.
#[inline(always)]
fn unpack_round(r: &[__m256i; 16]) -> [__m256i; 16] {
    // SAFETY: only reached from `Avx2U8`, inside `run_avx2`.
    unsafe {
        [
            _mm256_unpacklo_epi8(r[0], r[8]),
            _mm256_unpackhi_epi8(r[0], r[8]),
            _mm256_unpacklo_epi8(r[1], r[9]),
            _mm256_unpackhi_epi8(r[1], r[9]),
            _mm256_unpacklo_epi8(r[2], r[10]),
            _mm256_unpackhi_epi8(r[2], r[10]),
            _mm256_unpacklo_epi8(r[3], r[11]),
            _mm256_unpackhi_epi8(r[3], r[11]),
            _mm256_unpacklo_epi8(r[4], r[12]),
            _mm256_unpackhi_epi8(r[4], r[12]),
            _mm256_unpacklo_epi8(r[5], r[13]),
            _mm256_unpackhi_epi8(r[5], r[13]),
            _mm256_unpacklo_epi8(r[6], r[14]),
            _mm256_unpackhi_epi8(r[6], r[14]),
            _mm256_unpacklo_epi8(r[7], r[15]),
            _mm256_unpackhi_epi8(r[7], r[15]),
        ]
    }
}

#[inline(always)]
fn mask256(mask: &[i8; 32]) -> __m256i {
    unsafe { _mm256_loadu_si256(mask.as_ptr().cast()) }
}

/// `pshufb` of `first` and of `second` under the first two masks, ORed:
/// the masks zero the lanes other operands supply.
#[inline(always)]
fn gather_halves(first: __m256i, second: __m256i, masks: &[[i8; 32]; 3]) -> __m256i {
    unsafe {
        _mm256_or_si256(
            _mm256_shuffle_epi8(first, mask256(&masks[0])),
            _mm256_shuffle_epi8(second, mask256(&masks[1])),
        )
    }
}

/// Shuffle masks of [`U8x::reverse_triples`] on AVX2, per output register
/// and operand. Output byte `j` of the 96-byte block takes source byte
/// `3 * (31 - j / 3) + j % 3`; `SOURCE_CHUNKS` names the 16-byte source
/// chunk in each operand half (`NONE`: no operand), and index 0x80 zeroes
/// the bytes other operands supply. Output chunks 1 and 4 span three
/// source chunks, so the outer registers take a third operand: source
/// register 1 (chunks 2 and 3) and 0 (chunks 0 and 1).
const REVERSE_TRIPLES: [[[i8; 32]; 3]; 3] = {
    const NONE: usize = usize::MAX;
    const SOURCE_CHUNKS: [[[usize; 2]; 3]; 3] = [
        [[4, 5], [5, 4], [NONE, 3]],
        [[3, 1], [4, 2], [NONE, NONE]],
        [[1, 0], [2, 1], [0, NONE]],
    ];
    let mut masks = [[[-128i8; 32]; 3]; 3];
    let mut register = 0;
    while register < 3 {
        let mut operand = 0;
        while operand < 3 {
            let mut lane = 0;
            while lane < 32 {
                let out = 32 * register + lane;
                let source = 3 * (31 - out / 3) + out % 3;
                if source / 16 == SOURCE_CHUNKS[register][operand][lane / 16] {
                    masks[register][operand][lane] = (source % 16) as i8;
                }
                lane += 1;
            }
            operand += 1;
        }
        register += 1;
    }
    masks
};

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
        let parts = [
            _mm_loadu_si128(src.as_ptr().cast()),
            _mm_loadu_si128(src[16..].as_ptr().cast()),
            _mm_loadu_si128(src[32..].as_ptr().cast()),
        ];
        let mut channels = [_mm_setzero_si128(); 3];
        for (channel, masks) in channels.iter_mut().zip(&DEINTERLEAVE3) {
            *channel = _mm_or_si128(
                _mm_or_si128(
                    _mm_shuffle_epi8(parts[0], shuffle_mask(&masks[0])),
                    _mm_shuffle_epi8(parts[1], shuffle_mask(&masks[1])),
                ),
                _mm_shuffle_epi8(parts[2], shuffle_mask(&masks[2])),
            );
        }
        channels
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
        let p0 = _mm_shuffle_epi8(_mm_loadu_si128(src.as_ptr().cast()), group);
        let p1 = _mm_shuffle_epi8(_mm_loadu_si128(src[16..].as_ptr().cast()), group);
        let p2 = _mm_shuffle_epi8(_mm_loadu_si128(src[32..].as_ptr().cast()), group);
        let p3 = _mm_shuffle_epi8(_mm_loadu_si128(src[48..].as_ptr().cast()), group);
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

/// Loads the two 128-bit halves of a register from separate slices.
#[inline(always)]
fn load_split<T>(low: &[T], high: &[T]) -> __m256i {
    assert!(size_of_val(low) >= 16 && size_of_val(high) >= 16);
    unsafe {
        _mm256_set_m128i(
            _mm_loadu_si128(high.as_ptr().cast()),
            _mm_loadu_si128(low.as_ptr().cast()),
        )
    }
}

/// Inverse of [`load_split`].
#[inline(always)]
fn store_split<T>(value: __m256i, low: &mut [T], high: &mut [T]) {
    assert!(size_of_val(low) >= 16 && size_of_val(high) >= 16);
    unsafe {
        _mm_storeu_si128(low.as_mut_ptr().cast(), _mm256_castsi256_si128(value));
        _mm_storeu_si128(
            high.as_mut_ptr().cast(),
            _mm256_extracti128_si256::<1>(value),
        );
    }
}

#[inline(always)]
fn cast_ps(value: __m256i) -> __m256 {
    unsafe { _mm256_castsi256_ps(value) }
}

#[inline(always)]
fn cast_si(value: __m256) -> __m256i {
    unsafe { _mm256_castps_si256(value) }
}

/// Even and odd bytes of `a` then `b`, by masking, shifting and packing.
#[inline(always)]
fn sse2_unzip(a: __m128i, b: __m128i) -> [__m128i; 2] {
    unsafe {
        let low = _mm_set1_epi16(0x00FF);
        [
            _mm_packus_epi16(_mm_and_si128(a, low), _mm_and_si128(b, low)),
            _mm_packus_epi16(_mm_srli_epi16::<8>(a), _mm_srli_epi16::<8>(b)),
        ]
    }
}

/// One round of the unpack cascade for packed three-byte pixels, which SSE2
/// runs without byte shuffles: each output interleaves a low half with a
/// high half, and four rounds leave the three channel planes.
#[inline(always)]
fn sse2_cascade3([t0, t1, t2]: [__m128i; 3]) -> [__m128i; 3] {
    unsafe {
        [
            _mm_unpacklo_epi8(t0, _mm_unpackhi_epi64(t1, t1)),
            _mm_unpacklo_epi8(_mm_unpackhi_epi64(t0, t0), t2),
            _mm_unpacklo_epi8(t1, _mm_unpackhi_epi64(t2, t2)),
        ]
    }
}

/// Inverse of [`sse2_cascade3`]: output 0 held the low half of `t0` in its
/// even bytes and the high half of `t1` in its odd bytes, and so on.
#[inline(always)]
fn sse2_uncascade3([u0, u1, u2]: [__m128i; 3]) -> [__m128i; 3] {
    let [t0, odd01] = sse2_unzip(u0, u1);
    let [even2, odd2] = sse2_unzip(u2, u2);
    unsafe {
        [
            t0,
            _mm_unpacklo_epi64(even2, odd01),
            _mm_unpackhi_epi64(odd01, odd2),
        ]
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sse2F32(__m128);

impl Sealed for Sse2F32 {}

// SAFETY (all methods): reached only from `Sse2I32::to_f32`, inside the
// matching `run_*` entry. Loads and stores check the slice length first.
impl F32x for Sse2F32 {
    type I32 = Sse2I32;
    type F64 = Sse2F64;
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
    /// SSE2 has no fused multiply-add: each lane takes the exact scalar
    /// `f32::mul_add`.
    #[inline(always)]
    fn mul_add(self, mul: Self, add: Self) -> Self {
        let (mut lanes, mut muls, mut adds) = ([0f32; 4], [0f32; 4], [0f32; 4]);
        self.store(&mut lanes);
        mul.store(&mut muls);
        add.store(&mut adds);
        for ((lane, mul), add) in lanes.iter_mut().zip(muls).zip(adds) {
            *lane = lane.mul_add(mul, add);
        }
        Self::load(&lanes)
    }
    #[inline(always)]
    fn to_bits(self) -> Sse2I32 {
        Sse2I32(unsafe { _mm_castps_si128(self.0) })
    }
    #[inline(always)]
    fn from_bits(bits: Sse2I32) -> Self {
        Self(unsafe { _mm_castsi128_ps(bits.0) })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Avx2F32(__m256);

impl Sealed for Avx2F32 {}

// SAFETY (all methods): reached only from `Avx2I32::to_f32`, inside the
// matching `run_*` entry. Loads and stores check the slice length first.
impl F32x for Avx2F32 {
    type I32 = Avx2I32;
    type F64 = Avx2F64;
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
    #[inline(always)]
    fn mul_add(self, mul: Self, add: Self) -> Self {
        Self(unsafe { _mm256_fmadd_ps(self.0, mul.0, add.0) })
    }
    #[inline(always)]
    fn to_bits(self) -> Avx2I32 {
        Avx2I32(cast_si(self.0))
    }
    #[inline(always)]
    fn from_bits(bits: Avx2I32) -> Self {
        Self(cast_ps(bits.0))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sse2F64(__m128d);

impl Sealed for Sse2F64 {}

// SAFETY (all methods): reached only from `Sse2F32`, inside the matching
// `run_*` entry. Loads and stores check the slice length first.
impl F64x for Sse2F64 {
    const LANES: usize = 2;

    #[inline(always)]
    fn splat(value: f64) -> Self {
        Self(unsafe { _mm_set1_pd(value) })
    }
    #[inline(always)]
    fn load(src: &[f64]) -> Self {
        assert!(src.len() >= 2);
        Self(unsafe { _mm_loadu_pd(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [f64]) {
        assert!(dst.len() >= 2);
        unsafe { _mm_storeu_pd(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(unsafe { _mm_add_pd(self.0, other.0) })
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(unsafe { _mm_sub_pd(self.0, other.0) })
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(unsafe { _mm_mul_pd(self.0, other.0) })
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(unsafe { _mm_div_pd(self.0, other.0) })
    }
    /// `cvtpd2ps` rounds with MXCSR's mode, round to nearest even.
    #[inline(always)]
    fn store_f32(self, dst: &mut [f32]) {
        assert!(dst.len() >= 2);
        unsafe {
            _mm_storel_epi64(
                dst.as_mut_ptr().cast::<__m128i>(),
                _mm_castps_si128(_mm_cvtpd_ps(self.0)),
            )
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Avx2F64(__m256d);

impl Sealed for Avx2F64 {}

// SAFETY (all methods): reached only from `Avx2F32`, inside the matching
// `run_*` entry. Loads and stores check the slice length first.
impl F64x for Avx2F64 {
    const LANES: usize = 4;

    #[inline(always)]
    fn splat(value: f64) -> Self {
        Self(unsafe { _mm256_set1_pd(value) })
    }
    #[inline(always)]
    fn load(src: &[f64]) -> Self {
        assert!(src.len() >= 4);
        Self(unsafe { _mm256_loadu_pd(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [f64]) {
        assert!(dst.len() >= 4);
        unsafe { _mm256_storeu_pd(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(unsafe { _mm256_add_pd(self.0, other.0) })
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(unsafe { _mm256_sub_pd(self.0, other.0) })
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(unsafe { _mm256_mul_pd(self.0, other.0) })
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(unsafe { _mm256_div_pd(self.0, other.0) })
    }
    /// `vcvtpd2ps` rounds with MXCSR's mode, round to nearest even.
    #[inline(always)]
    fn store_f32(self, dst: &mut [f32]) {
        assert!(dst.len() >= 4);
        unsafe { _mm_storeu_ps(dst.as_mut_ptr(), _mm256_cvtpd_ps(self.0)) }
    }
}
