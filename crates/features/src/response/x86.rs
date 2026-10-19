#![allow(unsafe_code)]
//! The corner-response row kernels on SSE2: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128, __m128d, __m128i, __m256, __m256i, _mm_add_pd, _mm_add_ps, _mm_cvtepi32_ps,
    _mm_cvtpd_ps, _mm_loadl_epi64, _mm_loadu_pd, _mm_movelh_ps, _mm_mul_ps, _mm_set_epi32,
    _mm_set1_ps, _mm_sqrt_ps, _mm_storeu_pd, _mm_storeu_ps, _mm_sub_pd, _mm_sub_ps,
    _mm256_add_epi32, _mm256_add_pd, _mm256_add_ps, _mm256_cvtepi32_ps, _mm256_cvtepu8_epi32,
    _mm256_cvtpd_ps, _mm256_loadu_pd, _mm256_mul_ps, _mm256_set_m128, _mm256_set1_ps,
    _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_epi32, _mm256_sub_pd,
    _mm256_sub_ps,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128, __m128d, __m128i, __m256, __m256i, _mm_add_pd, _mm_add_ps, _mm_cvtepi32_ps,
    _mm_cvtpd_ps, _mm_loadl_epi64, _mm_loadu_pd, _mm_movelh_ps, _mm_mul_ps, _mm_set_epi32,
    _mm_set1_ps, _mm_sqrt_ps, _mm_storeu_pd, _mm_storeu_ps, _mm_sub_pd, _mm_sub_ps,
    _mm256_add_epi32, _mm256_add_pd, _mm256_add_ps, _mm256_cvtepi32_ps, _mm256_cvtepu8_epi32,
    _mm256_cvtpd_ps, _mm256_loadu_pd, _mm256_mul_ps, _mm256_set_m128, _mm256_set1_ps,
    _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_epi32, _mm256_sub_pd,
    _mm256_sub_ps,
};

use super::CornerMeasure;
use eidos_core::CvBackendKind;

fn has_sse2() -> bool {
    eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
}

pub(crate) fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let [cxx, cxy, cyy] = outputs;
    let mut x = 1;
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe { cov_row_avx2(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]) };
    }
    if !has_sse2() {
        return x;
    }
    // SAFETY: SSE2 is available (checked above).
    unsafe { cov_row_sse2(rows, scale, [cxx, cxy, cyy], x) }
}

/// Eight pixels a step, the bytes widened to `i32` lanes once (the
/// differences and their sums are exact there), then each lane's `f32`
/// operations in the scalar order; returns the first column left.
#[target_feature(enable = "avx2")]
unsafe fn cov_row_avx2(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (_mm256_set1_ps(scale), _mm256_set1_ps(scale * 2.0));
    let load = |row: &[u8], at: usize| -> __m256i {
        let bytes = &row[at..at + 8];
        // SAFETY: `bytes` holds 8 bytes.
        _mm256_cvtepu8_epi32(unsafe { _mm_loadl_epi64(bytes.as_ptr() as *const __m128i) })
    };
    let store = |out: &mut [f32], x: usize, v: __m256| {
        let lanes = &mut out[x..x + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), v) }
    };
    let mut x = 1;
    while x + 8 < width {
        let three = |row: &[u8]| (load(row, x - 1), load(row, x), load(row, x + 1));
        let (r0, r1, r2) = (three(rows[0]), three(rows[1]), three(rows[2]));
        let outer = _mm256_cvtepi32_ps(_mm256_add_epi32(
            _mm256_sub_epi32(r0.2, r0.0),
            _mm256_sub_epi32(r2.2, r2.0),
        ));
        let inner = _mm256_cvtepi32_ps(_mm256_sub_epi32(r1.2, r1.0));
        let dx = _mm256_add_ps(_mm256_mul_ps(outer, s1), _mm256_mul_ps(inner, s2));
        let scaled = |row: (__m256i, __m256i, __m256i)| {
            _mm256_add_ps(
                _mm256_add_ps(
                    _mm256_mul_ps(_mm256_cvtepi32_ps(row.0), s1),
                    _mm256_mul_ps(_mm256_cvtepi32_ps(row.1), s2),
                ),
                _mm256_mul_ps(_mm256_cvtepi32_ps(row.2), s1),
            )
        };
        let dy = _mm256_sub_ps(scaled(r2), scaled(r0));
        store(cxx, x, _mm256_mul_ps(dx, dx));
        store(cxy, x, _mm256_mul_ps(dx, dy));
        store(cyy, x, _mm256_mul_ps(dy, dy));
        x += 8;
    }
    x
}

pub(crate) fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> (usize, CvBackendKind) {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        let done = unsafe { column_response_avx2(sums, added, removed, measure, dst) };
        return (done, CvBackendKind::X86Avx2);
    }
    if !has_sse2() {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: SSE2 is available (checked above).
    let done = unsafe { column_response_sse2(sums, added, removed, measure, dst) };
    (done, CvBackendKind::X86Sse2)
}

/// Eight outputs a step: per product, two 4-lane `f64` column sums gain the
/// new row sums, narrow to `f32` for the response, and lose the oldest row
/// sums (the scalar order); the response in 8 `f32` lanes.
#[target_feature(enable = "avx2")]
unsafe fn column_response_avx2(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let [sxx, sxy, syy] = sums;
    let n = dst.len().min(sxx.len()).min(sxy.len()).min(syy.len()).min(
        added
            .iter()
            .chain(&removed)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = _mm256_set1_ps(0.5);
    // One product's 8 outputs: its column sums updated, the new sums as f32.
    #[inline(always)]
    unsafe fn channel(sums: &mut [f64], add: &[f64], rem: &[f64], x: usize) -> __m256 {
        let (s, a, r) = (&mut sums[x..x + 8], &add[x..x + 8], &rem[x..x + 8]);
        // SAFETY: each slice holds 8 doubles.
        unsafe {
            let lo = _mm256_add_pd(_mm256_loadu_pd(s.as_ptr()), _mm256_loadu_pd(a.as_ptr()));
            let hi = _mm256_add_pd(
                _mm256_loadu_pd(s.as_ptr().add(4)),
                _mm256_loadu_pd(a.as_ptr().add(4)),
            );
            _mm256_storeu_pd(
                s.as_mut_ptr(),
                _mm256_sub_pd(lo, _mm256_loadu_pd(r.as_ptr())),
            );
            _mm256_storeu_pd(
                s.as_mut_ptr().add(4),
                _mm256_sub_pd(hi, _mm256_loadu_pd(r.as_ptr().add(4))),
            );
            _mm256_set_m128(_mm256_cvtpd_ps(hi), _mm256_cvtpd_ps(lo))
        }
    }
    let mut x = 0;
    while x + 8 <= n {
        // SAFETY: AVX2 is available (this function's feature).
        let (a, b, c) = unsafe {
            (
                channel(sxx, added[0], removed[0], x),
                channel(sxy, added[1], removed[1], x),
                channel(syy, added[2], removed[2], x),
            )
        };
        let response = match measure {
            CornerMeasure::MinEigenValue => {
                let (a, c) = (_mm256_mul_ps(a, half), _mm256_mul_ps(c, half));
                let t = _mm256_sub_ps(a, c);
                _mm256_sub_ps(
                    _mm256_add_ps(a, c),
                    _mm256_sqrt_ps(_mm256_add_ps(_mm256_mul_ps(t, t), _mm256_mul_ps(b, b))),
                )
            }
            CornerMeasure::Harris { k } => {
                let ac = _mm256_add_ps(a, c);
                _mm256_sub_ps(
                    _mm256_sub_ps(_mm256_mul_ps(a, c), _mm256_mul_ps(b, b)),
                    _mm256_mul_ps(_mm256_mul_ps(_mm256_set1_ps(k), ac), ac),
                )
            }
        };
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 floats.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr(), response) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
fn lanes_i32(v: [i32; 4]) -> __m128 {
    _mm_cvtepi32_ps(_mm_set_epi32(v[3], v[2], v[1], v[0]))
}

#[target_feature(enable = "sse2")]
unsafe fn cov_row_sse2(
    rows: [&[u8]; 3],
    scale: f32,
    outputs: [&mut [f32]; 3],
    start: usize,
) -> usize {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (_mm_set1_ps(scale), _mm_set1_ps(scale * 2.0));
    let px = |row: &[u8], x: usize| core::array::from_fn::<i32, 4, _>(|i| i32::from(row[x + i]));
    let diff = |row: &[u8], x: usize| {
        core::array::from_fn::<i32, 4, _>(|i| i32::from(row[x + 1 + i]) - i32::from(row[x - 1 + i]))
    };
    let store = |out: &mut [f32], x: usize, v: __m128| {
        let lanes = &mut out[x..x + 4];
        // SAFETY: `lanes` holds 4 floats.
        unsafe { _mm_storeu_ps(lanes.as_mut_ptr(), v) }
    };
    let mut x = start;
    while x + 4 < width {
        let (d0, d1, d2) = (diff(rows[0], x), diff(rows[1], x), diff(rows[2], x));
        let outer = lanes_i32(core::array::from_fn(|i| d0[i] + d2[i]));
        let dx = _mm_add_ps(_mm_mul_ps(outer, s1), _mm_mul_ps(lanes_i32(d1), s2));
        let scaled = |row: &[u8]| {
            _mm_add_ps(
                _mm_add_ps(
                    _mm_mul_ps(lanes_i32(px(row, x - 1)), s1),
                    _mm_mul_ps(lanes_i32(px(row, x)), s2),
                ),
                _mm_mul_ps(lanes_i32(px(row, x + 1)), s1),
            )
        };
        let dy = _mm_sub_ps(scaled(rows[2]), scaled(rows[0]));
        store(cxx, x, _mm_mul_ps(dx, dx));
        store(cxy, x, _mm_mul_ps(dx, dy));
        store(cyy, x, _mm_mul_ps(dy, dy));
        x += 4;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn column_response_sse2(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let load = |v: &[f64], x: usize| -> __m128d {
        let lanes = &v[x..x + 2];
        // SAFETY: `lanes` holds 2 doubles.
        unsafe { _mm_loadu_pd(lanes.as_ptr()) }
    };
    let store = |v: &mut [f64], x: usize, value: __m128d| {
        let lanes = &mut v[x..x + 2];
        // SAFETY: `lanes` holds 2 doubles.
        unsafe { _mm_storeu_pd(lanes.as_mut_ptr(), value) }
    };
    let [sxx, sxy, syy] = sums;
    let half = _mm_set1_ps(0.5);
    let mut x = 0;
    while x + 4 <= dst.len() {
        let mut narrow = [_mm_set1_ps(0.0); 3];
        for (channel, (sums, (add, rem))) in [&mut *sxx, &mut *sxy, &mut *syy]
            .into_iter()
            .zip(added.iter().zip(removed.iter()))
            .enumerate()
        {
            let lo = _mm_add_pd(load(sums, x), load(add, x));
            let hi = _mm_add_pd(load(sums, x + 2), load(add, x + 2));
            narrow[channel] = _mm_movelh_ps(_mm_cvtpd_ps(lo), _mm_cvtpd_ps(hi));
            store(sums, x, _mm_sub_pd(lo, load(rem, x)));
            store(sums, x + 2, _mm_sub_pd(hi, load(rem, x + 2)));
        }
        let [a, b, c] = narrow;
        let response = match measure {
            CornerMeasure::MinEigenValue => {
                let (a, c) = (_mm_mul_ps(a, half), _mm_mul_ps(c, half));
                let t = _mm_sub_ps(a, c);
                _mm_sub_ps(
                    _mm_add_ps(a, c),
                    _mm_sqrt_ps(_mm_add_ps(_mm_mul_ps(t, t), _mm_mul_ps(b, b))),
                )
            }
            CornerMeasure::Harris { k } => {
                let ac = _mm_add_ps(a, c);
                _mm_sub_ps(
                    _mm_sub_ps(_mm_mul_ps(a, c), _mm_mul_ps(b, b)),
                    _mm_mul_ps(_mm_mul_ps(_mm_set1_ps(k), ac), ac),
                )
            }
        };
        let out = &mut dst[x..x + 4];
        // SAFETY: `out` holds 4 floats.
        unsafe { _mm_storeu_ps(out.as_mut_ptr(), response) };
        x += 4;
    }
    x
}
