pub(crate) use super::*;

#[derive(Clone, Copy)]
pub(crate) struct ThresholdStateRows<'a> {
    pub(crate) low: u8,
    pub(crate) high: u8,
    pub(crate) prev: LumaRows<'a>,
    pub(crate) current: LumaRows<'a>,
    pub(crate) width: usize,
}

pub(crate) fn threshold_hysteresis_rows(
    config: ThresholdDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    state_ring: &mut Vec<u8>,
    state_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    if let Some(dst) = dst.try_as_contiguous_visible_plane_mut(0)? {
        return threshold_hysteresis_rows_contiguous(
            config, prev, current, dst, state_ring, state_tags,
        );
    }
    let mut dst = dst.visible_rows_mut(0)?;
    threshold_hysteresis_rows_strided(config, prev, current, &mut dst, state_ring, state_tags)
}

fn threshold_hysteresis_rows_contiguous(
    config: ThresholdDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut [u8],
    state_ring: &mut Vec<u8>,
    state_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    let width = prev.width();
    let height = prev.len();
    let rows = ThresholdStateRows {
        low: config.low,
        high: config.high,
        prev,
        current,
        width,
    };
    state_ring.resize(width.saturating_mul(4), 0);
    state_tags.clear();
    state_tags.resize(4, usize::MAX);

    let mut y = 0usize;
    while y + 1 < height {
        let row_indices = [
            y.saturating_sub(1),
            y,
            y + 1,
            y.saturating_add(2).min(height - 1),
        ];
        let mut slots = [0usize; 4];
        for (slot, row) in slots.iter_mut().zip(row_indices) {
            *slot = ensure_threshold_state_row(&rows, row, state_ring, state_tags)?;
        }
        let prev_state = &state_ring[slots[0] * width..(slots[0] + 1) * width];
        let current_state = &state_ring[slots[1] * width..(slots[1] + 1) * width];
        let next_state = &state_ring[slots[2] * width..(slots[2] + 1) * width];
        let after_next_state = &state_ring[slots[3] * width..(slots[3] + 1) * width];
        let (through_current, after_current) = dst.split_at_mut((y + 1) * width);
        let current_dst = &mut through_current[y * width..(y + 1) * width];
        let next_dst = &mut after_current[..width];
        eidos_frame::hysteresis_ternary_state_to_mask_row_pair(
            prev_state,
            current_state,
            next_state,
            after_next_state,
            width,
            current_dst,
            next_dst,
        );
        y += 2;
    }

    if y < height {
        let y0 = y.saturating_sub(1);
        let y1 = y.saturating_add(1).min(height - 1);
        let prev_slot = ensure_threshold_state_row(&rows, y0, state_ring, state_tags)?;
        let current_slot = if y == y0 {
            prev_slot
        } else {
            ensure_threshold_state_row(&rows, y, state_ring, state_tags)?
        };
        let next_slot = if y1 == y {
            current_slot
        } else {
            ensure_threshold_state_row(&rows, y1, state_ring, state_tags)?
        };
        let prev_state = &state_ring[prev_slot * width..(prev_slot + 1) * width];
        let current_state = &state_ring[current_slot * width..(current_slot + 1) * width];
        let next_state = &state_ring[next_slot * width..(next_slot + 1) * width];
        eidos_frame::hysteresis_state_to_mask_row(
            WEAK,
            STRONG,
            prev_state,
            current_state,
            next_state,
            width,
            &mut dst[y * width..(y + 1) * width],
        );
    }
    Ok(())
}

fn threshold_hysteresis_rows_strided(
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
    let rows = ThresholdStateRows {
        low: config.low,
        high: config.high,
        prev,
        current,
        width,
    };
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
        let prev_slot = match ensure_threshold_state_row(&rows, y0, state_ring, state_tags) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_slot = if y == y0 {
            prev_slot
        } else {
            match ensure_threshold_state_row(&rows, y, state_ring, state_tags) {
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
            match ensure_threshold_state_row(&rows, y1, state_ring, state_tags) {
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
        eidos_frame::hysteresis_state_to_mask_row(
            WEAK,
            STRONG,
            prev_state,
            current_state,
            next_state,
            width,
            row.data(),
        );
    });
    result
}

pub(crate) fn ensure_threshold_state_row(
    rows: &ThresholdStateRows<'_>,
    y: usize,
    state_ring: &mut [u8],
    state_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % state_tags.len();
    if state_tags[slot] == y {
        return Ok(slot);
    }
    let prev_row = rows.prev.row(y)?;
    let current_row = rows.current.row(y)?;
    fill_threshold_state_row(
        rows.low,
        rows.high,
        prev_row,
        current_row,
        &mut state_ring[slot * rows.width..(slot + 1) * rows.width],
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
            eidos_frame::threshold_state_native_row(low, high, prev, current, state);
            Ok(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let width = prev_row.width();
            let prev = &prev_row.data()[..width * 2];
            let current = &current_row.data()[..width * 2];
            eidos_frame::threshold_state_strided_row(low, high, 2, width, prev, current, state);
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
            eidos_frame::threshold_state_packed_luma_pair_row(
                low,
                high,
                prev_channels,
                current_channels,
                width,
                prev,
                current,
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
