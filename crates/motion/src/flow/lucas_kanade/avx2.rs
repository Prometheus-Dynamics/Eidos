#![allow(unsafe_code)]
//! AVX2 16-lane window and Scharr kernels for the sparse Lucas-Kanade tracker.
//!
//! Every kernel reproduces `scalar.rs` bit for bit: `_mm256_unpacklo_epi16` /
//! `_mm256_unpackhi_epi16` and `_mm256_packs_epi32` both operate in-lane, so
//! their composition preserves exact contiguous `[0..16]` lane order without
//! any cross-lane permute.

use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi32, _mm_loadu_si128, _mm_storeu_si128, _mm256_abs_epi16,
    _mm256_add_epi16, _mm256_add_epi32, _mm256_alignr_epi8, _mm256_and_si256,
    _mm256_castsi256_si128, _mm256_cvtepu8_epi16, _mm256_extracti128_si256, _mm256_loadu_si256,
    _mm256_madd_epi16, _mm256_mullo_epi16, _mm256_packs_epi32, _mm256_set1_epi16,
    _mm256_set1_epi32, _mm256_setzero_si256, _mm256_slli_epi32, _mm256_srai_epi32,
    _mm256_storeu_si256, _mm256_sub_epi16, _mm256_unpackhi_epi16, _mm256_unpacklo_epi16,
};

use super::{Bilinear, VALUE_SHIFT, WEIGHT_BITS};

const FLUSH_VECTORS: usize = 8;

/// Lane masks for the overlapping last 16-lane chunk when `rem = size % 16 != 0`:
/// lanes `0..16 - rem` are 0 (already counted), lanes `16 - rem..16` are `-1`.
const TAIL_MASK_16: [[i16; 16]; 16] = {
    let mut table = [[0i16; 16]; 16];
    let mut rem = 1;
    while rem < 16 {
        let mut lane = 16 - rem;
        while lane < 16 {
            table[rem][lane] = -1;
            lane += 1;
        }
        rem += 1;
    }
    table
};

const _: () = assert!(VALUE_SHIFT == 9 && WEIGHT_BITS == 14);

#[inline]
pub(super) fn available() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

#[derive(Clone, Copy)]
struct Taps256 {
    top: __m256i,
    bottom: __m256i,
}

#[inline]
#[target_feature(enable = "avx2")]
fn taps256(w: Bilinear) -> Taps256 {
    let pair = |a: i32, b: i32| -> __m256i {
        let (a, b) = (a as i16, b as i16);
        _mm256_set1_epi32(((b as u16 as u32) << 16 | a as u16 as u32) as i32)
    };
    Taps256 {
        top: pair(w.w00, w.w01),
        bottom: pair(w.w10, w.w11),
    }
}

#[inline]
#[target_feature(enable = "avx2")]
unsafe fn load16_u8(p: *const u8) -> __m256i {
    // SAFETY: caller ensures 16 readable bytes at `p`.
    _mm256_cvtepu8_epi16(unsafe { _mm_loadu_si128(p.cast()) })
}

#[inline]
#[target_feature(enable = "avx2")]
unsafe fn load16_i16(p: *const i16) -> __m256i {
    // SAFETY: caller ensures 16 readable `i16` values at `p`.
    unsafe { _mm256_loadu_si256(p.cast()) }
}

#[inline]
#[target_feature(enable = "avx2")]
fn bilinear_round_16_u8(a: __m256i, b: __m256i, c: __m256i, d: __m256i, t: Taps256) -> __m256i {
    // For 8-bit pixels (`0..=255`) with `VALUE_SHIFT = 9`, rounded values lie
    // in `0..=8160` (`<< 32767`), so `_mm256_packs_epi32` never saturates and
    // skips the 4 wrapping-truncation shifts.
    let lo = _mm256_add_epi32(
        _mm256_madd_epi16(_mm256_unpacklo_epi16(a, b), t.top),
        _mm256_madd_epi16(_mm256_unpacklo_epi16(c, d), t.bottom),
    );
    let hi = _mm256_add_epi32(
        _mm256_madd_epi16(_mm256_unpackhi_epi16(a, b), t.top),
        _mm256_madd_epi16(_mm256_unpackhi_epi16(c, d), t.bottom),
    );
    let half = _mm256_set1_epi32(1 << (VALUE_SHIFT - 1));
    let rlo = _mm256_srai_epi32::<{ VALUE_SHIFT as i32 }>(_mm256_add_epi32(lo, half));
    let rhi = _mm256_srai_epi32::<{ VALUE_SHIFT as i32 }>(_mm256_add_epi32(hi, half));
    _mm256_packs_epi32(rlo, rhi)
}

#[inline]
#[target_feature(enable = "avx2")]
fn bilinear_round_16<const SHIFT: i32>(
    a: __m256i,
    b: __m256i,
    c: __m256i,
    d: __m256i,
    t: Taps256,
) -> __m256i {
    let lo = _mm256_add_epi32(
        _mm256_madd_epi16(_mm256_unpacklo_epi16(a, b), t.top),
        _mm256_madd_epi16(_mm256_unpacklo_epi16(c, d), t.bottom),
    );
    let hi = _mm256_add_epi32(
        _mm256_madd_epi16(_mm256_unpackhi_epi16(a, b), t.top),
        _mm256_madd_epi16(_mm256_unpackhi_epi16(c, d), t.bottom),
    );
    let half = _mm256_set1_epi32(1 << (SHIFT - 1));
    let rlo = _mm256_srai_epi32::<SHIFT>(_mm256_add_epi32(lo, half));
    let rhi = _mm256_srai_epi32::<SHIFT>(_mm256_add_epi32(hi, half));
    let tlo = _mm256_srai_epi32::<16>(_mm256_slli_epi32::<16>(rlo));
    let thi = _mm256_srai_epi32::<16>(_mm256_slli_epi32::<16>(rhi));
    _mm256_packs_epi32(tlo, thi)
}

#[inline]
#[target_feature(enable = "avx2")]
fn flush256(lanes: __m256i, total: &mut i64) {
    let mut buf = [0i32; 8];
    // SAFETY: `buf` holds 8 `i32` values (32 bytes).
    unsafe { _mm256_storeu_si256(buf.as_mut_ptr().cast(), lanes) };
    *total += buf.iter().map(|&v| v as i64).sum::<i64>();
}

#[inline]
#[target_feature(enable = "avx2")]
fn flush128(lanes: __m128i, total: &mut i64) {
    let mut buf = [0i32; 4];
    // SAFETY: `buf` holds 4 `i32` values (16 bytes).
    unsafe { _mm_storeu_si128(buf.as_mut_ptr().cast(), lanes) };
    *total += buf.iter().map(|&v| v as i64).sum::<i64>();
}

#[inline]
fn chunk_starts_16(size: usize) -> impl Iterator<Item = usize> {
    let last = size - 16;
    (0..=last)
        .step_by(16)
        .chain((!last.is_multiple_of(16)).then_some(last))
}

#[target_feature(enable = "avx2")]
pub(super) unsafe fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    assert!(origin + size * stride + size < src.len() && out.len() >= size * size);
    let t = taps256(w);
    let sp = src.as_ptr();
    let op = out.as_mut_ptr();
    if size < 32 {
        let rem = size % 16;
        let last = size - 16;
        // SAFETY: `origin + size * stride + size < src.len()`.
        let (mut t0a, mut t0b, mut t1a, mut t1b) = unsafe {
            let p0 = sp.add(origin);
            (
                load16_u8(p0),
                load16_u8(p0.add(1)),
                if rem != 0 {
                    load16_u8(p0.add(last))
                } else {
                    _mm256_setzero_si256()
                },
                if rem != 0 {
                    load16_u8(p0.add(last + 1))
                } else {
                    _mm256_setzero_si256()
                },
            )
        };
        for wy in 0..size {
            let bot = origin + (wy + 1) * stride;
            let row_off = wy * size;
            // SAFETY: `wy + 1 <= size` and `last + 16 == size`.
            unsafe {
                let pb = sp.add(bot);
                let b0a = load16_u8(pb);
                let b0b = load16_u8(pb.add(1));
                let v0 = bilinear_round_16_u8(t0a, t0b, b0a, b0b, t);
                _mm256_storeu_si256(op.add(row_off).cast(), v0);
                t0a = b0a;
                t0b = b0b;
                if rem != 0 {
                    let b1a = load16_u8(pb.add(last));
                    let b1b = load16_u8(pb.add(last + 1));
                    let v1 = bilinear_round_16_u8(t1a, t1b, b1a, b1b, t);
                    _mm256_storeu_si256(op.add(row_off + last).cast(), v1);
                    t1a = b1a;
                    t1b = b1b;
                }
            }
        }
        return;
    }
    for wy in 0..size {
        let top = origin + wy * stride;
        let row_off = wy * size;
        for x in chunk_starts_16(size) {
            // SAFETY: `x + 16 <= size`, so `top + x + 17 <= src.len()` and `row_off + x + 16 <= out.len()`.
            unsafe {
                let a = load16_u8(sp.add(top + x));
                let b = load16_u8(sp.add(top + x + 1));
                let c = load16_u8(sp.add(top + stride + x));
                let d = load16_u8(sp.add(top + stride + x + 1));
                let v = bilinear_round_16_u8(a, b, c, d, t);
                _mm256_storeu_si256(op.add(row_off + x).cast(), v);
            }
        }
    }
}

#[target_feature(enable = "avx2")]
pub(super) unsafe fn interp_window_planes(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    assert!(origin + size * stride + size < src.len() && out.len() >= size * size);
    let t = taps256(w);
    let sp = src.as_ptr();
    let op = out.as_mut_ptr();
    for wy in 0..size {
        let top = origin + wy * stride;
        let row_off = wy * size;
        for x in chunk_starts_16(size) {
            // SAFETY: `x + 16 <= size`, bounds asserted above.
            unsafe {
                let a = load16_i16(sp.add(top + x));
                let b = load16_i16(sp.add(top + x + 1));
                let c = load16_i16(sp.add(top + stride + x));
                let d = load16_i16(sp.add(top + stride + x + 1));
                let v = bilinear_round_16::<{ WEIGHT_BITS as i32 }>(a, b, c, d, t);
                _mm256_storeu_si256(op.add(row_off + x).cast(), v);
            }
        }
    }
}

#[cfg_attr(not(test), allow(dead_code))]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    assert!(
        origin + size * stride + size < src.len()
            && values.len() >= size * size
            && out.len() >= size * size
    );
    let t = taps256(w);
    let sp = src.as_ptr();
    let vp = values.as_ptr();
    let op = out.as_mut_ptr();
    for wy in 0..size {
        let top = origin + wy * stride;
        let row_off = wy * size;
        for x in chunk_starts_16(size) {
            // SAFETY: `x + 16 <= size`, bounds asserted above.
            unsafe {
                let a = load16_u8(sp.add(top + x));
                let b = load16_u8(sp.add(top + x + 1));
                let c = load16_u8(sp.add(top + stride + x));
                let d = load16_u8(sp.add(top + stride + x + 1));
                let val = bilinear_round_16::<{ VALUE_SHIFT as i32 }>(a, b, c, d, t);
                let diff = _mm256_sub_epi16(val, load16_i16(vp.add(row_off + x)));
                _mm256_storeu_si256(op.add(row_off + x).cast(), diff);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn difference_dot2(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
) -> (i64, i64) {
    let area = size * size;
    assert!(
        (16..=128).contains(&size)
            && origin + size * stride + size < src.len()
            && values.len() >= area
            && dx.len() >= area
            && dy.len() >= area
    );
    let t = taps256(w);
    let rem = size % 16;
    let last = size - 16;
    // SAFETY: `rem < 16`, `TAIL_MASK_16[rem]` holds 16 `i16` values (32 bytes).
    let tail_mask = unsafe { _mm256_loadu_si256(TAIL_MASK_16[rem].as_ptr().cast()) };
    let (mut sx, mut sy) = (0i64, 0i64);
    let sp = src.as_ptr();
    let vp = values.as_ptr();
    let xp = dx.as_ptr();
    let yp = dy.as_ptr();
    // Row-major with batched 32-bit flush: at most 16 chunks before flushing
    // (`16 * 2 * 8160^2 < 2^31`, exact without overflow), keeping all four
    // arrays sequential in L1 and cutting `flush256` from 21x to 3x for size 21.
    let chunks_per_row = size.div_ceil(16);
    let (mut acc_x, mut acc_y) = (_mm256_setzero_si256(), _mm256_setzero_si256());
    let mut pending = 0usize;
    for wy in 0..size {
        if pending + chunks_per_row > 16 {
            flush256(acc_x, &mut sx);
            flush256(acc_y, &mut sy);
            acc_x = _mm256_setzero_si256();
            acc_y = _mm256_setzero_si256();
            pending = 0;
        }
        let top = origin + wy * stride;
        let base = wy * size;
        let mut x = 0;
        while x + 16 <= size {
            // SAFETY: `x + 16 <= size`, bounds asserted above.
            unsafe {
                let a = load16_u8(sp.add(top + x));
                let b = load16_u8(sp.add(top + x + 1));
                let c = load16_u8(sp.add(top + stride + x));
                let d = load16_u8(sp.add(top + stride + x + 1));
                let val = bilinear_round_16_u8(a, b, c, d, t);
                let diff = _mm256_sub_epi16(val, load16_i16(vp.add(base + x)));
                acc_x =
                    _mm256_add_epi32(acc_x, _mm256_madd_epi16(diff, load16_i16(xp.add(base + x))));
                acc_y =
                    _mm256_add_epi32(acc_y, _mm256_madd_epi16(diff, load16_i16(yp.add(base + x))));
            }
            x += 16;
        }
        if rem != 0 {
            // SAFETY: `last = size - 16 >= 0`; overlap lanes masked to 0.
            unsafe {
                let a = load16_u8(sp.add(top + last));
                let b = load16_u8(sp.add(top + last + 1));
                let c = load16_u8(sp.add(top + stride + last));
                let d = load16_u8(sp.add(top + stride + last + 1));
                let val = bilinear_round_16_u8(a, b, c, d, t);
                let diff = _mm256_and_si256(
                    _mm256_sub_epi16(val, load16_i16(vp.add(base + last))),
                    tail_mask,
                );
                acc_x = _mm256_add_epi32(
                    acc_x,
                    _mm256_madd_epi16(diff, load16_i16(xp.add(base + last))),
                );
                acc_y = _mm256_add_epi32(
                    acc_y,
                    _mm256_madd_epi16(diff, load16_i16(yp.add(base + last))),
                );
            }
        }
        pending += chunks_per_row;
    }
    if pending != 0 {
        flush256(acc_x, &mut sx);
        flush256(acc_y, &mut sy);
    }
    (sx, sy)
}

#[inline(never)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn difference_abs_sum(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
) -> i64 {
    assert!(size >= 16 && origin + size * stride + size < src.len() && values.len() >= size * size);
    let t = taps256(w);
    let rem = size % 16;
    let last = size - 16;
    // SAFETY: `rem < 16`, `TAIL_MASK_16[rem]` holds 16 `i16` values (32 bytes).
    let tail_mask = unsafe { _mm256_loadu_si256(TAIL_MASK_16[rem].as_ptr().cast()) };
    let ones = _mm256_set1_epi16(1);
    let mut acc = _mm256_setzero_si256();
    let mut total = 0i64;
    let sp = src.as_ptr();
    let vp = values.as_ptr();
    for wy in 0..size {
        let top = origin + wy * stride;
        let base = wy * size;
        let mut x = 0;
        while x + 16 <= size {
            // SAFETY: `x + 16 <= size`, bounds asserted above.
            unsafe {
                let a = load16_u8(sp.add(top + x));
                let b = load16_u8(sp.add(top + x + 1));
                let c = load16_u8(sp.add(top + stride + x));
                let d = load16_u8(sp.add(top + stride + x + 1));
                let val = bilinear_round_16::<{ VALUE_SHIFT as i32 }>(a, b, c, d, t);
                let diff = _mm256_sub_epi16(val, load16_i16(vp.add(base + x)));
                acc = _mm256_add_epi32(acc, _mm256_madd_epi16(_mm256_abs_epi16(diff), ones));
            }
            x += 16;
        }
        if rem != 0 {
            // SAFETY: `last = size - 16 >= 0`; overlap lanes masked to 0.
            unsafe {
                let a = load16_u8(sp.add(top + last));
                let b = load16_u8(sp.add(top + last + 1));
                let c = load16_u8(sp.add(top + stride + last));
                let d = load16_u8(sp.add(top + stride + last + 1));
                let val = bilinear_round_16::<{ VALUE_SHIFT as i32 }>(a, b, c, d, t);
                let diff = _mm256_and_si256(
                    _mm256_sub_epi16(val, load16_i16(vp.add(base + last))),
                    tail_mask,
                );
                acc = _mm256_add_epi32(acc, _mm256_madd_epi16(_mm256_abs_epi16(diff), ones));
            }
        }
    }
    flush256(acc, &mut total);
    total
}

#[target_feature(enable = "avx2")]
pub(super) unsafe fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let n = a.len().min(b.len());
    let (mut xx, mut xy, mut yy) = (0i64, 0i64, 0i64);
    let (mut axx, mut axy, mut ayy) = (
        _mm256_setzero_si256(),
        _mm256_setzero_si256(),
        _mm256_setzero_si256(),
    );
    let mut pending = 0;
    let mut x = 0;
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    while x + 16 <= n {
        // SAFETY: `x + 16 <= n`, inside both slices.
        unsafe {
            let va = load16_i16(ap.add(x));
            let vb = load16_i16(bp.add(x));
            axx = _mm256_add_epi32(axx, _mm256_madd_epi16(va, va));
            axy = _mm256_add_epi32(axy, _mm256_madd_epi16(va, vb));
            ayy = _mm256_add_epi32(ayy, _mm256_madd_epi16(vb, vb));
        }
        x += 16;
        pending += 1;
        if pending == FLUSH_VECTORS {
            flush256(axx, &mut xx);
            flush256(axy, &mut xy);
            flush256(ayy, &mut yy);
            (axx, axy, ayy) = (
                _mm256_setzero_si256(),
                _mm256_setzero_si256(),
                _mm256_setzero_si256(),
            );
            pending = 0;
        }
    }
    flush256(axx, &mut xx);
    flush256(axy, &mut xy);
    flush256(ayy, &mut yy);
    for i in x..n {
        xx += a[i] as i64 * a[i] as i64;
        xy += a[i] as i64 * b[i] as i64;
        yy += b[i] as i64 * b[i] as i64;
    }
    (xx, xy, yy)
}

#[cfg_attr(not(test), allow(dead_code))]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let n = a.len().min(x.len()).min(y.len());
    let (mut sx, mut sy) = (0i64, 0i64);
    let (mut acc_x, mut acc_y) = (_mm256_setzero_si256(), _mm256_setzero_si256());
    let mut pending = 0;
    let mut i = 0;
    let ap = a.as_ptr();
    let xp = x.as_ptr();
    let yp = y.as_ptr();
    while i + 16 <= n {
        // SAFETY: `i + 16 <= n`, inside all three slices.
        unsafe {
            let va = load16_i16(ap.add(i));
            acc_x = _mm256_add_epi32(acc_x, _mm256_madd_epi16(va, load16_i16(xp.add(i))));
            acc_y = _mm256_add_epi32(acc_y, _mm256_madd_epi16(va, load16_i16(yp.add(i))));
        }
        i += 16;
        pending += 1;
        if pending == FLUSH_VECTORS {
            flush256(acc_x, &mut sx);
            flush256(acc_y, &mut sy);
            (acc_x, acc_y) = (_mm256_setzero_si256(), _mm256_setzero_si256());
            pending = 0;
        }
    }
    flush256(acc_x, &mut sx);
    flush256(acc_y, &mut sy);
    for k in i..n {
        sx += a[k] as i64 * x[k] as i64;
        sy += a[k] as i64 * y[k] as i64;
    }
    (sx, sy)
}

#[cfg_attr(not(test), allow(dead_code))]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn abs_sum(a: &[i16]) -> i64 {
    let n = a.len();
    let ones = _mm256_set1_epi16(1);
    let mut acc = _mm256_setzero_si256();
    let mut total = 0i64;
    let mut x = 0;
    let ap = a.as_ptr();
    while x + 16 <= n {
        // SAFETY: `x + 16 <= n`, inside `a`.
        unsafe {
            let v = _mm256_abs_epi16(load16_i16(ap.add(x)));
            acc = _mm256_add_epi32(acc, _mm256_madd_epi16(v, ones));
        }
        x += 16;
    }
    let sum128 = _mm_add_epi32(
        _mm256_castsi256_si128(acc),
        _mm256_extracti128_si256::<1>(acc),
    );
    flush128(sum128, &mut total);
    total + a[x..].iter().map(|&v| v.unsigned_abs() as i64).sum::<i64>()
}

#[target_feature(enable = "avx2")]
pub(super) unsafe fn scharr_vertical(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let n = smooth
        .len()
        .min(diff.len())
        .min(above.len())
        .min(row.len())
        .min(below.len());
    let three = _mm256_set1_epi16(3);
    let ten = _mm256_set1_epi16(10);
    let (ap, rp, bp) = (above.as_ptr(), row.as_ptr(), below.as_ptr());
    let (sp, dp) = (smooth.as_mut_ptr(), diff.as_mut_ptr());
    let mut x = 0;
    while x + 16 <= n {
        // SAFETY: `x + 16 <= n`, inside all five slices.
        unsafe {
            let a = load16_u8(ap.add(x));
            let r = load16_u8(rp.add(x));
            let b = load16_u8(bp.add(x));
            let s = _mm256_add_epi16(
                _mm256_mullo_epi16(_mm256_add_epi16(a, b), three),
                _mm256_mullo_epi16(r, ten),
            );
            let d = _mm256_sub_epi16(b, a);
            _mm256_storeu_si256(sp.add(x).cast(), s);
            _mm256_storeu_si256(dp.add(x).cast(), d);
        }
        x += 16;
    }
    if x < n && n >= 16 {
        let last = n - 16;
        // SAFETY: `last + 16 == n`, inside all five slices.
        unsafe {
            let a = load16_u8(ap.add(last));
            let r = load16_u8(rp.add(last));
            let b = load16_u8(bp.add(last));
            let s = _mm256_add_epi16(
                _mm256_mullo_epi16(_mm256_add_epi16(a, b), three),
                _mm256_mullo_epi16(r, ten),
            );
            let d = _mm256_sub_epi16(b, a);
            _mm256_storeu_si256(sp.add(last).cast(), s);
            _mm256_storeu_si256(dp.add(last).cast(), d);
        }
        return;
    }
    for i in x..n {
        let (a, r, b) = (above[i] as i16, row[i] as i16, below[i] as i16);
        smooth[i] = 3 * (a + b) + 10 * r;
        diff[i] = b - a;
    }
}

#[target_feature(enable = "avx2")]
pub(super) unsafe fn scharr_horizontal(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let n = smooth
        .len()
        .min(diff.len())
        .min(out_x.len())
        .min(out_y.len());
    let three = _mm256_set1_epi16(3);
    let ten = _mm256_set1_epi16(10);
    let (sp, dp) = (smooth.as_ptr(), diff.as_ptr());
    let (xp, yp) = (out_x.as_mut_ptr(), out_y.as_mut_ptr());
    let mut x = 1;
    while x + 16 < n {
        // SAFETY: `x >= 1` and `x + 16 < n`, so `x - 1 .. x + 17` is inside `0..n`.
        unsafe {
            let sl = load16_i16(sp.add(x - 1));
            let sr = load16_i16(sp.add(x + 1));
            let dl = load16_i16(dp.add(x - 1));
            let dc = load16_i16(dp.add(x));
            let dr = load16_i16(dp.add(x + 1));
            let dx = _mm256_sub_epi16(sr, sl);
            let dy = _mm256_add_epi16(
                _mm256_mullo_epi16(_mm256_add_epi16(dl, dr), three),
                _mm256_mullo_epi16(dc, ten),
            );
            _mm256_storeu_si256(xp.add(x).cast(), dx);
            _mm256_storeu_si256(yp.add(x).cast(), dy);
        }
        x += 16;
    }
    if x < n.saturating_sub(1) && n >= 18 {
        let last = n - 17;
        // SAFETY: `last >= 1` and `last + 16 == n - 1 < n`.
        unsafe {
            let sl = load16_i16(sp.add(last - 1));
            let sr = load16_i16(sp.add(last + 1));
            let dl = load16_i16(dp.add(last - 1));
            let dc = load16_i16(dp.add(last));
            let dr = load16_i16(dp.add(last + 1));
            let dx = _mm256_sub_epi16(sr, sl);
            let dy = _mm256_add_epi16(
                _mm256_mullo_epi16(_mm256_add_epi16(dl, dr), three),
                _mm256_mullo_epi16(dc, ten),
            );
            _mm256_storeu_si256(xp.add(last).cast(), dx);
            _mm256_storeu_si256(yp.add(last).cast(), dy);
        }
        return;
    }
    for i in x..n.saturating_sub(1) {
        out_x[i] = smooth[i + 1] - smooth[i - 1];
        out_y[i] = 3 * (diff[i - 1] + diff[i + 1]) + 10 * diff[i];
    }
}

/// Fused single-pass AVX2 window preparation for `size == 21` (`24x24` pixel
/// footprint starting at `origin = (y0 - 1) * stride + (x0 - 1)`).
///
/// Loads each source row twice (`0..16` and `8..24`), uses in-lane `vpalignr`
/// to extract every horizontal Scharr / bilinear tap in registers without
/// intermediate tile buffers, writes `out_values`, `out_dx`, `out_dy` (441
/// elements each), and returns the exact Gram `(xx, xy, yy)` sums.
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn prepare_window_21(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    assert!(origin + 23 * stride + 24 <= src.len());
    assert!(out_values.len() >= 441 && out_dx.len() >= 441 && out_dy.len() >= 441);
    let t = taps256(w);
    let sp = src.as_ptr();
    let vp = out_values.as_mut_ptr();
    let xp = out_dx.as_mut_ptr();
    let yp = out_dy.as_mut_ptr();
    let three = _mm256_set1_epi16(3);
    let ten = _mm256_set1_epi16(10);
    // `size = 21`, `rem = 5`: lanes `11..16` of the overlapping `x = 5..21` chunk
    // hold output cols `16..21` (not yet counted in Gram).
    // SAFETY: `TAIL_MASK_16[5]` holds 16 `i16` values (32 bytes).
    let tail_mask = unsafe { _mm256_loadu_si256(TAIL_MASK_16[5].as_ptr().cast()) };

    // SAFETY: caller asserted `origin + 23 * stride + 24 <= src.len()`.
    let load24 = |row_idx: usize| -> (__m256i, __m256i) {
        unsafe {
            let p = sp.add(origin + row_idx * stride);
            (load16_u8(p), load16_u8(p.add(8)))
        }
    };

    let (mut a0, mut a1) = load24(0);
    let (mut m0, mut m1) = load24(1);

    let z = _mm256_setzero_si256();
    let (mut pp_0, mut pp_1, mut pp_5, mut pp_6) = (z, z, z, z);
    let (mut px_0, mut px_1, mut px_5, mut px_6) = (z, z, z, z);
    let (mut py_0, mut py_1, mut py_5, mut py_6) = (z, z, z, z);

    let (mut xx, mut xy, mut yy) = (0i64, 0i64, 0i64);
    let (mut axx, mut axy, mut ayy) = (z, z, z);
    let mut pending = 0usize;

    for r in 0..22usize {
        let (b0, b1) = load24(r + 2);
        // Vertical Scharr on cols `0..16` (`s0, d0`) and `8..24` (`s1, d1`).
        let s0 = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_add_epi16(a0, b0), three),
            _mm256_mullo_epi16(m0, ten),
        );
        let s1 = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_add_epi16(a1, b1), three),
            _mm256_mullo_epi16(m1, ten),
        );
        let d0 = _mm256_sub_epi16(b0, a0);
        let d1 = _mm256_sub_epi16(b1, a1);

        // Horizontal Scharr for tap cols `1..17` (x=0..16 left), `2..18` (right),
        // `6..22` (x=5..21 left), and `7..23` (right), using in-lane `vpalignr`.
        let s_1 = _mm256_alignr_epi8::<2>(s1, s0);
        let s_2 = _mm256_alignr_epi8::<4>(s1, s0);
        let s_3 = _mm256_alignr_epi8::<6>(s1, s0);
        let s_5 = _mm256_alignr_epi8::<10>(s1, s0);
        let s_6 = _mm256_alignr_epi8::<12>(s1, s0);
        let s_7 = _mm256_alignr_epi8::<14>(s1, s0);
        let dx_0 = _mm256_sub_epi16(s_2, s0);
        let dx_1 = _mm256_sub_epi16(s_3, s_1);
        let dx_5 = _mm256_sub_epi16(s_7, s_5);
        let dx_6 = _mm256_sub_epi16(s1, s_6);

        let d_1 = _mm256_alignr_epi8::<2>(d1, d0);
        let d_2 = _mm256_alignr_epi8::<4>(d1, d0);
        let d_3 = _mm256_alignr_epi8::<6>(d1, d0);
        let d_5 = _mm256_alignr_epi8::<10>(d1, d0);
        let d_6 = _mm256_alignr_epi8::<12>(d1, d0);
        let d_7 = _mm256_alignr_epi8::<14>(d1, d0);
        let dy_0 = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_add_epi16(d0, d_2), three),
            _mm256_mullo_epi16(d_1, ten),
        );
        let dy_1 = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_add_epi16(d_1, d_3), three),
            _mm256_mullo_epi16(d_2, ten),
        );
        let dy_5 = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_add_epi16(d_5, d_7), three),
            _mm256_mullo_epi16(d_6, ten),
        );
        let dy_6 = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_add_epi16(d_6, d1), three),
            _mm256_mullo_epi16(d_7, ten),
        );

        let p_0 = _mm256_alignr_epi8::<2>(m1, m0);
        let p_1 = _mm256_alignr_epi8::<4>(m1, m0);
        let p_5 = _mm256_alignr_epi8::<12>(m1, m0);
        let p_6 = _mm256_alignr_epi8::<14>(m1, m0);

        if r > 0 {
            let base = (r - 1) * 21;
            let pv0 = bilinear_round_16_u8(pp_0, pp_1, p_0, p_1, t);
            let pv5 = bilinear_round_16_u8(pp_5, pp_6, p_5, p_6, t);
            let xv0 = bilinear_round_16::<{ WEIGHT_BITS as i32 }>(px_0, px_1, dx_0, dx_1, t);
            let xv5 = bilinear_round_16::<{ WEIGHT_BITS as i32 }>(px_5, px_6, dx_5, dx_6, t);
            let yv0 = bilinear_round_16::<{ WEIGHT_BITS as i32 }>(py_0, py_1, dy_0, dy_1, t);
            let yv5 = bilinear_round_16::<{ WEIGHT_BITS as i32 }>(py_5, py_6, dy_5, dy_6, t);

            // SAFETY: `base + 21 <= 441` in all three output slices.
            unsafe {
                _mm256_storeu_si256(vp.add(base).cast(), pv0);
                _mm256_storeu_si256(vp.add(base + 5).cast(), pv5);
                _mm256_storeu_si256(xp.add(base).cast(), xv0);
                _mm256_storeu_si256(xp.add(base + 5).cast(), xv5);
                _mm256_storeu_si256(yp.add(base).cast(), yv0);
                _mm256_storeu_si256(yp.add(base + 5).cast(), yv5);
            }

            // Flush before `16` vector products accumulate (`14 * 2 * 8160^2 < 2^31`).
            if pending >= 14 {
                flush256(axx, &mut xx);
                flush256(axy, &mut xy);
                flush256(ayy, &mut yy);
                (axx, axy, ayy) = (z, z, z);
                pending = 0;
            }
            let x5m = _mm256_and_si256(xv5, tail_mask);
            let y5m = _mm256_and_si256(yv5, tail_mask);
            axx = _mm256_add_epi32(
                axx,
                _mm256_add_epi32(_mm256_madd_epi16(xv0, xv0), _mm256_madd_epi16(x5m, x5m)),
            );
            axy = _mm256_add_epi32(
                axy,
                _mm256_add_epi32(_mm256_madd_epi16(xv0, yv0), _mm256_madd_epi16(x5m, y5m)),
            );
            ayy = _mm256_add_epi32(
                ayy,
                _mm256_add_epi32(_mm256_madd_epi16(yv0, yv0), _mm256_madd_epi16(y5m, y5m)),
            );
            pending += 2;
        }

        pp_0 = p_0;
        pp_1 = p_1;
        pp_5 = p_5;
        pp_6 = p_6;
        px_0 = dx_0;
        px_1 = dx_1;
        px_5 = dx_5;
        px_6 = dx_6;
        py_0 = dy_0;
        py_1 = dy_1;
        py_5 = dy_5;
        py_6 = dy_6;
        a0 = m0;
        a1 = m1;
        m0 = b0;
        m1 = b1;
    }

    if pending != 0 {
        flush256(axx, &mut xx);
        flush256(axy, &mut xy);
        flush256(ayy, &mut yy);
    }
    (xx, xy, yy)
}
