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

/// `out[j]` is the bilinear sample at the 16.16 position `(x + j dx, y + j
/// dy)` of `data` (row stride `stride`), as the scalar walk.
///
/// # Panics
/// When a sample's 2x2 taps would leave `data`.
pub(super) fn bilinear_steps(
    data: &[u8],
    stride: usize,
    (x, y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
) {
    let groups = out.len() / 4;
    // SAFETY: NEON is part of the AArch64 base ISA; every tap read is
    // bounds-checked first (a panic, as the scalar slicing).
    let (mut x, mut y) = unsafe { steps(data, stride, (x, y), (dx, dy), &mut out[..groups * 4]) };
    for value in &mut out[groups * 4..] {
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

/// The groups of four samples of [`bilinear_steps`]; returns the position
/// after them.
#[target_feature(enable = "neon")]
unsafe fn steps(
    data: &[u8],
    stride: usize,
    (mut x, mut y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
) -> (i64, i64) {
    unsafe {
        const LANE: [u32; 4] = [0, 1, 2, 3];
        let lane = vld1q_u32(LANE.as_ptr());
        // The fractions are the positions' low 16 bits, which wrapping
        // 32-bit lane arithmetic gives exactly.
        let mut frac_x = vmlaq_n_u32(vdupq_n_u32(x as u32), lane, dx as u32);
        let mut frac_y = vmlaq_n_u32(vdupq_n_u32(y as u32), lane, dy as u32);
        let (step_x, step_y) = (
            vdupq_n_u32((dx as u32).wrapping_mul(4)),
            vdupq_n_u32((dy as u32).wrapping_mul(4)),
        );
        let low16 = vdupq_n_u32(0xffff);
        let low8 = vdupq_n_u16(0xff);
        let inv_one = vdupq_n_f32(1.0 / 65536.0);
        let base = data.as_ptr();
        let tap_pairs = |x: i64, y: i64| -> (u16, u16) {
            let top = (y >> 16) as usize * stride + (x >> 16) as usize;
            let bottom = top + stride;
            assert!(bottom + 1 < data.len(), "bilinear taps inside the plane");
            let pair =
                |at: usize| u16::from_le_bytes(base.add(at).cast::<[u8; 2]>().read_unaligned());
            (pair(top), pair(bottom))
        };
        for chunk in out.chunks_exact_mut(4) {
            // Lanes 0-3 the top pairs, 4-7 the bottom pairs.
            let mut taps = vdupq_n_u16(0);
            macro_rules! sample {
                ($k:literal, $b:literal) => {
                    let (top, bottom) = tap_pairs(x, y);
                    taps = vsetq_lane_u16::<$k>(top, taps);
                    taps = vsetq_lane_u16::<$b>(bottom, taps);
                    x += dx;
                    y += dy;
                };
            }
            sample!(0, 4);
            sample!(1, 5);
            sample!(2, 6);
            sample!(3, 7);
            let left = vandq_u16(taps, low8);
            let right = vshrq_n_u16::<8>(taps);
            let p00 = vcvtq_f32_u32(vmovl_u16(vget_low_u16(left)));
            let p01 = vcvtq_f32_u32(vmovl_u16(vget_high_u16(left)));
            let p10 = vcvtq_f32_u32(vmovl_u16(vget_low_u16(right)));
            let p11 = vcvtq_f32_u32(vmovl_u16(vget_high_u16(right)));
            let fx = vmulq_f32(vcvtq_f32_u32(vandq_u32(frac_x, low16)), inv_one);
            let fy = vmulq_f32(vcvtq_f32_u32(vandq_u32(frac_y, low16)), inv_one);
            frac_x = vaddq_u32(frac_x, step_x);
            frac_y = vaddq_u32(frac_y, step_y);
            let top = vaddq_f32(vmulq_f32(vsubq_f32(p10, p00), fx), p00);
            let bottom = vaddq_f32(vmulq_f32(vsubq_f32(p11, p01), fx), p01);
            let sample = vaddq_f32(vmulq_f32(vsubq_f32(bottom, top), fy), top);
            vst1q_f32(chunk.as_mut_ptr(), sample);
        }
    }
    (x, y)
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
}
