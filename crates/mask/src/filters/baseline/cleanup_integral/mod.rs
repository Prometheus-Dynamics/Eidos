pub(crate) use super::*;
pub(crate) fn remove_small_noise(
    mask: &mut MaskFrame,
    config: AreaCleanupConfig,
    components: &mut ConnectedComponents,
    remove: &mut Vec<u32>,
) -> EidosResult<()> {
    remove.clear();
    if remove.capacity() != 0 {
        remove.shrink_to(0);
    }
    components
        .apply_run_length_retained_runs_without_label_image(ConnectedComponentsArgs { mask })?;
    components
        .remove_run_spans_by_area_at_most(config.max_area, crate::ComponentFilterArgs { mask })
}

pub(crate) fn remove_small_holes(
    mask: &mut MaskFrame,
    config: AreaCleanupConfig,
    scratch: &mut Scratch,
    _border_state: &mut BorderClearState,
    background: &mut Option<MaskFrame>,
    _components: &mut ConnectedComponents,
    component_runs: &mut Vec<u32>,
) -> EidosResult<()> {
    *background = None;
    fill_small_holes_in_place(mask, config.max_area, scratch, component_runs)?;
    Ok(())
}

fn fill_small_holes_in_place(
    mask: &mut MaskFrame,
    max_area: u32,
    scratch: &mut Scratch,
    component_runs: &mut Vec<u32>,
) -> EidosResult<()> {
    validate_mask_dst(mask)?;
    validate_writable(mask.as_frame_mut())?;
    let width = mask.as_frame().plane_shape(0)?.width;
    let height = mask.as_frame().plane_shape(0)?.height;
    let pixels = width.saturating_mul(height);
    validate_u32_queue_capacity(
        pixels,
        "small-hole scan queue exceeds u32 pixel index capacity",
    )?;
    let visited_bytes = flat_len(pixels);
    let (visited, queue) =
        scratch.named_bytes_and_u32_stack_buffer("small-hole-visited", visited_bytes);
    visited.fill(0);
    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "small-hole mask has no writable plane",
        })?;
    let stride = plane.stride();
    let data = plane.data();
    let Some(bounds) = foreground_bounds(data, width, height, stride) else {
        return Ok(());
    };
    for y in bounds.min_y..=bounds.max_y {
        let row_start = y * stride;
        let mut x = bounds.min_x;
        while x <= bounds.max_x {
            while x < width && data[row_start + x] != 0 {
                x += 1;
            }
            if x > bounds.max_x {
                break;
            }
            let index = y * width + x;
            if flat_get(visited, index) {
                x += 1;
                while x <= bounds.max_x
                    && data[row_start + x] == 0
                    && flat_get(visited, y * width + x)
                {
                    x += 1;
                }
                continue;
            }
            let component = collect_background_component(
                data,
                width,
                stride,
                bounds,
                visited,
                queue,
                component_runs,
                x,
                y,
                max_area,
            )?;
            if !component.touches_border && component.area <= max_area {
                write_component_runs_value(data, stride, width, component_runs, 255);
            }
            x += 1;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct HoleScanBounds {
    min_x: usize,
    max_x: usize,
    min_y: usize,
    max_y: usize,
}

fn foreground_bounds(
    data: &[u8],
    width: usize,
    height: usize,
    stride: usize,
) -> Option<HoleScanBounds> {
    let mut min_x = width;
    let mut max_x = 0usize;
    let mut min_y = height;
    let mut max_y = 0usize;
    for y in 0..height {
        let row = &data[y * stride..y * stride + width];
        let Some(first) = eidos_frame::first_nonzero_u8(row) else {
            continue;
        };
        let last = eidos_frame::last_nonzero_u8(row).unwrap_or(first);
        min_x = min_x.min(first);
        max_x = max_x.max(last);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    (min_y != height).then_some(HoleScanBounds {
        min_x,
        max_x,
        min_y,
        max_y,
    })
}

#[derive(Clone, Copy)]
struct HoleComponent {
    area: u32,
    touches_border: bool,
}

fn collect_background_component(
    data: &[u8],
    width: usize,
    stride: usize,
    bounds: HoleScanBounds,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    component_runs: &mut Vec<u32>,
    x: usize,
    y: usize,
    max_area: u32,
) -> EidosResult<HoleComponent> {
    queue.clear();
    component_runs.clear();
    let mut component = HoleComponent {
        area: 0,
        touches_border: false,
    };
    enqueue_component_background_run(
        data,
        width,
        stride,
        bounds,
        visited,
        queue,
        component_runs,
        x,
        y,
        max_area,
        &mut component,
    )?;
    while let (Some(end_x), Some(start_x), Some(y)) = (queue.pop(), queue.pop(), queue.pop()) {
        let y = y as usize;
        let start_x = start_x as usize;
        let end_x = end_x as usize;
        if y > bounds.min_y {
            enqueue_component_background_runs_in_span(
                data,
                width,
                stride,
                bounds,
                visited,
                queue,
                component_runs,
                y - 1,
                start_x,
                end_x,
                max_area,
                &mut component,
            )?;
        }
        if y < bounds.max_y {
            enqueue_component_background_runs_in_span(
                data,
                width,
                stride,
                bounds,
                visited,
                queue,
                component_runs,
                y + 1,
                start_x,
                end_x,
                max_area,
                &mut component,
            )?;
        }
    }
    Ok(component)
}

fn enqueue_component_background_runs_in_span(
    data: &[u8],
    width: usize,
    stride: usize,
    bounds: HoleScanBounds,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    component_runs: &mut Vec<u32>,
    y: usize,
    left: usize,
    right: usize,
    max_area: u32,
    component: &mut HoleComponent,
) -> EidosResult<()> {
    let row_start = y * stride;
    let mut x = left;
    let right = right.min(bounds.max_x);
    while x <= right {
        let index = y * width + x;
        if !flat_get(visited, index) && data[row_start + x] == 0 {
            enqueue_component_background_run(
                data,
                width,
                stride,
                bounds,
                visited,
                queue,
                component_runs,
                x,
                y,
                max_area,
                component,
            )?;
        }
        x += 1;
    }
    Ok(())
}

fn enqueue_component_background_run(
    data: &[u8],
    width: usize,
    stride: usize,
    bounds: HoleScanBounds,
    visited: &mut [u8],
    queue: &mut Vec<u32>,
    component_runs: &mut Vec<u32>,
    x: usize,
    y: usize,
    max_area: u32,
    component: &mut HoleComponent,
) -> EidosResult<()> {
    let index = y * width + x;
    if flat_get(visited, index) {
        return Ok(());
    }
    let data_row_offset = y * stride;
    if data[data_row_offset + x] != 0 {
        return Ok(());
    }
    let row_offset = y * width;
    let mut start_x = x;
    while start_x > bounds.min_x {
        let next = start_x - 1;
        let next_index = row_offset + next;
        if flat_get(visited, next_index) || data[data_row_offset + next] != 0 {
            break;
        }
        start_x = next;
    }
    let mut end_x = x;
    while end_x < bounds.max_x {
        let next = end_x + 1;
        let next_index = row_offset + next;
        if flat_get(visited, next_index) || data[data_row_offset + next] != 0 {
            break;
        }
        end_x = next;
    }
    flat_set_range(visited, row_offset + start_x, row_offset + end_x);
    queue.push(y as u32);
    queue.push(start_x as u32);
    queue.push(end_x as u32);
    let run_area = end_x.saturating_sub(start_x).saturating_add(1) as u32;
    component.area = component.area.saturating_add(run_area);
    component.touches_border |=
        y == bounds.min_y || y == bounds.max_y || start_x == bounds.min_x || end_x == bounds.max_x;
    if component.area <= max_area {
        component_runs.push(y as u32);
        component_runs.push(start_x as u32);
        component_runs.push(end_x as u32);
    } else {
        component_runs.clear();
    }
    Ok(())
}

fn write_component_runs_value(
    data: &mut [u8],
    stride: usize,
    width: usize,
    component_runs: &[u32],
    value: u8,
) {
    for run in component_runs.chunks_exact(3) {
        let y = run[0] as usize;
        let start_x = run[1] as usize;
        let end_x = (run[2] as usize).min(width.saturating_sub(1));
        let row_start = y * stride;
        data[row_start + start_x..=row_start + end_x].fill(value);
    }
}

pub(crate) fn validate_u32_queue_capacity(pixels: usize, reason: &'static str) -> EidosResult<()> {
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor { reason });
    }
    Ok(())
}

pub(crate) fn mark_matching_mask_in_place(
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

/// Fills every matching run of row `y` inside `left..=right` and queues it as
/// a `(start index, end x)` pair.
///
/// The whole run is filled here, so the consumer must start from the queued
/// end: the filled pixels already look like non-matching pixels, and a scan
/// from the start alone would stop after one pixel.
pub(crate) fn enqueue_mask_neighbor_runs_in_place(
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
            queue.push((x - 1) as u32);
        } else {
            x += 1;
        }
    }
    filled
}

pub(crate) fn enqueue_matching_mask_output(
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

pub(crate) fn enqueue_matching_luma_output(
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

pub(crate) fn enqueue_mask_neighbor_runs(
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

pub(crate) fn enqueue_luma_neighbor_runs(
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
pub(crate) fn output_marked_row(dst_row: &[u8], x: usize) -> bool {
    dst_row[x] != 0
}

#[inline(always)]
pub(crate) fn mark_matching_mask_output(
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
pub(crate) fn mark_matching_mask_output_row(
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
pub(crate) fn mark_matching_luma_output(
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
pub(crate) fn mark_matching_luma_output_row(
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
pub(crate) fn mask_pixel_matches(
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
pub(crate) fn luma_pixel_matches(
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
pub(crate) fn luma_row_value(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    let data = row.data();
    match row.kind() {
        eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12 => data[x],
        eidos_frame::LumaSourceKind::Yuyv => data[x * 2],
        eidos_frame::LumaSourceKind::PackedColor(channels) => packed_luma_at(data, x, channels),
    }
}

#[inline(always)]
pub(crate) fn packed_luma_at(data: &[u8], x: usize, channels: eidos_frame::PackedChannels) -> u8 {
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
pub(crate) fn luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    eidos_frame::packed_luma_rgb(r, g, b)
}

pub(crate) fn build_integral(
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

pub(crate) fn integral_sum(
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

pub(crate) fn copy_mask(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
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

pub(crate) fn zero_mask(mask: &mut MaskFrame) -> EidosResult<()> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|_, mut row| row.data()[..width].fill(0));
    Ok(())
}
