#![allow(unsafe_code)]
//! The corner-response row kernels on SSE2: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128, __m128d, _mm_add_pd, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtpd_ps, _mm_loadu_pd,
    _mm_movelh_ps, _mm_mul_ps, _mm_set_epi32, _mm_set1_ps, _mm_sqrt_ps, _mm_storeu_pd,
    _mm_storeu_ps, _mm_sub_pd, _mm_sub_ps,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128, __m128d, _mm_add_pd, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtpd_ps, _mm_loadu_pd,
    _mm_movelh_ps, _mm_mul_ps, _mm_set_epi32, _mm_set1_ps, _mm_sqrt_ps, _mm_storeu_pd,
    _mm_storeu_ps, _mm_sub_pd, _mm_sub_ps,
};

use super::CornerMeasure;
use eidos_core::CvBackendKind;

fn has_sse2() -> bool {
    eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
}

pub(crate) fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    if !has_sse2() {
        return 1;
    }
    // SAFETY: SSE2 is available (checked above).
    unsafe { cov_row_sse2(rows, scale, outputs) }
}

pub(crate) fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> (usize, CvBackendKind) {
    if !has_sse2() {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: SSE2 is available (checked above).
    let done = unsafe { column_response_sse2(sums, added, removed, measure, dst) };
    (done, CvBackendKind::X86Sse2)
}

#[target_feature(enable = "sse2")]
fn lanes_i32(v: [i32; 4]) -> __m128 {
    _mm_cvtepi32_ps(_mm_set_epi32(v[3], v[2], v[1], v[0]))
}

#[target_feature(enable = "sse2")]
unsafe fn cov_row_sse2(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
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
    let mut x = 1;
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
