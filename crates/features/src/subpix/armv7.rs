#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The sub-pixel refiner's patch rows (`getRectSubPix`'s incremental
//! bilinear form, `subpix.rs`) on 32-bit ARM NEON (inline assembly, `.fpu
//! neon`; NEON detected at run time by `eidos_frame::armv7`), four outputs
//! a step. Written, untested on board.
//!
//! The taps `t = a12 row + a22 next` and the outputs `prev + t` run in
//! `f32` lanes, each lane's carried part `(f64(t) s) as f32` on the VFP,
//! the scalar operations in their order. A guard keeps NEON's
//! flush-to-zero from acting: the weights, `s` and the first carried part
//! must each be zero or at least `2^-60` (and none negative), so every tap
//! and part is zero or at least `2^-120`, and the outputs add two of those.

use core::arch::asm;

use super::scalar;
pub(super) use eidos_frame::armv7::available;

/// `super::sub_pix_row`: returns false (writing nothing) when the kernel is
/// off or the guard sends the row to the scalar code.
pub(super) fn sub_pix_row(
    row: &[u8],
    next: &[u8],
    (a12, a22, s): (f32, f32, f64),
    first: f32,
    out: &mut [f32],
) -> bool {
    let covered = |v: f64| v == 0.0 || (v >= 1.0 / 1_152_921_504_606_846_976.0 && v.is_finite());
    if !available()
        || ![f64::from(a12), f64::from(a22), s, f64::from(first)]
            .into_iter()
            .all(covered)
    {
        return false;
    }
    let n = out.len();
    let len = row.len().min(next.len());
    let blocks = if len >= 9 {
        (n / 4).min((len - 9) / 4 + 1)
    } else {
        0
    };
    let mut prev = first;
    if blocks > 0 {
        let carried: u32;
        // SAFETY: NEON is present; block `i` reads `row` and `next` at
        // `4i + 1..4i + 9` (inside, `4 * blocks + 5 <= len`) and writes
        // `out[4i..4i + 4]` (inside, `4 * blocks <= n`).
        unsafe {
            asm!(
                ".fpu neon",
                "vdup.32 q12, {a12}",
                "vdup.32 q13, {a22}",
                "vdup.32 q11, {first}",
                "vldr d14, [{sp}]",
                "2:",
                "vld1.8 {{d0}}, [{r}]",
                "vld1.8 {{d1}}, [{nx}]",
                "add {r}, {r}, #4",
                "add {nx}, {nx}, #4",
                "vmovl.u8 q1, d0",
                "vmovl.u16 q2, d2",
                "vmovl.u8 q1, d1",
                "vmovl.u16 q3, d2",
                "vcvt.f32.u32 q2, q2",
                "vcvt.f32.u32 q3, q3",
                // t = a12 row + a22 next.
                "vmul.f32 q2, q2, q12",
                "vmul.f32 q3, q3, q13",
                "vadd.f32 q2, q2, q3",
                // The carried parts (f64(t) s) as f32, lane by lane.
                "vcvt.f64.f32 d10, s8",
                "vcvt.f64.f32 d11, s9",
                "vcvt.f64.f32 d12, s10",
                "vcvt.f64.f32 d13, s11",
                "vmul.f64 d10, d10, d14",
                "vmul.f64 d11, d11, d14",
                "vmul.f64 d12, d12, d14",
                "vmul.f64 d13, d13, d14",
                "vcvt.f32.f64 s16, d10",
                "vcvt.f32.f64 s17, d11",
                "vcvt.f32.f64 s18, d12",
                "vcvt.f32.f64 s19, d13",
                // out = prev + t, prev the previous lane's part.
                "vext.32 q5, q11, q4, #3",
                "vadd.f32 q5, q5, q2",
                "vst1.32 {{d10, d11}}, [{o}]!",
                "vmov q11, q4",
                "subs {k}, {k}, #1",
                "bne 2b",
                "vmov.32 {first}, d23[1]",
                r = inout(reg) row.as_ptr().add(1) => _,
                nx = inout(reg) next.as_ptr().add(1) => _,
                o = inout(reg) out.as_mut_ptr() => _,
                k = inout(reg) blocks => _,
                a12 = in(reg) a12.to_bits(),
                a22 = in(reg) a22.to_bits(),
                first = inout(reg) first.to_bits() => carried,
                sp = in(reg) &s as *const f64,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
                out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
                out("d12") _, out("d13") _, out("d14") _, out("d22") _, out("d23") _,
                out("d24") _, out("d25") _, out("d26") _, out("d27") _,
                options(nostack),
            );
        }
        prev = f32::from_bits(carried);
    }
    scalar::sub_pix_row_from(row, next, (a12, a22, s), prev, 4 * blocks, out);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    /// The patch rows equal the scalar rows bit for bit at every width up to
    /// 40, for bilinear fractions near 0, near 1 and in between (tiny and
    /// huge `s`, zero weights); weights the guard does not cover go to the
    /// scalar code.
    #[test]
    fn armv7_patch_rows_match_scalar() {
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::Neon32,
            || {
                let mut state = 0x9e37_79b9_7f4a_7c15u64;
                let mut next_u64 = move || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                let mut ran = 0;
                let fractions = [0.0f32, 0.5, 0.25, 0.999_999_9, 1e-7, 0.3141, 0.875, 1e-30];
                for n in 1..=40usize {
                    for &a in &fractions {
                        for &b in &fractions[..5] {
                            let len = n + 1 + (next_u64() % 9) as usize;
                            let row: Vec<u8> = (0..len).map(|_| next_u64() as u8).collect();
                            let nxt: Vec<u8> = (0..len).map(|_| next_u64() as u8).collect();
                            if len < n + 1 {
                                continue;
                            }
                            let (a12, a22) = (a * (1.0 - b), a * b);
                            let s = if a == 0.0 {
                                0.0
                            } else {
                                (1.0 - f64::from(a)) / f64::from(a)
                            };
                            let first = (1.0 - a) * (b * f32::from(row[0]));
                            let mut want = vec![0f32; n];
                            scalar::sub_pix_row_from(
                                &row,
                                &nxt,
                                (a12, a22, s),
                                first,
                                0,
                                &mut want,
                            );
                            let mut got = vec![f32::NAN; n];
                            if sub_pix_row(&row, &nxt, (a12, a22, s), first, &mut got) {
                                ran += 1;
                                let bits =
                                    |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                                assert_eq!(bits(&got), bits(&want), "n {n} a {a} b {b}");
                            } else {
                                assert!(got.iter().all(|v| v.is_nan()), "wrote on a refused row");
                            }
                        }
                    }
                }
                assert_eq!(ran > 0, available(), "rows on the kernel: {ran}");
            },
        );
    }
}
