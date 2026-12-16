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

/// Slides `running[k] = running[k] + u32::from(add[k]) - u32::from(sub[k])`
/// and simultaneously finds `(min_sad, best_k)` breaking ties to the largest `k`
/// (`v <= min_sad`), matching `StereoBm`'s scalar scan bit for bit.
pub(super) fn running_slide_and_min(running: &mut [u32], add: &[u16], sub: &[u16]) -> (u32, usize) {
    let n = running.len();
    assert!(add.len() >= n && sub.len() >= n);
    if n == 0 {
        return (u32::MAX, 0);
    }
    // SAFETY: NEON is baseline on AArch64; all three slices hold `n` elements.
    unsafe { running_slide_and_min_loop(running.as_mut_ptr(), add.as_ptr(), sub.as_ptr(), n) }
}

/// Finds `(min_sad, best_k)` over `running` (`v <= min_sad`, largest `k` wins).
pub(super) fn bm_argmin_u32(running: &[u32]) -> (u32, usize) {
    let n = running.len();
    if n == 0 {
        return (u32::MAX, 0);
    }
    // SAFETY: NEON is baseline on AArch64; `running` holds `n` elements.
    unsafe { bm_argmin_u32_loop(running.as_ptr(), n) }
}

/// Returns `true` iff any `k` with `|k - best_k| > 1` has `running[k] <= thresh`.
pub(super) fn bm_uniqueness_fails_u32(running: &[u32], best_k: usize, thresh: u32) -> bool {
    let n = running.len();
    if n == 0 {
        return false;
    }
    // SAFETY: NEON is baseline on AArch64; `running` holds `n` elements.
    unsafe { bm_uniqueness_fails_u32_loop(running.as_ptr(), n, best_k, thresh) }
}

/// One row of SGBM's x-Sobel + raw prefilter (forward or reversed).
#[allow(clippy::too_many_arguments)]
pub(super) fn sgbm_prefilter_row(
    north: &[u8],
    row: &[u8],
    south: &[u8],
    ftzero: i32,
    reversed: bool,
    sobel_out: &mut [u8],
    raw_out: &mut [u8],
) {
    let width = row.len();
    assert!(
        north.len() >= width
            && south.len() >= width
            && sobel_out.len() >= width
            && raw_out.len() >= width
    );
    if width == 0 {
        return;
    }
    let fill = ftzero as u8;
    sobel_out[0] = fill;
    raw_out[0] = fill;
    sobel_out[width - 1] = fill;
    raw_out[width - 1] = fill;
    if width < 3 {
        return;
    }
    // SAFETY: NEON is baseline on AArch64; all buffers hold `width` bytes, and
    // interior pixels `1..width - 1` read `x - 1..=x + 1` in bounds.
    unsafe {
        sgbm_prefilter_row_loop(
            north.as_ptr(),
            row.as_ptr(),
            south.as_ptr(),
            sobel_out.as_mut_ptr(),
            raw_out.as_mut_ptr(),
            width,
            ftzero as i16,
            reversed,
        );
    }
}

/// Computes BT sub-pixel bounds `(low[x], high[x])` for a row `src` of `width` bytes.
pub(super) fn bt_bounds(src: &[u8], low: &mut [u8], high: &mut [u8]) {
    let width = src.len();
    assert!(low.len() >= width && high.len() >= width);
    if width == 0 {
        return;
    }
    if width == 1 {
        low[0] = src[0];
        high[0] = src[0];
        return;
    }
    // SAFETY: NEON is baseline on AArch64; `width >= 2` and all slices hold `width` bytes.
    unsafe { bt_bounds_loop(src.as_ptr(), low.as_mut_ptr(), high.as_mut_ptr(), width) };
}

/// Computes a full row of SGBM BT costs for `width1` pixels and `labels` disparities.
/// When `overwrite` is true (`channel == 0`, `shift == 0`), writes `pixel_cost`
/// directly without reading prior contents.
#[allow(clippy::too_many_arguments)]
pub(super) fn bt_row_costs(
    pixel_cost: &mut [u16],
    p1: &[u8],
    low1: &[u8],
    high1: &[u8],
    p2: &[u8],
    low2: &[u8],
    high2: &[u8],
    width: usize,
    min_x1: usize,
    width1: usize,
    min_d: i32,
    labels: usize,
    shift: u32,
    overwrite: bool,
) {
    assert!(pixel_cost.len() >= width1 * labels);
    assert!(p1.len() >= width && low1.len() >= width && high1.len() >= width);
    assert!(p2.len() >= width && low2.len() >= width && high2.len() >= width);
    if width1 == 0 || labels == 0 {
        return;
    }
    // Check bounds of the extreme `j0` indices once up front so the inner loop
    // needs no per-pixel assertions.
    let j0_first = (width as i32 - 1 - min_x1 as i32 + min_d) as usize;
    let j0_last = (width as i32 - 1 - (min_x1 + width1 - 1) as i32 + min_d) as usize;
    assert!(min_x1 + width1 <= width);
    assert!(j0_first + labels <= width && j0_last + labels <= width);
    // SAFETY: NEON is baseline on AArch64; bounds for all `i in 0..width1` and
    // `k in 0..labels` are checked above.
    unsafe {
        bt_row_costs_loop(
            pixel_cost.as_mut_ptr(),
            [p1.as_ptr(), low1.as_ptr(), high1.as_ptr()],
            [p2.as_ptr(), low2.as_ptr(), high2.as_ptr()],
            min_x1,
            width1,
            j0_first,
            labels,
            shift,
            overwrite,
        );
    }
}

/// Finds `(min_s, best)` over `s` (`v < min_s`, smallest `d` wins) and applies
/// SGBM's uniqueness test when `uniqueness > 0`.
pub(super) fn sgbm_select_disparity(
    s: &[i16],
    uniqueness: i32,
    offset: i32,
) -> Option<(i32, usize)> {
    let n = s.len();
    if n == 0 {
        return Some((i32::from(i16::MAX), 0));
    }
    // SAFETY: NEON is baseline on AArch64; `s` holds `n` elements.
    unsafe { sgbm_select_disparity_loop(s.as_ptr(), n, uniqueness, offset) }
}

/// The sampling-insensitive (BT) costs of one left pixel (`u`, its bounds `u0`,
/// `u1`) against the right run `v` with bounds `v0`, `v1`:
/// `costs[k] += min(max(u - v1, v0 - u, 0), max(v - u1, u0 - v, 0)) >> shift`.
///
#[cfg(test)]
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
unsafe fn running_slide_and_min_loop(
    running: *mut u32,
    add: *const u16,
    sub: *const u16,
    n: usize,
) -> (u32, usize) {
    let init_idx0: [u32; 4] = [0, 1, 2, 3];
    let init_idx1: [u32; 4] = [4, 5, 6, 7];
    let step8 = vdupq_n_u32(8);
    let mut vk0 = vld1q_u32(init_idx0.as_ptr());
    let mut vk1 = vld1q_u32(init_idx1.as_ptr());
    let mut vmin0 = vdupq_n_u32(u32::MAX);
    let mut vmin1 = vdupq_n_u32(u32::MAX);
    let mut vbest0 = vdupq_n_u32(0);
    let mut vbest1 = vdupq_n_u32(0);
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

        let le0 = vcleq_u32(n0, vmin0);
        vmin0 = vminq_u32(vmin0, n0);
        vbest0 = vbslq_u32(le0, vk0, vbest0);

        let le1 = vcleq_u32(n1, vmin1);
        vmin1 = vminq_u32(vmin1, n1);
        vbest1 = vbslq_u32(le1, vk1, vbest1);

        vk0 = vaddq_u32(vk0, step8);
        vk1 = vaddq_u32(vk1, step8);
        i += 8;
    }
    let (mut min_sad, mut best_k) = if i > 0 {
        let min_v = vminq_u32(vmin0, vmin1);
        let min_sad = vminvq_u32(min_v);
        let target = vdupq_n_u32(min_sad);
        let c0 = vandq_u32(vceqq_u32(vmin0, target), vbest0);
        let c1 = vandq_u32(vceqq_u32(vmin1, target), vbest1);
        (min_sad, vmaxvq_u32(vmaxq_u32(c0, c1)) as usize)
    } else {
        (u32::MAX, 0)
    };
    while i < n {
        let at = running.add(i);
        let v = (*at)
            .wrapping_add(u32::from(*add.add(i)))
            .wrapping_sub(u32::from(*sub.add(i)));
        *at = v;
        if v <= min_sad {
            min_sad = v;
            best_k = i;
        }
        i += 1;
    }
    (min_sad, best_k)
}

#[target_feature(enable = "neon")]
unsafe fn bm_argmin_u32_loop(running: *const u32, n: usize) -> (u32, usize) {
    let init_idx0: [u32; 4] = [0, 1, 2, 3];
    let init_idx1: [u32; 4] = [4, 5, 6, 7];
    let step8 = vdupq_n_u32(8);
    let mut vk0 = vld1q_u32(init_idx0.as_ptr());
    let mut vk1 = vld1q_u32(init_idx1.as_ptr());
    let mut vmin0 = vdupq_n_u32(u32::MAX);
    let mut vmin1 = vdupq_n_u32(u32::MAX);
    let mut vbest0 = vdupq_n_u32(0);
    let mut vbest1 = vdupq_n_u32(0);
    let mut i = 0usize;
    while i + 8 <= n {
        let v0 = vld1q_u32(running.add(i));
        let v1 = vld1q_u32(running.add(i + 4));
        let le0 = vcleq_u32(v0, vmin0);
        vmin0 = vminq_u32(vmin0, v0);
        vbest0 = vbslq_u32(le0, vk0, vbest0);

        let le1 = vcleq_u32(v1, vmin1);
        vmin1 = vminq_u32(vmin1, v1);
        vbest1 = vbslq_u32(le1, vk1, vbest1);

        vk0 = vaddq_u32(vk0, step8);
        vk1 = vaddq_u32(vk1, step8);
        i += 8;
    }
    let (mut min_sad, mut best_k) = if i > 0 {
        let min_v = vminq_u32(vmin0, vmin1);
        let min_sad = vminvq_u32(min_v);
        let target = vdupq_n_u32(min_sad);
        let c0 = vandq_u32(vceqq_u32(vmin0, target), vbest0);
        let c1 = vandq_u32(vceqq_u32(vmin1, target), vbest1);
        (min_sad, vmaxvq_u32(vmaxq_u32(c0, c1)) as usize)
    } else {
        (u32::MAX, 0)
    };
    while i < n {
        let v = *running.add(i);
        if v <= min_sad {
            min_sad = v;
            best_k = i;
        }
        i += 1;
    }
    (min_sad, best_k)
}

#[target_feature(enable = "neon")]
unsafe fn bm_uniqueness_fails_u32_loop(
    running: *const u32,
    n: usize,
    best_k: usize,
    thresh: u32,
) -> bool {
    let lo_end = best_k.saturating_sub(1);
    let hi_start = (best_k + 2).min(n);
    let v_thresh = vdupq_n_u32(thresh);
    let v_lo = vdupq_n_u32(lo_end as u32);
    let v_hi = vdupq_n_u32(hi_start as u32);
    let init_idx0: [u32; 4] = [0, 1, 2, 3];
    let init_idx1: [u32; 4] = [4, 5, 6, 7];
    let step8 = vdupq_n_u32(8);
    let mut vk0 = vld1q_u32(init_idx0.as_ptr());
    let mut vk1 = vld1q_u32(init_idx1.as_ptr());
    let mut i = 0usize;
    while i + 8 <= n {
        let le0 = vcleq_u32(vld1q_u32(running.add(i)), v_thresh);
        let far0 = vorrq_u32(vcltq_u32(vk0, v_lo), vcgeq_u32(vk0, v_hi));
        let le1 = vcleq_u32(vld1q_u32(running.add(i + 4)), v_thresh);
        let far1 = vorrq_u32(vcltq_u32(vk1, v_lo), vcgeq_u32(vk1, v_hi));
        let bad = vorrq_u32(vandq_u32(le0, far0), vandq_u32(le1, far1));
        if vmaxvq_u32(bad) != 0 {
            return true;
        }
        vk0 = vaddq_u32(vk0, step8);
        vk1 = vaddq_u32(vk1, step8);
        i += 8;
    }
    while i < n {
        if (i < lo_end || i >= hi_start) && *running.add(i) <= thresh {
            return true;
        }
        i += 1;
    }
    false
}

#[target_feature(enable = "neon")]
unsafe fn sgbm_prefilter_row_loop(
    north: *const u8,
    row: *const u8,
    south: *const u8,
    sobel_out: *mut u8,
    raw_out: *mut u8,
    width: usize,
    ftzero: i16,
    reversed: bool,
) {
    let n = width - 2;
    let (hi8, lo8) = (vdupq_n_s16(ftzero), vdupq_n_s16(-ftzero));
    let diff = |p: *const u8| vreinterpretq_s16_u16(vsubl_u8(vld1_u8(p.add(2)), vld1_u8(p)));
    let mut i = 0usize;
    if !reversed {
        while i + 8 <= n {
            let d0 = diff(north.add(i));
            let d1 = diff(row.add(i));
            let d2 = diff(south.add(i));
            let s = vaddq_s16(vaddq_s16(d0, d2), vshlq_n_s16::<1>(d1));
            let s = vaddq_s16(vminq_s16(vmaxq_s16(s, lo8), hi8), hi8);
            vst1_u8(sobel_out.add(1 + i), vmovn_u16(vreinterpretq_u16_s16(s)));
            vst1_u8(raw_out.add(1 + i), vld1_u8(row.add(1 + i)));
            i += 8;
        }
    } else {
        while i + 8 <= n {
            let d0 = diff(north.add(i));
            let d1 = diff(row.add(i));
            let d2 = diff(south.add(i));
            let s = vaddq_s16(vaddq_s16(d0, d2), vshlq_n_s16::<1>(d1));
            let s = vaddq_s16(vminq_s16(vmaxq_s16(s, lo8), hi8), hi8);
            let s8 = vrev64_u8(vmovn_u16(vreinterpretq_u16_s16(s)));
            let r8 = vrev64_u8(vld1_u8(row.add(1 + i)));
            let dst_off = width - 9 - i;
            vst1_u8(sobel_out.add(dst_off), s8);
            vst1_u8(raw_out.add(dst_off), r8);
            i += 8;
        }
    }
    let cap = i32::from(ftzero);
    while i < n {
        let d = |p: *const u8| i32::from(*p.add(i + 2)) - i32::from(*p.add(i));
        let x = 1 + i;
        let at = if reversed { width - 1 - x } else { x };
        *sobel_out.add(at) = ((d(north) + 2 * d(row) + d(south)).clamp(-cap, cap) + cap) as u8;
        *raw_out.add(at) = *row.add(x);
        i += 1;
    }
}

#[target_feature(enable = "neon")]
unsafe fn bt_bounds_loop(src: *const u8, low: *mut u8, high: *mut u8, width: usize) {
    // x = 0
    {
        let v = i32::from(*src);
        let vr = (v + i32::from(*src.add(1))) >> 1;
        *low = v.min(vr) as u8;
        *high = v.max(vr) as u8;
    }
    // interior x in 1..width - 1
    let mut x = 1usize;
    let end = width - 1;
    while x + 16 <= end {
        let l = vld1q_u8(src.add(x - 1));
        let v = vld1q_u8(src.add(x));
        let r = vld1q_u8(src.add(x + 1));
        let vl = vhaddq_u8(v, l);
        let vr = vhaddq_u8(v, r);
        vst1q_u8(low.add(x), vminq_u8(vminq_u8(vl, vr), v));
        vst1q_u8(high.add(x), vmaxq_u8(vmaxq_u8(vl, vr), v));
        x += 16;
    }
    while x < end {
        let v = i32::from(*src.add(x));
        let vl = (v + i32::from(*src.add(x - 1))) >> 1;
        let vr = (v + i32::from(*src.add(x + 1))) >> 1;
        *low.add(x) = vl.min(vr).min(v) as u8;
        *high.add(x) = vl.max(vr).max(v) as u8;
        x += 1;
    }
    // x = width - 1
    {
        let v = i32::from(*src.add(end));
        let vl = (v + i32::from(*src.add(end - 1))) >> 1;
        *low.add(end) = v.min(vl) as u8;
        *high.add(end) = v.max(vl) as u8;
    }
}

#[target_feature(enable = "neon")]
#[allow(clippy::too_many_arguments)]
unsafe fn bt_row_costs_loop(
    pixel_cost: *mut u16,
    p1: [*const u8; 3],
    p2: [*const u8; 3],
    min_x1: usize,
    width1: usize,
    j0_first: usize,
    labels: usize,
    shift: u32,
    overwrite: bool,
) {
    if overwrite && shift == 0 {
        for i in 0..width1 {
            let x = min_x1 + i;
            let j0 = j0_first - i;
            let (ul, ul0, ul1) = (*p1[0].add(x), *p1[1].add(x), *p1[2].add(x));
            let (uq, u0q, u1q) = (vdupq_n_u8(ul), vdupq_n_u8(ul0), vdupq_n_u8(ul1));
            let (v0p, v1p, v2p) = (p2[0].add(j0), p2[1].add(j0), p2[2].add(j0));
            let dst = pixel_cost.add(i * labels);
            let mut k = 0usize;
            while k + 16 <= labels {
                let (a, a0, a1) = (
                    vld1q_u8(v0p.add(k)),
                    vld1q_u8(v1p.add(k)),
                    vld1q_u8(v2p.add(k)),
                );
                let c0 = vmaxq_u8(vqsubq_u8(uq, a1), vqsubq_u8(a0, uq));
                let c1 = vmaxq_u8(vqsubq_u8(a, u1q), vqsubq_u8(u0q, a));
                let cost = vminq_u8(c0, c1);
                vst1q_u16(dst.add(k), vmovl_u8(vget_low_u8(cost)));
                vst1q_u16(dst.add(k + 8), vmovl_high_u8(cost));
                k += 16;
            }
            while k < labels {
                let (a, a0, a1) = (*v0p.add(k), *v1p.add(k), *v2p.add(k));
                let c0 = ul.saturating_sub(a1).max(a0.saturating_sub(ul));
                let c1 = a.saturating_sub(ul1).max(ul0.saturating_sub(a));
                *dst.add(k) = u16::from(c0.min(c1));
                k += 1;
            }
        }
        return;
    }
    if !overwrite && shift == 2 {
        for i in 0..width1 {
            let x = min_x1 + i;
            let j0 = j0_first - i;
            let (ul, ul0, ul1) = (*p1[0].add(x), *p1[1].add(x), *p1[2].add(x));
            let (uq, u0q, u1q) = (vdupq_n_u8(ul), vdupq_n_u8(ul0), vdupq_n_u8(ul1));
            let (v0p, v1p, v2p) = (p2[0].add(j0), p2[1].add(j0), p2[2].add(j0));
            let dst = pixel_cost.add(i * labels);
            let mut k = 0usize;
            while k + 16 <= labels {
                let (a, a0, a1) = (
                    vld1q_u8(v0p.add(k)),
                    vld1q_u8(v1p.add(k)),
                    vld1q_u8(v2p.add(k)),
                );
                let c0 = vmaxq_u8(vqsubq_u8(uq, a1), vqsubq_u8(a0, uq));
                let c1 = vmaxq_u8(vqsubq_u8(a, u1q), vqsubq_u8(u0q, a));
                let cost = vshrq_n_u8::<2>(vminq_u8(c0, c1));
                let at0 = dst.add(k);
                let at1 = dst.add(k + 8);
                vst1q_u16(at0, vaddw_u8(vld1q_u16(at0), vget_low_u8(cost)));
                vst1q_u16(at1, vaddw_high_u8(vld1q_u16(at1), cost));
                k += 16;
            }
            while k < labels {
                let (a, a0, a1) = (*v0p.add(k), *v1p.add(k), *v2p.add(k));
                let c0 = ul.saturating_sub(a1).max(a0.saturating_sub(ul));
                let c1 = a.saturating_sub(ul1).max(ul0.saturating_sub(a));
                let at = dst.add(k);
                *at = (*at).wrapping_add(u16::from(c0.min(c1) >> 2));
                k += 1;
            }
        }
        return;
    }
    for i in 0..width1 {
        let x = min_x1 + i;
        let j0 = j0_first - i;
        let dst = pixel_cost.add(i * labels);
        if overwrite {
            core::ptr::write_bytes(dst, 0, labels);
        }
        bt_loop(
            dst,
            [p2[0].add(j0), p2[1].add(j0), p2[2].add(j0)],
            labels,
            [*p1[0].add(x), *p1[1].add(x), *p1[2].add(x)],
            shift,
        );
    }
}

#[target_feature(enable = "neon")]
unsafe fn sgbm_select_disparity_loop(
    s: *const i16,
    n: usize,
    uniqueness: i32,
    offset: i32,
) -> Option<(i32, usize)> {
    let init_idx: [u16; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    let step8 = vdupq_n_u16(8);
    let mut vd = vld1q_u16(init_idx.as_ptr());
    let mut vmin = vdupq_n_s16(i16::MAX);
    let mut vbest = vdupq_n_u16(0);
    let mut d = 0usize;
    while d + 8 <= n {
        let v = vld1q_s16(s.add(d));
        let lt = vcltq_s16(v, vmin);
        vmin = vminq_s16(vmin, v);
        vbest = vbslq_u16(lt, vd, vbest);
        vd = vaddq_u16(vd, step8);
        d += 8;
    }
    let (mut min_s, mut best) = if d > 0 {
        let min_i16 = vminvq_s16(vmin);
        let eq = vceqq_s16(vmin, vdupq_n_s16(min_i16));
        let cand = vbslq_u16(eq, vbest, vdupq_n_u16(u16::MAX));
        (i32::from(min_i16), usize::from(vminvq_u16(cand)))
    } else {
        (i32::from(i16::MAX), 0)
    };
    while d < n {
        let v = i32::from(*s.add(d));
        if v < min_s {
            min_s = v;
            best = d;
        }
        d += 1;
    }
    if uniqueness > 0 {
        let plain_min = min_s + offset;
        if uniqueness < 100 {
            let u = 100 - uniqueness;
            let max_bad = (plain_min * 100 - 1).div_euclid(u) - offset;
            let lo_end = best.saturating_sub(1);
            let hi_start = (best + 2).min(n);
            if max_bad >= i32::from(i16::MAX) {
                if lo_end > 0 || hi_start < n {
                    return None;
                }
            } else if max_bad >= i32::from(i16::MIN) {
                let mb = vdupq_n_s16(max_bad as i16);
                let v_lo = vdupq_n_u16(lo_end as u16);
                let v_hi = vdupq_n_u16(hi_start as u16);
                let mut vd = vld1q_u16(init_idx.as_ptr());
                let mut k = 0usize;
                while k + 8 <= n {
                    let le = vcleq_s16(vld1q_s16(s.add(k)), mb);
                    let far = vorrq_u16(vcltq_u16(vd, v_lo), vcgeq_u16(vd, v_hi));
                    if vmaxvq_u16(vandq_u16(le, far)) != 0 {
                        return None;
                    }
                    vd = vaddq_u16(vd, step8);
                    k += 8;
                }
                while k < n {
                    if (k < lo_end || k >= hi_start) && i32::from(*s.add(k)) <= max_bad {
                        return None;
                    }
                    k += 1;
                }
            }
        } else {
            for k in 0..n {
                if (i32::from(*s.add(k)) + offset) * (100 - uniqueness) < plain_min * 100
                    && k.abs_diff(best) > 1
                {
                    return None;
                }
            }
        }
    }
    Some((min_s, best))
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
        vst1q_u16(at, vaddw_high_u8(vld1q_u16(at), cost));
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

    #[test]
    fn neon_prefilter_bounds_and_select_match_scalar() {
        crate::accel::conform(
            "eidos.depth.stereo_sgbm",
            daedalus_accel::Backend::Neon64,
            || {
                for width in [1usize, 2, 3, 7, 8, 9, 10, 16, 17, 31, 32, 33, 64, 97, 320] {
                    let north = bytes(width as u64 + 11, width);
                    let row = bytes(width as u64 + 22, width);
                    let south = bytes(width as u64 + 33, width);
                    for ftzero in [15i32, 31, 63] {
                        let clip = |v: i32| (v.clamp(-ftzero, ftzero) + ftzero) as u8;
                        for reversed in [false, true] {
                            let mut want_s = vec![ftzero as u8; width];
                            let mut want_r = vec![ftzero as u8; width];
                            for x in 1..width.saturating_sub(1) {
                                let g = |r: &[u8]| i32::from(r[x + 1]) - i32::from(r[x - 1]);
                                let at = if reversed { width - 1 - x } else { x };
                                want_s[at] = clip(g(&row) * 2 + g(&north) + g(&south));
                                want_r[at] = row[x];
                            }
                            let mut got_s = vec![99u8; width];
                            let mut got_r = vec![88u8; width];
                            sgbm_prefilter_row(
                                &north, &row, &south, ftzero, reversed, &mut got_s, &mut got_r,
                            );
                            assert_eq!(
                                (got_s, got_r),
                                (want_s, want_r),
                                "sgbm_prefilter w {width} ft {ftzero} rev {reversed}"
                            );
                        }
                    }
                    // bt_bounds
                    let mut want_lo = Vec::with_capacity(width);
                    let mut want_hi = Vec::with_capacity(width);
                    for x in 0..width {
                        let v = i32::from(row[x]);
                        let vl = if x > 0 {
                            (v + i32::from(row[x - 1])) / 2
                        } else {
                            v
                        };
                        let vr = if x + 1 < width {
                            (v + i32::from(row[x + 1])) / 2
                        } else {
                            v
                        };
                        want_lo.push(vl.min(vr).min(v) as u8);
                        want_hi.push(vl.max(vr).max(v) as u8);
                    }
                    let mut got_lo = vec![0u8; width];
                    let mut got_hi = vec![0u8; width];
                    bt_bounds(&row, &mut got_lo, &mut got_hi);
                    assert_eq!((got_lo, got_hi), (want_lo, want_hi), "bt_bounds w {width}");
                }

                // sgbm_select_disparity (including ties, all-MAX_COST, edges, uniqueness)
                for n in [1usize, 3, 7, 8, 9, 15, 16, 17, 32, 48, 64, 67] {
                    let mut s: Vec<i16> = bytes(n as u64 + 77, n)
                        .into_iter()
                        .map(|b| (i16::from(b) - 100) * 13)
                        .collect();
                    for case in 0..4 {
                        match case {
                            1 => s.fill(i16::MAX),
                            2 => {
                                s.fill(42);
                                if n > 2 {
                                    s[n - 1] = -500;
                                }
                            }
                            3 if n > 4 => {
                                let m = s[2];
                                s[n - 2] = m;
                            }
                            _ => {}
                        }
                        for uniqueness in [0i32, 5, 10, 25, 100] {
                            let offset = 25;
                            let mut min_s = i32::from(i16::MAX);
                            let mut best = 0usize;
                            for (d, &v) in s.iter().enumerate() {
                                if i32::from(v) < min_s {
                                    min_s = i32::from(v);
                                    best = d;
                                }
                            }
                            let want = if uniqueness > 0 {
                                let plain_min = min_s + offset;
                                let unique = if uniqueness < 100 {
                                    let u = 100 - uniqueness;
                                    let max_bad = (plain_min * 100 - 1).div_euclid(u) - offset;
                                    let lo_end = best.saturating_sub(1);
                                    let hi_start = (best + 2).min(n);
                                    !s[..lo_end].iter().any(|&v| i32::from(v) <= max_bad)
                                        && !s[hi_start..].iter().any(|&v| i32::from(v) <= max_bad)
                                } else {
                                    s.iter().enumerate().all(|(d, &v)| {
                                        !((i32::from(v) + offset) * (100 - uniqueness)
                                            < plain_min * 100
                                            && d.abs_diff(best) > 1)
                                    })
                                };
                                unique.then_some((min_s, best))
                            } else {
                                Some((min_s, best))
                            };
                            let got = sgbm_select_disparity(&s, uniqueness, offset);
                            assert_eq!(got, want, "sgbm_select n {n} case {case} u {uniqueness}");
                        }
                    }

                    // bm_argmin_u32, running_slide_and_min, bm_uniqueness_fails_u32
                    let running0: Vec<u32> = bytes(n as u64 + 101, n)
                        .into_iter()
                        .map(|b| u32::from(b) * 17 + 1000)
                        .collect();
                    let add: Vec<u16> = bytes(n as u64 + 102, n)
                        .into_iter()
                        .map(|b| u16::from(b) * 3)
                        .collect();
                    let sub: Vec<u16> = bytes(n as u64 + 103, n)
                        .into_iter()
                        .map(|b| u16::from(b) * 2)
                        .collect();
                    let mut want_r = running0.clone();
                    let mut want_min = u32::MAX;
                    let mut want_k = 0usize;
                    for k in 0..n {
                        want_r[k] = want_r[k] + u32::from(add[k]) - u32::from(sub[k]);
                        if want_r[k] <= want_min {
                            want_min = want_r[k];
                            want_k = k;
                        }
                    }
                    let mut got_r = running0;
                    let (got_min, got_k) = running_slide_and_min(&mut got_r, &add, &sub);
                    assert_eq!(
                        (got_r.clone(), got_min, got_k),
                        (want_r.clone(), want_min, want_k)
                    );
                    assert_eq!(bm_argmin_u32(&got_r), (want_min, want_k));
                    for ratio in [1i32, 10, 15, 30] {
                        let thresh = want_min + (want_min * ratio as u32 / 100);
                        let lo_end = want_k.saturating_sub(1);
                        let hi_start = (want_k + 2).min(n);
                        let want_fail = want_r[..lo_end].iter().any(|&v| v <= thresh)
                            || want_r[hi_start..].iter().any(|&v| v <= thresh);
                        assert_eq!(
                            bm_uniqueness_fails_u32(&want_r, want_k, thresh),
                            want_fail,
                            "bm_unique n {n} ratio {ratio}"
                        );
                    }
                }
            },
        );
    }
}
