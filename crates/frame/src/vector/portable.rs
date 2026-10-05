//! `wide` lane type for the `simd` feature: portable SIMD that lowers to the
//! target's baseline vector unit.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use wide::{
    CmpEq, CmpGe, CmpGt, bytemuck::cast, f32x4, i8x16, i16x8, i16x16, i32x4, i32x8, u8x16, u16x8,
    u32x4,
};

use super::{F32x, I16x, I32x, U8x, sealed::Sealed, unzip4, zip4};

/// `[low half of a, low half of b]`, as one 64-bit move.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
fn low_halves(a: u8x16, b: u8x16) -> u8x16 {
    let (a, b): ([u64; 2], [u64; 2]) = (cast(a), cast(b));
    cast([a[0], b[0]])
}

/// `[high half of a, high half of b]`, as one 64-bit move.
#[inline(always)]
fn high_halves(a: u8x16, b: u8x16) -> u8x16 {
    let (a, b): ([u64; 2], [u64; 2]) = (cast(a), cast(b));
    cast([a[1], b[1]])
}

/// Even and odd bytes of `a` then `b`: mask and shift the 16-bit pairs,
/// then pack, which `wide` lowers to SSE2 `pand`/`psrlw`/`packuswb` and to
/// NEON `and`/`ushr`/`sqxtun`.
#[inline(always)]
fn unzip_bytes(a: u8x16, b: u8x16) -> [u8x16; 2] {
    let (a, b): (u16x8, u16x8) = (cast(a), cast(b));
    let low = u16x8::splat(0x00FF);
    [
        u8x16::narrow_i16x8(cast(a & low), cast(b & low)),
        u8x16::narrow_i16x8(cast(a >> 8), cast(b >> 8)),
    ]
}

/// One round of the unpack cascade that splits packed three-byte pixels
/// without byte shuffles: each output interleaves a low half with a high
/// half. Four rounds turn 16 packed pixels into their three channel planes.
#[inline(always)]
fn cascade3([t0, t1, t2]: [u8x16; 3]) -> [u8x16; 3] {
    [
        u8x16::unpack_low(t0, high_halves(t1, t1)),
        u8x16::unpack_low(high_halves(t0, t0), t2),
        u8x16::unpack_low(t1, high_halves(t2, t2)),
    ]
}

/// Inverse of [`cascade3`]: output 0 held the low half of `t0` in its even
/// bytes and the high half of `t1` in its odd bytes, and so on.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[inline(always)]
fn uncascade3([u0, u1, u2]: [u8x16; 3]) -> [u8x16; 3] {
    let [t0, odd01] = unzip_bytes(u0, u1);
    let [even2, odd2] = unzip_bytes(u2, u2);
    [t0, low_halves(even2, odd01), high_halves(odd01, odd2)]
}

#[derive(Clone, Copy)]
pub(super) struct WideU8(u8x16);

impl Sealed for WideU8 {}

impl U8x for WideU8 {
    const LANES: usize = 16;
    type I16 = WideI16;

    #[inline(always)]
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        let [even, odd] = unzip_bytes(a.0, b.0);
        [Self(even), Self(odd)]
    }
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        [
            Self(u8x16::unpack_low(a.0, b.0)),
            Self(u8x16::unpack_high(a.0, b.0)),
        ]
    }
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [WideI16; 2] {
        let (a, b): (u16x8, u16x8) = (cast(self.0), cast(next.0));
        let low = u16x8::splat(0x00FF);
        [
            WideI16(cast((a & low) + (a >> 8))),
            WideI16(cast((b & low) + (b >> 8))),
        ]
    }
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        let mut planes = [
            Self::load(src).0,
            Self::load(&src[16..]).0,
            Self::load(&src[32..]).0,
        ];
        for _ in 0..4 {
            planes = cascade3(planes);
        }
        [Self(planes[0]), Self(planes[1]), Self(planes[2])]
    }
    /// The uncascade wins on x86 (SSE2 packs); on aarch64 `wide`'s packs
    /// and 64-bit moves make it 5x slower than the portable merge.
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        let mut bytes = [channels[0].0, channels[1].0, channels[2].0];
        for _ in 0..4 {
            bytes = uncascade3(bytes);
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
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        zip4(channels, dst);
    }
    #[inline(always)]
    fn any(self) -> bool {
        !self.0.simd_eq(u8x16::ZERO).all()
    }
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let set = !self.0.simd_eq(u8x16::ZERO).to_bitmask() & 0xFFFF;
        (set != 0).then(|| set.trailing_zeros() as usize)
    }

    #[inline(always)]
    fn widen(self) -> [WideI16; 2] {
        [
            WideI16(i16x8::from_u8x16_low(self.0)),
            WideI16(i16x8::from_u8x16_high(self.0)),
        ]
    }
    #[inline(always)]
    fn narrow_mask(parts: [WideI16; 2]) -> Self {
        let both: i16x16 = cast([parts[0].0, parts[1].0]);
        Self(cast(i8x16::from_i16x16_saturate(both)))
    }
    #[inline(always)]
    fn lookup16(self, table: &[u8; 16]) -> Self {
        // `swizzle` zeroes out-of-range indices, as `lookup16` requires.
        let index: i8x16 = cast(self.0);
        Self(cast(u8x16::new(*table).swizzle(index)))
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        let mut quads: [u32; 4] = cast(self.0);
        quads.reverse();
        Self(cast(quads))
    }
    /// Reverses the 32-bit words, then swaps the 16-bit halves of each word
    /// and the bytes of each half with shifts: no byte shuffle needed.
    #[inline(always)]
    fn reverse(self) -> Self {
        let mut words: [u32; 4] = cast(self.0);
        words.reverse();
        let words = u32x4::new(words);
        let halves: u16x8 = cast((words << 16) | (words >> 16));
        Self(cast((halves << 8) | (halves >> 8)))
    }
    #[inline(always)]
    fn narrow_sat(parts: [WideI16; 2]) -> Self {
        Self(u8x16::narrow_i16x8(parts[0].0, parts[1].0))
    }

    #[inline(always)]
    fn to_i32_bits(self) -> WideI32 {
        WideI32(cast(self.0))
    }
    #[inline(always)]
    fn from_i32_bits(bits: WideI32) -> Self {
        Self(cast(bits.0))
    }
    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        let lanes: [u8; 16] = src[..16].try_into().expect("16-byte chunk");
        Self(u8x16::new(lanes))
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        dst[..16].copy_from_slice(self.0.as_array());
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self(u8x16::splat(value))
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(self.0.simd_eq(other.0))
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(mask.0.blend(if_set.0, if_clear.0))
    }
}

#[derive(Clone, Copy)]
pub(super) struct WideI16(i16x8);
#[derive(Clone, Copy)]
pub(super) struct WideI32(i32x4);

impl Sealed for WideI16 {}
impl Sealed for WideI32 {}

impl I16x for WideI16 {
    type I32 = WideI32;

    #[inline(always)]
    fn mul_high(self, other: Self) -> Self {
        Self(i16x8::mul_keep_high(self.0, other.0))
    }
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        let (lhs, rhs): (u16x8, u16x8) = (cast(self.0), cast(other.0));
        Self(cast(lhs.mul_keep_high(rhs)))
    }
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> WideI32 {
        WideI32(self.0.dot(other.0))
    }
    const LANES: usize = 8;

    #[inline(always)]
    fn load(src: &[i16]) -> Self {
        let lanes: [i16; 8] = src[..8].try_into().expect("8 values");
        Self(i16x8::new(lanes))
    }
    #[inline(always)]
    fn store(self, dst: &mut [i16]) {
        dst[..8].copy_from_slice(self.0.as_array());
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(self.0.simd_eq(other.0))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(self.0.simd_gt(other.0))
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(mask.0.blend(if_set.0, if_clear.0))
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(i16x8::splat(-1))
    }

    #[inline(always)]
    fn splat(value: i16) -> Self {
        Self(i16x8::splat(value))
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(self.0 >> N)
    }
    #[inline(always)]
    fn shr_logical<const N: i32>(self) -> Self {
        let lanes: u16x8 = cast(self.0);
        Self(cast(lanes >> N))
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(self.0 << N)
    }
    #[inline(always)]
    fn widen(self) -> [WideI32; 2] {
        let [low, high]: [i32x4; 2] = cast(i32x8::from_i16x8(self.0));
        [WideI32(low), WideI32(high)]
    }
    #[inline(always)]
    fn narrow_sat(parts: [WideI32; 2]) -> Self {
        let both: i32x8 = cast([parts[0].0, parts[1].0]);
        Self(i16x8::from_i32x8_saturate(both))
    }
}

impl I32x for WideI32 {
    type F32 = WideF32;
    const LANES: usize = 4;

    #[inline(always)]
    fn load(src: &[i32]) -> Self {
        let lanes: [i32; 4] = src[..4].try_into().expect("4 values");
        Self(i32x4::new(lanes))
    }
    #[inline(always)]
    fn store(self, dst: &mut [i32]) {
        dst[..4].copy_from_slice(self.0.as_array());
    }
    #[inline(always)]
    fn to_f32(self) -> WideF32 {
        WideF32(f32x4::from_i32x4(self.0))
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(self.0.simd_eq(other.0))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(self.0.simd_gt(other.0))
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(mask.0.blend(if_set.0, if_clear.0))
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(i32x4::splat(-1))
    }
    #[inline(always)]
    fn splat(value: i32) -> Self {
        Self(i32x4::splat(value))
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(self.0 >> N)
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(self.0 << N)
    }
}

#[derive(Clone, Copy)]
pub(super) struct WideF32(f32x4);

impl Sealed for WideF32 {}

/// A float mask's bits as 32-bit integer lanes.
fn mask_bits(mask: f32x4) -> WideI32 {
    WideI32(cast(mask))
}

impl F32x for WideF32 {
    type I32 = WideI32;
    const LANES: usize = 4;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        Self(f32x4::splat(value))
    }
    #[inline(always)]
    fn load(src: &[f32]) -> Self {
        let lanes: [f32; 4] = src[..4].try_into().expect("4 values");
        Self(f32x4::new(lanes))
    }
    #[inline(always)]
    fn store(self, dst: &mut [f32]) {
        dst[..4].copy_from_slice(self.0.as_array());
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(self.0 / other.0)
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        Self(self.0.sqrt())
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(self.0.fast_min(other.0))
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(self.0.fast_max(other.0))
    }
    #[inline(always)]
    fn abs(self) -> Self {
        Self(self.0.abs())
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> WideI32 {
        mask_bits(self.0.simd_eq(other.0))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> WideI32 {
        mask_bits(self.0.simd_gt(other.0))
    }
    #[inline(always)]
    fn ge_mask(self, other: Self) -> WideI32 {
        mask_bits(self.0.simd_ge(other.0))
    }
    #[inline(always)]
    fn select(mask: WideI32, if_set: Self, if_clear: Self) -> Self {
        let mask: f32x4 = cast(mask.0);
        Self(mask.blend(if_set.0, if_clear.0))
    }
    #[inline(always)]
    fn to_i32_trunc(self) -> WideI32 {
        WideI32(self.0.fast_trunc_int())
    }
    /// `wide`'s own `mul_add` is unfused without FMA, so each lane takes
    /// the exact scalar route.
    #[inline(always)]
    fn mul_add(self, mul: Self, add: Self) -> Self {
        let (mut lanes, mul, add) = (self.0.to_array(), mul.0.to_array(), add.0.to_array());
        for ((lane, mul), add) in lanes.iter_mut().zip(mul).zip(add) {
            *lane = lane.mul_add(mul, add);
        }
        Self(f32x4::new(lanes))
    }
    #[inline(always)]
    fn to_bits(self) -> WideI32 {
        WideI32(cast(self.0))
    }
    #[inline(always)]
    fn from_bits(bits: WideI32) -> Self {
        Self(cast(bits.0))
    }
}
