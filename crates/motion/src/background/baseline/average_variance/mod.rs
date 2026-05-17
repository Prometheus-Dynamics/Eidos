pub(crate) use super::*;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;
pub(crate) fn update_average_adapt_always_row(
    source_row: eidos_frame::LumaRow<'_>,
    model: &mut [f32],
    dst: &mut [u8],
    alpha: f32,
    threshold: f32,
) {
    match source_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let width = model.len();
            for ((background, dst), &value) in model
                .iter_mut()
                .zip(dst.iter_mut())
                .zip(source_row.data().iter().take(width))
            {
                update_average_pixel(f32::from(value), background, dst, alpha, threshold);
            }
        }
        LumaSourceKind::Yuyv => {
            for ((background, dst), pixel) in model
                .iter_mut()
                .zip(dst.iter_mut())
                .zip(source_row.data().chunks_exact(2))
            {
                update_average_pixel(f32::from(pixel[0]), background, dst, alpha, threshold);
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let offsets = packed_luma_offsets(channels);
            for ((background, dst), pixel) in model
                .iter_mut()
                .zip(dst.iter_mut())
                .zip(source_row.data().chunks_exact(bpp))
            {
                update_average_pixel(
                    f32::from(packed_luma_with_offsets(pixel, offsets)),
                    background,
                    dst,
                    alpha,
                    threshold,
                );
            }
        }
    }
}

#[inline(always)]
pub(crate) fn update_average_pixel(
    current: f32,
    background: &mut f32,
    dst: &mut u8,
    alpha: f32,
    threshold: f32,
) {
    let diff = current - *background;
    *background += alpha * diff;
    *dst = if diff.abs() > threshold { 255 } else { 0 };
}

pub(crate) fn update_variance_adapt_always_row(
    source_row: eidos_frame::LumaRow<'_>,
    mean: &mut [f32],
    variance: &mut [f32],
    dst: &mut [u8],
    alpha: f32,
    variance_alpha: f32,
    absolute_threshold: f32,
    sigma_threshold: f32,
) {
    match source_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let width = mean.len();
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            let start = neon::update_variance_adapt_always_native_row(
                source_row.data(),
                mean,
                variance,
                dst,
                alpha,
                variance_alpha,
                absolute_threshold,
                sigma_threshold,
            );
            #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
            let start = x86::update_variance_adapt_always_native_row(
                source_row.data(),
                mean,
                variance,
                dst,
                alpha,
                variance_alpha,
                absolute_threshold,
                sigma_threshold,
            );
            #[cfg(not(any(
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
                all(feature = "neon", target_arch = "aarch64")
            )))]
            let start = 0usize;
            for (((mean, variance), dst), &value) in mean
                .iter_mut()
                .skip(start)
                .zip(variance.iter_mut())
                .zip(dst.iter_mut())
                .zip(source_row.data().iter().skip(start).take(width - start))
            {
                update_variance_pixel(
                    f32::from(value),
                    mean,
                    variance,
                    dst,
                    alpha,
                    variance_alpha,
                    absolute_threshold,
                    sigma_threshold,
                );
            }
        }
        LumaSourceKind::Yuyv => {
            for (((mean, variance), dst), pixel) in mean
                .iter_mut()
                .zip(variance.iter_mut())
                .zip(dst.iter_mut())
                .zip(source_row.data().chunks_exact(2))
            {
                update_variance_pixel(
                    f32::from(pixel[0]),
                    mean,
                    variance,
                    dst,
                    alpha,
                    variance_alpha,
                    absolute_threshold,
                    sigma_threshold,
                );
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let offsets = packed_luma_offsets(channels);
            for (((mean, variance), dst), pixel) in mean
                .iter_mut()
                .zip(variance.iter_mut())
                .zip(dst.iter_mut())
                .zip(source_row.data().chunks_exact(bpp))
            {
                update_variance_pixel(
                    f32::from(packed_luma_with_offsets(pixel, offsets)),
                    mean,
                    variance,
                    dst,
                    alpha,
                    variance_alpha,
                    absolute_threshold,
                    sigma_threshold,
                );
            }
        }
    }
}

#[inline(always)]
pub(crate) fn update_variance_pixel(
    current: f32,
    mean: &mut f32,
    variance: &mut f32,
    dst: &mut u8,
    alpha: f32,
    variance_alpha: f32,
    absolute_threshold: f32,
    sigma_threshold: f32,
) {
    let diff = current - *mean;
    let sigma_gate = sigma_threshold * variance.max(0.0).sqrt();
    let changed = diff.abs() > absolute_threshold.max(sigma_gate);
    *mean += alpha * diff;
    let updated_diff = current - *mean;
    *variance += variance_alpha * (updated_diff * updated_diff - *variance);
    *variance = variance.max(0.0);
    *dst = if changed { 255 } else { 0 };
}

#[inline(always)]
pub(crate) fn packed_luma_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline(always)]
pub(crate) fn packed_luma_with_offsets(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    let (r, g, b) = offsets;
    eidos_frame::packed_luma_rgb(pixel[r], pixel[g], pixel[b])
}
