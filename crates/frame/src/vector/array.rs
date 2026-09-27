//! Portable backends: a single lane for row tails, and 16-lane arrays that
//! the compiler auto-vectorizes. Plain Rust, no intrinsics.

use super::{I16x, I32x, U8x, sealed::Sealed};

/// One lane: the scalar tail of every row driver. Its wider companions keep
/// the value in part 0; part 1 is padding that narrowing ignores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane1(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct I16Lane1(i16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct I32Lane1(i32);

/// Sixteen lanes held as a plain array.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U8x16Array([u8; 16]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct I16x8Array([i16; 8]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct I32x4Array([i32; 4]);

impl Sealed for Lane1 {}
impl Sealed for I16Lane1 {}
impl Sealed for I32Lane1 {}
impl Sealed for U8x16Array {}
impl Sealed for I16x8Array {}
impl Sealed for I32x4Array {}

fn mask(condition: bool) -> u8 {
    0u8.wrapping_sub(u8::from(condition))
}

/// Applies `op` lane by lane. `$lanes` is `.0` for one-lane types and a
/// zipped array for the others.
macro_rules! lanewise {
    (one $ty:ident, $a:expr, $b:expr, $op:expr) => {
        $ty(($op)($a.0, $b.0))
    };
    (array $ty:ident, $a:expr, $b:expr, $op:expr) => {{
        let mut out = $a.0;
        for (out, b) in out.iter_mut().zip($b.0) {
            *out = ($op)(*out, b);
        }
        $ty(out)
    }};
    (map one $ty:ident, $a:expr, $op:expr) => {
        $ty(($op)($a.0))
    };
    (map array $ty:ident, $a:expr, $op:expr) => {{
        let mut out = $a.0;
        for out in &mut out {
            *out = ($op)(*out);
        }
        $ty(out)
    }};
}

macro_rules! impl_u8 {
    ($kind:ident, $ty:ident, $lanes:expr, $i16:ident) => {
        impl U8x for $ty {
            const LANES: usize = $lanes;
            type I16 = $i16;

            #[inline(always)]
            fn load(src: &[u8]) -> Self {
                impl_u8!(@load $kind, $ty, src)
            }
            #[inline(always)]
            fn store(self, dst: &mut [u8]) {
                impl_u8!(@store $kind, self, dst)
            }
            #[inline(always)]
            fn splat(value: u8) -> Self {
                impl_u8!(@splat $kind, $ty, value)
            }
            #[inline(always)]
            fn min(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, u8::min)
            }
            #[inline(always)]
            fn max(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, u8::max)
            }
            #[inline(always)]
            fn saturating_add(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, u8::saturating_add)
            }
            #[inline(always)]
            fn saturating_sub(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, u8::saturating_sub)
            }
            #[inline(always)]
            fn and(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a & b)
            }
            #[inline(always)]
            fn or(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a | b)
            }
            #[inline(always)]
            fn xor(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a ^ b)
            }
            #[inline(always)]
            fn eq_mask(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| mask(a == b))
            }
            #[inline(always)]
            fn gt_mask(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| mask(a > b))
            }
            #[inline(always)]
            fn abs_diff(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, u8::abs_diff)
            }
            #[inline(always)]
            fn widen(self) -> [Self::I16; 2] {
                impl_u8!(@widen $kind, self, $i16)
            }
            #[inline(always)]
            fn narrow_sat(parts: [Self::I16; 2]) -> Self {
                impl_u8!(@narrow $kind, parts, $ty)
            }
            #[inline(always)]
            fn narrow_mask(parts: [Self::I16; 2]) -> Self {
                // Mask lanes are 0 or -1; map -1 to 0xFF.
                let [low, high] = parts;
                Self::narrow_sat([
                    <$i16 as I16x>::splat(0).wrapping_sub(low).wrapping_mul(<$i16 as I16x>::splat(255)),
                    <$i16 as I16x>::splat(0).wrapping_sub(high).wrapping_mul(<$i16 as I16x>::splat(255)),
                ])
            }
            #[inline(always)]
            fn reverse(self) -> Self {
                impl_u8!(@reverse $kind, self, $ty)
            }
        }
    };
    (@reverse one, $self:expr, $ty:ident) => { $self };
    (@reverse array, $self:expr, $ty:ident) => {{
        let mut lanes = $self.0;
        lanes.reverse();
        $ty(lanes)
    }};
    (@load one, $ty:ident, $src:expr) => { $ty($src[0]) };
    (@load array, $ty:ident, $src:expr) => { $ty($src[..16].try_into().expect("16-byte chunk")) };
    (@store one, $self:expr, $dst:expr) => { $dst[0] = $self.0 };
    (@store array, $self:expr, $dst:expr) => { $dst[..16].copy_from_slice(&$self.0) };
    (@splat one, $ty:ident, $v:expr) => { $ty($v) };
    (@splat array, $ty:ident, $v:expr) => { $ty([$v; 16]) };
    (@widen one, $self:expr, $i16:ident) => { [$i16(i16::from($self.0)), $i16(0)] };
    (@widen array, $self:expr, $i16:ident) => {{
        let mut halves = [[0i16; 8]; 2];
        for (index, value) in $self.0.into_iter().enumerate() {
            halves[index / 8][index % 8] = i16::from(value);
        }
        halves.map($i16)
    }};
    (@narrow one, $parts:expr, $ty:ident) => { $ty($parts[0].0.clamp(0, 255) as u8) };
    (@narrow array, $parts:expr, $ty:ident) => {{
        let mut out = [0u8; 16];
        for (index, out) in out.iter_mut().enumerate() {
            *out = $parts[index / 8].0[index % 8].clamp(0, 255) as u8;
        }
        $ty(out)
    }};
}

macro_rules! impl_i16 {
    ($kind:ident, $ty:ident, $i32:ident) => {
        impl I16x for $ty {
            type I32 = $i32;

            #[inline(always)]
            fn splat(value: i16) -> Self {
                impl_i16!(@splat $kind, $ty, value)
            }
            #[inline(always)]
            fn wrapping_add(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i16::wrapping_add)
            }
            #[inline(always)]
            fn wrapping_sub(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i16::wrapping_sub)
            }
            #[inline(always)]
            fn wrapping_mul(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i16::wrapping_mul)
            }
            #[inline(always)]
            fn min(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i16::min)
            }
            #[inline(always)]
            fn max(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i16::max)
            }
            #[inline(always)]
            fn shr<const N: i32>(self) -> Self {
                lanewise!(map $kind $ty, self, |a: i16| a >> N)
            }
            #[inline(always)]
            fn shl<const N: i32>(self) -> Self {
                lanewise!(map $kind $ty, self, |a: i16| a.wrapping_shl(N as u32))
            }
            #[inline(always)]
            fn eq_mask(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| if a == b { -1 } else { 0 })
            }
            #[inline(always)]
            fn gt_mask(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| if a > b { -1 } else { 0 })
            }
            #[inline(always)]
            fn and(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a & b)
            }
            #[inline(always)]
            fn or(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a | b)
            }
            #[inline(always)]
            fn xor(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a ^ b)
            }
            #[inline(always)]
            fn all_ones() -> Self {
                Self::splat(-1)
            }
            #[inline(always)]
            fn widen(self) -> [Self::I32; 2] {
                impl_i16!(@widen $kind, self, $i32)
            }
            #[inline(always)]
            fn narrow_sat(parts: [Self::I32; 2]) -> Self {
                impl_i16!(@narrow $kind, parts, $ty)
            }
        }
    };
    (@splat one, $ty:ident, $v:expr) => { $ty($v) };
    (@splat array, $ty:ident, $v:expr) => { $ty([$v; 8]) };
    (@widen one, $self:expr, $i32:ident) => { [$i32(i32::from($self.0)), $i32(0)] };
    (@widen array, $self:expr, $i32:ident) => {{
        let mut halves = [[0i32; 4]; 2];
        for (index, value) in $self.0.into_iter().enumerate() {
            halves[index / 4][index % 4] = i32::from(value);
        }
        halves.map($i32)
    }};
    (@narrow one, $parts:expr, $ty:ident) => {
        $ty($parts[0].0.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16)
    };
    (@narrow array, $parts:expr, $ty:ident) => {{
        let mut out = [0i16; 8];
        for (index, out) in out.iter_mut().enumerate() {
            *out = $parts[index / 4].0[index % 4]
                .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
        $ty(out)
    }};
}

macro_rules! impl_i32 {
    ($kind:ident, $ty:ident) => {
        impl I32x for $ty {
            #[inline(always)]
            fn splat(value: i32) -> Self {
                impl_i32!(@splat $kind, $ty, value)
            }
            #[inline(always)]
            fn wrapping_add(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i32::wrapping_add)
            }
            #[inline(always)]
            fn wrapping_sub(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i32::wrapping_sub)
            }
            #[inline(always)]
            fn wrapping_mul(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i32::wrapping_mul)
            }
            #[inline(always)]
            fn min(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i32::min)
            }
            #[inline(always)]
            fn max(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, i32::max)
            }
            #[inline(always)]
            fn eq_mask(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| if a == b { -1 } else { 0 })
            }
            #[inline(always)]
            fn gt_mask(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| if a > b { -1 } else { 0 })
            }
            #[inline(always)]
            fn and(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a & b)
            }
            #[inline(always)]
            fn or(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a | b)
            }
            #[inline(always)]
            fn xor(self, other: Self) -> Self {
                lanewise!($kind $ty, self, other, |a, b| a ^ b)
            }
            #[inline(always)]
            fn all_ones() -> Self {
                Self::splat(-1)
            }
            #[inline(always)]
            fn shr<const N: i32>(self) -> Self {
                lanewise!(map $kind $ty, self, |a: i32| a >> N)
            }
            #[inline(always)]
            fn shl<const N: i32>(self) -> Self {
                lanewise!(map $kind $ty, self, |a: i32| a.wrapping_shl(N as u32))
            }
        }
    };
    (@splat one, $ty:ident, $v:expr) => { $ty($v) };
    (@splat array, $ty:ident, $v:expr) => { $ty([$v; 4]) };
}

impl_u8!(one, Lane1, 1, I16Lane1);
impl_u8!(array, U8x16Array, 16, I16x8Array);
impl_i16!(one, I16Lane1, I32Lane1);
impl_i16!(array, I16x8Array, I32x4Array);
impl_i32!(one, I32Lane1);
impl_i32!(array, I32x4Array);
