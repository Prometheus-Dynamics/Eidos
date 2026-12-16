#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The nearest-neighbour dense remap (`sample_remap`) on AArch64 (opt-in
//! `neon` feature). Written, untested on board.
//!
//! Each four-point lane rounds x and y half away from zero and saturates to
//! i32 as `as i32` does (`fcvtas`), applies the Clamp or Constant /
//! Transparent border and forms `y * stride + x`; AArch64 has no gather, so
//! the four bytes are read one by one. Only native-luma planes with one row
//! stride take it; everything else, and any row with a non-finite coordinate
//! (the scalar path's error), stays scalar.

use super::BorderMode;
use crate::types::{RemapPoint, SampleSize};
use core::arch::aarch64::*;
use eidos_frame::{LumaRows, LumaSourceKind};

/// A native-luma source plane addressed as `base + y * stride + x`.
#[derive(Clone, Copy)]
pub(crate) struct Plane {
    base: usize,
    stride: usize,
    width: usize,
    height: usize,
}

/// The source as one strided plane, if the NEON rows can sample it:
/// native luma, every row at `base + y * stride` and at least
/// `size.width` wide, `size.height` rows, offsets within 32 bits.
pub(crate) fn plane(src: &LumaRows<'_>, size: SampleSize) -> Option<Plane> {
    if size.width == 0 || size.height == 0 || size.height > src.len() {
        return None;
    }
    if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return None;
    }
    let base = src.row(0).ok()?.data().as_ptr() as usize;
    let stride = if size.height > 1 {
        (src.row(1).ok()?.data().as_ptr() as usize).checked_sub(base)?
    } else {
        0
    };
    for y in 0..size.height {
        let row = src.row(y).ok()?;
        if row.data().as_ptr() as usize != base + y * stride
            || row.width() < size.width
            || row.data().len() < size.width
        {
            return None;
        }
    }
    let last = stride
        .checked_mul(size.height - 1)?
        .checked_add(size.width)?;
    (last <= i32::MAX as usize).then_some(Plane {
        base,
        stride,
        width: size.width,
        height: size.height,
    })
}

/// One output row; `false` (nothing written that the scalar row does not
/// rewrite) for a border it does not take or a non-finite coordinate.
pub(crate) fn remap_nearest_row(
    plane: Plane,
    border: BorderMode,
    map: &[RemapPoint],
    dst: &mut [u8],
) -> bool {
    let (clamp, fill) = match border {
        BorderMode::Clamp => (true, 0u8),
        BorderMode::Constant(value) => (false, value),
        BorderMode::Transparent => (false, 0),
        _ => return false,
    };
    let n = map.len().min(dst.len());
    if n == 0 {
        return true;
    }
    if map[..n]
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return false;
    }
    // SAFETY: NEON is baseline on AArch64; every read offset is clamped or
    // masked into the plane `plane` checked.
    unsafe { remap_lanes(&map[..n], plane, clamp, fill, &mut dst[..n]) };
    true
}

/// Four samples: coordinates rounded half away from zero and saturated to
/// i32 by `fcvtas` (`f32::round` then `as i32`), then the border, then the
/// offsets `y * stride + x` read one byte each.
#[inline(always)]
unsafe fn four(xs: [f32; 4], ys: [f32; 4], plane: Plane, clamp: bool, fill: u8) -> [u8; 4] {
    let x = vcvtaq_s32_f32(vld1q_f32(xs.as_ptr()));
    let y = vcvtaq_s32_f32(vld1q_f32(ys.as_ptr()));
    let (wm1, hm1) = ((plane.width - 1) as i32, (plane.height - 1) as i32);
    let stride = plane.stride as i32;
    let base = plane.base as *const u8;
    let zero = vdupq_n_s32(0);
    let mut offsets = [0i32; 4];
    if clamp {
        let x = vminq_s32(vmaxq_s32(x, zero), vdupq_n_s32(wm1));
        let y = vminq_s32(vmaxq_s32(y, zero), vdupq_n_s32(hm1));
        vst1q_s32(offsets.as_mut_ptr(), vmlaq_n_s32(x, y, stride));
        return offsets.map(|at| *base.add(at as usize));
    }
    // Inside: 0 <= x <= w - 1 and 0 <= y <= h - 1 (unsigned compares).
    let inside = vandq_u32(
        vcleq_u32(vreinterpretq_u32_s32(x), vdupq_n_u32(wm1 as u32)),
        vcleq_u32(vreinterpretq_u32_s32(y), vdupq_n_u32(hm1 as u32)),
    );
    // Outside lanes address byte 0; the mask replaces what they read.
    let keep = vreinterpretq_s32_u32(inside);
    let offset = vmlaq_n_s32(vandq_s32(x, keep), vandq_s32(y, keep), stride);
    vst1q_s32(offsets.as_mut_ptr(), offset);
    let mut keeps = [0u32; 4];
    vst1q_u32(keeps.as_mut_ptr(), inside);
    let mut out = [fill; 4];
    for lane in 0..4 {
        if keeps[lane] != 0 {
            out[lane] = *base.add(offsets[lane] as usize);
        }
    }
    out
}

/// The lane offsets `y * stride + x` of four points after the border, and
/// the lanes inside the plane (all of them under Clamp; outside lanes
/// address byte 0).
#[inline(always)]
unsafe fn offsets4(
    xs: float32x4_t,
    ys: float32x4_t,
    plane: Plane,
    clamp: bool,
) -> (int32x4_t, uint32x4_t) {
    let x = vcvtaq_s32_f32(xs);
    let y = vcvtaq_s32_f32(ys);
    let (wm1, hm1) = ((plane.width - 1) as i32, (plane.height - 1) as i32);
    let stride = plane.stride as i32;
    if clamp {
        let zero = vdupq_n_s32(0);
        let x = vminq_s32(vmaxq_s32(x, zero), vdupq_n_s32(wm1));
        let y = vminq_s32(vmaxq_s32(y, zero), vdupq_n_s32(hm1));
        return (vmlaq_n_s32(x, y, stride), vdupq_n_u32(u32::MAX));
    }
    let inside = vandq_u32(
        vcleq_u32(vreinterpretq_u32_s32(x), vdupq_n_u32(wm1 as u32)),
        vcleq_u32(vreinterpretq_u32_s32(y), vdupq_n_u32(hm1 as u32)),
    );
    let keep = vreinterpretq_s32_u32(inside);
    (
        vmlaq_n_s32(vandq_s32(x, keep), vandq_s32(y, keep), stride),
        inside,
    )
}

/// The bytes at four lane offsets, read from the lanes (no stack copy).
#[inline(always)]
unsafe fn gather4(base: *const u8, at: int32x4_t) -> [u8; 4] {
    [
        *base.add(vgetq_lane_s32::<0>(at) as usize),
        *base.add(vgetq_lane_s32::<1>(at) as usize),
        *base.add(vgetq_lane_s32::<2>(at) as usize),
        *base.add(vgetq_lane_s32::<3>(at) as usize),
    ]
}

/// Eight samples a step: both four-lane sets' offsets are formed before
/// either set's byte reads, the offsets leave the lanes by lane moves
/// instead of a stack copy, and outside lanes read byte 0 and are replaced
/// by `fill` with one select. That pays on every core class: llvm-mca
/// cycles per four samples against the four-lane step, 2026-11-11, Clamp:
/// Cortex-A55 56 -> 42.5, A53 68 -> 58, A76 22.2 -> 20.6; Constant:
/// A55 71-78 -> 49.5, A53 99-108 -> 72.5, A76 29-31.9 -> 23.2. Written,
/// untested on board.
#[target_feature(enable = "neon")]
unsafe fn remap_lanes(map: &[RemapPoint], plane: Plane, clamp: bool, fill: u8, dst: &mut [u8]) {
    let base = plane.base as *const u8;
    let (points8, _) = map.as_chunks::<8>();
    let (out8, _) = dst.as_chunks_mut::<8>();
    let fills = vdup_n_u8(fill);
    for (p, o) in points8.iter().zip(out8.iter_mut()) {
        // `RemapPoint` is `repr(C)` (x, y): `vld2q` splits four points into
        // their x and y lanes.
        let first = vld2q_f32(p.as_ptr() as *const f32);
        let second = vld2q_f32((p.as_ptr() as *const f32).add(8));
        let (at0, in0) = offsets4(first.0, first.1, plane, clamp);
        let (at1, in1) = offsets4(second.0, second.1, plane, clamp);
        let (g0, g1) = (gather4(base, at0), gather4(base, at1));
        let bytes = vcreate_u8(u64::from_le_bytes([
            g0[0], g0[1], g0[2], g0[3], g1[0], g1[1], g1[2], g1[3],
        ]));
        let bytes = if clamp {
            bytes
        } else {
            let inside = vmovn_u16(vcombine_u16(vmovn_u32(in0), vmovn_u32(in1)));
            vbsl_u8(inside, bytes, fills)
        };
        vst1_u8(o.as_mut_ptr(), bytes);
    }
    let done = points8.len() * 8;
    let (map, dst) = (&map[done..], &mut dst[done..]);
    let (points, rest) = map.as_chunks::<4>();
    let (out, tail) = dst.as_chunks_mut::<4>();
    for (p, o) in points.iter().zip(out) {
        let xs = [p[0].x, p[1].x, p[2].x, p[3].x];
        let ys = [p[0].y, p[1].y, p[2].y, p[3].y];
        *o = four(xs, ys, plane, clamp, fill);
    }
    if let Some(&last) = rest.last() {
        // The tail, padded with its last point to one full lane set.
        let at = |i: usize| rest.get(i).copied().unwrap_or(last);
        let (xs, ys) = (
            core::array::from_fn(|i| at(i).x),
            core::array::from_fn(|i| at(i).y),
        );
        let got = four(xs, ys, plane, clamp, fill);
        let k = tail.len();
        tail.copy_from_slice(&got[..k]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    #[test]
    fn neon_remap_rows_match_scalar() {
        crate::accel::conform(
            "eidos.sampling.sample_remap",
            daedalus_accel::Backend::Neon64,
            || {
                let (w, h, stride) = (37usize, 23usize, 41usize);
                let image: Vec<u8> = (0..stride * h).map(|i| (i * 7 + i / 13) as u8).collect();
                let plane = Plane {
                    base: image.as_ptr() as usize,
                    stride,
                    width: w,
                    height: h,
                };
                let mut state = 0x1234_5678_9abc_def1u64;
                let mut coord = |span: f32| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    match state % 9 {
                        0 => (state % 7) as f32 - 3.5,
                        1 => -0.5,
                        2 => span - 0.5,
                        3 => 3.0e9,
                        4 => -3.0e9,
                        _ => ((state >> 16) % 4000) as f32 / 4000.0 * (span + 6.0) - 3.0,
                    }
                };
                for border in [
                    BorderMode::Clamp,
                    BorderMode::Constant(77),
                    BorderMode::Transparent,
                ] {
                    for n in (1..=70).chain([127, 128, 129, 257]) {
                        let map: Vec<RemapPoint> = (0..n)
                            .map(|_| RemapPoint {
                                x: coord(w as f32),
                                y: coord(h as f32),
                            })
                            .collect();
                        let want: Vec<u8> = map
                            .iter()
                            .map(|p| {
                                let (x, y) = (p.x.round() as i32, p.y.round() as i32);
                                match crate::border::border_coord(border, w, h, x, y) {
                                    Some((x, y)) => image[y * stride + x],
                                    None => match border {
                                        BorderMode::Constant(v) => v,
                                        _ => 0,
                                    },
                                }
                            })
                            .collect();
                        let mut got = std::vec![5u8; n];
                        assert!(remap_nearest_row(plane, border, &map, &mut got));
                        assert_eq!(got, want, "{border:?} n {n}");
                    }
                }
            },
        );
    }
}
