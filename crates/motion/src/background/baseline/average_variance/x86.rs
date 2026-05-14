#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128, __m128i, _mm_add_ps, _mm_andnot_ps, _mm_cmpgt_ps, _mm_cvtepi32_ps, _mm_cvtsi32_si128,
    _mm_loadu_ps, _mm_max_ps, _mm_movemask_ps, _mm_mul_ps, _mm_set1_epi32, _mm_set1_ps,
    _mm_setzero_ps, _mm_sqrt_ps, _mm_storeu_ps, _mm_sub_ps, _mm_unpacklo_epi8, _mm_unpacklo_epi16,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128, __m128i, _mm_add_ps, _mm_andnot_ps, _mm_cmpgt_ps, _mm_cvtepi32_ps, _mm_cvtsi32_si128,
    _mm_loadu_ps, _mm_max_ps, _mm_movemask_ps, _mm_mul_ps, _mm_set1_epi32, _mm_set1_ps,
    _mm_setzero_ps, _mm_sqrt_ps, _mm_storeu_ps, _mm_sub_ps, _mm_unpacklo_epi8, _mm_unpacklo_epi16,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn update_variance_adapt_always_native_row(
    src: &[u8],
    mean: &mut [f32],
    variance: &mut [f32],
    dst: &mut [u8],
    alpha: f32,
    variance_alpha: f32,
    absolute_threshold: f32,
    sigma_threshold: f32,
) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe {
        update_variance_adapt_always_native_row_sse2(
            src,
            mean,
            variance,
            dst,
            alpha,
            variance_alpha,
            absolute_threshold,
            sigma_threshold,
        )
    }
}

#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "sse2")]
unsafe fn update_variance_adapt_always_native_row_sse2(
    src: &[u8],
    mean: &mut [f32],
    variance: &mut [f32],
    dst: &mut [u8],
    alpha: f32,
    variance_alpha: f32,
    absolute_threshold: f32,
    sigma_threshold: f32,
) -> usize {
    let len = src.len().min(mean.len()).min(variance.len()).min(dst.len());
    let simd_len = len & !3;
    let alpha = _mm_set1_ps(alpha);
    let variance_alpha = _mm_set1_ps(variance_alpha);
    let absolute_threshold = _mm_set1_ps(absolute_threshold);
    let sigma_threshold = _mm_set1_ps(sigma_threshold);
    let sign = _mm_set1_ps(-0.0);
    let zero = _mm_setzero_ps();
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { load_4_u8_as_ps(src.as_ptr().add(x)) };
        let old_mean = unsafe { _mm_loadu_ps(mean.as_ptr().add(x)) };
        let old_variance = unsafe { _mm_loadu_ps(variance.as_ptr().add(x)) };
        let clamped_variance = _mm_max_ps(old_variance, zero);
        let diff = _mm_sub_ps(current, old_mean);
        let abs_diff = _mm_andnot_ps(sign, diff);
        let sigma_gate = _mm_mul_ps(sigma_threshold, _mm_sqrt_ps(clamped_variance));
        let gate = _mm_max_ps(absolute_threshold, sigma_gate);
        let updated_mean = _mm_add_ps(old_mean, _mm_mul_ps(alpha, diff));
        let updated_diff = _mm_sub_ps(current, updated_mean);
        let variance_delta = _mm_sub_ps(_mm_mul_ps(updated_diff, updated_diff), old_variance);
        let updated_variance = _mm_max_ps(
            _mm_add_ps(old_variance, _mm_mul_ps(variance_alpha, variance_delta)),
            zero,
        );
        unsafe { _mm_storeu_ps(mean.as_mut_ptr().add(x), updated_mean) };
        unsafe { _mm_storeu_ps(variance.as_mut_ptr().add(x), updated_variance) };
        unsafe { write_changed4(dst.as_mut_ptr().add(x), _mm_cmpgt_ps(abs_diff, gate)) };
        x += 4;
    }
    x
}

#[inline(always)]
fn has_sse2() -> bool {
    #[cfg(target_arch = "x86")]
    {
        eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    }
    #[cfg(target_arch = "x86_64")]
    {
        true
    }
}

#[target_feature(enable = "sse2")]
unsafe fn load_4_u8_as_ps(src: *const u8) -> __m128 {
    let packed = i32::from_le_bytes(unsafe { [*src, *src.add(1), *src.add(2), *src.add(3)] });
    let bytes = _mm_cvtsi32_si128(packed);
    let zero = _mm_set1_epi32(0);
    let words: __m128i = _mm_unpacklo_epi8(bytes, zero);
    let dwords = _mm_unpacklo_epi16(words, zero);
    _mm_cvtepi32_ps(dwords)
}

#[target_feature(enable = "sse2")]
unsafe fn write_changed4(dst: *mut u8, mask: __m128) {
    let bits = _mm_movemask_ps(mask);
    unsafe {
        *dst = if bits & 0b0001 != 0 { 255 } else { 0 };
        *dst.add(1) = if bits & 0b0010 != 0 { 255 } else { 0 };
        *dst.add(2) = if bits & 0b0100 != 0 { 255 } else { 0 };
        *dst.add(3) = if bits & 0b1000 != 0 { 255 } else { 0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 41 + x / 3 * 17 + 9) & 0xff) as u8)
            .collect()
    }

    fn model(width: usize, seed: usize) -> Vec<f32> {
        (0..width)
            .map(|x| ((x * seed + x / 4 * 11 + 23) & 0xff) as f32)
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn scalar_update(
        src: &[u8],
        mean: &mut [f32],
        variance: &mut [f32],
        dst: &mut [u8],
        alpha: f32,
        variance_alpha: f32,
        absolute_threshold: f32,
        sigma_threshold: f32,
    ) {
        for (((src, mean), variance), dst) in src
            .iter()
            .zip(mean.iter_mut())
            .zip(variance.iter_mut())
            .zip(dst.iter_mut())
        {
            let current = f32::from(*src);
            let old_mean = *mean;
            let old_variance = (*variance).max(0.0);
            let diff = current - old_mean;
            let gate = absolute_threshold.max(sigma_threshold * old_variance.sqrt());
            let updated_mean = old_mean + alpha * diff;
            let updated_diff = current - updated_mean;
            let updated_variance =
                (*variance + variance_alpha * (updated_diff * updated_diff - *variance)).max(0.0);
            *mean = updated_mean;
            *variance = updated_variance;
            *dst = if diff.abs() > gate { 255 } else { 0 };
        }
    }

    #[test]
    fn x86_running_variance_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
            let src = source(width);
            let mut actual_mean = model(width, 3);
            let mut expected_mean = actual_mean.clone();
            let mut actual_variance = model(width, 5);
            let mut expected_variance = actual_variance.clone();
            let mut actual_dst = vec![0; width];
            let mut expected_dst = vec![0; width];

            let written = update_variance_adapt_always_native_row(
                &src,
                &mut actual_mean,
                &mut actual_variance,
                &mut actual_dst,
                0.125,
                0.25,
                11.0,
                1.5,
            );
            scalar_update(
                &src[..written],
                &mut expected_mean[..written],
                &mut expected_variance[..written],
                &mut expected_dst[..written],
                0.125,
                0.25,
                11.0,
                1.5,
            );

            assert_eq!(
                actual_dst[..written],
                expected_dst[..written],
                "width {width}"
            );
            assert_eq!(
                actual_mean[..written],
                expected_mean[..written],
                "width {width}"
            );
            assert_eq!(
                actual_variance[..written],
                expected_variance[..written],
                "width {width}"
            );
            assert_eq!(
                actual_dst[written..],
                expected_dst[written..],
                "tail width {width}"
            );
            assert_eq!(
                actual_mean[written..],
                expected_mean[written..],
                "tail width {width}"
            );
            assert_eq!(
                actual_variance[written..],
                expected_variance[written..],
                "tail width {width}"
            );
        }
    }
}
