#![allow(unsafe_code)]
//! SSE2 window kernels of the sparse Lucas-Kanade tracker. The arithmetic is
//! the scalar kernels' (`scalar.rs`) lane for lane: 14-bit weights and 8-bit
//! or 16-bit taps go through `pmaddwd`, whose 32-bit pair sums are the
//! scalar products summed in the same wrapping `i32`, and the rounding
//! shifts and narrowings match, so the results are bit-identical.
//!
//! SSE2 is the x86-64 baseline, so these kernels need no runtime detection.
//! Every load is a slice read with its length checked, and only the
//! intrinsics themselves are `unsafe`.

use core::arch::x86_64::{
    __m128i, _mm_add_epi16, _mm_add_epi32, _mm_loadl_epi64, _mm_loadu_si128, _mm_madd_epi16,
    _mm_mullo_epi16, _mm_packs_epi32, _mm_set1_epi16, _mm_set1_epi32, _mm_setzero_si128,
    _mm_slli_epi32, _mm_srai_epi32, _mm_storeu_si128, _mm_sub_epi16, _mm_sub_epi32,
    _mm_unpackhi_epi16, _mm_unpacklo_epi8, _mm_unpacklo_epi16, _mm_xor_si128,
};

use super::{Bilinear, VALUE_SHIFT, WEIGHT_BITS, avx2, round_values, scalar};

/// Products of at most this many `i16` pairs are summed in 32-bit lanes
/// before they are flushed to 64 bits: 8 vectors of 4 pair sums, each pair
/// at most `2 * 8192 * 8192`, stay below `2^31`.
const FLUSH_VECTORS: usize = 8;

// The rounding shifts below are spelled as constants: the intrinsics take
// them as const generics.
const _: () = assert!(VALUE_SHIFT == 9 && WEIGHT_BITS == 14);

/// The four tap weights as `i16` pairs for `pmaddwd`: the top row's pair
/// `(w00, w01)` and the bottom row's `(w10, w11)`, each repeated across the
/// vector.
#[derive(Clone, Copy)]
struct Taps {
    top: __m128i,
    bottom: __m128i,
}

#[inline(always)]
fn taps(w: Bilinear) -> Taps {
    // The weights fit `i16`: each is at most `2^14`.
    let pair = |a: i32, b: i32| -> __m128i {
        let (a, b) = (a as i16, b as i16);
        // SAFETY: SSE2 is the x86-64 baseline.
        unsafe { _mm_set1_epi32(((b as u16 as u32) << 16 | a as u16 as u32) as i32) }
    };
    Taps {
        top: pair(w.w00, w.w01),
        bottom: pair(w.w10, w.w11),
    }
}

/// All-zero lanes.
#[inline(always)]
fn zero() -> __m128i {
    // SAFETY: SSE2 is the x86-64 baseline.
    unsafe { _mm_setzero_si128() }
}

/// Eight `u8` values from `s` (at least 8 long), widened to `i16`.
#[inline(always)]
fn load8_u8(s: &[u8]) -> __m128i {
    let v = &s[..8];
    // SAFETY: `v` is 8 bytes; `loadl` reads exactly 8.
    unsafe { _mm_unpacklo_epi8(_mm_loadl_epi64(v.as_ptr().cast()), zero()) }
}

/// Eight `i16` values from `s` (at least 8 long).
#[inline(always)]
fn load8_i16(s: &[i16]) -> __m128i {
    let v = &s[..8];
    // SAFETY: `v` is 16 bytes; `loadu` reads exactly 16.
    unsafe { _mm_loadu_si128(v.as_ptr().cast()) }
}

/// Stores eight `i16` lanes into `out` (at least 8 long).
#[inline(always)]
fn store8_i16(out: &mut [i16], v: __m128i) {
    let out = &mut out[..8];
    // SAFETY: `out` is 16 bytes; `storeu` writes exactly 16.
    unsafe { _mm_storeu_si128(out.as_mut_ptr().cast(), v) }
}

/// The eight bilinear sums of a row pair, as two vectors of four `i32`
/// lanes (pixels `0..4` and `4..8`), from the taps `a` and `b` (the row's
/// left and right taps) and `c` and `d` (the row below), each already
/// widened to `i16`.
#[inline(always)]
fn bilinear_sums(a: __m128i, b: __m128i, c: __m128i, d: __m128i, w: Taps) -> (__m128i, __m128i) {
    // SAFETY: SSE2 is the x86-64 baseline.
    unsafe {
        let top_lo = _mm_madd_epi16(_mm_unpacklo_epi16(a, b), w.top);
        let top_hi = _mm_madd_epi16(_mm_unpackhi_epi16(a, b), w.top);
        let bottom_lo = _mm_madd_epi16(_mm_unpacklo_epi16(c, d), w.bottom);
        let bottom_hi = _mm_madd_epi16(_mm_unpackhi_epi16(c, d), w.bottom);
        (
            _mm_add_epi32(top_lo, bottom_lo),
            _mm_add_epi32(top_hi, bottom_hi),
        )
    }
}

/// Rounds `i32` sums right by `SHIFT` bits, and narrows them to `i16`
/// (wrapping, as `as i16` does) in eight lanes.
#[inline(always)]
fn round_narrow<const SHIFT: i32>(lo: __m128i, hi: __m128i) -> __m128i {
    // SAFETY: SSE2 is the x86-64 baseline.
    unsafe {
        let half = _mm_set1_epi32(1 << (SHIFT - 1));
        let rounded = |v: __m128i| _mm_srai_epi32::<SHIFT>(_mm_add_epi32(v, half));
        // Truncate each lane to its low 16 bits, then pack exactly.
        let trunc = |v: __m128i| _mm_srai_epi32::<16>(_mm_slli_epi32::<16>(v));
        _mm_packs_epi32(trunc(rounded(lo)), trunc(rounded(hi)))
    }
}

/// Fused single-pass AVX2 window preparation for `size == 21`, returning
/// `None` when AVX2 is unavailable so the caller falls back to SSE2 passes.
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_window_21(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> Option<(i64, i64, i64)> {
    if !avx2::available() {
        return None;
    }
    // SAFETY: AVX2 is available (checked above); `avx2::prepare_window_21` asserts slice bounds.
    Some(unsafe { avx2::prepare_window_21(src, stride, origin, w, out_values, out_dx, out_dy) })
}

/// Bilinear pixel values of a window, in [`super::VALUE_ONE`] units.
pub(super) fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if size >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::interp_window_pixels(src, stride, origin, size, w, out) };
    }
    if size < 8 {
        return scalar::interp_window_pixels(src, stride, origin, size, w, out);
    }
    let taps = taps(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        let r0 = &src[top..top + size + 1];
        let r1 = &src[top + stride..top + stride + size + 1];
        let row = &mut out[wy * size..][..size];
        // Chunks of eight outputs; the last one ends at `size`, overlapping
        // its predecessor (the overlap stores the same values twice).
        for x in chunk_starts(size) {
            let (lo, hi) = bilinear_sums(
                load8_u8(&r0[x..]),
                load8_u8(&r0[x + 1..]),
                load8_u8(&r1[x..]),
                load8_u8(&r1[x + 1..]),
                taps,
            );
            store8_i16(
                &mut row[x..],
                round_narrow::<{ VALUE_SHIFT as i32 }>(lo, hi),
            );
        }
    }
}

/// The starts of the eight-output chunks covering a row of `size >= 8`: the
/// last chunk ends at `size`, overlapping its predecessor when `size` is not
/// a multiple of eight.
fn chunk_starts(size: usize) -> impl Iterator<Item = usize> {
    let last = size - 8;
    (0..=last)
        .step_by(8)
        .chain((!last.is_multiple_of(8)).then_some(last))
}

/// Bilinear derivatives of a window, at the Scharr scale.
pub(super) fn interp_window_planes(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if size >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::interp_window_planes(src, stride, origin, size, w, out) };
    }
    if size < 8 {
        return scalar::interp_window_planes(src, stride, origin, size, w, out);
    }
    let taps = taps(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        let r0 = &src[top..top + size + 1];
        let r1 = &src[top + stride..top + stride + size + 1];
        let row = &mut out[wy * size..][..size];
        for x in chunk_starts(size) {
            let (lo, hi) = bilinear_planes(
                load8_i16(&r0[x..]),
                load8_i16(&r0[x + 1..]),
                load8_i16(&r1[x..]),
                load8_i16(&r1[x + 1..]),
                taps,
            );
            store8_i16(
                &mut row[x..],
                round_narrow::<{ WEIGHT_BITS as i32 }>(lo, hi),
            );
        }
    }
}

/// [`bilinear_sums`] for `i16` taps: the same `pmaddwd` sums.
#[inline(always)]
fn bilinear_planes(a: __m128i, b: __m128i, c: __m128i, d: __m128i, w: Taps) -> (__m128i, __m128i) {
    bilinear_sums(a, b, c, d, w)
}

/// Adds the four `i32` lanes of `lanes` into `total`.
#[inline(always)]
fn flush(lanes: __m128i, total: &mut i64) {
    let mut buf = [0i32; 4];
    // SAFETY: `buf` is 16 bytes; `storeu` writes exactly 16.
    unsafe { _mm_storeu_si128(buf.as_mut_ptr().cast(), lanes) };
    *total += buf.iter().map(|&v| v as i64).sum::<i64>();
}

/// The Gram sums of two windows (see [`scalar::gram`]), one pass.
pub(super) fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let n = a.len().min(b.len());
    if n >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::gram(a, b) };
    }
    let (mut xx, mut xy, mut yy) = (0i64, 0i64, 0i64);
    let (mut axx, mut axy, mut ayy) = (zero(), zero(), zero());
    let mut pending = 0;
    let mut x = 0;
    while x + 8 <= n {
        let (va, vb) = (load8_i16(&a[x..]), load8_i16(&b[x..]));
        // SAFETY: SSE2 is the x86-64 baseline.
        unsafe {
            axx = _mm_add_epi32(axx, _mm_madd_epi16(va, va));
            axy = _mm_add_epi32(axy, _mm_madd_epi16(va, vb));
            ayy = _mm_add_epi32(ayy, _mm_madd_epi16(vb, vb));
        }
        x += 8;
        pending += 1;
        if pending == FLUSH_VECTORS {
            flush(axx, &mut xx);
            flush(axy, &mut xy);
            flush(ayy, &mut yy);
            (axx, axy, ayy) = (zero(), zero(), zero());
            pending = 0;
        }
    }
    flush(axx, &mut xx);
    flush(axy, &mut xy);
    flush(ayy, &mut yy);
    for i in x..n {
        xx += a[i] as i64 * a[i] as i64;
        xy += a[i] as i64 * b[i] as i64;
        yy += b[i] as i64 * b[i] as i64;
    }
    (xx, xy, yy)
}

/// The sums `(a . x, a . y)` of one window against two others (see
/// [`scalar::dot2`]), one pass over `a`.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let n = a.len().min(x.len()).min(y.len());
    if n >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::dot2(a, x, y) };
    }
    let (mut sx, mut sy) = (0i64, 0i64);
    let (mut acc_x, mut acc_y) = (zero(), zero());
    let mut pending = 0;
    let mut i = 0;
    while i + 8 <= n {
        let va = load8_i16(&a[i..]);
        // SAFETY: SSE2 is the x86-64 baseline.
        unsafe {
            acc_x = _mm_add_epi32(acc_x, _mm_madd_epi16(va, load8_i16(&x[i..])));
            acc_y = _mm_add_epi32(acc_y, _mm_madd_epi16(va, load8_i16(&y[i..])));
        }
        i += 8;
        pending += 1;
        if pending == FLUSH_VECTORS {
            flush(acc_x, &mut sx);
            flush(acc_y, &mut sy);
            (acc_x, acc_y) = (zero(), zero());
            pending = 0;
        }
    }
    flush(acc_x, &mut sx);
    flush(acc_y, &mut sy);
    for k in i..n {
        sx += a[k] as i64 * x[k] as i64;
        sy += a[k] as i64 * y[k] as i64;
    }
    (sx, sy)
}

/// The exact sum of absolute values.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    let n = a.len();
    if n >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::abs_sum(a) };
    }
    let mut total = 0i64;
    let mut acc = zero();
    let mut pending = 0;
    let mut x = 0;
    while x + 8 <= n {
        let v = load8_i16(&a[x..]);
        // Each half sign-extended to `i32`, then |u| = (u ^ s) - s with
        // s = u >> 31 (0 or -1 per lane).
        // SAFETY: SSE2 is the x86-64 baseline.
        let (lo, hi) = unsafe {
            (
                _mm_srai_epi32::<16>(_mm_unpacklo_epi16(v, v)),
                _mm_srai_epi32::<16>(_mm_unpackhi_epi16(v, v)),
            )
        };
        acc = unsafe { _mm_add_epi32(acc, _mm_add_epi32(abs32(lo), abs32(hi))) };
        x += 8;
        pending += 1;
        if pending == FLUSH_VECTORS {
            flush(acc, &mut total);
            acc = zero();
            pending = 0;
        }
    }
    flush(acc, &mut total);
    total + a[x..].iter().map(|&v| v.unsigned_abs() as i64).sum::<i64>()
}

/// The absolute value of each `i32` lane.
#[inline(always)]
fn abs32(u: __m128i) -> __m128i {
    // SAFETY: SSE2 is the x86-64 baseline.
    unsafe {
        let s = _mm_srai_epi32::<31>(u);
        _mm_sub_epi32(_mm_xor_si128(u, s), s)
    }
}

/// The vertical pass of the Scharr derivative over one row:
/// `smooth = 3 * (above + below) + 10 * row` and `diff = below - above`.
pub(super) fn scharr_vertical(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let n = smooth.len();
    if n >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::scharr_vertical(above, row, below, smooth, diff) };
    }
    let mut x = 0;
    while x + 8 <= n {
        let (a, r, b) = (
            load8_u8(&above[x..]),
            load8_u8(&row[x..]),
            load8_u8(&below[x..]),
        );
        // SAFETY: SSE2 is the x86-64 baseline. Every value fits `i16`:
        // at most 3 * 510 + 10 * 255.
        let (s, d) = unsafe {
            let sum = _mm_add_epi16(a, b);
            let three = _mm_set1_epi16(3);
            let ten = _mm_set1_epi16(10);
            (
                _mm_add_epi16(_mm_mullo_epi16(sum, three), _mm_mullo_epi16(r, ten)),
                _mm_sub_epi16(b, a),
            )
        };
        store8_i16(&mut smooth[x..], s);
        store8_i16(&mut diff[x..], d);
        x += 8;
    }
    for i in x..n {
        let (a, r, b) = (above[i] as i16, row[i] as i16, below[i] as i16);
        smooth[i] = 3 * (a + b) + 10 * r;
        diff[i] = b - a;
    }
}

/// The horizontal pass at the interior columns `1..n - 1` of a row of `n`:
/// `dx = smooth[x + 1] - smooth[x - 1]` and
/// `dy = 3 * (diff[x - 1] + diff[x + 1]) + 10 * diff[x]`.
pub(super) fn scharr_horizontal(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let n = smooth.len();
    if n > 17 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::scharr_horizontal(smooth, diff, out_x, out_y) };
    }
    let mut x = 1;
    // Chunks of eight interior columns `x..x + 8`, reading one column either
    // side of them.
    while x + 8 < n {
        let (sl, sr) = (load8_i16(&smooth[x - 1..]), load8_i16(&smooth[x + 1..]));
        let (dl, dr, dc) = (
            load8_i16(&diff[x - 1..]),
            load8_i16(&diff[x + 1..]),
            load8_i16(&diff[x..]),
        );
        // SAFETY: SSE2 is the x86-64 baseline. The sums fit `i16`: the
        // differences are at most 4080 and the Scharr sums at most 4080.
        let (dx, dy) = unsafe {
            (
                _mm_sub_epi16(sr, sl),
                _mm_add_epi16(
                    _mm_mullo_epi16(_mm_add_epi16(dl, dr), _mm_set1_epi16(3)),
                    _mm_mullo_epi16(dc, _mm_set1_epi16(10)),
                ),
            )
        };
        store8_i16(&mut out_x[x..], dx);
        store8_i16(&mut out_y[x..], dy);
        x += 8;
    }
    for x in x..n.saturating_sub(1) {
        out_x[x] = smooth[x + 1] - smooth[x - 1];
        out_y[x] = 3 * (diff[x - 1] + diff[x + 1]) + 10 * diff[x];
    }
}

/// The residual of a window: its bilinear pixel values minus the previous
/// patch's `values`, in [`super::VALUE_ONE`] units.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    if size >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::difference_window(src, stride, origin, size, w, values, out) };
    }
    if size < 8 {
        return scalar::difference_window(src, stride, origin, size, w, values, out);
    }
    let taps = taps(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        let r0 = &src[top..top + size + 1];
        let r1 = &src[top + stride..top + stride + size + 1];
        let base = wy * size;
        let vals = &values[base..][..size];
        let row = &mut out[base..][..size];
        for x in chunk_starts(size) {
            let (lo, hi) = bilinear_sums(
                load8_u8(&r0[x..]),
                load8_u8(&r0[x + 1..]),
                load8_u8(&r1[x..]),
                load8_u8(&r1[x + 1..]),
                taps,
            );
            let val = round_narrow::<{ VALUE_SHIFT as i32 }>(lo, hi);
            // SAFETY: SSE2 is the x86-64 baseline.
            let diff = unsafe { _mm_sub_epi16(val, load8_i16(&vals[x..])) };
            store8_i16(&mut row[x..], diff);
        }
    }
}

/// Fused residual + `(diff . dx, diff . dy)` without writing a residual buffer.
#[allow(clippy::too_many_arguments)]
pub(super) fn difference_dot2(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
    scratch: &mut [i16],
) -> (i64, i64) {
    if (16..=128).contains(&size) && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::difference_dot2(src, stride, origin, size, w, values, dx, dy) };
    }
    if size < 8 {
        return scalar::difference_dot2(src, stride, origin, size, w, values, dx, dy, scratch);
    }
    let taps = taps(w);
    let (w00, w01, w10, w11) = (
        w.w00 as i16 as i32,
        w.w01 as i16 as i32,
        w.w10 as i16 as i32,
        w.w11 as i16 as i32,
    );
    let (mut sx, mut sy) = (0i64, 0i64);
    let (mut acc_x, mut acc_y) = (zero(), zero());
    let mut pending = 0;
    for wy in 0..size {
        let top = origin + wy * stride;
        let r0 = &src[top..top + size + 1];
        let r1 = &src[top + stride..top + stride + size + 1];
        let base = wy * size;
        let (vals, gx, gy) = (
            &values[base..][..size],
            &dx[base..][..size],
            &dy[base..][..size],
        );
        let mut x = 0;
        while x + 8 <= size {
            let (lo, hi) = bilinear_sums(
                load8_u8(&r0[x..]),
                load8_u8(&r0[x + 1..]),
                load8_u8(&r1[x..]),
                load8_u8(&r1[x + 1..]),
                taps,
            );
            let val = round_narrow::<{ VALUE_SHIFT as i32 }>(lo, hi);
            // SAFETY: SSE2 is the x86-64 baseline.
            unsafe {
                let diff = _mm_sub_epi16(val, load8_i16(&vals[x..]));
                acc_x = _mm_add_epi32(acc_x, _mm_madd_epi16(diff, load8_i16(&gx[x..])));
                acc_y = _mm_add_epi32(acc_y, _mm_madd_epi16(diff, load8_i16(&gy[x..])));
            }
            x += 8;
            pending += 1;
            if pending == FLUSH_VECTORS {
                flush(acc_x, &mut sx);
                flush(acc_y, &mut sy);
                (acc_x, acc_y) = (zero(), zero());
                pending = 0;
            }
        }
        for k in x..size {
            let acc = r0[k] as i32 * w00
                + r0[k + 1] as i32 * w01
                + r1[k] as i32 * w10
                + r1[k + 1] as i32 * w11;
            let diff = (round_values(acc) - vals[k] as i32) as i16 as i64;
            sx += diff * gx[k] as i64;
            sy += diff * gy[k] as i64;
        }
    }
    flush(acc_x, &mut sx);
    flush(acc_y, &mut sy);
    (sx, sy)
}

/// Fused residual + sum of absolute values without writing a residual buffer.
#[allow(clippy::too_many_arguments)]
pub(super) fn difference_abs_sum(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    scratch: &mut [i16],
) -> i64 {
    if size >= 16 && avx2::available() {
        // SAFETY: AVX2 is present (checked above).
        return unsafe { avx2::difference_abs_sum(src, stride, origin, size, w, values) };
    }
    if size < 8 {
        return scalar::difference_abs_sum(src, stride, origin, size, w, values, scratch);
    }
    let taps = taps(w);
    let (w00, w01, w10, w11) = (
        w.w00 as i16 as i32,
        w.w01 as i16 as i32,
        w.w10 as i16 as i32,
        w.w11 as i16 as i32,
    );
    let mut total = 0i64;
    let mut acc = zero();
    let mut pending = 0;
    for wy in 0..size {
        let top = origin + wy * stride;
        let r0 = &src[top..top + size + 1];
        let r1 = &src[top + stride..top + stride + size + 1];
        let vals = &values[wy * size..][..size];
        let mut x = 0;
        while x + 8 <= size {
            let (lo, hi) = bilinear_sums(
                load8_u8(&r0[x..]),
                load8_u8(&r0[x + 1..]),
                load8_u8(&r1[x..]),
                load8_u8(&r1[x + 1..]),
                taps,
            );
            let val = round_narrow::<{ VALUE_SHIFT as i32 }>(lo, hi);
            // SAFETY: SSE2 is the x86-64 baseline.
            unsafe {
                let diff = _mm_sub_epi16(val, load8_i16(&vals[x..]));
                let dlo = _mm_srai_epi32::<16>(_mm_unpacklo_epi16(diff, diff));
                let dhi = _mm_srai_epi32::<16>(_mm_unpackhi_epi16(diff, diff));
                acc = _mm_add_epi32(acc, _mm_add_epi32(abs32(dlo), abs32(dhi)));
            }
            x += 8;
            pending += 1;
            if pending == FLUSH_VECTORS {
                flush(acc, &mut total);
                acc = zero();
                pending = 0;
            }
        }
        for k in x..size {
            let s = r0[k] as i32 * w00
                + r0[k + 1] as i32 * w01
                + r1[k] as i32 * w10
                + r1[k + 1] as i32 * w11;
            let diff = (round_values(s) - vals[k] as i32) as i16;
            total += diff.unsigned_abs() as i64;
        }
    }
    flush(acc, &mut total);
    total
}

/// The 2x2 area reduction is the scalar kernel on x86 (it measured faster there).
pub(super) use super::scalar::{gather_row_i16, gather_row_u8, reduce_row};

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0 >> 8
        }

        fn pixel(&mut self) -> u8 {
            // Extremes in the mix: flat 0 and 255 runs as well as noise.
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }

        fn derivative(&mut self) -> i16 {
            // Scharr derivatives reach 8160 in magnitude.
            let v = (self.next() % 16321) as i32 - 8160;
            v as i16
        }

        fn fraction(&mut self) -> f32 {
            (self.next() % 1000) as f32 / 1000.0
        }
    }

    #[test]
    fn window_kernels_match_scalar_exactly() {
        let mut rng = Lcg(7);
        for size in (1..=72).chain([95]) {
            for _ in 0..40 {
                let w = Bilinear::new(rng.fraction(), rng.fraction());
                // A window inside a source with a row of slack on each side.
                let stride = size + 1 + (rng.next() % 5) as usize;
                let origin = (rng.next() % 4) as usize;
                let len = origin + size * stride + size + 1 + stride;
                let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();
                let derivs_x: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                let derivs_y: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                let values: Vec<i16> = (0..size * size).map(|_| rng.pixel() as i16 * 32).collect();

                let (mut want, mut got) = (vec![0i16; size * size], vec![0i16; size * size]);
                scalar::interp_window_pixels(&pixels, stride, origin, size, w, &mut want);
                interp_window_pixels(&pixels, stride, origin, size, w, &mut got);
                assert_eq!(got, want, "interp_window_pixels size {size}");

                scalar::interp_window_planes(&derivs_x, stride, origin, size, w, &mut want);
                interp_window_planes(&derivs_x, stride, origin, size, w, &mut got);
                assert_eq!(got, want, "interp_window_planes size {size}");

                scalar::difference_window(&pixels, stride, origin, size, w, &values, &mut want);
                difference_window(&pixels, stride, origin, size, w, &values, &mut got);
                assert_eq!(got, want, "difference_window size {size}");

                let (x, y) = (&derivs_x[..size * size], &derivs_y[..size * size]);
                assert_eq!(gram(x, y), scalar::gram(x, y), "gram size {size}");
                assert_eq!(
                    dot2(&values, x, y),
                    scalar::dot2(&values, x, y),
                    "dot2 size {size}"
                );
                assert_eq!(
                    abs_sum(&want),
                    scalar::abs_sum(&want),
                    "abs_sum size {size}"
                );
                assert_eq!(
                    difference_dot2(&pixels, stride, origin, size, w, &values, x, y, &mut got),
                    scalar::dot2(&want, x, y),
                    "difference_dot2 size {size}"
                );
                assert_eq!(
                    difference_abs_sum(&pixels, stride, origin, size, w, &values, &mut got),
                    scalar::abs_sum(&want),
                    "difference_abs_sum size {size}"
                );
            }
        }
    }

    #[test]
    fn prepare_window_21_matches_multipass_exactly() {
        let mut rng = Lcg(211);
        for _ in 0..80 {
            let w = Bilinear::new(rng.fraction(), rng.fraction());
            let stride = 24 + (rng.next() % 13) as usize;
            let origin = (rng.next() % 7) as usize;
            let len = origin + 24 * stride + 24;
            let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();

            let mut want_v = vec![0i16; 441];
            let mut want_dx = vec![0i16; 441];
            let mut want_dy = vec![0i16; 441];
            scalar::interp_window_pixels(&pixels, stride, origin + stride + 1, 21, w, &mut want_v);
            let mut smooth = vec![0i16; 24];
            let mut diff = vec![0i16; 24];
            let mut tile_dx = vec![0i16; 22 * 24];
            let mut tile_dy = vec![0i16; 22 * 24];
            for r in 0..22 {
                let above = &pixels[origin + r * stride..][..24];
                let mid = &pixels[origin + (r + 1) * stride..][..24];
                let below = &pixels[origin + (r + 2) * stride..][..24];
                scalar::scharr_vertical(above, mid, below, &mut smooth, &mut diff);
                scalar::scharr_horizontal(
                    &smooth,
                    &diff,
                    &mut tile_dx[r * 24..][..24],
                    &mut tile_dy[r * 24..][..24],
                );
            }
            scalar::interp_window_planes(&tile_dx, 24, 1, 21, w, &mut want_dx);
            scalar::interp_window_planes(&tile_dy, 24, 1, 21, w, &mut want_dy);
            let want_gram = scalar::gram(&want_dx, &want_dy);

            let mut got_v = vec![0i16; 441];
            let mut got_dx = vec![0i16; 441];
            let mut got_dy = vec![0i16; 441];
            if let Some(got_gram) = prepare_window_21(
                &pixels,
                stride,
                origin,
                w,
                &mut got_v,
                &mut got_dx,
                &mut got_dy,
            ) {
                assert_eq!(got_v, want_v, "prepare_window_21 values mismatch");
                assert_eq!(got_dx, want_dx, "prepare_window_21 dx mismatch");
                assert_eq!(got_dy, want_dy, "prepare_window_21 dy mismatch");
                assert_eq!(got_gram, want_gram, "prepare_window_21 gram mismatch");
            }
        }
    }

    #[test]
    fn gram_stays_exact_at_the_flush_bound() {
        // Every product at the extreme 8160 * 8160, over several flush blocks.
        for len in [8, 255, 256, 257, 441, 1000] {
            let a = vec![8160i16; len];
            let b = vec![-8160i16; len];
            assert_eq!(gram(&a, &b), scalar::gram(&a, &b), "len {len}");
            assert_eq!(dot2(&a, &b, &b), scalar::dot2(&a, &b, &b), "len {len}");
        }
    }

    #[test]
    fn build_kernels_match_scalar_exactly() {
        let mut rng = Lcg(11);
        for width in (1..=72).chain([95, 127, 129, 1280]) {
            let row =
                |rng: &mut Lcg, n: usize| -> Vec<u8> { (0..n).map(|_| rng.pixel()).collect() };
            let (above, mid, below) = (
                row(&mut rng, width),
                row(&mut rng, width),
                row(&mut rng, width),
            );
            let (mut smooth_want, mut diff_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut smooth_got, mut diff_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_vertical(&above, &mid, &below, &mut smooth_want, &mut diff_want);
            scharr_vertical(&above, &mid, &below, &mut smooth_got, &mut diff_got);
            assert_eq!(smooth_got, smooth_want, "smooth width {width}");
            assert_eq!(diff_got, diff_want, "diff width {width}");

            let (mut x_want, mut y_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut x_got, mut y_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_horizontal(&smooth_want, &diff_want, &mut x_want, &mut y_want);
            scharr_horizontal(&smooth_want, &diff_want, &mut x_got, &mut y_got);
            assert_eq!(x_got, x_want, "dx width {width}");
            assert_eq!(y_got, y_want, "dy width {width}");

            // A reduction reads two rows of 2 * width pixels.
            let top = row(&mut rng, 2 * width);
            let bottom = row(&mut rng, 2 * width);
            let (mut want, mut got) = (vec![0u8; width], vec![0u8; width]);
            scalar::reduce_row(&top, &bottom, &mut want);
            reduce_row(&top, &bottom, &mut got);
            assert_eq!(got, want, "reduce width {width}");
        }
    }
}
