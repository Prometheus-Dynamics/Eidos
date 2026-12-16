#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The corner refiner's edge profiles in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`;
//! without V the scalar code runs). Written, untested on board.
//!
//! Decode grids sample a row of cells in lanes: the cell centres as the
//! scalar code's fused `lerp` and round-half-away (`frm` RMM), the 3x3
//! windows as nine `vluxei64` byte gathers summed in 16 bits, and the
//! rounded mean as one unsigned division.
//!
//! A profile's samples run in lanes: each lane's 16.16 position is the
//! scalar walk's (`start + j step`, exact in integers), its fractions the
//! same exact conversions, its four taps `vluxei64` byte gathers, and the
//! interpolation the scalar `f32` operations in their order (separate
//! multiplies and adds, round to nearest even), so every sample is the
//! scalar sample bit for bit.

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

/// [`super::StridedLuma::bilinear_interior_steps`]' samples: `out[j]` is
/// the bilinear sample at the 16.16 position `(x + j dx, y + j dy)` of
/// `data` (row stride `stride`).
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
    let n = out.len();
    if n == 0 {
        return;
    }
    // The positions move linearly, so the first and the last sample bound
    // every tap.
    let last = (n - 1) as i64;
    for (px, py) in [(x, y), (x + last * dx, y + last * dy)] {
        assert!(px >= 0 && py >= 0, "a sample left the plane");
        let index = (py >> 16) as usize * stride + (px >> 16) as usize;
        assert!(index + stride + 1 < data.len(), "a sample left the plane");
    }
    // SAFETY: V is present (checked by the caller); every tap index lies
    // between the first and the last sample's, both checked above, and
    // `out` holds `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "li {t}, 0x37800000",
            "fmv.w.x {inv}, {t}",
            "1:",
            // positions: x + j dx, y + j dy (j from `done`)
            "vsetvli {vl}, {n}, e64, m4, ta, ma",
            "vid.v v8",
            "vadd.vx v8, v8, {done}",
            "vmul.vx v12, v8, {dy}",
            "vadd.vx v12, v12, {y}",
            "vmul.vx v8, v8, {dx}",
            "vadd.vx v8, v8, {x}",
            // fractions (16 bits each, exact in f32), and tap indices
            "li {t}, 0xffff",
            "vand.vx v16, v8, {t}",
            "vand.vx v20, v12, {t}",
            "vsra.vi v8, v8, 16",
            "vsra.vi v12, v12, 16",
            "vmul.vx v12, v12, {stride}",
            "vadd.vv v8, v8, v12",
            "vsetvli zero, zero, e32, m2, ta, ma",
            "vfncvt.f.xu.w v24, v16",
            "vfncvt.f.xu.w v26, v20",
            "vfmul.vf v24, v24, {inv}",
            "vfmul.vf v26, v26, {inv}",
            // taps p00, p10, p01, p11
            "vsetvli zero, zero, e8, mf2, ta, ma",
            "vluxei64.v v0, ({d}), v8",
            "addi {t}, {d}, 1",
            "vluxei64.v v1, ({t}), v8",
            "add {t}, {d}, {stride}",
            "vluxei64.v v2, ({t}), v8",
            "addi {t}, {t}, 1",
            "vluxei64.v v3, ({t}), v8",
            "vsetvli zero, zero, e32, m2, ta, ma",
            "vzext.vf4 v16, v0",
            "vfcvt.f.xu.v v16, v16",
            "vzext.vf4 v18, v1",
            "vfcvt.f.xu.v v18, v18",
            "vzext.vf4 v20, v2",
            "vfcvt.f.xu.v v20, v20",
            "vzext.vf4 v22, v3",
            "vfcvt.f.xu.v v22, v22",
            // top = (p10 - p00) fx + p00; bottom = (p11 - p01) fx + p01
            "vfsub.vv v18, v18, v16",
            "vfmul.vv v18, v18, v24",
            "vfadd.vv v18, v18, v16",
            "vfsub.vv v22, v22, v20",
            "vfmul.vv v22, v22, v24",
            "vfadd.vv v22, v22, v20",
            // (bottom - top) fy + top
            "vfsub.vv v22, v22, v18",
            "vfmul.vv v22, v22, v26",
            "vfadd.vv v22, v22, v18",
            "vse32.v v22, ({o})",
            "slli {t}, {vl}, 2",
            "add {o}, {o}, {t}",
            "add {done}, {done}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            t = out(reg) _,
            vl = out(reg) _,
            inv = out(freg) _,
            n = inout(reg) n => _,
            done = inout(reg) 0usize => _,
            o = inout(reg) out.as_mut_ptr() => _,
            d = in(reg) data.as_ptr(),
            stride = in(reg) stride,
            x = in(reg) x,
            y = in(reg) y,
            dx = in(reg) dx,
            dy = in(reg) dy,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            options(nostack),
        );
    }
}

/// One row of a decode grid's interior samples: cell `k` (`k < out.len()`,
/// at most 9) is the rounded 3x3 mean of `data` (row stride `stride`)
/// around `(round(lerp(ax[k], bx[k], t)), round(lerp(ay[k], by[k], t)))`,
/// with `lerp(a, b, t) = a.mul_add(1 - t, b t)` fused as the scalar code
/// does it and `round` half away from zero, so every byte is the scalar
/// sampler's. Returns false, writing nothing, when a 3x3 window would leave
/// `data`.
#[allow(clippy::too_many_arguments)]
pub(super) fn mean3x3_grid_row(
    data: &[u8],
    stride: usize,
    (ax, bx): (&[f32], &[f32]),
    (ay, by): (&[f32], &[f32]),
    t: f32,
    out: &mut [u8],
) -> bool {
    let n = out.len();
    assert!(n <= 9 && ax.len() >= n && bx.len() >= n && ay.len() >= n && by.len() >= n);
    if n == 0 {
        return true;
    }
    // The last top-left index whose window fits.
    let limit = match data.len().checked_sub(2 * stride + 3) {
        Some(limit) => limit,
        None => return false,
    };
    let fits: usize;
    // SAFETY: V is present (checked by the caller); `n` is at most 9, under
    // VLMAX at e32/m4 for any VLEN of 128 or more, so one pass covers the
    // row; the four position rows hold `n` values and `out` `n` bytes; the
    // gathers run only when the largest window index (unsigned, so a
    // negative one is huge) is at most `limit`, so every tap is in `data`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "vsetvli zero, {n}, e32, m4, ta, ma",
            // x = (1 - t) ax + bx t, fused; y the same
            "vle32.v v8, ({ax})",
            "vle32.v v12, ({bx})",
            "vfmul.vf v12, v12, {t}",
            "vfmacc.vf v12, {omt}, v8",
            "vle32.v v16, ({ay})",
            "vle32.v v20, ({by})",
            "vfmul.vf v20, v20, {t}",
            "vfmacc.vf v20, {omt}, v16",
            // round half away from zero
            "fsrmi 4",
            "vfcvt.x.f.v v12, v12",
            "vfcvt.x.f.v v20, v20",
            "fsrmi 0",
            // top-left index (sy - 1) stride + sx - 1
            "vsetvli zero, {n}, e64, m8, ta, ma",
            "vsext.vf2 v0, v20",
            "vadd.vi v0, v0, -1",
            "vmul.vx v0, v0, {stride}",
            "vsext.vf2 v24, v12",
            "vadd.vi v24, v24, -1",
            "vadd.vv v24, v24, v0",
            "vmv.s.x v8, zero",
            "vredmaxu.vs v8, v24, v8",
            "vmv.x.s {top}, v8",
            "li {fits}, 0",
            "bltu {limit}, {top}, 2f",
            "li {fits}, 1",
            // nine taps, summed in 16 bits
            "vsetvli zero, {n}, e8, m1, ta, ma",
            "vluxei64.v v1, ({d}), v24",
            "addi {a}, {d}, 1",
            "vluxei64.v v2, ({a}), v24",
            "vwaddu.vv v4, v1, v2",
            "addi {a}, {d}, 2",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "add {a}, {d}, {stride}",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "add {a}, {d}, {stride}",
            "add {a}, {a}, {stride}",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            // (sum + 4) / 9
            "vsetvli zero, {n}, e16, m2, ta, ma",
            "vadd.vi v4, v4, 4",
            "li {a}, 9",
            "vdivu.vx v4, v4, {a}",
            "vsetvli zero, {n}, e8, m1, ta, ma",
            "vnsrl.wi v1, v4, 0",
            "vse8.v v1, ({o})",
            "2:",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            top = out(reg) _,
            a = out(reg) _,
            fits = out(reg) fits,
            n = in(reg) n,
            ax = in(reg) ax.as_ptr(),
            bx = in(reg) bx.as_ptr(),
            ay = in(reg) ay.as_ptr(),
            by = in(reg) by.as_ptr(),
            t = in(freg) t,
            omt = in(freg) 1.0 - t,
            stride = in(reg) stride,
            limit = in(reg) limit,
            d = in(reg) data.as_ptr(),
            o = in(reg) out.as_mut_ptr(),
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            out("v28") _, out("v29") _, out("v30") _, out("v31") _,
            options(nostack),
        );
    }
    fits != 0
}

/// Up to nine decode grid cells at given centres: cell `k` (`k <
/// out.len()`) is the rounded 3x3 mean of `data` (row stride `stride`)
/// around `(round(xs[k]), round(ys[k]))`, `round` half away from zero, so
/// every byte is the scalar sampler's. Returns false, writing nothing, when
/// a 3x3 window would leave `data`.
pub(super) fn mean3x3_cells(
    data: &[u8],
    stride: usize,
    xs: &[f32],
    ys: &[f32],
    out: &mut [u8],
) -> bool {
    let n = out.len();
    assert!(n <= 9 && xs.len() >= n && ys.len() >= n);
    if n == 0 {
        return true;
    }
    // The last top-left index whose window fits.
    let limit = match data.len().checked_sub(2 * stride + 3) {
        Some(limit) => limit,
        None => return false,
    };
    let fits: usize;
    // SAFETY: V is present (checked by the caller); `n` is at most 9, under
    // VLMAX at e32/m4 for any VLEN of 128 or more, so one pass covers the
    // cells; the two position rows hold `n` values and `out` `n` bytes; the
    // gathers run only when the largest window index (unsigned, so a
    // negative one is huge) is at most `limit`, so every tap is in `data`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "vsetvli zero, {n}, e32, m4, ta, ma",
            "vle32.v v12, ({xs})",
            "vle32.v v20, ({ys})",
            // round half away from zero
            "fsrmi 4",
            "vfcvt.x.f.v v12, v12",
            "vfcvt.x.f.v v20, v20",
            "fsrmi 0",
            // top-left index (sy - 1) stride + sx - 1
            "vsetvli zero, {n}, e64, m8, ta, ma",
            "vsext.vf2 v0, v20",
            "vadd.vi v0, v0, -1",
            "vmul.vx v0, v0, {stride}",
            "vsext.vf2 v24, v12",
            "vadd.vi v24, v24, -1",
            "vadd.vv v24, v24, v0",
            "vmv.s.x v8, zero",
            "vredmaxu.vs v8, v24, v8",
            "vmv.x.s {top}, v8",
            "li {fits}, 0",
            "bltu {limit}, {top}, 2f",
            "li {fits}, 1",
            // nine taps, summed in 16 bits
            "vsetvli zero, {n}, e8, m1, ta, ma",
            "vluxei64.v v1, ({d}), v24",
            "addi {a}, {d}, 1",
            "vluxei64.v v2, ({a}), v24",
            "vwaddu.vv v4, v1, v2",
            "addi {a}, {d}, 2",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "add {a}, {d}, {stride}",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "add {a}, {d}, {stride}",
            "add {a}, {a}, {stride}",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            "addi {a}, {a}, 1",
            "vluxei64.v v1, ({a}), v24",
            "vwaddu.wv v4, v4, v1",
            // (sum + 4) / 9
            "vsetvli zero, {n}, e16, m2, ta, ma",
            "vadd.vi v4, v4, 4",
            "li {a}, 9",
            "vdivu.vx v4, v4, {a}",
            "vsetvli zero, {n}, e8, m1, ta, ma",
            "vnsrl.wi v1, v4, 0",
            "vse8.v v1, ({o})",
            "2:",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            top = out(reg) _,
            a = out(reg) _,
            fits = out(reg) fits,
            n = in(reg) n,
            xs = in(reg) xs.as_ptr(),
            ys = in(reg) ys.as_ptr(),
            stride = in(reg) stride,
            limit = in(reg) limit,
            d = in(reg) data.as_ptr(),
            o = in(reg) out.as_mut_ptr(),
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            out("v28") _, out("v29") _, out("v30") _, out("v31") _,
            options(nostack),
        );
    }
    fits != 0
}

#[cfg(test)]
mod tests {
    use super::super::StridedLuma;
    use super::*;

    /// Decode grid rows against the scalar sampler (fused `lerp`, round
    /// half away, `mean3x3_interior`), bit for bit: grids of 1 to 9 cells
    /// a row with centres anywhere in the interior, rounding ties included
    /// (centres on half pixels), and windows that leave the plane refused.
    #[test]
    fn rvv_grid_rows_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.aruco.aruco_decode"], || {
            if !available() {
                return;
            }
            let mut state = 0x0123_4567_89ab_cdefu64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            for case in 0..4000 {
                let width = 6 + next(80) as usize;
                let height = 6 + next(60) as usize;
                let stride = width + next(5) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + next(9) as usize;
                // Positions in half-pixel steps (ties) or arbitrary.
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
                let t = next(9) as f32 / 8.0;
                let lerp = |a: f32, b: f32| a.mul_add(1.0 - t, b * t);
                let want: Vec<u8> = (0..n)
                    .map(|k| {
                        let sx = lerp(ax[k], bx[k]).round() as i32;
                        let sy = lerp(ay[k], by[k]).round() as i32;
                        plane.mean3x3_interior(sx, sy)
                    })
                    .collect();
                let mut got = vec![0u8; n];
                assert!(mean3x3_grid_row(
                    &data,
                    stride,
                    (&ax, &bx),
                    (&ay, &by),
                    t,
                    &mut got
                ));
                assert_eq!(want, got, "case {case} n {n}");
            }
            // A window past the plane's end is refused.
            let data = vec![7u8; 10 * 10];
            let mut out = [0u8; 2];
            let (ax, ay) = ([1.0f32, 9.0], [1.0f32, 9.0]);
            assert!(!mean3x3_grid_row(
                &data,
                10,
                (&ax, &ax),
                (&ay, &ay),
                0.0,
                &mut out
            ));
        });
    }

    /// Decode grid cells at given centres against the scalar sampler (round
    /// half away, `mean3x3_interior`), bit for bit: 1 to 9 cells with
    /// centres anywhere in the interior, rounding ties included, and windows
    /// that leave the plane refused.
    #[test]
    fn rvv_cells_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.aruco.aruco_decode"], || {
            if !available() {
                return;
            }
            let mut state = 0x2545_f491_4f6c_dd1du64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            for case in 0..4000 {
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
                let xs: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let ys: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let want: Vec<u8> = (0..n)
                    .map(|k| plane.mean3x3_interior(xs[k].round() as i32, ys[k].round() as i32))
                    .collect();
                let mut got = vec![0u8; n];
                assert!(mean3x3_cells(&data, stride, &xs, &ys, &mut got));
                assert_eq!(want, got, "case {case} n {n}");
            }
            let data = vec![7u8; 10 * 10];
            let mut out = [0u8; 2];
            let (xs, ys) = ([1.0f32, 9.0], [1.0f32, 9.0]);
            assert!(!mean3x3_cells(&data, 10, &xs, &ys, &mut out));
        });
    }

    /// The caller's split into passes of nine (`StridedLuma::mean3x3_cells`)
    /// against the scalar sampler, bit for bit: every count from 10 to 81
    /// (49 and 64 among them, the 7x7 and 8x8 grids), so every short last
    /// pass of 1 to 8 cells runs, not only through end-to-end decodes.
    #[test]
    fn rvv_cells_caller_passes_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.aruco.aruco_decode"], || {
            if !available() {
                return;
            }
            let mut state = 0x9e37_79b9_7f4a_7c15u64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            for n in 10..=81usize {
                for case in 0..4 {
                    let width = 6 + next(80) as usize;
                    let height = 6 + next(60) as usize;
                    let stride = width + next(5) as usize;
                    let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                    let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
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
                        .map(|k| plane.mean3x3_interior(xs[k].round() as i32, ys[k].round() as i32))
                        .collect();
                    let mut got = vec![0u8; n];
                    assert!(plane.mean3x3_cells(&xs, &ys, &mut got), "n {n} case {case}");
                    assert_eq!(want, got, "n {n} case {case}");
                }
            }
        });
    }

    /// Profile samples against the scalar walk, bit for bit: random planes
    /// and strides, every direction, lengths 1 to 64 (every lane tail at
    /// each VLEN), positions up to the plane's last interior pixel.
    #[test]
    fn rvv_profile_samples_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.aruco.aruco_corner_refine"], || {
            if !available() {
                return;
            }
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
                // A segment inside [0, width - 1) x [0, height - 1).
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
