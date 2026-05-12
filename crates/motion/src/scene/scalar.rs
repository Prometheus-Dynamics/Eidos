use crate::{EidosResult, SceneChangeConfig, SceneChangeMode, SceneChangeReport, SceneChangeScore};
use eidos_core::{EidosError, FrameLease};
use eidos_frame::{
    LumaRow, LumaRows, LumaSourceKind, PackedChannels, luma_source, validate_same_dimensions,
};

pub fn score_scene_change(
    prev: &FrameLease,
    current: &FrameLease,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeScore> {
    validate_same_dimensions(prev, current)?;
    let prev = luma_source(prev, config.luma_policy)?;
    let current = luma_source(current, config.luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: "scene-change luma source shapes differ",
        });
    }
    match config.mode {
        SceneChangeMode::SumOnly => sum_scene_rows(prev_rows, current_rows),
        SceneChangeMode::ScoreOnly => score_scene_rows(prev_rows, current_rows, config),
        SceneChangeMode::FullReport => {
            report_scene_rows(prev_rows, current_rows, config).map(|r| r.score)
        }
    }
}

pub fn report_scene_change(
    prev: &FrameLease,
    current: &FrameLease,
    config: SceneChangeConfig,
) -> EidosResult<SceneChangeReport> {
    validate_same_dimensions(prev, current)?;
    let prev = luma_source(prev, config.luma_policy)?;
    let current = luma_source(current, config.luma_policy)?;
    let prev_rows = prev.rows()?;
    let current_rows = current.rows()?;
    if prev_rows.len() != current_rows.len() || prev_rows.width() != current_rows.width() {
        return Err(EidosError::IncompatibleFrames {
            reason: "scene-change luma source shapes differ",
        });
    }
    report_scene_rows(prev_rows, current_rows, config)
}

fn sum_scene_rows(prev: LumaRows<'_>, current: LumaRows<'_>) -> EidosResult<SceneChangeScore> {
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

fn score_scene_rows(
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

fn report_scene_rows(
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

fn accumulate_scene_row(
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => accumulate_scene_slices(
            prev_row.data()[..prev_row.width()].iter().copied(),
            current_row.data()[..current_row.width()].iter().copied(),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => accumulate_scene_slices(
            prev_row.data()[..prev_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            current_row.data()[..current_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = &prev_row.data()[..prev_row.width() * bpp];
                let current = &current_row.data()[..current_row.width() * bpp];
                accumulate_scene_packed_same_layout(
                    prev,
                    current,
                    prev_channels,
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    histogram,
                    delta_sum,
                    max_delta,
                );
                return Ok(());
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            accumulate_scene_slices(
                prev_row.data()[..prev_row.width() * prev_bpp]
                    .chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current_row.data()[..current_row.width() * current_bpp]
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
                threshold,
                changed_pixels,
                high_delta_pixels,
                histogram,
                delta_sum,
                max_delta,
            )
        }
        _ => {
            for x in 0..prev_row.width() {
                let delta = current_row.value(x)?.abs_diff(prev_row.value(x)?);
                accumulate_delta(
                    delta,
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    histogram,
                    delta_sum,
                    max_delta,
                );
            }
            Ok(())
        }
    }
}

fn sum_scene_row(prev_row: LumaRow<'_>, current_row: LumaRow<'_>) -> EidosResult<u64> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = &prev_row.data()[..prev_row.width()];
            let current = &current_row.data()[..current_row.width()];
            Ok(sum_abs_diff_slices(prev, current))
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => sum_scene_slices(
            prev_row.data()[..prev_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            current_row.data()[..current_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
        ),
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = &prev_row.data()[..prev_row.width() * bpp];
                let current = &current_row.data()[..current_row.width() * bpp];
                return Ok(sum_scene_packed_same_layout(prev, current, prev_channels));
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            sum_scene_slices(
                prev_row.data()[..prev_row.width() * prev_bpp]
                    .chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current_row.data()[..current_row.width() * current_bpp]
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
            )
        }
        _ => {
            let mut sum = 0u64;
            for x in 0..prev_row.width() {
                sum += u64::from(current_row.value(x)?.abs_diff(prev_row.value(x)?));
            }
            Ok(sum)
        }
    }
}

fn sum_abs_diff_slices(prev: &[u8], current: &[u8]) -> u64 {
    const BLOCK_LEN: usize = 32 * 1024;
    let len = prev.len().min(current.len());
    let prev = &prev[..len];
    let current = &current[..len];
    let block_len = BLOCK_LEN - (BLOCK_LEN % 8);
    let mut sum = 0u64;
    let mut block_start = 0usize;

    while block_start + block_len <= len {
        sum += sum_abs_diff_block_u32(
            &prev[block_start..block_start + block_len],
            &current[block_start..block_start + block_len],
        );
        block_start += block_len;
    }

    let remainder_len = len - block_start;
    let vector_len = remainder_len - (remainder_len % 8);
    if vector_len > 0 {
        sum += sum_abs_diff_block_u32(
            &prev[block_start..block_start + vector_len],
            &current[block_start..block_start + vector_len],
        );
        block_start += vector_len;
    }
    for x in block_start..len {
        sum += u64::from(current[x].abs_diff(prev[x]));
    }
    sum
}

#[inline]
fn sum_abs_diff_block_u32(prev: &[u8], current: &[u8]) -> u64 {
    let mut sum0 = 0u32;
    let mut sum1 = 0u32;
    let mut sum2 = 0u32;
    let mut sum3 = 0u32;
    let mut sum4 = 0u32;
    let mut sum5 = 0u32;
    let mut sum6 = 0u32;
    let mut sum7 = 0u32;

    for (prev, current) in prev.chunks_exact(8).zip(current.chunks_exact(8)) {
        sum0 += u32::from(current[0].abs_diff(prev[0]));
        sum1 += u32::from(current[1].abs_diff(prev[1]));
        sum2 += u32::from(current[2].abs_diff(prev[2]));
        sum3 += u32::from(current[3].abs_diff(prev[3]));
        sum4 += u32::from(current[4].abs_diff(prev[4]));
        sum5 += u32::from(current[5].abs_diff(prev[5]));
        sum6 += u32::from(current[6].abs_diff(prev[6]));
        sum7 += u32::from(current[7].abs_diff(prev[7]));
    }

    u64::from(sum0)
        + u64::from(sum1)
        + u64::from(sum2)
        + u64::from(sum3)
        + u64::from(sum4)
        + u64::from(sum5)
        + u64::from(sum6)
        + u64::from(sum7)
}

fn sum_scene_slices(
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
) -> EidosResult<u64> {
    let mut sum = 0u64;
    for (prev, current) in prev.zip(current) {
        sum += u64::from(current.abs_diff(prev));
    }
    Ok(sum)
}

fn sum_scene_packed_same_layout(prev: &[u8], current: &[u8], channels: PackedChannels) -> u64 {
    match channels {
        PackedChannels::Rgb => {
            return sum_scene_packed_same_layout_offsets::<3, 0, 1, 2>(prev, current);
        }
        PackedChannels::Bgr => {
            return sum_scene_packed_same_layout_offsets::<3, 2, 1, 0>(prev, current);
        }
        PackedChannels::Rgba => {
            return sum_scene_packed_same_layout_offsets::<4, 0, 1, 2>(prev, current);
        }
        PackedChannels::Bgra => {
            return sum_scene_packed_same_layout_offsets::<4, 2, 1, 0>(prev, current);
        }
    }
}

fn sum_scene_packed_same_layout_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let mut sum = 0u64;
    for (prev, current) in prev.chunks_exact(BPP).zip(current.chunks_exact(BPP)) {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        sum += u64::from(current_luma.abs_diff(prev_luma));
    }
    sum
}

fn accumulate_scene_score_row(
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = &prev_row.data()[..prev_row.width()];
            let current = &current_row.data()[..current_row.width()];
            for x in 0..prev.len() {
                accumulate_score_delta(
                    current[x].abs_diff(prev[x]),
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    delta_sum,
                    max_delta,
                );
            }
            Ok(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => accumulate_scene_score_slices(
            prev_row.data()[..prev_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            current_row.data()[..current_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = &prev_row.data()[..prev_row.width() * bpp];
                let current = &current_row.data()[..current_row.width() * bpp];
                accumulate_scene_score_packed_same_layout(
                    prev,
                    current,
                    prev_channels,
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    delta_sum,
                    max_delta,
                );
                return Ok(());
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            accumulate_scene_score_slices(
                prev_row.data()[..prev_row.width() * prev_bpp]
                    .chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current_row.data()[..current_row.width() * current_bpp]
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
                threshold,
                changed_pixels,
                high_delta_pixels,
                delta_sum,
                max_delta,
            )
        }
        _ => {
            for x in 0..prev_row.width() {
                accumulate_score_delta(
                    current_row.value(x)?.abs_diff(prev_row.value(x)?),
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    delta_sum,
                    max_delta,
                );
            }
            Ok(())
        }
    }
}

fn accumulate_scene_score_slices(
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    for (prev, current) in prev.zip(current) {
        accumulate_score_delta(
            current.abs_diff(prev),
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        );
    }
    Ok(())
}

fn accumulate_scene_score_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    match channels {
        PackedChannels::Rgb => accumulate_scene_score_packed_same_layout_offsets::<3, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgr => accumulate_scene_score_packed_same_layout_offsets::<3, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Rgba => accumulate_scene_score_packed_same_layout_offsets::<4, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgra => accumulate_scene_score_packed_same_layout_offsets::<4, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
    }
}

fn accumulate_scene_score_packed_same_layout_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    for (prev, current) in prev.chunks_exact(BPP).zip(current.chunks_exact(BPP)) {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        accumulate_score_delta(
            current_luma.abs_diff(prev_luma),
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        );
    }
}

#[inline]
fn accumulate_score_delta(
    delta: u8,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    if delta > threshold {
        *changed_pixels += 1;
    }
    if delta >= 128 {
        *high_delta_pixels += 1;
    }
    *delta_sum += u64::from(delta);
    *max_delta = (*max_delta).max(delta);
}

fn accumulate_scene_slices(
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    for (prev, current) in prev.zip(current) {
        accumulate_delta(
            current.abs_diff(prev),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        );
    }
    Ok(())
}

fn accumulate_scene_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    match channels {
        PackedChannels::Rgb => accumulate_scene_packed_same_layout_offsets::<3, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgr => accumulate_scene_packed_same_layout_offsets::<3, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Rgba => accumulate_scene_packed_same_layout_offsets::<4, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgra => accumulate_scene_packed_same_layout_offsets::<4, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
    }
}

fn accumulate_scene_packed_same_layout_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    for (prev, current) in prev.chunks_exact(BPP).zip(current.chunks_exact(BPP)) {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        accumulate_delta(
            current_luma.abs_diff(prev_luma),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        );
    }
}

fn accumulate_delta(
    delta: u8,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    if delta > threshold {
        *changed_pixels += 1;
    }
    if delta >= 128 {
        *high_delta_pixels += 1;
    }
    histogram[(delta / 16) as usize] += 1;
    *delta_sum += u64::from(delta);
    *max_delta = (*max_delta).max(delta);
}

fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

#[inline]
fn packed_luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    ((LUMA_R[r as usize] + LUMA_G[g as usize] + LUMA_B[b as usize]) >> 8) as u8
}

const LUMA_R: [u16; 256] = weighted_luma_table(77);
const LUMA_G: [u16; 256] = weighted_luma_table(150);
const LUMA_B: [u16; 256] = weighted_luma_table(29);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}
