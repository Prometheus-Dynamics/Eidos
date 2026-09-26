//! `wide` lane type for the `simd` feature: portable SIMD that lowers to the
//! target's baseline vector unit.

use wide::u8x16;

use super::{U8x, sealed::Sealed};

#[derive(Clone, Copy)]
pub(super) struct WideU8(u8x16);

impl Sealed for WideU8 {}

impl U8x for WideU8 {
    const LANES: usize = 16;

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
