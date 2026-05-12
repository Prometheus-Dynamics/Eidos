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
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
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

    let visited_bytes = pixels.saturating_add(7) / 8;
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
            if row.data()[x] == 0 && !visited_bit(visited, index) {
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
        if !visited_bit(visited, index) && row.data()[x] == 0 {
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
    if visited_bit(visited, index) {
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
        if visited_bit(visited, next_index) || row.data()[next] != 0 {
            break;
        }
        start_x = next;
    }

    let mut end_x = x;
    while end_x + 1 < width {
        let next = end_x + 1;
        let next_index = y * width + next;
        if visited_bit(visited, next_index) || row.data()[next] != 0 {
            break;
        }
        end_x = next;
    }

    let row_offset = y * width;
    set_visited_range(visited, row_offset + start_x, row_offset + end_x);
    queue.push(y as u32);
    queue.push(start_x as u32);
    queue.push(end_x as u32);
    Ok(())
}

#[inline]
pub(crate) fn visited_bit(visited: &[u8], index: usize) -> bool {
    let byte = visited[index >> 3];
    let mask = 1u8 << (index & 7);
    byte & mask != 0
}

#[inline]
pub(crate) fn set_visited_range(visited: &mut [u8], start: usize, end: usize) {
    debug_assert!(start <= end);
    let start_byte = start >> 3;
    let end_byte = end >> 3;
    let start_bit = start & 7;
    let end_bit = end & 7;
    if start_byte == end_byte {
        let start_mask = u8::MAX << start_bit;
        let end_mask = u8::MAX >> (7 - end_bit);
        visited[start_byte] |= start_mask & end_mask;
        return;
    }
    visited[start_byte] |= u8::MAX << start_bit;
    if start_byte + 1 < end_byte {
        visited[start_byte + 1..end_byte].fill(u8::MAX);
    }
    visited[end_byte] |= u8::MAX >> (7 - end_bit);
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
