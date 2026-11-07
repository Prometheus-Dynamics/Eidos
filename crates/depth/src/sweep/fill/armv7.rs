#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The plane fill's gradient and textureless row passes on 32-bit ARM NEON
//! (inline assembly, `.fpu neon`; NEON detected at run time by
//! `eidos_frame::armv7`, without it the scalar rows run). Written, untested
//! on board.
//!
//! Both rows are integer, as the scalar rows: the gradient row takes the
//! absolute central differences into 16-bit lanes (`vabdl.u8`, `vabal.u8`),
//! sixteen pixels a step; the textureless row adds the five gradient rows
//! per column, then five columns per pixel (at most 25 * 510, inside 16
//! bits), and compares the sums with the limit, eight a step. The tails are
//! the scalar rule, so both rows are the scalar rows bit for bit. The band
//! gather's stamp test stays scalar on this target.

use core::arch::asm;

pub(super) use eidos_frame::armv7::available;

/// [`super::scalar::gradient_row`], sixteen pixels a step.
pub(super) fn gradient_row([up, row, down]: [&[u8]; 3], out: &mut [u16]) {
    let width = out.len();
    if width < 3 {
        return;
    }
    assert!(up.len() >= width && row.len() >= width && down.len() >= width);
    let blocks = (width - 2) / 16;
    if blocks > 0 {
        // SAFETY: NEON is present (checked by the caller); block `i` reads
        // `row[16i..16i + 18]`, `up` and `down` at `16i + 1..16i + 17` and
        // writes `out[16i + 1..16i + 17]`, inside the slices since
        // `16 * blocks + 2 <= width`.
        unsafe {
            asm!(
                ".fpu neon",
                "2:",
                "sub {t}, {r}, #1",
                "vld1.8 {{d0, d1}}, [{t}]",
                "add {t}, {r}, #1",
                "vld1.8 {{d2, d3}}, [{t}]",
                "vld1.8 {{d4, d5}}, [{u}]!",
                "vld1.8 {{d6, d7}}, [{dn}]!",
                "vabdl.u8 q8, d2, d0",
                "vabdl.u8 q9, d3, d1",
                "vabal.u8 q8, d6, d4",
                "vabal.u8 q9, d7, d5",
                "vst1.16 {{d16, d17, d18, d19}}, [{o}]!",
                "add {r}, {r}, #16",
                "subs {k}, {k}, #1",
                "bne 2b",
                r = inout(reg) row.as_ptr().add(1) => _,
                u = inout(reg) up.as_ptr().add(1) => _,
                dn = inout(reg) down.as_ptr().add(1) => _,
                o = inout(reg) out.as_mut_ptr().add(1) => _,
                k = inout(reg) blocks => _,
                t = out(reg) _,
                // `d` clobbers: a `q` clobber does not mark the aliased
                // `d`/`s` registers on this target.
                out("d0") _, out("d1") _, out("d2") _, out("d3") _,
                out("d4") _, out("d5") _, out("d6") _, out("d7") _,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _,
                options(nostack),
            );
        }
    }
    for x in 1 + 16 * blocks..width - 1 {
        out[x] = u16::from(row[x + 1].abs_diff(row[x - 1])) + u16::from(down[x].abs_diff(up[x]));
    }
}

/// [`super::scalar::textureless_row`]: the column sums eight a step, then
/// the marks eight a step.
pub(super) fn textureless_row(
    rows: [&[u16]; 5],
    columns: &mut [u16],
    limit: u16,
    out: &mut [bool],
) -> usize {
    let width = out.len();
    assert!(columns.len() >= width && rows.iter().all(|r| r.len() >= width));
    let blocks = width / 8;
    if blocks > 0 {
        // SAFETY: NEON is present (checked by the caller); block `i` reads
        // `rows[_][8i..8i + 8]` and writes `columns[8i..8i + 8]`, inside
        // the slices since `8 * blocks <= width`.
        unsafe {
            asm!(
                ".fpu neon",
                "2:",
                "vld1.16 {{d0, d1}}, [{r0}]!",
                "vld1.16 {{d2, d3}}, [{r1}]!",
                "vld1.16 {{d4, d5}}, [{r2}]!",
                "vld1.16 {{d6, d7}}, [{r3}]!",
                "vld1.16 {{d8, d9}}, [{r4}]!",
                "vadd.i16 q0, q0, q1",
                "vadd.i16 q2, q2, q3",
                "vadd.i16 q0, q0, q2",
                "vadd.i16 q0, q0, q4",
                "vst1.16 {{d0, d1}}, [{c}]!",
                "subs {k}, {k}, #1",
                "bne 2b",
                r0 = inout(reg) rows[0].as_ptr() => _,
                r1 = inout(reg) rows[1].as_ptr() => _,
                r2 = inout(reg) rows[2].as_ptr() => _,
                r3 = inout(reg) rows[3].as_ptr() => _,
                r4 = inout(reg) rows[4].as_ptr() => _,
                c = inout(reg) columns.as_mut_ptr() => _,
                k = inout(reg) blocks => _,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _,
                out("d5") _, out("d6") _, out("d7") _, out("d8") _, out("d9") _,
                options(nostack),
            );
        }
    }
    for x in 8 * blocks..width {
        columns[x] = rows[0][x] + rows[1][x] + rows[2][x] + rows[3][x] + rows[4][x];
    }
    if width < 5 {
        return 0;
    }
    // Mark blocks at `x = 2 + 8i` while `x + 10 <= width`.
    let marks = if width >= 12 { (width - 12) / 8 + 1 } else { 0 };
    let mut count = 0usize;
    if marks > 0 {
        let counted: u32;
        // SAFETY: NEON is present; block `i` reads `columns[8i..8i + 12]`
        // and writes `out[8i + 2..8i + 10]` (`bool` holds 0 or 1), inside
        // both since `8 * marks + 4 <= width`.
        unsafe {
            asm!(
                ".fpu neon",
                "vdup.16 q12, {limit}",
                "vmov.i8 d10, #1",
                "vmov.i32 d26, #0",
                "2:",
                "vld1.16 {{d0, d1}}, [{c}]",
                "add {t}, {c}, #2",
                "vld1.16 {{d2, d3}}, [{t}]",
                "add {t}, {c}, #4",
                "vld1.16 {{d4, d5}}, [{t}]",
                "add {t}, {c}, #6",
                "vld1.16 {{d6, d7}}, [{t}]",
                "add {t}, {c}, #8",
                "vld1.16 {{d8, d9}}, [{t}]",
                "vadd.i16 q0, q0, q1",
                "vadd.i16 q2, q2, q3",
                "vadd.i16 q0, q0, q2",
                "vadd.i16 q0, q0, q4",
                "vclt.u16 q0, q0, q12",
                "vmovn.i16 d11, q0",
                "vand d11, d11, d10",
                "vst1.8 {{d11}}, [{o}]!",
                "vpaddl.u8 d11, d11",
                "vpadal.u16 d26, d11",
                "add {c}, {c}, #16",
                "subs {k}, {k}, #1",
                "bne 2b",
                "vpaddl.u32 d26, d26",
                "vmov.32 {limit}, d26[0]",
                c = inout(reg) columns.as_ptr() => _,
                o = inout(reg) out.as_mut_ptr().add(2) => _,
                k = inout(reg) marks => _,
                // The limit's register returns the count.
                limit = inout(reg) u32::from(limit) => counted,
                t = out(reg) _,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _,
                out("d5") _, out("d6") _, out("d7") _, out("d8") _, out("d9") _,
                out("d10") _, out("d11") _, out("d24") _, out("d25") _, out("d26") _,
                options(nostack),
            );
        }
        count = counted as usize;
    }
    for x in 2 + 8 * marks..width - 2 {
        let sum: u16 = columns[x - 2..x + 3].iter().sum();
        if sum < limit {
            out[x] = true;
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::super::scalar;

    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }

    /// The ARMv7 gradient and textureless rows against the scalar rows,
    /// over random rows of every width up to 70 (both sides of each block
    /// size and tail) and random limits, through the dispatching rows (the
    /// scalar rows without NEON).
    #[test]
    fn armv7_fill_rows_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.depth.fill_planes",
            daedalus_accel::Backend::Neon32,
            || {
                let mut state = 7u64;
                for width in 3..70 {
                    for round in 0..8 {
                        let flat = round % 2 == 0;
                        let lines: [Vec<u8>; 3] = core::array::from_fn(|_| {
                            (0..width)
                                .map(|_| {
                                    let v = next(&mut state) as u8;
                                    if flat { 100 + v % 3 } else { v }
                                })
                                .collect()
                        });
                        let lines = [&lines[0][..], &lines[1][..], &lines[2][..]];
                        let (mut want, mut got) = (vec![7u16; width], vec![7u16; width]);
                        scalar::gradient_row(lines, &mut want);
                        super::super::gradient_row(lines, &mut got);
                        assert_eq!(want, got, "gradient width {width}");
                        if width < 5 {
                            continue;
                        }
                        let rows: [Vec<u16>; 5] = core::array::from_fn(|_| {
                            (0..width)
                                .map(|_| (next(&mut state) % 511) as u16)
                                .collect()
                        });
                        let rows = [
                            &rows[0][..],
                            &rows[1][..],
                            &rows[2][..],
                            &rows[3][..],
                            &rows[4][..],
                        ];
                        let limit = (next(&mut state) % 12752) as u16;
                        let (mut cw, mut cg) = (vec![0u16; width], vec![0u16; width]);
                        let (mut ow, mut og) = (vec![false; width], vec![false; width]);
                        let nw = scalar::textureless_row(rows, &mut cw, limit, &mut ow);
                        let ng = super::super::textureless_row(rows, &mut cg, limit, &mut og);
                        assert_eq!(
                            (nw, &ow, &cw),
                            (ng, &og, &cg),
                            "textureless width {width} limit {limit}"
                        );
                    }
                }
            },
        );
    }
}
