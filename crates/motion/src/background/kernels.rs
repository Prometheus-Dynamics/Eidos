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
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let current = match source_row.value(x) {
                Ok(value) => f32::from(value),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let background = &mut model[y * width + x];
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
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let current = match source_row.value(x) {
                Ok(value) => f32::from(value),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let index = y * width + x;
            let diff = current - mean[index];
            let sigma_gate = sigma_threshold * variance[index].max(0.0).sqrt();
            let changed = diff.abs() > absolute_threshold.max(sigma_gate)
                && !is_shadow(config.shadow_policy, current, mean[index]);
            if should_update(config.update_policy, changed) {
                mean[index] += alpha * diff;
                let updated_diff = current - mean[index];
                variance[index] += variance_alpha * (updated_diff * updated_diff - variance[index]);
                variance[index] = variance[index].max(0.0);
            }
            *dst = if changed { 255 } else { 0 };
        }
    });
    result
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
