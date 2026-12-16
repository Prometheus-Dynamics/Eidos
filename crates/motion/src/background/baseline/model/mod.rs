pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The executor policy for a model update over `source_rows`. Luma-plane
/// sources are light rows: Rayon's per-call cost outweighs them at 640x480
/// (0.9x serial) and wins 1.5x from 720p. Derived luma keeps the shared gate.
fn light_model_policy(
    source_rows: &LumaRows<'_>,
) -> eidos_frame::row_execution::RowExecutionPolicy {
    match source_rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            eidos_frame::row_execution::auto_policy_with_min_bytes(
                source_rows.width().saturating_mul(source_rows.len()),
                512 * 1024,
            )
        }
        _ => eidos_frame::row_execution::RowExecutionPolicy::Auto,
    }
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn update_model_rows(
    config: RunningAverageBackgroundConfig,
    source_rows: LumaRows<'_>,
    model: &mut [f32],
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let width = source_rows.width();
    let alpha = config.alpha;
    let threshold = f32::from(config.threshold);
    let route = ModelRoute::select();
    eidos_frame::row_execution::for_each_visible_row_mut_with_policy_and_aux(
        dst,
        0,
        light_model_policy(&source_rows),
        model,
        width,
        |y, dst_data, model_row| {
            let source_row = source_rows.row(y)?;
            let dst_data =
                dst_data
                    .get_mut(..width)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "running-average destination row is shorter than visible width",
                    })?;
            if config.update_policy == BackgroundUpdatePolicy::AdaptAlways
                && config.shadow_policy == BackgroundShadowPolicy::Disabled
            {
                return update_average_adapt_always_row(
                    source_row, model_row, dst_data, alpha, threshold, route,
                );
            }
            for (x, dst) in dst_data.iter_mut().enumerate() {
                let current = f32::from(source_row.value(x)?);
                let background = &mut model_row[x];
                let changed = (current - *background).abs() > threshold
                    && !is_shadow(config.shadow_policy, current, *background);
                if should_update(config.update_policy, changed) {
                    *background += alpha * (current - *background);
                }
                *dst = if changed { 255 } else { 0 };
            }
            Ok(())
        },
    )
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn update_variance_rows(
    config: RunningVarianceBackgroundConfig,
    source_rows: LumaRows<'_>,
    mean: &mut [f32],
    variance: &mut [f32],
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let width = source_rows.width();
    let variance_update = VarianceUpdateParams {
        alpha: config.alpha,
        variance_alpha: config.variance_alpha,
        absolute_threshold: f32::from(config.threshold),
        sigma_threshold: config.sigma_threshold,
    };
    let route = ModelRoute::select();
    eidos_frame::row_execution::for_each_visible_row_mut_with_policy_and_two_aux(
        dst,
        0,
        light_model_policy(&source_rows),
        mean,
        width,
        variance,
        width,
        |y, dst_data, mean_row, variance_row| {
            let source_row = source_rows.row(y)?;
            let dst_data =
                dst_data
                    .get_mut(..width)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "running-variance destination row is shorter than visible width",
                    })?;
            if config.update_policy == BackgroundUpdatePolicy::AdaptAlways
                && config.shadow_policy == BackgroundShadowPolicy::Disabled
            {
                return update_variance_adapt_always_row(
                    source_row,
                    mean_row,
                    variance_row,
                    dst_data,
                    variance_update,
                    route,
                );
            }
            for (x, dst) in dst_data.iter_mut().enumerate() {
                let current = f32::from(source_row.value(x)?);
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
            Ok(())
        },
    )
}
