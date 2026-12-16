#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The sparse Lucas-Kanade window kernels in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V each kernel is `scalar.rs`'s). Every
//! operation is integer: the bilinear taps are widening multiply-adds into
//! 32-bit lanes, rounded and narrowed as the scalar code rounds them, and
//! the window sums reduce 32-bit products into 64-bit lanes, so the results
//! are the scalar results bit for bit. Every strip takes the `vl` the
//! hardware gives, so nothing depends on VLEN.

use core::arch::asm;

use super::{Bilinear, OUTSIDE, VALUE_SHIFT, WEIGHT_BITS, scalar};
use eidos_frame::rvv::available;

/// Asserts that the window's bilinear taps (`size + 1` rows and columns
/// from `origin`) lie inside a source of `src_len` values.
#[inline]
fn check_window(src_len: usize, stride: usize, origin: usize, size: usize) {
    assert!(
        origin + size * stride + size < src_len,
        "window taps lie inside the source"
    );
}

/// The weights as the asm operands (each fits 16 bits).
fn weights(w: Bilinear) -> [usize; 4] {
    [w.w00, w.w01, w.w10, w.w11].map(|v| v as isize as usize)
}

/// One window row of bilinear `u8` taps from `top` (the row below at
/// `top + stride`): `(sum + 2^(shift - 1)) >> shift` minus `values` (when
/// `values` is non-null) into `out`.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
unsafe fn pixel_row(
    top: *const u8,
    stride: usize,
    n: usize,
    w: [usize; 4],
    shift_round: usize,
    values: *const i16,
    out: *mut i16,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "1:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vle8.v v1, ({p})",
        "addi {t}, {p}, 1",
        "vle8.v v2, ({t})",
        "add {t}, {p}, {stride}",
        "vle8.v v3, ({t})",
        "addi {t}, {t}, 1",
        "vle8.v v4, ({t})",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v6, v1",
        "vzext.vf2 v8, v2",
        "vzext.vf2 v10, v3",
        "vzext.vf2 v12, v4",
        "vwmul.vx v16, v6, {w00}",
        "vwmacc.vx v16, {w01}, v8",
        "vwmacc.vx v16, {w10}, v10",
        "vwmacc.vx v16, {w11}, v12",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vadd.vx v16, v16, {round}",
        "vsra.vx v16, v16, {shift}",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vnsra.wi v20, v16, 0",
        "beqz {v}, 2f",
        "vle16.v v22, ({v})",
        "vsub.vv v20, v20, v22",
        "slli {t}, {vl}, 1",
        "add {v}, {v}, {t}",
        "2:",
        "vse16.v v20, ({o})",
        "add {p}, {p}, {vl}",
        "slli {t}, {vl}, 1",
        "add {o}, {o}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) top => _,
        v = inout(reg) values => _,
        o = inout(reg) out => _,
        stride = in(reg) stride,
        w00 = in(reg) w[0],
        w01 = in(reg) w[1],
        w10 = in(reg) w[2],
        w11 = in(reg) w[3],
        round = in(reg) 1usize << (shift_round - 1),
        shift = in(reg) shift_round,
        out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
        out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _,
        out("v22") _, out("v23") _,
        options(nostack),
    );
}

/// [`pixel_row`] for `i16` taps (`stride` in values), no `values`.
#[inline(never)]
unsafe fn plane_row(top: *const i16, stride: usize, n: usize, w: [usize; 4], out: *mut i16) {
    asm!(
        ".option push",
        ".option arch, +v",
        "1:",
        "vsetvli {vl}, {n}, e16, m2, ta, ma",
        "vle16.v v6, ({p})",
        "addi {t}, {p}, 2",
        "vle16.v v8, ({t})",
        "add {t}, {p}, {stride}",
        "vle16.v v10, ({t})",
        "addi {t}, {t}, 2",
        "vle16.v v12, ({t})",
        "vwmul.vx v16, v6, {w00}",
        "vwmacc.vx v16, {w01}, v8",
        "vwmacc.vx v16, {w10}, v10",
        "vwmacc.vx v16, {w11}, v12",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vadd.vx v16, v16, {round}",
        "vsra.vx v16, v16, {shift}",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vnsra.wi v20, v16, 0",
        "vse16.v v20, ({o})",
        "slli {t}, {vl}, 1",
        "add {p}, {p}, {t}",
        "add {o}, {o}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) top => _,
        o = inout(reg) out => _,
        stride = in(reg) stride * 2,
        w00 = in(reg) w[0],
        w01 = in(reg) w[1],
        w10 = in(reg) w[2],
        w11 = in(reg) w[3],
        round = in(reg) 1usize << (WEIGHT_BITS - 1),
        shift = in(reg) WEIGHT_BITS as usize,
        out("v6") _, out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _,
        options(nostack),
    );
}

/// Bilinear pixel values of a window, in [`super::VALUE_ONE`] units.
pub(super) fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if !available() || size == 0 {
        return scalar::interp_window_pixels(src, stride, origin, size, w, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(out.len() >= size * size, "the window fits the output");
    let w = weights(w);
    for wy in 0..size {
        // SAFETY: V is present; the row's taps are inside `src` (checked
        // above) and its `size` outputs inside `out`.
        unsafe {
            pixel_row(
                src.as_ptr().add(origin + wy * stride),
                stride,
                size,
                w,
                VALUE_SHIFT as usize,
                core::ptr::null(),
                out.as_mut_ptr().add(wy * size),
            )
        };
    }
}

/// Bilinear derivatives of a window, at the Scharr scale.
pub(super) fn interp_window_planes(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if !available() || size == 0 {
        return scalar::interp_window_planes(src, stride, origin, size, w, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(out.len() >= size * size, "the window fits the output");
    let w = weights(w);
    for wy in 0..size {
        // SAFETY: as in `interp_window_pixels`.
        unsafe {
            plane_row(
                src.as_ptr().add(origin + wy * stride),
                stride,
                size,
                w,
                out.as_mut_ptr().add(wy * size),
            )
        };
    }
}

/// The residual of a window: its bilinear pixel values minus the previous
/// patch's `values`, in [`super::VALUE_ONE`] units.
pub(super) fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    if !available() || size == 0 {
        return scalar::difference_window(src, stride, origin, size, w, values, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(
        out.len() >= size * size && values.len() >= size * size,
        "the window fits the values and the output"
    );
    let w = weights(w);
    for wy in 0..size {
        // SAFETY: as in `interp_window_pixels`; `values` holds the row too.
        unsafe {
            pixel_row(
                src.as_ptr().add(origin + wy * stride),
                stride,
                size,
                w,
                VALUE_SHIFT as usize,
                values.as_ptr().add(wy * size),
                out.as_mut_ptr().add(wy * size),
            )
        };
    }
}

/// Fused residual + `(diff . dx, diff . dy)` (reuses RVV `difference_window` + `dot2`
/// with the caller's scratch buffer when V is present, else fused scalar).
#[allow(clippy::too_many_arguments)]
pub(super) fn difference_dot2(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
    scratch: &mut [i16],
) -> (i64, i64) {
    if !available() || size == 0 {
        return scalar::difference_dot2(src, stride, origin, size, w, values, dx, dy, scratch);
    }
    difference_window(src, stride, origin, size, w, values, scratch);
    dot2(&scratch[..size * size], dx, dy)
}

/// Fused residual + sum of absolute values.
#[allow(clippy::too_many_arguments)]
pub(super) fn difference_abs_sum(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    scratch: &mut [i16],
) -> i64 {
    if !available() || size == 0 {
        return scalar::difference_abs_sum(src, stride, origin, size, w, values, scratch);
    }
    difference_window(src, stride, origin, size, w, values, scratch);
    abs_sum(&scratch[..size * size])
}

/// The Gram sums of two windows, `(a . a, a . b, b . b)`.
pub(super) fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let n = a.len().min(b.len());
    if !available() || n == 0 {
        return scalar::gram(a, b);
    }
    let (xx, xy, yy): (i64, i64, i64);
    // SAFETY: V is present; `a` and `b` hold `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.s.x v24, zero",
            "vmv.s.x v25, zero",
            "vmv.s.x v26, zero",
            "1:",
            "vsetvli {vl}, {n}, e16, m2, ta, ma",
            "vle16.v v2, ({a})",
            "vle16.v v4, ({b})",
            "vwmul.vv v8, v2, v2",
            "vwmul.vv v12, v2, v4",
            "vwmul.vv v16, v4, v4",
            "vsetvli zero, {vl}, e32, m4, ta, ma",
            "vwredsum.vs v24, v8, v24",
            "vwredsum.vs v25, v12, v25",
            "vwredsum.vs v26, v16, v26",
            "slli {t}, {vl}, 1",
            "add {a}, {a}, {t}",
            "add {b}, {b}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.x.s {xx}, v24",
            "vmv.x.s {xy}, v25",
            "vmv.x.s {yy}, v26",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) a.as_ptr() => _,
            b = inout(reg) b.as_ptr() => _,
            xx = out(reg) xx,
            xy = out(reg) xy,
            yy = out(reg) yy,
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v8") _, out("v9") _,
            out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v24") _, out("v25") _,
            out("v26") _,
            options(nostack, readonly),
        );
    }
    (xx, xy, yy)
}

/// The sums `(a . x, a . y)` of one window against two others.
pub(super) fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let n = a.len().min(x.len()).min(y.len());
    if !available() || n == 0 {
        return scalar::dot2(a, x, y);
    }
    let (sx, sy): (i64, i64);
    // SAFETY: V is present; the three windows hold `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.s.x v24, zero",
            "vmv.s.x v25, zero",
            "1:",
            "vsetvli {vl}, {n}, e16, m2, ta, ma",
            "vle16.v v2, ({a})",
            "vle16.v v4, ({x})",
            "vle16.v v6, ({y})",
            "vwmul.vv v8, v2, v4",
            "vwmul.vv v12, v2, v6",
            "vsetvli zero, {vl}, e32, m4, ta, ma",
            "vwredsum.vs v24, v8, v24",
            "vwredsum.vs v25, v12, v25",
            "slli {t}, {vl}, 1",
            "add {a}, {a}, {t}",
            "add {x}, {x}, {t}",
            "add {y}, {y}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.x.s {sx}, v24",
            "vmv.x.s {sy}, v25",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) a.as_ptr() => _,
            x = inout(reg) x.as_ptr() => _,
            y = inout(reg) y.as_ptr() => _,
            sx = out(reg) sx,
            sy = out(reg) sy,
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
            out("v14") _, out("v15") _, out("v24") _, out("v25") _,
            options(nostack, readonly),
        );
    }
    (sx, sy)
}

/// The exact sum of absolute values.
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    let n = a.len();
    if !available() || n == 0 {
        return scalar::abs_sum(a);
    }
    let total: i64;
    // SAFETY: V is present; `a` holds `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.s.x v24, zero",
            "1:",
            "vsetvli {vl}, {n}, e16, m2, ta, ma",
            "vle16.v v2, ({a})",
            "vsetvli zero, {vl}, e32, m4, ta, ma",
            "vsext.vf2 v8, v2",
            "vrsub.vi v12, v8, 0",
            "vmax.vv v8, v8, v12",
            "vwredsum.vs v24, v8, v24",
            "slli {t}, {vl}, 1",
            "add {a}, {a}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "vsetivli zero, 1, e64, m1, ta, ma",
            "vmv.x.s {total}, v24",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) a.as_ptr() => _,
            total = out(reg) total,
            out("v2") _, out("v3") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _, out("v24") _,
            options(nostack, readonly),
        );
    }
    total
}

/// One output row of the 2x2 area reduction, `(a + b + c + d + 2) >> 2`.
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let n = out.len();
    if !available() || n == 0 || top.len() < 2 * n || bottom.len() < 2 * n {
        return scalar::reduce_row(top, bottom, out);
    }
    // SAFETY: V is present; `top` and `bottom` hold `2 n` bytes, `out` `n`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e8, m1, ta, ma",
            "vlseg2e8.v v1, ({t0})",
            "vlseg2e8.v v3, ({b0})",
            "vwaddu.vv v6, v1, v2",
            "vwaddu.wv v6, v6, v3",
            "vwaddu.wv v6, v6, v4",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vadd.vi v6, v6, 2",
            "vsrl.vi v6, v6, 2",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vnsrl.wi v8, v6, 0",
            "vse8.v v8, ({o})",
            "slli {t}, {vl}, 1",
            "add {t0}, {t0}, {t}",
            "add {b0}, {b0}, {t}",
            "add {o}, {o}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            t0 = inout(reg) top.as_ptr() => _,
            b0 = inout(reg) bottom.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _,
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v6") _, out("v7") _,
            out("v8") _,
            options(nostack),
        );
    }
}

/// The vertical Scharr pass: `smooth = 3 (above + below) + 10 row` and
/// `diff = below - above`.
pub(super) fn scharr_vertical(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let n = smooth.len();
    if !available()
        || n == 0
        || diff.len() < n
        || above.len() < n
        || row.len() < n
        || below.len() < n
    {
        return scalar::scharr_vertical(above, row, below, smooth, diff);
    }
    // SAFETY: V is present; every slice holds `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "li {t}, 3",
            "li {u}, 10",
            "1:",
            "vsetvli {vl}, {n}, e8, m1, ta, ma",
            "vle8.v v1, ({a})",
            "vle8.v v2, ({r})",
            "vle8.v v3, ({b})",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vzext.vf2 v4, v1",
            "vzext.vf2 v6, v2",
            "vzext.vf2 v8, v3",
            "vadd.vv v10, v4, v8",
            "vmul.vx v10, v10, {t}",
            "vmacc.vx v10, {u}, v6",
            "vsub.vv v12, v8, v4",
            "vse16.v v10, ({s})",
            "vse16.v v12, ({d})",
            "add {a}, {a}, {vl}",
            "add {r}, {r}, {vl}",
            "add {b}, {b}, {vl}",
            "slli {w}, {vl}, 1",
            "add {s}, {s}, {w}",
            "add {d}, {d}, {w}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            u = out(reg) _,
            w = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) above.as_ptr() => _,
            r = inout(reg) row.as_ptr() => _,
            b = inout(reg) below.as_ptr() => _,
            s = inout(reg) smooth.as_mut_ptr() => _,
            d = inout(reg) diff.as_mut_ptr() => _,
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _,
            out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _,
            out("v13") _,
            options(nostack),
        );
    }
}

/// The horizontal Scharr pass at the interior columns `1..n - 1`:
/// `dx = smooth[x + 1] - smooth[x - 1]` and `dy = 3 (diff[x - 1] +
/// diff[x + 1]) + 10 diff[x]`.
pub(super) fn scharr_horizontal(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let n = smooth.len();
    if !available() || n < 3 || diff.len() < n || out_x.len() < n || out_y.len() < n {
        return scalar::scharr_horizontal(smooth, diff, out_x, out_y);
    }
    // SAFETY: V is present; columns `0..n` of every slice exist, and the
    // kernel writes `1..n - 1` from taps `0..n`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "li {t}, 3",
            "li {u}, 10",
            "1:",
            "vsetvli {vl}, {n}, e16, m2, ta, ma",
            "vle16.v v2, ({s})",
            "addi {w}, {s}, 4",
            "vle16.v v4, ({w})",
            "vsub.vv v4, v4, v2",
            "vle16.v v6, ({d})",
            "addi {w}, {d}, 4",
            "vle16.v v8, ({w})",
            "vadd.vv v6, v6, v8",
            "vmul.vx v6, v6, {t}",
            "addi {w}, {d}, 2",
            "vle16.v v8, ({w})",
            "vmacc.vx v6, {u}, v8",
            "vse16.v v4, ({x})",
            "vse16.v v6, ({y})",
            "slli {w}, {vl}, 1",
            "add {s}, {s}, {w}",
            "add {d}, {d}, {w}",
            "add {x}, {x}, {w}",
            "add {y}, {y}, {w}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            u = out(reg) _,
            w = out(reg) _,
            n = inout(reg) n - 2 => _,
            s = inout(reg) smooth.as_ptr() => _,
            d = inout(reg) diff.as_ptr() => _,
            x = inout(reg) out_x.as_mut_ptr().add(1) => _,
            y = inout(reg) out_y.as_mut_ptr().add(1) => _,
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _,
            options(nostack),
        );
    }
}

/// One row of a border window's pixel taps, `out[i] = line[cols[i]]`
/// (`vluxei64` byte gathers). A column past `line` leaves the row to
/// `scalar.rs`, which panics on it as the scalar build does.
pub(super) fn gather_row_u8(line: &[u8], cols: &[usize], out: &mut [u8]) {
    let n = out.len().min(cols.len());
    if !available() || n == 0 {
        return scalar::gather_row_u8(line, cols, out);
    }
    let bad: usize;
    // SAFETY: V is present; `cols` and `out` hold `n` entries, and each
    // strip's columns are checked below `line.len()` before it is gathered.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e64, m8, ta, ma",
            "vle64.v v8, ({c})",
            "vmsgeu.vx v0, v8, {len}",
            "vfirst.m {t}, v0",
            "bgez {t}, 3f",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vluxei64.v v1, ({line}), v8",
            "vse8.v v1, ({o})",
            "slli {t}, {vl}, 3",
            "add {c}, {c}, {t}",
            "add {o}, {o}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "li {bad}, 0",
            "j 4f",
            "3:",
            "li {bad}, 1",
            "4:",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            bad = out(reg) bad,
            n = inout(reg) n => _,
            c = inout(reg) cols.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _,
            line = in(reg) line.as_ptr(),
            len = in(reg) line.len(),
            out("v0") _, out("v1") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack),
        );
    }
    if bad != 0 {
        scalar::gather_row_u8(line, cols, out);
    }
}

/// One row of a border window's derivative taps, `line[cols[i]]` or zero
/// where the column is [`OUTSIDE`] (masked `vluxei64` gathers into a zeroed
/// strip). Any other column past `line` leaves the row to `scalar.rs`.
pub(super) fn gather_row_i16(line: &[i16], cols: &[usize], out: &mut [i16]) {
    let n = out.len().min(cols.len());
    if !available() || n == 0 {
        return scalar::gather_row_i16(line, cols, out);
    }
    let bad: usize;
    // SAFETY: V is present; `cols` and `out` hold `n` entries, and only the
    // columns below `line.len()` are gathered (the rest are masked off, and a
    // strip with a column past `line` other than OUTSIDE is not gathered).
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e64, m8, ta, ma",
            "vle64.v v8, ({c})",
            "vmsgeu.vx v0, v8, {len}",
            "vmsne.vx v1, v8, {outside}",
            "vmand.mm v1, v0, v1",
            "vfirst.m {t}, v1",
            "bgez {t}, 3f",
            "vmnot.m v0, v0",
            "vsll.vi v8, v8, 1",
            "vsetvli zero, {vl}, e16, m2, ta, mu",
            "vmv.v.i v2, 0",
            "vluxei64.v v2, ({line}), v8, v0.t",
            "vse16.v v2, ({o})",
            "slli {t}, {vl}, 3",
            "add {c}, {c}, {t}",
            "slli {t}, {vl}, 1",
            "add {o}, {o}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "li {bad}, 0",
            "j 4f",
            "3:",
            "li {bad}, 1",
            "4:",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            bad = out(reg) bad,
            n = inout(reg) n => _,
            c = inout(reg) cols.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _,
            line = in(reg) line.as_ptr(),
            len = in(reg) line.len(),
            outside = in(reg) OUTSIDE,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v8") _, out("v9") _,
            out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack),
        );
    }
    if bad != 0 {
        scalar::gather_row_i16(line, cols, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0 >> 8
        }

        fn pixel(&mut self) -> u8 {
            // Extremes in the mix: flat 0 and 255 runs as well as noise.
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }

        fn derivative(&mut self) -> i16 {
            // Scharr derivatives reach 8160 in magnitude.
            let v = (self.next() % 16321) as i32 - 8160;
            v as i16
        }

        fn fraction(&mut self) -> f32 {
            (self.next() % 1000) as f32 / 1000.0
        }
    }

    #[test]
    fn window_kernels_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.motion.sparse_lucas_kanade",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Lcg(7);
                for size in (1..=30).chain([41, 64]) {
                    for _ in 0..40 {
                        let w = Bilinear::new(rng.fraction(), rng.fraction());
                        // A window inside a source with a row of slack on each side.
                        let stride = size + 1 + (rng.next() % 5) as usize;
                        let origin = (rng.next() % 4) as usize;
                        let len = origin + size * stride + size + 1 + stride;
                        let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();
                        let derivs_x: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                        let derivs_y: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                        let values: Vec<i16> =
                            (0..size * size).map(|_| rng.pixel() as i16 * 32).collect();

                        let (mut want, mut got) =
                            (vec![0i16; size * size], vec![0i16; size * size]);
                        scalar::interp_window_pixels(&pixels, stride, origin, size, w, &mut want);
                        interp_window_pixels(&pixels, stride, origin, size, w, &mut got);
                        assert_eq!(got, want, "interp_window_pixels size {size}");

                        scalar::interp_window_planes(&derivs_x, stride, origin, size, w, &mut want);
                        interp_window_planes(&derivs_x, stride, origin, size, w, &mut got);
                        assert_eq!(got, want, "interp_window_planes size {size}");

                        scalar::difference_window(
                            &pixels, stride, origin, size, w, &values, &mut want,
                        );
                        difference_window(&pixels, stride, origin, size, w, &values, &mut got);
                        assert_eq!(got, want, "difference_window size {size}");

                        let (x, y) = (&derivs_x[..size * size], &derivs_y[..size * size]);
                        assert_eq!(gram(x, y), scalar::gram(x, y), "gram size {size}");
                        assert_eq!(
                            dot2(&values, x, y),
                            scalar::dot2(&values, x, y),
                            "dot2 size {size}"
                        );
                        assert_eq!(
                            abs_sum(&want),
                            scalar::abs_sum(&want),
                            "abs_sum size {size}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn gram_stays_exact_at_the_flush_bound() {
        crate::accel::conform(
            "eidos.motion.sparse_lucas_kanade",
            daedalus_accel::Backend::Rvv,
            || {
                // Every product at the extreme 8160 * 8160, over several flush blocks.
                for len in [8, 255, 256, 257, 441, 1000] {
                    let a = vec![8160i16; len];
                    let b = vec![-8160i16; len];
                    assert_eq!(gram(&a, &b), scalar::gram(&a, &b), "len {len}");
                    assert_eq!(dot2(&a, &b, &b), scalar::dot2(&a, &b, &b), "len {len}");
                }
            },
        );
    }

    #[test]
    fn build_kernels_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.motion.sparse_lucas_kanade",
            daedalus_accel::Backend::Rvv,
            build_kernels_match_scalar,
        );
    }

    fn build_kernels_match_scalar() {
        let mut rng = Lcg(11);
        for width in (1..=40).chain([63, 64, 65, 1280]) {
            let row =
                |rng: &mut Lcg, n: usize| -> Vec<u8> { (0..n).map(|_| rng.pixel()).collect() };
            let (above, mid, below) = (
                row(&mut rng, width),
                row(&mut rng, width),
                row(&mut rng, width),
            );
            let (mut smooth_want, mut diff_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut smooth_got, mut diff_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_vertical(&above, &mid, &below, &mut smooth_want, &mut diff_want);
            scharr_vertical(&above, &mid, &below, &mut smooth_got, &mut diff_got);
            assert_eq!(smooth_got, smooth_want, "smooth width {width}");
            assert_eq!(diff_got, diff_want, "diff width {width}");

            let (mut x_want, mut y_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut x_got, mut y_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_horizontal(&smooth_want, &diff_want, &mut x_want, &mut y_want);
            scharr_horizontal(&smooth_want, &diff_want, &mut x_got, &mut y_got);
            assert_eq!(x_got, x_want, "dx width {width}");
            assert_eq!(y_got, y_want, "dy width {width}");

            // A reduction reads two rows of 2 * width pixels.
            let top = row(&mut rng, 2 * width);
            let bottom = row(&mut rng, 2 * width);
            let (mut want, mut got) = (vec![0u8; width], vec![0u8; width]);
            scalar::reduce_row(&top, &bottom, &mut want);
            reduce_row(&top, &bottom, &mut got);
            assert_eq!(got, want, "reduce width {width}");
        }
    }

    #[test]
    fn border_gathers_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.motion.lucas_kanade_driver",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Lcg(11);
                for len in [1usize, 2, 7, 16, 33, 200] {
                    let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();
                    let derivs: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                    for n in (0..=40).chain([65, 130]) {
                        let cols: Vec<usize> =
                            (0..n).map(|_| (rng.next() as usize) % len).collect();
                        let (mut want, mut got) = (vec![1u8; n], vec![2u8; n]);
                        scalar::gather_row_u8(&pixels, &cols, &mut want);
                        gather_row_u8(&pixels, &cols, &mut got);
                        assert_eq!(got, want, "gather_row_u8 len {len} n {n}");

                        let cols: Vec<usize> = (0..n)
                            .map(|_| match rng.next() % 4 {
                                0 => OUTSIDE,
                                _ => (rng.next() as usize) % len,
                            })
                            .collect();
                        let (mut want, mut got) = (vec![1i16; n], vec![2i16; n]);
                        scalar::gather_row_i16(&derivs, &cols, &mut want);
                        gather_row_i16(&derivs, &cols, &mut got);
                        assert_eq!(got, want, "gather_row_i16 len {len} n {n}");
                    }
                }
            },
        );
    }

    #[test]
    #[should_panic]
    fn a_pixel_column_past_the_row_panics_as_scalar_does() {
        let mut out = [0u8; 20];
        let mut cols = [0usize; 20];
        cols[17] = 8;
        gather_row_u8(&[0u8; 8], &cols, &mut out);
    }

    #[test]
    #[should_panic]
    fn a_derivative_column_past_the_row_panics_as_scalar_does() {
        let mut out = [0i16; 20];
        let mut cols = [OUTSIDE; 20];
        cols[3] = 8;
        gather_row_i16(&[0i16; 8], &cols, &mut out);
    }
}
