pub(crate) use super::*;
pub(crate) fn sum_scene_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
) -> EidosResult<SceneChangeScore> {
    let width = prev.width();
    let height = prev.len();
    let total_pixels = width.saturating_mul(height);
    let mut delta_sum = 0u64;

    for y in 0..height {
        let prev_row = prev.row(y)?;
        let current_row = current.row(y)?;
        delta_sum =
            delta_sum.saturating_add(eidos_frame::sum_abs_diff_luma_rows(prev_row, current_row)?);
    }

    let mean_abs_delta = if total_pixels == 0 {
        0.0
    } else {
        delta_sum as f32 / total_pixels as f32
    };
    Ok(SceneChangeScore {
        width,
        height,
        total_pixels,
        changed_pixels: 0,
        changed_fraction: 0.0,
        mean_abs_delta,
        normalized_score: mean_abs_delta / 255.0,
        max_delta: 0,
        high_delta_pixels: 0,
    })
}

pub(crate) fn score_scene_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeScore> {
    let width = prev.width();
    let height = prev.len();
    let total_pixels = width.saturating_mul(height);
    let mut changed_pixels = 0usize;
    let mut delta_sum = 0u64;
    let mut max_delta = 0u8;
    let mut high_delta_pixels = 0usize;

    for y in 0..height {
        let prev_row = prev.row(y)?;
        let current_row = current.row(y)?;
        let row_stats =
            eidos_frame::luma_row_pair_delta_stats(prev_row, current_row, config.threshold)?;
        changed_pixels += row_stats.changed_pixels;
        high_delta_pixels += row_stats.high_delta_pixels;
        delta_sum = delta_sum.saturating_add(row_stats.delta_sum);
        max_delta = max_delta.max(row_stats.max_delta);
    }

    let changed_fraction = if total_pixels == 0 {
        0.0
    } else {
        changed_pixels as f32 / total_pixels as f32
    };
    let mean_abs_delta = if total_pixels == 0 {
        0.0
    } else {
        delta_sum as f32 / total_pixels as f32
    };
    Ok(SceneChangeScore {
        width,
        height,
        total_pixels,
        changed_pixels,
        changed_fraction,
        mean_abs_delta,
        normalized_score: mean_abs_delta / 255.0,
        max_delta,
        high_delta_pixels,
    })
}

pub(crate) fn report_scene_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeReport> {
    let width = prev.width();
    let height = prev.len();
    let total_pixels = width.saturating_mul(height);
    let mut changed_pixels = 0usize;
    let mut delta_sum = 0u64;
    let mut max_delta = 0u8;
    let mut high_delta_pixels = 0usize;
    let mut histogram = [0usize; 16];

    for y in 0..height {
        let prev_row = prev.row(y)?;
        let current_row = current.row(y)?;
        let row_stats = eidos_frame::luma_row_pair_delta_histogram_stats(
            prev_row,
            current_row,
            config.threshold,
        )?;
        changed_pixels += row_stats.stats.changed_pixels;
        high_delta_pixels += row_stats.stats.high_delta_pixels;
        delta_sum = delta_sum.saturating_add(row_stats.stats.delta_sum);
        max_delta = max_delta.max(row_stats.stats.max_delta);
        for (dst, src) in histogram.iter_mut().zip(row_stats.histogram) {
            *dst += src;
        }
    }

    let changed_fraction = if total_pixels == 0 {
        0.0
    } else {
        changed_pixels as f32 / total_pixels as f32
    };
    let mean_abs_delta = if total_pixels == 0 {
        0.0
    } else {
        delta_sum as f32 / total_pixels as f32
    };
    Ok(SceneChangeReport {
        score: SceneChangeScore {
            width,
            height,
            total_pixels,
            changed_pixels,
            changed_fraction,
            mean_abs_delta,
            normalized_score: mean_abs_delta / 255.0,
            max_delta,
            high_delta_pixels,
        },
        histogram,
    })
}
