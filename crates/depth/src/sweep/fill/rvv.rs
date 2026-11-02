#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The plane fill's gradient and textureless row passes in RVV 1.0 (inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V the scalar rows run). Written, untested on
//! board.
//!
//! Both rows are integer, as the scalar rows: the gradient row widens the
//! bytes to 16-bit lanes and adds the absolute central differences; the
//! textureless row adds the five gradient rows per column, then five
//! columns per pixel (at most 25 * 510, inside 16 bits), and compares the
//! sums with the limit. So both are the scalar rows bit for bit.

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

/// [`super::scalar::gradient_row`] in lanes.
pub(super) fn gradient_row([up, row, down]: [&[u8]; 3], out: &mut [u16]) {
    let width = out.len();
    if width < 3 {
        return;
    }
    assert!(up.len() >= width && row.len() >= width && down.len() >= width);
    let n = width - 2;
    // SAFETY: V is present (checked by the caller); lane `j` reads
    // `row[j]`, `row[j + 2]`, `up[j + 1]`, `down[j + 1]` and writes
    // `out[j + 1]`, all inside the slices for `j < width - 2`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e8, mf2, ta, ma",
            "vle8.v v0, ({r})",
            "addi {t}, {r}, 2",
            "vle8.v v1, ({t})",
            "vle8.v v2, ({u})",
            "vle8.v v3, ({d})",
            "vsetvli zero, zero, e16, m1, ta, ma",
            "vzext.vf2 v8, v0",
            "vzext.vf2 v9, v1",
            "vzext.vf2 v10, v2",
            "vzext.vf2 v11, v3",
            // |row[x + 1] - row[x - 1]| + |down[x] - up[x]|
            "vsub.vv v9, v9, v8",
            "vrsub.vi v8, v9, 0",
            "vmax.vv v9, v9, v8",
            "vsub.vv v11, v11, v10",
            "vrsub.vi v10, v11, 0",
            "vmax.vv v11, v11, v10",
            "vadd.vv v9, v9, v11",
            "vse16.v v9, ({o})",
            "add {r}, {r}, {vl}",
            "add {u}, {u}, {vl}",
            "add {d}, {d}, {vl}",
            "slli {t}, {vl}, 1",
            "add {o}, {o}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            t = out(reg) _,
            vl = out(reg) _,
            n = inout(reg) n => _,
            r = inout(reg) row.as_ptr() => _,
            u = inout(reg) up.as_ptr().wrapping_add(1) => _,
            d = inout(reg) down.as_ptr().wrapping_add(1) => _,
            o = inout(reg) out.as_mut_ptr().wrapping_add(1) => _,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            options(nostack),
        );
    }
}

/// [`super::scalar::textureless_row`] in lanes.
pub(super) fn textureless_row(
    rows: [&[u16]; 5],
    columns: &mut [u16],
    limit: u16,
    out: &mut [bool],
) -> usize {
    let width = out.len();
    assert!(columns.len() >= width && rows.iter().all(|row| row.len() >= width));
    if width < 5 {
        return 0;
    }
    // SAFETY: V is present (checked by the caller); the column pass reads
    // and writes element `j < width` of each slice; the window pass reads
    // `columns[j..j + 5]` and reads and writes `out[j + 2]` for
    // `j < width - 4`, all inside the slices. `out` holds `bool`s, so the
    // merged bytes are 0 or 1.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e16, m1, ta, ma",
            "vle16.v v8, ({r0})",
            "vle16.v v9, ({r1})",
            "vadd.vv v8, v8, v9",
            "vle16.v v9, ({r2})",
            "vadd.vv v8, v8, v9",
            "vle16.v v9, ({r3})",
            "vadd.vv v8, v8, v9",
            "vle16.v v9, ({r4})",
            "vadd.vv v8, v8, v9",
            "vse16.v v8, ({c})",
            "slli {t}, {vl}, 1",
            "add {r0}, {r0}, {t}",
            "add {r1}, {r1}, {t}",
            "add {r2}, {r2}, {t}",
            "add {r3}, {r3}, {t}",
            "add {r4}, {r4}, {t}",
            "add {c}, {c}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            t = out(reg) _,
            vl = out(reg) _,
            n = inout(reg) width => _,
            r0 = inout(reg) rows[0].as_ptr() => _,
            r1 = inout(reg) rows[1].as_ptr() => _,
            r2 = inout(reg) rows[2].as_ptr() => _,
            r3 = inout(reg) rows[3].as_ptr() => _,
            r4 = inout(reg) rows[4].as_ptr() => _,
            c = inout(reg) columns.as_mut_ptr() => _,
            out("v8") _, out("v9") _,
            options(nostack),
        );
    }
    let mut count = 0usize;
    // SAFETY: as above.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e16, m1, ta, ma",
            "vle16.v v8, ({c})",
            "addi {t}, {c}, 2",
            "vle16.v v9, ({t})",
            "vadd.vv v8, v8, v9",
            "addi {t}, {c}, 4",
            "vle16.v v9, ({t})",
            "vadd.vv v8, v8, v9",
            "addi {t}, {c}, 6",
            "vle16.v v9, ({t})",
            "vadd.vv v8, v8, v9",
            "addi {t}, {c}, 8",
            "vle16.v v9, ({t})",
            "vadd.vv v8, v8, v9",
            "vmsltu.vx v0, v8, {limit}",
            "vcpop.m {t}, v0",
            "add {count}, {count}, {t}",
            "vsetvli zero, zero, e8, mf2, ta, ma",
            "vle8.v v10, ({o})",
            "vmerge.vim v10, v10, 1, v0",
            "vse8.v v10, ({o})",
            "add {o}, {o}, {vl}",
            "slli {t}, {vl}, 1",
            "add {c}, {c}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            t = out(reg) _,
            vl = out(reg) _,
            n = inout(reg) width - 4 => _,
            c = inout(reg) columns.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr().cast::<u8>().wrapping_add(2) => _,
            count = inout(reg) count,
            limit = in(reg) usize::from(limit),
            out("v0") _, out("v8") _, out("v9") _, out("v10") _,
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
                        // Flat images keep most windows below the limit.
                        let mut lines: Vec<Vec<u8>> = Vec::new();
                        for _ in 0..3 {
                            lines.push(
                                (0..width)
                                    .map(|_| {
                                        let v = noise(&mut seed);
                                        if flat { 100 + (v % 5) as u8 } else { v as u8 }
                                    })
                                    .collect(),
                            );
                        }
                        let lines = [&lines[0][..], &lines[1][..], &lines[2][..]];
                        let mut scalar = vec![u16::MAX; width];
                        let mut lanes = scalar.clone();
                        super::super::scalar::gradient_row(lines, &mut scalar);
                        gradient_row(lines, &mut lanes);
                        assert_eq!(scalar, lanes, "gradient width {width}");

                        let window: Vec<Vec<u16>> = (0..5)
                            .map(|_| {
                                (0..width)
                                    .map(|_| {
                                        let v = noise(&mut seed);
                                        if flat {
                                            (v % 8) as u16
                                        } else {
                                            (v % 511) as u16
                                        }
                                    })
                                    .collect()
                            })
                            .collect();
                        let rows = [
                            &window[0][..],
                            &window[1][..],
                            &window[2][..],
                            &window[3][..],
                            &window[4][..],
                        ];
                        for limit in [0u16, 1, 40, 75, 100, 6375, 12751] {
                            let start: Vec<bool> = (0..width)
                                .map(|_| noise(&mut seed).is_multiple_of(7))
                                .collect();
                            let (mut a, mut b) = (start.clone(), start);
                            let mut columns = vec![0u16; width];
                            let ca = super::super::scalar::textureless_row(
                                rows,
                                &mut columns,
                                limit,
                                &mut a,
                            );
                            let cb = textureless_row(rows, &mut columns, limit, &mut b);
                            assert_eq!(
                                (ca, &a),
                                (cb, &b),
                                "textureless width {width} limit {limit}"
                            );
                        }
                    }
                }
            },
        );
    }
}
