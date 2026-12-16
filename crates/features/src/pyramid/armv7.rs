#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The 7-tap Gaussian passes on 32-bit ARM NEON (inline assembly, `.fpu
//! neon`; NEON detected at run time by `eidos_frame::armv7`), eight outputs
//! a step in two 4-lane vectors, with the scalar passes' operation order
//! (separate `vmul.f32` and `vadd.f32`). Written, untested on board.
//!
//! NEON flushes subnormals to zero, which never changes these sums: the
//! row pass adds products of the taps (normal) and bytes, each zero or at
//! least the smallest tap, and the column pass adds products of the taps
//! and sums of row outputs. ARMv7 NEON has no round-to-nearest conversion,
//! so the column pass rounds half to even by adding and subtracting `2^23`
//! (exact integers for sums in `0..2^23`), then converts with saturation
//! (`vcvt.u32.f32` takes negatives to 0, `vqmovn` saturates to 255): the
//! scalar `round_even(s).clamp(0.0, 255.0)` for every sum. The resize
//! passes stay scalar on this target.

use core::arch::asm;

use super::GAUSSIAN_7;
pub(super) use eidos_frame::armv7::available;

/// [`super::blur_row_scalar`] from column 0, eight outputs a step while
/// their 14 source bytes (16 loaded) are inside `src`; returns the outputs
/// written.
pub(super) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    let n = dst.len().min(src.len().saturating_sub(8));
    let blocks = n / 8;
    if blocks == 0 {
        return 0;
    }
    let k = GAUSSIAN_7;
    // k0 = k6, k1 = k5, k2 = k4 (the table is symmetric bit for bit).
    let taps = [k[0], k[1], k[2], k[3]];
    debug_assert!(k[6] == k[0] && k[5] == k[1] && k[4] == k[2]);
    // SAFETY: NEON is present (checked by the caller); block `i` reads
    // `src[8i..8i + 16]` (inside, `8 * blocks + 8 <= src.len()`) and writes
    // `dst[8i..8i + 8]` (inside, `8 * blocks <= dst.len()`).
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.32 {{d14, d15}}, [{kp}]",
            "2:",
            "vld1.8 {{d0, d1}}, [{s}]",
            "add {s}, {s}, #8",
            "vmovl.u8 q8, d0",
            "vmovl.u8 q9, d1",
            "vmovl.u16 q0, d16",
            "vmovl.u16 q1, d17",
            "vmovl.u16 q2, d18",
            "vmovl.u16 q3, d19",
            "vcvt.f32.u32 q0, q0",
            "vcvt.f32.u32 q1, q1",
            "vcvt.f32.u32 q2, q2",
            "vcvt.f32.u32 q3, q3",
            // Tap 0, then each tap's window from vext, multiplied, added.
            "vmul.f32 q4, q0, d14[0]",
            "vmul.f32 q5, q1, d14[0]",
            "vext.32 q6, q0, q1, #1",
            "vext.32 q8, q1, q2, #1",
            "vmul.f32 q6, q6, d14[1]",
            "vmul.f32 q8, q8, d14[1]",
            "vadd.f32 q4, q4, q6",
            "vadd.f32 q5, q5, q8",
            "vext.32 q6, q0, q1, #2",
            "vext.32 q8, q1, q2, #2",
            "vmul.f32 q6, q6, d15[0]",
            "vmul.f32 q8, q8, d15[0]",
            "vadd.f32 q4, q4, q6",
            "vadd.f32 q5, q5, q8",
            "vext.32 q6, q0, q1, #3",
            "vext.32 q8, q1, q2, #3",
            "vmul.f32 q6, q6, d15[1]",
            "vmul.f32 q8, q8, d15[1]",
            "vadd.f32 q4, q4, q6",
            "vadd.f32 q5, q5, q8",
            "vmul.f32 q6, q1, d15[0]",
            "vmul.f32 q8, q2, d15[0]",
            "vadd.f32 q4, q4, q6",
            "vadd.f32 q5, q5, q8",
            "vext.32 q6, q1, q2, #1",
            "vext.32 q8, q2, q3, #1",
            "vmul.f32 q6, q6, d14[1]",
            "vmul.f32 q8, q8, d14[1]",
            "vadd.f32 q4, q4, q6",
            "vadd.f32 q5, q5, q8",
            "vext.32 q6, q1, q2, #2",
            "vext.32 q8, q2, q3, #2",
            "vmul.f32 q6, q6, d14[0]",
            "vmul.f32 q8, q8, d14[0]",
            "vadd.f32 q4, q4, q6",
            "vadd.f32 q5, q5, q8",
            "vst1.32 {{d8, d9, d10, d11}}, [{o}]!",
            "subs {k}, {k}, #1",
            "bne 2b",
            s = inout(reg) src.as_ptr() => _,
            o = inout(reg) dst.as_mut_ptr() => _,
            k = inout(reg) blocks => _,
            kp = in(reg) taps.as_ptr(),
            // `d` clobbers: a `q` clobber does not mark the aliased `d`/`s`
            // registers on this target.
            out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
            out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
            out("d12") _, out("d13") _, out("d14") _, out("d15") _, out("d16") _,
            out("d17") _, out("d18") _, out("d19") _,
            options(nostack),
        );
    }
    8 * blocks
}

/// [`super::blur_column_scalar`] from column 0, eight outputs a step;
/// returns the outputs written.
pub(super) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let n = rows.iter().fold(dst.len(), |n, row| n.min(row.len()));
    let blocks = n / 8;
    if blocks == 0 {
        return 0;
    }
    let k = GAUSSIAN_7;
    let taps = [k[3], k[4], k[5], k[6], 8_388_608.0];
    // SAFETY: NEON is present (checked by the caller); block `i` reads
    // `rows[_][8i..8i + 8]` and writes `dst[8i..8i + 8]`, inside every slice
    // since `8 * blocks <= n`.
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.32 {{d14, d15}}, [{kp}]!",
            "vld1.32 {{d24[], d25[]}}, [{kp}]",
            "2:",
            "vld1.32 {{d0, d1, d2, d3}}, [{r3}]!",
            "vmul.f32 q0, q0, d14[0]",
            "vmul.f32 q1, q1, d14[0]",
            "vld1.32 {{d4, d5, d6, d7}}, [{r4}]!",
            "vld1.32 {{d8, d9, d10, d11}}, [{r2}]!",
            "vadd.f32 q2, q2, q4",
            "vadd.f32 q3, q3, q5",
            "vmul.f32 q2, q2, d14[1]",
            "vmul.f32 q3, q3, d14[1]",
            "vadd.f32 q0, q0, q2",
            "vadd.f32 q1, q1, q3",
            "vld1.32 {{d4, d5, d6, d7}}, [{r5}]!",
            "vld1.32 {{d8, d9, d10, d11}}, [{r1}]!",
            "vadd.f32 q2, q2, q4",
            "vadd.f32 q3, q3, q5",
            "vmul.f32 q2, q2, d15[0]",
            "vmul.f32 q3, q3, d15[0]",
            "vadd.f32 q0, q0, q2",
            "vadd.f32 q1, q1, q3",
            "vld1.32 {{d4, d5, d6, d7}}, [{r6}]!",
            "vld1.32 {{d8, d9, d10, d11}}, [{r0}]!",
            "vadd.f32 q2, q2, q4",
            "vadd.f32 q3, q3, q5",
            "vmul.f32 q2, q2, d15[1]",
            "vmul.f32 q3, q3, d15[1]",
            "vadd.f32 q0, q0, q2",
            "vadd.f32 q1, q1, q3",
            // Half to even through 2^23, then saturating conversions.
            "vadd.f32 q0, q0, q12",
            "vadd.f32 q1, q1, q12",
            "vsub.f32 q0, q0, q12",
            "vsub.f32 q1, q1, q12",
            "vcvt.u32.f32 q0, q0",
            "vcvt.u32.f32 q1, q1",
            "vqmovn.u32 d0, q0",
            "vqmovn.u32 d1, q1",
            "vqmovn.u16 d0, q0",
            "vst1.8 {{d0}}, [{o}]!",
            "subs {k}, {k}, #1",
            "bne 2b",
            r0 = inout(reg) rows[0].as_ptr() => _,
            r1 = inout(reg) rows[1].as_ptr() => _,
            r2 = inout(reg) rows[2].as_ptr() => _,
            r3 = inout(reg) rows[3].as_ptr() => _,
            r4 = inout(reg) rows[4].as_ptr() => _,
            r5 = inout(reg) rows[5].as_ptr() => _,
            r6 = inout(reg) rows[6].as_ptr() => _,
            o = inout(reg) dst.as_mut_ptr() => _,
            k = inout(reg) blocks => _,
            kp = inout(reg) taps.as_ptr() => _,
            out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
            out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
            out("d14") _, out("d15") _, out("d24") _, out("d25") _,
            options(nostack),
        );
    }
    8 * blocks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::{blur_column_scalar, blur_row_scalar};
    use alloc::vec;
    use alloc::vec::Vec;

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

    /// The row kernel writes `..done`, the scalar pass the rest, and the
    /// row equals the scalar row bit for bit at every width up to 70; no
    /// column without NEON.
    #[test]
    fn armv7_feature_pyramid_matches_scalar_blur_row() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Neon32,
            || {
                let mut covered = 0;
                for n in 1..=70usize {
                    for seed in 1..4u64 {
                        let src = bytes(n + 6, seed * 7 + n as u64);
                        let mut want = vec![0f32; n];
                        blur_row_scalar(&src, &mut want, 0);
                        let mut got = vec![-1f32; n];
                        let done = if available() {
                            blur_row(&src, &mut got)
                        } else {
                            0
                        };
                        assert!(done <= n, "n {n}");
                        covered += done;
                        blur_row_scalar(&src, &mut got, done);
                        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&got), bits(&want), "n {n} seed {seed} done {done}");
                    }
                }
                assert_eq!(covered > 0, available(), "columns covered: {covered}");
            },
        );
    }

    /// The column kernel against the scalar pass at every width up to 70,
    /// on sums that tie, saturate above 255 and fall below 0.
    #[test]
    fn armv7_feature_pyramid_matches_scalar_blur_column() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Neon32,
            || {
                let mut covered = 0;
                for n in 1..=70usize {
                    for seed in 1..4u64 {
                        let data: Vec<Vec<f32>> = (0..7)
                            .map(|i| floats(n, seed * 11 + i as u64 + n as u64))
                            .collect();
                        let rows: [&[f32]; 7] = core::array::from_fn(|i| &data[i][..]);
                        let mut want = vec![0u8; n];
                        blur_column_scalar(&rows, &mut want, 0);
                        let mut got = vec![0u8; n];
                        let done = if available() {
                            blur_column(&rows, &mut got)
                        } else {
                            0
                        };
                        assert!(done <= n, "n {n}");
                        covered += done;
                        blur_column_scalar(&rows, &mut got, done);
                        assert_eq!(got, want, "n {n} seed {seed} done {done}");
                    }
                }
                assert_eq!(covered > 0, available(), "columns covered: {covered}");
            },
        );
    }
}
