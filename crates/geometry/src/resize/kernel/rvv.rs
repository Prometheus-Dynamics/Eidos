#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The Cubic and Lanczos3 resize rows on riscv64 in RVV 1.0 (inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V the scalar row runs). Written, untested on
//! board.
//!
//! Output pixels are lanes, one channel at a time: per tap row, the tap
//! indices and 11-bit weights load strided from the axis tables, the source
//! bytes gather (`vluxei32`), the horizontal sum is a widening signed
//! multiply-add into 32 bits (`vwmacc`), and the vertical sum widens it
//! into 64 bits against the row's weight; then `(sum + 2^21) >> 22`,
//! saturated to a byte. Integer sums, so every pixel is the scalar pixel.

use core::arch::asm;

/// One destination row of `super::resize_kernel`: `rows` the `taps` source
/// rows, `y_coef` their weights, `x_index` / `x_coef` the horizontal taps of
/// every output pixel. `false` without V or for taps outside a row.
pub(super) fn resize_row(
    rows: &[&[u8]],
    y_coef: &[i16],
    x_index: &[u32],
    x_coef: &[i16],
    bpp: usize,
    dst_row: &mut [u8],
) -> bool {
    let taps = rows.len();
    if !eidos_frame::rvv::available() || taps == 0 || taps > 6 || bpp == 0 || y_coef.len() < taps {
        return false;
    }
    let n = dst_row.len() / bpp;
    if n == 0 {
        return true;
    }
    if x_index.len() < n * taps || x_coef.len() < n * taps {
        return false;
    }
    let reach = x_index[..n * taps]
        .iter()
        .max()
        .map_or(0, |&x| x as usize * bpp + bpp);
    if rows.iter().any(|row| row.len() < reach) || reach > u32::MAX as usize {
        return false;
    }
    // Per tap row: the row pointer and its weight.
    let mut table = [0usize; 12];
    for k in 0..taps {
        table[2 * k] = rows[k].as_ptr() as usize;
        table[2 * k + 1] = i64::from(y_coef[k]) as usize;
    }
    for c in 0..bpp {
        // SAFETY: V is present; every gathered byte `x * bpp + c` is below
        // `reach`, inside every row; the tables hold `n * taps` entries and
        // the strided store writes byte `c` of the `n` pixels of `dst_row`.
        unsafe {
            row_loop(
                (table.as_ptr(), taps),
                (x_index.as_ptr(), x_coef.as_ptr()),
                (n, c, bpp),
                dst_row.as_mut_ptr().add(c),
            )
        };
    }
    true
}

#[inline(never)]
unsafe fn row_loop(
    (table, taps): (*const usize, usize),
    (index, coef): (*const u32, *const i16),
    (n, c, bpp): (usize, usize, usize),
    out: *mut u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "slli {istride}, {taps}, 2",
        "slli {cstride}, {taps}, 1",
        "slli {tend}, {taps}, 4",
        "add {tend}, {tend}, {table}",
        "2:",
        "vsetvli {vl}, {n}, e64, m8, ta, ma",
        "vmv.v.i v8, 0",
        "mv {pk}, {table}",
        "3:",
        "ld {row}, 0({pk})",
        "ld {beta}, 8({pk})",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vmv.v.i v16, 0",
        "mv {pi}, {index}",
        "mv {pc}, {coef}",
        "add {piend}, {index}, {istride}",
        "4:",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vlse32.v v20, ({pi}), {istride}",
        "vmul.vx v20, v20, {bpp}",
        "vadd.vx v20, v20, {c}",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vluxei32.v v4, ({row}), v20",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v24, v4",
        "vlse16.v v26, ({pc}), {cstride}",
        "vwmacc.vv v16, v24, v26",
        "addi {pi}, {pi}, 4",
        "addi {pc}, {pc}, 2",
        "bltu {pi}, {piend}, 4b",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vwmacc.vx v8, {beta}, v16",
        "addi {pk}, {pk}, 16",
        "bltu {pk}, {tend}, 3b",
        "vsetvli zero, {vl}, e64, m8, ta, ma",
        "lui {t}, 512",
        "vadd.vx v8, v8, {t}",
        "vsra.vi v8, v8, 22",
        "vmax.vx v8, v8, zero",
        "li {t}, 255",
        "vmin.vx v8, v8, {t}",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vnsrl.wi v16, v8, 0",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vnsrl.wi v24, v16, 0",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v4, v24, 0",
        "vsse8.v v4, ({out}), {bpp}",
        "mul {t}, {vl}, {istride}",
        "add {index}, {index}, {t}",
        "mul {t}, {vl}, {cstride}",
        "add {coef}, {coef}, {t}",
        "mul {t}, {vl}, {bpp}",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        pk = out(reg) _,
        tend = out(reg) _,
        row = out(reg) _,
        beta = out(reg) _,
        pi = out(reg) _,
        piend = out(reg) _,
        pc = out(reg) _,
        istride = out(reg) _,
        cstride = out(reg) _,
        n = inout(reg) n => _,
        index = inout(reg) index => _,
        coef = inout(reg) coef => _,
        out = inout(reg) out => _,
        table = in(reg) table,
        taps = in(reg) taps,
        c = in(reg) c,
        bpp = in(reg) bpp,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    #[test]
    fn rvv_resize_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.geometry.resize_cubic", daedalus_accel::Backend::Rvv),
                (
                    "eidos.geometry.resize_lanczos3",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let mut state = 0x853c_49e6_748f_ea9bu64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                for taps in [4usize, 6] {
                    for bpp in 1..=4usize {
                        let src_w = 53usize;
                        let rows: Vec<Vec<u8>> = (0..taps)
                            .map(|_| (0..src_w * bpp).map(|_| next() as u8).collect())
                            .collect();
                        let row_refs: Vec<&[u8]> = rows.iter().map(|r| r.as_slice()).collect();
                        // Weights as the 11-bit tables give them, negative lobes included.
                        let y_coef: Vec<i16> =
                            (0..taps).map(|_| (next() % 2800) as i16 - 400).collect();
                        for n in (0..=70).chain([95, 127, 128, 129, 257]) {
                            let x_index: Vec<u32> = (0..n * taps)
                                .map(|_| (next() % src_w as u64) as u32)
                                .collect();
                            let x_coef: Vec<i16> = (0..n * taps)
                                .map(|_| (next() % 2800) as i16 - 400)
                                .collect();
                            let mut want = std::vec![0u8; n * bpp];
                            for dx in 0..n {
                                for channel in 0..bpp {
                                    let mut sum = 0i64;
                                    for (row, &beta) in row_refs.iter().zip(&y_coef) {
                                        let mut horizontal = 0i32;
                                        for k in 0..taps {
                                            let x = x_index[dx * taps + k] as usize;
                                            horizontal += i32::from(row[x * bpp + channel])
                                                * i32::from(x_coef[dx * taps + k]);
                                        }
                                        sum += i64::from(horizontal) * i64::from(beta);
                                    }
                                    want[dx * bpp + channel] =
                                        ((sum + (1 << 21)) >> 22).clamp(0, 255) as u8;
                                }
                            }
                            let mut got = std::vec![0x33u8; n * bpp];
                            assert!(resize_row(
                                &row_refs, &y_coef, &x_index, &x_coef, bpp, &mut got
                            ));
                            assert_eq!(got, want, "taps {taps} bpp {bpp} n {n}");
                        }
                    }
                }
            },
        );
    }
}
