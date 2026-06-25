pub(crate) use super::*;

pub(crate) fn update_model_rows(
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

pub(crate) fn update_variance_rows(
    config: RunningVarianceBackgroundConfig,
    source_rows: LumaRows<'_>,
    mean: &mut [f32],
    variance: &mut [f32],
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = source_rows.width();
    let variance_update = VarianceUpdateParams {
        alpha: config.alpha,
        variance_alpha: config.variance_alpha,
        absolute_threshold: f32::from(config.threshold),
        sigma_threshold: config.sigma_threshold,
    };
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
                variance_update,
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
            let sigma_gate = variance_update.sigma_threshold * variance_row[x].max(0.0).sqrt();
            let changed = diff.abs() > variance_update.absolute_threshold.max(sigma_gate)
                && !is_shadow(config.shadow_policy, current, mean_row[x]);
            if should_update(config.update_policy, changed) {
                mean_row[x] += variance_update.alpha * diff;
                let updated_diff = current - mean_row[x];
                variance_row[x] += variance_update.variance_alpha
                    * (updated_diff * updated_diff - variance_row[x]);
                variance_row[x] = variance_row[x].max(0.0);
            }
            *dst = if changed { 255 } else { 0 };
        }
    });
    result
}
