#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The guided template's sampling in RVV 1.0 (inline assembly in `.option
//! arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`; without
//! V the scalar code runs). Written, untested on board.
//!
//! Every lane takes the scalar code's `f32` operations in its order
//! (separate multiplies and adds, rounded to nearest even), so the results
//! are the scalar results bit for bit:
//!
//! - a template row: the warped reference positions, their bilinear taps
//!   (`vluxei32` byte gathers) and the interpolation, one lane per sample;
//! - a window: each row's bilinear samples, one lane per column, and the
//!   column sums down the rows;
//! - an alignment step's right-hand side: `gx e` and `gy e` summed down the
//!   rows, one lane per column (the scalar code's lane sums).
//!
//! The sums across lanes and across the whole window stay scalar, in the
//! scalar order.

use core::arch::asm;

use super::{REF_SIDE, SIDE, TSIDE};
pub(super) use eidos_frame::rvv::available;

/// One template row: for each of the `TSIDE` offsets `dx[i]`, the reference
/// position `(x + a dx) + b`, `(y + c dx) + d` (`b`, `d` the row's `dy`
/// terms) and its bilinear sample of `px` into `out`. `false` when a
/// position leaves the grid (the scalar `at` is `None`); `out` is then
/// partly written.
#[allow(clippy::too_many_arguments)]
pub(super) fn template_row(
    px: &[u8; REF_SIDE * REF_SIDE],
    dx: &[f32; TSIDE],
    x: f32,
    a: f32,
    b: f32,
    y: f32,
    c: f32,
    d: f32,
    out: &mut [f32; TSIDE],
) -> bool {
    let bad: usize;
    // SAFETY: V is present (checked by the caller); every lane's taps are
    // checked inside the grid (`0 <= x, y < REF_SIDE - 1`, so the index and
    // the index plus `REF_SIDE + 1` lie in `px`) before any gather.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "vsetvli zero, {n}, e32, m4, ta, ma",
            "vle32.v v4, ({dx})",
            // x = (x0 + a dx) + b, y = (y0 + c dx) + d
            "vfmul.vf v8, v4, {a}",
            "vfadd.vf v8, v8, {x}",
            "vfadd.vf v8, v8, {b}",
            "vfmul.vf v12, v4, {c}",
            "vfadd.vf v12, v12, {y}",
            "vfadd.vf v12, v12, {d}",
            // inside: x >= 0, y >= 0, x < lim, y < lim (NaN fails)
            "vmfge.vf v1, v8, {zero}",
            "vmfge.vf v2, v12, {zero}",
            "vmand.mm v1, v1, v2",
            "vmflt.vf v2, v8, {lim}",
            "vmand.mm v1, v1, v2",
            "vmflt.vf v2, v12, {lim}",
            "vmand.mm v1, v1, v2",
            "vmnot.m v1, v1",
            "vfirst.m {t}, v1",
            "li {bad}, 1",
            "bgez {t}, 2f",
            // whole parts (truncation) and fractions
            "vfcvt.rtz.xu.f.v v16, v8",
            "vfcvt.rtz.xu.f.v v20, v12",
            "vfcvt.f.xu.v v24, v16",
            "vfsub.vv v8, v8, v24",
            "vfcvt.f.xu.v v24, v20",
            "vfsub.vv v12, v12, v24",
            "vmul.vx v20, v20, {side}",
            "vadd.vv v20, v20, v16",
            // the four taps
            "vsetvli zero, {n}, e8, m1, ta, ma",
            "vluxei32.v v1, ({p}), v20",
            "addi {t}, {p}, 1",
            "vluxei32.v v2, ({t}), v20",
            "add {t}, {p}, {side}",
            "vluxei32.v v3, ({t}), v20",
            "addi {t}, {t}, 1",
            "vluxei32.v v5, ({t}), v20",
            "vsetvli zero, {n}, e32, m4, ta, ma",
            // (a + (b - a) fx) (1 - fy)
            "vzext.vf4 v16, v1",
            "vfcvt.f.xu.v v16, v16",
            "vzext.vf4 v24, v2",
            "vfcvt.f.xu.v v24, v24",
            "vfsub.vv v24, v24, v16",
            "vfmul.vv v24, v24, v8",
            "vfadd.vv v16, v16, v24",
            "vfrsub.vf v24, v12, {one}",
            "vfmul.vv v16, v16, v24",
            // + (c + (d - c) fx) fy
            "vzext.vf4 v24, v3",
            "vfcvt.f.xu.v v24, v24",
            "vzext.vf4 v28, v5",
            "vfcvt.f.xu.v v28, v28",
            "vfsub.vv v28, v28, v24",
            "vfmul.vv v28, v28, v8",
            "vfadd.vv v24, v24, v28",
            "vfmul.vv v24, v24, v12",
            "vfadd.vv v16, v16, v24",
            "vse32.v v16, ({o})",
            "li {bad}, 0",
            "2:",
            "fsrm {rm}",
            ".option pop",
            t = out(reg) _,
            rm = out(reg) _,
            bad = out(reg) bad,
            n = in(reg) TSIDE,
            side = in(reg) REF_SIDE,
            dx = in(reg) dx.as_ptr(),
            p = in(reg) px.as_ptr(),
            o = in(reg) out.as_mut_ptr(),
            x = in(freg) x,
            a = in(freg) a,
            b = in(freg) b,
            y = in(freg) y,
            c = in(freg) c,
            d = in(freg) d,
            zero = in(freg) 0.0f32,
            one = in(freg) 1.0f32,
            lim = in(freg) (REF_SIDE - 1) as f32,
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _,
            out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _,
            out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _,
            out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _,
            out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _, out("v30") _,
            out("v31") _,
            options(nostack),
        );
    }
    bad == 0
}

/// The window rows: row `j`'s samples `((w00 r0[i] + w01 r0[i + 1]) + w10
/// r1[i]) + w11 r1[i + 1]` (`r0`, `r1` the source rows `j` and `j + 1` from
/// `top`) into `out`, and each column's sum down the rows into `sums`.
pub(super) fn window_rows(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    assert!(
        top + SIDE * stride + SIDE < data.len(),
        "window taps lie inside the image"
    );
    // SAFETY: V is present (checked by the caller); the taps (rows `top`
    // to `top + SIDE stride`, `SIDE + 1` columns each) lie in `data`
    // (asserted), `out` holds `SIDE` rows and `sums` `SIDE` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vmv.v.i v20, 0",
            "li {j}, 8",
            "1:",
            "vsetivli zero, 8, e8, mf2, ta, ma",
            "vle8.v v1, ({r})",
            "addi {t}, {r}, 1",
            "vle8.v v2, ({t})",
            "add {t}, {r}, {stride}",
            "vle8.v v3, ({t})",
            "addi {t}, {t}, 1",
            "vle8.v v4, ({t})",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vzext.vf4 v6, v1",
            "vfcvt.f.xu.v v6, v6",
            "vzext.vf4 v8, v2",
            "vfcvt.f.xu.v v8, v8",
            "vzext.vf4 v10, v3",
            "vfcvt.f.xu.v v10, v10",
            "vzext.vf4 v12, v4",
            "vfcvt.f.xu.v v12, v12",
            "vfmul.vf v14, v6, {w00}",
            "vfmul.vf v16, v8, {w01}",
            "vfadd.vv v14, v14, v16",
            "vfmul.vf v16, v10, {w10}",
            "vfadd.vv v14, v14, v16",
            "vfmul.vf v16, v12, {w11}",
            "vfadd.vv v14, v14, v16",
            "vse32.v v14, ({o})",
            "vfadd.vv v20, v20, v14",
            "add {r}, {r}, {stride}",
            "addi {o}, {o}, 32",
            "addi {j}, {j}, -1",
            "bnez {j}, 1b",
            "vse32.v v20, ({s})",
            "fsrm {rm}",
            ".option pop",
            t = out(reg) _,
            j = out(reg) _,
            rm = out(reg) _,
            r = inout(reg) data.as_ptr().add(top) => _,
            o = inout(reg) out.as_mut_ptr() => _,
            stride = in(reg) stride,
            s = in(reg) sums.as_mut_ptr(),
            w00 = in(freg) w[0],
            w01 = in(freg) w[1],
            w10 = in(freg) w[2],
            w11 = in(freg) w[3],
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
            out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v20") _, out("v21") _,
            options(nostack),
        );
    }
}

/// An alignment step's lane sums: `bx[i] += gx[k] (w[k] - value[k])` and
/// `by[i] += gy[k] (w[k] - value[k])` for `k = j SIDE + i`, row by row.
pub(super) fn step_sums(
    w: &[f32; SIDE * SIDE],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
    bx: &mut [f32; SIDE],
    by: &mut [f32; SIDE],
) {
    // SAFETY: V is present (checked by the caller); every array holds
    // `SIDE` rows of `SIDE`, the sums `SIDE` values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "vsetivli zero, 8, e32, m2, ta, ma",
            "vle32.v v20, ({bx})",
            "vle32.v v22, ({by})",
            "li {j}, 8",
            "1:",
            "vle32.v v2, ({w})",
            "vle32.v v4, ({v})",
            "vfsub.vv v2, v2, v4",
            "vle32.v v6, ({gx})",
            "vfmul.vv v6, v6, v2",
            "vfadd.vv v20, v20, v6",
            "vle32.v v8, ({gy})",
            "vfmul.vv v8, v8, v2",
            "vfadd.vv v22, v22, v8",
            "addi {w}, {w}, 32",
            "addi {v}, {v}, 32",
            "addi {gx}, {gx}, 32",
            "addi {gy}, {gy}, 32",
            "addi {j}, {j}, -1",
            "bnez {j}, 1b",
            "vse32.v v20, ({bx})",
            "vse32.v v22, ({by})",
            "fsrm {rm}",
            ".option pop",
            j = out(reg) _,
            rm = out(reg) _,
            w = inout(reg) w.as_ptr() => _,
            v = inout(reg) value.as_ptr() => _,
            gx = inout(reg) gx.as_ptr() => _,
            gy = inout(reg) gy.as_ptr() => _,
            bx = in(reg) bx.as_mut_ptr(),
            by = in(reg) by.as_mut_ptr(),
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            options(nostack),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        RefLevel, sample_rows, sample_rows_rvv, sample_rows_scalar, step_sums_scalar,
        window_rows_scalar,
    };
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as u32
        }

        fn range(&mut self, lo: f32, hi: f32) -> f32 {
            lo + (hi - lo) * (self.next() % 1_000_000) as f32 / 1_000_000.0
        }

        fn pixel(&mut self) -> u8 {
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }
    }

    fn bits<const N: usize>(v: &[f32; N]) -> [u32; N] {
        v.map(f32::to_bits)
    }

    #[test]
    fn template_samples_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.mapping.guided_template_build"], || {
            let mut rng = Lcg(3);
            let mut inside = 0;
            for case in 0..2000 {
                let mut px = [0u8; REF_SIDE * REF_SIDE];
                px.iter_mut().for_each(|p| *p = rng.pixel());
                let level = RefLevel {
                    px,
                    x: rng.range(8.0, 11.0),
                    y: rng.range(8.0, 11.0),
                };
                // Warps near a similarity, and some far enough to leave the grid.
                let spread = if case % 4 == 0 { 2.5 } else { 0.4 };
                let inverse = [
                    1.0 + rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    1.0 + rng.range(-spread, spread),
                ];
                let (mut want, mut got) = ([1.0f32; TSIDE * TSIDE], [2.0f32; TSIDE * TSIDE]);
                let w = sample_rows_scalar(&level, inverse, &mut want);
                let g = if available() {
                    sample_rows_rvv(&level, inverse, &mut got)
                } else {
                    sample_rows(&level, inverse, &mut got)
                };
                assert_eq!(g, w, "case {case}");
                if w.is_some() {
                    inside += 1;
                    assert_eq!(bits(&got), bits(&want), "case {case}");
                }
            }
            assert!(inside > 1000, "{inside} templates inside the grid");
        });
    }

    #[test]
    fn window_and_step_sums_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.mapping.guided_template_align"], || {
            let mut rng = Lcg(4);
            for case in 0..2000 {
                let stride = SIDE + 1 + (rng.next() % 9) as usize;
                let rows = SIDE + 1 + (rng.next() % 3) as usize;
                let data: Vec<u8> = (0..rows * stride).map(|_| rng.pixel()).collect();
                let top = (rng.next() as usize) % (stride - SIDE);
                let (fx, fy) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
                let w = [
                    (1.0 - fx) * (1.0 - fy),
                    fx * (1.0 - fy),
                    (1.0 - fx) * fy,
                    fx * fy,
                ];
                let (mut want, mut got) = ([0.0f32; SIDE * SIDE], [0.0f32; SIDE * SIDE]);
                let (mut want_sums, mut got_sums) = ([0.0f32; SIDE], [0.0f32; SIDE]);
                window_rows_scalar(&data, top, stride, w, &mut want, &mut want_sums);
                if available() {
                    window_rows(&data, top, stride, w, &mut got, &mut got_sums);
                } else {
                    super::super::window_rows(&data, top, stride, w, &mut got, &mut got_sums);
                }
                assert_eq!(bits(&got), bits(&want), "window case {case}");
                assert_eq!(bits(&got_sums), bits(&want_sums), "sums case {case}");

                let field = |rng: &mut Lcg| -> [f32; SIDE * SIDE] {
                    core::array::from_fn(|_| rng.range(-300.0, 300.0))
                };
                let (value, gx, gy) = (field(&mut rng), field(&mut rng), field(&mut rng));
                let start: [f32; SIDE] = core::array::from_fn(|_| rng.range(-1.0, 1.0));
                let (mut want_x, mut want_y, mut got_x, mut got_y) = (start, start, start, start);
                step_sums_scalar(&want, &value, &gx, &gy, &mut want_x, &mut want_y);
                if available() {
                    step_sums(&want, &value, &gx, &gy, &mut got_x, &mut got_y);
                } else {
                    step_sums_scalar(&want, &value, &gx, &gy, &mut got_x, &mut got_y);
                }
                assert_eq!(bits(&got_x), bits(&want_x), "bx case {case}");
                assert_eq!(bits(&got_y), bits(&want_y), "by case {case}");
            }
        });
    }
}
