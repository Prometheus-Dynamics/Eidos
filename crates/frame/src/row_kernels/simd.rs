#![allow(unsafe_code)]

//! Portable SIMD row kernels.
//!
//! These kernels use a stable, safe 16-lane vector abstraction. Architecture-
//! specific backends retain dispatch priority; this module is the vector
//! fallback for builds that enable `simd` without selecting `x86` or `neon`.
//! Every operation handles its scalar tail so callers get identical semantics
//! for all row widths.

use crate::{BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode, PackedChannels};
use wide::{i16x8, u8x16, u16x8};

/// Number of `u8` lanes processed by one portable vector.
pub const U8_LANES: usize = 16;

/// Number of output pixels produced by one portable 3x3 gradient vector.
pub const GRADIENT_LANES: usize = 8;

/// Describes whether this target lowers the portable vector to hardware SIMD.
///
/// `wide` provides a scalar array fallback on targets without one of these
/// baseline vector features. Keeping that state visible prevents callers from
/// reporting a hardware SIMD backend when the target is using that fallback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortableSimdAcceleration {
    Hardware,
    ScalarFallback,
}

/// Returns the acceleration available to the portable `u8` row kernels.
#[must_use]
pub const fn acceleration() -> PortableSimdAcceleration {
    if cfg!(any(
        target_feature = "sse2",
        target_feature = "simd128",
        all(target_feature = "neon", target_arch = "aarch64")
    )) {
        PortableSimdAcceleration::Hardware
    } else {
        PortableSimdAcceleration::ScalarFallback
    }
}

/// Whether the portable `u8` row kernels use hardware SIMD on this target.
#[must_use]
pub const fn is_hardware_accelerated() -> bool {
    matches!(acceleration(), PortableSimdAcceleration::Hardware)
}

/// Whether portable SIMD is the preferred pointwise `u8` backend in this build.
///
/// An explicitly enabled architecture backend keeps priority on its matching
/// target. This helper is intended for capability matrices and metrics code;
/// it avoids labelling `x86 + simd` or `neon + simd` execution as portable.
#[must_use]
pub const fn is_preferred_u8_backend() -> bool {
    is_hardware_accelerated()
        && !cfg!(any(
            all(
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ),
            all(feature = "neon", target_arch = "aarch64")
        ))
}

/// Whether the portable 3x3 gradient kernel is preferred on this target.
///
/// Gradient rows need byte-to-`i16` widening. The kernel uses an
/// unpack-and-bitcast form rather than `wide`'s scalar lane conversion, but
/// that representation is only valid on little-endian targets. On AArch64,
/// `wide` still expands the generic form into more shuffles than the
/// auto-vectorized scalar loop. The SSE2 form is also slower than that loop;
/// explicit `neon` and `x86` backends own those routes. Keeping this decision
/// operation-specific avoids disabling unrelated portable kernels.
#[must_use]
pub const fn gradient_is_preferred() -> bool {
    is_preferred_u8_backend()
        && cfg!(target_endian = "little")
        && !cfg!(any(
            target_feature = "sse2",
            all(target_arch = "aarch64", target_feature = "neon")
        ))
}

/// Whether the portable packed-color luma kernel has an efficient byte
/// swizzle on this compilation target.
///
/// Plain x86-64 guarantees SSE2 but not SSSE3; `wide` must emulate its byte
/// table lookup there and the scalar loop is faster. AArch64 NEON, wasm
/// SIMD128, and explicitly SSSE3-enabled targets have a native swizzle.
#[must_use]
pub const fn packed_luma_is_preferred() -> bool {
    cfg!(any(
        target_feature = "ssse3",
        target_feature = "simd128",
        all(target_feature = "neon", target_arch = "aarch64")
    ))
}

#[inline]
fn vector_prefix(len: usize) -> usize {
    len / U8_LANES * U8_LANES
}

#[inline]
fn load(chunk: &[u8]) -> u8x16 {
    let lanes: [u8; U8_LANES] = chunk
        .try_into()
        .expect("portable SIMD chunks always contain exactly 16 bytes");
    u8x16::new(lanes)
}

#[inline]
fn load_u16(chunk: &[u16]) -> u16x8 {
    let lanes: [u16; GRADIENT_LANES] = chunk
        .try_into()
        .expect("portable SIMD u16 chunks always contain exactly 8 lanes");
    u16x8::new(lanes)
}

#[inline]
fn store(value: u8x16, chunk: &mut [u8]) {
    chunk.copy_from_slice(&value.to_array());
}

#[inline]
fn load_u8_pairs(chunk: &[u8]) -> i16x8 {
    let bytes: [u8; U8_LANES] = chunk
        .try_into()
        .expect("portable SIMD pair loads always contain exactly 16 bytes");
    i16x8::new([
        u16::from_le_bytes([bytes[0], bytes[1]]) as i16,
        u16::from_le_bytes([bytes[2], bytes[3]]) as i16,
        u16::from_le_bytes([bytes[4], bytes[5]]) as i16,
        u16::from_le_bytes([bytes[6], bytes[7]]) as i16,
        u16::from_le_bytes([bytes[8], bytes[9]]) as i16,
        u16::from_le_bytes([bytes[10], bytes[11]]) as i16,
        u16::from_le_bytes([bytes[12], bytes[13]]) as i16,
        u16::from_le_bytes([bytes[14], bytes[15]]) as i16,
    ])
}

#[inline]
fn even_bytes_as_i16(pairs: i16x8) -> i16x8 {
    pairs & i16x8::splat(0x00ff)
}

#[inline]
fn odd_bytes_as_i16(pairs: i16x8) -> i16x8 {
    (pairs >> 8) & i16x8::splat(0x00ff)
}

/// Selects every second byte from the vector prefix of a row being reduced by two.
///
/// The return value is the number of destination pixels written. It is always
/// a multiple of 16; the caller owns the exact scalar tail. Pair loads avoid a
/// target-specific byte shuffle, so the same safe kernel lowers to SSE2, NEON,
/// or wasm SIMD128 through `wide`.
pub fn downscale_nearest_half_u8_prefix(src: &[u8], dst: &mut [u8]) -> usize {
    let len = dst.len().min(src.len() / 2);
    let prefix = vector_prefix(len);
    for x in (0..prefix).step_by(U8_LANES) {
        let src_offset = x * 2;
        let first = even_bytes_as_i16(load_u8_pairs(&src[src_offset..src_offset + U8_LANES]));
        let second = even_bytes_as_i16(load_u8_pairs(
            &src[src_offset + U8_LANES..src_offset + 2 * U8_LANES],
        ));
        store(
            u8x16::narrow_i16x8(first, second),
            &mut dst[x..x + U8_LANES],
        );
    }
    prefix
}

/// Computes exact rounded 2x2 area samples for the vector prefix of two rows.
///
/// Each result is `(a + b + c + d + 2) >> 2`, matching the scalar resize
/// oracle for every `u8` input. The caller owns the remaining scalar tail.
pub fn downscale_area_half_u8_prefix(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> usize {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    let prefix = vector_prefix(len);
    let round = i16x8::splat(2);
    for x in (0..prefix).step_by(U8_LANES) {
        let src_offset = x * 2;
        let top0 = load_u8_pairs(&row0[src_offset..src_offset + U8_LANES]);
        let top1 = load_u8_pairs(&row0[src_offset + U8_LANES..src_offset + 2 * U8_LANES]);
        let bottom0 = load_u8_pairs(&row1[src_offset..src_offset + U8_LANES]);
        let bottom1 = load_u8_pairs(&row1[src_offset + U8_LANES..src_offset + 2 * U8_LANES]);
        let first = (even_bytes_as_i16(top0)
            + odd_bytes_as_i16(top0)
            + even_bytes_as_i16(bottom0)
            + odd_bytes_as_i16(bottom0)
            + round)
            >> 2;
        let second = (even_bytes_as_i16(top1)
            + odd_bytes_as_i16(top1)
            + even_bytes_as_i16(bottom1)
            + odd_bytes_as_i16(bottom1)
            + round)
            >> 2;
        store(
            u8x16::narrow_i16x8(first, second),
            &mut dst[x..x + U8_LANES],
        );
    }
    prefix
}

/// Converts the vector prefix of a packed RGB-family row to rounded Rec.601 luma.
///
/// Eight pixels are deinterleaved with portable byte swizzles, widened, and
/// evaluated as `(77r + 150g + 29b + 128) >> 8`. The return value is the
/// number of output pixels written; callers retain their scalar oracle for the
/// remaining tail.
pub fn packed_luma_row_rounded(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> usize {
    let bytes_per_pixel = channels.bytes_per_pixel();
    let len = width.min(dst.len()).min(src.len() / bytes_per_pixel);
    let prefix = len / GRADIENT_LANES * GRADIENT_LANES;
    let (r, g, b) = match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    };
    let mut x = 0usize;
    while x < prefix {
        let packed = &src[x * bytes_per_pixel..];
        let red = gather_packed_channel_8(packed, bytes_per_pixel, r);
        let green = gather_packed_channel_8(packed, bytes_per_pixel, g);
        let blue = gather_packed_channel_8(packed, bytes_per_pixel, b);
        let luma: u16x8 = (u16x8::from_u8x16_low(red) * u16x8::splat(77)
            + u16x8::from_u8x16_low(green) * u16x8::splat(150)
            + u16x8::from_u8x16_low(blue) * u16x8::splat(29)
            + u16x8::splat(128))
            >> 8;
        for (output, value) in dst[x..x + GRADIENT_LANES].iter_mut().zip(luma.to_array()) {
            *output = value as u8;
        }
        x += GRADIENT_LANES;
    }
    prefix
}

#[inline]
fn gather_packed_channel_8(src: &[u8], bytes_per_pixel: usize, channel: usize) -> u8x16 {
    const ZERO: u8 = 0x80;
    let first = load(&src[..U8_LANES]);
    match bytes_per_pixel {
        3 => {
            // The second overlapping load begins at byte eight. Pixel four
            // therefore starts at lane four and pixel seven at lane thirteen.
            let second = load(&src[8..8 + U8_LANES]);
            first.swizzle_relaxed(u8x16::new([
                channel as u8,
                (3 + channel) as u8,
                (6 + channel) as u8,
                (9 + channel) as u8,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
            ])) | second.swizzle_relaxed(u8x16::new([
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                (4 + channel) as u8,
                (7 + channel) as u8,
                (10 + channel) as u8,
                (13 + channel) as u8,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
            ]))
        }
        4 => {
            let second = load(&src[U8_LANES..2 * U8_LANES]);
            first.swizzle_relaxed(u8x16::new([
                channel as u8,
                (4 + channel) as u8,
                (8 + channel) as u8,
                (12 + channel) as u8,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
            ])) | second.swizzle_relaxed(u8x16::new([
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                channel as u8,
                (4 + channel) as u8,
                (8 + channel) as u8,
                (12 + channel) as u8,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
                ZERO,
            ]))
        }
        _ => unreachable!("packed RGB-family rows use three or four bytes per pixel"),
    }
}

/// Applies an inclusive (`>=`) threshold and writes a binary `0`/`255` mask.
pub fn threshold_luma(level: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let prefix = vector_prefix(len);
    let level = u8x16::splat(level);
    for (src, dst) in src[..prefix]
        .chunks_exact(U8_LANES)
        .zip(dst[..prefix].chunks_exact_mut(U8_LANES))
    {
        store(load(src).simd_ge(level), dst);
    }
    for (src, dst) in src[prefix..len].iter().zip(&mut dst[prefix..len]) {
        *dst = 0u8.wrapping_sub((*src >= level.as_array()[0]) as u8);
    }
    len
}

/// Writes `255` where `min_value <= src <= max_value`, otherwise `0`.
pub fn range_mask(min_value: u8, max_value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let prefix = vector_prefix(len);
    let min_vector = u8x16::splat(min_value);
    let max_vector = u8x16::splat(max_value);
    for (src, dst) in src[..prefix]
        .chunks_exact(U8_LANES)
        .zip(dst[..prefix].chunks_exact_mut(U8_LANES))
    {
        let values = load(src);
        store(values.simd_ge(min_vector) & values.simd_le(max_vector), dst);
    }
    for (src, dst) in src[prefix..len].iter().zip(&mut dst[prefix..len]) {
        *dst = 0u8.wrapping_sub((min_value <= *src && *src <= max_value) as u8);
    }
    len
}

/// Writes `255` where `src == value`, otherwise `0`.
pub fn equal_mask(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let prefix = vector_prefix(len);
    let value_vector = u8x16::splat(value);
    for (src, dst) in src[..prefix]
        .chunks_exact(U8_LANES)
        .zip(dst[..prefix].chunks_exact_mut(U8_LANES))
    {
        store(load(src).simd_eq(value_vector), dst);
    }
    for (src, dst) in src[prefix..len].iter().zip(&mut dst[prefix..len]) {
        *dst = 0u8.wrapping_sub((*src == value) as u8);
    }
    len
}

/// Writes `255` where `src > threshold`, otherwise `0`.
pub fn greater_than_mask(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let prefix = vector_prefix(len);
    let threshold_vector = u8x16::splat(threshold);
    for (src, dst) in src[..prefix]
        .chunks_exact(U8_LANES)
        .zip(dst[..prefix].chunks_exact_mut(U8_LANES))
    {
        store(load(src).simd_gt(threshold_vector), dst);
    }
    for (src, dst) in src[prefix..len].iter().zip(&mut dst[prefix..len]) {
        *dst = 0u8.wrapping_sub((*src > threshold) as u8);
    }
    len
}

/// Computes the absolute difference of two `u8` rows.
pub fn absdiff_u8(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    binary_u8(
        lhs,
        rhs,
        dst,
        |lhs, rhs| lhs.max(rhs) - lhs.min(rhs),
        u8::abs_diff,
    )
}

/// Computes a saturating add of two `u8` rows.
pub fn saturating_add_u8(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    binary_u8(lhs, rhs, dst, u8x16::saturating_add, u8::saturating_add)
}

/// Computes a saturating subtraction of two `u8` rows.
pub fn saturating_sub_u8(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    binary_u8(lhs, rhs, dst, u8x16::saturating_sub, u8::saturating_sub)
}

/// Computes the lane-wise minimum of two `u8` rows.
pub fn min_u8(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    binary_u8(lhs, rhs, dst, u8x16::min, u8::min)
}

/// Computes the lane-wise maximum of two `u8` rows.
pub fn max_u8(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    binary_u8(lhs, rhs, dst, u8x16::max, u8::max)
}

/// Clamps a `u8` row to the inclusive range. Reversed bounds are normalized.
pub fn clamp_u8(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let prefix = vector_prefix(len);
    let (low, high) = if low <= high {
        (low, high)
    } else {
        (high, low)
    };
    let low_vector = u8x16::splat(low);
    let high_vector = u8x16::splat(high);
    for (src, dst) in src[..prefix]
        .chunks_exact(U8_LANES)
        .zip(dst[..prefix].chunks_exact_mut(U8_LANES))
    {
        store(load(src).max(low_vector).min(high_vector), dst);
    }
    for (src, dst) in src[prefix..len].iter().zip(&mut dst[prefix..len]) {
        *dst = (*src).clamp(low, high);
    }
    len
}

/// Saturating-subtracts a constant from the vector prefix of an in-place row.
///
/// The return value is the first byte not processed. Callers can retain their
/// scalar tail without duplicating the architecture-independent SIMD loop.
pub fn saturating_sub_constant_u8_prefix(row: &mut [u8], value: u8) -> usize {
    let prefix = vector_prefix(row.len());
    let value = u8x16::splat(value);
    for chunk in row[..prefix].chunks_exact_mut(U8_LANES) {
        store(load(chunk).saturating_sub(value), chunk);
    }
    prefix
}

/// Applies saturating add where `mask != 0`, otherwise saturating subtraction,
/// to the vector prefix of an in-place row.
///
/// The return value is the first byte not processed so the public dispatcher
/// can finish any non-vector tail with its scalar oracle.
pub fn masked_saturating_add_else_sub_u8_prefix(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    let prefix = vector_prefix(mask.len().min(row.len()));
    let zero = u8x16::splat(0);
    let add_value = u8x16::splat(add_value);
    let sub_value = u8x16::splat(sub_value);
    for (mask, row) in mask[..prefix]
        .chunks_exact(U8_LANES)
        .zip(row[..prefix].chunks_exact_mut(U8_LANES))
    {
        let values = load(row);
        let active = !load(mask).simd_eq(zero);
        let added = values.saturating_add(add_value);
        let subtracted = values.saturating_sub(sub_value);
        store((active & added) | (!active & subtracted), row);
    }
    prefix
}

/// Writes the vectorizable interior of a binary 3x3 morphology row.
///
/// Every non-zero input byte is normalized to an all-ones mask before the
/// neighborhood reduction, preserving the public mask semantics for values
/// other than 255. Pixel zero and the final pixel remain with the caller's
/// border oracle.
pub fn binary_morphology_3x3_u8_inner_row(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) -> usize {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    let zero = u8x16::splat(0);
    let mut x = 1usize;
    while x + U8_LANES < len {
        let p0 = !load(&prev[x - 1..x - 1 + U8_LANES]).simd_eq(zero);
        let p1 = !load(&prev[x..x + U8_LANES]).simd_eq(zero);
        let p2 = !load(&prev[x + 1..x + 1 + U8_LANES]).simd_eq(zero);
        let c0 = !load(&curr[x - 1..x - 1 + U8_LANES]).simd_eq(zero);
        let c1 = !load(&curr[x..x + U8_LANES]).simd_eq(zero);
        let c2 = !load(&curr[x + 1..x + 1 + U8_LANES]).simd_eq(zero);
        let n0 = !load(&next[x - 1..x - 1 + U8_LANES]).simd_eq(zero);
        let n1 = !load(&next[x..x + U8_LANES]).simd_eq(zero);
        let n2 = !load(&next[x + 1..x + 1 + U8_LANES]).simd_eq(zero);
        let dilated = p0 | p1 | p2 | c0 | c1 | c2 | n0 | n1 | n2;
        let eroded = p0 & p1 & p2 & c0 & c1 & c2 & n0 & n1 & n2;
        let value = match mode {
            BinaryMorphology3x3Mode::Dilate => dilated,
            BinaryMorphology3x3Mode::Erode => eroded,
            BinaryMorphology3x3Mode::Gradient => dilated & !eroded,
        };
        store(value, &mut dst[x..x + U8_LANES]);
        x += U8_LANES;
    }
    x
}

/// Writes the vectorizable interior of a Clamp-border 3x3 median row.
///
/// The fixed compare-exchange network is identical to the scalar oracle but
/// evaluates sixteen independent neighborhoods per vector.
pub fn median_3x3_u8_clamp_interior(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    dst: &mut [u8],
) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    let mut x = 1usize;
    while x + U8_LANES < len {
        let values = [
            load(&row0[x - 1..x - 1 + U8_LANES]),
            load(&row0[x..x + U8_LANES]),
            load(&row0[x + 1..x + 1 + U8_LANES]),
            load(&row1[x - 1..x - 1 + U8_LANES]),
            load(&row1[x..x + U8_LANES]),
            load(&row1[x + 1..x + 1 + U8_LANES]),
            load(&row2[x - 1..x - 1 + U8_LANES]),
            load(&row2[x..x + U8_LANES]),
            load(&row2[x + 1..x + 1 + U8_LANES]),
        ];
        store(median9_u8x16(values), &mut dst[x..x + U8_LANES]);
        x += U8_LANES;
    }
    x
}

#[inline]
fn median9_u8x16(mut values: [u8x16; 9]) -> u8x16 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let a = values[$a];
            let b = values[$b];
            values[$a] = a.min(b);
            values[$b] = a.max(b);
        }};
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
    values[4]
}

/// Writes the vectorizable interior of a Clamp-border cross-sharpen row.
///
/// The kernel is `5 * center - top - left - right - bottom + offset`, saturated
/// to `u8`. Pixel zero and the final pixel remain for the scalar border oracle.
/// Offsets that could overflow the signed 16-bit lanes leave the full interior
/// to that oracle as well.
pub fn cross_sharpen_3x3_u8_clamp_interior(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    dst: &mut [u8],
    offset: i32,
) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    if len == 0 || !(-31_747..=31_492).contains(&offset) {
        return len.min(1);
    }
    let mut x = 1usize;
    let offset = i16x8::splat(offset as i16);
    while x + U8_LANES < len {
        let top = load(&row0[x..x + U8_LANES]);
        let left = load(&row1[x - 1..x - 1 + U8_LANES]);
        let center = load(&row1[x..x + U8_LANES]);
        let right = load(&row1[x + 1..x + 1 + U8_LANES]);
        let bottom = load(&row2[x..x + U8_LANES]);
        let low = cross_sharpen_i16x8(
            i16x8::from_u8x16_low(top),
            i16x8::from_u8x16_low(left),
            i16x8::from_u8x16_low(center),
            i16x8::from_u8x16_low(right),
            i16x8::from_u8x16_low(bottom),
            offset,
        );
        let high = cross_sharpen_i16x8(
            i16x8::from_u8x16_high(top),
            i16x8::from_u8x16_high(left),
            i16x8::from_u8x16_high(center),
            i16x8::from_u8x16_high(right),
            i16x8::from_u8x16_high(bottom),
            offset,
        );
        store(u8x16::narrow_i16x8(low, high), &mut dst[x..x + U8_LANES]);
        x += U8_LANES;
    }
    x
}

#[inline]
fn cross_sharpen_i16x8(
    top: i16x8,
    left: i16x8,
    center: i16x8,
    right: i16x8,
    bottom: i16x8,
    offset: i16x8,
) -> i16x8 {
    center * i16x8::splat(5) - top - left - right - bottom + offset
}

/// Writes the interior of a Clamp-border Sobel/Prewitt/Scharr magnitude row.
///
/// The return value is the first pixel not written. Pixel zero and the final
/// pixel are deliberately left to the caller because their replicated-border
/// neighborhoods are cheaper to handle with the scalar oracle. Every vector
/// lane performs the same integer L1 magnitude and truncating divisor as the
/// public scalar kernel.
pub fn gradient_3x3_magnitude_u8_clamp_interior(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len == 0 {
        return 0;
    }
    match mode {
        Gradient3x3MagnitudeMode::Sobel => {
            gradient_3x3_magnitude_u8_clamp_interior_weighted::<1, 2, 4>(row0, row1, row2, len, dst)
        }
        Gradient3x3MagnitudeMode::Prewitt => {
            gradient_3x3_magnitude_u8_clamp_interior_weighted::<1, 1, 3>(row0, row1, row2, len, dst)
        }
        Gradient3x3MagnitudeMode::Scharr => {
            gradient_3x3_magnitude_u8_clamp_interior_weighted::<3, 10, 16>(
                row0, row1, row2, len, dst,
            )
        }
    }
}

fn gradient_3x3_magnitude_u8_clamp_interior_weighted<
    const CORNER_WEIGHT: i16,
    const CENTER_WEIGHT: i16,
    const DIVISOR: u16,
>(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    len: usize,
    dst: &mut [u8],
) -> usize {
    let mut x = 1usize;
    while x + U8_LANES < len {
        let tl = load(&row0[x - 1..x - 1 + U8_LANES]);
        let tc = load(&row0[x..x + U8_LANES]);
        let tr = load(&row0[x + 1..x + 1 + U8_LANES]);
        let ml = load(&row1[x - 1..x - 1 + U8_LANES]);
        let mr = load(&row1[x + 1..x + 1 + U8_LANES]);
        let bl = load(&row2[x - 1..x - 1 + U8_LANES]);
        let bc = load(&row2[x..x + U8_LANES]);
        let br = load(&row2[x + 1..x + 1 + U8_LANES]);
        let low = gradient_scaled_i16x8::<CORNER_WEIGHT, CENTER_WEIGHT, DIVISOR>([
            widen_u8x16_low(tl),
            widen_u8x16_low(tc),
            widen_u8x16_low(tr),
            widen_u8x16_low(ml),
            widen_u8x16_low(mr),
            widen_u8x16_low(bl),
            widen_u8x16_low(bc),
            widen_u8x16_low(br),
        ]);
        let high = gradient_scaled_i16x8::<CORNER_WEIGHT, CENTER_WEIGHT, DIVISOR>([
            widen_u8x16_high(tl),
            widen_u8x16_high(tc),
            widen_u8x16_high(tr),
            widen_u8x16_high(ml),
            widen_u8x16_high(mr),
            widen_u8x16_high(bl),
            widen_u8x16_high(bc),
            widen_u8x16_high(br),
        ]);
        store(u8x16::narrow_i16x8(low, high), &mut dst[x..x + U8_LANES]);
        x += U8_LANES;
    }
    x
}

#[inline]
fn gradient_scaled_i16x8<const CORNER_WEIGHT: i16, const CENTER_WEIGHT: i16, const DIVISOR: u16>(
    [tl, tc, tr, ml, mr, bl, bc, br]: [i16x8; 8],
) -> i16x8 {
    // The corner transform shares the diagonal work between axes:
    // a + b = tr + br - tl - bl, a - b = bl + br - tl - tr.
    let a = br - tl;
    let b = tr - bl;
    let dx = mr - ml;
    let dy = bc - tc;
    let gx = weighted_gradient_i16x8::<CORNER_WEIGHT, CENTER_WEIGHT>(a + b, dx);
    let gy = weighted_gradient_i16x8::<CORNER_WEIGHT, CENTER_WEIGHT>(a - b, dy);
    let sum = gx.unsigned_abs() + gy.unsigned_abs();
    let scaled = if DIVISOR == 3 {
        // For the Prewitt range (<= 1,530), high-half multiplication by
        // ceil(2^16 / 3) is exactly floor(value / 3).
        sum.mul_keep_high(u16x8::splat(21_846))
    } else if DIVISOR == 4 {
        sum >> 2
    } else {
        debug_assert_eq!(DIVISOR, 16);
        sum >> 4
    };
    wide::bytemuck::cast(scaled)
}

#[inline]
fn weighted_gradient_i16x8<const CORNER_WEIGHT: i16, const CENTER_WEIGHT: i16>(
    corners: i16x8,
    center: i16x8,
) -> i16x8 {
    if CORNER_WEIGHT == 1 && CENTER_WEIGHT == 1 {
        corners + center
    } else if CORNER_WEIGHT == 1 && CENTER_WEIGHT == 2 {
        corners + center + center
    } else {
        corners * i16x8::splat(CORNER_WEIGHT) + center * i16x8::splat(CENTER_WEIGHT)
    }
}

#[cfg(target_endian = "little")]
#[inline]
fn widen_u8x16_low(values: u8x16) -> i16x8 {
    wide::bytemuck::cast(u8x16::unpack_low(values, u8x16::ZERO))
}

#[cfg(target_endian = "little")]
#[inline]
fn widen_u8x16_high(values: u8x16) -> i16x8 {
    wide::bytemuck::cast(u8x16::unpack_high(values, u8x16::ZERO))
}

#[cfg(target_endian = "big")]
#[inline]
fn widen_u8x16_low(values: u8x16) -> i16x8 {
    i16x8::from_u8x16_low(values)
}

#[cfg(target_endian = "big")]
#[inline]
fn widen_u8x16_high(values: u8x16) -> i16x8 {
    i16x8::from_u8x16_high(values)
}

/// Computes a Clamp-border horizontal `[1, 1, 1]` sum into `u16` lanes.
pub fn horizontal_box_3tap_u16(src: &[u8], dst: &mut [u16]) -> usize {
    horizontal_3tap_u16(src, dst, 1)
}

/// Computes a Clamp-border horizontal `[1, 2, 1]` sum into `u16` lanes.
pub fn horizontal_binomial_3tap_u16(src: &[u8], dst: &mut [u16]) -> usize {
    horizontal_3tap_u16(src, dst, 2)
}

fn horizontal_3tap_u16(src: &[u8], dst: &mut [u16], center_weight: u16) -> usize {
    let len = src.len().min(dst.len());
    if len == 0 {
        return 0;
    }
    dst[0] = (center_weight + 1) * u16::from(src[0]) + u16::from(src[len.saturating_sub(1).min(1)]);
    let mut x = 1usize;
    let weight = u16x8::splat(center_weight);
    while x + U8_LANES <= len.saturating_sub(1) {
        let left = load(&src[x - 1..x - 1 + U8_LANES]);
        let center = load(&src[x..x + U8_LANES]);
        let right = load(&src[x + 1..x + 1 + U8_LANES]);
        let low = u16x8::from_u8x16_low(left)
            + u16x8::from_u8x16_low(center) * weight
            + u16x8::from_u8x16_low(right);
        let high = u16x8::from_u8x16_high(left)
            + u16x8::from_u8x16_high(center) * weight
            + u16x8::from_u8x16_high(right);
        dst[x..x + 8].copy_from_slice(&low.to_array());
        dst[x + 8..x + U8_LANES].copy_from_slice(&high.to_array());
        x += U8_LANES;
    }
    while x < len.saturating_sub(1) {
        dst[x] = u16::from(src[x - 1]) + center_weight * u16::from(src[x]) + u16::from(src[x + 1]);
        x += 1;
    }
    if len > 1 {
        dst[len - 1] = u16::from(src[len - 2]) + (center_weight + 1) * u16::from(src[len - 1]);
    }
    len
}

/// Finishes a separable 3x3 box row from three horizontal `[1, 1, 1]` sums.
pub fn vertical_box_3tap_u16_to_u8(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
) -> usize {
    vertical_3tap_u16_to_u8(row0, row1, row2, dst, false)
}

/// Finishes a separable 3x3 binomial row from three horizontal `[1, 2, 1]` sums.
pub fn vertical_binomial_3tap_u16_to_u8(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
) -> usize {
    vertical_3tap_u16_to_u8(row0, row1, row2, dst, true)
}

fn vertical_3tap_u16_to_u8(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    binomial: bool,
) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    let prefix = len / GRADIENT_LANES * GRADIENT_LANES;
    for (((row0, row1), row2), dst) in row0[..prefix]
        .chunks_exact(GRADIENT_LANES)
        .zip(row1[..prefix].chunks_exact(GRADIENT_LANES))
        .zip(row2[..prefix].chunks_exact(GRADIENT_LANES))
        .zip(dst[..prefix].chunks_exact_mut(GRADIENT_LANES))
    {
        let row0 = load_u16(row0);
        let row1 = load_u16(row1);
        let row2 = load_u16(row2);
        let scaled = if binomial {
            (row0 + row1 * u16x8::splat(2) + row2 + u16x8::splat(8)) >> 4
        } else {
            // ceil(2^16 / 9) is exact throughout the rounded 3x3-box
            // numerator range (0..=2,299).
            (row0 + row1 + row2 + u16x8::splat(4)).mul_keep_high(u16x8::splat(7_282))
        };
        for (dst, value) in dst.iter_mut().zip(scaled.to_array()) {
            *dst = value.min(u16::from(u8::MAX)) as u8;
        }
    }
    for x in prefix..len {
        dst[x] = if binomial {
            ((row0[x] + 2 * row1[x] + row2[x] + 8) >> 4) as u8
        } else {
            ((row0[x] + row1[x] + row2[x] + 4) / 9) as u8
        };
    }
    len
}

fn binary_u8(
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
    vector_op: impl Fn(u8x16, u8x16) -> u8x16,
    scalar_op: impl Fn(u8, u8) -> u8,
) -> usize {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let prefix = vector_prefix(len);
    for ((lhs, rhs), dst) in lhs[..prefix]
        .chunks_exact(U8_LANES)
        .zip(rhs[..prefix].chunks_exact(U8_LANES))
        .zip(dst[..prefix].chunks_exact_mut(U8_LANES))
    {
        store(vector_op(load(lhs), load(rhs)), dst);
    }
    for ((lhs, rhs), dst) in lhs[prefix..len]
        .iter()
        .copied()
        .zip(rhs[prefix..len].iter().copied())
        .zip(&mut dst[prefix..len])
    {
        *dst = scalar_op(lhs, rhs);
    }
    len
}

#[derive(Clone, Copy)]
struct SpeckleSortedU8x16 {
    low: u8x16,
    middle: u8x16,
    high: u8x16,
}

#[inline(always)]
fn sort_speckle_triple_u8x16(a: u8x16, b: u8x16, c: u8x16) -> SpeckleSortedU8x16 {
    let low_pair = a.min(b);
    let high_pair = a.max(b);
    SpeckleSortedU8x16 {
        low: low_pair.min(c),
        middle: low_pair.max(high_pair.min(c)),
        high: high_pair.max(c),
    }
}

#[inline(always)]
fn median_speckle_triple_u8x16(a: u8x16, b: u8x16, c: u8x16) -> u8x16 {
    let low_pair = a.min(b);
    let high_pair = a.max(b);
    low_pair.max(high_pair.min(c))
}

#[inline(always)]
fn median_of_speckle_triples_u8x16(
    first: SpeckleSortedU8x16,
    second: SpeckleSortedU8x16,
    third: SpeckleSortedU8x16,
) -> u8x16 {
    let max_low = first.low.max(second.low).max(third.low);
    let middle_middle = median_speckle_triple_u8x16(first.middle, second.middle, third.middle);
    let min_high = first.high.min(second.high).min(third.high);
    median_speckle_triple_u8x16(max_low, middle_middle, min_high)
}

#[inline(always)]
fn select_speckle_u8x16(center: u8x16, median: u8x16, threshold: u8x16) -> u8x16 {
    let difference = center.max(median) - center.min(median);
    difference.simd_ge(threshold).blend(median, center)
}

#[inline(always)]
unsafe fn load_speckle_u8x16(ptr: *const u8) -> u8x16 {
    let lanes = unsafe { ptr.cast::<[u8; U8_LANES]>().read_unaligned() };
    u8x16::new(lanes)
}

#[inline(always)]
unsafe fn store_speckle_u8x16(ptr: *mut u8, value: u8x16) {
    unsafe {
        ptr.cast::<[u8; U8_LANES]>()
            .write_unaligned(value.to_array())
    };
}

/// Writes the complete portable-vector interior of two adjacent Speckle rows.
///
/// Horizontal Clamp borders and the returned tail remain untouched for the
/// shared scalar oracle. `wide` has no efficient cross-vector byte carry on
/// every supported target, so this portable leaf deliberately uses direct
/// overlapping left/center/right loads.
#[inline(never)]
pub fn speckle_3x3_row_pair_interior(
    rows: [&[u8]; 4],
    width: usize,
    threshold: u8,
    dst0: &mut [u8],
    dst1: &mut [u8],
) -> usize {
    let width = super::speckle::clipped_width(rows, width, dst0.len(), dst1.len());
    let end = super::speckle::vector_interior_end(width, U8_LANES);
    let threshold = u8x16::splat(threshold);
    let mut x = usize::from(width != 0);
    while x < end {
        let sorted0 = unsafe {
            sort_speckle_triple_u8x16(
                load_speckle_u8x16(rows[0].as_ptr().add(x - 1)),
                load_speckle_u8x16(rows[0].as_ptr().add(x)),
                load_speckle_u8x16(rows[0].as_ptr().add(x + 1)),
            )
        };
        let center1 = unsafe { load_speckle_u8x16(rows[1].as_ptr().add(x)) };
        let sorted1 = unsafe {
            sort_speckle_triple_u8x16(
                load_speckle_u8x16(rows[1].as_ptr().add(x - 1)),
                center1,
                load_speckle_u8x16(rows[1].as_ptr().add(x + 1)),
            )
        };
        let center2 = unsafe { load_speckle_u8x16(rows[2].as_ptr().add(x)) };
        let sorted2 = unsafe {
            sort_speckle_triple_u8x16(
                load_speckle_u8x16(rows[2].as_ptr().add(x - 1)),
                center2,
                load_speckle_u8x16(rows[2].as_ptr().add(x + 1)),
            )
        };
        let median0 = median_of_speckle_triples_u8x16(sorted0, sorted1, sorted2);
        unsafe {
            store_speckle_u8x16(
                dst0.as_mut_ptr().add(x),
                select_speckle_u8x16(center1, median0, threshold),
            );
        }

        let sorted3 = unsafe {
            sort_speckle_triple_u8x16(
                load_speckle_u8x16(rows[3].as_ptr().add(x - 1)),
                load_speckle_u8x16(rows[3].as_ptr().add(x)),
                load_speckle_u8x16(rows[3].as_ptr().add(x + 1)),
            )
        };
        let median1 = median_of_speckle_triples_u8x16(sorted1, sorted2, sorted3);
        unsafe {
            store_speckle_u8x16(
                dst1.as_mut_ptr().add(x),
                select_speckle_u8x16(center2, median1, threshold),
            );
        }
        x += U8_LANES;
    }
    end
}

impl super::median5_backend::Median5Lanes for u8x16 {
    const LANES: usize = U8_LANES;

    #[inline(always)]
    unsafe fn load(ptr: *const u8) -> Self {
        u8x16::new(unsafe { ptr.cast::<[u8; U8_LANES]>().read_unaligned() })
    }

    #[inline(always)]
    unsafe fn store(ptr: *mut u8, value: Self) {
        unsafe {
            ptr.cast::<[u8; U8_LANES]>()
                .write_unaligned(value.to_array())
        }
    }

    #[inline(always)]
    fn min(self, other: Self) -> Self {
        u8x16::min(self, other)
    }

    #[inline(always)]
    fn max(self, other: Self) -> Self {
        u8x16::max(self, other)
    }
}

/// Writes two adjacent Median 5x5 rows with the portable 16-lane vector.
///
/// Returns `false` without writing when the rows cannot hold one vector, the
/// destinations clip differently, or `scratch` is too small.
pub fn median_5x5_row_pair(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) -> bool {
    // SAFETY: `u8x16` needs no optional target feature.
    unsafe { super::median5_backend::row_pair::<u8x16>(rows, width, dst0, dst1, scratch) }
}
