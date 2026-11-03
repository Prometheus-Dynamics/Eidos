#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The plane fill's gradient and textureless row passes in RVV 1.0 (inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V the scalar rows run). Written, untested on
//! board.
//!
//! The gradient row widens the bytes to 32-bit lanes, takes the absolute
//! central differences in integers and converts their sum exactly; the
//! halving is the scalar multiply. The textureless row adds each lane's 5x5
//! window in the scalar order (five values a row, then the rows), divides
//! by 25 and compares, rounding to nearest even as the scalar `f32`
//! operations do, so both rows are the scalar rows bit for bit.

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

/// [`super::gradient_row`] in lanes.
pub(super) fn gradient_row(up: &[u8], row: &[u8], down: &[u8], out: &mut [f32]) {
    let width = row.len();
    if width < 3 {
        return;
    }
    assert!(up.len() >= width && down.len() >= width && out.len() >= width);
    let n = width - 2;
    // SAFETY: V is present (checked by the caller); lane `j` reads
    // `row[j]`, `row[j + 2]`, `up[j + 1]`, `down[j + 1]` and writes
    // `out[j + 1]`, all inside the slices for `j < width - 2`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "li {t}, 0x3f000000",
            "fmv.w.x {half}, {t}",
            "1:",
            "vsetvli {vl}, {n}, e8, mf2, ta, ma",
            "vle8.v v0, ({r})",
            "addi {t}, {r}, 2",
            "vle8.v v1, ({t})",
            "vle8.v v2, ({u})",
            "vle8.v v3, ({d})",
            "vsetvli zero, zero, e32, m2, ta, ma",
            "vzext.vf4 v8, v0",
            "vzext.vf4 v10, v1",
            "vzext.vf4 v12, v2",
            "vzext.vf4 v14, v3",
            // |row[x + 1] - row[x - 1]| + |down[x] - up[x]|
            "vsub.vv v10, v10, v8",
            "vrsub.vi v8, v10, 0",
            "vmax.vv v10, v10, v8",
            "vsub.vv v14, v14, v12",
            "vrsub.vi v12, v14, 0",
            "vmax.vv v14, v14, v12",
            "vadd.vv v10, v10, v14",
            "vfcvt.f.x.v v10, v10",
            "vfmul.vf v10, v10, {half}",
            "vse32.v v10, ({o})",
            "add {r}, {r}, {vl}",
            "add {u}, {u}, {vl}",
            "add {d}, {d}, {vl}",
            "slli {t}, {vl}, 2",
            "add {o}, {o}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            t = out(reg) _,
            vl = out(reg) _,
            half = out(freg) _,
            n = inout(reg) n => _,
            r = inout(reg) row.as_ptr() => _,
            u = inout(reg) up.as_ptr().wrapping_add(1) => _,
            d = inout(reg) down.as_ptr().wrapping_add(1) => _,
            o = inout(reg) out.as_mut_ptr().wrapping_add(1) => _,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack),
        );
    }
}

/// [`super::textureless_row`] in lanes.
pub(super) fn textureless_row(
    window: &[f32],
    width: usize,
    max_gradient: f32,
    out: &mut [bool],
) -> usize {
    if width < 5 {
        return 0;
    }
    assert!(window.len() >= 5 * width && out.len() >= width);
    let n = width - 4;
    let pitch = width * 4;
    let mut count = 0usize;
    // SAFETY: V is present (checked by the caller); lane `j` reads
    // `window[r * width + j + k]` for `r, k < 5` and reads and writes
    // `out[j + 2]`, all inside the slices for `j < width - 4`. `out` holds
    // `bool`s, so the merged bytes are 0 or 1.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "li {t}, 0x41c80000",
            "fmv.w.x {div}, {t}",
            "1:",
            "vsetvli {vl}, {n}, e32, m2, ta, ma",
            "mv {p}, {g}",
            "li {k}, 5",
            "2:",
            // a row's five values: (((g0 + g1) + g2) + g3) + g4
            "vle32.v v8, ({p})",
            "addi {t}, {p}, 4",
            "vle32.v v10, ({t})",
            "vfadd.vv v8, v8, v10",
            "addi {t}, {p}, 8",
            "vle32.v v10, ({t})",
            "vfadd.vv v8, v8, v10",
            "addi {t}, {p}, 12",
            "vle32.v v10, ({t})",
            "vfadd.vv v8, v8, v10",
            "addi {t}, {p}, 16",
            "vle32.v v10, ({t})",
            "vfadd.vv v8, v8, v10",
            // the sum starts at 0.0: 0.0 + row, then sum + row
            "li {t}, 5",
            "bne {k}, {t}, 3f",
            "vmv.v.i v12, 0",
            "3:",
            "vfadd.vv v12, v12, v8",
            "add {p}, {p}, {pitch}",
            "addi {k}, {k}, -1",
            "bnez {k}, 2b",
            "vfdiv.vf v12, v12, {div}",
            "vmflt.vf v0, v12, {max}",
            "vcpop.m {t}, v0",
            "add {count}, {count}, {t}",
            "vsetvli zero, zero, e8, mf2, ta, ma",
            "vle8.v v14, ({o})",
            "vmerge.vim v14, v14, 1, v0",
            "vse8.v v14, ({o})",
            "add {o}, {o}, {vl}",
            "slli {t}, {vl}, 2",
            "add {g}, {g}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            t = out(reg) _,
            vl = out(reg) _,
            p = out(reg) _,
            k = out(reg) _,
            div = out(freg) _,
            n = inout(reg) n => _,
            g = inout(reg) window.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr().cast::<u8>().wrapping_add(2) => _,
            count = inout(reg) count,
            pitch = in(reg) pitch,
            max = in(freg) max_gradient,
            out("v0") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _,
            options(nostack),
        );
    }
    count
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    fn noise(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    #[test]
    fn rvv_fill_rows_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.depth.fill_planes",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
                let mut seed = 0x9e37_79b9_7f4a_7c15u64;
                for width in [3usize, 4, 5, 6, 7, 9, 16, 17, 31, 33, 64, 65, 127, 200, 321] {
                    for flat in [false, true] {
                        // Flat images keep most windows below the threshold.
                        let mut rows: Vec<Vec<u8>> = Vec::new();
                        for _ in 0..3 {
                            rows.push(
                                (0..width)
                                    .map(|_| {
                                        let v = noise(&mut seed);
                                        if flat { 100 + (v % 5) as u8 } else { v as u8 }
                                    })
                                    .collect(),
                            );
                        }
                        let mut scalar = vec![-1.0f32; width];
                        let mut lanes = scalar.clone();
                        super::super::gradient_row(&rows[0], &rows[1], &rows[2], &mut scalar);
                        gradient_row(&rows[0], &rows[1], &rows[2], &mut lanes);
                        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&scalar), bits(&lanes), "gradient width {width}");

                        let window: Vec<f32> = (0..5 * width)
                            .map(|_| {
                                let v = noise(&mut seed);
                                if flat {
                                    (v % 8) as f32 * 0.5
                                } else {
                                    (v % 511) as f32 * 0.5
                                }
                            })
                            .collect();
                        for max in [0.0f32, 1.5, 2.0, 3.0, 128.0, f32::NAN] {
                            let start: Vec<bool> = (0..width)
                                .map(|_| noise(&mut seed).is_multiple_of(7))
                                .collect();
                            let (mut a, mut b) = (start.clone(), start);
                            let ca = super::super::textureless_row(&window, width, max, &mut a);
                            let cb = textureless_row(&window, width, max, &mut b);
                            assert_eq!((ca, &a), (cb, &b), "textureless width {width} max {max}");
                        }
                    }
                }
            },
        );
    }
}
