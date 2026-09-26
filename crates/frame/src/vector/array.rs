//! Portable backends: a single lane for row tails, and a 16-lane array that
//! the compiler auto-vectorizes. Plain Rust, no intrinsics.

use super::{U8x, sealed::Sealed};

/// One lane: the scalar tail of every row driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane1(pub u8);

impl Sealed for Lane1 {}

impl U8x for Lane1 {
    const LANES: usize = 1;

    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        Self(src[0])
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        dst[0] = self.0;
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self(value)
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
        Self(0u8.wrapping_sub(u8::from(self.0 == other.0)))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(0u8.wrapping_sub(u8::from(self.0 > other.0)))
    }
    #[inline(always)]
    fn abs_diff(self, other: Self) -> Self {
        Self(self.0.abs_diff(other.0))
    }
}

/// Sixteen lanes held as a plain array.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U8x16Array([u8; 16]);

impl Sealed for U8x16Array {}

impl U8x16Array {
    #[inline(always)]
    fn zip(self, other: Self, op: impl Fn(u8, u8) -> u8) -> Self {
        let mut out = [0; 16];
        for ((out, a), b) in out.iter_mut().zip(self.0).zip(other.0) {
            *out = op(a, b);
        }
        Self(out)
    }
}

impl U8x for U8x16Array {
    const LANES: usize = 16;

    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        Self(src[..16].try_into().expect("16-byte chunk"))
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        dst[..16].copy_from_slice(&self.0);
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self([value; 16])
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        self.zip(other, u8::min)
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        self.zip(other, u8::max)
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        self.zip(other, u8::saturating_add)
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        self.zip(other, u8::saturating_sub)
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        self.zip(other, |a, b| a & b)
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        self.zip(other, |a, b| a | b)
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        self.zip(other, |a, b| a ^ b)
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        self.zip(other, |a, b| 0u8.wrapping_sub(u8::from(a == b)))
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        self.zip(other, |a, b| 0u8.wrapping_sub(u8::from(a > b)))
    }
    #[inline(always)]
    fn abs_diff(self, other: Self) -> Self {
        self.zip(other, u8::abs_diff)
    }
}
