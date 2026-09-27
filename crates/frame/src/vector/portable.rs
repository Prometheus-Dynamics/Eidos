//! `wide` lane type for the `simd` feature: portable SIMD that lowers to the
//! target's baseline vector unit.

use wide::{CmpEq, CmpGt, i16x8, i32x4, u8x16};

use super::{I16x, I32x, U8x, sealed::Sealed};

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
