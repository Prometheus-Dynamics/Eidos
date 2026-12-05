#![allow(unsafe_code)]
//! The corner-response row kernels on SSE2: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128, __m128d, __m128i, __m256, _mm_add_pd, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtpd_ps,
    _mm_loadl_epi64, _mm_loadu_pd, _mm_movelh_ps, _mm_mul_ps, _mm_set_epi32, _mm_set1_ps,
    _mm_sqrt_ps, _mm_storeu_pd, _mm_storeu_ps, _mm_sub_pd, _mm_sub_ps, _mm256_add_epi32,
    _mm256_add_pd, _mm256_add_ps, _mm256_alignr_epi8, _mm256_castps_si256, _mm256_castsi256_ps,
    _mm256_cvtepi32_ps, _mm256_cvtepu8_epi32, _mm256_cvtpd_ps, _mm256_loadu_pd, _mm256_mul_ps,
    _mm256_permute2f128_ps, _mm256_permute2x128_si256, _mm256_set_m128, _mm256_set1_ps,
    _mm256_setr_epi32, _mm256_setr_ps, _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_epi32, _mm256_sub_pd, _mm256_sub_ps,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128, __m128d, __m128i, __m256, _mm_add_pd, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtpd_ps,
    _mm_loadl_epi64, _mm_loadu_pd, _mm_movelh_ps, _mm_mul_ps, _mm_set_epi32, _mm_set1_ps,
    _mm_sqrt_ps, _mm_storeu_pd, _mm_storeu_ps, _mm_sub_pd, _mm_sub_ps, _mm256_add_epi32,
    _mm256_add_pd, _mm256_add_ps, _mm256_alignr_epi8, _mm256_castps_si256, _mm256_castsi256_ps,
    _mm256_cvtepi32_ps, _mm256_cvtepu8_epi32, _mm256_cvtpd_ps, _mm256_loadu_pd, _mm256_mul_ps,
    _mm256_permute2f128_ps, _mm256_permute2x128_si256, _mm256_set_m128, _mm256_set1_ps,
    _mm256_setr_epi32, _mm256_setr_ps, _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_epi32, _mm256_sub_pd, _mm256_sub_ps,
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

/// Eight pixels a step with a sliding window: each row is loaded and widened
/// once per pixel (3 loads instead of 8), and the `s1`-scaled values of rows 0
/// and 2 are reused across the 3-tap horizontal filter via lane align.
#[target_feature(enable = "avx2")]
unsafe fn cov_row_avx2(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    if width < 10 || !(scale.abs() >= 1e-30 && scale.abs() <= 1e30) {
        return 1;
    }
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (_mm256_set1_ps(scale), _mm256_set1_ps(scale * 2.0));
    let mut p0_i = _mm256_setr_epi32(
        0,
        0,
        0,
        0,
        0,
        0,
        i32::from(rows[0][0]),
        i32::from(rows[0][1]),
    );
    let mut p1_i = _mm256_setr_epi32(
        0,
        0,
        0,
        0,
        0,
        0,
        i32::from(rows[1][0]),
        i32::from(rows[1][1]),
    );
    let mut p2_i = _mm256_setr_epi32(
        0,
        0,
        0,
        0,
        0,
        0,
        i32::from(rows[2][0]),
        i32::from(rows[2][1]),
    );
    let mut p0_s1 = _mm256_setr_ps(
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        f32::from(rows[0][0]) * scale,
        f32::from(rows[0][1]) * scale,
    );
    let mut p2_s1 = _mm256_setr_ps(
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        f32::from(rows[2][0]) * scale,
        f32::from(rows[2][1]) * scale,
    );
    let r0p = rows[0].as_ptr();
    let r1p = rows[1].as_ptr();
    let r2p = rows[2].as_ptr();
    let mut x = 1;
    while x + 8 < width {
        // SAFETY: `x + 9 <= width`, so `[x + 1 .. x + 9]` holds 8 bytes and `[x .. x + 8]` holds 8 floats.
        unsafe {
            let n0 = _mm256_cvtepu8_epi32(_mm_loadl_epi64(r0p.add(x + 1) as *const __m128i));
            let n1 = _mm256_cvtepu8_epi32(_mm_loadl_epi64(r1p.add(x + 1) as *const __m128i));
            let n2 = _mm256_cvtepu8_epi32(_mm_loadl_epi64(r2p.add(x + 1) as *const __m128i));

            let l0 = _mm256_alignr_epi8::<8>(n0, _mm256_permute2x128_si256::<0x21>(p0_i, n0));
            let l1 = _mm256_alignr_epi8::<8>(n1, _mm256_permute2x128_si256::<0x21>(p1_i, n1));
            let l2 = _mm256_alignr_epi8::<8>(n2, _mm256_permute2x128_si256::<0x21>(p2_i, n2));
            p0_i = n0;
            p1_i = n1;
            p2_i = n2;

            let outer = _mm256_cvtepi32_ps(_mm256_add_epi32(
                _mm256_sub_epi32(n0, l0),
                _mm256_sub_epi32(n2, l2),
            ));
            let inner = _mm256_cvtepi32_ps(_mm256_sub_epi32(n1, l1));
            let dx = _mm256_add_ps(_mm256_mul_ps(outer, s1), _mm256_mul_ps(inner, s2));

            let n0_s1 = _mm256_mul_ps(_mm256_cvtepi32_ps(n0), s1);
            let n2_s1 = _mm256_mul_ps(_mm256_cvtepi32_ps(n2), s1);

            let b0 = _mm256_castps_si256(_mm256_permute2f128_ps::<0x21>(p0_s1, n0_s1));
            let n0_si = _mm256_castps_si256(n0_s1);
            let a_l = _mm256_castsi256_ps(_mm256_alignr_epi8::<8>(n0_si, b0));
            let a_c = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(n0_si, b0));
            let above = _mm256_add_ps(_mm256_add_ps(a_l, _mm256_add_ps(a_c, a_c)), n0_s1);
            p0_s1 = n0_s1;

            let b2 = _mm256_castps_si256(_mm256_permute2f128_ps::<0x21>(p2_s1, n2_s1));
            let n2_si = _mm256_castps_si256(n2_s1);
            let b_l = _mm256_castsi256_ps(_mm256_alignr_epi8::<8>(n2_si, b2));
            let b_c = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(n2_si, b2));
            let below = _mm256_add_ps(_mm256_add_ps(b_l, _mm256_add_ps(b_c, b_c)), n2_s1);
            p2_s1 = n2_s1;

            let dy = _mm256_sub_ps(below, above);
            _mm256_storeu_ps(cxx.as_mut_ptr().add(x), _mm256_mul_ps(dx, dx));
            _mm256_storeu_ps(cxy.as_mut_ptr().add(x), _mm256_mul_ps(dx, dy));
            _mm256_storeu_ps(cyy.as_mut_ptr().add(x), _mm256_mul_ps(dy, dy));
        }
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

/// Direct 3-row vertical sum and response for `block_size == 3` (no column-sum
/// ring traffic: reads 3 row-sum slices per channel, writes only `dst`).
pub(crate) fn column_response_bs3(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> (usize, CvBackendKind) {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        let done = unsafe { column_response_bs3_avx2(r0, r1, r2, measure, dst) };
        return (done, CvBackendKind::X86Avx2);
    }
    if !has_sse2() {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: SSE2 is available (checked above).
    let done = unsafe { column_response_bs3_sse2(r0, r1, r2, measure, dst) };
    (done, CvBackendKind::X86Sse2)
}

#[target_feature(enable = "avx2")]
unsafe fn column_response_bs3_avx2(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let n = dst.len().min(
        r0.iter()
            .chain(&r1)
            .chain(&r2)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = _mm256_set1_ps(0.5);
    #[inline(always)]
    unsafe fn sum3_8(a: &[f64], b: &[f64], c: &[f64], x: usize) -> __m256 {
        // SAFETY: `x + 8 <= n`, inside all three slices.
        unsafe {
            let lo = _mm256_add_pd(
                _mm256_add_pd(
                    _mm256_loadu_pd(a.as_ptr().add(x)),
                    _mm256_loadu_pd(b.as_ptr().add(x)),
                ),
                _mm256_loadu_pd(c.as_ptr().add(x)),
            );
            let hi = _mm256_add_pd(
                _mm256_add_pd(
                    _mm256_loadu_pd(a.as_ptr().add(x + 4)),
                    _mm256_loadu_pd(b.as_ptr().add(x + 4)),
                ),
                _mm256_loadu_pd(c.as_ptr().add(x + 4)),
            );
            _mm256_set_m128(_mm256_cvtpd_ps(hi), _mm256_cvtpd_ps(lo))
        }
    }
    let mut x = 0;
    while x + 8 <= n {
        // SAFETY: AVX2 is available (this function's feature).
        let (a, b, c) = unsafe {
            (
                sum3_8(r0[0], r1[0], r2[0], x),
                sum3_8(r0[1], r1[1], r2[1], x),
                sum3_8(r0[2], r1[2], r2[2], x),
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
        // SAFETY: `x + 8 <= n <= dst.len()`.
        unsafe { _mm256_storeu_ps(dst.as_mut_ptr().add(x), response) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn column_response_bs3_sse2(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let n = dst.len().min(
        r0.iter()
            .chain(&r1)
            .chain(&r2)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = _mm_set1_ps(0.5);
    #[inline(always)]
    unsafe fn sum3_4(a: &[f64], b: &[f64], c: &[f64], x: usize) -> __m128 {
        // SAFETY: `x + 4 <= n`, inside all three slices.
        unsafe {
            let lo = _mm_add_pd(
                _mm_add_pd(
                    _mm_loadu_pd(a.as_ptr().add(x)),
                    _mm_loadu_pd(b.as_ptr().add(x)),
                ),
                _mm_loadu_pd(c.as_ptr().add(x)),
            );
            let hi = _mm_add_pd(
                _mm_add_pd(
                    _mm_loadu_pd(a.as_ptr().add(x + 2)),
                    _mm_loadu_pd(b.as_ptr().add(x + 2)),
                ),
                _mm_loadu_pd(c.as_ptr().add(x + 2)),
            );
            _mm_movelh_ps(_mm_cvtpd_ps(lo), _mm_cvtpd_ps(hi))
        }
    }
    let mut x = 0;
    while x + 4 <= n {
        // SAFETY: SSE2 is available (this function's feature).
        let (a, b, c) = unsafe {
            (
                sum3_4(r0[0], r1[0], r2[0], x),
                sum3_4(r0[1], r1[1], r2[1], x),
                sum3_4(r0[2], r1[2], r2[2], x),
            )
        };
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
        // SAFETY: `x + 4 <= n <= dst.len()`.
        unsafe { _mm_storeu_ps(dst.as_mut_ptr().add(x), response) };
        x += 4;
    }
    x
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{column_response_scalar, cov_row_scalar};

    /// Three random rows of `width` pixels (`seed` picks the bytes).
    fn rows(width: usize, seed: u64) -> [Vec<u8>; 3] {
        let mut state = seed | 1;
        core::array::from_fn(|_| {
            (0..width)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                })
                .collect()
        })
    }

    /// Doubles with fractions, so the narrowing to `f32` rounds.
    fn doubles(n: usize, seed: u64) -> Vec<f64> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state % 4_000_000) as f64 / 7.0
            })
            .collect()
    }

    /// The derivative kernel writes `1..done`; the scalar tail finishes the
    /// row, and the whole row equals the scalar row.
    #[allow(clippy::type_complexity)]
    fn cov_row_matches_scalar(kernel: &dyn Fn([&[u8]; 3], f32, [&mut [f32]; 3]) -> usize) -> usize {
        let mut covered = 0;
        for width in [3usize, 4, 9, 13, 17, 33, 35, 41, 67] {
            for (seed, scale) in [(1u64, 1.0f32 / 12.0), (2, 0.25), (3, 1.0 / 3.0)] {
                let data = rows(width, seed * 101 + width as u64);
                let refs = [&data[0][..], &data[1][..], &data[2][..]];
                let mut want: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                cov_row_scalar(refs, scale, 0..width, want.each_mut().map(|v| &mut v[..]));
                // As `cov_row`: column 0 is scalar, the kernel writes from 1.
                let mut got: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                cov_row_scalar(refs, scale, 0..1, got.each_mut().map(|v| &mut v[..]));
                let done = kernel(refs, scale, got.each_mut().map(|v| &mut v[..]));
                assert!(done <= width, "width {width}");
                covered += done.saturating_sub(1);
                let tail = done.max(1)..width;
                cov_row_scalar(refs, scale, tail, got.each_mut().map(|v| &mut v[..]));
                assert_eq!(got, want, "width {width} seed {seed} done {done}");
            }
        }
        covered
    }

    #[allow(clippy::type_complexity)]
    fn column_response_matches_scalar(
        kernel: &dyn Fn(
            [&mut [f64]; 3],
            [&[f64]; 3],
            [&[f64]; 3],
            CornerMeasure,
            &mut [f32],
        ) -> usize,
    ) -> usize {
        let mut covered = 0;
        for n in [4usize, 7, 8, 9, 12, 17, 33, 41] {
            for measure in [
                CornerMeasure::MinEigenValue,
                CornerMeasure::Harris { k: 0.04 },
            ] {
                for seed in 1..4u64 {
                    let base: [Vec<f64>; 3] = core::array::from_fn(|i| doubles(n, seed + i as u64));
                    let add: [Vec<f64>; 3] =
                        core::array::from_fn(|i| doubles(n, 10 + seed + i as u64));
                    let rem: [Vec<f64>; 3] =
                        core::array::from_fn(|i| doubles(n, 20 + seed + i as u64));
                    let (a, r) = (
                        add.each_ref().map(|v| &v[..]),
                        rem.each_ref().map(|v| &v[..]),
                    );
                    let mut want_sums = base.clone();
                    let mut want = vec![0f32; n];
                    let sums = want_sums.each_mut().map(|v| &mut v[..]);
                    column_response_scalar(sums, a, r, measure, &mut want, 0);
                    let mut got_sums = base.clone();
                    let mut got = vec![0f32; n];
                    let done = kernel(
                        got_sums.each_mut().map(|v| &mut v[..]),
                        a,
                        r,
                        measure,
                        &mut got,
                    );
                    assert!(done <= n, "n {n}");
                    covered += done;
                    let sums = got_sums.each_mut().map(|v| &mut v[..]);
                    column_response_scalar(sums, a, r, measure, &mut got, done);
                    assert_eq!(got, want, "n {n} seed {seed} done {done}");
                    assert_eq!(got_sums, want_sums, "sums n {n} seed {seed}");
                }
            }
        }
        covered
    }

    fn avx2_cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
        // SAFETY: the test checks AVX2 first.
        unsafe { cov_row_avx2(rows, scale, outputs) }
    }

    fn sse2_cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
        // SAFETY: the test checks SSE2 first.
        unsafe { cov_row_sse2(rows, scale, outputs, 1) }
    }

    fn avx2_column(
        sums: [&mut [f64]; 3],
        added: [&[f64]; 3],
        removed: [&[f64]; 3],
        measure: CornerMeasure,
        dst: &mut [f32],
    ) -> usize {
        // SAFETY: the test checks AVX2 first.
        unsafe { column_response_avx2(sums, added, removed, measure, dst) }
    }

    fn sse2_column(
        sums: [&mut [f64]; 3],
        added: [&[f64]; 3],
        removed: [&[f64]; 3],
        measure: CornerMeasure,
        dst: &mut [f32],
    ) -> usize {
        // SAFETY: the test checks SSE2 first.
        unsafe { column_response_sse2(sums, added, removed, measure, dst) }
    }

    fn has_avx2() -> bool {
        eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
    }

    fn has_sse2() -> bool {
        eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    }

    #[test]
    fn avx2_good_features_matches_scalar_cov_row() {
        if !has_avx2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::X86Avx2,
            || assert!(cov_row_matches_scalar(&avx2_cov_row) > 0),
        );
    }

    #[test]
    fn sse2_good_features_matches_scalar_cov_row() {
        if !has_sse2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::X86Sse2,
            || assert!(cov_row_matches_scalar(&sse2_cov_row) > 0),
        );
    }

    #[test]
    fn avx2_good_features_matches_scalar_column_response() {
        if !has_avx2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::X86Avx2,
            || assert!(column_response_matches_scalar(&avx2_column) > 0),
        );
    }

    #[test]
    fn sse2_good_features_matches_scalar_column_response() {
        if !has_sse2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::X86Sse2,
            || assert!(column_response_matches_scalar(&sse2_column) > 0),
        );
    }
}
