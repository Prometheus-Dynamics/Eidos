#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The feature pyramid's row kernels in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`): the Gaussian's row taps (`u8` to `f32`, tap by tap
//! with separate multiplies and adds), its column taps (rounded half to
//! even under round-to-nearest-even and saturated), and the exact linear
//! resize's vertical (`u16`) and horizontal (gathered `u32`) passes, all in
//! the scalar order. Every strip takes the `vl` the hardware gives, so
//! nothing depends on VLEN.

use core::arch::asm;

use super::GAUSSIAN_7;
use eidos_frame::rvv::available;

/// Row taps of `src[x..x + 7]` into every `dst[x]`; returns the outputs
/// written (0 without V).
pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    let n = dst.len();
    if n == 0 || src.len() < n + 6 || !available() {
        return 0;
    }
    let k = GAUSSIAN_7;
    // SAFETY: V is present; `src` holds `n + 6` bytes and `dst` `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e8, m1, ta, ma",
            "vle8.v v1, ({s})",
            "addi {t}, {s}, 1",
            "vle8.v v2, ({t})",
            "addi {t}, {s}, 2",
            "vle8.v v3, ({t})",
            "addi {t}, {s}, 3",
            "vle8.v v4, ({t})",
            "addi {t}, {s}, 4",
            "vle8.v v5, ({t})",
            "addi {t}, {s}, 5",
            "vle8.v v6, ({t})",
            "addi {t}, {s}, 6",
            "vle8.v v7, ({t})",
            "vsetvli zero, {vl}, e32, m4, ta, ma",
            "vzext.vf4 v8, v1",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v12, v8, {k0}",
            "vzext.vf4 v8, v2",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v8, v8, {k1}",
            "vfadd.vv v12, v12, v8",
            "vzext.vf4 v8, v3",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v8, v8, {k2}",
            "vfadd.vv v12, v12, v8",
            "vzext.vf4 v8, v4",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v8, v8, {k3}",
            "vfadd.vv v12, v12, v8",
            "vzext.vf4 v8, v5",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v8, v8, {k4}",
            "vfadd.vv v12, v12, v8",
            "vzext.vf4 v8, v6",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v8, v8, {k5}",
            "vfadd.vv v12, v12, v8",
            "vzext.vf4 v8, v7",
            "vfcvt.f.xu.v v8, v8",
            "vfmul.vf v8, v8, {k6}",
            "vfadd.vv v12, v12, v8",
            "vse32.v v12, ({d})",
            "add {s}, {s}, {vl}",
            "slli {t}, {vl}, 2",
            "add {d}, {d}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            s = inout(reg) src.as_ptr() => _,
            d = inout(reg) dst.as_mut_ptr() => _,
            k0 = in(freg) k[0],
            k1 = in(freg) k[1],
            k2 = in(freg) k[2],
            k3 = in(freg) k[3],
            k4 = in(freg) k[4],
            k5 = in(freg) k[5],
            k6 = in(freg) k[6],
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _,
            out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _,
            out("v13") _, out("v14") _, out("v15") _,
            options(nostack),
        );
    }
    n
}

/// The column taps of the 7 filtered rows (`rows[3]` the centre) into
/// every `dst[x]`: `k3 c`, then `+ k4 (d1 + u1)` and so on, rounded half to
/// even and saturated; returns the outputs written (0 without V).
pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let n = dst.len();
    if n == 0 || rows.iter().any(|row| row.len() < n) || !available() {
        return 0;
    }
    let k = GAUSSIAN_7;
    let r = rows.map(|row| row.as_ptr());
    // SAFETY: V is present; every row holds `n` values and `dst` `n` bytes.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "fsrmi {frm}, 0",
            "li {o}, 0",
            "1:",
            "vsetvli {vl}, {n}, e32, m4, ta, ma",
            "slli {t}, {o}, 2",
            "add {p}, {r3}, {t}",
            "vle32.v v8, ({p})",
            "vfmul.vf v8, v8, {k3}",
            "add {p}, {r4}, {t}",
            "vle32.v v12, ({p})",
            "add {p}, {r2}, {t}",
            "vle32.v v16, ({p})",
            "vfadd.vv v12, v12, v16",
            "vfmul.vf v12, v12, {k4}",
            "vfadd.vv v8, v8, v12",
            "add {p}, {r5}, {t}",
            "vle32.v v12, ({p})",
            "add {p}, {r1}, {t}",
            "vle32.v v16, ({p})",
            "vfadd.vv v12, v12, v16",
            "vfmul.vf v12, v12, {k5}",
            "vfadd.vv v8, v8, v12",
            "add {p}, {r6}, {t}",
            "vle32.v v12, ({p})",
            "add {p}, {r0}, {t}",
            "vle32.v v16, ({p})",
            "vfadd.vv v12, v12, v16",
            "vfmul.vf v12, v12, {k6}",
            "vfadd.vv v8, v8, v12",
            // Rounded half to even, saturated to 0..=255, narrowed.
            "vfcvt.x.f.v v8, v8",
            "vmax.vx v8, v8, zero",
            "li {p}, 255",
            "vmin.vx v8, v8, {p}",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vnsrl.wi v12, v8, 0",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vnsrl.wi v16, v12, 0",
            "add {p}, {dst}, {o}",
            "vse8.v v16, ({p})",
            "add {o}, {o}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {frm}",
            ".option pop",
            frm = out(reg) _,
            vl = out(reg) _,
            t = out(reg) _,
            p = out(reg) _,
            o = out(reg) _,
            n = inout(reg) n => _,
            r0 = in(reg) r[0],
            r1 = in(reg) r[1],
            r2 = in(reg) r[2],
            r3 = in(reg) r[3],
            r4 = in(reg) r[4],
            r5 = in(reg) r[5],
            r6 = in(reg) r[6],
            dst = in(reg) dst.as_mut_ptr(),
            k3 = in(freg) k[3],
            k4 = in(freg) k[4],
            k5 = in(freg) k[5],
            k6 = in(freg) k[6],
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
            out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            options(nostack),
        );
    }
    n
}

/// The vertical resize pass: `column[x] = c0 a[x] + c1 b[x]` for every
/// column; returns the columns written (0 without V).
pub(crate) fn resize_column(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    let n = column.len();
    if n == 0 || a.len() < n || b.len() < n || !available() {
        return 0;
    }
    // SAFETY: V is present; `a` and `b` hold `n` bytes, `column` `n` words.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e8, m1, ta, ma",
            "vle8.v v1, ({a})",
            "vle8.v v2, ({b})",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vzext.vf2 v4, v1",
            "vzext.vf2 v6, v2",
            "vmul.vx v4, v4, {c0}",
            "vmacc.vx v4, {c1}, v6",
            "vse16.v v4, ({c})",
            "add {a}, {a}, {vl}",
            "add {b}, {b}, {vl}",
            "slli {t}, {vl}, 1",
            "add {c}, {c}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) a.as_ptr() => _,
            b = inout(reg) b.as_ptr() => _,
            c = inout(reg) column.as_mut_ptr() => _,
            c0 = in(reg) usize::from(c0),
            c1 = in(reg) usize::from(c1),
            out("v1") _, out("v2") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            options(nostack),
        );
    }
    n
}

/// The horizontal resize pass: `out[x] = min((w0 c[o] + w1 c[o + 1] +
/// 2^15) >> 16, 255)` with `o = offsets[x]` (clamped so every gather stays
/// in `column`); returns the outputs written (0 without V).
pub(crate) fn resize_row(
    column: &[u16],
    offsets: &[u32],
    weights: &[[u16; 2]],
    out: &mut [u8],
) -> usize {
    let n = out.len().min(offsets.len()).min(weights.len());
    if n == 0 || column.len() < 2 || column.len() > u32::MAX as usize / 2 || !available() {
        return 0;
    }
    // SAFETY: V is present; every gather reads `column[o]` and `column[o +
    // 1]` with `o <= column.len() - 2` (clamped); `offsets`, `weights` and
    // `out` hold `n` entries.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e32, m4, ta, ma",
            "vle32.v v8, ({off})",
            "vminu.vx v8, v8, {last}",
            "vsll.vi v8, v8, 1",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vluxei32.v v2, ({col}), v8",
            "vluxei32.v v4, ({col1}), v8",
            "vlseg2e16.v v12, ({w})",
            "vwmulu.vv v16, v2, v12",
            "vwmaccu.vv v16, v4, v14",
            "vsetvli zero, {vl}, e32, m4, ta, ma",
            "li {t}, 32768",
            "vadd.vx v16, v16, {t}",
            "vsrl.vi v16, v16, 16",
            "li {t}, 255",
            "vminu.vx v16, v16, {t}",
            "vsetvli zero, {vl}, e16, m2, ta, ma",
            "vnsrl.wi v20, v16, 0",
            "vsetvli zero, {vl}, e8, m1, ta, ma",
            "vnsrl.wi v24, v20, 0",
            "vse8.v v24, ({o})",
            "slli {t}, {vl}, 2",
            "add {off}, {off}, {t}",
            "add {w}, {w}, {t}",
            "add {o}, {o}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            off = inout(reg) offsets.as_ptr() => _,
            w = inout(reg) weights.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _,
            col = in(reg) column.as_ptr(),
            col1 = in(reg) column.as_ptr().add(1),
            last = in(reg) column.len() - 2,
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v8") _, out("v9") _,
            out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _,
            out("v24") _,
            options(nostack),
        );
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::{Pyramid, blur_column_scalar, blur_row_scalar};
    use crate::route::Route;
    use alloc::vec;
    use alloc::vec::Vec;
    use eidos_frame::BorrowedLuma;

    fn bytes(n: usize, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// Multiples of a quarter in `[-40, 330)`: ties to round, and values
    /// past both ends of `u8` to saturate.
    fn floats(n: usize, seed: u64) -> Vec<f32> {
        bytes(n * 2, seed)
            .chunks_exact(2)
            .map(|p| f32::from(u16::from_le_bytes([p[0], p[1]]) % 1480) * 0.25 - 40.0)
            .collect()
    }

    const WIDTHS: [usize; 12] = [1, 7, 9, 15, 16, 17, 31, 33, 64, 65, 70, 130];

    /// The RVV Gaussian row taps equal the scalar row at every width (all
    /// of it with V, none without).
    #[test]
    fn rvv_feature_pyramid_matches_scalar_blur_row() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Rvv,
            || {
                for n in WIDTHS {
                    for seed in 1..4u64 {
                        let src = bytes(n + 6, seed * 7 + n as u64);
                        let mut want = vec![0f32; n];
                        blur_row_scalar(&src, &mut want, 0);
                        let mut got = vec![-1f32; n];
                        let done = blur_row(&src, &mut got);
                        assert_eq!(done, if available() { n } else { 0 }, "n {n}");
                        blur_row_scalar(&src, &mut got, done);
                        assert_eq!(
                            got.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                            want.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                            "n {n} seed {seed}"
                        );
                    }
                }
            },
        );
    }

    /// The RVV Gaussian column taps, rounding and saturation equal the
    /// scalar pass at every width, on ties and past both ends of `u8`.
    #[test]
    fn rvv_feature_pyramid_matches_scalar_blur_column() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Rvv,
            || {
                for n in WIDTHS {
                    for seed in 1..4u64 {
                        let data: Vec<Vec<f32>> = (0..7)
                            .map(|i| floats(n, seed * 11 + i as u64 + n as u64))
                            .collect();
                        let rows: [&[f32]; 7] = core::array::from_fn(|i| &data[i][..]);
                        let mut want = vec![0u8; n];
                        blur_column_scalar(&rows, &mut want, 0);
                        let mut got = vec![0u8; n];
                        let done = blur_column(&rows, &mut got);
                        assert_eq!(done, if available() { n } else { 0 }, "n {n}");
                        blur_column_scalar(&rows, &mut got, done);
                        assert_eq!(got, want, "n {n} seed {seed}");
                    }
                }
            },
        );
    }

    /// The RVV resize passes against their formulas, on every width, with
    /// the extreme weights and the last offset whose pair is in the column.
    #[test]
    fn rvv_feature_pyramid_matches_scalar_resize_passes() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Rvv,
            || {
                for n in WIDTHS {
                    let (a, b) = (bytes(n, 3 + n as u64), bytes(n, 5 + n as u64));
                    for (c0, c1) in [(256u16, 0u16), (0, 256), (128, 128), (77, 179)] {
                        let mut got = vec![0u16; n];
                        let done = resize_column(&a, &b, c0, c1, &mut got);
                        assert_eq!(done, if available() { n } else { 0 });
                        for x in 0..done {
                            let want = c0
                                .wrapping_mul(u16::from(a[x]))
                                .wrapping_add(c1.wrapping_mul(u16::from(b[x])));
                            assert_eq!(got[x], want, "n {n} c {c0} {c1} x {x}");
                        }
                    }
                    let len = n + 2;
                    let column: Vec<u16> = bytes(len * 2, 9 + n as u64)
                        .chunks_exact(2)
                        .map(|p| u16::from(p[0]) * 256 + u16::from(p[1]) % 2)
                        .map(|v| v.min(255 * 256))
                        .collect();
                    let offsets: Vec<u32> = (0..n).map(|x| ((x * 7) % (len - 1)) as u32).collect();
                    let weights: Vec<[u16; 2]> = (0..n)
                        .map(|x| {
                            let w0 = [0u16, 256, 128, 1, 255][x % 5];
                            [w0, 256 - w0]
                        })
                        .collect();
                    let mut got = vec![0u8; n];
                    let done = resize_row(&column, &offsets, &weights, &mut got);
                    assert_eq!(done, if available() { n } else { 0 });
                    for x in 0..done {
                        let (i, [w0, w1]) = (offsets[x] as usize, weights[x]);
                        let value = u32::from(w0) * u32::from(column[i])
                            + u32::from(w1) * u32::from(column[i + 1]);
                        assert_eq!(
                            u32::from(got[x]),
                            ((value + 32_768) >> 16).min(255),
                            "n {n} x {x}"
                        );
                    }
                }
            },
        );
    }

    /// `Pyramid::build` on the RVV route: every level's pixels equal the
    /// scalar build's, at odd widths.
    #[test]
    fn rvv_feature_pyramid_matches_scalar_resize_levels() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Rvv,
            || {
                for (w, h) in [
                    (7usize, 9usize),
                    (9, 11),
                    (17, 13),
                    (31, 12),
                    (33, 20),
                    (65, 17),
                    (97, 23),
                ] {
                    let pixels = bytes(w * h, (w * 31 + h) as u64);
                    let image = BorrowedLuma::tight_grey(&pixels, w, h).expect("image");
                    for scale in [1.2f32, 1.5, 2.0] {
                        let mut want = Pyramid::default();
                        want.build(&image, 4, scale, 5, Route::Scalar);
                        want.smooth(Route::Scalar);
                        let mut got = Pyramid::default();
                        got.build(&image, 4, scale, 5, Route::Rvv);
                        got.smooth(Route::Rvv);
                        for level in 0..4 {
                            let info = want.levels[level];
                            if info.width == 0 || info.height == 0 {
                                continue;
                            }
                            for (a, b) in [
                                (got.padded(level), want.padded(level)),
                                (got.smoothed_padded(level), want.smoothed_padded(level)),
                            ] {
                                for y in -5..info.height as isize + 5 {
                                    for x in -5..info.width as isize + 5 {
                                        assert_eq!(
                                            a.at(x, y),
                                            b.at(x, y),
                                            "{w}x{h} scale {scale} level {level} ({x}, {y})"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            },
        );
    }
}
