#![allow(unsafe_code)]

//! Decode grid rows and corner-refiner profile samples on AArch64 NEON.
//! Written, untested on board.
//!
//! A decode grid runs four cells a vector: the cell centres as the
//! scalar code's fused `lerp` (`fmla`) and round-half-away (`fcvtas`); each
//! cell's three window rows as one 4-byte lane load each (the fourth byte
//! masked off), summed by pairwise widening adds; the rounded mean as a
//! multiply and shift, exact for every 3x3 sum. Cells placed by the view's
//! perspective run the same way from their given centres.
//!
//! A profile walks its 16.16 positions in integers as the scalar walk does
//! and reads each sample's two 2-byte tap pairs; the fractions (exact
//! conversions) and the interpolation (the scalar `f32` operations in their
//! order, separate multiplies and adds) run four samples a vector, so every
//! sample is the scalar sample bit for bit.
//!
//! Through a linear-light table (`*_light`) each lane reads the same tap
//! bytes and looks each up in general registers, so a lane holds its four
//! taps' light (16 bits each) where the code walk holds four bytes; the
//! float walk takes `65536 + light / 128` as the bits of the light below a
//! float whose last place is 1/128 (as the code walk takes bytes below
//! 2^23), and the integer walk the scalar `blend_q22`.

use core::arch::aarch64::*;

/// `(sum + 4) / 9` for a 3x3 byte sum (at most 2295) as `((sum + 4) *
/// MEAN_SCALE) >> 16`.
const MEAN_SCALE: u32 = 7282;

/// `dst.copy_from_slice(src)` for at most 15 elements, as fixed-size
/// copies of 8, 4, 2 and 1 (loads and stores in line): a variable-length
/// `copy_from_slice` is a `memcpy` call, which costs more than these short
/// copies themselves.
#[inline(always)]
pub(crate) fn copy_short<T: Copy>(dst: &mut [T], src: &[T]) {
    let n = src.len();
    assert!(n < 16 && dst.len() == n);
    let mut at = 0;
    for width in [8, 4, 2, 1] {
        if n - at >= width {
            dst[at..at + width].copy_from_slice(&src[at..at + width]);
            at += width;
        }
    }
}

/// A whole decode grid: cell `(gx, gy)` of the `n x n` grid (`n` the
/// position rows' length, at most 9) is the rounded 3x3 mean at the rounded
/// point `lerp(lerp-row a, lerp-row b, (gy + 0.5) / n)` (x and y), into
/// `out[gy n + gx]`. False, with nothing promised in `out`, when a window
/// (or its 4-byte row loads) would leave `data`.
pub(super) fn mean3x3_grid(
    data: &[u8],
    stride: usize,
    (ax, bx): (&[f32], &[f32]),
    (ay, by): (&[f32], &[f32]),
    out: &mut [u8],
) -> bool {
    let n = ax.len();
    assert!(n <= 9 && bx.len() == n && ay.len() == n && by.len() == n && out.len() == n * n);
    if n == 0 {
        return true;
    }
    // Each window row is read as four bytes from its top-left index; the
    // index lanes are 32-bit.
    let Some(limit) = data.len().checked_sub(2 * stride + 4) else {
        return false;
    };
    if data.len() > i32::MAX as usize || stride == 0 {
        return false;
    }
    // Lanes past `n` repeat cell 0, so every lane is a real window.
    let pad = |v: &[f32]| {
        let mut lanes = [v[0]; 12];
        copy_short(&mut lanes[..n], v);
        lanes
    };
    let lanes = [pad(ax), pad(bx), pad(ay), pad(by)];
    // SAFETY: NEON is part of the AArch64 base ISA; the position loads are
    // inside the 12-lane arrays, and a chunk's window rows are read only
    // after its indices passed the bounds test (column below `stride`, row
    // at most `limit / stride`, index at most `limit`), so every 4-byte row
    // load is inside `data`; the stores stay inside `out` (`n` cells a
    // row).
    unsafe { grid(data, stride, limit, &lanes, n, out) }
}

#[target_feature(enable = "neon")]
unsafe fn grid(
    data: &[u8],
    stride: usize,
    limit: usize,
    [ax, bx, ay, by]: &[[f32; 12]; 4],
    n: usize,
    out: &mut [u8],
) -> bool {
    unsafe {
        let base = data.as_ptr();
        let stride_lanes = vdupq_n_u32(stride as u32);
        let last_row = vdupq_n_u32((limit / stride) as u32);
        let limit_lanes = vdupq_n_u32(limit as u32);
        let one = vdupq_n_s32(1);
        let three_bytes = vdupq_n_u32(0x00ff_ffff);
        let bias = vdupq_n_u32(4);
        let chunks = n.div_ceil(4);
        let load = |row: &[f32; 12], at: usize| vld1q_f32(row.as_ptr().add(at));
        let read = |at: usize| -> u32 {
            u32::from_le_bytes(base.add(at).cast::<[u8; 4]>().read_unaligned())
        };
        for gy in 0..n {
            let t = (gy as f32 + 0.5) / n as f32;
            let (t, one_minus) = (vdupq_n_f32(t), vdupq_n_f32(1.0 - t));
            for chunk in 0..chunks {
                let at = chunk * 4;
                // a.mul_add(1 - t, b t): one rounding of a (1 - t) + (b t).
                let lerp = |a: &[f32; 12], b: &[f32; 12]| {
                    vfmaq_f32(vmulq_f32(load(b, at), t), load(a, at), one_minus)
                };
                let column = vreinterpretq_u32_s32(vsubq_s32(vcvtaq_s32_f32(lerp(ax, bx)), one));
                let row = vreinterpretq_u32_s32(vsubq_s32(vcvtaq_s32_f32(lerp(ay, by)), one));
                let top = vmlaq_u32(column, row, stride_lanes);
                // Unsigned compares: a negative column or row is huge.
                let outside = vorrq_u32(
                    vorrq_u32(vcgeq_u32(column, stride_lanes), vcgtq_u32(row, last_row)),
                    vcgtq_u32(top, limit_lanes),
                );
                if vmaxvq_u32(outside) != 0 {
                    return false;
                }
                let tops = [
                    vgetq_lane_u32::<0>(top) as usize,
                    vgetq_lane_u32::<1>(top) as usize,
                    vgetq_lane_u32::<2>(top) as usize,
                    vgetq_lane_u32::<3>(top) as usize,
                ];
                let window_row = |r: usize| {
                    let mut lanes = vdupq_n_u32(0);
                    lanes = vsetq_lane_u32::<0>(read(tops[0] + r * stride), lanes);
                    lanes = vsetq_lane_u32::<1>(read(tops[1] + r * stride), lanes);
                    lanes = vsetq_lane_u32::<2>(read(tops[2] + r * stride), lanes);
                    lanes = vsetq_lane_u32::<3>(read(tops[3] + r * stride), lanes);
                    vreinterpretq_u8_u32(vandq_u32(lanes, three_bytes))
                };
                let pairs = vaddq_u16(
                    vaddq_u16(vpaddlq_u8(window_row(0)), vpaddlq_u8(window_row(1))),
                    vpaddlq_u8(window_row(2)),
                );
                let sums = vaddq_u32(vpaddlq_u16(pairs), bias);
                let mean = vshrq_n_u32::<16>(vmulq_n_u32(sums, MEAN_SCALE));
                let bytes = vmovn_u16(vcombine_u16(vmovn_u32(mean), vdup_n_u16(0)));
                let four = vget_lane_u32::<0>(vreinterpret_u32_u8(bytes)).to_le_bytes();
                let cells = (n - at).min(4);
                copy_short(&mut out[gy * n + at..gy * n + at + cells], &four[..cells]);
            }
        }
        true
    }
}

/// Decode grid cells at given centres: `out[i]` is the rounded 3x3 mean at
/// the rounded point `(xs[i], ys[i])` (at most 81 cells). False, with
/// nothing promised in `out`, when a window (or its 4-byte row loads) would
/// leave `data`.
pub(super) fn mean3x3_cells(
    data: &[u8],
    stride: usize,
    xs: &[f32],
    ys: &[f32],
    out: &mut [u8],
) -> bool {
    let n = out.len();
    assert!(n <= 81 && xs.len() == n && ys.len() == n);
    if n == 0 {
        return true;
    }
    let Some(limit) = data.len().checked_sub(2 * stride + 4) else {
        return false;
    };
    if data.len() > i32::MAX as usize || stride == 0 {
        return false;
    }
    // Lanes past `n` repeat cell 0, so every lane is a real window.
    let pad = |v: &[f32]| {
        let mut lanes = [v[0]; 84];
        lanes[..n].copy_from_slice(v);
        lanes
    };
    let (xs, ys) = (pad(xs), pad(ys));
    // SAFETY: NEON is part of the AArch64 base ISA; the position loads are
    // inside the 84-lane arrays, and a chunk's window rows are read only
    // after its indices passed the bounds test (column below `stride`, row
    // at most `limit / stride`, index at most `limit`), so every 4-byte row
    // load is inside `data`; the stores stay inside `out`.
    unsafe { cells(data, stride, limit, (&xs, &ys), out) }
}

#[target_feature(enable = "neon")]
unsafe fn cells(
    data: &[u8],
    stride: usize,
    limit: usize,
    (xs, ys): (&[f32; 84], &[f32; 84]),
    out: &mut [u8],
) -> bool {
    unsafe {
        let base = data.as_ptr();
        let stride_lanes = vdupq_n_u32(stride as u32);
        let last_row = vdupq_n_u32((limit / stride) as u32);
        let limit_lanes = vdupq_n_u32(limit as u32);
        let one = vdupq_n_s32(1);
        let three_bytes = vdupq_n_u32(0x00ff_ffff);
        let bias = vdupq_n_u32(4);
        let n = out.len();
        let read = |at: usize| -> u32 {
            u32::from_le_bytes(base.add(at).cast::<[u8; 4]>().read_unaligned())
        };
        for at in (0..n).step_by(4) {
            let column = vreinterpretq_u32_s32(vsubq_s32(
                vcvtaq_s32_f32(vld1q_f32(xs.as_ptr().add(at))),
                one,
            ));
            let row = vreinterpretq_u32_s32(vsubq_s32(
                vcvtaq_s32_f32(vld1q_f32(ys.as_ptr().add(at))),
                one,
            ));
            let top = vmlaq_u32(column, row, stride_lanes);
            // Unsigned compares: a negative column or row is huge.
            let outside = vorrq_u32(
                vorrq_u32(vcgeq_u32(column, stride_lanes), vcgtq_u32(row, last_row)),
                vcgtq_u32(top, limit_lanes),
            );
            if vmaxvq_u32(outside) != 0 {
                return false;
            }
            let tops = [
                vgetq_lane_u32::<0>(top) as usize,
                vgetq_lane_u32::<1>(top) as usize,
                vgetq_lane_u32::<2>(top) as usize,
                vgetq_lane_u32::<3>(top) as usize,
            ];
            let window_row = |r: usize| {
                let mut lanes = vdupq_n_u32(0);
                lanes = vsetq_lane_u32::<0>(read(tops[0] + r * stride), lanes);
                lanes = vsetq_lane_u32::<1>(read(tops[1] + r * stride), lanes);
                lanes = vsetq_lane_u32::<2>(read(tops[2] + r * stride), lanes);
                lanes = vsetq_lane_u32::<3>(read(tops[3] + r * stride), lanes);
                vreinterpretq_u8_u32(vandq_u32(lanes, three_bytes))
            };
            let pairs = vaddq_u16(
                vaddq_u16(vpaddlq_u8(window_row(0)), vpaddlq_u8(window_row(1))),
                vpaddlq_u8(window_row(2)),
            );
            let sums = vaddq_u32(vpaddlq_u16(pairs), bias);
            let mean = vshrq_n_u32::<16>(vmulq_n_u32(sums, MEAN_SCALE));
            let bytes = vmovn_u16(vcombine_u16(vmovn_u32(mean), vdup_n_u16(0)));
            let four = vget_lane_u32::<0>(vreinterpret_u32_u8(bytes)).to_le_bytes();
            let count = (n - at).min(4);
            copy_short(&mut out[at..at + count], &four[..count]);
        }
        true
    }
}

/// Starts loading the cache line at `p`. A hint only: it never faults and
/// changes no result.
#[inline(always)]
pub(crate) fn prefetch(p: *const u8) {
    // SAFETY: `prfm` only hints the cache; it reads and writes no memory
    // architecturally and cannot fault.
    unsafe {
        core::arch::asm!(
            "prfm pldl1keep, [{0}]",
            in(reg) p,
            options(nostack, preserves_flags, readonly)
        );
    }
}

/// Whether every 2x2 tap block of a walk of `n` (at least 1) samples from
/// the 16.16 position `(x, y)` in steps of `(dx, dy)` is inside `data`, and
/// its positions fit 32-bit lanes and `stride` 16 bits. Each coordinate moves one way, so the
/// first and last samples hold its least and greatest whole pixel, and every
/// sample's block ends at or before the one at the greatest column and row.
#[inline]
pub(crate) fn taps_inside(
    data: &[u8],
    stride: usize,
    (x, y): (i64, i64),
    (dx, dy): (i64, i64),
    n: usize,
) -> bool {
    let last = n as i64 - 1;
    let (end_x, end_y) = (x + dx * last, y + dy * last);
    let (right, bottom) = (x.max(end_x), y.max(end_y));
    if (x | y | end_x | end_y) < 0
        || right > i64::from(i32::MAX)
        || bottom > i64::from(i32::MAX)
        || stride > usize::from(u16::MAX)
    {
        return false;
    }
    let block = (bottom >> 16) as usize * stride + (right >> 16) as usize;
    block + stride + 1 < data.len() && data.len() <= i32::MAX as usize
}

/// The 2x2 taps of four 16.16 positions (`x`, `y`) of a plane at `base`
/// whose rows are `stride` bytes apart, a position a lane: its top pair of
/// bytes, then its bottom pair.
///
/// # Safety
/// Every position's taps are inside the plane, as [`taps_inside`] checks.
#[inline]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn tap_pairs(
    base: *const u8,
    stride: usize,
    x: uint32x4_t,
    y: uint32x4_t,
) -> uint32x4_t {
    // The positions' whole parts, the columns then the rows.
    let whole = vuzp2q_u16(vreinterpretq_u16_u32(x), vreinterpretq_u16_u32(y));
    let index = vmlal_high_n_u16(vmovl_u16(vget_low_u16(whole)), whole, stride as u16);
    let index = vreinterpretq_u64_u32(index);
    // SAFETY: the taps are inside the plane (the caller's contract).
    unsafe {
        let below = base.add(stride);
        let pair = |at: *const u8| u64::from(at.cast::<u16>().read_unaligned());
        // Read into general registers: a NEON lane load costs a vector
        // operation besides the load, and those are what samples wait for.
        let taps = |index: usize| pair(base.add(index)) | pair(below.add(index)) << 16;
        let two = |index: u64| {
            vcreate_u64(taps(index as u32 as usize) | taps((index >> 32) as usize) << 32)
        };
        vreinterpretq_u32_u64(vcombine_u64(
            two(vgetq_lane_u64::<0>(index)),
            two(vgetq_lane_u64::<1>(index)),
        ))
    }
}

/// [`tap_pairs`] read through `light` (each code's light times 128): each
/// lane's left taps' light (top in the low half, bottom in the high half),
/// then its right taps'.
///
/// # Safety
/// As [`tap_pairs`].
#[inline]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn light_pairs(
    base: *const u8,
    stride: usize,
    x: uint32x4_t,
    y: uint32x4_t,
    light: &[u16; 256],
) -> (uint32x4_t, uint32x4_t) {
    let whole = vuzp2q_u16(vreinterpretq_u16_u32(x), vreinterpretq_u16_u32(y));
    let index = vmlal_high_n_u16(vmovl_u16(vget_low_u16(whole)), whole, stride as u16);
    let index = vreinterpretq_u64_u32(index);
    // A byte indexes the 256 entries: no bounds check.
    let lut = |code: u8| u64::from(light[usize::from(code)]);
    // SAFETY: the taps are inside the plane (the caller's contract).
    unsafe {
        let below = base.add(stride);
        let pair = |at: *const u8| at.cast::<[u8; 2]>().read_unaligned();
        let lane = |index: usize| {
            let (top, bottom) = (pair(base.add(index)), pair(below.add(index)));
            (
                lut(top[0]) | lut(bottom[0]) << 16,
                lut(top[1]) | lut(bottom[1]) << 16,
            )
        };
        let two = |index: u64| {
            let (l0, r0) = lane(index as u32 as usize);
            let (l1, r1) = lane((index >> 32) as usize);
            (l0 | l1 << 32, r0 | r1 << 32)
        };
        let (l01, r01) = two(vgetq_lane_u64::<0>(index));
        let (l23, r23) = two(vgetq_lane_u64::<1>(index));
        let words = |low: u64, high: u64| {
            vreinterpretq_u32_u64(vcombine_u64(vcreate_u64(low), vcreate_u64(high)))
        };
        (words(l01, l23), words(r01, r23))
    }
}

/// [`interpolate`] of four [`light_pairs`]: the scalar light walk's `f32`
/// operations in their order, on taps of `light / 128`.
#[inline]
#[target_feature(enable = "neon")]
pub(crate) fn interpolate_light(
    left: uint32x4_t,
    right: uint32x4_t,
    x: uint32x4_t,
    y: uint32x4_t,
) -> float32x4_t {
    let high = |v: f32| vdupq_n_u16((v.to_bits() >> 16) as u16);
    // Below 65536.0 (last place 2^-7) 16 bits of light read `65536 +
    // light / 128`, and below 128.0 (last place 2^-16) a fraction's 16 bits
    // `128 + fraction / 65536`: exact, and their differences are too.
    let (bias, parts) = (high(65_536.0), high(128.0));
    let number = |v: f32| vdupq_n_f32(v);
    let float = |v: uint16x8_t| vreinterpretq_f32_u16(v);
    let fraction = |v: uint32x4_t| {
        let biased = vtrn1q_u16(vreinterpretq_u16_u32(v), parts);
        vsubq_f32(float(biased), number(128.0))
    };
    let (left, right) = (vreinterpretq_u16_u32(left), vreinterpretq_u16_u32(right));
    let (p00, p01) = (float(vtrn1q_u16(left, bias)), float(vtrn2q_u16(left, bias)));
    let (p10, p11) = (
        float(vtrn1q_u16(right, bias)),
        float(vtrn2q_u16(right, bias)),
    );
    let (fx, fy) = (fraction(x), fraction(y));
    let row = |left: float32x4_t, right: float32x4_t| {
        let step = vsubq_f32(right, left);
        vaddq_f32(vmulq_f32(step, fx), vsubq_f32(left, number(65_536.0)))
    };
    let (top, bottom) = (row(p00, p10), row(p01, p11));
    vaddq_f32(vmulq_f32(vsubq_f32(bottom, top), fy), top)
}

/// The bilinear samples of four [`tap_pairs`] at the positions' low 16
/// bits, in the scalar order of `f32` operations.
///
/// Integers under the mantissa's size become floats as the low bits of a
/// float whose last place is worth one (or `1 / 65536`), less that float:
/// the same values a conversion gives, which a Cortex-A76 takes one pipe
/// two cycles for.
#[inline]
#[target_feature(enable = "neon")]
pub(crate) fn interpolate(taps: uint32x4_t, x: uint32x4_t, y: uint32x4_t) -> float32x4_t {
    let high = |v: f32| vdupq_n_u16((v.to_bits() >> 16) as u16);
    let (ones, parts) = (high(8_388_608.0), high(128.0));
    let number = |v: f32| vdupq_n_f32(v);
    let float = |v: uint16x8_t| vreinterpretq_f32_u16(v);
    let fraction = |v: uint32x4_t| {
        let biased = vtrn1q_u16(vreinterpretq_u16_u32(v), parts);
        vsubq_f32(float(biased), number(128.0))
    };
    let taps = vreinterpretq_u16_u32(taps);
    let (left, right) = (vandq_u16(taps, vdupq_n_u16(0xff)), vshrq_n_u16::<8>(taps));
    let (p00, p01) = (float(vtrn1q_u16(left, ones)), float(vtrn2q_u16(left, ones)));
    let (p10, p11) = (
        float(vtrn1q_u16(right, ones)),
        float(vtrn2q_u16(right, ones)),
    );
    let (fx, fy) = (fraction(x), fraction(y));
    let row = |left: float32x4_t, right: float32x4_t| {
        let step = vsubq_f32(right, left);
        vaddq_f32(vmulq_f32(step, fx), vsubq_f32(left, number(8_388_608.0)))
    };
    let (top, bottom) = (row(p00, p10), row(p01, p11));
    vaddq_f32(vmulq_f32(vsubq_f32(bottom, top), fy), top)
}

/// `out[j]` is the bilinear sample at the 16.16 position `(x + j dx, y + j
/// dy)` of `data` (row stride `stride`), as the scalar walk.
///
/// # Panics
/// When a sample's 2x2 taps would leave `data`.
pub(super) fn bilinear_steps(
    data: &[u8],
    stride: usize,
    (mut x, mut y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
) {
    let n = out.len();
    if n >= 4 && taps_inside(data, stride, (x, y), (dx, dy), n) {
        let groups = n / 4 * 4;
        // SAFETY: NEON is part of the AArch64 base ISA, and the taps of
        // every sample are inside `data` (checked).
        unsafe { steps(data, stride, (x, y), (dx, dy), &mut out[..groups]) };
        if groups < n {
            // The last four samples, some of them again.
            let from = (n - 4) as i64;
            let start = (x + dx * from, y + dy * from);
            // SAFETY: as above.
            unsafe { steps(data, stride, start, (dx, dy), &mut out[n - 4..]) };
        }
        return;
    }
    for value in out {
        let index = (y >> 16) as usize * stride + (x >> 16) as usize;
        let tap = |at: usize| f32::from(data[at]);
        let (p00, p10) = (tap(index), tap(index + 1));
        let (p01, p11) = (tap(index + stride), tap(index + stride + 1));
        let fx = (x & 0xffff) as f32 * (1.0 / 65536.0);
        let fy = (y & 0xffff) as f32 * (1.0 / 65536.0);
        let top = (p10 - p00) * fx + p00;
        let bottom = (p11 - p01) * fx + p01;
        *value = (bottom - top) * fy + top;
        x += dx;
        y += dy;
    }
}

/// The groups of four samples of [`bilinear_steps`].
///
/// # Safety
/// [`taps_inside`] holds for the `out.len()` samples.
#[target_feature(enable = "neon")]
unsafe fn steps(
    data: &[u8],
    stride: usize,
    (x, y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
) {
    const LANE: [u32; 4] = [0, 1, 2, 3];
    // SAFETY: four lanes of `LANE`.
    let lane = unsafe { vld1q_u32(LANE.as_ptr()) };
    let mut xs = vmlaq_n_u32(vdupq_n_u32(x as u32), lane, dx as u32);
    let mut ys = vmlaq_n_u32(vdupq_n_u32(y as u32), lane, dy as u32);
    let step_x = vdupq_n_u32((dx as u32).wrapping_mul(4));
    let step_y = vdupq_n_u32((dy as u32).wrapping_mul(4));
    for chunk in out.chunks_exact_mut(4) {
        // SAFETY: the taps are inside `data` (the caller's contract); the
        // chunk holds four samples.
        unsafe {
            let taps = tap_pairs(data.as_ptr(), stride, xs, ys);
            vst1q_f32(chunk.as_mut_ptr(), interpolate(taps, xs, ys));
        }
        xs = vaddq_u32(xs, step_x);
        ys = vaddq_u32(ys, step_y);
    }
}

/// [`bilinear_steps`] in integers: `out[j]` is the sample times 2^22, the
/// position's fractions cut to 11 bits. False, with `out` as it was, for
/// fewer than four samples and where a sample's 2x2 taps would leave `data`.
pub(super) fn bilinear_steps_q22(
    data: &[u8],
    stride: usize,
    (x, y): (i32, i32),
    (dx, dy): (i32, i32),
    out: &mut [i32],
) -> bool {
    let n = out.len();
    let start = (i64::from(x), i64::from(y));
    if n < 4 || !taps_inside(data, stride, start, (i64::from(dx), i64::from(dy)), n) {
        return false;
    }
    let group = |at: usize, four: &mut [i32; 4]| {
        let at = at as i32;
        let (x, y) = (x + dx * at, y + dy * at);
        // SAFETY: NEON is part of the AArch64 base ISA, and the taps of
        // every sample are inside `data` (checked).
        unsafe { four_q22(data, stride, (x, y), (dx, dy), four) }
    };
    let (groups, rest) = out.as_chunks_mut::<4>();
    for (g, four) in groups.iter_mut().enumerate() {
        group(g * 4, four);
    }
    if !rest.is_empty()
        && let Some(four) = out.last_chunk_mut::<4>()
    {
        // The last four samples, some of them again.
        group(n - 4, four);
    }
    true
}

/// Four samples of [`bilinear_steps_q22`].
///
/// # Safety
/// [`taps_inside`] holds for the four samples.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn four_q22(
    data: &[u8],
    stride: usize,
    (x, y): (i32, i32),
    (dx, dy): (i32, i32),
    out: &mut [i32; 4],
) {
    // SAFETY: the taps are inside `data` (the caller's contract); the other
    // loads and the store are of four lanes.
    unsafe {
        let lane = vld1q_u32([0, 1, 2, 3].as_ptr());
        let xs = vmlaq_n_u32(vdupq_n_u32(x as u32), lane, dx as u32);
        let ys = vmlaq_n_u32(vdupq_n_u32(y as u32), lane, dy as u32);
        let taps = tap_pairs(data.as_ptr(), stride, xs, ys);
        let taps = vreinterpretq_s32_u32(taps);
        let byte = |v: int32x4_t| vandq_s32(v, vdupq_n_s32(0xff));
        let fraction = |v: uint32x4_t| {
            vreinterpretq_s32_u32(vandq_u32(vshrq_n_u32::<5>(v), vdupq_n_u32(0x7ff)))
        };
        let (fx, fy) = (fraction(xs), fraction(ys));
        let (p00, p10) = (byte(taps), byte(vshrq_n_s32::<8>(taps)));
        let (p01, p11) = (byte(vshrq_n_s32::<16>(taps)), byte(vshrq_n_s32::<24>(taps)));
        let top = vmlaq_s32(vshlq_n_s32::<11>(p00), vsubq_s32(p10, p00), fx);
        let bottom = vmlaq_s32(vshlq_n_s32::<11>(p01), vsubq_s32(p11, p01), fx);
        let sample = vmlaq_s32(vshlq_n_s32::<11>(top), vsubq_s32(bottom, top), fy);
        vst1q_s32(out.as_mut_ptr(), sample);
    }
}

/// [`bilinear_steps`] read through `light` (each code's light times 128):
/// the scalar light walk's samples. False, with nothing written, for fewer
/// than four samples or where a sample's taps would leave `data`.
pub(super) fn bilinear_steps_light(
    data: &[u8],
    stride: usize,
    (x, y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
    light: &[u16; 256],
) -> bool {
    let n = out.len();
    if n < 4 || !taps_inside(data, stride, (x, y), (dx, dy), n) {
        return false;
    }
    let groups = n / 4 * 4;
    // SAFETY: NEON is part of the AArch64 base ISA, and the taps of every
    // sample are inside `data` (checked).
    unsafe { steps_light(data, stride, (x, y), (dx, dy), &mut out[..groups], light) };
    if groups < n {
        // The last four samples, some of them again.
        let from = (n - 4) as i64;
        let start = (x + dx * from, y + dy * from);
        // SAFETY: as above.
        unsafe { steps_light(data, stride, start, (dx, dy), &mut out[n - 4..], light) };
    }
    true
}

/// The groups of four samples of [`bilinear_steps_light`].
///
/// # Safety
/// [`taps_inside`] holds for the `out.len()` samples.
#[target_feature(enable = "neon")]
unsafe fn steps_light(
    data: &[u8],
    stride: usize,
    (x, y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
    light: &[u16; 256],
) {
    const LANE: [u32; 4] = [0, 1, 2, 3];
    // SAFETY: four lanes of `LANE`.
    let lane = unsafe { vld1q_u32(LANE.as_ptr()) };
    let mut xs = vmlaq_n_u32(vdupq_n_u32(x as u32), lane, dx as u32);
    let mut ys = vmlaq_n_u32(vdupq_n_u32(y as u32), lane, dy as u32);
    let step_x = vdupq_n_u32((dx as u32).wrapping_mul(4));
    let step_y = vdupq_n_u32((dy as u32).wrapping_mul(4));
    for chunk in out.chunks_exact_mut(4) {
        // SAFETY: the taps are inside `data` (the caller's contract); the
        // chunk holds four samples.
        unsafe {
            let (left, right) = light_pairs(data.as_ptr(), stride, xs, ys, light);
            vst1q_f32(chunk.as_mut_ptr(), interpolate_light(left, right, xs, ys));
        }
        xs = vaddq_u32(xs, step_x);
        ys = vaddq_u32(ys, step_y);
    }
}

/// [`bilinear_steps_q22`] read through `light`: the scalar light walk's
/// samples (`blend_q22`). False, with `out` as it was, as there.
pub(super) fn bilinear_steps_q22_light(
    data: &[u8],
    stride: usize,
    (x, y): (i32, i32),
    (dx, dy): (i32, i32),
    out: &mut [i32],
    light: &[u16; 256],
) -> bool {
    let n = out.len();
    let start = (i64::from(x), i64::from(y));
    if n < 4 || !taps_inside(data, stride, start, (i64::from(dx), i64::from(dy)), n) {
        return false;
    }
    let group = |at: usize, four: &mut [i32; 4]| {
        let at = at as i32;
        let (x, y) = (x + dx * at, y + dy * at);
        // SAFETY: NEON is part of the AArch64 base ISA, and the taps of
        // every sample are inside `data` (checked).
        unsafe { four_q22_light(data, stride, (x, y), (dx, dy), four, light) }
    };
    let (groups, rest) = out.as_chunks_mut::<4>();
    for (g, four) in groups.iter_mut().enumerate() {
        group(g * 4, four);
    }
    if !rest.is_empty()
        && let Some(four) = out.last_chunk_mut::<4>()
    {
        // The last four samples, some of them again.
        group(n - 4, four);
    }
    true
}

// `four_q22_light` drops the 7 fractional bits of light as `blend_q22` does.
const _: () = assert!(super::LINEAR_FRAC_BITS == 7);

/// Four samples of [`bilinear_steps_q22_light`]; the ranges are
/// `blend_q22`'s.
///
/// # Safety
/// [`taps_inside`] holds for the four samples.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn four_q22_light(
    data: &[u8],
    stride: usize,
    (x, y): (i32, i32),
    (dx, dy): (i32, i32),
    out: &mut [i32; 4],
    light: &[u16; 256],
) {
    // SAFETY: the taps are inside `data` (the caller's contract); the other
    // loads and the store are of four lanes.
    unsafe {
        let lane = vld1q_u32([0, 1, 2, 3].as_ptr());
        let xs = vmlaq_n_u32(vdupq_n_u32(x as u32), lane, dx as u32);
        let ys = vmlaq_n_u32(vdupq_n_u32(y as u32), lane, dy as u32);
        let (left, right) = light_pairs(data.as_ptr(), stride, xs, ys, light);
        let low = |v: uint32x4_t| vreinterpretq_s32_u32(vandq_u32(v, vdupq_n_u32(0xffff)));
        let high = |v: uint32x4_t| vreinterpretq_s32_u32(vshrq_n_u32::<16>(v));
        let fraction = |v: uint32x4_t| {
            vreinterpretq_s32_u32(vandq_u32(vshrq_n_u32::<5>(v), vdupq_n_u32(0x7ff)))
        };
        let (fx, fy) = (fraction(xs), fraction(ys));
        let (p00, p01) = (low(left), high(left));
        let (p10, p11) = (low(right), high(right));
        let top = vshrq_n_s32::<7>(vmlaq_s32(vshlq_n_s32::<11>(p00), vsubq_s32(p10, p00), fx));
        let bottom = vshrq_n_s32::<7>(vmlaq_s32(vshlq_n_s32::<11>(p01), vsubq_s32(p11, p01), fx));
        let sample = vmlaq_s32(vshlq_n_s32::<11>(top), vsubq_s32(bottom, top), fy);
        vst1q_s32(out.as_mut_ptr(), sample);
    }
}

#[cfg(test)]
mod tests {

    use super::super::StridedLuma;
    use super::*;

    #[test]
    fn mean_scale_divides_every_window_sum_by_nine() {
        for sum in 0..=9 * 255u32 {
            assert_eq!(((sum + 4) * MEAN_SCALE) >> 16, (sum + 4) / 9, "sum {sum}");
        }
    }

    /// Decode grids against the scalar cells, as the RVV test: random
    /// planes and strides, 1 to 9 cells a side, positions on half pixels
    /// (ties) or anywhere inside.
    #[test]
    fn neon_grids_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.aruco.aruco_decode"], || {
            let mut state = 0x0123_4567_89ab_cdefu64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            let mut checked = 0;
            for case in 0..3000 {
                let width = 6 + next(80) as usize;
                let height = 6 + next(60) as usize;
                let stride = width + next(5) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + next(9) as usize;
                let mut coord = |size: usize| {
                    let span = (size - 3) as f32;
                    if case % 2 == 0 {
                        1.0 + next((span * 2.0) as u64) as f32 * 0.5
                    } else {
                        1.0 + next(1 << 20) as f32 / (1u64 << 20) as f32 * span
                    }
                };
                let ax: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let bx: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let ay: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let by: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let mut want = vec![0u8; n * n];
                for gy in 0..n {
                    let t = (gy as f32 + 0.5) / n as f32;
                    let lerp = |a: f32, b: f32| a.mul_add(1.0 - t, b * t);
                    for gx in 0..n {
                        let sx = lerp(ax[gx], bx[gx]).round() as i32;
                        let sy = lerp(ay[gx], by[gx]).round() as i32;
                        want[gy * n + gx] = plane.mean3x3_interior(sx, sy);
                    }
                }
                let mut got = vec![0u8; n * n];
                // A window at the very end of a tight plane has no fourth
                // byte to read: the caller's scalar cells take that grid.
                if mean3x3_grid(&data, stride, (&ax, &bx), (&ay, &by), &mut got) {
                    assert_eq!(want, got, "case {case} n {n}");
                    checked += 1;
                }
            }
            assert!(checked > 2800, "only {checked} grids ran in lanes");
            let data = vec![7u8; 10 * 10];
            let mut out = [0u8; 4];
            let (ax, ay) = ([1.0f32, 9.0], [1.0f32, 9.0]);
            assert!(!mean3x3_grid(&data, 10, (&ax, &ax), (&ay, &ay), &mut out));
        });
    }

    /// Decode grid cells at given centres against the scalar cells: random
    /// planes and strides, 1 to 81 cells, centres on half pixels (ties) or
    /// anywhere inside.
    #[test]
    fn neon_cells_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.aruco.aruco_decode"], || {
            let mut state = 0x2545_f491_4f6c_dd1du64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            let mut checked = 0;
            for case in 0..3000 {
                let width = 6 + next(80) as usize;
                let height = 6 + next(60) as usize;
                let stride = width + next(5) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + next(81) as usize;
                let mut coord = |size: usize| {
                    let span = (size - 3) as f32;
                    if case % 2 == 0 {
                        1.0 + next((span * 2.0) as u64) as f32 * 0.5
                    } else {
                        1.0 + next(1 << 20) as f32 / (1u64 << 20) as f32 * span
                    }
                };
                let xs: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let ys: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let want: Vec<u8> = (0..n)
                    .map(|i| plane.mean3x3_interior(xs[i].round() as i32, ys[i].round() as i32))
                    .collect();
                let mut got = vec![0u8; n];
                // A window at the very end of a tight plane has no fourth
                // byte to read: the caller's scalar cells take those cells.
                if mean3x3_cells(&data, stride, &xs, &ys, &mut got) {
                    assert_eq!(want, got, "case {case} n {n}");
                    checked += 1;
                }
            }
            assert!(checked > 2700, "only {checked} cell sets ran in lanes");
            let data = vec![7u8; 10 * 10];
            let mut out = [0u8; 2];
            let (xs, ys) = ([1.0f32, 9.0], [1.0f32, 9.0]);
            assert!(!mean3x3_cells(&data, 10, &xs, &ys, &mut out));
        });
    }

    /// Profile samples against the scalar walk, bit for bit (every tail of
    /// the four-sample groups).
    #[test]
    fn neon_profile_samples_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.aruco.aruco_corner_refine"], || {
            let mut state = 0x9e37_79b9_7f4a_7c15u64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            for case in 0..3000 {
                let width = 8 + next(60) as usize;
                let height = 8 + next(40) as usize;
                let stride = width + next(9) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + next(64) as usize;
                let span = |size: usize| ((size - 1) as i64) << 16;
                let (ax, ay) = (
                    next(span(width) as u64) as i64,
                    next(span(height) as u64) as i64,
                );
                let (bx, by) = (
                    next(span(width) as u64) as i64,
                    next(span(height) as u64) as i64,
                );
                let steps = (n as i64 - 1).max(1);
                let (dx, dy) = ((bx - ax) / steps, (by - ay) / steps);
                let mut want = vec![0.0f32; n];
                let mut got = vec![0.0f32; n];
                plane.bilinear_steps_scalar((ax, ay), (dx, dy), &mut want);
                bilinear_steps(&data, stride, (ax, ay), (dx, dy), &mut got);
                let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
                assert_eq!(bits(&want), bits(&got), "case {case} n {n}");
            }
        });
    }

    /// Integer profile samples against one sample at a time (too few for a
    /// group, so in scalar code).
    #[test]
    fn neon_integer_profile_samples_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.aruco.aruco_corner_refine"], || {
            let mut state = 0x2545_f491_4f6c_dd1du64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            for case in 0..3000 {
                let width = 8 + next(60) as usize;
                let height = 8 + next(40) as usize;
                let stride = width + next(9) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 4 + next(61) as usize;
                let mut point = || {
                    let mut at = |size: usize| next(((size - 1) as u64) << 8) as f32 / 256.0;
                    (at(width), at(height))
                };
                let (from, to) = (point(), point());
                let steps = (n - 1) as f32;
                let step = ((to.0 - from.0) / steps, (to.1 - from.1) / steps);
                let mut got = vec![0i32; n];
                plane.bilinear_interior_steps_q22(from, step, &mut got);
                let fixed = |v: f32| (v * 65_536.0) as i32;
                for (j, got) in got.iter().enumerate() {
                    let j = j as i32;
                    let (x, y) = (
                        fixed(from.0) + fixed(step.0) * j,
                        fixed(from.1) + fixed(step.1) * j,
                    );
                    let tap = |dx: usize, dy: usize| {
                        let (column, row) = ((x >> 16) as usize + dx, (y >> 16) as usize + dy);
                        i32::from(data[row * stride + column])
                    };
                    let (fx, fy) = ((x >> 5) & 0x7ff, (y >> 5) & 0x7ff);
                    let top = (tap(0, 0) << 11) + (tap(1, 0) - tap(0, 0)) * fx;
                    let bottom = (tap(0, 1) << 11) + (tap(1, 1) - tap(0, 1)) * fx;
                    let want = (top << 11) + (bottom - top) * fy;
                    assert_eq!(want, *got, "case {case} sample {j} of {n}");
                }
            }
        });
    }
}
