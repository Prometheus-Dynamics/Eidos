use super::*;
use crate::types::{BorderClearState, BorderRun};

pub(super) fn downscale_mask_rows(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    factor: usize,
) -> EidosResult<()> {
    if factor == 2 {
        return downscale_mask_rows_2x2(src, dst);
    }
    let mut result = Ok(());
    let dst_width = dst.row_bytes();
    dst.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        for dx in 0..dst_width {
            let sx0 = dx * factor;
            let sy0 = dy * factor;
            let mut sum = 0u32;
            let mut count = 0u32;
            for sy in sy0..(sy0 + factor).min(src.len()) {
                let Some(src_row) = src.row(sy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "downscale source row is outside mask data",
                    });
                    return;
                };
                for sx in sx0..(sx0 + factor).min(src.row_bytes()) {
                    sum += src_row.data()[sx] as u32;
                    count += 1;
                }
            }
            dst_row.data()[dx] = if count == 0 { 0 } else { (sum / count) as u8 };
        }
    });
    result
}

fn downscale_mask_rows_2x2(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    let src_width = src.row_bytes();
    let src_height = src.len();
    let dst_width = dst.row_bytes();
    let dst_height = dst.len();
    let full_blocks =
        dst_width.saturating_mul(2) <= src_width && dst_height.saturating_mul(2) <= src_height;
    dst.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let sy = dy * 2;
        let Some(row0) = src.row(sy) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "downscale source row is outside mask data",
            });
            return;
        };
        let Some(row1) = src.row(sy + 1) else {
            if full_blocks || sy + 1 < src_height {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "downscale source row is outside mask data",
                });
                return;
            }
            let row0 = row0.data();
            for dx in 0..dst_width {
                let sx = dx * 2;
                let mut sum = u32::from(row0[sx]);
                let mut count = 1u32;
                if sx + 1 < src_width {
                    sum += u32::from(row0[sx + 1]);
                    count += 1;
                }
                dst_row.data()[dx] = (sum / count) as u8;
            }
            return;
        };
        let row0 = row0.data();
        let row1 = row1.data();
        let dst = dst_row.data();
        if full_blocks {
            for ((top, bottom), out) in row0
                .chunks_exact(2)
                .zip(row1.chunks_exact(2))
                .zip(dst.iter_mut())
                .take(dst_width)
            {
                let sum = u16::from(top[0])
                    + u16::from(top[1])
                    + u16::from(bottom[0])
                    + u16::from(bottom[1]);
                *out = (sum >> 2) as u8;
            }
            return;
        }
        for dx in 0..dst_width {
            let sx = dx * 2;
            let mut sum = u32::from(row0[sx]);
            let mut count = 1u32;
            if sx + 1 < src_width {
                sum += u32::from(row0[sx + 1]);
                count += 1;
            }
            sum += u32::from(row1[sx]);
            count += 1;
            if sx + 1 < src_width {
                sum += u32::from(row1[sx + 1]);
                count += 1;
            }
            dst[dx] = (sum / count) as u8;
        }
    });
    result
}

pub(super) fn neighborhood_mask(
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

pub(super) fn fill_mask_holes(mask: &mut MaskFrame, scratch: &mut Scratch) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(pixels, "hole fill queue exceeds u32 pixel index capacity")?;
    let (visited, queue) = scratch.named_bytes_and_u32_stack_buffer("hole-fill-visited", pixels);
    visited.fill(0);

    for y in 0..height {
        enqueue_background(rows, width, visited, queue, 0, y)?;
        if width > 1 {
            enqueue_background(rows, width, visited, queue, width - 1, y)?;
        }
    }
    for x in 0..width {
        enqueue_background(rows, width, visited, queue, x, 0)?;
        if height > 1 {
            enqueue_background(rows, width, visited, queue, x, height - 1)?;
        }
    }

    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let x = index % width;
        let y = index / width;
        if x > 0 {
            enqueue_background(rows, width, visited, queue, x - 1, y)?;
        }
        if x + 1 < width {
            enqueue_background(rows, width, visited, queue, x + 1, y)?;
        }
        if y > 0 {
            enqueue_background(rows, width, visited, queue, x, y - 1)?;
        }
        if y + 1 < height {
            enqueue_background(rows, width, visited, queue, x, y + 1)?;
        }
    }

    let mut rows_mut = mask.as_frame_mut().visible_rows_mut(0)?;
    rows_mut.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            let index = y * width + x;
            if row.data()[x] == 0 && visited[index] == 0 {
                row.data()[x] = 255;
            }
        }
    });
    Ok(())
}

pub(super) fn clear_border_components(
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

fn border_runs_touch(current: BorderRun, previous: BorderRun) -> bool {
    current.start_x <= previous.end_x && previous.start_x <= current.end_x
}

fn find_border_label(parents: &mut [usize], label: usize) -> usize {
    if parents[label] != label {
        parents[label] = find_border_label(parents, parents[label]);
    }
    parents[label]
}

fn union_border_labels(parents: &mut [usize], left: usize, right: usize) {
    let left_root = find_border_label(parents, left);
    let right_root = find_border_label(parents, right);
    if left_root == right_root {
        return;
    }
    let root = left_root.min(right_root);
    let child = left_root.max(right_root);
    parents[child] = root;
}

pub(super) fn seeded_flood_fill(
    mask: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    fill: u8,
    scratch: &mut Scratch,
) -> EidosResult<u32> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let rows = mask.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let seed_x = seed_x as usize;
    let seed_y = seed_y as usize;
    if seed_x >= width || seed_y >= height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "flood fill seed is outside mask bounds",
        });
    }
    let seed_row = rows.row(seed_y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "flood fill seed row is outside mask data",
    })?;
    let target_on = seed_row.data()[seed_x] != 0;
    let fill_value = if fill == 0 { 0 } else { 255 };
    if target_on == (fill_value != 0) {
        return Ok(0);
    }

    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(pixels, "flood fill queue exceeds u32 pixel index capacity")?;
    let (_, queue) = scratch.named_bytes_and_u32_stack_buffer("seeded-flood-fill-in-place", 0);
    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "flood fill mask has no writable plane",
        })?;
    let stride = plane.stride();
    let data = plane.data();
    queue.push((seed_y * width + seed_x) as u32);
    data[seed_y * stride + seed_x] = fill_value;

    let mut filled = 1u32;
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let mut left = index % width;
        let mut right = left;
        let y = index / width;

        while left > 0
            && mark_matching_mask_in_place(data, stride, left - 1, y, target_on, fill_value)
        {
            left -= 1;
            filled = filled.saturating_add(1);
        }
        while right + 1 < width
            && mark_matching_mask_in_place(data, stride, right + 1, y, target_on, fill_value)
        {
            right += 1;
            filled = filled.saturating_add(1);
        }

        if y > 0 {
            filled = filled.saturating_add(enqueue_mask_neighbor_runs_in_place(
                data,
                width,
                stride,
                queue,
                y - 1,
                left,
                right,
                target_on,
                fill_value,
            ));
        }
        if y + 1 < height {
            filled = filled.saturating_add(enqueue_mask_neighbor_runs_in_place(
                data,
                width,
                stride,
                queue,
                y + 1,
                left,
                right,
                target_on,
                fill_value,
            ));
        }
    }

    Ok(filled)
}

pub(super) fn seeded_flood_fill_output(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    mode: FloodFillOutputMode,
    scratch: &mut Scratch,
) -> EidosResult<u32> {
    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let seed_x = seed_x as usize;
    let seed_y = seed_y as usize;
    if seed_x >= width || seed_y >= height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "flood fill seed is outside mask bounds",
        });
    }
    let target_on = rows
        .row(seed_y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "flood fill seed row is outside mask data",
        })?
        .data()[seed_x]
        != 0;
    if matches!(
        mode,
        FloodFillOutputMode::Mask | FloodFillOutputMode::Fill { value: 1..=u8::MAX }
    ) {
        return seeded_flood_fill_output_mask(
            rows, dst, width, height, seed_x, seed_y, target_on, scratch,
        );
    }
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(pixels, "flood fill queue exceeds u32 pixel index capacity")?;
    let (visited, queue) =
        scratch.named_bytes_and_u32_stack_buffer("seeded-flood-fill-output-visited", pixels);
    visited.fill(0);
    enqueue_matching_mask(rows, width, visited, queue, seed_x, seed_y, target_on)?;
    flood_mask_region(rows, width, height, visited, queue, target_on)?;
    write_flood_output_from_mask(rows, dst, width, visited, mode)?;
    Ok(queue.len() as u32)
}

pub(super) fn tolerance_luma_flood_fill(
    src: &eidos_core::FrameLease,
    dst: &mut MaskFrame,
    seed_x: u32,
    seed_y: u32,
    config: LumaFloodFillConfig,
    scratch: &mut Scratch,
) -> EidosResult<u32> {
    let source = luma_source(src, LumaPolicy::PreferNative)?;
    validate_same_dimensions(src, dst.as_frame())?;
    validate_mask_dst(dst)?;
    validate_no_alias_if_required(src, dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;
    let rows = source.rows()?;
    let width = rows.width();
    let height = rows.len();
    let seed_x = seed_x as usize;
    let seed_y = seed_y as usize;
    if seed_x >= width || seed_y >= height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma flood fill seed is outside frame bounds",
        });
    }
    let seed_value = rows.row(seed_y)?.value(seed_x)?;
    if matches!(
        config.output,
        FloodFillOutputMode::Mask | FloodFillOutputMode::Fill { value: 1..=u8::MAX }
    ) {
        return tolerance_luma_flood_fill_mask(
            rows,
            dst,
            width,
            height,
            seed_x,
            seed_y,
            seed_value,
            config.tolerance,
            scratch,
        );
    }
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(
        pixels,
        "luma flood fill queue exceeds u32 pixel index capacity",
    )?;
    let (visited, queue) =
        scratch.named_bytes_and_u32_stack_buffer("luma-flood-fill-visited", pixels);
    visited.fill(0);
    enqueue_matching_luma(
        rows,
        width,
        visited,
        queue,
        seed_x,
        seed_y,
        seed_value,
        config.tolerance,
    )?;
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let x = index % width;
        let y = index / width;
        if x > 0 {
            enqueue_matching_luma(
                rows,
                width,
                visited,
                queue,
                x - 1,
                y,
                seed_value,
                config.tolerance,
            )?;
        }
        if x + 1 < width {
            enqueue_matching_luma(
                rows,
                width,
                visited,
                queue,
                x + 1,
                y,
                seed_value,
                config.tolerance,
            )?;
        }
        if y > 0 {
            enqueue_matching_luma(
                rows,
                width,
                visited,
                queue,
                x,
                y - 1,
                seed_value,
                config.tolerance,
            )?;
        }
        if y + 1 < height {
            enqueue_matching_luma(
                rows,
                width,
                visited,
                queue,
                x,
                y + 1,
                seed_value,
                config.tolerance,
            )?;
        }
    }
    write_flood_output_from_luma(rows, dst, width, visited, config.output)?;
    Ok(queue.len() as u32)
}

fn seeded_flood_fill_output_mask(
    rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    target_on: bool,
    scratch: &mut Scratch,
) -> EidosResult<u32> {
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(pixels, "flood fill queue exceeds u32 pixel index capacity")?;
    zero_mask(dst)?;
    let (_, queue) = scratch.named_bytes_and_u32_stack_buffer("seeded-flood-fill-output-mask", 0);
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "flood fill output mask has no writable plane",
        })?;
    let dst_stride = plane.stride();
    let dst_data = plane.data();
    let mut filled = 0u32;
    if enqueue_matching_mask_output(
        rows, width, dst_data, dst_stride, queue, seed_x, seed_y, target_on,
    )? {
        filled = 1;
    }
    filled = filled.saturating_add(flood_mask_region_to_output(
        rows, width, height, dst_data, dst_stride, queue, target_on,
    )?);
    Ok(filled)
}

fn tolerance_luma_flood_fill_mask(
    rows: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
    seed_x: usize,
    seed_y: usize,
    seed_value: u8,
    tolerance: u8,
    scratch: &mut Scratch,
) -> EidosResult<u32> {
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(
        pixels,
        "luma flood fill queue exceeds u32 pixel index capacity",
    )?;
    zero_mask(dst)?;
    let (_, queue) = scratch.named_bytes_and_u32_stack_buffer("luma-flood-fill-mask", 0);
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma flood fill output mask has no writable plane",
        })?;
    let dst_stride = plane.stride();
    let dst_data = plane.data();
    let mut filled = 0u32;
    if enqueue_matching_luma_output(
        rows, width, dst_data, dst_stride, queue, seed_x, seed_y, seed_value, tolerance,
    )? {
        filled = 1;
    }
    filled = filled.saturating_add(flood_luma_region_to_output(
        rows, width, height, dst_data, dst_stride, queue, seed_value, tolerance,
    )?);
    Ok(filled)
}

pub(super) fn flood_mask_region(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    target_on: bool,
) -> EidosResult<()> {
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let x = index % width;
        let y = index / width;
        if x > 0 {
            enqueue_matching_mask(rows, width, visited, queue, x - 1, y, target_on)?;
        }
        if x + 1 < width {
            enqueue_matching_mask(rows, width, visited, queue, x + 1, y, target_on)?;
        }
        if y > 0 {
            enqueue_matching_mask(rows, width, visited, queue, x, y - 1, target_on)?;
        }
        if y + 1 < height {
            enqueue_matching_mask(rows, width, visited, queue, x, y + 1, target_on)?;
        }
    }
    Ok(())
}

fn flood_mask_region_to_output(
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

fn flood_luma_region_to_output(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    seed_value: u8,
    tolerance: u8,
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
                    src_row, dst_row, next, seed_value, tolerance,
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
                    src_row, dst_row, next, seed_value, tolerance,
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
                seed_value,
                tolerance,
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
                seed_value,
                tolerance,
            )?);
        }
    }
    Ok(filled)
}

pub(super) fn write_flood_output_from_mask(
    src: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    visited: &[u8],
    mode: FloodFillOutputMode,
) -> EidosResult<()> {
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            let index = y * width + x;
            row.data()[x] = if visited[index] == 0 {
                0
            } else {
                match mode {
                    FloodFillOutputMode::Fill { value } => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                    FloodFillOutputMode::Copy => {
                        src.row(y).map(|src_row| src_row.data()[x]).unwrap_or(0)
                    }
                    FloodFillOutputMode::Mask => 255,
                }
            };
        }
    });
    Ok(())
}

pub(super) fn write_flood_output_from_luma(
    src: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    visited: &[u8],
    mode: FloodFillOutputMode,
) -> EidosResult<()> {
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
            let index = y * width + x;
            row.data()[x] = if visited[index] == 0 {
                0
            } else {
                match mode {
                    FloodFillOutputMode::Fill { value } => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                    FloodFillOutputMode::Copy => src_row.value(x).unwrap_or(0),
                    FloodFillOutputMode::Mask => 255,
                }
            };
        }
    });
    result
}

pub(super) fn distance_transform_l1(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const INF: u32 = 255;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let distances = scratch.named_u32s("distance-transform-l1", width.saturating_mul(height));

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        for x in 0..width {
            distances[y * width + x] = if row.data()[x] == 0 { 0 } else { INF };
        }
    }

    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            let mut best = distances[index];
            if x > 0 {
                best = best.min(capped_distance_increment(distances[index - 1]));
            }
            if y > 0 {
                best = best.min(capped_distance_increment(distances[index - width]));
            }
            distances[index] = best;
        }
    }

    for y in (0..height).rev() {
        for x in (0..width).rev() {
            let index = y * width + x;
            let mut best = distances[index];
            if x + 1 < width {
                best = best.min(capped_distance_increment(distances[index + 1]));
            }
            if y + 1 < height {
                best = best.min(capped_distance_increment(distances[index + width]));
            }
            distances[index] = best;
        }
    }

    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = distances[y * width + x] as u8;
        }
    });
    Ok(())
}

pub(super) fn distance_transform_chessboard(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const INF: u32 = 255;
    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let distances = scratch.named_u32s(
        "distance-transform-chessboard",
        width.saturating_mul(height),
    );
    initialize_distance_buffer(rows, width, height, distances, INF)?;

    chessboard_forward_pass(distances, width, height);
    chessboard_backward_pass(distances, width, height);
    write_distance_buffer(dst, width, distances)
}

pub(super) fn distance_transform_l2(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const OUTPUT_CAP: u16 = 255 * 255;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    let work_len = width.max(height);
    let mut has_background = false;
    let (horizontal, row_output, row_input, envelope, starts) =
        scratch.l2_distance_work_buffers("distance-transform-l2-capped", pixels, work_len);

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        has_background |= horizontal_binary_distance_row_u8(
            row.data(),
            width,
            &mut horizontal[y * width..(y + 1) * width],
        );
    }

    if !has_background {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|_, mut row| {
            row.data()
                .iter_mut()
                .take(width)
                .for_each(|pixel| *pixel = 255);
        });
        return Ok(());
    }

    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "distance transform destination has no mask plane",
        });
    };
    let dst_stride = dst_plane.stride();
    let dst_data = dst_plane.data();
    for x in 0..width {
        for y in 0..height {
            let distance = u32::from(horizontal[y * width + x]);
            row_input[y] = distance.saturating_mul(distance);
        }
        squared_distance_transform_1d_capped_u16(
            &row_input[..height],
            &mut row_output[..height],
            &mut envelope[..height],
            &mut starts[..height.saturating_add(1)],
            OUTPUT_CAP,
        );
        for y in 0..height {
            dst_data[y * dst_stride + x] = rounded_l2_distance_u8(row_output[y]);
        }
    }
    Ok(())
}

// The first EDT dimension sees only binary costs, so nearest-seed distance is
// equivalent to the capped 1D lower-envelope result without building envelopes.
fn horizontal_binary_distance_row_u8(src: &[u8], width: usize, out: &mut [u8]) -> bool {
    let src = &src[..width];
    if src.iter().all(|&pixel| pixel != 0) {
        out.fill(255);
        return false;
    }
    if src.iter().all(|&pixel| pixel == 0) {
        out.fill(0);
        return true;
    }

    let mut has_background = false;
    let mut distance = 255u16;
    for x in 0..width {
        if src[x] == 0 {
            distance = 0;
            has_background = true;
        } else if distance < 255 {
            distance += 1;
        }
        out[x] = distance as u8;
    }

    distance = 255;
    for x in (0..width).rev() {
        if src[x] == 0 {
            distance = 0;
        } else if distance < 255 {
            distance += 1;
        }
        out[x] = out[x].min(distance as u8);
    }
    has_background
}

fn chessboard_forward_pass(distances: &mut [u32], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    for x in 1..width {
        let best = distances[x].min(capped_distance_increment(distances[x - 1]));
        distances[x] = best;
    }
    for y in 1..height {
        let row = y * width;
        let prev = row - width;
        let neighbor = distances[prev].min(distances[prev + 1.min(width - 1)]);
        distances[row] = distances[row].min(capped_distance_increment(neighbor));
        for x in 1..width.saturating_sub(1) {
            let index = row + x;
            let neighbor = distances[index - 1]
                .min(distances[prev + x - 1])
                .min(distances[prev + x])
                .min(distances[prev + x + 1]);
            distances[index] = distances[index].min(capped_distance_increment(neighbor));
        }
        if width > 1 {
            let x = width - 1;
            let index = row + x;
            let neighbor = distances[index - 1]
                .min(distances[prev + x - 1])
                .min(distances[prev + x]);
            distances[index] = distances[index].min(capped_distance_increment(neighbor));
        }
    }
}

fn chessboard_backward_pass(distances: &mut [u32], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }
    let bottom = (height - 1) * width;
    for x in (0..width.saturating_sub(1)).rev() {
        let index = bottom + x;
        distances[index] = distances[index].min(capped_distance_increment(distances[index + 1]));
    }
    for y in (0..height.saturating_sub(1)).rev() {
        let row = y * width;
        let next = row + width;
        if width > 1 {
            let x = width - 1;
            let index = row + x;
            let neighbor = distances[next + x].min(distances[next + x - 1]);
            distances[index] = distances[index].min(capped_distance_increment(neighbor));
        }
        for x in (1..width.saturating_sub(1)).rev() {
            let index = row + x;
            let neighbor = distances[index + 1]
                .min(distances[next + x - 1])
                .min(distances[next + x])
                .min(distances[next + x + 1]);
            distances[index] = distances[index].min(capped_distance_increment(neighbor));
        }
        let neighbor = distances[row + 1.min(width - 1)]
            .min(distances[next])
            .min(distances[next + 1.min(width - 1)]);
        distances[row] = distances[row].min(capped_distance_increment(neighbor));
    }
}

pub(super) fn l2_distance_threshold_seeds(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    min_seed_distance: u8,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    const INF: u32 = 1_000_000_000;

    validate_mask_dst(src)?;
    validate_mask_dst(dst)?;
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    validate_no_alias_if_required(src.as_frame(), dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    let work_len = width.max(height);
    let mut has_background = false;
    let (horizontal, row_output, row_input, envelope, starts) =
        scratch.l2_threshold_work_buffers("watershed-l2-horizontal-capped", pixels, work_len);
    let min_distance = min_seed_distance as u32;
    let squared_cutoff = min_distance
        .saturating_mul(min_distance)
        .saturating_sub(min_distance)
        .saturating_add(1)
        .min(u16::MAX as u32) as u16;

    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        for x in 0..width {
            row_input[x] = if row.data()[x] == 0 {
                has_background = true;
                0
            } else {
                INF
            };
        }
        squared_distance_transform_1d_capped_u16(
            &row_input[..width],
            &mut row_output[..width],
            &mut envelope[..width],
            &mut starts[..width.saturating_add(1)],
            squared_cutoff,
        );
        for (dst, value) in horizontal[y * width..(y + 1) * width]
            .iter_mut()
            .zip(row_output.iter().copied())
            .take(width)
        {
            *dst = value.min(u8::MAX as u16) as u8;
        }
    }

    if !has_background || min_seed_distance == 0 {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|_, mut row| {
            row.data()[..width].fill(255);
        });
        return Ok(());
    }

    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "watershed seed destination has no mask plane",
        });
    };
    let dst_stride = dst_plane.stride();
    let dst_data = dst_plane.data();
    for x in 0..width {
        for y in 0..height {
            row_input[y] = horizontal[y * width + x] as u32;
        }
        squared_distance_transform_1d_capped_u16(
            &row_input[..height],
            &mut row_output[..height],
            &mut envelope[..height],
            &mut starts[..height.saturating_add(1)],
            squared_cutoff,
        );
        for y in 0..height {
            dst_data[y * dst_stride + x] = if row_output[y] >= squared_cutoff {
                255
            } else {
                0
            };
        }
    }

    Ok(())
}

fn squared_distance_transform_1d_capped_u16(
    input: &[u32],
    output: &mut [u16],
    envelope: &mut [usize],
    starts: &mut [i64],
    cap: u16,
) {
    if input.is_empty() {
        return;
    }
    let cap_u32 = cap as u32;
    let mut k = 0usize;
    let mut has_candidate = false;

    for q in 0..input.len() {
        if input[q] >= cap_u32 {
            continue;
        }
        if !has_candidate {
            envelope[0] = q;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            has_candidate = true;
            continue;
        }
        let mut s = distance_start(input, q, envelope[k]);
        while k > 0 && s <= starts[k] {
            k -= 1;
            s = distance_start(input, q, envelope[k]);
        }
        if s <= starts[k] {
            envelope[0] = q;
            starts[0] = i64::MIN;
            starts[1] = i64::MAX;
            k = 0;
        } else {
            k += 1;
            envelope[k] = q;
            starts[k] = s;
            starts[k + 1] = i64::MAX;
        }
    }

    if !has_candidate {
        output[..input.len()].fill(cap);
        return;
    }

    k = 0;
    for (q, dst) in output.iter_mut().enumerate().take(input.len()) {
        while starts[k + 1] <= q as i64 {
            k += 1;
        }
        let source = envelope[k];
        let delta = q.abs_diff(source) as u32;
        let distance = input[source].saturating_add(delta.saturating_mul(delta));
        *dst = distance.min(cap_u32) as u16;
    }
}

fn distance_start(input: &[u32], q: usize, source: usize) -> i64 {
    let q_i = q as i64;
    let source_i = source as i64;
    let q_value = input[q] as i64 + q_i * q_i;
    let source_value = input[source] as i64 + source_i * source_i;
    let numerator = q_value - source_value;
    let denominator = 2 * (q_i - source_i);
    div_floor_i64(numerator, denominator) + 1
}

fn div_floor_i64(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder != 0 && ((remainder < 0) != (denominator < 0)) {
        quotient - 1
    } else {
        quotient
    }
}

fn rounded_l2_distance_u8(squared_distance: u16) -> u8 {
    const MAX_U8_DISTANCE_SQUARED: u32 = 255 * 255;
    let squared_distance = squared_distance as u32;
    if squared_distance >= MAX_U8_DISTANCE_SQUARED {
        return 255;
    }
    rounded_l2_distance_table()[squared_distance as usize]
}

fn rounded_l2_distance_table() -> &'static [u8; 255 * 255] {
    static TABLE: std::sync::OnceLock<[u8; 255 * 255]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0; 255 * 255];
        for (squared, distance) in table.iter_mut().enumerate() {
            *distance = (squared as f32).sqrt().round().min(255.0) as u8;
        }
        table
    })
}

#[inline]
fn capped_distance_increment(distance: u32) -> u32 {
    if distance < 255 { distance + 1 } else { 255 }
}

pub(super) fn initialize_distance_buffer(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    distances: &mut [u32],
    foreground_value: u32,
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        for x in 0..width {
            distances[y * width + x] = if row.data()[x] == 0 {
                0
            } else {
                foreground_value
            };
        }
    }
    Ok(())
}

pub(super) fn write_distance_buffer(
    dst: &mut MaskFrame,
    width: usize,
    distances: &[u32],
) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = distances[y * width + x].min(255) as u8;
        }
    });
    Ok(())
}

pub(super) fn remove_small_noise(
    mask: &mut MaskFrame,
    config: AreaCleanupConfig,
    components: &mut ConnectedComponents,
    remove: &mut Vec<u32>,
) -> EidosResult<()> {
    remove.clear();
    remove.extend(
        components
            .apply(ConnectedComponentsArgs { mask })?
            .items
            .iter()
            .filter(|component| component.area <= config.max_area)
            .map(|component| component.label),
    );
    components.remove_labels(remove, crate::ComponentFilterArgs { mask })
}

fn reusable_background_mask<'a>(
    src: &MaskFrame,
    background: &'a mut Option<MaskFrame>,
) -> EidosResult<&'a mut MaskFrame> {
    let src_descriptor = src.as_frame().descriptor();
    let reuse = background
        .as_ref()
        .map(|mask| {
            let descriptor = mask.as_frame().descriptor();
            descriptor.width == src_descriptor.width
                && descriptor.height == src_descriptor.height
                && descriptor.fourcc == src_descriptor.fourcc
        })
        .unwrap_or(false);
    if !reuse {
        *background = Some(allocate_mask_like(eidos_frame::AllocateMaskLike {
            src: src.as_frame(),
            timestamp: src.as_frame().meta().timestamp,
            stride_alignment: None,
            plane_alignment: None,
        })?);
    }
    let background = background
        .as_mut()
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "hole cleanup background mask was not allocated",
        })?;
    background.as_frame_mut().meta_mut().timestamp = src.as_frame().meta().timestamp;
    copy_mask(src, background)?;
    Ok(background)
}

pub(super) fn remove_small_holes(
    mask: &mut MaskFrame,
    config: AreaCleanupConfig,
    scratch: &mut Scratch,
    border_state: &mut BorderClearState,
    background: &mut Option<MaskFrame>,
    components: &mut ConnectedComponents,
    remove: &mut Vec<u32>,
) -> EidosResult<()> {
    let background = reusable_background_mask(mask, background)?;
    invert_binary_mask(background)?;
    clear_border_components(background, scratch, border_state)?;
    remove.clear();
    remove.extend(
        components
            .apply(ConnectedComponentsArgs { mask: background })?
            .items
            .iter()
            .filter(|component| component.area <= config.max_area)
            .map(|component| component.label),
    );
    components.keep_labels(remove, crate::ComponentFilterArgs { mask: background })?;
    apply_hole_mask(mask, background)?;
    Ok(())
}

pub(super) fn invert_binary_mask(mask: &mut MaskFrame) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let width = mask.as_frame().plane_shape(0)?.width;
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| {
        for value in &mut row.data()[..width] {
            *value = if *value == 0 { 255 } else { 0 };
        }
    });
    Ok(())
}

pub(super) fn apply_hole_mask(mask: &mut MaskFrame, holes: &MaskFrame) -> EidosResult<()> {
    validate_same_dimensions(mask.as_frame(), holes.as_frame())?;
    let width = mask.as_frame().plane_shape(0)?.width;
    let hole_rows = holes.as_frame().visible_rows(0)?;
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        if let Some(hole_row) = hole_rows.row(y) {
            for x in 0..width {
                if hole_row.data()[x] != 0 {
                    row.data()[x] = 255;
                }
            }
        }
    });
    Ok(())
}

pub(super) fn enqueue_background(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
) -> EidosResult<()> {
    let index = y * width + x;
    if visited[index] != 0 {
        return Ok(());
    }
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "hole fill row is outside mask data",
    })?;
    if row.data()[x] == 0 {
        visited[index] = 1;
        queue.push(index as u32);
    }
    Ok(())
}

fn validate_u32_queue_capacity(pixels: usize, reason: &'static str) -> EidosResult<()> {
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor { reason });
    }
    Ok(())
}

pub(super) fn enqueue_matching_mask(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
    target_on: bool,
) -> EidosResult<()> {
    let index = y * width + x;
    if visited[index] != 0 {
        return Ok(());
    }
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "flood fill row is outside mask data",
    })?;
    if (row.data()[x] != 0) == target_on {
        visited[index] = 1;
        queue.push(index as u32);
    }
    Ok(())
}

fn mark_matching_mask_in_place(
    data: &mut [u8],
    stride: usize,
    x: usize,
    y: usize,
    target_on: bool,
    fill_value: u8,
) -> bool {
    let offset = y * stride + x;
    if (data[offset] != 0) == target_on {
        data[offset] = fill_value;
        return true;
    }
    false
}

fn enqueue_mask_neighbor_runs_in_place(
    data: &mut [u8],
    width: usize,
    stride: usize,
    queue: &mut Vec<u32>,
    y: usize,
    left: usize,
    right: usize,
    target_on: bool,
    fill_value: u8,
) -> u32 {
    let mut filled = 0u32;
    let mut x = left;
    while x <= right {
        if mark_matching_mask_in_place(data, stride, x, y, target_on, fill_value) {
            queue.push((y * width + x) as u32);
            filled = filled.saturating_add(1);
            x += 1;
            while x <= right
                && mark_matching_mask_in_place(data, stride, x, y, target_on, fill_value)
            {
                filled = filled.saturating_add(1);
                x += 1;
            }
        } else {
            x += 1;
        }
    }
    filled
}

pub(super) fn enqueue_matching_luma(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
    seed_value: u8,
    tolerance: u8,
) -> EidosResult<()> {
    let index = y * width + x;
    if visited[index] != 0 {
        return Ok(());
    }
    let row = rows.row(y)?;
    if luma_row_value(row, x).abs_diff(seed_value) <= tolerance {
        visited[index] = 1;
        queue.push(index as u32);
    }
    Ok(())
}

fn enqueue_matching_mask_output(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
    target_on: bool,
) -> EidosResult<bool> {
    if mark_matching_mask_output(rows, dst_data, dst_stride, x, y, target_on)? {
        queue.push((y * width + x) as u32);
        return Ok(true);
    }
    Ok(false)
}

fn enqueue_matching_luma_output(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    x: usize,
    y: usize,
    seed_value: u8,
    tolerance: u8,
) -> EidosResult<bool> {
    if mark_matching_luma_output(rows, dst_data, dst_stride, x, y, seed_value, tolerance)? {
        queue.push((y * width + x) as u32);
        return Ok(true);
    }
    Ok(false)
}

fn enqueue_mask_neighbor_runs(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    y: usize,
    left: usize,
    right: usize,
    target_on: bool,
) -> EidosResult<u32> {
    let mut filled = 0u32;
    let mut x = left;
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "flood fill row is outside mask data",
    })?;
    let src_data = row.data();
    let dst_row_start = y * dst_stride;
    let dst_row = &mut dst_data[dst_row_start..dst_row_start + dst_stride];
    while x <= right {
        if mark_matching_mask_output_row(src_data, dst_row, x, target_on) {
            queue.push((y * width + x) as u32);
            filled = filled.saturating_add(1);
            x += 1;
            while x <= right {
                if output_marked_row(dst_row, x) {
                    x += 1;
                    continue;
                }
                if !mark_matching_mask_output_row(src_data, dst_row, x, target_on) {
                    break;
                }
                filled = filled.saturating_add(1);
                x += 1;
            }
        } else {
            x += 1;
        }
    }
    Ok(filled)
}

fn enqueue_luma_neighbor_runs(
    rows: eidos_frame::LumaRows<'_>,
    width: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    y: usize,
    left: usize,
    right: usize,
    seed_value: u8,
    tolerance: u8,
) -> EidosResult<u32> {
    let mut filled = 0u32;
    let mut x = left;
    let row = rows.row(y)?;
    let dst_row_start = y * dst_stride;
    let dst_row = &mut dst_data[dst_row_start..dst_row_start + dst_stride];
    while x <= right {
        if mark_matching_luma_output_row(row, dst_row, x, seed_value, tolerance) {
            queue.push((y * width + x) as u32);
            filled = filled.saturating_add(1);
            x += 1;
            while x <= right {
                if output_marked_row(dst_row, x) {
                    x += 1;
                    continue;
                }
                if !mark_matching_luma_output_row(row, dst_row, x, seed_value, tolerance) {
                    break;
                }
                filled = filled.saturating_add(1);
                x += 1;
            }
        } else {
            x += 1;
        }
    }
    Ok(filled)
}

#[inline(always)]
fn output_marked_row(dst_row: &[u8], x: usize) -> bool {
    dst_row[x] != 0
}

#[inline(always)]
fn mark_matching_mask_output(
    rows: eidos_core::VisibleRows<'_>,
    dst_data: &mut [u8],
    dst_stride: usize,
    x: usize,
    y: usize,
    target_on: bool,
) -> EidosResult<bool> {
    let dst_index = y * dst_stride + x;
    if dst_data[dst_index] != 0 {
        return Ok(false);
    }
    if mask_pixel_matches(rows, x, y, target_on)? {
        dst_data[dst_index] = 255;
        return Ok(true);
    }
    Ok(false)
}

#[inline(always)]
fn mark_matching_mask_output_row(
    src_row: &[u8],
    dst_row: &mut [u8],
    x: usize,
    target_on: bool,
) -> bool {
    if dst_row[x] != 0 {
        return false;
    }
    if (src_row[x] != 0) == target_on {
        dst_row[x] = 255;
        return true;
    }
    false
}

#[inline(always)]
fn mark_matching_luma_output(
    rows: eidos_frame::LumaRows<'_>,
    dst_data: &mut [u8],
    dst_stride: usize,
    x: usize,
    y: usize,
    seed_value: u8,
    tolerance: u8,
) -> EidosResult<bool> {
    let dst_index = y * dst_stride + x;
    if dst_data[dst_index] != 0 {
        return Ok(false);
    }
    if luma_pixel_matches(rows, x, y, seed_value, tolerance)? {
        dst_data[dst_index] = 255;
        return Ok(true);
    }
    Ok(false)
}

#[inline(always)]
fn mark_matching_luma_output_row(
    row: eidos_frame::LumaRow<'_>,
    dst_row: &mut [u8],
    x: usize,
    seed_value: u8,
    tolerance: u8,
) -> bool {
    if dst_row[x] != 0 {
        return false;
    }
    if luma_row_value(row, x).abs_diff(seed_value) <= tolerance {
        dst_row[x] = 255;
        return true;
    }
    false
}

#[inline(always)]
fn mask_pixel_matches(
    rows: eidos_core::VisibleRows<'_>,
    x: usize,
    y: usize,
    target_on: bool,
) -> EidosResult<bool> {
    let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "flood fill row is outside mask data",
    })?;
    Ok((row.data()[x] != 0) == target_on)
}

#[inline(always)]
fn luma_pixel_matches(
    rows: eidos_frame::LumaRows<'_>,
    x: usize,
    y: usize,
    seed_value: u8,
    tolerance: u8,
) -> EidosResult<bool> {
    let row = rows.row(y)?;
    Ok(luma_row_value(row, x).abs_diff(seed_value) <= tolerance)
}

#[inline(always)]
fn luma_row_value(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    let data = row.data();
    match row.kind() {
        eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12 => data[x],
        eidos_frame::LumaSourceKind::Yuyv => data[x * 2],
        eidos_frame::LumaSourceKind::PackedColor(channels) => packed_luma_at(data, x, channels),
    }
}

#[inline(always)]
fn packed_luma_at(data: &[u8], x: usize, channels: eidos_frame::PackedChannels) -> u8 {
    let start = x * channels.bytes_per_pixel();
    match channels {
        eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => {
            luma_rgb(data[start], data[start + 1], data[start + 2])
        }
        eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => {
            luma_rgb(data[start + 2], data[start + 1], data[start])
        }
    }
}

#[inline(always)]
fn luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b)) >> 8) as u8
}

pub(super) fn build_integral(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    integral: &mut Vec<u32>,
) -> EidosResult<()> {
    let iw = width + 1;
    integral.clear();
    integral.resize(iw * (height + 1), 0);
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "integral source row is outside mask data",
        })?;
        let mut row_sum = 0u32;
        for x in 0..width {
            row_sum += u32::from(row.data()[x] != 0);
            integral[(y + 1) * iw + x + 1] = integral[y * iw + x + 1] + row_sum;
        }
    }
    Ok(())
}

pub(super) fn integral_sum(
    integral: &[u32],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> u32 {
    integral[y1 * stride + x1] + integral[y0 * stride + x0]
        - integral[y0 * stride + x1]
        - integral[y1 * stride + x0]
}

pub(super) fn copy_mask(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    let src_rows = src.as_frame().visible_rows(0)?;
    let width = src_rows.row_bytes();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        if let Some(src_row) = src_rows.row(y) {
            row.data()[..width].copy_from_slice(&src_row.data()[..width]);
        }
    });
    Ok(())
}

pub(super) fn zero_mask(mask: &mut MaskFrame) -> EidosResult<()> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| row.data()[..width].fill(0));
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub(super) struct MaskBounds {
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
}

impl MaskBounds {
    fn empty() -> Self {
        Self {
            min_x: usize::MAX,
            min_y: usize::MAX,
            max_x: 0,
            max_y: 0,
        }
    }

    fn include(&mut self, x: usize, y: usize) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn into_option(self) -> Option<Self> {
        (self.min_x != usize::MAX).then_some(self)
    }

    pub(super) fn area(self) -> usize {
        if self.min_x == usize::MAX {
            return 0;
        }
        self.max_x
            .saturating_sub(self.min_x)
            .saturating_add(1)
            .saturating_mul(self.max_y.saturating_sub(self.min_y).saturating_add(1))
    }
}

pub(super) fn mask_foreground_bounds(mask: &MaskFrame) -> EidosResult<Option<MaskBounds>> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let rows = mask.as_frame().visible_rows(0)?;
    let mut bounds = MaskBounds::empty();
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mask row is outside data",
        })?;
        for (x, value) in row.data()[..width].iter().enumerate() {
            if *value != 0 {
                bounds.include(x, y);
            }
        }
    }
    Ok(bounds.into_option())
}

pub(super) fn skeleton_erode_rect3x3_full_has_any(
    src: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<bool> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton erosion source and destination shapes differ",
        });
    }

    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if width < 3 || height < 3 {
        dst_rows.for_each_row_mut(|_, mut row| row.data()[..width].fill(0));
        return Ok(false);
    }

    let mut result = Ok(());
    let mut any = false;
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        if y == 0 || y + 1 == height {
            dst[..width].fill(0);
            return;
        }

        let Some(prev) = src_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(curr) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(next) = src_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();
        dst[0] = 0;
        dst[width - 1] = 0;
        for x in 1..width - 1 {
            let eroded = prev[x - 1] != 0
                && prev[x] != 0
                && prev[x + 1] != 0
                && curr[x - 1] != 0
                && curr[x] != 0
                && curr[x + 1] != 0
                && next[x - 1] != 0
                && next[x] != 0
                && next[x + 1] != 0;
            if eroded {
                dst[x] = 255;
                any = true;
            } else {
                dst[x] = 0;
            }
        }
    });
    result.map(|()| any)
}

pub(super) fn skeleton_erode_rect3x3_bounded(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    bounds: MaskBounds,
    clear_bounds: Option<MaskBounds>,
) -> EidosResult<Option<MaskBounds>> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    if let Some(clear_bounds) = clear_bounds {
        clear_mask_bounds(dst, clear_bounds)?;
    }

    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton erosion source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if width < 3 || height < 3 {
        return Ok(None);
    }

    let min_x = bounds.min_x.saturating_add(1).max(1);
    let min_y = bounds.min_y.saturating_add(1).max(1);
    let max_x = bounds.max_x.saturating_sub(1).min(width - 2);
    let max_y = bounds.max_y.saturating_sub(1).min(height - 2);
    if min_x > max_x || min_y > max_y {
        return Ok(None);
    }

    let mut next_bounds = MaskBounds::empty();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < min_y || y > max_y {
            return;
        }
        let Some(prev) = src_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(curr) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(next) = src_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();
        let dst = dst_row.data();
        for x in min_x..=max_x {
            let eroded = prev[x - 1] != 0
                && prev[x] != 0
                && prev[x + 1] != 0
                && curr[x - 1] != 0
                && curr[x] != 0
                && curr[x + 1] != 0
                && next[x - 1] != 0
                && next[x] != 0
                && next[x + 1] != 0;
            if eroded {
                dst[x] = 255;
                next_bounds.include(x, y);
            }
        }
    });
    result.map(|()| next_bounds.into_option())
}

fn clear_mask_bounds(mask: &mut MaskFrame, bounds: MaskBounds) -> EidosResult<()> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    let height = rows.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    let min_x = bounds.min_x.min(width - 1);
    let max_x = bounds.max_x.min(width - 1);
    let min_y = bounds.min_y.min(height - 1);
    let max_y = bounds.max_y.min(height - 1);
    if min_x > max_x || min_y > max_y {
        return Ok(());
    }
    rows.for_each_row_mut(|y, mut row| {
        if y >= min_y && y <= max_y {
            row.data()[min_x..=max_x].fill(0);
        }
    });
    Ok(())
}

pub(super) fn skeleton_accumulate_eroded_minus_dilated_full(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
) -> EidosResult<()> {
    let width = dst.as_frame().plane_shape(0)?.width;
    let eroded_rows = eroded.as_frame().visible_rows(0)?;
    let dilate_rows = dilate_src.as_frame().visible_rows(0)?;
    let height = eroded_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if width < 3 || height < 3 {
        return skeleton_accumulate_eroded_minus_dilated_generic(
            &mut dst_rows,
            eroded_rows,
            dilate_rows,
            width,
            height,
        );
    }

    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(eroded_row) = eroded_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton eroded row is outside mask data",
            });
            return;
        };
        let dst = dst_row.data();
        let eroded = eroded_row.data();
        if y == 0 || y + 1 == height {
            for x in 0..width {
                let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                if eroded[x] != 0 && !opened {
                    dst[x] = 255;
                }
            }
            return;
        }

        let Some(prev) = dilate_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(curr) = dilate_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(next) = dilate_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();

        for &x in &[0, width - 1] {
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded[x] != 0 && !opened {
                dst[x] = 255;
            }
        }
        for x in 1..width - 1 {
            let opened = prev[x - 1] != 0
                || prev[x] != 0
                || prev[x + 1] != 0
                || curr[x - 1] != 0
                || curr[x] != 0
                || curr[x + 1] != 0
                || next[x - 1] != 0
                || next[x] != 0
                || next[x + 1] != 0;
            if eroded[x] != 0 && !opened {
                dst[x] = 255;
            }
        }
    });
    result
}

fn skeleton_accumulate_eroded_minus_dilated_generic(
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    eroded_rows: eidos_core::VisibleRows<'_>,
    dilate_rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(eroded_row) = eroded_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton eroded row is outside mask data",
            });
            return;
        };
        for x in 0..width {
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded_row.data()[x] != 0 && !opened {
                dst_row.data()[x] = 255;
            }
        }
    });
    result
}

pub(super) fn skeleton_accumulate_eroded_minus_dilated_bounded(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
    bounds: MaskBounds,
) -> EidosResult<()> {
    let width = dst.as_frame().plane_shape(0)?.width;
    let eroded_rows = eroded.as_frame().visible_rows(0)?;
    let dilate_rows = dilate_src.as_frame().visible_rows(0)?;
    let height = eroded_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if eroded_rows.row_bytes() != width || dilate_rows.row_bytes() != width || height == 0 {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton accumulation source and destination shapes differ",
        });
    }

    let min_x = bounds.min_x.min(width.saturating_sub(1));
    let max_x = bounds.max_x.min(width.saturating_sub(1));
    let min_y = bounds.min_y.min(height.saturating_sub(1));
    let max_y = bounds.max_y.min(height.saturating_sub(1));
    if min_x > max_x || min_y > max_y {
        return Ok(());
    }

    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < min_y || y > max_y {
            return;
        }
        let Some(eroded_row) = eroded_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton eroded row is outside mask data",
            });
            return;
        };
        let dst = dst_row.data();
        let eroded = eroded_row.data();
        if y == 0 || y + 1 == height {
            for x in min_x..=max_x {
                let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                if eroded[x] != 0 && !opened {
                    dst[x] = 255;
                }
            }
            return;
        }

        let Some(prev) = dilate_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(curr) = dilate_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(next) = dilate_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();

        if min_x == 0 {
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, 0, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded[0] != 0 && !opened {
                dst[0] = 255;
            }
        }

        let interior_start = min_x.max(1);
        let interior_end = max_x.min(width.saturating_sub(2));
        if interior_start <= interior_end {
            for x in interior_start..=interior_end {
                let opened = prev[x - 1] != 0
                    || prev[x] != 0
                    || prev[x + 1] != 0
                    || curr[x - 1] != 0
                    || curr[x] != 0
                    || curr[x + 1] != 0
                    || next[x - 1] != 0
                    || next[x] != 0
                    || next[x + 1] != 0;
                if eroded[x] != 0 && !opened {
                    dst[x] = 255;
                }
            }
        }

        if max_x + 1 == width && width > 1 {
            let x = width - 1;
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded[x] != 0 && !opened {
                dst[x] = 255;
            }
        }
    });
    result
}

fn skeleton_dilate3x3_value(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<bool> {
    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "skeleton dilation row is outside mask data",
        })?;
        if row.data()[x_min..=x_max].iter().any(|value| *value != 0) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn zhang_suen_thinning(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    current: &mut Vec<u8>,
    marks: &mut Vec<u32>,
) -> EidosResult<()> {
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen mark indices exceed u32 pixel index capacity",
        });
    }
    if let Some(dst_state) = dst.as_frame_mut().try_as_contiguous_visible_plane_mut(0)? {
        current.clear();
        current.shrink_to_fit();
        return zhang_suen_thinning_contiguous(rows, width, height, dst_state, marks);
    }

    if current.len() != pixels {
        current.resize(pixels, 0);
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        for x in 0..width {
            let foreground = row.data()[x] != 0;
            current[y * width + x] = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    zhang_suen_thin_current(current, marks, width, height, active);

    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = if current[y * width + x] != 0 { 255 } else { 0 };
        }
    });
    Ok(())
}

fn zhang_suen_thinning_contiguous(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    current: &mut [u8],
    marks: &mut Vec<u32>,
) -> EidosResult<()> {
    if current.len() < width.saturating_mul(height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen destination plane is smaller than visible mask",
        });
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        let dst_row = &mut current[y * width..(y + 1) * width];
        for x in 0..width {
            let foreground = row.data()[x] != 0;
            dst_row[x] = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    zhang_suen_thin_current(current, marks, width, height, active);

    for value in &mut current[..width.saturating_mul(height)] {
        *value = if *value != 0 { 255 } else { 0 };
    }
    Ok(())
}

fn zhang_suen_thin_current(
    current: &mut [u8],
    marks: &mut Vec<u32>,
    width: usize,
    height: usize,
    active: ScanBounds,
) {
    if width >= 3 && height >= 3 && !active.is_empty() {
        let mut first_bounds = active.expanded(width, height);
        loop {
            let first_changed = zhang_suen_subiteration(current, marks, width, first_bounds, false);
            let second_scan_bounds = first_changed.unwrap_or(first_bounds);
            let second_changed =
                zhang_suen_subiteration(current, marks, width, second_scan_bounds, true);
            let next_bounds = match (first_changed, second_changed) {
                (Some(first), Some(second)) => Some(first.union(second).expanded(width, height)),
                (Some(first), None) => Some(first.expanded(width, height)),
                (None, Some(second)) => Some(second.expanded(width, height)),
                (None, None) => None,
            };
            let Some(next_bounds) = next_bounds else {
                break;
            };
            first_bounds = next_bounds;
        }
    }
}

#[derive(Clone, Copy)]
struct ScanBounds {
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
}

impl ScanBounds {
    fn empty() -> Self {
        Self {
            min_x: usize::MAX,
            min_y: usize::MAX,
            max_x: 0,
            max_y: 0,
        }
    }

    fn is_empty(self) -> bool {
        self.min_x == usize::MAX
    }

    fn include(&mut self, x: usize, y: usize) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn expanded(self, width: usize, height: usize) -> Self {
        if self.is_empty() {
            return self;
        }
        Self {
            min_x: self.min_x.saturating_sub(1).max(1),
            min_y: self.min_y.saturating_sub(1).max(1),
            max_x: self.max_x.saturating_add(1).min(width.saturating_sub(2)),
            max_y: self.max_y.saturating_add(1).min(height.saturating_sub(2)),
        }
    }

    fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }
}

fn zhang_suen_subiteration(
    current: &mut [u8],
    marks: &mut Vec<u32>,
    width: usize,
    bounds: ScanBounds,
    second: bool,
) -> Option<ScanBounds> {
    marks.clear();
    if bounds.is_empty() || bounds.min_x > bounds.max_x || bounds.min_y > bounds.max_y {
        return None;
    }
    let mut changed_bounds = ScanBounds::empty();
    for y in bounds.min_y..=bounds.max_y {
        for x in bounds.min_x..=bounds.max_x {
            let index = y * width + x;
            if current[index] == 0 {
                continue;
            }
            let p2 = current[index - width];
            let p3 = current[index - width + 1];
            let p4 = current[index + 1];
            let p5 = current[index + width + 1];
            let p6 = current[index + width];
            let p7 = current[index + width - 1];
            let p8 = current[index - 1];
            let p9 = current[index - width - 1];
            let neighbors = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
            if !(2..=6).contains(&neighbors) {
                continue;
            }
            let transitions = u8::from(p2 == 0 && p3 != 0)
                + u8::from(p3 == 0 && p4 != 0)
                + u8::from(p4 == 0 && p5 != 0)
                + u8::from(p5 == 0 && p6 != 0)
                + u8::from(p6 == 0 && p7 != 0)
                + u8::from(p7 == 0 && p8 != 0)
                + u8::from(p8 == 0 && p9 != 0)
                + u8::from(p9 == 0 && p2 != 0);
            if transitions != 1 {
                continue;
            }
            let should_delete = if second {
                p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
            } else {
                p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
            };
            if should_delete {
                marks.push(index as u32);
                changed_bounds.include(x, y);
            }
        }
    }
    let changed = !marks.is_empty();
    for &index in marks.iter() {
        current[index as usize] = 0;
    }
    marks.clear();
    changed.then_some(changed_bounds)
}

pub(super) fn gate_mask_by_gradient(
    mask: &mut MaskFrame,
    gradient: &MaskFrame,
    min_gradient: u8,
) -> EidosResult<()> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let gradient_rows = gradient.as_frame().visible_rows(0)?;
    let mut mask_rows = mask.as_frame_mut().visible_rows_mut(0)?;
    mask_rows.for_each_row_mut(|y, mut row| {
        if let Some(gradient_row) = gradient_rows.row(y) {
            for x in 0..width {
                if row.data()[x] != 0 && gradient_row.data()[x] < min_gradient {
                    row.data()[x] = 0;
                }
            }
        }
    });
    Ok(())
}
