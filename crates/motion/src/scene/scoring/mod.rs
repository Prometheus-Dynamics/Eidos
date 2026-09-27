use super::*;
use crate::lanes::{LumaLayout, LumaSlice, selected_backend, sum_abs_diff_row};
use eidos_core::CvBackendKind;
use eidos_frame::LumaSourceKind;

/// Sums the absolute luma deltas and returns the score with the backend
/// that summed them; a frame without rows reports `ScalarSpecialized`.
pub(crate) fn sum_scene_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
) -> EidosResult<(SceneChangeScore, CvBackendKind)> {
    let width = prev.width();
    let height = prev.len();
    let total_pixels = width.saturating_mul(height);
    let mut delta_sum = 0u64;
    let mut backend = CvBackendKind::ScalarSpecialized;
    let (prev_kind, current_kind) = (prev.kind(), current.kind());
    if lanes_sum_faster(prev_kind, current_kind)
        && LumaLayout::of(prev_kind).is_some()
        && LumaLayout::of(current_kind).is_some()
    {
        for y in 0..height {
            let (prev_row, current_row) = (prev.row(y)?, current.row(y)?);
            if let (Some(prev), Some(current)) = (
                LumaSlice::of_row(prev_row)?,
                LumaSlice::of_row(current_row)?,
            ) {
                let (row_sum, row_backend) = sum_abs_diff_row(prev, current, width);
                delta_sum = delta_sum.saturating_add(row_sum);
                backend = row_backend;
            }
        }
    } else {
        // `eidos_frame`'s rows do not report their backend; its own mirror
        // of their dispatch is the only source.
        for y in 0..height {
            let row_sum = eidos_frame::sum_abs_diff_luma_rows(prev.row(y)?, current.row(y)?)?;
            delta_sum = delta_sum.saturating_add(row_sum);
        }
        if height > 0 {
            backend = eidos_frame::sum_abs_diff_luma_rows_backend(prev_kind, current_kind);
        }
    }

    let mean_abs_delta = if total_pixels == 0 {
        0.0
    } else {
        delta_sum as f32 / total_pixels as f32
    };
    let score = SceneChangeScore {
        width,
        height,
        total_pixels,
        changed_pixels: 0,
        changed_fraction: 0.0,
        mean_abs_delta,
        normalized_score: mean_abs_delta / 255.0,
        max_delta: 0,
        high_delta_pixels: 0,
    };
    Ok((score, backend))
}

/// Whether the lane sum beats `eidos_frame`'s rows for this pair, as
/// measured per backend. Native rows keep the x86 and NEON sum-of-absolute-
/// differences instructions, which the lanes lack; packed rows keep the
/// scalar rows where the lanes split channels pixel by pixel, except on
/// `wide`, whose arithmetic still wins there.
fn lanes_sum_faster(prev: LumaSourceKind, current: LumaSourceKind) -> bool {
    let backend = selected_backend();
    match (prev, current) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => matches!(
            backend,
            CvBackendKind::PortableSimd | CvBackendKind::ScalarSpecialized
        ),
        _ => eidos_frame::vector::fast_channel_split() || backend == CvBackendKind::PortableSimd,
    }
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
