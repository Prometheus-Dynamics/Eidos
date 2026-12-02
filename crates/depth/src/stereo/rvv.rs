#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The stereo matchers' row kernels in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`;
//! without V the scalar code runs). Written, untested on board.
//!
//! Block matching (`StereoBM`): the x-Sobel pre-filter (the row-pair
//! gradients in 16 bits, clipped and shifted by `cap`) and the per-column
//! SAD rows (`|l - r|` against one broadcast left pixel for the run of
//! disparities, widened to the `u32` column sums). Semi-global block
//! matching (`StereoSGBM`): the sampling-insensitive (BT) pixel costs (the two
//! one-sided distances as saturating byte differences, shifted and widened
//! into the `u16` costs), the horizontal block sums and the vertical
//! running cost rows (wrapping `u16` adds, as the scalar `wrapping_*`).
//! Integer work throughout, so every value is the scalar one. The running
//! block sums along the row, the disparity choice, the speckle filter and
//! the left-right check stay scalar.

use alloc::vec::Vec;
use core::arch::asm;
use eidos_frame::BorrowedLuma;

pub(super) use eidos_frame::rvv::available;

/// `prefilter_xsobel` (see `super::bm`); `false` without V.
pub(super) fn prefilter_xsobel(image: BorrowedLuma<'_>, cap: i32, out: &mut Vec<u8>) -> bool {
    if !available() {
        return false;
    }
    let (width, height) = (image.width(), image.height());
    out.clear();
    out.resize(width * height, cap as u8);
    if width < 3 {
        return true;
    }
    let mut y = 0;
    while y + 1 < height {
        let r1 = image.line(y);
        let r0 = if y > 0 {
            image.line(y - 1)
        } else {
            image.line(1)
        };
        let r2 = image.line(y + 1);
        let r3 = if y + 2 < height {
            image.line(y + 2)
        } else {
            r1
        };
        let (top, bottom) = out[y * width..(y + 2) * width].split_at_mut(width);
        // SAFETY: V is present; every row holds `width` bytes, and lane `x`
        // reads `x - 1` and `x + 1` for `x` in `1..width - 1`.
        unsafe {
            xsobel_loop(
                [r0.as_ptr(), r1.as_ptr(), r2.as_ptr(), r3.as_ptr()],
                top.as_mut_ptr().add(1),
                bottom.as_mut_ptr().add(1),
                width - 2,
                cap as usize,
            )
        };
        y += 2;
    }
    true
}

#[inline(never)]
unsafe fn xsobel_loop(rows: [*const u8; 4], top: *mut u8, bottom: *mut u8, n: usize, cap: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "neg {ncap}, {cap}",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "addi {t}, {r0}, 2",
        "vle8.v v2, ({t})",
        "vle8.v v3, ({r0})",
        "vwsubu.vv v8, v2, v3",
        "addi {t}, {r1}, 2",
        "vle8.v v2, ({t})",
        "vle8.v v3, ({r1})",
        "vwsubu.vv v10, v2, v3",
        "addi {t}, {r2}, 2",
        "vle8.v v2, ({t})",
        "vle8.v v3, ({r2})",
        "vwsubu.vv v12, v2, v3",
        "addi {t}, {r3}, 2",
        "vle8.v v2, ({t})",
        "vle8.v v3, ({r3})",
        "vwsubu.vv v14, v2, v3",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        // top = d0 + 2 d1 + d2, bottom = d1 + 2 d2 + d3.
        "vadd.vv v16, v8, v12",
        "vsll.vi v20, v10, 1",
        "vadd.vv v16, v16, v20",
        "vadd.vv v18, v10, v14",
        "vsll.vi v20, v12, 1",
        "vadd.vv v18, v18, v20",
        "vmax.vx v16, v16, {ncap}",
        "vmin.vx v16, v16, {cap}",
        "vadd.vx v16, v16, {cap}",
        "vmax.vx v18, v18, {ncap}",
        "vmin.vx v18, v18, {cap}",
        "vadd.vx v18, v18, {cap}",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v4, v16, 0",
        "vnsrl.wi v5, v18, 0",
        "vse8.v v4, ({top})",
        "vse8.v v5, ({bottom})",
        "add {r0}, {r0}, {vl}",
        "add {r1}, {r1}, {vl}",
        "add {r2}, {r2}, {vl}",
        "add {r3}, {r3}, {vl}",
        "add {top}, {top}, {vl}",
        "add {bottom}, {bottom}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        ncap = out(reg) _,
        n = inout(reg) n => _,
        r0 = inout(reg) rows[0] => _,
        r1 = inout(reg) rows[1] => _,
        r2 = inout(reg) rows[2] => _,
        r3 = inout(reg) rows[3] => _,
        top = inout(reg) top => _,
        bottom = inout(reg) bottom => _,
        cap = in(reg) cap,
        options(nostack),
    );
}

/// One row of the block matcher's column sums (`add_row` in `super::bm`):
/// for column `i` (image column `x0 + i`) the texture `|l - cap|` and, per
/// disparity, `|l - r|` against the reversed right row from
/// `width - 1 - x + min_d`, added (`sign`) or subtracted. `false` without V.
#[allow(clippy::too_many_arguments)]
pub(super) fn column_row(
    columns: &mut [u16],
    texture: &mut [u32],
    lrow: &[u8],
    rrow: &[u8],
    (x0, cols, ndisp): (usize, usize, usize),
    (width, min_d, cap): (usize, usize, i32),
    sign: bool,
) -> bool {
    if !available() {
        return false;
    }
    assert!(columns.len() >= cols * ndisp && texture.len() >= cols);
    for i in 0..cols {
        let x = x0 + i;
        let lv = i32::from(lrow[x]);
        let t = (lv - cap).unsigned_abs();
        let start = width - 1 - x + min_d;
        let right = &rrow[start..start + ndisp];
        let column = &mut columns[i * ndisp..(i + 1) * ndisp];
        if sign {
            texture[i] += t;
        } else {
            texture[i] -= t;
        }
        if ndisp != 0 {
            // SAFETY: V is present; `right` and `column` hold `ndisp` lanes.
            unsafe {
                column_loop(
                    column.as_mut_ptr(),
                    right.as_ptr(),
                    ndisp,
                    lv as usize,
                    usize::from(sign),
                )
            };
        }
    }
    true
}

#[inline(never)]
unsafe fn column_loop(column: *mut u16, right: *const u8, n: usize, lv: usize, add: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vle8.v v2, ({right})",
        "vmaxu.vx v3, v2, {lv}",
        "vminu.vx v2, v2, {lv}",
        "vsub.vv v2, v3, v2",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vzext.vf2 v8, v2",
        "vle16.v v12, ({column})",
        "beqz {add}, 3f",
        "vadd.vv v12, v12, v8",
        "j 4f",
        "3:",
        "vsub.vv v12, v12, v8",
        "4:",
        "vse16.v v12, ({column})",
        "add {right}, {right}, {vl}",
        "slli {t}, {vl}, 1",
        "add {column}, {column}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        column = inout(reg) column => _,
        right = inout(reg) right => _,
        lv = in(reg) lv,
        add = in(reg) add,
        options(nostack),
    );
}

/// The sampling-insensitive (BT) costs of one left pixel (`u`, its bounds `u0`,
/// `u1`) against the right run `v` with bounds `v0`, `v1`:
/// `costs[k] += min(max(u - v1, v0 - u, 0), max(v - u1, u0 - v, 0)) >> shift`.
/// `false` without V.
#[allow(clippy::too_many_arguments)]
pub(super) fn bt_costs(
    costs: &mut [u16],
    v: &[u8],
    v0: &[u8],
    v1: &[u8],
    (u, u0, u1): (i32, i32, i32),
    shift: u32,
) -> bool {
    if !available() {
        return false;
    }
    let n = costs.len();
    assert!(v.len() >= n && v0.len() >= n && v1.len() >= n);
    if n != 0 {
        // SAFETY: V is present; every slice holds `n` lanes.
        unsafe {
            bt_loop(
                costs.as_mut_ptr(),
                [v.as_ptr(), v0.as_ptr(), v1.as_ptr()],
                n,
                [u as usize, u0 as usize, u1 as usize],
                shift as usize,
            )
        };
    }
    true
}

#[inline(never)]
unsafe fn bt_loop(costs: *mut u16, v: [*const u8; 3], n: usize, u: [usize; 3], shift: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vle8.v v2, ({v})",
        "vle8.v v3, ({v0})",
        "vle8.v v4, ({v1})",
        // c0 = max(u - min(u, v1), v0 -sat u).
        "vminu.vx v5, v4, {u}",
        "vrsub.vx v5, v5, {u}",
        "vssubu.vx v6, v3, {u}",
        "vmaxu.vv v5, v5, v6",
        // c1 = max(v -sat u1, u0 - min(u0, v)).
        "vssubu.vx v6, v2, {u1}",
        "vminu.vx v7, v2, {u0}",
        "vrsub.vx v7, v7, {u0}",
        "vmaxu.vv v6, v6, v7",
        "vminu.vv v5, v5, v6",
        "vsrl.vx v5, v5, {shift}",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vle16.v v8, ({costs})",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vwaddu.wv v8, v8, v5",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vse16.v v8, ({costs})",
        "add {v}, {v}, {vl}",
        "add {v0}, {v0}, {vl}",
        "add {v1}, {v1}, {vl}",
        "slli {t}, {vl}, 1",
        "add {costs}, {costs}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        costs = inout(reg) costs => _,
        v = inout(reg) v[0] => _,
        v0 = inout(reg) v[1] => _,
        v1 = inout(reg) v[2] => _,
        u = in(reg) u[0],
        u0 = in(reg) u[1],
        u1 = in(reg) u[2],
        shift = in(reg) shift,
        options(nostack),
    );
}

/// `dst[i] = dst[i] + src[i] * scale`, wrapping in `u16`.
pub(super) fn axpy_u16(dst: &mut [u16], src: &[u16], scale: u16) {
    let n = dst.len();
    assert!(src.len() >= n);
    if n != 0 {
        // SAFETY: V is present (checked by the caller); both hold `n` lanes.
        unsafe { axpy_loop(dst.as_mut_ptr(), src.as_ptr(), n, usize::from(scale)) };
    }
}

/// `buf[dst + i] = buf[prev + i] + add[i] - sub[i]` for `i < n`, wrapping
/// in `u16` (`prev` may be `dst`).
pub(super) fn add_sub_u16_at(
    buf: &mut [u16],
    dst: usize,
    prev: usize,
    add: &[u16],
    sub: &[u16],
    n: usize,
) {
    assert!(dst + n <= buf.len() && prev + n <= buf.len() && add.len() >= n && sub.len() >= n);
    assert!(
        prev == dst || prev + n <= dst || dst + n <= prev,
        "rows do not overlap"
    );
    if n != 0 {
        let base = buf.as_mut_ptr();
        // SAFETY: V is present (checked by the caller); both rows of `buf`
        // and the two sources hold `n` lanes, and the rows are equal or
        // disjoint, so each lane reads before it writes its own element.
        unsafe { add_sub_loop(base.add(dst), base.add(prev), add.as_ptr(), sub.as_ptr(), n) };
    }
}

/// `super::sgbm`'s `horizontal_sums`; `false` without V.
pub(super) fn horizontal_sums(
    pixel: &[u16],
    hsum: &mut [u16],
    width1: usize,
    labels: usize,
    half: usize,
) -> bool {
    if !available() {
        return false;
    }
    if labels == 0 || width1 == 0 {
        return true;
    }
    hsum[..labels].fill(0);
    axpy_u16(&mut hsum[..labels], &pixel[..labels], half as u16 + 1);
    for x in 1..=half {
        let at = x.min(width1 - 1) * labels;
        axpy_u16(&mut hsum[..labels], &pixel[at..at + labels], 1);
    }
    for x in 1..width1 {
        let add = &pixel[(x + half).min(width1 - 1) * labels..][..labels];
        let sub = &pixel[x.saturating_sub(half + 1) * labels..][..labels];
        add_sub_u16_at(hsum, x * labels, (x - 1) * labels, add, sub, labels);
    }
    true
}

#[inline(never)]
unsafe fn axpy_loop(dst: *mut u16, src: *const u16, n: usize, scale: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m4, ta, ma",
        "vle16.v v8, ({dst})",
        "vle16.v v12, ({src})",
        "vmacc.vx v8, {scale}, v12",
        "vse16.v v8, ({dst})",
        "slli {t}, {vl}, 1",
        "add {dst}, {dst}, {t}",
        "add {src}, {src}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        dst = inout(reg) dst => _,
        src = inout(reg) src => _,
        scale = in(reg) scale,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn add_sub_loop(
    dst: *mut u16,
    prev: *const u16,
    add: *const u16,
    sub: *const u16,
    n: usize,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e16, m4, ta, ma",
        "vle16.v v8, ({prev})",
        "vle16.v v12, ({add})",
        "vle16.v v16, ({sub})",
        "vadd.vv v8, v8, v12",
        "vsub.vv v8, v8, v16",
        "vse16.v v8, ({dst})",
        "slli {t}, {vl}, 1",
        "add {dst}, {dst}, {t}",
        "add {prev}, {prev}, {t}",
        "add {add}, {add}, {t}",
        "add {sub}, {sub}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        dst = inout(reg) dst => _,
        prev = inout(reg) prev => _,
        add = inout(reg) add => _,
        sub = inout(reg) sub => _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    fn bytes(seed: u64, n: usize) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|i| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                match i % 13 {
                    0 => 0,
                    1 => 255,
                    _ => state as u8,
                }
            })
            .collect()
    }

    fn widths() -> impl Iterator<Item = usize> {
        (0..=70).chain([95, 127, 128, 129, 255, 257, 513])
    }

    /// The scalar `prefilter_xsobel` (the shared one dispatches here).
    fn scalar_xsobel(image: BorrowedLuma<'_>, cap: i32) -> Vec<u8> {
        let clip = |v: i32| (v.clamp(-cap, cap) + cap) as u8;
        let (width, height) = (image.width(), image.height());
        let mut out = vec![cap as u8; width * height];
        let mut y = 0;
        while y + 1 < height {
            let r1 = image.line(y);
            let r0 = if y > 0 {
                image.line(y - 1)
            } else {
                image.line(1)
            };
            let r2 = image.line(y + 1);
            let r3 = if y + 2 < height {
                image.line(y + 2)
            } else {
                r1
            };
            for x in 1..width.saturating_sub(1) {
                let g = |r: &[u8]| i32::from(r[x + 1]) - i32::from(r[x - 1]);
                let (d0, d1, d2, d3) = (g(r0), g(r1), g(r2), g(r3));
                out[y * width + x] = clip(d0 + 2 * d1 + d2);
                out[(y + 1) * width + x] = clip(d1 + 2 * d2 + d3);
            }
            y += 2;
        }
        out
    }

    #[test]
    fn rvv_block_matching_rows_match_scalar() {
        crate::accel::conform(
            "eidos.depth.stereo_block_matching",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
                for width in widths().filter(|&w| w >= 1) {
                    for height in [2usize, 3, 5] {
                        let data = bytes(width as u64 * 7 + height as u64, width * height);
                        let image = BorrowedLuma::tight_grey(&data, width, height).expect("image");
                        for cap in [1, 31, 63] {
                            let mut got = vec![9u8; 3];
                            assert!(prefilter_xsobel(image.as_borrowed(), cap, &mut got));
                            if width >= 3 {
                                assert_eq!(
                                    got,
                                    scalar_xsobel(image.as_borrowed(), cap),
                                    "xsobel w {width} h {height} cap {cap}"
                                );
                            }
                        }
                    }
                    // Column rows: `ndisp` = width, every column.
                    let ndisp = width;
                    let cols = 3usize;
                    let row_w = cols + ndisp + 4;
                    let lrow = bytes(width as u64 + 1, row_w);
                    let rrow = bytes(width as u64 + 2, row_w + ndisp);
                    let (x0, min_d, cap) = (2usize, 1usize, 31i32);
                    let start_cols: Vec<u16> =
                        (0..cols * ndisp).map(|i| (1000 + i * 3) as u16).collect();
                    let start_tex: Vec<u32> = (0..cols).map(|i| 500 + i as u32).collect();
                    for sign in [true, false] {
                        let (mut want_c, mut want_t) = (start_cols.clone(), start_tex.clone());
                        for i in 0..cols {
                            let x = x0 + i;
                            let lv = i32::from(lrow[x]);
                            let t = (lv - cap).unsigned_abs();
                            let start = row_w - 1 - x + min_d;
                            for k in 0..ndisp {
                                let d = u16::from(lrow[x].abs_diff(rrow[start + k]));
                                let c = &mut want_c[i * ndisp + k];
                                *c = if sign {
                                    c.wrapping_add(d)
                                } else {
                                    c.wrapping_sub(d)
                                };
                            }
                            want_t[i] = if sign { want_t[i] + t } else { want_t[i] - t };
                        }
                        let (mut got_c, mut got_t) = (start_cols.clone(), start_tex.clone());
                        assert!(column_row(
                            &mut got_c,
                            &mut got_t,
                            &lrow,
                            &rrow,
                            (x0, cols, ndisp),
                            (row_w, min_d, cap),
                            sign
                        ));
                        assert_eq!(
                            (got_c, got_t),
                            (want_c, want_t),
                            "columns ndisp {ndisp} sign {sign}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_sgbm_rows_match_scalar() {
        crate::accel::conform(
            "eidos.depth.stereo_sgbm",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
                for n in widths() {
                    let (v, v0, v1) = (
                        bytes(n as u64 + 3, n),
                        bytes(n as u64 + 4, n),
                        bytes(n as u64 + 5, n),
                    );
                    let base: Vec<u16> = (0..n).map(|i| (i * 2311) as u16).collect();
                    for &(u, u0, u1) in &[
                        (0, 0, 0),
                        (255, 255, 255),
                        (128, 100, 200),
                        (7, 3, 9),
                        (200, 199, 250),
                    ] {
                        for shift in [0u32, 2] {
                            let want: Vec<u16> = (0..n)
                                .map(|k| {
                                    let (v, v0, v1) =
                                        (i32::from(v[k]), i32::from(v0[k]), i32::from(v1[k]));
                                    let c0 = (u - v1).max(v0 - u).max(0);
                                    let c1 = (v - u1).max(u0 - v).max(0);
                                    base[k].wrapping_add((c0.min(c1) >> shift) as u16)
                                })
                                .collect();
                            let mut got = base.clone();
                            assert!(bt_costs(&mut got, &v, &v0, &v1, (u, u0, u1), shift));
                            assert_eq!(got, want, "bt n {n} u {u} shift {shift}");
                        }
                    }
                    // Horizontal sums over `width1` columns of `labels` = n.
                    let labels = n.max(1);
                    for (width1, half) in [(1usize, 2usize), (5, 1), (9, 3), (4, 5)] {
                        let pixel: Vec<u16> = (0..width1 * labels)
                            .map(|i| (i * 40503 + 17) as u16)
                            .collect();
                        let mut want = vec![0u16; width1 * labels];
                        for d in 0..labels {
                            let mut sum = pixel[d].wrapping_mul(half as u16 + 1);
                            for x in 1..=half {
                                sum = sum.wrapping_add(pixel[x.min(width1 - 1) * labels + d]);
                            }
                            want[d] = sum;
                        }
                        for x in 1..width1 {
                            for d in 0..labels {
                                let a = pixel[(x + half).min(width1 - 1) * labels + d];
                                let b = pixel[x.saturating_sub(half + 1) * labels + d];
                                want[x * labels + d] =
                                    want[(x - 1) * labels + d].wrapping_add(a).wrapping_sub(b);
                            }
                        }
                        let mut got = vec![7u16; width1 * labels];
                        assert!(horizontal_sums(&pixel, &mut got, width1, labels, half));
                        assert_eq!(
                            got, want,
                            "hsum labels {labels} width1 {width1} half {half}"
                        );
                    }
                    // The cost rows: scaled add, in-place and two-row add-sub.
                    let add: Vec<u16> = (0..n).map(|i| (i * 977 + 65000) as u16).collect();
                    let sub: Vec<u16> = (0..n).map(|i| (i * 13 + 3) as u16).collect();
                    let mut buf: Vec<u16> = (0..3 * n).map(|i| (i * 7919) as u16).collect();
                    let mut want = buf.clone();
                    for i in 0..n {
                        want[i] = want[i].wrapping_add(add[i].wrapping_mul(9));
                    }
                    axpy_u16(&mut buf[..n], &add, 9);
                    for i in 0..n {
                        want[n + i] = want[n + i].wrapping_add(add[i]).wrapping_sub(sub[i]);
                        want[2 * n + i] = want[n + i].wrapping_add(sub[i]).wrapping_sub(add[i]);
                    }
                    add_sub_u16_at(&mut buf, n, n, &add, &sub, n);
                    add_sub_u16_at(&mut buf, 2 * n, n, &sub, &add, n);
                    assert_eq!(buf, want, "cost rows n {n}");
                }
            },
        );
    }
}
