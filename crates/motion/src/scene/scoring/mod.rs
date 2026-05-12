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
        delta_sum = delta_sum.saturating_add(sum_scene_row(prev_row, current_row)?);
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
        accumulate_scene_score_row(
            prev_row,
            current_row,
            config.threshold,
            &mut changed_pixels,
            &mut high_delta_pixels,
            &mut delta_sum,
            &mut max_delta,
        )?;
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
        accumulate_scene_row(
            prev_row,
            current_row,
            config.threshold,
            &mut changed_pixels,
            &mut high_delta_pixels,
            &mut histogram,
            &mut delta_sum,
            &mut max_delta,
        )?;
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
