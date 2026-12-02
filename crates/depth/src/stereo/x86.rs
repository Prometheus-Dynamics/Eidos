#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The stereo matchers' row kernels in x86-64 AVX2 / SSE2 (opt-in `x86`
//! feature). Integer arithmetic throughout, bit-exact to the scalar kernels.

use alloc::vec::Vec;
use core::arch::x86_64::*;
use eidos_core::{X86Feature, detected_x86_features};
use eidos_frame::BorrowedLuma;

#[inline(always)]
fn has_avx2() -> bool {
    detected_x86_features().supports(X86Feature::Avx2)
}

/// SSE2 is baseline on x86-64.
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
    let avx2 = has_avx2();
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
        let rows = [r0.as_ptr(), r1.as_ptr(), r2.as_ptr(), r3.as_ptr()];
        // SAFETY: Every row holds `width` bytes; lane `x` reads `x - 1` and
        // `x + 1` for `x` in `1..width - 1`. AVX2 is runtime-checked.
        unsafe {
            if avx2 {
                xsobel_loop_avx2(
                    rows,
                    top.as_mut_ptr().add(1),
                    bottom.as_mut_ptr().add(1),
                    width - 2,
                    cap as i16,
                );
            } else {
                xsobel_loop_sse2(
                    rows,
                    top.as_mut_ptr().add(1),
                    bottom.as_mut_ptr().add(1),
                    width - 2,
                    cap as i16,
                );
            }
        }
        y += 2;
    }
    true
}

/// One row of the block matcher's `u16` column sums (`add_row` in `super::bm`).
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
    let avx2 = has_avx2();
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
            // SAFETY: `right` and `column` hold `ndisp` lanes; AVX2 is checked.
            unsafe {
                if avx2 {
                    column_loop_avx2(column.as_mut_ptr(), right.as_ptr(), ndisp, lv as u8, sign);
                } else {
                    column_loop_sse2(column.as_mut_ptr(), right.as_ptr(), ndisp, lv as u8, sign);
                }
            }
        }
    }
    true
}

/// Slides `running[k] = running[k] + u32::from(add[k]) - u32::from(sub[k])`.
pub(super) fn running_slide(running: &mut [u32], add: &[u16], sub: &[u16]) -> bool {
    let n = running.len();
    assert!(add.len() >= n && sub.len() >= n);
    if n == 0 {
        return true;
    }
    // SAFETY: All three slices hold `n` elements; AVX2 is runtime-checked.
    unsafe {
        if has_avx2() {
            running_slide_avx2(running.as_mut_ptr(), add.as_ptr(), sub.as_ptr(), n);
        } else {
            running_slide_sse2(running.as_mut_ptr(), add.as_ptr(), sub.as_ptr(), n);
        }
    }
    true
}

/// The sampling-insensitive (BT) costs of one left pixel against the right run.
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
        let ptrs = [v.as_ptr(), v0.as_ptr(), v1.as_ptr()];
        let u8s = [u as u8, u0 as u8, u1 as u8];
        // SAFETY: Every slice holds `n` lanes; AVX2 is runtime-checked.
        unsafe {
            if has_avx2() {
                bt_loop_avx2(costs.as_mut_ptr(), ptrs, n, u8s, shift);
            } else {
                bt_loop_sse2(costs.as_mut_ptr(), ptrs, n, u8s, shift);
            }
        }
    }
    true
}

/// `dst[i] = dst[i] + src[i] * scale`, wrapping in `u16`.
pub(super) fn axpy_u16(dst: &mut [u16], src: &[u16], scale: u16) {
    let n = dst.len();
    assert!(src.len() >= n);
    if n != 0 {
        // SAFETY: Both slices hold `n` lanes; AVX2 is runtime-checked.
        unsafe {
            if has_avx2() {
                axpy_loop_avx2(dst.as_mut_ptr(), src.as_ptr(), n, scale);
            } else {
                axpy_loop_sse2(dst.as_mut_ptr(), src.as_ptr(), n, scale);
            }
        }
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
        // SAFETY: Rows are equal or disjoint and all hold `n` lanes; AVX2 is checked.
        unsafe {
            if has_avx2() {
                add_sub_loop_avx2(base.add(dst), base.add(prev), add.as_ptr(), sub.as_ptr(), n);
            } else {
                add_sub_loop_sse2(base.add(dst), base.add(prev), add.as_ptr(), sub.as_ptr(), n);
            }
        }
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
    let avx2 = has_avx2();
    let base = hsum.as_mut_ptr();
    for x in 1..width1 {
        let add = &pixel[(x + half).min(width1 - 1) * labels..][..labels];
        let sub = &pixel[x.saturating_sub(half + 1) * labels..][..labels];
        // SAFETY: `x * labels` and `(x - 1) * labels` are disjoint slices of
        // `labels` elements inside `hsum`.
        unsafe {
            if avx2 {
                add_sub_loop_avx2(
                    base.add(x * labels),
                    base.add((x - 1) * labels),
                    add.as_ptr(),
                    sub.as_ptr(),
                    labels,
                );
            } else {
                add_sub_loop_sse2(
                    base.add(x * labels),
                    base.add((x - 1) * labels),
                    add.as_ptr(),
                    sub.as_ptr(),
                    labels,
                );
            }
        }
    }
    true
}

// ---------------------------------------------------------------- AVX2 kernels

#[target_feature(enable = "avx2")]
unsafe fn xsobel_loop_avx2(
    rows: [*const u8; 4],
    top: *mut u8,
    bottom: *mut u8,
    n: usize,
    cap: i16,
) {
    let hi = _mm256_set1_epi16(cap);
    let lo = _mm256_set1_epi16(-cap);
    let mut i = 0usize;
    while i + 16 <= n {
        let d0 = _mm256_sub_epi16(
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[0].add(i + 2).cast())),
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[0].add(i).cast())),
        );
        let d1 = _mm256_sub_epi16(
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[1].add(i + 2).cast())),
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[1].add(i).cast())),
        );
        let d2 = _mm256_sub_epi16(
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[2].add(i + 2).cast())),
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[2].add(i).cast())),
        );
        let d3 = _mm256_sub_epi16(
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[3].add(i + 2).cast())),
            _mm256_cvtepu8_epi16(_mm_loadu_si128(rows[3].add(i).cast())),
        );
        let t = _mm256_add_epi16(_mm256_add_epi16(d0, d2), _mm256_slli_epi16::<1>(d1));
        let b = _mm256_add_epi16(_mm256_add_epi16(d1, d3), _mm256_slli_epi16::<1>(d2));
        let t = _mm256_add_epi16(_mm256_min_epi16(_mm256_max_epi16(t, lo), hi), hi);
        let b = _mm256_add_epi16(_mm256_min_epi16(_mm256_max_epi16(b, lo), hi), hi);
        let t_pack = _mm_packus_epi16(_mm256_castsi256_si128(t), _mm256_extracti128_si256::<1>(t));
        let b_pack = _mm_packus_epi16(_mm256_castsi256_si128(b), _mm256_extracti128_si256::<1>(b));
        _mm_storeu_si128(top.add(i).cast(), t_pack);
        _mm_storeu_si128(bottom.add(i).cast(), b_pack);
        i += 16;
    }
    let cap_i32 = i32::from(cap);
    while i < n {
        let d0 = i32::from(*rows[0].add(i + 2)) - i32::from(*rows[0].add(i));
        let d1 = i32::from(*rows[1].add(i + 2)) - i32::from(*rows[1].add(i));
        let d2 = i32::from(*rows[2].add(i + 2)) - i32::from(*rows[2].add(i));
        let d3 = i32::from(*rows[3].add(i + 2)) - i32::from(*rows[3].add(i));
        *top.add(i) = ((d0 + 2 * d1 + d2).clamp(-cap_i32, cap_i32) + cap_i32) as u8;
        *bottom.add(i) = ((d1 + 2 * d2 + d3).clamp(-cap_i32, cap_i32) + cap_i32) as u8;
        i += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn column_loop_avx2(column: *mut u16, right: *const u8, n: usize, lv: u8, add: bool) {
    let left = _mm256_set1_epi16(i16::from(lv));
    let mut i = 0usize;
    if add {
        while i + 16 <= n {
            let rv = _mm256_cvtepu8_epi16(_mm_loadu_si128(right.add(i).cast()));
            let sad = _mm256_abs_epi16(_mm256_sub_epi16(rv, left));
            let at = column.add(i);
            let cur = _mm256_loadu_si256(at.cast());
            _mm256_storeu_si256(at.cast(), _mm256_add_epi16(cur, sad));
            i += 16;
        }
    } else {
        while i + 16 <= n {
            let rv = _mm256_cvtepu8_epi16(_mm_loadu_si128(right.add(i).cast()));
            let sad = _mm256_abs_epi16(_mm256_sub_epi16(rv, left));
            let at = column.add(i);
            let cur = _mm256_loadu_si256(at.cast());
            _mm256_storeu_si256(at.cast(), _mm256_sub_epi16(cur, sad));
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

#[target_feature(enable = "avx2")]
unsafe fn running_slide_avx2(running: *mut u32, add: *const u16, sub: *const u16, n: usize) {
    let mut i = 0usize;
    while i + 8 <= n {
        let cur = _mm256_loadu_si256(running.add(i).cast());
        let a = _mm256_cvtepu16_epi32(_mm_loadu_si128(add.add(i).cast()));
        let s = _mm256_cvtepu16_epi32(_mm_loadu_si128(sub.add(i).cast()));
        let next = _mm256_sub_epi32(_mm256_add_epi32(cur, a), s);
        _mm256_storeu_si256(running.add(i).cast(), next);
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

#[target_feature(enable = "avx2")]
unsafe fn bt_loop_avx2(costs: *mut u16, v: [*const u8; 3], n: usize, u: [u8; 3], shift: u32) {
    let [ul, ul0, ul1] = u;
    let uq = _mm_set1_epi8(ul as i8);
    let u0q = _mm_set1_epi8(ul0 as i8);
    let u1q = _mm_set1_epi8(ul1 as i8);
    let mut i = 0usize;
    if shift == 0 {
        while i + 16 <= n {
            let a = _mm_loadu_si128(v[0].add(i).cast());
            let a0 = _mm_loadu_si128(v[1].add(i).cast());
            let a1 = _mm_loadu_si128(v[2].add(i).cast());
            let c0 = _mm_max_epu8(_mm_subs_epu8(uq, a1), _mm_subs_epu8(a0, uq));
            let c1 = _mm_max_epu8(_mm_subs_epu8(a, u1q), _mm_subs_epu8(u0q, a));
            let cost16 = _mm256_cvtepu8_epi16(_mm_min_epu8(c0, c1));
            let at = costs.add(i);
            let cur = _mm256_loadu_si256(at.cast());
            _mm256_storeu_si256(at.cast(), _mm256_add_epi16(cur, cost16));
            i += 16;
        }
    } else if shift == 2 {
        while i + 16 <= n {
            let a = _mm_loadu_si128(v[0].add(i).cast());
            let a0 = _mm_loadu_si128(v[1].add(i).cast());
            let a1 = _mm_loadu_si128(v[2].add(i).cast());
            let c0 = _mm_max_epu8(_mm_subs_epu8(uq, a1), _mm_subs_epu8(a0, uq));
            let c1 = _mm_max_epu8(_mm_subs_epu8(a, u1q), _mm_subs_epu8(u0q, a));
            let cost16 = _mm256_srli_epi16::<2>(_mm256_cvtepu8_epi16(_mm_min_epu8(c0, c1)));
            let at = costs.add(i);
            let cur = _mm256_loadu_si256(at.cast());
            _mm256_storeu_si256(at.cast(), _mm256_add_epi16(cur, cost16));
            i += 16;
        }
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

#[target_feature(enable = "avx2")]
unsafe fn axpy_loop_avx2(dst: *mut u16, src: *const u16, n: usize, scale: u16) {
    let sc = _mm256_set1_epi16(scale as i16);
    let mut i = 0usize;
    while i + 16 <= n {
        let at = dst.add(i);
        let d = _mm256_loadu_si256(at.cast());
        let s = _mm256_loadu_si256(src.add(i).cast());
        let prod = _mm256_mullo_epi16(s, sc);
        _mm256_storeu_si256(at.cast(), _mm256_add_epi16(d, prod));
        i += 16;
    }
    while i < n {
        let at = dst.add(i);
        *at = (*at).wrapping_add((*src.add(i)).wrapping_mul(scale));
        i += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn add_sub_loop_avx2(
    dst: *mut u16,
    prev: *const u16,
    add: *const u16,
    sub: *const u16,
    n: usize,
) {
    let mut i = 0usize;
    while i + 16 <= n {
        let p = _mm256_loadu_si256(prev.add(i).cast());
        let a = _mm256_loadu_si256(add.add(i).cast());
        let s = _mm256_loadu_si256(sub.add(i).cast());
        let out = _mm256_sub_epi16(_mm256_add_epi16(p, a), s);
        _mm256_storeu_si256(dst.add(i).cast(), out);
        i += 16;
    }
    while i < n {
        *dst.add(i) = (*prev.add(i))
            .wrapping_add(*add.add(i))
            .wrapping_sub(*sub.add(i));
        i += 1;
    }
}

// ---------------------------------------------------------------- SSE2 kernels

#[target_feature(enable = "sse2")]
unsafe fn xsobel_loop_sse2(
    rows: [*const u8; 4],
    top: *mut u8,
    bottom: *mut u8,
    n: usize,
    cap: i16,
) {
    let zero = _mm_setzero_si128();
    let hi = _mm_set1_epi16(cap);
    let lo = _mm_set1_epi16(-cap);
    let mut i = 0usize;
    while i + 8 <= n {
        let d0 = _mm_sub_epi16(
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[0].add(i + 2).cast()), zero),
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[0].add(i).cast()), zero),
        );
        let d1 = _mm_sub_epi16(
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[1].add(i + 2).cast()), zero),
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[1].add(i).cast()), zero),
        );
        let d2 = _mm_sub_epi16(
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[2].add(i + 2).cast()), zero),
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[2].add(i).cast()), zero),
        );
        let d3 = _mm_sub_epi16(
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[3].add(i + 2).cast()), zero),
            _mm_unpacklo_epi8(_mm_loadl_epi64(rows[3].add(i).cast()), zero),
        );
        let t = _mm_add_epi16(_mm_add_epi16(d0, d2), _mm_slli_epi16::<1>(d1));
        let b = _mm_add_epi16(_mm_add_epi16(d1, d3), _mm_slli_epi16::<1>(d2));
        let t = _mm_add_epi16(_mm_min_epi16(_mm_max_epi16(t, lo), hi), hi);
        let b = _mm_add_epi16(_mm_min_epi16(_mm_max_epi16(b, lo), hi), hi);
        let tb = _mm_packus_epi16(t, b);
        _mm_storel_epi64(top.add(i).cast(), tb);
        _mm_storel_epi64(bottom.add(i).cast(), _mm_srli_si128::<8>(tb));
        i += 8;
    }
    let cap_i32 = i32::from(cap);
    while i < n {
        let d0 = i32::from(*rows[0].add(i + 2)) - i32::from(*rows[0].add(i));
        let d1 = i32::from(*rows[1].add(i + 2)) - i32::from(*rows[1].add(i));
        let d2 = i32::from(*rows[2].add(i + 2)) - i32::from(*rows[2].add(i));
        let d3 = i32::from(*rows[3].add(i + 2)) - i32::from(*rows[3].add(i));
        *top.add(i) = ((d0 + 2 * d1 + d2).clamp(-cap_i32, cap_i32) + cap_i32) as u8;
        *bottom.add(i) = ((d1 + 2 * d2 + d3).clamp(-cap_i32, cap_i32) + cap_i32) as u8;
        i += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn column_loop_sse2(column: *mut u16, right: *const u8, n: usize, lv: u8, add: bool) {
    let zero = _mm_setzero_si128();
    let left = _mm_set1_epi8(lv as i8);
    let mut i = 0usize;
    while i + 8 <= n {
        let rv = _mm_loadl_epi64(right.add(i).cast());
        let sad8 = _mm_or_si128(_mm_subs_epu8(rv, left), _mm_subs_epu8(left, rv));
        let sad16 = _mm_unpacklo_epi8(sad8, zero);
        let at = column.add(i);
        let cur = _mm_loadu_si128(at.cast());
        let next = if add {
            _mm_add_epi16(cur, sad16)
        } else {
            _mm_sub_epi16(cur, sad16)
        };
        _mm_storeu_si128(at.cast(), next);
        i += 8;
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

#[target_feature(enable = "sse2")]
unsafe fn running_slide_sse2(running: *mut u32, add: *const u16, sub: *const u16, n: usize) {
    let zero = _mm_setzero_si128();
    let mut i = 0usize;
    while i + 4 <= n {
        let cur = _mm_loadu_si128(running.add(i).cast());
        let a = _mm_unpacklo_epi16(_mm_loadl_epi64(add.add(i).cast()), zero);
        let s = _mm_unpacklo_epi16(_mm_loadl_epi64(sub.add(i).cast()), zero);
        let next = _mm_sub_epi32(_mm_add_epi32(cur, a), s);
        _mm_storeu_si128(running.add(i).cast(), next);
        i += 4;
    }
    while i < n {
        let at = running.add(i);
        *at = (*at)
            .wrapping_add(u32::from(*add.add(i)))
            .wrapping_sub(u32::from(*sub.add(i)));
        i += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn bt_loop_sse2(costs: *mut u16, v: [*const u8; 3], n: usize, u: [u8; 3], shift: u32) {
    let [ul, ul0, ul1] = u;
    let zero = _mm_setzero_si128();
    let uq = _mm_set1_epi8(ul as i8);
    let u0q = _mm_set1_epi8(ul0 as i8);
    let u1q = _mm_set1_epi8(ul1 as i8);
    let mut i = 0usize;
    if shift == 0 || shift == 2 {
        while i + 8 <= n {
            let a = _mm_loadl_epi64(v[0].add(i).cast());
            let a0 = _mm_loadl_epi64(v[1].add(i).cast());
            let a1 = _mm_loadl_epi64(v[2].add(i).cast());
            let c0 = _mm_max_epu8(_mm_subs_epu8(uq, a1), _mm_subs_epu8(a0, uq));
            let c1 = _mm_max_epu8(_mm_subs_epu8(a, u1q), _mm_subs_epu8(u0q, a));
            let mut cost16 = _mm_unpacklo_epi8(_mm_min_epu8(c0, c1), zero);
            if shift == 2 {
                cost16 = _mm_srli_epi16::<2>(cost16);
            }
            let at = costs.add(i);
            let cur = _mm_loadu_si128(at.cast());
            _mm_storeu_si128(at.cast(), _mm_add_epi16(cur, cost16));
            i += 8;
        }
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

#[target_feature(enable = "sse2")]
unsafe fn axpy_loop_sse2(dst: *mut u16, src: *const u16, n: usize, scale: u16) {
    let sc = _mm_set1_epi16(scale as i16);
    let mut i = 0usize;
    while i + 8 <= n {
        let at = dst.add(i);
        let d = _mm_loadu_si128(at.cast());
        let s = _mm_loadu_si128(src.add(i).cast());
        let prod = _mm_mullo_epi16(s, sc);
        _mm_storeu_si128(at.cast(), _mm_add_epi16(d, prod));
        i += 8;
    }
    while i < n {
        let at = dst.add(i);
        *at = (*at).wrapping_add((*src.add(i)).wrapping_mul(scale));
        i += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn add_sub_loop_sse2(
    dst: *mut u16,
    prev: *const u16,
    add: *const u16,
    sub: *const u16,
    n: usize,
) {
    let mut i = 0usize;
    while i + 8 <= n {
        let p = _mm_loadu_si128(prev.add(i).cast());
        let a = _mm_loadu_si128(add.add(i).cast());
        let s = _mm_loadu_si128(sub.add(i).cast());
        let out = _mm_sub_epi16(_mm_add_epi16(p, a), s);
        _mm_storeu_si128(dst.add(i).cast(), out);
        i += 8;
    }
    while i < n {
        *dst.add(i) = (*prev.add(i))
            .wrapping_add(*add.add(i))
            .wrapping_sub(*sub.add(i));
        i += 1;
    }
}
