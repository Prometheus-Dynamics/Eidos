#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The sub-pixel patch rows (`getRectSubPix_8u32f`'s interior) on riscv64:
//! RVV 1.0 lanes in `.option arch, +v` (opt-in `rvv` feature, the V bit read
//! from `AT_HWCAP` by `eidos_frame::rvv`). Written, untested on board.
//!
//! The row's carried part `prev[j] = (t[j - 1] as f64 * s) as f32` depends
//! only on the previous tap, so the row is data-parallel: each strip forms
//! the taps `t = a12 row + a22 next` (two f32 products, one add: unfused, as
//! the crate's float policy says), widens them to f64 for the product with
//! `s`, narrows round-to-nearest-even (`as f32`), slides the carried parts up
//! one lane (`vfslide1up` with the previous strip's last) and adds. Every
//! operation is the scalar one, IEEE with subnormals, so the patch is the
//! scalar patch bit for bit.

use core::arch::asm;

/// `out[j] = prev + t[j]` (see `super::scalar::sub_pix_row_from`); `false`
/// without V.
pub(super) fn sub_pix_row(
    row: &[u8],
    next: &[u8],
    (a12, a22, s): (f32, f32, f64),
    first: f32,
    out: &mut [f32],
) -> bool {
    if !eidos_frame::rvv::available() {
        return false;
    }
    let n = out.len();
    if n == 0 {
        return true;
    }
    assert!(
        row.len() > n && next.len() > n,
        "patch rows reach one past the output"
    );
    // SAFETY: V is present; `row[1..=n]`, `next[1..=n]` and `out[..n]` are in bounds.
    unsafe {
        row_loop(
            row.as_ptr().add(1),
            next.as_ptr().add(1),
            a12,
            a22,
            s,
            first,
            out.as_mut_ptr(),
            n,
        )
    };
    true
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn row_loop(
    row: *const u8,
    next: *const u8,
    a12: f32,
    a22: f32,
    s: f64,
    first: f32,
    out: *mut f32,
    n: usize,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vle8.v v1, ({row})",
        "vle8.v v2, ({next})",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vzext.vf4 v8, v1",
        "vfcvt.f.xu.v v8, v8",
        "vzext.vf4 v12, v2",
        "vfcvt.f.xu.v v12, v12",
        "vfmul.vf v8, v8, {a12}",
        "vfmul.vf v12, v12, {a22}",
        "vfadd.vv v4, v8, v12",
        "vfwcvt.f.f.v v16, v4",
        "vsetvli zero, {vl}, e64, m8, ta, ma",
        "vfmul.vf v16, v16, {s}",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vfncvt.f.f.w v24, v16",
        "vfslide1up.vf v28, v24, {carry}",
        "vfadd.vv v8, v28, v4",
        "vse32.v v8, ({out})",
        "addi {t}, {vl}, -1",
        "vslidedown.vx v12, v24, {t}",
        "vfmv.f.s {carry}, v12",
        "add {row}, {row}, {vl}",
        "add {next}, {next}, {vl}",
        "slli {t}, {vl}, 2",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        row = inout(reg) row => _,
        next = inout(reg) next => _,
        out = inout(reg) out => _,
        a12 = in(freg) a12,
        a22 = in(freg) a22,
        s = in(freg) s,
        carry = inout(freg) first => _,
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
    fn rvv_patch_rows_match_scalar() {
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let mut state = 0x9e37_79b9_7f4a_7c15u64;
                let mut byte = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                };
                // Fractions with subnormal and tiny carried parts, and the 1e-4
                // floor of `a`.
                for &(a, b) in &[
                    (0.0001f32, 0.0f32),
                    (0.3, 0.7),
                    (0.999, 0.5),
                    (0.5, 1e-38),
                    (0.123_456_7, 0.876_543_2),
                ] {
                    let (a12, a22) = (a * (1.0 - b), a * b);
                    let s = (1.0 - f64::from(a)) / f64::from(a);
                    for n in (1..=70).chain([95, 127, 128, 129, 257, 513]) {
                        let row: Vec<u8> = (0..n + 1).map(|_| byte()).collect();
                        let next: Vec<u8> = (0..n + 1).map(|_| byte()).collect();
                        let first =
                            (1.0 - a) * ((1.0 - b) * f32::from(row[0]) + b * f32::from(next[0]));
                        let mut want = std::vec![0f32; n];
                        super::super::scalar::sub_pix_row_from(
                            &row,
                            &next,
                            (a12, a22, s),
                            first,
                            0,
                            &mut want,
                        );
                        let mut got = std::vec![0f32; n];
                        assert!(sub_pix_row(&row, &next, (a12, a22, s), first, &mut got));
                        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&got), bits(&want), "a {a} b {b} n {n}");
                    }
                }
            },
        );
    }
}
