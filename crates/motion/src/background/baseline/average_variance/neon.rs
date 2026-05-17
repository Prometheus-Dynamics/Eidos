#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use std::arch::aarch64::{
    float32x4_t, uint32x4_t, vabsq_f32, vaddq_f32, vcgtq_f32, vld1q_f32, vmaxq_f32, vmulq_f32,
    vsqrtq_f32, vst1q_f32, vst1q_u32, vsubq_f32,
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
    unsafe {
        update_variance_adapt_always_native_row_neon(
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
unsafe fn update_variance_adapt_always_native_row_neon(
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
    let alpha = vdupq_n_f32(alpha);
    let variance_alpha = vdupq_n_f32(variance_alpha);
    let absolute_threshold = vdupq_n_f32(absolute_threshold);
    let sigma_threshold = vdupq_n_f32(sigma_threshold);
    let zero = vdupq_n_f32(0.0);
    let mut x = 0usize;
    while x < simd_len {
        let current = load_4_u8_as_f32(src.as_ptr().add(x));
        let old_mean = vld1q_f32(mean.as_ptr().add(x));
        let old_variance = vld1q_f32(variance.as_ptr().add(x));
        let clamped_variance = vmaxq_f32(old_variance, zero);
        let diff = vsubq_f32(current, old_mean);
        let abs_diff = vabsq_f32(diff);
        let sigma_gate = vmulq_f32(sigma_threshold, vsqrtq_f32(clamped_variance));
        let gate = vmaxq_f32(absolute_threshold, sigma_gate);
        let updated_mean = vaddq_f32(old_mean, vmulq_f32(alpha, diff));
        let updated_diff = vsubq_f32(current, updated_mean);
        let variance_delta = vsubq_f32(vmulq_f32(updated_diff, updated_diff), old_variance);
        let updated_variance = vmaxq_f32(
            vaddq_f32(old_variance, vmulq_f32(variance_alpha, variance_delta)),
            zero,
        );
        vst1q_f32(mean.as_mut_ptr().add(x), updated_mean);
        vst1q_f32(variance.as_mut_ptr().add(x), updated_variance);
        write_changed4(dst.as_mut_ptr().add(x), vcgtq_f32(abs_diff, gate));
        x += 4;
    }
    x
}

#[inline(always)]
unsafe fn load_4_u8_as_f32(src: *const u8) -> float32x4_t {
    let values = [
        *src as f32,
        *src.add(1) as f32,
        *src.add(2) as f32,
        *src.add(3) as f32,
    ];
    vld1q_f32(values.as_ptr())
}

#[inline(always)]
unsafe fn write_changed4(dst: *mut u8, mask: uint32x4_t) {
    let mut lanes = [0u32; 4];
    vst1q_u32(lanes.as_mut_ptr(), mask);
    *dst = if lanes[0] != 0 { 255 } else { 0 };
    *dst.add(1) = if lanes[1] != 0 { 255 } else { 0 };
    *dst.add(2) = if lanes[2] != 0 { 255 } else { 0 };
    *dst.add(3) = if lanes[3] != 0 { 255 } else { 0 };
}

#[inline(always)]
fn vdupq_n_f32(value: f32) -> float32x4_t {
    unsafe { std::arch::aarch64::vdupq_n_f32(value) }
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
    fn neon_running_variance_row_matches_scalar_tail_widths() {
        for width in [0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1920] {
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
