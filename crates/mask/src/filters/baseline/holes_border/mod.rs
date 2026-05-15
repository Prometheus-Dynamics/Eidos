pub(crate) use super::*;
pub(crate) use crate::types::{BorderClearState, BorderRun};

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

    let visited_bytes = flat_len(pixels);
    let (visited, queue) =
        scratch.named_bytes_and_u32_stack_buffer("hole-fill-visited", visited_bytes);
    visited.fill(0);

    for y in 0..height {
        enqueue_background_run(rows, width, visited, queue, 0, y)?;
        if width > 1 {
            enqueue_background_run(rows, width, visited, queue, width - 1, y)?;
        }
    }
    for x in 0..width {
        enqueue_background_run(rows, width, visited, queue, x, 0)?;
        if height > 1 {
            enqueue_background_run(rows, width, visited, queue, x, height - 1)?;
        }
    }

    if queue.is_empty() {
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

    while let (Some(end_x), Some(start_x), Some(y)) = (queue.pop(), queue.pop(), queue.pop()) {
        let y = y as usize;
        let start_x = start_x as usize;
        let end_x = end_x as usize;
        if y > 0 {
            enqueue_background_runs_in_span(rows, width, visited, queue, y - 1, start_x, end_x)?;
        }
        if y + 1 < height {
            enqueue_background_runs_in_span(rows, width, visited, queue, y + 1, start_x, end_x)?;
        }
    }

    let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
    rows_mut.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            let index = y * width + x;
            if row.data()[x] == 0 && !flat_get(visited, index) {
                row.data()[x] = 255;
            }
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

pub(crate) fn enqueue_background_runs_in_span(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    y: usize,
    start_x: usize,
    end_x: usize,
) -> EidosResult<()> {
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "hole fill row is outside mask data",
    })?;
    let mut x = start_x;
    while x <= end_x {
        let index = y * width + x;
        if !flat_get(visited, index) && row.data()[x] == 0 {
            enqueue_background_run(rows, width, visited, queue, x, y)?;
        }
        x += 1;
    }
    Ok(())
}

pub(crate) fn enqueue_background_run(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
) -> EidosResult<()> {
    let index = y * width + x;
    if flat_get(visited, index) {
        return Ok(());
    }
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "hole fill row is outside mask data",
    })?;
    if row.data()[x] != 0 {
        return Ok(());
    }

    let mut start_x = x;
    while start_x > 0 {
        let next = start_x - 1;
        let next_index = y * width + next;
        if flat_get(visited, next_index) || row.data()[next] != 0 {
            break;
        }
        start_x = next;
    }

    let mut end_x = x;
    while end_x + 1 < width {
        let next = end_x + 1;
        let next_index = y * width + next;
        if flat_get(visited, next_index) || row.data()[next] != 0 {
            break;
        }
        end_x = next;
    }

    let row_offset = y * width;
    flat_set_range(visited, row_offset + start_x, row_offset + end_x);
    queue.push(y as u32);
    queue.push(start_x as u32);
    queue.push(end_x as u32);
    Ok(())
}

pub(crate) fn clear_border_components(
    mask: &mut MaskFrame,
    scratch: &mut Scratch,
    state: &mut BorderClearState,
) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let _ = scratch.named_bytes("border-clear-rle", 0);
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let BorderClearState {
        runs,
        prev_row,
        current_row,
        parents,
        touches_border,
    } = state;
    runs.clear();
    prev_row.clear();
    current_row.clear();
    parents.clear();
    parents.push(0);
    touches_border.clear();
    touches_border.push(false);
    let mut next_label = 1usize;

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "border clear row is outside mask data",
        })?;
        current_row.clear();
        let mut x = 0usize;
        while x < width {
            while x < width && row.data()[x] == 0 {
                x += 1;
            }
            if x == width {
                break;
            }
            let start_x = x;
            while x < width && row.data()[x] != 0 {
                x += 1;
            }
            let end_x = x - 1;
            let label = next_label;
            next_label = next_label.saturating_add(1);
            parents.push(label);
            touches_border.push(y == 0 || y + 1 == height || start_x == 0 || end_x + 1 == width);
            let run = BorderRun {
                y,
                start_x,
                end_x,
                label,
            };
            for previous in prev_row.iter().copied() {
                if border_runs_touch(run, previous) {
                    union_border_labels(parents, run.label, previous.label);
                }
            }
            current_row.push(run);
            runs.push(run);
        }
        std::mem::swap(prev_row, current_row);
    }

    for label in 1..parents.len() {
        let root = find_border_label(parents, label);
        if touches_border[label] {
            touches_border[root] = true;
        }
    }

    let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
    let mut run_index = 0usize;
    rows_mut.for_each_row_mut(|y, mut row| {
        while run_index < runs.len() && runs[run_index].y < y {
            run_index += 1;
        }
        let mut index = run_index;
        while index < runs.len() && runs[index].y == y {
            let run = runs[index];
            let root = find_border_label(parents, run.label);
            if touches_border[root] {
                row.data()[run.start_x..=run.end_x].fill(0);
            }
            index += 1;
        }
    });
    Ok(())
}

pub(crate) fn border_runs_touch(current: BorderRun, previous: BorderRun) -> bool {
    current.start_x <= previous.end_x && previous.start_x <= current.end_x
}

pub(crate) fn find_border_label(parents: &mut [usize], label: usize) -> usize {
    if parents[label] != label {
        parents[label] = find_border_label(parents, parents[label]);
    }
    parents[label]
}

pub(crate) fn union_border_labels(parents: &mut [usize], left: usize, right: usize) {
    let left_root = find_border_label(parents, left);
    let right_root = find_border_label(parents, right);
    if left_root == right_root {
        return;
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    parents[child] = root;
}
