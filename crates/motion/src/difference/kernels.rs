use super::*;
use eidos_frame::{LumaSourceKind, PackedChannels};

pub(super) fn difference_rows(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = prev.width();
    let height = prev.len();
    let cleanup_len = config.cleanup.map(|_| width.saturating_mul(height));
    let mut cleanup = cleanup_len.map(|len| vec![0u8; len]);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let prev_row = match prev.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_row = match current.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if difference_fast_row(config, prev_row, current_row, &mut dst_row).is_some() {
            if let Some(cleanup) = cleanup.as_mut() {
                cleanup[y * width..(y + 1) * width].copy_from_slice(&dst_row.data()[..width]);
            }
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(prev.width()) {
            let value = match difference_pixel(config, prev_row, current_row, x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            *dst = value;
            if let Some(cleanup) = cleanup.as_mut() {
                cleanup[y * width + x] = value;
            }
        }
    });
    result?;
    if let (Some(config), Some(cleanup)) = (config.cleanup, cleanup) {
        cleanup_motion_rows(config, width, height, &cleanup, dst)?;
    }
    Ok(())
}

fn difference_fast_row(
    config: FrameDifferenceConfig,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = prev_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    if matches!(
        (prev_row.kind(), current_row.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let prev = prev_row.data().get(..width)?;
        let current = current_row.data().get(..width)?;
        difference_native_slices(config, prev, current, dst);
        return Some(());
    }
    if matches!(
        (prev_row.kind(), current_row.kind()),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        let prev = prev_row.data().get(..width.saturating_mul(2))?;
        let current = current_row.data().get(..width.saturating_mul(2))?;
        difference_yuyv_slices(config, prev, current, dst);
        return Some(());
    }
    if let (
        LumaSourceKind::PackedColor(prev_channels),
        LumaSourceKind::PackedColor(current_channels),
    ) = (prev_row.kind(), current_row.kind())
    {
        let prev_bpp = prev_channels.bytes_per_pixel();
        let current_bpp = current_channels.bytes_per_pixel();
        let prev = prev_row.data().get(..width.saturating_mul(prev_bpp))?;
        let current = current_row
            .data()
            .get(..width.saturating_mul(current_bpp))?;
        difference_packed_slices(config, prev, prev_channels, current, current_channels, dst);
        return Some(());
    }
    None
}

fn difference_packed_slices(
    config: FrameDifferenceConfig,
    prev: &[u8],
    prev_channels: PackedChannels,
    current: &[u8],
    current_channels: PackedChannels,
    dst: &mut [u8],
) {
    if prev_channels == current_channels {
        match prev_channels {
            PackedChannels::Rgb => {
                difference_packed_same_layout::<3, 0, 1, 2>(config, prev, current, dst);
                return;
            }
            PackedChannels::Bgr => {
                difference_packed_same_layout::<3, 2, 1, 0>(config, prev, current, dst);
                return;
            }
            PackedChannels::Rgba => {
                difference_packed_same_layout::<4, 0, 1, 2>(config, prev, current, dst);
                return;
            }
            PackedChannels::Bgra => {
                difference_packed_same_layout::<4, 2, 1, 0>(config, prev, current, dst);
                return;
            }
        }
    }
    let prev_bpp = prev_channels.bytes_per_pixel();
    let current_bpp = current_channels.bytes_per_pixel();
    let prev_offsets = packed_rgb_offsets(prev_channels);
    let current_offsets = packed_rgb_offsets(current_channels);
    match config.mode {
        DifferenceMode::Absolute => {
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = if current.abs_diff(prev) > config.threshold {
                    255
                } else {
                    0
                };
            }
        }
        DifferenceMode::CurrentBrighter => {
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = if current.saturating_sub(prev) > config.threshold {
                    255
                } else {
                    0
                };
            }
        }
        DifferenceMode::CurrentDarker => {
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = if prev.saturating_sub(current) > config.threshold {
                    255
                } else {
                    0
                };
            }
        }
    }
}

fn difference_packed_same_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    config: FrameDifferenceConfig,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    match config.mode {
        DifferenceMode::Absolute => {
            for ((prev, current), dst) in prev
                .chunks_exact(BPP)
                .zip(current.chunks_exact(BPP))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_rgb(prev[R], prev[G], prev[B]);
                let current = packed_luma_rgb(current[R], current[G], current[B]);
                *dst = if current.abs_diff(prev) > config.threshold {
                    255
                } else {
                    0
                };
            }
        }
        DifferenceMode::CurrentBrighter => {
            for ((prev, current), dst) in prev
                .chunks_exact(BPP)
                .zip(current.chunks_exact(BPP))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_rgb(prev[R], prev[G], prev[B]);
                let current = packed_luma_rgb(current[R], current[G], current[B]);
                *dst = if current.saturating_sub(prev) > config.threshold {
                    255
                } else {
                    0
                };
            }
        }
        DifferenceMode::CurrentDarker => {
            for ((prev, current), dst) in prev
                .chunks_exact(BPP)
                .zip(current.chunks_exact(BPP))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_rgb(prev[R], prev[G], prev[B]);
                let current = packed_luma_rgb(current[R], current[G], current[B]);
                *dst = if prev.saturating_sub(current) > config.threshold {
                    255
                } else {
                    0
                };
            }
        }
    }
}

#[inline]
fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

#[inline]
fn packed_luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    ((LUMA_R[r as usize] + LUMA_G[g as usize] + LUMA_B[b as usize]) >> 8) as u8
}

#[inline(always)]
fn mask_if_gt(value: u8, threshold: u8) -> u8 {
    0u8.wrapping_sub((value > threshold) as u8)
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

pub(super) fn difference_roi_rows(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let x_end = roi.x.saturating_add(roi.width).min(prev.width() as u32) as usize;
    let y_end = roi.y.saturating_add(roi.height).min(prev.len() as u32) as usize;
    let x_start = roi.x.min(prev.width() as u32) as usize;
    let y_start = roi.y.min(prev.len() as u32) as usize;
    dst.for_each_row_mut(|_, mut row| {
        row.data().fill(0);
    });
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < y_start || y >= y_end {
            return;
        }
        let prev_row = match prev.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_row = match current.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for x in x_start..x_end {
            dst_row.data()[x] = match difference_pixel(config, prev_row, current_row, x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
        }
    });
    result
}

pub(super) fn write_abs_diff_rows(
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let prev_row = match prev.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_row = match current.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if write_abs_diff_fast_row(prev_row, current_row, &mut dst_row).is_some() {
            return;
        }
        for x in 0..prev.width() {
            dst_row.data()[x] = match (prev_row.value(x), current_row.value(x)) {
                (Ok(prev), Ok(current)) => current.abs_diff(prev),
                (Err(err), _) | (_, Err(err)) => {
                    result = Err(err);
                    return;
                }
            };
        }
    });
    result
}

fn write_abs_diff_fast_row(
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = prev_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev_row.data().get(..width)?;
            let current = current_row.data().get(..width)?;
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = current.abs_diff(*prev);
            }
            Some(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let prev = prev_row.data().get(..width.saturating_mul(2))?;
            let current = current_row.data().get(..width.saturating_mul(2))?;
            for ((prev, current), dst) in prev
                .chunks_exact(2)
                .zip(current.chunks_exact(2))
                .zip(dst.iter_mut())
            {
                *dst = current[0].abs_diff(prev[0]);
            }
            Some(())
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = prev_row.data().get(..width.saturating_mul(bpp))?;
                let current = current_row.data().get(..width.saturating_mul(bpp))?;
                write_abs_diff_packed_same_layout(prev, current, prev_channels, dst);
                return Some(());
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev = prev_row.data().get(..width.saturating_mul(prev_bpp))?;
            let current = current_row
                .data()
                .get(..width.saturating_mul(current_bpp))?;
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = current.abs_diff(prev);
            }
            Some(())
        }
        _ => None,
    }
}

fn write_abs_diff_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
    dst: &mut [u8],
) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            let bpp = channels.bytes_per_pixel();
            for ((prev, current), dst) in prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .zip(dst.iter_mut())
            {
                let prev_luma = packed_luma_rgb(prev[0], prev[1], prev[2]);
                let current_luma = packed_luma_rgb(current[0], current[1], current[2]);
                *dst = current_luma.abs_diff(prev_luma);
            }
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            let bpp = channels.bytes_per_pixel();
            for ((prev, current), dst) in prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .zip(dst.iter_mut())
            {
                let prev_luma = packed_luma_rgb(prev[2], prev[1], prev[0]);
                let current_luma = packed_luma_rgb(current[2], current[1], current[0]);
                *dst = current_luma.abs_diff(prev_luma);
            }
        }
    }
}

pub(super) fn threshold_hysteresis_rows(
    config: ThresholdDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    state_ring: &mut Vec<u8>,
    state_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    let width = prev.width();
    let height = prev.len();
    state_ring.resize(width.saturating_mul(3), 0);
    state_tags.clear();
    state_tags.resize(3, usize::MAX);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y.saturating_add(1).min(height.saturating_sub(1));
        let prev_slot = match ensure_threshold_state_row(
            config.low,
            config.high,
            prev,
            current,
            width,
            y0,
            state_ring,
            state_tags,
        ) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_slot = if y == y0 {
            prev_slot
        } else {
            match ensure_threshold_state_row(
                config.low,
                config.high,
                prev,
                current,
                width,
                y,
                state_ring,
                state_tags,
            ) {
                Ok(slot) => slot,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        };
        let next_slot = if y1 == y {
            current_slot
        } else {
            match ensure_threshold_state_row(
                config.low,
                config.high,
                prev,
                current,
                width,
                y1,
                state_ring,
                state_tags,
            ) {
                Ok(slot) => slot,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        };
        let prev_state = &state_ring[prev_slot * width..(prev_slot + 1) * width];
        let current_state = &state_ring[current_slot * width..(current_slot + 1) * width];
        let next_state = &state_ring[next_slot * width..(next_slot + 1) * width];
        for x in 0..width {
            let keep = current_state[x] == STRONG
                || (current_state[x] == WEAK
                    && touches_strong_rows(prev_state, current_state, next_state, width, x));
            row.data()[x] = if keep { 255 } else { 0 };
        }
    });
    result
}

fn ensure_threshold_state_row(
    low: u8,
    high: u8,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    width: usize,
    y: usize,
    state_ring: &mut [u8],
    state_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % state_tags.len();
    if state_tags[slot] == y {
        return Ok(slot);
    }
    let prev_row = prev.row(y)?;
    let current_row = current.row(y)?;
    fill_threshold_state_row(
        low,
        high,
        prev_row,
        current_row,
        &mut state_ring[slot * width..(slot + 1) * width],
    )?;
    state_tags[slot] = y;
    Ok(slot)
}

fn fill_threshold_state_row(
    low: u8,
    high: u8,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    state: &mut [u8],
) -> EidosResult<()> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let width = prev_row.width();
            let prev = &prev_row.data()[..width];
            let current = &current_row.data()[..width];
            fill_threshold_state_slices(
                low,
                high,
                prev.iter().copied(),
                current.iter().copied(),
                state,
            );
            Ok(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let width = prev_row.width();
            let prev = &prev_row.data()[..width * 2];
            let current = &current_row.data()[..width * 2];
            fill_threshold_state_slices(
                low,
                high,
                prev.chunks_exact(2).map(|pixel| pixel[0]),
                current.chunks_exact(2).map(|pixel| pixel[0]),
                state,
            );
            Ok(())
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let width = prev_row.width();
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev = &prev_row.data()[..width * prev_bpp];
            let current = &current_row.data()[..width * current_bpp];
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            fill_threshold_state_slices(
                low,
                high,
                prev.chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
                state,
            );
            Ok(())
        }
        _ => {
            for (x, state) in state.iter_mut().enumerate().take(prev_row.width()) {
                *state = threshold_state(
                    current_row.value(x)?.abs_diff(prev_row.value(x)?),
                    low,
                    high,
                );
            }
            Ok(())
        }
    }
}

fn fill_threshold_state_slices(
    low: u8,
    high: u8,
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
    state: &mut [u8],
) {
    for ((prev, current), state) in prev.zip(current).zip(state.iter_mut()) {
        *state = threshold_state(current.abs_diff(prev), low, high);
    }
}

#[inline]
fn threshold_state(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}

fn touches_strong_rows(prev: &[u8], current: &[u8], next: &[u8], width: usize, x: usize) -> bool {
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(width.saturating_sub(1));
    prev[x0..=x1].contains(&2) || current[x0..=x1].contains(&2) || next[x0..=x1].contains(&2)
}

pub(super) fn validate_heatmap_r8(heatmap: &eidos_core::HeatMapFrame) -> EidosResult<()> {
    match heatmap.as_frame().descriptor().fourcc {
        FourCc::R8 | FourCc::GREY => Ok(()),
        fourcc => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

fn difference_native_slices(
    config: FrameDifferenceConfig,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    match config.mode {
        DifferenceMode::Absolute => {
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = mask_if_gt(current.abs_diff(*prev), config.threshold);
            }
        }
        DifferenceMode::CurrentBrighter => {
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = mask_if_gt(current.saturating_sub(*prev), config.threshold);
            }
        }
        DifferenceMode::CurrentDarker => {
            for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
                *dst = mask_if_gt((*prev).saturating_sub(*current), config.threshold);
            }
        }
    }
}

fn difference_yuyv_slices(
    config: FrameDifferenceConfig,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    match config.mode {
        DifferenceMode::Absolute => {
            let mut offset = 0usize;
            for dst in dst.iter_mut() {
                *dst = mask_if_gt(current[offset].abs_diff(prev[offset]), config.threshold);
                offset += 2;
            }
        }
        DifferenceMode::CurrentBrighter => {
            let mut offset = 0usize;
            for dst in dst.iter_mut() {
                *dst = mask_if_gt(current[offset].saturating_sub(prev[offset]), config.threshold);
                offset += 2;
            }
        }
        DifferenceMode::CurrentDarker => {
            let mut offset = 0usize;
            for dst in dst.iter_mut() {
                *dst = mask_if_gt(prev[offset].saturating_sub(current[offset]), config.threshold);
                offset += 2;
            }
        }
    }
}

fn difference_pixel(
    config: FrameDifferenceConfig,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    x: usize,
) -> EidosResult<u8> {
    let prev_value = prev_row.value(x)?;
    let current_value = current_row.value(x)?;
    let changed = match config.mode {
        DifferenceMode::Absolute => current_value.abs_diff(prev_value) > config.threshold,
        DifferenceMode::CurrentBrighter => {
            current_value.saturating_sub(prev_value) > config.threshold
        }
        DifferenceMode::CurrentDarker => {
            prev_value.saturating_sub(current_value) > config.threshold
        }
    };
    Ok(if changed { 255 } else { 0 })
}

fn cleanup_motion_rows(
    config: MotionCleanupConfig,
    width: usize,
    height: usize,
    src: &[u8],
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let min_neighbors = config.min_neighbors as u16;
    dst.for_each_row_mut(|y, mut row| {
        for (x, dst) in row.data().iter_mut().enumerate().take(width) {
            if src[y * width + x] == 0 {
                *dst = 0;
                continue;
            }
            let y0 = y.saturating_sub(1);
            let y1 = y.saturating_add(1).min(height.saturating_sub(1));
            let x0 = x.saturating_sub(1);
            let x1 = x.saturating_add(1).min(width.saturating_sub(1));
            let mut neighbors = 0u16;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    if xx == x && yy == y {
                        continue;
                    }
                    if src[yy * width + xx] != 0 {
                        neighbors += 1;
                    }
                }
            }
            *dst = if neighbors >= min_neighbors { 255 } else { 0 };
        }
    });
    Ok(())
}
