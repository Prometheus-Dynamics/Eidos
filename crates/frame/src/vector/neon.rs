//! NEON lane type. NEON is architecturally guaranteed on aarch64, so the
//! `neon` feature is a compile-time choice with no runtime detection.
#![allow(unsafe_code)]

use std::arch::aarch64::*;

use super::{U8Kernel, U8x, sealed::Sealed};

pub(super) fn run<K: U8Kernel>(kernel: K) -> K::Output {
    kernel.run::<NeonU8>()
}

#[derive(Clone, Copy)]
pub(super) struct NeonU8(uint8x16_t);

impl Sealed for NeonU8 {}

// SAFETY (all methods): NEON is part of the aarch64 baseline. Loads and
// stores check the slice length first.
impl U8x for NeonU8 {
    const LANES: usize = 16;

    #[inline(always)]
    fn load(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { vld1q_u8(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [u8]) {
        assert!(dst.len() >= 16);
        unsafe { vst1q_u8(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn splat(value: u8) -> Self {
        Self(unsafe { vdupq_n_u8(value) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { vminq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { vmaxq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        Self(unsafe { vqaddq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_sub(self, other: Self) -> Self {
        Self(unsafe { vqsubq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(unsafe { vandq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(unsafe { vorrq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(unsafe { veorq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { vceqq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { vcgtq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn not(self) -> Self {
        Self(unsafe { vmvnq_u8(self.0) })
    }
    #[inline(always)]
    fn abs_diff(self, other: Self) -> Self {
        Self(unsafe { vabdq_u8(self.0, other.0) })
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe { vbslq_u8(mask.0, if_set.0, if_clear.0) })
    }
}
