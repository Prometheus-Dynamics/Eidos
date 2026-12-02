#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The stereo matchers' row kernels in NEON (opt-in `neon` feature). Written,
//! untested on board.
//!
//! Block matching (`StereoBM`): the x-Sobel pre-filter (the row-pair
//! gradients in 16 bits, clipped and shifted by `cap`) and the per-column
//! SAD rows (`|l - r|` against one broadcast left pixel for the run of
//! disparities, widened to the `u32` column sums). Semi-global block
//! matching (`StereoSGBM`): the sampling-insensitive (BT) pixel costs (the
//! two one-sided distances as saturating byte differences, shifted and
//! widened into the `u16` costs), the horizontal block sums and the vertical
//! running cost rows (wrapping `u16` adds, as the scalar `wrapping_*`).
//! Integer work throughout, so every value is the scalar one. The running
//! block sums along the row, the disparity choice, the speckle filter and
//! the left-right check stay scalar.

use alloc::vec::Vec;
use core::arch::aarch64::*;
use eidos_frame::BorrowedLuma;

/// NEON is baseline on AArch64.
#[inline(always)]
pub(super) fn available() -> bool {
    true
}

/// `prefilter_xsobel` (see `super::bm`).
pub(super) fn prefilter_xsobel(image: BorrowedLuma<'_>, cap: i32, out: &mut Vec<u8>) -> bool {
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
        // SAFETY: NEON is baseline on AArch64; every row holds `width` bytes, and lane `x`
        // reads `x - 1` and `x + 1` for `x` in `1..width - 1`.
        unsafe {
            xsobel_loop(
                [r0.as_ptr(), r1.as_ptr(), r2.as_ptr(), r3.as_ptr()],
                top.as_mut_ptr().add(1),
                bottom.as_mut_ptr().add(1),
                width - 2,
                cap as i16,
            )
        };
        y += 2;
    }
    true
}

/// One row of the block matcher's column sums (`add_row` in `super::bm`):
/// for column `i` (image column `x0 + i`) the texture `|l - cap|` and, per
/// disparity, `|l - r|` against the reversed right row from
/// `width - 1 - x + min_d`, added (`sign`) or subtracted.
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
            // SAFETY: NEON is baseline on AArch64; `right` and `column` hold `ndisp` lanes.
            unsafe { column_loop(column.as_mut_ptr(), right.as_ptr(), ndisp, lv as u8, sign) };
        }
    }
    true
}

/// Slides `running[k] = running[k] + u32::from(add[k]) - u32::from(sub[k])`.
pub(super) fn running_slide(running: &mut [u32], add: &[u16], sub: &[u16]) -> bool {
    let n = running.len();
    assert!(add.len() >= n && sub.len() >= n);
    if n != 0 {
        // SAFETY: NEON is baseline on AArch64; all three slices hold `n` elements.
        unsafe { running_slide_loop(running.as_mut_ptr(), add.as_ptr(), sub.as_ptr(), n) };
    }
    true
}

/// The sampling-insensitive (BT) costs of one left pixel (`u`, its bounds `u0`,
/// `u1`) against the right run `v` with bounds `v0`, `v1`:
/// `costs[k] += min(max(u - v1, v0 - u, 0), max(v - u1, u0 - v, 0)) >> shift`.
///
#[allow(clippy::too_many_arguments)]
pub(super) fn bt_costs(
    costs: &mut [u16],
    v: &[u8],
    v0: &[u8],
    v1: &[u8],
    (u, u0, u1): (i32, i32, i32),
    shift: u32,
) -> bool {
    let n = costs.len();
    assert!(v.len() >= n && v0.len() >= n && v1.len() >= n);
    if n != 0 {
        // SAFETY: NEON is baseline on AArch64; every slice holds `n` lanes.
        unsafe {
            bt_loop(
                costs.as_mut_ptr(),
                [v.as_ptr(), v0.as_ptr(), v1.as_ptr()],
                n,
                [u as u8, u0 as u8, u1 as u8],
                shift,
            )
        };
    }
    true
}

/// `dst[i] = dst[i] + src[i] * scale`, wrapping in `u16`.
pub(super) fn axpy_u16(dst: &mut [u16], src: &[u16], scale: u16) {
    let n = dst.len();
    assert!(src.len() >= n);
    if n != 0 {
        // SAFETY: NEON is baseline on AArch64; both hold `n` lanes.
        unsafe { axpy_loop(dst.as_mut_ptr(), src.as_ptr(), n, scale) };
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
        // SAFETY: NEON is baseline on AArch64; both rows of `buf`
        // and the two sources hold `n` lanes, and the rows are equal or
        // disjoint, so each lane reads before it writes its own element.
        unsafe { add_sub_loop(base.add(dst), base.add(prev), add.as_ptr(), sub.as_ptr(), n) };
    }
}

/// `super::sgbm`'s `horizontal_sums`.
pub(super) fn horizontal_sums(
    pixel: &[u16],
    hsum: &mut [u16],
    width1: usize,
    labels: usize,
    half: usize,
) -> bool {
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

// ---------------------------------------------------------------- lanes

#[target_feature(enable = "neon")]
unsafe fn xsobel_loop(rows: [*const u8; 4], top: *mut u8, bottom: *mut u8, n: usize, cap: i16) {
    let (hi8, lo8) = (vdupq_n_s16(cap), vdupq_n_s16(-cap));
    let diff = |p: *const u8| vreinterpretq_s16_u16(vsubl_u8(vld1_u8(p.add(2)), vld1_u8(p)));
    let mut i = 0usize;
    while i + 8 <= n {
        let d0 = diff(rows[0].add(i));
        let d1 = diff(rows[1].add(i));
        let d2 = diff(rows[2].add(i));
        let d3 = diff(rows[3].add(i));
        // top = d0 + 2 d1 + d2, bottom = d1 + 2 d2 + d3.
        let t = vaddq_s16(vaddq_s16(d0, d2), vshlq_n_s16::<1>(d1));
        let b = vaddq_s16(vaddq_s16(d1, d3), vshlq_n_s16::<1>(d2));
        let t = vaddq_s16(vminq_s16(vmaxq_s16(t, lo8), hi8), hi8);
        let b = vaddq_s16(vminq_s16(vmaxq_s16(b, lo8), hi8), hi8);
        vst1_u8(top.add(i), vmovn_u16(vreinterpretq_u16_s16(t)));
        vst1_u8(bottom.add(i), vmovn_u16(vreinterpretq_u16_s16(b)));
        i += 8;
    }
    let cap = i32::from(cap);
    while i < n {
        let d = |p: *const u8| i32::from(*p.add(i + 2)) - i32::from(*p.add(i));
        let (d0, d1, d2, d3) = (d(rows[0]), d(rows[1]), d(rows[2]), d(rows[3]));
        *top.add(i) = ((d0 + 2 * d1 + d2).clamp(-cap, cap) + cap) as u8;
        *bottom.add(i) = ((d1 + 2 * d2 + d3).clamp(-cap, cap) + cap) as u8;
        i += 1;
    }
}

#[target_feature(enable = "neon")]
unsafe fn column_loop(column: *mut u16, right: *const u8, n: usize, lv: u8, add: bool) {
    let left = vdupq_n_u8(lv);
    let mut i = 0usize;
    if add {
        while i + 16 <= n {
            let sad = vabdq_u8(vld1q_u8(right.add(i)), left);
            let at0 = column.add(i);
            let at1 = column.add(i + 8);
            vst1q_u16(at0, vaddw_u8(vld1q_u16(at0), vget_low_u8(sad)));
            vst1q_u16(at1, vaddw_high_u8(vld1q_u16(at1), sad));
            i += 16;
        }
    } else {
        while i + 16 <= n {
            let sad = vabdq_u8(vld1q_u8(right.add(i)), left);
            let at0 = column.add(i);
            let at1 = column.add(i + 8);
            vst1q_u16(at0, vsubw_u8(vld1q_u16(at0), vget_low_u8(sad)));
            vst1q_u16(at1, vsubw_high_u8(vld1q_u16(at1), sad));
            i += 16;
        }
    }
    while i < n {
        let sad = u16::from((*right.add(i)).abs_diff(lv));
        let at = column.add(i);
        *at = if add {
            (*at).wrapping_add(sad)
        } else {
            (*at).wrapping_sub(sad)
        };
        i += 1;
    }
}

#[target_feature(enable = "neon")]
unsafe fn running_slide_loop(running: *mut u32, add: *const u16, sub: *const u16, n: usize) {
    let mut i = 0usize;
    while i + 8 <= n {
        let a = vld1q_u16(add.add(i));
        let s = vld1q_u16(sub.add(i));
        let r0 = vld1q_u32(running.add(i));
        let r1 = vld1q_u32(running.add(i + 4));
        let n0 = vsubw_u16(vaddw_u16(r0, vget_low_u16(a)), vget_low_u16(s));
        let n1 = vsubw_high_u16(vaddw_high_u16(r1, a), s);
        vst1q_u32(running.add(i), n0);
        vst1q_u32(running.add(i + 4), n1);
        i += 8;
    }
    while i < n {
        let at = running.add(i);
        *at = (*at)
            .wrapping_add(u32::from(*add.add(i)))
            .wrapping_sub(u32::from(*sub.add(i)));
        i += 1;
    }
}

#[target_feature(enable = "neon")]
unsafe fn bt_loop(costs: *mut u16, v: [*const u8; 3], n: usize, u: [u8; 3], shift: u32) {
    let [ul, ul0, ul1] = u;
    let (uq, u0q, u1q) = (vdupq_n_u8(ul), vdupq_n_u8(ul0), vdupq_n_u8(ul1));
    let shift_lanes = vdupq_n_s8(-(shift as i8));
    let mut i = 0usize;
    while i + 16 <= n {
        let (a, a0, a1) = (
            vld1q_u8(v[0].add(i)),
            vld1q_u8(v[1].add(i)),
            vld1q_u8(v[2].add(i)),
        );
        let c0 = vmaxq_u8(vqsubq_u8(uq, a1), vqsubq_u8(a0, uq));
        let c1 = vmaxq_u8(vqsubq_u8(a, u1q), vqsubq_u8(u0q, a));
        let cost = vshlq_u8(vminq_u8(c0, c1), shift_lanes);
        let at = costs.add(i);
        vst1q_u16(at, vaddw_u8(vld1q_u16(at), vget_low_u8(cost)));
        let at = costs.add(i + 8);
        vst1q_u16(at, vaddw_u8(vld1q_u16(at), vget_high_u8(cost)));
        i += 16;
    }
    while i < n {
        let (a, a0, a1) = (*v[0].add(i), *v[1].add(i), *v[2].add(i));
        let c0 = ul.saturating_sub(a1).max(a0.saturating_sub(ul));
        let c1 = a.saturating_sub(ul1).max(ul0.saturating_sub(a));
        let at = costs.add(i);
        *at = (*at).wrapping_add(u16::from(c0.min(c1) >> shift));
        i += 1;
    }
}

#[target_feature(enable = "neon")]
unsafe fn axpy_loop(dst: *mut u16, src: *const u16, n: usize, scale: u16) {
    let mut i = 0usize;
    while i + 8 <= n {
        let at = dst.add(i);
        vst1q_u16(at, vmlaq_n_u16(vld1q_u16(at), vld1q_u16(src.add(i)), scale));
        i += 8;
    }
    while i < n {
        let at = dst.add(i);
        *at = (*at).wrapping_add((*src.add(i)).wrapping_mul(scale));
        i += 1;
    }
}

#[target_feature(enable = "neon")]
unsafe fn add_sub_loop(
    dst: *mut u16,
    prev: *const u16,
    add: *const u16,
    sub: *const u16,
    n: usize,
) {
    let mut i = 0usize;
    while i + 8 <= n {
        let sum = vaddq_u16(vld1q_u16(prev.add(i)), vld1q_u16(add.add(i)));
        vst1q_u16(dst.add(i), vsubq_u16(sum, vld1q_u16(sub.add(i))));
        i += 8;
    }
    while i < n {
        *dst.add(i) = (*prev.add(i))
            .wrapping_add(*add.add(i))
            .wrapping_sub(*sub.add(i));
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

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
    fn neon_block_matching_rows_match_scalar() {
        crate::accel::conform(
            "eidos.depth.stereo_block_matching",
            daedalus_accel::Backend::Neon64,
            || {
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
    fn neon_sgbm_rows_match_scalar() {
        crate::accel::conform(
            "eidos.depth.stereo_sgbm",
            daedalus_accel::Backend::Neon64,
            || {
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
