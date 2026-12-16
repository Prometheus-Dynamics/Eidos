#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The nearest-neighbour dense remap (`sample_remap`) on riscv64: RVV 1.0
//! lanes in `.option arch, +v` (opt-in `rvv` feature, the V bit read from
//! `AT_HWCAP` by `eidos_frame::rvv`). Written, untested on board.
//!
//! Each strip loads the map's x and y as strided f32 lanes (the point layout
//! is read with `offset_of!`, not assumed), rounds them half away from zero
//! (`vfcvt.x.f.v` under the RMM rounding mode, saturating to i32 as `as i32`
//! does), applies the Clamp or Constant / Transparent border, forms
//! `y * stride + x` and gathers the bytes with `vluxei32`. Only native-luma
//! planes with one row stride take it; everything else, and any row with a
//! non-finite coordinate (the scalar path's error), stays scalar.

use super::BorderMode;
use crate::types::{RemapPoint, SampleSize};
use core::arch::asm;
use eidos_frame::{LumaRows, LumaSourceKind};

/// A native-luma source plane addressed as `base + y * stride + x`.
#[derive(Clone, Copy)]
pub(crate) struct Plane {
    base: usize,
    stride: usize,
    width: usize,
    height: usize,
}

/// The source as one strided plane, if the RVV rows can sample it: V
/// present, native luma, every row at `base + y * stride` and at least
/// `size.width` wide, `size.height` rows, offsets within 32 bits.
pub(crate) fn plane(src: &LumaRows<'_>, size: SampleSize) -> Option<Plane> {
    if !eidos_frame::rvv::available()
        || size.width == 0
        || size.height == 0
        || size.height > src.len()
    {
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
    let base = map.as_ptr() as *const u8;
    // SAFETY: V is present (`plane` checked it); the strided loads read the
    // `n` points' members at their `offset_of!` offsets; every gathered offset
    // is clamped or masked into the checked plane.
    unsafe {
        remap_loop(
            base.add(core::mem::offset_of!(RemapPoint, x)),
            base.add(core::mem::offset_of!(RemapPoint, y)),
            core::mem::size_of::<RemapPoint>(),
            n,
            plane,
            clamp,
            fill,
            dst.as_mut_ptr(),
        );
    }
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn remap_loop(
    xs: *const u8,
    ys: *const u8,
    step: usize,
    n: usize,
    plane: Plane,
    clamp: bool,
    fill: u8,
    dst: *mut u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        // RMM: round to nearest, ties away from zero (`f32::round`).
        "fsrmi {frm}, 4",
        "2:",
        "vsetvli {vl}, {n}, e32, m4, ta, ma",
        "vlse32.v v8, ({xs}), {step}",
        "vlse32.v v12, ({ys}), {step}",
        "vfcvt.x.f.v v8, v8",
        "vfcvt.x.f.v v12, v12",
        "beqz {clamp}, 3f",
        "vmax.vx v8, v8, zero",
        "vmin.vx v8, v8, {wm1}",
        "vmax.vx v12, v12, zero",
        "vmin.vx v12, v12, {hm1}",
        "vmul.vx v12, v12, {stride}",
        "vadd.vv v8, v8, v12",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vluxei32.v v4, ({base}), v8",
        "j 4f",
        "3:",
        // Inside: 0 <= x <= w - 1 and 0 <= y <= h - 1 (unsigned compares).
        "vmsleu.vx v0, v8, {wm1}",
        "vmsleu.vx v1, v12, {hm1}",
        "vmand.mm v0, v0, v1",
        // Outside lanes address byte 0 (masked off in the gather below).
        "vmnot.m v1, v0",
        "vmv1r.v v2, v0",
        "vmv1r.v v0, v1",
        "vmerge.vxm v8, v8, zero, v0",
        "vmerge.vxm v12, v12, zero, v0",
        "vmv1r.v v0, v2",
        "vmul.vx v12, v12, {stride}",
        "vadd.vv v8, v8, v12",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vmv.v.x v4, {fill}",
        "vluxei32.v v4, ({base}), v8, v0.t",
        "4:",
        "vse8.v v4, ({dst})",
        "mul {t}, {vl}, {step}",
        "add {xs}, {xs}, {t}",
        "add {ys}, {ys}, {t}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "fsrm {frm}",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        frm = out(reg) _,
        n = inout(reg) n => _,
        xs = inout(reg) xs => _,
        ys = inout(reg) ys => _,
        dst = inout(reg) dst => _,
        step = in(reg) step,
        clamp = in(reg) usize::from(clamp),
        fill = in(reg) usize::from(fill),
        wm1 = in(reg) plane.width - 1,
        hm1 = in(reg) plane.height - 1,
        stride = in(reg) plane.stride,
        base = in(reg) plane.base,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(eidos_frame::rvv::available(), expect == "1");
    }

    #[test]
    fn rvv_remap_rows_match_scalar() {
        crate::accel::conform(
            "eidos.sampling.sample_remap",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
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
