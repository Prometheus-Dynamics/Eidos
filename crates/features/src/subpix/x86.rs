#![allow(unsafe_code)]
//! x86_64 AVX2 forms of the sub-pixel refiner's two loops (`subpix.rs`): a
//! patch row of `getRectSubPix`'s incremental bilinear form, four outputs a
//! step, and the window's gradient sums, each pixel's terms in `f64` lanes
//! four pixels a step. Every value takes the scalar operations in their
//! order (no fused multiply-add) and the five sums still add one pixel at a
//! time in window order, so both are the scalar results bit for bit (x86
//! keeps subnormals with the default MXCSR). A CPU without AVX2 runs the
//! scalar loops.

use core::arch::x86_64::{
    __m128, __m128d, __m128i, __m256d, _mm_add_pd, _mm_add_ps, _mm_alignr_epi8, _mm_castps_si128,
    _mm_castsi128_ps, _mm_cvtepi32_ps, _mm_cvtepu8_epi32, _mm_cvtps_pd, _mm_cvtsd_f64,
    _mm_cvtss_f32, _mm_loadl_epi64, _mm_loadu_ps, _mm_loadu_si32, _mm_mul_pd, _mm_mul_ps,
    _mm_set_pd, _mm_set_ps, _mm_set1_pd, _mm_set1_ps, _mm_shuffle_ps, _mm_storeu_ps, _mm_sub_ps,
    _mm_unpackhi_pd, _mm256_add_pd, _mm256_castpd256_pd128, _mm256_cvtpd_ps, _mm256_cvtps_pd,
    _mm256_extractf128_pd, _mm256_mul_pd, _mm256_set_pd, _mm256_set1_pd,
};
use eidos_core::CvBackendKind;
use eidos_frame::BorrowedLuma;

use super::scalar;

#[inline]
fn avx2() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// The backend `gradient_sums` runs on this CPU.
pub(super) fn backend() -> CvBackendKind {
    if avx2() {
        CvBackendKind::X86Avx2
    } else {
        CvBackendKind::Scalar
    }
}

/// Four bytes from `bytes[at..]` as `f32` lanes.
///
/// # Safety
/// `at + 4 <= bytes.len()`.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn four(bytes: &[u8], at: usize) -> __m128 {
    // SAFETY: the caller keeps the 4-byte load inside `bytes`.
    let word = unsafe { _mm_loadu_si32(bytes.as_ptr().add(at)) };
    _mm_cvtepi32_ps(_mm_cvtepu8_epi32(word))
}

/// One patch row (see `scalar::sub_pix_row_from`): the taps `t` four at a
/// step, each output the previous tap's carried part plus its own; false,
/// with nothing written, without AVX2.
#[cfg(test)]
pub(super) fn sub_pix_row(
    row: &[u8],
    next: &[u8],
    weights: (f32, f32, f64),
    first: f32,
    out: &mut [f32],
) -> bool {
    if !avx2() {
        return false;
    }
    // SAFETY: AVX2 is present (checked above).
    unsafe { sub_pix_row_avx2(row, next, weights, first, out) };
    true
}

/// Whole interior `win_w x win_h` patch of `rect_sub_pix` in one AVX2 entry,
/// hoisting feature detection and vector broadcasts across all rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn rect_sub_pix(
    image: &BorrowedLuma<'_>,
    ix: usize,
    iy: usize,
    win_w: usize,
    win_h: usize,
    a: f32,
    b: f32,
    dst: &mut [f32],
) -> bool {
    if !avx2() {
        return false;
    }
    // SAFETY: AVX2 is present (checked above).
    unsafe { rect_sub_pix_avx2(image, ix, iy, win_w, win_h, a, b, dst) };
    true
}

#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
unsafe fn rect_sub_pix_avx2(
    image: &BorrowedLuma<'_>,
    ix: usize,
    iy: usize,
    win_w: usize,
    win_h: usize,
    a: f32,
    b: f32,
    dst: &mut [f32],
) {
    let a12 = a * (1.0 - b);
    let a22 = a * b;
    let b1 = 1.0 - b;
    let b2 = b;
    let s = (1.0 - f64::from(a)) / f64::from(a);
    let (w12, w22, sd) = (_mm_set1_ps(a12), _mm_set1_ps(a22), _mm256_set1_pd(s));
    let one_minus_a = 1.0 - a;
    for i in 0..win_h {
        let row = &image.line(iy + i)[ix..];
        let next = &image.line(iy + i + 1)[ix..];
        let out = &mut dst[i * win_w..(i + 1) * win_w];
        let first = one_minus_a * (b1 * f32::from(row[0]) + b2 * f32::from(next[0]));
        sub_pix_row_avx2_inner(row, next, (a12, a22, s), (w12, w22, sd), first, out);
    }
}

#[cfg(test)]
#[target_feature(enable = "avx2")]
fn sub_pix_row_avx2(
    row: &[u8],
    next: &[u8],
    (a12, a22, s): (f32, f32, f64),
    first: f32,
    out: &mut [f32],
) {
    let (w12, w22, sd) = (_mm_set1_ps(a12), _mm_set1_ps(a22), _mm256_set1_pd(s));
    sub_pix_row_avx2_inner(row, next, (a12, a22, s), (w12, w22, sd), first, out);
}

#[inline]
#[target_feature(enable = "avx2")]
fn sub_pix_row_avx2_inner(
    row: &[u8],
    next: &[u8],
    (a12, a22, s): (f32, f32, f64),
    (w12, w22, sd): (__m128, __m128, __m256d),
    first: f32,
    out: &mut [f32],
) {
    let n = out.len();
    let mut carry = _mm_set_ps(first, 0.0, 0.0, 0.0);
    let mut j = 0;
    // The byte loads read `j + 1..j + 5`.
    while j + 4 <= n && j + 5 <= row.len().min(next.len()) {
        // SAFETY: `j + 5` bytes of both rows, `j + 4` outputs.
        unsafe {
            let t = _mm_add_ps(
                _mm_mul_ps(w12, four(row, j + 1)),
                _mm_mul_ps(w22, four(next, j + 1)),
            );
            let part = _mm256_cvtpd_ps(_mm256_mul_pd(_mm256_cvtps_pd(t), sd));
            // The carried parts of the outputs: the last step's top lane,
            // then this step's first three.
            let carried = _mm_castsi128_ps(_mm_alignr_epi8::<12>(
                _mm_castps_si128(part),
                _mm_castps_si128(carry),
            ));
            _mm_storeu_ps(out.as_mut_ptr().add(j), _mm_add_ps(carried, t));
            carry = part;
        }
        j += 4;
    }
    let prev = _mm_cvtss_f32(_mm_shuffle_ps::<0xff>(carry, carry));
    scalar::sub_pix_row_from(row, next, (a12, a22, s), prev, j, out);
}

/// The window's five gradient sums (see `scalar::gradient_sums`); `None`
/// without AVX2.
pub(super) fn gradient_sums(
    patch: &[f32],
    weights: &[f32],
    window: (usize, usize),
    half: (usize, usize),
) -> Option<[f64; 5]> {
    if !avx2() {
        return None;
    }
    // SAFETY: AVX2 is present (checked above).
    Some(unsafe { gradient_sums_avx2(patch, weights, window, half) })
}

#[target_feature(enable = "avx2")]
fn gradient_sums_avx2(
    patch: &[f32],
    weights: &[f32],
    (win_w, win_h): (usize, usize),
    (hw, hh): (usize, usize),
) -> [f64; 5] {
    let pw = win_w + 2;
    assert!(patch.len() >= pw * (win_h + 2) && weights.len() >= win_w * win_h);
    let mut sums = [0.0f64; 5];
    let hw_f = hw as f64;
    let px_init = _mm256_set_pd(3.0 - hw_f, 2.0 - hw_f, 1.0 - hw_f, -hw_f);
    let step4 = _mm256_set1_pd(4.0);
    for i in 0..win_h {
        let py_s = i as f64 - hh as f64;
        let py = _mm256_set1_pd(py_s);
        let row = &patch[(i + 1) * pw..(i + 2) * pw];
        let above = &patch[i * pw..(i + 1) * pw];
        let below = &patch[(i + 2) * pw..(i + 3) * pw];
        let weights = &weights[i * win_w..(i + 1) * win_w];
        let mut px = px_init;
        let mut j = 0;
        while j + 4 <= win_w {
            // SAFETY: `j + 4 <= win_w`: the loads read `j..j + 6` of the
            // patch rows (`win_w + 2` long) and `j..j + 4` of the weights.
            let (tgx, tgy, m) = unsafe {
                (
                    _mm_sub_ps(
                        _mm_loadu_ps(row.as_ptr().add(j + 2)),
                        _mm_loadu_ps(row.as_ptr().add(j)),
                    ),
                    _mm_sub_ps(
                        _mm_loadu_ps(below.as_ptr().add(j + 1)),
                        _mm_loadu_ps(above.as_ptr().add(j + 1)),
                    ),
                    _mm_loadu_ps(weights.as_ptr().add(j)),
                )
            };
            let (tgx, tgy, m) = (
                _mm256_cvtps_pd(tgx),
                _mm256_cvtps_pd(tgy),
                _mm256_cvtps_pd(m),
            );
            let gxx = _mm256_mul_pd(_mm256_mul_pd(tgx, tgx), m);
            let gxy = _mm256_mul_pd(_mm256_mul_pd(tgx, tgy), m);
            let gyy = _mm256_mul_pd(_mm256_mul_pd(tgy, tgy), m);
            let terms = [
                gxx,
                gxy,
                gyy,
                _mm256_add_pd(_mm256_mul_pd(gxx, px), _mm256_mul_pd(gxy, py)),
                _mm256_add_pd(_mm256_mul_pd(gxy, px), _mm256_mul_pd(gyy, py)),
            ];
            add4(&mut sums, &terms);
            px = _mm256_add_pd(px, step4);
            j += 4;
        }
        if j + 2 <= win_w {
            // SAFETY: `j + 2 <= win_w`, so `j + 4 <= win_w + 2` (2 floats = 8 bytes).
            let (tgx, tgy, m) = unsafe {
                let load2 = |p: *const f32| _mm_castsi128_ps(_mm_loadl_epi64(p as *const __m128i));
                let r_hi = load2(row.as_ptr().add(j + 2));
                let r_lo = load2(row.as_ptr().add(j));
                let b_v = load2(below.as_ptr().add(j + 1));
                let a_v = load2(above.as_ptr().add(j + 1));
                let w_v = load2(weights.as_ptr().add(j));
                (
                    _mm_cvtps_pd(_mm_sub_ps(r_hi, r_lo)),
                    _mm_cvtps_pd(_mm_sub_ps(b_v, a_v)),
                    _mm_cvtps_pd(w_v),
                )
            };
            let px2 = _mm_set_pd((j + 1) as f64 - hw_f, j as f64 - hw_f);
            let py2 = _mm_set1_pd(py_s);
            let gxx = _mm_mul_pd(_mm_mul_pd(tgx, tgx), m);
            let gxy = _mm_mul_pd(_mm_mul_pd(tgx, tgy), m);
            let gyy = _mm_mul_pd(_mm_mul_pd(tgy, tgy), m);
            let terms = [
                gxx,
                gxy,
                gyy,
                _mm_add_pd(_mm_mul_pd(gxx, px2), _mm_mul_pd(gxy, py2)),
                _mm_add_pd(_mm_mul_pd(gxy, px2), _mm_mul_pd(gyy, py2)),
            ];
            add2(&mut sums, &terms);
            j += 2;
        }
        for j in j..win_w {
            // The scalar loop's pixel (`scalar::gradient_sums`).
            let m = f64::from(weights[j]);
            let tgx = f64::from(row[j + 2] - row[j]);
            let tgy = f64::from(below[j + 1] - above[j + 1]);
            let (gxx, gxy, gyy) = (tgx * tgx * m, tgx * tgy * m, tgy * tgy * m);
            let px = j as f64 - hw_f;
            let t = [gxx, gxy, gyy, gxx * px + gxy * py_s, gxy * px + gyy * py_s];
            for (sum, term) in sums.iter_mut().zip(t) {
                *sum += term;
            }
        }
    }
    sums
}

/// Adds four pixels' terms to `sums` in window order using register-only
/// extraction (no stack spill / store-forwarding stall).
#[inline]
#[target_feature(enable = "avx2")]
fn add4(sums: &mut [f64; 5], terms: &[__m256d; 5]) {
    for (sum, &term) in sums.iter_mut().zip(terms) {
        let lo = _mm256_castpd256_pd128(term);
        let hi = _mm256_extractf128_pd::<1>(term);
        let mut s = *sum;
        s += _mm_cvtsd_f64(lo);
        s += _mm_cvtsd_f64(_mm_unpackhi_pd(lo, lo));
        s += _mm_cvtsd_f64(hi);
        s += _mm_cvtsd_f64(_mm_unpackhi_pd(hi, hi));
        *sum = s;
    }
}

/// Adds two pixels' terms to `sums` in window order (register-only).
#[inline]
#[target_feature(enable = "avx2")]
fn add2(sums: &mut [f64; 5], terms: &[__m128d; 5]) {
    for (sum, &term) in sums.iter_mut().zip(terms) {
        let mut s = *sum;
        s += _mm_cvtsd_f64(term);
        s += _mm_cvtsd_f64(_mm_unpackhi_pd(term, term));
        *sum = s;
    }
}

#[cfg(test)]
mod tests {
    use super::{avx2, scalar};
    use alloc::vec::Vec;

    /// The AVX2 patch rows equal the scalar rows bit for bit over random
    /// rows, sub-pixel offsets and window widths (every width to 72 and long
    /// odd ones, each with rows just long enough and longer).
    #[test]
    fn x86_patch_rows_match_scalar() {
        assert!(avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut state = 3u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                for win in (1..=72usize).chain([95, 127, 129, 257]) {
                    for extra in [1usize, 2, 8, 30] {
                        let row: Vec<u8> = (0..win + extra).map(|_| next() as u8).collect();
                        let below: Vec<u8> = (0..win + extra).map(|_| next() as u8).collect();
                        let a = ((next() % 10_000) as f32 / 10_000.0).max(0.0001);
                        let b = (next() % 10_000) as f32 / 10_000.0;
                        let weights = (a * (1.0 - b), a * b, (1.0 - f64::from(a)) / f64::from(a));
                        let first =
                            (1.0 - a) * ((1.0 - b) * f32::from(row[0]) + b * f32::from(below[0]));
                        let (mut want, mut got) = (alloc::vec![0f32; win], alloc::vec![0f32; win]);
                        scalar::sub_pix_row_from(&row, &below, weights, first, 0, &mut want);
                        assert!(super::sub_pix_row(&row, &below, weights, first, &mut got));
                        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&got), bits(&want), "win {win} extra {extra}");
                    }
                }
            },
        );
    }

    /// The AVX2 gradient sums equal the scalar loop's bit for bit over
    /// random patches and weights: window widths 3 to 73 (every width class
    /// of the four-pixel steps), then a long one.
    #[test]
    fn x86_gradient_sums_match_scalar() {
        assert!(avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut state = 5u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                for hw in (1..=36usize).chain([64]) {
                    for hh in [1usize, 2, 5] {
                        let (win_w, win_h) = (2 * hw + 1, 2 * hh + 1);
                        let patch: Vec<f32> = (0..(win_w + 2) * (win_h + 2))
                            .map(|_| (next() % 25_500) as f32 / 100.0)
                            .collect();
                        let weights: Vec<f32> = (0..win_w * win_h)
                            .map(|_| (next() % 10_000) as f32 / 10_000.0)
                            .collect();
                        let want =
                            scalar::gradient_sums(&patch, &weights, (win_w, win_h), (hw, hh));
                        let got = super::gradient_sums(&patch, &weights, (win_w, win_h), (hw, hh))
                            .expect("AVX2 is present");
                        assert_eq!(
                            got.map(f64::to_bits),
                            want.map(f64::to_bits),
                            "hw {hw} hh {hh}"
                        );
                    }
                }
            },
        );
    }
}
