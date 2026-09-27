//! `wide` lane type for the `simd` feature: portable SIMD that lowers to the
//! target's baseline vector unit.

use wide::{CmpEq, CmpGe, CmpGt, bytemuck::cast, f32x4, i8x16, i16x8, i32x4, u8x16, u16x8};

use super::{F32x, I16x, I32x, U8x, sealed::Sealed};

#[derive(Clone, Copy)]
pub(super) struct WideU8(u8x16);

impl Sealed for WideU8 {}

impl U8x for WideU8 {
    const LANES: usize = 16;
    type I16 = WideI16;

    #[inline(always)]
    fn widen(self) -> [WideI16; 2] {
        [
            WideI16(i16x8::from_u8x16_low(self.0)),
            WideI16(i16x8::from_u8x16_high(self.0)),
        ]
    }
    #[inline(always)]
    fn narrow_mask(parts: [WideI16; 2]) -> Self {
        let (low, high) = (parts[0].0.to_array(), parts[1].0.to_array());
        Self(u8x16::new(std::array::from_fn(|index| {
            let value = if index < 8 {
                low[index]
            } else {
                high[index - 8]
            };
            value as u8
        })))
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
    #[inline(always)]
    fn reverse(self) -> Self {
        let mut lanes = self.0.to_array();
        lanes.reverse();
        Self(u8x16::new(lanes))
    }
    #[inline(always)]
    fn narrow_sat(parts: [WideI16; 2]) -> Self {
        Self(u8x16::narrow_i16x8(parts[0].0, parts[1].0))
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
    fn shl<const N: i32>(self) -> Self {
        Self(self.0 << N)
    }
    #[inline(always)]
    fn widen(self) -> [WideI32; 2] {
        let lanes = self.0.to_array();
        let half = |offset: usize| {
            WideI32(i32x4::new(std::array::from_fn(|index| {
                i32::from(lanes[offset + index])
            })))
        };
        [half(0), half(4)]
    }
    #[inline(always)]
    fn narrow_sat(parts: [WideI32; 2]) -> Self {
        let (low, high) = (parts[0].0.to_array(), parts[1].0.to_array());
        Self(i16x8::new(std::array::from_fn(|index| {
            let value = if index < 4 {
                low[index]
            } else {
                high[index - 4]
            };
            value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
        })))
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
}
