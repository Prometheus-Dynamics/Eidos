use super::*;
use crate::lanes::{LumaLayout, LumaSlice, selected_backend, sum_abs_diff_row};
use eidos_core::CvBackendKind;
use eidos_frame::row_execution::{ExecutionSummary, fold_visible_rows};
use eidos_frame::{LumaRowPairDeltaHistogramStats, LumaSourceKind};

/// Folds every row pair of `prev` and `current` on the row executor, which
/// splits the rows of `prev_frame` (whose first plane `prev` reads). Every
/// statistic here is an integer sum, count or maximum, so the fold order
/// never changes the result.
fn fold_row_pairs<State: Send>(
    prev_frame: FrameRef<'_>,
    prev: &LumaRows<'_>,
    current: &LumaRows<'_>,
    init: impl Fn() -> State + Sync,
    fold: impl Fn(&mut State, eidos_frame::LumaRow<'_>, eidos_frame::LumaRow<'_>) -> EidosResult<()>
    + Sync,
    reduce: impl Fn(&mut State, State) + Sync,
) -> EidosResult<(State, ExecutionSummary)> {
    let planes = prev.plane_rows().zip(current.plane_rows());
    let (state, report) = fold_visible_rows(
        prev_frame,
        0,
        init,
        |state, y, _| match planes.and_then(|(p, c)| p.row(y).zip(c.row(y))) {
            Some((prev, current)) => fold(state, prev, current),
            None => fold(state, prev.row(y)?, current.row(y)?),
        },
        |state, other| {
            reduce(state, other);
            Ok(())
        },
    )?;
    Ok((state, report.into()))
}

/// Sums the absolute luma deltas and returns the score with the backend
/// that summed them; a frame without rows reports `ScalarSpecialized`.
pub(crate) fn sum_scene_rows(
    prev_frame: FrameRef<'_>,
    prev: &LumaRows<'_>,
    current: &LumaRows<'_>,
) -> EidosResult<(SceneChangeScore, CvBackendKind, ExecutionSummary)> {
    let width = prev.width();
    let height = prev.len();
    let total_pixels = width.saturating_mul(height);
    let (prev_kind, current_kind) = (prev.kind(), current.kind());
    let lanes = lanes_sum_faster(prev_kind, current_kind)
        && LumaLayout::of(prev_kind).is_some()
        && LumaLayout::of(current_kind).is_some();
    let ((delta_sum, lane_backend), executor) = fold_row_pairs(
        prev_frame,
        prev,
        current,
        || (0u64, None),
        |(sum, backend), prev_row, current_row| {
            if lanes {
                if let (Some(prev), Some(current)) = (
                    LumaSlice::of_row(prev_row)?,
                    LumaSlice::of_row(current_row)?,
                ) {
                    let (row_sum, row_backend) = sum_abs_diff_row(prev, current, width);
                    *sum = sum.saturating_add(row_sum);
                    *backend = Some(row_backend);
                }
            } else {
                let row_sum = eidos_frame::sum_abs_diff_luma_rows(prev_row, current_row)?;
                *sum = sum.saturating_add(row_sum);
            }
            Ok(())
        },
        |(sum, backend), (other_sum, other_backend)| {
            *sum = sum.saturating_add(other_sum);
            *backend = backend.or(other_backend);
        },
    )?;
    let backend = if lanes {
        lane_backend.unwrap_or(CvBackendKind::ScalarSpecialized)
    } else if height > 0 {
        // `eidos_frame`'s rows do not report their backend; its own mirror
        // of their dispatch is the only source.
        eidos_frame::sum_abs_diff_luma_rows_backend(prev_kind, current_kind)
    } else {
        CvBackendKind::ScalarSpecialized
    };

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
    Ok((score, backend, executor))
}

/// Whether the lane sum beats `eidos_frame`'s rows for this pair, as
/// measured per backend. Native rows keep the x86 and NEON sum-of-absolute-
/// differences instructions, which the lanes lack; packed rows keep the
/// scalar rows on SSE2 and the portable arrays, and take the lanes on
/// `wide`.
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
        _ => crate::lanes::packed_lanes(true),
    }
}

pub(crate) fn score_scene_rows(
    prev_frame: FrameRef<'_>,
    prev: &LumaRows<'_>,
    current: &LumaRows<'_>,
    config: SceneChangeConfig,
) -> EidosResult<(SceneChangeScore, ExecutionSummary)> {
    let (stats, executor) = fold_row_pairs(
        prev_frame,
        prev,
        current,
        LumaRowPairDeltaHistogramStats::default,
        |stats, prev_row, current_row| {
            let row =
                eidos_frame::luma_row_pair_delta_stats(prev_row, current_row, config.threshold)?;
            add_stats(
                stats,
                LumaRowPairDeltaHistogramStats {
                    stats: row,
                    histogram: [0; 16],
                },
            );
            Ok(())
        },
        add_stats,
    )?;
    Ok((scene_score(prev, stats), executor))
}

pub(crate) fn report_scene_rows(
    prev_frame: FrameRef<'_>,
    prev: &LumaRows<'_>,
    current: &LumaRows<'_>,
    config: SceneChangeConfig,
) -> EidosResult<(SceneChangeReport, ExecutionSummary)> {
    let (stats, executor) = fold_row_pairs(
        prev_frame,
        prev,
        current,
        LumaRowPairDeltaHistogramStats::default,
        |stats, prev_row, current_row| {
            let row = eidos_frame::luma_row_pair_delta_histogram_stats(
                prev_row,
                current_row,
                config.threshold,
            )?;
            add_stats(stats, row);
            Ok(())
        },
        add_stats,
    )?;
    let report = SceneChangeReport {
        score: scene_score(prev, stats),
        histogram: stats.histogram,
    };
    Ok((report, executor))
}

fn add_stats(total: &mut LumaRowPairDeltaHistogramStats, other: LumaRowPairDeltaHistogramStats) {
    total.stats.changed_pixels += other.stats.changed_pixels;
    total.stats.high_delta_pixels += other.stats.high_delta_pixels;
    total.stats.delta_sum = total.stats.delta_sum.saturating_add(other.stats.delta_sum);
    total.stats.max_delta = total.stats.max_delta.max(other.stats.max_delta);
    for (dst, src) in total.histogram.iter_mut().zip(other.histogram) {
        *dst += src;
    }
}

fn scene_score(prev: &LumaRows<'_>, stats: LumaRowPairDeltaHistogramStats) -> SceneChangeScore {
    let width = prev.width();
    let height = prev.len();
    let total_pixels = width.saturating_mul(height);
    let stats = stats.stats;
    let changed_fraction = if total_pixels == 0 {
        0.0
    } else {
        stats.changed_pixels as f32 / total_pixels as f32
    };
    let mean_abs_delta = if total_pixels == 0 {
        0.0
    } else {
        stats.delta_sum as f32 / total_pixels as f32
    };
    SceneChangeScore {
        width,
        height,
        total_pixels,
        changed_pixels: stats.changed_pixels,
        changed_fraction,
        mean_abs_delta,
        normalized_score: mean_abs_delta / 255.0,
        max_delta: stats.max_delta,
        high_delta_pixels: stats.high_delta_pixels,
    }
}
