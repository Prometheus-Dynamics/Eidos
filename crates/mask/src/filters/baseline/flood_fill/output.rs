pub(crate) use super::*;

pub(crate) fn flood_mask_region_to_output(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    target_on: bool,
) -> EidosResult<u32> {
    let mut filled = 0u32;
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let mut left = index % width;
        let mut right = left;
        let y = index / width;

        {
            let src_row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "flood fill row is outside mask data",
            })?;
            let src_data = src_row.data();
            let dst_row_start = y * dst_stride;
            let dst_row = &mut dst_data[dst_row_start..dst_row_start + dst_stride];

            while left > 0 {
                let next = left - 1;
                if output_marked_row(dst_row, next) {
                    left = next;
                } else if mark_matching_mask_output_row(src_data, dst_row, next, target_on) {
                    filled = filled.saturating_add(1);
                    left = next;
                } else {
                    break;
                }
            }

            while right + 1 < width {
                let next = right + 1;
                if output_marked_row(dst_row, next) {
                    right = next;
                } else if mark_matching_mask_output_row(src_data, dst_row, next, target_on) {
                    filled = filled.saturating_add(1);
                    right = next;
                } else {
                    break;
                }
            }
        }

        if y > 0 {
            filled = filled.saturating_add(enqueue_mask_neighbor_runs(
                rows,
                width,
                dst_data,
                dst_stride,
                queue,
                y - 1,
                left,
                right,
                target_on,
            )?);
        }
        if y + 1 < height {
            filled = filled.saturating_add(enqueue_mask_neighbor_runs(
                rows,
                width,
                dst_data,
                dst_stride,
                queue,
                y + 1,
                left,
                right,
                target_on,
            )?);
        }
    }
    Ok(filled)
}

pub(crate) fn flood_luma_region_to_output(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    matcher: LumaFloodMatch,
) -> EidosResult<u32> {
    let mut filled = 0u32;
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let mut left = index % width;
        let mut right = left;
        let y = index / width;

        {
            let src_row = rows.row(y)?;
            let dst_row_start = y * dst_stride;
            let dst_row = &mut dst_data[dst_row_start..dst_row_start + dst_stride];

            while left > 0 {
                let next = left - 1;
                if output_marked_row(dst_row, next) {
                    left = next;
                } else if mark_matching_luma_output_row(
                    src_row,
                    dst_row,
                    next,
                    matcher.seed_value,
                    matcher.tolerance,
                ) {
                    filled = filled.saturating_add(1);
                    left = next;
                } else {
                    break;
                }
            }

            while right + 1 < width {
                let next = right + 1;
                if output_marked_row(dst_row, next) {
                    right = next;
                } else if mark_matching_luma_output_row(
                    src_row,
                    dst_row,
                    next,
                    matcher.seed_value,
                    matcher.tolerance,
                ) {
                    filled = filled.saturating_add(1);
                    right = next;
                } else {
                    break;
                }
            }
        }

        if y > 0 {
            filled = filled.saturating_add(enqueue_luma_neighbor_runs(
                rows,
                width,
                dst_data,
                dst_stride,
                queue,
                y - 1,
                left,
                right,
                matcher.seed_value,
                matcher.tolerance,
            )?);
        }
        if y + 1 < height {
            filled = filled.saturating_add(enqueue_luma_neighbor_runs(
                rows,
                width,
                dst_data,
                dst_stride,
                queue,
                y + 1,
                left,
                right,
                matcher.seed_value,
                matcher.tolerance,
            )?);
        }
    }
    Ok(filled)
}

pub(crate) fn write_flood_output_from_mask_bitset(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    visited: &[u8],
    bitset_stride: usize,
    mode: FloodFillOutputMode,
) -> EidosResult<()> {
    if matches!(mode, FloodFillOutputMode::Fill { value: 0 }) {
        return zero_mask(dst);
    }
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = if !row_get(visited, bitset_stride, x, y) {
                0
            } else {
                match mode {
                    FloodFillOutputMode::Copy => {
                        src.row(y).map(|src_row| src_row.data()[x]).unwrap_or(0)
                    }
                    FloodFillOutputMode::Mask => 255,
                    FloodFillOutputMode::Fill { value } => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                }
            };
        }
    });
    Ok(())
}

pub(crate) fn write_flood_output_from_luma_bitset(
    src: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    visited: &[u8],
    bitset_stride: usize,
    mode: FloodFillOutputMode,
) -> EidosResult<()> {
    if matches!(mode, FloodFillOutputMode::Fill { value: 0 }) {
        return zero_mask(dst);
    }
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let src_row = match src.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for x in 0..width {
            row.data()[x] = if !row_get(visited, bitset_stride, x, y) {
                0
            } else {
                match mode {
                    FloodFillOutputMode::Copy => src_row.value(x).unwrap_or(0),
                    FloodFillOutputMode::Mask => 255,
                    FloodFillOutputMode::Fill { value } => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                }
            };
        }
    });
    result
}
