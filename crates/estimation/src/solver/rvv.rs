#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The solver's Schur complement in RVV 1.0 (inline assembly in `.option
//! arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`; without
//! V the scalar code runs). Written, untested on board.
//!
//! Eliminating a landmark subtracts `sign (u0 s0 + u1 s1) + u2 s2`-shaped
//! rank-3 terms from the 6x6 pose blocks it couples: each block row is one
//! row of lanes (six `f64`), the three row vectors loaded once a block and
//! the row's three scalars broadcast, with the scalar code's separate
//! multiplies and adds in its order (no fused multiply-add, round to
//! nearest even), so every entry is the scalar entry bit for bit.

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

/// `t[r][c] -= sign * ((v0[c] s[r][0] + v1[c] s[r][1]) + v2[c] s[r][2])`
/// for the rows `r` of a 6x6 row-major block `t`, where `vectors` holds
/// `v0`, `v1` and `v2` (six values each, in that order) and `scalars` the
/// rows' `s[r][k]` at `r * 3 + k`. With `lower`, row `r` stops at column
/// `r` (a diagonal block's lower triangle, all the factorization reads).
///
/// # Panics
/// When `t` holds fewer than 36 values.
pub(super) fn rank3_block(
    t: &mut [f64],
    vectors: &[f64; 18],
    scalars: &[f64; 18],
    sign: f64,
    lower: bool,
) {
    assert!(t.len() >= 36, "a 6x6 block");
    // SAFETY: V is present (checked by the caller); every row access stays
    // in the block's 36 values, the vectors' 18 and the scalars' 18 (the
    // row count is 6 and `vl` at most 6).
    unsafe {
        let out = t.as_mut_ptr();
        for r in 0..6 {
            let n = if lower { r + 1 } else { 6 };
            row(
                out.add(r * 6),
                vectors.as_ptr(),
                scalars[r * 3],
                scalars[r * 3 + 1],
                scalars[r * 3 + 2],
                sign,
                n,
            );
        }
    }
}

/// One row: `out[c] -= sign * ((v0[c] s0 + v1[c] s1) + v2[c] s2)` for `c <
/// n` (`n` at most 6, `v` the three vectors six values apart).
///
/// # Safety
/// V is present; `out` holds `n` values and `v` 18.
#[inline(always)]
unsafe fn row(out: *mut f64, v: *const f64, s0: f64, s1: f64, s2: f64, sign: f64, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "frrm {mode}",
        "fsrmi 0",
        "vsetvli zero, {n}, e64, m4, ta, ma",
        "vle64.v v8, ({v})",
        "addi {t}, {v}, 48",
        "vle64.v v12, ({t})",
        "addi {t}, {v}, 96",
        "vle64.v v16, ({t})",
        "vfmul.vf v8, v8, {s0}",
        "vfmul.vf v12, v12, {s1}",
        "vfadd.vv v8, v8, v12",
        "vfmul.vf v16, v16, {s2}",
        "vfadd.vv v8, v8, v16",
        "vfmul.vf v8, v8, {sign}",
        "vle64.v v20, ({o})",
        "vfsub.vv v20, v20, v8",
        "vse64.v v20, ({o})",
        "fsrm {mode}",
        ".option pop",
        mode = out(reg) _,
        t = out(reg) _,
        n = in(reg) n,
        v = in(reg) v,
        o = in(reg) out,
        s0 = in(freg) s0,
        s1 = in(freg) s1,
        s2 = in(freg) s2,
        sign = in(freg) sign,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v14") _, out("v15") _,
        out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _, out("v22") _, out("v23") _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scalar(t: &mut [f64], v: &[f64; 18], s: &[f64; 18], sign: f64, lower: bool) {
        for r in 0..6 {
            let (s0, s1, s2) = (s[r * 3], s[r * 3 + 1], s[r * 3 + 2]);
            for c in 0..if lower { r + 1 } else { 6 } {
                t[r * 6 + c] -= sign * (v[c] * s0 + v[6 + c] * s1 + v[12 + c] * s2);
            }
        }
    }

    /// The rank-3 block update against the scalar expression, bit for bit,
    /// on values spread over many binades (signs, tiny and huge terms, so
    /// any reassociation or fused rounding would show).
    #[test]
    fn rvv_rank3_block_matches_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.estimation.schur_eliminate"], || {
            if !available() {
                return;
            }
            let mut state = 0x2545_f491_4f6c_dd1du64;
            let mut next = || {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let m = (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
                let e = ((state >> 3) % 40) as i32 - 20;
                m * 2f64.powi(e)
            };
            for case in 0..2000 {
                let v: [f64; 18] = core::array::from_fn(|_| next());
                let s: [f64; 18] = core::array::from_fn(|_| next());
                let base: [f64; 36] = core::array::from_fn(|_| next());
                let sign = if case % 2 == 0 { 1.0 } else { -1.0 };
                let lower = case % 3 == 0;
                let (mut want, mut got) = (base, base);
                scalar(&mut want, &v, &s, sign, lower);
                rank3_block(&mut got, &v, &s, sign, lower);
                assert_eq!(want.map(f64::to_bits), got.map(f64::to_bits), "case {case}");
            }
        });
    }
}
