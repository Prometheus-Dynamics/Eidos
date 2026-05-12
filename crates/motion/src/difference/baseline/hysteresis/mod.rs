pub(crate) use super::*;
pub(crate) fn threshold_hysteresis_rows(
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

pub(crate) fn ensure_threshold_state_row(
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

pub(crate) fn fill_threshold_state_row(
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

pub(crate) fn fill_threshold_state_slices(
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
pub(crate) fn threshold_state(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}

pub(crate) fn touches_strong_rows(
    prev: &[u8],
    current: &[u8],
    next: &[u8],
    width: usize,
    x: usize,
) -> bool {
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(width.saturating_sub(1));
    prev[x0..=x1].contains(&2) || current[x0..=x1].contains(&2) || next[x0..=x1].contains(&2)
}
