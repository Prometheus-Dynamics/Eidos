pub(crate) use super::*;
pub(crate) use crate::types::BorderClearState;

pub(crate) fn neighborhood_mask(
    mask: &mut MaskFrame,
    config: NeighborhoodConfig,
    majority: bool,
    integral: &mut Vec<u32>,
    output: &mut Vec<u8>,
) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let radius = config.radius as usize;
    if radius == 0 {
        return Ok(());
    }
    let shape = mask.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    if radius == 1 {
        integral.clear();
        return neighborhood_mask_radius1_in_place(mask, width, height, config, majority, output);
    }
    let rows = mask.as_frame().visible_rows(0)?;
    build_integral(rows, width, height, integral)?;
    output.clear();
    output.resize(width.saturating_mul(height), 0);
    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let y0 = y.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width.saturating_sub(1));
            let y1 = y.saturating_add(radius).min(height.saturating_sub(1));
            let sum = integral_sum(integral, width + 1, x0, y0, x1 + 1, y1 + 1);
            let current = rows.row(y).map(|row| row.data()[x]).unwrap_or(0);
            output[y * width + x] = if majority {
                let threshold = if config.threshold == 0 {
                    (((x1 - x0 + 1) * (y1 - y0 + 1)) / 2 + 1) as u32
                } else {
                    config.threshold
                };
                if sum >= threshold { 255 } else { 0 }
            } else if current != 0 && sum <= config.threshold.max(1) {
                0
            } else {
                current
            };
        }
    }
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&output[y * width..(y + 1) * width]);
    });
    Ok(())
}

fn neighborhood_mask_radius1_in_place(
    mask: &mut MaskFrame,
    width: usize,
    height: usize,
    config: NeighborhoodConfig,
    majority: bool,
    output: &mut Vec<u8>,
) -> EidosResult<()> {
    output.clear();
    if width == 0 || height == 0 {
        return Ok(());
    }
    let row_buffers = height.min(2);
    output.resize(width.saturating_mul(row_buffers), 0);
    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "radius-1 neighborhood mask has no writable plane",
        })?;
    let stride = plane.stride();
    let data = plane.data();
    for y in 0..height {
        let slot = y % row_buffers;
        let out_start = slot * width;
        {
            let data_ref: &[u8] = data;
            let prev = (y > 0).then(|| {
                let start = (y - 1) * stride;
                &data_ref[start..start + width]
            });
            let current_start = y * stride;
            let current = &data_ref[current_start..current_start + width];
            let next = (y + 1 < height).then(|| {
                let start = (y + 1) * stride;
                &data_ref[start..start + width]
            });
            let out = &mut output[out_start..out_start + width];
            write_neighborhood_radius1_row(prev, current, next, out, majority, config);
        }
        if y > 0 {
            let finished_slot = (y - 1) % row_buffers;
            let src_start = finished_slot * width;
            let dst_start = (y - 1) * stride;
            data[dst_start..dst_start + width]
                .copy_from_slice(&output[src_start..src_start + width]);
        }
    }
    let finished_slot = (height - 1) % row_buffers;
    let src_start = finished_slot * width;
    let dst_start = (height - 1) * stride;
    data[dst_start..dst_start + width].copy_from_slice(&output[src_start..src_start + width]);
    Ok(())
}

fn write_neighborhood_radius1_row(
    prev: Option<&[u8]>,
    current: &[u8],
    next: Option<&[u8]>,
    out: &mut [u8],
    majority: bool,
    config: NeighborhoodConfig,
) {
    let width = current.len();
    if width == 0 {
        return;
    }
    let threshold = config.threshold.max(1);
    for x in 0..width {
        let sum = if x > 0 && x + 1 < width {
            neighborhood_radius1_interior_sum(prev, current, next, x)
        } else {
            neighborhood_radius1_edge_sum(prev, current, next, x)
        };
        out[x] = if majority {
            let threshold = if config.threshold == 0 {
                (neighborhood_radius1_area(prev.is_some(), next.is_some(), x, width) / 2 + 1) as u32
            } else {
                config.threshold
            };
            if sum >= threshold { 255 } else { 0 }
        } else if current[x] != 0 && sum <= threshold {
            0
        } else {
            current[x]
        };
    }
}

#[inline]
fn neighborhood_radius1_interior_sum(
    prev: Option<&[u8]>,
    current: &[u8],
    next: Option<&[u8]>,
    x: usize,
) -> u32 {
    row_triplet_sum(current, x)
        + prev.map(|row| row_triplet_sum(row, x)).unwrap_or(0)
        + next.map(|row| row_triplet_sum(row, x)).unwrap_or(0)
}

#[inline]
fn row_triplet_sum(row: &[u8], x: usize) -> u32 {
    u32::from(row[x - 1] != 0) + u32::from(row[x] != 0) + u32::from(row[x + 1] != 0)
}

fn neighborhood_radius1_edge_sum(
    prev: Option<&[u8]>,
    current: &[u8],
    next: Option<&[u8]>,
    x: usize,
) -> u32 {
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(current.len().saturating_sub(1));
    row_span_sum(current, x0, x1)
        + prev.map(|row| row_span_sum(row, x0, x1)).unwrap_or(0)
        + next.map(|row| row_span_sum(row, x0, x1)).unwrap_or(0)
}

fn row_span_sum(row: &[u8], x0: usize, x1: usize) -> u32 {
    let mut sum = 0u32;
    for value in &row[x0..=x1] {
        sum += u32::from(*value != 0);
    }
    sum
}

#[inline]
fn neighborhood_radius1_area(has_prev: bool, has_next: bool, x: usize, width: usize) -> usize {
    let horizontal = if width == 1 || x == 0 || x + 1 == width {
        width.min(2)
    } else {
        3
    };
    horizontal * (1 + usize::from(has_prev) + usize::from(has_next))
}

pub(crate) fn fill_mask_holes(mask: &mut MaskFrame, scratch: &mut Scratch) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(pixels, "hole fill queue exceeds u32 pixel index capacity")?;

    if !mask_has_border_background(rows, width, height)? {
        let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
        rows_mut.for_each_row_mut(|_, mut row| {
            for value in row.data()[..width].iter_mut() {
                if *value == 0 {
                    *value = 255;
                }
            }
        });
        return Ok(());
    }

    // One byte per pixel marks background reachable from the border, so the
    // span fill can mark whole runs and the final pass is a byte select.
    let (visited, queue) = scratch.named_bytes_and_u32_stack_buffer("hole-fill-visited", pixels);
    visited.fill(0);
    let last_x = width - 1;
    let last_y = height - 1;
    let border = (0..width)
        .flat_map(|x| [(x, 0), (x, last_y)])
        .chain((0..height).flat_map(|y| [(0, y), (last_x, y)]));
    span_fill_marks(rows, width, height, visited, width, queue, border, false)?;

    let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
    rows_mut.for_each_row_mut(|y, mut row| {
        let reached = &visited[y * width..(y + 1) * width];
        for (value, &reached) in row.data()[..width].iter_mut().zip(reached) {
            // Unreached background is a hole; everything else is kept.
            *value |= !reached & 0u8.wrapping_sub((*value == 0) as u8);
        }
    });
    Ok(())
}

pub(crate) fn mask_has_border_background(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    if width == 0 || height == 0 {
        return Ok(false);
    }
    let top = rows.row(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "hole fill top row is outside mask data",
    })?;
    if top.data()[..width].contains(&0) {
        return Ok(true);
    }
    if height > 1 {
        let bottom = rows
            .row(height - 1)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "hole fill bottom row is outside mask data",
            })?;
        if bottom.data()[..width].contains(&0) {
            return Ok(true);
        }
    }
    if height > 2 {
        for y in 1..height - 1 {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "hole fill border row is outside mask data",
            })?;
            if row.data()[0] == 0 || row.data()[width - 1] == 0 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(crate) fn clear_border_components(
    mask: &mut MaskFrame,
    scratch: &mut Scratch,
    _state: &mut BorderClearState,
) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    validate_u32_queue_capacity(
        width.saturating_mul(height),
        "border clear queue exceeds u32 pixel index capacity",
    )?;
    if width == 0 || height == 0 {
        return Ok(());
    }
    // Foreground reachable from the border is marked in a byte plane by the
    // shared span fill, then cleared with one branch-free pass.
    let pixels = width * height;
    let (reached, queue) = scratch.named_bytes_and_u32_stack_buffer("border-clear-reached", pixels);
    reached.fill(0);
    let last_x = width - 1;
    let last_y = height - 1;
    let border = (0..width)
        .flat_map(|x| [(x, 0), (x, last_y)])
        .chain((0..height).flat_map(|y| [(0, y), (last_x, y)]));
    span_fill_marks(rows, width, height, reached, width, queue, border, true)?;

    let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
    rows_mut.for_each_row_mut(|y, mut row| {
        let reached = &reached[y * width..(y + 1) * width];
        for (value, &reached) in row.data()[..width].iter_mut().zip(reached) {
            *value &= !reached;
        }
    });
    Ok(())
}
