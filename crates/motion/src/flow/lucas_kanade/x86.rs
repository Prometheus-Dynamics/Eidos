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
    _mm_mullo_epi16, _mm_packs_epi32, _mm_packus_epi16, _mm_set1_epi16, _mm_set1_epi32,
    _mm_setzero_si128, _mm_slli_epi32, _mm_srai_epi32, _mm_storel_epi64, _mm_storeu_si128,
    _mm_sub_epi16, _mm_sub_epi32, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128,
};

use super::{Bilinear, VALUE_SHIFT, WEIGHT_BITS, scalar};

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

/// Bilinear pixel values of a window, in [`super::VALUE_ONE`] units.
pub(super) fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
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

/// The residual of a window: its bilinear pixel values minus the previous
/// patch's `values`, in [`super::VALUE_ONE`] units.
pub(super) fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    if size < 8 {
        return scalar::difference_window(src, stride, origin, size, w, values, out);
    }
    let taps = taps(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        let r0 = &src[top..top + size + 1];
        let r1 = &src[top + stride..top + stride + size + 1];
        let base = wy * size;
        for x in chunk_starts(size) {
            let (lo, hi) = bilinear_sums(
                load8_u8(&r0[x..]),
                load8_u8(&r0[x + 1..]),
                load8_u8(&r1[x..]),
                load8_u8(&r1[x + 1..]),
                taps,
            );
            let pixels = round_narrow::<{ VALUE_SHIFT as i32 }>(lo, hi);
            // SAFETY: SSE2 is the x86-64 baseline.
            let diff = unsafe { _mm_sub_epi16(pixels, load8_i16(&values[base + x..])) };
            store8_i16(&mut out[base + x..], diff);
        }
    }
}

/// Adds the four `i32` lanes of `lanes` into `total`.
#[inline(always)]
fn flush(lanes: __m128i, total: &mut i64) {
    let mut buf = [0i32; 4];
    // SAFETY: `buf` is 16 bytes; `storeu` writes exactly 16.
    unsafe { _mm_storeu_si128(buf.as_mut_ptr().cast(), lanes) };
    *total += buf.iter().map(|&v| v as i64).sum::<i64>();
}

/// The exact sum of products `a[i] * b[i]`, for values of magnitude at most
/// 8192 (see [`scalar::dot`]).
pub(super) fn dot(a: &[i16], b: &[i16]) -> i64 {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut total = 0i64;
    let mut acc = zero();
    let mut pending = 0;
    let mut x = 0;
    while x + 8 <= n {
        // SAFETY: SSE2 is the x86-64 baseline.
        acc = unsafe { _mm_add_epi32(acc, _mm_madd_epi16(load8_i16(&a[x..]), load8_i16(&b[x..]))) };
        x += 8;
        pending += 1;
        if pending == FLUSH_VECTORS {
            flush(acc, &mut total);
            acc = zero();
            pending = 0;
        }
    }
    flush(acc, &mut total);
    for i in x..n {
        total += a[i] as i64 * b[i] as i64;
    }
    total
}

/// The exact sum of absolute values.
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    let n = a.len();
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

/// One output row of the 2x2 area reduction: `out[x]` is the mean of
/// `top[2x]`, `top[2x + 1]`, `bottom[2x]` and `bottom[2x + 1]`, rounded as
/// `(a + b + c + d + 2) / 4`.
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let n = out.len();
    let ones = unsafe { _mm_set1_epi16(1) };
    let mut x = 0;
    while x + 8 <= n {
        // Sixteen source bytes make eight outputs: their pair sums come from
        // `pmaddwd` against ones, one 4-lane half at a time.
        let pairs = |s: &[u8]| -> (__m128i, __m128i) {
            let v = &s[2 * x..][..16];
            // SAFETY: `v` is 16 bytes; `loadu` reads exactly 16.
            let bytes = unsafe { _mm_loadu_si128(v.as_ptr().cast()) };
            let zero = zero();
            // SAFETY: SSE2 is the x86-64 baseline.
            unsafe {
                (
                    _mm_madd_epi16(_mm_unpacklo_epi8(bytes, zero), ones),
                    _mm_madd_epi16(_mm_unpackhi_epi8(bytes, zero), ones),
                )
            }
        };
        let (t_lo, t_hi) = pairs(top);
        let (b_lo, b_hi) = pairs(bottom);
        // SAFETY: SSE2 is the x86-64 baseline.
        let (lo, hi) = unsafe {
            let two = _mm_set1_epi32(2);
            (
                _mm_srai_epi32::<2>(_mm_add_epi32(_mm_add_epi32(t_lo, b_lo), two)),
                _mm_srai_epi32::<2>(_mm_add_epi32(_mm_add_epi32(t_hi, b_hi), two)),
            )
        };
        // SAFETY: SSE2 is the x86-64 baseline; the sums are at most 255.
        let packed = unsafe { _mm_packus_epi16(_mm_packs_epi32(lo, hi), zero()) };
        let out8 = &mut out[x..x + 8];
        // SAFETY: `out8` is 8 bytes; `storel` writes exactly 8.
        unsafe { _mm_storel_epi64(out8.as_mut_ptr().cast(), packed) };
        x += 8;
    }
    for x in x..n {
        let sum = top[2 * x] as u32
            + top[2 * x + 1] as u32
            + bottom[2 * x] as u32
            + bottom[2 * x + 1] as u32;
        out[x] = ((sum + 2) / 4) as u8;
    }
}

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
        for size in (1..=30).chain([41, 64]) {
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
                assert_eq!(dot(x, y), scalar::dot(x, y), "dot size {size}");
                assert_eq!(dot(x, x), scalar::dot(x, x), "dot size {size}");
                assert_eq!(
                    abs_sum(&want),
                    scalar::abs_sum(&want),
                    "abs_sum size {size}"
                );
            }
        }
    }

    #[test]
    fn dot_stays_exact_at_the_flush_bound() {
        // Every product at the extreme 8160 * 8160, over several flush blocks.
        for len in [8, 255, 256, 257, 441, 1000] {
            let a = vec![8160i16; len];
            let b = vec![-8160i16; len];
            assert_eq!(dot(&a, &b), scalar::dot(&a, &b), "len {len}");
        }
    }

    #[test]
    fn build_kernels_match_scalar_exactly() {
        let mut rng = Lcg(11);
        for width in (1..=40).chain([63, 64, 65, 1280]) {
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
