#![allow(unsafe_code)]
//! The solver's Schur complement on NEON. Written, untested on board.
//!
//! As the RVV lanes: each 6x6 block row is two `f64` lanes a step with the
//! three row vectors loaded once a block and the row's three scalars
//! broadcast, with the scalar code's separate multiplies and adds in its
//! order, so every entry is the scalar entry bit for bit.

use core::arch::aarch64::{vaddq_f64, vdupq_n_f64, vld1q_f64, vmulq_f64, vst1q_f64, vsubq_f64};

/// NEON is part of the AArch64 baseline.
#[inline(always)]
pub(super) fn available() -> bool {
    true
}

/// `t[r][c] -= sign * ((v0[c] s[r][0] + v1[c] s[r][1]) + v2[c] s[r][2])`
/// for the rows of a 6x6 row-major block, `vectors` holding `v0`, `v1`,
/// `v2` six values each and `scalars` the rows' `s[r][k]` at `r * 3 + k`.
/// With `lower`, row `r` stops at column `r`.
///
/// # Panics
/// When `t` holds fewer than 36 values.
#[inline]
pub(super) fn rank3_block(
    t: &mut [f64],
    vectors: &[f64; 18],
    scalars: &[f64; 18],
    sign: f64,
    lower: bool,
) {
    assert!(t.len() >= 36, "a 6x6 block");
    // SAFETY: NEON is baseline on aarch64; the block holds 36 values.
    unsafe { rank3_block_neon(t, vectors, scalars, sign, lower) }
}

#[target_feature(enable = "neon")]
fn rank3_block_neon(
    t: &mut [f64],
    vectors: &[f64; 18],
    scalars: &[f64; 18],
    sign: f64,
    lower: bool,
) {
    for r in 0..6 {
        let n = if lower { r + 1 } else { 6 };
        let (s0, s1, s2) = (scalars[r * 3], scalars[r * 3 + 1], scalars[r * 3 + 2]);
        let row = &mut t[r * 6..r * 6 + n];
        let mut c = 0;
        while c + 2 <= n {
            // SAFETY: `c + 2 <= n <= 6`, so the pairs lie in the row and in
            // each six-value vector.
            unsafe {
                let v0 = vld1q_f64(vectors.as_ptr().add(c));
                let v1 = vld1q_f64(vectors.as_ptr().add(6 + c));
                let v2 = vld1q_f64(vectors.as_ptr().add(12 + c));
                let sum = vaddq_f64(
                    vaddq_f64(
                        vmulq_f64(v0, vdupq_n_f64(s0)),
                        vmulq_f64(v1, vdupq_n_f64(s1)),
                    ),
                    vmulq_f64(v2, vdupq_n_f64(s2)),
                );
                let term = vmulq_f64(vdupq_n_f64(sign), sum);
                let out = row.as_mut_ptr().add(c);
                vst1q_f64(out, vsubq_f64(vld1q_f64(out), term));
            }
            c += 2;
        }
        if c < n {
            row[c] -= sign * (vectors[c] * s0 + vectors[6 + c] * s1 + vectors[12 + c] * s2);
        }
    }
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

    #[test]
    fn neon_rank3_block_matches_scalar_exactly() {
        crate::accel::conform(
            "eidos.estimation.schur_eliminate",
            daedalus_accel::Backend::Neon64,
            || {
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
            },
        );
    }
}
