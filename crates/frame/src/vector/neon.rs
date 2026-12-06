//! NEON lane type. NEON is architecturally guaranteed on aarch64, so the
//! `neon` feature is a compile-time choice with no runtime detection.
#![allow(unsafe_code)]

use core::arch::aarch64::*;

use super::{F32x, F64x, I16x, I32x, U8Kernel, U8x, sealed::Sealed, unzip4};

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
    const FAST_CHANNEL_SPLIT: bool = true;
    type I16 = NeonI16;

    #[inline(always)]
    fn widen(self) -> [NeonI16; 2] {
        unsafe {
            [
                NeonI16(vreinterpretq_s16_u16(vmovl_u8(vget_low_u8(self.0)))),
                NeonI16(vreinterpretq_s16_u16(vmovl_high_u8(self.0))),
            ]
        }
    }
    #[inline(always)]
    fn narrow_sat(parts: [NeonI16; 2]) -> Self {
        Self(unsafe { vqmovun_high_s16(vqmovun_s16(parts[0].0), parts[1].0) })
    }
    #[inline(always)]
    fn narrow_mask(parts: [NeonI16; 2]) -> Self {
        Self(unsafe { vreinterpretq_u8_s8(vqmovn_high_s16(vqmovn_s16(parts[0].0), parts[1].0)) })
    }
    #[inline(always)]
    fn reverse_quads(self) -> Self {
        unsafe {
            let halves = vrev64q_u32(vreinterpretq_u32_u8(self.0));
            Self(vreinterpretq_u8_u32(vextq_u32::<2>(halves, halves)))
        }
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        unsafe {
            let halves = vrev64q_u8(self.0);
            Self(vextq_u8::<8>(halves, halves))
        }
    }
    /// One three-register `tbl` per output register.
    #[inline(always)]
    fn reverse_triples([r0, r1, r2]: [Self; 3]) -> [Self; 3] {
        unsafe {
            let table = uint8x16x3_t(r0.0, r1.0, r2.0);
            [
                Self(vqtbl3q_u8(table, vld1q_u8(REVERSE_TRIPLES[0].as_ptr()))),
                Self(vqtbl3q_u8(table, vld1q_u8(REVERSE_TRIPLES[1].as_ptr()))),
                Self(vqtbl3q_u8(table, vld1q_u8(REVERSE_TRIPLES[2].as_ptr()))),
            ]
        }
    }
    #[inline(always)]
    fn zip_quads(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let (a, b) = (vreinterpretq_u32_u8(a.0), vreinterpretq_u32_u8(b.0));
            [
                Self(vreinterpretq_u8_u32(vzip1q_u32(a, b))),
                Self(vreinterpretq_u8_u32(vzip2q_u32(a, b))),
            ]
        }
    }
    #[inline(always)]
    fn unzip_quads(a: Self, b: Self) -> [Self; 2] {
        unsafe {
            let (a, b) = (vreinterpretq_u32_u8(a.0), vreinterpretq_u32_u8(b.0));
            [
                Self(vreinterpretq_u8_u32(vuzp1q_u32(a, b))),
                Self(vreinterpretq_u8_u32(vuzp2q_u32(a, b))),
            ]
        }
    }
    #[inline(always)]
    fn concat_shift<const K: usize>(a: Self, b: Self) -> Self {
        Self(neon_concat_shift(a.0, b.0, K))
    }
    #[inline(always)]
    fn concat_shift_back<const K: usize>(a: Self, b: Self) -> Self {
        assert!(K <= 16, "concat shift past the register");
        Self(neon_concat_shift(a.0, b.0, 16 - K))
    }
    #[inline(always)]
    fn lookup16(self, table: &[u8; 16]) -> Self {
        Self(unsafe { vqtbl1q_u8(vld1q_u8(table.as_ptr()), self.0) })
    }
    /// Four 64-byte `tbl` lookups; each zeroes lanes outside its quarter,
    /// and stepping the index down by 64 wraps lower lanes out of range.
    #[inline(always)]
    fn lookup256(self, table: &[u8; 256]) -> Self {
        unsafe {
            let step = vdupq_n_u8(64);
            let index1 = vsubq_u8(self.0, step);
            let index2 = vsubq_u8(index1, step);
            let index3 = vsubq_u8(index2, step);
            let low = vorrq_u8(
                vqtbl4q_u8(vld1q_u8_x4(table.as_ptr()), self.0),
                vqtbl4q_u8(vld1q_u8_x4(table[64..].as_ptr()), index1),
            );
            let high = vorrq_u8(
                vqtbl4q_u8(vld1q_u8_x4(table[128..].as_ptr()), index2),
                vqtbl4q_u8(vld1q_u8_x4(table[192..].as_ptr()), index3),
            );
            Self(vorrq_u8(low, high))
        }
    }
    #[inline(always)]
    fn sum_abs_diff(self, other: Self) -> u32 {
        u32::from(unsafe { vaddlvq_u8(vabdq_u8(self.0, other.0)) })
    }
    #[inline(always)]
    fn unzip(a: Self, b: Self) -> [Self; 2] {
        unsafe { [Self(vuzp1q_u8(a.0, b.0)), Self(vuzp2q_u8(a.0, b.0))] }
    }
    #[inline(always)]
    fn zip(a: Self, b: Self) -> [Self; 2] {
        unsafe { [Self(vzip1q_u8(a.0, b.0)), Self(vzip2q_u8(a.0, b.0))] }
    }
    #[inline(always)]
    fn pair_sums(self, next: Self) -> [NeonI16; 2] {
        unsafe {
            [
                NeonI16(vreinterpretq_s16_u16(vpaddlq_u8(self.0))),
                NeonI16(vreinterpretq_s16_u16(vpaddlq_u8(next.0))),
            ]
        }
    }
    #[inline(always)]
    fn any(self) -> bool {
        unsafe { vmaxvq_u8(self.0) != 0 }
    }
    /// Narrowing the lane mask by 4 bits leaves one nibble per lane in a
    /// 64-bit word.
    #[inline(always)]
    fn first_set_lane(self) -> Option<usize> {
        let nibbles = unsafe {
            let set = vreinterpretq_u16_u8(vtstq_u8(self.0, self.0));
            vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(set)))
        };
        (nibbles != 0).then(|| nibbles.trailing_zeros() as usize / 4)
    }
    #[inline(always)]
    fn load2(src: &[u8]) -> [Self; 2] {
        assert!(src.len() >= 32);
        let planes = unsafe { vld2q_u8(src.as_ptr()) };
        [Self(planes.0), Self(planes.1)]
    }
    #[inline(always)]
    fn store2(channels: [Self; 2], dst: &mut [u8]) {
        assert!(dst.len() >= 32);
        unsafe { vst2q_u8(dst.as_mut_ptr(), uint8x16x2_t(channels[0].0, channels[1].0)) }
    }
    #[inline(always)]
    fn load3(src: &[u8]) -> [Self; 3] {
        assert!(src.len() >= 48);
        let planes = unsafe { vld3q_u8(src.as_ptr()) };
        [Self(planes.0), Self(planes.1), Self(planes.2)]
    }
    #[inline(always)]
    fn store3(channels: [Self; 3], dst: &mut [u8]) {
        assert!(dst.len() >= 48);
        unsafe {
            vst3q_u8(
                dst.as_mut_ptr(),
                uint8x16x3_t(channels[0].0, channels[1].0, channels[2].0),
            );
        }
    }
    /// Two `uzp` rounds measured faster than `ld4` on the Cortex-A76.
    #[inline(always)]
    fn load4(src: &[u8]) -> [Self; 4] {
        unzip4(src)
    }
    #[inline(always)]
    fn store4(channels: [Self; 4], dst: &mut [u8]) {
        assert!(dst.len() >= 64);
        unsafe {
            vst4q_u8(
                dst.as_mut_ptr(),
                uint8x16x4_t(channels[0].0, channels[1].0, channels[2].0, channels[3].0),
            );
        }
    }

    #[inline(always)]
    fn to_i32_bits(self) -> NeonI32 {
        NeonI32(unsafe { vreinterpretq_s32_u8(self.0) })
    }
    #[inline(always)]
    fn from_i32_bits(bits: NeonI32) -> Self {
        Self(unsafe { vreinterpretq_u8_s32(bits.0) })
    }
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
    #[inline(always)]
    fn popcount(self) -> Self {
        Self(unsafe { vcntq_u8(self.0) })
    }
    /// Tree of seven `sri` (depth 3, zero constants): each lane of `masks[k]`
    /// is `0x00` or `0xFF`, so top bits shift right into place cleanly.
    #[inline(always)]
    fn pack_mask_bits(masks: [Self; 8]) -> Self {
        unsafe {
            let p0 = vsriq_n_u8::<1>(masks[0].0, masks[1].0);
            let p1 = vsriq_n_u8::<1>(masks[2].0, masks[3].0);
            let p2 = vsriq_n_u8::<1>(masks[4].0, masks[5].0);
            let p3 = vsriq_n_u8::<1>(masks[6].0, masks[7].0);
            let q0 = vsriq_n_u8::<2>(p0, p1);
            let q1 = vsriq_n_u8::<2>(p2, p3);
            Self(vsriq_n_u8::<4>(q0, q1))
        }
    }
    #[inline(always)]
    fn store_u16(self, dst: &mut [u16]) {
        assert!(dst.len() >= 16);
        unsafe {
            let lo = vmovl_u8(vget_low_u8(self.0));
            let hi = vmovl_high_u8(self.0);
            vst1q_u16(dst.as_mut_ptr(), lo);
            vst1q_u16(dst.as_mut_ptr().add(8), hi);
        }
    }
}

/// [`U8x::concat_shift`] by `k` bytes: `ext`. `k` is a constant after
/// inlining, so the match folds to one arm.
#[inline(always)]
fn neon_concat_shift(a: uint8x16_t, b: uint8x16_t, k: usize) -> uint8x16_t {
    macro_rules! arms {
        ($($k:literal)*) => {
            match k {
                $($k => unsafe { vextq_u8::<$k>(a, b) },)*
                16 => b,
                _ => panic!("concat shift past the register"),
            }
        };
    }
    arms!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15)
}

/// `tbl` indices of [`U8x::reverse_triples`]: output byte `j` of the
/// 48-byte block takes source byte `3 * (15 - j / 3) + j % 3`.
const REVERSE_TRIPLES: [[u8; 16]; 3] = {
    let mut indices = [[0u8; 16]; 3];
    let mut out = 0;
    while out < 48 {
        indices[out / 16][out % 16] = (3 * (15 - out / 3) + out % 3) as u8;
        out += 1;
    }
    indices
};

#[derive(Clone, Copy)]
pub(super) struct NeonI16(int16x8_t);
#[derive(Clone, Copy)]
pub(super) struct NeonI32(int32x4_t);

impl Sealed for NeonI16 {}
impl Sealed for NeonI32 {}

// SAFETY (all methods below): NEON is part of the aarch64 baseline.
impl I16x for NeonI16 {
    type I32 = NeonI32;

    /// Full 32-bit products, then the odd (high) 16-bit halves.
    #[inline(always)]
    fn mul_high(self, other: Self) -> Self {
        unsafe {
            let low = vmull_s16(vget_low_s16(self.0), vget_low_s16(other.0));
            let high = vmull_high_s16(self.0, other.0);
            Self(vuzp2q_s16(
                vreinterpretq_s16_s32(low),
                vreinterpretq_s16_s32(high),
            ))
        }
    }
    #[inline(always)]
    fn mul_high_unsigned(self, other: Self) -> Self {
        unsafe {
            let (lhs, rhs) = (
                vreinterpretq_u16_s16(self.0),
                vreinterpretq_u16_s16(other.0),
            );
            let low = vmull_u16(vget_low_u16(lhs), vget_low_u16(rhs));
            let high = vmull_high_u16(lhs, rhs);
            Self(vreinterpretq_s16_u16(vuzp2q_u16(
                vreinterpretq_u16_u32(low),
                vreinterpretq_u16_u32(high),
            )))
        }
    }
    #[inline(always)]
    fn mul_add_pairs(self, other: Self) -> NeonI32 {
        unsafe {
            let low = vmull_s16(vget_low_s16(self.0), vget_low_s16(other.0));
            let high = vmull_high_s16(self.0, other.0);
            NeonI32(vpaddq_s32(low, high))
        }
    }
    const LANES: usize = 8;

    #[inline(always)]
    fn load(src: &[i16]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { vld1q_s16(src.as_ptr()) })
    }
    #[inline(always)]
    fn load_u16(src: &[u16]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { vld1q_s16(src.as_ptr().cast()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i16]) {
        assert!(dst.len() >= 8);
        unsafe { vst1q_s16(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { vreinterpretq_s16_u16(vceqq_s16(self.0, other.0)) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { vreinterpretq_s16_u16(vcgtq_s16(self.0, other.0)) })
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(unsafe { vandq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(unsafe { vorrq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(unsafe { veorq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe { vbslq_s16(vreinterpretq_u16_s16(mask.0), if_set.0, if_clear.0) })
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(unsafe { vdupq_n_s16(-1) })
    }

    #[inline(always)]
    fn splat(value: i16) -> Self {
        Self(unsafe { vdupq_n_s16(value) })
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(unsafe { vaddq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn saturating_add(self, other: Self) -> Self {
        Self(unsafe { vqaddq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(unsafe { vsubq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(unsafe { vmulq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { vminq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { vmaxq_s16(self.0, other.0) })
    }
    #[inline(always)]
    fn min_lane(self) -> i16 {
        unsafe { vminvq_s16(self.0) }
    }
    #[inline(always)]
    fn load_u8(src: &[u8]) -> Self {
        assert!(src.len() >= 8);
        Self(unsafe { vreinterpretq_s16_u16(vmovl_u8(vld1_u8(src.as_ptr()))) })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { vshrq_n_s16::<N>(self.0) })
    }
    #[inline(always)]
    fn shr_logical<const N: i32>(self) -> Self {
        Self(unsafe { vreinterpretq_s16_u16(vshrq_n_u16::<N>(vreinterpretq_u16_s16(self.0))) })
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(unsafe { vshlq_n_s16::<N>(self.0) })
    }
    #[inline(always)]
    fn widen(self) -> [NeonI32; 2] {
        unsafe {
            [
                NeonI32(vmovl_s16(vget_low_s16(self.0))),
                NeonI32(vmovl_high_s16(self.0)),
            ]
        }
    }
    #[inline(always)]
    fn narrow_sat(parts: [NeonI32; 2]) -> Self {
        Self(unsafe { vqmovn_high_s32(vqmovn_s32(parts[0].0), parts[1].0) })
    }
}

impl I32x for NeonI32 {
    type F32 = NeonF32;
    const LANES: usize = 4;

    /// Four `ld1` windows combined into two registers, shifted down by
    /// `ushl` where a window moved back, then split into even and odd
    /// words by `uzp1` / `uzp2`.
    #[inline(always)]
    fn gather_pairs<const STEP: u32>(data: &[u8], offsets: Self) -> [Self; 2] {
        let last = super::window_last(data.len(), STEP);
        unsafe {
            let offsets = vreinterpretq_u32_s32(offsets.0);
            let start = vminq_u32(offsets, vdupq_n_u32(last));
            let mut starts = [0u32; 4];
            vst1q_u32(starts.as_mut_ptr(), start);
            // SAFETY: every start is at most `data.len() - 8`.
            let window =
                |start: u32| vreinterpret_u64_u8(vld1_u8(data.as_ptr().add(start as usize)));
            let mut low = vcombine_u64(window(starts[0]), window(starts[1]));
            let mut high = vcombine_u64(window(starts[2]), window(starts[3]));
            // Bytes moved back, at most eight, as negative bit shifts.
            let back = vminq_u32(vsubq_u32(offsets, start), vdupq_n_u32(8));
            let bits = vnegq_s32(vreinterpretq_s32_u32(vshlq_n_u32::<3>(back)));
            low = vshlq_u64(low, vmovl_s32(vget_low_s32(bits)));
            high = vshlq_u64(high, vmovl_s32(vget_high_s32(bits)));
            let step = vdupq_n_s64(-8 * STEP as i64);
            let (low32, high32) = (vreinterpretq_u32_u64(low), vreinterpretq_u32_u64(high));
            let right = if STEP == 4 {
                vuzp2q_u32(low32, high32)
            } else {
                vuzp1q_u32(
                    vreinterpretq_u32_u64(vshlq_u64(low, step)),
                    vreinterpretq_u32_u64(vshlq_u64(high, step)),
                )
            };
            [
                Self(vreinterpretq_s32_u32(vuzp1q_u32(low32, high32))),
                Self(vreinterpretq_s32_u32(right)),
            ]
        }
    }

    /// Four clamped 4-byte unaligned loads assembled directly into one
    /// register (no 8-byte window shift or `uzp`).
    #[inline(always)]
    fn gather_le32(data: &[u8], offsets: Self) -> Self {
        let last = super::word_last(data.len());
        unsafe {
            let starts = vminq_u32(vreinterpretq_u32_s32(offsets.0), vdupq_n_u32(last));
            let base = data.as_ptr();
            // SAFETY: every lane of `starts` is at most `data.len() - 4`, so
            // a four-byte unaligned load stays inside `data`.
            let l0 = core::ptr::read_unaligned(
                base.add(vgetq_lane_u32::<0>(starts) as usize).cast::<u32>(),
            );
            let l1 = core::ptr::read_unaligned(
                base.add(vgetq_lane_u32::<1>(starts) as usize).cast::<u32>(),
            );
            let l2 = core::ptr::read_unaligned(
                base.add(vgetq_lane_u32::<2>(starts) as usize).cast::<u32>(),
            );
            let l3 = core::ptr::read_unaligned(
                base.add(vgetq_lane_u32::<3>(starts) as usize).cast::<u32>(),
            );
            let words = [l0, l1, l2, l3];
            Self(vreinterpretq_s32_u32(vld1q_u32(words.as_ptr())))
        }
    }

    #[inline(always)]
    fn store_u8_clamped(self, dst: &mut [u8]) {
        assert!(dst.len() >= 4);
        let packed = unsafe {
            let u16s = vqmovun_s32(self.0);
            let u8s = vqmovn_u16(vcombine_u16(u16s, u16s));
            vget_lane_u32::<0>(vreinterpret_u32_u8(u8s))
        };
        dst[..4].copy_from_slice(&packed.to_ne_bytes());
    }

    #[inline(always)]
    fn load(src: &[i32]) -> Self {
        assert!(src.len() >= 4);
        Self(unsafe { vld1q_s32(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [i32]) {
        assert!(dst.len() >= 4);
        unsafe { vst1q_s32(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn load_bytes(src: &[u8]) -> Self {
        assert!(src.len() >= 16);
        Self(unsafe { vreinterpretq_s32_u8(vld1q_u8(src.as_ptr())) })
    }
    #[inline(always)]
    fn store_bytes(self, dst: &mut [u8]) {
        assert!(dst.len() >= 16);
        unsafe { vst1q_u8(dst.as_mut_ptr(), vreinterpretq_u8_s32(self.0)) }
    }
    #[inline(always)]
    fn to_f32(self) -> NeonF32 {
        NeonF32(unsafe { vcvtq_f32_s32(self.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> Self {
        Self(unsafe { vreinterpretq_s32_u32(vceqq_s32(self.0, other.0)) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> Self {
        Self(unsafe { vreinterpretq_s32_u32(vcgtq_s32(self.0, other.0)) })
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        Self(unsafe { vandq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        Self(unsafe { vorrq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        Self(unsafe { veorq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn select(mask: Self, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe { vbslq_s32(vreinterpretq_u32_s32(mask.0), if_set.0, if_clear.0) })
    }
    #[inline(always)]
    fn all_ones() -> Self {
        Self(unsafe { vdupq_n_s32(-1) })
    }
    #[inline(always)]
    fn splat(value: i32) -> Self {
        Self(unsafe { vdupq_n_s32(value) })
    }
    #[inline(always)]
    fn wrapping_add(self, other: Self) -> Self {
        Self(unsafe { vaddq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_sub(self, other: Self) -> Self {
        Self(unsafe { vsubq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn wrapping_mul(self, other: Self) -> Self {
        Self(unsafe { vmulq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { vminq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { vmaxq_s32(self.0, other.0) })
    }
    #[inline(always)]
    fn shr<const N: i32>(self) -> Self {
        Self(unsafe { vshrq_n_s32::<N>(self.0) })
    }
    #[inline(always)]
    fn shl<const N: i32>(self) -> Self {
        Self(unsafe { vshlq_n_s32::<N>(self.0) })
    }
}

#[derive(Clone, Copy)]
pub(super) struct NeonF32(float32x4_t);

impl Sealed for NeonF32 {}

// SAFETY (all methods): NEON is part of the aarch64 baseline. Loads and
// stores check the slice length first.
impl F32x for NeonF32 {
    type I32 = NeonI32;
    type F64 = NeonF64;
    const LANES: usize = 4;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        Self(unsafe { vdupq_n_f32(value) })
    }
    #[inline(always)]
    fn load(src: &[f32]) -> Self {
        assert!(src.len() >= 4);
        Self(unsafe { vld1q_f32(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [f32]) {
        assert!(dst.len() >= 4);
        unsafe { vst1q_f32(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(unsafe { vaddq_f32(self.0, other.0) })
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(unsafe { vsubq_f32(self.0, other.0) })
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(unsafe { vmulq_f32(self.0, other.0) })
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(unsafe { vdivq_f32(self.0, other.0) })
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        Self(unsafe { vsqrtq_f32(self.0) })
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        Self(unsafe { vminq_f32(self.0, other.0) })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        Self(unsafe { vmaxq_f32(self.0, other.0) })
    }
    #[inline(always)]
    fn abs(self) -> Self {
        Self(unsafe { vabsq_f32(self.0) })
    }
    #[inline(always)]
    fn eq_mask(self, other: Self) -> NeonI32 {
        NeonI32(unsafe { vreinterpretq_s32_u32(vceqq_f32(self.0, other.0)) })
    }
    #[inline(always)]
    fn gt_mask(self, other: Self) -> NeonI32 {
        NeonI32(unsafe { vreinterpretq_s32_u32(vcgtq_f32(self.0, other.0)) })
    }
    #[inline(always)]
    fn ge_mask(self, other: Self) -> NeonI32 {
        NeonI32(unsafe { vreinterpretq_s32_u32(vcgeq_f32(self.0, other.0)) })
    }
    #[inline(always)]
    fn select(mask: NeonI32, if_set: Self, if_clear: Self) -> Self {
        Self(unsafe { vbslq_f32(vreinterpretq_u32_s32(mask.0), if_set.0, if_clear.0) })
    }
    #[inline(always)]
    fn to_i32_trunc(self) -> NeonI32 {
        NeonI32(unsafe { vcvtq_s32_f32(self.0) })
    }
    #[inline(always)]
    fn mul_add(self, mul: Self, add: Self) -> Self {
        Self(unsafe { vfmaq_f32(add.0, self.0, mul.0) })
    }
    #[inline(always)]
    fn to_bits(self) -> NeonI32 {
        NeonI32(unsafe { vreinterpretq_s32_f32(self.0) })
    }
    #[inline(always)]
    fn from_bits(bits: NeonI32) -> Self {
        Self(unsafe { vreinterpretq_f32_s32(bits.0) })
    }
    /// `fcvtas` rounds to nearest with ties away from zero.
    #[inline(always)]
    fn round_half_away(self) -> NeonI32 {
        NeonI32(unsafe { vcvtaq_s32_f32(self.0) })
    }
}

#[derive(Clone, Copy)]
pub(super) struct NeonF64(float64x2_t);

impl Sealed for NeonF64 {}

// SAFETY (all methods): NEON is part of the aarch64 baseline. Loads and
// stores check the slice length first.
impl F64x for NeonF64 {
    const LANES: usize = 2;

    #[inline(always)]
    fn splat(value: f64) -> Self {
        Self(unsafe { vdupq_n_f64(value) })
    }
    #[inline(always)]
    fn load(src: &[f64]) -> Self {
        assert!(src.len() >= 2);
        Self(unsafe { vld1q_f64(src.as_ptr()) })
    }
    #[inline(always)]
    fn store(self, dst: &mut [f64]) {
        assert!(dst.len() >= 2);
        unsafe { vst1q_f64(dst.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self(unsafe { vaddq_f64(self.0, other.0) })
    }
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self(unsafe { vsubq_f64(self.0, other.0) })
    }
    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self(unsafe { vmulq_f64(self.0, other.0) })
    }
    #[inline(always)]
    fn div(self, other: Self) -> Self {
        Self(unsafe { vdivq_f64(self.0, other.0) })
    }
    /// `fcvtn` rounds with the current mode, round to nearest even.
    #[inline(always)]
    fn store_f32(self, dst: &mut [f32]) {
        assert!(dst.len() >= 2);
        unsafe { vst1_f32(dst.as_mut_ptr(), vcvt_f32_f64(self.0)) }
    }
}
