use super::*;

pub(super) fn update_model_rows(
    config: RunningAverageBackgroundConfig,
    source_rows: LumaRows<'_>,
    model: &mut [f32],
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = source_rows.width();
    let alpha = config.alpha;
    let threshold = f32::from(config.threshold);
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let source_row = match source_rows.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row_base = y * width;
        let dst_data = &mut dst_row.data()[..width];
        let model_row = &mut model[row_base..row_base + width];
        if config.update_policy == BackgroundUpdatePolicy::AdaptAlways
            && config.shadow_policy == BackgroundShadowPolicy::Disabled
        {
            update_average_adapt_always_row(source_row, model_row, dst_data, alpha, threshold);
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let current = match source_row.value(x) {
                Ok(value) => f32::from(value),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let background = &mut model_row[x];
            let changed = (current - *background).abs() > threshold
                && !is_shadow(config.shadow_policy, current, *background);
            if should_update(config.update_policy, changed) {
                *background += alpha * (current - *background);
            }
            *dst = if changed { 255 } else { 0 };
        }
    });
    result
}

pub(super) fn update_variance_rows(
    config: RunningVarianceBackgroundConfig,
    source_rows: LumaRows<'_>,
    mean: &mut [f32],
    variance: &mut [f32],
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = source_rows.width();
    let alpha = config.alpha;
    let variance_alpha = config.variance_alpha;
    let absolute_threshold = f32::from(config.threshold);
    let sigma_threshold = config.sigma_threshold;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let source_row = match source_rows.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let row_base = y * width;
        let dst_data = &mut dst_row.data()[..width];
        let mean_row = &mut mean[row_base..row_base + width];
        let variance_row = &mut variance[row_base..row_base + width];
        if config.update_policy == BackgroundUpdatePolicy::AdaptAlways
            && config.shadow_policy == BackgroundShadowPolicy::Disabled
        {
            update_variance_adapt_always_row(
                source_row,
                mean_row,
                variance_row,
                dst_data,
                alpha,
                variance_alpha,
                absolute_threshold,
                sigma_threshold,
            );
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let current = match source_row.value(x) {
                Ok(value) => f32::from(value),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let diff = current - mean_row[x];
            let sigma_gate = sigma_threshold * variance_row[x].max(0.0).sqrt();
            let changed = diff.abs() > absolute_threshold.max(sigma_gate)
                && !is_shadow(config.shadow_policy, current, mean_row[x]);
            if should_update(config.update_policy, changed) {
                mean_row[x] += alpha * diff;
                let updated_diff = current - mean_row[x];
                variance_row[x] += variance_alpha * (updated_diff * updated_diff - variance_row[x]);
                variance_row[x] = variance_row[x].max(0.0);
            }
            *dst = if changed { 255 } else { 0 };
        }
    });
    result
}

fn update_average_adapt_always_row(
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
fn update_average_pixel(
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

fn update_variance_adapt_always_row(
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
            for (((mean, variance), dst), &value) in mean
                .iter_mut()
                .zip(variance.iter_mut())
                .zip(dst.iter_mut())
                .zip(source_row.data().iter().take(width))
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
fn update_variance_pixel(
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
fn packed_luma_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline(always)]
fn packed_luma_with_offsets(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    let (r, g, b) = offsets;
    ((77u16 * u16::from(pixel[r]) + 150u16 * u16::from(pixel[g]) + 29u16 * u16::from(pixel[b]))
        >> 8) as u8
}

pub(super) fn should_update(policy: BackgroundUpdatePolicy, changed: bool) -> bool {
    match policy {
        BackgroundUpdatePolicy::AdaptAlways => true,
        BackgroundUpdatePolicy::Freeze => false,
        BackgroundUpdatePolicy::AdaptUnchangedOnly => !changed,
    }
}

pub(super) fn is_shadow(policy: BackgroundShadowPolicy, current: f32, background: f32) -> bool {
    match policy {
        BackgroundShadowPolicy::Disabled => false,
        BackgroundShadowPolicy::ConservativeDarker => {
            current < background && current >= background * 0.5
        }
    }
}

pub(super) fn validate_alpha(alpha: f32, name: &'static str) -> EidosResult<()> {
    if alpha.is_finite() && (0.0..=1.0).contains(&alpha) {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor { reason: name })
    }
}

pub(super) fn validate_sigma_threshold(sigma_threshold: f32) -> EidosResult<()> {
    if sigma_threshold.is_finite() && sigma_threshold >= 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor {
            reason: "running-variance background sigma threshold must be finite and non-negative",
        })
    }
}

pub(super) fn validate_initial_variance(initial_variance: f32) -> EidosResult<()> {
    if initial_variance.is_finite() && initial_variance >= 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor {
            reason: "running-variance background initial variance must be finite and non-negative",
        })
    }
}
