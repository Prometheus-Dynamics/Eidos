#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The sub-pixel refiner's patch rows (`getRectSubPix`'s incremental
//! bilinear form, `subpix.rs`) on 32-bit ARM NEON (inline assembly, `.fpu
//! neon`; NEON detected at run time by `eidos_frame::armv7`), four outputs
//! a step, and its window gradient sums on the VFP. Written, untested on
//! board.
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

/// The window gradient sums `[a, b, c, bb1, bb2]` of `refine_corners`
/// (`subpix.rs`) on the VFP's f64 unit with all 32 D registers (present
/// with NEON), the whole window in one loop: the f32 differences on the
/// VFP (flush-to-zero off, as in the scalar code), then the scalar
/// operations in their order (`vmla` is the chained, not the fused,
/// multiply-add). `None` when the kernel is off.
pub(super) fn gradient_sums(
    patch: &[f32],
    weights: &[f32],
    (win_w, win_h): (usize, usize),
    (hw, hh): (usize, usize),
) -> Option<[f64; 5]> {
    if !available() || win_w == 0 || win_h == 0 {
        return None;
    }
    let pw = win_w + 2;
    assert!(patch.len() >= pw * (win_h + 2) && weights.len() >= win_w * win_h);
    // a, b, c, bb1, bb2, then the first px and py.
    let mut state = [0.0, 0.0, 0.0, 0.0, 0.0, -(hw as f64), -(hh as f64)];
    // SAFETY: NEON (so D32) is present; row `i` reads `patch` rows `i`,
    // `i + 1` and `i + 2` at `0..win_w + 2` (inside `pw * (win_h + 2)`) and
    // `weights[i * win_w..(i + 1) * win_w]`; `state` holds seven f64.
    unsafe {
        asm!(
            ".fpu neon",
            "vldmia {st}, {{d16-d22}}",
            "vmov.f64 d3, d21",
            "vmov.f64 d23, #1.0",
            "2:",
            "mov {k}, {ww}",
            "vmov.f64 d21, d3",
            "3:",
            "vldmia {r}!, {{s1}}",
            "vldr s0, [{r}, #4]",
            "vldmia {bl}!, {{s2}}",
            "vldmia {ab}!, {{s3}}",
            "vldmia {w}!, {{s4}}",
            // tgx, tgy in f32, then widened with m.
            "vsub.f32 s0, s0, s1",
            "vsub.f32 s2, s2, s3",
            "vcvt.f64.f32 d24, s0",
            "vcvt.f64.f32 d25, s2",
            "vcvt.f64.f32 d26, s4",
            // gxx, gxy, gyy = (tg tg) m.
            "vmul.f64 d27, d24, d24",
            "vmul.f64 d28, d24, d25",
            "vmul.f64 d29, d25, d25",
            "vmul.f64 d27, d27, d26",
            "vmul.f64 d28, d28, d26",
            "vmul.f64 d29, d29, d26",
            "vadd.f64 d16, d16, d27",
            "vadd.f64 d17, d17, d28",
            "vadd.f64 d18, d18, d29",
            // bb1 += gxx px + gxy py; bb2 += gxy px + gyy py (vmla is the
            // chained form: the product rounded, then the sum).
            "vmul.f64 d30, d27, d21",
            "vmul.f64 d24, d28, d21",
            "vmla.f64 d30, d28, d22",
            "vmla.f64 d24, d29, d22",
            "vadd.f64 d19, d19, d30",
            "vadd.f64 d20, d20, d24",
            "vadd.f64 d21, d21, d23",
            "subs {k}, {k}, #1",
            "bne 3b",
            // Next row: skip the two border columns; py += 1.
            "add {r}, {r}, #8",
            "add {bl}, {bl}, #8",
            "add {ab}, {ab}, #8",
            "vadd.f64 d22, d22, d23",
            "subs {rows}, {rows}, #1",
            "bne 2b",
            "vstmia {st}, {{d16-d20}}",
            st = in(reg) state.as_mut_ptr(),
            r = inout(reg) patch.as_ptr().add(pw) => _,
            ab = inout(reg) patch.as_ptr().add(1) => _,
            bl = inout(reg) patch.as_ptr().add(2 * pw + 1) => _,
            w = inout(reg) weights.as_ptr() => _,
            k = out(reg) _,
            ww = in(reg) win_w,
            rows = inout(reg) win_h => _,
            out("d0") _, out("d1") _, out("d2") _, out("d3") _,
            out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _,
            out("d21") _, out("d22") _, out("d23") _, out("d24") _, out("d25") _,
            out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _,
            options(nostack),
        );
    }
    Some([state[0], state[1], state[2], state[3], state[4]])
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

    /// The gradient sums equal the scalar loop's bit for bit for windows
    /// from 1x1 to 15x13 halves, on patches of smooth, random, tiny
    /// (subnormal differences) and huge values, with zeroed weights.
    #[test]
    fn armv7_gradient_sums_match_scalar() {
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::Neon32,
            || {
                let mut state = 0x2545_f491_4f6c_dd1du64;
                let mut next_u64 = move || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                let mut ran = 0;
                for hw in 1..=15usize {
                    for hh in [1usize, 2, 3, 5, 8, 13] {
                        for kind in 0..4 {
                            let (win_w, win_h) = (2 * hw + 1, 2 * hh + 1);
                            let pw = win_w + 2;
                            let patch: Vec<f32> = (0..pw * (win_h + 2))
                                .map(|k| {
                                    let r = next_u64();
                                    match kind {
                                        0 => (r % 25_600) as f32 / 100.0,
                                        1 => {
                                            f32::from_bits((r as u32 % 0x437f_0000) & !0x8000_0000)
                                        }
                                        2 => {
                                            f32::from_bits((r % 0x0100_0000) as u32)
                                                * (k % 3) as f32
                                        }
                                        _ => 255.0 - (r % 7) as f32 * 1e-5,
                                    }
                                })
                                .collect();
                            let weights: Vec<f32> = (0..win_w * win_h)
                                .map(|k| {
                                    if k % 11 == 5 {
                                        0.0
                                    } else {
                                        (-((next_u64() % 1000) as f32) / 300.0).exp()
                                    }
                                })
                                .collect();
                            let want =
                                scalar::gradient_sums(&patch, &weights, (win_w, win_h), (hw, hh));
                            if let Some(got) =
                                gradient_sums(&patch, &weights, (win_w, win_h), (hw, hh))
                            {
                                ran += 1;
                                assert_eq!(
                                    got.map(f64::to_bits),
                                    want.map(f64::to_bits),
                                    "hw {hw} hh {hh} kind {kind}"
                                );
                            }
                        }
                    }
                }
                assert_eq!(ran > 0, available(), "windows on the kernel: {ran}");
            },
        );
    }
}
