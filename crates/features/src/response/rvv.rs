#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The corner-response row kernels in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`): the derivative products in `f32` and the column
//! sums in `f64`, with the scalar code's operations in its order (separate
//! multiplies and adds, `f64` to `f32` and the square root correctly
//! rounded), so every value is the scalar value. Nothing depends on VLEN.

use core::arch::asm;

use super::CornerMeasure;
use eidos_frame::rvv::available;

/// Derivative products of the interior columns `1..width - 1`; returns the
/// first column it left (1 without V).
pub(crate) fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    if width < 3
        || rows[0].len() < width
        || rows[2].len() < width
        || [&*cxx, &*cxy, &*cyy].iter().any(|o| o.len() < width)
        || !available()
    {
        return 1;
    }
    let n = width - 2;
    let (s1, s2) = (scale, scale * 2.0);
    // SAFETY: V is present; the taps `x - 1 ..= x + 1` of columns `1..width
    // - 1` are inside the rows, and the outputs hold `width` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e8, m1, ta, ma",
            // Taps left, centre, right of above (v1-v3), centre (v4, v5),
            // below (v6-v8); the centre row's middle tap is unused.
            "vle8.v v1, ({a})",
            "addi {t}, {a}, 1",
            "vle8.v v2, ({t})",
            "addi {t}, {a}, 2",
            "vle8.v v3, ({t})",
            "vle8.v v4, ({c})",
            "addi {t}, {c}, 2",
            "vle8.v v5, ({t})",
            "vle8.v v6, ({b})",
            "addi {t}, {b}, 1",
            "vle8.v v7, ({t})",
            "addi {t}, {b}, 2",
            "vle8.v v8, ({t})",
            "vsetvli zero, {vl}, e32, m4, ta, ma",
            // dx = ((ra - la) + (rb - lb)) s1 + (rc - lc) s2.
            "vzext.vf4 v12, v3",
            "vzext.vf4 v16, v1",
            "vsub.vv v12, v12, v16",
            "vzext.vf4 v16, v8",
            "vzext.vf4 v20, v6",
            "vsub.vv v16, v16, v20",
            "vadd.vv v12, v12, v16",
            "vfcvt.f.x.v v12, v12",
            "vfmul.vf v12, v12, {s1}",
            "vzext.vf4 v16, v5",
            "vzext.vf4 v20, v4",
            "vsub.vv v16, v16, v20",
            "vfcvt.f.x.v v16, v16",
            "vfmul.vf v16, v16, {s2}",
            "vfadd.vv v12, v12, v16",
            // dy = ((lb s1 + mb s2) + rb s1) - ((la s1 + ma s2) + ra s1).
            "vzext.vf4 v16, v6",
            "vfcvt.f.xu.v v16, v16",
            "vfmul.vf v16, v16, {s1}",
            "vzext.vf4 v20, v7",
            "vfcvt.f.xu.v v20, v20",
            "vfmul.vf v20, v20, {s2}",
            "vfadd.vv v16, v16, v20",
            "vzext.vf4 v20, v8",
            "vfcvt.f.xu.v v20, v20",
            "vfmul.vf v20, v20, {s1}",
            "vfadd.vv v16, v16, v20",
            "vzext.vf4 v20, v1",
            "vfcvt.f.xu.v v20, v20",
            "vfmul.vf v20, v20, {s1}",
            "vzext.vf4 v24, v2",
            "vfcvt.f.xu.v v24, v24",
            "vfmul.vf v24, v24, {s2}",
            "vfadd.vv v20, v20, v24",
            "vzext.vf4 v24, v3",
            "vfcvt.f.xu.v v24, v24",
            "vfmul.vf v24, v24, {s1}",
            "vfadd.vv v20, v20, v24",
            "vfsub.vv v16, v16, v20",
            // The products.
            "vfmul.vv v20, v12, v12",
            "vse32.v v20, ({xx})",
            "vfmul.vv v20, v12, v16",
            "vse32.v v20, ({xy})",
            "vfmul.vv v20, v16, v16",
            "vse32.v v20, ({yy})",
            "add {a}, {a}, {vl}",
            "add {c}, {c}, {vl}",
            "add {b}, {b}, {vl}",
            "slli {t}, {vl}, 2",
            "add {xx}, {xx}, {t}",
            "add {xy}, {xy}, {t}",
            "add {yy}, {yy}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) rows[0].as_ptr() => _,
            c = inout(reg) rows[1].as_ptr() => _,
            b = inout(reg) rows[2].as_ptr() => _,
            xx = inout(reg) cxx.as_mut_ptr().add(1) => _,
            xy = inout(reg) cxy.as_mut_ptr().add(1) => _,
            yy = inout(reg) cyy.as_mut_ptr().add(1) => _,
            s1 = in(freg) s1,
            s2 = in(freg) s2,
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _,
            out("v7") _, out("v8") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _,
            out("v22") _, out("v23") _, out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            options(nostack),
        );
    }
    width - 1
}

/// Column sums and responses for every column: the sums gain `added`, give
/// the response, then lose `removed`; returns the columns done (0 without
/// V).
pub(crate) fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let n = dst.len();
    if n == 0
        || sums.iter().any(|s| s.len() < n)
        || added.iter().chain(&removed).any(|s| s.len() < n)
        || !available()
    {
        return 0;
    }
    let [sxx, sxy, syy] = sums;
    // The measure: 0 for the smaller eigenvalue, 1 for Harris with `k`.
    let (harris, k) = match measure {
        CornerMeasure::MinEigenValue => (0usize, 0.0f32),
        CornerMeasure::Harris { k } => (1, k),
    };
    // SAFETY: V is present; every slice holds `n` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "fsrmi {frm}, 0",
            "1:",
            "vsetvli {vl}, {n}, e64, m4, ta, ma",
            "vle64.v v8, ({sa})",
            "vle64.v v4, ({a0})",
            "vfadd.vv v8, v8, v4",
            "vle64.v v12, ({sb})",
            "vle64.v v4, ({a1})",
            "vfadd.vv v12, v12, v4",
            "vle64.v v16, ({sc})",
            "vle64.v v4, ({a2})",
            "vfadd.vv v16, v16, v4",
            // a, b, c as f32 (v20, v22, v24, e32 m2).
            "vsetvli zero, {vl}, e32, m2, ta, ma",
            "vfncvt.f.f.w v20, v8",
            "vfncvt.f.f.w v22, v12",
            "vfncvt.f.f.w v24, v16",
            "bnez {harris}, 2f",
            // (a/2 + c/2) - sqrt((a/2 - c/2)^2 + b^2).
            "vfmul.vf v20, v20, {half}",
            "vfmul.vf v24, v24, {half}",
            "vfsub.vv v26, v20, v24",
            "vfmul.vv v26, v26, v26",
            "vfmul.vv v28, v22, v22",
            "vfadd.vv v26, v26, v28",
            "vfsqrt.v v26, v26",
            "vfadd.vv v28, v20, v24",
            "vfsub.vv v26, v28, v26",
            "j 3f",
            "2:",
            // (a c - b b) - k (a + c) (a + c).
            "vfadd.vv v28, v20, v24",
            "vfmul.vv v26, v20, v24",
            "vfmul.vv v30, v22, v22",
            "vfsub.vv v26, v26, v30",
            "vfmul.vf v30, v28, {k}",
            "vfmul.vv v30, v30, v28",
            "vfsub.vv v26, v26, v30",
            "3:",
            "vse32.v v26, ({d})",
            // The sums lose `removed`.
            "vsetvli zero, {vl}, e64, m4, ta, ma",
            "vle64.v v4, ({r0})",
            "vfsub.vv v8, v8, v4",
            "vse64.v v8, ({sa})",
            "vle64.v v4, ({r1})",
            "vfsub.vv v12, v12, v4",
            "vse64.v v12, ({sb})",
            "vle64.v v4, ({r2})",
            "vfsub.vv v16, v16, v4",
            "vse64.v v16, ({sc})",
            "slli {t}, {vl}, 3",
            "add {sa}, {sa}, {t}",
            "add {sb}, {sb}, {t}",
            "add {sc}, {sc}, {t}",
            "add {a0}, {a0}, {t}",
            "add {a1}, {a1}, {t}",
            "add {a2}, {a2}, {t}",
            "add {r0}, {r0}, {t}",
            "add {r1}, {r1}, {t}",
            "add {r2}, {r2}, {t}",
            "slli {t}, {vl}, 2",
            "add {d}, {d}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {frm}",
            ".option pop",
            frm = out(reg) _,
            vl = out(reg) _,
            t = out(reg) _,
            n = inout(reg) n => _,
            sa = inout(reg) sxx.as_mut_ptr() => _,
            sb = inout(reg) sxy.as_mut_ptr() => _,
            sc = inout(reg) syy.as_mut_ptr() => _,
            a0 = inout(reg) added[0].as_ptr() => _,
            a1 = inout(reg) added[1].as_ptr() => _,
            a2 = inout(reg) added[2].as_ptr() => _,
            r0 = inout(reg) removed[0].as_ptr() => _,
            r1 = inout(reg) removed[1].as_ptr() => _,
            r2 = inout(reg) removed[2].as_ptr() => _,
            d = inout(reg) dst.as_mut_ptr() => _,
            harris = in(reg) harris,
            half = in(freg) 0.5f32,
            k = in(freg) k,
            out("v4") _, out("v5") _, out("v6") _, out("v7") _, out("v8") _, out("v9") _,
            out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _,
            out("v22") _, out("v23") _, out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            out("v28") _, out("v29") _, out("v30") _, out("v31") _,
            options(nostack),
        );
    }
    n
}

/// The running row sums' differences, `entering[i] - leaving[i]` widened to
/// `f64` (both exactly) into `out`; returns the values written (0 without
/// V).
pub(crate) fn widen_differences(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || leaving.len() < n || entering.len() < n || !available() {
        return 0;
    }
    // SAFETY: V is present; `leaving` and `entering` hold `n` values, `out`
    // `n`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "1:",
            "vsetvli {vl}, {n}, e32, m1, ta, ma",
            "vle32.v v1, ({l})",
            "vle32.v v2, ({r})",
            "vfwcvt.f.f.v v4, v2",
            "vfwcvt.f.f.v v6, v1",
            "vsetvli zero, {vl}, e64, m2, ta, ma",
            "vfsub.vv v4, v4, v6",
            "vse64.v v4, ({o})",
            "slli {t}, {vl}, 2",
            "add {l}, {l}, {t}",
            "add {r}, {r}, {t}",
            "slli {t}, {vl}, 3",
            "add {o}, {o}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {rm}",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            rm = out(reg) _,
            n = inout(reg) n => _,
            l = inout(reg) leaving.as_ptr() => _,
            r = inout(reg) entering.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _,
            out("v1") _, out("v2") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            options(nostack),
        );
    }
    n
}

/// One row of the reach scan: the vertical 3-sums of the three product
/// planes `cov` (rows `width` apart) at row `y`, columns `x0 - 1 ..= x0 +
/// n`, into `column`, then the bound of each of the `n` pixels (the scalar
/// code's test, `f32` in its order) into `marks[..n]` (1 passes, 0 fails).
/// `Err(())` without V (the scalar code runs). RVV keeps subnormals and
/// rounds to nearest (set here), so every lane is the scalar value.
#[allow(clippy::too_many_arguments, dead_code)]
pub(crate) fn reach_row(
    cov: [&[f32]; 3],
    width: usize,
    x0: usize,
    y: usize,
    n: usize,
    level: f32,
    trace: f32,
    column: [&mut [f32]; 3],
    marks: &mut [f32],
) -> Result<(), ()> {
    let rows = core::array::from_fn(|c| {
        let at = |r: usize| &cov[c][r * width + x0 - 1..][..n + 2];
        [at(y - 1), at(y), at(y + 1)]
    });
    reach_row_slices(rows, n, level, trace, column, marks)
}

/// [`reach_row`] over three already-sliced rows `[above, centre, below]` per
/// channel, each holding `n + 2` elements starting at column `x0 - 1`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn reach_row_slices(
    rows: [[&[f32]; 3]; 3],
    n: usize,
    level: f32,
    trace: f32,
    column: [&mut [f32]; 3],
    marks: &mut [f32],
) -> Result<(), ()> {
    if n == 0 || marks.len() < n || !available() {
        return Err(());
    }
    let mut sums: [*mut f32; 3] = [core::ptr::null_mut(); 3];
    for (c, out) in column.into_iter().enumerate() {
        let out = &mut out[..n + 2];
        let [a, m, b] = rows[c];
        let (a, m, b) = (&a[..n + 2], &m[..n + 2], &b[..n + 2]);
        // SAFETY: V is present; `a`, `m`, `b` and `out` hold `n + 2` values.
        unsafe {
            asm!(
                ".option push",
                ".option arch, +v",
                "frrm {rm}",
                "fsrmi 0",
                "1:",
                "vsetvli {vl}, {k}, e32, m2, ta, ma",
                "vle32.v v2, ({a})",
                "vle32.v v4, ({m})",
                "vfadd.vv v2, v2, v4",
                "vle32.v v4, ({b})",
                "vfadd.vv v2, v2, v4",
                "vse32.v v2, ({o})",
                "slli {t}, {vl}, 2",
                "add {a}, {a}, {t}",
                "add {m}, {m}, {t}",
                "add {b}, {b}, {t}",
                "add {o}, {o}, {t}",
                "sub {k}, {k}, {vl}",
                "bnez {k}, 1b",
                "fsrm {rm}",
                ".option pop",
                vl = out(reg) _,
                t = out(reg) _,
                rm = out(reg) _,
                k = inout(reg) n + 2 => _,
                a = inout(reg) a.as_ptr() => _,
                m = inout(reg) m.as_ptr() => _,
                b = inout(reg) b.as_ptr() => _,
                o = inout(reg) out.as_mut_ptr() => _,
                out("v2") _, out("v3") _, out("v4") _, out("v5") _,
                options(nostack),
            );
        }
        sums[c] = out.as_mut_ptr();
    }
    // SAFETY: V is present; each of `sums` points at `n + 2` values and
    // `marks` holds `n`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "1:",
            "vsetvli {vl}, {k}, e32, m2, ta, ma",
            // a, b, c: the 3-sums of the column sums along the row
            "vle32.v v2, ({xx})",
            "addi {t}, {xx}, 4",
            "vle32.v v4, ({t})",
            "vfadd.vv v2, v2, v4",
            "addi {t}, {xx}, 8",
            "vle32.v v4, ({t})",
            "vfadd.vv v2, v2, v4",
            "vle32.v v6, ({xy})",
            "addi {t}, {xy}, 4",
            "vle32.v v4, ({t})",
            "vfadd.vv v6, v6, v4",
            "addi {t}, {xy}, 8",
            "vle32.v v4, ({t})",
            "vfadd.vv v6, v6, v4",
            "vle32.v v8, ({yy})",
            "addi {t}, {yy}, 4",
            "vle32.v v4, ({t})",
            "vfadd.vv v8, v8, v4",
            "addi {t}, {yy}, 8",
            "vle32.v v4, ({t})",
            "vfadd.vv v8, v8, v4",
            // t = level - (a + c) trace; p = a - t; q = c - t
            "vfadd.vv v10, v2, v8",
            "vfmul.vf v10, v10, {trace}",
            "vfrsub.vf v10, v10, {level}",
            "vfsub.vv v12, v2, v10",
            "vfsub.vv v14, v8, v10",
            // p > 0, q > 0, (p q) (1 + trace) >= b b
            "vmfgt.vf v1, v12, {zero}",
            "vmfgt.vf v16, v14, {zero}",
            "vmand.mm v1, v1, v16",
            "vfmul.vv v12, v12, v14",
            "vfmul.vf v12, v12, {grow}",
            "vfmul.vv v6, v6, v6",
            "vmfge.vv v16, v12, v6",
            "vmand.mm v0, v1, v16",
            // 1.0 where the pixel passes, 0.0 where it fails
            "vmv.v.i v18, 0",
            "vfmerge.vfm v18, v18, {one}, v0",
            "vse32.v v18, ({o})",
            "slli {t}, {vl}, 2",
            "add {xx}, {xx}, {t}",
            "add {xy}, {xy}, {t}",
            "add {yy}, {yy}, {t}",
            "add {o}, {o}, {t}",
            "sub {k}, {k}, {vl}",
            "bnez {k}, 1b",
            "fsrm {rm}",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            rm = out(reg) _,
            k = inout(reg) n => _,
            o = inout(reg) marks.as_mut_ptr() => _,
            xx = inout(reg) sums[0] => _,
            xy = inout(reg) sums[1] => _,
            yy = inout(reg) sums[2] => _,
            level = in(freg) level,
            trace = in(freg) trace,
            grow = in(freg) 1.0f32 + trace,
            zero = in(freg) 0.0f32,
            one = in(freg) 1.0f32,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _,
            out("v6") _, out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _,
            out("v18") _, out("v19") _,
            options(nostack),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{column_response_scalar, cov_row_scalar};
    use alloc::vec;
    use alloc::vec::Vec;

    /// Three random rows of `width` pixels (`seed` picks the bytes).
    fn rows(width: usize, seed: u64) -> [Vec<u8>; 3] {
        let mut state = seed | 1;
        core::array::from_fn(|_| {
            (0..width)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                })
                .collect()
        })
    }

    /// Doubles with fractions, so the narrowing to `f32` rounds.
    fn doubles(n: usize, seed: u64) -> Vec<f64> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state % 4_000_000) as f64 / 7.0
            })
            .collect()
    }

    fn bits(values: &[f32]) -> Vec<u32> {
        values.iter().map(|v| v.to_bits()).collect()
    }

    /// The RVV derivative products equal the scalar row bit for bit at
    /// every width (the interior with V, nothing without).
    #[test]
    fn rvv_good_features_matches_scalar_cov_row() {
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::Rvv,
            || {
                for width in [3usize, 4, 9, 13, 17, 18, 33, 35, 41, 66, 67, 131] {
                    for (seed, scale) in [
                        (1u64, 1.0f32 / 12.0),
                        (2, 0.25),
                        (3, 1.0 / 3.0),
                        (4, 1.0 / 255.0),
                    ] {
                        let data = rows(width, seed * 101 + width as u64);
                        let refs = [&data[0][..], &data[1][..], &data[2][..]];
                        let mut want: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                        cov_row_scalar(refs, scale, 0..width, want.each_mut().map(|v| &mut v[..]));
                        let mut got: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                        cov_row_scalar(refs, scale, 0..1, got.each_mut().map(|v| &mut v[..]));
                        let done = cov_row(refs, scale, got.each_mut().map(|v| &mut v[..]));
                        assert_eq!(
                            done,
                            if available() { width - 1 } else { 1 },
                            "width {width}"
                        );
                        cov_row_scalar(
                            refs,
                            scale,
                            done..width,
                            got.each_mut().map(|v| &mut v[..]),
                        );
                        for (g, w) in got.iter().zip(&want) {
                            assert_eq!(bits(g), bits(w), "width {width} seed {seed}");
                        }
                    }
                }
            },
        );
    }

    /// The RVV column sums and responses (both measures) equal the scalar
    /// ones bit for bit, sums included.
    #[test]
    fn rvv_good_features_matches_scalar_column_response() {
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::Rvv,
            || {
                for n in [1usize, 4, 7, 8, 9, 12, 16, 17, 33, 41, 65] {
                    for measure in [
                        CornerMeasure::MinEigenValue,
                        CornerMeasure::Harris { k: 0.04 },
                        CornerMeasure::Harris { k: 0.061 },
                    ] {
                        for seed in 1..4u64 {
                            let base: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, seed + i as u64));
                            let add: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, 10 + seed + i as u64));
                            let rem: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, 20 + seed + i as u64));
                            let (a, r) = (
                                add.each_ref().map(|v| &v[..]),
                                rem.each_ref().map(|v| &v[..]),
                            );
                            let mut want_sums = base.clone();
                            let mut want = vec![0f32; n];
                            let sums = want_sums.each_mut().map(|v| &mut v[..]);
                            column_response_scalar(sums, a, r, measure, &mut want, 0);
                            let mut got_sums = base.clone();
                            let mut got = vec![0f32; n];
                            let done = column_response(
                                got_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut got,
                            );
                            assert_eq!(done, if available() { n } else { 0 }, "n {n}");
                            let sums = got_sums.each_mut().map(|v| &mut v[..]);
                            column_response_scalar(sums, a, r, measure, &mut got, done);
                            assert_eq!(bits(&got), bits(&want), "n {n} seed {seed} {measure:?}");
                            assert_eq!(got_sums, want_sums, "sums n {n} seed {seed}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_row_sum_differences_match_scalar() {
        crate::accel::conform(
            "eidos.features.response_box_sums",
            daedalus_accel::Backend::Rvv,
            || {
                let mut state = 7u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    // Products of scaled derivatives, both signs, some tiny.
                    let v = (state % 2_000_001) as f32 / 1_000_000.0 - 1.0;
                    if state.is_multiple_of(7) { v * 1e-6 } else { v }
                };
                for n in [1usize, 2, 3, 7, 8, 15, 16, 17, 63, 64, 65, 640, 1279] {
                    let leaving: Vec<f32> = (0..n).map(|_| next()).collect();
                    let entering: Vec<f32> = (0..n).map(|_| next()).collect();
                    let want: Vec<u64> = leaving
                        .iter()
                        .zip(&entering)
                        .map(|(&l, &r)| (f64::from(r) - f64::from(l)).to_bits())
                        .collect();
                    let mut got = vec![0f64; n];
                    let done = widen_differences(&leaving, &entering, &mut got);
                    assert_eq!(done, if available() { n } else { 0 }, "n {n}");
                    for i in done..n {
                        got[i] = f64::from(entering[i]) - f64::from(leaving[i]);
                    }
                    let got: Vec<u64> = got.iter().map(|v| v.to_bits()).collect();
                    assert_eq!(got, want, "n {n}");
                }
            },
        );
    }

    /// The RVV reach rows give the scalar marks and column sums bit for bit
    /// at every row width to 72 and longer ones (several vector lengths a
    /// row at each VLEN), levels around the responses so pixels pass and
    /// fail, subnormal and signed-zero products included; and the region
    /// search finds the same peaks with its values on the RVV route.
    #[test]
    fn rvv_reach_matches_scalar() {
        use crate::response::{ReachScratch, min_eigen_peaks};
        use crate::route::Route;
        use eidos_frame::BorrowedLuma;
        crate::accel::conform(
            "eidos.features.response_reach_scan",
            daedalus_accel::Backend::Rvv,
            || {
                let mut state = 0x2545_f491_4f6c_dd1du64;
                let mut next = move || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                let trace = 1.0f32 / 65536.0;
                let (mut passed, mut failed) = (0usize, 0usize);
                for n in (1..=72).chain([95, 129, 300]) {
                    for round in 0..12 {
                        let width = n + 2 + (next() % 5) as usize;
                        let x0 = 1 + (next() % (width - n - 1) as u64) as usize;
                        let cov: [Vec<f32>; 3] = core::array::from_fn(|_| {
                            (0..3 * width)
                                .map(|_| {
                                    let r = next();
                                    let m = 1.0 + (r >> 40) as f32 / (1u64 << 24) as f32;
                                    let v = match r % 11 {
                                        0 => 0.0,
                                        1 => -0.0,
                                        2 => f32::from_bits((r >> 9) as u32 & 0x007f_ffff),
                                        3 => m * 2f32.powi(-(64 + (r >> 20) as i32 % 40)),
                                        _ => m * 2f32.powi(-(3 + (r >> 20) as i32 % 20)),
                                    };
                                    if r & 0x100 != 0 { -v } else { v }
                                })
                                .collect()
                        });
                        let level = match round % 3 {
                            0 => -1.0e9,
                            1 => 1.0e-40,
                            _ => f32::from_bits((next() >> 40) as u32 % 0x3d00_0000),
                        };
                        let rows = [&cov[0][..], &cov[1][..], &cov[2][..]];
                        let mut column: [Vec<f32>; 3] =
                            core::array::from_fn(|_| vec![f32::NAN; width]);
                        let mut marks = vec![f32::NAN; n];
                        let [c0, c1, c2] = &mut column;
                        let got = reach_row(
                            rows,
                            width,
                            x0,
                            1,
                            n,
                            level,
                            trace,
                            [c0, c1, c2],
                            &mut marks,
                        );
                        if !available() {
                            assert_eq!(got, Err(()));
                            continue;
                        }
                        assert_eq!(got, Ok(()), "n {n} round {round}");
                        let want_column: [Vec<f32>; 3] = core::array::from_fn(|c| {
                            let at = |r: usize| &cov[c][r * width + x0 - 1..][..n + 2];
                            let (a, m, b) = (at(0), at(1), at(2));
                            (0..n + 2).map(|i| (a[i] + m[i]) + b[i]).collect()
                        });
                        let v = &want_column;
                        let want: Vec<f32> = (0..n)
                            .map(|i| {
                                let a = (v[0][i] + v[0][i + 1]) + v[0][i + 2];
                                let b = (v[1][i] + v[1][i + 1]) + v[1][i + 2];
                                let c = (v[2][i] + v[2][i + 1]) + v[2][i + 2];
                                let t = level - (a + c) * trace;
                                let (p, q) = (a - t, c - t);
                                let pass = (p > 0.0) & (q > 0.0) & (p * q * (1.0 + trace) >= b * b);
                                f32::from(u8::from(pass))
                            })
                            .collect();
                        let bits = |s: &[f32]| s.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&marks), bits(&want), "n {n} round {round}");
                        for c in 0..3 {
                            assert_eq!(
                                bits(&column[c][..n + 2]),
                                bits(&want_column[c]),
                                "n {n} round {round} column {c}"
                            );
                        }
                        passed += want.iter().filter(|&&m| m != 0.0).count();
                        failed += want.iter().filter(|&&m| m == 0.0).count();
                    }
                }
                if available() {
                    assert!(
                        passed > 500 && failed > 500,
                        "{passed} passing, {failed} failing"
                    );
                }

                // The region search on the RVV route: the same peaks and values.
                let mut peaks = 0;
                for (w, h) in [(9usize, 7usize), (24, 17), (41, 33), (70, 21)] {
                    for seed in 0..12u64 {
                        let data = rows(w * h, seed * 31 + w as u64);
                        let mut img = data[0].clone();
                        // Flat patches too, where the bound fails.
                        if seed.is_multiple_of(3) {
                            for (i, p) in img.iter_mut().enumerate() {
                                if (i % w) < w / 2 {
                                    *p = 100;
                                }
                            }
                        }
                        let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
                        let window = (1 + seed as usize % 3, 1, w - 1 - seed as usize % 2, h - 1);
                        for threshold in [0.0f32, 1e-4, 1e-3, 0.01, 0.05] {
                            let run = |route| {
                                let mut scratch = ReachScratch::default();
                                let mut out = Vec::new();
                                min_eigen_peaks(
                                    &image,
                                    window,
                                    threshold,
                                    &mut scratch,
                                    route,
                                    |x, y, r| out.push((x, y, r.to_bits())),
                                );
                                out
                            };
                            let want = run(Route::Scalar);
                            assert_eq!(
                                run(Route::Rvv),
                                want,
                                "{w}x{h} seed {seed} threshold {threshold}"
                            );
                            peaks += want.len();
                        }
                    }
                }
                assert!(peaks > 20, "{peaks} peaks");
            },
        );
    }
}
